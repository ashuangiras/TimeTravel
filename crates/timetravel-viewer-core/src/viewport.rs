//! `Viewport`: the part of the range that is visible (BR7.6, BR7.7; FD T3 to T8,
//! T11).
//!
//! U5 gives the view an origin that moves. Both the origin and the visible span
//! are exact times in frames ([`Ratio`]); pixels come from them and are never
//! kept. Zoom is a factor of two anchored on an exact position (the pointer's),
//! a drag moves the origin by `−dx × span ÷ track` as an exact fraction, and
//! every change is clamped: the span between the single-frame floor and the
//! whole range, the origin between the range start and the range end less the
//! span. An exact operation that does not fit 128 bits leaves the view
//! unchanged.
//!
//! A tick is visible in the half-open interval from the origin up to but not
//! including the origin plus the visible span. A pixel position comes from the
//! **exact offset** (tick minus origin) divided by the exact span; a float
//! appears only after that, at the last edge.

use crate::grid::DisplayedGrid;
use crate::ratio::Ratio;

/// The direction of one zoom step (a factor of two).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zoom {
    /// Halves the visible span.
    In,
    /// Doubles the visible span.
    Out,
}

/// The scrollbar under the rows (T11), in CSS pixels inside the track.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scrollbar {
    /// Where the thumb starts.
    pub thumb_start: f64,
    /// The thumb's width, at least 24 px.
    pub thumb_width: f64,
    /// `track − thumb`: how far the thumb can travel.
    pub travel: f64,
}

/// The least thumb width in CSS pixels (T11).
const MIN_THUMB_PX: i128 = 24;

/// The least distance between adjacent frames at the zoom floor, in CSS pixels
/// (T7).
const FLOOR_FRAME_PX: i128 = 24;

/// The visible part of the range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Viewport {
    origin: Ratio,
    visible_span: Ratio,
    whole: Ratio,
    /// The closest zoom of the interim key path: the first beat for a grid
    /// shown whole by [`Viewport::fit`], the floor for a range.
    closest: Ratio,
    range_start: Ratio,
    track_width: u32,
    /// The single-frame floor (T7) for this range and track.
    floor: Ratio,
}

/// The single-frame floor (T7): the first of `range ÷ 2^k` whose adjacent
/// frames are at least 24 px apart, that is at most `track ÷ 24` frames. A
/// track of 0 px has no floor above the whole range.
fn floor_for(whole: &Ratio, track_width: u32) -> Ratio {
    let Some(limit) = Ratio::new(i128::from(track_width), FLOOR_FRAME_PX) else {
        return whole.clone();
    };
    if track_width == 0 {
        return whole.clone();
    }
    let Some(half) = Ratio::new(1, 2) else {
        return whole.clone();
    };
    let mut span = whole.clone();
    // A range of 2^127 frames reaches any limit within 127 halvings.
    for _ in 0..127 {
        if span <= limit {
            break;
        }
        match span.checked_mul(&half) {
            Some(next) => span = next,
            None => break,
        }
    }
    span
}

impl Viewport {
    /// A viewport showing the whole range (Fit range) of a displayed grid.
    #[must_use]
    pub fn fit(grid: &DisplayedGrid) -> Self {
        let whole = grid.range_length().clone();
        // The closest zoom is the first beat, but never wider than the range.
        let closest = grid.first_beat_length().clone().min(whole.clone());
        Self {
            origin: grid.origin().clone(),
            visible_span: whole.clone(),
            floor: whole.clone(),
            whole,
            closest,
            range_start: grid.origin().clone(),
            track_width: 0,
        }
    }

    // ---- U5: an origin that moves (FD T3 to T8, T11) -------------------------

    /// A viewport on the whole of a range: the exact start of bar `S` and the
    /// range length `B × L`, on a track of `track_width` whole CSS pixels.
    #[must_use]
    pub fn for_range(range_start: Ratio, range_length: Ratio, track_width: u32) -> Self {
        let floor = floor_for(&range_length, track_width);
        Self {
            origin: range_start.clone(),
            visible_span: range_length.clone(),
            whole: range_length,
            closest: floor.clone(),
            range_start,
            track_width,
            floor,
        }
    }

    /// The exact start of the range (bar `S`).
    #[must_use]
    pub const fn range_start(&self) -> &Ratio {
        &self.range_start
    }

