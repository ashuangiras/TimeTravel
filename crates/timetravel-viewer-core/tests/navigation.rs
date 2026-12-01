//! `TickFocus` and `Selection` with Left, Right, Up, Down and Enter, and click
//! hit testing (BR7.8, BR7.9, W10, W11, S12 to S14, S20 to S22).

mod common;

use common::two_bar_grid;
use timetravel_viewer_core::{CLICK_TOLERANCE_PX, DisplayedGrid, Key, Navigation, Ratio, Viewport};

const TRACK: f64 = 520.0;

fn overview() -> (DisplayedGrid, Viewport) {
    let grid = two_bar_grid();
    let viewport = Viewport::fit(&grid);
    (grid, viewport)
}

fn close_up() -> (DisplayedGrid, Viewport) {
    let (grid, mut viewport) = overview();
    for _ in 0..3 {
        viewport.zoom_in();
    }
    (grid, viewport)
}

/// The row and frame the tick focus rests on.
fn focus_at(navigation: &Navigation, grid: &DisplayedGrid) -> Option<(usize, i128)> {
    let focus = navigation.focus()?;
    let index = grid.find(&focus.key)?;
    Some((focus.row, grid.ticks()[index].time().floor()))
}

fn selected_frame(navigation: &Navigation, grid: &DisplayedGrid) -> Option<i128> {
    let selection = navigation.selection()?;
    let index = grid.find(&selection.key)?;
    Some(grid.ticks()[index].time().floor())
}

fn press(navigation: &mut Navigation, keys: &[Key], grid: &DisplayedGrid, viewport: &Viewport) {
    for &key in keys {
        assert!(navigation.key(key, grid, viewport), "{key:?} is handled");
    }
}

#[test]
fn navigation_the_timeline_gaining_focus_with_none_stored_lands_on_frame_0_of_the_first_row() {
    let (grid, viewport) = overview();
    let mut navigation = Navigation::default();
    assert_eq!(navigation.focus(), None);
    navigation.focus_gained(&grid, &viewport);
    assert!(navigation.timeline_has_focus());
    assert_eq!(focus_at(&navigation, &grid), Some((0, 0)));
    assert_eq!(navigation.selection(), None, "focus never selects");
}

#[test]
fn navigation_left_and_right_move_along_the_row_and_stop_at_the_ends() {
    let (grid, viewport) = overview();
    let mut navigation = Navigation::default();
    navigation.focus_gained(&grid, &viewport);
    press(&mut navigation, &[Key::Left], &grid, &viewport);
    assert_eq!(
        focus_at(&navigation, &grid),
        Some((0, 0)),
        "stops at the start"
    );
    press(&mut navigation, &[Key::Right, Key::Right], &grid, &viewport);
    assert_eq!(focus_at(&navigation, &grid), Some((0, 24_000)));
    for _ in 0..40 {
        press(&mut navigation, &[Key::Right], &grid, &viewport);
    }
    assert_eq!(
        focus_at(&navigation, &grid),
        Some((0, 180_000)),
        "stops at the last 1/2 tick"
    );
    press(&mut navigation, &[Key::Left], &grid, &viewport);
    assert_eq!(focus_at(&navigation, &grid), Some((0, 168_000)));
}

#[test]
fn navigation_at_the_close_up_right_stops_before_the_tick_at_24000() {
    let (grid, viewport) = close_up();
    let mut navigation = Navigation::default();
    navigation.focus_gained(&grid, &viewport);
    press(
        &mut navigation,
        &[Key::Right, Key::Right, Key::Right],
        &grid,
        &viewport,
    );
    assert_eq!(focus_at(&navigation, &grid), Some((0, 12_000)), "S22");
}

#[test]
fn navigation_up_and_down_do_not_wrap() {
    let (grid, viewport) = overview();
    let mut navigation = Navigation::default();
    navigation.focus_gained(&grid, &viewport);
    press(&mut navigation, &[Key::Up], &grid, &viewport);
    assert_eq!(focus_at(&navigation, &grid), Some((0, 0)));
    press(&mut navigation, &[Key::Down; 9], &grid, &viewport);
    assert_eq!(
        focus_at(&navigation, &grid),
        Some((4, 0)),
        "stops on the 1/6 row"
    );
}

