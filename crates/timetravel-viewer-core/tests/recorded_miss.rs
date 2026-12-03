//! The miss answer and its four handlers (Bolt 8, U7; functional spec X1 to X4,
//! X7, D3; scenarios 4, 6, 8f, 10, 10b, 11, 12; NFR10.1, NFR10.6, NFR10.7).
//!
//! Written first: against the checkpoint-1 skeleton a `NoRecording` answer is
//! not yet told from an engine failure, so these fail on behaviour. The pin miss
//! (scenario 10) and the membership miss (scenario 10b) are tested apart: a pin
//! miss asks no membership query and changes no evidence; a membership miss is
//! tested only once the pinned tile is complete, so that the query is asked.
#![cfg(feature = "recorded")]

mod common;
mod recorded_support;

use common::rig::{FIVE, Rig};
use common::window;
use recorded_support::{
    AROUND_500, CHECK_MISS, FIRST, PIN_BAR_1, ROW_MISS, UPDATE_MISS, WINDOW_LOAD_FAILED,
    WINDOW_MISS_442_560, alerts_since, answer_hit, answer_miss, deliver, draft_with_bars,
    has_engine_failure_wording, hit, lines_since, mark, membership_query_in_the_worker, miss,
    recorded_grid, recorded_rig, window_fetch_live,
};
use timetravel_viewer_core::{
    AddOutcome, Applied, Disposition, ReadModel, RequestKind, RowState, SettingsDraft,
    UncheckedReason, UpdateStart,
};

/// The default grid at two bars from rows 2 and 3, start bar 5, four bars (a hit
/// on `bars-5-to-8`), with the tick at the first frame of bar 6 selected and its
/// pinned-tile request in the worker (scenario 10).
fn bars_5_to_8_with_a_selection_in_bar_6() -> (Rig, u64) {
    let mut rig = recorded_rig();
    for division in [4, 5, 6] {
        rig.session.remove_row(division);
    }
    let mut draft = SettingsDraft::default();
    draft.start_bar = "5".to_owned();
    draft.bars_to_show = "4".to_owned();
    assert!(matches!(
        rig.session.begin_update(&draft),
        UpdateStart::Started { .. }
    ));
    let sent = rig.pump();
    assert_eq!(sent.len(), 1);
    assert_eq!(
        answer_hit(&mut rig, sent[0].id, "bars-5-to-8"),
        Applied::GridUpdated
    );
    rig.session.take_events();
    rig.select(2, 5 * 96_000);
    let pin = rig.pump();
    assert_eq!(pin.len(), 1, "the pinned tile of bar 6 is asked for");
    assert_eq!(rig.window_of(pin[0].id), window(6, 1, &[2, 3]));
    let id = pin[0].id;
    (rig, id)
}

// ======================================================================================
// X1: Update grid
// ======================================================================================

#[test]
fn x1_a_missed_update_keeps_the_previous_grid_and_says_the_pinned_text_once() {
    let mut rig = recorded_grid("2", "two-bar-divisions-2-6");
    assert!(matches!(
        rig.session.begin_update(&draft_with_bars("5")),
        UpdateStart::Started { .. }
    ));
    let sent = rig.pump();
    assert_eq!(sent.len(), 1);
    let before = mark(&rig);
    let answer = miss(&rig, sent[0].id);
    let (received, applied) = deliver(&mut rig, sent[0].id, answer);
    assert_eq!(received.disposition, Disposition::Live);
    assert_eq!(applied, Some(Applied::UpdateFailed));
    assert!(
        rig.session.is_previous(),
        "the grid stays as a previous result"
    );
    assert_eq!(rig.session.epoch(), 1, "and it is not replaced");
    assert_eq!(
        alerts_since(&rig, before),
        [UPDATE_MISS],
        "the one alert, with the mockup's hint, and no Code: line"
    );
    assert_eq!(
        lines_since(&rig, before),
        [UPDATE_MISS],
        "nothing else is said: no engine message"
    );
}