    /// The exact length of the range, `B × L`.
    #[must_use]
    pub const fn range_length(&self) -> &Ratio {
        &self.whole
    }

    /// The track width in whole CSS pixels.
    #[must_use]
    pub const fn track_width(&self) -> u32 {
        self.track_width
    }

    /// Changes the track width. The floor is recomputed and a view narrower than
    /// the new floor is widened to it (T5, T7).
    pub fn set_track_width(&mut self, track_width: u32) {
        self.track_width = track_width;
        self.floor = floor_for(&self.whole, track_width);
        self.closest = self.floor.clone();
        if self.visible_span < self.floor {
            let (origin, span) = (self.origin.clone(), self.floor.clone());
            self.change(&origin, &span);
        }
    }

    /// The single-frame floor (T7): the first of `range ÷ 2^k` whose adjacent
    /// frames are at least 24 CSS pixels apart, that is at most `track ÷ 24`
    /// frames.
    #[must_use]
    pub fn floor_span(&self) -> Ratio {
        self.floor.clone()
    }

    /// Whether the visible span is at the floor.
    #[must_use]
    pub fn at_floor(&self) -> bool {
        self.visible_span <= self.floor
    }

    /// The exact end of the range, `None` if it cannot be held.
    fn range_end(&self) -> Option<Ratio> {
        self.range_start.checked_add(&self.whole)
    }

    /// The origin kept inside the range for a span: not before the range start
    /// and not after the range end less the span (T5). `None` on overflow.
    fn clamped_origin(&self, origin: &Ratio, span: &Ratio) -> Option<Ratio> {
        let latest = self.range_end()?.checked_sub(span)?;
        let origin = if *origin > latest { &latest } else { origin };
        Some(if *origin < self.range_start {
            self.range_start.clone()
        } else {
            origin.clone()
        })
    }

    /// Applies an origin and a span after clamping both (T5). Returns whether
    /// the view changed; an exact value that does not fit leaves it unchanged.
    fn change(&mut self, origin: &Ratio, span: &Ratio) -> bool {
        let span = if *span < self.floor {
            &self.floor
        } else {
            span
        };
        let span = if *span > self.whole {
            &self.whole
        } else {
            span
        };
        let Some(origin) = self.clamped_origin(origin, span) else {
            return false;
        };
        if origin == self.origin && *span == self.visible_span {
            return false;
        }
        self.origin = origin;
        self.visible_span = span.clone();
        true
    }

    /// Moves the origin by an exact amount keeping the span. Returns whether the
    /// view changed.
    fn shift(&mut self, delta: Option<Ratio>) -> bool {
        let Some(origin) = delta.and_then(|delta| self.origin.checked_add(&delta)) else {
            return false;
        };
        let span = self.visible_span.clone();
        self.change(&origin, &span)
    }

    /// Sets the origin and the span directly (a test and measurement hook),
    /// clamped like any change (T5). Returns whether the view changed.
    pub fn set_view(&mut self, origin: Ratio, span: Ratio) -> bool {
        self.change(&origin, &span)
    }

    /// The exact position under whole pixel `x` of the track:
    /// `origin + (x ÷ track) × span` (T3). `None` for a track of 0 px or on
    /// overflow.
    #[must_use]
    pub fn anchor_at(&self, x: i32) -> Option<Ratio> {
        if self.track_width == 0 {
            return None;
        }
        let share = Ratio::new(i128::from(x), i128::from(self.track_width))?;
        self.origin
            .checked_add(&share.checked_mul(&self.visible_span)?)
    }

    /// One factor-of-two step anchored on an exact position (T3): the position
    /// stays where it is on the track. Clamped (T5). Returns whether the view
    /// changed; an overflowing step leaves the view unchanged.
    pub fn zoom_at(&mut self, anchor: &Ratio, zoom: Zoom) -> bool {
        let span = match zoom {
            Zoom::In => Ratio::new(1, 2)
                .and_then(|half| self.visible_span.checked_mul(&half))
                .map(|half| half.max(self.floor.clone())),
            Zoom::Out => self
                .visible_span
                .checked_mul(&Ratio::from_int(2))
                .map(|double| double.min(self.whole.clone())),
        };
        let Some(span) = span else {
            return false;
        };
        // origin' = p − (p − origin) × (span' ÷ span): the anchor keeps its
        // place on the track.
        let origin = span
            .checked_div(&self.visible_span)
            .zip(anchor.checked_sub(&self.origin))
            .and_then(|(factor, offset)| offset.checked_mul(&factor))
            .and_then(|scaled| anchor.checked_sub(&scaled));
        match origin {
            Some(origin) => self.change(&origin, &span),
            None => false,
        }
    }

