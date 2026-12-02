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

// ======================================================================================
// Bolt 6, Step 3: reveal and the keyboard zoom (FD N2, N4, Z1; scenarios 8, 9, 13, 14,
// 36, 43, 48 to 51; AC7.3.3, AC7.3.4; NFR1.1, NFR10.4). Written before the behaviour:
// against the stub these fail.
// ======================================================================================

/// A 1,000-bar range of 96,000-frame bars on the 1,200 px track, the view set to
/// `origin` and `span` (scenarios 13, 14, 48, 50).
fn thousand_bars(origin: Ratio, span: Ratio) -> Viewport {
    let mut view = Viewport::for_range(frames(0), frames(1_000 * 96_000), TRACK);
    view.set_view(origin, span);
    view
}

fn view_is(view: &Viewport, origin: Ratio, span: Ratio) {
    assert_eq!(*view.origin(), origin, "the origin");
    assert_eq!(*view.visible_span(), span, "the span");
}

#[test]
fn reveal_the_margin_is_24_pixels_as_the_exact_ratio_24_times_span_over_track() {
    // m = 24 x span / track: 225 frames on 1,200 px is 9/2; 164 is 82/25; the
    // 164.0625 frames of a one-bar range halved four times is 105/32.
    let mut view = range(10);
    view.set_view(frames(0), frames(225));
    assert_eq!(view.margin(24), Some(frac(9, 2)));
    view.set_view(frames(1_000), frames(164));
    assert_eq!(view.margin(24), Some(frac(82, 25)));
    let one_bar = Viewport::for_range(frames(0), frac(2_625, 1), TRACK);
    let mut closer = one_bar.clone();
    closer.set_view(frames(0), frac(2_625, 16));
    assert_eq!(closer.margin(24), Some(frac(105, 32)));
    // A track of 0 px has no margin.
    assert_eq!(
        Viewport::for_range(frames(0), frames(100), 0).margin(24),
        None
    );
}

#[test]
fn reveal_a_tick_inside_the_margin_band_changes_nothing_and_the_band_edge_counts_as_inside() {
    // Scenario 14: after the reveal of scenario 13 the tick at 53,760,000 sits
    // exactly on the right band edge `origin + span - m`: no further pan.
    let mut view = thousand_bars(frames(53_571_840), frames(192_000));
    assert!(!view.reveal(&frames(53_760_000), 24));
    view_is(&view, frames(53_571_840), frames(192_000));
    // Inside the band well away from the edges, and on the left edge.
    assert!(!view.reveal(&frames(53_600_000), 24));
    assert!(!view.reveal(&frames(53_575_680), 24));
    view_is(&view, frames(53_571_840), frames(192_000));
}

#[test]
fn reveal_scenario_13_puts_the_first_frame_of_bar_561_on_the_right_band_edge() {
    // Bars 559 and 560: [53,568,000, 53,760,000), m = 3,840. The first frame of
    // bar 561 is 53,760,000, outside the band, so the view pans minimally to
    // put it at origin + span - m: [53,571,840, 53,763,840).
    let mut view = thousand_bars(frames(53_568_000), frames(192_000));
    assert_eq!(view.margin(24), Some(frames(3_840)));
    assert!(view.reveal(&frames(53_760_000), 24));
    view_is(&view, frames(53_571_840), frames(192_000));
}

#[test]
fn reveal_a_tick_left_of_the_band_goes_to_the_left_band_edge_and_changes_no_zoom() {
    // Scenario 9's first half: [96,000, 192,000), m = 1,920; the focus at 4,000
    // is off screen to the left; the minimal pan puts it at origin + m.
    let mut view = range(2);
    view.set_view(frames(96_000), frames(96_000));
    assert!(view.reveal(&frames(4_000), 24));
    view_is(&view, frames(2_080), frames(96_000));
}

#[test]
fn reveal_is_clamped_at_the_range_edges_and_one_exact_change() {
    // The tick at frame 100 would need an origin of 100 - 3,840 < 0: the range
    // start is the clamp, which is where the view already is: no change.
    let mut view = range(10);
    view.set_view(frames(0), frames(192_000));
    assert!(!view.reveal(&frames(100), 24));
    view_is(&view, frames(0), frames(192_000));
    // At the far end the same: a tick in the last margin of the range.
    view.set_view(frames(768_000), frames(192_000));
    assert!(!view.reveal(&frames(959_990), 24));
    view_is(&view, frames(768_000), frames(192_000));
    // A reveal that needs a clamp still changes the view once, to the clamp.
    view.set_view(frames(10_000), frames(192_000));
    assert!(view.reveal(&frames(100), 24));
    view_is(&view, frames(0), frames(192_000));
}

