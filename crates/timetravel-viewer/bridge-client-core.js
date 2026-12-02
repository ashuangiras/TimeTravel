// The page's side of the worker: the logic only, with no side effects and no
// imports, so that the same code the page runs can also be run by a test
// (scripts/wasm-guard-check.mjs loads it from its text). The page's own script,
// bridge-loader.js, hands it a function that creates the real Worker and
// installs the result as `timetravelBridge`.
//
// createBridgeClient(createWorker, extension) returns the object the page
// keeps, with the same two members the loader has always had, now over a worker:
//
//   whenReady()          a promise that settles with `null` once the worker has
//                        started the bridge module, or with the text the worker
//                        gave for why it could not (never a rejection for that).
//                        It rejects only if the worker itself failed before the
//                        start settled. It is built when asked for, so a failure
//                        nobody asked about leaves no unhandled rejection.
//   handleRequest(text)  a promise of the answer text. It rejects with an error
//                        whose `name` says what happened:
//                          RuntimeError      the engine call trapped (the
//                                            session latches, not this core)
//                          AnswerTooLarge    the answer was over the cap; only
//                                            that request failed
//                          StartFailure      the module could not start
//                          WorkerFailure     the worker raised `error` or
//                                            `messageerror`, or could not be
//                                            created or written to
//                          ProtocolFailure   a message broke the closed format
//                          RequestBusy       a call was made while one was in
//                                            the worker (not a failure of the
//                                            worker; the page's gate never does it)
//
// One call is in the worker at a time; the page keeps the one that waits.
//
// FAILURES. The first failure of the worker as a whole is recorded. A call in
// the worker rejects with it; with none in the worker, the next call (and
// whenReady, if the start had not settled) rejects with it. Every later event is
// ignored, later calls are refused with the recorded failure and the worker is
// stopped. A trap and an over-size answer are NOT failures of the worker and
// leave it usable.
//
// THE CLOSED MESSAGE FORMAT (SC4). A message is a plain object whose `type` is
// one of the declared types and whose fields are exactly that type's declared
// fields:
//
//   ready            (no fields)
//   start-failed     detail: text
//   answer           id: whole number, text: text
//   too-large        id: whole number, detail: text (the length; no answer text)
//   trap             id: whole number, detail: text
//
// An unknown type, a missing field, a field of the wrong kind, a field outside
// the declared ones, or an id that is not the call in the worker is a protocol
// failure, handled as a worker failure, and the message is never interpreted
// further.
//
// The optional EXTENSION table opens the format for the measurement build only:
//   extension.fields     { <type>: [<extra field names>] }, extra fields on a
//                        declared type, or the whole field list of an extra type
//                        (their values are not checked);
//   extension.onMessage  called with each accepted message after the core has
//                        dealt with it.
// The shipped page passes none, so a field or type outside the declared ones is
// refused there.

const DECLARED = {
  ready: [],
  "start-failed": ["detail"],
  answer: ["id", "text"],
  "too-large": ["id", "detail"],
  trap: ["id", "detail"],
};

function failureError(name, message) {
  const error = new Error(message);
  error.name = name;
  return error;
}

function shorten(value) {
  return String(value).slice(0, 40);
}

function reasonOf(error) {
  return error && typeof error.message === "string" ? error.message : String(error);
}

