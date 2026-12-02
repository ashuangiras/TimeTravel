//! The selection: Enter and click, what each U5 event does, the three outcomes
//! after a row is removed, the unverified state and its one announcement, and the
//! view keys that anchor on the focus (FD S1 to S4, Z1 to Z4, P3; U5 scenarios 8
//! to 8e; U6 scenarios 7 to 12, 22 to 33c, 37; AC7.2.2 as amended, AC7.3.3 to
//! AC7.3.5, AC7.3.7, AC7.5.1 to AC7.5.3, AC7.5.7; NFR10.3, NFR10.5, NFR10.6).
//!
//! Against the stub read model (`common::stub_model`). Bolt 6, Step 4: written
//! before the behaviour; against the stub these fail.

mod common;

use common::stub_model::{
    StubModel, focus_line, focus_stop, focus_tick, press, press_times, unverified_world,
    unverified_world_with,
};
use common::{frac, frames};
use timetravel_viewer_core::{
    Event, FocusMark, FocusSource, Key, KeyPress, MembershipState, Navigation, ReadModel,
    SelectionNotice, TickRef, TileStore, UncheckedReason, UncheckedRow, readout,
};

fn unchecked(division: u64, reason: UncheckedReason) -> UncheckedRow {
    UncheckedRow { division, reason }
}

/// The default grid at Fit, the focus on the 1/2 tick at 12,000 (shared by 2, 4
/// and 6) and that tick selected.
fn selected_at_12000() -> (StubModel, Navigation, timetravel_viewer_core::Viewport) {
    let model = StubModel::two_bars();
    let mut view = model.fit_view();
    let mut navigation = Navigation::default();
    navigation.focus_gained(FocusSource::Keyboard, &model, &mut view);
    press_times(&mut navigation, Key::Right, 1, &model, &mut view);
    assert!(press(&mut navigation, Key::Enter, &model, &mut view));
    (model, navigation, view)
}

fn removed(model: &mut StubModel, division: u64) -> Event {
    model.rows.retain(|&row| row != division);
    Event::RowsRemoved {
        division,
        remaining: model.rows.clone(),
    }
}

// ======================================================================================
// S1: selecting
// ======================================================================================

#[test]
fn selection_s1_enter_selects_the_focused_tick_with_its_position_its_pin_and_its_rows() {
    let (model, navigation, _view) = selected_at_12000();
    let selection = navigation.selection().expect("selected");
    assert_eq!(
        model
            .tick(&selection.position)
            .map(|tick| tick.time().floor()),
        Some(12_000)
    );
    assert_eq!(
        selection.shared_by,
        [2, 4, 6],
        "the engine's divisions for the position"
    );
    assert!(!selection.unverified);
    // The tick as the session pins it (W4): the engine's coordinate and the row.
    let tick: &TickRef = &selection.pin;
    assert_eq!(tick.coordinate, selection.position);
    assert_eq!(tick.division, 2, "the focused row");
}

#[test]
fn selection_s1_selecting_a_different_tick_replaces_it_and_enter_on_the_selected_one_changes_nothing()
 {
    let (model, mut navigation, mut view) = selected_at_12000();
    let landings = navigation.landings();
    let first = navigation.selection().cloned();
    assert!(press(&mut navigation, Key::Enter, &model, &mut view));
    assert_eq!(navigation.selection().cloned(), first, "no change");
    assert_eq!(navigation.landings(), landings, "and no announcement");
    press_times(&mut navigation, Key::Right, 1, &model, &mut view);
    assert!(press(&mut navigation, Key::Enter, &model, &mut view));
    let second = navigation.selection().expect("selected");
    assert_eq!(
        model.tick(&second.position).map(|tick| tick.time().floor()),
        Some(24_000)
    );
    assert_eq!(second.shared_by, [2, 3, 4, 5, 6]);
    assert_eq!(
        navigation.landings(),
        landings + 2,
        "the move and the selected state"
    );
}

// ======================================================================================
// S2 and S3: what each event does, and the three outcomes after a removal
// ======================================================================================

