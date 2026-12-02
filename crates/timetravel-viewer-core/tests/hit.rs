//! Press, click, drag and the hit test, with sanitized event values (FD T12;
//! scenarios 22 to 24; NFR10.4, SC3). Written before the behaviour: against the
//! stub these fail.

mod common;

use common::{Setup, frames, window};
use timetravel_viewer_core::{
    DRAG_THRESHOLD_PX, Gesture, GestureEnd, HIT_TOLERANCE_PX, Hit, HitInput, Layout, PositionKey,
    RowPlan, RowSegment, RowState, TickRef, TileStore, Viewport, WheelStep, canvas_hit_test,
    sanitize_drag, sanitize_press, sanitize_track_width, sanitize_wheel,
};

const FIVE: [u64; 5] = [2, 3, 4, 5, 6];
const BOX: (f64, f64) = (1_350.0, 400.0);

/// What a click can find: a view, tiles, the rows from the top with their
/// states, and the layout (a 1,200 px track, rows of 36 px).
struct Scene {
    view: Viewport,
    tiles: TileStore,
    rows: Vec<RowPlan>,
    layout: Layout,
}

fn row_plan(division: u64, state: RowState) -> RowPlan {
    RowPlan {
        division,
        segments: vec![RowSegment {
            first_bar: 1,
            last_bar: 10,
            state,
        }],
    }
}

impl Scene {
    fn new(view: Viewport, tiles: TileStore, rows: &[(u64, RowState)]) -> Self {
        Self {
            view,
            tiles,
            rows: rows
                .iter()
                .map(|(division, state)| row_plan(*division, state.clone()))
                .collect(),
            layout: Layout {
                track_width: 1_200.0,
                ..Layout::STANDARD
            }
            .with_rows(rows.len()),
        }
    }

    /// The two-bar defaults at Fit with the five rows showing ticks.
    fn two_bars() -> Self {
        let tiles = Setup::standard().store(&[window(1, 2, &FIVE)]);
        let view = Viewport::for_range(frames(0), frames(192_000), 1_200);
        let rows: Vec<_> = FIVE.iter().map(|&d| (d, RowState::Ticks)).collect();
        Self::new(view, tiles, &rows)
    }

    /// The hit at a track pixel on row `index` (0 is the top row).
    fn hit(&self, track_x: f64, index: usize) -> Hit {
        let input = HitInput {
            view: &self.view,
            tiles: &self.tiles,
            rows: &self.rows,
            layout: &self.layout,
        };
        canvas_hit_test(
            &input,
            self.layout.label_width + track_x,
            self.layout.row_top(index) + self.layout.row_height / 2.0,
        )
    }
}

fn key_at(tiles: &TileStore, division: u64, frame: i128) -> PositionKey {
    tiles
        .visible_ticks(division, &frames(frame), &frames(frame + 1))
        .first()
        .unwrap_or_else(|| panic!("no tick at {frame} on 1/{division}"))
        .key()
        .clone()
}

// ---- T12: click versus drag --------------------------------------------------------

#[test]
fn scenario_22_a_press_released_after_moving_less_than_4_px_is_a_click() {
    assert_eq!((DRAG_THRESHOLD_PX, HIT_TOLERANCE_PX), (4, 6.0));
    let mut gesture = Gesture::press(100, 50);
    assert_eq!(gesture.moved(102, 50), None, "below the threshold: no pan");
    assert!(!gesture.is_drag());
    assert_eq!(
        gesture.release(102, 50),
        GestureEnd::Click { x: 102, y: 50 }
    );
    // No movement at all is a click too.
    assert_eq!(
        Gesture::press(7, 9).release(7, 9),
        GestureEnd::Click { x: 7, y: 9 }
    );
}

#[test]
fn scenario_23_a_press_that_moves_5_px_is_a_drag_that_pans_by_the_whole_dx_and_publishes_no_hit() {
    let mut gesture = Gesture::press(100, 50);
    assert_eq!(
        gesture.moved(105, 50),
        Some(5),
        "the whole dx since the press"
    );
    assert!(gesture.is_drag());
    assert_eq!(gesture.moved(130, 50), Some(30));
    assert_eq!(gesture.release(130, 50), GestureEnd::Drag);
}

