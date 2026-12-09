//! **Internal**: not part of the consumer API; it may change without notice.
//!
//! The 0.4 operations `phase` and `unphase` in the engine's own terms (contract
//! 0.4, sections 2.5 and 2.6): the cycle index and exact phase of an instant,
//! and the instant of a cycle index and phase, its exact inverse. Like the rest
//! of the engine this module knows nothing of the wire contract; `api` validates
//! the request, calls it with plain values and translates what it returns.
//!
//! # Cycles
//!
//! A cycle runs from the anchor plus *k* lengths to the anchor plus *k* + 1
//! lengths, for a whole number *k* (the cycle index, negative before the
//! anchor). The position of an instant in cycle units is its measure minus the
//! anchor's, over the length, in the cycle unit's measure through the timeline
//! map ([`crate::timeline::TimelineMap::measure`]): elapsed time for `frames` and
//! `seconds` (with one segment, the time minus the anchor's over the length in
//! frames) and the whole notes or bars elapsed for those units. For `spans` it is
//! its span count minus the anchor's, over the length in spans (so a `spans`
//! cycle counts beat spans, not frames: **span progress**, which differs from
//! elapsed-time progress when the spans differ in length). The cycle index is the
//! floor of that position and the phase is the rest, in `[0, 1)`: a boundary
//! belongs to the later cycle and the phase is never 1.
//!
//! Every position is derived from the **exact anchor** (`anchor + x x length`),
//! never as a sum of rounded loops, so nothing drifts.
//!
//! # Errors
//!
//! Every intermediate is an exact [`Num`] that is never refused for its size;
//! only a required reduced output is refused, as [`ExactError::Overflow`] at its
//! item. The first item that cannot be answered stops the whole request
//! ([`CycleError`]; nothing partial is returned, decision D5).

use crate::generator::{Division, FrameRounding, UnavailableSpan};
use crate::operations::{Coordinate, ResolvedPoint};
use crate::timeline::{Timeline, TimelineMap};
use crate::timing::{BarBounds, Context, ItemFault, OffsetUnit};
use timetravel_exact::{ExactError, ExactFraction, Num, SplitTime};

/// An instant of a request, in the form it was given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instant {
    /// A coordinate that passed its value checks.
    Coordinate(Coordinate),
    /// A whole frame and the part of a frame after it, at the timeline's own
    /// sample rate.
    Frame(SplitTime),
    /// An amount of seconds, at least 0: `seconds x sampleRate` frames.
    Seconds(ExactFraction),
}

/// A cycle length: an amount above zero in a unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CycleLength {
    /// The amount, in lowest terms, above zero.
    pub amount: ExactFraction,
    /// The unit of the amount.
    pub unit: OffsetUnit,
}

/// Why a request of cycles was not answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CycleError {
    /// A calculation that belongs to the timeline and no item failed.
    Timeline(ExactError),
    /// The anchor is in a bar above the limit.
    Anchor(ItemFault),
    /// The cycle summary (or, for `coincidence`, the period) is a required
    /// output beyond `2^127 - 1`, or could not be calculated.
    Summary(ExactError),
    /// The item at `index` (counting from 0, in request order) failed.
    Item {
        /// The item's place in the request.
        index: usize,
        /// What failed.
        fault: ItemFault,
    },
    /// The request has changes and its list of unavailable spans would hold more
    /// than the cap (contract 0.7); decided after every item or point is answered.
    UnavailableEntries,
}

/// An instant placed on the timeline: its exact time and its coordinate.
#[derive(Debug, Clone)]
pub(crate) struct Placed {
    pub(crate) time: Num,
    pub(crate) bar: i64,
    pub(crate) span: usize,
    pub(crate) fraction: Num,
}

impl Placed {
    /// The span count of the instant: `(bar - 1) x spans + span + fraction` in
    /// the first segment, over the whole map in general.
    pub(crate) fn span_count(&self, context: &Context<'_>) -> Result<Num, ExactError> {
        context
            .map
            .span_count_of(self.bar, self.span, &self.fraction)
    }
}

