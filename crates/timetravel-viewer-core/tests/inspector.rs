//! The inspector readout of frame, exact position and elapsed time (BR7.10), the
//! focus line for a tick, a span and a status, the unverified lines and the hover
//! preview text (FD I1 to I4, P2, P4; scenarios 2, 25 to 27, 36, 39, 43; AC7.4.1,
//! AC7.4.3, AC7.4.4, AC7.5.1; NFR10.2).
//!
//! U1's tests are kept with the same assertions on the new `Navigation`.
//! Bolt 6, Step 5: written before the behaviour; against the stub these fail.

mod common;

use common::stub_model::{StubModel, focus_line, press, press_times, tick_hit, unverified_world};
use common::{TileModel, load, model_from_result, two_bar_model};
use timetravel_viewer_core::{
    FocusSource, Hit, Key, NOTHING_SELECTED, Navigation, Ratio, ReadModel, Viewport, WindowRequest,
    hover_text, readout,
};

const TRACK: f64 = 520.0;

fn close_up() -> (TileModel, Viewport) {
    let (grid, mut viewport) = two_bar_model();
    for _ in 0..3 {
        viewport.zoom_in();
    }
    (grid, viewport)
}

fn gained(navigation: &mut Navigation, grid: &TileModel, viewport: &mut Viewport) {
    navigation.focus_gained(FocusSource::Keyboard, grid, viewport);
}

fn keys(navigation: &mut Navigation, keys: &[Key], grid: &TileModel, viewport: &mut Viewport) {
    for &key in keys {
        press(navigation, key, grid, viewport);
    }
}

#[test]
fn inspector_with_nothing_selected_says_so_in_the_words_of_the_rules() {
    assert_eq!(
        NOTHING_SELECTED,
        "Nothing selected yet. Select a tick on the timeline, or move focus to the timeline and press Enter."
    );
    let (grid, _) = two_bar_model();
    let view = readout(Some(&grid), &Navigation::default());
    assert!(view.selected.is_none());
    assert!(view.unverified.is_empty());
    assert_eq!(view.focus_line, "Keyboard focus: none");
    let no_grid = readout(None, &Navigation::default());
    assert!(no_grid.selected.is_none());
    assert_eq!(no_grid.focus_line, "Keyboard focus: none");
}

#[test]
fn inspector_selecting_the_1_6_tick_reports_frame_4000_and_the_1_5_tick_frame_4800() {
    let (grid, viewport) = close_up();
    let mut navigation = Navigation::default();

    navigation.click(Some(4), 86.67, TRACK, &grid, &viewport);
    let first = readout(Some(&grid), &navigation)
        .selected
        .expect("selected");
    assert_eq!(first.frame, "4,000");
    assert_eq!(first.bar_beat, "Bar 1, beat 1, 1/6 of a beat");
    assert_eq!(first.exact_position, "4,000 frames from the origin");
    assert_eq!(first.elapsed, "1/12 s (about 83.333 ms)");
    assert_eq!(first.shared_by, "1/6 beat");

    navigation.click(Some(3), 104.0, TRACK, &grid, &viewport);
    let second = readout(Some(&grid), &navigation)
        .selected
        .expect("selected");
    assert_eq!(second.frame, "4,800");
    assert_eq!(second.bar_beat, "Bar 1, beat 1, 1/5 of a beat");
    assert_eq!(second.elapsed, "1/10 s (100 ms)");
    assert_eq!(second.shared_by, "1/5 beat");
}

#[test]
fn inspector_a_shared_position_lists_every_division_that_reaches_it() {
    let (grid, mut viewport) = two_bar_model();
    let mut navigation = Navigation::default();
    gained(&mut navigation, &grid, &mut viewport);
    keys(
        &mut navigation,
        &[Key::Right, Key::Enter],
        &grid,
        &mut viewport,
    );
    let view = readout(Some(&grid), &navigation)
        .selected
        .expect("selected");
    assert_eq!(view.frame, "12,000");
    assert_eq!(view.bar_beat, "Bar 1, beat 1, 1/2 of a beat");
    assert_eq!(view.elapsed, "1/4 s (250 ms)");
    assert_eq!(view.shared_by, "1/2 beat, 1/4 beat, 1/6 beat");
}