#[test]
fn x1_a_missed_first_update_says_grid_not_computed_after_the_alert() {
    let mut rig = recorded_rig();
    let mut draft = SettingsDraft::default();
    draft.start_bar = "3".to_owned();
    draft.bars_to_show = "1".to_owned();
    assert!(matches!(
        rig.session.begin_update(&draft),
        UpdateStart::Started { .. }
    ));
    let sent = rig.pump();
    let before = mark(&rig);
    assert_eq!(answer_miss(&mut rig, sent[0].id), Applied::UpdateFailed);
    assert_eq!(
        lines_since(&rig, before),
        [UPDATE_MISS, "Grid not computed"],
        "scenario 6: the alert, then the status"
    );
    assert_eq!(rig.session.epoch(), 0, "no grid");
    assert!(!rig.session.is_previous());
    assert!(rig.session.used().is_empty());
}

#[test]
fn x1_the_update_alert_is_an_alert_and_the_announced_part_is_its_first_sentence() {
    let mut rig = recorded_rig();
    let sent = {
        rig.session.begin_update(&draft_with_bars("1"));
        rig.pump()
    };
    answer_miss(&mut rig, sent[0].id);
    let alerts: Vec<_> = rig
        .session
        .messages()
        .iter()
        .filter(|message| message.is_alert())
        .collect();
    assert_eq!(alerts.len(), 1);
    assert_eq!(alerts[0].text(), UPDATE_MISS);
    assert_eq!(alerts[0].code(), None, "no Code: line, no code at all");
    assert!(UPDATE_MISS.starts_with(recorded_support::UPDATE_MISS_ANNOUNCED));
}

#[test]
fn x1_a_miss_never_latches_marks_an_engine_failure_or_stops_the_next_update() {
    let mut rig = recorded_grid("2", "two-bar-divisions-2-6");
    rig.session.begin_update(&draft_with_bars("5"));
    let sent = rig.pump();
    answer_miss(&mut rig, sent[0].id);
    assert!(!rig.session.is_latched());
    assert!(!has_engine_failure_wording(&rig), "{:?}", rig.lines());
    // The next Update is sent and answered as any other.
    assert!(matches!(
        rig.session.begin_update(&draft_with_bars("2")),
        UpdateStart::Started { .. }
    ));
    let next = rig.pump();
    assert_eq!(next.len(), 1, "nothing is blocked by the miss");
    assert_eq!(
        answer_hit(&mut rig, next[0].id, "two-bar-divisions-2-6"),
        Applied::GridUpdated
    );
    assert!(!rig.session.is_previous());
}

#[test]
fn x1_every_applied_miss_of_an_update_writes_its_exact_request_text_once() {
    let mut rig = recorded_grid("2", "two-bar-divisions-2-6");
    rig.session.begin_update(&draft_with_bars("5"));
    let first = rig.pump();
    let first_text = rig.text_of(first[0].id);
    answer_miss(&mut rig, first[0].id);
    assert_eq!(rig.session.take_recorded_misses(), [first_text]);
    assert!(
        rig.session.take_recorded_misses().is_empty(),
        "taken once, never repeated"
    );
    // Each new Update that misses is logged again (FS D3).
    rig.session.begin_update(&draft_with_bars("6"));
    let second = rig.pump();
    let second_text = rig.text_of(second[0].id);
    answer_miss(&mut rig, second[0].id);
    assert_eq!(rig.session.take_recorded_misses(), [second_text]);
}

// ======================================================================================
// X2: a window the planner asks for
// ======================================================================================

#[test]
fn x2_a_missed_window_keeps_the_ticks_says_load_failed_and_is_not_retried() {
    let (mut rig, id) = window_fetch_live();
    let serial = rig.session.failure_serial();
    let tiles = rig.session.tiles().len();
    let before = mark(&rig);
    assert_eq!(answer_miss(&mut rig, id), Applied::FetchFailed);
    assert_eq!(
        alerts_since(&rig, before),
        [WINDOW_MISS_442_560],
        "one alert with the bars, no Problem: and no Code: line"
    );
    assert!(rig.session.memory().is_failed(&window(442, 119, &FIVE)));
    assert_eq!(
        rig.session.failure_serial(),
        serial + 1,
        "a window failure takes a serial, as live"
    );
    assert_eq!(
        rig.session.tiles().len(),
        tiles,
        "the ticks already shown stay"
    );
    let plan = rig.session.plan();
    let row = plan.row(2).expect("row 1/2");
    assert_eq!(row.segments[0].state, RowState::LoadFailed);
    assert_eq!(
        rig.session.status_text(2, Some(500)).as_deref(),
        Some(WINDOW_LOAD_FAILED),
        "the row segment says it in recorded words"
    );
    // The same request is not sent again while its key is in failed (W5b).
    rig.session.view_changed();
    assert!(rig.pump().is_empty());
    assert!(!has_engine_failure_wording(&rig), "{:?}", rig.lines());
}

