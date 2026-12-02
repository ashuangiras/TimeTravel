//! The planner: which request the view needs, and the state of every row (FD W1
//! to W3, W5b, W7, W8; scenarios 1 to 5, 16 to 18, 25, 28e, 29; NFR10.6,
//! NFR10.7). Written before the behaviour: against the stub these fail.

mod common;

use common::{Setup, World, frac, frames, window};
use timetravel_viewer_core::{
    Action, BUDGET, FetchKind, OverBudgetKind, Plan, Ratio, RowState, WindowRequest, estimate,
    first_window, is_eligible, member_request, pin_request, texts,
};

const FIVE: [u64; 5] = [2, 3, 4, 5, 6];
const FIVE_PLUS_7: [u64; 6] = [2, 3, 4, 5, 6, 7];

/// The one state of a row over the visible bars (the row has one segment).
fn only_state(plan: &Plan, division: u64) -> RowState {
    let row = plan
        .row(division)
        .unwrap_or_else(|| panic!("no row {division} in {plan:?}"));
    assert_eq!(row.segments.len(), 1, "row {division}: {row:?}");
    row.segments[0].state.clone()
}

/// The `(first bar, last bar, state)` segments of a row.
fn segments(plan: &Plan, division: u64) -> Vec<(u64, u64, RowState)> {
    plan.row(division)
        .map(|row| {
            row.segments
                .iter()
                .map(|segment| (segment.first_bar, segment.last_bar, segment.state.clone()))
                .collect()
        })
        .unwrap_or_default()
}

fn fetched(plan: &Plan) -> (FetchKind, WindowRequest) {
    match &plan.action {
        Action::Fetch { kind, request } => (*kind, request.clone()),
        Action::Reuse => panic!("expected a request, got {plan:?}"),
    }
}

/// A world with 1,000 bars, the five rows and the first window of Update grid
/// loaded: scenarios 2, 3, 17 and 29.
fn thousand_bars() -> World {
    let mut world = World::new(Setup::standard(), 1, 1_000, &FIVE);
    assert_eq!(first_window(4, 1, 1_000, &FIVE), window(1, 119, &FIVE));
    world.load(window(1, 119, &FIVE));
    world
}

// ---- scenarios 1 to 5 -------------------------------------------------------------

#[test]
fn scenario_1_the_defaults_ask_one_window_for_the_whole_range_and_then_nothing() {
    let mut world = World::new(Setup::standard(), 1, 2, &FIVE);
    let first = first_window(4, 1, 2, &FIVE);
    assert_eq!(first, window(1, 2, &FIVE));
    assert_eq!(estimate(4, first.bar_count, &first.divisions), Some(168));
    world.load(first);
    let plan = world.plan();
    assert_eq!(plan.action, Action::Reuse, "nothing more is requested");
    for division in FIVE {
        // The 1/6 row steps 4,000 frames: 25 px on a 1,200 px track.
        assert_eq!(
            only_state(&plan, division),
            RowState::Ticks,
            "row {division}"
        );
    }
    assert_eq!(plan.visible_bars, Some((1, 2)));
    assert!(plan.ruler_wanted, "two bars are 16 or fewer");
}

#[test]
fn scenario_2_a_thousand_bars_ask_119_bars_then_draw_density_bands_and_ask_for_nothing() {
    let first = first_window(4, 1, 1_000, &FIVE);
    assert_eq!(first, window(1, 119, &FIVE));
    assert_eq!(estimate(4, 119, &FIVE), Some(9_996));
    assert!(estimate(4, 119, &FIVE).is_some_and(|bound| bound <= BUDGET));
    let world = thousand_bars();
    let plan = world.plan();
    assert_eq!(plan.action, Action::Reuse);
    for division in FIVE {
        // At Fit a bar is 1.2 px: no row is eligible.
        assert_eq!(
            segments(&plan, division),
            [(1, 1_000, RowState::Dense)],
            "row {division}"
        );
    }
    assert!(!plan.ruler_wanted, "more than 16 bars: no frame labels");
    assert_eq!(plan.visible_bars, Some((1, 1_000)));
}

