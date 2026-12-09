//! The grid generator (`GridGenerator`): ticks for each requested division,
//! merged by exact position (BR1.6, BR4.1 to BR4.12).
//!
//! A division splits each beat span into that many equal parts. Its ticks are
//! the part boundaries inside a span, counting the span's start and not its end
//! (which belongs to the next span). Ticks of several divisions that reach the
//! same exact point are one [`GridPosition`] naming every division that reaches
//! it, ascending. A division whose step is under one frame in a beat span is
//! reported as an [`UnavailableSpan`] and never dropped silently.
//!
//! The work is split in two so that an oversized request is refused before any
//! position exists:
//!
//! 1. [`plan`] decides availability, builds **one pattern per distinct group
//!    size** by a k-way merge over the available divisions (exact order, shared
//!    ticks counted once) and weighs the running total of every pattern, finished
//!    or partly built, by the number of spans of that size in one bar. The build
//!    stops at the first entry that makes the total over the whole range exceed
//!    the limit supplied, so a refused request costs at most about that many
//!    pattern entries and allocates no position (BR4.9).
//! 2. [`GridPlan::expand`] places each pattern at every bar's exact offset
//!    (BR4.10). It runs only for a request that passed.
//!
//! The generator takes any timeline, range and divisions it is given (BR2.4),
//! deduplicates the divisions itself (BR4.5), and owns the checks of the
//! `divisions` field ([`check_divisions`], BR1.6).
//!
//! For a caller of the engine, only [`FrameRounding`] (the rounding choice of a
//! typed request) belongs to the consumer API; the result's positions and
//! unavailable spans are read from the contract's result types. Everything
//! else here is internal: public for the workspace's own tests, and it may
//! change without notice.

use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;

use crate::input::{Field, LimitName, Limits, Rejection, Rule, WholeInput};
use crate::range::{Bar, BarRange, BeatSpan};
use crate::runs::{ReportedBars, unavailable_runs};
use crate::timeline::{Segment, Timeline, TimelineMap};
use timetravel_exact::{ExactError, ExactFraction, FramePosition};

/// A whole number of equal parts a beat span is split into; division 1 is the
/// beat group itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Division(u64);

impl Division {
    /// A division of 1 or more, or `None` for zero.
    #[must_use]
    pub const fn new(number: u64) -> Option<Self> {
        if number == 0 {
            None
        } else {
            Some(Self(number))
        }
    }

    /// The division number.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Whether positions also carry the nearest whole frame (BR4.12).
///
/// With [`FrameRounding::Nearest`] (`"frameRounding": "nearest"` on the wire)
/// every position, and every bar and beat-span boundary of the ruler, carries
/// its nearest whole frame (`nearestFrame`), an exact half going to the later
/// frame. Nothing else changes: the exact time, `frames`, `divisions` and the
/// range are the same either way. [`FrameRounding::Off`] is the wire field left
/// out; the typed request has no default, so it is always given.
///
/// # Examples
///
/// ```
/// use timetravel_engine::api::{TypedGridRequest, TypedMeter, TypedTempo, answer_typed};
/// use timetravel_engine::generator::FrameRounding;
/// use timetravel_engine::timeline::CountedNote;
///
/// // One bar of 4/4 at 120 quarter-note BPM and 48 kHz, division 7
/// // (`fixtures/grid/one-seventh-of-a-beat-and-nearest.json`).
/// let request = TypedGridRequest {
///     version: "0.1".to_owned(),
///     changes: Vec::new(),
///     tempo: TypedTempo {
///         value: "120".to_owned(),
///         note: CountedNote::Quarter,
///         dotted: false,
///     },
///     meter: TypedMeter {
///         numerator: 4,
///         denominator: 4,
///     },
///     beat_grouping: vec![1, 1, 1, 1],
///     sample_rate: 48_000,
///     start_bar: 1,
///     bar_count: 1,
///     divisions: vec![7],
///     frame_rounding: FrameRounding::Nearest,
/// };
/// let Ok(result) = answer_typed(&request) else {
///     panic!("the request is valid");
/// };
///
/// // One seventh of a beat is 24,000/7 frames: frame 3,428 plus 4/7 of a
/// // frame, between frames 3,428 and 3,429; the nearest whole frame is 3,429.
/// let tick = &result.positions[1];
/// assert_eq!(tick.coordinate.fraction.numerator, "1");
/// assert_eq!(tick.coordinate.fraction.denominator, "7");
/// assert_eq!(tick.time.frame, "3428");
/// assert_eq!(tick.time.remainder.numerator, "4");
/// assert_eq!(tick.time.remainder.denominator, "7");
/// assert_eq!(tick.frames, ["3428", "3429"]);
/// assert_eq!(tick.nearest_frame.as_deref(), Some("3429"));
///
/// // With rounding off the exact position is the same and has no nearest frame.
/// let off = TypedGridRequest {
///     frame_rounding: FrameRounding::Off,
///     ..request
/// };
/// let Ok(result) = answer_typed(&off) else {
///     panic!("the request is valid");
/// };
/// assert_eq!(result.positions[1].time, tick.time);
/// assert_eq!(result.positions[1].nearest_frame, None);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameRounding {
    /// No nearest frame is computed.
    Off,
    /// Every position carries its nearest frame, an exact half going to the
    /// later frame.
    Nearest,
}