#[test]
fn x2_a_missed_window_is_logged_once_with_its_exact_request_text() {
    let (mut rig, id) = window_fetch_live();
    let text = rig.text_of(id);
    answer_miss(&mut rig, id);
    assert_eq!(rig.session.take_recorded_misses(), [text]);
    rig.session.view_changed();
    assert!(rig.pump().is_empty());
    assert!(
        rig.session.take_recorded_misses().is_empty(),
        "not sent again, so not logged again"
    );
}

#[test]
fn x2_scenario_8f_the_window_for_bars_800_and_801_names_bars_742_to_860() {
    let mut rig = recorded_grid("1000", FIRST);
    rig.show_bars(800, 2);
    let sent = rig.pump();
    assert_eq!(rig.window_of(sent[0].id), window(742, 119, &FIVE));
    let before = mark(&rig);
    answer_miss(&mut rig, sent[0].id);
    assert_eq!(
        alerts_since(&rig, before),
        [
            "No recorded response covers bars 742 to 860. The ticks already shown stay. Recorded mode is still on; nothing was computed live."
        ]
    );
}

#[test]
fn x2_a_window_miss_does_not_latch_and_a_hit_for_another_window_is_stored() {
    let (mut rig, id) = window_fetch_live();
    answer_miss(&mut rig, id);
    assert!(!rig.session.is_latched());
    rig.show_bars(700, 2);
    let next = rig.pump();
    assert_eq!(next.len(), 1);
    assert_eq!(rig.window_of(next[0].id), window(642, 119, &FIVE));
    assert_eq!(
        answer_hit(&mut rig, next[0].id, AROUND_500),
        Applied::TileStored
    );
    assert_eq!(
        rig.session.used(),
        [FIRST, AROUND_500],
        "the miss changed nothing and the hit joined the used fixtures"
    );
}

// ======================================================================================
// X3: a row an Add needs
// ======================================================================================

#[test]
fn x3_a_missed_row_drops_the_tentative_row_and_keeps_the_previous_rows() {
    let mut rig = recorded_grid("2", "two-bar-divisions-2-6");
    assert_eq!(rig.session.add_row("7"), AddOutcome::Added { fetch: true });
    let sent = rig.pump();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].kind, RequestKind::Row);
    let row_window = rig.window_of(sent[0].id);
    let text = rig.text_of(sent[0].id);
    let before = mark(&rig);
    assert_eq!(answer_miss(&mut rig, sent[0].id), Applied::RowDropped);
    assert_eq!(
        rig.session.row_list().committed(),
        FIVE,
        "the previous rows stay"
    );
    assert_eq!(rig.session.row_list().tentative(), None);
    assert_eq!(alerts_since(&rig, before), [ROW_MISS]);
    assert!(!rig.session.is_latched());
    assert!(!has_engine_failure_wording(&rig), "{:?}", rig.lines());
    // Its key joins failed: the same fetch is not sent again at once.
    assert!(
        rig.session.memory().is_failed(&row_window),
        "the row request's key is in failed"
    );
    assert_eq!(rig.session.take_recorded_misses(), [text]);
}

// ======================================================================================
// X4, apart: the pinned tile (scenario 10) and a membership query (scenario 10b)
// ======================================================================================

