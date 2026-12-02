// The measurement build's page shim (SC8, LC42, PD10). It is bridge-loader.js
// with three additions, and it is loaded only by index-measure.html, so the
// shipped bridge-loader.js and the shipped cores name none of them:
//
//   the marks `tt:worker-created` (just before the worker is created) and
//   `tt:worker-ready` (the worker's `ready` message, which follows the download
//   and the start of the bridge module);
//
//   `engineMs`: the worker measures the engine call and sends the figure in the
//   `answer` message. The client core keeps it open through its extension table;
//   it is left in `globalThis.__ttEngineMs` for the page's own mark
//   `tt:response-received` to read (the answer's promise is settled in a
//   microtask after this runs, and only one call is in the worker);
//
//   `__ttBridgeMemoryBytes()`: a promise of the byte length of the BRIDGE
//   module's linear memory, read inside the worker (the page cannot see it) by a
//   `memory` message. It is asked for between runs, never during a gesture.

import { createBridgeClient } from "./bridge-client-core.js";

let worker = null;
let lastMemoryId = 0;
const waitingForMemory = new Map();

const extension = {
  fields: { answer: ["engineMs"], memory: ["id", "bytes"] },
  onMessage(message) {
    if (message.type === "ready") {
      performance.mark("tt:worker-ready");
    } else if (message.type === "answer") {
      globalThis.__ttEngineMs = message.engineMs;
    } else if (message.type === "memory") {
      const waiting = waitingForMemory.get(message.id);
      if (waiting !== undefined) {
        waitingForMemory.delete(message.id);
        waiting.resolve(message.bytes);
      }
    }
  },
};

globalThis.timetravelBridge = createBridgeClient(() => {
  performance.mark("tt:worker-created");
  worker = new Worker(new URL("./bridge-worker-measure.js", import.meta.url), { type: "module" });
  return worker;
}, extension);

globalThis.__ttBridgeMemoryBytes = () =>
  new Promise((resolve, reject) => {
    if (worker === null) {
      reject(new Error("the bridge worker does not exist"));
      return;
    }
    lastMemoryId += 1;
    const id = lastMemoryId;
    const timer = setTimeout(() => {
      waitingForMemory.delete(id);
      reject(new Error("the bridge worker did not answer the memory read"));
    }, 5000);
    waitingForMemory.set(id, {
      resolve: (bytes) => {
        clearTimeout(timer);
        resolve(bytes);
      },
    });
    try {
      worker.postMessage({ type: "memory", id });
    } catch (error) {
      clearTimeout(timer);
      waitingForMemory.delete(id);
      reject(error);
    }
  });
