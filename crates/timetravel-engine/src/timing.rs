//! **Internal**: not part of the consumer API; it may change without notice.
//!
//! The 0.3 operations in the engine's own terms (contract 0.3): `locate` turns
//! times into coordinates, with optional quantization to the nearest tick of
//! the requested divisions and its exact residual, and `offset` moves a
//! coordinate by a signed duration. Like the grid generator and the 0.2
//! operations, this module knows nothing of the wire contract: `api` validates
//! the request, calls it with plain values and translates what it returns.
//!
//! A request is answered one item at a time, in request order, and the first
//! item that cannot be answered stops the whole request ([`TimingError`];
//! nothing partial is returned, decision D5). Every intermediate is an exact
//! [`Num`] that is never refused for its size; only a **required reduced
//! output** (a coordinate's fraction, a time's frame and remainder, elapsed
//! seconds, a residual) beyond `2^127 - 1` is refused, as
//! [`ExactError::Overflow`] at its item (decision C1).
//!
//! # Locate
//!
//! The coordinate of a time *t* is the inverse of `resolve`
//! ([`TimelineMap::locate`]): the segment of *t* is found by binary search on the
//! segments' start times, then, in that segment, bar = floor(t / B) + 1, the span
//! whose half-open interval holds the rest, and the fraction of it. A bar above
//! the limit the caller supplies is [`ItemFault::LocatedBar`].
//!
//! # Quantization
//!
//! The candidates are the ticks of the requested divisions, exactly the
//! positions a grid request would list: in a span where some requested division
//! is **available** (its step is one frame or more) each available division `d`
//! has the points `j/d` for `j` from 0 to `d - 1`, so the span's start is a tick
//! when any requested division is available there. A span where none is
//! available has no tick, and no tick lies before the first bar of the range (bar
//! 1 before contract 0.6, bar -999 from it). The nearest tick
//! is the one at the smallest exact distance, a tie going to the **later**
//! tick, and the residual is *t* minus the tick's time, in frames (negative for
//! a tie).
//!
//! It is found without building a pattern: in the span that holds *t*, the
//! nearest tick below is the greatest `floor(x d) / d` and the nearest above is
//! the least `(floor(x d) + 1) / d` over the available divisions `d`, where `x`
//! is the fraction of the span; when the span has none, or the tick above would
//! be past the span's end, the neighbours are the last tick of the nearest
//! earlier span that has one and the start of the next such span, in this bar or
//! another. The work per time depends on the number of spans and divisions,
//! never on a division's value.
//!
//! # Offset
//!
//! For `frames` and `seconds` the target time is the time of `from` plus `amount`
//! frames or seconds (elapsed time); for `whole-notes` and `bars` it is the time
//! at which the unit's measure through the map ([`TimelineMap::measure`]) is that
//! of `from` plus `amount` ([`TimelineMap::time_at`]), which in one segment is
//! the time plus `amount` times the unit's length; for `spans` the span count of
//! `from` (every span one unit, whatever its length) plus `amount`, the fraction
//! kept. A target before the origin is
//! [`ItemFault::BeforeOrigin`] (from 0.6, one more than 1,000 bars before bar 1
//! is [`ItemFault::PreRoll`]), never clamped; one in a bar above the limit is
//! [`ItemFault::OffsetBar`].

use std::cmp::Ordering;

use crate::generator::{
    Availability, Division, FrameRounding, SegmentAvailability, UnavailableSpan,
};
use crate::layout::Location;
use crate::operations::{Coordinate, Resolved, ResolvedPoint, distinct, frames_of, members};
use crate::runs::unavailable_runs_of_bars;
use crate::timeline::{Segment, TimelineMap};
use timetravel_exact::{ExactError, ExactFraction, Num, SplitTime};

/// A time to locate, in the form a request gave it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeInput {
    /// A whole frame and the part of a frame after it, at the timeline's own
    /// sample rate.
    Frame(SplitTime),
    /// An amount of seconds, at least 0: `seconds x sampleRate` frames.
    Seconds(ExactFraction),
}

/// The unit of an offset duration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OffsetUnit {
    /// One sample frame.
    Frames,
    /// One second: the sample rate in frames.
    Seconds,
    /// One whole note.
    WholeNotes,
    /// One bar.
    Bars,
    /// One beat span, whatever its length.
    Spans,
}

