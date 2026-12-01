// The loader's logic, with no side effects, so that the same code the page runs
// can also be run by a test (scripts/wasm-guard-check.mjs). The page's own
// script, bridge-loader.js, passes it the real module and installs the result.
//
// createBridgeLoader(loadModule) returns the object the page keeps as
// `timetravelBridge`:
//
//   whenReady()          a promise that always settles with `null` once the
//                        module has started, or with text saying why it could
//                        not. It never rejects, so a failed load writes nothing
//                        to the console by itself: the viewer's guard decides
//                        what to report.
//   handleRequest(text)  the bridge's one text entry, one request text in and
//                        one outcome text out. It throws if the module is not
//                        started, and a trapped call throws a RuntimeError.
//
// `loadModule` is an async function that loads the module and returns its
// handleRequest function. Anything it throws, or a result that is not a
// function, is a failed start.

export function createBridgeLoader(loadModule) {
  const state = { entry: null, started: null };

  state.started = Promise.resolve()
    .then(loadModule)
    .then((entry) => {
      if (typeof entry !== "function") {
        throw new Error("the bridge module has no handleRequest function");
      }
      state.entry = entry;
      return null;
    })
    .catch((error) => `the bridge module could not be loaded: ${error && error.message ? error.message : error}`);

  return {
    whenReady() {
      return state.started;
    },
    handleRequest(text) {
      if (state.entry === null) {
        throw new Error("the bridge module is not started");
      }
      return state.entry(text);
    },
  };
}
