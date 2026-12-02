//! The measurement layer of the page (SC8, LC42, PD10), compiled only with the
//! `measure` feature, which is off by default, so the shipped viewer contains
//! none of the names here. `scripts/check.sh` searches the shipped output for
//! each of them and proves each is present in the measurement build.
//!
//! What it adds:
//!
//! - the draw count, a read-only attribute on the timeline element (the number of
//!   completed grid draws) that the frame-rate script and the viewer checks wait
//!   on;
//! - the performance marks the figures are taken from (PD, "How each figure is
//!   measured"): `tt:request-wanted` (the planner has decided a window or row
//!   fetch is needed), `tt:request-sent` (taken in `bridge.rs`, the moment the
//!   request is posted to the worker), `tt:response-received` (detail: the
//!   response's UTF-8 bytes and the worker's `engineMs`), `tt:parsed` (detail: the
//!   bytes and the position count), `tt:applied`, `tt:first-draw` (the first
//!   frame drawn after `tt:applied`), `tt:draw-start` and `tt:draw-end`; the
//!   page shim adds `tt:worker-created` and `tt:worker-ready` in
//!   `bridge-loader-measure.js`;
//! - the hook `window.__ttMeasure`: `setView(originFrames, spanFrames)`, a
//!   measurement-only write of the exact view in whole frames; `view()`, a read of
//!   the view; and `memory()`, an asynchronous read of the viewer module's
//!   linear memory, the bridge module's (asked of the worker through
//!   `__ttBridgeMemoryBytes`), the number of tiles held and whether a tile is
//!   pinned. A memory read is made between runs, never during a gesture (PD10).
//!
//! Nothing here changes what the viewer does: every function reads the state or
//! writes a mark.

use std::cell::RefCell;
use std::collections::HashMap;

use leptos::prelude::*;
use timetravel_viewer_core::{BridgeAnswer, Ratio, RequestKind, ViewerState};
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use wasm_bindgen::closure::Closure;
use wasm_bindgen_futures::{JsFuture, future_to_promise};
use web_sys::HtmlCanvasElement;

use crate::scheduler::Scheduler;

/// What the marks need between one task and the next.
#[derive(Default)]
struct Track {
    /// The kind of each request in the worker, by the gate's id.
    kinds: HashMap<u64, &'static str>,
    /// The response bytes of each answer between its receipt and its apply.
    bytes: HashMap<u64, usize>,
    /// A window or row fetch has been wanted and has not yet been applied.
    wanted_open: bool,
    /// `tt:applied` was marked and no frame has been drawn since.
    first_draw_pending: bool,
}

thread_local! {
    static TRACK: RefCell<Track> = RefCell::new(Track::default());
}

/// The word for a request's kind in a mark's detail.
const fn kind_name(kind: RequestKind) -> &'static str {
    match kind {
        RequestKind::Member => "membership",
        RequestKind::Window => "window",
        RequestKind::Row => "row",
        RequestKind::Update => "update",
    }
}

/// Whether a request of this kind is a window or row fetch (what the planner
/// wants; an Update and a membership query are the session's).
const fn is_fetch(kind: RequestKind) -> bool {
    matches!(kind, RequestKind::Window | RequestKind::Row)
}

/// Writes `performance.mark(name, { detail })`. `detail` is a list of numbers
/// and words. A page with no `performance` object writes nothing.
pub fn mark(name: &str, detail: &[(&str, JsValue)]) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Ok(performance) = js_sys::Reflect::get(&window, &JsValue::from_str("performance")) else {
        return;
    };
    let Ok(mark) = js_sys::Reflect::get(&performance, &JsValue::from_str("mark")) else {
        return;
    };
    let Some(mark) = mark.dyn_ref::<js_sys::Function>() else {
        return;
    };
    let fields = js_sys::Object::new();
    for (key, value) in detail {
        js_sys::Reflect::set(&fields, &JsValue::from_str(key), value).ok();
    }
    let options = js_sys::Object::new();
    js_sys::Reflect::set(&options, &JsValue::from_str("detail"), &fields).ok();
    mark.call2(&performance, &JsValue::from_str(name), &options)
        .ok();
}

/// A count as a JavaScript number (response sizes and counts are far below
/// 2^53, so the conversion is exact).
#[allow(clippy::cast_precision_loss)]
fn number(value: usize) -> JsValue {
    JsValue::from_f64(value as f64)
}

/// A request id as a JavaScript number.
#[allow(clippy::cast_precision_loss)]
fn id_number(id: u64) -> JsValue {
    JsValue::from_f64(id as f64)
}

