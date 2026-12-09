//! **Internal**: not part of the consumer API; it may change without notice.
//!
//! The 0.4 operation `coincidence` in the engine's own terms (contract 0.4,
//! section 2.7): where cycles that all start at one shared anchor meet again, and
//! their period. Like the rest of the engine this module knows nothing of the
//! wire contract; `api` validates the request, calls it with plain values and
//! translates what it returns.
//!
//! # What a coincidence is
//!
//! An instant at which **every** cycle is at phase 0, all cycles starting at the
//! anchor. Cycle *i* has phase 0 exactly at the anchor plus whole multiples of
//! its length, so the coincidences are the anchor plus the whole multiples of the
//! **period** *P*, the least positive length that is a whole multiple of every
//! cycle's length: for lengths in lowest terms `lcm(a/b, c/d) = lcm(a, c) /
//! gcd(b, d)`, folded over the list ([`Num::lcm`]). The points are the anchor plus
//! *k* x *P* for *k* from 0 (the anchor itself) to `count - 1`; a `count` of 0
//! returns the period alone.
//!
//! # Units
//!
//! Cycles in different units are converted to frames and combined. When every
//! beat span has the same length a `spans` cycle is a constant number of frames
//! and converts. When the spans differ, a `spans` cycle is a length in span
//! counts and cannot be combined with a cycle in time: mixing them is a 0.4 scope
//! choice ([`unit_mix_at`], refused by `api` as `unit-mix`), not a mathematical
//! impossibility. A request whose cycles are all in `spans` works in span counts
//! in any meter: its period is *P* spans.
//!
//! The period in frames and seconds is reported in the supported cases only (every
//! cycle in a time unit, or equal spans, or every cycle in `spans` with a period
//! that is a whole number of bars); a period that is a constant number of frames
//! for another reason is not reported in frames.
//!
//! Over a timeline map with changes every cycle must belong to one class (elapsed
//! time, `whole-notes`, `bars` or `spans`) and the period is found in that class's
//! measure; the period is held in the class's own field. How a request that mixes
//! classes is refused, and how the new period fields appear on the wire, belong to
//! contract 0.7 and are not built here.

use crate::cycle::{Anchor, CycleError, CycleLength, Instant, equal_spans, unit_length};
use crate::generator::{Division, FrameRounding, UnavailableSpan};
use crate::operations::ResolvedPoint;
use crate::timeline::TimelineMap;
use crate::timing::{BarBounds, Context, OffsetUnit};
use timetravel_exact::{ExactError, ExactFraction, Num};

/// The index of the first cycle whose kind (`spans` or not) differs from the
/// first cycle's, when the beat spans of the timeline are not all equal
/// (`equal_spans` false): the entry `unit-mix` is refused at (contract 0.4,
/// section 2.7). `None` when the spans are equal, or no cycle differs.
#[must_use]
pub fn unit_mix_at(equal_spans: bool, cycles: &[CycleLength]) -> Option<usize> {
    if equal_spans {
        return None;
    }
    let first = cycles.first()?.unit == OffsetUnit::Spans;
    cycles
        .iter()
        .position(|cycle| (cycle.unit == OffsetUnit::Spans) != first)
}

/// `unit-mix` over a map with changes (contract 0.7, section 3.6): the index of
/// the first cycle whose class (elapsed time for `frames` and `seconds` together,
/// `whole-notes`, `bars` or `spans`) differs from the first cycle's. Decided by
/// the request's shape, whatever the meter. `None` when every cycle is of one
/// class.
#[must_use]
pub fn class_mix_at(cycles: &[CycleLength]) -> Option<usize> {
    let first = Class::of(cycles.first()?.unit);
    cycles
        .iter()
        .position(|cycle| Class::of(cycle.unit) != first)
}

/// The answer to a `coincidence` request: the period, the points and the grid's
/// own list of unavailable spans.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coincidences {
    period_frames: Option<ExactFraction>,
    period_seconds: Option<ExactFraction>,
    period_spans: Option<ExactFraction>,
    period_bars: Option<ExactFraction>,
    period_whole_notes: Option<ExactFraction>,
    points: Vec<ResolvedPoint>,
    unavailable_spans: Vec<UnavailableSpan>,
}

impl Coincidences {
    /// The period in frames, in the supported cases only.
    #[must_use]
    pub const fn period_frames(&self) -> Option<ExactFraction> {
        self.period_frames
    }

    /// The period in seconds (`period_frames` over the sample rate), present with
    /// `period_frames`.
    #[must_use]
    pub const fn period_seconds(&self) -> Option<ExactFraction> {
        self.period_seconds
    }

    /// The period in beat spans, when every cycle is in `spans`.
    #[must_use]
    pub const fn period_spans(&self) -> Option<ExactFraction> {
        self.period_spans
    }

    /// The period in bars, when the map has changes and every cycle is in `bars`
    /// (contract 0.7; not yet on the wire).
    #[must_use]
    pub const fn period_bars(&self) -> Option<ExactFraction> {
        self.period_bars
    }

