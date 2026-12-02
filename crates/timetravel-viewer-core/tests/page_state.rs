//! The viewer's page-facing state (Bolt 5 checkpoint 4): the message board, the
//! first invalid field, the Update grid text, the row list with Add and Remove,
//! the interim selection rule on a removal, and an answer taken in as separate
//! tasks (FD S1, S4, U1, M1, R1 to R6, scenarios 6, 7, 8, 14, 15, 26b, 27; PD4).

use timetravel_viewer_core::{
    AddOutcome, Bridge, BridgeAnswer, Disposition, Layout, MessageBoard, PositionKey, Ratio,
    RemoveFocus, RemoveOutcome, SettingsField, ViewerState,
};

struct RealBridge;

impl Bridge for RealBridge {
    fn call(&mut self, request_text: &str) -> BridgeAnswer {
        BridgeAnswer::Document(timetravel_bridge::handle_request(request_text))
    }
}

/// Answers every request that is waiting, one at a time, with the real engine.
fn settle(viewer: &mut ViewerState) {
    while let Some(outgoing) = viewer.next_outgoing() {
        let answer = RealBridge.call(&outgoing.text);
        viewer.receive(outgoing.id, answer);
    }
}

fn opened_with_grid() -> ViewerState {
    let mut viewer = ViewerState::new();
    viewer.submit(&mut RealBridge).expect("sent");
    settle(&mut viewer);
    viewer
}

fn click(viewer: &mut ViewerState, row: usize, frame: i128) -> Option<PositionKey> {
    let layout = Layout::STANDARD;
    let viewport = viewer.viewport().expect("a viewport");
    let x = layout.label_width + viewport.x(&Ratio::from_int(frame), layout.track_width);
    let y = layout.row_top(row) + layout.row_height / 2.0;
    viewer.click_at(x, y, &layout)
}

fn alert_texts(viewer: &ViewerState) -> Vec<String> {
    viewer.board().alerts().iter().map(|m| m.line()).collect()
}

fn status_text(viewer: &ViewerState) -> Option<String> {
    viewer.board().status().map(|m| m.line())
}

#[test]
fn board_takes_in_only_what_is_new_and_shows_each_batch_once() {
    let mut board = MessageBoard::default();
    assert!(board.status().is_none() && board.alerts().is_empty());
    let mut viewer = ViewerState::new();
    viewer.settings.bars_to_show = "0".to_owned();
    viewer.update_grid();
    assert_eq!(
        alert_texts(&viewer),
        vec!["Bars to show needs a whole number of 1 or more."]
    );
    assert!(viewer.board().status().is_none());
    let first = viewer.board().generation();
    // A call that adds nothing changes nothing: the line is not shown again.
    viewer.view_changed();
    assert_eq!(viewer.board().generation(), first);
    // The same refusal again is a new batch: a new element, announced again.
    viewer.update_grid();
    assert_eq!(viewer.board().generation(), first + 1);
    assert!(!board.refresh(&[]));
}

#[test]
fn board_shows_the_last_status_and_every_alert_of_a_batch() {
    let mut viewer = opened_with_grid();
    // A failed first update shows the engine's alert, then "Grid not computed".
    let mut fresh = ViewerState::new();
    fresh.settings.tempo = "abc".to_owned();
    fresh.submit(&mut RealBridge).expect("sent");
    settle(&mut fresh);
    assert_eq!(fresh.board().alerts().len(), 1);
    assert!(alert_texts(&fresh)[0].ends_with("(invalid-field)"));
    assert_eq!(status_text(&fresh).as_deref(), Some("Grid not computed"));
    // A later success replaces both: no alert is left on screen.
    viewer.settings.tempo = "120.0".to_owned();
    viewer.submit(&mut RealBridge).expect("sent");
    settle(&mut viewer);
    assert!(viewer.board().alerts().is_empty());
    assert_eq!(status_text(&viewer).as_deref(), Some("Grid updated."));
}

