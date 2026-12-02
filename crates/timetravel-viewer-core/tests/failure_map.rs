//! The window-failure map and `load_outstanding` (FD N3, N7; scenarios 19, 19g,
//! 19h, 49 to 52; the owner's carry-forward: a duplicate blocked-move
//! announcement is suppressed only by a newer **window** failure that covers the
//! move's current target; one press survives planned, queued, running and
//! received-but-unapplied). Bolt 6, Step 2: written before the behaviour;
//! against the stubs these fail.
//!
//! The real `GridSession` over the real engine, as the page drives it.

mod common;

use common::rig::{FIVE, Rig};
use common::window;
use timetravel_viewer_core::{
    AddOutcome, Applied, BridgeAnswer, ReadModel, RequestKind, SettingsDraft,
};

const ALERT: &str = "Ticks could not be loaded. The ticks already shown stay.";

fn serial(rig: &Rig) -> u64 {
    ReadModel::failure_serial(&rig.session)
}

fn covering(rig: &Rig, division: u64, bar: u64) -> Option<u64> {
    ReadModel::failure_covering(&rig.session, division, bar)
}

// ---- only a window failure raises the alert and enters the map ----------------------

#[test]
fn failure_map_a_failed_window_raises_the_alert_enters_the_map_and_takes_serial_1() {
    let (mut rig, live) = Rig::window_fetch_live();
    assert_eq!(serial(&rig), 0, "no window has failed yet");
    assert_eq!(rig.fail(live.id), Applied::FetchFailed);
    assert_eq!(rig.count_lines_containing(ALERT), 1);
    // The serial is the counter's value after its increment.
    assert_eq!(serial(&rig), 1);
    assert_eq!(rig.session.memory().window_failure_count(), 1);
    // The key (442, 119, rows 2 to 6) covers bars 442 to 560 for the rows it lists.
    assert_eq!(covering(&rig, 2, 442), Some(1));
    assert_eq!(covering(&rig, 6, 560), Some(1));
    assert_eq!(covering(&rig, 2, 441), None, "one bar before the key");
    assert_eq!(covering(&rig, 2, 561), None, "one bar after the key");
    assert_eq!(covering(&rig, 7, 500), None, "a row the key does not list");
}

#[test]
fn failure_map_a_failed_row_fetch_is_not_a_window_failure() {
    // R2: its own Problem and Code lines, no "Ticks could not be loaded" alert,
    // and nothing in the map even though U5's failed set records the key.
    let mut rig = Rig::with_grid("2");
    assert_eq!(rig.session.add_row("8"), AddOutcome::Added { fetch: true });
    let fetch = rig.pump();
    assert_eq!(fetch[0].kind, RequestKind::Row);
    assert_eq!(rig.fail(fetch[0].id), Applied::RowDropped);
    assert_eq!(rig.count_lines_containing(ALERT), 0);
    assert_eq!(rig.count_lines_containing("Problem: "), 1);
    assert_eq!(serial(&rig), 0);
    assert_eq!(rig.session.memory().window_failure_count(), 0);
    assert_eq!(covering(&rig, 8, 1), None);
}

#[test]
fn failure_map_a_failed_pin_fetch_is_not_a_window_failure_though_it_is_of_kind_window() {
    let mut rig = Rig::with_grid("2");
    rig.select(2, 12_000);
    let pin = rig.pump();
    assert_eq!(pin.len(), 1);
    assert_eq!(
        pin[0].kind,
        RequestKind::Window,
        "the pin fetch is also a window kind"
    );
    assert_eq!(rig.fail(pin[0].id), Applied::FetchFailed);
    assert!(
        rig.session.memory().is_failed(&window(1, 1, &FIVE)),
        "U5 records the key"
    );
    assert_eq!(rig.count_lines_containing(ALERT), 0);
    assert_eq!(rig.count_lines_containing("Problem: "), 1);
    assert_eq!(serial(&rig), 0);
    assert_eq!(rig.session.memory().window_failure_count(), 0);
    assert_eq!(covering(&rig, 2, 1), None);
}

