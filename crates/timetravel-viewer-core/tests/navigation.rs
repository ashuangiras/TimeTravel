//! The keys, the focus and its snapshot, the landing rules, Up and Down, and the
//! clicks and the hover of `Navigation` (FD K1 to K4, F1 to F7, N5, P1, H1, H2;
//! scenarios 1 to 7, 21, 22, 31 to 35, 40, 41, 43, 46; AC7.1.1, AC7.3.7, AC7.4.1,
//! AC7.4.2; NFR10.3, NFR10.5).
//!
//! U1's key and click tests are kept here with the **same assertions**, moved to
//! the new API (the focus is a stop identified by its row's division, not an
//! index; the key handler takes a press and a mutable view). **Three of U1's
//! expectations belong to the interim port and the design changes them**; each is
//! marked "CHANGED" below with the rule that says so:
//! `navigation_at_the_close_up_right_reaches_the_tick_at_24000_and_reveals_it`
//! (FD "Existing behaviour that changes": Left and Right move over every loaded
//! stop and reveal it), `navigation_zoom_keeps_the_focus_on_its_stop_even_when_it_is_hidden`
//! (F3, F4) and `navigation_regaining_focus_by_the_keyboard_reveals_a_hidden_stored_focus`
//! (F6, A3). Bolt 6, Step 4: written before the behaviour; against the stub these
//! fail.

mod common;

use common::stub_model::{
    StubModel, focus_line, focus_stop, focus_tick, press, press_times, tick_hit,
};
use common::{TileModel, frac, frames, two_bar_model};
use timetravel_viewer_core::{
    CLICK_TOLERANCE_PX, Event, FocusMark, FocusSource, Hit, Key, KeyPress, Navigation, Ratio,
    ReadModel, Viewport, handled_key,
};

const TRACK: f64 = 520.0;

/// The two-bar fixture loaded as one tile (the `grid` of these tests is the read
/// model over it) and shown whole.
fn overview() -> (TileModel, Viewport) {
    two_bar_model()
}

fn close_up() -> (TileModel, Viewport) {
    let (grid, mut viewport) = overview();
    for _ in 0..3 {
        viewport.zoom_in();
    }
    (grid, viewport)
}

/// The row (an index into the row list) and frame the focus rests on.
fn focus_at(navigation: &Navigation, grid: &TileModel) -> Option<(usize, i128)> {
    let (division, frame) = focus_tick(navigation, grid)?;
    Some((grid.rows.iter().position(|&row| row == division)?, frame))
}

fn selected_frame(navigation: &Navigation, grid: &TileModel) -> Option<i128> {
    let selection = navigation.selection()?;
    Some(grid.tick(&selection.position)?.time().floor())
}

fn press_keys(navigation: &mut Navigation, keys: &[Key], grid: &TileModel, view: &mut Viewport) {
    for &key in keys {
        assert!(press(navigation, key, grid, view), "{key:?} is handled");
    }
}

fn gained(navigation: &mut Navigation, grid: &dyn ReadModel, view: &mut Viewport) {
    navigation.focus_gained(FocusSource::Keyboard, grid, view);
}

// ======================================================================================
// U1's tests, kept (same assertions) on the new API
// ======================================================================================

#[test]
fn navigation_the_timeline_gaining_focus_with_none_stored_lands_on_frame_0_of_the_first_row() {
    let (grid, mut viewport) = overview();
    let mut navigation = Navigation::default();
    assert!(navigation.focus().is_none());
    gained(&mut navigation, &grid, &mut viewport);
    assert!(navigation.timeline_has_focus());
    assert_eq!(focus_at(&navigation, &grid), Some((0, 0)));
    assert!(navigation.selection().is_none(), "focus never selects");
    assert_eq!(navigation.landings(), 1, "the focus line is announced once");
}

#[test]
fn navigation_left_and_right_move_along_the_row_and_stop_at_the_ends() {
    let (grid, mut viewport) = overview();
    let mut navigation = Navigation::default();
    gained(&mut navigation, &grid, &mut viewport);
    press_keys(&mut navigation, &[Key::Left], &grid, &mut viewport);
    assert_eq!(
        focus_at(&navigation, &grid),
        Some((0, 0)),
        "stops at the start"
    );
    press_keys(
        &mut navigation,
        &[Key::Right, Key::Right],
        &grid,
        &mut viewport,
    );
    assert_eq!(focus_at(&navigation, &grid), Some((0, 24_000)));
    for _ in 0..40 {
        press_keys(&mut navigation, &[Key::Right], &grid, &mut viewport);
    }
    assert_eq!(
        focus_at(&navigation, &grid),
        Some((0, 180_000)),
        "stops at the last 1/2 tick"
    );
    press_keys(&mut navigation, &[Key::Left], &grid, &mut viewport);
    assert_eq!(focus_at(&navigation, &grid), Some((0, 168_000)));
}

#[test]
fn navigation_at_the_close_up_right_reaches_the_tick_at_24000_and_reveals_it() {
    // CHANGED (FD "Existing U1 and U5 behaviour that changes"): U1's interim port
    // stopped at 12,000 because 24,000 lies outside the view [0, 24,000) (S22);
    // Left and Right now move over every loaded stop of the row and reveal the
    // destination (N1, N4). The tick goes to the right band edge: m = 480, so the
    // origin becomes 480.
    let (grid, mut viewport) = close_up();
    let mut navigation = Navigation::default();
    gained(&mut navigation, &grid, &mut viewport);
    press_keys(&mut navigation, &[Key::Right], &grid, &mut viewport);
    assert_eq!(
        focus_at(&navigation, &grid),
        Some((0, 12_000)),
        "S22: still in view"
    );
    assert_eq!(
        *viewport.origin(),
        frames(0),
        "no pan while the tick is in the band"
    );
    press_keys(&mut navigation, &[Key::Right], &grid, &mut viewport);
    assert_eq!(focus_at(&navigation, &grid), Some((0, 24_000)));
    assert_eq!(*viewport.origin(), frames(480));
    assert_eq!(
        *viewport.visible_span(),
        frames(24_000),
        "a reveal changes no zoom"
    );
}