#[test]
fn navigation_up_and_down_keep_the_exact_position_when_the_next_row_has_it() {
    let (grid, viewport) = overview();
    let mut navigation = Navigation::default();
    navigation.focus_gained(&grid, &viewport);
    // 24,000 is a beat start, so every row has a tick there.
    press(&mut navigation, &[Key::Right, Key::Right], &grid, &viewport);
    assert_eq!(focus_at(&navigation, &grid), Some((0, 24_000)));
    press(
        &mut navigation,
        &[Key::Down, Key::Down, Key::Down],
        &grid,
        &viewport,
    );
    assert_eq!(focus_at(&navigation, &grid), Some((3, 24_000)));
    press(&mut navigation, &[Key::Up], &grid, &viewport);
    assert_eq!(focus_at(&navigation, &grid), Some((2, 24_000)));
}

#[test]
fn navigation_up_and_down_land_on_the_first_visible_tick_when_the_position_is_missing() {
    let (grid, viewport) = overview();
    let mut navigation = Navigation::default();
    navigation.focus_gained(&grid, &viewport);
    press(&mut navigation, &[Key::Right], &grid, &viewport);
    assert_eq!(focus_at(&navigation, &grid), Some((0, 12_000)));
    // The 1/3 row has no tick at 12,000.
    press(&mut navigation, &[Key::Down], &grid, &viewport);
    assert_eq!(focus_at(&navigation, &grid), Some((1, 0)));
}

#[test]
fn navigation_the_keyboard_walk_selects_frames_4800_then_4000() {
    // W11 step 5: from a fresh start at the first-beat close-up.
    let (grid, viewport) = close_up();
    let mut navigation = Navigation::default();
    navigation.focus_gained(&grid, &viewport);
    press(
        &mut navigation,
        &[Key::Down, Key::Down, Key::Down],
        &grid,
        &viewport,
    );
    assert_eq!(
        focus_at(&navigation, &grid),
        Some((3, 0)),
        "1/5 row, frame 0"
    );
    press(&mut navigation, &[Key::Right], &grid, &viewport);
    assert_eq!(focus_at(&navigation, &grid), Some((3, 4_800)));
    press(&mut navigation, &[Key::Enter], &grid, &viewport);
    assert_eq!(selected_frame(&navigation, &grid), Some(4_800));
    assert_eq!(
        navigation.selection().map(|s| s.divisions.clone()),
        Some(vec![5])
    );

    // Down: 4,800 is not on the 1/6 row, so its first visible tick; Right to 4,000.
    press(&mut navigation, &[Key::Down], &grid, &viewport);
    assert_eq!(focus_at(&navigation, &grid), Some((4, 0)));
    assert_eq!(
        selected_frame(&navigation, &grid),
        Some(4_800),
        "moving never selects"
    );
    press(&mut navigation, &[Key::Right, Key::Enter], &grid, &viewport);
    assert_eq!(
        selected_frame(&navigation, &grid),
        Some(4_000),
        "replaces the selection"
    );
    assert_eq!(
        focus_at(&navigation, &grid),
        Some((4, 4_000)),
        "the focus stays on the tick"
    );
}

#[test]
fn navigation_enter_selects_the_shared_position_once_with_every_division() {
    let (grid, viewport) = overview();
    let mut navigation = Navigation::default();
    navigation.focus_gained(&grid, &viewport);
    press(&mut navigation, &[Key::Right, Key::Enter], &grid, &viewport);
    assert_eq!(selected_frame(&navigation, &grid), Some(12_000));
    assert_eq!(
        navigation
            .selection()
            .map(|selection| selection.divisions.clone()),
        Some(vec![2, 4, 6])
    );
}

#[test]
fn navigation_a_click_selects_the_nearest_tick_of_the_row_and_moves_the_focus() {
    let (grid, viewport) = close_up();
    let mut navigation = Navigation::default();
    // 1/6 row (index 4): frame 4,000 is at 86.67 px.
    let hit = navigation.click(Some(4), 90.0, TRACK, &grid, &viewport);
    assert!(hit.is_some());
    assert_eq!(selected_frame(&navigation, &grid), Some(4_000));
    assert_eq!(focus_at(&navigation, &grid), Some((4, 4_000)));
    assert!(
        navigation.timeline_has_focus(),
        "the click gives the timeline focus"
    );
    // 1/5 row (index 3): frame 4,800 is at 104 px. The selections are independent.
    navigation.click(Some(3), 104.0, TRACK, &grid, &viewport);
    assert_eq!(selected_frame(&navigation, &grid), Some(4_800));
    assert_eq!(focus_at(&navigation, &grid), Some((3, 4_800)));
}

