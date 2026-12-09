//! **Internal**: not part of the consumer API; it may change without notice.
//!
//! The coordinate of a time on a timeline, the inverse of `resolve`: a bar, a
//! beat span within it and a fraction of the span. [`BarLayout`] is built once
//! from the length of a bar and of each span, and [`Location`] is the answer.
//! All of the arithmetic is the `timetravel-exact` crate's [`Num`], so no
//! intermediate is refused for its size.

use std::cmp::Ordering;
use timetravel_exact::{ExactError, ExactFraction, Num};

/// One beat span of a bar, worked out once: where it starts and ends within the
/// bar and its length, with the reciprocal of the length.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SpanSlot {
    start: Num,
    end: Num,
    length: Num,
    length_reciprocal: Num,
}

/// The coordinate of a time on a timeline: the inverse of `resolve`.
///
/// Built once from the length of a bar and of each beat span (in frames), it
/// finds the bar, span and fraction of any time at or after the origin, and the
/// time of any coordinate, with [`Num`] throughout, so no intermediate is
/// refused for its size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BarLayout {
    bar_length: Num,
    bar_reciprocal: Num,
    spans: Vec<SpanSlot>,
}

/// Where a time is: a bar counting from 1 (saturating at both ends of `i64`; bar
/// 0 and below lie before bar 1), a span counting from 0 and the exact fraction
/// of the span.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Location {
    bar: i64,
    span: usize,
    fraction: Num,
}

impl Location {
    /// A location in a bar, built by the timeline map when it shifts a
    /// segment's own coordinate to the bar number of the whole timeline.
    pub(crate) const fn new(bar: i64, span: usize, fraction: Num) -> Self {
        Self {
            bar,
            span,
            fraction,
        }
    }

    /// The bar, counting from 1 (0 and below before bar 1); `i64::MAX` or
    /// `i64::MIN` for a bar beyond any `i64`.
    #[must_use]
    pub const fn bar(&self) -> i64 {
        self.bar
    }

    /// The beat span within the bar, counting from 0.
    #[must_use]
    pub const fn span(&self) -> usize {
        self.span
    }

    /// The fraction of the span, at least 0 and below 1, exact.
    #[must_use]
    pub const fn fraction(&self) -> &Num {
        &self.fraction
    }
}

impl BarLayout {
    /// A layout for a bar of `bar_length` frames made of spans of the given
    /// lengths, in order.
    ///
    /// # Errors
    /// [`ExactError::DivisionByZero`] for no spans, or a bar or a span of zero
    /// length.
    pub fn new(
        bar_length: ExactFraction,
        span_lengths: &[ExactFraction],
    ) -> Result<Self, ExactError> {
        if span_lengths.is_empty() {
            return Err(ExactError::DivisionByZero);
        }
        let one = Num::from_integer(1);
        let bar_length = Num::from_fraction(bar_length);
        let bar_reciprocal = one.divided_by(&bar_length)?;
        let mut start = Num::from_integer(0);
        let mut spans = Vec::with_capacity(span_lengths.len());
        for length in span_lengths {
            let length = Num::from_fraction(*length);
            let end = start.plus(&length)?;
            spans.push(SpanSlot {
                length_reciprocal: one.divided_by(&length)?,
                start: start.clone(),
                end: end.clone(),
                length,
            });
            start = end;
        }
        Ok(Self {
            bar_length,
            bar_reciprocal,
            spans,
        })
    }

    /// How many beat spans a bar has.
    #[must_use]
    pub fn span_count(&self) -> usize {
        self.spans.len()
    }

    /// The length of a bar, in frames.
    #[must_use]
    pub const fn bar_length(&self) -> &Num {
        &self.bar_length
    }

    /// Where span `index` (counting from 0) starts within a bar, in frames, or
    /// `None` for a span the bar does not have.
    #[must_use]
    pub fn span_start(&self, index: usize) -> Option<&Num> {
        self.spans.get(index).map(|slot| &slot.start)
    }

