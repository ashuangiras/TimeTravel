//! Moving along a row: the four answers, the pending move across a window load and
//! its handoff, re-targets, cancellation, the blocked-move announcement and its
//! suppression, and the two-span walkthrough (FD N1 to N7, P1 to P4; scenarios 4,
//! 13 to 21, 36 to 38, 44 to 52; AC7.2.3, AC7.4.2, AC7.4.5; the owner's carry-
//! forward: one press survives planned, queued, running and received-but-
//! unapplied; cancelled or superseded work cannot move focus, view or selection;
//! a duplicate is suppressed only by a newer **window** failure that covers the
//! move's **current** target and already raised the alert).
//!
//! Against the stub read model with a settable load stage (`common::stub_model`).
//! Bolt 6, Step 4: written before the behaviour; against the stub these fail.

mod common;

use common::stub_model::{
    LoadStage, StubModel, focus_line, focus_stop, focus_tick, press, press_times,
};
use common::{frac, frames, window};
use timetravel_viewer_core::{
    Direction, Event, FocusMark, FocusSource, Hit, Key, Navigation, OverBudgetKind, Ratio,
    ReadModel, RetryOutcome, RowState, TileStore, Viewport, texts,
};

const FIVE: [u64; 5] = [2, 3, 4, 5, 6];

/// A model, its view and the navigation, driven as the page does.
struct World {
    model: StubModel,
    view: Viewport,
    nav: Navigation,
}

impl World {
    fn new(mut model: StubModel, origin: Ratio, span: Ratio) -> Self {
        let mut view = model.view(origin, span);
        let mut nav = Navigation::default();
        nav.focus_gained(FocusSource::Keyboard, &model, &mut view);
        Self { model, view, nav }
    }

    fn press(&mut self, key: Key) -> bool {
        press(&mut self.nav, key, &self.model, &mut self.view)
    }

    fn times(&mut self, key: Key, count: usize) {
        press_times(&mut self.nav, key, count, &self.model, &mut self.view);
    }

    fn retry(&mut self) -> Option<RetryOutcome> {
        self.nav.retry_pending(&self.model, &mut self.view)
    }

    fn tick(&self) -> Option<(u64, i128)> {
        focus_tick(&self.nav, &self.model)
    }

    fn line(&self) -> String {
        focus_line(&self.nav, &self.model)
    }

    /// The planner's pass after a view change: the plan sees the new view.
    fn replan(&mut self) {
        self.model.set_visible_for(&self.view);
    }

    /// The state the late-arrival tests compare: focus, view, selection and the
    /// counters of announcements.
    fn state(&self) -> (Option<FocusMark>, Viewport, Option<Ratio>, u64) {
        let selected = self
            .nav
            .selection()
            .and_then(|selection| self.model.tick(&selection.position))
            .map(|tick| tick.time().clone());
        (
            focus_stop(&self.nav),
            self.view.clone(),
            selected,
            self.nav.landings(),
        )
    }

    fn blocked_line(&mut self) -> Option<String> {
        self.nav
            .take_blocked_line(false)
            .map(|message| message.line())
    }
}

/// Scenario 13: a 1,000-bar range, rows 2 to 6, exactly bars 442 to 560 loaded,
/// the view bars 559 and 560 (`[53,568,000, 53,760,000)`, `m = 3,840`), the focus
/// the 1/2 tick at frame 53,748,000, the last tick of bar 560 and the last loaded
/// one; with `select` the tick is also selected.
fn scenario_13(select: bool) -> World {
    let model = StubModel::thousand_bars(442, 119);
    let mut world = World::new(model, frames(53_568_000), frames(192_000));
    world.times(Key::Right, 15);
    assert_eq!(world.tick(), Some((2, 53_748_000)));
    if select {
        assert!(world.press(Key::Enter));
    }
    world
}

/// Scenario 13 after the press: Right at the edge of the loaded data starts a
/// pending move; the planner has not run yet (the load is only planned).
fn waiting(select: bool) -> World {
    let mut world = scenario_13(select);
    assert!(world.press(Key::Right));
    world.replan();
    world.model.set_loading(LoadStage::Planned, 561, 679);
    world
}

/// The view after the reveal of scenario 13: `[53,571,840, 53,763,840)`.
fn revealed_view() -> (Ratio, Ratio) {
    (frames(53_571_840), frames(192_000))
}

fn arrive(world: &mut World) {
    world.model.load(window(561, 119, &FIVE));
}

/// The data the scenarios name is in the engine's own tiles (this checks the
/// tests' numbers against the real engine, with no navigation involved).
#[test]
fn moves_the_ticks_the_scenarios_name_are_in_the_engines_tiles() {
    use common::stub_model::tick_hit;
    let wide = StubModel::thousand_bars(442, 119);
    for frame in [53_568_000, 53_664_000, 53_736_000, 53_748_000] {
        tick_hit(&wide, 2, frame);
    }
    let after = StubModel::thousand_bars(561, 119);
    tick_hit(&after, 2, 53_760_000);
    let mut bars = StubModel::new(common::Setup::standard(), (1, 1_000), &FIVE);
    for first in [2, 3, 4] {
        bars.load(window(first, 1, &FIVE));
    }
    // Bar 2's last 1/2 tick, bar 3's first and last, bar 4's first (scenarios 50, 51).
    for (division, frame) in [
        (2, 180_000),
        (2, 192_000),
        (2, 276_000),
        (3, 280_000),
        (2, 288_000),
    ] {
        tick_hit(&bars, division, frame);
    }
    let last = StubModel::new(common::Setup::standard(), (1, 1_000), &FIVE);
    assert_eq!(last.setup.bar, 96_000);
    let seven_eight = StubModel::seven_eight();
    tick_hit(&seven_eight, 1_000, 1_500);
    tick_hit(&seven_eight, 6, 0);
}

// ======================================================================================
// N1 and N2: the four answers
// ======================================================================================

#[test]
fn moves_n1_a_stop_moves_the_focus_reveals_it_and_announces_once() {
    // Bars 442 to 566 are loaded: bar 561's first tick is a stop, not a wait.
    let model = StubModel::thousand_bars(442, 125);
    let mut world = World::new(model, frames(53_568_000), frames(192_000));
    world.times(Key::Right, 15);
    let landings = world.nav.landings();
    assert!(world.press(Key::Right));
    assert_eq!(world.tick(), Some((2, 53_760_000)));
    assert_eq!(world.nav.landings(), landings + 1);
    let (origin, span) = revealed_view();
    assert_eq!(
        (
            world.view.origin().clone(),
            world.view.visible_span().clone()
        ),
        (origin, span)
    );
    assert!(world.nav.pending().is_none());
    // Left walks back to the same tick: strict, one stop at a time.
    assert!(world.press(Key::Left));
    assert_eq!(world.tick(), Some((2, 53_748_000)));
}