/// One item of an offset request: a coordinate that passed its value checks and
/// a signed amount in a unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OffsetInput {
    /// The coordinate to start from.
    pub from: Coordinate,
    /// The signed amount, in lowest terms.
    pub amount: ExactFraction,
    /// The unit of the amount.
    pub unit: OffsetUnit,
}

/// Why one item was not answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemFault {
    /// A located time is in a bar above the limit.
    LocatedBar,
    /// The nearest tick of a quantized time is in a bar above the limit.
    TickBar,
    /// An offset target is before the origin (contracts 0.3 to 0.5).
    BeforeOrigin,
    /// A located time or an offset target is in a bar below the first the range
    /// allows, more than 1,000 bars before bar 1 (contract 0.6).
    PreRoll,
    /// An offset target is in a bar above the limit.
    OffsetBar,
    /// A calculation failed; [`ExactError::Overflow`] is a required reduced
    /// output beyond `2^127 - 1`.
    Exact(ExactError),
}

impl From<ExactError> for ItemFault {
    fn from(error: ExactError) -> Self {
        Self::Exact(error)
    }
}

/// Why a request of items was not answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimingError {
    /// A calculation that belongs to the timeline and no item failed.
    Timeline(ExactError),
    /// The item at `index` (counting from 0, in request order) failed.
    Item {
        /// The item's place in the request.
        index: usize,
        /// What failed.
        fault: ItemFault,
    },
    /// The request has changes and its list of unavailable spans would hold more
    /// than the cap (contract 0.7); decided after every item is answered.
    UnavailableEntries,
}

/// One answered time of a `locate` request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocatedTime {
    point: ResolvedPoint,
    nearest_tick: Option<ResolvedPoint>,
    residual: Option<ExactFraction>,
}

impl LocatedTime {
    /// The position of the time itself.
    #[must_use]
    pub const fn point(&self) -> &ResolvedPoint {
        &self.point
    }

    /// The nearest tick, present only when the request quantizes and some
    /// requested division is available in some span.
    #[must_use]
    pub const fn nearest_tick(&self) -> Option<&ResolvedPoint> {
        self.nearest_tick.as_ref()
    }

    /// The time minus the tick's time, in frames: positive when the time is
    /// after the tick, negative when before it. Present with the tick.
    #[must_use]
    pub const fn residual(&self) -> Option<ExactFraction> {
        self.residual
    }
}

/// The answer to a `locate` request: one entry for each time, in request order,
/// and the grid's own list of unavailable spans.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Located {
    entries: Vec<LocatedTime>,
    unavailable_spans: Vec<UnavailableSpan>,
}

impl Located {
    /// Entry `i` answers time `i` of the request.
    #[must_use]
    pub fn entries(&self) -> &[LocatedTime] {
        &self.entries
    }

    /// The divisions too fine for a beat group, as a grid request with the same
    /// timeline and divisions has them; empty when no divisions were requested.
    #[must_use]
    pub fn unavailable_spans(&self) -> &[UnavailableSpan] {
        &self.unavailable_spans
    }
}

/// The bars a position may be in: `min` is the first (1 before contract 0.6, -999
/// from it) and `max` the last (1,010,000 on the wire).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BarBounds {
    /// The lowest bar a position may be in.
    pub min: i64,
    /// The highest bar a position may be in.
    pub max: i64,
}

impl BarBounds {
    /// A range of bars, `min` to `max` inclusive.
    #[must_use]
    pub const fn new(min: i64, max: i64) -> Self {
        Self { min, max }
    }

    /// Whether positions before bar 1 are allowed (contract 0.6).
    #[must_use]
    pub const fn has_pre_roll(&self) -> bool {
        self.min < 1
    }

    /// What a position in a bar below `min` is: [`ItemFault::BeforeOrigin`]
    /// when nothing before bar 1 is allowed, [`ItemFault::PreRoll`] when
    /// something is.
    #[must_use]
    pub const fn below_fault(&self) -> ItemFault {
        if self.has_pre_roll() {
            ItemFault::PreRoll
        } else {
            ItemFault::BeforeOrigin
        }
    }
}

/// A tick: a bar, a span (counting from 0) and a fraction of the span.
#[derive(Debug, Clone, Copy)]
struct Tick {
    bar: i64,
    span: usize,
    fraction: ExactFraction,
}

/// Everything a request shares, worked out once: the timeline map, the
/// divisions available in each span of each segment and the choices of the
/// request. The 0.4 operations (`window`, `unphase`, `coincidence`) answer with
/// the same positions, so they build one too.
pub(crate) struct Context<'a> {
    pub(crate) map: &'a TimelineMap,
    pub(crate) availability: Availability,
    pub(crate) sample_rate: Num,
    pub(crate) rounding: FrameRounding,
    pub(crate) bars: BarBounds,
}

