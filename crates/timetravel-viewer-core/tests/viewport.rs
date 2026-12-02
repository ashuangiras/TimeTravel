//! `Viewport`: an exact origin that moves, pointer-anchored zoom, drag and the
//! clamps, the single-frame floor, the scrollbar (FD T3 to T8, T11; scenarios
//! 10, 11a, 11b, 19, 19b, 20, 20b; AC7.3.1, AC7.3.2, AC7.3.6; NFR1.1, NFR10.4).
//!
//! The U1 tests that depended on an origin fixed at the range start and on the
//! first beat as the closest zoom are changed in place: the origin moves and the
//! floor comes from the track width. Written before the behaviour: against the
//! stub the changed and new ones fail.

mod common;

use common::{exact, frac, frames, load, near, two_bar_grid};
use timetravel_viewer_core::{DisplayedGrid, Ratio, Viewport, Zoom};

const TRACK: u32 = 1_200;

fn close(left: f64, right: f64) -> bool {
    (left - right).abs() < 1e-9
}

/// A viewport on a range of `bars` bars of 96,000 frames from frame 0.
fn range(bars: i128) -> Viewport {
    Viewport::for_range(frames(0), frames(bars * 96_000), TRACK)
}

/// The range of 10 bars with the view set to `origin` and `span` frames.
fn ten_bars(origin: i128, span: i128) -> Viewport {
    let mut view = range(10);
    view.set_view(frames(origin), frames(span));
    view
}

/// Zooms in at the range start until nothing changes; the number of steps.
fn zoom_in_from_fit(view: &mut Viewport) -> usize {
    let mut steps = 0;
    while view.zoom_at(&frames(0), Zoom::In) {
        steps += 1;
        assert!(steps < 64, "the floor must stop the zoom");
    }
    steps
}

#[test]
fn viewport_opens_on_the_whole_range_from_the_range_start() {
    let viewport = Viewport::fit(&two_bar_grid());
    assert_eq!(*viewport.origin(), frames(0));
    assert_eq!(*viewport.visible_span(), frames(192_000));
}

#[test]
fn viewport_for_a_range_opens_on_the_whole_range() {
    let view = Viewport::for_range(frames(384_000), frames(960_000), TRACK);
    assert_eq!(*view.origin(), frames(384_000));
    assert_eq!(*view.visible_span(), frames(960_000));
    assert_eq!(*view.range_start(), frames(384_000));
    assert_eq!(*view.range_length(), frames(960_000));
    assert_eq!(view.track_width(), TRACK);
}

#[test]
fn viewport_a_tick_is_visible_from_the_origin_up_to_but_not_including_the_far_edge() {
    let mut view = range(2);
    assert!(
        view.set_view(frames(0), frames(24_000)),
        "the first beat of two bars"
    );
    assert!(view.contains(&frames(0)), "the left edge is visible");
    assert!(view.contains(&frac(47_999, 2)));
    assert!(
        !view.contains(&frames(24_000)),
        "the far edge is not visible"
    );
    assert!(!view.contains(&frames(-1)));
}

#[test]
fn viewport_pixels_come_from_the_offset_from_the_origin() {
    let mut view = range(2);
    view.set_view(frames(0), frames(24_000));
    let track = 520.0;
    assert!(close(view.x(&frames(4_000), track), 520.0 / 6.0));
    assert!(close(view.x(&frames(4_800), track), 104.0));
    assert!(close(view.x(&frames(12_000), track), 260.0));
    // The overview puts frame 4,000 at 4000/192000 of the track.
    view.fit_range();
    assert!(close(
        view.x(&frames(4_000), track),
        520.0 * 4_000.0 / 192_000.0
    ));
}

// ---- T3: the wheel, anchored on the pointer ---------------------------------------