#[test]
fn moves_n1_range_end_does_nothing_says_nothing_and_starts_no_move_scenarios_4_45a_52() {
    let model = StubModel::two_bars();
    let mut world = World::new(model, frames(0), frames(192_000));
    let landings = world.nav.landings();
    let before = world.view.clone();
    assert!(
        world.press(Key::Left),
        "a handled key even when nothing moves"
    );
    assert_eq!(world.tick(), Some((2, 0)));
    world.times(Key::Right, 40);
    assert_eq!(world.tick(), Some((2, 180_000)), "the last 1/2 tick");
    let landings_at_end = world.nav.landings();
    assert!(world.press(Key::Right));
    assert_eq!(world.tick(), Some((2, 180_000)));
    assert_eq!(world.nav.landings(), landings_at_end, "nothing announced");
    assert!(world.nav.pending().is_none() && !world.nav.has_queued_blocked());
    assert_eq!(world.blocked_line(), None);
    assert_eq!(world.view, before);
    assert!(landings_at_end > landings);
}

#[test]
fn moves_n1_scenario_19a_a_dense_row_blocks_the_move_and_the_reason_is_announced_once() {
    let mut world = scenario_13(false);
    world.model.dense.insert(2);
    let (before, landings) = (world.view.clone(), world.nav.landings());
    assert!(world.press(Key::Right));
    // Nothing moves, no reveal, no request, no pending move.
    assert_eq!(world.tick(), Some((2, 53_748_000)));
    assert_eq!(world.view, before, "no reveal for a blocked press");
    assert!(world.nav.pending().is_none());
    assert_eq!(
        world.nav.landings(),
        landings,
        "the focus line is never written for it"
    );
    assert!(world.nav.has_queued_blocked());
    assert_eq!(
        world.blocked_line().as_deref(),
        Some("1/2 beat row. zoom in to see ticks")
    );
    assert_eq!(
        world.nav.last_blocked(),
        Some(&(2, "zoom in to see ticks".to_owned())),
        "written when the line is handed out"
    );
    // Pressing Right again announces nothing: the repeat is suppressed.
    assert!(world.press(Key::Right));
    assert_eq!(world.blocked_line(), None);
}

#[test]
fn moves_n1_scenarios_19b_to_19d_an_over_budget_row_announces_its_own_words_once() {
    for (kind, text) in [
        (
            OverBudgetKind::TooBigOnItsOwn,
            texts::too_big_on_its_own(24, 96_000),
        ),
        (
            OverBudgetKind::LeftOutForNow,
            texts::left_out_for_now(12_000),
        ),
        (OverBudgetKind::TooMuchOpen, texts::too_much_open()),
    ] {
        // The focus is the 1/2 tick at 12,000; the row then goes over budget and
        // its tile no longer holds the bar (the snapshot keeps the focus).
        let mut world = World::new(StubModel::two_bars(), frames(0), frames(192_000));
        world.times(Key::Right, 1);
        assert_eq!(world.tick(), Some((2, 12_000)));
        world.model.tiles = TileStore::new();
        world.model.load(window(1, 2, &[3, 4, 5, 6]));
        world.model.set_state(
            2,
            1,
            2,
            RowState::OverBudget {
                kind,
                text: text.clone(),
            },
        );
        let (focus, landings) = (world.nav.focus().cloned(), world.nav.landings());
        assert!(world.press(Key::Right), "{kind:?}");
        assert_eq!(world.nav.focus().cloned(), focus, "{kind:?}: nothing moves");
        assert_eq!(world.nav.landings(), landings);
        assert_eq!(
            world.blocked_line().as_deref(),
            Some(format!("1/2 beat row. {text}").as_str()),
            "{kind:?}"
        );
        assert!(world.press(Key::Right));
        assert_eq!(world.blocked_line(), None, "{kind:?}: once");
    }
}

#[test]
fn moves_n1_scenario_19f_a_status_stop_whose_text_already_carries_the_reason_says_nothing() {
    // The row is dense: focus lands on its status stop whose focus line already
    // says "zoom in to see ticks"; Right and Left are silent (scenario 45c).
    let mut model = StubModel::two_bars();
    // The whole grid is a density band (a finer division is never less dense than
    // a coarser one), so the first row has no tick stop and neither has any
    // other: the skip link lands on the first row's status stop (F6 step 2).
    for division in FIVE {
        model.dense.insert(division);
    }
    let mut view = model.fit_view();
    let mut nav = Navigation::default();
    nav.skip_to_timeline(&model, &mut view);
    assert_eq!(focus_stop(&nav), Some(FocusMark::Status { division: 2 }));
    let landings = nav.landings();
    assert!(press(&mut nav, Key::Right, &model, &mut view));
    assert!(press(&mut nav, Key::Left, &model, &mut view));
    assert_eq!(nav.take_blocked_line(false), None);
    assert_eq!(nav.landings(), landings);
    assert_eq!(focus_stop(&nav), Some(FocusMark::Status { division: 2 }));
}

#[test]
fn moves_n1_a_stale_status_stop_speaks_the_newer_reason_scenario_45c_last_clause() {
    // The status stop was produced while the row was loaded ("No tick of this row
    // is in view ..."); the row has since become a density band: a Left or Right
    // from the stale stop is judged by the row's current state.
    let mut model = StubModel::two_bars();
    let mut view = model.view(frames(1_000), frames(164));
    let mut nav = Navigation::default();
    nav.skip_to_timeline(&model, &mut view);
    assert_eq!(focus_stop(&nav), Some(FocusMark::Status { division: 2 }));
    model.dense.insert(2);
    assert!(press(&mut nav, Key::Right, &model, &mut view));
    assert_eq!(
        nav.take_blocked_line(false)
            .map(|message| message.line())
            .as_deref(),
        Some("1/2 beat row. zoom in to see ticks")
    );
}

#[test]
fn moves_n1_n2_scenario_13_beyond_starts_a_pending_move_and_reveals_the_first_frame_of_the_bar() {
    let mut world = scenario_13(true);
    let selection = world.nav.selection().cloned();
    let (focus, landings) = (world.nav.focus().cloned(), world.nav.landings());
    let action = world.nav.action();
    assert!(world.press(Key::Right));
    // The focus stays; the move is recorded with the evidence counter at its start.
    assert_eq!(world.nav.focus().cloned(), focus);
    let pending = world.nav.pending().expect("a pending move").clone();
    assert_eq!(pending.direction, Direction::Right);
    assert_eq!(pending.target_bar, 561);
    assert_eq!(
        pending.from,
        focus.map(|focus| focus.stop).expect("a focus")
    );
    assert_eq!(pending.failure_serial, 0);
    assert_eq!(pending.action, world.nav.action());
    assert_eq!(pending.action, action + 1);
    // The first frame of bar 561 is revealed: [53,571,840, 53,763,840).
    let (origin, span) = revealed_view();
    assert_eq!(
        (
            world.view.origin().clone(),
            world.view.visible_span().clone()
        ),
        (origin, span)
    );
    // Nothing is announced while it waits, and the selection is untouched.
    assert_eq!(world.nav.landings(), landings);
    assert!(!world.nav.has_queued_blocked());
    assert_eq!(world.nav.selection().cloned(), selection);
}

#[test]
fn moves_n2_when_the_point_is_already_in_view_the_view_does_not_move() {
    // Bars 559 to 562 in view (m = 7,680): the first frame of bar 561 is already
    // inside the band; the move still starts and the view stays.
    let model = StubModel::thousand_bars(442, 119);
    let mut world = World::new(model, frames(53_568_000), frames(384_000));
    world.times(Key::Right, 15);
    assert_eq!(world.tick(), Some((2, 53_748_000)));
    let before = world.view.clone();
    assert!(world.press(Key::Right));
    assert_eq!(
        world.nav.pending().map(|pending| pending.target_bar),
        Some(561)
    );
    assert_eq!(world.view, before);
}

