//! The planner: which engine request, if any, the view needs (FD W2, W3, W5b,
//! W7, W8; PD7; LC29).
//!
//! [`plan`] is a pure function of its input (SC11): no clock, no randomness.
//! It never builds a request over the budget `P`, and it never sends a request
//! equal to one that failed, was suppressed or is being handled.

use std::collections::{BTreeMap, BTreeSet};

use timetravel_contract::{GridRequest, WholeNumber};

use crate::estimate::{
    BUDGET, LeftOut, OverBudgetKind, RowFit, bar_cost, bar_of, fit_rows, window_width,
};
use crate::message::texts;
use crate::ratio::Ratio;
use crate::tiles::TileStore;
use crate::viewport::Viewport;

/// Frame labels on the ruler are drawn, and so wanted, only when this many bars
/// or fewer are visible (A6).
const RULER_BARS: u64 = 16;

/// The least distance between neighbouring ticks of an eligible row, in CSS
/// pixels (T2).
const MIN_TICK_GAP_PX: i128 = 4;

/// One window request, and the key of a tile, of a failed fetch and of a
/// suppressed one: the first bar, the number of bars and the rows.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WindowRequest {
    /// The first bar.
    pub first_bar: u64,
    /// The number of bars.
    pub bar_count: u64,
    /// The rows, ascending, each once.
    pub divisions: Vec<u64>,
}

impl WindowRequest {
    /// The contract request for this window under the applied settings: the
    /// settings' tempo, meter, grouping and sample rate with this window's
    /// `startBar`, `barCount` and `divisions`.
    #[must_use]
    pub fn to_grid_request(&self, applied: &GridRequest) -> GridRequest {
        let mut request = applied.clone();
        request.start_bar = WholeNumber::from(self.first_bar);
        request.bar_count = WholeNumber::from(self.bar_count);
        request.divisions = self
            .divisions
            .iter()
            .copied()
            .map(WholeNumber::from)
            .collect();
        request
    }

    /// The last bar of the window.
    #[must_use]
    pub const fn last_bar(&self) -> u64 {
        self.first_bar + self.bar_count.saturating_sub(1)
    }
}

/// What a fetch is for. The gate's priorities follow it (FD W5): a row fetch,
/// then a window fetch, then a membership query.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FetchKind {
    /// A window the view needs (a pan, a zoom or the pinned bar).
    Window,
    /// A fetch the tentative row of an Add needs.
    Row,
}

/// The request keys the planner must not repeat or duplicate.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RequestMemory {
    failed: BTreeSet<WindowRequest>,
    suppressed: BTreeSet<WindowRequest>,
    handling: BTreeSet<WindowRequest>,
    /// One serial per failed **window** request key (FD N7): the counter's
    /// value after the increment. Cleared with `failed`, so nothing grows with
    /// the session.
    window_failures: BTreeMap<WindowRequest, u64>,
    /// Counts window failures only; never reset.
    failure_counter: u64,
}

impl RequestMemory {
    /// An empty memory.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Remembers a failed request (W5b): cleared only by a new epoch or a row
    /// change.
    pub fn mark_failed(&mut self, key: WindowRequest) {
        self.failed.insert(key);
    }

    /// Remembers a failed **window** request (the only kind that raises the
    /// "Ticks could not be loaded" alert): as [`Self::mark_failed`], and the key
    /// gets the next serial of the one window-failure counter, which is
    /// returned (FD N7).
    pub fn mark_window_failed(&mut self, key: WindowRequest) -> u64 {
        self.failure_counter = self.failure_counter.saturating_add(1);
        let serial = self.failure_counter;
        self.window_failures.insert(key.clone(), serial);
        self.mark_failed(key);
        serial
    }

    /// The window-failure counter's current value: the serial of the newest
    /// window failure, 0 before any.
    #[must_use]
    pub const fn failure_serial(&self) -> u64 {
        self.failure_counter
    }

    /// The greatest serial among window failures whose key covers `bar` and
    /// lists `division`, or none (FD N7).
    #[must_use]
    pub fn failure_covering(&self, division: u64, bar: u64) -> Option<u64> {
        self.window_failures
            .iter()
            .filter(|(key, _)| {
                key.bar_count > 0
                    && key.first_bar <= bar
                    && bar <= key.last_bar()
                    && key.divisions.contains(&division)
            })
            .map(|(_, serial)| *serial)
            .max()
    }