    /// Pans by `dx` whole pixels: the origin moves by `−dx × span ÷ track` as an
    /// exact fraction, clamped (T4, T5). Returns whether the view changed.
    pub fn pan_by(&mut self, dx_px: i32) -> bool {
        if dx_px == 0 || self.track_width == 0 {
            return false;
        }
        let delta = Ratio::from_int(i128::from(dx_px))
            .checked_mul(&self.visible_span)
            .and_then(|moved| moved.checked_div(&Ratio::from_int(i128::from(self.track_width))))
            .and_then(|moved| Ratio::from_int(0).checked_sub(&moved));
        self.shift(delta)
    }

    /// Pans by a quarter of the visible span, `+1` later or `-1` earlier (T6).
    pub fn pan_quarter(&mut self, direction: i32) -> bool {
        let delta = Ratio::new(i128::from(direction.signum()), 4)
            .and_then(|quarter| quarter.checked_mul(&self.visible_span));
        self.shift(delta)
    }

    /// The reveal margin `m = margin_px × span ÷ track` as an exact ratio
    /// (FD "Margin"); `None` for a track of 0 px or on overflow.
    #[must_use]
    pub fn margin(&self, margin_px: u32) -> Option<Ratio> {
        if self.track_width == 0 {
            return None;
        }
        Ratio::from_int(i128::from(margin_px))
            .checked_mul(&self.visible_span)?
            .checked_div(&Ratio::from_int(i128::from(self.track_width)))
    }

    /// The margin band `[origin + m, origin + span − m]` and `m`; `None` on
    /// overflow or for a track of 0 px.
    fn band(&self, margin_px: u32) -> Option<(Ratio, Ratio, Ratio)> {
        let margin = self.margin(margin_px)?;
        let low = self.origin.checked_add(&margin)?;
        let high = self
            .origin
            .checked_add(&self.visible_span)?
            .checked_sub(&margin)?;
        Some((low, high, margin))
    }

    /// Whether an exact time lies in the range (the range start up to its end).
    /// A time outside it is never revealed: no stop is there, and a clamp would
    /// move the view for nothing.
    fn in_range(&self, time: &Ratio) -> bool {
        self.range_end()
            .is_some_and(|end| *time >= self.range_start && *time <= end)
    }

    /// The origin that reveals a tick (FD N4): the present one when the point is
    /// inside the band, else the one that puts it on the nearest band edge.
    /// Not yet clamped. `None` on overflow or a point outside the range.
    fn origin_revealing(&self, point: &Ratio, margin_px: u32) -> Option<Ratio> {
        if !self.in_range(point) {
            return None;
        }
        let (low, high, margin) = self.band(margin_px)?;
        if *point < low {
            point.checked_sub(&margin)
        } else if *point > high {
            point.checked_sub(&self.visible_span)?.checked_add(&margin)
        } else {
            Some(self.origin.clone())
        }
    }

    /// Reveals a point (FD N4): no pan when it is inside the margin band
    /// `[origin + m, origin + span − m]`, else the minimal pan that puts it on
    /// the nearest band edge. One exact change, clamped at the range edges, no
    /// change of zoom. Returns whether the view changed.
    pub fn reveal(&mut self, point: &Ratio, margin_px: u32) -> bool {
        let Some(origin) = self.origin_revealing(point, margin_px) else {
            return false;
        };
        let span = self.visible_span.clone();
        self.change(&origin, &span)
    }

