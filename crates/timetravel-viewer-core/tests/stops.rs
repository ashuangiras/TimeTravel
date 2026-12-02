//! The read model's neighbouring stop, its four answers and the words of a row's
//! state (FD F1, N1, P1, I3; scenarios 13, 19, 19a to 19d, 36, 43 to 52).
//! Bolt 6, Step 2: written before the behaviour; against the stubs these fail.
//!
//! The first group runs over the real tile store, the second over the real
//! `GridSession` (real engine through the bridge's text entry), where `Blocked`
//! is decided from the plan's segments.

mod common;

use common::rig::{FIVE, Rig};
use common::{Setup, frac, frames, window};
use timetravel_viewer_core::{
    AddOutcome, Ratio, ReadModel, RowState, StopRef, StopSearch, TileStore, UncheckedReason, texts,
};

/// The position of a found stop, and its kind.
fn found(search: &StopSearch<'_>) -> Option<(char, Ratio)> {
    match search {
        StopSearch::Stop(StopRef::Tick(tick)) => Some(('t', tick.time().clone())),
        StopSearch::Stop(StopRef::Span(span)) => Some(('s', span.start.clone())),
        _ => None,
    }
}

fn tick(frame: i128) -> Option<(char, Ratio)> {
    Some(('t', frames(frame)))
}

fn span(frame: i128) -> Option<(char, Ratio)> {
    Some(('s', frames(frame)))
}

// ---- the store: ticks and spans merged, strict and inclusive ------------------------

fn two_bars() -> TileStore {
    Setup::standard().store(&[window(1, 2, &FIVE)])
}

#[test]
fn stops_the_store_gives_the_next_tick_strictly_and_a_tick_at_the_origin_only_inclusively() {
    let store = two_bars();
    let range = (1, 2);
    assert_eq!(
        found(&store.stop_after(2, &frames(0), false, range)),
        tick(12_000)
    );
    assert_eq!(
        found(&store.stop_after(2, &frames(12_000), false, range)),
        tick(24_000)
    );
    assert_eq!(
        found(&store.stop_after(2, &frames(12_000), true, range)),
        tick(12_000)
    );
    assert_eq!(
        found(&store.stop_before(2, &frames(12_000), false, range)),
        tick(0)
    );
    assert_eq!(
        found(&store.stop_before(2, &frames(12_000), true, range)),
        tick(12_000)
    );
    // An origin between ticks: strict and inclusive agree.
    assert_eq!(
        found(&store.stop_after(2, &frames(13_000), false, range)),
        tick(24_000)
    );
    assert_eq!(
        found(&store.stop_after(2, &frames(13_000), true, range)),
        tick(24_000)
    );
    assert_eq!(
        found(&store.stop_before(2, &frames(13_000), true, range)),
        tick(12_000)
    );
}

#[test]
fn stops_the_store_merges_ticks_and_unavailable_spans_in_time_order_scenario_36() {
    // 7/8 grouped 2+2+3 at 1,500 Hz, a 1/1000 row: group 1 (0 to 750) and group 2
    // (750 to 1,500) are spans, group 3's first tick is at 1,500 (A9).
    let store = Setup::seven_eight().store(&[window(1, 1, &[1_000])]);
    let range = (1, 1);
    // The spans are in the engine's data with their exact step (3/4 frames).
    let spans = store.unavailable_spans(1_000, &frames(0), &frames(2_625));
    let shape: Vec<_> = spans
        .iter()
        .map(|span| (span.group, span.bar, span.start.clone(), span.end.clone()))
        .collect();
    assert_eq!(
        shape,
        [
            (1, 1, frames(0), frames(750)),
            (2, 1, frames(750), frames(1_500))
        ]
    );
    assert_eq!(spans[0].frames_per_step, frac(3, 4));
    // Right from group 1 goes to group 2, then to the first tick of group 3.
    assert_eq!(
        found(&store.stop_after(1_000, &frames(0), false, range)),
        span(750)
    );
    assert_eq!(
        found(&store.stop_after(1_000, &frames(750), false, range)),
        tick(1_500)
    );
    // Inclusive from the start of group 1 is group 1 itself (a status anchor).
    assert_eq!(
        found(&store.stop_after(1_000, &frames(0), true, range)),
        span(0)
    );
    // Left walks the same path back; a span is ordered by its start.
    assert_eq!(
        found(&store.stop_before(1_000, &frames(1_500), false, range)),
        span(750)
    );
    assert_eq!(
        found(&store.stop_before(1_000, &frames(750), false, range)),
        span(0)
    );
    assert_eq!(
        store.stop_before(1_000, &frames(0), false, range),
        StopSearch::RangeEnd,
        "nothing before group 1 in a one-bar range"
    );
}