    /// How many window failures the map holds (it is cleared with the failed
    /// keys, so it never grows with the session).
    #[must_use]
    pub fn window_failure_count(&self) -> usize {
        self.window_failures.len()
    }

    /// Remembers a request dropped by eviction (W7): cleared when the visible
    /// bars change.
    pub fn suppress(&mut self, key: WindowRequest) {
        self.suppressed.insert(key);
    }

    /// Notes that an answer for this key was received and not yet applied
    /// (PD4): the planner counts it as held-pending.
    pub fn begin_handling(&mut self, key: WindowRequest) {
        self.handling.insert(key);
    }

    /// Notes that the answer for this key was applied or discarded.
    pub fn end_handling(&mut self, key: &WindowRequest) {
        self.handling.remove(key);
    }

    /// Forgets the failed keys (a new epoch or a row change).
    pub fn clear_failed(&mut self) {
        self.failed.clear();
        self.window_failures.clear();
    }

    /// Forgets the suppressed keys (the visible bars changed).
    pub fn clear_suppressed(&mut self) {
        self.suppressed.clear();
    }

    /// Whether the key failed before.
    #[must_use]
    pub fn is_failed(&self, key: &WindowRequest) -> bool {
        self.failed.contains(key)
    }

    /// Whether the key was suppressed.
    #[must_use]
    pub fn is_suppressed(&self, key: &WindowRequest) -> bool {
        self.suppressed.contains(key)
    }

    /// Whether the key must not be sent: it failed, was suppressed or its answer
    /// is being handled (W5b, W7, PD4).
    #[must_use]
    pub fn blocks(&self, key: &WindowRequest) -> bool {
        self.failed.contains(key) || self.suppressed.contains(key) || self.handling.contains(key)
    }

    /// Whether an answer for the key is being handled.
    #[must_use]
    pub fn is_handling(&self, key: &WindowRequest) -> bool {
        self.handling.contains(key)
    }
}

/// How a row is shown over one span of bars (FD T1). Each state has its own
/// drawing and its own words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowState {
    /// Loaded and eligible: ticks are drawn.
    Ticks,
    /// Not eligible: a density band, "zoom in to see ticks".
    Dense,
    /// Eligible, wanted and not yet answered.
    Waiting,
    /// A failed request would have covered these bars.
    LoadFailed,
    /// Eligible but not requested, with the W3 or W7 text.
    OverBudget {
        /// Which kind.
        kind: OverBudgetKind,
        /// The text, computed from the actual rows and divisions.
        text: String,
    },
}

/// A row's state over a span of bars.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowSegment {
    /// The first bar of the span.
    pub first_bar: u64,
    /// The last bar of the span.
    pub last_bar: u64,
    /// The state.
    pub state: RowState,
}

/// One row of the plan: its division and its states over the visible bars, in
/// order, covering them without gaps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowPlan {
    /// The division.
    pub division: u64,
    /// The states by span of bars.
    pub segments: Vec<RowSegment>,
}

/// What the planner decided.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Everything wanted is held (or nothing may be asked): send nothing.
    Reuse,
    /// Send this one request.
    Fetch {
        /// What it is for.
        kind: FetchKind,
        /// The request.
        request: WindowRequest,
    },
}

/// The planner's answer: one action and the state of every row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    /// The one action.
    pub action: Action,
    /// The state of every row (committed and tentative), in the order given.
    pub rows: Vec<RowPlan>,
    /// The bars the visible span touches, clipped to the range.
    pub visible_bars: Option<(u64, u64)>,
    /// Whether the ruler (bar and beat positions with frames) is wanted: only
    /// when 16 bars or fewer are visible.
    pub ruler_wanted: bool,
}

impl Plan {
    /// The request to send, if any.
    #[must_use]
    pub const fn request(&self) -> Option<&WindowRequest> {
        match &self.action {
            Action::Fetch { request, .. } => Some(request),
            Action::Reuse => None,
        }
    }