// ======================================================================================
// N3: the pending move's life
// ======================================================================================

#[test]
fn moves_n3_scenario_14_a_slow_answer_completes_the_move_with_nothing_else_pressed() {
    let mut world = waiting(true);
    let selection = world.nav.selection().cloned();
    let landings = world.nav.landings();
    // However late the answer comes the move waits, silently.
    world.model.set_loading(LoadStage::Queued, 561, 679);
    for _ in 0..5 {
        assert_eq!(world.retry(), Some(RetryOutcome::Waiting));
        assert_eq!(world.nav.landings(), landings);
    }
    arrive(&mut world);
    assert_eq!(world.retry(), Some(RetryOutcome::Completed));
    assert_eq!(world.tick(), Some((2, 53_760_000)));
    assert_eq!(
        world.nav.landings(),
        landings + 1,
        "the focus line is announced once"
    );
    let (origin, span) = revealed_view();
    assert_eq!(
        (
            world.view.origin().clone(),
            world.view.visible_span().clone()
        ),
        (origin, span),
        "already inside the margin: no further pan"
    );
    assert!(world.nav.pending().is_none());
    assert_eq!(world.retry(), None, "nothing left to retry");
    assert_eq!(
        world
            .nav
            .selection()
            .map(|selection| selection.position.clone()),
        selection.map(|selection| selection.position),
        "the selection is untouched"
    );
    assert!(!world.nav.has_queued_blocked());
}

#[test]
fn moves_n3_one_press_survives_planned_queued_running_and_received_but_unapplied() {
    let mut world = waiting(true);
    let before = world.state();
    // The handoff of one load, retried at each stage and several times in each.
    for stage in [
        LoadStage::Planned,
        LoadStage::Queued,
        LoadStage::Running,
        LoadStage::ReceivedUnapplied,
    ] {
        world.model.set_loading(stage, 561, 679);
        for _ in 0..3 {
            assert_eq!(world.retry(), Some(RetryOutcome::Waiting), "{stage:?}");
            assert!(
                world.nav.pending().is_some(),
                "{stage:?}: the press survives"
            );
            assert_eq!(
                world.state(),
                before,
                "{stage:?}: nothing moves while it waits"
            );
        }
    }
    // Applied: the tile is held and the one press completes.
    arrive(&mut world);
    assert_eq!(world.retry(), Some(RetryOutcome::Completed));
    assert_eq!(world.tick(), Some((2, 53_760_000)));
}

#[test]
fn moves_n3_a_retry_right_after_the_moves_own_reveal_waits_because_the_load_is_only_planned() {
    // The page runs the planner first and then `retry_pending`, and once more right
    // after the move's own reveal, when the waiting slot is not filled yet. The
    // answer reads the live plan: planned counts.
    let mut world = scenario_13(false);
    assert!(world.press(Key::Right));
    world.model.set_loading(LoadStage::Planned, 561, 679);
    assert_eq!(world.retry(), Some(RetryOutcome::Waiting));
    assert!(world.nav.pending().is_some());
}

#[test]
fn moves_n3_a_stalled_wait_exits_silently_with_no_effect_on_focus_view_or_selection() {
    // The bar is Waiting in the plan but nothing is outstanding for it (a lower
    // window failed or was suppressed): the move exits at once.
    let mut world = waiting(true);
    world.model.set_loading(LoadStage::Idle, 561, 679);
    let before = world.state();
    assert_eq!(world.retry(), Some(RetryOutcome::Exited));
    assert!(world.nav.pending().is_none());
    assert_eq!(world.state(), before);
    assert!(!world.nav.has_queued_blocked(), "silent");
    assert_eq!(world.retry(), None);
}

#[test]
fn moves_n3_scenario_20_a_repeated_press_replaces_the_move_with_an_identical_new_one() {
    let mut world = waiting(false);
    world.model.set_loading(LoadStage::Queued, 561, 679);
    let first = world.nav.pending().cloned().expect("a move");
    assert!(world.press(Key::Right));
    let second = world.nav.pending().cloned().expect("a new move");
    assert_eq!(
        (second.direction, second.target_bar),
        (first.direction, first.target_bar)
    );
    assert_eq!(second.action, first.action + 1, "a newer navigation action");
    // One load only: the same request is outstanding, and the one press completes.
    arrive(&mut world);
    assert_eq!(world.retry(), Some(RetryOutcome::Completed));
    assert_eq!(world.tick(), Some((2, 53_760_000)));
    assert_eq!(world.retry(), None);
}

/// What must hold after a cause cancelled the move and the window then arrives:
/// nothing moves the focus, the view or the selection.
fn assert_late_arrival_moves_nothing(world: &mut World, cause: &str) {
    assert!(world.nav.pending().is_none(), "{cause}: the move is gone");
    let before = world.state();
    arrive(world);
    assert_eq!(world.retry(), None, "{cause}");
    assert_eq!(
        world.state(),
        before,
        "{cause}: focus, view, selection and text"
    );
    assert!(!world.nav.has_queued_blocked(), "{cause}");
}

#[test]
fn moves_n3_scenario_15_a_newer_key_invalidates_the_move_and_the_late_window_changes_nothing() {
    let mut world = waiting(true);
    assert!(world.press(Key::Left));
    assert_eq!(world.tick(), Some((2, 53_736_000)), "one tick to the left");
    assert_late_arrival_moves_nothing(&mut world, "Left");
}

#[test]
fn moves_n3_scenario_16_a_blur_invalidates_the_move_and_the_late_window_moves_nothing() {
    let mut world = waiting(true);
    world.nav.focus_lost();
    assert!(!world.nav.timeline_has_focus());
    assert_late_arrival_moves_nothing(&mut world, "blur");
}

#[test]
fn moves_n3_scenario_17_a_changed_update_clears_the_move_the_focus_and_the_selection_logic_only() {
    // Pure logic: the Update grid button blurs the canvas first (scenario 16), so
    // the page cannot produce this case alone.
    let mut world = waiting(true);
    world.nav.on_event(
        &Event::SettingsApplied { changed: true },
        &world.model,
        &world.view,
    );
    assert!(
        world.nav.selection().is_none(),
        "cleared with the selection (S2)"
    );
    assert_late_arrival_moves_nothing(&mut world, "changed update");
}

#[test]
fn moves_n3_scenario_18_removing_the_focused_row_invalidates_the_move_logic_only() {
    let mut world = waiting(false);
    world.model.rows.retain(|&row| row != 2);
    let remaining = world.model.rows.clone();
    world.nav.on_event(
        &Event::RowsRemoved {
            division: 2,
            remaining,
        },
        &world.model,
        &world.view,
    );
    // The focus moved to the 1/3 row by N5 (the anchor 53,748,000 is not a 1/3
    // tick, so its first visible tick).
    assert!(matches!(
        focus_stop(&world.nav),
        Some(FocusMark::Tick(tick)) if tick.division == 3
    ));
    assert_late_arrival_moves_nothing(&mut world, "removed row");
}