#[test]
fn invalid_field_is_the_first_field_in_the_order_of_the_settings_bar_and_clears_on_a_good_update() {
    let mut viewer = ViewerState::new();
    assert_eq!(viewer.invalid_field(), None);
    viewer.settings.start_bar = "0".to_owned();
    viewer.settings.bars_to_show = "1001".to_owned();
    assert!(viewer.update_grid().is_none());
    assert_eq!(viewer.invalid_field(), Some(SettingsField::StartBar));
    viewer.settings.start_bar = "2".to_owned();
    assert!(viewer.update_grid().is_none());
    assert_eq!(viewer.invalid_field(), Some(SettingsField::BarsToShow));
    assert_eq!(
        alert_texts(&viewer),
        vec!["Bars to show can be at most 1,000."]
    );
    viewer.settings.bars_to_show = "1".to_owned();
    assert!(
        viewer.update_grid().is_some(),
        "scenario 14: bar 2, one bar"
    );
    assert_eq!(viewer.invalid_field(), None);
}

#[test]
fn update_button_says_updating_while_an_update_is_pending() {
    let mut viewer = ViewerState::new();
    assert_eq!(viewer.update_button_text(), "Update grid");
    let outgoing = viewer.update_grid().expect("sent");
    assert!(viewer.update_pending());
    assert_eq!(viewer.update_button_text(), "Updating ...");
    assert_eq!(status_text(&viewer).as_deref(), Some("Updating grid."));
    let answer = RealBridge.call(&outgoing.text);
    viewer.receive(outgoing.id, answer);
    assert!(!viewer.update_pending());
    assert_eq!(viewer.update_button_text(), "Update grid");
}

#[test]
fn an_answer_is_taken_in_as_three_tasks_and_changes_nothing_until_it_is_applied() {
    let mut viewer = ViewerState::new();
    let outgoing = viewer.update_grid().expect("sent");
    let answer = RealBridge.call(&outgoing.text);
    let received = viewer.answer_received(outgoing.id, answer);
    assert_eq!(received.disposition, Disposition::Live);
    assert!(viewer.viewport().is_none(), "received, not applied");
    assert!(viewer.update_pending());
    assert!(viewer.answer_parsed(outgoing.id));
    assert!(viewer.viewport().is_none(), "parsed, not applied");
    viewer.answer_applied(outgoing.id);
    assert!(viewer.viewport().is_some());
    assert!(!viewer.update_pending());
    // An answer that is not held is parsed by nobody.
    assert!(!viewer.answer_parsed(outgoing.id));
}

#[test]
fn a_superseded_answer_is_discarded_at_receipt_without_a_parse() {
    let mut viewer = ViewerState::new();
    let first = viewer.update_grid().expect("sent");
    let second_text = {
        viewer.settings.bars_to_show = "1".to_owned();
        assert!(viewer.update_grid().is_none(), "the worker is busy");
        // The first call finishes; its answer is stale (a newer update exists).
        let answer = RealBridge.call(&first.text);
        let received = viewer.answer_received(first.id, answer);
        assert_eq!(received.disposition, Disposition::Discarded);
        assert!(!viewer.answer_parsed(first.id));
        viewer.next_outgoing().expect("the newer update goes next")
    };
    let answer = RealBridge.call(&second_text.text);
    viewer.receive(second_text.id, answer);
    assert_eq!(status_text(&viewer).as_deref(), Some("Grid updated."));
    assert_eq!(
        viewer
            .viewport()
            .expect("a view")
            .range_length()
            .to_string(),
        "96000"
    );
}

#[test]
fn rows_start_as_the_five_defaults_with_labels_and_remove_names() {
    let viewer = ViewerState::new();
    let labels = viewer.row_labels();
    let texts: Vec<_> = labels.iter().map(|label| label.text.as_str()).collect();
    assert_eq!(
        texts,
        ["1/2 beat", "1/3 beat", "1/4 beat", "1/5 beat", "1/6 beat"]
    );
    assert_eq!(labels[3].remove_name, "Remove 1/5 beat row");
    assert!(labels.iter().all(|label| label.description.is_empty()));
}