#[test]
fn reveal_an_overflowing_exact_value_leaves_the_view_unchanged() {
    let mut view = range(10);
    view.set_view(frames(96_000), frames(192_000));
    let before = view.clone();
    assert!(!view.reveal(&Ratio::from_int(i128::MAX), 24));
    assert!(!view.reveal_span(
        &Ratio::from_int(i128::MAX),
        &Ratio::from_int(i128::MAX),
        24,
        true
    ));
    assert_eq!(view, before);
}

#[test]
fn reveal_span_forward_moves_a_span_that_fits_wholly_into_the_band_by_the_least_pan() {
    // [0, 225): the band is [4.5, 220.5]. A span 100 to 150 is already inside.
    let mut view = range(2);
    view.set_view(frames(0), frames(225));
    assert!(!view.reveal_span(&frames(100), &frames(150), 24, true));
    view_is(&view, frames(0), frames(225));
    // 200 to 250 fits (50 < 216) but sticks out: its end goes to the right band
    // edge, origin + 225 - 4.5 = 250, so the origin is 29.5.
    assert!(view.reveal_span(&frames(200), &frames(250), 24, true));
    view_is(&view, frac(59, 2), frames(225));
}

#[test]
fn reveal_span_forward_that_does_not_fit_puts_its_start_at_the_left_margin_unless_it_is_inside() {
    // Scenario 36: [0, 225) and the span 750 to 1,500 (750 > 216): the start goes
    // to origin + m = 4.5, so the origin is 745.5.
    let mut view = range(2);
    view.set_view(frames(0), frames(225));
    assert!(view.reveal_span(&frames(750), &frames(1_500), 24, true));
    view_is(&view, frac(1_491, 2), frames(225));
    // A start already inside the band means no pan: 800 to 1,500 in [745.5, 970.5).
    assert!(!view.reveal_span(&frames(800), &frames(1_500), 24, true));
    view_is(&view, frac(1_491, 2), frames(225));
}

#[test]
fn reveal_scenario_36_the_two_span_walkthrough_gives_the_exact_views() {
    // 7/8 grouped 2+2+3 at 1,500 Hz: a bar of 2,625 frames, groups of 750, 750
    // and 1,125 frames; the view [0, 225) set directly, m = 4.5.
    let mut view = Viewport::for_range(frames(0), frames(2_625), TRACK);
    view.set_view(frames(0), frames(225));
    // Right: group 2's span (750 to 1,500) forward.
    assert!(view.reveal_span(&frames(750), &frames(1_500), 24, true));
    view_is(&view, frac(1_491, 2), frames(225)); // [745.5, 970.5)
    // Right: the first tick of group 3, at frame 1,500.
    assert!(view.reveal(&frames(1_500), 24));
    view_is(&view, frac(2_559, 2), frames(225)); // [1,279.5, 1,504.5)
    let pixel = view.x(&frames(1_500), 1_200.0);
    assert!(exact(pixel, 1_176.0), "the tick is at pixel 1,176: {pixel}");
    // Left: group 2's span backward: its end, 1,500, is on the right band edge
    // (1,284 to 1,500): the same view.
    assert!(!view.reveal_span(&frames(750), &frames(1_500), 24, false));
    view_is(&view, frac(2_559, 2), frames(225));
    // Left: group 1's span (0 to 750): its end goes to origin + span - m.
    assert!(view.reveal_span(&frames(0), &frames(750), 24, false));
    view_is(&view, frac(1_059, 2), frames(225)); // [529.5, 754.5)
}

#[test]
fn reveal_span_backward_that_does_not_fit_keeps_an_end_inside_the_band_and_otherwise_uses_the_right_margin()
 {
    let mut view = range(2);
    view.set_view(frames(1_000), frames(225));
    // The span 0 to 1,100 does not fit; its end 1,100 is inside [1,004.5, 1,220.5]:
    // no pan.
    assert!(!view.reveal_span(&frames(0), &frames(1_100), 24, false));
    // Its end 600 is outside: it goes to origin + span - m = 1,220.5 - ... that is
    // the origin becomes 600 - 225 + 4.5 = 379.5.
    assert!(view.reveal_span(&frames(0), &frames(600), 24, false));
    view_is(&view, frac(759, 2), frames(225));
}

#[test]
fn reveal_scenarios_43_48_49_50_give_the_exact_views() {
    // Scenario 43: [1,000, 1,164), m = 3.28: the 1/2 tick at 12,000 goes to the
    // right band edge: [11,839.28, 12,003.28).
    let mut two_bars = range(2);
    two_bars.set_view(frames(1_000), frames(164));
    assert!(two_bars.reveal(&frames(12_000), 24));
    view_is(&two_bars, frac(295_982, 25), frames(164));
    // Scenario 48: [90,000, 90,164): the first frame of bar 2 is 96,000.
    let mut thousand = thousand_bars(frames(90_000), frames(164));
    assert!(thousand.reveal(&frames(96_000), 24));
    view_is(&thousand, frac(2_395_982, 25), frames(164)); // [95,839.28, ...)
    // Scenario 49: the origin point 272,082 is inside the band of
    // [272,000, 272,164): no pan; then the tick at 280,000: [279,839.28, ...).
    let mut view = thousand_bars(frames(272_000), frames(164));
    assert!(!view.reveal(&frames(272_082), 24));
    view_is(&view, frames(272_000), frames(164));
    assert!(view.reveal(&frames(280_000), 24));
    view_is(&view, frac(6_995_982, 25), frames(164));
    // Scenario 50: [282,000, 282,164): bar 4 starts at 288,000.
    let mut view = thousand_bars(frames(282_000), frames(164));
    assert!(view.reveal(&frames(288_000), 24));
    view_is(&view, frac(7_195_982, 25), frames(164)); // [287,839.28, ...)
}