/// `floor(x d)` for a fraction `x` of at least 0 and below 1, which is below
/// `d`. Cheap in the common case (one multiplication and one division); exact
/// beyond it.
fn floor_times(x: &Num, division: u64) -> Result<u64, ExactError> {
    if let Ok(value) = x.to_fraction()
        && let Some(product) = value.numerator().checked_mul(i128::from(division))
    {
        let floor = product
            .checked_div_euclid(value.denominator())
            .ok_or(ExactError::DivisionByZero)?;
        return u64::try_from(floor).map_err(|_| ExactError::Overflow);
    }
    Ok(x.times(&Num::from_integer(i128::from(division)))?
        .floor_u64())
}

/// `left x right` as a `u128`, for comparing two fractions of divisions by
/// cross-multiplication (both factors are at most about a million).
fn product(left: u64, right: u64) -> Result<u128, ExactError> {
    u128::from(left)
        .checked_mul(u128::from(right))
        .ok_or(ExactError::Overflow)
}

/// `numerator / division`, in lowest terms.
fn tick_fraction(numerator: u64, division: u64) -> Result<ExactFraction, ExactError> {
    ExactFraction::new(i128::from(numerator), i128::from(division))
}

/// The nearest tick at or below `x` and the nearest above it (possibly the
/// span's end, `1/1`) among the divisions available in one span: the greatest
/// `floor(x d) / d` and the least `(floor(x d) + 1) / d`.
fn neighbours_in_span(
    x: &Num,
    available: &[Division],
) -> Result<(ExactFraction, ExactFraction), ExactError> {
    let mut lower: Option<(u64, u64)> = None;
    let mut upper: Option<(u64, u64)> = None;
    for division in available {
        let division = division.get();
        let floor = floor_times(x, division)?;
        let above = floor.checked_add(1).ok_or(ExactError::Overflow)?;
        lower = Some(match lower {
            Some((best, best_division))
                if product(floor, best_division)? <= product(best, division)? =>
            {
                (best, best_division)
            }
            _ => (floor, division),
        });
        upper = Some(match upper {
            Some((best, best_division))
                if product(above, best_division)? >= product(best, division)? =>
            {
                (best, best_division)
            }
            _ => (above, division),
        });
    }
    match (lower, upper) {
        (Some((low, low_division)), Some((high, high_division))) => Ok((
            tick_fraction(low, low_division)?,
            tick_fraction(high, high_division)?,
        )),
        _ => Err(ExactError::DivisionByZero),
    }
}

impl<'a> Context<'a> {
    pub(crate) fn new(
        map: &'a TimelineMap,
        divisions: &[Division],
        rounding: FrameRounding,
        bars: BarBounds,
    ) -> Result<(Self, Vec<UnavailableSpan>), ExactError> {
        let availability = Availability::of(map, &distinct(divisions))?;
        let unavailable_spans = availability.union_of_all();
        Ok((
            Self {
                map,
                availability,
                sample_rate: map.sample_rate().clone(),
                rounding,
                bars,
            },
            unavailable_spans,
        ))
    }

    /// What the requested divisions can do in the segment bar `bar` is in.
    fn availability_of(&self, bar: i64) -> &SegmentAvailability {
        self.availability.of_bar(self.map, bar)
    }

    fn any_active(&self) -> bool {
        self.availability.any_active()
    }

    /// The unavailable spans of a request, once its items are answered: the
    /// segment list `union` without changes; with changes (contract 0.7) the runs
    /// of the bars the answered items reported, `None` over the cap.
    pub(crate) fn listed_unavailable(
        &self,
        union: Vec<UnavailableSpan>,
        bars: impl IntoIterator<Item = i64>,
    ) -> Option<Vec<UnavailableSpan>> {
        if self.map.has_changes() {
            unavailable_runs_of_bars(self.map, &self.availability, bars)
        } else {
            Some(union)
        }
    }

