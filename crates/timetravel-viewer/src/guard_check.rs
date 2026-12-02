//! Test-only module for the Node check `scripts/wasm-guard-check.mjs`. It is an
//! example target of this crate: Trunk never builds it, `dist/` never holds it
//! and the shipped viewer does not contain it.
//!
//! It puts the viewer's **real** code on a page that has no browser: the very
//! bridge guard of `bridge.rs` (`call_bridge` and `log_bridge_failure`) and the
//! very `ViewerState` the Leptos page holds, driven the way `app.rs` drives
//! them (press Update grid, await the guarded bridge call, apply the answer).
//! The JavaScript side supplies a promise-returning `timetravelBridge`: either
//! the real loader logic (`bridge-loader-core.js`) wrapped directly, with no
//! worker, over a real WebAssembly module that really traps or really fails to
//! start, or the real client and worker cores (`bridge-client-core.js`,
//! `bridge-worker-core.js`) joined by an in-process stand-in for the Worker.
//!
//! Each export returns a snapshot of the viewer as lines of `key=value`: the
//! status line, whether the bridge is latched, the length of the displayed grid
//! in frames, the selected frame and the visible span.

#![cfg(target_arch = "wasm32")]

use std::cell::RefCell;

use timetravel_viewer::bridge;
use timetravel_viewer_core::{FocusSource, Key, KeyPress, ViewerState};
use wasm_bindgen::prelude::wasm_bindgen;

thread_local! {
    static VIEWER: RefCell<ViewerState> = RefCell::new(ViewerState::new());
}

fn snapshot() -> String {
    VIEWER.with_borrow(|viewer| {
        let status = viewer
            .status()
            .map_or_else(|| "none".to_owned(), |line| line.line());
        let grid = viewer.viewport().map_or_else(
            || "none".to_owned(),
            |viewport| viewport.range_length().to_string(),
        );
        let selected = viewer
            .readout()
            .selected
            .map_or_else(|| "none".to_owned(), |tick| tick.frame);
        let span = viewer.viewport().map_or_else(
            || "none".to_owned(),
            |viewport| viewport.visible_span().to_string(),
        );
        format!(
            "status={status}\nlatched={}\ngrid={grid}\nselected={selected}\nspan={span}",
            viewer.session().is_latched()
        )
    })
}

/// A viewer as the page opens it: pre-filled settings, no grid, not latched.
#[wasm_bindgen(js_name = resetViewer)]
pub fn reset_viewer() -> String {
    VIEWER.with_borrow_mut(|viewer| *viewer = ViewerState::new());
    snapshot()
}

/// Presses Update grid with this tempo and applies the answer, as the page
/// does: the request goes through the real guard, a failed start or a trap is
/// logged to the console by the guard and nowhere else.
#[wasm_bindgen(js_name = updateGrid)]
pub async fn update_grid(tempo: String) -> String {
    let mut next = VIEWER.with_borrow_mut(|viewer| {
        viewer.settings.tempo = tempo;
        viewer.update_grid()
    });
    while let Some(outgoing) = next {
        let answer = bridge::call_bridge(&outgoing.text).await;
        let answered = VIEWER.with_borrow_mut(|viewer| viewer.receive(outgoing.id, answer));
        if let Some(detail) = answered.console_detail {
            bridge::log_bridge_failure(&detail);
        }
        next = VIEWER.with_borrow_mut(ViewerState::next_outgoing);
    }
    snapshot()
}

/// Zoom in once.
#[wasm_bindgen(js_name = zoomIn)]
pub fn zoom_in() -> String {
    VIEWER.with_borrow_mut(ViewerState::zoom_in);
    snapshot()
}

/// The timeline gains the keyboard focus (Tab or the skip link, FD F6).
#[wasm_bindgen(js_name = focusTimeline)]
pub fn focus_timeline() -> String {
    VIEWER.with_borrow_mut(|viewer| viewer.focus_gained_by(FocusSource::Keyboard));
    snapshot()
}

/// A key on the timeline: `Left`, `Right`, `Up`, `Down` or `Enter`, pressed as
/// the page presses it (a `KeyPress` with no modifier, FD K1).
#[wasm_bindgen(js_name = pressKey)]
pub fn press_key(name: &str) -> String {
    let key = match name {
        "Left" => Key::Left,
        "Right" => Key::Right,
        "Up" => Key::Up,
        "Down" => Key::Down,
        "Enter" => Key::Enter,
        other => wasm_bindgen::throw_str(&format!("guard_check: no key named {other}")),
    };
    VIEWER.with_borrow_mut(|viewer| viewer.key_press(&KeyPress::of(key)));
    snapshot()
}