#[test]
fn moves_n3_scenario_44_every_other_change_of_the_view_invalidates_the_move() {
    // A wheel turn, a drag, the scrollbar, Zoom in, Zoom out and Fit range are all
    // "a change of the view that is not the move's own".
    for cause in [
        "wheel",
        "drag",
        "scrollbar",
        "Zoom in",
        "Zoom out",
        "Fit range",
    ] {
        let mut world = waiting(true);
        // The page changes the view, then tells Navigation.
        match cause {
            "Zoom in" => {
                world
                    .view
                    .zoom_at(&frames(53_600_000), timetravel_viewer_core::Zoom::In);
            }
            "Fit range" => {
                world.view.fit_range();
            }
            _ => {
                world.view.pan_by(40);
            }
        }
        world.nav.view_changed_by_other();
        assert_late_arrival_moves_nothing(&mut world, cause);
    }
}

#[test]
fn moves_n3_z4_every_view_key_invalidates_a_pending_move_and_none_changes_the_focus_line() {
    for key in [
        Key::ZoomIn,
        Key::ZoomOut,
        Key::Fit,
        Key::PanEarlier,
        Key::PanLater,
        Key::Home,
        Key::End,
    ] {
        let mut world = waiting(false);
        let (line, landings) = (world.line(), world.nav.landings());
        assert!(world.press(key), "{key:?}");
        assert_eq!(world.line(), line, "{key:?}: the focus line is unchanged");
        assert_eq!(world.nav.landings(), landings, "{key:?}");
        assert_late_arrival_moves_nothing(&mut world, &format!("{key:?}"));
    }
}

#[test]
fn moves_n3_a_row_added_or_removed_elsewhere_and_an_unchanged_update_leave_the_move_in_place() {
    let mut world = waiting(false);
    world.model.set_loading(LoadStage::Queued, 561, 679);
    world
        .nav
        .on_event(&Event::RowsAdded { division: 7 }, &world.model, &world.view);
    world.model.rows.retain(|&row| row != 5);
    let remaining = world.model.rows.clone();
    world.nav.on_event(
        &Event::RowsRemoved {
            division: 5,
            remaining,
        },
        &world.model,
        &world.view,
    );
    world.nav.on_event(
        &Event::SettingsApplied { changed: false },
        &world.model,
        &world.view,
    );
    assert!(world.nav.pending().is_some(), "still pending");
    assert_eq!(world.retry(), Some(RetryOutcome::Waiting));
    arrive(&mut world);
    assert_eq!(world.retry(), Some(RetryOutcome::Completed));
}

// ---- status-stop origins and re-targets --------------------------------------------

/// A 1,000-bar range with only bar 1 loaded, the 1/`division` row's status stop
/// focused in a view of 164 frames whose centre is `anchor`.
fn status_world(origin: i128, rows_down: usize) -> World {
    let mut model = StubModel::new(common::Setup::standard(), (1, 1_000), &FIVE);
    model.load(window(1, 1, &FIVE));
    let view = model.view(frames(origin), frames(164));
    let mut nav = Navigation::default();
    // A click on the 1/2 row's label (FD H1, A2) puts the focus on its status
    // stop with the view centre as the anchor, whichever other rows have a tick
    // in view: the skip link would land on the first tick of the first row that
    // has one (F6 step 2), which at the view [90,000, 90,164) is the 1/4 row's.
    nav.click_hit(&Hit::RowLabel { division: 2 }, &model, &view);
    let mut world = World { model, view, nav };
    world.times(Key::Down, rows_down);
    world
}

#[test]
fn moves_scenario_48_a_status_stop_at_a_window_edge_never_skips_the_unheld_bar() {
    let mut world = status_world(90_000, 0);
    assert_eq!(
        focus_stop(&world.nav),
        Some(FocusMark::Status { division: 2 })
    );
    assert_eq!(
        world.nav.focus().map(|focus| focus.snapshot.anchor.clone()),
        Some(frames(90_082))
    );
    let landings = world.nav.landings();
    assert!(world.press(Key::Right));
    // Beyond bar 2, with `from` the status stop; the first frame of bar 2 is
    // revealed: [95,839.28, 96,003.28).
    let pending = world.nav.pending().cloned().expect("a move");
    assert_eq!(
        (pending.direction, pending.target_bar),
        (Direction::Right, 2)
    );
    assert_eq!(pending.from, FocusMark::Status { division: 2 });
    assert_eq!(*world.view.origin(), frac(2_395_982, 25));
    world.replan();
    world.model.set_loading(LoadStage::Queued, 2, 2);
    assert_eq!(world.retry(), Some(RetryOutcome::Waiting));
    assert_eq!(
        world.nav.landings(),
        landings,
        "no key is dead and nothing is announced"
    );
    world.model.load(window(2, 1, &FIVE));
    assert_eq!(world.retry(), Some(RetryOutcome::Completed));
    assert_eq!(world.tick(), Some((2, 96_000)));
    assert_eq!(
        *world.view.origin(),
        frac(2_395_982, 25),
        "at the right margin: no further pan"
    );
    assert_eq!(world.nav.landings(), landings + 1);
}

#[test]
fn moves_scenario_49_the_origin_in_an_unheld_bar_waits_in_place_and_completes_with_a_minimal_pan() {
    // The view was panned to bar 3 (not loaded); the focus is the 1/3 row's status
    // stop (Down from the first row's); the anchor is the view centre 272,082.
    let mut world = status_world(272_000, 1);
    assert_eq!(
        focus_stop(&world.nav),
        Some(FocusMark::Status { division: 3 })
    );
    assert!(world.press(Key::Right));
    let pending = world.nav.pending().cloned().expect("a move");
    assert_eq!(
        pending.target_bar, 3,
        "the walk starts at the origin's own bar"
    );
    assert_eq!(
        *world.view.origin(),
        frames(272_000),
        "the origin point is in the band: no pan"
    );
    world.replan();
    world.model.set_loading(LoadStage::Queued, 3, 3);
    assert_eq!(world.retry(), Some(RetryOutcome::Waiting), "silently");
    world.model.load(window(3, 1, &FIVE));
    assert_eq!(world.retry(), Some(RetryOutcome::Completed));
    assert_eq!(
        world.tick(),
        Some((3, 280_000)),
        "the first 1/3 tick at or after 272,082"
    );
    assert_eq!(
        *world.view.origin(),
        frac(6_995_982, 25),
        "[279,839.28, 280,003.28)"
    );
}

#[test]
fn moves_scenario_49_a_later_wheel_turn_invalidates_it() {
    let mut world = status_world(272_000, 1);
    assert!(world.press(Key::Right));
    world.view.pan_by(-30);
    world.nav.view_changed_by_other();
    assert!(world.nav.pending().is_none());
    let before = world.state();
    world.model.load(window(3, 1, &FIVE));
    assert_eq!(world.retry(), None);
    assert_eq!(world.state(), before);
}

