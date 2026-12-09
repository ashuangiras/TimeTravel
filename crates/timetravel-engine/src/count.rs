//! **Internal**: not part of the consumer API; it may change without notice.
//!
//! Counting ticks without building them (contract 0.4, `count`, and the size
//! check of `window`).
//!
//! A tick of a beat span is a fraction `p/q` in lowest terms, and it belongs to a
//! division `d` exactly when `q` divides `d`. The distinct ticks of the divisions
//! that are available in a span are therefore the lowest-terms fractions whose
//! denominator divides some available division. For the part `[from, to)` of a
//! span (fractions of the span) the count is the sum, over every such denominator
//! `q`, of the numerators `p` with `ceil(q x from) <= p < ceil(q x to)` that are
//! coprime to `q` ([`coprime_count_by_primes`], an alternating sum over the
//! squarefree divisors of `q`). Nothing is expanded: the work depends on the
//! number of reduced denominators (at most a few thousand), never on a
//! division's value or on the length of the window.
//!
//! Over a window of frames, the bars that lie wholly inside it all have the same
//! count, so they are counted once and multiplied; only the (at most two) bars
//! the window cuts are clipped.

use std::cmp::Ordering;
use std::collections::BTreeSet;

use crate::exact::{BarLayout, ExactError, Num, coprime_count_by_primes, distinct_prime_factors};
use crate::generator::Division;

/// The reduced denominators of a set of divisions: every divisor of every
/// division, once, each with its distinct prime factors.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Denominators {
    entries: Vec<(u64, Vec<u64>)>,
}

impl Denominators {
    fn of(divisions: &[Division]) -> Self {
        let mut found: BTreeSet<u64> = BTreeSet::new();
        for division in divisions {
            let number = division.get();
            let mut candidate: u64 = 1;
            while candidate
                .checked_mul(candidate)
                .is_some_and(|square| square <= number)
            {
                if number.checked_rem(candidate) == Some(0) {
                    found.insert(candidate);
                    if let Some(other) = number.checked_div(candidate) {
                        found.insert(other);
                    }
                }
                candidate = candidate.saturating_add(1);
            }
        }
        Self {
            entries: found
                .into_iter()
                .map(|denominator| (denominator, distinct_prime_factors(denominator)))
                .collect(),
        }
    }
}

/// The part of span `span` (counting from 0) of bar `bar` that lies inside the
/// exact interval `[lo, hi)` of frames, as fractions of the span, or `None` when
/// the interval does not overlap the span: `from = max(0, (lo - start) / length)`
/// up to, but not including, `to = min(1, (hi - start) / length)`.
///
/// # Errors
/// [`ExactError::DivisionByZero`] for a span the layout does not have.
pub(crate) fn clip_span(
    layout: &BarLayout,
    bar: i64,
    span: usize,
    lo: &Num,
    hi: &Num,
) -> Result<Option<(Num, Num)>, ExactError> {
    let start = layout.span_start(span).ok_or(ExactError::DivisionByZero)?;
    let length = layout.span_length(span).ok_or(ExactError::DivisionByZero)?;
    let bars_before = i128::from(bar).saturating_sub(1);
    let span_start = Num::from_integer(bars_before)
        .times(layout.bar_length())?
        .plus(start)?;
    let zero = Num::from_integer(0);
    let one = Num::from_integer(1);
    let from = lo.minus(&span_start)?.divided_by(length)?;
    let to = hi.minus(&span_start)?.divided_by(length)?;
    let from = if from.compare(&zero) == Ordering::Less {
        zero
    } else {
        from
    };
    let to = if to.compare(&one) == Ordering::Greater {
        one
    } else {
        to
    };
    if from.compare(&to) == Ordering::Less {
        Ok(Some((from, to)))
    } else {
        Ok(None)
    }
}

/// The bars of a bar-aligned interval: the first and last bar it overlaps and
/// the range of bars it holds whole.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Bars {
    /// The first bar the interval overlaps.
    pub(crate) first: i64,
    /// The last bar the interval overlaps.
    pub(crate) last: i64,
    /// The first bar wholly inside the interval.
    pub(crate) whole_first: i64,
    /// The last bar wholly inside the interval; below `whole_first` when none.
    pub(crate) whole_last: i64,
}

impl Bars {
    /// The bars of the exact interval `[lo, hi)`, which is not empty. It may
    /// start before bar 1 (contract 0.6), in bar 0 or below.
    pub(crate) fn of(bar_length: &Num, lo: &Num, hi: &Num) -> Result<Self, ExactError> {
        let from = lo.divided_by(bar_length)?;
        let to = hi.divided_by(bar_length)?;
        Ok(Self {
            first: from
                .floor_i64()
                .checked_add(1)
                .ok_or(ExactError::Overflow)?,
            last: to.ceil_i64()?,
            whole_first: from
                .ceil_i64()?
                .checked_add(1)
                .ok_or(ExactError::Overflow)?,
            whole_last: to.floor_i64(),
        })
    }