#[test]
fn scenario_10_zoom_in_and_out_keep_the_position_under_the_pointer() {
    let mut view = ten_bars(0, 192_000);
    assert_eq!(
        *view.visible_span(),
        frames(192_000),
        "set_view sets the span"
    );
    // The pointer at x = 300: p = 300 / 1,200 x 192,000 = 48,000.
    let anchor = view.anchor_at(300).expect("an anchor");
    assert_eq!(anchor, frames(48_000));
    assert!(view.zoom_at(&anchor, Zoom::In));
    assert_eq!(*view.visible_span(), frames(96_000));
    assert_eq!(*view.origin(), frames(24_000), "48,000 - 48,000 / 2");
    assert!(
        exact(view.x_px(&frames(48_000)), 300.0),
        "the pointer's x is unchanged"
    );
    assert!(view.zoom_at(&anchor, Zoom::Out));
    assert_eq!(*view.visible_span(), frames(192_000));
    assert_eq!(
        *view.origin(),
        frames(0),
        "wheel down again restores the view"
    );
}

#[test]
fn zoom_anchors_hold_at_any_whole_pixel_exactly() {
    for x in [0, 1, 299, 777, 1_199] {
        let mut view = ten_bars(100_000, 192_000);
        let anchor = view.anchor_at(x).expect("an anchor");
        let before = view.x_px(&anchor);
        assert!(view.zoom_at(&anchor, Zoom::In), "x = {x}");
        assert!(exact(view.x_px(&anchor), before), "x = {x}");
        assert_eq!(*view.visible_span(), frames(96_000));
    }
}

#[test]
fn zoom_out_is_clamped_to_the_range_and_at_the_whole_range_changes_nothing() {
    let mut view = ten_bars(0, 192_000);
    // Zooming out at the right edge of the view would put the origin below the
    // range start: it is clamped to 0.
    let anchor = view.anchor_at(1_200).expect("an anchor");
    assert!(view.zoom_at(&anchor, Zoom::Out));
    assert_eq!(*view.visible_span(), frames(384_000));
    assert_eq!(*view.origin(), frames(0));
    // Near the end of the range the end is the limit.
    let mut view = ten_bars(768_000, 192_000);
    let anchor = view.anchor_at(0).expect("an anchor");
    assert!(view.zoom_at(&anchor, Zoom::Out));
    assert_eq!(*view.visible_span(), frames(384_000));
    assert_eq!(
        *view.origin(),
        frames(576_000),
        "the far edge stays at the range end"
    );
    // The whole range: nothing to change.
    let mut view = range(10);
    assert!(!view.zoom_at(&frames(0), Zoom::Out));
    assert_eq!(*view.visible_span(), frames(960_000));
}

#[test]
fn zooming_a_range_whose_length_is_not_a_power_of_two_multiple_still_halves_exactly() {
    // A bar of 82,687.5 frames (128 BPM, 44.1 kHz) over three bars.
    let length = frac(3 * 165_375, 2);
    let mut view = Viewport::for_range(frames(0), length.clone(), TRACK);
    assert!(view.zoom_at(&frames(0), Zoom::In));
    assert_eq!(*view.visible_span(), frac(3 * 165_375, 4), "exactly half");
    assert!(view.zoom_at(&frames(0), Zoom::Out));
    assert_eq!(
        *view.visible_span(),
        length,
        "and back, not above the whole range"
    );
}

// ---- T4, T5: drag and the clamps --------------------------------------------------

#[test]
fn scenario_11a_dragging_right_moves_the_origin_earlier_by_an_exact_amount() {
    let mut view = ten_bars(48_000, 192_000);
    assert_eq!(*view.origin(), frames(48_000));
    assert!(view.pan_by(120));
    assert_eq!(
        *view.origin(),
        frames(28_800),
        "120 x 192,000 / 1,200 = 19,200"
    );
    assert_eq!(*view.visible_span(), frames(192_000));
}