#[test]
fn moves_scenario_50_a_loaded_bar_without_a_stop_re_targets_the_same_move_to_the_next_unheld_bar() {
    let mut world = status_world(282_000, 0);
    assert_eq!(
        focus_stop(&world.nav),
        Some(FocusMark::Status { division: 2 })
    );
    assert!(world.press(Key::Right));
    let first = world.nav.pending().cloned().expect("a move");
    assert_eq!(first.target_bar, 3);
    assert_eq!(
        *world.view.origin(),
        frames(282_000),
        "the origin point itself, in the band"
    );
    world.replan();
    world.model.set_loading(LoadStage::Queued, 3, 3);
    assert_eq!(world.retry(), Some(RetryOutcome::Waiting));
    // The window holds exactly bar 3: its last 1/2 tick is 276,000, before the anchor.
    world.model.load(window(3, 1, &FIVE));
    assert_eq!(world.retry(), Some(RetryOutcome::Advanced));
    let second = world.nav.pending().cloned().expect("the same move");
    assert_eq!(second.target_bar, 4);
    assert_eq!(
        second.action, first.action,
        "the same move, the same action"
    );
    assert_eq!(
        *world.view.origin(),
        frac(7_195_982, 25),
        "bar 4's start: [287,839.28, 288,003.28)"
    );
    world.replan();
    world.model.set_loading(LoadStage::Queued, 4, 4);
    assert_eq!(
        world.retry(),
        Some(RetryOutcome::Waiting),
        "never left inert"
    );
    world.model.load(window(4, 1, &FIVE));
    assert_eq!(world.retry(), Some(RetryOutcome::Completed));
    assert_eq!(world.tick(), Some((2, 288_000)));
    assert_eq!(
        *world.view.origin(),
        frac(7_195_982, 25),
        "at the right margin: no further pan"
    );
}

/// Scenario 51: the 1/2 row's tick at 192,000 (the first of bar 3) is the focus in
/// `[191,968, 192,132)`; bar 3's tile has been evicted; Left.
fn scenario_51() -> World {
    let mut model = StubModel::new(common::Setup::standard(), (1, 1_000), &FIVE);
    model.load(window(3, 1, &FIVE));
    let mut world = World::new(model, frames(191_968), frames(164));
    assert_eq!(world.tick(), Some((2, 192_000)));
    world.model.tiles = TileStore::new();
    world.model.load(window(1, 1, &FIVE));
    world
}

#[test]
fn moves_scenario_51_left_from_an_evicted_tick_waits_then_re_targets_to_the_earlier_bar() {
    let mut world = scenario_51();
    assert!(world.press(Key::Left));
    let first = world.nav.pending().cloned().expect("a move");
    assert_eq!((first.direction, first.target_bar), (Direction::Left, 3));
    assert_eq!(
        *world.view.origin(),
        frames(191_968),
        "the origin point is in the band: no pan"
    );
    world.replan();
    world.model.set_loading(LoadStage::Queued, 3, 3);
    assert_eq!(world.retry(), Some(RetryOutcome::Waiting));
    // A window holding exactly bar 3: nothing before 192,000 in it, bar 2 unheld.
    world.model.load(window(3, 1, &FIVE));
    assert_eq!(world.retry(), Some(RetryOutcome::Advanced));
    let second = world.nav.pending().cloned().expect("the same move");
    assert_eq!(
        (second.target_bar, second.action),
        (2, first.action),
        "it never goes back to bar 3"
    );
    // Bar 2's last frame, 191,999, is revealed by N4's tick rule: it is already
    // inside the band [191,971.28, 192,128.72], so the view stays put (erratum of
    // 2026-12-02 to scenario 51, which had put it at origin + span - m).
    assert!(world.view.contains(&frames(191_999)));
    assert_eq!(
        *world.view.origin(),
        frames(191_968),
        "no pan at the re-target"
    );
    world.replan();
    world.model.set_loading(LoadStage::Queued, 2, 2);
    assert_eq!(world.retry(), Some(RetryOutcome::Waiting));
    world.model.load(window(2, 1, &FIVE));
    assert_eq!(world.retry(), Some(RetryOutcome::Completed));
    assert_eq!(world.tick(), Some((2, 180_000)), "bar 2's last 1/2 tick");
    assert_eq!(
        *world.view.origin(),
        frac(4_499_918, 25),
        "N4 puts the tick on the left band edge: [179,996.72, 180,160.72)"
    );
}

#[test]
fn moves_scenario_52_no_ping_pong_a_wanted_bar_behind_the_target_never_re_targets_backwards() {
    let mut world = scenario_51();
    assert!(world.press(Key::Left));
    world.replan();
    world.model.set_loading(LoadStage::Queued, 3, 3);
    world.model.load(window(3, 1, &FIVE));
    assert_eq!(world.retry(), Some(RetryOutcome::Advanced));
    assert_eq!(
        world.nav.pending().map(|pending| pending.target_bar),
        Some(2)
    );
    // Bar 3's tile is evicted again: the answer points at bar 3, behind the
    // target. The move keeps its target and waits.
    world.model.tiles = TileStore::new();
    world.model.load(window(1, 1, &FIVE));
    world.replan();
    world.model.set_loading(LoadStage::Queued, 2, 2);
    assert_eq!(world.retry(), Some(RetryOutcome::Waiting));
    assert_eq!(
        world.nav.pending().map(|pending| pending.target_bar),
        Some(2)
    );
    // The target loads while bar 3 stays evicted: no load can satisfy the move, so
    // it exits silently rather than going back.
    world.model.tiles = TileStore::new();
    world.model.load(window(1, 1, &FIVE));
    world.model.load(window(2, 1, &FIVE));
    let before = world.state();
    assert_eq!(world.retry(), Some(RetryOutcome::Exited));
    assert!(world.nav.pending().is_none());
    assert_eq!(world.state(), before);
    assert!(!world.nav.has_queued_blocked());
}

#[test]
fn moves_scenario_52_every_retry_has_exactly_one_outcome_and_the_range_edge_is_silent() {
    // Range edge, Right: the anchor 95,995,000 in bar 1,000 (held); no stop at or
    // after it and no bar 1,001.
    let mut model = StubModel::new(common::Setup::standard(), (1, 1_000), &FIVE);
    model.load(window(1_000, 1, &FIVE));
    let mut view = model.view(frames(95_994_918), frames(164));
    let mut nav = Navigation::default();
    nav.skip_to_timeline(&model, &mut view);
    let landings = nav.landings();
    assert!(press(&mut nav, Key::Right, &model, &mut view));
    assert!(nav.pending().is_none() && !nav.has_queued_blocked());
    assert_eq!(nav.landings(), landings);
    // Range edge, Left (strict): the tick at frame 0 of bar 1, which is held.
    let mut first = StubModel::new(common::Setup::standard(), (1, 1_000), &FIVE);
    first.load(window(1, 1, &FIVE));
    let mut view = first.view(frames(0), frames(192_000));
    let mut nav = Navigation::default();
    nav.focus_gained(FocusSource::Keyboard, &first, &mut view);
    assert!(press(&mut nav, Key::Left, &first, &mut view));
    assert!(nav.pending().is_none() && !nav.has_queued_blocked());

    // A retry that finds the range ended: the move exits silently.
    let mut model = StubModel::new(common::Setup::standard(), (1, 2), &FIVE);
    model.load(window(1, 1, &FIVE));
    let mut world = World::new(model, frames(0), frames(96_000));
    world.times(Key::Right, 7);
    assert_eq!(world.tick(), Some((2, 84_000)));
    assert!(world.press(Key::Right));
    assert!(
        world.nav.pending().is_some(),
        "bar 2 is in the range and not held"
    );
    world.model.range_bars = (1, 1);
    assert_eq!(world.retry(), Some(RetryOutcome::Exited));
    assert!(!world.nav.has_queued_blocked());
}