#[test]
fn failure_map_a_failed_membership_query_is_not_a_window_failure() {
    // Scenario 19h (a): U5 scenario 8d's failed one-row query.
    let (mut rig, _tick) = Rig::decided_by_one_row();
    let query = rig.pump();
    assert_eq!(query[0].kind, RequestKind::Member);
    assert_eq!(rig.fail(query[0].id), Applied::MemberFailed);
    assert!(rig.session.memory().is_failed(&window(1, 1, &[2_496])));
    assert_eq!(rig.count_lines_containing(ALERT), 0);
    assert_eq!(serial(&rig), 0);
    assert_eq!(rig.session.memory().window_failure_count(), 0);
    assert_eq!(covering(&rig, 2_496, 1), None);
}

// ---- the serial and the greatest covering serial -----------------------------------

#[test]
fn failure_map_overlapping_keys_both_cover_a_bar_and_the_greatest_serial_wins() {
    let (mut rig, live) = Rig::window_fetch_live();
    rig.fail(live.id); // serial 1: bars 442 to 560
    // A second view just below it wants a different window that overlaps the first
    // (bars 440 and 441 are missing; the request is moved earlier by the margin).
    rig.show_bars(440, 2);
    let next = rig.pump();
    assert_eq!(next.len(), 1);
    let second = rig.window_of(next[0].id);
    assert_ne!(second, window(442, 119, &FIVE), "a different key");
    assert!(second.first_bar < 442 && second.last_bar() >= 442 && second.last_bar() < 560);
    rig.fail(next[0].id); // serial 2
    assert_eq!(serial(&rig), 2);
    assert_eq!(rig.session.memory().window_failure_count(), 2);
    // Bars only the first key covers, only the second, and both.
    assert_eq!(covering(&rig, 2, 560), Some(1));
    assert_eq!(covering(&rig, 2, second.first_bar), Some(2));
    assert_eq!(
        covering(&rig, 2, 450),
        Some(2),
        "both cover it: the greatest"
    );
    assert_eq!(covering(&rig, 4, 450), Some(2));
}

// ---- cleared at the three places U5 clears its failed set --------------------------

#[test]
fn failure_map_is_cleared_at_a_new_epoch_and_its_size_returns_to_zero() {
    let (mut rig, live) = Rig::window_fetch_live();
    rig.fail(live.id);
    assert_eq!(rig.session.memory().window_failure_count(), 1);
    assert!(matches!(
        rig.session.begin_update(&SettingsDraft::default()),
        timetravel_viewer_core::UpdateStart::Started { .. }
    ));
    let update = rig.pump();
    assert_eq!(update[0].kind, RequestKind::Update);
    assert_eq!(rig.answer(update[0].id), Applied::GridUpdated);
    assert_eq!(rig.session.epoch(), 2);
    assert_eq!(rig.session.memory().window_failure_count(), 0);
    assert_eq!(covering(&rig, 2, 500), None);
    assert_eq!(
        serial(&rig),
        1,
        "the counter is never reset: a later failure is newer"
    );
}

#[test]
fn failure_map_is_cleared_when_the_row_list_changes() {
    let (mut rig, live) = Rig::window_fetch_live();
    rig.fail(live.id);
    assert_eq!(covering(&rig, 2, 500), Some(1));
    rig.session.remove_row(3);
    assert_eq!(rig.session.memory().window_failure_count(), 0);
    assert_eq!(covering(&rig, 2, 500), None);
    assert_eq!(serial(&rig), 1);
    // An Add clears it too.
    let (mut rig, live) = Rig::window_fetch_live();
    rig.fail(live.id);
    assert_eq!(rig.session.add_row("7"), AddOutcome::Added { fetch: true });
    assert_eq!(rig.session.memory().window_failure_count(), 0);
}

