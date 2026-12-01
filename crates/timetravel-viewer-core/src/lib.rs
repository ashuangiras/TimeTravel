//! The viewer's logic in plain Rust, tested natively (LC6, ADR-006).
//!
//! No DOM and no browser API appears in this crate. The Leptos interface in
//! `timetravel-viewer` draws what this crate decides and forwards what the
//! person does to it. The viewer does no musical arithmetic: every position,
//! beat length and range length comes from the engine's result, and the only
//! arithmetic here is the exact offset from the viewport origin (BR7.7).

#![forbid(unsafe_code)]

mod grid;
mod inspector;
mod layout;
mod message;
mod navigation;
mod ratio;
mod session;
mod settings;
mod viewer;
mod viewport;

pub use grid::{
    DisplayedGrid, GridReadError, PositionKey, ROW_DIVISIONS, Row, RulerBar, RulerBeat, Tick, rows,
};
pub use inspector::{Readout, TickReadout, readout};
pub use layout::{Layout, RulerMark, RulerMarks, ruler_marks};
pub use message::{LATCHED_ENGINE_FAILURE, Message, MessageKind, NO_GRID_YET, NOTHING_SELECTED};
pub use navigation::{CLICK_TOLERANCE_PX, Key, Navigation, Selection, TickFocus, hit_test};
pub use ratio::Ratio;
pub use session::{Answered, Bridge, BridgeAnswer, Effect, GridSession, Press, Submission};
pub use settings::{
    COUNTS_OPTIONS, CountsOption, GROUPING_OPTIONS, GroupingOption, METER_OPTIONS, MeterOption,
    SettingsDraft, SettingsField, SettingsProblem,
};
pub use viewer::ViewerState;
pub use viewport::Viewport;
