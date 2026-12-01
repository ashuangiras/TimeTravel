//! `Viewport`: zoom in, zoom out and fit with exact offsets from the origin and
//! the clamps (BR7.6, BR7.7, BR7.9's visible interval).

mod common;

use common::{load, one_bar_grid, two_bar_grid};
use timetravel_viewer_core::{DisplayedGrid, Ratio, Viewport};

fn frames(count: i128) -> Ratio {
    Ratio::from_int(count)
}

fn close(left: f64, right: f64) -> bool {
    (left - right).abs() < 1e-9
}

#[test]
fn viewport_opens_on_the_whole_range_from_the_range_start() {
    let viewport = Viewport::fit(&two_bar_grid());
    assert_eq!(*viewport.origin(), frames(0));
    assert_eq!(*viewport.visible_span(), frames(192_000));
}

#[test]
fn viewport_three_zoom_in_presses_from_the_two_bar_overview_reach_the_first_beat() {
    let mut viewport = Viewport::fit(&two_bar_grid());
    let mut spans = Vec::new();
    for _ in 0..3 {
        viewport.zoom_in();
        spans.push(viewport.visible_span().clone());
    }
    assert_eq!(spans, [frames(96_000), frames(48_000), frames(24_000)]);
    // One more press changes nothing: the first beat is the closest zoom.
    viewport.zoom_in();
    assert_eq!(*viewport.visible_span(), frames(24_000));
    assert_eq!(*viewport.origin(), frames(0), "the left edge never moves");
}

#[test]
fn viewport_the_one_bar_path_takes_two_presses() {
    let mut viewport = Viewport::fit(&one_bar_grid());
    assert_eq!(*viewport.visible_span(), frames(96_000));
    viewport.zoom_in();
    viewport.zoom_in();
    assert_eq!(*viewport.visible_span(), frames(24_000));
    viewport.zoom_in();
    assert_eq!(*viewport.visible_span(), frames(24_000));
}

#[test]
fn viewport_zoom_out_doubles_and_stops_at_the_whole_range_and_fit_restores_it() {
    let mut viewport = Viewport::fit(&two_bar_grid());
    viewport.zoom_out();
    assert_eq!(*viewport.visible_span(), frames(192_000), "already whole");
    for _ in 0..3 {
        viewport.zoom_in();
    }
    viewport.zoom_out();
    assert_eq!(*viewport.visible_span(), frames(48_000));
    viewport.zoom_out();
    viewport.zoom_out();
    assert_eq!(*viewport.visible_span(), frames(192_000));
    viewport.zoom_out();
    assert_eq!(*viewport.visible_span(), frames(192_000));
    viewport.zoom_in();
    viewport.zoom_in();
    viewport.fit_range();
    assert_eq!(*viewport.visible_span(), frames(192_000));
}

#[test]
fn viewport_clamps_between_the_first_beat_and_the_whole_range_for_any_length() {
    // A range that is not a power-of-two multiple of the first beat.
    let (request, mut result, _) = load("one-bar-divisions-5-6");
    result.range.frame_count = "82688".to_owned();
    let grid = DisplayedGrid::new(result, request).expect("readable");
    let mut viewport = Viewport::fit(&grid);
    viewport.zoom_in();
    assert_eq!(*viewport.visible_span(), frames(41_344));
    viewport.zoom_in();
    assert_eq!(
        *viewport.visible_span(),
        frames(24_000),
        "not below the first beat"
    );
    viewport.zoom_out();
    assert_eq!(*viewport.visible_span(), frames(48_000));
    viewport.zoom_out();
    assert_eq!(
        *viewport.visible_span(),
        frames(82_688),
        "not above the whole range"
    );
}

#[test]
fn viewport_halving_keeps_the_exact_fraction() {
    let (request, mut result, _) = load("one-bar-divisions-5-6");
    result.range.frame_count = "82687".to_owned();
    let grid = DisplayedGrid::new(result, request).expect("readable");
    let mut viewport = Viewport::fit(&grid);
    viewport.zoom_in();
    assert_eq!(
        *viewport.visible_span(),
        Ratio::new(82_687, 2).expect("fraction")
    );
}

#[test]
fn viewport_a_tick_is_visible_from_the_origin_up_to_but_not_including_the_far_edge() {
    let grid = two_bar_grid();
    let mut viewport = Viewport::fit(&grid);
    for _ in 0..3 {
        viewport.zoom_in();
    }
    assert!(viewport.contains(&frames(0)), "the left edge is visible");
    assert!(viewport.contains(&Ratio::new(47_999, 2).expect("23999.5")));
    assert!(
        !viewport.contains(&frames(24_000)),
        "the far edge is not visible"
    );
    assert!(!viewport.contains(&frames(-1)));
}

#[test]
fn viewport_pixels_come_from_the_offset_from_the_origin() {
    let grid = two_bar_grid();
    let mut viewport = Viewport::fit(&grid);
    for _ in 0..3 {
        viewport.zoom_in();
    }
    let track = 520.0;
    let x4000 = viewport.x(&frames(4_000), track);
    let x4800 = viewport.x(&frames(4_800), track);
    assert!(close(x4000, 520.0 / 6.0), "{x4000}");
    assert!(close(x4800, 104.0), "{x4800}");
    assert!(close(viewport.x(&frames(12_000), track), 260.0));
    // The overview puts frame 4,000 at 4000/192000 of the track.
    viewport.fit_range();
    assert!(close(
        viewport.x(&frames(4_000), track),
        520.0 * 4_000.0 / 192_000.0
    ));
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