    /// The origin that reveals a span (FD N4); see [`Self::reveal_span`].
    fn origin_revealing_span(
        &self,
        start: &Ratio,
        end: &Ratio,
        margin_px: u32,
        forward: bool,
    ) -> Option<Ratio> {
        if !self.in_range(start) || !self.in_range(end) {
            return None;
        }
        let (low, high, margin) = self.band(margin_px)?;
        let fits = end.checked_sub(start)? <= high.checked_sub(&low)?;
        let start_at_low = || start.checked_sub(&margin);
        let end_at_high = || end.checked_sub(&self.visible_span)?.checked_add(&margin);
        if fits {
            // The whole span inside the band, by the least pan.
            if *start < low {
                start_at_low()
            } else if *end > high {
                end_at_high()
            } else {
                Some(self.origin.clone())
            }
        } else if forward {
            if *start >= low && *start <= high {
                Some(self.origin.clone())
            } else {
                start_at_low()
            }
        } else if *end >= low && *end <= high {
            Some(self.origin.clone())
        } else {
            end_at_high()
        }
    }

    /// Reveals a span `[start, end]` moving `forward` or backward (FD N4): the
    /// whole span if it fits inside the band; else, forward, no pan when its
    /// start is inside the band, otherwise its start goes to `origin + m`;
    /// backward the mirror image with its end at `origin + span − m`.
    pub fn reveal_span(
        &mut self,
        start: &Ratio,
        end: &Ratio,
        margin_px: u32,
        forward: bool,
    ) -> bool {
        let Some(origin) = self.origin_revealing_span(start, end, margin_px, forward) else {
            return false;
        };
        let span = self.visible_span.clone();
        self.change(&origin, &span)
    }

    /// A keyboard zoom step anchored on an exact point (FD Z1): if the anchor
    /// is outside `[origin, origin + span)` the view is first revealed to it
    /// (margin `margin_px`) and then zoomed around it, as **one** change; if the
    /// zoom cannot change (the floor, or Fit) nothing at all changes, not even
    /// the reveal. Returns whether the view changed.
    pub fn zoom_keyboard(&mut self, anchor: &Ratio, zoom: Zoom, margin_px: u32) -> bool {
        let mut trial = self.clone();
        if !trial.contains(anchor) {
            trial.reveal(anchor, margin_px);
            if !trial.contains(anchor) {
                // The anchor cannot be brought into view (overflow, outside the
                // range): no keyboard zoom around it.
                return false;
            }
        }
        let span_before = trial.visible_span.clone();
        trial.zoom_at(anchor, zoom);
        if trial.visible_span == span_before {
            // The zoom could not change the span (the floor or Fit): the reveal
            // alone is not a zoom, so nothing at all changes.
            return false;
        }
        let changed = trial != *self;
        *self = trial;
        changed
    }

    /// Moves the view to the range start, keeping the span (T6).
    pub fn home(&mut self) -> bool {
        let (origin, span) = (self.range_start.clone(), self.visible_span.clone());
        self.change(&origin, &span)
    }

    /// Moves the view to the range end, keeping the span (T6).
    pub fn end(&mut self) -> bool {
        let Some(origin) = self
            .range_end()
            .and_then(|end| end.checked_sub(&self.visible_span))
        else {
            return false;
        };
        let span = self.visible_span.clone();
        self.change(&origin, &span)
    }

    /// The horizontal pixel of an exact time on this viewport's own track.
    #[must_use]
    pub fn x_px(&self, time: &Ratio) -> f64 {
        self.x(time, f64::from(self.track_width))
    }

    /// The thumb's exact width and travel in pixels (T11): `max(24, track × span
    /// ÷ R)` wide, never wider than the track, and `track − thumb` of travel.
    fn thumb_geometry(&self) -> Option<(Ratio, Ratio)> {
        let track = Ratio::from_int(i128::from(self.track_width));
        let minimum = Ratio::from_int(MIN_THUMB_PX).min(track.clone());
        let share = track
            .checked_mul(&self.visible_span)?
            .checked_div(&self.whole)?;
        let thumb = share.max(minimum).min(track.clone());
        let travel = track.checked_sub(&thumb)?;
        Some((thumb, travel))
    }