#[test]
fn scenario_3_a_view_of_bars_500_and_501_asks_the_window_442_to_560_and_panning_inside_asks_nothing()
 {
    let mut world = thousand_bars();
    world.show_bars(500, 2);
    let plan = world.plan();
    let (kind, request) = fetched(&plan);
    assert_eq!(kind, FetchKind::Window);
    assert_eq!(
        request,
        window(442, 119, &FIVE),
        "500 - floor((119 - 2) / 2) = 442"
    );
    assert_eq!(
        estimate(4, request.bar_count, &request.divisions),
        Some(9_996)
    );
    // Waiting rows, not a request per row.
    for division in FIVE {
        assert_eq!(segments(&plan, division), [(500, 501, RowState::Waiting)]);
    }
    world.load(request);
    world.show_bars(520, 2);
    let plan = world.plan();
    assert_eq!(plan.action, Action::Reuse, "inside 442 to 560");
    for division in FIVE {
        assert_eq!(only_state(&plan, division), RowState::Ticks);
    }
    // Bar 561 is the first bar outside the loaded windows: one more request.
    world.show_bars(561, 2);
    let (_, next) = fetched(&world.plan());
    assert_eq!(
        next,
        window(503, 119, &FIVE),
        "561 - floor((119 - 2) / 2) = 503"
    );
}

#[test]
fn scenario_4_a_row_too_big_on_its_own_never_causes_a_request_however_long_the_view_stays() {
    let rows = [2, 3, 4, 5, 6, 24_000];
    let mut world = World::new(Setup::standard(), 1, 2, &rows);
    let first = first_window(4, 1, 2, &rows);
    assert_eq!(first, window(1, 2, &FIVE), "24,000 is left out of W1");
    world.load(first);
    // At Fit the 24,000 row is a density band.
    assert_eq!(only_state(&world.plan(), 24_000), RowState::Dense);
    // At about 300 frames its steps (1 frame) are 4 px apart: eligible, so the
    // over-budget text shows (1,200 x 1 / 300 = 4).
    world.show(frames(0), frames(300));
    let plan = world.plan();
    assert_eq!(plan.action, Action::Reuse);
    assert_eq!(
        only_state(&plan, 24_000),
        RowState::OverBudget {
            kind: OverBudgetKind::TooBigOnItsOwn,
            text: texts::too_big_on_its_own(24_000, 96_004),
        }
    );
    // One frame wider and its steps are under 4 px again.
    world.show(frames(0), frames(301));
    assert_eq!(only_state(&world.plan(), 24_000), RowState::Dense);
    // The other five rows load normally.
    assert_eq!(only_state(&world.plan(), 2), RowState::Ticks);
}

#[test]
fn scenario_5_a_row_left_out_for_now_loads_when_enough_rows_are_removed() {
    let mut world = World::new(Setup::standard(), 1, 2, &[2, 3, 4, 5, 6, 2_490]);
    world.load(window(1, 2, &FIVE));
    // 2,490 steps about 9.64 frames: eligible at 2,000 frames in view.
    world.show(frames(0), frames(2_000));
    let plan = world.plan();
    assert_eq!(plan.action, Action::Reuse);
    assert_eq!(
        only_state(&plan, 2_490),
        RowState::OverBudget {
            kind: OverBudgetKind::LeftOutForNow,
            text: texts::left_out_for_now(10_044),
        }
    );
    // Removing 1/6 leaves 10,020: still over.
    world.rows = vec![2, 3, 4, 5, 2_490];
    assert_eq!(
        only_state(&world.plan(), 2_490),
        RowState::OverBudget {
            kind: OverBudgetKind::LeftOutForNow,
            text: texts::left_out_for_now(10_020),
        }
    );
    // Removing 1/5 and 1/6 leaves exactly 10,000: the row loads, one bar at a time.
    world.rows = vec![2, 3, 4, 2_490];
    let (kind, request) = fetched(&world.plan());
    assert_eq!(kind, FetchKind::Window);
    assert_eq!(request, window(1, 1, &[2, 3, 4, 2_490]));
    assert_eq!(estimate(4, 1, &request.divisions), Some(10_000));
}

#[test]
fn scenario_5_adding_a_row_that_is_over_budget_needs_no_request() {
    let mut world = World::new(Setup::standard(), 1, 2, &[2, 3, 4, 5, 6, 2_490]);
    world.load(window(1, 2, &FIVE));
    world.show(frames(0), frames(2_000));
    world.tentative = Some(2_490);
    let plan = world.plan();
    assert_eq!(plan.action, Action::Reuse, "committed at once (R2)");
    assert!(matches!(
        only_state(&plan, 2_490),
        RowState::OverBudget {
            kind: OverBudgetKind::LeftOutForNow,
            ..
        }
    ));
}