#[test]
fn scenario_11b_a_drag_past_the_range_start_is_clamped_and_never_wraps() {
    let mut view = ten_bars(9_600, 192_000);
    assert!(view.pan_by(120), "9,600 - 19,200 is clamped to 0");
    assert_eq!(*view.origin(), frames(0));
    assert!(!view.pan_by(120), "already at the edge: unchanged");
    assert_eq!(*view.origin(), frames(0));
    // The far edge is the same.
    let mut view = ten_bars(768_000, 192_000);
    assert!(!view.pan_by(-120), "already at the range end");
    assert_eq!(*view.origin(), frames(768_000));
    let mut view = ten_bars(760_000, 192_000);
    assert!(view.pan_by(-120));
    assert_eq!(
        *view.origin(),
        frames(768_000),
        "clamped to range end minus span"
    );
}

#[test]
fn a_drag_is_the_whole_dx_from_the_press_so_the_content_follows_the_pointer() {
    let at_press = ten_bars(300_000, 192_000);
    let anchor = at_press.anchor_at(500).expect("an anchor");
    let mut dragged = at_press.clone();
    assert!(dragged.pan_by(37));
    assert!(
        exact(dragged.x_px(&anchor), 500.0 + 37.0),
        "the content under the pointer moves with it"
    );
}

#[test]
fn an_exact_step_that_overflows_leaves_the_view_unchanged() {
    // The exact product of the pan cannot be held in 128 bits: no change.
    let length = Ratio::new(i128::MAX - 1, 1).expect("a range");
    let half = Ratio::new((i128::MAX - 1) / 2, 1).expect("half of it");
    let mut view = Viewport::for_range(frames(0), length, TRACK);
    view.set_view(frames(0), half.clone());
    assert_eq!(*view.visible_span(), half, "the view was set");
    assert!(!view.pan_by(-7));
    assert_eq!(*view.origin(), frames(0));
    assert_eq!(*view.visible_span(), half);
    // An anchor whose exact sum cannot be held is `None`.
    let thin = Viewport::for_range(frac(1, 3), Ratio::new(1, i128::MAX).expect("tiny"), TRACK);
    assert_eq!(thin.anchor_at(600), None);
}

// ---- T6: quarter pan, home, end, fit ----------------------------------------------

#[test]
fn pan_quarter_home_end_and_fit_range_move_the_view_by_exact_amounts() {
    let mut view = ten_bars(0, 192_000);
    assert!(view.pan_quarter(1));
    assert_eq!(
        *view.origin(),
        frames(48_000),
        "a quarter of the visible span"
    );
    assert!(view.pan_quarter(-1));
    assert_eq!(*view.origin(), frames(0));
    assert!(!view.pan_quarter(-1), "at the start: unchanged");
    assert!(view.end());
    assert_eq!(*view.origin(), frames(768_000));
    assert_eq!(*view.visible_span(), frames(192_000), "the span is kept");
    assert!(!view.end());
    assert!(view.home());
    assert_eq!(*view.origin(), frames(0));
    assert!(view.pan_quarter(1) && view.pan_quarter(1));
    view.fit_range();
    assert_eq!(*view.origin(), frames(0));
    assert_eq!(*view.visible_span(), frames(960_000));
}

#[test]
fn pan_quarter_near_the_end_is_clamped() {
    let mut view = ten_bars(740_000, 192_000);
    assert!(view.pan_quarter(1));
    assert_eq!(*view.origin(), frames(768_000));
}

// ---- T7: the single-frame floor ---------------------------------------------------

#[test]
fn scenario_19_a_two_bar_range_reaches_the_floor_in_12_steps_and_a_13th_changes_nothing() {
    let mut view = range(2);
    assert_eq!(
        view.floor_span(),
        frac(375, 8),
        "192,000 / 4,096 = 46.875 frames"
    );
    // 11 steps leave 93.75 frames (12.8 px a frame): not yet the floor.
    for _ in 0..11 {
        assert!(view.zoom_at(&frames(0), Zoom::In));
    }
    assert_eq!(*view.visible_span(), frac(375, 4));
    assert!(!view.at_floor());
    assert!(view.zoom_at(&frames(0), Zoom::In), "the 12th step");
    assert_eq!(*view.visible_span(), frac(375, 8));
    assert!(view.at_floor());
    assert!(
        !view.zoom_at(&frames(0), Zoom::In),
        "a 13th changes nothing"
    );
    assert_eq!(*view.visible_span(), frac(375, 8));
    // From Fit, the number of steps is 12.
    assert_eq!(zoom_in_from_fit(&mut range(2)), 12);
}