    /// A position: the coordinate, the exact time, its elapsed seconds, its
    /// frames and the requested divisions that reach it. Every part is a
    /// required output, so a reduced part beyond the bound refuses it.
    pub(crate) fn position(
        &self,
        bar: i64,
        span: usize,
        fraction: &Num,
        time: &Num,
    ) -> Result<ResolvedPoint, ExactError> {
        let fraction = fraction.to_fraction()?;
        let split = time.to_split_time()?;
        let elapsed = time.divided_by(&self.sample_rate)?.to_fraction()?;
        let (frames, nearest_frame) = frames_of(&split, self.rounding)?;
        let available = self.availability_of(bar).available(span);
        let number = u32::try_from(span)
            .ok()
            .and_then(|index| index.checked_add(1))
            .ok_or(ExactError::Overflow)?;
        Ok(ResolvedPoint::new(
            Coordinate::new(bar, number, fraction),
            split.position(),
            elapsed,
            frames,
            nearest_frame,
            members(available, fraction),
        ))
    }

    fn tick_time(&self, tick: &Tick) -> Result<Num, ExactError> {
        self.map
            .time_of(tick.bar, tick.span, &Num::from_fraction(tick.fraction))
    }

    /// The start of the next span after `span` of `bar` that has an available
    /// division, in this bar or a later one: the rest of the bar, then the
    /// first such span of the next bar of the segment, then (when the segment
    /// has none) the first such span of the next segment that has one.
    fn first_after(&self, bar: i64, span: usize) -> Result<Option<Tick>, ExactError> {
        let mut index = self.map.segment_of_bar(bar);
        let mut from_bar = bar;
        let mut from_span = span.checked_add(1).ok_or(ExactError::Overflow)?;
        loop {
            let Some(segment) = self.map.segment(index) else {
                return Ok(None);
            };
            let availability = self.availability.segment(index);
            let spans = segment.span_count();
            if let Some(found) =
                (from_span..spans).find(|candidate| availability.active(*candidate))
            {
                return Ok(Some(Tick {
                    bar: from_bar,
                    span: found,
                    fraction: ExactFraction::from_integer(0)?,
                }));
            }
            let (_, last_bar) = self.map.segment_bars(index);
            let more_bars =
                self.map.segment(index.saturating_add(1)).is_none() || from_bar < last_bar;
            if more_bars
                && let Some(found) = (0..spans).find(|candidate| availability.active(*candidate))
            {
                return Ok(Some(Tick {
                    bar: from_bar.checked_add(1).ok_or(ExactError::Overflow)?,
                    span: found,
                    fraction: ExactFraction::from_integer(0)?,
                }));
            }
            index = index.saturating_add(1);
            let Some(next) = self.map.segment(index) else {
                return Ok(None);
            };
            from_bar = next.start_bar();
            from_span = 0;
        }
    }

    /// The last tick of the nearest span before `span` of `bar` that has an
    /// available division, if there is one in the first bar of the range or
    /// later: the earlier spans of the bar, then the last such span of the
    /// previous bar of the segment, then (when the segment has none) the last
    /// such span of the last bar of the previous segment that has one.
    fn last_before(&self, bar: i64, span: usize) -> Result<Option<Tick>, ExactError> {
        let mut index = self.map.segment_of_bar(bar);
        let mut from_bar = bar;
        let mut upto = span;
        loop {
            let availability = self.availability.segment(index);
            if let Some(found) = (0..upto)
                .rev()
                .find(|candidate| availability.active(*candidate))
            {
                return self.last_tick(from_bar, found, availability);
            }
            let Some(previous) = from_bar.checked_sub(1).filter(|bar| *bar >= self.bars.min) else {
                return Ok(None);
            };
            let Some(segment) = self.map.segment(index) else {
                return Ok(None);
            };
            let (first_bar, _) = self.map.segment_bars(index);
            if previous >= first_bar
                && let Some(found) = (0..segment.span_count())
                    .rev()
                    .find(|candidate| availability.active(*candidate))
            {
                return self.last_tick(previous, found, availability);
            }
            let Some(earlier) = index.checked_sub(1) else {
                return Ok(None);
            };
            index = earlier;
            from_bar = first_bar.checked_sub(1).ok_or(ExactError::Overflow)?;
            if from_bar < self.bars.min {
                return Ok(None);
            }
            upto = self.map.segment(index).map_or(0, Segment::span_count);
        }
    }

    /// The last tick of span `span` of `bar`: `(d - 1) / d` for the finest
    /// available division `d`, or `None` before the first bar of the range.
    fn last_tick(
        &self,
        bar: i64,
        span: usize,
        availability: &SegmentAvailability,
    ) -> Result<Option<Tick>, ExactError> {
        if bar < self.bars.min {
            return Ok(None);
        }
        let Some(finest) = availability.available(span).last() else {
            return Ok(None);
        };
        let finest = finest.get();
        Ok(Some(Tick {
            bar,
            span,
            fraction: tick_fraction(finest.checked_sub(1).ok_or(ExactError::Overflow)?, finest)?,
        }))
    }

