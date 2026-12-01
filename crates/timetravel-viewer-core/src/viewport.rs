//! `Viewport`: the part of the range that is visible (BR7.6, BR7.7).
//!
//! The origin is always the range's first frame (there is no panning in U1), so
//! only the visible span changes. Each Zoom in halves it and each Zoom out
//! doubles it, both exactly and clamped between the first beat's length and the
//! whole range's length; Fit range restores the whole range.
//!
//! A tick is visible in the half-open interval from the origin up to but not
//! including the origin plus the visible span. A pixel position comes from the
//! **exact offset** (tick minus origin) divided by the exact span; a float
//! appears only after that, at the last edge.

use crate::grid::DisplayedGrid;
use crate::ratio::Ratio;

/// The visible part of the range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Viewport {
    origin: Ratio,
    visible_span: Ratio,
    whole: Ratio,
    closest: Ratio,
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
            whole,
            closest,
        }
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

    /// Shows the whole range again.
    pub fn fit_range(&mut self) {
        self.visible_span = self.whole.clone();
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
        let Some(share) = self
            .offset(position)
            .and_then(|offset| offset.checked_div(&self.visible_span))
        else {
            return f64::NAN;
        };
        share.to_f64() * track_width
    }
}