#[test]
fn x4_pin_miss_keeps_the_selection_raises_one_alert_and_logs_the_pin_request() {
    let (mut rig, id) = bars_5_to_8_with_a_selection_in_bar_6();
    let text = rig.text_of(id);
    let before = mark(&rig);
    assert_eq!(answer_miss(&mut rig, id), Applied::FetchFailed);
    assert_eq!(alerts_since(&rig, before), [CHECK_MISS], "once");
    assert!(rig.session.pinned().is_some(), "the selection stays");
    assert_eq!(rig.session.take_recorded_misses(), [text]);
    assert!(!rig.session.is_latched());
    assert!(!has_engine_failure_wording(&rig), "{:?}", rig.lines());
}

#[test]
fn x4_pin_miss_asks_no_membership_query_and_changes_no_evidence() {
    let (mut rig, id) = bars_5_to_8_with_a_selection_in_bar_6();
    let position = rig.session.pinned().expect("selected").coordinate.clone();
    let states_before: Vec<_> = [2, 3]
        .into_iter()
        .map(|division| rig.session.membership_state(&position, division))
        .collect();
    answer_miss(&mut rig, id);
    assert_eq!(
        rig.session.take_recorded_misses().len(),
        1,
        "the pin request is logged once"
    );
    assert!(
        rig.pump().is_empty(),
        "no query is asked while the pinned tile is not held (next_member_query)"
    );
    let states_after: Vec<_> = [2, 3]
        .into_iter()
        .map(|division| rig.session.membership_state(&position, division))
        .collect();
    assert_eq!(states_after, states_before, "no evidence added or erased");
    for division in [2, 3] {
        assert_eq!(
            rig.session.unchecked_reason(&position, division),
            UncheckedReason::NotYetChecked,
            "a pin miss changes no inspector line: nothing is called a failed check"
        );
    }
}

#[test]
fn x4_pin_miss_raises_no_load_failed_row_text() {
    let (mut rig, id) = bars_5_to_8_with_a_selection_in_bar_6();
    answer_miss(&mut rig, id);
    assert_eq!(rig.session.take_recorded_misses().len(), 1);
    for division in [2, 3] {
        assert_eq!(
            rig.session.status_text(division, Some(6)),
            None,
            "a live pin failure raises no load failed row either"
        );
    }
}

#[test]
fn x4_pin_miss_is_one_alert_per_selection_not_one_per_request() {
    let (mut rig, id) = bars_5_to_8_with_a_selection_in_bar_6();
    let before = mark(&rig);
    answer_miss(&mut rig, id);
    // Removing a row clears failed keys; the pin request (now rows 2 only) is
    // asked again for the same selection and misses again: the identical line is
    // not added again.
    rig.session.remove_row(3);
    let again = rig.pump();
    assert_eq!(again.len(), 1);
    assert_eq!(rig.window_of(again[0].id), window(6, 1, &[2]));
    answer_miss(&mut rig, again[0].id);
    assert_eq!(alerts_since(&rig, before), [CHECK_MISS], "still once");
    // A new selection is a new once.
    rig.select(2, 6 * 96_000);
    let other = rig.pump();
    assert_eq!(rig.window_of(other[0].id), window(7, 1, &[2]));
    answer_miss(&mut rig, other[0].id);
    assert_eq!(alerts_since(&rig, before), [CHECK_MISS, CHECK_MISS]);
}

#[test]
fn x4_a_selection_cleared_and_chosen_again_is_a_new_selection_with_its_own_once() {
    // FS X4: "once per selection". Choosing the same tick again after the
    // selection was cleared is a new selection, so a miss for it is announced
    // again; the dedupe is not kept for a position for the whole session.
    let (mut rig, id) = bars_5_to_8_with_a_selection_in_bar_6();
    let before = mark(&rig);
    answer_miss(&mut rig, id);
    assert_eq!(alerts_since(&rig, before), [CHECK_MISS]);
    rig.session.set_pin(None);
    rig.select(2, 5 * 96_000);
    // Removing a row clears the failed keys, so the pin request is asked again
    // (for the one row left) and misses again.
    rig.session.remove_row(3);
    let again = rig.pump();
    assert_eq!(again.len(), 1);
    assert_eq!(rig.window_of(again[0].id), window(6, 1, &[2]));
    answer_miss(&mut rig, again[0].id);
    assert_eq!(
        alerts_since(&rig, before),
        [CHECK_MISS, CHECK_MISS],
        "a cleared and chosen-again selection is a new once"
    );
}