    /// The nearest tick to the time `t`, whose coordinate is `location`: `None`
    /// when no requested division is available in any span. A tick in a bar
    /// above the limit is [`ItemFault::TickBar`]: the tick chosen is always the
    /// true nearest.
    fn nearest_tick(&self, t: &Num, location: &Location) -> Result<Option<Tick>, ItemFault> {
        if !self.any_active() {
            return Ok(None);
        }
        let (bar, span) = (location.bar(), location.span());
        let here = self.availability_of(bar).available(span);
        let (earlier, later) = if here.is_empty() {
            (self.last_before(bar, span)?, self.first_after(bar, span)?)
        } else {
            let (lower, upper) = neighbours_in_span(location.fraction(), here)?;
            if Num::from_fraction(lower).compare(location.fraction()) == Ordering::Equal {
                // The time is itself a tick.
                return self.checked_tick(Tick {
                    bar,
                    span,
                    fraction: lower,
                });
            }
            let earlier = Tick {
                bar,
                span,
                fraction: lower,
            };
            let one = ExactFraction::from_integer(1)?;
            let later = if upper < one {
                Some(Tick {
                    bar,
                    span,
                    fraction: upper,
                })
            } else {
                self.first_after(bar, span)?
            };
            (Some(earlier), later)
        };
        let chosen = match (earlier, later) {
            (Some(earlier), Some(later)) => {
                // By exact distance, the later tick on a tie.
                let gap_later = self.tick_time(&later)?.minus(t)?;
                let gap_earlier = t.minus(&self.tick_time(&earlier)?)?;
                if gap_later.compare(&gap_earlier) == Ordering::Greater {
                    earlier
                } else {
                    later
                }
            }
            (Some(only), None) | (None, Some(only)) => only,
            (None, None) => return Ok(None),
        };
        self.checked_tick(chosen)
    }

    fn checked_tick(&self, tick: Tick) -> Result<Option<Tick>, ItemFault> {
        if tick.bar > self.bars.max {
            Err(ItemFault::TickBar)
        } else {
            Ok(Some(tick))
        }
    }

    /// One time of a `locate` request.
    fn locate_item(&self, input: &TimeInput) -> Result<LocatedTime, ItemFault> {
        let time = match input {
            TimeInput::Frame(split) => Num::from_split_time(split)?,
            TimeInput::Seconds(seconds) => Num::from_fraction(*seconds).times(&self.sample_rate)?,
        };
        let location = self.map.locate(&time)?;
        if location.bar() > self.bars.max {
            return Err(ItemFault::LocatedBar);
        }
        if location.bar() < self.bars.min {
            return Err(self.bars.below_fault());
        }
        let tick = self.nearest_tick(&time, &location)?;
        let point = self.position(location.bar(), location.span(), location.fraction(), &time)?;
        let Some(tick) = tick else {
            return Ok(LocatedTime {
                point,
                nearest_tick: None,
                residual: None,
            });
        };
        let fraction = Num::from_fraction(tick.fraction);
        let tick_time = self.tick_time(&tick)?;
        let nearest_tick = self.position(tick.bar, tick.span, &fraction, &tick_time)?;
        let residual = time.minus(&tick_time)?.to_fraction()?;
        Ok(LocatedTime {
            point,
            nearest_tick: Some(nearest_tick),
            residual: Some(residual),
        })
    }

    /// The bar of a position reached by an `offset` or a cycle must be inside
    /// the range a position may name: [`ItemFault::OffsetBar`] above it, the
    /// range's own fault below it.
    fn check_reached(&self, location: &Location) -> Result<(), ItemFault> {
        if location.bar() > self.bars.max {
            return Err(ItemFault::OffsetBar);
        }
        if location.bar() < self.bars.min {
            return Err(self.bars.below_fault());
        }
        Ok(())
    }

    /// The position `amount` of `unit` after `time`, in the unit's measure
    /// through the map (elapsed time for `frames` and `seconds`).
    pub(crate) fn move_time(
        &self,
        unit: OffsetUnit,
        time: &Num,
        amount: &Num,
    ) -> Result<ResolvedPoint, ItemFault> {
        let target = self.map.advance(unit, time, amount)?;
        let location = self.map.locate(&target)?;
        self.check_reached(&location)?;
        Ok(self.position(
            location.bar(),
            location.span(),
            location.fraction(),
            &target,
        )?)
    }

