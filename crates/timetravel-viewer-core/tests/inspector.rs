//! The inspector readout of frame, exact position and elapsed time (BR7.10).

mod common;

use common::{TileModel, load, model_from_result, two_bar_model};
use timetravel_viewer_core::{Key, NOTHING_SELECTED, Navigation, Viewport, WindowRequest, readout};

const TRACK: f64 = 520.0;

fn close_up() -> (TileModel, Viewport) {
    let (grid, mut viewport) = two_bar_model();
    for _ in 0..3 {
        viewport.zoom_in();
    }
    (grid, viewport)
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
    assert_eq!(view.focus_line, "Keyboard focus: none");
    assert!(readout(None, &Navigation::default()).selected.is_none());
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
    let (grid, viewport) = two_bar_model();
    let mut navigation = Navigation::default();
    navigation.focus_gained(&grid, &viewport);
    navigation.key(Key::Right, &grid, &viewport);
    navigation.key(Key::Enter, &grid, &viewport);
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
    let (grid, viewport) = two_bar_model();
    let mut navigation = Navigation::default();
    navigation.focus_gained(&grid, &viewport);
    navigation.key(Key::Right, &grid, &viewport);
    navigation.key(Key::Right, &grid, &viewport);
    navigation.key(Key::Enter, &grid, &viewport);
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

#[test]
fn inspector_a_position_between_two_frames_names_both_frames() {
    // Component-level (BR7.10): U1's two cases cannot produce it.
    let (_, mut result, _) = load("one-bar-divisions-5-6");
    let position = &mut result.positions[1];
    position.time.frame = "3428".to_owned();
    position.time.remainder.numerator = "4".to_owned();
    position.time.remainder.denominator = "7".to_owned();
    position.elapsed_seconds.numerator = "1".to_owned();
    position.elapsed_seconds.denominator = "14".to_owned();
    position.frames = vec!["3428".to_owned(), "3429".to_owned()];
    // The changed result loaded as one tile, shown in the five rows of U1.
    let window = WindowRequest {
        first_bar: 1,
        bar_count: 1,
        divisions: vec![5, 6],
    };
    let grid = model_from_result(result, window, &[2, 3, 4, 5, 6]);
    let viewport = Viewport::for_range(
        timetravel_viewer_core::Ratio::from_int(0),
        timetravel_viewer_core::Ratio::from_int(96_000),
        1_200,
    );
    let mut navigation = Navigation::default();
    navigation.focus_gained(&grid, &viewport);
    // The 1/5 row (index 3) holds the tick; Down then Right reaches it.
    for key in [Key::Down, Key::Down, Key::Down, Key::Right, Key::Enter] {
        navigation.key(key, &grid, &viewport);
    }
    let view = readout(Some(&grid), &navigation)
        .selected
        .expect("selected");
    assert_eq!(view.frame, "Between frames 3,428 and 3,429");
    assert_eq!(view.exact_position, "3,428 + 4/7 frames from the origin");
    assert_eq!(view.elapsed, "1/14 s (about 71.429 ms)");
}

#[test]
fn inspector_the_focus_line_says_in_text_which_tick_is_focused_and_selected() {
    let (grid, viewport) = close_up();
    let mut navigation = Navigation::default();
    navigation.focus_gained(&grid, &viewport);
    assert_eq!(
        readout(Some(&grid), &navigation).focus_line,
        "Keyboard focus: 1/2 beat tick, frame 0 (press Enter to select it)"
    );
    for key in [Key::Down, Key::Down, Key::Down, Key::Right] {
        navigation.key(key, &grid, &viewport);
    }
    assert_eq!(
        readout(Some(&grid), &navigation).focus_line,
        "Keyboard focus: 1/5 beat tick, frame 4,800 (press Enter to select it)"
    );
    navigation.key(Key::Enter, &grid, &viewport);
    assert_eq!(
        readout(Some(&grid), &navigation).focus_line,
        "Keyboard focus: 1/5 beat tick, frame 4,800 (selected, shown as [X])"
    );
    // Moving focus never changes the selection or its readout.
    navigation.key(Key::Down, &grid, &viewport);
    let view = readout(Some(&grid), &navigation);
    assert_eq!(view.selected.expect("kept").frame, "4,800");
    assert_eq!(
        view.focus_line,
        "Keyboard focus: 1/6 beat tick, frame 0 (press Enter to select it)"
    );
}