/// Why a grid could not be generated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GridError {
    /// An exact calculation failed (for example beyond the `2^127 - 1` bound).
    Exact(ExactError),
    /// The request would produce more distinct positions than the limit
    /// supplied. Nothing was expanded; `pattern_entries_built` is how many
    /// pattern entries were built before the refusal (the work spent).
    TooManyPositions {
        /// The pattern entries built, counting the one that crossed the limit.
        pattern_entries_built: u64,
    },
}

impl From<ExactError> for GridError {
    fn from(error: ExactError) -> Self {
        Self::Exact(error)
    }
}

/// Checks the `divisions` field (BR1.6): at most `divisions_per_request`
/// entries as supplied, counted before duplicates are removed and before any
/// entry is looked at; then each entry in order, a whole number of 1 or more
/// and at most the `division` limit. An empty list is valid. The list is
/// returned as supplied, with repeats: the generator alone removes them.
///
/// # Errors
/// A [`Rejection`]: the `DivisionsPerRequest` limit on `divisions`; or, at the
/// first bad entry `divisions[i]`, `PositiveWholeNumber` below 1 or the
/// `Division` limit above the maximum, of any size.
pub fn check_divisions(
    entries: &[WholeInput],
    limits: &Limits,
) -> Result<Vec<Division>, Rejection> {
    if entries.len() > limits.divisions_per_request {
        return Err(Rejection::limit(
            Field::Divisions,
            LimitName::DivisionsPerRequest,
        ));
    }
    entries
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            let field = Field::DivisionsEntry(index);
            let value = entry.positive_within(field, LimitName::Division, limits.division)?;
            Division::new(value).ok_or(Rejection::rule(field, Rule::PositiveWholeNumber))
        })
        .collect()
}

/// One tick of the grid, held once however many divisions reach it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GridPosition {
    bar: i64,
    span: u32,
    fraction: ExactFraction,
    time: FramePosition,
    elapsed_seconds: ExactFraction,
    frames: Vec<i128>,
    divisions: Vec<u64>,
    nearest_frame: Option<i128>,
}

impl GridPosition {
    /// The bar the position lies in.
    #[must_use]
    pub const fn bar(&self) -> i64 {
        self.bar
    }

    /// The beat-group number within the bar.
    #[must_use]
    pub const fn span(&self) -> u32 {
        self.span
    }

    /// The exact fraction of the beat span, at least 0 and less than 1.
    #[must_use]
    pub const fn fraction(&self) -> ExactFraction {
        self.fraction
    }

    /// The exact point on the timeline, as a whole frame and a remainder.
    #[must_use]
    pub const fn time(&self) -> FramePosition {
        self.time
    }

