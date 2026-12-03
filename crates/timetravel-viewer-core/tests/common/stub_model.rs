//! The stub read model of Bolt 6 (FD "What U6 adds to U5's modules"; test
//! instructions "Mocking and stubbing"): loaded tiles from the real engine, a
//! row plan per segment, the window-failure map, a **settable load stage** and
//! the evidence for the selection, so a test can hold a pending move at each
//! stage of the handoff (planned, queued in the waiting slot, running, received
//! but not applied), release it, cancel it or supersede it.
//!
//! The double answers the four stop answers itself from the real
//! `TileStore::stop_after` / `stop_before` and the plan it holds, as the
//! session does; the session's own answers are tested against the real session
//! in `stops.rs` and `failure_map.rs`.
#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};

use timetravel_viewer_core::{
    Event, FocusMark, FocusSource, Hit, Key, KeyPress, MembershipState, Navigation, Neighbour,
    PositionKey, Ratio, ReadModel, RowPlan, RowSegment, RowState, SelectionChange, StopSearch,
    Tick, TickRef, TileStore, UnavailableGroup, UnavailableSpan, UncheckedReason, Viewport,
    WindowRequest, readout,
};

use super::{Setup, frames, window};

/// Where the one outstanding load is in the handoff from the planner to the
/// applied tile (FD N3; the owner's carry-forward: one press survives each).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadStage {
    /// Nothing is outstanding.
    Idle,
    /// The planner wants it; the waiting slot is not filled yet (right after
    /// the move's own reveal, before the next frame's planner).
    Planned,
    /// In the waiting slot.
    Queued,
    /// In the worker.
    Running,
    /// Answered by the worker, received and not yet applied.
    ReceivedUnapplied,
}

/// One window failure: the bars it covers, the rows it lists, its serial.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FailureEntry {
    pub first_bar: u64,
    pub last_bar: u64,
    pub divisions: Vec<u64>,
    pub serial: u64,
}

/// The stub read model.
pub struct StubModel {
    pub setup: Setup,
    pub rows: Vec<u64>,
    pub tiles: TileStore,
    /// The first and last bar of the range.
    pub range_bars: (u64, u64),
    /// The bars in view, which the row plan covers.
    pub visible_bars: (u64, u64),
    /// Rows that are `Dense` in view (row-wide, as the planner makes it).
    pub dense: BTreeSet<u64>,
    /// `(division, first bar, last bar, state)` overrides of the held/waiting
    /// default.
    pub overrides: Vec<(u64, u64, u64, RowState)>,
    /// The stage of the one outstanding load and the bars it covers.
    pub stage: LoadStage,
    pub loading: Option<(u64, u64)>,
    /// The window-failure map and its counter (FD N7).
    pub failures: Vec<FailureEntry>,
    pub failure_counter: u64,
    pub rowset_number: u64,
    /// The statuses of the selected position that the engine has answered.
    pub members: BTreeMap<u64, MembershipState>,
    /// Rows that can never be asked about, and rows whose check failed.
    pub too_big: BTreeSet<u64>,
    pub failed_checks: BTreeSet<u64>,
}

impl StubModel {
    /// A model of `setup` over a range of bars with these rows and no tile.
    pub fn new(setup: Setup, range_bars: (u64, u64), rows: &[u64]) -> Self {
        Self {
            setup,
            rows: rows.to_vec(),
            tiles: TileStore::new(),
            range_bars,
            visible_bars: range_bars,
            dense: BTreeSet::new(),
            overrides: Vec::new(),
            stage: LoadStage::Idle,
            loading: None,
            failures: Vec::new(),
            failure_counter: 0,
            rowset_number: 0,
            members: BTreeMap::new(),
            too_big: BTreeSet::new(),
            failed_checks: BTreeSet::new(),
        }
    }

