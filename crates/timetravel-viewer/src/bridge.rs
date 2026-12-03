//! The JavaScript side of the bridge call (NFR10.12).
//!
//! The bridge is its **own WebAssembly module**, built separately and run in a
//! module Web Worker (`bridge-worker.js`), so that the engine call does not
//! block the page. The page's small script `bridge-loader.js` creates the worker
//! and puts one global object, `timetravelBridge`, on the page, made by the
//! client core `bridge-client-core.js` (the cores are also run by a test: see
//! `scripts/wasm-guard-check.mjs`). It has two members:
//!
//! - `whenReady()`: a promise that settles with `null` once the module has
//!   started, or with text saying why it could not. It rejects only if the worker
//!   itself failed before the start settled.
//! - `handleRequest(text)`: the bridge's one text entry, now **a promise** of the
//!   answer text. It rejects with an error whose `name` says why: `RuntimeError`
//!   for a trapped call, `AnswerTooLarge` for an answer over the cap (a failure
//!   of that one request only), or another name for a failure of the worker.
//!
//! Both are imported with `catch`, so a JavaScript exception, including the
//! `RuntimeError` a trapped WebAssembly call throws, comes back here as a value.
//! That is the **guard**: a failed start or a trapped call becomes a
//! [`BridgeAnswer`] and the session turns it into the shared `internal-failure`
//! error. The page's own module cannot catch a trap inside itself; the bridge is
//! a separate module so that it can catch this one.
//!
//! The global object is the replaceable seam in the browser: a check can put a
//! stub on it (one that fails to start, or throws, or returns text rather than a
//! promise) without any switch in the shipped code.

use timetravel_viewer_core::BridgeAnswer;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

/// The name the client core gives the rejection for an answer over the cap.
const ANSWER_TOO_LARGE: &str = "AnswerTooLarge";

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = timetravelBridge, js_name = whenReady, catch)]
    fn when_ready() -> Result<js_sys::Promise, JsValue>;

    // A promise in the shipped page; a check's stub may return the text itself,
    // which `Promise::resolve` accepts the same way.
    #[wasm_bindgen(js_namespace = timetravelBridge, js_name = handleRequest, catch)]
    fn handle_request(text: &str) -> Result<JsValue, JsValue>;
}

/// A text field of a JavaScript failure (`name` or `message`).
fn read_text(value: &JsValue, name: &str) -> Option<String> {
    js_sys::Reflect::get(value, &JsValue::from_str(name))
        .ok()
        .and_then(|field| field.as_string())
}

/// A short description of a JavaScript failure for the console.
fn describe(value: &JsValue) -> String {
    match (read_text(value, "name"), read_text(value, "message")) {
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

/// Waits for the recorded page's loader (U7, plain address only): the inline
/// start-up script of `index-recorded.html` loads `bridge-loader.js` a moment
/// after the page's first scripts and exports `timetravelBridgeReady`, a promise
/// that settles when the loader has created the bridge client. The first live
/// request waits for it; a loader that could not be loaded is a failed start.
/// `None` when the global is absent (the shipped page has none) or settled well.
#[cfg(feature = "recorded")]
async fn loader_failure() -> Option<String> {
    let ready = js_sys::Reflect::get(
        &js_sys::global(),
        &JsValue::from_str("timetravelBridgeReady"),
    )
    .ok()?;
    if ready.is_undefined() || ready.is_null() {
        return None;
    }
    JsFuture::from(js_sys::Promise::resolve(&ready))
        .await
        .err()
        .map(|error| describe(&error))
}

/// Sends one request text through the bridge and gives back what came of it.
///
/// The call is awaited as a promise: it settles with the answer text, or rejects
/// with an error whose `name` says what happened. `AnswerTooLarge` is a failure
/// of this one request ([`BridgeAnswer::TooLarge`], never a latch); every other
/// rejection (a trap, or a failure of the worker) is [`BridgeAnswer::Trapped`].
pub async fn call_bridge(text: &str) -> BridgeAnswer {
    #[cfg(feature = "recorded")]
    if let Some(detail) = loader_failure().await {
        return BridgeAnswer::StartFailed(detail);
    }
    if let Some(detail) = start_failure().await {
        return BridgeAnswer::StartFailed(detail);
    }
    // The moment the request is posted to the worker (measurement build only).
    #[cfg(feature = "measure")]
    crate::measure::mark("tt:request-sent", &[]);
    let pending = match handle_request(text) {
        Ok(value) => js_sys::Promise::resolve(&value),
        Err(error) => return BridgeAnswer::Trapped(describe(&error)),
    };
    match JsFuture::from(pending).await {
        Ok(value) => match value.as_string() {
            Some(document) => BridgeAnswer::Document(document),
            None => BridgeAnswer::Trapped(
                "the bridge answered with something other than text".to_owned(),
            ),
        },
        Err(error) if read_text(&error, "name").as_deref() == Some(ANSWER_TOO_LARGE) => {
            BridgeAnswer::TooLarge(describe(&error))
        }
        Err(error) => BridgeAnswer::Trapped(describe(&error)),
    }
}

/// Writes the guard's detail to the browser console. This is the only console
/// output the viewer makes, and it is made only for a failed start or a
/// trapped call.
pub fn log_bridge_failure(detail: &str) {
    web_sys::console::error_1(&JsValue::from_str(detail));
}