#[test]
fn stops_the_store_never_skips_an_unheld_bar_and_names_it_as_the_wanted_bar() {
    // Bars 1 and 3 are held, bar 2 is not.
    let store = Setup::standard().store(&[window(1, 1, &FIVE), window(3, 1, &FIVE)]);
    let range = (1, 1_000);
    // After the last tick of bar 1 (84,000) the next tick lies in bar 3, but bar 2
    // is not held: the answer is Beyond bar 2, not the tick in bar 3.
    assert_eq!(
        store.stop_after(2, &frames(84_000), false, range),
        StopSearch::Beyond { wanted_bar: 2 }
    );
    // Left from the first tick of bar 3 (192,000): the same bar 2.
    assert_eq!(
        store.stop_before(2, &frames(192_000), false, range),
        StopSearch::Beyond { wanted_bar: 2 }
    );
    // Inside a held bar a farther stop in the same bar is returned normally.
    assert_eq!(
        found(&store.stop_after(2, &frames(0), false, range)),
        tick(12_000)
    );
}

#[test]
fn stops_the_store_walks_from_the_origins_own_bar_scenarios_49_and_51() {
    // Scenario 49: the origin 272,082 is in bar 3, which is not held (only bar 1
    // is): the wanted bar is bar 3 itself, strict or inclusive, 1/3 or 1/2.
    let store = Setup::standard().store(&[window(1, 1, &FIVE)]);
    let range = (1, 1_000);
    for inclusive in [false, true] {
        assert_eq!(
            store.stop_after(3, &frames(272_082), inclusive, range),
            StopSearch::Beyond { wanted_bar: 3 }
        );
    }
    // Scenario 51: the focus is the tick at 192,000, the first of bar 3, whose
    // tile was evicted: Left asks for bar 3 first.
    assert_eq!(
        store.stop_before(2, &frames(192_000), false, range),
        StopSearch::Beyond { wanted_bar: 3 }
    );
}

#[test]
fn stops_the_store_a_freshly_loaded_bar_without_a_stop_points_at_the_next_unheld_bar_scenarios_50_and_51()
 {
    let range = (1, 1_000);
    // Scenario 50: exactly bar 3 is held; its last 1/2 tick is 276,000, so from
    // the anchor 282,082 (inclusive, a status stop) there is none in bar 3 and
    // bar 4 is not held.
    let bar_3 = Setup::standard().store(&[window(3, 1, &FIVE)]);
    assert_eq!(
        bar_3.stop_after(2, &frames(282_082), true, range),
        StopSearch::Beyond { wanted_bar: 4 }
    );
    // Scenario 51: exactly bar 3 is held; before the tick at 192,000 (strict)
    // there is none in bar 3, and bar 2 is not held.
    assert_eq!(
        bar_3.stop_before(2, &frames(192_000), false, range),
        StopSearch::Beyond { wanted_bar: 2 }
    );
}

