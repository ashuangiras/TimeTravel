//! The timeline's layout and the ruler marks the interface draws from the
//! viewport (BR7.5, BR7.7). One layout serves both drawing and hit testing, so
//! what is drawn and what is clicked cannot disagree.

mod common;

use common::two_bar_grid;
use timetravel_viewer_core::{Layout, Viewport, ruler_marks};

fn close(left: f64, right: f64) -> bool {
    (left - right).abs() < 1e-9
}

#[test]
fn layout_maps_a_vertical_position_to_one_of_the_five_rows() {
    let layout = Layout::STANDARD;
    assert_eq!(layout.row_at(0.0), None, "the pinned ruler is not a row");
    assert_eq!(layout.row_at(layout.ruler_height() - 0.5), None);
    for row in 0..5 {
        let top = layout.row_top(row);
        assert_eq!(layout.row_at(top + 1.0), Some(row), "row {row}");
        assert_eq!(layout.row_at(top + layout.row_height - 0.5), Some(row));
    }
    assert_eq!(layout.row_at(layout.height()), None, "below the last row");
    assert_eq!(layout.row_at(-3.0), None);
}

#[test]
fn layout_maps_a_horizontal_position_into_the_track() {
    let layout = Layout::STANDARD;
    assert_eq!(
        layout.track_x(10.0),
        None,
        "the label column is not the track"
    );
    let at_start = layout
        .track_x(layout.label_width)
        .expect("the track's left edge");
    assert!(close(at_start, 0.0));
    let inside = layout.track_x(layout.label_width + 100.0).expect("inside");
    assert!(close(inside, 100.0));
    assert_eq!(layout.track_x(layout.width() + 1.0), None);
    assert!(close(
        layout.width(),
        layout.label_width + layout.track_width
    ));
}

#[test]
fn ruler_the_overview_marks_two_bars_and_eight_beats() {
    let grid = two_bar_grid();
    let viewport = Viewport::fit(&grid);
    let marks = ruler_marks(&grid, &viewport, 720.0);
    let bars: Vec<_> = marks
        .bars
        .iter()
        .map(|mark| (mark.label.as_str(), mark.x))
        .collect();
    assert_eq!(bars.len(), 2);
    assert_eq!(bars[0].0, "Bar 1");
    assert!(close(bars[0].1, 0.0));
    assert_eq!(bars[1].0, "Bar 2");
    assert!(close(bars[1].1, 360.0), "bar 2 starts at half the range");
    assert_eq!(marks.beats.len(), 8);
    let labels: Vec<_> = marks.beats.iter().map(|mark| mark.label.as_str()).collect();
    assert_eq!(labels, ["1", "2", "3", "4", "1", "2", "3", "4"]);
    assert!(close(marks.beats[1].x, 90.0));
}

#[test]
fn ruler_the_first_beat_close_up_marks_only_beat_one() {
    let grid = two_bar_grid();
    let mut viewport = Viewport::fit(&grid);
    for _ in 0..3 {
        viewport.zoom_in();
    }
    let marks = ruler_marks(&grid, &viewport, 720.0);
    assert_eq!(marks.bars.len(), 1);
    assert_eq!(marks.bars[0].label, "Bar 1");
    assert_eq!(
        marks.beats.len(),
        1,
        "beat 2 starts at 24,000, which is not visible"
    );
    assert_eq!(marks.beats[0].label, "1");
}

#[test]
fn ruler_two_beats_in_view_after_two_presses() {
    let grid = two_bar_grid();
    let mut viewport = Viewport::fit(&grid);
    viewport.zoom_in();
    viewport.zoom_in();
    let marks = ruler_marks(&grid, &viewport, 720.0);
    // 48,000 frames in view: beats 1 and 2 of bar 1.
    assert_eq!(marks.beats.len(), 2);
    assert!(close(marks.beats[1].x, 360.0));
    assert_eq!(marks.bars.len(), 1);
}

// ---- U5: the height follows the number of rows (0 to 12) and the scrollbar ----------

#[test]
fn layout_the_height_follows_the_number_of_rows_with_the_scrollbar_strip_under_them() {
    let layout = Layout::STANDARD;
    let mut heights = Vec::new();
    for rows in [0, 1, 5, 12] {
        let sized = layout.with_rows(rows);
        assert_eq!(sized.rows, rows);
        let expected =
            sized.ruler_height() + sized.row_height * rows as f64 + Layout::SCROLLBAR_HEIGHT;
        assert!(
            close(sized.height(), expected),
            "{rows} rows: {}",
            sized.height()
        );
        heights.push(sized.height());
    }
    assert!(
        heights.windows(2).all(|pair| pair[0] < pair[1]),
        "{heights:?}"
    );
}

#[test]
fn layout_twelve_rows_map_to_twelve_rows_and_the_strip_is_not_a_row() {
    let layout = Layout::STANDARD.with_rows(12);
    for row in 0..12 {
        assert_eq!(
            layout.row_at(layout.row_top(row) + 1.0),
            Some(row),
            "row {row}"
        );
    }
    assert!(close(layout.rows_bottom(), layout.row_top(12)));
    assert!(close(layout.scrollbar_top(), layout.rows_bottom()));
    assert_eq!(
        layout.row_at(layout.scrollbar_top() + 1.0),
        None,
        "the scrollbar strip"
    );
    assert_eq!(layout.row_at(layout.height()), None);
}

#[test]
fn layout_with_no_rows_has_only_the_ruler_and_the_scrollbar() {
    let layout = Layout::STANDARD.with_rows(0);
    assert_eq!(layout.row_at(layout.ruler_height() + 1.0), None);
    assert!(close(
        layout.height(),
        layout.ruler_height() + Layout::SCROLLBAR_HEIGHT
    ));
    assert!(close(layout.scrollbar_top(), layout.ruler_height()));
}

#[test]
fn the_single_frame_inset_adds_its_own_height_under_the_scrollbar_strip() {
    let plain = Layout::STANDARD;
    let inset = Layout::STANDARD.with_inset(true);
    assert!(close(
        plain.inset_top(),
        plain.rows_bottom() + Layout::SCROLLBAR_HEIGHT
    ));
    assert!(
        close(plain.height(), plain.inset_top()),
        "no inset, no extra height"
    );
    assert!(close(inset.height(), plain.height() + Layout::INSET_HEIGHT));
    assert_eq!(
        inset.row_at(inset.inset_top() + 1.0),
        None,
        "the inset is not a row"
    );
    assert_eq!(
        inset.row_at(inset.row_top(2) + 1.0),
        Some(2),
        "rows do not move"
    );
}