    /// The position at a span count (every span one unit).
    pub(crate) fn move_to_span_count(&self, count: &Num) -> Result<ResolvedPoint, ItemFault> {
        let location = self.map.locate_span_count(count)?;
        self.check_reached(&location)?;
        let time = self
            .map
            .time_of(location.bar(), location.span(), location.fraction())?;
        Ok(self.position(location.bar(), location.span(), location.fraction(), &time)?)
    }

    /// One item of an `offset` request: the target position.
    fn offset_item(&self, input: &OffsetInput) -> Result<ResolvedPoint, ItemFault> {
        let from = &input.from;
        let span = usize::try_from(from.span())
            .ok()
            .and_then(|number| number.checked_sub(1))
            .ok_or(ExactError::DivisionByZero)?;
        let fraction = Num::from_fraction(from.fraction());
        let amount = Num::from_fraction(input.amount);
        if input.unit == OffsetUnit::Spans {
            let count = self
                .map
                .span_count_of(from.bar(), span, &fraction)?
                .plus(&amount)?;
            return self.move_to_span_count(&count);
        }
        let start = self.map.time_of(from.bar(), span, &fraction)?;
        self.move_time(input.unit, &start, &amount)
    }
}

/// Locates times (`locate`), with optional quantization.
///
/// Times are answered in order and the first failure ends the request. A time
/// is converted to its coordinate; when `divisions` names a division available
/// in some span, the nearest tick and the residual are found as the module
/// documents, without building a pattern. `bars` is the range of bars a
/// result may name (1 to 1,010,000 before 0.6 and -999 to 1,010,000 from it).
///
/// # Errors
/// [`TimingError::Item`] for the first time in a bar outside `bars`, whose
/// nearest tick is in one, or that has a required output beyond `2^127 - 1`;
/// [`TimingError::Timeline`] when the layout or the availability of a division
/// cannot be worked out.
pub fn locate_times(
    map: &TimelineMap,
    times: &[TimeInput],
    divisions: &[Division],
    rounding: FrameRounding,
    bars: BarBounds,
) -> Result<Located, TimingError> {
    let (context, unavailable_spans) =
        Context::new(map, divisions, rounding, bars).map_err(TimingError::Timeline)?;
    // Bounded up-front allocation: the caller's count is not trusted here.
    let mut entries = Vec::with_capacity(times.len().min(1 << 16));
    for (index, time) in times.iter().enumerate() {
        entries.push(
            context
                .locate_item(time)
                .map_err(|fault| TimingError::Item { index, fault })?,
        );
    }
    let bars = entries.iter().flat_map(|entry| {
        std::iter::once(entry.point.coordinate().bar()).chain(
            entry
                .nearest_tick
                .iter()
                .map(|tick| tick.coordinate().bar()),
        )
    });
    let unavailable_spans = context
        .listed_unavailable(unavailable_spans, bars)
        .ok_or(TimingError::UnavailableEntries)?;
    Ok(Located {
        entries,
        unavailable_spans,
    })
}

/// Moves coordinates by signed durations (`offset`).
///
/// Items are answered in order and the first failure ends the request. The
/// divisions decide each target's `divisions` and the unavailable spans; they
/// add no points.
///
/// # Errors
/// [`TimingError::Item`] for the first item whose target is in a bar outside `bars`
/// ([`ItemFault::BeforeOrigin`] or [`ItemFault::PreRoll`] below it) or has a required output beyond `2^127 - 1`;
/// [`TimingError::Timeline`] as for [`locate_times`].
pub fn offset_items(
    map: &TimelineMap,
    items: &[OffsetInput],
    divisions: &[Division],
    rounding: FrameRounding,
    bars: BarBounds,
) -> Result<Resolved, TimingError> {
    let (context, unavailable_spans) =
        Context::new(map, divisions, rounding, bars).map_err(TimingError::Timeline)?;
    let mut points = Vec::with_capacity(items.len().min(1 << 16));
    for (index, item) in items.iter().enumerate() {
        points.push(
            context
                .offset_item(item)
                .map_err(|fault| TimingError::Item { index, fault })?,
        );
    }
    let unavailable_spans = context
        .listed_unavailable(
            unavailable_spans,
            points.iter().map(|point| point.coordinate().bar()),
        )
        .ok_or(TimingError::UnavailableEntries)?;
    Ok(Resolved::new(points, unavailable_spans))
}
