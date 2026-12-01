//! The JavaScript side of the bridge call (NFR10.12).
//!
//! The bridge is its **own WebAssembly module**, built separately and loaded by
//! the small loader `bridge-loader.js` that the page includes (its logic is in
//! `bridge-loader-core.js`, which a test also runs: see
//! `scripts/wasm-guard-check.mjs`). The loader puts
//! one global object, `timetravelBridge`, on the page with two members:
//!
//! - `whenReady()`: a promise that settles with `null` once the module has
//!   started, or with text saying why it could not. It never rejects, so a
//!   failed load writes nothing to the console by itself.
//! - `handleRequest(text)`: the bridge's one text entry.
//!
//! Both are imported with `catch`, so a JavaScript exception, including the
//! `RuntimeError` a trapped WebAssembly call throws, comes back here as a value.
//! That is the **guard**: a failed start or a trapped call becomes a
//! [`BridgeAnswer`] and the session turns it into the shared `internal-failure`
//! error. The page's own module cannot catch a trap inside itself; the bridge is
//! a separate module so that it can catch this one.
//!
//! The global object is the replaceable seam in the browser: a check can put a
//! stub on it (one that fails to start, or throws) without any switch in the
//! shipped code.

use timetravel_viewer_core::BridgeAnswer;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = timetravelBridge, js_name = whenReady, catch)]
    fn when_ready() -> Result<js_sys::Promise, JsValue>;

    #[wasm_bindgen(js_namespace = timetravelBridge, js_name = handleRequest, catch)]
    fn handle_request(text: &str) -> Result<String, JsValue>;
}

/// A short description of a JavaScript failure for the console.
fn describe(value: &JsValue) -> String {
    let read = |name: &str| {
        js_sys::Reflect::get(value, &JsValue::from_str(name))
            .ok()
            .and_then(|field| field.as_string())
    };
    match (read("name"), read("message")) {
        (Some(name), Some(message)) => format!("{name}: {message}"),
        (None, Some(message)) => message,
        _ => value
            .as_string()
            .unwrap_or_else(|| "an unknown JavaScript failure".to_owned()),
    }
}

/// Waits for the bridge module to start. `Some(detail)` if it did not.
async fn start_failure() -> Option<String> {
    let promise = match when_ready() {
        Ok(promise) => promise,
        Err(error) => return Some(describe(&error)),
    };
    match JsFuture::from(promise).await {
        Ok(settled) if settled.is_null() || settled.is_undefined() => None,
        Ok(settled) => Some(
            settled
                .as_string()
                .unwrap_or_else(|| "the bridge module did not start".to_owned()),
        ),
        Err(error) => Some(describe(&error)),
    }
}

/// Sends one request text through the bridge and gives back what came of it.
pub async fn call_bridge(text: &str) -> BridgeAnswer {
    if let Some(detail) = start_failure().await {
        return BridgeAnswer::StartFailed(detail);
    }
    match handle_request(text) {
        Ok(document) => BridgeAnswer::Document(document),
        Err(error) => BridgeAnswer::Trapped(describe(&error)),
    }
}

/// Writes the guard's detail to the browser console. This is the only console
/// output the viewer makes, and it is made only for a failed start or a
/// trapped call.
pub fn log_bridge_failure(detail: &str) {
    web_sys::console::error_1(&JsValue::from_str(detail));
}
