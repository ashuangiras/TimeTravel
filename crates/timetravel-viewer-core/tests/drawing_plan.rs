//! The drawing plan: a pure list of shapes for a view (FD T1, T2, T7 to T11;
//! scenarios 19, 28 to 28e, 20; AC7.1.2, AC7.2.3 drawing, AC7.3.6, AC7.5.2,
//! AC7.5.5, AC7.5.6, AC7.5.8; NFR6.2, NFR10.2, NFR10.6). Written before the
//! behaviour: against the stub these fail.

mod common;

use std::mem::discriminant;

use common::{Setup, exact, frac, frames, near, window};
use timetravel_viewer_core::{
    Action, DrawingInput, FocusMark, Layout, OverBudgetKind, Plan, PositionKey, RowPlan,
    RowSegment, RowState, Shape, TickRef, TileStore, Viewport, drawing_plan, texts,
};

const FIVE: [u64; 5] = [2, 3, 4, 5, 6];

fn row(division: u64, state: RowState, first_bar: u64, last_bar: u64) -> RowPlan {
    RowPlan {
        division,
        segments: vec![RowSegment {
            first_bar,
            last_bar,
            state,
        }],
    }
}

fn plan_of(rows: Vec<RowPlan>, last_bar: u64) -> Plan {
    Plan {
        action: Action::Reuse,
        rows,
        visible_bars: Some((1, last_bar)),
        ruler_wanted: last_bar <= 16,
    }
}

/// Everything the drawing reads.
struct Scene {
    view: Viewport,
    tiles: TileStore,
    plan: Plan,
    previous: bool,
    focus: Option<FocusMark>,
    selection: Option<TickRef>,
}

impl Scene {
    fn shapes(&self) -> Vec<Shape> {
        let layout = Layout {
            track_width: 1_200.0,
            ..Layout::STANDARD
        }
        .with_rows(self.plan.rows.len());
        drawing_plan(&DrawingInput {
            view: &self.view,
            tiles: &self.tiles,
            plan: &self.plan,
            layout: &layout,
            previous: self.previous,
            focus: self.focus.as_ref(),
            selection: self.selection.as_ref(),
        })
        .shapes
    }

    /// The two-bar defaults at Fit, the five rows showing ticks.
    fn two_bars() -> Self {
        let tiles = Setup::standard().store(&[window(1, 2, &FIVE)]);
        let rows = FIVE
            .iter()
            .map(|&d| row(d, RowState::Ticks, 1, 2))
            .collect();
        Self {
            view: Viewport::for_range(frames(0), frames(192_000), 1_200),
            tiles,
            plan: plan_of(rows, 2),
            previous: false,
            focus: None,
            selection: None,
        }
    }

    /// Scenario 28: 7/8 grouped 2+2+3 at 1,500 Hz, a 1,000 row, one bar of 2,625
    /// frames, the view `origin` to `origin + 225`.
    fn seven_eight(origin: i128) -> Self {
        let tiles = Setup::seven_eight().store(&[window(1, 1, &[1_000])]);
        let mut view = Viewport::for_range(frames(0), frames(2_625), 1_200);
        view.set_view(frames(origin), frames(225));
        Self {
            view,
            tiles,
            plan: plan_of(vec![row(1_000, RowState::Ticks, 1, 1)], 1),
            previous: false,
            focus: None,
            selection: None,
        }
    }
}

fn tick_xs(shapes: &[Shape], division: u64) -> Vec<f64> {
    shapes
        .iter()
        .filter_map(|shape| match shape {
            Shape::Tick { division: d, x, .. } if *d == division => Some(*x),
            _ => None,
        })
        .collect()
}

fn hatched(shapes: &[Shape]) -> Vec<(u64, f64, f64, String)> {
    shapes
        .iter()
        .filter_map(|shape| match shape {
            Shape::Hatched {
                group,
                x0,
                x1,
                text,
                ..
            } => Some((*group, *x0, *x1, text.clone())),
            _ => None,
        })
        .collect()
}

fn key_at(tiles: &TileStore, division: u64, frame: i128) -> PositionKey {
    tiles
        .visible_ticks(division, &frames(frame), &frames(frame + 1))
        .first()
        .unwrap_or_else(|| panic!("no tick at {frame} on 1/{division}"))
        .key()
        .clone()
}

