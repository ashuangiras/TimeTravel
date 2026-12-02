//! What the page asks of `ViewerState` for the timeline (Bolt 5, steps 16 to
//! 18): the drawing plan, the hit published once per click, the pointer
//! operations on the view, the track width, the pinned selection tile and the
//! row words. The checks that run in the page are in measure/browser-checks.mjs.
//! FD T1 to T12, W4, R4; AC7.3.1, AC7.3.2, AC7.3.6, AC7.4.1.

use timetravel_viewer_core::{
    Bridge, BridgeAnswer, Hit, Layout, Ratio, SettingsDraft, Shape, ViewerState, WheelStep,
    sanitize_wheel,
};

struct RealBridge;

impl Bridge for RealBridge {
    fn call(&mut self, request_text: &str) -> BridgeAnswer {
        BridgeAnswer::Document(timetravel_bridge::handle_request(request_text))
    }
}

fn opened() -> ViewerState {
    let mut viewer = ViewerState::new();
    viewer.settings = SettingsDraft::default();
    viewer.set_track_width(720);
    viewer.submit(&mut RealBridge).expect("sent");
    viewer
}

fn settle(viewer: &mut ViewerState) {
    while let Some(outgoing) = viewer.next_outgoing() {
        let answer = RealBridge.call(&outgoing.text);
        viewer.receive(outgoing.id, answer);
    }
}

fn point(viewer: &ViewerState, row: usize, frame: i128) -> (f64, f64) {
    let layout = viewer.layout();
    let view = viewer.viewport().expect("a view");
    let x = layout.label_width + view.x(&Ratio::from_int(frame), layout.track_width);
    (x, layout.row_top(row) + layout.row_height / 2.0)
}

fn ticks_of(viewer: &ViewerState, division: u64) -> usize {
    viewer
        .drawing()
        .shapes
        .iter()
        .filter(|shape| matches!(shape, Shape::Tick { division: d, .. } if *d == division))
        .count()
}

#[test]
fn the_drawing_of_the_opened_grid_has_the_ruler_the_five_rows_and_the_scrollbar() {
    let viewer = opened();
    let shapes = viewer.drawing().shapes;
    assert!(
        shapes
            .iter()
            .any(|shape| matches!(shape, Shape::RulerBar { label, .. } if label == "Bar 2"))
    );
    for division in 2..=6 {
        assert!(ticks_of(&viewer, division) > 0, "1/{division} has ticks");
    }
    assert!(
        shapes
            .iter()
            .any(|shape| matches!(shape, Shape::ScrollbarThumb { .. }))
    );
    assert!(
        !shapes
            .iter()
            .any(|shape| matches!(shape, Shape::InsetHeading { .. })),
        "the overview is not at the floor"
    );
}

#[test]
fn the_layout_follows_the_track_width_and_grows_the_inset_at_the_floor() {
    let mut viewer = opened();
    assert!((viewer.layout().track_width - 720.0).abs() < 1e-9);
    viewer.set_track_width(300);
    assert!((viewer.layout().track_width - 300.0).abs() < 1e-9);
    assert_eq!(viewer.viewport().expect("view").track_width(), 300);
    let plain = viewer.layout().height();
    for _ in 0..40 {
        viewer.zoom_in();
    }
    assert!(viewer.at_floor());
    assert!(
        (viewer.layout().height() - plain - Layout::INSET_HEIGHT).abs() < 1e-9,
        "the inset adds its height"
    );
    assert!(
        viewer
            .drawing()
            .shapes
            .iter()
            .any(|shape| matches!(shape, Shape::InsetHeading { .. }))
    );
}

#[test]
fn a_click_is_hit_tested_once_and_the_published_tick_is_selected_as_u1_did() {
    let mut viewer = opened();
    for _ in 0..3 {
        viewer.zoom_in();
    }
    let (x, y) = point(&viewer, 3, 4_800);
    let hit = viewer.hit_at(x, y);
    assert!(
        matches!(&hit, Hit::Tick { division: 5, .. }),
        "the 1/5 tick at frame 4,800: {hit:?}"
    );
    assert!(viewer.publish_hit(&hit).is_some());
    assert_eq!(viewer.readout().selected.expect("selected").frame, "4,800");
    let (x, y) = point(&viewer, 4, 4_000);
    let hit = viewer.hit_at(x, y);
    viewer.publish_hit(&hit);
    assert_eq!(viewer.readout().selected.expect("selected").frame, "4,000");
    // Nothing near enough, and a click on a label.
    let (_, row_y) = point(&viewer, 0, 0);
    assert_eq!(viewer.hit_at(40.0 + 150.0 + 300.0, row_y), Hit::None);
    assert_eq!(viewer.hit_at(40.0, row_y), Hit::RowLabel { division: 2 });
    assert!(viewer.publish_hit(&Hit::None).is_none());
    assert_eq!(
        viewer.readout().selected.expect("kept").frame,
        "4,000",
        "a click on nothing keeps the selection"
    );
}

#[test]
fn selecting_a_tick_pins_it_for_the_session_and_clearing_it_unpins() {
    let mut viewer = opened();
    for _ in 0..3 {
        viewer.zoom_in();
    }
    let (x, y) = point(&viewer, 4, 4_000);
    let hit = viewer.hit_at(x, y);
    viewer.publish_hit(&hit);
    assert!(viewer.session().pinned().is_some(), "W4: the pin follows");
    settle(&mut viewer);
    assert!(viewer.session().tiles().pinned().is_some());
    viewer.settings.tempo = "100".to_owned();
    viewer.submit(&mut RealBridge).expect("sent");
    assert!(viewer.session().pinned().is_none(), "a new grid clears it");
}