    /// The length of span `index` (counting from 0), in frames, or `None` for a
    /// span the bar does not have.
    #[must_use]
    pub fn span_length(&self, index: usize) -> Option<&Num> {
        self.spans.get(index).map(|slot| &slot.length)
    }

    /// The time, in frames, of a bar (bar 1 is the first; bar 0 and below come
    /// before it, from contract 0.6), a span (from 0) and a fraction of it:
    /// `(bar - 1) x barLength + spanStart + fraction x spanLength`.
    ///
    /// # Errors
    /// [`ExactError::DivisionByZero`] for a span the bar does not have (a
    /// coordinate that names nothing).
    pub fn time_of(&self, bar: i64, span: usize, fraction: &Num) -> Result<Num, ExactError> {
        let slot = self.spans.get(span).ok_or(ExactError::DivisionByZero)?;
        let bars_before = i128::from(bar).saturating_sub(1);
        let bar_start = Num::from_integer(bars_before).times(&self.bar_length)?;
        bar_start
            .plus(&slot.start)?
            .plus(&fraction.times(&slot.length)?)
    }

    /// The coordinate of a time: bar = floor(time / barLength) + 1, the span
    /// whose half-open interval holds the rest, and the fraction of it. A time
    /// on a span boundary belongs to the later span, one on a bar line to the
    /// later bar. A time before the origin is in bar 0 or below.
    ///
    /// # Errors
    /// Only a fault of the arithmetic itself, which no time can cause.
    pub fn locate(&self, time: &Num) -> Result<Location, ExactError> {
        let bars = time.times(&self.bar_reciprocal)?.floor()?;
        let offset = time.minus(&bars.times(&self.bar_length)?)?;
        for (index, slot) in self.spans.iter().enumerate() {
            if offset.compare(&slot.end) == Ordering::Less {
                return Ok(Location {
                    bar: bars.floor_i64().saturating_add(1),
                    span: index,
                    fraction: offset.minus(&slot.start)?.times(&slot.length_reciprocal)?,
                });
            }
        }
        // The last span ends where the bar does, so a rest below the bar is
        // always inside one of them.
        Err(ExactError::DivisionByZero)
    }

    /// The span count of a coordinate: `(bar - 1) x spans + span + fraction`,
    /// counting every span as one whatever its length. It is negative before
    /// the origin (bar 0 and below, contract 0.6).
    ///
    /// # Errors
    /// [`ExactError::DivisionByZero`] for a span the bar does not have.
    pub fn span_count_of(&self, bar: i64, span: usize, fraction: &Num) -> Result<Num, ExactError> {
        if span >= self.spans.len() {
            return Err(ExactError::DivisionByZero);
        }
        let bars_before = i128::from(bar).saturating_sub(1);
        let per_bar =
            Num::from_integer(i128::try_from(self.spans.len()).map_err(|_| ExactError::Overflow)?);
        Num::from_integer(bars_before)
            .times(&per_bar)?
            .plus(&Num::from_integer(
                i128::try_from(span).map_err(|_| ExactError::Overflow)?,
            ))?
            .plus(fraction)
    }

    /// The coordinate of a span count: the inverse of [`BarLayout::span_count_of`].
    /// A count below zero is in bar 0 or below.
    ///
    /// # Errors
    /// Only a fault of the arithmetic itself, which no count can cause.
    pub fn locate_span_count(&self, count: &Num) -> Result<Location, ExactError> {
        let per_bar =
            Num::from_integer(i128::try_from(self.spans.len()).map_err(|_| ExactError::Overflow)?);
        let bars = count.divided_by(&per_bar)?.floor()?;
        let within = count.minus(&bars.times(&per_bar)?)?;
        let whole = within.floor()?;
        let span = usize::try_from(whole.floor_u64()).map_err(|_| ExactError::Overflow)?;
        Ok(Location {
            bar: bars.floor_i64().saturating_add(1),
            span,
            fraction: within.minus(&whole)?,
        })
    }
}
