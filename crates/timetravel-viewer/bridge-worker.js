// The module worker that runs the engine (PD1, LC40). It is the only file with
// static imports: the loader logic (bridge-loader-core.js, which owns the trap
// guard and the start-failure text) and the message handler
// (bridge-worker-core.js, which owns the answer cap). The bridge module is
// loaded by a dynamic import, as the page did before the worker; it is a
// `--target web` ES module that uses `import.meta.url`, which is why this must
// be a module worker and not a classic one.
//
// The worker has no network code of its own: it reads the local bridge module
// and nothing else, and it talks to the page only through the closed message
// format described in bridge-client-core.js.

import { createBridgeLoader } from "./bridge-loader-core.js";
import { createWorkerCore } from "./bridge-worker-core.js";

const core = createWorkerCore({
  createBridgeLoader,
  loadModule: async () => {
    const bridge = await import("./bridge/timetravel_bridge.js");
    await bridge.default({ module_or_path: new URL("./bridge/timetravel_bridge_bg.wasm", import.meta.url) });
    return bridge.handleRequest;
  },
  post: (message) => self.postMessage(message),
});

// A message the core refuses makes it throw, and an exception here reaches the
// page as the worker's `error` event, which the client core treats as a worker
// failure.
self.addEventListener("message", (event) => {
  core.handle(event.data);
});