#[test]
fn selection_s2_a_row_added_keeps_the_selection_and_a_changed_update_clears_it() {
    let (mut model, mut navigation, view) = selected_at_12000();
    model.rows.push(7);
    let change = navigation.on_event(&Event::RowsAdded { division: 7 }, &model, &view);
    assert!(navigation.selection().is_some());
    assert!(!change.cleared);
    assert!(change.announcement.is_none());
    let change = navigation.on_event(&Event::SettingsApplied { changed: true }, &model, &view);
    assert!(change.cleared);
    assert_eq!(change.notice, SelectionNotice::SettingsChanged);
    assert!(navigation.selection().is_none());
    assert_eq!(navigation.notice(), &SelectionNotice::SettingsChanged);
}

#[test]
fn selection_s3_scenario_23_a_removal_that_leaves_a_reaching_row_keeps_it_and_refreshes_the_rows() {
    let (mut model, mut navigation, view) = selected_at_12000();
    let event = removed(&mut model, 4);
    let change = navigation.on_event(&event, &model, &view);
    assert!(!change.cleared);
    assert!(change.announcement.is_none(), "kept: nothing to say");
    let selection = navigation.selection().expect("kept");
    assert_eq!(
        selection.shared_by,
        [2, 6],
        "the inspector's shared-by list becomes 1/2, 1/6 beat"
    );
    assert!(!selection.unverified);
    assert_eq!(
        readout(Some(&model), &navigation)
            .selected
            .map(|tick| tick.shared_by),
        Some("1/2 beat, 1/6 beat".to_owned())
    );
}

#[test]
fn selection_s3_scenario_24_removing_every_reaching_row_clears_it_and_announces_the_removed_row() {
    let (mut model, mut navigation, view) = selected_at_12000();
    for division in [4, 2] {
        let event = removed(&mut model, division);
        let change = navigation.on_event(&event, &model, &view);
        assert!(
            !change.cleared,
            "1/6 still reaches it after removing 1/{division}"
        );
    }
    let event = removed(&mut model, 6);
    let change = navigation.on_event(&event, &model, &view);
    assert!(change.cleared);
    assert_eq!(change.notice, SelectionNotice::RowRemoved);
    assert_eq!(
        change.announcement.map(|message| message.line()).as_deref(),
        Some("Row 1/6 beat removed. Selection cleared.")
    );
    assert!(navigation.selection().is_none());
    assert_eq!(
        navigation.notice().inspector_empty_text(),
        "Nothing selected yet. The row for the selected tick was removed."
    );
}

#[test]
fn selection_s3_a_decision_made_later_by_a_membership_answer_uses_the_membership_wording() {
    // 2,496 was the one row left to decide; its query answers: it does not reach.
    let (mut model, mut navigation, view) = unverified_world(&[2_496]);
    assert!(navigation.selection().expect("kept").unverified);
    model.members.insert(2_496, MembershipState::DoesNotReach);
    let change = navigation.on_event(
        &Event::MembershipChanged {
            rowset: model.rowset_number,
        },
        &model,
        &view,
    );
    assert!(change.cleared);
    assert_eq!(change.notice, SelectionNotice::RowRemoved);
    assert_eq!(
        change.announcement.map(|message| message.line()).as_deref(),
        Some("Selection cleared. No row shown reaches the selected tick.")
    );
    assert!(navigation.selection().is_none());
}

#[test]
fn selection_s3_no_evidence_no_decision_a_fetch_or_an_eviction_alone_never_clears_it() {
    // Scenarios 22 and 33c: no loaded tile holds the position (the tiles were
    // replaced; the pinned tile is not fetched again yet).
    let (mut model, mut navigation, view) = unverified_world(&[2_496]);
    let before = navigation.selection().cloned();
    model.tiles = TileStore::new();
    model.load(common::window(2, 1, &[3, 5]));
    assert_eq!(navigation.evidence(&model), None, "no evidence either way");
    let change = navigation.refresh_selection(&model);
    assert!(!change.cleared && change.announcement.is_none());
    assert_eq!(navigation.selection().cloned(), before);
    let event = Event::MembershipChanged {
        rowset: model.rowset_number,
    };
    let change = navigation.on_event(&event, &model, &view);
    assert!(!change.cleared && change.announcement.is_none());
    assert_eq!(navigation.selection().cloned(), before);
}