    /// The exact elapsed time in seconds, `(frame + remainder) / sampleRate`.
    #[must_use]
    pub const fn elapsed_seconds(&self) -> ExactFraction {
        self.elapsed_seconds
    }

    /// One frame when the position lies on a frame, otherwise the frame before
    /// and the frame after.
    #[must_use]
    pub fn frames(&self) -> &[i128] {
        &self.frames
    }

    /// Every requested division that reaches the position, ascending.
    #[must_use]
    pub fn divisions(&self) -> &[u64] {
        &self.divisions
    }

    /// The nearest whole frame, present only when it was requested.
    #[must_use]
    pub const fn nearest_frame(&self) -> Option<i128> {
        self.nearest_frame
    }
}

/// A division too fine for a beat group, written once for that group in every
/// bar of the range. From contract 0.7 an entry of a request with changes is a
/// run of bars: the first and the last bar it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnavailableSpan {
    division: u64,
    span: u32,
    frames_per_step: ExactFraction,
    bars: Option<(i64, i64)>,
}

impl UnavailableSpan {
    /// The same entry as a run of the bars `first` to `last`, inclusive.
    pub(crate) fn over_bars(&self, first: i64, last: i64) -> Self {
        Self {
            bars: Some((first, last)),
            ..self.clone()
        }
    }

    /// The first bar of the run; present only for a request with changes.
    #[must_use]
    pub const fn first_bar(&self) -> Option<i64> {
        match self.bars {
            Some((first, _)) => Some(first),
            None => None,
        }
    }

    /// The last bar of the run, inclusive; present with the first.
    #[must_use]
    pub const fn last_bar(&self) -> Option<i64> {
        match self.bars {
            Some((_, last)) => Some(last),
            None => None,
        }
    }

    /// The division.
    #[must_use]
    pub const fn division(&self) -> u64 {
        self.division
    }

    /// The beat-group number within a bar.
    #[must_use]
    pub const fn span(&self) -> u32 {
        self.span
    }

    /// The exact length of one step of the division, in frames (under one).
    #[must_use]
    pub const fn frames_per_step(&self) -> ExactFraction {
        self.frames_per_step
    }
}

/// The generated grid: positions in ascending exact order and the unavailable
/// spans.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid {
    positions: Vec<GridPosition>,
    unavailable_spans: Vec<UnavailableSpan>,
}

impl Grid {
    /// Every distinct tick, in ascending exact musical order.
    #[must_use]
    pub fn positions(&self) -> &[GridPosition] {
        &self.positions
    }

    /// The divisions too fine for a beat group, ordered by division then group.
    #[must_use]
    pub fn unavailable_spans(&self) -> &[UnavailableSpan] {
        &self.unavailable_spans
    }

    /// The same grid with another list of unavailable spans (the runs of a
    /// request with changes, contract 0.7).
    pub(crate) fn with_unavailable_spans(self, unavailable_spans: Vec<UnavailableSpan>) -> Self {
        Self {
            unavailable_spans,
            ..self
        }
    }
}

/// The unavailable spans of a grid over a map with changes (contract 0.7): runs
/// of the range's bars, every span of each; `None` over the cap.
///
/// # Errors
/// An [`ExactError`] when a length is beyond the exact bound.
pub(crate) fn grid_unavailable_runs(
    map: &TimelineMap,
    range: &BarRange,
    divisions: &[Division],
) -> Result<Option<Vec<UnavailableSpan>>, ExactError> {
    let mut requested = divisions.to_vec();
    requested.sort_unstable();
    requested.dedup();
    let availability = Availability::of(map, &requested)?;
    let Some(last) = range.bars().last().map(Bar::bar) else {
        return Ok(Some(Vec::new()));
    };
    let reported = [ReportedBars::all_spans(range.start_bar(), last)];
    Ok(unavailable_runs(map, &availability, &reported))
}

// ---------------------------------------------------------------------------
// Patterns: one per distinct group size, built by a k-way merge
// ---------------------------------------------------------------------------