#[test]
fn inspector_a_beat_start_reads_on_the_beat_with_every_division() {
    let (grid, mut viewport) = two_bar_model();
    let mut navigation = Navigation::default();
    gained(&mut navigation, &grid, &mut viewport);
    keys(
        &mut navigation,
        &[Key::Right, Key::Right, Key::Enter],
        &grid,
        &mut viewport,
    );
    let view = readout(Some(&grid), &navigation)
        .selected
        .expect("selected");
    assert_eq!(view.frame, "24,000");
    assert_eq!(view.bar_beat, "Bar 1, beat 2, on the beat");
    assert_eq!(view.elapsed, "1/2 s (500 ms)");
    assert_eq!(
        view.shared_by,
        "1/2 beat, 1/3 beat, 1/4 beat, 1/5 beat, 1/6 beat"
    );
}

/// The one-bar fixture with one tick changed to lie between frames 3,428 and
/// 3,429, shown in the five rows of U1.
fn between_frames() -> (TileModel, Viewport) {
    let (_, mut result, _) = load("one-bar-divisions-5-6");
    let position = &mut result.positions[1];
    position.time.frame = "3428".to_owned();
    position.time.remainder.numerator = "4".to_owned();
    position.time.remainder.denominator = "7".to_owned();
    position.elapsed_seconds.numerator = "1".to_owned();
    position.elapsed_seconds.denominator = "14".to_owned();
    position.frames = vec!["3428".to_owned(), "3429".to_owned()];
    let window = WindowRequest {
        first_bar: 1,
        bar_count: 1,
        divisions: vec![5, 6],
    };
    let grid = model_from_result(result, window, &[2, 3, 4, 5, 6]);
    let viewport = Viewport::for_range(Ratio::from_int(0), Ratio::from_int(96_000), 1_200);
    (grid, viewport)
}

#[test]
fn inspector_a_position_between_two_frames_names_both_frames() {
    // Component-level (BR7.10): U1's two cases cannot produce it.
    let (grid, mut viewport) = between_frames();
    let mut navigation = Navigation::default();
    gained(&mut navigation, &grid, &mut viewport);
    // The 1/5 row (index 3) holds the tick; Down then Right reaches it.
    keys(
        &mut navigation,
        &[Key::Down, Key::Down, Key::Down, Key::Right, Key::Enter],
        &grid,
        &mut viewport,
    );
    let view = readout(Some(&grid), &navigation)
        .selected
        .expect("selected");
    assert_eq!(view.frame, "Between frames 3,428 and 3,429");
    assert_eq!(view.exact_position, "3,428 + 4/7 frames from the origin");
    assert_eq!(view.elapsed, "1/14 s (about 71.429 ms)");
}

#[test]
fn inspector_the_focus_line_says_in_text_which_tick_is_focused_and_selected() {
    let (grid, mut viewport) = close_up();
    let mut navigation = Navigation::default();
    gained(&mut navigation, &grid, &mut viewport);
    assert_eq!(
        readout(Some(&grid), &navigation).focus_line,
        "Keyboard focus: 1/2 beat tick, frame 0 (press Enter to select it)"
    );
    keys(
        &mut navigation,
        &[Key::Down, Key::Down, Key::Down, Key::Right],
        &grid,
        &mut viewport,
    );
    assert_eq!(
        readout(Some(&grid), &navigation).focus_line,
        "Keyboard focus: 1/5 beat tick, frame 4,800 (press Enter to select it)"
    );
    keys(&mut navigation, &[Key::Enter], &grid, &mut viewport);
    assert_eq!(
        readout(Some(&grid), &navigation).focus_line,
        "Keyboard focus: 1/5 beat tick, frame 4,800 (selected, shown as [X])"
    );
    // Moving focus never changes the selection or its readout.
    keys(&mut navigation, &[Key::Down], &grid, &mut viewport);
    let view = readout(Some(&grid), &navigation);
    assert_eq!(view.selected.expect("kept").frame, "4,800");
    assert_eq!(
        view.focus_line,
        "Keyboard focus: 1/6 beat tick, frame 0 (press Enter to select it)"
    );
}

// ======================================================================================
// Bolt 6: the focus line for a span and a status, and when it is written
// ======================================================================================