// ======================================================================================
// S4: the unverified state
// ======================================================================================

#[test]
fn selection_s4_scenario_25_a_row_not_yet_checked_retains_the_selection_with_one_announcement() {
    let (mut model, mut navigation, view, change) = unverified_world_with(&[2_496], |_| {});
    let selection = navigation.selection().expect("retained");
    assert!(selection.unverified);
    assert!(!change.cleared);
    assert_eq!(
        change.announcement.map(|message| message.line()).as_deref(),
        Some("Selection kept. Not yet checked whether 1/2496 beat reaches the selected tick.")
    );
    assert_eq!(
        change.notice,
        SelectionNotice::Unverified {
            rows: vec![unchecked(2_496, UncheckedReason::NotYetChecked)]
        }
    );
    // Nothing is drawn for it on the timeline and it is still pinned.
    assert_eq!(selection.pin.coordinate, selection.position);
    // The query answers `Reaches`: the unverified lines disappear silently.
    model.members.insert(2_496, MembershipState::Reaches);
    let change = {
        let event = Event::MembershipChanged {
            rowset: model.rowset_number,
        };
        navigation.on_event(&event, &model, &view)
    };
    assert!(
        change.announcement.is_none(),
        "silent when it ends because a row reaches"
    );
    let selection = navigation.selection().expect("kept");
    assert!(!selection.unverified);
    assert!(selection.shared_by.contains(&2_496));
    assert!(readout(Some(&model), &navigation).unverified.is_empty());
}

#[test]
fn selection_s4_scenario_26_a_row_too_big_to_ask_stays_unverified_for_good() {
    let (mut model, mut navigation, view, change) = unverified_world_with(&[24_000], |model| {
        model.too_big.insert(24_000);
    });
    assert_eq!(
        change.announcement.map(|message| message.line()).as_deref(),
        Some("Selection kept as unverified. Cannot be checked here: 1/24000 beat.")
    );
    assert_eq!(
        change.notice,
        SelectionNotice::Unverified {
            rows: vec![unchecked(24_000, UncheckedReason::TooBigToAsk)]
        }
    );
    // Fetches, evictions and failures that follow do not clear it, and say nothing.
    let before = navigation.selection().cloned();
    model.tiles = TileStore::new();
    model.load(common::window(2, 1, &[3, 5]));
    for _ in 0..3 {
        let change = navigation.refresh_selection(&model);
        assert!(change.announcement.is_none() && !change.cleared);
    }
    let event = Event::MembershipChanged {
        rowset: model.rowset_number,
    };
    assert!(
        navigation
            .on_event(&event, &model, &view)
            .announcement
            .is_none()
    );
    assert_eq!(navigation.selection().cloned(), before);
}

#[test]
fn selection_s4_scenario_27_a_failed_check_changes_the_text_in_place_with_no_second_announcement() {
    let (mut model, mut navigation, _view, first) = unverified_world_with(&[2_496], |_| {});
    assert!(first.announcement.is_some());
    // U5's `MemberFailed` pushes no event: the page calls `refresh_selection`.
    model.failed_checks.insert(2_496);
    let change = navigation.refresh_selection(&model);
    assert!(
        change.announcement.is_none(),
        "no second announcement for the same state"
    );
    assert!(!change.cleared);
    assert!(navigation.selection().expect("kept").unverified);
    assert_eq!(
        readout(Some(&model), &navigation)
            .unverified
            .last()
            .map(String::as_str),
        Some("The check failed for: 1/2496 beat.")
    );
    // Still no announcement when it is asked again.
    assert!(navigation.refresh_selection(&model).announcement.is_none());
}

#[test]
fn selection_s4_scenario_28_an_answer_for_an_older_row_set_is_ignored() {
    let (mut model, mut navigation, view, _) = unverified_world_with(&[2_496], |_| {});
    model.rowset_number = 5;
    // An answer of rowset 4 says the row does not reach it: ignored.
    model.members.insert(2_496, MembershipState::DoesNotReach);
    let before = navigation.selection().cloned();
    let change = navigation.on_event(&Event::MembershipChanged { rowset: 4 }, &model, &view);
    assert!(!change.cleared && change.announcement.is_none());
    assert_eq!(
        navigation.selection().cloned(),
        before,
        "until the current-row-set answer"
    );
    // The current one decides.
    let change = navigation.on_event(&Event::MembershipChanged { rowset: 5 }, &model, &view);
    assert!(change.cleared);
}

