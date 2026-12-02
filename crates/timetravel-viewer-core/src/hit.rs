//! Press, click, drag and the hit test (FD T12; SC3; NFR10.4; LC34).
//!
//! A press on the canvas starts a gesture. If the pointer moves 4 whole CSS
//! pixels or more (in either direction) before release, it is a **drag**
//! (T4) and publishes no hit; released after moving less, it is a **click**
//! and the hit test runs once at the release point. Raw pointer values are
//! turned into whole-pixel values or `None` in one place (SC3).

use crate::grid::Tick;
use crate::layout::Layout;
use crate::planner::{RowPlan, RowState};
use crate::ratio::Ratio;
use crate::tiles::{TickRef, TileStore};
use crate::viewport::Viewport;

/// The movement, in whole CSS pixels, from which a gesture is a drag.
pub const DRAG_THRESHOLD_PX: i32 = 4;

/// How near a click must be to a tick to hit it, in CSS pixels.
pub const HIT_TOLERANCE_PX: f64 = 6.0;

/// What a gesture ended as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GestureEnd {
    /// Released after moving less than [`DRAG_THRESHOLD_PX`]: the hit test runs
    /// at this point.
    Click {
        /// The release x in whole CSS pixels.
        x: i32,
        /// The release y in whole CSS pixels.
        y: i32,
    },
    /// Moved far enough to pan: no hit.
    Drag,
    /// The pointer was cancelled: no hit, no pan.
    Cancelled,
}

/// One pointer gesture, from press to release or cancel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gesture {
    press_x: i32,
    press_y: i32,
    dragging: bool,
}

impl Gesture {
    /// A press at a whole-pixel point.
    #[must_use]
    pub const fn press(x: i32, y: i32) -> Self {
        Self {
            press_x: x,
            press_y: y,
            dragging: false,
        }
    }

    /// The pointer moved to a point. Returns the whole `dx` since the press to
    /// pan by (T4) once the gesture is a drag, and `None` while it is still
    /// below the threshold. Once a drag, always a drag.
    pub fn moved(&mut self, x: i32, y: i32) -> Option<i32> {
        let (dx, dy) = (
            x.saturating_sub(self.press_x),
            y.saturating_sub(self.press_y),
        );
        if !self.dragging && !beyond_threshold(dx, dy) {
            return None;
        }
        self.dragging = true;
        Some(dx)
    }

    /// Whether the gesture has become a drag.
    #[must_use]
    pub const fn is_drag(&self) -> bool {
        self.dragging
    }

    /// The pointer was released at a point.
    #[must_use]
    pub fn release(self, x: i32, y: i32) -> GestureEnd {
        let (dx, dy) = (
            x.saturating_sub(self.press_x),
            y.saturating_sub(self.press_y),
        );
        if self.dragging || beyond_threshold(dx, dy) {
            GestureEnd::Drag
        } else {
            GestureEnd::Click { x, y }
        }
    }

    /// The gesture was cancelled.
    #[must_use]
    pub const fn cancel(self) -> GestureEnd {
        GestureEnd::Cancelled
    }
}

/// Whether a movement from the press point is a drag: 4 whole pixels or more in
/// either direction.
fn beyond_threshold(dx: i32, dy: i32) -> bool {
    let limit = DRAG_THRESHOLD_PX.unsigned_abs();
    dx.unsigned_abs() >= limit || dy.unsigned_abs() >= limit
}

/// What a click found, published to the handler registered at set-up (H2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hit {
    /// A loaded tick of a row.
    Tick {
        /// The row's division.
        division: u64,
        /// The tick.
        tick: TickRef,
    },
    /// An unavailable span of a row in one bar.
    Span {
        /// The row's division.
        division: u64,
        /// The bar the span is in (a click on a span names which bar's span).
        bar: u64,
        /// The beat group.
        group: u64,
    },
    /// A click on a row's label (a DOM event; the Remove button publishes none).
    RowLabel {
        /// The row's division.
        division: u64,
    },
    /// Nothing near enough.
    None,
}

/// What the hit test reads.
#[derive(Debug, Clone, Copy)]
pub struct HitInput<'a> {
    /// The view (exact origin and span, track width).
    pub view: &'a Viewport,
    /// The loaded tiles.
    pub tiles: &'a TileStore,
    /// The rows from the top, with their states over the visible bars: only a
    /// row that shows ticks or unavailable spans can be hit.
    pub rows: &'a [RowPlan],
    /// The canvas geometry.
    pub layout: &'a Layout,
}

/// The hit test at a canvas point, in this order: a tick within
/// [`HIT_TOLERANCE_PX`] horizontally in that row's band (the nearest wins, a
/// tie to the earlier time); an unavailable span containing the point in its
/// row band; otherwise [`Hit::None`]. Only loaded ticks and spans can be hit.
#[must_use]
pub fn canvas_hit_test(input: &HitInput<'_>, canvas_x: f64, canvas_y: f64) -> Hit {
    if !canvas_x.is_finite() || !canvas_y.is_finite() {
        return Hit::None;
    }
    let (Some(track_x), Some(index)) = (
        input.layout.track_x(canvas_x),
        input.layout.row_at(canvas_y),
    ) else {
        return Hit::None;
    };
    let Some(row) = input.rows.get(index) else {
        return Hit::None;
    };
    let Some(point) = pointer_time(input, track_x) else {
        return Hit::None;
    };
    nearest_tick(input, row, track_x, &point)
        .or_else(|| span_at(input, row, &point))
        .unwrap_or(Hit::None)
}

