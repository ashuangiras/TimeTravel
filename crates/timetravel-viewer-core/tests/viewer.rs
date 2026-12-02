//! The viewer as a whole: the changed-request rule and the end-to-end
//! acceptance walks, with the real engine behind the bridge's text entry
//! (BR7.1, BR7.4, BR7.8, BR7.9, W6 to W11, S9 to S11, S21, S25, AC7.1.1,
//! AC7.3.1, AC7.4.1).

use timetravel_viewer_core::{
    Bridge, BridgeAnswer, Effect, Key, Layout, PositionKey, Ratio, SettingsDraft, ViewerState,
};

struct RealBridge;

impl Bridge for RealBridge {
    fn call(&mut self, request_text: &str) -> BridgeAnswer {
        BridgeAnswer::Document(timetravel_bridge::handle_request(request_text))
    }
}

struct TrappingBridge;

impl Bridge for TrappingBridge {
    fn call(&mut self, _request_text: &str) -> BridgeAnswer {
        BridgeAnswer::Trapped("unreachable executed".to_owned())
    }
}

fn opened_with_grid() -> ViewerState {
    let mut viewer = ViewerState::new();
    viewer
        .submit(&mut RealBridge)
        .expect("the default request is sent");
    viewer
}

fn zoomed_to_first_beat() -> ViewerState {
    let mut viewer = opened_with_grid();
    for _ in 0..3 {
        viewer.zoom_in();
    }
    viewer
}

fn frame_selected(viewer: &ViewerState) -> Option<String> {
    viewer.readout().selected.map(|tick| tick.frame)
}

/// Where a tick of a row is drawn, in canvas coordinates.
fn canvas_point(viewer: &ViewerState, row: usize, frame: i128) -> (f64, f64) {
    let layout = Layout::STANDARD;
    let viewport = viewer.viewport().expect("a viewport");
    let x = layout.label_width + viewport.x(&Ratio::from_int(frame), layout.track_width);
    (x, layout.row_top(row) + layout.row_height / 2.0)
}

fn click(viewer: &mut ViewerState, row: usize, frame: i128) -> Option<PositionKey> {
    let (x, y) = canvas_point(viewer, row, frame);
    viewer.click_at(x, y, &Layout::STANDARD)
}

fn press(viewer: &mut ViewerState, keys: &[Key]) {
    for &key in keys {
        assert!(viewer.key(key), "{key:?} is handled");
    }
}

#[test]
fn viewer_opens_with_no_grid_nothing_selected_and_no_engine_call() {
    let viewer = ViewerState::new();
    assert_eq!(viewer.settings, SettingsDraft::default());
    assert!(
        viewer.session().tiles().is_empty(),
        "the timeline says No grid yet"
    );
    assert!(viewer.viewport().is_none());
    assert!(viewer.status().is_none());
    assert!(viewer.readout().selected.is_none());
    assert!(!viewer.session().is_latched());
}

#[test]
fn viewer_update_grid_shows_the_two_bar_grid_in_fit_range() {
    let viewer = opened_with_grid();
    assert_eq!(
        viewer.status().map(|line| line.line()),
        Some("Grid updated.".to_owned())
    );
    assert_eq!(
        viewer
            .viewport()
            .expect("a viewport")
            .range_length()
            .to_string(),
        "192000"
    );
    let viewport = viewer.viewport().expect("a viewport");
    assert_eq!(
        viewport.visible_span().to_string(),
        "192000",
        "the whole range is in view"
    );
}

#[test]
fn viewer_zoom_before_there_is_a_grid_does_nothing() {
    let mut viewer = ViewerState::new();
    viewer.zoom_in();
    viewer.zoom_out();
    viewer.fit_range();
    assert!(!viewer.key(Key::Right));
    assert_eq!(viewer.click_at(200.0, 100.0, &Layout::STANDARD), None);
    assert!(viewer.viewport().is_none());
}

#[test]
fn viewer_zooming_to_the_first_beat_and_clicking_selects_4000_then_4800_independently() {
    let mut viewer = zoomed_to_first_beat();
    assert_eq!(
        viewer
            .viewport()
            .expect("viewport")
            .visible_span()
            .to_string(),
        "24000"
    );

    // The 1/6 row is index 4 and the 1/5 row is index 3.
    assert!(click(&mut viewer, 4, 4_000).is_some());
    assert_eq!(frame_selected(&viewer).as_deref(), Some("4,000"));
    assert!(click(&mut viewer, 3, 4_800).is_some());
    assert_eq!(frame_selected(&viewer).as_deref(), Some("4,800"));
    // Back to 4,000: each selection replaces the last and none depends on it.
    assert!(click(&mut viewer, 4, 4_000).is_some());
    assert_eq!(frame_selected(&viewer).as_deref(), Some("4,000"));
}