#[test]
fn failure_map_is_cleared_when_a_tentative_row_is_dropped_and_keeps_no_history() {
    let (mut rig, live) = Rig::window_fetch_live();
    rig.fail(live.id);
    assert_eq!(rig.session.add_row("7"), AddOutcome::Added { fetch: true });
    let fetch = rig.pump();
    assert_eq!(rig.fail(fetch[0].id), Applied::RowDropped);
    assert_eq!(rig.session.memory().window_failure_count(), 0);
    assert_eq!(covering(&rig, 2, 500), None);
    assert_eq!(serial(&rig), 1, "no session-long history, only the counter");
    // A new window failure afterwards is numbered after the old one.
    rig.show_bars(300, 2);
    let next = rig.pump();
    assert_eq!(next[0].kind, RequestKind::Window);
    rig.fail(next[0].id);
    assert_eq!(serial(&rig), 2);
    assert_eq!(rig.session.memory().window_failure_count(), 1);
}

// ---- the planner's memory on its own ------------------------------------------------

#[test]
fn failure_map_the_memory_numbers_window_failures_and_clears_with_the_failed_set() {
    use timetravel_viewer_core::RequestMemory;
    let mut memory = RequestMemory::new();
    assert_eq!(
        (memory.failure_serial(), memory.window_failure_count()),
        (0, 0)
    );
    let first = window(10, 5, &[2, 3]);
    assert_eq!(memory.mark_window_failed(first.clone()), 1);
    assert!(
        memory.is_failed(&first),
        "a window failure is also a failed key"
    );
    assert_eq!(memory.mark_window_failed(window(12, 5, &[2])), 2);
    assert_eq!(memory.failure_serial(), 2);
    // Inclusive at both ends of the bars; the rows the key lists.
    assert_eq!(memory.failure_covering(2, 10), Some(1));
    assert_eq!(
        memory.failure_covering(2, 12),
        Some(2),
        "both cover bar 12: the greatest"
    );
    assert_eq!(
        memory.failure_covering(3, 12),
        Some(1),
        "only the first lists 1/3"
    );
    assert_eq!(memory.failure_covering(2, 16), Some(2));
    assert_eq!(memory.failure_covering(2, 17), None);
    assert_eq!(memory.failure_covering(2, 9), None);
    // A key that failed through `mark_failed` (row, pin, membership) is not here.
    memory.mark_failed(window(1, 1, &[2]));
    assert_eq!(memory.failure_serial(), 2);
    assert_eq!(memory.failure_covering(2, 1), None);
    // Clearing the failed set clears the map; the counter stays.
    memory.clear_failed();
    assert_eq!(memory.window_failure_count(), 0);
    assert_eq!(memory.failure_covering(2, 10), None);
    assert_eq!(memory.failure_serial(), 2);
    assert_eq!(memory.mark_window_failed(window(10, 5, &[2])), 3);
}

// ---- load_outstanding through the stages of the handoff -----------------------------

/// The 1,000-bar grid with bars 1 to 119 loaded and the view on bars 117 and 118
/// (everything shown is held, nothing is wanted).
fn at_rest() -> Rig {
    let mut rig = Rig::with_grid("1000");
    rig.show_bars(117, 2);
    assert!(rig.pump().is_empty(), "everything shown is held");
    rig
}

