// The loader for the bridge: the engine's WebAssembly module, which is built
// and shipped SEPARATELY from the viewer's own module (NFR10.12), so that a
// trap inside it is a JavaScript exception the viewer can catch.
//
// It puts one global object on the page, `timetravelBridge`, made by
// createBridgeLoader (bridge-loader-core.js, where its two members are
// described): whenReady() and handleRequest(text). The page makes no other
// network request than for its own build files. A check can replace either
// member to simulate a failed start or a trap.

import { createBridgeLoader } from "./bridge-loader-core.js";

globalThis.timetravelBridge = createBridgeLoader(async () => {
  const bridge = await import("./bridge/timetravel_bridge.js");
  await bridge.default({ module_or_path: new URL("./bridge/timetravel_bridge_bg.wasm", import.meta.url) });
  return bridge.handleRequest;
});