#[test]
fn selection_s4_scenario_29_a_row_added_while_unverified_joins_the_unchecked_rows_silently() {
    let (mut model, mut navigation, view, _) = unverified_world_with(&[2_496], |_| {});
    model.rows.push(8);
    let change = navigation.on_event(&Event::RowsAdded { division: 8 }, &model, &view);
    assert!(change.announcement.is_none(), "no new announcement");
    assert!(navigation.selection().is_some());
    assert_eq!(
        readout(Some(&model), &navigation).unverified,
        [
            "Unverified selection: no shown row is known to reach this position.",
            "Not checked yet: 1/8 beat, 1/2496 beat."
        ]
    );
}

#[test]
fn selection_s2_scenario_30_a_pending_or_failed_update_leaves_the_selection_and_the_inspector() {
    // AC7.5.1: while an Update grid is pending or failed no event reaches U6 and
    // nothing about the selection changes.
    let (model, mut navigation, _view) = selected_at_12000();
    let before = (
        navigation.selection().cloned(),
        readout(Some(&model), &navigation).selected,
    );
    for _ in 0..3 {
        navigation.refresh_selection(&model);
    }
    assert_eq!(navigation.selection().cloned(), before.0);
    assert_eq!(readout(Some(&model), &navigation).selected, before.1);
}

#[test]
fn selection_s2_a_removed_row_under_the_focus_moves_the_focus_by_the_landing_rule_or_clears_it() {
    // The focus on the 1/3 tick at frame 0; remove 1/3: the next row, 1/4, by N5
    // using the anchor (the tick at 0).
    let mut model = StubModel::two_bars();
    let mut view = model.fit_view();
    let mut navigation = Navigation::default();
    navigation.focus_gained(FocusSource::Keyboard, &model, &mut view);
    press_times(&mut navigation, Key::Down, 1, &model, &mut view);
    assert_eq!(focus_tick(&navigation, &model), Some((3, 0)));
    let event = removed(&mut model, 3);
    navigation.on_event(&event, &model, &view);
    assert_eq!(focus_tick(&navigation, &model), Some((4, 0)));
    // The last row removed: the focus goes to the preceding row.
    press_times(&mut navigation, Key::Down, 5, &model, &mut view);
    assert_eq!(focus_tick(&navigation, &model), Some((6, 0)));
    let event = removed(&mut model, 6);
    navigation.on_event(&event, &model, &view);
    assert_eq!(focus_tick(&navigation, &model), Some((5, 0)));
    // No row remains: the focus is cleared (U5's R5 moves the browser focus).
    for division in [2, 4, 5] {
        let event = removed(&mut model, division);
        navigation.on_event(&event, &model, &view);
    }
    assert!(navigation.focus().is_none());
}

// ======================================================================================
// P3: Enter on a span or a status
// ======================================================================================

#[test]
fn selection_p3_enter_on_a_span_or_a_status_does_nothing_and_says_nothing() {
    let mut model = StubModel::seven_eight();
    let mut view = model.view(frames(0), frames(225));
    let mut navigation = Navigation::default();
    navigation.focus_gained(FocusSource::Keyboard, &model, &mut view);
    press_times(&mut navigation, Key::Down, 5, &model, &mut view);
    assert!(matches!(
        focus_stop(&navigation),
        Some(FocusMark::Span { .. })
    ));
    let landings = navigation.landings();
    assert!(press(&mut navigation, Key::Enter, &model, &mut view));
    assert!(navigation.selection().is_none());
    assert_eq!(navigation.landings(), landings);
}

// ======================================================================================
// Z1 to Z4: the view keys anchor on the focus
// ======================================================================================