/// Places an instant: a coordinate by its time, a time by its coordinate. An
/// instant in a bar above the context's limit is [`ItemFault::LocatedBar`].
pub(crate) fn place(context: &Context<'_>, instant: &Instant) -> Result<Placed, ItemFault> {
    let placed = match instant {
        Instant::Coordinate(coordinate) => {
            let span = usize::try_from(coordinate.span())
                .ok()
                .and_then(|number| number.checked_sub(1))
                .ok_or(ExactError::DivisionByZero)?;
            let fraction = Num::from_fraction(coordinate.fraction());
            Placed {
                time: context.map.time_of(coordinate.bar(), span, &fraction)?,
                bar: coordinate.bar(),
                span,
                fraction,
            }
        }
        Instant::Frame(split) => locate(context, Num::from_split_time(split)?)?,
        Instant::Seconds(seconds) => locate(
            context,
            Num::from_fraction(*seconds).times(&context.sample_rate)?,
        )?,
    };
    if placed.bar > context.bars.max {
        return Err(ItemFault::LocatedBar);
    }
    if placed.bar < context.bars.min {
        return Err(context.bars.below_fault());
    }
    Ok(placed)
}

fn locate(context: &Context<'_>, time: Num) -> Result<Placed, ExactError> {
    let location = context.map.locate(&time)?;
    Ok(Placed {
        bar: location.bar(),
        span: location.span(),
        fraction: location.fraction().clone(),
        time,
    })
}

/// The anchor of a request: where cycle 0 starts, as an exact time and as a span
/// count.
#[derive(Debug, Clone)]
pub(crate) struct Anchor {
    pub(crate) time: Num,
    pub(crate) span_count: Num,
    pub(crate) bar: i64,
}

impl Anchor {
    /// Places the anchor. An anchor in a bar above the limit is
    /// [`ItemFault::LocatedBar`].
    pub(crate) fn new(context: &Context<'_>, instant: &Instant) -> Result<Self, ItemFault> {
        let placed = place(context, instant)?;
        Ok(Self {
            span_count: placed.span_count(context)?,
            time: placed.time,
            bar: placed.bar,
        })
    }

    /// The anchor's measure in a unit (the span count for `spans`).
    pub(crate) fn measure(
        &self,
        context: &Context<'_>,
        unit: OffsetUnit,
    ) -> Result<Num, ExactError> {
        if unit == OffsetUnit::Spans {
            Ok(self.span_count.clone())
        } else {
            context.map.measure(unit, &self.time)
        }
    }

    /// The position the anchor plus `amount` of `unit` lies at, in the unit's
    /// measure through the map (elapsed time for `frames` and `seconds`). A
    /// position in a bar below the range is [`ItemFault::BeforeOrigin`] (before
    /// 0.6) or [`ItemFault::PreRoll`] (from 0.6), never clamped; one in a bar
    /// above the limit is [`ItemFault::OffsetBar`].
    pub(crate) fn move_by(
        &self,
        context: &Context<'_>,
        unit: OffsetUnit,
        amount: &Num,
    ) -> Result<ResolvedPoint, ItemFault> {
        if unit == OffsetUnit::Spans {
            context.move_to_span_count(&self.span_count.plus(amount)?)
        } else {
            context.move_time(unit, &self.time, amount)
        }
    }
}

/// Whether every beat span of the timeline has the same length.
pub(crate) fn equal_spans(timeline: &Timeline) -> bool {
    let mut groups = timeline.beat_groups().iter();
    groups
        .next()
        .is_none_or(|first| groups.all(|group| group.length_frames() == first.length_frames()))
}

/// The length of a unit in frames in the request's own (first) definition,
/// except for a span, which has none. It is a constant length of the timeline
/// only when the map has no changes.
pub(crate) fn unit_length(context: &Context<'_>, unit: OffsetUnit) -> Option<Num> {
    let first = context.map.first_segment();
    match unit {
        OffsetUnit::Frames => Some(Num::from_integer(1)),
        OffsetUnit::Seconds => Some(context.sample_rate.clone()),
        OffsetUnit::WholeNotes => Some(first.whole_note_length().clone()),
        OffsetUnit::Bars => Some(first.bar_length().clone()),
        OffsetUnit::Spans => None,
    }
}

