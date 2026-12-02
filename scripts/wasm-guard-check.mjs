// The Node check of the viewer's bridge (NFR10.5, NFR10.7, NFR10.12, S25).
// Started by scripts/wasm-guard-check.sh:
//
//   node scripts/wasm-guard-check.mjs <guard-dir> <bridge-dir> <loader-core.js> \
//        <client-core.js> <worker-core.js>
//
// <guard-dir>   the Node package of the viewer's test-only module
//               (crates/timetravel-viewer/src/guard_check.rs): the viewer's real
//               bridge guard and real ViewerState compiled for WebAssembly.
// <bridge-dir>  the Node package of the engine's real bridge module.
// <loader-core.js>  the page's loader logic (bridge-loader-core.js), the very
//               file the worker loads.
// <client-core.js>  the page's bridge client core (bridge-client-core.js): checks
//               every worker message, matches replies by id, records the first
//               failure. Its worker is injected, so a fake one stands in here.
// <worker-core.js>  the worker's message handler (bridge-worker-core.js). Its
//               loader and its output are injected, so a stub stands in here.
//
// The three cores are plain ES module source with NO imports (they receive
// their dependencies as parameters), so each is loaded from its text through a
// data: URL: this runs exactly the shipped file whatever Node's rules for a .js
// file's module type are. The files that do import (bridge-loader.js and
// bridge-worker.js) are covered by the Chrome checks, not here.
//
// The list of cases, and the layer that proves each, is "The Node guard check
// after U5" in infrastructure-design/cicd-pipeline.md.
//
// Real cases (nothing simulated by a stub that throws): the trap is a real
// WebAssembly `unreachable` executed by a hand-assembled test-only module; the
// failed starts are bytes that are not a WebAssembly module and a valid module
// that lacks the required export. The module bytes live in this file only: they
// are not part of the shipped bridge or of dist/. Each drives the real code
// path: the loader (createBridgeLoader) made into the promise-returning
// `globalThis.timetravelBridge` the page sees (no worker in between), the
// viewer's own `call_bridge` guard turning a failed start or a trap into
// BridgeAnswer values, and the real ViewerState latching the failure.
//
// Client-core and worker-core cases use a fake worker and a stub post. The
// loopback cases join the two cores, the real loader, the real engine or the
// real trap, the real `call_bridge` and the real ViewerState with an in-process
// stand-in for the browser's Worker.

import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import assert from "node:assert/strict";

const [guardDir, bridgeDir, loaderCore, clientCore, workerCore] = process.argv.slice(2);
if (!guardDir || !bridgeDir || !loaderCore || !clientCore || !workerCore) {
  process.stderr.write(
    "usage: node scripts/wasm-guard-check.mjs <guard-dir> <bridge-dir> <loader-core.js> <client-core.js> <worker-core.js>\n",
  );
  process.exit(1);
}