/// One distinct position inside a beat span of one group size: a reduced
/// fraction of the span and the divisions that reach it (BR4.2).
#[derive(Debug, Clone, PartialEq, Eq)]
struct PatternEntry {
    fraction: ExactFraction,
    divisions: Vec<u64>,
}

/// The tick `numerator / division` of one division's stream, ordered by exact
/// value and then by division, so a merge lists equal values together with
/// their divisions ascending.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Tick {
    numerator: u64,
    division: u64,
}

impl Tick {
    /// `numerator x other.division` and `other.numerator x division`, the two
    /// sides of an exact cross-multiplied comparison. Both fit a `u128` (each
    /// factor is below `2^64`), so the saturating product never saturates.
    fn cross(self, other: Self) -> (u128, u128) {
        (
            u128::from(self.numerator).saturating_mul(u128::from(other.division)),
            u128::from(other.numerator).saturating_mul(u128::from(self.division)),
        )
    }

    fn same_value(self, other: Self) -> bool {
        let (left, right) = self.cross(other);
        left == right
    }
}

impl Ord for Tick {
    fn cmp(&self, other: &Self) -> Ordering {
        let (left, right) = self.cross(*other);
        left.cmp(&right)
            .then_with(|| self.division.cmp(&other.division))
    }
}

impl PartialOrd for Tick {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// The running, weighted count of pattern entries against the limit (BR4.9).
struct Budget {
    /// Entries built so far in the segment being planned, each counted once per
    /// span of its group size in a bar; finished and partly built patterns alike.
    weighted_per_bar: u64,
    /// The positions the entries built so far give over the whole range: each
    /// entry weighted by the bars of its segment the range holds.
    total: u64,
    max_positions: u64,
    entries_built: u64,
}

impl Budget {
    /// Starts counting the entries of the next segment.
    fn begin_segment(&mut self) {
        self.weighted_per_bar = 0;
    }