/// The length of a cycle in frames, in the **supported cases** of the contract
/// and only in them, as an exact fraction; `None` otherwise:
///
/// 1. the unit is not `spans` (the amount times the unit's length);
/// 2. the unit is `spans` and every beat span is equal (the amount times one
///    span);
/// 3. the unit is `spans` and the amount is a whole multiple of the number of
///    spans in a bar (the cycle is a whole number of bars).
///
/// These are the supported cases for 0.4, not a statement about every constant
/// cycle: the absence of a length does not mean the cycle is irregular. When the
/// map has changes a `bars`, `whole-notes` or `spans` cycle has no constant
/// length in frames, and only a `frames` or `seconds` cycle has one.
///
/// # Errors
/// [`ExactError::Overflow`] when the reduced length is beyond `2^127 - 1`.
pub(crate) fn cycle_frames(
    context: &Context<'_>,
    cycle: CycleLength,
) -> Result<Option<ExactFraction>, ExactError> {
    let amount = Num::from_fraction(cycle.amount);
    let changes = context.map.has_changes();
    if changes && !matches!(cycle.unit, OffsetUnit::Frames | OffsetUnit::Seconds) {
        return Ok(None);
    }
    if let Some(length) = unit_length(context, cycle.unit) {
        return amount.times(&length)?.to_fraction().map(Some);
    }
    let timeline = context.map.first_segment().timeline();
    if equal_spans(timeline) {
        let first = timeline
            .beat_groups()
            .first()
            .ok_or(ExactError::DivisionByZero)?;
        return amount
            .times(&Num::from_fraction(first.length_frames()))?
            .to_fraction()
            .map(Some);
    }
    let spans = i128::try_from(timeline.beat_groups().len()).map_err(|_| ExactError::Overflow)?;
    if cycle.amount.is_integer() && cycle.amount.numerator().checked_rem(spans) == Some(0) {
        let bars = amount.divided_by(&Num::from_integer(spans))?;
        return bars
            .times(&Num::from_fraction(timeline.bar_length_frames()))?
            .to_fraction()
            .map(Some);
    }
    Ok(None)
}

/// One answered `phase` point: the instant's coordinate, its cycle index (a whole
/// number) and its phase in `[0, 1)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhasedPoint {
    coordinate: Coordinate,
    cycle: ExactFraction,
    phase: ExactFraction,
}

impl PhasedPoint {
    /// The instant's coordinate, in lowest terms.
    #[must_use]
    pub const fn coordinate(&self) -> Coordinate {
        self.coordinate
    }

    /// The cycle index, a whole number (negative before the anchor).
    #[must_use]
    pub const fn cycle(&self) -> ExactFraction {
        self.cycle
    }

    /// The exact fraction of the cycle, at least 0 and below 1, in lowest terms.
    #[must_use]
    pub const fn phase(&self) -> ExactFraction {
        self.phase
    }
}

/// The answer to a `phase` request: the cycle length in frames in the supported
/// cases, and one entry for each point, in request order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Phased {
    cycle_frames: Option<ExactFraction>,
    points: Vec<PhasedPoint>,
}

impl Phased {
    /// The length of a cycle in frames, in the supported cases only.
    #[must_use]
    pub const fn cycle_frames(&self) -> Option<ExactFraction> {
        self.cycle_frames
    }

    /// Entry `i` answers point `i` of the request.
    #[must_use]
    pub fn points(&self) -> &[PhasedPoint] {
        &self.points
    }
}

/// The cycle index and phase of one instant: its position is `(m(t) - m(anchor))
/// / length` in the cycle unit's measure (the span count for `spans`).
fn phase_item(
    context: &Context<'_>,
    anchor_measure: &Num,
    cycle: CycleLength,
    amount: &Num,
    instant: &Instant,
) -> Result<PhasedPoint, ItemFault> {
    let placed = place(context, instant)?;
    let measure = if cycle.unit == OffsetUnit::Spans {
        placed.span_count(context)?
    } else {
        context.map.measure(cycle.unit, &placed.time)?
    };
    let position = measure.minus(anchor_measure)?.divided_by(amount)?;
    let cycle = position.floor()?;
    let phase = position.minus(&cycle)?;
    let number = u32::try_from(placed.span)
        .ok()
        .and_then(|index| index.checked_add(1))
        .ok_or(ExactError::Overflow)?;
    Ok(PhasedPoint {
        coordinate: Coordinate::new(placed.bar, number, placed.fraction.to_fraction()?),
        cycle: cycle.to_fraction()?,
        phase: phase.to_fraction()?,
    })
}