/// The request waits for the worker's answer: remembers its kind for the marks
/// of its answer. (`tt:request-sent` itself is marked in `bridge.rs`, at the
/// moment the request is posted.)
pub fn sent(id: u64, kind: RequestKind) {
    TRACK.with_borrow_mut(|track| {
        track.kinds.insert(id, kind_name(kind));
    });
}

fn kind_of(track: &Track, id: u64) -> JsValue {
    JsValue::from_str(track.kinds.get(&id).copied().unwrap_or("unknown"))
}

/// The engine call's duration inside the worker, which the measurement shim
/// leaves in `__ttEngineMs` when the answer message arrives.
fn engine_ms() -> JsValue {
    js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str("__ttEngineMs"))
        .ok()
        .filter(|value| value.as_f64().is_some())
        .unwrap_or(JsValue::NULL)
}

/// The answer arrived (`tt:response-received`). Marked first, before the
/// session is told, so the mark is as close to the arrival as the page can
/// make it.
pub fn received(id: u64, answer: &BridgeAnswer) {
    let (bytes, outcome) = match answer {
        BridgeAnswer::Document(text) => (text.len(), "document"),
        BridgeAnswer::TooLarge(_) => (0, "too-large"),
        BridgeAnswer::Trapped(_) => (0, "trap"),
        BridgeAnswer::StartFailed(_) => (0, "start-failed"),
    };
    let kind = TRACK.with_borrow_mut(|track| {
        track.bytes.insert(id, bytes);
        kind_of(track, id)
    });
    mark(
        "tt:response-received",
        &[
            ("id", id_number(id)),
            ("kind", kind),
            ("bytes", number(bytes)),
            ("engineMs", engine_ms()),
            ("outcome", JsValue::from_str(outcome)),
        ],
    );
}

/// The answer was superseded or discarded: nothing more is marked for it.
pub fn discarded(id: u64) {
    TRACK.with_borrow_mut(|track| {
        track.kinds.remove(&id);
        track.bytes.remove(&id);
    });
}

/// The live answer was parsed (`tt:parsed`); `positions` is the count in the
/// parsed result, none when it parsed to an error.
pub fn parsed(id: u64, positions: Option<usize>) {
    let (kind, bytes) = TRACK.with_borrow(|track| {
        (
            kind_of(track, id),
            track.bytes.get(&id).copied().unwrap_or(0),
        )
    });
    mark(
        "tt:parsed",
        &[
            ("id", id_number(id)),
            ("kind", kind),
            ("bytes", number(bytes)),
            ("positions", positions.map_or(JsValue::NULL, number)),
        ],
    );
}

/// Whether a window or row fetch waits for the worker or is in it.
fn fetch_outstanding(state: &ViewerState) -> bool {
    let gate = state.session().gate();
    gate.waiting_kind().is_some_and(is_fetch)
        || gate
            .in_worker()
            .is_some_and(|running| is_fetch(running.kind) && !running.superseded)
}

/// The planner has run: a window or row fetch that waits or runs and was not
/// wanted before is `tt:request-wanted`. Called before the waiting request is
/// sent, so a request the worker takes at once is still seen waiting.
pub fn planned(state: &ViewerState) {
    if !fetch_outstanding(state) {
        return;
    }
    let first = TRACK.with_borrow_mut(|track| !std::mem::replace(&mut track.wanted_open, true));
    if first {
        let gate = state.session().gate();
        let kind = gate
            .waiting_kind()
            .or_else(|| gate.in_worker().map(|running| running.kind))
            .map_or("unknown", kind_name);
        mark("tt:request-wanted", &[("kind", JsValue::from_str(kind))]);
    }
}

/// The result was stored and the planner has run (`tt:applied`). The wait ends
/// when nothing is wanted any more; the next draw is the first after it.
pub fn applied(id: u64, state: &ViewerState) {
    let outstanding = fetch_outstanding(state);
    let kind = TRACK.with_borrow_mut(|track| {
        let kind = kind_of(track, id);
        track.kinds.remove(&id);
        track.bytes.remove(&id);
        track.first_draw_pending = true;
        if !outstanding {
            track.wanted_open = false;
        }
        kind
    });
    mark(
        "tt:applied",
        &[
            ("id", id_number(id)),
            ("kind", kind),
            ("outstanding", JsValue::from_bool(outstanding)),
        ],
    );
}

/// A draw starts (`tt:draw-start`).
pub fn draw_start() {
    mark("tt:draw-start", &[]);
}

/// A draw ended (`tt:draw-end`); the first one after `tt:applied` also marks
/// `tt:first-draw`.
pub fn draw_end() {
    mark("tt:draw-end", &[]);
    if TRACK.with_borrow_mut(|track| std::mem::take(&mut track.first_draw_pending)) {
        mark("tt:first-draw", &[]);
    }
}