#[test]
fn navigation_up_and_down_do_not_wrap() {
    let (grid, mut viewport) = overview();
    let mut navigation = Navigation::default();
    gained(&mut navigation, &grid, &mut viewport);
    press_keys(&mut navigation, &[Key::Up], &grid, &mut viewport);
    assert_eq!(focus_at(&navigation, &grid), Some((0, 0)));
    press_keys(&mut navigation, &[Key::Down; 9], &grid, &mut viewport);
    assert_eq!(
        focus_at(&navigation, &grid),
        Some((4, 0)),
        "stops on the 1/6 row"
    );
}

#[test]
fn navigation_up_and_down_keep_the_exact_position_when_the_next_row_has_it() {
    let (grid, mut viewport) = overview();
    let mut navigation = Navigation::default();
    gained(&mut navigation, &grid, &mut viewport);
    // 24,000 is a beat start, so every row has a tick there.
    press_keys(
        &mut navigation,
        &[Key::Right, Key::Right],
        &grid,
        &mut viewport,
    );
    assert_eq!(focus_at(&navigation, &grid), Some((0, 24_000)));
    press_keys(
        &mut navigation,
        &[Key::Down, Key::Down, Key::Down],
        &grid,
        &mut viewport,
    );
    assert_eq!(focus_at(&navigation, &grid), Some((3, 24_000)));
    press_keys(&mut navigation, &[Key::Up], &grid, &mut viewport);
    assert_eq!(focus_at(&navigation, &grid), Some((2, 24_000)));
}

#[test]
fn navigation_up_and_down_land_on_the_first_visible_tick_when_the_position_is_missing() {
    let (grid, mut viewport) = overview();
    let mut navigation = Navigation::default();
    gained(&mut navigation, &grid, &mut viewport);
    press_keys(&mut navigation, &[Key::Right], &grid, &mut viewport);
    assert_eq!(focus_at(&navigation, &grid), Some((0, 12_000)));
    // The 1/3 row has no tick at 12,000.
    press_keys(&mut navigation, &[Key::Down], &grid, &mut viewport);
    assert_eq!(focus_at(&navigation, &grid), Some((1, 0)));
}