/// Finds the cycle index and exact phase of each instant (`phase`).
///
/// Points are answered in order and the first failure ends the request. The
/// anchor is placed first, then the cycle summary (the supported cases), then each
/// point. `bars` is the range of bars an instant may lie in (1 to 1,010,000 on the
/// wire).
///
/// # Errors
/// [`CycleError::Anchor`] for an anchor in a bar outside `bars`;
/// [`CycleError::Summary`] for a cycle length in frames beyond `2^127 - 1`;
/// [`CycleError::Item`] for the first point in a bar outside `bars` or with a
/// required output beyond `2^127 - 1`; [`CycleError::Timeline`] when the layout
/// cannot be worked out.
pub fn phase_points(
    map: &TimelineMap,
    cycle: CycleLength,
    anchor: &Instant,
    points: &[Instant],
    bars: BarBounds,
) -> Result<Phased, CycleError> {
    let (context, _) =
        Context::new(map, &[], FrameRounding::Off, bars).map_err(CycleError::Timeline)?;
    let anchor = Anchor::new(&context, anchor).map_err(CycleError::Anchor)?;
    let summary = cycle_frames(&context, cycle).map_err(CycleError::Summary)?;
    let anchor_measure = anchor
        .measure(&context, cycle.unit)
        .map_err(CycleError::Timeline)?;
    let amount = Num::from_fraction(cycle.amount);
    // Bounded up-front allocation: the caller's count is not trusted here.
    let mut answered = Vec::with_capacity(points.len().min(1 << 16));
    for (index, point) in points.iter().enumerate() {
        answered.push(
            phase_item(&context, &anchor_measure, cycle, &amount, point)
                .map_err(|fault| CycleError::Item { index, fault })?,
        );
    }
    Ok(Phased {
        cycle_frames: summary,
        points: answered,
    })
}

/// One item of an `unphase` request: a cycle index and a phase in `[0, 1)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnphaseInput {
    /// The cycle index, negative before the anchor.
    pub cycle: i128,
    /// The phase, in lowest terms, at least 0 and below 1.
    pub phase: ExactFraction,
}

/// The answer to an `unphase` request: the cycle length in frames in the
/// supported cases, one position for each item and the grid's own list of
/// unavailable spans.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unphased {
    cycle_frames: Option<ExactFraction>,
    points: Vec<ResolvedPoint>,
    unavailable_spans: Vec<UnavailableSpan>,
}

impl Unphased {
    /// The length of a cycle in frames, in the supported cases only.
    #[must_use]
    pub const fn cycle_frames(&self) -> Option<ExactFraction> {
        self.cycle_frames
    }

    /// Entry `i` answers item `i` of the request.
    #[must_use]
    pub fn points(&self) -> &[ResolvedPoint] {
        &self.points
    }

    /// The divisions too fine for a beat group, as a grid request with the same
    /// timeline and divisions has them.
    #[must_use]
    pub fn unavailable_spans(&self) -> &[UnavailableSpan] {
        &self.unavailable_spans
    }
}

/// Finds the instant of each cycle index and phase (`unphase`), the inverse of
/// [`phase_points`]: the anchor plus `(cycle + phase) x length`, exactly. It is
/// `offset` of the anchor by that many lengths.
///
/// Items are answered in order and the first failure ends the request. The
/// divisions decide each position's `divisions` and the unavailable spans; they
/// add no points.
///
/// # Errors
/// As [`phase_points`]; an item whose position is in a bar below the range is
/// [`ItemFault::BeforeOrigin`] (before 0.6) or [`ItemFault::PreRoll`] (from 0.6) and
/// one in a bar above it [`ItemFault::OffsetBar`].
pub fn unphase_items(
    map: &TimelineMap,
    cycle: CycleLength,
    anchor: &Instant,
    items: &[UnphaseInput],
    choices: (&[Division], FrameRounding),
    bars: BarBounds,
) -> Result<Unphased, CycleError> {
    let (divisions, rounding) = choices;
    let (context, unavailable_spans) =
        Context::new(map, divisions, rounding, bars).map_err(CycleError::Timeline)?;
    let anchor = Anchor::new(&context, anchor).map_err(CycleError::Anchor)?;
    let summary = cycle_frames(&context, cycle).map_err(CycleError::Summary)?;
    let amount = Num::from_fraction(cycle.amount);
    let mut points = Vec::with_capacity(items.len().min(1 << 16));
    for (index, item) in items.iter().enumerate() {
        let moved = || -> Result<Num, ExactError> {
            Num::from_integer(item.cycle)
                .plus(&Num::from_fraction(item.phase))?
                .times(&amount)
        };
        let point = moved()
            .map_err(ItemFault::from)
            .and_then(|moved| anchor.move_by(&context, cycle.unit, &moved))
            .map_err(|fault| CycleError::Item { index, fault })?;
        points.push(point);
    }
    let unavailable_spans = context
        .listed_unavailable(
            unavailable_spans,
            points.iter().map(|point| point.coordinate().bar()),
        )
        .ok_or(CycleError::UnavailableEntries)?;
    Ok(Unphased {
        cycle_frames: summary,
        points,
        unavailable_spans,
    })
}