    /// Counts one new pattern entry of a group size that has `weight` spans in
    /// a bar, in a segment that holds `bars` bars of the range, and refuses as
    /// soon as the total over the whole range passes the limit.
    fn admit(&mut self, weight: u64, bars: u64) -> Result<(), GridError> {
        self.entries_built = self.entries_built.saturating_add(1);
        self.weighted_per_bar = self.weighted_per_bar.saturating_add(weight);
        self.total = self.total.saturating_add(weight.saturating_mul(bars));
        if self.total > self.max_positions {
            return Err(GridError::TooManyPositions {
                pattern_entries_built: self.entries_built,
            });
        }
        Ok(())
    }
}

/// The pattern of one group size: the fractions `j / d` of every available
/// division, merged by exact value (shared ticks once), each with the divisions
/// that reach it. A k-way merge over at most 64 streams that produces entries
/// one at a time, so the budget can stop it before a division is expanded.
fn build_pattern(
    available: &[Division],
    weight: u64,
    bars: u64,
    budget: &mut Budget,
) -> Result<Vec<PatternEntry>, GridError> {
    let mut heap: BinaryHeap<Reverse<Tick>> = available
        .iter()
        .map(|division| {
            Reverse(Tick {
                numerator: 0,
                division: division.get(),
            })
        })
        .collect();
    let mut pattern: Vec<PatternEntry> = Vec::new();
    let mut current: Option<Tick> = None;
    while let Some(Reverse(tick)) = heap.pop() {
        if let Some(next) = tick.numerator.checked_add(1).filter(|n| *n < tick.division) {
            heap.push(Reverse(Tick {
                numerator: next,
                division: tick.division,
            }));
        }
        match (current, pattern.last_mut()) {
            (Some(first), Some(entry)) if first.same_value(tick) => {
                entry.divisions.push(tick.division);
            }
            _ => {
                budget.admit(weight, bars)?;
                pattern.push(PatternEntry {
                    fraction: ExactFraction::new(
                        i128::from(tick.numerator),
                        i128::from(tick.division),
                    )?,
                    divisions: vec![tick.division],
                });
                current = Some(tick);
            }
        }
    }
    Ok(pattern)
}

fn build_position(
    span: &BeatSpan,
    fraction: ExactFraction,
    divisions: &[u64],
    sample_rate: ExactFraction,
    rounding: FrameRounding,
) -> Result<GridPosition, ExactError> {
    let exact_time = span
        .start_exact()
        .checked_add(fraction.checked_mul(span.length_frames())?)?;
    let time = FramePosition::from_fraction(exact_time)?;
    let nearest_frame = match rounding {
        FrameRounding::Off => None,
        FrameRounding::Nearest => Some(time.nearest_frame()?),
    };
    Ok(GridPosition {
        bar: span.bar(),
        span: span.span(),
        fraction,
        time,
        elapsed_seconds: exact_time.checked_div(sample_rate)?,
        frames: time.frames()?,
        divisions: divisions.to_vec(),
        nearest_frame,
    })
}

/// Decides, once per beat group, which requested divisions are available (a
/// step of one frame or more) and which are too fine. Availability depends on
/// the group only, because every bar has the same groups.
pub(crate) fn split_by_availability(
    timeline: &Timeline,
    requested: &[Division],
) -> Result<(Vec<UnavailableSpan>, Vec<Vec<Division>>), ExactError> {
    let one_frame = ExactFraction::from_integer(1)?;
    let mut unavailable_spans = Vec::new();
    let mut available_by_group: Vec<Vec<Division>> = vec![Vec::new(); timeline.beat_groups().len()];
    for division in requested {
        let parts = ExactFraction::from_integer(i128::from(division.get()))?;
        for (group, available) in timeline.beat_groups().iter().zip(&mut available_by_group) {
            let frames_per_step = group.length_frames().checked_div(parts)?;
            if frames_per_step < one_frame {
                unavailable_spans.push(UnavailableSpan {
                    division: division.get(),
                    span: group.span(),
                    frames_per_step,
                    bars: None,
                });
            } else {
                available.push(*division);
            }
        }
    }
    unavailable_spans.sort_by_key(|entry| (entry.division, entry.span));
    Ok((unavailable_spans, available_by_group))
}

/// What the requested divisions can do in one segment: for each beat group the
/// divisions that are too fine for it (with their step in frames) and the ones
/// that are available. Availability depends on the segment's groups only,
/// because every bar of a segment has the same groups.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SegmentAvailability {
    unavailable: Vec<UnavailableSpan>,
    available_by_group: Vec<Vec<Division>>,
}

impl SegmentAvailability {
    /// The divisions too fine for a beat group of the segment, ordered by
    /// division then group, with their step.
    pub(crate) fn unavailable(&self) -> &[UnavailableSpan] {
        &self.unavailable
    }

    /// The divisions available in beat span `span` (counting from 0), ascending.
    pub(crate) fn available(&self, span: usize) -> &[Division] {
        self.available_by_group
            .get(span)
            .map_or(&[][..], Vec::as_slice)
    }

    /// The divisions available in each beat span, in order.
    pub(crate) fn available_by_group(&self) -> &[Vec<Division>] {
        &self.available_by_group
    }

    /// Whether some requested division is available in the span.
    pub(crate) fn active(&self, span: usize) -> bool {
        !self.available(span).is_empty()
    }

    /// Whether some requested division is available in some span.
    pub(crate) fn any_active(&self) -> bool {
        self.available_by_group.iter().any(|list| !list.is_empty())
    }
}

/// The availability of the requested divisions in every segment of a map,
/// worked out once per request. Segments with the same beat groups share one
/// entry, so a map whose segments repeat a definition costs one split per
/// distinct definition, and a one-segment map costs what the timeline did.
///
/// This is the seam for the per-bar scoping of unavailable spans (contract
/// 0.7): which divisions are unavailable in a bar is the answer for the bar's
/// segment ([`Availability::of_bar`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Availability {
    distinct: Vec<SegmentAvailability>,
    of_segment: Vec<usize>,
    none: SegmentAvailability,
}