#[test]
fn a_drag_pans_by_the_whole_dx_since_the_press_and_returning_restores_the_view() {
    let mut viewer = opened();
    for _ in 0..3 {
        viewer.zoom_in();
    }
    // Pan right once so there is room on both sides.
    let start = viewer.view_snapshot().expect("view");
    assert!(viewer.drag_from(&start, -180));
    let moved = viewer.view_snapshot().expect("view");
    // dx = -180 px of a 720 px track moves the origin by +180 x span ÷ 720.
    let expected = start
        .0
        .checked_add(
            &Ratio::from_int(180)
                .checked_mul(&start.1)
                .and_then(|v| v.checked_div(&Ratio::from_int(720)))
                .expect("exact"),
        )
        .expect("exact");
    assert_eq!(moved.0, expected, "exact, never rounded");
    assert_eq!(moved.1, start.1, "the span is unchanged");
    assert!(viewer.drag_from(&start, 0) || viewer.view_snapshot() == Some(start.clone()));
    assert_eq!(viewer.view_snapshot(), Some(start.clone()));
    // Dragging right at the range start leaves the view where it is (clamp).
    assert!(!viewer.drag_from(&start, 500) || viewer.view_snapshot() == Some(start));
}

#[test]
fn a_wheel_notch_zooms_a_factor_of_two_and_keeps_the_pointer_position() {
    let mut viewer = opened();
    let layout = viewer.layout();
    let before = viewer.view_snapshot().expect("view");
    let step = sanitize_wheel(
        layout.label_width + 360.0,
        50.0,
        -100.0,
        (layout.width(), layout.height()),
    )
    .expect("a notch");
    let at = viewer
        .viewport()
        .expect("view")
        .anchor_at(360)
        .expect("anchor");
    assert!(viewer.wheel(step, &layout));
    let after = viewer.view_snapshot().expect("view");
    assert_eq!(
        after.1,
        before.1.checked_div(&Ratio::from_int(2)).expect("half")
    );
    assert_eq!(
        viewer.viewport().expect("view").anchor_at(360),
        Some(at),
        "the position under the pointer stays under the pointer"
    );
    let out = WheelStep {
        zoom_in: false,
        ..step
    };
    assert!(viewer.wheel(out, &layout));
    assert_eq!(viewer.view_snapshot().expect("view").1, before.1);
}

#[test]
fn the_scrollbar_track_click_and_thumb_drag_move_the_view_by_the_t11_rules() {
    let mut viewer = opened();
    for _ in 0..3 {
        viewer.zoom_in();
    }
    let start = viewer.view_snapshot().expect("view");
    // The thumb is at the left; a click on the track to its right pages by one span.
    assert!(viewer.click_scroll_track(700));
    let paged = viewer.view_snapshot().expect("view");
    assert_eq!(
        paged.0.checked_sub(&start.0).expect("exact"),
        start.1,
        "one visible span"
    );
    assert!(viewer.drag_thumb_from(&paged, -10_000), "back to the start");
    assert_eq!(viewer.view_snapshot().expect("view").0, start.0);
}

#[test]
fn row_words_carry_the_unavailable_explanations_of_the_row() {
    // 7/8 grouped 2+2+3 at 1,500 Hz with a 1,000 row: group 1 has no ticks.
    let mut viewer = ViewerState::new();
    viewer.settings.tempo = "120".to_owned();
    viewer.settings.set_meter("7/8");
    viewer.settings.set_grouping("2+2+3");
    viewer.settings.sample_rate = "1500".to_owned();
    viewer.settings.bars_to_show = "1".to_owned();
    viewer.set_track_width(1_200);
    viewer.submit(&mut RealBridge).expect("sent");
    assert!(matches!(
        viewer.add_row("1000"),
        timetravel_viewer_core::AddOutcome::Added { .. }
    ));
    // The exact 225-frame view of scenario 28: the 1/1000 row is eligible.
    assert!(viewer.set_view(Ratio::from_int(0), Ratio::from_int(225)));
    viewer.view_changed();
    settle(&mut viewer);
    let labels = viewer.row_labels();
    let row = labels
        .iter()
        .find(|label| label.division == 1_000)
        .expect("the 1/1000 row");
    assert!(
        row.description
            .contains("is unavailable in this beat group"),
        "the hatched span's words are in the row's description: {row:?}"
    );
}

#[test]
fn scenario_8b_the_selection_is_kept_on_the_engines_word_for_a_row_the_pinned_tile_cannot_hold() {
    let mut viewer = opened();
    for _ in 0..3 {
        viewer.zoom_in();
    }
    assert!(matches!(
        viewer.add_row("2490"),
        timetravel_viewer_core::AddOutcome::Added { .. }
    ));
    settle(&mut viewer);
    let (x, y) = point(&viewer, 0, 12_000);
    let hit = viewer.hit_at(x, y);
    viewer.publish_hit(&hit);
    settle(&mut viewer);
    let unchecked = |viewer: &ViewerState| {
        viewer
            .row_labels()
            .iter()
            .filter(|label| label.description.contains("Not yet checked"))
            .map(|label| label.division)
            .collect::<Vec<_>>()
    };
    assert_eq!(unchecked(&viewer), Vec::<u64>::new(), "settled: all known");
    for division in [2, 4, 6] {
        viewer.remove_row(division);
        settle(&mut viewer);
    }
    assert_eq!(
        viewer.readout().selected.expect("kept").frame,
        "12,000",
        "the engine lists frame 12,000 for 1/2490 (12,000 / 24,000 x 2,490 = 1,245)"
    );
    assert_eq!(
        unchecked(&viewer),
        Vec::<u64>::new(),
        "no row is unverified"
    );
}