#[test]
fn stops_the_store_scenario_52_range_ends_are_range_end_never_an_unconditional_beyond() {
    // Right: bar 1,000 is held, no 1/2 tick at or after the anchor 95,995,000 in
    // it, and there is no bar 1,001.
    let last = Setup::standard().store(&[window(1_000, 1, &FIVE)]);
    assert_eq!(
        last.stop_after(2, &frames(95_995_000), true, (1, 1_000)),
        StopSearch::RangeEnd
    );
    // The last tick itself, strict: also the end.
    assert_eq!(
        last.stop_after(2, &frames(95_988_000), false, (1, 1_000)),
        StopSearch::RangeEnd
    );
    // Left, strict, from the tick at frame 0 of bar 1, which is held.
    let first = Setup::standard().store(&[window(1, 1, &FIVE)]);
    assert_eq!(
        first.stop_before(2, &frames(0), false, (1, 1_000)),
        StopSearch::RangeEnd
    );
    // With an unheld bar left in the range the answer is Beyond, not the end.
    assert_eq!(
        first.stop_after(2, &frames(84_000), false, (1, 2)),
        StopSearch::Beyond { wanted_bar: 2 }
    );
    assert_eq!(
        first.stop_after(2, &frames(84_000), false, (1, 1)),
        StopSearch::RangeEnd
    );
}

// ---- the session: Blocked from the plan, and the words -----------------------------

/// The 1,000-bar grid with bars 1 to 119 loaded and the view on bars 119 and 120.
fn at_the_loaded_edge() -> Rig {
    let mut rig = Rig::with_grid("1000");
    assert_eq!(rig.session.tiles().keys(), [window(1, 119, &FIVE)]);
    rig.show_bars(119, 2);
    rig
}

/// The last 1/2 tick of bar 119, the last loaded tick of the first window.
const LAST_LOADED: i128 = 118 * 96_000 + 84_000;

#[test]
fn stops_session_a_loaded_row_answers_with_the_neighbouring_stop() {
    let rig = Rig::with_grid("2");
    let model: &dyn ReadModel = &rig.session;
    assert_eq!(found(&model.stop_after(2, &frames(0), false)), tick(12_000));
    assert_eq!(
        found(&model.stop_after(2, &frames(12_000), true)),
        tick(12_000)
    );
    assert_eq!(
        found(&model.stop_before(2, &frames(12_000), false)),
        tick(0)
    );
    assert_eq!(
        model.stop_before(2, &frames(0), false),
        StopSearch::RangeEnd
    );
    assert_eq!(
        model.stop_after(2, &frames(180_000), false),
        StopSearch::RangeEnd
    );
}

#[test]
fn stops_session_scenario_13_the_edge_of_the_loaded_data_is_beyond_with_the_wanted_bar() {
    let rig = at_the_loaded_edge();
    // Bar 120 is in the plan and its segment is Waiting: nothing blocks it.
    let plan = rig.session.plan();
    assert_eq!(
        plan.row(2)
            .expect("1/2")
            .segments
            .last()
            .expect("a segment")
            .state,
        RowState::Waiting
    );
    assert_eq!(
        ReadModel::stop_after(&rig.session, 2, &frames(LAST_LOADED), false),
        StopSearch::Beyond { wanted_bar: 120 }
    );
}

#[test]
fn stops_session_scenario_19_a_target_bar_that_failed_to_load_blocks_the_move() {
    let mut rig = at_the_loaded_edge();
    let sent = rig.pump();
    assert_eq!(sent.len(), 1, "the planner wants the window with bar 120");
    assert_eq!(
        rig.fail(sent[0].id),
        timetravel_viewer_core::Applied::FetchFailed
    );
    let plan = rig.session.plan();
    assert_eq!(
        plan.row(2)
            .expect("1/2")
            .segments
            .last()
            .expect("a segment")
            .state,
        RowState::LoadFailed
    );
    assert_eq!(
        ReadModel::stop_after(&rig.session, 2, &frames(LAST_LOADED), false),
        StopSearch::Blocked { bar: 120 }
    );
}