// ---- adding a row: a row fetch, or a row committed at once ------------------------

#[test]
fn an_added_eligible_row_that_no_tile_holds_needs_a_row_fetch() {
    let mut world = World::new(Setup::standard(), 1, 2, &FIVE_PLUS_7);
    world.load(window(1, 2, &FIVE));
    world.tentative = Some(7);
    let (kind, request) = fetched(&world.plan());
    assert_eq!(kind, FetchKind::Row);
    assert_eq!(request, window(1, 2, &FIVE_PLUS_7));
}

#[test]
fn an_added_dense_row_or_one_a_tile_already_holds_is_committed_at_once() {
    // 1/60 steps 400 frames: 2.5 px at Fit, dense.
    let mut world = World::new(Setup::standard(), 1, 2, &[2, 3, 4, 5, 6, 60]);
    world.load(window(1, 2, &FIVE));
    world.tentative = Some(60);
    let plan = world.plan();
    assert_eq!(plan.action, Action::Reuse);
    assert_eq!(only_state(&plan, 60), RowState::Dense);
    // A tile that already holds the row.
    let mut world = World::new(Setup::standard(), 1, 2, &FIVE_PLUS_7);
    world.load(window(1, 2, &FIVE_PLUS_7));
    world.tentative = Some(7);
    let plan = world.plan();
    assert_eq!(plan.action, Action::Reuse);
    assert_eq!(only_state(&plan, 7), RowState::Ticks);
}

// ---- scenario 18: the last permitted window ---------------------------------------

#[test]
fn scenario_18_the_first_window_and_the_last_window_stay_at_or_below_bar_1_000_000() {
    // Start bar 999,901, 100 bars: the range ends at bar 1,000,000.
    assert_eq!(
        first_window(4, 999_901, 100, &FIVE),
        window(999_901, 100, &FIVE),
        "min(100, 119) bars"
    );
    let mut world = World::new(Setup::standard(), 999_901, 100, &FIVE);
    world.load(window(999_901, 1, &FIVE));
    // The view at the last bar.
    world.show_bars(1_000_000, 1);
    let (_, request) = fetched(&world.plan());
    assert_eq!(
        request,
        window(999_941, 60, &FIVE),
        "1,000,000 - floor((119 - 1) / 2) = 999,941, limited by the range end"
    );
    // No request starts or ends above bar 1,000,000, for any view near the end.
    for first in 999_990..=1_000_000 {
        world.show_bars(first, 1);
        let plan = world.plan();
        if let Action::Fetch { request, .. } = &plan.action {
            assert!(request.last_bar() <= 1_000_000, "{request:?}");
            assert!(request.first_bar <= 1_000_000, "{request:?}");
            assert!(
                estimate(4, request.bar_count, &request.divisions).is_some_and(|e| e <= BUDGET),
                "{request:?}"
            );
        }
    }
}

// ---- reuse, coalescing, follow-ups, failures ----------------------------------------

#[test]
fn a_request_never_starts_before_the_first_bar_of_the_range() {
    let mut world = thousand_bars();
    world.tiles.clear();
    // Only a one-bar tile exists, so the planner can see the bar length.
    world.load(window(1, 1, &FIVE));
    world.show_bars(2, 2);
    let (_, request) = fetched(&world.plan());
    assert_eq!(request.first_bar, 1, "2 - 58 is before bar 1");
    assert_eq!(request.bar_count, 119);
}

#[test]
fn a_visible_span_wider_than_one_window_is_fetched_in_follow_ups_of_at_least_one_bar() {
    // A wide track (20,000 px) makes 300 bars eligible for rows 1 to 4, whose
    // one-bar cost is 44, so one window is 227 bars (10,000 / 44).
    let rows = [1, 2, 3, 4];
    let mut world = World::new(Setup::standard(), 1, 1_000, &rows).with_track(20_000);
    assert_eq!(first_window(4, 1, 1_000, &rows), window(1, 227, &rows));
    world.load(window(1, 227, &rows));
    world.show_bars(500, 300);
    let (_, first) = fetched(&world.plan());
    assert_eq!(
        first,
        window(500, 227, &rows),
        "the first w of the missing bars"
    );
    world.load(first);
    // The rest (727 to 799) is 73 bars: the follow-up is centred with margin.
    let (_, second) = fetched(&world.plan());
    assert_eq!(
        second,
        window(650, 227, &rows),
        "727 - floor((227 - 73) / 2) = 650"
    );
    assert!(second.bar_count >= 1);
    world.load(second);
    assert_eq!(world.plan().action, Action::Reuse);
}