#[test]
fn navigation_click_then_keyboard_follows_the_mockup_walk() {
    // S20: click 4,000; Up lands on frame 0 of the 1/5 row; Right to 4,800; Enter.
    let (grid, viewport) = close_up();
    let mut navigation = Navigation::default();
    navigation.click(Some(4), 86.0, TRACK, &grid, &viewport);
    assert_eq!(selected_frame(&navigation, &grid), Some(4_000));
    press(&mut navigation, &[Key::Up], &grid, &viewport);
    assert_eq!(focus_at(&navigation, &grid), Some((3, 0)));
    press(&mut navigation, &[Key::Right, Key::Enter], &grid, &viewport);
    assert_eq!(selected_frame(&navigation, &grid), Some(4_800));
}

#[test]
fn navigation_a_click_only_counts_within_eight_pixels() {
    assert!((CLICK_TOLERANCE_PX - 8.0).abs() < f64::EPSILON);
    let (grid, viewport) = close_up();
    let mut navigation = Navigation::default();
    navigation.click(Some(3), 104.0, TRACK, &grid, &viewport);
    assert_eq!(selected_frame(&navigation, &grid), Some(4_800));

    // 111.5 is 7.5 px from the 1/5 tick at 4,800 (104 px): a hit.
    navigation.click(Some(4), 86.0, TRACK, &grid, &viewport);
    assert_eq!(selected_frame(&navigation, &grid), Some(4_000));
    assert!(
        navigation
            .click(Some(3), 111.5, TRACK, &grid, &viewport)
            .is_some()
    );
    assert_eq!(selected_frame(&navigation, &grid), Some(4_800));

    // 112.5 is 8.5 px away, and 300 px is far from every tick: nothing changes (S13).
    navigation.click(Some(4), 86.0, TRACK, &grid, &viewport);
    assert!(
        navigation
            .click(Some(3), 112.5, TRACK, &grid, &viewport)
            .is_none()
    );
    assert!(
        navigation
            .click(Some(4), 300.0, TRACK, &grid, &viewport)
            .is_none()
    );
    assert_eq!(selected_frame(&navigation, &grid), Some(4_000));
    assert_eq!(focus_at(&navigation, &grid), Some((4, 4_000)));
}

#[test]
fn navigation_a_click_equally_near_two_ticks_takes_the_earlier_one() {
    let (grid, viewport) = close_up();
    let mut navigation = Navigation::default();
    // In a 60 px track the 1/6 ticks at 4,000 and 8,000 are at 10 px and 20 px.
    navigation.click(Some(4), 15.0, 60.0, &grid, &viewport);
    assert_eq!(selected_frame(&navigation, &grid), Some(4_000));
}

#[test]
fn navigation_a_click_off_every_row_selects_nothing_but_the_timeline_takes_focus() {
    let (grid, viewport) = close_up();
    let mut navigation = Navigation::default();
    assert!(
        navigation
            .click(None, 50.0, TRACK, &grid, &viewport)
            .is_none()
    );
    assert_eq!(navigation.selection(), None);
    assert!(navigation.timeline_has_focus());
    assert_eq!(
        focus_at(&navigation, &grid),
        Some((0, 0)),
        "the gain rule applies"
    );
}

