//! An error outcome for every request kind (Bolt 8, U7; functional spec L3,
//! scenario 13; NFR10.1).
//!
//! No committed fixture holds an error outcome, so the test builds one: the
//! engine's own error document, answered by a "fixture" with a name. It goes
//! through the live failure path of its kind with the engine's "Problem:" and
//! "Code:" lines, and it is never a source and never a used fixture. It is not a
//! miss either: nothing is written to the console and no recorded wording
//! appears.
#![cfg(feature = "recorded")]

mod common;
mod recorded_support;

use common::rig::{FIVE, Rig};
use common::window;
use recorded_support::{
    FIRST, PIN_BAR_1, answer_hit, deliver, draft_with_bars, error_hit, lines_since, mark,
    membership_query_in_the_worker, recorded_grid, window_fetch_live,
};
use timetravel_contract::{ContractError, Outcome, decode_outcome};
use timetravel_viewer_core::{AddOutcome, Applied, Message};

const ERROR_FIXTURE: &str = "a-fixture-holding-an-error";

/// The engine's own error as the lines a live failure of a fetch shows.
fn problem_and_code() -> [String; 2] {
    let Outcome::Error(error) =
        decode_outcome(&common::error_document()).expect("the engine's error document")
    else {
        panic!("the engine answers an error");
    };
    let error: ContractError = error;
    [
        Message::problem_line(&error).line(),
        Message::code_line(&error).line(),
    ]
}

fn assert_not_a_recorded_miss(rig: &mut Rig, before: usize) {
    assert!(
        !lines_since(rig, before)
            .iter()
            .any(|line| line.contains("No recorded response")),
        "an error outcome is an engine answer, not a miss: {:?}",
        lines_since(rig, before)
    );
    assert!(
        rig.session.take_recorded_misses().is_empty(),
        "nothing is logged"
    );
    assert!(!rig.session.is_latched());
}

#[test]
fn errors_an_update_answered_with_an_error_outcome_takes_the_live_failure_path() {
    let mut rig = recorded_grid("2", "two-bar-divisions-2-6");
    rig.session.begin_update(&draft_with_bars("5"));
    let sent = rig.pump();
    let before = mark(&rig);
    let (_, applied) = deliver(&mut rig, sent[0].id, error_hit(ERROR_FIXTURE));
    assert_eq!(applied, Some(Applied::UpdateFailed));
    let Outcome::Error(error) = decode_outcome(&common::error_document()).expect("an outcome")
    else {
        panic!("an error");
    };
    assert_eq!(
        lines_since(&rig, before),
        [Message::engine_error(&error).line()],
        "the engine's message and code, as live"
    );
    assert!(rig.session.is_previous());
    assert_eq!(
        rig.session.used(),
        ["two-bar-divisions-2-6"],
        "not a used fixture"
    );
    assert_not_a_recorded_miss(&mut rig, before);
}

#[test]
fn errors_a_window_answered_with_an_error_outcome_takes_the_live_failure_path() {
    let (mut rig, id) = window_fetch_live();
    let before = mark(&rig);
    let (_, applied) = deliver(&mut rig, id, error_hit(ERROR_FIXTURE));
    assert_eq!(applied, Some(Applied::FetchFailed));
    let [problem, code] = problem_and_code();
    assert_eq!(
        lines_since(&rig, before),
        [
            "Ticks could not be loaded. The ticks already shown stay.".to_owned(),
            problem,
            code
        ]
    );
    assert!(rig.session.memory().is_failed(&window(442, 119, &FIVE)));
    assert_eq!(rig.session.used(), [FIRST]);
    assert_not_a_recorded_miss(&mut rig, before);
}

#[test]
fn errors_a_row_answered_with_an_error_outcome_takes_the_live_failure_path() {
    let mut rig = recorded_grid("2", "two-bar-divisions-2-6");
    assert_eq!(rig.session.add_row("7"), AddOutcome::Added { fetch: true });
    let sent = rig.pump();
    let before = mark(&rig);
    let (_, applied) = deliver(&mut rig, sent[0].id, error_hit(ERROR_FIXTURE));
    assert_eq!(applied, Some(Applied::RowDropped));
    let [problem, code] = problem_and_code();
    assert_eq!(
        lines_since(&rig, before),
        [
            "Row change failed. The previous rows are still shown.".to_owned(),
            problem,
            code
        ]
    );
    assert_eq!(rig.session.row_list().committed(), FIVE);
    assert_eq!(rig.session.used(), ["two-bar-divisions-2-6"]);
    assert_not_a_recorded_miss(&mut rig, before);
}

#[test]
fn errors_a_pinned_tile_answered_with_an_error_outcome_takes_the_live_failure_path() {
    let mut rig = recorded_grid("2", "two-bar-divisions-2-6");
    rig.select(5, 4_800);
    let pin = rig.pump();
    assert_eq!(rig.window_of(pin[0].id), window(1, 1, &FIVE));
    let before = mark(&rig);
    let (_, applied) = deliver(&mut rig, pin[0].id, error_hit(ERROR_FIXTURE));
    assert_eq!(applied, Some(Applied::FetchFailed));
    assert_eq!(lines_since(&rig, before), problem_and_code());
    assert_eq!(rig.session.used(), ["two-bar-divisions-2-6"]);
    assert_not_a_recorded_miss(&mut rig, before);
}

#[test]
fn errors_a_membership_query_answered_with_an_error_outcome_takes_the_live_failure_path() {
    let (mut rig, id) = membership_query_in_the_worker();
    let before = mark(&rig);
    let (_, applied) = deliver(&mut rig, id, error_hit(ERROR_FIXTURE));
    assert_eq!(applied, Some(Applied::MemberFailed));
    assert_eq!(lines_since(&rig, before), problem_and_code());
    assert_eq!(rig.session.used(), ["two-bar-divisions-2-6"]);
    assert_not_a_recorded_miss(&mut rig, before);
}

#[test]
fn errors_an_error_fixture_is_never_a_source_of_a_stored_tile() {
    // The same request answered by a real result gives a tile with a source; the
    // error outcome never does (it stores nothing).
    let mut rig = recorded_grid("2", "two-bar-divisions-2-6");
    rig.select(5, 4_800);
    let pin = rig.pump();
    deliver(&mut rig, pin[0].id, error_hit(ERROR_FIXTURE));
    assert!(rig.session.tiles().pinned().is_none(), "nothing was stored");
    // After a retry the hit stores its tile with its source.
    rig.session.remove_row(3);
    let again = rig.pump();
    assert_eq!(again.len(), 1);
    assert_eq!(
        answer_hit(&mut rig, again[0].id, PIN_BAR_1),
        Applied::TileStored
    );
    assert_eq!(
        rig.session.tiles().pinned().and_then(|tile| tile.source()),
        Some(PIN_BAR_1)
    );
}