#[test]
fn a_failed_request_is_never_resent_however_the_view_moves_and_its_bars_show_load_failed() {
    // Scenarios 17 and 29.
    let mut world = thousand_bars();
    world.show_bars(500, 2);
    let (_, request) = fetched(&world.plan());
    world.memory.mark_failed(request);
    let plan = world.plan();
    assert_eq!(plan.action, Action::Reuse);
    for division in FIVE {
        assert_eq!(
            segments(&plan, division),
            [(500, 501, RowState::LoadFailed)]
        );
    }
    // A drag that changes the view on every move but wants the same request.
    for nudge in 1..=8 {
        world.show(frames(499 * 96_000 + nudge), frames(192_000 - 2 * nudge));
        assert_eq!(world.plan().action, Action::Reuse, "nudge {nudge}");
    }
    // A different wanted request is sent normally.
    world.show_bars(700, 2);
    let (_, other) = fetched(&world.plan());
    assert_eq!(other, window(642, 119, &FIVE));
    // Only a new epoch or a row change clears the failure.
    world.show_bars(500, 2);
    world.memory.clear_failed();
    assert_eq!(fetched(&world.plan()).1, window(442, 119, &FIVE));
}

#[test]
fn a_suppressed_request_is_not_resent_and_its_rows_say_too_much_is_open() {
    // Scenario 21 and W7.
    let mut world = thousand_bars();
    world.show_bars(500, 2);
    let (_, request) = fetched(&world.plan());
    world.memory.suppress(request);
    let plan = world.plan();
    assert_eq!(plan.action, Action::Reuse);
    for division in FIVE {
        assert_eq!(
            segments(&plan, division),
            [(
                500,
                501,
                RowState::OverBudget {
                    kind: OverBudgetKind::TooMuchOpen,
                    text: texts::too_much_open(),
                }
            )]
        );
    }
    // Cleared when the visible bars change.
    world.memory.clear_suppressed();
    assert!(matches!(world.plan().action, Action::Fetch { .. }));
}

#[test]
fn a_request_whose_answer_is_being_handled_is_not_asked_for_again() {
    let mut world = thousand_bars();
    world.show_bars(500, 2);
    let (_, request) = fetched(&world.plan());
    world.memory.begin_handling(request.clone());
    let plan = world.plan();
    assert_eq!(plan.action, Action::Reuse, "held-pending (PD4)");
    assert_eq!(segments(&plan, 2), [(500, 501, RowState::Waiting)]);
    world.memory.end_handling(&request);
    assert_eq!(fetched(&world.plan()).1, request);
}

#[test]
fn scenario_25_an_over_budget_eligible_row_sends_nothing_and_keeps_sending_nothing() {
    let rows = [2, 3, 4, 5, 6, 24_000];
    let mut world = World::new(Setup::standard(), 1, 2, &rows);
    world.load(window(1, 2, &FIVE));
    world.show(frames(0), frames(300));
    for round in 0..3 {
        let plan = world.plan();
        assert_eq!(plan.action, Action::Reuse, "round {round}");
        assert!(matches!(
            only_state(&plan, 24_000),
            RowState::OverBudget {
                kind: OverBudgetKind::TooBigOnItsOwn,
                ..
            }
        ));
        // Further answers (a repeated, identical window) change nothing.
        world.load(window(1, 2, &FIVE));
    }
}

#[test]
fn scenario_28e_a_division_of_24_001_at_48_khz_is_too_big_on_its_own_and_never_requested() {
    let setup = Setup::standard();
    let mut world = World::new(setup, 1, 2, &[24_001]);
    let first = first_window(4, 1, 2, &[24_001]);
    assert_eq!(
        first,
        window(1, 2, &[]),
        "the row is left out: the ruler alone"
    );
    world.load(first);
    world.show(frames(0), frames(200));
    let plan = world.plan();
    assert_eq!(plan.action, Action::Reuse);
    assert_eq!(
        only_state(&plan, 24_001),
        RowState::OverBudget {
            kind: OverBudgetKind::TooBigOnItsOwn,
            text: texts::too_big_on_its_own(24_001, 96_008),
        }
    );
}