impl Availability {
    /// Splits the (sorted, distinct) requested divisions for every segment of
    /// the map.
    pub(crate) fn of(map: &TimelineMap, requested: &[Division]) -> Result<Self, ExactError> {
        let mut distinct: Vec<SegmentAvailability> = Vec::new();
        let mut definitions: Vec<&Segment> = Vec::new();
        let mut of_segment = Vec::with_capacity(map.segment_count());
        for segment in map.segments() {
            let known = definitions.iter().position(|earlier| {
                earlier.timeline().beat_groups() == segment.timeline().beat_groups()
            });
            let index = if let Some(found) = known {
                found
            } else {
                let (unavailable, available_by_group) =
                    split_by_availability(segment.timeline(), requested)?;
                distinct.push(SegmentAvailability {
                    unavailable,
                    available_by_group,
                });
                definitions.push(segment);
                definitions.len().saturating_sub(1)
            };
            of_segment.push(index);
        }
        Ok(Self {
            distinct,
            of_segment,
            none: SegmentAvailability {
                unavailable: Vec::new(),
                available_by_group: Vec::new(),
            },
        })
    }

    /// The availability in segment `index` of the map; an index past the last
    /// segment (which no segment of this map has) gives the last one's.
    pub(crate) fn segment(&self, index: usize) -> &SegmentAvailability {
        self.of_segment
            .get(index)
            .or_else(|| self.of_segment.last())
            .and_then(|found| self.distinct.get(*found))
            .unwrap_or(&self.none)
    }

    /// The availability in the segment bar `bar` is in.
    pub(crate) fn of_bar(&self, map: &TimelineMap, bar: i64) -> &SegmentAvailability {
        self.segment(map.segment_of_bar(bar))
    }

    /// Whether some requested division is available in some span of some
    /// segment.
    pub(crate) fn any_active(&self) -> bool {
        self.distinct.iter().any(SegmentAvailability::any_active)
    }

    /// The unavailable spans of the listed segments as one list ordered by
    /// division then span (a repeated entry once). With one segment it is that
    /// segment's list. With several it is a provisional union: contract 0.7
    /// reports each operation's unavailable spans as runs of bars instead.
    pub(crate) fn union_of(&self, segments: &[usize]) -> Vec<UnavailableSpan> {
        let mut seen: Vec<usize> = Vec::new();
        let mut list: Vec<UnavailableSpan> = Vec::new();
        for segment in segments {
            let Some(found) = self.of_segment.get(*segment) else {
                continue;
            };
            if seen.contains(found) {
                continue;
            }
            seen.push(*found);
            if let Some(entry) = self.distinct.get(*found) {
                list.extend(entry.unavailable.iter().cloned());
            }
        }
        list.sort_by_key(|entry| (entry.division, entry.span));
        list.dedup();
        list
    }

    /// The unavailable spans of every segment, as [`Availability::union_of`].
    pub(crate) fn union_of_all(&self) -> Vec<UnavailableSpan> {
        let every: Vec<usize> = (0..self.of_segment.len()).collect();
        self.union_of(&every)
    }
}

/// A beat-group size seen in a bar: its length, how many spans of the bar have
/// it, and the first group that has it.
struct GroupSize {
    length: ExactFraction,
    weight: u64,
    first_group: usize,
}

/// The patterns of one segment's group sizes, and the bars of the range that
/// segment holds.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SegmentPlan {
    patterns: Vec<Vec<PatternEntry>>,
    pattern_of_group: Vec<usize>,
    positions_per_bar: u64,
}

/// The patterns of a request, counted and within the limit, not yet placed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GridPlan {
    /// One entry for each segment of the map: `None` for a segment the range
    /// does not touch.
    segments: Vec<Option<SegmentPlan>>,
    unavailable_spans: Vec<UnavailableSpan>,
    total_positions: u64,
}