/// The byte length of the viewer module's own linear memory.
fn viewer_linear_bytes() -> f64 {
    let memory = wasm_bindgen::memory().unchecked_into::<js_sys::WebAssembly::Memory>();
    memory
        .buffer()
        .dyn_into::<js_sys::ArrayBuffer>()
        .map_or(0.0, |buffer| f64::from(buffer.byte_length()))
}

/// The bridge module's linear memory, asked of the worker through the
/// measurement shim's `__ttBridgeMemoryBytes()`; null when the worker does not
/// answer.
async fn bridge_linear_bytes() -> JsValue {
    let global = js_sys::global();
    let Ok(read) = js_sys::Reflect::get(&global, &JsValue::from_str("__ttBridgeMemoryBytes"))
    else {
        return JsValue::NULL;
    };
    let Some(read) = read.dyn_ref::<js_sys::Function>() else {
        return JsValue::NULL;
    };
    let Ok(promise) = read.call0(&JsValue::NULL) else {
        return JsValue::NULL;
    };
    JsFuture::from(js_sys::Promise::resolve(&promise))
        .await
        .unwrap_or(JsValue::NULL)
}

/// Installs the measurement hook on the page (the test-and-measurement build
/// only, NFR4.4): `__ttMeasure.setView(originFrames, spanFrames)` sets the
/// exact view in whole frames, clamped like any change (T5), so a check can
/// reach the exact 225-frame view of scenario 28 without pointer arithmetic.
/// Returns whether the view changed. `view()` reads the view and `memory()` the
/// memory figures.
pub fn install_hook(state: RwSignal<ViewerState>, scheduler: Scheduler) {
    let set_view = Closure::<dyn Fn(f64, f64) -> bool>::new(move |origin: f64, span: f64| {
        let whole = |value: f64| value.is_finite() && value.fract() == 0.0;
        if !whole(origin) || !whole(span) {
            return false;
        }
        let changed = state
            .try_update(|view| {
                view.set_view(
                    Ratio::from_int(origin as i128),
                    Ratio::from_int(span as i128),
                )
            })
            .unwrap_or(false);
        if changed {
            scheduler.request_plan();
        }
        changed
    });
    let hook = js_sys::Object::new();
    js_sys::Reflect::set(&hook, &JsValue::from_str("setView"), set_view.as_ref()).ok();
    set_view.forget();
    let read_view = Closure::<dyn Fn() -> String>::new(move || {
        state.with_untracked(|view| {
            view.viewport().map_or_else(
                || "null".to_owned(),
                |view| {
                    let bar = view.scrollbar();
                    format!(
                        r#"{{"origin":"{}","span":"{}","track":{},"thumbStart":{},"thumbWidth":{},"atFloor":{}}}"#,
                        view.origin(),
                        view.visible_span(),
                        view.track_width(),
                        bar.thumb_start,
                        bar.thumb_width,
                        view.at_floor()
                    )
                },
            )
        })
    });
    js_sys::Reflect::set(&hook, &JsValue::from_str("view"), read_view.as_ref()).ok();
    read_view.forget();
    // memory() returns a promise: the bridge's figure comes from the worker.
    // `tileCount` counts every tile held, the pinned selection tile included,
    // and `pinned` says whether one is held.
    let read_memory = Closure::<dyn Fn() -> js_sys::Promise>::new(move || {
        future_to_promise(async move {
            let (tiles, pinned) = state.with_untracked(|view| {
                let store = view.session().tiles();
                let pinned = store.pinned().is_some();
                (store.len() + usize::from(pinned), pinned)
            });
            let bridge = bridge_linear_bytes().await;
            let figures = js_sys::Object::new();
            let set = |key: &str, value: &JsValue| {
                js_sys::Reflect::set(&figures, &JsValue::from_str(key), value).ok();
            };
            set(
                "viewerLinearBytes",
                &JsValue::from_f64(viewer_linear_bytes()),
            );
            set("bridgeLinearBytes", &bridge);
            set("tileCount", &number(tiles));
            set("pinned", &JsValue::from_bool(pinned));
            Ok(figures.into())
        })
    });
    js_sys::Reflect::set(&hook, &JsValue::from_str("memory"), read_memory.as_ref()).ok();
    read_memory.forget();
    if let Some(window) = web_sys::window() {
        js_sys::Reflect::set(&window, &JsValue::from_str("__ttMeasure"), &hook).ok();
    }
}

/// Records one more completed draw on the timeline element.
pub fn mark_draw_complete(canvas: &HtmlCanvasElement) {
    let count = canvas
        .get_attribute("data-draw-count")
        .and_then(|text| text.parse::<u64>().ok())
        .unwrap_or(0)
        + 1;
    canvas
        .set_attribute("data-draw-count", &count.to_string())
        .ok();
}