#[test]
fn inspector_p2_the_focus_line_of_a_span_names_the_bar_the_group_and_the_exact_step() {
    // Scenario 36: 7/8 grouped 2+2+3 at 1,500 Hz, the view [0, 225); group 1.
    let mut model = StubModel::seven_eight();
    let mut view = model.view(Ratio::from_int(0), Ratio::from_int(225));
    let mut navigation = Navigation::default();
    navigation.focus_gained(FocusSource::Keyboard, &model, &mut view);
    press_times(&mut navigation, Key::Down, 5, &model, &mut view);
    assert_eq!(
        focus_line(&navigation, &model),
        "Keyboard focus: bar 1, beat group 1. 1/1000 beat is unavailable in this beat group: one step is shorter than one frame (3/4 frames a step)."
    );
    // The next stop is group 2's span; beat groups are counted from 1.
    press_times(&mut navigation, Key::Right, 1, &model, &mut view);
    assert_eq!(
        focus_line(&navigation, &model),
        "Keyboard focus: bar 1, beat group 2. 1/1000 beat is unavailable in this beat group: one step is shorter than one frame (3/4 frames a step)."
    );
}

#[test]
fn inspector_p4_the_focus_line_of_a_status_stop_carries_the_rows_text_verbatim() {
    // A row that is a density band: the whole 1,000-bar grid at Fit has no stops
    // (every row is dense there, a finer division being never less dense).
    let mut dense = StubModel::two_bars();
    for division in [2, 3, 4, 5, 6] {
        dense.dense.insert(division);
    }
    let mut view = dense.fit_view();
    let mut navigation = Navigation::default();
    navigation.skip_to_timeline(&dense, &mut view);
    assert_eq!(
        focus_line(&navigation, &dense),
        "Keyboard focus: 1/2 beat row. zoom in to see ticks"
    );
    // A loaded row with no tick in view (scenario 43).
    let mut deep = StubModel::two_bars();
    let mut view = deep.view(Ratio::from_int(1_000), Ratio::from_int(164));
    let mut navigation = Navigation::default();
    navigation.skip_to_timeline(&deep, &mut view);
    assert_eq!(
        focus_line(&navigation, &deep),
        "Keyboard focus: 1/2 beat row. No tick of this row is in view. Press Left or Right to move along the row."
    );
}

#[test]
fn inspector_i2_the_focus_line_changes_only_when_the_focus_lands_or_the_selected_state_changes() {
    let model = StubModel::two_bars();
    let mut view = model.fit_view();
    let mut navigation = Navigation::default();
    navigation.focus_gained(FocusSource::Keyboard, &model, &mut view);
    let landings = navigation.landings();
    let line = focus_line(&navigation, &model);
    // View keys, a hover, a changed row list and a tile change leave it alone.
    press_times(&mut navigation, Key::ZoomIn, 2, &model, &mut view);
    press_times(&mut navigation, Key::PanLater, 1, &model, &mut view);
    navigation.set_hover(Some(tick_hit(&model, 5, 4_800)));
    assert_eq!(focus_line(&navigation, &model), line);
    assert_eq!(navigation.landings(), landings);
    // Enter changes whether the focused tick is selected: one announcement.
    press_times(&mut navigation, Key::Fit, 1, &model, &mut view);
    assert!(press(&mut navigation, Key::Enter, &model, &mut view));
    assert_eq!(navigation.landings(), landings + 1);
    assert_eq!(
        focus_line(&navigation, &model),
        "Keyboard focus: 1/2 beat tick, frame 0 (selected, shown as [X])"
    );
    // Enter on the already selected tick changes nothing.
    assert!(press(&mut navigation, Key::Enter, &model, &mut view));
    assert_eq!(navigation.landings(), landings + 1);
}

// ======================================================================================
// I3: the unverified lines in the readout
// ======================================================================================

