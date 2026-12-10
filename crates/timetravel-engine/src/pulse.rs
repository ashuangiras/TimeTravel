//! **Internal**: not part of the consumer API; it may change without notice.
//!
//! The 0.8 operations `pulses` and `pulse-count` in the engine's own terms (contract
//! 0.8, sections 5 and 6): the instants of a pulse train inside a half-open range of
//! whole frames, and how many there are. Like the rest of the engine this module
//! knows nothing of the wire contract; `api` validates the request, calls it with
//! plain values and translates what it returns.
//!
//! # The train
//!
//! Pulse *k* (the cycle index, negative before the anchor) is the instant whose
//! measure in the cycle length's unit
//! ([`crate::timeline::TimelineMap::measure`]) is the anchor's measure plus *k*
//! cycle lengths. It is a lattice in the measure, so across a tempo or meter
//! change a `whole-notes`, `bars` or `spans` train follows the unit and a
//! `frames` or `seconds` train keeps its elapsed time.
//!
//! # Membership and the count
//!
//! A window `[a, b)` of whole frames is cut to the timeline in the **time domain**
//! exactly as [`crate::window`] cuts it (shifted by half a frame first for
//! `nearest-frame`), giving exact times `lo < hi`. The pulses it selects are the
//! *k* from `ceil((m(lo) - m(anchor)) / length)` up to
//! `ceil((m(hi) - m(anchor)) / length) - 1`, `m` the measure in the unit, and the
//! count is the difference of the two ceilings: nothing is built to count, so the
//! count costs the same for a window of any length. Every intermediate is an
//! exact [`Num`] that is never refused for its size; only a reduced output beyond
//! `2^127 - 1` is.
//!
//! A pulse is identified by its exact time and its cycle index, never by a frame:
//! two pulses in one sample are two positions.

use crate::cycle::{Anchor, CycleLength, Instant};
use crate::generator::FrameRounding;
use crate::operations::ResolvedPoint;
use crate::timeline::TimelineMap;
use crate::timing::{BarBounds, Context, ItemFault, OffsetUnit};
use crate::window::{Assignment, WindowError, cut};
use timetravel_exact::{ExactError, Num};

/// Why a request of pulses was not answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PulseError {
    /// The anchor is outside the timeline's bars, or its time cannot be written.
    Anchor(ItemFault),
    /// The window starts before the floor or ends beyond the endpoint.
    Window(WindowError),
    /// The layout could not be worked out.
    Timeline(ExactError),
    /// The count, or a pulse, is a required output beyond `2^127 - 1`.
    Output(ExactError),
}

/// One pulse: its cycle index and its position.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Pulse {
    pub(crate) cycle: i128,
    pub(crate) position: ResolvedPoint,
}

/// The pulses a window selects, found but not built: the first cycle index and
/// the count.
pub(crate) struct Lattice<'a> {
    context: Context<'a>,
    unit: OffsetUnit,
    length: Num,
    anchor_measure: Num,
    first: Num,
    count: u128,
}

/// Places the anchor and counts the pulses of the window `window` under
/// `assignment`: the anchor's bar first (7.1), then the window's start and end
/// (7.2, 7.3), then the count (7.4).
///
/// `bars` is the range of bars an instant may lie in (-999 to 1,010,000).
///
/// # Errors
/// [`PulseError::Anchor`] for an anchor in a bar outside `bars` or with a time
/// that cannot be written; [`PulseError::Window`] for a window that starts below
/// the floor or ends beyond the endpoint; [`PulseError::Output`] for a count
/// beyond `2^127 - 1`.
pub(crate) fn lattice<'a>(
    map: &'a TimelineMap,
    cycle: CycleLength,
    anchor: &Instant,
    window: (i128, i128),
    choices: (Assignment, FrameRounding),
    bars: BarBounds,
) -> Result<Lattice<'a>, PulseError> {
    let (assignment, rounding) = choices;
    let (context, _) = Context::new(map, &[], rounding, bars).map_err(PulseError::Timeline)?;
    let anchor = Anchor::new(&context, anchor).map_err(PulseError::Anchor)?;
    let interval = cut(map, window, assignment, bars).map_err(PulseError::Window)?;
    let length = Num::from_fraction(cycle.amount);
    let anchor_measure = anchor
        .measure(&context, cycle.unit)
        .map_err(PulseError::Timeline)?;
    let (first, count) = match interval {
        Some((lo, hi)) => {
            let from = ceil_position(map, cycle.unit, &lo, &anchor_measure, &length)?;
            let to = ceil_position(map, cycle.unit, &hi, &anchor_measure, &length)?;
            let count = to
                .minus(&from)
                .and_then(|count| count.to_fraction())
                .map_err(PulseError::Output)?;
            let count = u128::try_from(count.numerator())
                .map_err(|_| PulseError::Output(ExactError::Overflow))?;
            (from, count)
        }
        None => (Num::from_integer(0), 0),
    };
    Ok(Lattice {
        context,
        unit: cycle.unit,
        length,
        anchor_measure,
        first,
        count,
    })
}

/// `ceil((m(time) - m(anchor)) / length)`: the first cycle index at or after
/// `time`.
fn ceil_position(
    map: &TimelineMap,
    unit: OffsetUnit,
    time: &Num,
    anchor_measure: &Num,
    length: &Num,
) -> Result<Num, PulseError> {
    let measure = map.measure(unit, time).map_err(PulseError::Timeline)?;
    measure
        .minus(anchor_measure)
        .and_then(|distance| distance.divided_by(length))
        .and_then(|position| position.ceil())
        .map_err(PulseError::Output)
}

impl Lattice<'_> {
    /// The number of pulses the window selects.
    pub(crate) const fn count(&self) -> u128 {
        self.count
    }

    /// The pulses, ascending by exact time. The caller has checked the count
    /// against its limit: this builds one position for each.
    ///
    /// # Errors
    /// [`PulseError::Output`] for the first pulse with an output beyond
    /// `2^127 - 1`; no partial list is returned.
    pub(crate) fn pulses(&self) -> Result<Vec<Pulse>, PulseError> {
        let map = self.context.map;
        let wanted =
            usize::try_from(self.count).map_err(|_| PulseError::Output(ExactError::Overflow))?;
        let mut pulses = Vec::with_capacity(wanted.min(1 << 16));
        let one = Num::from_integer(1);
        let mut index = self.first.clone();
        for _ in 0..wanted {
            pulses.push(self.pulse(map, &index).map_err(PulseError::Output)?);
            index = index.plus(&one).map_err(PulseError::Output)?;
        }
        Ok(pulses)
    }

    fn pulse(&self, map: &TimelineMap, index: &Num) -> Result<Pulse, ExactError> {
        let measure = self.anchor_measure.plus(&index.times(&self.length)?)?;
        let time = map.time_at(self.unit, &measure)?;
        let located = map.locate(&time)?;
        let position =
            self.context
                .position(located.bar(), located.span(), located.fraction(), &time)?;
        let cycle = index.to_fraction()?;
        debug_assert!(cycle.is_integer());
        Ok(Pulse {
            cycle: cycle.numerator(),
            position,
        })
    }
}
