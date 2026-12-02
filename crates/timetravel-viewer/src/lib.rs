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
mod draw;
#[cfg(feature = "measure")]
mod measure;
mod pointer;
mod scheduler;

pub use app::App;

/// Mounts the viewer on the page's body.
pub fn run() {
    leptos::mount::mount_to_body(App);
}