    /// The period in whole notes, when the map has changes and every cycle is in
    /// `whole-notes` (contract 0.7; not yet on the wire).
    #[must_use]
    pub const fn period_whole_notes(&self) -> Option<ExactFraction> {
        self.period_whole_notes
    }

    /// The anchor plus *k* periods for *k* from 0 to `count - 1`; empty when
    /// `count` is 0.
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

/// The period of the cycles, in frames, or in beat spans when `in_spans` (every
/// cycle is in `spans` and the spans are not all equal), as an exact value that
/// is never refused for its size.
fn lcm_of_cycles(
    context: &Context<'_>,
    cycles: &[CycleLength],
    in_spans: bool,
) -> Result<Num, ExactError> {
    let one_span = context
        .map
        .first_segment()
        .timeline()
        .beat_groups()
        .first()
        .map(|group| Num::from_fraction(group.length_frames()));
    let mut period: Option<Num> = None;
    for cycle in cycles {
        let amount = Num::from_fraction(cycle.amount);
        let length = if in_spans {
            amount
        } else if let Some(unit) = unit_length(context, cycle.unit) {
            amount.times(&unit)?
        } else {
            // A `spans` cycle in a timeline whose spans are equal: one span is
            // one length.
            amount.times(one_span.as_ref().ok_or(ExactError::DivisionByZero)?)?
        };
        period = Some(match period {
            Some(so_far) => so_far.lcm(&length)?,
            None => length,
        });
    }
    period.ok_or(ExactError::DivisionByZero)
}

/// Finds the period of cycles that share an anchor and the first `count` points
/// at which they meet (`coincidence`).
///
/// The anchor is placed first, then the period (a required output: each field
/// the result carries must fit `2^127 - 1` after reduction), then each point in
/// order; the first failure ends the request and nothing is returned for any
/// point. The caller refuses [`unit_mix_at`] before calling.
///
/// # Errors
/// [`CycleError::Anchor`] for an anchor in a bar outside `bars`;
/// [`CycleError::Summary`] when a period field is beyond `2^127 - 1`;
/// [`CycleError::Item`] (its `index` is the point's *k*) for the first point in a
/// bar outside `bars` or with a required output beyond `2^127 - 1`;
/// [`CycleError::Timeline`] when the layout cannot be worked out or there is no
/// cycle.
pub fn coincidences(
    map: &TimelineMap,
    cycles: &[CycleLength],
    anchor: &Instant,
    count: u64,
    choices: (&[Division], FrameRounding),
    bars: BarBounds,
) -> Result<Coincidences, CycleError> {
    let (divisions, rounding) = choices;
    let (context, unavailable_spans) =
        Context::new(map, divisions, rounding, bars).map_err(CycleError::Timeline)?;
    let anchor = Anchor::new(&context, anchor).map_err(CycleError::Anchor)?;
    if map.has_changes() {
        return changed_coincidences(&context, cycles, &anchor, count);
    }

    let timeline = map.first_segment().timeline();
    let all_spans = cycles.iter().all(|cycle| cycle.unit == OffsetUnit::Spans);
    let in_spans = all_spans && !equal_spans(timeline);
    let period = lcm_of_cycles(&context, cycles, in_spans).map_err(CycleError::Timeline)?;
    let fields =
        period_fields(&context, &period, all_spans, in_spans).map_err(CycleError::Summary)?;

    let unit = if in_spans {
        OffsetUnit::Spans
    } else {
        OffsetUnit::Frames
    };
    let mut points = Vec::with_capacity(usize::try_from(count).unwrap_or(0).min(1 << 10));
    for index in 0..count {
        let moved = Num::from_integer(i128::from(index))
            .times(&period)
            .map_err(CycleError::Timeline)?;
        points.push(
            anchor
                .move_by(&context, unit, &moved)
                .map_err(|fault| CycleError::Item {
                    index: usize::try_from(index).unwrap_or(usize::MAX),
                    fault,
                })?,
        );
    }
    Ok(Coincidences {
        period_frames: fields.frames,
        period_seconds: fields.seconds,
        period_spans: fields.spans,
        period_bars: None,
        period_whole_notes: None,
        points,
        unavailable_spans,
    })
}

/// The kind of cycles a map with changes can combine (contract 0.7): every cycle
/// of a request must belong to one class, and the period is found in that
/// class's measure. The caller refuses a mix before calling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Class {
    /// `frames` and `seconds`, together: elapsed time.
    Elapsed,
    WholeNotes,
    Bars,
    Spans,
}

impl Class {
    const fn of(unit: OffsetUnit) -> Self {
        match unit {
            OffsetUnit::Frames | OffsetUnit::Seconds => Self::Elapsed,
            OffsetUnit::WholeNotes => Self::WholeNotes,
            OffsetUnit::Bars => Self::Bars,
            OffsetUnit::Spans => Self::Spans,
        }
    }

    /// The unit the class's measure (and its period) is counted in; elapsed time
    /// is counted in frames.
    const fn unit(self) -> OffsetUnit {
        match self {
            Self::Elapsed => OffsetUnit::Frames,
            Self::WholeNotes => OffsetUnit::WholeNotes,
            Self::Bars => OffsetUnit::Bars,
            Self::Spans => OffsetUnit::Spans,
        }
    }
}

