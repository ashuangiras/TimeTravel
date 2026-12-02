// The page's side of the bridge: the engine's WebAssembly module, built and
// shipped SEPARATELY from the viewer's own module (NFR10.12) and now run in a
// module Web Worker (bridge-worker.js), so that the engine call does not block
// the page. A trap inside the engine is still a JavaScript exception the guard
// can catch: it is caught in the worker (bridge-loader-core.js) and reported.
//
// It puts one global object on the page, `timetravelBridge`, made by
// createBridgeClient (bridge-client-core.js, where its two members are
// described): whenReady() and handleRequest(text), which now returns a promise
// of the answer text. The page makes no other network request than for its own
// build files. A check can replace either member to simulate a failed start or
// a trap.

import { createBridgeClient } from "./bridge-client-core.js";

globalThis.timetravelBridge = createBridgeClient(
  () => new Worker(new URL("./bridge-worker.js", import.meta.url), { type: "module" }),
);
