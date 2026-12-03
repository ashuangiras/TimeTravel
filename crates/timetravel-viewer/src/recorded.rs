//! The page's recorded side (Bolt 8, U7; functional spec L1 to L3, D1, D3, M2,
//! M5; security design S1, S3, S6).
//!
//! Only built with the feature `recorded`. The pure parts, which the tests reach
//! natively: the embedded fixtures, the `RecordedSet` built once from them, and
//! the answer to one request (a hit is the stored outcome, encoded unchanged,
//! with the fixture's name beside it; a miss is `NoRecording` carrying the
//! request text). The page parts: the reading of the start-up flag the inline
//! script of `index-recorded.html` sets, the wait of one animation frame
//! (`call_recorded`) and the console lines. Nothing here calls the bridge object,
//! creates a worker or computes anything: a set that cannot be built is a state
//! in which every request is a miss, never a fall back to the engine.

use std::cell::OnceCell;
use std::rc::Rc;

use timetravel_contract::{
    ContractError, Outcome, RecordedSet, RecordedSetError, decode_request, encode_outcome,
};
use timetravel_viewer_core::{BridgeAnswer, RecordedAnswer, recorded_texts};
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;

/// One fixture file embedded by `build.rs`: the stem of its file name and its
/// text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmbeddedFixture {
    /// The file name without `.json`.
    pub stem: &'static str,
    /// The file's text.
    pub text: &'static str,
}

/// The files `build.rs` embedded: `fixtures/grid/` first, then `fixtures/viewer/`,
/// then the extra folder of a test build, each in file-name order.
const EMBEDDED: &[EmbeddedFixture] = include!(concat!(env!("OUT_DIR"), "/embedded.rs"));

/// Every embedded fixture, in the order of [`EMBEDDED`].
#[must_use]
pub fn embedded() -> Vec<EmbeddedFixture> {
    EMBEDDED.to_vec()
}

/// The set built at start-up, or the failure that left it empty (FS M5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loaded {
    /// The set every request is looked up in; empty when it could not be built.
    pub set: RecordedSet,
    /// Why the set could not be built; `None` when it was.
    pub failure: Option<RecordedSetError>,
}

/// Builds the set once from fixture texts. On a failure the page stays in
/// recorded mode with an empty set, so every request is a miss and nothing is
/// ever computed live (security design S3).
#[must_use]
pub fn load_set(texts: &[&str]) -> Loaded {
    match RecordedSet::new(texts) {
        Ok(set) => Loaded { set, failure: None },
        Err(failure) => Loaded {
            set: empty_set(),
            failure: Some(failure),
        },
    }
}

fn empty_set() -> RecordedSet {
    RecordedSet::new(&[]).unwrap_or_else(|_| unreachable!("an empty list always builds"))
}

/// The answer to one request text: a hit is the stored outcome encoded
/// unchanged and the fixture's name; anything else, including a request that
/// does not decode or lists more than 64 division entries, is `NoRecording`
/// carrying the request text (FS L1, L3).
#[must_use]
pub fn answer_for(set: &RecordedSet, request_text: &str) -> RecordedAnswer {
    let found = decode_request(request_text.as_bytes())
        .ok()
        .and_then(|request| set.lookup(&request).cloned());
    match found {
        Some(example) => {
            // The example holds an `Outcome`; the encoder takes the matching `Result`.
            let outcome: Result<_, ContractError> = match example.expected {
                Outcome::GridResult(result) => Ok(result),
                Outcome::Error(error) => Err(error),
            };
            RecordedAnswer {
                answer: BridgeAnswer::Document(encode_outcome(&outcome)),
                source: Some(example.name),
            }
        }
        None => RecordedAnswer {
            answer: BridgeAnswer::NoRecording(request_text.to_owned()),
            source: None,
        },
    }
}

thread_local! {
    /// The set, built the first time it is asked for and never again (FS M5).
    static LOADED: OnceCell<Rc<Loaded>> = const { OnceCell::new() };
}

/// The set built from the embedded fixtures, built once.
#[must_use]
pub fn loaded() -> Rc<Loaded> {
    LOADED.with(|cell| {
        cell.get_or_init(|| {
            let embedded = embedded();
            let texts: Vec<&str> = embedded.iter().map(|fixture| fixture.text).collect();
            Rc::new(load_set(&texts))
        })
        .clone()
    })
}

/// Whether the page is in recorded mode (FS M2): the inline classic script of
/// `index-recorded.html` set `globalThis.timetravelRecorded` to `true` because
/// the address carried a `recorded` parameter. Read once by the viewer; nothing
/// else decides the mode. Any other value, or none, is live mode.
#[must_use]
pub fn is_recorded_mode() -> bool {
    js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str("timetravelRecorded"))
        .is_ok_and(|flag| flag.as_bool() == Some(true))
}

/// Waits for the next animation frame (FS D1).
async fn next_frame() {
    let promise = js_sys::Promise::new(&mut |resolve, _reject| {
        match web_sys::window() {
            Some(window) => {
                let _ = window.request_animation_frame(&resolve);
            }
            None => {
                let _ = resolve.call0(&JsValue::NULL);
            }
        };
    });
    let _ = JsFuture::from(promise).await;
}

/// The page's call for one request in recorded mode (FS D1, L1): it does not call
/// the bridge. It waits for the next animation frame and then answers from the
/// set, with the stored result or with `NoRecording`.
pub async fn call_recorded(request_text: &str) -> RecordedAnswer {
    next_frame().await;
    answer_for(&loaded().set, request_text)
}

/// Writes the console line of an applied miss (FS D3): the exact request text,
/// as a plain string, on `console.info`. Not drawn, not announced.
pub fn log_miss(request_text: &str) {
    web_sys::console::info_1(&JsValue::from_str(&recorded_texts::console_line(
        request_text,
    )));
}

/// Writes the start-up line of a set that could not be built (FS M5): the same
/// text as the alert, on `console.error`.
pub fn log_startup_failure(failure: &RecordedSetError) {
    web_sys::console::error_1(&JsValue::from_str(&recorded_texts::startup_failure(
        failure.kind,
        &failure.names,
    )));
}