#[test]
fn stops_session_scenario_19a_a_row_that_is_dense_in_view_blocks_both_ways() {
    // At Fit a 1,000-bar range makes every row dense (neighbouring ticks closer
    // than 4 px): the row-wide Dense state blocks Left and Right alike, and the
    // blocking bar is the origin's own (bar 1 at frame 0 and at frame 12,000).
    let rig = Rig::with_grid("1000");
    assert!(rig.session.plan().rows.iter().all(|row| {
        row.segments
            .iter()
            .all(|segment| segment.state == RowState::Dense)
    }));
    assert_eq!(
        ReadModel::stop_after(&rig.session, 2, &frames(0), false),
        StopSearch::Blocked { bar: 1 }
    );
    assert_eq!(
        ReadModel::stop_before(&rig.session, 2, &frames(12_000), false),
        StopSearch::Blocked { bar: 1 }
    );
}

#[test]
fn stops_session_scenario_19b_an_over_budget_row_blocks_its_status_stop() {
    // 1/24000 at 48 kHz has 96,000 ticks a bar: too big on its own. It only
    // reaches the plan as an eligible row near the floor.
    let mut rig = Rig::with_grid("2");
    assert_eq!(
        rig.session.add_row("24000"),
        AddOutcome::Added { fetch: false }
    );
    let floor = rig.session.viewport().expect("a view").floor_span();
    rig.session
        .viewport_mut()
        .expect("a view")
        .set_view(frames(0), floor);
    rig.session.view_changed();
    let plan = rig.session.plan();
    assert!(
        matches!(
            plan.row(24_000).expect("the row").segments[0].state,
            RowState::OverBudget { .. }
        ),
        "{:?}",
        plan.row(24_000)
    );
    // The status stop's anchor (inclusive): the origin's own bar 1 is not held
    // for this row, and its segment is OverBudget.
    assert_eq!(
        ReadModel::stop_after(&rig.session, 24_000, &frames(0), true),
        StopSearch::Blocked { bar: 1 }
    );
}

#[test]
fn stops_session_the_words_of_a_bars_segment_are_u5s_own() {
    let mut rig = at_the_loaded_edge();
    let model = |rig: &Rig, bar| ReadModel::status_text(&rig.session, 2, Some(bar));
    assert_eq!(
        model(&rig, 119),
        None,
        "a bar that shows ticks has no status text"
    );
    assert_eq!(model(&rig, 120), Some(texts::waiting()));
    let sent = rig.pump();
    rig.fail(sent[0].id);
    assert_eq!(model(&rig, 120), Some(texts::load_failed()));
    // Dense: the whole row at Fit.
    let dense = Rig::with_grid("1000");
    assert_eq!(
        ReadModel::status_text(&dense.session, 2, Some(1)),
        Some(texts::dense())
    );
}

#[test]
fn stops_session_the_row_level_text_is_the_first_non_ticks_segment_or_the_no_tick_sentence() {
    // The first non-Ticks segment in view: the dense row at Fit.
    let dense = Rig::with_grid("1000");
    assert_eq!(
        ReadModel::status_text(&dense.session, 2, None),
        Some("zoom in to see ticks".to_owned())
    );
    // Every bar in view is Ticks but none of its ticks lies in view (scenario 43):
    // the default grid, the view [1,000, 1,164).
    let mut deep = Rig::with_grid("2");
    deep.session
        .viewport_mut()
        .expect("a view")
        .set_view(frames(1_000), frames(164));
    deep.session.view_changed();
    assert!(deep.session.plan().rows.iter().all(|row| {
        row.segments
            .iter()
            .all(|segment| segment.state == RowState::Ticks)
    }));
    let expected = "No tick of this row is in view. Press Left or Right to move along the row.";
    assert_eq!(
        ReadModel::status_text(&deep.session, 2, None),
        Some(expected.to_owned())
    );
    assert_eq!(texts::no_tick_in_view(), expected);
}