async function loadFromText(path) {
  const text = readFileSync(resolve(path), "utf8");
  if (/^\s*import[\s{*"']/m.test(text.replace(/\/\/.*$/gm, ""))) {
    throw new Error(`${path} has an import statement; the cores must be import-free so that they can be loaded from their text`);
  }
  return { text, module: await import(`data:text/javascript;base64,${Buffer.from(text).toString("base64")}`) };
}

const { module: loaderModule } = await loadFromText(loaderCore);
const { text: clientText, module: clientModule } = await loadFromText(clientCore);
const { text: workerText, module: workerModule } = await loadFromText(workerCore);
const { createBridgeLoader } = loaderModule;
const { createBridgeClient } = clientModule;
const { createWorkerCore, MAX_ANSWER_CODE_UNITS } = workerModule;

// The page's `timetravelBridge` after U5 returns a promise from handleRequest.
// For the real-trap and real-failed-start cases the loader is wrapped directly
// (no worker): a trapped call is then a rejection carrying the RuntimeError.
function promiseBridge(loader) {
  return {
    whenReady: () => loader.whenReady(),
    handleRequest: async (text) => loader.handleRequest(text),
  };
}

const require = createRequire(import.meta.url);
const engine = require(resolve(bridgeDir, "timetravel_bridge.js"));
const viewer = require(resolve(guardDir, "guard_check.js"));

// A module with one exported function, `trap`, whose body is the single
// instruction `unreachable`: calling it is a real WebAssembly trap.
//   (module (func (export "trap") unreachable))
const TRAP_MODULE = new Uint8Array([
  0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, // magic, version
  0x01, 0x04, 0x01, 0x60, 0x00, 0x00, //             type section: () -> ()
  0x03, 0x02, 0x01, 0x00, //                         function section: one function
  0x07, 0x08, 0x01, 0x04, 0x74, 0x72, 0x61, 0x70, 0x00, 0x00, // export "trap"
  0x0a, 0x05, 0x01, 0x03, 0x00, 0x00, 0x0b, //       code: no locals, unreachable, end
]);
// A valid module that exports nothing: it loads but has no handleRequest.
const EMPTY_MODULE = new Uint8Array([0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00]);
const NOT_A_MODULE = new TextEncoder().encode("this is not a WebAssembly module");

assert.ok(WebAssembly.validate(TRAP_MODULE), "the trap module is a valid module");
assert.ok(WebAssembly.validate(EMPTY_MODULE), "the empty module is a valid module");
assert.ok(!WebAssembly.validate(NOT_A_MODULE), "the failed-start bytes are not a module");

// The console is written only by the viewer's guard. Capture it.
const consoleLines = [];
console.error = (...args) => {
  consoleLines.push(args.map(String).join(" "));
};

const RELOAD = "Reload the page to try again.";
const TRAPPED_LINE = `The engine failed. ${RELOAD} (internal-failure)`;
const START_FAILED_LINE = `The engine could not start in the browser. ${RELOAD} (internal-failure)`;

function parse(snapshot) {
  return Object.fromEntries(
    snapshot.split("\n").map((line) => {
      const at = line.indexOf("=");
      return [line.slice(0, at), line.slice(at + 1)];
    }),
  );
}

async function press(tempo) {
  return parse(await viewer.updateGrid(tempo));
}

function keys(...names) {
  let state = null;
  for (const name of names) {
    state = parse(viewer.pressKey(name));
  }
  return state;
}

const scenarios = [];
function scenario(name, run) {
  scenarios.push({ name, run });
}

scenario("a real WebAssembly trap: caught, shared error shape, grid and selection kept, latched", async () => {
  viewer.resetViewer();
  consoleLines.length = 0;
  const trapModule = (await WebAssembly.instantiate(TRAP_MODULE)).instance;
  let trapNow = false;
  let goodCalls = 0;
  let trapCalls = 0;
  let trapError = null;
  globalThis.timetravelBridge = promiseBridge(createBridgeLoader(async () => (text) => {
    if (!trapNow) {
      goodCalls += 1;
      return engine.handleRequest(text);
    }
    trapCalls += 1;
    try {
      return trapModule.exports.trap();
    } catch (error) {
      trapError = error;
      throw error;
    }
  }));

  // A good grid first, then a selection: frame 4,800 by keyboard on the first beat.
  const first = await press("120");
  assert.equal(first.status, "Grid updated.");
  assert.equal(first.latched, "false");
  assert.equal(first.grid, "192000");
  viewer.zoomIn();
  viewer.zoomIn();
  const zoomed = parse(viewer.zoomIn());
  assert.equal(zoomed.span, "24000", "three Zoom in presses reach the first beat");
  viewer.focusTimeline();
  const selected = keys("Down", "Down", "Down", "Right", "Enter");
  assert.equal(selected.selected, "4,800");
  assert.deepEqual(consoleLines, [], "nothing is written to the console while the bridge works");

  // The next call really traps.
  trapNow = true;
  const trapped = await press("121");
  assert.equal(trapCalls, 1, "the trapping module was called once");
  assert.ok(trapError instanceof WebAssembly.RuntimeError, `a real RuntimeError, got ${trapError}`);
  assert.match(trapError.message, /unreachable/);
  assert.equal(trapped.status, TRAPPED_LINE, "the shared internal-failure shape with the reload wording");
  assert.equal(trapped.latched, "true");
  assert.equal(trapped.grid, "192000", "the previous grid is kept");
  assert.equal(trapped.selected, "4,800", "the selection is kept");
  assert.equal(trapped.span, "24000", "the viewport is kept");
  assert.equal(consoleLines.length, 1, "the guard writes exactly one console line");
  assert.match(consoleLines[0], /^TimeTravel: the engine call failed: RuntimeError: unreachable/);

  // Latched: pressing again shows the same error and never calls into the module.
  const again = await press("122");
  assert.equal(again.status, TRAPPED_LINE);
  assert.equal(again.latched, "true");
  assert.equal(trapCalls, 1, "the trapped module is not called again");
  assert.equal(goodCalls, 1, "no other call was made either");
  assert.equal(consoleLines.length, 1, "no second console line");

  // The viewer stays usable on the kept grid: 4,000 is selectable by keyboard.
  const afterwards = keys("Down", "Right", "Enter");
  assert.equal(afterwards.selected, "4,000");
  assert.equal(afterwards.grid, "192000");
  assert.equal(afterwards.status, TRAPPED_LINE);
});

scenario("a real failed start (bytes that are not a WebAssembly module): reload wording, latched, loaded once", async () => {
  viewer.resetViewer();
  consoleLines.length = 0;
  let loads = 0;
  let handleCalls = 0;
  globalThis.timetravelBridge = promiseBridge(createBridgeLoader(async () => {
    loads += 1;
    await WebAssembly.instantiate(NOT_A_MODULE);
    return () => {
      handleCalls += 1;
      return "";
    };
  }));

  const started = await press("120");
  assert.equal(started.status, START_FAILED_LINE);
  assert.equal(started.latched, "true");
  assert.equal(started.grid, "none", "there was no grid to keep");
  assert.equal(handleCalls, 0, "the entry was never called");
  assert.equal(consoleLines.length, 1, "the guard writes exactly one console line");
  assert.match(consoleLines[0], /^TimeTravel: the engine could not start: the bridge module could not be loaded: /);

  const again = await press("120");
  assert.equal(again.status, START_FAILED_LINE);
  assert.equal(again.latched, "true");
  assert.equal(loads, 1, "the module is not loaded again");
  assert.equal(handleCalls, 0);
  assert.equal(consoleLines.length, 1, "no second console line");
});

scenario("a real failed start (a valid module without the required export): reload wording, latched", async () => {
  viewer.resetViewer();
  consoleLines.length = 0;
  globalThis.timetravelBridge = promiseBridge(createBridgeLoader(async () => {
    const { instance } = await WebAssembly.instantiate(EMPTY_MODULE);
    return instance.exports.handleRequest;
  }));

  const started = await press("120");
  assert.equal(started.status, START_FAILED_LINE);
  assert.equal(started.latched, "true");
  assert.equal(consoleLines.length, 1);
  assert.match(consoleLines[0], /the bridge module has no handleRequest function/);
});

scenario("a good start through the same loader gives the real engine's grid and writes nothing to the console", async () => {
  viewer.resetViewer();
  consoleLines.length = 0;
  globalThis.timetravelBridge = promiseBridge(createBridgeLoader(async () => engine.handleRequest));

  assert.equal(await globalThis.timetravelBridge.whenReady(), null);
  const state = await press("120");
  assert.equal(state.status, "Grid updated.");
  assert.equal(state.latched, "false");
  assert.equal(state.grid, "192000");
  assert.deepEqual(consoleLines, []);
});

// ---------------------------------------------------------------------------
// Client core cases: a fake worker (a message queue with injectable `message`,
// `error` and `messageerror` events). The core must check every message,
// match replies by id, record the first failure and never latch (the session
// owns the latch).
// ---------------------------------------------------------------------------

class FakeWorker {
  constructor() {
    this.posted = [];
    this.terminated = false;
    this.listeners = { message: [], error: [], messageerror: [] };
    this.onPost = null;
    this.postFails = null;
  }
  addEventListener(type, listener) {
    this.listeners[type].push(listener);
  }
  postMessage(message) {
    if (this.postFails) {
      throw this.postFails;
    }
    this.posted.push(message);
    if (this.onPost) {
      this.onPost(message);
    }
  }
  terminate() {
    this.terminated = true;
  }
  emit(type, event) {
    for (const listener of this.listeners[type]) {
      listener(event);
    }
  }
  send(data) {
    this.emit("message", { data });
  }
  fail(message) {
    const event = { message, prevented: false, preventDefault() { this.prevented = true; } };
    this.emit("error", event);
    return event;
  }
}

function fakeClient(extension) {
  const box = {};
  box.bridge = createBridgeClient(() => {
    box.worker = new FakeWorker();
    return box.worker;
  }, extension);
  return box;
}

const flush = () => new Promise((done) => setImmediate(done));

// Tracks a promise without handling it for the test, so a case can look at it
// while it is still pending.
function track(promise) {
  const box = { state: "pending", value: undefined };
  promise.then(
    (value) => Object.assign(box, { state: "resolved", value }),
    (value) => Object.assign(box, { state: "rejected", value }),
  );
  return box;
}

async function rejection(promise) {
  try {
    await promise;
  } catch (error) {
    return error;
  }
  throw new assert.AssertionError({ message: "the promise was expected to reject, and it resolved" });
}

async function readyClient(extension) {
  const box = fakeClient(extension);
  box.worker.send({ type: "ready" });
  assert.equal(await box.bridge.whenReady(), null);
  return box;
}

scenario("client core: ready settles whenReady with null; a request is posted as {type, id, text} and its answer, matched by id, resolves it", async () => {
  const { worker, bridge } = fakeClient();
  const ready = track(bridge.whenReady());
  await flush();
  assert.equal(ready.state, "pending", "whenReady waits for the worker's ready message");
  worker.send({ type: "ready" });
  await flush();
  assert.deepEqual([ready.state, ready.value], ["resolved", null]);

  const first = bridge.handleRequest("one");
  assert.equal(worker.posted.length, 1);
  assert.deepEqual(Object.keys(worker.posted[0]).sort(), ["id", "text", "type"], "the page posts nothing but the checked request");
  assert.equal(worker.posted[0].type, "request");
  assert.equal(worker.posted[0].text, "one");
  assert.ok(Number.isInteger(worker.posted[0].id));
  worker.send({ type: "answer", id: worker.posted[0].id, text: "ONE" });
  assert.equal(await first, "ONE");

  const second = bridge.handleRequest("two");
  assert.notEqual(worker.posted[1].id, worker.posted[0].id, "each request has its own id");
  worker.send({ type: "answer", id: worker.posted[1].id, text: "TWO" });
  assert.equal(await second, "TWO");
  assert.equal(worker.terminated, false);
});

scenario("client core: a request made before ready is posted at once and answered in order", async () => {
  const { worker, bridge } = fakeClient();
  const early = bridge.handleRequest("early");
  assert.equal(worker.posted.length, 1, "the worker holds it until it has started");
  worker.send({ type: "ready" });
  worker.send({ type: "answer", id: worker.posted[0].id, text: "EARLY" });
  assert.equal(await early, "EARLY");
});

scenario("client core: a start failure settles whenReady with its text (never rejects), fails the call in the worker, and refuses later calls", async () => {
  const { worker, bridge } = fakeClient();
  const waiting = bridge.handleRequest("one");
  const ready = track(bridge.whenReady());
  worker.send({ type: "start-failed", detail: "the bridge module could not be loaded: boom" });
  const error = await rejection(waiting);
  assert.match(error.message, /could not be loaded: boom/);
  assert.equal(error.name, "StartFailure");
  await flush();
  assert.deepEqual([ready.state, ready.value], ["resolved", "the bridge module could not be loaded: boom"]);
  assert.equal(await bridge.whenReady(), "the bridge module could not be loaded: boom", "whenReady keeps saying so");
  const later = await rejection(bridge.handleRequest("two"));
  assert.equal(later.name, "StartFailure");
  assert.equal(worker.posted.length, 1, "nothing more is posted");
  worker.send({ type: "ready" });
  worker.send({ type: "answer", id: worker.posted[0].id, text: "late" });
  assert.equal(worker.terminated, true, "a worker that failed to start is stopped");
});

scenario("client core: a `trap` message rejects that call with an error named RuntimeError and does not latch", async () => {
  const { worker, bridge } = await readyClient();
  const call = bridge.handleRequest("one");
  worker.send({ type: "trap", id: worker.posted[0].id, detail: "unreachable" });
  const error = await rejection(call);
  assert.equal(error.name, "RuntimeError");
  assert.equal(error.message, "unreachable");
  const next = bridge.handleRequest("two");
  assert.equal(worker.posted.length, 2, "the client core does not latch: the session does");
  worker.send({ type: "answer", id: worker.posted[1].id, text: "TWO" });
  assert.equal(await next, "TWO");
});

scenario("client core: a `too-large` message rejects that call with AnswerTooLarge and does not latch", async () => {
  const { worker, bridge } = await readyClient();
  const call = bridge.handleRequest("one");
  worker.send({ type: "too-large", id: worker.posted[0].id, detail: "8388609" });
  const error = await rejection(call);
  assert.equal(error.name, "AnswerTooLarge");
  assert.match(error.message, /8388609/);
  assert.equal(worker.terminated, false, "the worker is kept");
  const next = bridge.handleRequest("two");
  worker.send({ type: "answer", id: worker.posted[1].id, text: "TWO" });
  assert.equal(await next, "TWO");
  assert.equal(worker.terminated, false);
});

for (const [kind, emit, expected] of [
  ["error", (worker) => worker.fail("boom"), /boom/],
  ["messageerror", (worker) => worker.emit("messageerror", {}), /could not be read|message/],
]) {
  scenario(`client core: a worker \`${kind}\` with a call in the worker rejects that call once, and a later event is ignored`, async () => {
    const { worker, bridge } = await readyClient();
    const call = bridge.handleRequest("one");
    const event = emit(worker);
    const error = await rejection(call);
    assert.equal(error.name, "WorkerFailure");
    assert.match(error.message, expected);
    if (kind === "error") {
      assert.equal(event.prevented, true, "the browser's own console line for the error event is suppressed: the session writes the one line");
    }
    worker.fail("a second failure");
    worker.send({ type: "answer", id: worker.posted[0].id, text: "late" });
    const next = await rejection(bridge.handleRequest("two"));
    assert.equal(next.name, "WorkerFailure");
    assert.match(next.message, expected, "the first failure is the one that is reported");
    assert.doesNotMatch(next.message, /second failure/);
    assert.equal(worker.posted.length, 1, "no request reaches a failed worker");
    assert.equal(worker.terminated, true);
  });
}

scenario("client core: a worker failure while idle is recorded and rejects the NEXT call (whenReady stays settled)", async () => {
  const { worker, bridge } = await readyClient();
  worker.fail("idle boom");
  worker.fail("another");
  const error = await rejection(bridge.handleRequest("one"));
  assert.equal(error.name, "WorkerFailure");
  assert.match(error.message, /idle boom/);
  assert.equal(worker.posted.length, 0, "nothing is posted to a failed worker");
  assert.equal(await bridge.whenReady(), null, "the start had already settled");
});

scenario("client core: a worker failure before the start settles rejects whenReady and the next call, and never leaves an unhandled rejection", async () => {
  const { worker, bridge } = fakeClient();
  worker.fail("early boom");
  await flush();
  const readyError = await rejection(bridge.whenReady());
  assert.equal(readyError.name, "WorkerFailure");
  assert.match(readyError.message, /early boom/);
  const callError = await rejection(bridge.handleRequest("one"));
  assert.match(callError.message, /early boom/);
});

scenario("client core: a worker that cannot be created, or a post that throws, is a worker failure", async () => {
  const noWorker = createBridgeClient(() => {
    throw new Error("module workers are not supported");
  });
  assert.match((await rejection(noWorker.whenReady())).message, /not supported/);
  assert.match((await rejection(noWorker.handleRequest("one"))).message, /not supported/);

  const { worker, bridge } = await readyClient();
  worker.postFails = new Error("could not clone");
  const error = await rejection(bridge.handleRequest("one"));
  assert.equal(error.name, "WorkerFailure");
  assert.match(error.message, /could not clone/);
  assert.match((await rejection(bridge.handleRequest("two"))).message, /could not clone/);
});

scenario("client core: a second call while one is in the worker is refused without being posted, and the first still completes", async () => {
  const { worker, bridge } = await readyClient();
  const first = bridge.handleRequest("one");
  const second = await rejection(bridge.handleRequest("two"));
  assert.equal(second.name, "RequestBusy");
  assert.equal(worker.posted.length, 1, "the worker never has two calls");
  worker.send({ type: "answer", id: worker.posted[0].id, text: "ONE" });
  assert.equal(await first, "ONE");
  assert.equal(worker.terminated, false, "a refused call is not a worker failure");
});

scenario("client core: a request that is not text is refused without being posted", async () => {
  const { worker, bridge } = await readyClient();
  const error = await rejection(bridge.handleRequest(42));
  assert.equal(error.name, "TypeError");
  assert.equal(worker.posted.length, 0);
});

// A malformed message is a PROTOCOL FAILURE, handled as a worker failure: the
// call in the worker rejects, the failure is recorded, later calls are refused.
const MALFORMED = [
  ["an unknown type", () => ({ type: "bogus" })],
  ["no type", () => ({ id: 1, text: "x" })],
  ["not an object (text)", () => "answer"],
  ["null", () => null],
  ["an answer with no id", () => ({ type: "answer", text: "x" })],
  ["an answer with a non-matching id", (id) => ({ type: "answer", id: id + 1, text: "x" })],
  ["an answer whose id is not a number", (id) => ({ type: "answer", id: String(id), text: "x" })],
  ["an answer with a text that is not a string", (id) => ({ type: "answer", id, text: 5 })],
  ["an answer with no text", (id) => ({ type: "answer", id })],
  ["a trap whose detail is not a string", (id) => ({ type: "trap", id, detail: { name: "x" } })],
  ["a too-large whose detail is not a string", (id) => ({ type: "too-large", id, detail: 8388609 })],
  ["a trap with no id", () => ({ type: "trap", detail: "unreachable" })],
  ["a second ready", () => ({ type: "ready" })],
  ["a start-failed after the start", () => ({ type: "start-failed", detail: "late" })],
];
for (const [kind, build] of MALFORMED) {
  scenario(`client core: malformed message (${kind}) is a protocol failure, handled as a worker failure`, async () => {
    const { worker, bridge } = await readyClient();
    const call = bridge.handleRequest("one");
    worker.send(build(worker.posted[0].id));
    const error = await rejection(call);
    assert.equal(error.name, "ProtocolFailure");
    assert.match(error.message, /\S/, "the failure says what was wrong");
    const next = await rejection(bridge.handleRequest("two"));
    assert.equal(next.name, "ProtocolFailure", "the failure is recorded");
    assert.equal(worker.posted.length, 1);
    assert.equal(worker.terminated, true);
  });
}

scenario("client core: an answer or a start-failed text that is not a string is a protocol failure before the start settles", async () => {
  const { worker, bridge } = fakeClient();
  const call = bridge.handleRequest("one");
  const ready = track(bridge.whenReady());
  worker.send({ type: "start-failed", detail: 7 });
  assert.equal((await rejection(call)).name, "ProtocolFailure");
  await flush();
  assert.equal(ready.state, "rejected", "whenReady rejects with the protocol failure");
  assert.equal(ready.value.name, "ProtocolFailure");
});

scenario("client core: an answer with no call in the worker is a protocol failure, recorded for the next call", async () => {
  const { worker, bridge } = await readyClient();
  worker.send({ type: "answer", id: 1, text: "nobody asked" });
  const next = await rejection(bridge.handleRequest("one"));
  assert.equal(next.name, "ProtocolFailure");
  assert.equal(worker.posted.length, 0);
});

// The closed format (SC4): a field outside the declared fields of a type is a
// protocol failure, so a measurement message or field reaching the SHIPPED core
// is refused.
const EXTRA_FIELDS = [
  ["engineMs on an answer", (id) => ({ type: "answer", id, text: "x", engineMs: 1.5 })],
  ["a `memory` message", () => ({ type: "memory", id: 1, bytes: 65536 })],
  ["a field on ready", () => ({ type: "ready", id: 1 })],
  ["a text on a trap", (id) => ({ type: "trap", id, detail: "unreachable", text: "x" })],
  ["a text on a too-large", (id) => ({ type: "too-large", id, detail: "8388609", text: "x" })],
  ["an unknown field on an answer", (id) => ({ type: "answer", id, text: "x", extra: true })],
];
for (const [kind, build] of EXTRA_FIELDS) {
  scenario(`client core (shipped, no extension): ${kind} is a protocol failure`, async () => {
    const { worker, bridge } = await readyClient();
    const call = bridge.handleRequest("one");
    worker.send(build(worker.posted[0].id));
    const error = await rejection(call);
    assert.equal(error.name, "ProtocolFailure");
    assert.equal(worker.terminated, true);
  });
}

scenario("client core with the measurement extension table: engineMs and the extra message are accepted and handed on; any other extra field is still refused", async () => {
  const seen = [];
  const extension = {
    fields: { answer: ["engineMs"], memory: ["id", "bytes"] },
    onMessage: (message) => seen.push(message),
  };
  const { worker, bridge } = await readyClient(extension);
  const call = bridge.handleRequest("one");
  worker.send({ type: "memory", id: 9, bytes: 65536 });
  assert.equal(worker.terminated, false, "the extra message type is accepted");
  worker.send({ type: "answer", id: worker.posted[0].id, text: "ONE", engineMs: 1.5 });
  assert.equal(await call, "ONE");
  assert.ok(seen.some((message) => message.engineMs === 1.5), "the extension sees engineMs");
  assert.ok(seen.some((message) => message.type === "memory" && message.bytes === 65536), "the extension sees the extra message");
  const next = bridge.handleRequest("two");
  worker.send({ type: "answer", id: worker.posted[1].id, text: "TWO", surprise: 1 });
  assert.equal((await rejection(next)).name, "ProtocolFailure");
});

// ---------------------------------------------------------------------------
// Worker core cases: a stub post, the real loader core, a stub or real module.
// ---------------------------------------------------------------------------

function workerHarness(loadModule, extension) {
  const posted = [];
  const core = createWorkerCore({ createBridgeLoader, loadModule, post: (message) => posted.push(message), extension });
  return { core, posted };
}

scenario("worker core: the cap is 8,388,608 UTF-16 code units", async () => {
  assert.equal(MAX_ANSWER_CODE_UNITS, 8388608);
  assert.equal(MAX_ANSWER_CODE_UNITS, 16 * 1024 * 1024 / 2, "16 MiB of UTF-16");
});

scenario("worker core: ready after the module starts; a request is answered with {type, id, text}", async () => {
  const { core, posted } = workerHarness(async () => (text) => `ANSWER ${text}`);
  await flush();
  assert.deepEqual(posted, [{ type: "ready" }]);
  await core.handle({ type: "request", id: 7, text: "one" });
  assert.deepEqual(posted[1], { type: "answer", id: 7, text: "ANSWER one" });
  assert.equal(posted.length, 2);
});

scenario("worker core: an answer of exactly 8,388,608 code units is posted as an answer", async () => {
  const { core, posted } = workerHarness(async () => () => "a".repeat(8388608));
  await core.handle({ type: "request", id: 1, text: "x" });
  const answer = posted.find((message) => message.type === "answer");
  assert.ok(answer, "an answer was posted");
  assert.equal(answer.id, 1);
  assert.equal(answer.text.length, 8388608);
  assert.ok(!posted.some((message) => message.type === "too-large"));
});

scenario("worker core: an answer of 8,388,609 code units is posted as a text-free too-large, and the worker goes on", async () => {
  let call = 0;
  const { core, posted } = workerHarness(async () => () => (++call === 1 ? "a".repeat(8388609) : "small"));
  await core.handle({ type: "request", id: 1, text: "x" });
  const tooLarge = posted.find((message) => message.type === "too-large");
  assert.deepEqual(tooLarge, { type: "too-large", id: 1, detail: "8388609" });
  assert.ok(!("text" in tooLarge), "the large string never crosses to the page");
  assert.ok(!posted.some((message) => message.type === "answer"));
  await core.handle({ type: "request", id: 2, text: "y" });
  assert.deepEqual(posted.at(-1), { type: "answer", id: 2, text: "small" }, "an over-size answer is not a latch");
});

scenario("worker core: a real WebAssembly trap is posted as {type: trap, id, detail} and the worker goes on", async () => {
  const trapModule = (await WebAssembly.instantiate(TRAP_MODULE)).instance;
  let expected = null;
  try {
    trapModule.exports.trap();
  } catch (error) {
    expected = error.message;
  }
  let calls = 0;
  const { core, posted } = workerHarness(async () => () => (++calls === 1 ? trapModule.exports.trap() : "fine"));
  await core.handle({ type: "request", id: 3, text: "x" });
  assert.deepEqual(posted.at(-1), { type: "trap", id: 3, detail: expected });
  assert.match(expected, /unreachable/);
  await core.handle({ type: "request", id: 4, text: "y" });
  assert.deepEqual(posted.at(-1), { type: "answer", id: 4, text: "fine" });
});

scenario("worker core: an entry that answers with something other than text is reported as a trap", async () => {
  const { core, posted } = workerHarness(async () => () => 12);
  await core.handle({ type: "request", id: 1, text: "x" });
  const last = posted.at(-1);
  assert.equal(last.type, "trap");
  assert.equal(last.id, 1);
  assert.equal(typeof last.detail, "string");
});

scenario("worker core: a failed start is posted as start-failed with the loader's text; later requests post nothing more", async () => {
  const { core, posted } = workerHarness(async () => {
    throw new Error("boom");
  });
  await flush();
  assert.deepEqual(posted, [{ type: "start-failed", detail: "the bridge module could not be loaded: boom" }]);
  await core.handle({ type: "request", id: 1, text: "x" });
  assert.equal(posted.length, 1, "the page already knows");

  const noExport = workerHarness(async () => undefined);
  await flush();
  assert.deepEqual(noExport.posted, [
    { type: "start-failed", detail: "the bridge module could not be loaded: the bridge module has no handleRequest function" },
  ]);
});

scenario("worker core: one call at a time, a second request is refused and the engine is called once", async () => {
  let release;
  const gate = new Promise((done) => {
    release = done;
  });
  let engineCalls = 0;
  const { core, posted } = workerHarness(async () => {
    await gate;
    return () => {
      engineCalls += 1;
      return "ONE";
    };
  });
  const first = core.handle({ type: "request", id: 1, text: "x" });
  assert.throws(() => core.handle({ type: "request", id: 2, text: "y" }), /one request|busy|already/i);
  release();
  await first;
  assert.equal(engineCalls, 1);
  assert.deepEqual(posted.filter((message) => message.type === "answer"), [{ type: "answer", id: 1, text: "ONE" }]);
  await core.handle({ type: "request", id: 3, text: "z" });
  assert.equal(engineCalls, 2, "the next request is accepted once the first has been answered");
});

for (const [kind, message] of [
  ["an unknown type", { type: "bogus", id: 1, text: "x" }],
  ["no id", { type: "request", text: "x" }],
  ["an id that is not an integer", { type: "request", id: 1.5, text: "x" }],
  ["a text that is not a string", { type: "request", id: 1, text: 5 }],
  ["an extra field", { type: "request", id: 1, text: "x", extra: 1 }],
  ["not an object", "request"],
  ["a measurement message the shipped worker does not know", { type: "memory", id: 1 }],
]) {
  scenario(`worker core: a request message with ${kind} is refused (it throws, so the page sees a worker error), and the engine is not called`, async () => {
    let engineCalls = 0;
    const { core } = workerHarness(async () => () => {
      engineCalls += 1;
      return "x";
    });
    assert.throws(() => core.handle(message));
    await flush();
    assert.equal(engineCalls, 0);
  });
}

scenario("worker core with the measurement extension: timing fields are added to the answer and an extra message type is handed to the extension", async () => {
  const handled = [];
  const extension = {
    wrapCall: (call) => ({ value: call(), fields: { engineMs: 3 } }),
    handleOther: (message, post) => {
      if (message.type !== "memory") {
        return false;
      }
      handled.push(message);
      post({ type: "memory", id: message.id, bytes: 65536 });
      return true;
    },
  };
  const { core, posted } = workerHarness(async () => () => "ONE", extension);
  await core.handle({ type: "request", id: 1, text: "x" });
  assert.deepEqual(posted.at(-1), { type: "answer", id: 1, text: "ONE", engineMs: 3 });
  core.handle({ type: "memory", id: 2 });
  assert.equal(handled.length, 1);
  assert.deepEqual(posted.at(-1), { type: "memory", id: 2, bytes: 65536 });
  assert.throws(() => core.handle({ type: "other", id: 3 }), "an extension does not open the format any further");
});

scenario("the shipped cores name no measurement field, message or mark", async () => {
  for (const [name, text] of [["client core", clientText], ["worker core", workerText]]) {
    for (const forbidden of [/engineMs/, /memory/i, /__tt/, /data-draw-count/, /bridge-(loader|worker)-measure/, /\btt:/]) {
      assert.doesNotMatch(text, forbidden, `${name} must not contain ${forbidden}`);
    }
  }
});

// ---------------------------------------------------------------------------
// Loopback cases: both cores joined by an in-process stand-in for the browser's
// Worker (structured-clone copies, a task between the posts), the real loader,
// the real engine or the real trap, the real `call_bridge` and the real
// ViewerState.
// ---------------------------------------------------------------------------

function loopbackWorker(loadModule) {
  const worker = new FakeWorker();
  const deliver = (message) => queueMicrotask(() => worker.send(structuredClone(message)));
  const core = createWorkerCore({ createBridgeLoader, loadModule, post: deliver });
  worker.postMessage = (message) => {
    const copy = structuredClone(message);
    queueMicrotask(() => {
      try {
        core.handle(copy);
      } catch (error) {
        worker.fail(error.message);
      }
    });
  };
  return worker;
}

scenario("through both cores: a real WebAssembly trap in the worker is the shared error shape, one console line, one latch", async () => {
  viewer.resetViewer();
  consoleLines.length = 0;
  const trapModule = (await WebAssembly.instantiate(TRAP_MODULE)).instance;
  let trapNow = false;
  globalThis.timetravelBridge = createBridgeClient(() =>
    loopbackWorker(async () => (text) => (trapNow ? trapModule.exports.trap() : engine.handleRequest(text))),
  );

  const first = await press("120");
  assert.equal(first.status, "Grid updated.");
  assert.equal(first.grid, "192000");
  trapNow = true;
  const trapped = await press("121");
  assert.equal(trapped.status, TRAPPED_LINE);
  assert.equal(trapped.latched, "true");
  assert.equal(trapped.grid, "192000", "the previous grid is kept");
  assert.equal(consoleLines.length, 1);
  assert.match(consoleLines[0], /^TimeTravel: the engine call failed: RuntimeError: unreachable/);
  const again = await press("122");
  assert.equal(again.status, TRAPPED_LINE);
  assert.equal(consoleLines.length, 1, "no second console line");
});

scenario("through both cores: a failed start in the worker is the reload wording, one console line, one latch", async () => {
  viewer.resetViewer();
  consoleLines.length = 0;
  globalThis.timetravelBridge = createBridgeClient(() =>
    loopbackWorker(async () => {
      await WebAssembly.instantiate(NOT_A_MODULE);
      return () => "";
    }),
  );
  const started = await press("120");
  assert.equal(started.status, START_FAILED_LINE);
  assert.equal(started.latched, "true");
  assert.equal(consoleLines.length, 1);
  assert.match(consoleLines[0], /^TimeTravel: the engine could not start: the bridge module could not be loaded: /);
  assert.equal((await press("120")).status, START_FAILED_LINE);
  assert.equal(consoleLines.length, 1);
});

scenario("through both cores: an over-size answer fails that one request, keeps the previous grid, does not latch, and the next request works", async () => {
  viewer.resetViewer();
  consoleLines.length = 0;
  let oversize = false;
  globalThis.timetravelBridge = createBridgeClient(() =>
    loopbackWorker(async () => (text) => (oversize ? "x".repeat(8388609) : engine.handleRequest(text))),
  );
  const first = await press("120");
  assert.equal(first.grid, "192000");
  oversize = true;
  const failed = await press("121");
  assert.equal(failed.latched, "false", "an over-size answer is not a latch");
  assert.equal(failed.grid, "192000", "the previous grid is kept");
  assert.notEqual(failed.status, "Grid updated.");
  assert.notEqual(failed.status, TRAPPED_LINE, "not the reload wording");
  assert.deepEqual(consoleLines, [], "no console line: nothing latched");
  oversize = false;
  const recovered = await press("122");
  assert.equal(recovered.status, "Grid updated.");
  assert.equal(recovered.latched, "false");
});

scenario("through the client core: a worker error with the call in the worker is the shared error shape and one latch", async () => {
  viewer.resetViewer();
  consoleLines.length = 0;
  globalThis.timetravelBridge = createBridgeClient(() => {
    const worker = new FakeWorker();
    queueMicrotask(() => worker.send({ type: "ready" }));
    worker.onPost = () => queueMicrotask(() => worker.fail("boom"));
    return worker;
  });
  const failed = await press("120");
  assert.equal(failed.status, TRAPPED_LINE);
  assert.equal(failed.latched, "true");
  assert.equal(consoleLines.length, 1);
  assert.match(consoleLines[0], /^TimeTravel: the engine call failed: WorkerFailure: .*boom/);
  assert.equal((await press("120")).status, TRAPPED_LINE);
  assert.equal(consoleLines.length, 1, "no second console line");
});

scenario("through the client core: a worker error before the start settled is a failed start (reload wording, one latch)", async () => {
  viewer.resetViewer();
  consoleLines.length = 0;
  globalThis.timetravelBridge = createBridgeClient(() => {
    const worker = new FakeWorker();
    queueMicrotask(() => worker.fail("no module workers"));
    return worker;
  });
  const failed = await press("120");
  assert.equal(failed.status, START_FAILED_LINE);
  assert.equal(failed.latched, "true");
  assert.equal(consoleLines.length, 1);
  assert.match(consoleLines[0], /^TimeTravel: the engine could not start: WorkerFailure: .*no module workers/);
});

let failed = 0;
for (const { name, run } of scenarios) {
  try {
    await run();
    process.stdout.write(`ok   ${name}\n`);
  } catch (error) {
    failed += 1;
    process.stdout.write(`FAIL ${name}\n${error && error.stack ? error.stack : error}\n`);
  }
}
process.stdout.write(`wasm-guard-check: ${scenarios.length - failed} of ${scenarios.length} scenarios passed\n`);
process.exit(failed === 0 ? 0 : 1);