#[test]
fn moves_n3_a_target_that_stops_being_waiting_or_ticks_drops_the_move_without_moving_anything() {
    // LoadFailed (W5b), any over-budget kind and Dense never load by themselves.
    for state in [
        RowState::LoadFailed,
        RowState::Dense,
        RowState::OverBudget {
            kind: OverBudgetKind::TooMuchOpen,
            text: texts::too_much_open(),
        },
    ] {
        let mut world = waiting(true);
        world.model.set_loading(LoadStage::Idle, 561, 679);
        for division in FIVE {
            world.model.set_state(division, 561, 561, state.clone());
        }
        let before = world.state();
        assert_eq!(world.retry(), Some(RetryOutcome::Dropped), "{state:?}");
        assert!(world.nav.pending().is_none());
        assert_eq!(
            world.state(),
            before,
            "{state:?}: focus, view and selection unchanged"
        );
        assert_eq!(world.retry(), None);
    }
}

// ======================================================================================
// N7: a blocked move says why once, and when it is suppressed
// ======================================================================================

/// The move of scenario 13 dropped as `LoadFailed` for bar 561: returns the world
/// after the drop with the line (if any) it queued.
fn dropped_after(failure: impl FnOnce(&mut StubModel)) -> (World, Option<String>) {
    let mut world = waiting(false);
    world.model.set_loading(LoadStage::Idle, 561, 679);
    failure(&mut world.model);
    for division in FIVE {
        world
            .model
            .set_state(division, 561, 561, RowState::LoadFailed);
    }
    assert_eq!(world.retry(), Some(RetryOutcome::Dropped));
    let line = world.blocked_line();
    (world, line)
}

const FAILED_LINE: &str = "1/2 beat row. Ticks could not be loaded for these bars.";

#[test]
fn n7_scenario_19_a_newer_window_failure_covering_the_target_suppresses_the_line() {
    // U5's alert "Ticks could not be loaded." was raised for this very failure.
    let (world, line) = dropped_after(|model| {
        assert_eq!(model.fail_window(561, 679, &FIVE), 1);
    });
    assert_eq!(line, None, "one announcement per cause");
    assert!(world.nav.last_blocked().is_none());
    assert!(world.nav.pending().is_none());
}

#[test]
fn n7_scenario_19g_the_alert_long_gone_a_later_press_announces_once_and_repeats_are_silent() {
    let (mut world, line) = dropped_after(|model| {
        model.fail_window(561, 679, &FIVE);
    });
    assert_eq!(line, None);
    // Later: the same tick, Right again. The bar is LoadFailed: Blocked at the press.
    assert!(world.press(Key::Right));
    assert!(world.nav.pending().is_none(), "blocked, not pending");
    assert_eq!(world.blocked_line().as_deref(), Some(FAILED_LINE));
    assert!(world.press(Key::Right));
    assert_eq!(
        world.blocked_line(),
        None,
        "a further press announces nothing"
    );
}

#[test]
fn n7_scenario_19h_only_a_newer_covering_window_failure_of_that_row_suppresses() {
    // (a) a row, pin or membership failure is in U5's failed set but not in the
    // window map: nothing covers the target.
    let (_, line) = dropped_after(|_| {});
    assert_eq!(
        line.as_deref(),
        Some(FAILED_LINE),
        "(a) not a window failure"
    );
    // (b) a window that does not cover bar 561.
    let (_, line) = dropped_after(|model| {
        model.fail_window(560, 560, &FIVE);
    });
    assert_eq!(
        line.as_deref(),
        Some(FAILED_LINE),
        "(b) does not cover the target"
    );
    // (b') a window that covers bar 561 but does not list the row.
    let (_, line) = dropped_after(|model| {
        model.fail_window(561, 679, &[3, 4, 5, 6]);
    });
    assert_eq!(
        line.as_deref(),
        Some(FAILED_LINE),
        "(b') does not list the row"
    );
    // (d) cleared (a new epoch, a row change or a dropped tentative row) before the
    // move was dropped: the entry is gone.
    let (_, line) = dropped_after(|model| {
        model.fail_window(561, 679, &FIVE);
        model.clear_failures();
    });
    assert_eq!(line.as_deref(), Some(FAILED_LINE), "(d) cleared");
}

#[test]
fn n7_scenario_19h_c_a_failure_older_than_the_move_does_not_suppress() {
    // The window failed (serial 1) before the key press; the move records the
    // counter at its start (1), so the entry's serial is not greater than it.
    let mut world = scenario_13(false);
    assert_eq!(world.model.fail_window(561, 679, &FIVE), 1);
    assert!(world.press(Key::Right));
    assert_eq!(
        world.nav.pending().map(|pending| pending.failure_serial),
        Some(1)
    );
    world.replan();
    world.model.set_loading(LoadStage::Idle, 561, 679);
    for division in FIVE {
        world
            .model
            .set_state(division, 561, 561, RowState::LoadFailed);
    }
    assert_eq!(world.retry(), Some(RetryOutcome::Dropped));
    assert_eq!(world.blocked_line().as_deref(), Some(FAILED_LINE));
}

#[test]
fn n7_scenario_52_a_re_targeted_move_is_judged_against_its_current_target_and_its_start_serial() {
    // Scenario 51, then the window for bar 2 fails: a failure newer than the move
    // that covers the re-targeted bar 2 suppresses the line.
    let mut world = scenario_51();
    assert!(world.press(Key::Left));
    world.replan();
    world.model.set_loading(LoadStage::Queued, 3, 3);
    world.model.load(window(3, 1, &FIVE));
    assert_eq!(world.retry(), Some(RetryOutcome::Advanced));
    world.replan();
    world.model.set_loading(LoadStage::Idle, 2, 2);
    assert_eq!(
        world.model.fail_window(1, 2, &FIVE),
        1,
        "covers bar 2, newer than the move"
    );
    for division in FIVE {
        world.model.set_state(division, 2, 2, RowState::LoadFailed);
    }
    assert_eq!(world.retry(), Some(RetryOutcome::Dropped));
    assert_eq!(
        world.blocked_line(),
        None,
        "suppressed: the alert was heard"
    );

    // A bar 2 that is over budget raised no alert: the line is announced.
    let mut world = scenario_51();
    assert!(world.press(Key::Left));
    world.replan();
    world.model.set_loading(LoadStage::Queued, 3, 3);
    world.model.load(window(3, 1, &FIVE));
    assert_eq!(world.retry(), Some(RetryOutcome::Advanced));
    world.replan();
    world.model.set_loading(LoadStage::Idle, 2, 2);
    world.model.set_state(
        2,
        2,
        2,
        RowState::OverBudget {
            kind: OverBudgetKind::TooMuchOpen,
            text: texts::too_much_open(),
        },
    );
    assert_eq!(world.retry(), Some(RetryOutcome::Dropped));
    assert_eq!(
        world.blocked_line().as_deref(),
        Some("1/2 beat row. Not loaded: too much is open at this zoom. Zoom in or out.")
    );
}