#[test]
fn scenario_19b_a_thousand_bar_range_reaches_the_floor_in_21_steps() {
    let mut view = range(1_000);
    let floor = Ratio::new(96_000_000, 2_097_152).expect("the floor");
    assert_eq!(view.floor_span(), floor, "45.776 frames, 26.2 px a frame");
    for _ in 0..13 {
        assert!(view.zoom_at(&frames(0), Zoom::In));
    }
    assert_eq!(
        *view.visible_span(),
        frac(96_000_000, 8_192),
        "11,719 frames: not the floor"
    );
    assert!(!view.at_floor());
    assert_eq!(zoom_in_from_fit(&mut range(1_000)), 21);
    let mut view = range(1_000);
    for _ in 0..21 {
        view.zoom_at(&frames(0), Zoom::In);
    }
    assert_eq!(*view.visible_span(), floor);
    assert!(
        !view.zoom_at(&frames(0), Zoom::In),
        "a 22nd step changes nothing"
    );
}

#[test]
fn the_floor_follows_the_track_width_and_a_wider_track_widens_the_view() {
    // A 2,400 px track allows at most 100 frames: 192,000 / 2,048 = 93.75.
    let wide = Viewport::for_range(frames(0), frames(192_000), 2_400);
    assert_eq!(wide.floor_span(), frac(375, 4));
    // Resizing: the floor is recomputed and a view narrower than it is widened.
    let mut view = range(2);
    for _ in 0..12 {
        view.zoom_at(&frames(0), Zoom::In);
    }
    assert_eq!(*view.visible_span(), frac(375, 8));
    view.set_track_width(2_400);
    assert_eq!(view.track_width(), 2_400);
    assert_eq!(view.floor_span(), frac(375, 4));
    assert_eq!(
        *view.visible_span(),
        frac(375, 4),
        "widened to the new floor"
    );
    // A narrower track lowers the floor but does not narrow the view.
    view.set_track_width(1_200);
    assert_eq!(view.floor_span(), frac(375, 8));
    assert_eq!(*view.visible_span(), frac(375, 4));
}

#[test]
fn scenario_19_the_close_up_puts_frames_3999_4000_and_4001_apart_at_the_stated_pixels() {
    let mut view = range(2);
    view.set_view(frames(3_990), frac(375, 8));
    assert!(view.at_floor());
    assert!(near(view.x_px(&frames(3_999)), 230.4));
    assert!(near(view.x_px(&frames(4_000)), 256.0));
    assert!(near(view.x_px(&frames(4_001)), 281.6));
    assert!(exact(
        view.x_px(&frames(4_001)) - view.x_px(&frames(4_000)),
        25.6
    ));
}

#[test]
fn scenario_19b_the_same_close_up_from_a_thousand_bar_range() {
    let mut view = range(1_000);
    view.set_view(
        frames(3_990),
        Ratio::new(96_000_000, 2_097_152).expect("the floor"),
    );
    assert!(near(view.x_px(&frames(3_999)), 235.9));
    assert!(near(view.x_px(&frames(4_000)), 262.1));
    assert!(near(view.x_px(&frames(4_001)), 288.4));
}

#[test]
fn a_view_set_directly_is_clamped_like_any_other_change() {
    let mut view = range(2);
    // Narrower than the floor: widened to it. Beyond the end: moved back.
    assert!(view.set_view(frames(191_990), frames(10)));
    assert_eq!(*view.visible_span(), frac(375, 8));
    assert_eq!(
        *view.origin(),
        frames(192_000)
            .checked_sub(&frac(375, 8))
            .expect("an origin"),
        "moved back so the far edge is the range end"
    );
}