impl GridPlan {
    /// The number of distinct group sizes, each with its own pattern (summed
    /// over the segments the range touches).
    #[must_use]
    pub fn pattern_count(&self) -> usize {
        self.segments
            .iter()
            .flatten()
            .fold(0_usize, |sum, segment| {
                sum.saturating_add(segment.patterns.len())
            })
    }

    /// The distinct positions in one bar: the entries of every span's pattern,
    /// a shared tick counted once. With several segments, the figure of the
    /// first segment the range touches.
    #[must_use]
    pub fn positions_per_bar(&self) -> u64 {
        self.segments
            .iter()
            .flatten()
            .next()
            .map_or(0, |segment| segment.positions_per_bar)
    }

    /// The positions the whole range will hold (at most the limit supplied).
    #[must_use]
    pub const fn total_positions(&self) -> u64 {
        self.total_positions
    }

    /// The divisions too fine for a beat group, ordered by division then group.
    /// With several segments, a provisional union over the segments the range
    /// touches (contract 0.7 reports runs of bars instead).
    #[must_use]
    pub fn unavailable_spans(&self) -> &[UnavailableSpan] {
        &self.unavailable_spans
    }

    /// Places every pattern at each bar's exact offset: the time of an entry
    /// `p/q` of span `k` in bar `b` is `(b - 1) x B + spanStart(k) + p/q x L`
    /// (BR4.10). Positions come out by bar, span and exact fraction, strictly
    /// ascending in time.
    ///
    /// # Errors
    /// An [`ExactError`] when a position is beyond the exact bound.
    pub fn expand(
        &self,
        timeline: &Timeline,
        range: &BarRange,
        rounding: FrameRounding,
    ) -> Result<Grid, ExactError> {
        let sample_rate = ExactFraction::from_integer(i128::from(timeline.sample_rate()))?;
        self.place(sample_rate, range, rounding)
    }

    /// [`GridPlan::expand`] for a plan made on a timeline map: each bar's
    /// patterns are its segment's.
    ///
    /// # Errors
    /// As [`GridPlan::expand`].
    pub fn expand_map(
        &self,
        map: &TimelineMap,
        range: &BarRange,
        rounding: FrameRounding,
    ) -> Result<Grid, ExactError> {
        self.place(map.sample_rate().to_fraction()?, range, rounding)
    }

    fn place(
        &self,
        sample_rate: ExactFraction,
        range: &BarRange,
        rounding: FrameRounding,
    ) -> Result<Grid, ExactError> {
        // Bounded up-front allocation: the plan's total is trusted only so far.
        let capacity = usize::try_from(self.total_positions.min(1 << 20)).unwrap_or(0);
        let mut positions = Vec::with_capacity(capacity);
        for bar in range.bars() {
            let Some(Some(segment)) = self.segments.get(bar.segment()) else {
                continue;
            };
            for (span, pattern) in bar.beat_spans().iter().zip(&segment.pattern_of_group) {
                let Some(entries) = segment.patterns.get(*pattern) else {
                    continue;
                };
                for entry in entries {
                    positions.push(build_position(
                        span,
                        entry.fraction,
                        &entry.divisions,
                        sample_rate,
                        rounding,
                    )?);
                }
            }
        }
        Ok(Grid {
            positions,
            unavailable_spans: self.unavailable_spans.clone(),
        })
    }
}

/// How many bars of the range each segment holds, in order, for the segments
/// the range touches: found from the segment boundaries, never by walking the
/// bars.
fn bars_by_segment(map: &TimelineMap, range: &BarRange) -> Vec<(usize, u64)> {
    let Some(last) = range.bars().last().map(Bar::bar) else {
        return Vec::new();
    };
    let first = range.start_bar();
    let (first_segment, last_segment) = map.segments_of_bars(first, last);
    (first_segment..=last_segment)
        .map(|index| {
            let (segment_first, segment_last) = map.segment_bars(index);
            let from = first.max(segment_first);
            let to = last.min(segment_last);
            let bars = i128::from(to)
                .saturating_sub(i128::from(from))
                .saturating_add(1);
            (index, u64::try_from(bars).unwrap_or(0))
        })
        .collect()
}