    /// The default grid: 120 BPM, 4/4, 48 kHz, two bars, rows 2 to 6, the whole
    /// range loaded as one tile.
    pub fn two_bars() -> Self {
        let mut model = Self::new(Setup::standard(), (1, 2), &[2, 3, 4, 5, 6]);
        model.load(window(1, 2, &[2, 3, 4, 5, 6]));
        model
    }

    /// The default grid over a 1,000-bar range (rows 2 to 6) with exactly the
    /// bars `first` to `first + count - 1` loaded (scenarios 13 to 21, 49 to 52).
    pub fn thousand_bars(first: u64, count: u64) -> Self {
        let mut model = Self::new(Setup::standard(), (1, 1_000), &[2, 3, 4, 5, 6]);
        model.load(window(first, count, &[2, 3, 4, 5, 6]));
        model
    }

    /// 7/8 grouped 2+2+3 at 1,500 Hz, one bar, rows 2 to 6 and 1,000, loaded:
    /// the two-span walkthrough of scenario 36.
    pub fn seven_eight() -> Self {
        let mut model = Self::new(Setup::seven_eight(), (1, 1), &[2, 3, 4, 5, 6, 1_000]);
        model.load(window(1, 1, &[2, 3, 4, 5, 6, 1_000]));
        model
    }

    /// Loads the engine's answer for a window (the load is over: the stage is
    /// idle).
    pub fn load(&mut self, request: WindowRequest) {
        let tile = self.setup.tile(&request);
        self.tiles.insert(tile, (u64::MAX, u64::MAX));
        self.stage = LoadStage::Idle;
        self.loading = None;
    }

    /// The view on the whole range at 1,200 px.
    pub fn fit_view(&self) -> Viewport {
        Viewport::for_range(
            frames(i128::from(self.range_bars.0 - 1) * self.setup.bar),
            frames(i128::from(self.range_bars.1 - self.range_bars.0 + 1) * self.setup.bar),
            1_200,
        )
    }

    /// An exact view `[origin, origin + span)` of the range, and the bars it
    /// shows become the plan's visible bars.
    pub fn view(&mut self, origin: Ratio, span: Ratio) -> Viewport {
        let mut view = self.fit_view();
        view.set_view(origin.clone(), span.clone());
        self.set_visible_for(&view);
        view
    }

    /// The bars a view touches become the visible bars of the plan.
    pub fn set_visible_for(&mut self, view: &Viewport) {
        let far = view
            .origin()
            .checked_add(view.visible_span())
            .and_then(|far| far.checked_sub(&Ratio::new(1, 1_000_000).expect("tiny")))
            .expect("a far edge");
        self.visible_bars = (
            self.bar_holding(view.origin()).max(self.range_bars.0),
            self.bar_holding(&far).min(self.range_bars.1),
        );
    }

    /// Holds a load at a stage for the bars `first` to `last` (every row).
    pub fn set_loading(&mut self, stage: LoadStage, first_bar: u64, last_bar: u64) {
        self.stage = stage;
        self.loading = (stage != LoadStage::Idle).then_some((first_bar, last_bar));
    }

    /// Overrides a row's state over some bars (a segment of the plan).
    pub fn set_state(&mut self, division: u64, first_bar: u64, last_bar: u64, state: RowState) {
        self.overrides
            .retain(|held| !(held.0 == division && held.1 == first_bar && held.2 == last_bar));
        self.overrides.push((division, first_bar, last_bar, state));
    }

    /// Removes every override of a row.
    pub fn clear_states(&mut self, division: u64) {
        self.overrides.retain(|held| held.0 != division);
    }

    /// A window failure for the rows and bars: it gets the counter's next
    /// value as its serial, which is returned (FD N7).
    pub fn fail_window(&mut self, first_bar: u64, last_bar: u64, divisions: &[u64]) -> u64 {
        self.failure_counter += 1;
        self.failures.push(FailureEntry {
            first_bar,
            last_bar,
            divisions: divisions.to_vec(),
            serial: self.failure_counter,
        });
        self.failure_counter
    }