export function createBridgeClient(createWorker, extension = null) {
  const extraFields = (extension && extension.fields) || {};
  let worker = null;
  let failure = null;
  let started = null;
  const waiters = [];
  let inFlight = null;
  let lastId = 0;

  function settleStart(outcome) {
    if (started !== null) {
      return;
    }
    started = outcome;
    for (const waiter of waiters.splice(0)) {
      if ("error" in outcome) {
        waiter.reject(outcome.error);
      } else {
        waiter.resolve(outcome.value);
      }
    }
  }

  function fail(error, startText) {
    if (failure !== null) {
      return;
    }
    failure = error;
    if (worker !== null && typeof worker.terminate === "function") {
      worker.terminate();
    }
    settleStart(startText === undefined ? { error } : { value: startText });
    if (inFlight !== null) {
      const call = inFlight;
      inFlight = null;
      call.reject(error);
    }
  }

  function protocolFailure(problem) {
    fail(failureError("ProtocolFailure", `the bridge worker sent a message the page does not accept: ${problem}`));
  }

  // Returns the first thing wrong with a message, or null.
  function check(message) {
    if (message === null || typeof message !== "object" || Array.isArray(message)) {
      return "it is not an object";
    }
    const type = message.type;
    if (typeof type !== "string") {
      return "it has no type";
    }
    const declared = Object.hasOwn(DECLARED, type) ? DECLARED[type] : undefined;
    const extra = Object.hasOwn(extraFields, type) ? extraFields[type] : undefined;
    if (declared === undefined && extra === undefined) {
      return `the type "${shorten(type)}" is unknown`;
    }
    const allowed = [...(declared || []), ...(extra || [])];
    for (const key of Object.keys(message)) {
      if (key !== "type" && !allowed.includes(key)) {
        return `"${shorten(type)}" has a field "${shorten(key)}" that is not one of its fields`;
      }
    }
    for (const key of declared || []) {
      if (!Object.hasOwn(message, key)) {
        return `"${type}" has no ${key}`;
      }
      const value = message[key];
      if (key === "id" ? !Number.isInteger(value) : typeof value !== "string") {
        return `the ${key} of "${type}" is not ${key === "id" ? "a whole number" : "text"}`;
      }
    }
    return null;
  }

  function takeCall(message) {
    if (inFlight === null) {
      protocolFailure(`"${message.type}" answers id ${message.id}, and no call is in the worker`);
      return null;
    }
    if (inFlight.id !== message.id) {
      protocolFailure(`"${message.type}" answers id ${message.id}, not the call in the worker`);
      return null;
    }
    const call = inFlight;
    inFlight = null;
    return call;
  }

  function route(message) {
    switch (message.type) {
      case "ready":
        if (started !== null) {
          protocolFailure('"ready" came more than once');
          return;
        }
        settleStart({ value: null });
        return;
      case "start-failed":
        if (started !== null) {
          protocolFailure('"start-failed" came after the start had settled');
          return;
        }
        fail(failureError("StartFailure", message.detail), message.detail);
        return;
      case "answer": {
        const call = takeCall(message);
        if (call !== null) {
          call.resolve(message.text);
        }
        return;
      }
      case "too-large": {
        const call = takeCall(message);
        if (call !== null) {
          call.reject(failureError("AnswerTooLarge", `the engine's answer was over the limit (${message.detail} code units)`));
        }
        return;
      }
      case "trap": {
        const call = takeCall(message);
        if (call !== null) {
          call.reject(failureError("RuntimeError", message.detail));
        }
        return;
      }
      default:
        // A type the extension table declared: nothing to do for the core.
        return;
    }
  }

  function onMessage(event) {
    if (failure !== null) {
      return;
    }
    const message = event && event.data;
    const problem = check(message);
    if (problem !== null) {
      protocolFailure(problem);
      return;
    }
    route(message);
    if (failure === null && extension && typeof extension.onMessage === "function") {
      extension.onMessage(message);
    }
  }

  function onError(event) {
    // The session writes the one console line; the browser's own line for an
    // unhandled worker error would be a second one.
    if (event && typeof event.preventDefault === "function") {
      event.preventDefault();
    }
    const reason = event && event.message ? event.message : "an error event with no message";
    fail(failureError("WorkerFailure", `the bridge worker failed: ${reason}`));
  }

  function onMessageError() {
    fail(failureError("WorkerFailure", "the bridge worker sent a message the page could not read"));
  }

  try {
    worker = createWorker();
    worker.addEventListener("message", onMessage);
    worker.addEventListener("error", onError);
    worker.addEventListener("messageerror", onMessageError);
  } catch (error) {
    fail(failureError("WorkerFailure", `the bridge worker could not be created: ${reasonOf(error)}`));
  }

  return {
    whenReady() {
      if (started !== null) {
        return "error" in started ? Promise.reject(started.error) : Promise.resolve(started.value);
      }
      return new Promise((resolve, reject) => {
        waiters.push({ resolve, reject });
      });
    },
    handleRequest(text) {
      if (typeof text !== "string") {
        return Promise.reject(new TypeError("the bridge request must be text"));
      }
      if (failure !== null) {
        return Promise.reject(failure);
      }
      if (inFlight !== null) {
        return Promise.reject(failureError("RequestBusy", "a request is already in the worker; the page sends one at a time"));
      }
      lastId += 1;
      const id = lastId;
      return new Promise((resolve, reject) => {
        inFlight = { id, resolve, reject };
        try {
          worker.postMessage({ type: "request", id, text });
        } catch (error) {
          fail(failureError("WorkerFailure", `the bridge worker could not be sent a request: ${reasonOf(error)}`));
        }
      });
    },
  };
}