#[test]
fn exact_pixels_far_from_the_origin_subtract_the_origin_before_converting() {
    // A range 10^30 frames from the start of time: as floats the neighbours
    // are the same number; as exact offsets frame 4,000 is at x = 256.
    let start = frames(1_000_000_000_000_000_000_000_000_000_000);
    let mut view = Viewport::for_range(start.clone(), frames(192_000), TRACK);
    view.set_view(
        start.checked_add(&frames(3_990)).expect("an origin"),
        frac(375, 8),
    );
    let tick = |offset: i128| start.checked_add(&frames(offset)).expect("a tick");
    assert!(exact(view.x_px(&tick(4_000)), 256.0));
    assert!(exact(view.x_px(&tick(4_001)), 281.6));
}

// ---- T11: the scrollbar -----------------------------------------------------------

#[test]
fn scenario_20_the_scrollbar_thumb_clicks_and_drags_follow_the_formulas() {
    let view = ten_bars(192_000, 192_000);
    let bar = view.scrollbar();
    assert!(exact(bar.thumb_width, 240.0), "max(24, 1,200 x 0.2)");
    assert!(exact(bar.travel, 960.0));
    assert!(exact(bar.thumb_start, 240.0), "960 x 192,000 / 768,000");
    // A click on the track at x = 900 moves the view by one visible span.
    let mut clicked = view.clone();
    assert!(clicked.click_track(900));
    assert_eq!(*clicked.origin(), frames(384_000));
    assert!(exact(clicked.scrollbar().thumb_start, 480.0));
    // A click on the left of the thumb pages the other way; inside, nothing.
    let mut earlier = view.clone();
    assert!(earlier.click_track(100));
    assert_eq!(*earlier.origin(), frames(0));
    let mut inside = view.clone();
    assert!(!inside.click_track(300));
    assert_eq!(*inside.origin(), frames(192_000));
    // Dragging the thumb 60 px moves the origin by 60 x 768,000 / 960 = 48,000.
    let mut dragged = view;
    assert!(dragged.drag_thumb(60));
    assert_eq!(*dragged.origin(), frames(240_000));
}

#[test]
fn scenario_20_the_thumb_of_the_whole_range_fills_the_track() {
    let bar = range(10).scrollbar();
    assert!(exact(bar.thumb_width, 1_200.0));
    assert!(
        exact(bar.thumb_start, 0.0),
        "no travel when the range is the view"
    );
    assert!(exact(bar.travel, 0.0));
}

#[test]
fn scenario_20b_the_thumb_keeps_its_24_px_minimum_and_follows_the_pointer_exactly() {
    let range_length = 96_000_000;
    let span = 1_000;
    let mut view = range(1_000);
    view.set_view(frames(range_length - span), frames(span));
    let bar = view.scrollbar();
    assert!(exact(bar.thumb_width, 24.0));
    assert!(exact(bar.travel, 1_176.0));
    assert!(
        exact(bar.thumb_start, 1_176.0),
        "it ends at the track's end"
    );
    assert!(!view.drag_thumb(1), "past the end: unchanged");
    assert!(view.drag_thumb(-1));
    assert_eq!(
        *view.origin(),
        frames(range_length - span)
            .checked_sub(&frac(range_length - span, 1_176))
            .expect("an origin"),
        "(R - s) / 1,176 frames a pixel"
    );
}

#[test]
fn viewport_the_offset_is_exact_even_when_the_origin_is_huge() {
    // The range starts at 2^100. As absolute floats 2^100 and 2^100 + 4 are the
    // same number; as an exact offset from the origin the tick is 4 frames in.
    let (request, mut result, _) = load("one-bar-divisions-5-6");
    let origin = "1267650600228229401496703205376";
    let tick = "1267650600228229401496703205380";
    result.range.first_frame = origin.to_owned();
    result.range.frame_count = "100".to_owned();
    result.positions[1].time.frame = tick.to_owned();
    let grid = DisplayedGrid::new(result, request).expect("readable");
    let viewport = Viewport::fit(&grid);
    assert_eq!(*viewport.visible_span(), frames(100));
    let x = viewport.x(grid.ticks()[1].time(), 1_000.0);
    assert!(close(x, 40.0), "{x}");
}