/// Bolt 6 repair (Step 23): the move's original window loads and holds no stop,
/// and the bar that now blocks it, a different one, is already `LoadFailed`.
/// Scenario 51's setup: Left from the first tick of bar 3 (bar 3 evicted), the
/// original target is bar 3; once bar 3 loads nothing lies before 192,000 in it,
/// so the answer is `Blocked { bar: 2 }`. `before_press` and `after_press`
/// configure the failure map around the key press (the move records the counter
/// at its start).
fn dropped_at_the_blocking_bar(
    before_press: impl FnOnce(&mut StubModel),
    after_press: impl FnOnce(&mut StubModel),
) -> (World, Option<String>) {
    let mut world = scenario_51();
    before_press(&mut world.model);
    assert!(world.press(Key::Left));
    assert_eq!(
        world.nav.pending().map(|pending| pending.target_bar),
        Some(3),
        "the original target"
    );
    world.replan();
    world.model.set_loading(LoadStage::Queued, 3, 3);
    assert_eq!(world.retry(), Some(RetryOutcome::Waiting));
    world.model.load(window(3, 1, &FIVE));
    world.model.set_loading(LoadStage::Idle, 3, 3);
    after_press(&mut world.model);
    for division in FIVE {
        world.model.set_state(division, 2, 2, RowState::LoadFailed);
    }
    assert_eq!(world.retry(), Some(RetryOutcome::Dropped));
    let line = world.blocked_line();
    (world, line)
}

const BAR_2_FAILED_LINE: &str = "1/2 beat row. Ticks could not be loaded for these bars.";

#[test]
fn n7_repair_a_newer_window_failure_covering_the_blocking_bar_suppresses_the_line() {
    // The window for bars 1 to 2 failed after the press and raised the alert; the
    // move's own original window (bar 3) loaded fine, so the failure covers the
    // blocking bar 2 and not the original target.
    let (world, line) = dropped_at_the_blocking_bar(
        |_| {},
        |model| {
            assert_eq!(model.fail_window(1, 2, &FIVE), 1);
        },
    );
    assert_eq!(line, None, "the alert for bar 2 was already heard");
    assert!(world.nav.last_blocked().is_none() && world.nav.pending().is_none());
}

#[test]
fn n7_repair_an_unrelated_older_row_pin_or_membership_failure_leaves_the_line_eligible() {
    // (a) no window failure at all (a row, pin or membership failure never enters
    // the window map).
    let (_, line) = dropped_at_the_blocking_bar(|_| {}, |_| {});
    assert_eq!(
        line.as_deref(),
        Some(BAR_2_FAILED_LINE),
        "(a) no window failure"
    );
    // (b) a newer window failure that covers only the original target, not the
    // blocking bar: unrelated to what blocks the move.
    let (_, line) = dropped_at_the_blocking_bar(
        |_| {},
        |model| {
            model.fail_window(3, 3, &FIVE);
        },
    );
    assert_eq!(
        line.as_deref(),
        Some(BAR_2_FAILED_LINE),
        "(b) covers bar 3 only"
    );
    // (c) a failure of bar 2 older than the move.
    let (_, line) = dropped_at_the_blocking_bar(
        |model| {
            assert_eq!(model.fail_window(1, 2, &FIVE), 1);
        },
        |_| {},
    );
    assert_eq!(line.as_deref(), Some(BAR_2_FAILED_LINE), "(c) older");
    // (d) a newer failure of bar 2 that does not list the row.
    let (_, line) = dropped_at_the_blocking_bar(
        |_| {},
        |model| {
            model.fail_window(1, 2, &[3, 4, 5, 6]);
        },
    );
    assert_eq!(line.as_deref(), Some(BAR_2_FAILED_LINE), "(d) another row");
    // (e) the entry was cleared (a new epoch, a row change) before the drop.
    let (_, line) = dropped_at_the_blocking_bar(
        |_| {},
        |model| {
            model.fail_window(1, 2, &FIVE);
            model.clear_failures();
        },
    );
    assert_eq!(line.as_deref(), Some(BAR_2_FAILED_LINE), "(e) cleared");
}

#[test]
fn n7_scenario_47_the_reason_is_announced_on_the_first_press_and_again_only_after_the_focus_lands_elsewhere()
 {
    let mut world = scenario_13(false);
    world.model.dense.insert(2);
    world.times(Key::Right, 3);
    assert_eq!(
        world.blocked_line().as_deref(),
        Some("1/2 beat row. zoom in to see ticks")
    );
    assert_eq!(world.blocked_line(), None);
    // Down and back Up: the focus lands on a different stop and returns.
    world.model.dense.remove(&2);
    world.times(Key::Down, 1);
    world.times(Key::Up, 1);
    world.model.dense.insert(2);
    world.times(Key::Right, 1);
    assert_eq!(
        world.blocked_line().as_deref(),
        Some("1/2 beat row. zoom in to see ticks"),
        "announced again once"
    );
}

#[test]
fn n7_repeats_speak_again_after_a_view_key_a_changed_status_text_or_a_completed_move() {
    // Any view key resets the suppression: `+` then `-` and a new blocked press.
    let mut world = scenario_13(false);
    world.model.dense.insert(2);
    world.times(Key::Right, 1);
    assert!(world.blocked_line().is_some());
    world.times(Key::Right, 1);
    assert_eq!(world.blocked_line(), None);
    world.times(Key::ZoomIn, 1);
    world.times(Key::ZoomOut, 1);
    world.times(Key::Right, 1);
    assert!(world.blocked_line().is_some(), "a view key re-arms it");
    // A changed status text: the same row now says something else.
    world.model.dense.remove(&2);
    world.model.visible_bars = (559, 561);
    world.model.set_state(2, 559, 561, RowState::LoadFailed);
    world.times(Key::Right, 1);
    assert_eq!(
        world.blocked_line().as_deref(),
        Some("1/2 beat row. Ticks could not be loaded for these bars.")
    );
}

#[test]
fn n7_the_line_waits_one_frame_when_a_selection_announcement_shares_the_batch() {
    let mut world = scenario_13(false);
    world.model.dense.insert(2);
    world.times(Key::Right, 1);
    assert!(world.nav.has_queued_blocked());
    // The frame's batch already holds a selection-cleared or unverified line.
    assert_eq!(
        world.nav.take_blocked_line(true),
        None,
        "carried to the next frame"
    );
    assert!(
        world.nav.has_queued_blocked(),
        "neither replaced, lost nor doubled"
    );
    assert!(
        world.nav.last_blocked().is_none(),
        "last_blocked is written when appended"
    );
    let line = world
        .nav
        .take_blocked_line(false)
        .map(|message| message.line());
    assert_eq!(line.as_deref(), Some("1/2 beat row. zoom in to see ticks"));
    assert!(!world.nav.has_queued_blocked());
    assert!(world.nav.last_blocked().is_some());
    assert_eq!(world.nav.take_blocked_line(false), None, "doubled never");
}

