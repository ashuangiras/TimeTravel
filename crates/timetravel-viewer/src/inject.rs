//! The measurement build's test injection (LC56, PD "How the injection reaches
//! the lifecycle"), compiled only with the `measure` feature, so the shipped
//! viewer contains none of the names here (`scripts/check.sh` proves it).
//!
//! `window.__ttInject` lets the Chrome checks drive the real request lifecycle
//! of a plain window request (kind `Window` and not the pinned selection tile's
//! fetch):
//!
//! - `delayWindows(ms)`: after the real worker call returns, the answer is held
//!   back `ms` before the session is told (`tt:inject-held`, `tt:inject-released`
//!   with stage "deliver"); the worker has finished but the session still sees the
//!   request in flight, so the waiting slot stays occupied;
//! - `holdApplied(ms)`: the answer is received and parsed as usual and its apply
//!   task is postponed `ms` (the same two marks with stage "apply");
//! - `failNextWindow()`: the real worker is asked the one fixed refused request
//!   (`measure_logic::REFUSED_FIXTURE`) and the engine's own refusal is reported
//!   under the original request's id; only that request fails, nothing traps and
//!   nothing latches;
//! - `clear()` disarms every arm; `count()` is the number of arms made plus arms
//!   consumed since the page loaded and is never reset.
//!
//! Each arm is one-shot and consumed only by the next eligible plain window
//! request. The request's id and the session's stale-response checks are exactly
//! the shipped ones: the injection changes only when, and with what answer,
//! `received` is called.
//!
//! Every name is set by string, so each survives into the built output as a
//! string literal (the shipped-output check searches for them).

use std::cell::RefCell;
use std::time::Duration;

use timetravel_viewer_core::{BridgeAnswer, Outgoing};
use wasm_bindgen::JsValue;
use wasm_bindgen::closure::Closure;
use wasm_bindgen_futures::JsFuture;

use crate::bridge;
use crate::measure::{id_number, mark};
use crate::measure_logic::{Arms, REFUSED_FIXTURE, eligible};

thread_local! {
    static ARMS: RefCell<Arms> = RefCell::new(Arms::default());
}

/// Waits `ms` milliseconds on the page's timer.
async fn sleep(ms: u32) {
    let promise = js_sys::Promise::new(&mut |resolve, _reject| {
        let timer = web_sys::window().and_then(|window| {
            window
                .set_timeout_with_callback_and_timeout_and_arguments_0(
                    &resolve,
                    i32::try_from(ms).unwrap_or(i32::MAX),
                )
                .ok()
        });
        if timer.is_none() {
            resolve.call0(&JsValue::NULL).ok();
        }
    });
    JsFuture::from(promise).await.ok();
}

fn stage_detail(id: u64, stage: &str, ms: u32) -> [(&'static str, JsValue); 3] {
    [
        ("id", id_number(id)),
        ("stage", JsValue::from_str(stage)),
        ("ms", JsValue::from_f64(f64::from(ms))),
    ]
}

/// The count of arms made and consumed, as a JavaScript number (far below
/// 2^53, so the conversion is exact).
#[allow(clippy::cast_precision_loss)]
fn count_number() -> f64 {
    ARMS.with_borrow(Arms::count) as f64
}

/// The worker call of one request, with the injection acting on it if it is an
/// eligible plain window that consumes an arm: the real call, then the delivery
/// held back. Any other request is the shipped call, unchanged.
pub async fn call(outgoing: &Outgoing) -> BridgeAnswer {
    let taken = ARMS.with_borrow_mut(|arms| {
        arms.take(
            outgoing.id,
            eligible(outgoing.kind, outgoing.is_plain_window()),
        )
    });
    let text = if taken.fail {
        REFUSED_FIXTURE
    } else {
        outgoing.text.as_str()
    };
    let answer = bridge::call_bridge(text).await;
    if let Some(ms) = taken.delay_ms {
        mark("tt:inject-held", &stage_detail(outgoing.id, "deliver", ms));
        sleep(ms).await;
        mark(
            "tt:inject-released",
            &stage_detail(outgoing.id, "deliver", ms),
        );
    }
    answer
}

/// How long the apply task of this answer is postponed: the hold armed for it,
/// or nothing. Marks `tt:inject-held` (stage "apply") when it holds.
pub fn apply_wait(id: u64) -> Duration {
    let Some(ms) = ARMS.with_borrow(|arms| arms.apply_wait(id)) else {
        return Duration::ZERO;
    };
    mark("tt:inject-held", &stage_detail(id, "apply", ms));
    Duration::from_millis(u64::from(ms))
}

/// The apply task of this answer runs now: a held request is released (the
/// held id is cleared, `tt:inject-released` with stage "apply").
pub fn applying(id: u64) {
    let held = ARMS.with_borrow(|arms| arms.apply_wait(id));
    if let Some(ms) = held {
        ARMS.with_borrow_mut(|arms| arms.release(id));
        mark("tt:inject-released", &stage_detail(id, "apply", ms));
    }
}

/// The answer was discarded as superseded: it holds nothing any more.
pub fn discarded(id: u64) {
    ARMS.with_borrow_mut(|arms| arms.release(id));
}

/// Sets a function as a member of the hook, by string name.
fn set_member<T: ?Sized + wasm_bindgen::closure::WasmClosure>(
    hook: &js_sys::Object,
    name: &str,
    closure: Closure<T>,
) {
    js_sys::Reflect::set(hook, &JsValue::from_str(name), closure.as_ref()).ok();
    closure.forget();
}

/// Installs `window.__ttInject` (`delayWindows`, `failNextWindow`,
/// `holdApplied`, `clear`, `count`). The arming functions return whether an arm
/// was made.
pub fn install() {
    let hook = js_sys::Object::new();
    set_member(
        &hook,
        "delayWindows",
        Closure::<dyn Fn(f64) -> bool>::new(|ms: f64| {
            ARMS.with_borrow_mut(|arms| arms.arm_delay(ms))
        }),
    );
    set_member(
        &hook,
        "holdApplied",
        Closure::<dyn Fn(f64) -> bool>::new(|ms: f64| {
            ARMS.with_borrow_mut(|arms| arms.arm_hold(ms))
        }),
    );
    set_member(
        &hook,
        "failNextWindow",
        Closure::<dyn Fn() -> bool>::new(|| {
            ARMS.with_borrow_mut(Arms::arm_fail);
            true
        }),
    );
    set_member(
        &hook,
        "clear",
        Closure::<dyn Fn()>::new(|| ARMS.with_borrow_mut(Arms::clear)),
    );
    set_member(
        &hook,
        "count",
        Closure::<dyn Fn() -> f64>::new(count_number),
    );
    if let Some(window) = web_sys::window() {
        js_sys::Reflect::set(&window, &JsValue::from_str("__ttInject"), &hook).ok();
    }
}
