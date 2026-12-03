//! The used fixtures of a grid and their sources (Bolt 8, U7; functional spec S1,
//! S2, B3 input, A15; scenarios 2, 8, 9, 12; NFR10.6, NFR10.7).
//!
//! Written first, against the skeleton: `used` is never filled, so these fail on
//! behaviour. `used` is the ordered list of the drawn fixtures applied since the
//! grid's last successful Update; pin and membership hits add nothing.
#![cfg(feature = "recorded")]

mod common;
mod recorded_support;

use std::collections::HashSet;

use common::rig::{FIVE, Rig};
use common::window;
use recorded_support::{
    AROUND_500, FIRST, PIN_BAR_1, answer_hit, answer_miss, deliver, draft_with_bars, error_hit,
    hit, lines_since, membership_query_in_the_worker, recorded_grid, window_fetch_live,
};
use timetravel_viewer_core::{Applied, ReadModel, UpdateStart, recorded_texts};

/// Pans to bars `first` and `first + 1`, answers the window the planner asks for
/// with a hit on `name`, and returns what it applied.
fn window_hit(rig: &mut Rig, first: u64, name: &str) -> Applied {
    rig.show_bars(first, 2);
    let sent = rig.pump();
    assert_eq!(sent.len(), 1, "the view at bar {first} asks for a window");
    answer_hit(rig, sent[0].id, name)
}

// ======================================================================================
// S2: the initial fixture, the order, the reset
// ======================================================================================

#[test]
fn used_scenario_2_a_successful_update_sets_used_to_its_initial_fixture_alone() {
    let rig = recorded_grid("2", "two-bar-divisions-2-6");
    assert_eq!(rig.session.used(), ["two-bar-divisions-2-6"]);
}

#[test]
fn used_in_live_mode_is_empty_and_tiles_have_no_source() {
    let mut rig = Rig::with_grid("2");
    assert!(!rig.session.is_recorded());
    assert!(rig.session.used().is_empty());
    let _ = rig.pump();
    let position = rig
        .session
        .tiles()
        .visible_ticks(5, &common::frames(4_800), &common::frames(4_801))
        .first()
        .map(|tick| tick.key().clone())
        .expect("the 1/5 tick");
    assert_eq!(rig.session.tick_source(&position), None);
}

#[test]
fn used_adds_each_drawn_fixture_once_in_the_order_it_was_first_applied() {
    let mut rig = recorded_grid("1000", FIRST);
    assert_eq!(window_hit(&mut rig, 500, AROUND_500), Applied::TileStored);
    assert_eq!(window_hit(&mut rig, 800, "w800"), Applied::TileStored);
    assert_eq!(rig.session.used(), [FIRST, AROUND_500, "w800"]);
    // A second window answered by a fixture already used adds nothing.
    assert_eq!(window_hit(&mut rig, 200, AROUND_500), Applied::TileStored);
    assert_eq!(rig.session.used(), [FIRST, AROUND_500, "w800"]);
}

#[test]
fn used_a_row_hit_adds_its_fixture() {
    let mut rig = recorded_grid("2", "two-bar-divisions-2-6");
    assert!(matches!(
        rig.session.add_row("7"),
        timetravel_viewer_core::AddOutcome::Added { fetch: true }
    ));
    let sent = rig.pump();
    assert_eq!(
        answer_hit(&mut rig, sent[0].id, "row-7"),
        Applied::RowCommitted
    );
    assert_eq!(rig.session.used(), ["two-bar-divisions-2-6", "row-7"]);
}

#[test]
fn used_a_successful_update_replaces_the_list() {
    let mut rig = recorded_grid("1000", FIRST);
    window_hit(&mut rig, 500, AROUND_500);
    assert_eq!(rig.session.used().len(), 2);
    assert!(matches!(
        rig.session.begin_update(&draft_with_bars("999")),
        UpdateStart::Started { .. }
    ));
    let sent = rig.pump();
    assert_eq!(
        answer_hit(&mut rig, sent[0].id, "another-first-window"),
        Applied::GridUpdated
    );
    assert_eq!(
        rig.session.used(),
        ["another-first-window"],
        "scenario 8h: the new grid's list is its own"
    );
}

// ======================================================================================
// What changes nothing
// ======================================================================================

#[test]
fn used_is_unchanged_by_a_missed_update_and_the_previous_grid_keeps_its_list() {
    let mut rig = recorded_grid("1000", FIRST);
    window_hit(&mut rig, 500, AROUND_500);
    rig.session.begin_update(&draft_with_bars("5"));
    let sent = rig.pump();
    answer_miss(&mut rig, sent[0].id);
    assert_eq!(rig.session.used(), [FIRST, AROUND_500]);
}