/// The default grid at Fit with the focus on the 1/6 tick at frame 4,000.
fn focus_on_4000() -> (StubModel, Navigation, timetravel_viewer_core::Viewport) {
    let model = StubModel::two_bars();
    let mut view = model.fit_view();
    let mut navigation = Navigation::default();
    navigation.focus_gained(FocusSource::Keyboard, &model, &mut view);
    press_times(&mut navigation, Key::Down, 4, &model, &mut view);
    press_times(&mut navigation, Key::Right, 1, &model, &mut view);
    assert_eq!(focus_tick(&navigation, &model), Some((6, 4_000)));
    (model, navigation, view)
}

#[test]
fn view_keys_scenario_8_plus_zooms_around_the_focused_tick_and_changes_nothing_else() {
    let (model, mut navigation, mut view) = focus_on_4000();
    assert!(press(&mut navigation, Key::Enter, &model, &mut view));
    let (focus, selection, landings) = (
        navigation.focus().cloned(),
        navigation.selection().cloned(),
        navigation.landings(),
    );
    assert!(press(&mut navigation, Key::ZoomIn, &model, &mut view));
    assert_eq!(*view.origin(), frames(2_000));
    assert_eq!(*view.visible_span(), frames(96_000));
    assert!(
        common::exact(view.x(&frames(4_000), 1_200.0), 25.0),
        "the anchor keeps its pixel"
    );
    assert_eq!(navigation.focus().cloned(), focus);
    assert_eq!(navigation.selection().cloned(), selection);
    assert_eq!(
        navigation.landings(),
        landings,
        "Z4: none changes the focus line"
    );
}

#[test]
fn view_keys_scenarios_9_and_10_an_off_screen_focus_is_revealed_by_plus_and_zero_fits() {
    let (model, mut navigation, mut view) = focus_on_4000();
    view.set_view(frames(96_000), frames(96_000));
    assert!(!view.contains(&frames(4_000)));
    let line = focus_line(&navigation, &model);
    assert!(press(&mut navigation, Key::ZoomIn, &model, &mut view));
    assert_eq!(*view.origin(), frames(3_040));
    assert_eq!(*view.visible_span(), frames(48_000));
    assert!(
        view.contains(&frames(4_000)),
        "one change: the focus is in view"
    );
    // Scenario 10: `0` is Fit range; the stop and the focus line are unchanged.
    assert!(press(&mut navigation, Key::Fit, &model, &mut view));
    assert_eq!(*view.origin(), frames(0));
    assert_eq!(*view.visible_span(), frames(192_000));
    assert_eq!(focus_tick(&navigation, &model), Some((6, 4_000)));
    assert_eq!(focus_line(&navigation, &model), line);
}

#[test]
fn view_keys_scenario_7_equals_and_the_keypad_keys_do_what_plus_minus_and_zero_do() {
    for zoom_in in ["+", "="] {
        let (model, mut navigation, mut view) = focus_on_4000();
        assert!(
            navigation.key(&KeyPress::new(zoom_in), &model, &mut view),
            "{zoom_in}"
        );
        assert_eq!(*view.visible_span(), frames(96_000), "{zoom_in}");
        assert!(navigation.key(&KeyPress::new("-"), &model, &mut view));
        assert_eq!(*view.visible_span(), frames(192_000), "- zooms out");
        assert!(
            navigation.key(&KeyPress::new("+").with_shift(), &model, &mut view),
            "Shift+plus"
        );
        assert_eq!(*view.visible_span(), frames(96_000));
        assert!(navigation.key(&KeyPress::new("0"), &model, &mut view));
        assert_eq!(*view.visible_span(), frames(192_000), "0 fits");
    }
}

