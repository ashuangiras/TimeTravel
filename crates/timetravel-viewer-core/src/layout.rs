//! The timeline's layout and the ruler marks (BR7.5, BR7.7).
//!
//! The canvas has a label column on the left, then the track. Two ruler lines
//! (bars, then beats) are pinned above the five rows. The same numbers drive
//! drawing and hit testing.

use crate::grid::{DisplayedGrid, ROW_DIVISIONS, RulerBar};
use crate::rows::MAX_ROWS;
use crate::tiles::TileStore;
use crate::viewport::Viewport;

/// The canvas geometry, in CSS pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layout {
    /// The width of the label column.
    pub label_width: f64,
    /// The width of the track the ticks are drawn in.
    pub track_width: f64,
    /// The height of each of the two ruler lines.
    pub ruler_line_height: f64,
    /// The height of each row.
    pub row_height: f64,
    /// How many rows the canvas shows (0 to 12). The height follows it.
    pub rows: usize,
    /// Whether the single-frame inset (T7) is shown under the scrollbar strip:
    /// at the floor only. The height follows it.
    pub inset: bool,
}

impl Layout {
    /// The layout the viewer uses.
    pub const STANDARD: Self = Self {
        label_width: 150.0,
        track_width: 720.0,
        ruler_line_height: 28.0,
        row_height: 36.0,
        rows: ROW_DIVISIONS.len(),
        inset: false,
    };

    /// The height of the scrollbar strip under the rows (T11).
    pub const SCROLLBAR_HEIGHT: f64 = 16.0;

    /// The height of the single-frame inset under the scrollbar strip (T7): its
    /// heading, one mark for every frame in view and the frame labels.
    pub const INSET_HEIGHT: f64 = 84.0;

    /// The same geometry with or without the single-frame inset.
    #[must_use]
    pub const fn with_inset(self, inset: bool) -> Self {
        Self { inset, ..self }
    }

    /// The top edge of the single-frame inset (under the scrollbar strip).
    #[must_use]
    pub fn inset_top(&self) -> f64 {
        self.rows_bottom() + Self::SCROLLBAR_HEIGHT
    }

    /// The same geometry for another number of rows (0 to 12; more is 12).
    #[must_use]
    pub const fn with_rows(self, rows: usize) -> Self {
        let rows = if rows > MAX_ROWS { MAX_ROWS } else { rows };
        Self { rows, ..self }
    }

    /// The bottom edge of the last row (the top of the scrollbar strip).
    #[must_use]
    pub fn rows_bottom(&self) -> f64 {
        self.row_top(self.rows)
    }

    /// The top edge of the scrollbar strip under the rows.
    #[must_use]
    pub fn scrollbar_top(&self) -> f64 {
        self.rows_bottom()
    }

    /// The canvas width.
    #[must_use]
    pub fn width(&self) -> f64 {
        self.label_width + self.track_width
    }

    /// The height of the pinned ruler (two lines).
    #[must_use]
    pub fn ruler_height(&self) -> f64 {
        self.ruler_line_height * 2.0
    }

    /// The canvas height: the ruler, the rows, the scrollbar strip and, at the
    /// floor, the single-frame inset.
    #[must_use]
    pub fn height(&self) -> f64 {
        let inset = if self.inset { Self::INSET_HEIGHT } else { 0.0 };
        self.inset_top() + inset
    }

    /// The top edge of a row.
    #[must_use]
    pub fn row_top(&self, row: usize) -> f64 {
        self.ruler_height() + self.row_height * row as f64
    }

    /// The row at a vertical position, or `None` on the ruler, on the scrollbar
    /// strip or off the rows.
    #[must_use]
    pub fn row_at(&self, y: f64) -> Option<usize> {
        let below = y - self.ruler_height();
        if below < 0.0 || y >= self.rows_bottom() {
            return None;
        }
        // `below` is in [0, rows * row_height), so the quotient is a valid row.
        Some((below / self.row_height).floor() as usize)
    }

    /// A canvas x as a position inside the track, or `None` over the labels or
    /// beyond the track.
    #[must_use]
    pub fn track_x(&self, canvas_x: f64) -> Option<f64> {
        let x = canvas_x - self.label_width;
        (0.0..=self.track_width).contains(&x).then_some(x)
    }
}

/// A label on the ruler at a horizontal position in the track.
#[derive(Debug, Clone, PartialEq)]
pub struct RulerMark {
    /// The text: `Bar 2` or a beat number.
    pub label: String,
    /// The pixel inside the track.
    pub x: f64,
}

/// The visible bar and beat marks.
#[derive(Debug, Clone, PartialEq)]
pub struct RulerMarks {
    /// One mark per visible bar start.
    pub bars: Vec<RulerMark>,
    /// One mark per visible beat start.
    pub beats: Vec<RulerMark>,
}

/// The ruler marks inside the viewport. A mark is drawn where its bar or beat
/// starts, and only when that start is visible (the half-open interval). The
/// origin is always the range's first frame, so no bar begins before the left
/// edge.
#[must_use]
pub fn ruler_marks(grid: &DisplayedGrid, viewport: &Viewport, track_width: f64) -> RulerMarks {
    marks_of(grid.ruler(), viewport, track_width)
}

/// The ruler marks inside the viewport from the loaded tiles (the interim page,
/// before the drawing plan replaces it).
#[must_use]
pub fn tile_ruler_marks(tiles: &TileStore, viewport: &Viewport, track_width: f64) -> RulerMarks {
    let bars: Vec<RulerBar> = viewport
        .origin()
        .checked_add(viewport.visible_span())
        .map(|far| {
            tiles
                .ruler_bars(viewport.origin(), &far)
                .into_iter()
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    marks_of(&bars, viewport, track_width)
}

fn marks_of(bars: &[RulerBar], viewport: &Viewport, track_width: f64) -> RulerMarks {
    let mut marks = RulerMarks {
        bars: Vec::new(),
        beats: Vec::new(),
    };
    for bar in bars {
        if viewport.contains(&bar.start) {
            marks.bars.push(RulerMark {
                label: format!("Bar {}", bar.bar),
                x: viewport.x(&bar.start, track_width),
            });
        }
        for beat in &bar.beats {
            if viewport.contains(&beat.start) {
                marks.beats.push(RulerMark {
                    label: beat.span.to_string(),
                    x: viewport.x(&beat.start, track_width),
                });
            }
        }
    }
    marks
}