    /// The number of bars wholly inside the interval.
    pub(crate) fn whole_count(&self) -> u64 {
        if self.whole_last >= self.whole_first {
            u64::try_from(
                i128::from(self.whole_last)
                    .saturating_sub(i128::from(self.whole_first))
                    .saturating_add(1),
            )
            .unwrap_or(u64::MAX)
        } else {
            0
        }
    }

    /// Whether `bar` is wholly inside the interval.
    pub(crate) const fn is_whole(&self, bar: i64) -> bool {
        bar >= self.whole_first && bar <= self.whole_last
    }

    /// The bars the interval cuts: the first and the last it overlaps, when they
    /// are not whole (once each).
    pub(crate) fn cut_bars(&self) -> Vec<i64> {
        let mut cut = Vec::with_capacity(2);
        for bar in [self.first, self.last] {
            if !self.is_whole(bar) && !cut.contains(&bar) {
                cut.push(bar);
            }
        }
        cut
    }
}

/// Counts the distinct ticks of a request's divisions in a stretch of the
/// timeline, span by span, without building a tick.
pub(crate) struct Counter<'a> {
    layout: &'a BarLayout,
    /// For each span, the index of its set of reduced denominators.
    set_of_span: Vec<usize>,
    sets: Vec<Denominators>,
}

impl<'a> Counter<'a> {
    /// Prepares the counts for a layout and the divisions available in each of
    /// its spans (`available[k]` for span `k`); spans with the same divisions
    /// share their denominators.
    pub(crate) fn new(layout: &'a BarLayout, available: &[Vec<Division>]) -> Self {
        let mut set_of_span = Vec::with_capacity(available.len());
        let mut sets: Vec<Denominators> = Vec::new();
        let mut keys: Vec<&[Division]> = Vec::new();
        for divisions in available {
            let existing = keys.iter().position(|known| *known == divisions.as_slice());
            let index = if let Some(found) = existing {
                found
            } else {
                keys.push(divisions.as_slice());
                sets.push(Denominators::of(divisions));
                keys.len().saturating_sub(1)
            };
            set_of_span.push(index);
        }
        Self {
            layout,
            set_of_span,
            sets,
        }
    }

    /// The distinct ticks in the part `[from, to)` of span `span`: fractions of
    /// the span from 0 up to 1.
    pub(crate) fn span(&self, span: usize, from: &Num, to: &Num) -> Result<u128, ExactError> {
        let set = self
            .set_of_span
            .get(span)
            .and_then(|index| self.sets.get(*index))
            .ok_or(ExactError::DivisionByZero)?;
        let whole_span = from.is_zero() && to.compare(&Num::from_integer(1)) == Ordering::Equal;
        let mut total: u128 = 0;
        for (denominator, primes) in &set.entries {
            let (lo, hi) = if whole_span {
                (0, *denominator)
            } else {
                let scale = Num::from_integer(i128::from(*denominator));
                (
                    from.times(&scale)?.ceil_u64()?,
                    to.times(&scale)?.ceil_u64()?,
                )
            };
            if hi > lo {
                total = total
                    .checked_add(u128::from(coprime_count_by_primes(primes, lo, hi)?))
                    .ok_or(ExactError::Overflow)?;
            }
        }
        Ok(total)
    }

    /// The distinct ticks of one whole bar.
    pub(crate) fn per_bar(&self) -> Result<u128, ExactError> {
        let (zero, one) = (Num::from_integer(0), Num::from_integer(1));
        let mut total: u128 = 0;
        for span in 0..self.set_of_span.len() {
            total = total
                .checked_add(self.span(span, &zero, &one)?)
                .ok_or(ExactError::Overflow)?;
        }
        Ok(total)
    }

    /// The distinct ticks whose exact time lies in `[lo, hi)`: the bars wholly
    /// inside are counted once and multiplied, the (at most two) bars the
    /// interval cuts are clipped span by span. The interval is already cut to
    /// the timeline.
    pub(crate) fn total(&self, lo: &Num, hi: &Num) -> Result<u128, ExactError> {
        if hi.compare(lo) != Ordering::Greater {
            return Ok(0);
        }
        let per_bar = self.per_bar()?;
        if per_bar == 0 {
            // No requested division is available anywhere: no tick at all.
            return Ok(0);
        }
        let bars = Bars::of(self.layout.bar_length(), lo, hi)?;
        let mut total = per_bar
            .checked_mul(u128::from(bars.whole_count()))
            .ok_or(ExactError::Overflow)?;
        for bar in bars.cut_bars() {
            for span in 0..self.set_of_span.len() {
                if let Some((from, to)) = clip_span(self.layout, bar, span, lo, hi)? {
                    total = total
                        .checked_add(self.span(span, &from, &to)?)
                        .ok_or(ExactError::Overflow)?;
                }
            }
        }
        Ok(total)
    }
}