    /// The segments of a row.
    #[must_use]
    pub fn row(&self, division: u64) -> Option<&RowPlan> {
        self.rows.iter().find(|row| row.division == division)
    }
}

/// Everything the planner reads (W2). Nothing else decides a request.
#[derive(Debug, Clone, Copy)]
pub struct PlanInput<'a> {
    /// The number of beat groups in a bar (`g`).
    pub groups: u64,
    /// The first bar of the range (Start bar `S`).
    pub start_bar: u64,
    /// The number of bars of the range (Bars to show `B`).
    pub bar_count: u64,
    /// The rows, committed and tentative, in the order shown.
    pub rows: &'a [u64],
    /// The tentative row, if one waits for its fetch.
    pub tentative: Option<u64>,
    /// The view: exact origin and span, and the track width.
    pub view: &'a Viewport,
    /// The tiles of the current epoch, the pinned one included.
    pub tiles: &'a TileStore,
    /// The bar holding the selected tick, if one is selected (W4).
    pub pin: Option<u64>,
    /// Failed, suppressed and in-handling keys.
    pub memory: &'a RequestMemory,
}

/// Whether a row is eligible: its neighbouring ticks are at least 4 CSS pixels
/// apart in the shortest beat span, `track × (shortest ÷ d) ÷ span ≥ 4`.
#[must_use]
pub fn is_eligible(
    track_width: u32,
    shortest_beat_span: &Ratio,
    division: u64,
    visible_span: &Ratio,
) -> bool {
    // track × (shortest ÷ d) ÷ span ≥ 4, as exact fractions.
    let pixels = Ratio::from_int(i128::from(track_width))
        .checked_mul(shortest_beat_span)
        .and_then(|width| {
            let spread = Ratio::from_int(i128::from(division)).checked_mul(visible_span)?;
            width.checked_div(&spread)
        });
    pixels.is_some_and(|pixels| pixels >= Ratio::from_int(MIN_TICK_GAP_PX))
}

/// The first window of an Update grid (W1): all rows fitted by W3 from the
/// whole row list, `w = min(B, max(1, floor(P ÷ (b + Σc))))` bars from `S`.
#[must_use]
pub fn first_window(groups: u64, start_bar: u64, bar_count: u64, rows: &[u64]) -> WindowRequest {
    let fitted = fit_rows(groups, rows).fitted;
    let width = window_width(groups, &fitted).min(bar_count.max(1));
    WindowRequest {
        first_bar: start_bar,
        bar_count: width,
        divisions: fitted,
    }
}

/// Plans the next request for a view (W2): reuse, or one request, and the state
/// of every row. Pure and deterministic.
#[must_use]
pub fn plan(input: &PlanInput<'_>) -> Plan {
    let range_last = range_last_bar(input);
    let Some(visible) = visible_bars(input, range_last) else {
        // Nothing is loaded yet (the first window of an Update is the
        // session's): every row waits over the whole range.
        return Plan {
            action: Action::Reuse,
            rows: uniform_rows(input, input.start_bar, range_last, &RowState::Waiting),
            visible_bars: None,
            ruler_wanted: false,
        };
    };
    let ruler_wanted = visible.1 - visible.0 < RULER_BARS;
    let eligible = eligible_rows(input);
    let fit = fit_rows(input.groups, &eligible);
    let wanted = wanted_request(input, &fit, visible, ruler_wanted, range_last);
    let blocked = wanted
        .as_ref()
        .is_some_and(|(_, request)| input.memory.blocks(request));
    let action = match &wanted {
        Some((kind, request)) if !blocked => Action::Fetch {
            kind: *kind,
            request: request.clone(),
        },
        _ => Action::Reuse,
    };
    let covering = wanted.as_ref().map(|(_, request)| request);
    Plan {
        action,
        rows: row_plans(input, &fit, visible, covering),
        visible_bars: Some(visible),
        ruler_wanted,
    }
}

/// The last bar of the range, `S + B − 1`.
fn range_last_bar(input: &PlanInput<'_>) -> u64 {
    input
        .start_bar
        .saturating_add(input.bar_count.saturating_sub(1))
}