#[test]
fn x4_pin_hit_stores_the_pinned_tile_with_its_source_and_raises_nothing() {
    let (mut rig, id) = {
        let mut rig = recorded_grid("2", "two-bar-divisions-2-6");
        rig.select(5, 4_800);
        let pin = rig.pump();
        assert_eq!(rig.window_of(pin[0].id), window(1, 1, &FIVE));
        let id = pin[0].id;
        (rig, id)
    };
    let before = mark(&rig);
    assert_eq!(answer_hit(&mut rig, id, PIN_BAR_1), Applied::TileStored);
    assert_eq!(alerts_since(&rig, before), Vec::<String>::new());
    assert!(rig.session.take_recorded_misses().is_empty());
    let pinned = rig
        .session
        .tiles()
        .pinned()
        .expect("the pinned tile is held");
    assert_eq!(
        pinned.source(),
        Some(PIN_BAR_1),
        "the pinned tile records the fixture that answered it (FS S1)"
    );
}

#[test]
fn x4_membership_miss_is_a_failed_check_for_that_row_only() {
    let (mut rig, id) = membership_query_in_the_worker();
    let position = rig.session.pinned().expect("selected").coordinate.clone();
    let reaches = rig.session.membership_state(&position, 2);
    let does_not = rig.session.membership_state(&position, 3);
    let before = mark(&rig);
    assert_eq!(answer_miss(&mut rig, id), Applied::MemberFailed);
    assert_eq!(
        rig.session.unchecked_reason(&position, 2496),
        UncheckedReason::NoRecording,
        "the row's reason is the failed check, in recorded words"
    );
    assert_eq!(rig.session.membership_state(&position, 2), reaches);
    assert_eq!(
        rig.session.membership_state(&position, 3),
        does_not,
        "evidence held for other rows is never erased by a miss"
    );
    assert_eq!(alerts_since(&rig, before), [CHECK_MISS]);
    assert!(!rig.session.is_latched());
    assert!(!has_engine_failure_wording(&rig), "{:?}", rig.lines());
}

#[test]
fn x4_membership_miss_logs_its_query_and_is_not_asked_again() {
    let (mut rig, id) = membership_query_in_the_worker();
    let text = rig.text_of(id);
    answer_miss(&mut rig, id);
    assert_eq!(rig.session.take_recorded_misses(), [text]);
    rig.session.view_changed();
    assert!(rig.pump().is_empty(), "its key is in failed (W5b)");
}

#[test]
fn x4_scenario_10b_a_pin_miss_then_a_membership_miss_of_one_selection_is_one_alert() {
    // The default grid, the 1/5-beat tick of bar 1 selected (a pin hit), then a
    // dense row added: the pin request is built from every fitted row, so the
    // planner asks for a new pinned tile (rows 2 to 6 and 40), which has no
    // fixture (a pin miss, one alert). The pinned tile of the five rows is still
    // held, so the one-row query for 1/40 is then asked and misses too: the
    // selection is retained as unverified for that row and the alert, being the
    // same line, is not added again.
    let mut rig = recorded_grid("2", "two-bar-divisions-2-6");
    rig.select(5, 4_800);
    let pin = rig.pump();
    assert_eq!(
        answer_hit(&mut rig, pin[0].id, PIN_BAR_1),
        Applied::TileStored
    );
    let position = rig.session.pinned().expect("selected").coordinate.clone();
    assert_eq!(
        rig.session.add_row("40"),
        AddOutcome::Added { fetch: false },
        "1/40 is dense at Fit: no fetch for the row itself"
    );
    let before = mark(&rig);
    let new_pin = rig.pump();
    assert_eq!(new_pin.len(), 1, "the new pinned tile is asked for");
    assert_eq!(
        rig.window_of(new_pin[0].id),
        window(1, 1, &[2, 3, 4, 5, 6, 40])
    );
    assert_eq!(answer_miss(&mut rig, new_pin[0].id), Applied::FetchFailed);
    assert_eq!(
        alerts_since(&rig, before),
        [CHECK_MISS],
        "the pin miss: once"
    );
    let query = rig.pump();
    assert_eq!(
        query.len(),
        1,
        "the held pinned tile lets the query be asked"
    );
    assert_eq!(query[0].kind, RequestKind::Member);
    assert_eq!(answer_miss(&mut rig, query[0].id), Applied::MemberFailed);
    assert_eq!(
        alerts_since(&rig, before),
        [CHECK_MISS],
        "the same line is not added again for the same selection"
    );
    assert_eq!(
        rig.session.unchecked_reason(&position, 40),
        UncheckedReason::NoRecording
    );
}