#[test]
fn load_outstanding_follows_one_load_from_planned_to_queued_to_running_to_received_to_applied() {
    let mut rig = at_rest();
    assert!(
        !ReadModel::load_outstanding(&rig.session, 2, 120),
        "nothing is wanted"
    );
    // PLANNED: the move's own reveal changed the view; the planner has not run.
    rig.set_bars_without_planner(119, 2);
    assert!(rig.session.gate().is_idle(), "the slot is not filled yet");
    assert!(
        ReadModel::load_outstanding(&rig.session, 2, 120),
        "planned: the live plan wants it"
    );
    assert!(
        !ReadModel::load_outstanding(&rig.session, 2, 119),
        "bar 119 is held"
    );
    assert!(
        !ReadModel::load_outstanding(&rig.session, 7, 120),
        "a row that is not shown"
    );
    // QUEUED: the planner has run and the window waits in the slot.
    rig.session.view_changed();
    assert_eq!(rig.session.gate().waiting_kind(), Some(RequestKind::Window));
    assert!(ReadModel::load_outstanding(&rig.session, 2, 120), "queued");
    // RUNNING: in the worker.
    let sent = rig.pump();
    assert_eq!(sent.len(), 1);
    assert_eq!(
        rig.session.gate().in_worker().map(|running| running.id),
        Some(sent[0].id)
    );
    assert!(ReadModel::load_outstanding(&rig.session, 2, 120), "running");
    // RECEIVED BUT NOT APPLIED.
    let answer = rig.real_answer(sent[0].id);
    rig.receive(sent[0].id, answer);
    assert!(rig.session.gate().in_worker().is_none());
    assert!(
        ReadModel::load_outstanding(&rig.session, 2, 120),
        "received, not applied"
    );
    // APPLIED: the bar is held, so there is nothing outstanding.
    assert_eq!(rig.apply(sent[0].id), Applied::TileStored);
    assert!(!ReadModel::load_outstanding(&rig.session, 2, 120));
}

#[test]
fn load_outstanding_ignores_a_superseded_request_in_the_worker() {
    // The window for bar 120 runs; Update grid supersedes it. Nothing for bar 120
    // is wanted until the update is applied, so a pending move would exit rather
    // than wait for a result that will be discarded.
    let mut rig = at_rest();
    rig.show_bars(119, 2);
    let sent = rig.pump();
    assert!(
        ReadModel::load_outstanding(&rig.session, 2, 120),
        "running and live"
    );
    assert!(matches!(
        rig.session.begin_update(&SettingsDraft::default()),
        timetravel_viewer_core::UpdateStart::Started { .. }
    ));
    assert!(
        rig.session
            .gate()
            .in_worker()
            .is_some_and(|running| running.superseded)
    );
    assert!(!ReadModel::load_outstanding(&rig.session, 2, 120));
    assert_eq!(sent.len(), 1);
}

#[test]
fn load_outstanding_ignores_a_received_answer_that_has_become_stale() {
    let mut rig = at_rest();
    rig.show_bars(119, 2);
    let sent = rig.pump();
    let answer = rig.real_answer(sent[0].id);
    rig.receive(sent[0].id, answer);
    assert!(
        ReadModel::load_outstanding(&rig.session, 2, 120),
        "received and live"
    );
    rig.session.begin_update(&SettingsDraft::default());
    assert!(
        !ReadModel::load_outstanding(&rig.session, 2, 120),
        "a newer update makes the received answer stale: it will be discarded at apply"
    );
    assert_eq!(rig.apply(sent[0].id), Applied::Discarded);
}

#[test]
fn load_outstanding_is_false_once_the_bridge_has_latched() {
    let mut rig = at_rest();
    rig.show_bars(119, 2);
    let sent = rig.pump();
    assert!(ReadModel::load_outstanding(&rig.session, 2, 120));
    let (received, _) = rig.deliver(sent[0].id, BridgeAnswer::Trapped("unreachable".to_owned()));
    assert!(received.console_detail.is_some());
    assert!(rig.session.is_latched());
    assert!(!ReadModel::load_outstanding(&rig.session, 2, 120));
}

#[test]
fn load_outstanding_a_failed_load_is_not_outstanding_and_a_held_bar_never_is() {
    let mut rig = at_rest();
    rig.show_bars(119, 2);
    let sent = rig.pump();
    assert_eq!(rig.fail(sent[0].id), Applied::FetchFailed);
    assert!(
        !ReadModel::load_outstanding(&rig.session, 2, 120),
        "failed: never retried"
    );
    assert!(
        !ReadModel::load_outstanding(&rig.session, 2, 1),
        "a held bar"
    );
}