#[test]
fn the_drag_threshold_is_exactly_4_pixels_in_either_direction() {
    let mut gesture = Gesture::press(100, 50);
    assert_eq!(gesture.moved(103, 50), None);
    assert_eq!(gesture.moved(104, 50), Some(4));
    let mut gesture = Gesture::press(100, 50);
    assert_eq!(gesture.moved(96, 50), Some(-4), "leftwards too");
    assert_eq!(gesture.release(96, 50), GestureEnd::Drag);
}

#[test]
fn once_a_drag_always_a_drag_even_when_the_pointer_returns_to_the_press_point() {
    let mut gesture = Gesture::press(100, 50);
    assert_eq!(gesture.moved(110, 50), Some(10));
    assert_eq!(gesture.moved(100, 50), Some(0));
    assert_eq!(gesture.release(100, 50), GestureEnd::Drag, "no hit");
}

#[test]
fn a_cancelled_pointer_ends_the_gesture_with_no_hit_and_no_pan() {
    assert_eq!(Gesture::press(1, 1).cancel(), GestureEnd::Cancelled);
    let mut gesture = Gesture::press(1, 1);
    assert_eq!(gesture.moved(50, 1), Some(49), "a drag in progress");
    assert_eq!(gesture.cancel(), GestureEnd::Cancelled);
}

// ---- T12: the hit test -------------------------------------------------------------

#[test]
fn scenario_22_a_click_within_6_px_of_a_loaded_tick_hits_it_with_the_engines_coordinate() {
    let scene = Scene::two_bars();
    // Row 1/5 is the fourth from the top; its tick at frame 4,800 is at x = 30.
    let key = key_at(&scene.tiles, 5, 4_800);
    let expected = Hit::Tick {
        division: 5,
        tick: TickRef {
            coordinate: key,
            division: 5,
        },
    };
    assert_eq!(scene.hit(34.0, 3), expected, "4 px from the tick");
    assert_eq!(scene.hit(36.0, 3), expected, "exactly 6 px");
    assert_eq!(scene.hit(24.0, 3), expected, "to the left");
}

#[test]
fn scenario_24_a_click_8_px_from_the_nearest_tick_is_none() {
    let scene = Scene::two_bars();
    assert!(
        matches!(scene.hit(36.0, 3), Hit::Tick { division: 5, .. }),
        "6 px from the tick at 30 is a hit, so the None below is the tolerance"
    );
    assert_eq!(
        scene.hit(38.0, 3),
        Hit::None,
        "8 px from 30; the next tick is at 60"
    );
    assert_eq!(scene.hit(45.0, 3), Hit::None, "between two ticks");
    assert_eq!(scene.hit(36.5, 3), Hit::None, "just over the tolerance");
}

#[test]
fn the_nearest_tick_wins_and_a_tie_goes_to_the_earlier_time() {
    // Ten bars at Fit: the 1/6 row's ticks are 4,000 frames, 5 px, apart.
    let tiles = Setup::standard().store(&[window(1, 10, &[6])]);
    let view = Viewport::for_range(frames(0), frames(960_000), 1_200);
    let scene = Scene::new(view, tiles, &[(6, RowState::Ticks)]);
    let key_of = |frame: i128| Hit::Tick {
        division: 6,
        tick: TickRef {
            coordinate: key_at(&scene.tiles, 6, frame),
            division: 6,
        },
    };
    assert_eq!(scene.hit(2.5, 0), key_of(0), "a tie: the earlier tick");
    assert_eq!(scene.hit(2.6, 0), key_of(4_000), "nearer to the second");
    assert_eq!(scene.hit(10.2, 0), key_of(8_000));
}

