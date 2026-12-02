// The measurement build's worker (SC8, LC42, PD10). It is bridge-worker.js with
// an extension table for the worker core, and it is loaded only by
// bridge-loader-measure.js, so the shipped worker and the shipped worker core
// name none of what is added here:
//
//   `engineMs`: the time `performance.now()` shows around the engine call, added
//   to the `answer` message. It is a second figure beside the page's combined
//   round trip; the native engine time stays a separate baseline and is never
//   subtracted from either (NFR3.2).
//
//   `memory`: a request `{ type: "memory", id }` is answered with
//   `{ type: "memory", id, bytes }`, the byte length of the bridge module's
//   linear memory, read here, because only the worker can see it. The same read
//   is `globalThis.__ttBridgeMemoryBytes()` inside the worker.

import { createBridgeLoader } from "./bridge-loader-core.js";
import { createWorkerCore } from "./bridge-worker-core.js";

let bridgeMemory = null;

globalThis.__ttBridgeMemoryBytes = () => (bridgeMemory === null ? 0 : bridgeMemory.buffer.byteLength);

const core = createWorkerCore({
  createBridgeLoader,
  loadModule: async () => {
    const bridge = await import("./bridge/timetravel_bridge.js");
    const exports = await bridge.default({ module_or_path: new URL("./bridge/timetravel_bridge_bg.wasm", import.meta.url) });
    bridgeMemory = exports.memory;
    return bridge.handleRequest;
  },
  post: (message) => self.postMessage(message),
  extension: {
    wrapCall(call) {
      const started = performance.now();
      const value = call();
      return { value, fields: { engineMs: performance.now() - started } };
    },
    handleOther(message, post) {
      if (message.type === "memory" && Number.isInteger(message.id)) {
        post({ type: "memory", id: message.id, bytes: globalThis.__ttBridgeMemoryBytes() });
        return true;
      }
      return false;
    },
  },
});

self.addEventListener("message", (event) => {
  core.handle(event.data);
});