#[test]
fn inspector_s4_the_unverified_lines_are_built_from_the_read_model_each_time() {
    // Scenario 25: 2,496 fits a one-row query and has not answered.
    let (mut model, mut navigation, _view) = unverified_world(&[2_496]);
    let view = readout(Some(&model), &navigation);
    assert_eq!(
        view.unverified,
        [
            "Unverified selection: no shown row is known to reach this position.",
            "Not checked yet: 1/2496 beat."
        ]
    );
    assert!(
        view.selected.is_some(),
        "the selected tick's lines stay above them"
    );
    // Scenario 27: the query fails (no event); `refresh_selection` reads the model
    // and the text changes in place.
    model.failed_checks.insert(2_496);
    let change = navigation.refresh_selection(&model);
    assert!(change.announcement.is_none(), "no second announcement");
    assert_eq!(
        readout(Some(&model), &navigation).unverified,
        [
            "Unverified selection: no shown row is known to reach this position.",
            "The check failed for: 1/2496 beat."
        ]
    );
}

#[test]
fn inspector_scenario_26_a_row_too_big_to_ask_is_unverified_for_good_without_a_promise() {
    let (mut model, navigation, _view) = unverified_world(&[24_000]);
    model.too_big.insert(24_000);
    let view = readout(Some(&model), &navigation);
    assert_eq!(
        view.unverified,
        [
            "Unverified selection: no shown row is known to reach this position.",
            "Cannot be checked here: 1/24000 beat. One bar of such a row has too many ticks for the viewer to ask the engine about it on its own (the viewer's limit is 10,000 positions in one request)."
        ]
    );
}

#[test]
fn inspector_a_selection_that_is_not_unverified_has_no_unverified_lines() {
    let model = StubModel::two_bars();
    let mut view = model.fit_view();
    let mut navigation = Navigation::default();
    navigation.focus_gained(FocusSource::Keyboard, &model, &mut view);
    press_times(&mut navigation, Key::Right, 1, &model, &mut view);
    press_times(&mut navigation, Key::Enter, 1, &model, &mut view);
    let readout = readout(Some(&model), &navigation);
    assert!(readout.selected.is_some());
    assert!(readout.unverified.is_empty());
}

// ======================================================================================
// I4: the hover preview text
// ======================================================================================

#[test]
fn hover_i4_a_tick_reads_its_row_its_position_and_its_frame_scenario_39() {
    let model = StubModel::two_bars();
    assert_eq!(
        hover_text(&model, &tick_hit(&model, 5, 4_800)).as_deref(),
        Some("1/5 beat tick: Bar 1, beat 1, 1/5 of a beat, frame 4,800")
    );
    assert_eq!(
        hover_text(&model, &tick_hit(&model, 2, 0)).as_deref(),
        Some("1/2 beat tick: Bar 1, beat 1, on the beat, frame 0")
    );
}

#[test]
fn hover_i4_a_position_between_frames_says_between_frames_and_rounds_nothing() {
    let (grid, _) = between_frames();
    let key = grid
        .tiles
        .visible_ticks(6, &Ratio::from_int(0), &Ratio::from_int(96_000))
        .iter()
        .find(|tick| tick.position().frames.len() == 2)
        .map(|tick| tick.key().clone())
        .expect("the changed tick, the 1/6 row's first after frame 0");
    let hit = Hit::Tick {
        division: 6,
        tick: timetravel_viewer_core::TickRef {
            coordinate: key,
            division: 6,
        },
    };
    assert_eq!(
        hover_text(&grid, &hit).as_deref(),
        Some("1/6 beat tick: Bar 1, beat 1, 1/6 of a beat, between frames 3,428 and 3,429")
    );
}

#[test]
fn hover_i4_a_span_reads_its_bar_its_group_and_the_explanation() {
    let model = StubModel::seven_eight();
    let hit = Hit::Span {
        division: 1_000,
        bar: 1,
        group: 2,
    };
    assert_eq!(
        hover_text(&model, &hit).as_deref(),
        Some(
            "Bar 1, beat group 2. 1/1000 beat is unavailable in this beat group: one step is shorter than one frame (3/4 frames a step)."
        )
    );
}

#[test]
fn hover_i4_only_a_tick_or_a_span_has_a_preview() {
    let model = StubModel::two_bars();
    assert_eq!(hover_text(&model, &Hit::None), None);
    assert_eq!(hover_text(&model, &Hit::RowLabel { division: 3 }), None);
    // A model is read only: the preview never changes it.
    assert_eq!(model.rows(), [2, 3, 4, 5, 6]);
}