#[test]
fn the_ruler_is_wanted_only_when_16_bars_or_fewer_are_visible() {
    // Rows 1/5 and 1/6 are dense at these zooms, so only the ruler is wanted.
    let rows = [5, 6];
    let mut world = World::new(Setup::standard(), 1, 100, &rows);
    world.load(window(1, 10, &[]));
    world.show_bars(50, 16);
    let plan = world.plan();
    assert!(plan.ruler_wanted);
    let (_, request) = fetched(&plan);
    assert!(request.divisions.is_empty(), "the ruler alone: {request:?}");
    assert!(
        request.first_bar <= 50 && request.last_bar() >= 65,
        "{request:?}"
    );
    assert!(request.last_bar() <= 100);
    assert!(estimate(4, request.bar_count, &request.divisions).is_some_and(|e| e <= BUDGET));
    world.show_bars(50, 17);
    let plan = world.plan();
    assert!(!plan.ruler_wanted);
    assert_eq!(plan.action, Action::Reuse, "nothing else is wanted");
}

#[test]
fn the_pinned_bar_is_an_extra_wanted_item_until_the_pinned_tile_holds_it() {
    let mut world = World::new(Setup::standard(), 1, 2, &FIVE);
    world.load(window(1, 2, &FIVE));
    assert_eq!(world.plan().action, Action::Reuse);
    world.pin = Some(2);
    let (kind, request) = fetched(&world.plan());
    assert_eq!(kind, FetchKind::Window);
    assert_eq!(request, pin_request(4, 2, &FIVE));
    assert_eq!(request, window(2, 1, &FIVE));
    let tile = world.setup.tile(&request);
    world.tiles.set_pinned(tile);
    assert_eq!(world.plan().action, Action::Reuse);
}

#[test]
fn the_pin_and_member_requests_fit_the_budget() {
    // The pinned bar carries every row that fits W3 (the left-out ones do not).
    assert_eq!(
        pin_request(4, 7, &[2, 3, 4, 5, 6, 2_490, 24_000]),
        window(7, 1, &FIVE)
    );
    // A membership query is one bar of one row, if that row fits alone.
    assert_eq!(member_request(4, 7, 2_490), Some(window(7, 1, &[2_490])));
    assert_eq!(member_request(4, 7, 24_000), None, "too big on its own");
}

#[test]
fn the_planner_is_deterministic() {
    let build = || {
        let mut world = thousand_bars();
        let mut seen = Vec::new();
        for first in [500, 700, 520, 1, 900] {
            world.show_bars(first, 2);
            seen.push(world.plan());
        }
        seen
    };
    assert_eq!(build(), build(), "the same inputs give the same plans");
    // A request is never over the budget, whatever the view.
    for plan in build() {
        if let Action::Fetch { request, .. } = plan.action {
            assert!(
                estimate(4, request.bar_count, &request.divisions).is_some_and(|e| e <= BUDGET)
            );
        }
    }
}

// ---- eligibility, the first window, the contract request ---------------------------

#[test]
fn a_row_is_eligible_when_its_neighbouring_ticks_are_at_least_4_px_apart() {
    // Scenario 28: a 750-frame beat span, division 1,000, a 1,200 px track.
    let beat = frames(750);
    assert!(
        is_eligible(1_200, &beat, 1_000, &frames(225)),
        "exactly 4 px"
    );
    assert!(!is_eligible(1_200, &beat, 1_000, &frames(226)));
    // Scenario 4: 24,000-frame beats, division 24,000: 300 frames is 4 px.
    let beat = frames(24_000);
    assert!(is_eligible(1_200, &beat, 24_000, &frames(300)));
    assert!(!is_eligible(1_200, &beat, 24_000, &frames(301)));
    // The 1/6 row of the defaults at Fit is 25 px: eligible.
    assert!(is_eligible(1_200, &beat, 6, &frames(192_000)));
    // An exact fraction of a frame decides, not a rounded figure.
    assert!(is_eligible(1_200, &beat, 24_000, &frac(1_200, 4)));
    assert!(
        !is_eligible(0, &beat, 6, &frames(192_000)),
        "a track of 0 px"
    );
}