/// The bars the visible span touches, clipped to the range: `floor(time ÷ L)`
/// for the first, and the bar holding the instant just before the far edge for
/// the last (the span is half open). `None` until a tile gives the bar length.
fn visible_bars(input: &PlanInput<'_>, range_last: u64) -> Option<(u64, u64)> {
    let length = input.tiles.bar_length()?;
    let start = input.tiles.range_start(input.start_bar)?;
    let near = input.view.origin().checked_sub(&start)?;
    let far = near.checked_add(input.view.visible_span())?;
    let first = bar_of(input.start_bar, &near, &length).unwrap_or(input.start_bar);
    // The far edge is exclusive: a whole number of bars ends in the bar before.
    let bars_to_far = far.checked_div(&length)?;
    let whole = bars_to_far.floor();
    let touched = if Ratio::from_int(whole) == bars_to_far {
        whole
    } else {
        whole.checked_add(1)?
    };
    let last = u64::try_from(touched.checked_sub(1)?)
        .ok()
        .and_then(|index| input.start_bar.checked_add(index))?;
    let (first, last) = (first.max(input.start_bar), last.min(range_last));
    (first <= last).then_some((first, last))
}

/// The distinct rows that are eligible at this zoom, ascending (FD "Eligible
/// row"). A row is eligible or dense as a whole.
fn eligible_rows(input: &PlanInput<'_>) -> Vec<u64> {
    let Some(shortest) = input.tiles.shortest_beat_span() else {
        return Vec::new();
    };
    let distinct: BTreeSet<u64> = input.rows.iter().copied().collect();
    distinct
        .into_iter()
        .filter(|&division| {
            is_eligible(
                input.view.track_width(),
                &shortest,
                division,
                input.view.visible_span(),
            )
        })
        .collect()
}

/// The one request the view needs, if any, and what it is for (W2 steps 3 to
/// 5, W4): a row fetch for the tentative row first, then the visible bars, then
/// the pinned bar.
fn wanted_request(
    input: &PlanInput<'_>,
    fit: &RowFit,
    visible: (u64, u64),
    ruler_wanted: bool,
    range_last: u64,
) -> Option<(FetchKind, WindowRequest)> {
    let bars = || visible.0..=visible.1;
    if let Some(row) = input.tentative.filter(|row| fit.fitted.contains(row)) {
        let missing: Vec<u64> = bars().filter(|&bar| !input.tiles.holds(bar, row)).collect();
        if let Some(request) = build_request(input, &fit.fitted, &missing, range_last) {
            return Some((FetchKind::Row, request));
        }
    }
    let missing: Vec<u64> = bars()
        .filter(|&bar| {
            (ruler_wanted && !input.tiles.holds_ruler(bar))
                || fit.fitted.iter().any(|&row| !input.tiles.holds(bar, row))
        })
        .collect();
    if let Some(request) = build_request(input, &fit.fitted, &missing, range_last) {
        return Some((FetchKind::Window, request));
    }
    pinned_request(input).map(|request| (FetchKind::Window, request))
}

/// The pinned bar as an extra wanted item: missing until the pinned tile holds
/// every row that fits W3.
fn pinned_request(input: &PlanInput<'_>) -> Option<WindowRequest> {
    let bar = input.pin?;
    let request = pin_request(input.groups, bar, input.rows);
    let held = input.tiles.pinned().is_some_and(|tile| {
        tile.covers(bar) && request.divisions.iter().all(|&row| tile.holds(bar, row))
    });
    (!held).then_some(request)
}

/// Builds the one request for the missing bars (W2 step 5): the lowest missing
/// bar `a0`, `w = max(1, floor(P ÷ (b + Σc)))` bars limited by the range end,
/// moved earlier by up to `floor((w − m) ÷ 2)` bars (never before `S`), where
/// `m` is the run of consecutive missing bars from `a0`, capped at `w`.
fn build_request(
    input: &PlanInput<'_>,
    fitted: &[u64],
    missing: &[u64],
    range_last: u64,
) -> Option<WindowRequest> {
    let first_missing = *missing.first()?;
    let width = window_width(input.groups, fitted);
    let run = missing
        .iter()
        .zip(first_missing..)
        .take_while(|(bar, expected)| *bar == expected)
        .count();
    let run = u64::try_from(run).unwrap_or(u64::MAX).min(width);
    let margin = (width - run) / 2;
    let first_bar = first_missing.saturating_sub(margin).max(input.start_bar);
    let bar_count = width.min(range_last.checked_sub(first_bar)?.saturating_add(1));
    Some(WindowRequest {
        first_bar,
        bar_count,
        divisions: fitted.to_vec(),
    })
}