#[test]
fn used_is_unchanged_by_a_missed_window_row_pin_and_membership_query() {
    let (mut rig, id) = window_fetch_live();
    answer_miss(&mut rig, id);
    assert_eq!(rig.session.used(), [FIRST], "a window miss");

    let mut rig = recorded_grid("2", "two-bar-divisions-2-6");
    rig.session.add_row("7");
    let sent = rig.pump();
    answer_miss(&mut rig, sent[0].id);
    assert_eq!(rig.session.used(), ["two-bar-divisions-2-6"], "a row miss");

    let mut rig = recorded_grid("2", "two-bar-divisions-2-6");
    rig.select(5, 4_800);
    let pin = rig.pump();
    answer_miss(&mut rig, pin[0].id);
    assert_eq!(rig.session.used(), ["two-bar-divisions-2-6"], "a pin miss");

    let (mut rig, id) = membership_query_in_the_worker();
    answer_miss(&mut rig, id);
    assert_eq!(
        rig.session.used(),
        ["two-bar-divisions-2-6"],
        "a membership miss"
    );
}

#[test]
fn used_is_unchanged_by_pin_and_membership_hits() {
    // A15: a pin fixture or a membership fixture is evidence, never a drawn tick.
    let mut rig = recorded_grid("2", "two-bar-divisions-2-6");
    rig.select(5, 4_800);
    let pin = rig.pump();
    assert_eq!(
        answer_hit(&mut rig, pin[0].id, PIN_BAR_1),
        Applied::TileStored
    );
    assert_eq!(rig.session.used(), ["two-bar-divisions-2-6"], "a pin hit");

    let (mut rig, id) = membership_query_in_the_worker();
    assert_eq!(
        rig.session.used(),
        ["two-bar-divisions-2-6"],
        "the pin hit before the query"
    );
    assert_eq!(
        answer_hit(&mut rig, id, "member-1-divisions-2496"),
        Applied::MemberResolved
    );
    assert_eq!(
        rig.session.used(),
        ["two-bar-divisions-2-6"],
        "a membership hit"
    );
}

#[test]
fn used_is_unchanged_by_a_failed_update_and_never_holds_an_error_fixture() {
    // L3: an error outcome is answered as an error and is not a used fixture.
    let mut rig = recorded_grid("1000", FIRST);
    rig.session.begin_update(&draft_with_bars("5"));
    let sent = rig.pump();
    let (_, applied) = deliver(
        &mut rig,
        sent[0].id,
        error_hit("a-fixture-holding-an-error"),
    );
    assert_eq!(applied, Some(Applied::UpdateFailed));
    assert_eq!(rig.session.used(), [FIRST]);
}

#[test]
fn used_is_unchanged_by_a_discarded_window_hit() {
    let (mut rig, id) = window_fetch_live();
    // A newer Update supersedes the window in the worker.
    rig.session.begin_update(&draft_with_bars("1000"));
    let answer = hit(&rig, id, AROUND_500);
    let (_, applied) = deliver(&mut rig, id, answer);
    assert_eq!(applied, None);
    assert_eq!(rig.session.used(), [FIRST]);
}

// ======================================================================================
// S8: deterministic and bounded; the banner's cap on the live list (scenario 9)
// ======================================================================================

fn five_fixtures_in_one_grid() -> Rig {
    let mut rig = recorded_grid("1000", "n1");
    for (first, name) in [(500, "n2"), (800, "n3"), (200, "n4"), (300, "n5")] {
        assert_eq!(window_hit(&mut rig, first, name), Applied::TileStored);
    }
    rig
}

#[test]
fn used_scenario_9_five_fixtures_give_the_capped_banner_line() {
    let rig = five_fixtures_in_one_grid();
    assert_eq!(rig.session.used(), ["n1", "n2", "n3", "n4", "n5"]);
    assert_eq!(
        recorded_texts::banner_lines(rig.session.used()),
        [
            "RECORDED RESPONSE: n1 (not computed live; developer setting is on)",
            "Also from: n2, n3, n4, and 1 more"
        ]
    );
}

#[test]
fn used_never_exceeds_the_distinct_names_of_the_set() {
    let mut rig = five_fixtures_in_one_grid();
    // Many more windows answered by the same five fixtures add nothing.
    for (first, name) in [(600, "n3"), (700, "n2"), (400, "n5"), (900, "n1")] {
        window_hit(&mut rig, first, name);
    }
    let used = rig.session.used();
    assert_eq!(used.len(), 5);
    assert_eq!(used.iter().collect::<HashSet<_>>().len(), used.len());
}

#[test]
fn used_is_deterministic_the_same_sequence_gives_the_same_list_and_lines() {
    let run = || {
        let rig = five_fixtures_in_one_grid();
        (rig.session.used().to_vec(), lines_since(&rig, 0))
    };
    let (used, lines) = run();
    assert_eq!(used.len(), 5, "the sequence fills the list");
    assert_eq!((used, lines), run());
}

#[test]
fn used_scenario_8_the_walkthrough_orders_first_window_then_around_bar_500() {
    let mut rig = recorded_grid("1000", FIRST);
    // 8b: the view at bars 3 and 4 needs no new window (the first holds them).
    rig.show_bars(3, 2);
    assert!(rig.pump().is_empty());
    assert_eq!(rig.session.used(), [FIRST]);
    // 8c: bars 500 and 501 ask for bars 442 to 560.
    rig.show_bars(500, 2);
    let sent = rig.pump();
    assert_eq!(rig.window_of(sent[0].id), window(442, 119, &FIVE));
    answer_hit(&mut rig, sent[0].id, AROUND_500);
    assert_eq!(rig.session.used(), [FIRST, AROUND_500]);
}