#[test]
fn navigation_zoom_keeps_a_visible_focus_and_moves_a_hidden_one_to_the_first_visible_tick() {
    let (grid, mut viewport) = overview();
    let mut navigation = Navigation::default();
    navigation.focus_gained(&grid, &viewport);
    press(
        &mut navigation,
        &[Key::Down, Key::Down, Key::Down, Key::Right],
        &grid,
        &viewport,
    );
    assert_eq!(focus_at(&navigation, &grid), Some((3, 4_800)));
    for _ in 0..3 {
        viewport.zoom_in();
        navigation.zoomed(&grid, &viewport);
    }
    assert_eq!(
        focus_at(&navigation, &grid),
        Some((3, 4_800)),
        "still visible"
    );

    // A focus at 48,000 is hidden by the close-up and moves to frame 0 of its row.
    viewport.fit_range();
    navigation.zoomed(&grid, &viewport);
    press(
        &mut navigation,
        &[Key::Up, Key::Up, Key::Up],
        &grid,
        &viewport,
    );
    for _ in 0..4 {
        press(&mut navigation, &[Key::Right], &grid, &viewport);
    }
    assert_eq!(focus_at(&navigation, &grid), Some((0, 48_000)));
    for _ in 0..3 {
        viewport.zoom_in();
    }
    navigation.zoomed(&grid, &viewport);
    assert_eq!(focus_at(&navigation, &grid), Some((0, 0)));
}

#[test]
fn navigation_the_selection_survives_zoom_even_when_it_is_out_of_view() {
    let (grid, mut viewport) = overview();
    let mut navigation = Navigation::default();
    navigation.focus_gained(&grid, &viewport);
    press(
        &mut navigation,
        &[Key::Right, Key::Right, Key::Enter],
        &grid,
        &viewport,
    );
    assert_eq!(selected_frame(&navigation, &grid), Some(24_000));
    for _ in 0..3 {
        viewport.zoom_in();
        navigation.zoomed(&grid, &viewport);
    }
    assert!(
        !viewport.contains(&Ratio::from_int(24_000)),
        "S12: out of view"
    );
    assert_eq!(selected_frame(&navigation, &grid), Some(24_000));
}

#[test]
fn navigation_losing_browser_focus_keeps_the_stored_focus_and_the_selection() {
    let (grid, viewport) = overview();
    let mut navigation = Navigation::default();
    navigation.focus_gained(&grid, &viewport);
    press(&mut navigation, &[Key::Right, Key::Enter], &grid, &viewport);
    navigation.focus_lost();
    assert!(!navigation.timeline_has_focus());
    assert_eq!(focus_at(&navigation, &grid), Some((0, 12_000)));
    assert_eq!(selected_frame(&navigation, &grid), Some(12_000));
    navigation.focus_gained(&grid, &viewport);
    assert_eq!(
        focus_at(&navigation, &grid),
        Some((0, 12_000)),
        "kept when visible"
    );
}

#[test]
fn navigation_regaining_focus_moves_a_hidden_stored_focus_to_the_first_visible_tick_of_its_row() {
    let (grid, mut viewport) = overview();
    let mut navigation = Navigation::default();
    navigation.focus_gained(&grid, &viewport);
    press(&mut navigation, &[Key::Right, Key::Right], &grid, &viewport);
    navigation.focus_lost();
    for _ in 0..3 {
        viewport.zoom_in();
    }
    // Zoom happened while the timeline was not focused; the gain rule applies.
    navigation.focus_gained(&grid, &viewport);
    assert_eq!(focus_at(&navigation, &grid), Some((0, 0)));
}

#[test]
fn navigation_a_reset_clears_selection_and_focus_without_moving_browser_focus() {
    let (grid, viewport) = overview();

    // The timeline holds the browser focus: the tick focus goes straight back
    // to frame 0 on the first row, and the browser focus stays.
    let mut focused = Navigation::default();
    focused.focus_gained(&grid, &viewport);
    press(&mut focused, &[Key::Right, Key::Enter], &grid, &viewport);
    focused.reset(&grid, &viewport);
    assert_eq!(focused.selection(), None);
    assert_eq!(focus_at(&focused, &grid), Some((0, 0)));
    assert!(focused.timeline_has_focus());

    // Focus is elsewhere (S21): no tick focus until the timeline next gains it.
    let mut elsewhere = Navigation::default();
    elsewhere.focus_gained(&grid, &viewport);
    press(&mut elsewhere, &[Key::Right, Key::Enter], &grid, &viewport);
    elsewhere.focus_lost();
    elsewhere.reset(&grid, &viewport);
    assert_eq!(elsewhere.selection(), None);
    assert_eq!(elsewhere.focus(), None);
    assert!(!elsewhere.timeline_has_focus());
    elsewhere.focus_gained(&grid, &viewport);
    assert_eq!(focus_at(&elsewhere, &grid), Some((0, 0)));
}