#[test]
fn scenario_6_add_refusals_keep_the_rows_and_the_one_wait_text_shows_while_updating() {
    let mut viewer = ViewerState::new();
    for (typed, wanted) in [
        (
            "0",
            "That row was not added. Enter a whole number of 1 or more.",
        ),
        (
            "-1",
            "That row was not added. Enter a whole number of 1 or more.",
        ),
        (
            "1.5",
            "That row was not added. Enter a whole number of 1 or more.",
        ),
        (
            "x",
            "That row was not added. Enter a whole number of 1 or more.",
        ),
        (
            "1000001",
            "That row was not added. The largest division is 1,000,000.",
        ),
        ("5", "Row 1/5 beat is already shown."),
    ] {
        assert!(
            matches!(viewer.add_row(typed), AddOutcome::Refused(_)),
            "{typed}"
        );
        assert_eq!(alert_texts(&viewer), vec![wanted.to_owned()], "{typed}");
        assert_eq!(viewer.row_labels().len(), 5, "{typed}: rows unchanged");
    }
    assert!(matches!(
        viewer.add_row("7"),
        AddOutcome::Added { fetch: false }
    ));
    assert!(
        viewer.board().alerts().is_empty(),
        "an accepted Add takes the earlier refusal off the screen"
    );
    assert_eq!(
        viewer.row_labels().len(),
        6,
        "before a grid, Add only lists it"
    );
    assert!(viewer.add_row("7").eq(&AddOutcome::Refused(
        timetravel_viewer_core::AddRefusal::Duplicate(7)
    )));
    // Twelve rows is the most: five defaults, 7 and six more.
    for division in 8..=13 {
        assert!(matches!(
            viewer.add_row(&division.to_string()),
            AddOutcome::Added { .. }
        ));
    }
    assert!(matches!(viewer.add_row("14"), AddOutcome::Refused(_)));
    assert_eq!(
        alert_texts(&viewer),
        vec!["That row was not added. At most 12 rows can be shown. Remove one first."]
    );
}

#[test]
fn scenario_7_add_7_then_remove_3_leaves_2_4_5_6_7_and_focus_goes_to_the_next_remove_button() {
    let mut viewer = opened_with_grid();
    assert!(matches!(
        viewer.add_row("7"),
        AddOutcome::Added { fetch: true }
    ));
    assert_eq!(
        viewer.row_labels().len(),
        5,
        "the tentative row is not shown until its fetch succeeds"
    );
    settle(&mut viewer);
    let rows: Vec<_> = viewer
        .row_labels()
        .iter()
        .map(|label| label.division)
        .collect();
    assert_eq!(rows, [2, 3, 4, 5, 6, 7]);
    assert!(matches!(
        viewer.remove_row(3),
        RemoveOutcome::Removed { .. }
    ));
    let rows: Vec<_> = viewer
        .row_labels()
        .iter()
        .map(|label| label.division)
        .collect();
    assert_eq!(rows, [2, 4, 5, 6, 7]);
    assert_eq!(
        viewer.take_focus_after_remove(),
        Some(RemoveFocus::RemoveButton(4)),
        "R5: the row that took its place"
    );
    assert_eq!(viewer.take_focus_after_remove(), None, "said once");
    assert_eq!(
        status_text(&viewer).as_deref(),
        Some("Row 1/3 beat removed.")
    );
}