#[test]
fn only_a_row_that_shows_ticks_can_be_hit() {
    let tiles = Setup::standard().store(&[window(1, 2, &FIVE)]);
    let view = Viewport::for_range(frames(0), frames(192_000), 1_200);
    let states = [
        RowState::Dense,
        RowState::Waiting,
        RowState::LoadFailed,
        RowState::Ticks,
    ];
    let rows: Vec<_> = states
        .iter()
        .cloned()
        .zip(2..)
        .map(|(state, division)| (division, state))
        .collect();
    let scene = Scene::new(view, tiles, &rows);
    // Row 1/5 (index 3) shows ticks; the three above it do not, even where the
    // tiles hold ticks.
    assert!(matches!(scene.hit(30.0, 3), Hit::Tick { .. }));
    for index in 0..3 {
        assert_eq!(scene.hit(25.0, index), Hit::None, "row index {index}");
    }
}

#[test]
fn scenario_24_a_click_inside_an_unavailable_span_hits_the_span_with_its_group() {
    // 7/8 grouped 2+2+3 at 1,500 Hz: group 1 is 0 to 750 and group 2 750 to 1,500.
    let setup = Setup::seven_eight();
    let tiles = setup.store(&[window(1, 1, &[1_000])]);
    let mut view = Viewport::for_range(frames(0), frames(2_625), 1_200);
    view.set_view(frames(600), frames(225));
    let scene = Scene::new(view, tiles, &[(1_000, RowState::Ticks)]);
    assert_eq!(
        scene.hit(100.0, 0),
        Hit::Span {
            division: 1_000,
            bar: 1,
            group: 1
        },
        "frame 600 + 100 x 225 / 1,200 = 618.75"
    );
    assert_eq!(
        scene.hit(900.0, 0),
        Hit::Span {
            division: 1_000,
            bar: 1,
            group: 2
        }
    );
    // Past group 2's end there is nothing loaded in this view: no hit.
}

#[test]
fn bolt_6_a_hit_on_a_span_names_the_bar_whose_span_it_is() {
    // The same beat group in a later bar is a different span (FD H1): the 7/8
    // grid over three bars (2,625 frames each), the view on the end of bar 2 and
    // the start of bar 3.
    let setup = Setup::seven_eight();
    let tiles = setup.store(&[window(1, 3, &[1_000])]);
    let mut view = Viewport::for_range(frames(0), frames(3 * 2_625), 1_200);
    view.set_view(frames(2_625 + 2_400), frames(450));
    let scene = Scene::new(view, tiles, &[(1_000, RowState::Ticks)]);
    // Bar 2 ends at 5,250; bar 3 starts there and its group 1 is a span again.
    let bar_3 = scene.hit(1_000.0, 0);
    assert_eq!(
        bar_3,
        Hit::Span {
            division: 1_000,
            bar: 3,
            group: 1
        }
    );
}

#[test]
fn a_tick_beats_a_span_at_the_same_point_and_the_group_3_ticks_are_hit() {
    let setup = Setup::seven_eight();
    let tiles = setup.store(&[window(1, 1, &[1_000])]);
    let mut view = Viewport::for_range(frames(0), frames(2_625), 1_200);
    view.set_view(frames(1_425), frames(225));
    let scene = Scene::new(view, tiles, &[(1_000, RowState::Ticks)]);
    // Group 2 is hatched to x = 400; group 3's first tick is at x = 400.
    assert_eq!(
        scene.hit(200.0, 0),
        Hit::Span {
            division: 1_000,
            bar: 1,
            group: 2
        }
    );
    assert!(matches!(
        scene.hit(406.0, 0),
        Hit::Tick {
            division: 1_000,
            ..
        }
    ));
    assert!(matches!(
        scene.hit(400.0, 0),
        Hit::Tick {
            division: 1_000,
            ..
        }
    ));
    // 6 px between ticks: the point between two is a tick (within 6 px).
    assert!(matches!(scene.hit(403.0, 0), Hit::Tick { .. }));
}

