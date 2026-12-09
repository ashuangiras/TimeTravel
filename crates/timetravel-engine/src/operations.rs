//! **Internal**: not part of the consumer API; it may change without notice.
//!
//! The 0.2 operations in the engine's own terms (contract 0.2): `resolve` turns
//! musical coordinates into exact times and `reexpress` turns coordinates or
//! frame positions into times at other sample rates. Like the grid generator
//! this module knows nothing of the wire contract; `api` validates the request,
//! calls it with plain values and translates what it returns.
//!
//! A point is answered one at a time, in request order, and the first point
//! that cannot be answered stops the whole request ([`PointError`]; nothing
//! partial is returned, decision D5). A point is refused only when a reduced
//! **output** needs a component beyond `2^127 - 1` (decision D4): the time is
//! built from parts that are kept apart ([`SplitTime`]), never as one fraction,
//! so a wide intermediate alone never refuses a point.
//!
//! The time of a coordinate is the grid's formula, `(bar - 1) x B + start +
//! fraction x length` frames, with `B` the length of a bar and `start` and
//! `length` the span's. `divisions` of a point are the requested divisions that
//! are available in its span (a step of one frame or more, as for the grid) and
//! whose ticks include the point; `unavailableSpans` is the grid's own list.

use crate::exact::{ExactError, ExactFraction, FramePosition, SplitTime};
use crate::generator::{Division, FrameRounding, UnavailableSpan, split_by_availability};
use crate::timeline::Timeline;

/// A musical coordinate that passed its value checks: a bar (from 1, or from -999 at
/// contract 0.6, bar 0 and below being the bars before bar 1), a beat span
/// of the timeline's bar and a fraction of that span, at least 0 and below 1, in
/// lowest terms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Coordinate {
    bar: i64,
    span: u32,
    fraction: ExactFraction,
}

impl Coordinate {
    /// Builds a coordinate. The checks that make it valid (bar of 1 or more,
    /// span within the bar, fraction below 1) belong to the caller; the engine
    /// answers any coordinate on any timeline (BR2.4) and reports one that
    /// names no span or no bar as an [`ExactError`] rather than panicking.
    #[must_use]
    pub const fn new(bar: i64, span: u32, fraction: ExactFraction) -> Self {
        Self {
            bar,
            span,
            fraction,
        }
    }

    /// The bar, counting from 1.
    #[must_use]
    pub const fn bar(&self) -> i64 {
        self.bar
    }

    /// The beat span within the bar, counting from 1.
    #[must_use]
    pub const fn span(&self) -> u32 {
        self.span
    }

    /// The fraction of the span, in lowest terms.
    #[must_use]
    pub const fn fraction(&self) -> ExactFraction {
        self.fraction
    }
}

/// One point of a `reexpress` request: a coordinate, or a time in frames at the
/// timeline's own sample rate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointInput {
    /// A coordinate, resolved to a time first.
    Coordinate(Coordinate),
    /// A frame position: its whole frame and the remainder after it, at the
    /// timeline's sample rate. No bar is named, so none is checked.
    Frame(SplitTime),
}

/// Why a request of points was not answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointError {
    /// A calculation that belongs to the timeline and no point failed.
    Timeline(ExactError),
    /// The point at `index` (counting from 0, in request order) has an output
    /// that cannot be represented, or could not be calculated.
    Point {
        /// The point's place in the request.
        index: usize,
        /// What failed.
        error: ExactError,
    },
}

/// One answered `resolve` point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedPoint {
    coordinate: Coordinate,
    time: FramePosition,
    elapsed_seconds: ExactFraction,
    frames: Vec<i128>,
    nearest_frame: Option<i128>,
    divisions: Vec<u64>,
}

impl ResolvedPoint {
    /// Builds a point from its parts: the engine's other operations (`locate`
    /// and `offset`, contract 0.3) answer with the same position.
    pub(crate) const fn new(
        coordinate: Coordinate,
        time: FramePosition,
        elapsed_seconds: ExactFraction,
        frames: Vec<i128>,
        nearest_frame: Option<i128>,
        divisions: Vec<u64>,
    ) -> Self {
        Self {
            coordinate,
            time,
            elapsed_seconds,
            frames,
            nearest_frame,
            divisions,
        }
    }

    /// The coordinate that was resolved.
    #[must_use]
    pub const fn coordinate(&self) -> Coordinate {
        self.coordinate
    }

    /// The exact time, as a whole frame and a remainder.
    #[must_use]
    pub const fn time(&self) -> FramePosition {
        self.time
    }

    /// The exact elapsed seconds, `time / sampleRate`.
    #[must_use]
    pub const fn elapsed_seconds(&self) -> ExactFraction {
        self.elapsed_seconds
    }