#[test]
fn navigation_the_keyboard_walk_selects_frames_4800_then_4000() {
    // W11 step 5: from a fresh start at the first-beat close-up.
    let (grid, mut viewport) = close_up();
    let mut navigation = Navigation::default();
    gained(&mut navigation, &grid, &mut viewport);
    press_keys(
        &mut navigation,
        &[Key::Down, Key::Down, Key::Down],
        &grid,
        &mut viewport,
    );
    assert_eq!(
        focus_at(&navigation, &grid),
        Some((3, 0)),
        "1/5 row, frame 0"
    );
    press_keys(&mut navigation, &[Key::Right], &grid, &mut viewport);
    assert_eq!(focus_at(&navigation, &grid), Some((3, 4_800)));
    press_keys(&mut navigation, &[Key::Enter], &grid, &mut viewport);
    assert_eq!(selected_frame(&navigation, &grid), Some(4_800));
    assert_eq!(
        navigation.selection().map(|s| s.shared_by.clone()),
        Some(vec![5])
    );

    // Down: 4,800 is not on the 1/6 row, so its first visible tick; Right to 4,000.
    press_keys(&mut navigation, &[Key::Down], &grid, &mut viewport);
    assert_eq!(focus_at(&navigation, &grid), Some((4, 0)));
    assert_eq!(
        selected_frame(&navigation, &grid),
        Some(4_800),
        "moving never selects"
    );
    press_keys(
        &mut navigation,
        &[Key::Right, Key::Enter],
        &grid,
        &mut viewport,
    );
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
    let (grid, mut viewport) = overview();
    let mut navigation = Navigation::default();
    gained(&mut navigation, &grid, &mut viewport);
    press_keys(
        &mut navigation,
        &[Key::Right, Key::Enter],
        &grid,
        &mut viewport,
    );
    assert_eq!(selected_frame(&navigation, &grid), Some(12_000));
    assert_eq!(
        navigation
            .selection()
            .map(|selection| selection.shared_by.clone()),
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
    let (grid, mut viewport) = close_up();
    let mut navigation = Navigation::default();
    navigation.click(Some(4), 86.0, TRACK, &grid, &viewport);
    assert_eq!(selected_frame(&navigation, &grid), Some(4_000));
    press_keys(&mut navigation, &[Key::Up], &grid, &mut viewport);
    assert_eq!(focus_at(&navigation, &grid), Some((3, 0)));
    press_keys(
        &mut navigation,
        &[Key::Right, Key::Enter],
        &grid,
        &mut viewport,
    );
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
    assert!(navigation.selection().is_none());
    assert!(navigation.timeline_has_focus());
    assert_eq!(
        focus_at(&navigation, &grid),
        Some((0, 0)),
        "the gain rule applies"
    );
}

#[test]
fn navigation_zoom_keeps_the_focus_on_its_stop_even_when_it_is_hidden() {
    // CHANGED (F3, F4): U1's interim port moved a hidden focus to the first
    // visible tick of its row after a zoom (frame 0 here). The focus is now kept
    // with its snapshot; nothing is drawn while it is out of view.
    let (grid, mut viewport) = overview();
    let mut navigation = Navigation::default();
    gained(&mut navigation, &grid, &mut viewport);
    press_keys(
        &mut navigation,
        &[Key::Down, Key::Down, Key::Down, Key::Right],
        &grid,
        &mut viewport,
    );
    assert_eq!(focus_at(&navigation, &grid), Some((3, 4_800)));
    for _ in 0..3 {
        viewport.zoom_in();
    }
    assert_eq!(
        focus_at(&navigation, &grid),
        Some((3, 4_800)),
        "still visible"
    );

    // A focus at 48,000 is hidden by the close-up; it stays where it is.
    viewport.fit_range();
    press_keys(
        &mut navigation,
        &[Key::Up, Key::Up, Key::Up],
        &grid,
        &mut viewport,
    );
    for _ in 0..4 {
        press_keys(&mut navigation, &[Key::Right], &grid, &mut viewport);
    }
    assert_eq!(focus_at(&navigation, &grid), Some((0, 48_000)));
    let landings = navigation.landings();
    for _ in 0..3 {
        viewport.zoom_in();
    }
    assert!(!viewport.contains(&frames(48_000)));
    assert_eq!(focus_at(&navigation, &grid), Some((0, 48_000)));
    assert_eq!(navigation.landings(), landings, "nothing is announced");
}

#[test]
fn navigation_the_selection_survives_zoom_even_when_it_is_out_of_view() {
    let (grid, mut viewport) = overview();
    let mut navigation = Navigation::default();
    gained(&mut navigation, &grid, &mut viewport);
    press_keys(
        &mut navigation,
        &[Key::Right, Key::Right, Key::Enter],
        &grid,
        &mut viewport,
    );
    assert_eq!(selected_frame(&navigation, &grid), Some(24_000));
    for _ in 0..3 {
        viewport.zoom_in();
    }
    assert!(
        !viewport.contains(&Ratio::from_int(24_000)),
        "S12: out of view"
    );
    assert_eq!(selected_frame(&navigation, &grid), Some(24_000));
}

#[test]
fn navigation_losing_browser_focus_keeps_the_stored_focus_and_the_selection() {
    let (grid, mut viewport) = overview();
    let mut navigation = Navigation::default();
    gained(&mut navigation, &grid, &mut viewport);
    press_keys(
        &mut navigation,
        &[Key::Right, Key::Enter],
        &grid,
        &mut viewport,
    );
    navigation.focus_lost();
    assert!(!navigation.timeline_has_focus());
    assert_eq!(focus_at(&navigation, &grid), Some((0, 12_000)));
    assert_eq!(selected_frame(&navigation, &grid), Some(12_000));
    gained(&mut navigation, &grid, &mut viewport);
    assert_eq!(
        focus_at(&navigation, &grid),
        Some((0, 12_000)),
        "kept when visible"
    );
}

#[test]
fn navigation_regaining_focus_by_the_keyboard_reveals_a_hidden_stored_focus() {
    // CHANGED (F6, A3, scenario 33): U1's interim port moved a hidden stored focus
    // to the first visible tick of its row. A keyboard entry now reveals the
    // stored stop (24,000 to the right band edge, m = 480: origin 480); a pointer
    // entry leaves the view alone (scenario 33b).
    let (grid, mut viewport) = overview();
    let mut navigation = Navigation::default();
    gained(&mut navigation, &grid, &mut viewport);
    press_keys(
        &mut navigation,
        &[Key::Right, Key::Right],
        &grid,
        &mut viewport,
    );
    navigation.focus_lost();
    for _ in 0..3 {
        viewport.zoom_in();
    }
    let by_pointer = (navigation.clone(), viewport.clone());
    let (mut pointed, mut pointer_view) = by_pointer;
    pointed.focus_gained(FocusSource::Pointer, &grid, &mut pointer_view);
    assert_eq!(focus_at(&pointed, &grid), Some((0, 24_000)));
    assert_eq!(
        *pointer_view.origin(),
        frames(0),
        "no view change for a pointer entry"
    );

    let landings = navigation.landings();
    gained(&mut navigation, &grid, &mut viewport);
    assert_eq!(focus_at(&navigation, &grid), Some((0, 24_000)));
    assert_eq!(*viewport.origin(), frames(480), "revealed: one view change");
    assert!(viewport.contains(&frames(24_000)));
    assert_eq!(
        navigation.landings(),
        landings,
        "the same stop: no new landing"
    );
}

#[test]
fn navigation_a_changed_update_clears_selection_and_focus_without_moving_browser_focus() {
    let (grid, mut viewport) = overview();
    let changed = Event::SettingsApplied { changed: true };

    // The timeline holds the browser focus: the focus goes straight back to
    // frame 0 on the first row, and the browser focus stays.
    let mut focused = Navigation::default();
    gained(&mut focused, &grid, &mut viewport);
    press_keys(
        &mut focused,
        &[Key::Right, Key::Enter],
        &grid,
        &mut viewport,
    );
    focused.on_event(&changed, &grid, &viewport);
    assert!(focused.selection().is_none());
    assert_eq!(focus_at(&focused, &grid), Some((0, 0)));
    assert!(focused.timeline_has_focus());

    // Focus is elsewhere (S21): no focus until the timeline next gains it.
    let mut elsewhere = Navigation::default();
    gained(&mut elsewhere, &grid, &mut viewport);
    press_keys(
        &mut elsewhere,
        &[Key::Right, Key::Enter],
        &grid,
        &mut viewport,
    );
    elsewhere.focus_lost();
    elsewhere.on_event(&changed, &grid, &viewport);
    assert!(elsewhere.selection().is_none());
    assert!(elsewhere.focus().is_none());
    assert!(!elsewhere.timeline_has_focus());
    gained(&mut elsewhere, &grid, &mut viewport);
    assert_eq!(focus_at(&elsewhere, &grid), Some((0, 0)));
}

// ======================================================================================
// K1 to K4: the keys
// ======================================================================================

fn handled(key: &str, shift: bool) -> Option<Key> {
    let press = KeyPress {
        shift,
        ..KeyPress::new(key)
    };
    handled_key(&press)
}

#[test]
fn keys_k1_the_table_handles_exactly_the_documented_keys() {
    assert_eq!(handled("ArrowLeft", false), Some(Key::Left));
    assert_eq!(handled("ArrowRight", false), Some(Key::Right));
    assert_eq!(handled("ArrowUp", false), Some(Key::Up));
    assert_eq!(handled("ArrowDown", false), Some(Key::Down));
    assert_eq!(handled("Enter", false), Some(Key::Enter));
    assert_eq!(handled("Home", false), Some(Key::Home));
    assert_eq!(handled("End", false), Some(Key::End));
    // Shift+Left and Shift+Right are the pan keys.
    assert_eq!(handled("ArrowLeft", true), Some(Key::PanEarlier));
    assert_eq!(handled("ArrowRight", true), Some(Key::PanLater));
}

#[test]
fn keys_k1_plus_minus_and_zero_include_equals_and_the_keypad_whatever_shift_does() {
    // The unshifted `+` key is `=`; the keypad keys report the same `key` values
    // as the main row (`+`, `-`, `0`).
    for shift in [false, true] {
        assert_eq!(handled("+", shift), Some(Key::ZoomIn), "shift {shift}");
        assert_eq!(handled("=", shift), Some(Key::ZoomIn), "shift {shift}");
        assert_eq!(handled("-", shift), Some(Key::ZoomOut), "shift {shift}");
        assert_eq!(handled("0", shift), Some(Key::Fit), "shift {shift}");
    }
}

#[test]
fn keys_k1_shift_with_up_down_enter_home_or_end_is_not_handled() {
    for key in ["ArrowUp", "ArrowDown", "Enter", "Home", "End"] {
        assert_eq!(handled(key, true), None, "Shift+{key}");
    }
}

#[test]
fn keys_k1_ctrl_meta_and_alt_are_never_handled_so_the_browsers_own_zoom_keeps_working() {
    let every_handled = [
        "ArrowLeft",
        "ArrowRight",
        "ArrowUp",
        "ArrowDown",
        "Enter",
        "Home",
        "End",
        "+",
        "=",
        "-",
        "0",
    ];
    for key in every_handled {
        for press in [
            KeyPress::new(key).with_ctrl(),
            KeyPress::new(key).with_meta(),
            KeyPress::new(key).with_alt(),
            KeyPress::new(key).with_shift().with_ctrl(),
        ] {
            assert_eq!(handled_key(&press), None, "{press:?}");
        }
    }
}

#[test]
fn keys_k1_a_composition_key_and_every_other_key_are_not_handled() {
    assert_eq!(
        handled_key(&KeyPress::new("ArrowLeft").while_composing()),
        None
    );
    assert_eq!(handled_key(&KeyPress::new("Enter").while_composing()), None);
    for key in [
        "",
        "a",
        " ",
        "Tab",
        "Escape",
        "Backspace",
        "Delete",
        "PageUp",
        "PageDown",
        "F5",
        "Shift",
        "Control",
        "Alt",
        "Meta",
        "Process",
        "Dead",
        "_",
        "Left",
        "Right",
        "Up",
        "Down",
        "ArrowLeft ",
        "arrowleft",
        "1",
        "00",
        "++",
    ] {
        assert_eq!(handled(key, false), None, "{key:?}");
        assert_eq!(handled(key, true), None, "Shift+{key:?}");
    }
    // A repeat of a handled key is handled: each repeat is a new press.
    assert_eq!(
        handled_key(&KeyPress::of(Key::Right).repeated()),
        Some(Key::Right)
    );
}

#[test]
fn keys_scenario_5_an_unhandled_press_changes_nothing_and_reports_not_handled() {
    let mut model = StubModel::two_bars();
    let mut view = model.view(frames(0), frames(24_000));
    let mut navigation = Navigation::default();
    gained(&mut navigation, &model, &mut view);
    press_times(&mut navigation, Key::Right, 1, &model, &mut view);
    let before = (navigation.clone(), view.clone());
    for press in [
        KeyPress::new("+").with_ctrl(),
        KeyPress::new("0").with_meta(),
        KeyPress::new("ArrowLeft").with_alt(),
        KeyPress::new("a"),
    ] {
        assert!(!navigation.key(&press, &model, &mut view), "{press:?}");
    }
    assert_eq!(
        (navigation, view),
        before,
        "the view, the focus and the counters"
    );
}

#[test]
fn keys_k2_a_key_is_not_handled_while_the_timeline_does_not_hold_the_browser_focus() {
    let model = StubModel::two_bars();
    let mut view = model.fit_view();
    let mut navigation = Navigation::default();
    assert!(!press(&mut navigation, Key::Right, &model, &mut view));
    assert!(!press(&mut navigation, Key::ZoomIn, &model, &mut view));
    assert_eq!(view, model.fit_view());
    assert!(navigation.focus().is_none());
    gained(&mut navigation, &model, &mut view);
    navigation.focus_lost();
    assert!(
        !press(&mut navigation, Key::Right, &model, &mut view),
        "after a blur too"
    );
}

#[test]
fn keys_every_handled_key_is_a_navigation_action_even_one_that_changes_nothing() {
    let model = StubModel::two_bars();
    let mut view = model.fit_view();
    let mut navigation = Navigation::default();
    gained(&mut navigation, &model, &mut view);
    let start = navigation.action();
    assert!(
        press(&mut navigation, Key::Left, &model, &mut view),
        "no neighbour: a no-op"
    );
    assert_eq!(navigation.action(), start + 1);
    assert!(
        press(&mut navigation, Key::PanLater, &model, &mut view),
        "nothing to pan at Fit"
    );
    assert_eq!(navigation.action(), start + 2);
    assert!(!navigation.key(&KeyPress::new("a"), &model, &mut view));
    assert_eq!(
        navigation.action(),
        start + 2,
        "an unhandled key is no action"
    );
}

#[test]
fn keys_k3_enter_on_the_skip_link_lands_the_first_tick_and_announces_it_once_scenario_1() {
    let model = StubModel::two_bars();
    let mut view = model.fit_view();
    let mut navigation = Navigation::default();
    navigation.skip_to_timeline(&model, &mut view);
    assert!(navigation.timeline_has_focus());
    assert_eq!(focus_tick(&navigation, &model), Some((2, 0)));
    assert_eq!(navigation.landings(), 1);
    assert_eq!(
        focus_line(&navigation, &model),
        "Keyboard focus: 1/2 beat tick, frame 0 (press Enter to select it)"
    );
    assert!(navigation.selection().is_none());
}

// ======================================================================================
// F1 to F7: the focus
// ======================================================================================

#[test]
fn focus_f1_a_stop_is_identified_by_its_rows_division_so_a_row_change_never_shifts_it() {
    let mut model = StubModel::two_bars();
    let mut view = model.fit_view();
    let mut navigation = Navigation::default();
    gained(&mut navigation, &model, &mut view);
    press_times(&mut navigation, Key::Down, 2, &model, &mut view);
    assert_eq!(focus_tick(&navigation, &model), Some((4, 0)));
    // Rows 2 and 3 are removed: 1/4 is now the first row of the list.
    for division in [2, 3] {
        model.rows.retain(|&row| row != division);
        let event = Event::RowsRemoved {
            division,
            remaining: model.rows.clone(),
        };
        navigation.on_event(&event, &model, &view);
        assert_eq!(
            focus_tick(&navigation, &model),
            Some((4, 0)),
            "after removing 1/{division}"
        );
    }
    assert_eq!(model.rows, [4, 5, 6]);
}

#[test]
fn focus_f3_the_snapshot_keeps_the_stop_when_its_tile_is_evicted_and_announces_nothing() {
    // Scenarios 21, 22, 42: the focus on a tick in bar 500; the tile that held it
    // is evicted (other tiles load); nothing changes.
    let mut model = StubModel::thousand_bars(442, 119);
    let mut view = model.view(frames(499 * 96_000), frames(192_000));
    let mut navigation = Navigation::default();
    gained(&mut navigation, &model, &mut view);
    assert_eq!(focus_tick(&navigation, &model), Some((2, 499 * 96_000)));
    let focus = navigation.focus().cloned().expect("a focus");
    let line = focus_line(&navigation, &model);
    let landings = navigation.landings();
    // The tile is evicted and a faraway tile is loaded instead.
    model.tiles = timetravel_viewer_core::TileStore::new();
    model.load(common::window(1, 119, &[2, 3, 4, 5, 6]));
    assert_eq!(
        navigation.focus(),
        Some(&focus),
        "the focus and its snapshot"
    );
    assert!(
        focus_tick(&navigation, &model).is_none(),
        "the tick is no longer loaded"
    );
    assert_eq!(navigation.landings(), landings, "nothing is announced");
    assert_eq!(
        focus_line(&navigation, &model),
        line,
        "the focus line is unchanged"
    );
    assert_eq!(focus.snapshot.division, 2);
    assert_eq!(focus.snapshot.position, frames(499 * 96_000));
    // Right moves from the exact snapshot position: bar 500 is the first not held.
    assert!(press(&mut navigation, Key::Right, &model, &mut view));
    assert_eq!(
        navigation.pending().map(|pending| pending.target_bar),
        Some(500)
    );
    assert_eq!(navigation.focus(), Some(&focus));
}

#[test]
fn focus_f2_moving_the_focus_never_selects() {
    let model = StubModel::two_bars();
    let mut view = model.fit_view();
    let mut navigation = Navigation::default();
    gained(&mut navigation, &model, &mut view);
    press_times(&mut navigation, Key::Right, 3, &model, &mut view);
    press_times(&mut navigation, Key::Down, 3, &model, &mut view);
    assert!(navigation.selection().is_none());
    assert!(press(&mut navigation, Key::Enter, &model, &mut view));
    assert!(navigation.selection().is_some(), "only Enter selects");
}

#[test]
fn focus_f6_landing_without_a_stored_focus_is_the_first_tick_then_span_then_status() {
    // A tick in view: the first tick of the first row.
    let model = StubModel::two_bars();
    let mut view = model.fit_view();
    let mut navigation = Navigation::default();
    gained(&mut navigation, &model, &mut view);
    assert_eq!(focus_tick(&navigation, &model), Some((2, 0)));

    // No tick in view in any row, but a span: 7/8 with only the 1/1000 row at
    // [0, 225): group 1's span.
    let mut spans_only = StubModel::new(common::Setup::seven_eight(), (1, 1), &[1_000]);
    spans_only.load(common::window(1, 1, &[1_000]));
    let mut view = spans_only.view(frames(0), frames(225));
    let mut navigation = Navigation::default();
    gained(&mut navigation, &spans_only, &mut view);
    assert_eq!(
        focus_stop(&navigation),
        Some(FocusMark::Span {
            division: 1_000,
            bar: 1,
            group: 1
        })
    );

    // Neither a tick nor a span in view: the first row's status stop (scenario 43).
    let mut deep = StubModel::two_bars();
    let mut view = deep.view(frames(1_000), frames(164));
    let mut navigation = Navigation::default();
    gained(&mut navigation, &deep, &mut view);
    assert_eq!(
        focus_stop(&navigation),
        Some(FocusMark::Status { division: 2 })
    );

    // No rows: nothing is focused.
    let mut empty = StubModel::new(common::Setup::standard(), (1, 2), &[]);
    empty.load(common::window(1, 2, &[2]));
    let mut view = empty.fit_view();
    let mut navigation = Navigation::default();
    gained(&mut navigation, &empty, &mut view);
    assert!(navigation.focus().is_none());
    assert!(navigation.timeline_has_focus());
}

#[test]
fn focus_f6_scenario_33_a_keyboard_entry_reveals_an_off_screen_stored_focus_a_pointer_entry_does_not()
 {
    let model = StubModel::two_bars();
    let mut view = model.fit_view();
    let mut navigation = Navigation::default();
    gained(&mut navigation, &model, &mut view);
    press_times(&mut navigation, Key::Right, 6, &model, &mut view); // 72,000
    assert_eq!(focus_tick(&navigation, &model), Some((2, 72_000)));
    navigation.focus_lost();
    view.set_view(frames(120_000), frames(24_000));
    let before = view.clone();

    // Scenario 33b: a press on the canvas: no view change.
    let mut by_pointer = navigation.clone();
    let mut pointer_view = view.clone();
    by_pointer.focus_gained(FocusSource::Pointer, &model, &mut pointer_view);
    assert_eq!(pointer_view, before);
    assert_eq!(focus_tick(&by_pointer, &model), Some((2, 72_000)), "kept");

    // Scenario 33: Tab or the skip link reveals it: 72,000 left of [120,000, ...):
    // it goes to the left band edge, origin + m = 72,000 (m = 480).
    let landings = navigation.landings();
    navigation.focus_gained(FocusSource::Keyboard, &model, &mut view);
    assert_eq!(*view.origin(), frames(71_520));
    assert_eq!(*view.visible_span(), frames(24_000));
    assert_eq!(focus_tick(&navigation, &model), Some((2, 72_000)));
    assert_eq!(
        navigation.landings(),
        landings,
        "the same stop is not a new landing"
    );
}

#[test]
fn focus_f6_the_first_grid_lands_the_focus_of_a_timeline_that_already_holds_the_browser_focus() {
    // BR7.4: no grid yet, the timeline holds the focus; the first successful
    // update lands the focus by F6 step 2 (F7).
    let model = StubModel::two_bars();
    let view = model.fit_view();
    let mut navigation = Navigation::default();
    navigation.hold_focus_without_grid();
    assert!(navigation.timeline_has_focus());
    assert!(navigation.focus().is_none());
    navigation.on_event(&Event::SettingsApplied { changed: true }, &model, &view);
    assert_eq!(focus_tick(&navigation, &model), Some((2, 0)));
    assert_eq!(navigation.landings(), 1);
}

#[test]
fn focus_f5_blur_keeps_focus_snapshot_and_selection() {
    let model = StubModel::two_bars();
    let mut view = model.fit_view();
    let mut navigation = Navigation::default();
    gained(&mut navigation, &model, &mut view);
    press_times(&mut navigation, Key::Right, 1, &model, &mut view);
    assert!(press(&mut navigation, Key::Enter, &model, &mut view));
    let (focus, selection) = (navigation.focus().cloned(), navigation.selection().cloned());
    navigation.focus_lost();
    assert!(!navigation.timeline_has_focus());
    assert_eq!(navigation.focus().cloned(), focus);
    assert_eq!(navigation.selection().cloned(), selection);
}

#[test]
fn focus_f7_scenarios_31_and_32_a_changed_update_resets_and_an_unchanged_one_keeps() {
    let model = StubModel::two_bars();
    let mut view = model.fit_view();
    let mut navigation = Navigation::default();
    gained(&mut navigation, &model, &mut view);
    press_times(&mut navigation, Key::Right, 1, &model, &mut view);
    assert!(press(&mut navigation, Key::Enter, &model, &mut view));
    let before = navigation.clone();
    navigation.on_event(&Event::SettingsApplied { changed: false }, &model, &view);
    assert_eq!(
        navigation.focus(),
        before.focus(),
        "the same settings keep the focus"
    );
    assert_eq!(navigation.selection(), before.selection());
    navigation.on_event(&Event::SettingsApplied { changed: true }, &model, &view);
    assert!(
        navigation.selection().is_none(),
        "the inspector reads 'Nothing selected yet.'"
    );
    assert_eq!(
        focus_tick(&navigation, &model),
        Some((2, 0)),
        "landed on the first tick again"
    );
}

// ======================================================================================
// N5 and P1: Up and Down
// ======================================================================================

#[test]
fn updown_scenario_3_lands_on_the_first_visible_tick_then_on_the_same_exact_position() {
    let model = StubModel::two_bars();
    let mut view = model.fit_view();
    let mut navigation = Navigation::default();
    gained(&mut navigation, &model, &mut view);
    press_times(&mut navigation, Key::Right, 1, &model, &mut view);
    assert_eq!(
        focus_tick(&navigation, &model),
        Some((2, 12_000)),
        "shared by 2, 4 and 6"
    );
    press_times(&mut navigation, Key::Down, 1, &model, &mut view);
    assert_eq!(
        focus_tick(&navigation, &model),
        Some((3, 0)),
        "1/3 steps are 8,000 frames: no 1/3 tick at 12,000, so its first visible tick"
    );
    press_times(&mut navigation, Key::Down, 1, &model, &mut view);
    assert_eq!(
        focus_tick(&navigation, &model),
        Some((4, 0)),
        "the same exact position as the focused tick (the anchor is now 0)"
    );
}

#[test]
fn updown_scenarios_34_and_35_spans_and_a_kept_anchor() {
    // 7/8 grouped 2+2+3 at 1,500 Hz, the view [0, 225): the 1/1000 row has no tick
    // in view, only group 1's span.
    let mut model = StubModel::seven_eight();
    let mut view = model.view(frames(0), frames(225));
    let mut navigation = Navigation::default();
    gained(&mut navigation, &model, &mut view);
    press_times(&mut navigation, Key::Down, 4, &model, &mut view);
    assert_eq!(
        focus_tick(&navigation, &model),
        Some((6, 0)),
        "the 1/6 tick at frame 0"
    );
    // Scenario 35: no tick at frame 0, none in view: the first visible span.
    press_times(&mut navigation, Key::Down, 1, &model, &mut view);
    assert_eq!(
        focus_stop(&navigation),
        Some(FocusMark::Span {
            division: 1_000,
            bar: 1,
            group: 1
        })
    );
    // Scenario 34: Up from the span: the anchor stays the last focused tick (0).
    press_times(&mut navigation, Key::Up, 1, &model, &mut view);
    assert_eq!(focus_tick(&navigation, &model), Some((6, 0)));
}

#[test]
fn updown_scenario_43_a_row_without_a_tick_in_view_has_a_status_stop_and_keeps_the_anchor() {
    let mut model = StubModel::two_bars();
    let mut view = model.view(frames(1_000), frames(164));
    let mut navigation = Navigation::default();
    navigation.skip_to_timeline(&model, &mut view);
    assert_eq!(
        focus_stop(&navigation),
        Some(FocusMark::Status { division: 2 })
    );
    assert_eq!(
        navigation
            .focus()
            .map(|focus| focus.snapshot.anchor.clone()),
        Some(frames(1_082)),
        "the view centre"
    );
    assert_eq!(
        focus_line(&navigation, &model),
        "Keyboard focus: 1/2 beat row. No tick of this row is in view. Press Left or Right to move along the row."
    );
    // Right: the first loaded stop at or after the anchor, revealed by N4.
    press_times(&mut navigation, Key::Right, 1, &model, &mut view);
    assert_eq!(focus_tick(&navigation, &model), Some((2, 12_000)));
    assert_eq!(*view.origin(), frac(295_982, 25), "[11,839.28, 12,003.28)");
    assert_eq!(
        focus_line(&navigation, &model),
        "Keyboard focus: 1/2 beat tick, frame 12,000 (press Enter to select it)"
    );
    // Down: 1/3 has no tick at 12,000 and none in view: its status stop; the
    // anchor stays 12,000.
    press_times(&mut navigation, Key::Down, 1, &model, &mut view);
    assert_eq!(
        focus_stop(&navigation),
        Some(FocusMark::Status { division: 3 })
    );
    assert_eq!(
        navigation
            .focus()
            .map(|focus| focus.snapshot.anchor.clone()),
        Some(frames(12_000))
    );
    assert_eq!(
        focus_line(&navigation, &model),
        "Keyboard focus: 1/3 beat row. No tick of this row is in view. Press Left or Right to move along the row."
    );
    // Down: 1/4 has a tick at 12,000.
    press_times(&mut navigation, Key::Down, 1, &model, &mut view);
    assert_eq!(focus_tick(&navigation, &model), Some((4, 12_000)));
}

#[test]
fn updown_never_move_the_view() {
    let model = StubModel::two_bars();
    let mut view = model.fit_view();
    view.set_view(frames(0), frames(24_000));
    let mut navigation = Navigation::default();
    gained(&mut navigation, &model, &mut view);
    let before = view.clone();
    press_times(&mut navigation, Key::Down, 4, &model, &mut view);
    press_times(&mut navigation, Key::Up, 2, &model, &mut view);
    assert_eq!(view, before);
}

// ======================================================================================
// H1: clicks, and H2: the hover preview
// ======================================================================================

#[test]
fn clicks_scenario_40_a_click_on_a_span_focuses_it_and_keeps_the_selection() {
    let mut model = StubModel::seven_eight();
    let mut view = model.view(frames(0), frames(225));
    let mut navigation = Navigation::default();
    gained(&mut navigation, &model, &mut view);
    assert!(
        press(&mut navigation, Key::Enter, &model, &mut view),
        "selects 1/2 at frame 0"
    );
    let selection = navigation.selection().cloned();
    assert!(selection.is_some());
    let landings = navigation.landings();
    navigation.focus_lost();
    navigation.click_hit(
        &Hit::Span {
            division: 1_000,
            bar: 1,
            group: 1,
        },
        &model,
        &view,
    );
    assert_eq!(
        focus_stop(&navigation),
        Some(FocusMark::Span {
            division: 1_000,
            bar: 1,
            group: 1
        })
    );
    assert_eq!(
        navigation.selection().cloned(),
        selection,
        "the selection is left intact"
    );
    assert!(
        navigation.timeline_has_focus(),
        "the click gives the timeline the focus"
    );
    assert_eq!(navigation.landings(), landings + 1);
    assert_eq!(
        focus_line(&navigation, &model),
        "Keyboard focus: bar 1, beat group 1. 1/1000 beat is unavailable in this beat group: one step is shorter than one frame (3/4 frames a step)."
    );
}

#[test]
fn clicks_scenario_41_a_click_on_a_tick_selects_and_focuses_it_and_invalidates_a_pending_move() {
    let mut model = StubModel::thousand_bars(442, 119);
    let mut view = model.view(frames(53_568_000), frames(192_000));
    let mut navigation = Navigation::default();
    gained(&mut navigation, &model, &mut view);
    press_times(&mut navigation, Key::Right, 15, &model, &mut view);
    assert_eq!(focus_tick(&navigation, &model), Some((2, 53_748_000)));
    assert!(press(&mut navigation, Key::Right, &model, &mut view));
    assert!(navigation.pending().is_some(), "a move waits for bar 561");
    let hit = tick_hit(&model, 2, 53_664_000);
    navigation.click_hit(&hit, &model, &view);
    assert_eq!(focus_tick(&navigation, &model), Some((2, 53_664_000)));
    assert_eq!(
        navigation
            .selection()
            .and_then(|selection| model.tick(&selection.position))
            .map(|tick| tick.time().floor()),
        Some(53_664_000)
    );
    assert!(
        navigation.pending().is_none(),
        "a click is a navigation action"
    );
}

#[test]
fn clicks_scenario_46_a_click_on_a_row_label_focuses_the_row_without_moving_the_view() {
    // A row with a tick in view: N5's landing rule (the tick at the anchor, else
    // the first visible tick).
    let model = StubModel::two_bars();
    let mut view = model.fit_view();
    let mut navigation = Navigation::default();
    gained(&mut navigation, &model, &mut view);
    press_times(&mut navigation, Key::Right, 2, &model, &mut view); // 24,000
    assert!(press(&mut navigation, Key::Enter, &model, &mut view));
    let (selection, before) = (navigation.selection().cloned(), view.clone());
    navigation.click_hit(&Hit::RowLabel { division: 4 }, &model, &view);
    assert_eq!(
        focus_tick(&navigation, &model),
        Some((4, 24_000)),
        "the tick at the anchor"
    );
    assert_eq!(navigation.selection().cloned(), selection);
    assert_eq!(view, before, "a label click moves no view");

    // A row with no tick in view (scenario 43's view): its status stop.
    let mut deep = StubModel::two_bars();
    let mut view = deep.view(frames(1_000), frames(164));
    let mut navigation = Navigation::default();
    navigation.focus_lost();
    navigation.click_hit(&Hit::RowLabel { division: 3 }, &deep, &view);
    assert_eq!(
        focus_stop(&navigation),
        Some(FocusMark::Status { division: 3 })
    );
    assert_eq!(*view.origin(), frames(1_000));
    assert!(
        navigation.timeline_has_focus(),
        "the timeline takes the browser focus"
    );
    view.fit_range();
}

#[test]
fn clicks_scenario_33d_an_empty_click_lands_the_first_stop_only_when_none_was_stored() {
    let model = StubModel::two_bars();
    let mut view = model.fit_view();
    // No stored focus: the press gives the timeline the focus but lands nothing
    // yet (F6 step 2 is for the click that follows); the click on nothing lands it.
    let mut navigation = Navigation::default();
    navigation.focus_gained(FocusSource::Pointer, &model, &mut view);
    assert!(navigation.timeline_has_focus());
    assert!(navigation.focus().is_none(), "not applied at the press");
    let before = view.clone();
    navigation.click_hit(&Hit::None, &model, &view);
    assert_eq!(focus_tick(&navigation, &model), Some((2, 0)));
    assert_eq!(navigation.landings(), 1, "announced once");
    assert_eq!(view, before, "without any view change");
    assert!(navigation.selection().is_none(), "nothing is selected");
    // With a stored focus an empty click changes nothing.
    press_times(&mut navigation, Key::Right, 1, &model, &mut view);
    let stored = navigation.focus().cloned();
    navigation.click_hit(&Hit::None, &model, &view);
    assert_eq!(navigation.focus().cloned(), stored);
}

#[test]
fn hover_h2_a_hover_is_stored_for_the_preview_only_and_never_changes_focus_or_selection() {
    let model = StubModel::two_bars();
    let mut view = model.fit_view();
    let mut navigation = Navigation::default();
    gained(&mut navigation, &model, &mut view);
    press_times(&mut navigation, Key::Right, 1, &model, &mut view);
    assert!(press(&mut navigation, Key::Enter, &model, &mut view));
    let before = navigation.clone();
    let hit = tick_hit(&model, 5, 4_800);
    navigation.set_hover(Some(hit.clone()));
    assert_eq!(navigation.hover(), Some(&hit));
    assert_eq!(navigation.focus(), before.focus());
    assert_eq!(navigation.selection(), before.selection());
    assert_eq!(
        navigation.landings(),
        before.landings(),
        "a preview is never announced"
    );
    assert_eq!(
        navigation.action(),
        before.action(),
        "and is no navigation action"
    );
}

#[test]
fn hover_h2_a_key_a_click_or_another_view_change_removes_the_preview() {
    let model = StubModel::two_bars();
    let mut view = model.fit_view();
    let mut navigation = Navigation::default();
    gained(&mut navigation, &model, &mut view);
    let hit = tick_hit(&model, 5, 4_800);
    navigation.set_hover(Some(hit.clone()));
    assert!(press(&mut navigation, Key::Right, &model, &mut view));
    assert!(navigation.hover().is_none(), "a key");
    navigation.set_hover(Some(hit.clone()));
    navigation.view_changed_by_other();
    assert!(
        navigation.hover().is_none(),
        "a wheel turn or any other view change"
    );
    navigation.set_hover(Some(hit));
    navigation.click_hit(&Hit::None, &model, &view);
    assert!(navigation.hover().is_none(), "a press");
}