#[test]
fn n7_a_queued_line_is_dropped_by_a_view_key_a_new_press_or_a_landing_on_another_stop() {
    for cancel in ["view key", "new press", "landing elsewhere"] {
        let mut world = scenario_13(false);
        world.model.dense.insert(2);
        world.times(Key::Right, 1);
        assert!(world.nav.has_queued_blocked(), "{cancel}");
        match cancel {
            "view key" => world.times(Key::PanEarlier, 1),
            "new press" => world.times(Key::Left, 1),
            _ => world.times(Key::Down, 1),
        }
        // The line queued by the first press is gone; a Left press is itself blocked
        // by the dense row and queues its own, which is not the first press's.
        let line = world.blocked_line();
        if cancel == "new press" {
            assert!(
                line.is_some(),
                "the new press is blocked and speaks for itself"
            );
        } else {
            assert_eq!(line, None, "{cancel}: dropped, not shown");
        }
    }
}

#[test]
fn n7_nothing_is_announced_for_a_superseded_cancelled_or_range_end_move() {
    // A pending move replaced by a repeat, cancelled by a view key or a blur.
    let mut world = waiting(false);
    world.times(Key::Right, 1);
    world.times(Key::ZoomIn, 1);
    world.nav.focus_lost();
    assert!(!world.nav.has_queued_blocked());
    assert_eq!(world.blocked_line(), None);
}

// ======================================================================================
// P1 to P4: spans are stops (scenarios 36 to 38)
// ======================================================================================

fn seven_eight_world() -> World {
    World::new(StubModel::seven_eight(), frames(0), frames(225))
}

#[test]
fn spans_scenario_36_the_two_span_walkthrough_gives_the_stops_the_views_and_one_announcement_each()
{
    let mut world = seven_eight_world();
    world.times(Key::Down, 5);
    let group = |group| FocusMark::Span {
        division: 1_000,
        bar: 1,
        group,
    };
    let explained = |group: u64| {
        format!(
            "Keyboard focus: bar 1, beat group {group}. 1/1000 beat is unavailable in this beat group: one step is shorter than one frame (3/4 frames a step)."
        )
    };
    assert_eq!(focus_stop(&world.nav), Some(group(1)));
    assert_eq!(world.line(), explained(1));
    let mut landings = world.nav.landings();

    // Right: group 2's span (frames 750 to 1,500): its start goes to the left margin.
    world.times(Key::Right, 1);
    assert_eq!(focus_stop(&world.nav), Some(group(2)));
    assert_eq!(*world.view.origin(), frac(1_491, 2), "[745.5, 970.5)");
    assert_eq!(world.line(), explained(2));
    assert_eq!(world.nav.landings(), landings + 1);
    landings += 1;

    // Right: the first tick of group 3 (A9: the engine's own value, frame 1,500).
    let first_of_group_3 = world
        .model
        .tiles
        .visible_ticks(1_000, &frames(1_400), &frames(1_600))
        .first()
        .map(|tick| tick.time().clone())
        .expect("a tick in group 3");
    assert_eq!(
        first_of_group_3,
        frames(1_500),
        "A9: the group starts at frame 1,500"
    );
    world.times(Key::Right, 1);
    assert_eq!(world.tick(), Some((1_000, 1_500)));
    assert_eq!(*world.view.origin(), frac(2_559, 2), "[1,279.5, 1,504.5)");
    assert!(common::exact(
        world.view.x(&frames(1_500), 1_200.0),
        1_176.0
    ));
    assert_eq!(
        world.line(),
        "Keyboard focus: 1/1000 beat tick, frame 1,500 (press Enter to select it)"
    );
    assert_eq!(world.nav.landings(), landings + 1);
    landings += 1;

    // Left: back to group 2's span; its end is on the right margin: the same view.
    world.times(Key::Left, 1);
    assert_eq!(focus_stop(&world.nav), Some(group(2)));
    assert_eq!(*world.view.origin(), frac(2_559, 2));
    assert_eq!(world.line(), explained(2));
    assert_eq!(world.nav.landings(), landings + 1);
    landings += 1;

    // Left: group 1's span; its end goes to the right margin: [529.5, 754.5).
    world.times(Key::Left, 1);
    assert_eq!(focus_stop(&world.nav), Some(group(1)));
    assert_eq!(*world.view.origin(), frac(1_059, 2));
    assert_eq!(*world.view.visible_span(), frames(225));
    assert_eq!(world.line(), explained(1));
    assert_eq!(world.nav.landings(), landings + 1);
}

#[test]
fn spans_scenario_37_enter_on_a_span_or_a_status_selects_nothing_and_says_nothing() {
    let mut world = seven_eight_world();
    // The tick at frame 0 is selected first.
    assert!(world.press(Key::Enter));
    let selected = world.state().2;
    assert_eq!(selected, Some(frames(0)));
    world.times(Key::Down, 5);
    assert!(matches!(
        focus_stop(&world.nav),
        Some(FocusMark::Span { .. })
    ));
    let (selection, landings) = (world.nav.selection().cloned(), world.nav.landings());
    assert!(world.press(Key::Enter), "handled, and does nothing");
    assert_eq!(world.nav.selection().cloned(), selection);
    assert_eq!(world.nav.landings(), landings);
    assert_eq!(
        world.state().2,
        selected,
        "the inspector still describes frame 0"
    );
    // A status stop the same.
    let mut deep = StubModel::two_bars();
    let mut view = deep.view(frames(1_000), frames(164));
    let mut nav = Navigation::default();
    nav.skip_to_timeline(&deep, &mut view);
    let landings = nav.landings();
    assert!(press(&mut nav, Key::Enter, &deep, &mut view));
    assert!(nav.selection().is_none());
    assert_eq!(nav.landings(), landings);
}

#[test]
fn spans_scenario_38_a_density_band_has_one_status_stop_and_left_and_right_say_nothing() {
    // At Fit the 1/1000 row of the 7/8 grid is a density band: its spans are not
    // drawn and not stops (P5), whatever the tiles hold.
    let mut model = StubModel::seven_eight();
    model.dense.insert(1_000);
    let mut world = World::new(model, frames(0), frames(2_625));
    world.times(Key::Down, 5);
    assert_eq!(
        focus_stop(&world.nav),
        Some(FocusMark::Status { division: 1_000 })
    );
    assert_eq!(
        world.line(),
        "Keyboard focus: 1/1000 beat row. zoom in to see ticks"
    );
    let (focus, landings) = (world.nav.focus().cloned(), world.nav.landings());
    world.times(Key::Right, 1);
    world.times(Key::Left, 1);
    assert_eq!(world.nav.focus().cloned(), focus);
    assert_eq!(world.nav.landings(), landings);
    assert_eq!(
        world.blocked_line(),
        None,
        "the focused text already carries the reason"
    );
}

#[test]
fn spans_p1_right_from_a_tick_before_the_first_span_goes_to_group_1_and_left_walks_back() {
    // A row whose first stop in the range is group 1's span: the focus from a
    // status stop at the anchor 0 (inclusive) lands on the span at 0.
    let mut model = StubModel::new(common::Setup::seven_eight(), (1, 1), &[1_000]);
    model.load(window(1, 1, &[1_000]));
    let mut world = World::new(model, frames(0), frames(225));
    assert_eq!(
        focus_stop(&world.nav),
        Some(FocusMark::Span {
            division: 1_000,
            bar: 1,
            group: 1
        }),
        "no tick in view: the first span"
    );
    world.times(Key::Left, 1);
    assert_eq!(world.nav.landings(), 1, "nothing before group 1: silent");
}