    /// One frame when the time lies on a frame, otherwise the frame before and
    /// the frame after.
    #[must_use]
    pub fn frames(&self) -> &[i128] {
        &self.frames
    }

    /// The nearest whole frame, present only when it was requested.
    #[must_use]
    pub const fn nearest_frame(&self) -> Option<i128> {
        self.nearest_frame
    }

    /// The requested divisions that are available in the point's span and reach
    /// it, ascending; empty when none does or none was requested.
    #[must_use]
    pub fn divisions(&self) -> &[u64] {
        &self.divisions
    }
}

/// The answer to a `resolve` request: one entry for each point, in request
/// order, and the grid's own list of unavailable spans.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    points: Vec<ResolvedPoint>,
    unavailable_spans: Vec<UnavailableSpan>,
}

impl Resolved {
    /// Builds an answer from its points and the unavailable spans (shared with
    /// `offset`, contract 0.3, whose result has the same shape).
    pub(crate) const fn new(
        points: Vec<ResolvedPoint>,
        unavailable_spans: Vec<UnavailableSpan>,
    ) -> Self {
        Self {
            points,
            unavailable_spans,
        }
    }

    /// Entry `i` answers point `i` of the request.
    #[must_use]
    pub fn points(&self) -> &[ResolvedPoint] {
        &self.points
    }

    /// The divisions too fine for a beat group, ordered by division then group,
    /// exactly as a grid request with the same timeline and divisions has them.
    #[must_use]
    pub fn unavailable_spans(&self) -> &[UnavailableSpan] {
        &self.unavailable_spans
    }
}

/// One time at one target sample rate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RateTime {
    sample_rate: u64,
    time: FramePosition,
    frames: Vec<i128>,
    nearest_frame: Option<i128>,
}

impl RateTime {
    /// The target rate, in Hz.
    #[must_use]
    pub const fn sample_rate(&self) -> u64 {
        self.sample_rate
    }

    /// The exact time at that rate.
    #[must_use]
    pub const fn time(&self) -> FramePosition {
        self.time
    }

    /// One frame when the time lies on a frame, otherwise the frame before and
    /// the frame after.
    #[must_use]
    pub fn frames(&self) -> &[i128] {
        &self.frames
    }

    /// The nearest whole frame, present only when it was requested.
    #[must_use]
    pub const fn nearest_frame(&self) -> Option<i128> {
        self.nearest_frame
    }
}

/// One answered `reexpress` point: its elapsed seconds and its time at each
/// target rate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReexpressedPoint {
    elapsed_seconds: ExactFraction,
    at_rates: Vec<RateTime>,
}

impl ReexpressedPoint {
    /// The point's time divided by the timeline's sample rate, exactly.
    #[must_use]
    pub const fn elapsed_seconds(&self) -> ExactFraction {
        self.elapsed_seconds
    }

    /// Entry `j` answers target rate `j`, in the request's order, repeats kept.
    #[must_use]
    pub fn at_rates(&self) -> &[RateTime] {
        &self.at_rates
    }
}

/// Where each coordinate of a timeline falls: the length of a bar and, for each
/// span of a bar, its start within the bar, worked out once for a request.
struct Placer<'a> {
    timeline: &'a Timeline,
    /// The start of each span within a bar; an entry is the error of the sum that
    /// could not be formed (it fails only the points that name that span).
    span_starts: Vec<Result<ExactFraction, ExactError>>,
}

impl<'a> Placer<'a> {
    fn new(timeline: &'a Timeline) -> Self {
        let mut span_starts = Vec::with_capacity(timeline.beat_groups().len());
        let mut start: Result<ExactFraction, ExactError> = ExactFraction::from_integer(0);
        for group in timeline.beat_groups() {
            span_starts.push(start);
            start = start.and_then(|so_far| so_far.checked_add(group.length_frames()));
        }
        Self {
            timeline,
            span_starts,
        }
    }

    /// The exact time of a coordinate, kept as whole frame and remainder.
    fn time_of(&self, coordinate: &Coordinate) -> Result<SplitTime, ExactError> {
        let index = usize::try_from(coordinate.span)
            .ok()
            .and_then(|span| span.checked_sub(1))
            .ok_or(ExactError::DivisionByZero)?;
        let group = self
            .timeline
            .beat_groups()
            .get(index)
            .ok_or(ExactError::DivisionByZero)?;
        let span_start = (*self
            .span_starts
            .get(index)
            .ok_or(ExactError::DivisionByZero)?)?;
        let bars_before = i128::from(coordinate.bar).saturating_sub(1);
        let bar_start = ExactFraction::from_integer(bars_before)?
            .checked_mul(self.timeline.bar_length_frames())?;
        let origin = SplitTime::from_fraction(bar_start.checked_add(span_start)?)?;
        origin.plus(SplitTime::from_product(
            coordinate.fraction,
            group.length_frames(),
        )?)
    }
}

