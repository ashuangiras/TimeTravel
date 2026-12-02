// The worker's side: the message handler, with no side effects and no imports,
// so that the same code the worker runs can also be run by a test
// (scripts/wasm-guard-check.mjs loads it from its text, with a stub `post`).
// The worker's own script, bridge-worker.js, is the only file that imports: it
// hands this core the loader logic and the function that loads the bridge
// module, and connects `post` and the incoming messages to the worker's global.
//
// createWorkerCore({ createBridgeLoader, loadModule, post, extension }) starts
// the bridge module (through the loader core, which owns the trap guard and the
// start-failure text, exactly as on the page before the worker) and returns
// `{ handle(message) }`:
//
//   post({ type: "ready" })                     once the module has started
//   post({ type: "start-failed", detail })      if it could not (the loader's text)
//
// and for each request `{ type: "request", id, text }` given to handle():
//
//   post({ type: "answer", id, text })          the answer text, if it is within the cap
//   post({ type: "too-large", id, detail })     if it is over the cap: no text, the
//                                               string never crosses to the page;
//                                               `detail` is its length
//   post({ type: "trap", id, detail })          if the call threw (a WebAssembly
//                                               trap): `detail` is the error's message
//
// The cap is 16 MiB of UTF-16, defined as 8,388,608 code units (each code unit
// is 2 bytes; the unit is the JavaScript string length). It applies to every
// answer text, and an answer over it is a failure of that one request only.
//
// One request at a time: the page sends one and keeps the next. A request that
// arrives while one is being run, or a message that is not a well-formed
// request, is refused by THROWING from handle() (synchronously), which the page
// sees as an `error` event of the worker, that is, a worker failure. handle()
// returns a promise that never rejects (nothing awaits it in the worker).
//
// The optional EXTENSION is for the measurement build only:
//   extension.wrapCall(call)             runs the engine call and returns
//                                        { value, fields }; `fields` are added to
//                                        the answer message;
//   extension.handleOther(message, post) handles a message of a type outside the
//                                        closed set and returns true if it did.
// The shipped worker passes none, so such a message is refused there.

export const MAX_ANSWER_CODE_UNITS = 8388608;

function refuse(reason) {
  throw new TypeError(`the bridge worker refuses a message: ${reason}`);
}

function reasonOf(error) {
  return error && typeof error.message === "string" ? error.message : String(error);
}

export function createWorkerCore({ createBridgeLoader, loadModule, post, extension = null }) {
  const loader = createBridgeLoader(loadModule);
  let busy = false;

  loader.whenReady().then((detail) => {
    post(detail === null ? { type: "ready" } : { type: "start-failed", detail });
  });

  function checkedRequest(message) {
    for (const key of Object.keys(message)) {
      if (key !== "type" && key !== "id" && key !== "text") {
        refuse(`it has a field "${String(key).slice(0, 40)}" that a request does not have`);
      }
    }
    if (!Number.isInteger(message.id)) {
      refuse("the id of a request is not a whole number");
    }
    if (typeof message.text !== "string") {
      refuse("the text of a request is not text");
    }
  }

  // The engine call and what it is posted as.
  function outcome(id, text) {
    let value;
    let fields = {};
    try {
      if (extension && typeof extension.wrapCall === "function") {
        const timed = extension.wrapCall(() => loader.handleRequest(text));
        value = timed.value;
        fields = timed.fields;
      } else {
        value = loader.handleRequest(text);
      }
    } catch (error) {
      return { type: "trap", id, detail: reasonOf(error) };
    }
    if (typeof value !== "string") {
      return { type: "trap", id, detail: "the engine returned something other than text" };
    }
    if (value.length > MAX_ANSWER_CODE_UNITS) {
      return { type: "too-large", id, detail: String(value.length) };
    }
    return { type: "answer", id, text: value, ...fields };
  }

  async function run(id, text) {
    try {
      const detail = await loader.whenReady();
      if (detail === null) {
        post(outcome(id, text));
      }
      // Otherwise the start failed and `start-failed` has already been posted.
    } finally {
      busy = false;
    }
  }

  return {
    handle(message) {
      const isObject = message !== null && typeof message === "object" && !Array.isArray(message);
      if (
        isObject &&
        message.type !== "request" &&
        extension &&
        typeof extension.handleOther === "function" &&
        extension.handleOther(message, post)
      ) {
        return undefined;
      }
      if (!isObject || message.type !== "request") {
        refuse("it is not a request");
      }
      checkedRequest(message);
      if (busy) {
        refuse("a request is already being run; the page sends one at a time");
      }
      busy = true;
      return run(message.id, message.text);
    },
  };
}
