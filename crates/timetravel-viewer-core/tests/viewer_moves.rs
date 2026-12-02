//! One Right press at the edge of the loaded data, through `ViewerState`, the
//! real session, the planner and the real engine, in the order the page runs
//! them (FD N2, N3; the owner's carry-forward: planner before retry, one press
//! survives each stage of the load). Bolt 6, Step 8: the integration of
//! `Navigation` with the session that the stub-model tests cannot show.

use timetravel_viewer_core::{
    BridgeAnswer, FocusMark, ReadModel, RetryOutcome, SettingsDraft, ViewerState,
};

fn answer(text: &str) -> BridgeAnswer {
    BridgeAnswer::Document(timetravel_bridge::handle_request(text))
}

fn frames(count: i128) -> timetravel_viewer_core::Ratio {
    timetravel_viewer_core::Ratio::from_int(count)
}

/// A 1,000-bar grid: the first window holds bars 1 to 119. The view shows bars
/// 119 and 120; bar 120 is not held and its window is running in the worker.
fn at_the_edge() -> (ViewerState, u64, String) {
    let mut viewer = ViewerState::new();
    let mut settings = SettingsDraft::default();
    settings.bars_to_show = "1000".to_owned();
    viewer.settings = settings;
    let update = viewer.update_grid().expect("the first window is sent");
    let reply = answer(&update.text);
    viewer.receive(update.id, reply);
    assert!(viewer.set_view(frames(118 * 96_000), frames(192_000)));
    viewer.view_changed();
    let window = viewer.next_outgoing().expect("the planner wants bar 120");
    (viewer, window.id, window.text)
}

fn focus_tick_frame(viewer: &ViewerState) -> Option<i128> {
    let focus = viewer.navigation().focus()?;
    let FocusMark::Tick(tick) = &focus.stop else {
        return None;
    };
    Some(viewer.session().tick(&tick.coordinate)?.time().floor())
}

#[test]
fn one_press_survives_the_load_and_completes_when_the_window_is_applied() {
    let (mut viewer, id, text) = at_the_edge();
    viewer.focus_gained();
    assert_eq!(focus_tick_frame(&viewer), Some(118 * 96_000));
    for _ in 0..7 {
        assert!(viewer.key(timetravel_viewer_core::Key::Right));
    }
    assert_eq!(focus_tick_frame(&viewer), Some(118 * 96_000 + 84_000));
    let landings = viewer.navigation().landings();
    // Right: the next 1/2 tick is the first of bar 120, which is not held.
    assert!(viewer.key(timetravel_viewer_core::Key::Right));
    let pending = viewer.navigation().pending().cloned().expect("a move");
    assert_eq!(pending.target_bar, 120);
    // Running in the worker: the planner has run, and the retry waits.
    assert_eq!(viewer.retry_pending(), Some(RetryOutcome::Waiting));
    // Received but not applied: still waiting.
    let received = viewer.answer_received(id, answer(&text));
    assert_eq!(
        received.disposition,
        timetravel_viewer_core::Disposition::Live
    );
    assert_eq!(viewer.retry_pending(), Some(RetryOutcome::Waiting));
    assert!(viewer.answer_parsed(id));
    assert_eq!(viewer.retry_pending(), Some(RetryOutcome::Waiting));
    // Applied: the one press completes, the focus line is announced once.
    viewer.answer_applied(id);
    assert_eq!(viewer.retry_pending(), Some(RetryOutcome::Completed));
    assert_eq!(focus_tick_frame(&viewer), Some(119 * 96_000));
    assert_eq!(viewer.navigation().landings(), landings + 1);
    assert_eq!(viewer.retry_pending(), None);
}

#[test]
fn a_late_window_after_a_newer_key_changes_nothing() {
    let (mut viewer, id, text) = at_the_edge();
    viewer.focus_gained();
    for _ in 0..7 {
        assert!(viewer.key(timetravel_viewer_core::Key::Right));
    }
    assert!(viewer.key(timetravel_viewer_core::Key::Right));
    assert!(viewer.navigation().pending().is_some());
    // A newer action: Left. The move is gone; the window arrives late.
    assert!(viewer.key(timetravel_viewer_core::Key::Left));
    let (focus, view) = (viewer.navigation().focus().cloned(), viewer.view_snapshot());
    viewer.receive(id, answer(&text));
    assert_eq!(viewer.retry_pending(), None);
    assert_eq!(viewer.navigation().focus().cloned(), focus);
    assert_eq!(viewer.view_snapshot(), view);
}

#[test]
fn a_failed_window_drops_the_move_and_the_alert_is_the_only_announcement() {
    let (mut viewer, id, _) = at_the_edge();
    viewer.focus_gained();
    for _ in 0..8 {
        assert!(viewer.key(timetravel_viewer_core::Key::Right));
    }
    assert!(viewer.navigation().pending().is_some());
    let failed = answer("not a request");
    viewer.receive(id, failed);
    assert_eq!(viewer.retry_pending(), Some(RetryOutcome::Dropped));
    assert!(viewer.navigation().pending().is_none());
    // U5's alert was raised for this very failure (a window failure newer than
    // the move): no polite line is queued after it.
    assert!(!viewer.navigation().has_queued_blocked());
    assert!(
        viewer
            .board()
            .alerts()
            .iter()
            .any(|alert| alert.line().contains("Ticks could not be loaded"))
    );
}