    /// The scrollbar thumb (T11): `max(24, track × span ÷ R)` wide, starting at
    /// `travel × offset ÷ (R − span)` (0 when `R = span`).
    #[must_use]
    pub fn scrollbar(&self) -> Scrollbar {
        let track = f64::from(self.track_width);
        let whole_track = Scrollbar {
            thumb_start: 0.0,
            thumb_width: track,
            travel: 0.0,
        };
        let Some((thumb, travel)) = self.thumb_geometry() else {
            return whole_track;
        };
        let start = self
            .whole
            .checked_sub(&self.visible_span)
            .filter(|room| !room.is_zero())
            .and_then(|room| {
                let offset = self.origin.checked_sub(&self.range_start)?;
                travel.checked_mul(&offset)?.checked_div(&room)
            })
            .map_or(0.0, |start| start.to_f64());
        Scrollbar {
            thumb_start: start,
            thumb_width: thumb.to_f64(),
            travel: travel.to_f64(),
        }
    }

    /// Drags the thumb by `dx` pixels: the origin moves by
    /// `dx × (R − span) ÷ travel` (T11).
    pub fn drag_thumb(&mut self, dx_px: i32) -> bool {
        let delta = self.thumb_geometry().and_then(|(_, travel)| {
            if travel.is_zero() {
                return None;
            }
            Ratio::from_int(i128::from(dx_px))
                .checked_mul(&self.whole.checked_sub(&self.visible_span)?)?
                .checked_div(&travel)
        });
        self.shift(delta)
    }

    /// A click on the scrollbar track at pixel `x`: outside the thumb, the view
    /// moves by one visible span toward the click (T11).
    pub fn click_track(&mut self, x_px: i32) -> bool {
        let bar = self.scrollbar();
        let x = f64::from(x_px);
        let direction = if x < bar.thumb_start {
            Ratio::from_int(-1)
        } else if x >= bar.thumb_start + bar.thumb_width {
            Ratio::from_int(1)
        } else {
            return false;
        };
        let delta = direction.checked_mul(&self.visible_span);
        self.shift(delta)
    }

    /// The range's first frame, the left edge.
    #[must_use]
    pub const fn origin(&self) -> &Ratio {
        &self.origin
    }

    /// The visible span in frames.
    #[must_use]
    pub const fn visible_span(&self) -> &Ratio {
        &self.visible_span
    }

    /// Halves the visible span, but not below the first beat.
    pub fn zoom_in(&mut self) {
        if let Some(half) = Ratio::new(1, 2).and_then(|half| self.visible_span.checked_mul(&half)) {
            self.visible_span = half.max(self.closest.clone());
        }
    }

    /// Doubles the visible span, but not above the whole range.
    pub fn zoom_out(&mut self) {
        if let Some(double) = self.visible_span.checked_mul(&Ratio::from_int(2)) {
            self.visible_span = double.min(self.whole.clone());
        } else {
            self.visible_span = self.whole.clone();
        }
    }

    /// Shows the whole range again: the range start and the whole span.
    pub fn fit_range(&mut self) -> bool {
        let (origin, span) = (self.range_start.clone(), self.whole.clone());
        self.change(&origin, &span)
    }

    /// The exact offset of a position from the origin, `None` if it cannot be
    /// represented.
    fn offset(&self, position: &Ratio) -> Option<Ratio> {
        position.checked_sub(&self.origin)
    }

    /// Whether a position is visible: from the origin up to but not including
    /// the origin plus the visible span (BR7.9).
    #[must_use]
    pub fn contains(&self, position: &Ratio) -> bool {
        self.offset(position)
            .is_some_and(|offset| offset >= Ratio::from_int(0) && offset < self.visible_span)
    }

    /// The horizontal pixel of a position inside a track of `track_width`
    /// pixels: the exact offset from the origin over the exact visible span,
    /// converted to a float only at the end. `NaN` if the offset cannot be
    /// represented (such a position is never visible).
    #[must_use]
    pub fn x(&self, position: &Ratio, track_width: f64) -> f64 {
        let Some(share) = self.offset(position) else {
            return f64::NAN;
        };
        // A whole-pixel track is multiplied in exactly before the one
        // conversion, so a position at a whole number of pixels is exact.
        let scaled = if track_width.fract() == 0.0 && track_width.abs() < 1e15 {
            share
                .checked_mul(&Ratio::from_int(track_width as i128))
                .and_then(|offset| offset.checked_div(&self.visible_span))
                .map(|pixels| pixels.to_f64())
        } else {
            share
                .checked_div(&self.visible_span)
                .map(|ratio| ratio.to_f64() * track_width)
        };
        scaled.unwrap_or(f64::NAN)
    }
}