    /// U5 cleared its failed keys (a new epoch, a row change or a dropped
    /// tentative row): the map is cleared with them; the counter stays.
    pub fn clear_failures(&mut self) {
        self.failures.clear();
    }

    /// The state of a row at one bar: an override, else `Ticks` when held, else
    /// `Waiting`.
    pub fn state_at(&self, division: u64, bar: u64) -> RowState {
        if self.dense.contains(&division) {
            return RowState::Dense;
        }
        self.overrides
            .iter()
            .rev()
            .find(|(row, first, last, _)| *row == division && *first <= bar && bar <= *last)
            .map(|(_, _, _, state)| state.clone())
            .unwrap_or_else(|| {
                if self.tiles.holds(bar, division) {
                    RowState::Ticks
                } else {
                    RowState::Waiting
                }
            })
    }

    fn text_of(state: &RowState) -> Option<String> {
        match state {
            RowState::Ticks => None,
            RowState::Dense => Some("zoom in to see ticks".to_owned()),
            RowState::Waiting => Some("Loading ticks ...".to_owned()),
            RowState::LoadFailed => Some("Ticks could not be loaded for these bars.".to_owned()),
            RowState::OverBudget { text, .. } => Some(text.clone()),
        }
    }

    /// The bar holding an exact time (bars are `bar` frames long from bar 1).
    fn bar_holding(&self, time: &Ratio) -> u64 {
        let whole = time
            .checked_div(&Ratio::from_int(self.setup.bar))
            .expect("a bar")
            .floor();
        u64::try_from(whole).expect("a bar number") + 1
    }

    /// The four answers: the store's `Stop`, `Beyond` and `RangeEnd`, and
    /// `Blocked` when the row is dense in view or the `wanted_bar`'s segment is
    /// `Dense`, `LoadFailed` or `OverBudget`.
    fn decide<'a>(&self, division: u64, time: &Ratio, search: StopSearch<'a>) -> StopSearch<'a> {
        if self.dense.contains(&division) {
            return StopSearch::Blocked {
                bar: self.bar_holding(time),
            };
        }
        match search {
            StopSearch::Beyond { wanted_bar } => {
                let in_plan =
                    self.visible_bars.0 <= wanted_bar && wanted_bar <= self.visible_bars.1;
                match self.state_at(division, wanted_bar) {
                    RowState::Dense | RowState::LoadFailed | RowState::OverBudget { .. }
                        if in_plan =>
                    {
                        StopSearch::Blocked { bar: wanted_bar }
                    }
                    _ => StopSearch::Beyond { wanted_bar },
                }
            }
            other => other,
        }
    }
}

impl ReadModel for StubModel {
    fn rows(&self) -> Vec<u64> {
        self.rows.clone()
    }

    fn loaded(&self, division: u64, bar: u64) -> bool {
        self.tiles.holds(bar, division)
    }

    fn visible_ticks(&self, division: u64, view: &Viewport) -> Vec<&Tick> {
        let far = view
            .origin()
            .checked_add(view.visible_span())
            .expect("an exact far edge");
        self.tiles.visible_ticks(division, view.origin(), &far)
    }