fn tick_ref(tiles: &TileStore, division: u64, frame: i128) -> TickRef {
    TickRef {
        coordinate: key_at(tiles, division, frame),
        division: u32::try_from(division).expect("a small division"),
    }
}

// ---- the ruler and the rows' ticks --------------------------------------------------

#[test]
fn the_overview_draws_the_ruler_the_row_labels_and_every_tick_at_its_exact_pixel() {
    let shapes = Scene::two_bars().shapes();
    let bars: Vec<_> = shapes
        .iter()
        .filter_map(|shape| match shape {
            Shape::RulerBar { x, label } => Some((label.as_str(), *x)),
            _ => None,
        })
        .collect();
    assert_eq!(bars, [("Bar 1", 0.0), ("Bar 2", 600.0)]);
    let beats: Vec<_> = shapes
        .iter()
        .filter_map(|shape| match shape {
            Shape::RulerBeat { x, label } => Some((label.clone(), *x)),
            _ => None,
        })
        .collect();
    assert_eq!(beats.len(), 8);
    assert_eq!(beats[1], ("2".to_owned(), 150.0));
    let labels: Vec<_> = shapes
        .iter()
        .filter_map(|shape| match shape {
            Shape::RowLabel { division, text } => Some((*division, text.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(labels.len(), 5);
    assert_eq!(labels[3], (5, "1/5 beat".to_owned()));
    assert_eq!(tick_xs(&shapes, 6).len(), 48);
    assert_eq!(tick_xs(&shapes, 5).len(), 40);
    assert!(
        exact(tick_xs(&shapes, 6)[1], 25.0),
        "frame 4,000 of 192,000 on 1,200 px"
    );
    assert!(exact(tick_xs(&shapes, 5)[1], 30.0), "frame 4,800");
}

#[test]
fn ac7_2_1_the_half_beat_tick_at_frame_12000_sits_at_the_same_x_on_every_row_that_reaches_it() {
    // Frame 12,000 of 192,000 on 1,200 px is pixel 75: the 1/2, 1/4 and 1/6 rows
    // draw a tick there (their 2nd, 3rd and 4th ticks); the 1/3 and 1/5 rows do not.
    let shapes = Scene::two_bars().shapes();
    let at = |division: u64, index: usize| tick_xs(&shapes, division)[index];
    for (division, index) in [(2, 1), (4, 2), (6, 3)] {
        assert!(
            exact(at(division, index), 75.0),
            "1/{division} reaches 12,000"
        );
    }
    for division in [3, 5] {
        assert!(
            !tick_xs(&shapes, division).iter().any(|&x| exact(x, 75.0)),
            "1/{division} has no tick at 12,000"
        );
    }
}

#[test]
fn beat_labels_are_hidden_and_the_ruler_says_so_when_beats_are_closer_than_4_px() {
    // A hundred bars on 1,200 px: a beat is 3 px.
    let tiles = Setup::standard().store(&[window(1, 100, &[])]);
    let scene = Scene {
        view: Viewport::for_range(frames(0), frames(9_600_000), 1_200),
        tiles,
        plan: plan_of(vec![], 100),
        previous: false,
        focus: None,
        selection: None,
    };
    let shapes = scene.shapes();
    let note = shapes.iter().find_map(|shape| match shape {
        Shape::BeatLabelsHidden { text } => Some(text.clone()),
        _ => None,
    });
    assert_eq!(note, Some(texts::beat_labels_hidden()));
    assert!(
        !shapes
            .iter()
            .any(|shape| matches!(shape, Shape::RulerBeat { .. }))
    );
    assert!(
        shapes
            .iter()
            .any(|shape| matches!(shape, Shape::RulerBar { .. }))
    );
    // Beats 150 px apart need no note.
    assert!(
        !Scene::two_bars()
            .shapes()
            .iter()
            .any(|shape| matches!(shape, Shape::BeatLabelsHidden { .. }))
    );
}

// ---- every row state is distinct in shape and in text -----------------------------

fn ruler_frames(shapes: &[Shape]) -> Vec<(bool, f64, String)> {
    shapes
        .iter()
        .filter_map(|shape| match shape {
            Shape::RulerFrame { x, beat, label } => Some((*beat, *x, label.clone())),
            _ => None,
        })
        .collect()
}

#[test]
fn a6_a_view_of_16_bars_or_fewer_labels_the_ruler_with_exact_frames_where_they_fit() {
    // Two bars on 1,200 px: a bar is 600 px and a beat 150 px, so every label fits.
    let frames_shown = ruler_frames(&Scene::two_bars().shapes());
    assert_eq!(frames_shown.len(), 2 + 8, "two bars and eight beats");
    assert_eq!(frames_shown[0], (false, 0.0, "0".to_owned()));
    assert!(frames_shown.contains(&(false, 600.0, "96,000".to_owned())));
    assert!(frames_shown.contains(&(true, 150.0, "24,000".to_owned())));
}

#[test]
fn a6_a_frame_that_is_not_whole_is_written_exactly_never_rounded() {
    // 128 BPM at 44.1 kHz: bar 2 starts at frame 82,687.5 (`bar` is not used here).
    let setup = Setup {
        tempo: "128",
        rate: 44_100,
        bar: 82_687,
        ..Setup::standard()
    };
    let tiles = setup.store(&[window(1, 2, &[2])]);
    let view = Viewport::for_range(frames(0), frames(165_375), 1_200);
    let scene = Scene {
        view,
        tiles,
        plan: plan_of(vec![row(2, RowState::Ticks, 1, 2)], 2),
        previous: false,
        focus: None,
        selection: None,
    };
    let labels: Vec<String> = ruler_frames(&scene.shapes())
        .into_iter()
        .filter(|(beat, _, _)| !beat)
        .map(|(_, _, label)| label)
        .collect();
    assert_eq!(labels, ["0", "82,687 + 1/2"]);
}

#[test]
fn a6_more_than_16_bars_in_view_show_bar_numbers_and_no_frames() {
    let tiles = Setup::standard().store(&[window(1, 20, &[])]);
    let scene = Scene {
        view: Viewport::for_range(frames(0), frames(20 * 96_000), 1_200),
        tiles,
        plan: plan_of(vec![], 20),
        previous: false,
        focus: None,
        selection: None,
    };
    let shapes = scene.shapes();
    assert!(ruler_frames(&shapes).is_empty(), "no frames beyond 16 bars");
    assert!(
        shapes
            .iter()
            .any(|shape| matches!(shape, Shape::RulerBar { label, .. } if label == "Bar 1"))
    );
}

#[test]
fn a6_a_frame_label_that_does_not_fit_before_the_next_mark_is_left_out() {
    // Sixteen bars on 1,200 px: a bar is 75 px and a beat 18.75 px, too narrow
    // for a beat number and a frame label.
    let tiles = Setup::standard().store(&[window(1, 16, &[])]);
    let scene = Scene {
        view: Viewport::for_range(frames(0), frames(16 * 96_000), 720),
        tiles,
        plan: plan_of(vec![], 16),
        previous: false,
        focus: None,
        selection: None,
    };
    let layout_wide = scene.shapes();
    assert!(
        ruler_frames(&layout_wide).iter().all(|(beat, _, _)| !beat),
        "no beat frame fits at this width"
    );
}

// ---- every row state is distinct in shape and in text -----------------------------

#[test]
fn every_row_state_has_its_own_shape_and_its_own_words() {
    let tiles = Setup::standard().store(&[window(1, 2, &FIVE)]);
    let over = |kind, text: String| RowState::OverBudget { kind, text };
    let rows = vec![
        row(2, RowState::Ticks, 1, 2),
        row(3, RowState::Dense, 1, 2),
        row(4, RowState::Waiting, 1, 2),
        row(5, RowState::LoadFailed, 1, 2),
        row(
            24_000,
            over(
                OverBudgetKind::TooBigOnItsOwn,
                texts::too_big_on_its_own(24_000, 96_004),
            ),
            1,
            2,
        ),
        row(
            2_490,
            over(
                OverBudgetKind::LeftOutForNow,
                texts::left_out_for_now(10_044),
            ),
            1,
            2,
        ),
        row(
            7,
            over(OverBudgetKind::TooMuchOpen, texts::too_much_open()),
            1,
            2,
        ),
    ];
    let scene = Scene {
        view: Viewport::for_range(frames(0), frames(192_000), 1_200),
        tiles,
        plan: plan_of(rows, 2),
        previous: false,
        focus: None,
        selection: None,
    };
    let shapes = scene.shapes();
    let of = |division: u64| -> Vec<&Shape> {
        shapes
            .iter()
            .filter(|shape| match shape {
                Shape::DensityBand { division: d, .. }
                | Shape::Waiting { division: d, .. }
                | Shape::LoadFailed { division: d, .. }
                | Shape::OverBudget { division: d, .. } => *d == division,
                _ => false,
            })
            .collect()
    };
    assert!(!tick_xs(&shapes, 2).is_empty(), "the ticks row draws ticks");
    assert!(of(2).is_empty(), "and no state marker");
    let dense = of(3);
    assert_eq!(
        dense,
        [&Shape::DensityBand {
            division: 3,
            text: texts::dense()
        }]
    );
    assert_eq!(
        of(4),
        [&Shape::Waiting {
            division: 4,
            x0: 0.0,
            x1: 1_200.0,
            text: texts::waiting()
        }]
    );
    assert_eq!(
        of(5),
        [&Shape::LoadFailed {
            division: 5,
            x0: 0.0,
            x1: 1_200.0,
            text: texts::load_failed()
        }]
    );
    let kinds: Vec<_> = [24_000, 2_490, 7]
        .iter()
        .map(|&division| match of(division).as_slice() {
            [
                Shape::OverBudget {
                    kind, text, x0, x1, ..
                },
            ] => {
                assert_eq!((*x0, *x1), (0.0, 1_200.0));
                (*kind, text.clone())
            }
            other => panic!("row {division}: {other:?}"),
        })
        .collect();
    assert_eq!(
        kinds,
        [
            (
                OverBudgetKind::TooBigOnItsOwn,
                texts::too_big_on_its_own(24_000, 96_004)
            ),
            (
                OverBudgetKind::LeftOutForNow,
                texts::left_out_for_now(10_044)
            ),
            (OverBudgetKind::TooMuchOpen, texts::too_much_open()),
        ]
    );
    // No state but "ticks" draws a tick, and the shapes differ by kind.
    for division in [3, 4, 5, 24_000, 2_490, 7] {
        assert!(tick_xs(&shapes, division).is_empty(), "row {division}");
    }
    let state_shapes = [dense[0], of(4)[0], of(5)[0], of(24_000)[0]];
    for (index, shape) in state_shapes.iter().enumerate() {
        for other in &state_shapes[index + 1..] {
            assert_ne!(discriminant(*shape), discriminant(*other));
        }
    }
}

#[test]
fn text_from_the_plan_is_carried_as_plain_text_and_never_interpreted() {
    let tiles = Setup::standard().store(&[window(1, 2, &FIVE)]);
    let nasty = "<img src=x onerror=alert(1)> & \"quoted\"";
    let rows = vec![row(
        9,
        RowState::OverBudget {
            kind: OverBudgetKind::LeftOutForNow,
            text: nasty.to_owned(),
        },
        1,
        2,
    )];
    let scene = Scene {
        view: Viewport::for_range(frames(0), frames(192_000), 1_200),
        tiles,
        plan: plan_of(rows, 2),
        previous: false,
        focus: None,
        selection: None,
    };
    assert!(scene.shapes().iter().any(|shape| matches!(
        shape,
        Shape::OverBudget { text, .. } if text == nasty
    )));
}

#[test]
fn a_waiting_row_with_no_tile_yet_draws_its_dotted_baseline() {
    // Before the first answer: no tiles, rows waiting, nothing else drawn.
    let rows = FIVE
        .iter()
        .map(|&d| row(d, RowState::Waiting, 1, 2))
        .collect();
    let scene = Scene {
        view: Viewport::for_range(frames(0), frames(192_000), 1_200),
        tiles: TileStore::new(),
        plan: plan_of(rows, 2),
        previous: false,
        focus: None,
        selection: None,
    };
    let shapes = scene.shapes();
    let waiting = shapes
        .iter()
        .filter(|shape| matches!(shape, Shape::Waiting { .. }))
        .count();
    assert_eq!(waiting, 5);
    assert!(
        !shapes
            .iter()
            .any(|shape| matches!(shape, Shape::Tick { .. }))
    );
}

#[test]
fn a_row_with_two_spans_draws_each_span_over_its_own_bars() {
    // Scenario 16 and 29: bars 1 and 2 loaded, bars 3 and 4 waiting or failed.
    let tiles = Setup::standard().store(&[window(1, 2, &FIVE)]);
    let mut view = Viewport::for_range(frames(0), frames(4 * 96_000), 1_200);
    view.set_view(frames(0), frames(4 * 96_000));
    let rows = vec![RowPlan {
        division: 3,
        segments: vec![
            RowSegment {
                first_bar: 1,
                last_bar: 2,
                state: RowState::Ticks,
            },
            RowSegment {
                first_bar: 3,
                last_bar: 4,
                state: RowState::LoadFailed,
            },
        ],
    }];
    let scene = Scene {
        view,
        tiles,
        plan: plan_of(rows, 4),
        previous: false,
        focus: None,
        selection: None,
    };
    let shapes = scene.shapes();
    let failed: Vec<_> = shapes
        .iter()
        .filter_map(|shape| match shape {
            Shape::LoadFailed { x0, x1, .. } => Some((*x0, *x1)),
            _ => None,
        })
        .collect();
    assert_eq!(failed, [(600.0, 1_200.0)], "bars 3 and 4 of 4");
    assert_eq!(
        tick_xs(&shapes, 3).len(),
        24,
        "3 a beat, 4 beats, bars 1 and 2"
    );
}

// ---- unavailable spans: scenario 28 -------------------------------------------------

#[test]
fn scenario_28a_group_1_fills_the_row_as_one_hatched_explained_span_and_no_ticks() {
    let shapes = Scene::seven_eight(0).shapes();
    let explanation = texts::unavailable(1_000, &frac(3, 4));
    assert_eq!(hatched(&shapes), [(1, 0.0, 1_200.0, explanation)]);
    assert!(tick_xs(&shapes, 1_000).is_empty());
}

#[test]
fn scenario_28b_both_spans_are_visible_and_distinct_with_the_boundary_at_x_800() {
    let shapes = Scene::seven_eight(600).shapes();
    let found = hatched(&shapes);
    assert_eq!(found.len(), 2);
    assert_eq!(
        (found[0].0, found[0].1, found[0].2),
        (1, 0.0, 800.0),
        "600 to 750"
    );
    assert_eq!(
        (found[1].0, found[1].1, found[1].2),
        (2, 800.0, 1_200.0),
        "750 to 825"
    );
    assert_ne!(found[0].0, found[1].0, "distinct groups");
    assert!(
        found.iter().all(|span| !span.3.is_empty()),
        "each has its explanation"
    );
    assert!(tick_xs(&shapes, 1_000).is_empty());
}

#[test]
fn scenario_28c_group_2_ends_hatched_and_134_ticks_of_group_3_are_6_px_apart() {
    let shapes = Scene::seven_eight(1_425).shapes();
    let found = hatched(&shapes);
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].0, found[0].1, found[0].2), (2, 0.0, 400.0));
    let ticks = tick_xs(&shapes, 1_000);
    assert_eq!(ticks.len(), 134, "1,500 + 1.125 k for k = 0 to 133");
    assert!(exact(ticks[0], 400.0));
    assert!(exact(ticks[1] - ticks[0], 6.0));
    assert!(exact(ticks[133], 1_198.0), "frame 1,649.625");
}

#[test]
fn scenario_28d_200_ticks_of_group_3_are_drawn_and_no_hatched_span() {
    let shapes = Scene::seven_eight(2_400).shapes();
    assert!(hatched(&shapes).is_empty());
    let ticks = tick_xs(&shapes, 1_000);
    assert_eq!(ticks.len(), 200, "225 / 1.125");
    assert!(
        exact(ticks[199], 1_194.0),
        "frame 2,623.875, the last before 2,625"
    );
}

#[test]
fn a_row_that_is_a_density_band_draws_no_hatched_span_even_over_unavailable_groups() {
    let mut scene = Scene::seven_eight(0);
    scene.plan = plan_of(vec![row(1_000, RowState::Dense, 1, 1)], 1);
    let shapes = scene.shapes();
    assert!(hatched(&shapes).is_empty());
    assert!(
        shapes
            .iter()
            .any(|shape| matches!(shape, Shape::DensityBand { .. }))
    );
}

#[test]
fn scenario_28e_a_division_of_24_001_at_48_khz_draws_only_the_over_budget_marker() {
    let tiles = Setup::standard().store(&[window(1, 2, &[])]);
    let text = texts::too_big_on_its_own(24_001, 96_008);
    let rows = vec![row(
        24_001,
        RowState::OverBudget {
            kind: OverBudgetKind::TooBigOnItsOwn,
            text: text.clone(),
        },
        1,
        1,
    )];
    let mut view = Viewport::for_range(frames(0), frames(192_000), 1_200);
    view.set_view(frames(0), frames(200));
    let scene = Scene {
        view,
        tiles,
        plan: plan_of(rows, 1),
        previous: false,
        focus: None,
        selection: None,
    };
    let shapes = scene.shapes();
    assert!(shapes.iter().any(|shape| matches!(
        shape,
        Shape::OverBudget { kind: OverBudgetKind::TooBigOnItsOwn, text: found, .. } if *found == text
    )));
    assert!(tick_xs(&shapes, 24_001).is_empty());
    assert!(hatched(&shapes).is_empty());
}

// ---- previous result, the scrollbar, the supplied focus and selection -----------------

#[test]
fn a_previous_result_has_a_solid_border_a_full_strength_label_and_a_grid_at_75_percent() {
    let mut scene = Scene::two_bars();
    scene.previous = true;
    let shapes = scene.shapes();
    assert!(shapes.contains(&Shape::PreviousBorder));
    assert!(shapes.contains(&Shape::PreviousLabel {
        text: texts::previous_result()
    }));
    assert!(shapes.contains(&Shape::GridStrength { percent: 75 }));
    // A successful update removes all three.
    scene.previous = false;
    let shapes = scene.shapes();
    assert!(!shapes.contains(&Shape::PreviousBorder));
    assert!(
        !shapes
            .iter()
            .any(|shape| matches!(shape, Shape::PreviousLabel { .. }))
    );
    assert!(shapes.contains(&Shape::GridStrength { percent: 100 }));
}

#[test]
fn the_scrollbar_thumb_follows_the_view() {
    let mut view = Viewport::for_range(frames(0), frames(960_000), 1_200);
    view.set_view(frames(192_000), frames(192_000));
    let scene = Scene {
        view,
        tiles: TileStore::new(),
        plan: plan_of(vec![], 10),
        previous: false,
        focus: None,
        selection: None,
    };
    assert!(scene.shapes().contains(&Shape::ScrollbarThumb {
        x: 240.0,
        width: 240.0
    }));
}

#[test]
fn the_supplied_focus_and_selection_are_drawn_as_given_and_x_marks_both() {
    let mut scene = Scene::two_bars();
    let at_4800 = tick_ref(&scene.tiles, 5, 4_800);
    scene.focus = Some(FocusMark::Tick(at_4800.clone()));
    scene.selection = Some(at_4800);
    let shapes = scene.shapes();
    assert!(shapes.contains(&Shape::FocusBracket {
        division: 5,
        x: 30.0
    }));
    assert!(shapes.contains(&Shape::SelectionMarker {
        division: 5,
        x: 30.0,
        also_focused: true
    }));
    assert!(shapes.contains(&Shape::GuideLine { x: 30.0 }));
    assert!(
        shapes.iter().any(
            |shape| matches!(shape, Shape::Tick { division: 5, x, tall: true } if exact(*x, 30.0))
        ),
        "the selected tick is taller"
    );
    // Focus and selection on different ticks.
    scene.selection = Some(tick_ref(&scene.tiles, 6, 4_000));
    let shapes = scene.shapes();
    assert!(shapes.contains(&Shape::SelectionMarker {
        division: 6,
        x: 25.0,
        also_focused: false
    }));
    assert!(shapes.contains(&Shape::FocusBracket {
        division: 5,
        x: 30.0
    }));
    assert!(shapes.contains(&Shape::GuideLine { x: 25.0 }));
}

#[test]
fn a_supplied_tick_outside_the_view_or_not_loaded_draws_nothing_and_changes_no_text() {
    let mut scene = Scene::two_bars();
    let before = Scene::two_bars().shapes();
    // In bar 2 while the view shows bar 1 only.
    let in_bar_2 = tick_ref(&scene.tiles, 5, 100_800);
    scene.view.set_view(frames(0), frames(96_000));
    scene.selection = Some(in_bar_2.clone());
    scene.focus = Some(FocusMark::Tick(in_bar_2));
    let shapes = scene.shapes();
    assert!(!shapes.iter().any(|shape| matches!(
        shape,
        Shape::SelectionMarker { .. } | Shape::FocusBracket { .. } | Shape::GuideLine { .. }
    )));
    assert!(
        shapes
            .iter()
            .any(|shape| matches!(shape, Shape::Tick { .. })),
        "the rows still draw"
    );
    // Not loaded at all: a coordinate from a tile that is not in the store.
    let elsewhere = Setup::standard().store(&[window(7, 1, &[2])]);
    scene.view.fit_range();
    scene.selection = Some(tick_ref(&elsewhere, 2, 576_000));
    scene.focus = None;
    let shapes = scene.shapes();
    assert!(!shapes.iter().any(|shape| matches!(
        shape,
        Shape::SelectionMarker { .. } | Shape::GuideLine { .. }
    )));
    let texts_of = |shapes: &[Shape]| -> Vec<String> {
        shapes
            .iter()
            .filter_map(|shape| match shape {
                Shape::RowLabel { text, .. } | Shape::DensityBand { text, .. } => {
                    Some(text.clone())
                }
                _ => None,
            })
            .collect()
    };
    assert_eq!(
        texts_of(&shapes),
        texts_of(&before),
        "the supplied text is unchanged"
    );
}

// ---- the single-frame inset: scenario 19 -------------------------------------------

#[test]
fn scenario_19_at_the_floor_the_inset_marks_every_frame_in_view_and_labels_the_ticks() {
    let mut scene = Scene::two_bars();
    scene.view.set_view(frames(3_990), frac(375, 8));
    let shapes = scene.shapes();
    assert!(shapes.contains(&Shape::InsetHeading {
        text: "Single-frame zoom".to_owned()
    }));
    let marks: Vec<(i128, f64, Option<String>, bool)> = shapes
        .iter()
        .filter_map(|shape| match shape {
            Shape::FrameMark {
                x,
                frame,
                label,
                has_tick,
            } => Some((*frame, *x, label.clone(), *has_tick)),
            _ => None,
        })
        .collect();
    assert_eq!(marks.len(), 47, "frames 3,990 to 4,036");
    let at = |frame: i128| marks.iter().find(|mark| mark.0 == frame).expect("a mark");
    assert!(near(at(3_999).1, 230.4));
    assert!(near(at(4_000).1, 256.0));
    assert!(near(at(4_001).1, 281.6));
    assert!(
        at(4_000).3 && !at(3_999).3 && !at(4_001).3,
        "the 1/6 tick is on frame 4,000"
    );
    assert_eq!(
        at(4_000).2.as_deref(),
        Some("4,000"),
        "a tick's frame is always labelled"
    );
    // The tick itself is drawn at the same pixel.
    assert!(tick_xs(&shapes, 6).iter().any(|x| near(*x, 256.0)));
}

#[test]
fn above_the_floor_there_is_no_inset() {
    let shapes = Scene::two_bars().shapes();
    assert!(!tick_xs(&shapes, 6).is_empty(), "the rows draw their ticks");
    assert!(
        !shapes
            .iter()
            .any(|shape| matches!(shape, Shape::FrameMark { .. } | Shape::InsetHeading { .. }))
    );
}

#[test]
fn the_drawing_plan_is_a_pure_function_of_the_state() {
    let first = Scene::seven_eight(1_425).shapes();
    let second = Scene::seven_eight(1_425).shapes();
    assert_eq!(first, second);
    assert!(!first.is_empty());
}

// ---- Bolt 6, Step 5: the focus mark has three shapes (FD F1, F4, P2, P4) -----------------
// Written before the behaviour: against the stub these fail.

fn focus_shapes(shapes: &[Shape]) -> Vec<&Shape> {
    shapes
        .iter()
        .filter(|shape| {
            matches!(
                shape,
                Shape::FocusBracket { .. }
                    | Shape::FocusSpanBracket { .. }
                    | Shape::FocusStatusBracket { .. }
            )
        })
        .collect()
}

fn span_mark(division: u64, group: u64) -> FocusMark {
    FocusMark::Span {
        division,
        bar: 1,
        group,
    }
}

#[test]
fn focus_a_span_is_bracketed_around_its_hatched_area_clipped_to_the_track() {
    // Scenario 28b's view [600, 825): group 1 is hatched from 0 to 800 px, group 2
    // from 800 px to the end of the track.
    let mut scene = Scene::seven_eight(600);
    scene.focus = Some(span_mark(1_000, 1));
    let shapes = scene.shapes();
    assert_eq!(
        focus_shapes(&shapes),
        [&Shape::FocusSpanBracket {
            division: 1_000,
            x0: 0.0,
            x1: 800.0
        }]
    );
    scene.focus = Some(span_mark(1_000, 2));
    let shapes = scene.shapes();
    assert_eq!(
        focus_shapes(&shapes),
        [&Shape::FocusSpanBracket {
            division: 1_000,
            x0: 800.0,
            x1: 1_200.0
        }],
        "group 2 runs to 1,500 but the bracket stops at the track's end"
    );
}

#[test]
fn focus_a_span_out_of_view_or_in_a_dense_row_draws_nothing_and_changes_no_text() {
    // Group 1 (0 to 750) is out of the view [1,425, 1,650).
    let mut scene = Scene::seven_eight(1_425);
    let before = scene.shapes();
    scene.focus = Some(span_mark(1_000, 1));
    assert_eq!(scene.shapes(), before, "not drawn when out of view");
    // A density band shows no spans, so a span is not a stop there (P5).
    let mut dense = Scene::seven_eight(0);
    dense.plan = plan_of(vec![row(1_000, RowState::Dense, 1, 1)], 1);
    let before = dense.shapes();
    dense.focus = Some(span_mark(1_000, 1));
    assert_eq!(dense.shapes(), before);
}

#[test]
fn focus_a_status_is_bracketed_around_the_rows_label_cell_even_with_nothing_in_view() {
    // The row's text is spoken and shown outside the canvas; only the bracket is
    // drawn, around the label cell.
    let mut scene = Scene::two_bars();
    scene.view.set_view(frames(1_000), frames(164));
    scene.focus = Some(FocusMark::Status { division: 3 });
    let shapes = scene.shapes();
    assert_eq!(
        focus_shapes(&shapes),
        [&Shape::FocusStatusBracket { division: 3 }]
    );
    // A row that is not in the plan (removed) has no cell to bracket.
    scene.focus = Some(FocusMark::Status { division: 9 });
    assert!(focus_shapes(&scene.shapes()).is_empty());
}

#[test]
fn focus_the_three_shapes_are_distinct_and_only_a_tick_can_be_the_selected_one_x() {
    let tick = Shape::FocusBracket {
        division: 5,
        x: 30.0,
    };
    let span = Shape::FocusSpanBracket {
        division: 5,
        x0: 0.0,
        x1: 10.0,
    };
    let status = Shape::FocusStatusBracket { division: 5 };
    assert_ne!(discriminant(&tick), discriminant(&span));
    assert_ne!(discriminant(&span), discriminant(&status));
    assert_ne!(discriminant(&tick), discriminant(&status));
    // With a tick selected, a focus on a status or a span is never `[X]`.
    let mut scene = Scene::two_bars();
    scene.selection = Some(tick_ref(&scene.tiles, 5, 4_800));
    scene.focus = Some(FocusMark::Status { division: 5 });
    let shapes = scene.shapes();
    assert!(shapes.contains(&Shape::SelectionMarker {
        division: 5,
        x: 30.0,
        also_focused: false
    }));
    assert_eq!(
        focus_shapes(&shapes),
        [&Shape::FocusStatusBracket { division: 5 }]
    );
    // A focus on the selected tick itself is `[X]` (U1, the project note).
    scene.focus = Some(FocusMark::Tick(tick_ref(&scene.tiles, 5, 4_800)));
    let shapes = scene.shapes();
    assert!(shapes.contains(&Shape::SelectionMarker {
        division: 5,
        x: 30.0,
        also_focused: true
    }));
}