#[test]
fn the_first_window_fits_all_rows_by_w3_and_is_limited_by_the_range() {
    assert_eq!(first_window(4, 5, 2, &FIVE), window(5, 2, &FIVE));
    assert_eq!(first_window(4, 1, 1_000, &FIVE), window(1, 119, &FIVE));
    // 24,000 does not fit: left out of the window.
    assert_eq!(
        first_window(4, 1, 1_000, &[2, 3, 4, 5, 6, 24_000]),
        window(1, 119, &FIVE)
    );
    // No rows: the ruler alone, as many bars as fit.
    assert_eq!(first_window(4, 1, 5_000, &[]), window(1, 2_500, &[]));
    assert_eq!(first_window(4, 1, 7, &[]), window(1, 7, &[]));
}

#[test]
fn a_window_becomes_the_contract_request_under_the_applied_settings() {
    let setup = Setup::standard();
    let applied = setup.applied();
    let made = window(442, 119, &FIVE).to_grid_request(&applied);
    let expected =
        timetravel_contract::decode_request(setup.text(&window(442, 119, &FIVE)).as_bytes())
            .expect("a request");
    assert_eq!(made, expected);
}

#[test]
fn row_states_are_decided_per_bar_span_when_tiles_cover_only_part_of_the_view() {
    // Scenario 16: a view of bars 118 to 121 over a first window of 1 to 119.
    let mut world = thousand_bars();
    world.show_bars(118, 4);
    let plan = world.plan();
    // The fitted rows over the loaded bars show ticks if eligible; the rest wait.
    let rows = segments(&plan, 2);
    assert_eq!(rows.first().map(|row| row.0), Some(118));
    assert_eq!(rows.last().map(|row| row.1), Some(121));
    assert!(
        rows.iter().any(|row| row.2 == RowState::Waiting),
        "{rows:?}"
    );
    assert!(rows.iter().any(|row| row.2 == RowState::Ticks), "{rows:?}");
    let covered: u64 = rows.iter().map(|row| row.1 - row.0 + 1).sum();
    assert_eq!(
        covered, 4,
        "the segments cover the visible bars without gaps"
    );
}

#[test]
fn exact_times_are_not_rounded_by_the_planner() {
    // A view whose edge is a fraction of a frame still names whole bars.
    let mut world = thousand_bars();
    world.show(
        Ratio::new(499 * 96_000 * 2 + 1, 2).expect("a fraction"),
        Ratio::new(192_000 * 2 - 3, 2).expect("a fraction"),
    );
    let plan = world.plan();
    assert_eq!(plan.visible_bars, Some((500, 501)));
}

// ---- Bolt 6, Step 2: the window-failure map in the planner's memory (FD N7) -------------

#[test]
fn u6_a_window_failure_numbers_the_key_and_the_plan_shows_load_failed_for_its_bars_only() {
    // Bars 119 and 120 in view, 1 to 119 loaded: bar 119 is Ticks, bar 120 is what
    // the failed window would have covered (RowState is per segment).
    let mut world = thousand_bars();
    world.show_bars(119, 2);
    let (_, request) = fetched(&world.plan());
    assert_eq!(world.memory.mark_window_failed(request.clone()), 1);
    assert_eq!(world.memory.failure_serial(), 1);
    let plan = world.plan();
    assert_eq!(
        plan.action,
        Action::Reuse,
        "a failed request is never resent"
    );
    for division in FIVE {
        assert_eq!(
            segments(&plan, division),
            [
                (119, 119, RowState::Ticks),
                (120, 120, RowState::LoadFailed)
            ]
        );
    }
    // The map says which window covered which bars and rows: by the key, whatever
    // is loaded.
    assert_eq!(world.memory.failure_covering(2, 120), Some(1));
    assert_eq!(world.memory.failure_covering(2, request.first_bar), Some(1));
    assert_eq!(
        world.memory.failure_covering(2, request.last_bar()),
        Some(1)
    );
    assert_eq!(
        world.memory.failure_covering(2, request.first_bar - 1),
        None
    );
    assert_eq!(
        world.memory.failure_covering(2, request.last_bar() + 1),
        None
    );
}
