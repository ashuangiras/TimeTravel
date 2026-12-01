// The real-trap and real-failed-start check for the viewer's bridge guard
// (NFR10.12, S25). Started by scripts/wasm-guard-check.sh:
//
//   node scripts/wasm-guard-check.mjs <guard-dir> <bridge-dir> <loader-core.js>
//
// <guard-dir>   the Node package of the viewer's test-only module
//               (crates/timetravel-viewer/src/guard_check.rs): the viewer's real
//               bridge guard and real ViewerState compiled for WebAssembly.
// <bridge-dir>  the Node package of the engine's real bridge module.
// <loader-core.js>  the page's loader logic (bridge-loader-core.js), the very
//               file the shipped page loads.
//
// Nothing here is simulated by a stub that throws. The trap is a real
// WebAssembly `unreachable` executed by a hand-assembled test-only module; the
// failed starts are bytes that are not a WebAssembly module and a valid module
// that lacks the required export. The module bytes live in this file only: they
// are not part of the shipped bridge or of dist/.
//
// Each scenario drives the real code path: the loader (createBridgeLoader) makes
// `globalThis.timetravelBridge`, the viewer's own `call_bridge` guard calls it
// and turns a failed start or a trap into BridgeAnswer values, and the real
// ViewerState latches the failure and returns the shared error shape.

import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import assert from "node:assert/strict";

const [guardDir, bridgeDir, loaderCore] = process.argv.slice(2);
if (!guardDir || !bridgeDir || !loaderCore) {
  process.stderr.write("usage: node scripts/wasm-guard-check.mjs <guard-dir> <bridge-dir> <loader-core.js>\n");
  process.exit(1);
}

// The loader's logic is plain ES module source with no imports. Loading it from
// its text (a data: URL) runs exactly the shipped file whatever Node's rules for
// a .js file's module type are.
const source = readFileSync(resolve(loaderCore), "utf8");
const { createBridgeLoader } = await import(`data:text/javascript;base64,${Buffer.from(source).toString("base64")}`);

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
  globalThis.timetravelBridge = createBridgeLoader(async () => (text) => {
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
  });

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
  globalThis.timetravelBridge = createBridgeLoader(async () => {
    loads += 1;
    await WebAssembly.instantiate(NOT_A_MODULE);
    return () => {
      handleCalls += 1;
      return "";
    };
  });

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
  globalThis.timetravelBridge = createBridgeLoader(async () => {
    const { instance } = await WebAssembly.instantiate(EMPTY_MODULE);
    return instance.exports.handleRequest;
  });

  const started = await press("120");
  assert.equal(started.status, START_FAILED_LINE);
  assert.equal(started.latched, "true");
  assert.equal(consoleLines.length, 1);
  assert.match(consoleLines[0], /the bridge module has no handleRequest function/);
});

scenario("a good start through the same loader gives the real engine's grid and writes nothing to the console", async () => {
  viewer.resetViewer();
  consoleLines.length = 0;
  globalThis.timetravelBridge = createBridgeLoader(async () => engine.handleRequest);

  assert.equal(await globalThis.timetravelBridge.whenReady(), null);
  const state = await press("120");
  assert.equal(state.status, "Grid updated.");
  assert.equal(state.latched, "false");
  assert.equal(state.grid, "192000");
  assert.deepEqual(consoleLines, []);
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