#[test]
fn reveal_scenario_51_a_last_frame_that_is_already_inside_the_band_needs_no_pan() {
    // Scenario 51 (erratum of 2026-12-02): after the re-target to bar 2 the reveal
    // of its last frame, 191,999, is N4's tick rule: in the view [191,968, 192,132)
    // (span 164, m = 3.28) the band is [191,971.28, 192,128.72] and 191,999 lies
    // inside it (pixel 226), so the view does not move. (An earlier draft of the
    // scenario put it at origin + span - m, [191,838.28, 192,002.28), which
    // contradicts N4's no-pan rule.)
    let mut view = thousand_bars(frames(191_968), frames(164));
    assert!(!view.reveal(&frames(191_999), 24));
    view_is(&view, frames(191_968), frames(164));
}

#[test]
fn reveal_scenario_51_the_completed_move_puts_the_tick_at_180_000_on_the_left_band_edge() {
    // The move later completes onto the 1/2 tick at frame 180,000, far to the left
    // of [191,968, 192,132): N4 puts it at origin + m, so the origin is
    // 180,000 - 3.28 = 179,996.72 and the view is [179,996.72, 180,160.72).
    let mut view = thousand_bars(frames(191_968), frames(164));
    assert!(view.reveal(&frames(180_000), 24));
    view_is(&view, frac(4_499_918, 25), frames(164));
}

#[test]
fn zoom_keyboard_scenario_8_zooms_in_around_an_anchor_that_is_in_view_without_a_reveal() {
    // Fit view of two bars, the anchor 4,000: span 96,000, the anchor keeps its
    // pixel 25: [2,000, 98,000).
    let mut view = range(2);
    assert!(view.zoom_keyboard(&frames(4_000), Zoom::In, 24));
    view_is(&view, frames(2_000), frames(96_000));
    assert!(exact(view.x(&frames(4_000), 1_200.0), 25.0));
}

#[test]
fn zoom_keyboard_scenario_9_reveals_an_off_screen_anchor_then_zooms_as_one_change() {
    // [96,000, 192,000), m = 1,920, the anchor 4,000 off screen: reveal gives the
    // origin 2,080, the zoom keeps the anchor's pixel: span 48,000, origin 3,040.
    let mut view = range(2);
    view.set_view(frames(96_000), frames(96_000));
    assert!(view.zoom_keyboard(&frames(4_000), Zoom::In, 24));
    view_is(&view, frames(3_040), frames(48_000));
    assert!(view.contains(&frames(4_000)), "the focus is in view");
}

#[test]
fn zoom_keyboard_at_the_floor_or_at_fit_changes_nothing_not_even_the_reveal() {
    // At Fit, `-` cannot zoom out: nothing changes.
    let mut view = range(2);
    let fit = view.clone();
    assert!(!view.zoom_keyboard(&frames(4_000), Zoom::Out, 24));
    assert_eq!(view, fit);
    // At the floor with an off-screen anchor, `+` cannot zoom in: the reveal
    // must not happen either.
    let mut view = range(2);
    let floor = view.floor_span();
    view.set_view(frames(96_000), floor);
    let before = view.clone();
    assert!(!view.zoom_keyboard(&frames(4_000), Zoom::In, 24));
    assert_eq!(view, before, "the view did not move to reveal the anchor");
}

#[test]
fn view_keys_scenarios_10_to_12_fit_the_pans_and_the_edges_give_the_exact_views() {
    // Scenario 10: `0` is Fit range.
    let mut view = range(2);
    view.set_view(frames(3_040), frames(48_000));
    assert!(view.fit_range());
    view_is(&view, frames(0), frames(192_000));
    // Scenarios 11 and 12: [0, 24,000), a quarter is 6,000.
    view.set_view(frames(0), frames(24_000));
    assert!(view.pan_quarter(1));
    view_is(&view, frames(6_000), frames(24_000));
    assert!(view.end());
    view_is(&view, frames(168_000), frames(24_000));
    assert!(!view.pan_quarter(1), "past the end: unchanged");
    assert!(view.home());
    view_is(&view, frames(0), frames(24_000));
    assert!(!view.pan_quarter(-1), "past the start: unchanged");
}
