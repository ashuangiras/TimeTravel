//! The bridge gate: one request in the worker, one waiting, by priority (FD W5,
//! W5c; PD2, PD3; SC9; NFR10.7). The gate reports outcomes and owns no latch.
//! Written before the behaviour: against the stub these fail.

use RequestKind::{Member, Row, Update, Window};
use timetravel_viewer_core::{BridgeGate, Completion, InWorker, Offer, RequestKind, Sent};

fn sent(id: u64, kind: RequestKind, payload: &'static str) -> Option<Sent<&'static str>> {
    Some(Sent { id, kind, payload })
}

#[test]
fn an_idle_gate_sends_the_request_it_is_offered_and_numbers_requests_from_one() {
    let mut gate = BridgeGate::new();
    assert!(gate.is_idle());
    assert_eq!(gate.offer(Window, "a"), Offer::Waiting);
    assert_eq!(gate.waiting_kind(), Some(Window));
    assert_eq!(gate.take_next(), sent(1, Window, "a"));
    assert_eq!(
        gate.in_worker(),
        Some(InWorker {
            id: 1,
            kind: Window,
            superseded: false
        })
    );
    assert!(!gate.is_idle());
    assert_eq!(gate.waiting(), None);
}

#[test]
fn at_most_one_request_is_in_the_worker_and_one_waits_and_the_waiting_one_goes_next() {
    let mut gate = BridgeGate::new();
    gate.offer(Window, "a");
    assert_eq!(gate.take_next(), sent(1, Window, "a"));
    assert_eq!(gate.offer(Window, "b"), Offer::Waiting);
    assert_eq!(
        gate.take_next(),
        None,
        "the worker is busy: nothing more goes"
    );
    assert_eq!(gate.in_worker().map(|worker| worker.id), Some(1));
    assert_eq!(
        gate.complete(1),
        Some(Completion {
            id: 1,
            kind: Window,
            superseded: false
        })
    );
    assert_eq!(gate.in_worker(), None, "the worker is free");
    assert_eq!(
        gate.take_next(),
        sent(2, Window, "b"),
        "the next available slot"
    );
    assert_eq!(gate.waiting(), None);
}

#[test]
fn a_third_request_replaces_the_waiting_one_and_never_queues_behind_it() {
    let mut gate = BridgeGate::new();
    gate.offer(Window, "a");
    gate.take_next();
    gate.offer(Window, "b");
    assert_eq!(gate.offer(Window, "c"), Offer::Replaced);
    assert_eq!(gate.waiting(), Some(&"c"));
    gate.complete(1);
    assert_eq!(
        gate.take_next(),
        sent(2, Window, "c"),
        "b was dropped silently"
    );
    assert_eq!(gate.take_next(), None);
}

#[test]
fn priorities_run_update_then_row_then_window_then_member() {
    assert!(Update > Row && Row > Window && Window > Member);
    let mut gate = BridgeGate::new();
    assert_eq!(gate.offer(Window, "w1"), Offer::Waiting);
    assert_eq!(
        gate.offer(Member, "m"),
        Offer::Refused,
        "a lower priority is not accepted"
    );
    assert_eq!(gate.waiting(), Some(&"w1"));
    assert_eq!(
        gate.offer(Window, "w2"),
        Offer::Replaced,
        "an equal one replaces"
    );
    assert_eq!(gate.waiting(), Some(&"w2"));
    assert_eq!(
        gate.offer(Row, "r"),
        Offer::Replaced,
        "a higher one replaces"
    );
    assert_eq!(gate.waiting_kind(), Some(Row));
    assert_eq!(
        gate.offer(Window, "w3"),
        Offer::Refused,
        "a window never replaces a row fetch"
    );
    assert_eq!(gate.offer(Update, "u1"), Offer::Replaced);
    assert_eq!(gate.offer(Row, "r2"), Offer::Refused, "nor an update");
    assert_eq!(
        gate.offer(Update, "u2"),
        Offer::Replaced,
        "only a newer update replaces an update"
    );
    assert_eq!(gate.waiting(), Some(&"u2"));
}

#[test]
fn a_waiting_membership_query_is_displaced_by_a_window_fetch() {
    let mut gate = BridgeGate::new();
    assert_eq!(gate.offer(Member, "m"), Offer::Waiting);
    assert_eq!(gate.offer(Window, "w"), Offer::Replaced);
    assert_eq!(gate.waiting_kind(), Some(Window));
}

#[test]
fn the_planner_sets_replaces_and_withdraws_its_own_window_or_row_fetch() {
    let mut gate = BridgeGate::new();
    assert_eq!(gate.plan_slot(Some((Window, "w1"))), Offer::Waiting);
    assert_eq!(gate.plan_slot(Some((Window, "w2"))), Offer::Replaced);
    assert_eq!(gate.waiting(), Some(&"w2"));
    assert_eq!(
        gate.plan_slot(Some((Row, "r"))),
        Offer::Replaced,
        "a row fetch is the planner's too"
    );
    // The wanted request changed to a window (the tentative row is gone).
    assert_eq!(gate.plan_slot(Some((Window, "w3"))), Offer::Replaced);
    assert_eq!(gate.waiting_kind(), Some(Window));
    // Nothing is wanted: its own request is withdrawn.
    gate.plan_slot(None);
    assert_eq!(gate.waiting(), None);
    assert!(gate.is_idle());
}

#[test]
fn the_planner_never_withdraws_or_replaces_a_pending_update() {
    let mut gate = BridgeGate::new();
    gate.offer(Update, "u");
    gate.plan_slot(None);
    assert_eq!(
        gate.waiting(),
        Some(&"u"),
        "a pending Update is not the planner's"
    );
    assert_eq!(gate.plan_slot(Some((Window, "w"))), Offer::Refused);
    assert_eq!(gate.waiting_kind(), Some(Update));
}

#[test]
fn the_planner_never_withdraws_a_membership_query_but_a_window_fetch_displaces_it() {
    let mut gate = BridgeGate::new();
    gate.offer(Member, "m");
    gate.plan_slot(None);
    assert_eq!(
        gate.waiting(),
        Some(&"m"),
        "a membership query is not withdrawn by a planner run"
    );
    assert_eq!(gate.plan_slot(Some((Window, "w"))), Offer::Replaced);
    assert_eq!(gate.waiting(), Some(&"w"));
}

#[test]
fn a_superseded_call_still_occupies_the_worker_and_is_reported_superseded() {
    let mut gate = BridgeGate::new();
    gate.offer(Window, "a");
    gate.take_next();
    assert!(gate.supersede_in_worker(&[Window, Member]));
    assert_eq!(
        gate.in_worker(),
        Some(InWorker {
            id: 1,
            kind: Window,
            superseded: true
        })
    );
    gate.offer(Row, "r");
    assert_eq!(
        gate.take_next(),
        None,
        "the call is never interrupted (W5c)"
    );
    assert_eq!(
        gate.complete(1),
        Some(Completion {
            id: 1,
            kind: Window,
            superseded: true
        })
    );
    assert_eq!(
        gate.take_next(),
        sent(2, Row, "r"),
        "the next available slot"
    );
}

#[test]
fn only_the_kinds_asked_for_are_superseded() {
    let mut gate = BridgeGate::new();
    gate.offer(Update, "u");
    gate.take_next();
    assert!(
        !gate.supersede_in_worker(&[Window, Member, Row]),
        "an Update is not superseded by a row change"
    );
    assert_eq!(
        gate.in_worker().map(|worker| worker.superseded),
        Some(false)
    );
    assert!(gate.supersede_in_worker(&[Update]));
    // Nothing in the worker: nothing to supersede.
    gate.complete(1);
    assert!(!gate.supersede_in_worker(&[Update, Window]));
}

#[test]
fn completing_an_unknown_or_repeated_id_reports_nothing_and_changes_nothing() {
    let mut gate = BridgeGate::new();
    gate.offer(Window, "a");
    gate.take_next();
    assert_eq!(gate.complete(99), None);
    assert!(gate.in_worker().is_some(), "still running");
    assert!(gate.complete(1).is_some());
    assert_eq!(gate.complete(1), None, "answered twice");
}

#[test]
fn clearing_the_waiting_request_leaves_the_one_in_the_worker_alone() {
    // What a latch does (the session owns it): the waiting slot is cleared.
    let mut gate = BridgeGate::new();
    gate.offer(Window, "a");
    gate.take_next();
    gate.offer(Row, "r");
    gate.clear_waiting();
    assert_eq!(gate.waiting(), None);
    assert_eq!(gate.in_worker().map(|worker| worker.id), Some(1));
}

#[test]
fn the_gate_owns_no_latch_it_keeps_working_after_any_outcome() {
    let mut gate = BridgeGate::new();
    for round in 1..=3_u64 {
        assert_eq!(gate.offer(Window, "x"), Offer::Waiting, "round {round}");
        assert_eq!(gate.take_next().map(|request| request.id), Some(round));
        assert!(gate.supersede_in_worker(&[Window]));
        assert_eq!(gate.complete(round).map(|done| done.superseded), Some(true));
    }
    assert!(gate.is_idle());
}

#[test]
fn the_same_offers_give_the_same_ids_in_the_same_order() {
    let run = || {
        let mut gate = BridgeGate::new();
        let mut seen = Vec::new();
        for payload in ["a", "b", "c", "d"] {
            gate.offer(Window, payload);
            if let Some(request) = gate.take_next() {
                seen.push((request.id, request.payload));
            }
            if let Some(worker) = gate.in_worker() {
                gate.complete(worker.id);
            }
        }
        seen
    };
    assert_eq!(run(), [(1, "a"), (2, "b"), (3, "c"), (4, "d")]);
    assert_eq!(run(), run());
}
