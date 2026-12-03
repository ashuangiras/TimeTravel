//! The TimeTravel viewer user interface: a Leptos application drawing on a
//! Canvas 2D surface (NFR7.4). The logic is in `timetravel-viewer-core`; this
//! crate is the page.
//!
//! It calls the engine only through the bridge, a separate WebAssembly module
//! (see `bridge`); it contains no engine and no musical arithmetic (ADR-006).

mod app;
/// The bridge call and its guard. Public so that the test-only
/// `guard_check` example (the test-only real-trap harness) can run this very code against a real
/// WebAssembly trap; nothing else uses it from outside.
pub mod bridge;
/// The recorded-mode build's file-name rule and script inputs, compiled into the
/// crate only for its own tests (the build script includes the same files).
#[cfg(all(test, feature = "recorded"))]
mod build_inputs;
mod draw;
/// The measurement build's test injection (`window.__ttInject`).
#[cfg(feature = "measure")]
mod inject;
#[cfg(feature = "measure")]
mod measure;
/// The decisions of the measurement build that need no browser: the injection's
/// arms and the focus-frame token. Compiled for the measurement build and for the
/// crate's own tests, never for the shipped viewer.
#[cfg(any(feature = "measure", test))]
mod measure_logic;
#[cfg(all(test, feature = "recorded"))]
mod name_rule;
mod pointer;
/// The recorded-response mode's page side (Bolt 8, U7): developer-only, built
/// only with the feature `recorded`; public so the crate's tests reach it.
#[cfg(feature = "recorded")]
pub mod recorded;
mod scheduler;

pub use app::App;

/// Mounts the viewer on the page's body.
pub fn run() {
    leptos::mount::mount_to_body(App);
}