#[test]
fn scenario_27_add_and_remove_wait_while_an_update_or_a_row_fetch_is_pending() {
    let mut viewer = opened_with_grid();
    let update = viewer.update_grid().expect("sent");
    assert_eq!(viewer.add_row("7"), AddOutcome::Wait);
    assert_eq!(
        status_text(&viewer).as_deref(),
        Some("Please wait. The grid is still updating.")
    );
    assert_eq!(viewer.remove_row(3), RemoveOutcome::Wait);
    assert_eq!(viewer.row_labels().len(), 5);
    let answer = RealBridge.call(&update.text);
    viewer.receive(update.id, answer);
    // A tentative row waits for its fetch: Add and Remove wait again.
    assert!(matches!(
        viewer.add_row("7"),
        AddOutcome::Added { fetch: true }
    ));
    assert_eq!(viewer.remove_row(3), RemoveOutcome::Wait);
    assert_eq!(viewer.add_row("8"), AddOutcome::Wait);
    settle(&mut viewer);
    assert_eq!(viewer.row_labels().len(), 6);
}

#[test]
fn scenario_8_a_removal_keeps_the_selection_while_a_remaining_row_reaches_it_and_clears_it_when_none_does()
 {
    let mut viewer = opened_with_grid();
    for _ in 0..3 {
        viewer.zoom_in();
    }
    // The tick at frame 12,000 is reached by divisions 2, 4 and 6 (rows 0, 2, 4).
    assert!(click(&mut viewer, 0, 12_000).is_some());
    let shared = viewer.readout().selected.expect("selected").shared_by;
    assert_eq!(shared, "1/2 beat, 1/4 beat, 1/6 beat");
    assert!(matches!(
        viewer.remove_row(4),
        RemoveOutcome::Removed { .. }
    ));
    assert_eq!(
        viewer.readout().selected.expect("kept").shared_by,
        "1/2 beat, 1/6 beat",
        "the Shared by list follows the rows"
    );
    assert_eq!(
        status_text(&viewer).as_deref(),
        Some("Row 1/4 beat removed.")
    );
    assert!(matches!(
        viewer.remove_row(2),
        RemoveOutcome::Removed { .. }
    ));
    assert!(viewer.readout().selected.is_some());
    assert!(matches!(
        viewer.remove_row(6),
        RemoveOutcome::Removed { .. }
    ));
    assert!(
        viewer.readout().selected.is_none(),
        "no remaining row (3 and 5) reaches frame 12,000"
    );
    assert_eq!(
        status_text(&viewer).as_deref(),
        Some("Row 1/6 beat removed. Selection cleared.")
    );
    // Selection removed with rows left: the focus followed the rows.
    assert!(viewer.navigation().selection().is_none());
}

#[test]
fn removing_a_row_above_the_focus_moves_the_focus_row_index_with_the_rows() {
    let mut viewer = opened_with_grid();
    for _ in 0..3 {
        viewer.zoom_in();
    }
    assert!(click(&mut viewer, 4, 4_000).is_some());
    // A stop is identified by its row's division, not by its index in the list
    // (FD F1): 1/6 is the focused row before and after the removal.
    assert_eq!(
        viewer
            .navigation()
            .focus()
            .expect("focus")
            .snapshot
            .division,
        6
    );
    assert!(matches!(
        viewer.remove_row(2),
        RemoveOutcome::Removed { .. }
    ));
    let focus = viewer.navigation().focus().expect("focus kept");
    assert_eq!(
        focus.snapshot.division, 6,
        "1/6 is now the fourth row, and still the focused one"
    );
    assert_eq!(viewer.readout().selected.expect("kept").frame, "4,000");
}

#[test]
fn a_removal_is_local_and_a_row_a_loaded_tile_holds_commits_at_once_when_added_back() {
    let mut viewer = opened_with_grid();
    assert!(matches!(
        viewer.remove_row(2),
        RemoveOutcome::Removed { .. }
    ));
    assert!(viewer.next_outgoing().is_none(), "no engine request (R3)");
    // The first tile still holds 1/2, so adding it back needs no fetch (R2).
    assert_eq!(viewer.add_row("2"), AddOutcome::Added { fetch: false });
    assert!(viewer.next_outgoing().is_none());
    let rows: Vec<_> = viewer
        .row_labels()
        .iter()
        .map(|label| label.division)
        .collect();
    assert_eq!(rows, [3, 4, 5, 6, 2]);
}
