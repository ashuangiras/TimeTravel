//! The viewer's logic in plain Rust, tested natively (LC6, ADR-006).
//!
//! No DOM and no browser API appears in this crate. The Leptos interface in
//! `timetravel-viewer` draws what this crate decides and forwards what the
//! person does to it. The viewer does no musical arithmetic: every position,
//! beat length and range length comes from the engine's result, and the only
//! arithmetic here is the exact offset from the viewport origin (BR7.7).

#![forbid(unsafe_code)]

mod board;
mod bridge_gate;
mod drawing_plan;
mod estimate;
mod grid;
mod hit;
mod inspector;
mod layout;
mod membership;
mod message;
mod navigation;
mod planner;
mod ratio;
mod rows;
mod session;
mod settings;
mod tiles;
mod viewer;
mod viewport;

pub use board::MessageBoard;
pub use bridge_gate::{BridgeGate, Completion, InWorker, Offer, RequestKind, Sent};
pub use drawing_plan::{DrawingInput, DrawingPlan, FocusMark, Shape, drawing_plan};
pub use estimate::{
    BUDGET, LeftOut, OverBudgetKind, RowFit, bar_base_cost, bar_cost, bar_of, estimate, fit_rows,
    range_extent, row_cost, window_width,
};
pub use grid::{
    DisplayedGrid, GridReadError, PositionKey, ROW_DIVISIONS, Row, RulerBar, RulerBeat, Tick, rows,
};
pub use hit::{
    DRAG_THRESHOLD_PX, Gesture, GestureEnd, HIT_TOLERANCE_PX, Hit, HitInput, WheelStep,
    canvas_hit_test, sanitize_drag, sanitize_press, sanitize_track_width, sanitize_wheel,
};
pub use inspector::{Readout, TickReadout, hover_text, readout};
pub use layout::{Layout, RulerMark, RulerMarks, ruler_marks, tile_ruler_marks};
pub use membership::{Members, MembershipState, UncheckedReason, UncheckedRow, state_from_tile};
#[cfg(feature = "recorded")]
pub use message::recorded_texts;
pub use message::{
    LATCHED_ENGINE_FAILURE, Message, MessageKind, NO_GRID_YET, NOTHING_SELECTED, SelectionNotice,
    TIMELINE_INSTRUCTIONS, texts,
};
pub use navigation::{
    CLICK_TOLERANCE_PX, Direction, Evidence, Focus, FocusSnapshot, FocusSource, Key, KeyPress,
    Navigation, PendingMove, REVEAL_MARGIN_PX, RetryOutcome, Selection, SelectionChange,
    handled_key, hit_test,
};
pub use planner::{
    Action, FetchKind, Plan, PlanInput, RequestMemory, RowPlan, RowSegment, RowState,
    WindowRequest, first_window, is_eligible, member_request, pin_request, plan,
};
pub use ratio::Ratio;
pub use rows::{AddRefusal, MAX_DIVISION, MAX_ROWS, RemoveFocus, RowList, focus_after_remove};
#[cfg(feature = "recorded")]
pub use session::RecordedAnswer;
pub use session::{
    AddOutcome, Answered, Applied, Bridge, BridgeAnswer, Disposition, Effect, Event, GridSession,
    Outgoing, Press, ReadModel, Received, RemoveOutcome, Submission, UpdateStart,
};
pub use settings::{
    COUNTS_OPTIONS, CountsOption, GROUPING_OPTIONS, GroupingOption, METER_OPTIONS, MeterOption,
    SettingsDraft, SettingsField, SettingsProblem,
};
pub use tiles::{
    Eviction, MAX_TILES, Neighbour, StopRef, StopSearch, TickRef, Tile, TileStore,
    UnavailableGroup, UnavailableSpan,
};
pub use viewer::{RowLabel, ViewerState};
pub use viewport::{Scrollbar, Viewport, Zoom};