// ======================================================================================
// X7: a miss of a superseded request is not a miss
// ======================================================================================

#[test]
fn x7_a_miss_for_a_superseded_update_is_dropped_without_a_line_or_a_log() {
    let mut rig = recorded_grid("2", "two-bar-divisions-2-6");
    rig.session.begin_update(&draft_with_bars("5"));
    let sent = rig.pump();
    // A newer Update supersedes the one in the worker.
    assert!(matches!(
        rig.session.begin_update(&draft_with_bars("6")),
        UpdateStart::Started { .. }
    ));
    let before = mark(&rig);
    let answer = miss(&rig, sent[0].id);
    let (received, applied) = deliver(&mut rig, sent[0].id, answer);
    assert_eq!(received.disposition, Disposition::Discarded);
    assert_eq!(applied, None);
    assert!(alerts_since(&rig, before).is_empty());
    assert!(
        rig.session.take_recorded_misses().is_empty(),
        "neither shown nor logged"
    );
    // Control: the newer Update's own miss is applied, shown and logged.
    let next = rig.pump();
    assert_eq!(next.len(), 1);
    let text = rig.text_of(next[0].id);
    assert_eq!(answer_miss(&mut rig, next[0].id), Applied::UpdateFailed);
    assert_eq!(rig.session.take_recorded_misses(), [text]);
}

#[test]
fn x7_a_miss_for_a_window_of_an_older_epoch_is_dropped_silently() {
    let (mut rig, id) = window_fetch_live();
    // A newer Update supersedes the window in the worker, and is answered.
    rig.session.begin_update(&draft_with_bars("1000"));
    let before = mark(&rig);
    let answer = miss(&rig, id);
    let (received, applied) = deliver(&mut rig, id, answer);
    assert_eq!(received.disposition, Disposition::Discarded);
    assert_eq!(applied, None);
    assert!(alerts_since(&rig, before).is_empty());
    assert!(rig.session.take_recorded_misses().is_empty());
    assert!(!rig.session.memory().is_failed(&window(442, 119, &FIVE)));
    // Control: the newer Update's own miss is applied and logged.
    let next = rig.pump();
    assert_eq!(next.len(), 1);
    let text = rig.text_of(next[0].id);
    assert_eq!(answer_miss(&mut rig, next[0].id), Applied::UpdateFailed);
    assert_eq!(rig.session.take_recorded_misses(), [text]);
}

#[test]
fn x7_a_hit_for_a_superseded_update_is_dropped_and_its_fixture_is_not_used() {
    // Scenario 12.
    let mut rig = recorded_rig();
    rig.session.begin_update(&draft_with_bars("2"));
    let sent = rig.pump();
    rig.session.begin_update(&draft_with_bars("1"));
    let answer = hit(&rig, sent[0].id, "two-bar-divisions-2-6");
    let (received, applied) = deliver(&mut rig, sent[0].id, answer);
    assert_eq!(received.disposition, Disposition::Discarded);
    assert_eq!(applied, None);
    assert!(rig.session.used().is_empty());
    assert!(rig.session.take_recorded_misses().is_empty());
    // Control: the newer Update's own hit is applied and its fixture is used.
    let next = rig.pump();
    assert_eq!(next.len(), 1);
    assert_eq!(
        answer_hit(&mut rig, next[0].id, "one-bar-divisions-5-6"),
        Applied::GridUpdated
    );
    assert_eq!(rig.session.used(), ["one-bar-divisions-5-6"]);
}