#[test]
fn stops_session_spans_between_lists_the_loaded_spans_with_bar_group_start_and_end() {
    let rig = Rig::seven_eight_loaded();
    assert!(
        rig.session.tiles().holds(1, 1_000),
        "the 1/1000 row is loaded"
    );
    let spans = ReadModel::spans_between(&rig.session, 1_000, &frames(0), &frames(2_625));
    let shape: Vec<_> = spans
        .iter()
        .map(|span| {
            (
                span.division,
                span.bar,
                span.group,
                span.start.clone(),
                span.end.clone(),
            )
        })
        .collect();
    assert_eq!(
        shape,
        [
            (1_000, 1, 1, frames(0), frames(750)),
            (1_000, 1, 2, frames(750), frames(1_500))
        ]
    );
    // Only the spans that touch the asked interval.
    let later = ReadModel::spans_between(&rig.session, 1_000, &frames(800), &frames(900));
    assert_eq!(later.len(), 1);
    assert_eq!(later[0].group, 2);
    // The walkthrough of scenario 36 asks the session for the same stops.
    let model: &dyn ReadModel = &rig.session;
    assert_eq!(found(&model.stop_after(1_000, &frames(0), true)), span(0));
    assert_eq!(
        found(&model.stop_after(1_000, &frames(0), false)),
        span(750)
    );
    assert_eq!(
        found(&model.stop_after(1_000, &frames(750), false)),
        tick(1_500)
    );
    assert_eq!(
        found(&model.stop_before(1_000, &frames(1_500), false)),
        span(750)
    );
}

#[test]
fn stops_session_scenario_52_the_range_edge_is_range_end_once_the_last_bar_is_held() {
    // The 1,000-bar range with the view on its last two bars and their window
    // loaded; Right from the anchor after the last 1/2 tick of bar 1,000.
    let mut rig = Rig::with_grid("1000");
    rig.show_bars(999, 2);
    let sent = rig.pump();
    assert_eq!(sent.len(), 1);
    rig.answer(sent[0].id);
    assert!(rig.session.tiles().holds(1_000, 2));
    // A stop inside the held last bar is found normally ...
    assert_eq!(
        found(&ReadModel::stop_after(
            &rig.session,
            2,
            &frames(95_904_000),
            false
        )),
        tick(95_916_000)
    );
    // ... and after the last tick, or the anchor past it, the range has ended.
    assert_eq!(
        ReadModel::stop_after(&rig.session, 2, &frames(95_995_000), true),
        StopSearch::RangeEnd
    );
    assert_eq!(
        ReadModel::stop_after(&rig.session, 2, &frames(95_988_000), false),
        StopSearch::RangeEnd
    );
}

// ---- why a row is unchecked (FD S4) -------------------------------------------------

#[test]
fn stops_session_unchecked_reasons_are_not_yet_checked_too_big_to_ask_and_check_failed() {
    // 2,496 fits a one-row query: not checked yet, until its query fails.
    let (mut rig, tick) = Rig::decided_by_one_row();
    let reason =
        |rig: &Rig, division| ReadModel::unchecked_reason(&rig.session, &tick.coordinate, division);
    assert_eq!(reason(&rig, 2_496), UncheckedReason::NotYetChecked);
    let query = rig.pump();
    assert_eq!(query.len(), 1);
    rig.fail(query[0].id);
    assert_eq!(reason(&rig, 2_496), UncheckedReason::CheckFailed);
    // A row-set change clears U5's failed keys (and sends the query again): the
    // reason is read from the record each time, so it is "not yet" again.
    rig.session.remove_row(3);
    assert_eq!(reason(&rig, 2_496), UncheckedReason::NotYetChecked);

    // 24,000 cannot be asked within the budget, ever.
    let (rig, tick) = Rig::too_big_row();
    assert_eq!(
        ReadModel::unchecked_reason(&rig.session, &tick.coordinate, 24_000),
        UncheckedReason::TooBigToAsk
    );
}

#[test]
fn stops_session_the_rowset_number_is_the_row_lists() {
    let mut rig = Rig::with_grid("2");
    assert_eq!(ReadModel::rowset(&rig.session), 0);
    rig.session.remove_row(3);
    assert_eq!(ReadModel::rowset(&rig.session), 1);
    assert_eq!(ReadModel::rowset(&rig.session), rig.session.rowset());
}