#[test]
fn the_label_column_the_ruler_the_scrollbar_and_the_space_beyond_the_rows_hit_nothing() {
    let scene = Scene::two_bars();
    let input = HitInput {
        view: &scene.view,
        tiles: &scene.tiles,
        rows: &scene.rows,
        layout: &scene.layout,
    };
    let layout = &scene.layout;
    let row_middle = layout.row_top(3) + layout.row_height / 2.0;
    // The label column is a DOM element: the canvas does not hit it.
    assert_eq!(canvas_hit_test(&input, 20.0, row_middle), Hit::None);
    // The ruler, the scrollbar strip and below the canvas.
    let x = layout.label_width + 30.0;
    assert_eq!(canvas_hit_test(&input, x, 5.0), Hit::None, "the ruler");
    assert_eq!(
        canvas_hit_test(&input, x, layout.scrollbar_top() + 2.0),
        Hit::None,
        "the scrollbar"
    );
    assert_eq!(
        canvas_hit_test(&input, x, layout.height() + 50.0),
        Hit::None
    );
    assert_eq!(canvas_hit_test(&input, f64::NAN, row_middle), Hit::None);
    // Sanity: the same x on the row does hit.
    assert!(matches!(
        canvas_hit_test(&input, x, row_middle),
        Hit::Tick { .. }
    ));
}

// ---- SC3, NFR10.4: sanitized event values -----------------------------------------

#[test]
fn a_press_needs_finite_coordinates_inside_the_canvas_box() {
    assert_eq!(
        sanitize_press(10.7, 20.2, BOX),
        Some((10, 20)),
        "whole pixels, rounded down"
    );
    assert_eq!(sanitize_press(0.0, 0.0, BOX), Some((0, 0)));
    for (x, y) in [
        (f64::NAN, 5.0),
        (5.0, f64::NAN),
        (f64::INFINITY, 5.0),
        (5.0, f64::NEG_INFINITY),
        (-0.5, 5.0),
        (5.0, -1.0),
        (1_350.0, 5.0),
        (5.0, 400.0),
        (1e300, 5.0),
    ] {
        assert_eq!(sanitize_press(x, y, BOX), None, "({x}, {y})");
    }
}

#[test]
fn during_a_gesture_the_pointer_may_leave_the_box_and_is_clamped() {
    let (x, y) = sanitize_drag(-50.0, 100.0, BOX).expect("clamped");
    assert_eq!((x, y), (0, 100));
    let (x, y) = sanitize_drag(5_000.0, 9_000.0, BOX).expect("clamped");
    assert!((1_349..=1_350).contains(&x), "{x}");
    assert!((399..=400).contains(&y), "{y}");
    assert_eq!(sanitize_drag(f64::NAN, 1.0, BOX), None, "ignored");
    assert_eq!(sanitize_drag(1.0, f64::INFINITY, BOX), None, "ignored");
    assert_eq!(sanitize_drag(12.9, 7.1, BOX), Some((12, 7)));
}

#[test]
fn a_wheel_notch_needs_a_finite_nonzero_delta_inside_the_box_and_only_the_sign_counts() {
    let notch = |delta| sanitize_wheel(300.0, 100.0, delta, BOX);
    assert_eq!(
        notch(-1.0),
        Some(WheelStep {
            x: 300,
            y: 100,
            zoom_in: true
        }),
        "scroll up"
    );
    assert_eq!(notch(-120.0), notch(-1.0), "the magnitude is ignored");
    assert_eq!(
        notch(53.0),
        Some(WheelStep {
            x: 300,
            y: 100,
            zoom_in: false
        }),
        "scroll down"
    );
    for delta in [0.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(notch(delta), None, "deltaY {delta}");
    }
    assert_eq!(
        sanitize_wheel(-1.0, 100.0, -1.0, BOX),
        None,
        "outside the box"
    );
    assert_eq!(
        sanitize_wheel(300.0, 4_000.0, -1.0, BOX),
        None,
        "outside the box"
    );
    assert_eq!(sanitize_wheel(f64::NAN, 100.0, -1.0, BOX), None);
}

#[test]
fn the_track_width_is_whole_css_pixels_rounded_down_and_below_one_draws_nothing() {
    assert_eq!(sanitize_track_width(1_200.9), Some(1_200));
    assert_eq!(sanitize_track_width(1.0), Some(1));
    assert_eq!(sanitize_track_width(320.0), Some(320));
    for width in [0.5, 0.0, -3.0, f64::NAN, f64::INFINITY] {
        assert_eq!(sanitize_track_width(width), None, "{width}");
    }
}