#[test]
fn view_keys_scenarios_11_and_12_shift_arrows_home_and_end_pan_and_never_touch_the_selection() {
    let (model, mut navigation, mut view) = focus_on_4000();
    assert!(press(&mut navigation, Key::Enter, &model, &mut view));
    view.set_view(frames(0), frames(24_000));
    let (focus, selection) = (navigation.focus().cloned(), navigation.selection().cloned());
    let frame = |navigation: &Navigation| {
        readout(Some(&model), navigation)
            .selected
            .map(|tick| tick.frame)
    };
    assert!(press(&mut navigation, Key::PanLater, &model, &mut view));
    assert_eq!(*view.origin(), frames(6_000));
    assert_eq!(
        frame(&navigation).as_deref(),
        Some("4,000"),
        "AC7.3.4: the inspector still says so"
    );
    assert!(press(&mut navigation, Key::End, &model, &mut view));
    assert_eq!(*view.origin(), frames(168_000));
    assert!(press(&mut navigation, Key::PanLater, &model, &mut view));
    assert_eq!(*view.origin(), frames(168_000), "past the end: unchanged");
    assert!(press(&mut navigation, Key::Home, &model, &mut view));
    assert_eq!(*view.origin(), frames(0));
    assert!(press(&mut navigation, Key::PanEarlier, &model, &mut view));
    assert_eq!(*view.origin(), frames(0), "past the start: unchanged");
    assert_eq!(
        frame(&navigation).as_deref(),
        Some("4,000"),
        "AC7.3.5: throughout"
    );
    assert_eq!(
        navigation.focus().cloned(),
        focus,
        "the focus is untouched, even out of view"
    );
    assert_eq!(navigation.selection().cloned(), selection);
}

#[test]
fn view_keys_z1_the_anchor_is_the_tick_the_spans_midpoint_or_the_view_centre() {
    // A span: the midpoint (start + end) / 2, 375 for group 1 of the 7/8 grid.
    let mut model = StubModel::seven_eight();
    let mut view = model.view(frames(0), frames(225));
    let mut navigation = Navigation::default();
    navigation.focus_gained(FocusSource::Keyboard, &model, &mut view);
    press_times(&mut navigation, Key::Down, 5, &model, &mut view);
    assert!(matches!(
        focus_stop(&navigation),
        Some(FocusMark::Span { group: 1, .. })
    ));
    assert!(press(&mut navigation, Key::ZoomIn, &model, &mut view));
    assert_eq!(*view.visible_span(), frac(225, 2));
    assert_eq!(
        *view.origin(),
        frac(1_059, 4),
        "revealed to 154.5, then zoomed around 375"
    );
    assert!(view.contains(&frames(375)));

    // A status stop: the view centre origin + span / 2 (scenario 43's view).
    let deep = StubModel::two_bars();
    let mut view = deep.fit_view();
    view.set_view(frames(1_000), frames(164));
    let mut navigation = Navigation::default();
    navigation.skip_to_timeline(&deep, &mut view);
    assert_eq!(
        focus_stop(&navigation),
        Some(FocusMark::Status { division: 2 })
    );
    assert!(press(&mut navigation, Key::ZoomIn, &deep, &mut view));
    assert_eq!(*view.visible_span(), frames(82));
    assert_eq!(*view.origin(), frames(1_041));

    // Nothing focused: the view centre as well.
    let empty = StubModel::two_bars();
    let mut view = empty.fit_view();
    let mut navigation = Navigation::default();
    navigation.hold_focus_without_grid();
    assert!(press(&mut navigation, Key::ZoomIn, &empty, &mut view));
    assert_eq!(*view.origin(), frames(48_000));
    assert_eq!(*view.visible_span(), frames(96_000));
}