#[test]
fn viewer_the_keyboard_walk_selects_4800_then_4000() {
    let mut viewer = zoomed_to_first_beat();
    viewer.focus_gained();
    press(
        &mut viewer,
        &[Key::Down, Key::Down, Key::Down, Key::Right, Key::Enter],
    );
    assert_eq!(frame_selected(&viewer).as_deref(), Some("4,800"));
    press(&mut viewer, &[Key::Down, Key::Right, Key::Enter]);
    assert_eq!(frame_selected(&viewer).as_deref(), Some("4,000"));
}

#[test]
fn viewer_click_then_keyboard_reaches_4800_from_a_clicked_4000() {
    let mut viewer = zoomed_to_first_beat();
    click(&mut viewer, 4, 4_000);
    press(&mut viewer, &[Key::Up, Key::Right, Key::Enter]);
    assert_eq!(frame_selected(&viewer).as_deref(), Some("4,800"));
}

#[test]
fn viewer_zoom_keeps_the_selection_and_fit_range_restores_both_bars() {
    let mut viewer = opened_with_grid();
    viewer.focus_gained();
    press(&mut viewer, &[Key::Right, Key::Enter]);
    assert_eq!(frame_selected(&viewer).as_deref(), Some("12,000"));
    for _ in 0..3 {
        viewer.zoom_in();
    }
    assert_eq!(frame_selected(&viewer).as_deref(), Some("12,000"));
    viewer.fit_range();
    assert_eq!(
        viewer
            .viewport()
            .expect("viewport")
            .visible_span()
            .to_string(),
        "192000"
    );
    viewer.zoom_out();
    assert_eq!(
        viewer
            .viewport()
            .expect("viewport")
            .visible_span()
            .to_string(),
        "192000"
    );
}

#[test]
fn viewer_an_identical_request_keeps_selection_tick_focus_and_viewport() {
    // S9.
    let mut viewer = zoomed_to_first_beat();
    viewer.focus_gained();
    press(
        &mut viewer,
        &[Key::Down, Key::Down, Key::Down, Key::Right, Key::Enter],
    );
    let before = (
        viewer.navigation().clone(),
        viewer.viewport().cloned(),
        viewer.readout(),
    );
    let answered = viewer.submit(&mut RealBridge).expect("sent");
    assert_eq!(
        answered.effect,
        Effect::GridReplaced {
            request_changed: false
        }
    );
    assert_eq!(
        (
            viewer.navigation().clone(),
            viewer.viewport().cloned(),
            viewer.readout()
        ),
        before
    );
    assert_eq!(
        viewer.status().map(|line| line.line()),
        Some("Grid updated.".to_owned())
    );
}

#[test]
fn viewer_a_changed_request_clears_selection_resets_focus_and_fit_without_moving_browser_focus() {
    // S10: 120 to 120.0 is a changed request that still succeeds.
    let mut viewer = zoomed_to_first_beat();
    viewer.focus_gained();
    press(
        &mut viewer,
        &[Key::Down, Key::Down, Key::Down, Key::Right, Key::Enter],
    );
    assert!(viewer.navigation().selection().is_some());

    viewer.settings.tempo = "120.0".to_owned();
    let answered = viewer.submit(&mut RealBridge).expect("sent");
    assert_eq!(
        answered.effect,
        Effect::GridReplaced {
            request_changed: true
        }
    );
    assert!(viewer.readout().selected.is_none(), "Nothing selected yet");
    assert_eq!(
        viewer
            .viewport()
            .expect("viewport")
            .visible_span()
            .to_string(),
        "192000"
    );
    // The timeline held the browser focus and still does; the tick focus is
    // back on frame 0 of the 1/2 row.
    assert!(viewer.navigation().timeline_has_focus());
    assert_eq!(
        viewer.readout().focus_line,
        "Keyboard focus: 1/2 beat tick, frame 0 (press Enter to select it)"
    );
}

#[test]
fn viewer_a_changed_request_with_focus_elsewhere_leaves_no_tick_focus_until_the_next_tab() {
    // S21.
    let mut viewer = opened_with_grid();
    viewer.focus_gained();
    press(&mut viewer, &[Key::Right, Key::Enter]);
    viewer.focus_lost();
    viewer.settings.tempo = "120.0".to_owned();
    viewer.submit(&mut RealBridge).expect("sent");
    assert!(viewer.readout().selected.is_none());
    assert_eq!(viewer.readout().focus_line, "Keyboard focus: none");
    viewer.focus_gained();
    assert_eq!(
        viewer.readout().focus_line,
        "Keyboard focus: 1/2 beat tick, frame 0 (press Enter to select it)"
    );
}