/// The exact time under a pixel of the track.
fn pointer_time(input: &HitInput<'_>, track_x: f64) -> Option<Ratio> {
    let width = input.layout.track_width;
    if width <= 0.0 {
        return None;
    }
    // The pixel is a whole number in the page; a fraction is read exactly to
    // a thousandth of a pixel so the maths stays exact.
    let thousandths = (track_x * 1_000.0).round();
    if !thousandths.is_finite() {
        return None;
    }
    let share = Ratio::new(thousandths as i128, (width * 1_000.0).round() as i128)?;
    input
        .view
        .origin()
        .checked_add(&share.checked_mul(input.view.visible_span())?)
}

/// Whether the bar is shown as ticks in the row (an unavailable span or a tick
/// can be hit only where ticks are shown).
fn ticks_shown(row: &RowPlan, bar: u64) -> bool {
    row.segments.iter().any(|segment| {
        segment.state == RowState::Ticks && segment.first_bar <= bar && bar <= segment.last_bar
    })
}

/// The tick of the row nearest to the point and within [`HIT_TOLERANCE_PX`];
/// a tie goes to the earlier time.
fn nearest_tick(input: &HitInput<'_>, row: &RowPlan, track_x: f64, point: &Ratio) -> Option<Hit> {
    let width = input.layout.track_width;
    // One pixel more than the tolerance on both sides, so a tick exactly on the
    // tolerance is found; the pixel distance decides.
    let reach = input
        .view
        .visible_span()
        .checked_mul(&Ratio::new((HIT_TOLERANCE_PX as i128) + 1, width as i128)?)?;
    let (from, to) = (point.checked_sub(&reach)?, point.checked_add(&reach)?);
    let mut best: Option<(f64, &Tick)> = None;
    for tick in input.tiles.visible_ticks(row.division, &from, &to) {
        let distance = (input.view.x(tick.time(), width) - track_x).abs();
        let nearer = best.is_none_or(|(held, _)| distance < held - 1e-9);
        if distance <= HIT_TOLERANCE_PX + 1e-9 && nearer && ticks_shown(row, tick.key().bar()) {
            best = Some((distance, tick));
        }
    }
    let (_, tick) = best?;
    Some(Hit::Tick {
        division: row.division,
        tick: TickRef {
            coordinate: tick.key().clone(),
            division: u32::try_from(row.division).ok()?,
        },
    })
}

/// The unavailable span of the row that contains the point.
fn span_at(input: &HitInput<'_>, row: &RowPlan, point: &Ratio) -> Option<Hit> {
    let after = point.checked_add(&Ratio::new(1, 1_000_000)?)?;
    input
        .tiles
        .unavailable_spans(row.division, point, &after)
        .into_iter()
        .find(|span| span.start <= *point && *point < span.end && ticks_shown(row, span.bar))
        .map(|span| Hit::Span {
            division: row.division,
            bar: span.bar,
            group: span.group,
        })
}

/// Whether a point is inside the canvas box: finite and from 0 up to but not
/// including each side.
fn inside(x: f64, y: f64, box_size: (f64, f64)) -> bool {
    x.is_finite() && y.is_finite() && x >= 0.0 && y >= 0.0 && x < box_size.0 && y < box_size.1
}

/// Whole CSS pixels, rounded down. Callers pass finite values within the box.
fn whole_pixel(value: f64) -> i32 {
    value.floor() as i32
}

/// A press or wheel point, accepted only if both coordinates are finite and
/// inside the canvas box `(width, height)`; whole CSS pixels (rounded down).
#[must_use]
pub fn sanitize_press(x: f64, y: f64, box_size: (f64, f64)) -> Option<(i32, i32)> {
    inside(x, y, box_size).then(|| (whole_pixel(x), whole_pixel(y)))
}

/// A point during a captured gesture: finite coordinates are clamped into the
/// box (a pointer may leave it), a non-finite one is ignored.
#[must_use]
pub fn sanitize_drag(x: f64, y: f64, box_size: (f64, f64)) -> Option<(i32, i32)> {
    if !x.is_finite() || !y.is_finite() || !box_size.0.is_finite() || !box_size.1.is_finite() {
        return None;
    }
    Some((
        whole_pixel(x.clamp(0.0, box_size.0.max(0.0))),
        whole_pixel(y.clamp(0.0, box_size.1.max(0.0))),
    ))
}

/// One wheel notch over the canvas (T3): one factor-of-two step, anchored on
/// the pointer's whole-pixel point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WheelStep {
    /// The pointer's x in whole CSS pixels.
    pub x: i32,
    /// The pointer's y in whole CSS pixels.
    pub y: i32,
    /// `true` zooms in (scroll up, a negative `deltaY`), `false` zooms out.
    pub zoom_in: bool,
}

/// A wheel notch, accepted only when the point is finite and inside the box
/// and `deltaY` is finite and non-zero (only its sign is used).
#[must_use]
pub fn sanitize_wheel(x: f64, y: f64, delta_y: f64, box_size: (f64, f64)) -> Option<WheelStep> {
    if !delta_y.is_finite() || delta_y == 0.0 {
        return None;
    }
    let (x, y) = sanitize_press(x, y, box_size)?;
    Some(WheelStep {
        x,
        y,
        zoom_in: delta_y < 0.0,
    })
}

/// The track width in whole CSS pixels (rounded down), or `None` below 1 px or
/// for a value that is not finite.
#[must_use]
pub fn sanitize_track_width(width: f64) -> Option<u32> {
    (width.is_finite() && width >= 1.0).then(|| width.floor() as u32)
}