/// The requested divisions as the grid sees them: sorted, repeats removed.
pub(crate) fn distinct(divisions: &[Division]) -> Vec<Division> {
    let mut requested = divisions.to_vec();
    requested.sort_unstable();
    requested.dedup();
    requested
}

/// The frames of a time and, when asked, its nearest frame.
pub(crate) fn frames_of(
    time: &SplitTime,
    rounding: FrameRounding,
) -> Result<(Vec<i128>, Option<i128>), ExactError> {
    let nearest = match rounding {
        FrameRounding::Off => None,
        FrameRounding::Nearest => Some(time.nearest_frame()?),
    };
    Ok((time.frames()?, nearest))
}

/// The available divisions that reach a point: a division `d` has a tick at
/// `p/q` (in lowest terms) exactly when `q` divides `d`.
pub(crate) fn members(available: &[Division], fraction: ExactFraction) -> Vec<u64> {
    available
        .iter()
        .map(|division| division.get())
        .filter(|division| i128::from(*division).checked_rem(fraction.denominator()) == Some(0))
        .collect()
}

/// Resolves coordinates to exact times (`resolve`).
///
/// Points are answered in order and the first failure ends the request. The
/// divisions are the request's, with any repeats; they are deduplicated here as
/// for the grid.
///
/// # Errors
/// [`PointError::Point`] for the first point with an output beyond `2^127 - 1`
/// (the exact value bound); [`PointError::Timeline`] when the availability of a
/// division cannot be worked out.
pub fn resolve_points(
    timeline: &Timeline,
    points: &[Coordinate],
    divisions: &[Division],
    rounding: FrameRounding,
) -> Result<Resolved, PointError> {
    let (unavailable_spans, available_by_group) =
        split_by_availability(timeline, &distinct(divisions)).map_err(PointError::Timeline)?;
    let placer = Placer::new(timeline);
    let answer = |coordinate: &Coordinate| -> Result<ResolvedPoint, ExactError> {
        let time = placer.time_of(coordinate)?;
        let (frames, nearest_frame) = frames_of(&time, rounding)?;
        let available = usize::try_from(coordinate.span)
            .ok()
            .and_then(|span| span.checked_sub(1))
            .and_then(|index| available_by_group.get(index))
            .map_or(&[][..], Vec::as_slice);
        Ok(ResolvedPoint {
            coordinate: *coordinate,
            time: time.position(),
            elapsed_seconds: time.seconds(timeline.sample_rate())?,
            frames,
            nearest_frame,
            divisions: members(available, coordinate.fraction),
        })
    };
    // Bounded up-front allocation: the caller's point count is not trusted here.
    let mut answered = Vec::with_capacity(points.len().min(1 << 16));
    for (index, coordinate) in points.iter().enumerate() {
        answered.push(answer(coordinate).map_err(|error| PointError::Point { index, error })?);
    }
    Ok(Resolved {
        points: answered,
        unavailable_spans,
    })
}

/// Re-expresses points at target sample rates (`reexpress`).
///
/// Each point's time is worked out as in [`resolve_points`] (a frame position
/// is already a time at the timeline's sample rate), its elapsed seconds are the
/// time over that rate, and its time at each target rate, in the order given
/// and with repeats answered again, is the time scaled by the target rate over
/// the timeline's.
///
/// # Errors
/// [`PointError::Point`] for the first point with an output beyond `2^127 - 1`.
pub fn reexpress_points(
    timeline: &Timeline,
    points: &[PointInput],
    sample_rates: &[u64],
    rounding: FrameRounding,
) -> Result<Vec<ReexpressedPoint>, PointError> {
    let placer = Placer::new(timeline);
    let own_rate = timeline.sample_rate();
    let answer = |input: &PointInput| -> Result<ReexpressedPoint, ExactError> {
        let time = match input {
            PointInput::Coordinate(coordinate) => placer.time_of(coordinate)?,
            PointInput::Frame(time) => *time,
        };
        let elapsed_seconds = time.seconds(own_rate)?;
        let mut at_rates = Vec::with_capacity(sample_rates.len());
        for rate in sample_rates {
            let at_rate = time.scaled(*rate, own_rate)?;
            let (frames, nearest_frame) = frames_of(&at_rate, rounding)?;
            at_rates.push(RateTime {
                sample_rate: *rate,
                time: at_rate.position(),
                frames,
                nearest_frame,
            });
        }
        Ok(ReexpressedPoint {
            elapsed_seconds,
            at_rates,
        })
    };
    let mut answered = Vec::with_capacity(points.len().min(1 << 16));
    for (index, input) in points.iter().enumerate() {
        answered.push(answer(input).map_err(|error| PointError::Point { index, error })?);
    }
    Ok(answered)
}