/// A row's states over a span of bars, merged into runs.
fn merged(first: u64, last: u64, state_of: impl Fn(u64) -> RowState) -> Vec<RowSegment> {
    let mut segments: Vec<RowSegment> = Vec::new();
    for bar in first..=last {
        let state = state_of(bar);
        match segments.last_mut() {
            Some(open) if open.state == state => open.last_bar = bar,
            _ => segments.push(RowSegment {
                first_bar: bar,
                last_bar: bar,
                state,
            }),
        }
    }
    segments
}

/// Every row in one state over the same bars.
fn uniform_rows(input: &PlanInput<'_>, first: u64, last: u64, state: &RowState) -> Vec<RowPlan> {
    input
        .rows
        .iter()
        .map(|&division| RowPlan {
            division,
            segments: vec![RowSegment {
                first_bar: first,
                last_bar: last.max(first),
                state: state.clone(),
            }],
        })
        .collect()
}

/// The state of every row over the visible bars (T1). `covering` is the
/// request the planner wants, which explains a missing bar as failed,
/// suppressed or still waiting.
fn row_plans(
    input: &PlanInput<'_>,
    fit: &RowFit,
    visible: (u64, u64),
    covering: Option<&WindowRequest>,
) -> Vec<RowPlan> {
    let (first, last) = visible;
    input
        .rows
        .iter()
        .map(|&division| {
            let segments =
                if let Some(over) = fit.left_out.iter().find(|row| row.division == division) {
                    one_segment(first, last, over_budget_state(over))
                } else if fit.fitted.contains(&division) {
                    merged(first, last, |bar| {
                        fitted_state(input, division, bar, covering)
                    })
                } else {
                    one_segment(first, last, RowState::Dense)
                };
            RowPlan { division, segments }
        })
        .collect()
}

fn one_segment(first: u64, last: u64, state: RowState) -> Vec<RowSegment> {
    vec![RowSegment {
        first_bar: first,
        last_bar: last,
        state,
    }]
}

fn over_budget_state(over: &LeftOut) -> RowState {
    RowState::OverBudget {
        kind: over.kind,
        text: texts::over_budget(over.kind, over.division, over.ticks_per_bar),
    }
}

/// The state of an eligible, fitted row at one bar.
fn fitted_state(
    input: &PlanInput<'_>,
    division: u64,
    bar: u64,
    covering: Option<&WindowRequest>,
) -> RowState {
    if input.tiles.holds(bar, division) {
        return RowState::Ticks;
    }
    match covering {
        Some(request) if request.first_bar <= bar && bar <= request.last_bar() => {
            if input.memory.is_failed(request) {
                RowState::LoadFailed
            } else if input.memory.is_suppressed(request) {
                RowState::OverBudget {
                    kind: OverBudgetKind::TooMuchOpen,
                    text: texts::too_much_open(),
                }
            } else {
                RowState::Waiting
            }
        }
        _ => RowState::Waiting,
    }
}

/// The request for the pinned selection tile (W4): the pinned bar with every
/// row that fits W3 on the whole row list.
#[must_use]
pub fn pin_request(groups: u64, pin_bar: u64, rows: &[u64]) -> WindowRequest {
    WindowRequest {
        first_bar: pin_bar,
        bar_count: 1,
        divisions: fit_rows(groups, rows).fitted,
    }
}

/// The membership query for one row (R4): the selected bar with that single
/// row, or `None` when one bar of the row alone is over the budget.
#[must_use]
pub fn member_request(groups: u64, pin_bar: u64, division: u64) -> Option<WindowRequest> {
    let cost = bar_cost(groups, &[division])?;
    (cost <= BUDGET).then(|| WindowRequest {
        first_bar: pin_bar,
        bar_count: 1,
        divisions: vec![division],
    })
}