/// `coincidence` over a map with changes: the points are the anchor plus *k*
/// periods in the measure of the cycles' class, the period being the least
/// common multiple of their lengths in that measure. Every cycle must be of one
/// class (the caller refuses a mix first, so a mix here is
/// [`CycleError::Timeline`]); the period is reported in the class's own field.
fn changed_coincidences(
    context: &Context<'_>,
    cycles: &[CycleLength],
    anchor: &Anchor,
    count: u64,
) -> Result<Coincidences, CycleError> {
    let class = cycles
        .first()
        .map(|cycle| Class::of(cycle.unit))
        .ok_or(CycleError::Timeline(ExactError::DivisionByZero))?;
    let mut period: Option<Num> = None;
    for cycle in cycles {
        if Class::of(cycle.unit) != class {
            return Err(CycleError::Timeline(ExactError::DivisionByZero));
        }
        let amount = Num::from_fraction(cycle.amount);
        let length = if cycle.unit == OffsetUnit::Seconds {
            amount
                .times(&context.sample_rate)
                .map_err(CycleError::Timeline)?
        } else {
            amount
        };
        period = Some(match period {
            Some(so_far) => so_far.lcm(&length).map_err(CycleError::Timeline)?,
            None => length,
        });
    }
    let period = period.ok_or(CycleError::Timeline(ExactError::DivisionByZero))?;
    let mut result = Coincidences {
        period_frames: None,
        period_seconds: None,
        period_spans: None,
        period_bars: None,
        period_whole_notes: None,
        points: Vec::new(),
        unavailable_spans: Vec::new(),
    };
    let reported = period.to_fraction().map_err(CycleError::Summary)?;
    match class {
        Class::Elapsed => {
            result.period_frames = Some(reported);
            result.period_seconds = Some(
                period
                    .divided_by(&context.sample_rate)
                    .and_then(|seconds| seconds.to_fraction())
                    .map_err(CycleError::Summary)?,
            );
        }
        Class::WholeNotes => result.period_whole_notes = Some(reported),
        Class::Bars => result.period_bars = Some(reported),
        Class::Spans => result.period_spans = Some(reported),
    }

    result.points = Vec::with_capacity(usize::try_from(count).unwrap_or(0).min(1 << 10));
    for index in 0..count {
        let moved = Num::from_integer(i128::from(index))
            .times(&period)
            .map_err(CycleError::Timeline)?;
        result.points.push(
            anchor
                .move_by(context, class.unit(), &moved)
                .map_err(|fault| CycleError::Item {
                    index: usize::try_from(index).unwrap_or(usize::MAX),
                    fault,
                })?,
        );
    }
    let bars = std::iter::once(anchor.bar)
        .chain(result.points.iter().map(|point| point.coordinate().bar()));
    result.unavailable_spans = context
        .listed_unavailable(Vec::new(), bars)
        .ok_or(CycleError::UnavailableEntries)?;
    Ok(result)
}

/// The period as the result reports it, each field only in the supported cases.
struct PeriodFields {
    frames: Option<ExactFraction>,
    seconds: Option<ExactFraction>,
    spans: Option<ExactFraction>,
}

fn period_fields(
    context: &Context<'_>,
    period: &Num,
    all_spans: bool,
    in_spans: bool,
) -> Result<PeriodFields, ExactError> {
    let timeline = context.map.first_segment().timeline();
    if in_spans {
        // The period is a number of spans; it is a constant length in frames only
        // when it is a whole number of bars.
        let spans =
            i128::try_from(timeline.beat_groups().len()).map_err(|_| ExactError::Overflow)?;
        let in_spans_text = period.to_fraction()?;
        let frames = if in_spans_text.is_integer()
            && in_spans_text.numerator().checked_rem(spans) == Some(0)
        {
            let bars = period.divided_by(&Num::from_integer(spans))?;
            Some(
                bars.times(&Num::from_fraction(timeline.bar_length_frames()))?
                    .to_fraction()?,
            )
        } else {
            None
        };
        let seconds = match frames {
            Some(frames) => Some(
                Num::from_fraction(frames)
                    .divided_by(&context.sample_rate)?
                    .to_fraction()?,
            ),
            None => None,
        };
        return Ok(PeriodFields {
            frames,
            seconds,
            spans: Some(in_spans_text),
        });
    }
    let frames = period.to_fraction()?;
    let seconds = period.divided_by(&context.sample_rate)?.to_fraction()?;
    let spans = if all_spans {
        let one_span = timeline
            .beat_groups()
            .first()
            .ok_or(ExactError::DivisionByZero)?
            .length_frames();
        Some(
            period
                .divided_by(&Num::from_fraction(one_span))?
                .to_fraction()?,
        )
    } else {
        None
    };
    Ok(PeriodFields {
        frames: Some(frames),
        seconds: Some(seconds),
        spans,
    })
}