#[test]
fn viewer_the_timeline_holding_focus_before_the_first_grid_lands_on_frame_0_when_it_arrives() {
    let mut viewer = ViewerState::new();
    viewer.focus_gained();
    assert_eq!(viewer.readout().focus_line, "Keyboard focus: none");
    viewer.submit(&mut RealBridge).expect("sent");
    assert_eq!(
        viewer.readout().focus_line,
        "Keyboard focus: 1/2 beat tick, frame 0 (press Enter to select it)"
    );
}

#[test]
fn viewer_an_error_or_a_settings_problem_leaves_everything_as_it_was() {
    // S11 and S16.
    let mut viewer = zoomed_to_first_beat();
    click(&mut viewer, 4, 4_000);
    // The click pinned the selected bar's tile (W4): let it arrive first, so the
    // snapshot is of a settled viewer.
    while let Some(outgoing) = viewer.next_outgoing() {
        let answer = RealBridge.call(&outgoing.text);
        viewer.receive(outgoing.id, answer);
    }
    let before = (
        viewer.session().tiles().clone(),
        viewer.navigation().clone(),
        viewer.viewport().cloned(),
    );

    viewer.settings.tempo = "abc".to_owned();
    let answered = viewer.submit(&mut RealBridge).expect("sent");
    assert_eq!(answered.effect, Effect::ErrorShown);
    assert!(
        viewer
            .status()
            .expect("a line")
            .line()
            .ends_with("(invalid-field)")
    );
    assert_eq!(
        (
            viewer.session().tiles().clone(),
            viewer.navigation().clone(),
            viewer.viewport().cloned()
        ),
        before
    );

    viewer.settings.start_bar = "x".to_owned();
    assert!(viewer.submit(&mut RealBridge).is_none());
    // S2 (U5): the rule is named, not only "digits only".
    assert!(
        viewer
            .status()
            .expect("a line")
            .line()
            .starts_with("Start bar needs a whole number")
    );
    assert_eq!(
        (
            viewer.session().tiles().clone(),
            viewer.navigation().clone(),
            viewer.viewport().cloned()
        ),
        before
    );
}

#[test]
fn viewer_a_stale_answer_changes_nothing() {
    let mut viewer = zoomed_to_first_beat();
    click(&mut viewer, 4, 4_000);
    // The second update waits for the first call to return (one request in the
    // worker); the first answer is then stale.
    let first = viewer.update_grid().expect("sent");
    assert!(viewer.update_grid().is_none(), "the worker is busy");
    let document = timetravel_bridge::handle_request(&first.text);
    let before = (viewer.navigation().clone(), viewer.viewport().cloned());
    let answered = viewer.receive(first.id, BridgeAnswer::Document(document));
    assert_eq!(answered.effect, Effect::Ignored);
    assert_eq!(
        (viewer.navigation().clone(), viewer.viewport().cloned()),
        before
    );
    assert_eq!(
        viewer.status().map(|line| line.line()),
        Some("Updating grid. The previous result stays shown.".to_owned())
    );
    let second = viewer
        .next_outgoing()
        .expect("the waiting update goes next");
    assert_eq!(second.id, first.id + 1);
}

#[test]
fn viewer_a_trapped_bridge_keeps_the_grid_and_selection_and_latches_until_reload() {
    // S25 and NFR10.12.
    let mut viewer = zoomed_to_first_beat();
    click(&mut viewer, 4, 4_000);
    let before = (
        viewer.session().tiles().clone(),
        viewer.navigation().clone(),
        viewer.viewport().cloned(),
    );

    viewer.settings.tempo = "121".to_owned();
    let answered = viewer.submit(&mut TrappingBridge).expect("sent");
    assert!(answered.console_detail.is_some());
    assert!(viewer.session().is_latched());
    assert_eq!(
        viewer.status().expect("a line").line(),
        "The engine failed. Reload the page to try again. (internal-failure)"
    );
    assert_eq!(
        (
            viewer.session().tiles().clone(),
            viewer.navigation().clone(),
            viewer.viewport().cloned()
        ),
        before
    );

    // Still usable by keyboard and pointer; Update grid shows the same error.
    assert!(viewer.update_grid().is_none());
    assert!(
        viewer
            .status()
            .expect("a line")
            .line()
            .ends_with("(internal-failure)")
    );
    click(&mut viewer, 3, 4_800);
    assert_eq!(frame_selected(&viewer).as_deref(), Some("4,800"));
}