/// Plans the grid for `divisions` over `range` on `timeline`, refusing a
/// request of more than `max_positions` distinct positions before any position
/// is built (BR4.9).
///
/// Repeated divisions count once. The count includes every span start that is a
/// position and counts a shared position once; a division unavailable in a span
/// adds nothing there.
///
/// # Errors
/// [`GridError::TooManyPositions`] over the limit; [`GridError::Exact`] when a
/// length is beyond the exact bound.
pub fn plan(
    timeline: &Timeline,
    range: &BarRange,
    divisions: &[Division],
    max_positions: u64,
) -> Result<GridPlan, GridError> {
    plan_map(
        &TimelineMap::single(timeline.clone()),
        range,
        divisions,
        max_positions,
    )
}

/// [`plan`] on a timeline map: each segment the range touches has its own
/// patterns, weighted by the bars of the range it holds, and the limit is
/// checked against the total over all of them.
///
/// # Errors
/// As [`plan`].
pub fn plan_map(
    map: &TimelineMap,
    range: &BarRange,
    divisions: &[Division],
    max_positions: u64,
) -> Result<GridPlan, GridError> {
    let mut requested = divisions.to_vec();
    requested.sort_unstable();
    requested.dedup();
    let availability = Availability::of(map, &requested)?;

    let mut budget = Budget {
        weighted_per_bar: 0,
        total: 0,
        max_positions,
        entries_built: 0,
    };
    let mut segments: Vec<Option<SegmentPlan>> = vec![None; map.segment_count()];
    let touched = bars_by_segment(map, range);
    for (index, bars) in &touched {
        let Some(segment) = map.segment(*index) else {
            continue;
        };
        let groups = segment.timeline().beat_groups();
        // Group the beat groups by size: equal lengths have equal patterns.
        let mut sizes: Vec<GroupSize> = Vec::new();
        let mut pattern_of_group = Vec::with_capacity(groups.len());
        for (position, group) in groups.iter().enumerate() {
            let length = group.length_frames();
            if let Some(found) = sizes.iter().position(|size| size.length == length) {
                if let Some(size) = sizes.get_mut(found) {
                    size.weight = size.weight.saturating_add(1);
                }
                pattern_of_group.push(found);
            } else {
                pattern_of_group.push(sizes.len());
                sizes.push(GroupSize {
                    length,
                    weight: 1,
                    first_group: position,
                });
            }
        }

        budget.begin_segment();
        let available_by_group = availability.segment(*index).available_by_group();
        let mut patterns = Vec::with_capacity(sizes.len());
        for size in &sizes {
            let available = available_by_group
                .get(size.first_group)
                .map_or(&[][..], Vec::as_slice);
            patterns.push(build_pattern(available, size.weight, *bars, &mut budget)?);
        }
        if let Some(slot) = segments.get_mut(*index) {
            *slot = Some(SegmentPlan {
                patterns,
                pattern_of_group,
                positions_per_bar: budget.weighted_per_bar,
            });
        }
    }
    let touched_segments: Vec<usize> = touched.iter().map(|(index, _)| *index).collect();
    Ok(GridPlan {
        segments,
        unavailable_spans: availability.union_of(&touched_segments),
        total_positions: budget.total,
    })
}

/// Generates the grid for `divisions` over `range` on `timeline`: [`plan`], then
/// [`GridPlan::expand`].
///
/// Repeated divisions count once. Positions are ordered by bar, beat group and
/// exact fraction, so identical requests give identical data (NFR10.1).
///
/// # Errors
/// As [`plan`] and [`GridPlan::expand`].
pub fn generate(
    timeline: &Timeline,
    range: &BarRange,
    divisions: &[Division],
    rounding: FrameRounding,
    max_positions: u64,
) -> Result<Grid, GridError> {
    let planned = plan(timeline, range, divisions, max_positions)?;
    Ok(planned.expand(timeline, range, rounding)?)
}