    fn tick_after(&self, division: u64, time: &Ratio) -> Neighbour<'_> {
        self.tiles.tick_after(division, time)
    }

    fn tick_before(&self, division: u64, time: &Ratio) -> Neighbour<'_> {
        self.tiles.tick_before(division, time)
    }

    fn tick(&self, key: &PositionKey) -> Option<&Tick> {
        self.tiles.find(key)
    }

    fn tick_source(&self, _key: &PositionKey) -> Option<String> {
        None
    }

    fn membership(&self, position: &PositionKey) -> Vec<u64> {
        self.tiles
            .reaching(position)
            .into_iter()
            .filter(|division| self.rows.contains(division))
            .collect()
    }

    fn membership_state(&self, _position: &PositionKey, division: u64) -> MembershipState {
        self.members
            .get(&division)
            .copied()
            .unwrap_or(MembershipState::Unverified)
    }

    fn row_state(&self, division: u64) -> Option<RowPlan> {
        if !self.rows.contains(&division) {
            return None;
        }
        let (first, last) = self.visible_bars;
        let mut segments: Vec<RowSegment> = Vec::new();
        for bar in first..=last {
            let state = self.state_at(division, bar);
            match segments.last_mut() {
                Some(open) if open.state == state => open.last_bar = bar,
                _ => segments.push(RowSegment {
                    first_bar: bar,
                    last_bar: bar,
                    state,
                }),
            }
        }
        Some(RowPlan { division, segments })
    }

    fn spans(&self, division: u64) -> Vec<UnavailableGroup> {
        self.tiles.unavailable_groups(division)
    }

    fn range(&self) -> Option<(Ratio, Ratio)> {
        let start = frames(i128::from(self.range_bars.0 - 1) * self.setup.bar);
        let length = frames(i128::from(self.range_bars.1 - self.range_bars.0 + 1) * self.setup.bar);
        Some((start, length))
    }

    fn frames_per_bar(&self) -> Option<Ratio> {
        self.tiles.bar_length()
    }

    fn stop_after(&self, division: u64, time: &Ratio, inclusive: bool) -> StopSearch<'_> {
        let search = self
            .tiles
            .stop_after(division, time, inclusive, self.range_bars);
        self.decide(division, time, search)
    }

    fn stop_before(&self, division: u64, time: &Ratio, inclusive: bool) -> StopSearch<'_> {
        let search = self
            .tiles
            .stop_before(division, time, inclusive, self.range_bars);
        self.decide(division, time, search)
    }

    fn spans_between(&self, division: u64, from: &Ratio, to: &Ratio) -> Vec<UnavailableSpan> {
        self.tiles.unavailable_spans(division, from, to)
    }

    fn status_text(&self, division: u64, bar: Option<u64>) -> Option<String> {
        if let Some(bar) = bar {
            return Self::text_of(&self.state_at(division, bar));
        }
        let plan = self.row_state(division)?;
        plan.segments
            .iter()
            .find_map(|segment| Self::text_of(&segment.state))
            .or_else(|| {
                Some(
                    "No tick of this row is in view. Press Left or Right to move along the row."
                        .to_owned(),
                )
            })
    }

    fn unchecked_reason(&self, _position: &PositionKey, division: u64) -> UncheckedReason {
        if self.too_big.contains(&division) {
            UncheckedReason::TooBigToAsk
        } else if self.failed_checks.contains(&division) {
            UncheckedReason::CheckFailed
        } else {
            UncheckedReason::NotYetChecked
        }
    }

    fn rowset(&self) -> u64 {
        self.rowset_number
    }

    fn failure_serial(&self) -> u64 {
        self.failure_counter
    }

    fn failure_covering(&self, division: u64, bar: u64) -> Option<u64> {
        self.failures
            .iter()
            .filter(|entry| {
                entry.first_bar <= bar
                    && bar <= entry.last_bar
                    && entry.divisions.contains(&division)
            })
            .map(|entry| entry.serial)
            .max()
    }

    fn load_outstanding(&self, division: u64, bar: u64) -> bool {
        self.stage != LoadStage::Idle
            && self.rows.contains(&division)
            && self
                .loading
                .is_some_and(|(first, last)| first <= bar && bar <= last)
    }
}

// ---- helpers the navigation tests share ----------------------------------------------

/// One key press of a handled key, with no modifier.
pub fn press(
    navigation: &mut Navigation,
    key: Key,
    model: &dyn ReadModel,
    view: &mut Viewport,
) -> bool {
    navigation.key(&KeyPress::of(key), model, view)
}

/// The same key `times` times (each a new press).
pub fn press_times(
    navigation: &mut Navigation,
    key: Key,
    times: usize,
    model: &dyn ReadModel,
    view: &mut Viewport,
) {
    for _ in 0..times {
        assert!(press(navigation, key, model, view), "{key:?} is handled");
    }
}