#[test]
fn view_keys_z1_the_zoom_buttons_anchor_on_the_focus_exactly_as_plus_and_minus_do() {
    use timetravel_viewer_core::Zoom;
    // Scenario 8's tick: the 1/6 tick at 4,000 stays at pixel 25 under the button.
    let (model, mut navigation, mut view) = focus_on_4000();
    navigation.zoom_step(Zoom::In, &model, &mut view);
    assert_eq!(*view.origin(), frames(2_000));
    assert_eq!(*view.visible_span(), frames(96_000));
    assert!(
        common::exact(view.x(&frames(4_000), 1_200.0), 25.0),
        "the focused tick keeps its pixel"
    );
    navigation.zoom_step(Zoom::Out, &model, &mut view);
    assert_eq!(*view.visible_span(), frames(192_000));
    assert!(common::exact(view.x(&frames(4_000), 1_200.0), 25.0));

    // A button and its key give the same view for a tick, a span (revealed first,
    // then zoomed around its midpoint) and a status stop (the view centre).
    for step in [Zoom::In, Zoom::Out] {
        let key = if step == Zoom::In {
            Key::ZoomIn
        } else {
            Key::ZoomOut
        };
        let mut worlds = Vec::new();
        let (tick_model, tick_nav, tick_view) = focus_on_4000();
        worlds.push((tick_model, tick_nav, tick_view));
        let mut span_model = StubModel::seven_eight();
        let mut span_view = span_model.view(frames(0), frames(225));
        let mut span_nav = Navigation::default();
        span_nav.focus_gained(FocusSource::Keyboard, &span_model, &mut span_view);
        press_times(&mut span_nav, Key::Down, 5, &span_model, &mut span_view);
        worlds.push((span_model, span_nav, span_view));
        let deep = StubModel::two_bars();
        let mut deep_view = deep.fit_view();
        deep_view.set_view(frames(1_000), frames(164));
        let mut deep_nav = Navigation::default();
        deep_nav.skip_to_timeline(&deep, &mut deep_view);
        worlds.push((deep, deep_nav, deep_view));
        for (index, (model, navigation, view)) in worlds.into_iter().enumerate() {
            let (mut by_button, mut by_key) = (
                (navigation.clone(), view.clone()),
                (navigation.clone(), view.clone()),
            );
            by_button.0.zoom_step(step, &model, &mut by_button.1);
            assert!(press(&mut by_key.0, key, &model, &mut by_key.1));
            assert_eq!(by_button.1, by_key.1, "world {index}, {step:?}");
            assert_eq!(
                by_button.0.focus().cloned(),
                navigation.focus().cloned(),
                "the focus is untouched"
            );
        }
    }

    // Nothing focused: the button keeps the left edge (U5's behaviour, so the Q9
    // walkthrough of Update grid and three Zoom in presses reaches the first beat).
    let empty = StubModel::two_bars();
    let mut view = empty.fit_view();
    let mut navigation = Navigation::default();
    navigation.zoom_step(Zoom::In, &empty, &mut view);
    assert_eq!(*view.origin(), frames(0));
    assert_eq!(*view.visible_span(), frames(96_000));
}

#[test]
fn view_keys_z1_a_zoom_button_cancels_a_pending_move_and_changes_no_focus_line() {
    use timetravel_viewer_core::Zoom;
    let (model, mut navigation, mut view) = focus_on_4000();
    let landings = navigation.landings();
    let line = focus_line(&navigation, &model);
    navigation.zoom_step(Zoom::In, &model, &mut view);
    assert!(navigation.pending().is_none());
    assert_eq!(navigation.landings(), landings, "Z4");
    assert_eq!(focus_line(&navigation, &model), line);
    // At Fit, `-` cannot change anything: neither does the button.
    let (model, mut navigation, mut view) = focus_on_4000();
    let fit = view.clone();
    navigation.zoom_step(Zoom::Out, &model, &mut view);
    assert_eq!(view, fit);
}

#[test]
fn view_keys_z1_a_zoom_that_cannot_change_changes_nothing_not_even_the_reveal() {
    let (model, mut navigation, mut view) = focus_on_4000();
    // `-` at Fit.
    let fit = view.clone();
    assert!(press(&mut navigation, Key::ZoomOut, &model, &mut view));
    assert_eq!(view, fit);
    // `+` at the floor with the focus off screen: the reveal must not happen either.
    let floor = view.floor_span();
    view.set_view(frames(96_000), floor);
    let at_floor = view.clone();
    let landings = navigation.landings();
    assert!(press(&mut navigation, Key::ZoomIn, &model, &mut view));
    assert_eq!(view, at_floor);
    assert_eq!(navigation.landings(), landings, "and nothing is announced");
}

#[test]
fn view_keys_z2_zero_keeps_the_stop_focus_and_selection_even_when_the_stop_is_not_drawn() {
    let (model, mut navigation, mut view) = focus_on_4000();
    assert!(press(&mut navigation, Key::Enter, &model, &mut view));
    view.set_view(frames(96_000), frames(48_000));
    let (focus, selection) = (navigation.focus().cloned(), navigation.selection().cloned());
    assert!(press(&mut navigation, Key::Fit, &model, &mut view));
    assert_eq!(navigation.focus().cloned(), focus);
    assert_eq!(navigation.selection().cloned(), selection);
}