/// The division and the exact frame the focus rests on when it is a tick.
pub fn focus_tick(navigation: &Navigation, model: &dyn ReadModel) -> Option<(u64, i128)> {
    let focus = navigation.focus()?;
    let FocusMark::Tick(tick) = &focus.stop else {
        return None;
    };
    Some((
        u64::from(tick.division),
        model.tick(&tick.coordinate)?.time().floor(),
    ))
}

/// The stop the focus rests on.
pub fn focus_stop(navigation: &Navigation) -> Option<FocusMark> {
    navigation.focus().map(|focus| focus.stop.clone())
}

/// The hit a click on the tick of a row at an exact frame would publish.
pub fn tick_hit(model: &StubModel, division: u64, frame: i128) -> Hit {
    let tick = model
        .tiles
        .visible_ticks(division, &frames(frame), &frames(frame + 1))
        .first()
        .map(|tick| tick.key().clone())
        .unwrap_or_else(|| panic!("no tick at {frame} on 1/{division}"));
    Hit::Tick {
        division,
        tick: TickRef {
            coordinate: tick,
            division: u32::try_from(division).expect("small"),
        },
    }
}

/// Rows 2 to 6 and the `extra` rows no tile holds; the 1/2 tick at frame 12,000
/// is selected (the engine's pinned tile has answered for rows 2 to 6); then 1/2,
/// 1/4 and 1/6, which reach it, are removed: the selection is unverified over the
/// `extra` rows (U5 scenarios 8b, 8c, 8d; U6 scenarios 25 to 27).
pub fn unverified_world(extra: &[u64]) -> (StubModel, Navigation, Viewport) {
    let (model, navigation, view, _) = unverified_world_with(extra, |_| {});
    (model, navigation, view)
}

/// As [`unverified_world`], with the model configured (for example a row that is
/// too big to ask) before the removals, and the change the last removal made
/// (the announcement that begins the unverified state).
pub fn unverified_world_with(
    extra: &[u64],
    configure: impl FnOnce(&mut StubModel),
) -> (StubModel, Navigation, Viewport, SelectionChange) {
    let mut rows = vec![2, 3, 4, 5, 6];
    rows.extend_from_slice(extra);
    let mut model = StubModel::new(Setup::standard(), (1, 2), &rows);
    model.load(window(1, 2, &[2, 3, 4, 5, 6]));
    for (division, state) in [
        (2, MembershipState::Reaches),
        (3, MembershipState::DoesNotReach),
        (4, MembershipState::Reaches),
        (5, MembershipState::DoesNotReach),
        (6, MembershipState::Reaches),
    ] {
        model.members.insert(division, state);
    }
    configure(&mut model);
    let mut view = model.fit_view();
    let mut navigation = Navigation::default();
    navigation.focus_gained(FocusSource::Keyboard, &model, &mut view);
    assert!(press(&mut navigation, Key::Right, &model, &mut view));
    assert!(press(&mut navigation, Key::Enter, &model, &mut view));
    assert!(
        navigation.selection().is_some(),
        "the 1/2 tick at 12,000 is selected"
    );
    let mut last = SelectionChange::default();
    for division in [2, 4, 6] {
        model.rows.retain(|&row| row != division);
        let remaining = model.rows.clone();
        last = navigation.on_event(
            &Event::RowsRemoved {
                division,
                remaining,
            },
            &model,
            &view,
        );
    }
    (model, navigation, view, last)
}

/// The text of the focus line, in the inspector.
pub fn focus_line(navigation: &Navigation, model: &dyn ReadModel) -> String {
    readout(Some(model), navigation).focus_line
}

/// A tick of a row at an exact frame as the engine names it.
pub fn tick_ref(model: &StubModel, division: u64, frame: i128) -> TickRef {
    match tick_hit(model, division, frame) {
        Hit::Tick { tick, .. } => tick,
        other => panic!("not a tick: {other:?}"),
    }
}
