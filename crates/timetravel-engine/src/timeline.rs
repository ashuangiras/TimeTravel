//! The timeline definition (`TimelineDefinition`): one tempo, one meter with its
//! beat grouping and one sample rate for the whole timeline (BR2.2).
//!
//! Bar 1, beat 1 is the origin (time 0, frame 0). Every length is computed
//! exactly from the inputs; no length is a stored constant. The component
//! accepts any tempo, counted note, meter and grouping it is given (BR2.4), and
//! owns the checks of the fields it builds from (BR1.2 to BR1.5): the tempo
//! text, the meter, the beat grouping and the sample rate.
//!
//! [`TimelineMap`] is the lookup every reader goes through: one or more
//! [`Segment`]s, each a `Timeline` laid from a start bar, with the bar starts,
//! the coordinate of a time and the measures of a duration worked out across
//! them. A request without changes has one segment and answers as its
//! `Timeline` alone did.
//!
//! For a caller of the engine, only [`CountedNote`] (the counted note of a
//! typed request) belongs to the consumer API. Everything else here is
//! internal: public for the workspace's own tests, and it may change without
//! notice.

use std::cmp::Ordering;

use crate::input::{Field, LimitName, Limits, Rejection, Rule, WholeInput};
use crate::layout::{BarLayout, Location};
use crate::timing::OffsetUnit;
use timetravel_contract::TempoForms;
use timetravel_exact::{ExactError, ExactFraction, Num};

/// The note value a tempo counts.
///
/// In a typed request it is the tempo's
/// [`note`](crate::api::TypedTempo::note); on the wire it is the word in
/// brackets below, and any other word is `invalid-field` with the rule
/// `allowed-value`. With [`dotted`](crate::api::TypedTempo::dotted) the
/// counted note is the dotted one, worth 3/2 of the plain note: a dotted
/// quarter is three eighths.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CountedNote {
    /// A whole note (`whole`).
    Whole,
    /// A half note (`half`).
    Half,
    /// A quarter note (`quarter`).
    Quarter,
    /// An eighth note (`eighth`).
    Eighth,
    /// A sixteenth note (`sixteenth`).
    Sixteenth,
    /// A thirty-second note (`thirty-second`).
    ThirtySecond,
}

impl CountedNote {
    /// How many of this note make one whole note.
    const fn per_whole_note(self) -> i128 {
        match self {
            Self::Whole => 1,
            Self::Half => 2,
            Self::Quarter => 4,
            Self::Eighth => 8,
            Self::Sixteenth => 16,
            Self::ThirtySecond => 32,
        }
    }
}

/// Why a timeline could not be built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimelineError {
    /// The tempo is zero or negative.
    NonPositiveTempo,
    /// The sample rate is zero.
    ZeroSampleRate,
    /// The meter's denominator is zero.
    InvalidMeter,
    /// The grouping is empty, has an entry below 1, or does not add up to the
    /// meter's numerator.
    InvalidGrouping,
    /// An exact calculation failed.
    Exact(ExactError),
    /// A field of the request failed a check (the first one found).
    Rejected(Rejection),
}

impl From<ExactError> for TimelineError {
    fn from(error: ExactError) -> Self {
        Self::Exact(error)
    }
}

/// One beat group of the meter and its length in frames. It is the definition
/// of a stretch of a bar and has no position of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BeatGroup {
    span: u32,
    length_frames: ExactFraction,
}

impl BeatGroup {
    /// The beat-group number within a bar, counting from 1.
    #[must_use]
    pub const fn span(&self) -> u32 {
        self.span
    }

    /// The group's length in frames.
    #[must_use]
    pub const fn length_frames(&self) -> ExactFraction {
        self.length_frames
    }
}

/// The musical definition of time for one request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Timeline {
    groups: Vec<BeatGroup>,
    bar_length_frames: ExactFraction,
    whole_note_frames: ExactFraction,
    sample_rate: u64,
    layout: BarLayout,
}

impl Timeline {
    /// Builds the timeline for a tempo (counted notes a minute), the counted
    /// note and whether it is dotted, a meter with its beat grouping (entries in
    /// notes of the meter's denominator) and a sample rate in frames a second.
    ///
    /// A counted note lasts `60 x sampleRate / tempo` frames; a whole note lasts
    /// that divided by the counted note's value; a beat group lasts its entry
    /// times one note of the meter's denominator.
    ///
    /// # Errors
    /// A [`TimelineError`] naming what cannot form a timeline, or the exact
    /// error from the calculation.
    pub fn new(
        tempo: ExactFraction,
        counted_note: CountedNote,
        dotted: bool,
        meter_numerator: u32,
        meter_denominator: u32,
        grouping: &[u32],
        sample_rate: u64,
    ) -> Result<Self, TimelineError> {
        if tempo.numerator() <= 0 {
            return Err(TimelineError::NonPositiveTempo);
        }
        if sample_rate == 0 {
            return Err(TimelineError::ZeroSampleRate);
        }
        if meter_denominator == 0 {
            return Err(TimelineError::InvalidMeter);
        }
        let grouping_sum = grouping.iter().try_fold(0_u64, |sum, entry| {
            sum.checked_add(u64::from(*entry))
                .ok_or(TimelineError::InvalidGrouping)
        })?;
        if grouping.is_empty()
            || grouping.contains(&0)
            || grouping_sum != u64::from(meter_numerator)
        {
            return Err(TimelineError::InvalidGrouping);
        }

        let frames_per_second = i128::from(sample_rate)
            .checked_mul(60)
            .ok_or(ExactError::Overflow)?;
        let frames_per_counted_note =
            ExactFraction::from_integer(frames_per_second)?.checked_div(tempo)?;
        // A counted note is 1/n of a whole note, or 3/(2n) when dotted.
        let plain_value = ExactFraction::new(1, counted_note.per_whole_note())?;
        let note_value = if dotted {
            plain_value.checked_mul(ExactFraction::new(3, 2)?)?
        } else {
            plain_value
        };
        let frames_per_whole_note = frames_per_counted_note.checked_div(note_value)?;
        let denominator = i128::from(meter_denominator);

        let mut groups = Vec::with_capacity(grouping.len());
        for (index, entry) in (1_u32..).zip(grouping) {
            let length_frames = frames_per_whole_note
                .checked_mul(ExactFraction::new(i128::from(*entry), denominator)?)?;
            groups.push(BeatGroup {
                span: index,
                length_frames,
            });
        }
        let bar_length_frames = frames_per_whole_note.checked_mul(ExactFraction::new(
            i128::from(meter_numerator),
            denominator,
        )?)?;
        let lengths: Vec<ExactFraction> = groups.iter().map(BeatGroup::length_frames).collect();
        let layout = BarLayout::new(bar_length_frames, &lengths)?;

        Ok(Self {
            groups,
            bar_length_frames,
            whole_note_frames: frames_per_whole_note,
            sample_rate,
            layout,
        })
    }

    /// The beat groups of one bar, in order. Every bar has the same groups.
    #[must_use]
    pub fn beat_groups(&self) -> &[BeatGroup] {
        &self.groups
    }

    /// The length of one bar in frames (the groups' lengths add up to it).
    #[must_use]
    pub const fn bar_length_frames(&self) -> ExactFraction {
        self.bar_length_frames
    }

    /// The length of one whole note in frames: `60 x sampleRate / (tempo x v)`
    /// for a counted note worth `v` of a whole note (`3/2` of the plain note's
    /// value when dotted). A beat group of `g` notes of the meter's denominator
    /// lasts `g / denominator` of it, and a bar `numerator / denominator` of it.
    #[must_use]
    pub const fn whole_note_length_frames(&self) -> ExactFraction {
        self.whole_note_frames
    }

    /// The layout the coordinate of a time is found on (contract 0.3): the
    /// length of a bar and of each beat group, as exact values.
    ///
    /// # Errors
    /// An [`ExactError`] if the layout cannot be formed, which no valid
    /// timeline causes.
    pub fn layout(&self) -> Result<BarLayout, ExactError> {
        Ok(self.layout.clone())
    }

    /// The layout of a bar, built once with the timeline.
    #[must_use]
    pub const fn bar_layout(&self) -> &BarLayout {
        &self.layout
    }

    /// Frames a second.
    #[must_use]
    pub const fn sample_rate(&self) -> u64 {
        self.sample_rate
    }
}

// ---------------------------------------------------------------------------
// The timeline map (contract 0.7, internal): the lookup every reader goes
// through. One segment is a `Timeline` laid from a start bar; the first
// segment is the request's own definition and holds from the start of time
// (every pre-roll bar and bar 1) up to the first change.
// ---------------------------------------------------------------------------

/// `value + base`, or `value` when `base` is zero (the first segment's start,
/// which keeps the one-segment path free of needless additions).
fn plus_unless_zero(value: Num, base: &Num) -> Result<Num, ExactError> {
    if base.is_zero() {
        Ok(value)
    } else {
        value.plus(base)
    }
}

/// One stretch of the timeline with one definition, from its start bar to the
/// bar before the next segment's start (the first segment also holds every bar
/// before bar 1). Internal: public for the workspace's own tests.
#[derive(Debug, Clone)]
pub struct Segment {
    index: usize,
    timeline: Timeline,
    start_bar: i64,
    start_time: Num,
    start_whole_notes: Num,
    start_bar_space: Num,
    start_span_count: Num,
    whole_note_length: Num,
}

impl Segment {
    /// The first segment of a map: the request's own definition, from the start
    /// of time.
    fn first(timeline: Timeline) -> Self {
        let whole_note_length = Num::from_fraction(timeline.whole_note_length_frames());
        Self {
            index: 0,
            timeline,
            start_bar: 1,
            start_time: Num::from_integer(0),
            start_whole_notes: Num::from_integer(0),
            start_bar_space: Num::from_integer(0),
            start_span_count: Num::from_integer(0),
            whole_note_length,
        }
    }

    /// The segment that follows this one from bar `start_bar`: its start time,
    /// whole-note measure and span count are this segment's plus the bars
    /// between, each worked out exactly.
    fn following(&self, start_bar: i64, timeline: Timeline) -> Result<Self, ExactError> {
        let bars =
            Num::from_integer(i128::from(start_bar).saturating_sub(i128::from(self.start_bar)));
        let elapsed = bars.times(self.bar_length())?;
        let per_bar =
            Num::from_integer(i128::try_from(self.span_count()).map_err(|_| ExactError::Overflow)?);
        let whole_note_length = Num::from_fraction(timeline.whole_note_length_frames());
        Ok(Self {
            index: self.index.checked_add(1).ok_or(ExactError::Overflow)?,
            timeline,
            start_bar,
            start_time: self.start_time.plus(&elapsed)?,
            start_whole_notes: self
                .start_whole_notes
                .plus(&elapsed.divided_by(&self.whole_note_length)?)?,
            start_bar_space: Num::from_integer(i128::from(start_bar).saturating_sub(1)),
            start_span_count: self.start_span_count.plus(&bars.times(&per_bar)?)?,
            whole_note_length,
        })
    }

    /// The segment's place in its map, counting from 0.
    #[must_use]
    pub const fn index(&self) -> usize {
        self.index
    }

    /// The definition that holds in the segment.
    #[must_use]
    pub const fn timeline(&self) -> &Timeline {
        &self.timeline
    }

    /// The layout of one of the segment's bars.
    #[must_use]
    pub const fn layout(&self) -> &BarLayout {
        &self.timeline.layout
    }

    /// The bar the segment starts at (1 for the first segment, which also
    /// holds the bars before it).
    #[must_use]
    pub const fn start_bar(&self) -> i64 {
        self.start_bar
    }

    /// The exact time the segment starts at, in frames (0 for the first).
    #[must_use]
    pub const fn start_time(&self) -> &Num {
        &self.start_time
    }

    /// How many beat spans each of the segment's bars has.
    #[must_use]
    pub fn span_count(&self) -> usize {
        self.timeline.layout.span_count()
    }

    /// The length of one of the segment's bars, in frames.
    #[must_use]
    pub const fn bar_length(&self) -> &Num {
        self.timeline.layout.bar_length()
    }

    /// The length of one whole note in the segment, in frames.
    #[must_use]
    pub const fn whole_note_length(&self) -> &Num {
        &self.whole_note_length
    }

    /// The span count at the segment's start (every span one unit; negative
    /// bars before bar 1 count backwards from 0).
    #[must_use]
    pub const fn start_span_count(&self) -> &Num {
        &self.start_span_count
    }

    /// The shift between the segment's own bar numbers (its first bar is 1) and
    /// the timeline's.
    pub(crate) const fn bar_shift(&self) -> i64 {
        self.start_bar.saturating_sub(1)
    }

    /// The time relative to the segment's start.
    pub(crate) fn relative(&self, time: &Num) -> Result<Num, ExactError> {
        if self.start_time.is_zero() {
            Ok(time.clone())
        } else {
            time.minus(&self.start_time)
        }
    }

    /// Where `bars_before` bars (counting from bar 1) have elapsed, reached
    /// through this segment's own bar length: the start of bar `bars_before + 1`.
    pub(crate) fn boundary(&self, bars_before: i128) -> Result<Num, ExactError> {
        let since = bars_before.saturating_sub(i128::from(self.start_bar).saturating_sub(1));
        plus_unless_zero(
            Num::from_integer(since).times(self.timeline.layout.bar_length())?,
            &self.start_time,
        )
    }

    /// The time of a coordinate in one of the segment's bars: the start of the
    /// bar, the start of the span in it and the fraction of the span.
    ///
    /// # Errors
    /// [`ExactError::DivisionByZero`] for a span the bar does not have.
    pub fn time_of(&self, bar: i64, span: usize, fraction: &Num) -> Result<Num, ExactError> {
        let start = self
            .timeline
            .layout
            .span_start(span)
            .ok_or(ExactError::DivisionByZero)?;
        let length = self
            .timeline
            .layout
            .span_length(span)
            .ok_or(ExactError::DivisionByZero)?;
        let since = i128::from(bar).saturating_sub(i128::from(self.start_bar));
        let within = Num::from_integer(since)
            .times(self.timeline.layout.bar_length())?
            .plus(start)?
            .plus(&fraction.times(length)?)?;
        plus_unless_zero(within, &self.start_time)
    }

    /// The exact time a span starts at, in one of the segment's bars.
    pub(crate) fn span_start_time(&self, bar: i64, span: usize) -> Result<Num, ExactError> {
        let start = self
            .timeline
            .layout
            .span_start(span)
            .ok_or(ExactError::DivisionByZero)?;
        let since = i128::from(bar).saturating_sub(i128::from(self.start_bar));
        plus_unless_zero(
            Num::from_integer(since)
                .times(self.timeline.layout.bar_length())?
                .plus(start)?,
            &self.start_time,
        )
    }

    /// The span count of a coordinate in one of the segment's bars, every span
    /// one unit: the spans before the bar, plus the span, plus the fraction.
    ///
    /// # Errors
    /// [`ExactError::DivisionByZero`] for a span the bar does not have.
    pub fn span_count_of(&self, bar: i64, span: usize, fraction: &Num) -> Result<Num, ExactError> {
        let per_bar = self.timeline.layout.span_count();
        if span >= per_bar {
            return Err(ExactError::DivisionByZero);
        }
        let per_bar = Num::from_integer(i128::try_from(per_bar).map_err(|_| ExactError::Overflow)?);
        let since = i128::from(bar).saturating_sub(i128::from(self.start_bar));
        let count = Num::from_integer(since)
            .times(&per_bar)?
            .plus(&Num::from_integer(
                i128::try_from(span).map_err(|_| ExactError::Overflow)?,
            ))?
            .plus(fraction)?;
        plus_unless_zero(count, &self.start_span_count)
    }

    /// The coordinate of a time, in the timeline's bar numbers.
    fn locate(&self, time: &Num) -> Result<Location, ExactError> {
        let found = self.timeline.layout.locate(&self.relative(time)?)?;
        Ok(Location::new(
            found.bar().saturating_add(self.bar_shift()),
            found.span(),
            found.fraction().clone(),
        ))
    }

    /// The coordinate of a span count, in the timeline's bar numbers.
    fn locate_span_count(&self, count: &Num) -> Result<Location, ExactError> {
        let relative = if self.start_span_count.is_zero() {
            count.clone()
        } else {
            count.minus(&self.start_span_count)?
        };
        let found = self.timeline.layout.locate_span_count(&relative)?;
        Ok(Location::new(
            found.bar().saturating_add(self.bar_shift()),
            found.span(),
            found.fraction().clone(),
        ))
    }
}

/// The timeline of one request as a list of segments laid end to end
/// (contract 0.7, internal: public for the workspace's own tests, and it may
/// change without notice).
///
/// The first segment is the request's own definition: it holds from the start
/// of time (every pre-roll bar and bar 1) up to the first change, so bar `b`
/// starts at `(b - 1) x B` for every bar before it. A later segment that starts
/// at bar `s`, after a segment `p` that started at bar `r` at the exact time
/// `T`, starts at the exact time `T + (s - r) x B(p)`; bar `b` in it starts at
/// its start plus `(b - s)` of its own bars. Every time is exact and never
/// re-anchored. The sample rate is the map's, one for every segment.
///
/// A map with one segment answers exactly as its [`Timeline`] did before the
/// map existed.
#[derive(Debug, Clone)]
pub struct TimelineMap {
    head: Segment,
    tail: Vec<Segment>,
    sample_rate: Num,
}

impl TimelineMap {
    /// The map of a request without changes: one segment.
    #[must_use]
    pub fn single(timeline: Timeline) -> Self {
        let sample_rate = Num::from_integer(i128::from(timeline.sample_rate()));
        Self {
            head: Segment::first(timeline),
            tail: Vec::new(),
            sample_rate,
        }
    }

    /// The map of a request with changes: the request's own definition, then
    /// each change as `(the bar it starts at, its definition)`, laid end to end.
    /// The map's sample rate is the first definition's; every later one is
    /// expected to carry the same.
    ///
    /// # Errors
    /// [`ExactError::DivisionByZero`] (a segment of no length) when the start
    /// bars are not strictly ascending or one is below 2; any other
    /// [`ExactError`] from the sums, which no valid definitions cause.
    pub fn with_changes(
        first: Timeline,
        changes: Vec<(i64, Timeline)>,
    ) -> Result<Self, ExactError> {
        let mut map = Self::single(first);
        for (start_bar, timeline) in changes {
            if start_bar <= map.last_segment().start_bar {
                return Err(ExactError::DivisionByZero);
            }
            let next = map.last_segment().following(start_bar, timeline)?;
            map.tail.push(next);
        }
        Ok(map)
    }

    /// How many segments the map has (1 plus the number of changes).
    #[must_use]
    pub fn segment_count(&self) -> usize {
        self.tail.len().saturating_add(1)
    }

    /// Whether the request carried changes (a map of two segments or more).
    #[must_use]
    pub fn has_changes(&self) -> bool {
        !self.tail.is_empty()
    }

    /// The request's own definition: the first segment.
    #[must_use]
    pub const fn first_segment(&self) -> &Segment {
        &self.head
    }

    /// The last segment.
    #[must_use]
    pub fn last_segment(&self) -> &Segment {
        self.tail.last().unwrap_or(&self.head)
    }

    /// Segment `index`, counting from 0, or `None` past the last.
    #[must_use]
    pub fn segment(&self, index: usize) -> Option<&Segment> {
        match index.checked_sub(1) {
            None => Some(&self.head),
            Some(later) => self.tail.get(later),
        }
    }

    /// Segment `index`, or the last segment for an index past it (an index this
    /// map produced is never past it).
    fn segment_at(&self, index: usize) -> &Segment {
        self.segment(index).unwrap_or_else(|| self.last_segment())
    }

    /// Every segment, in order.
    pub fn segments(&self) -> impl Iterator<Item = &Segment> + Clone {
        std::iter::once(&self.head).chain(self.tail.iter())
    }

    /// The sample rate of the map, in frames a second, as a whole number.
    #[must_use]
    pub const fn sample_rate_hz(&self) -> u64 {
        self.head.timeline.sample_rate
    }

    /// The sample rate of the map, in frames a second.
    #[must_use]
    pub const fn sample_rate(&self) -> &Num {
        &self.sample_rate
    }

    /// The segment bar `bar` is in: the last one that starts at or before it
    /// (the first holds every bar before the first change).
    #[must_use]
    pub fn segment_of_bar(&self, bar: i64) -> usize {
        self.segment_before(i128::from(bar).saturating_sub(1))
    }

    /// The segment the start of bar `bars_before + 1` is in.
    fn segment_before(&self, bars_before: i128) -> usize {
        self.tail.partition_point(|segment| {
            i128::from(segment.start_bar).saturating_sub(1) <= bars_before
        })
    }

    /// The segment a time is in: the last one that starts at or before it (a time
    /// on a join is in the later segment).
    #[must_use]
    pub fn segment_of_time(&self, time: &Num) -> usize {
        self.tail
            .partition_point(|segment| segment.start_time.compare(time) != Ordering::Greater)
    }

    /// The first and the last bar of segment `index`: the first segment
    /// reaches `i64::MIN` and the last `i64::MAX`.
    #[must_use]
    pub fn segment_bars(&self, index: usize) -> (i64, i64) {
        let first = if index == 0 {
            i64::MIN
        } else {
            self.segment_at(index).start_bar
        };
        let last = self
            .segment(index.saturating_add(1))
            .map_or(i64::MAX, |next| next.start_bar.saturating_sub(1));
        (first, last)
    }

    /// The exact time segment `index` ends at (the start of the next one), or
    /// `None` for the last segment.
    #[must_use]
    pub fn segment_end_time(&self, index: usize) -> Option<&Num> {
        self.segment(index.saturating_add(1))
            .map(|next| &next.start_time)
    }

    /// The first and the last segment a range of bars (`first` to `last`
    /// inclusive) overlaps; the work of a reader is the segments between them.
    #[must_use]
    pub fn segments_of_bars(&self, first: i64, last: i64) -> (usize, usize) {
        (self.segment_of_bar(first), self.segment_of_bar(last))
    }

    /// The first and the last segment the half-open interval `[lo, hi)`
    /// overlaps, for `lo` below `hi`: an interval that ends exactly on a join
    /// does not overlap the later segment.
    #[must_use]
    pub fn segments_of_interval(&self, lo: &Num, hi: &Num) -> (usize, usize) {
        let first = self.segment_of_time(lo);
        let mut last = self.segment_of_time(hi);
        if last > first
            && self
                .segment(last)
                .is_some_and(|segment| segment.start_time.compare(hi) == Ordering::Equal)
        {
            last = last.saturating_sub(1);
        }
        (first, last)
    }

    /// The part of `[lo, hi)` that lies in segment `index`, for `lo` below `hi`
    /// and `first` and `last` the first and the last segment the interval
    /// overlaps ([`TimelineMap::segments_of_interval`]): the interval itself in
    /// the first segment (which also holds the time before bar 1) and the
    /// last, and a join elsewhere.
    #[must_use]
    pub fn clip_to_segment<'a>(
        &'a self,
        index: usize,
        (first, last): (usize, usize),
        lo: &'a Num,
        hi: &'a Num,
    ) -> (&'a Num, &'a Num) {
        let from = if index == first {
            lo
        } else {
            self.segment(index).map_or(lo, Segment::start_time)
        };
        let to = if index == last {
            hi
        } else {
            self.segment_end_time(index).unwrap_or(hi)
        };
        (from, to)
    }

    /// The exact time where `bars_before` whole bars (counting from bar 1, so
    /// negative before it) have elapsed: the start of bar `bars_before + 1`.
    ///
    /// # Errors
    /// Only a fault of the arithmetic itself, which no bar can cause.
    pub fn bar_boundary(&self, bars_before: i128) -> Result<Num, ExactError> {
        self.segment_at(self.segment_before(bars_before))
            .boundary(bars_before)
    }

    /// The exact time bar `bar` starts at: `(bar - 1) x B` in the first segment.
    ///
    /// # Errors
    /// Only a fault of the arithmetic itself, which no bar can cause.
    pub fn bar_start(&self, bar: i64) -> Result<Num, ExactError> {
        self.bar_boundary(i128::from(bar).saturating_sub(1))
    }

    /// The exact time bar `bar` ends at, the start of the next bar.
    ///
    /// # Errors
    /// Only a fault of the arithmetic itself, which no bar can cause.
    pub fn bar_end(&self, bar: i64) -> Result<Num, ExactError> {
        self.bar_boundary(i128::from(bar))
    }

    /// The length of bar `bar`, in frames.
    ///
    /// # Errors
    /// Only a fault of the arithmetic itself, which no bar can cause.
    pub fn bar_length(&self, bar: i64) -> Result<Num, ExactError> {
        Ok(self
            .segment_at(self.segment_of_bar(bar))
            .bar_length()
            .clone())
    }

    /// How many beat spans bar `bar` has.
    #[must_use]
    pub fn spans_in_bar(&self, bar: i64) -> usize {
        self.segment_at(self.segment_of_bar(bar)).span_count()
    }

    /// The exact time of a coordinate: bar `bar`, span `span` (from 0) and a
    /// fraction of the span.
    ///
    /// # Errors
    /// [`ExactError::DivisionByZero`] for a span the bar does not have.
    pub fn time_of(&self, bar: i64, span: usize, fraction: &Num) -> Result<Num, ExactError> {
        self.segment_at(self.segment_of_bar(bar))
            .time_of(bar, span, fraction)
    }

    /// The span count of a coordinate, every span one unit, over the whole map.
    ///
    /// # Errors
    /// [`ExactError::DivisionByZero`] for a span the bar does not have.
    pub fn span_count_of(&self, bar: i64, span: usize, fraction: &Num) -> Result<Num, ExactError> {
        self.segment_at(self.segment_of_bar(bar))
            .span_count_of(bar, span, fraction)
    }

    /// The coordinate of a time: its segment is found by binary search on the
    /// segments' start times, then the coordinate is found as in one segment. A
    /// time on a bar line (a join included) belongs to the later bar.
    ///
    /// # Errors
    /// Only a fault of the arithmetic itself, which no time can cause.
    pub fn locate(&self, time: &Num) -> Result<Location, ExactError> {
        self.segment_at(self.segment_of_time(time)).locate(time)
    }

    /// The coordinate of a span count, the inverse of [`TimelineMap::span_count_of`].
    ///
    /// # Errors
    /// Only a fault of the arithmetic itself, which no count can cause.
    pub fn locate_span_count(&self, count: &Num) -> Result<Location, ExactError> {
        let index = self.tail.partition_point(|segment| {
            segment.start_span_count.compare(count) != Ordering::Greater
        });
        self.segment_at(index).locate_span_count(count)
    }

    /// The measure of a time in a unit (contract 0.7, proposal 3.4): an exact,
    /// strictly increasing, piecewise-linear function that is 0 at time 0.
    /// `frames` and `seconds` are elapsed time; `whole-notes` adds, in each
    /// segment, the elapsed frames over that segment's whole-note length;
    /// `bars` is the bar space `(bar - 1) + (t - start(bar)) / length of the
    /// bar`; `spans` is the span count, every span one unit.
    ///
    /// # Errors
    /// Only a fault of the arithmetic itself, which no time can cause.
    pub fn measure(&self, unit: OffsetUnit, time: &Num) -> Result<Num, ExactError> {
        match unit {
            OffsetUnit::Frames => Ok(time.clone()),
            OffsetUnit::Seconds => time.divided_by(&self.sample_rate),
            OffsetUnit::WholeNotes => {
                let segment = self.segment_at(self.segment_of_time(time));
                plus_unless_zero(
                    segment
                        .relative(time)?
                        .divided_by(&segment.whole_note_length)?,
                    &segment.start_whole_notes,
                )
            }
            OffsetUnit::Bars => {
                let segment = self.segment_at(self.segment_of_time(time));
                plus_unless_zero(
                    segment.relative(time)?.divided_by(segment.bar_length())?,
                    &segment.start_bar_space,
                )
            }
            OffsetUnit::Spans => {
                let segment = self.segment_at(self.segment_of_time(time));
                let found = segment.timeline.layout.locate(&segment.relative(time)?)?;
                plus_unless_zero(
                    segment.timeline.layout.span_count_of(
                        found.bar(),
                        found.span(),
                        found.fraction(),
                    )?,
                    &segment.start_span_count,
                )
            }
        }
    }

    /// The time reached by moving `amount` of `unit` from `time`: elapsed time
    /// for `frames` and `seconds`, and the target of the unit's measure
    /// otherwise (`m(t') = m(t) + amount`).
    ///
    /// # Errors
    /// Only a fault of the arithmetic itself, which no values can cause.
    pub fn advance(&self, unit: OffsetUnit, time: &Num, amount: &Num) -> Result<Num, ExactError> {
        match unit {
            OffsetUnit::Frames => time.plus(amount),
            OffsetUnit::Seconds => time.plus(&amount.times(&self.sample_rate)?),
            OffsetUnit::WholeNotes | OffsetUnit::Bars | OffsetUnit::Spans => {
                self.time_at(unit, &self.measure(unit, time)?.plus(amount)?)
            }
        }
    }

    /// The time at which the measure in a unit has the value `measure`: the
    /// exact inverse of [`TimelineMap::measure`].
    ///
    /// # Errors
    /// Only a fault of the arithmetic itself, which no measure can cause.
    pub fn time_at(&self, unit: OffsetUnit, measure: &Num) -> Result<Num, ExactError> {
        match unit {
            OffsetUnit::Frames => Ok(measure.clone()),
            OffsetUnit::Seconds => measure.times(&self.sample_rate),
            OffsetUnit::WholeNotes => {
                let index = self.tail.partition_point(|segment| {
                    segment.start_whole_notes.compare(measure) != Ordering::Greater
                });
                let segment = self.segment_at(index);
                let within = if segment.start_whole_notes.is_zero() {
                    measure.clone()
                } else {
                    measure.minus(&segment.start_whole_notes)?
                };
                plus_unless_zero(
                    within.times(&segment.whole_note_length)?,
                    &segment.start_time,
                )
            }
            OffsetUnit::Bars => {
                let index = self.tail.partition_point(|segment| {
                    segment.start_bar_space.compare(measure) != Ordering::Greater
                });
                let segment = self.segment_at(index);
                let within = if segment.start_bar_space.is_zero() {
                    measure.clone()
                } else {
                    measure.minus(&segment.start_bar_space)?
                };
                plus_unless_zero(within.times(segment.bar_length())?, &segment.start_time)
            }
            OffsetUnit::Spans => {
                let index = self.tail.partition_point(|segment| {
                    segment.start_span_count.compare(measure) != Ordering::Greater
                });
                let segment = self.segment_at(index);
                let found = segment.locate_span_count(measure)?;
                segment.time_of(found.bar(), found.span(), found.fraction())
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The checks this block owns (BR1.1 to BR1.5). `EngineApi` calls them in the
// request's fixed field order, supplies the limits, and maps a failure to the
// contract's error; the counted note and the dot are not checked here, because
// the engine's `CountedNote` and a boolean cannot hold an invalid value.
// ---------------------------------------------------------------------------

/// The largest meter numerator (the smallest is 1).
pub const MAX_METER_NUMERATOR: u32 = 32;

fn digits_only(part: &str) -> bool {
    !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit())
}

/// Splits tempo text of the form digits with an optional decimal point and
/// digits into its whole and decimal digits, as supplied. A sign, an exponent, a
/// space, `.5` and `5.` give `None`.
fn split_tempo(text: &str) -> Option<(&str, &str)> {
    match text.split_once('.') {
        Some((whole, decimals)) if digits_only(whole) && digits_only(decimals) => {
            Some((whole, decimals))
        }
        None if digits_only(text) => Some((text, "")),
        _ => None,
    }
}

fn tempo_rejection(rejection: Rejection) -> TimelineError {
    TimelineError::Rejected(rejection)
}

/// Reads the tempo text as an exact fraction: the digits over ten to the number
/// of decimal digits, in lowest terms (`133.3` is exactly `1333/10`).
///
/// The digits are counted as supplied, before any normalizing: `0000000120` has
/// ten whole digits. The checks run in this order: the text, the whole digits,
/// the decimal digits, then zero (BR1.2).
///
/// # Errors
/// A [`TimelineError::Rejected`] on `tempo.value` with the rule `TempoText` or
/// `GreaterThanZero`, or the limit `TempoWholeDigits` or `TempoDecimalDigits`;
/// [`TimelineError::Exact`] if the digits cannot be held exactly (only possible
/// with digit limits far above the documented ones).
pub fn parse_tempo(text: &str, limits: &Limits) -> Result<ExactFraction, TimelineError> {
    let Some((whole, decimals)) = split_tempo(text) else {
        return Err(tempo_rejection(Rejection::rule(
            Field::TempoValue,
            Rule::TempoText,
        )));
    };
    if whole.len() > limits.tempo_whole_digits {
        return Err(tempo_rejection(Rejection::limit(
            Field::TempoValue,
            LimitName::TempoWholeDigits,
        )));
    }
    if decimals.len() > limits.tempo_decimal_digits {
        return Err(tempo_rejection(Rejection::limit(
            Field::TempoValue,
            LimitName::TempoDecimalDigits,
        )));
    }
    let numerator: i128 = format!("{whole}{decimals}")
        .parse()
        .map_err(|_| ExactError::Overflow)?;
    if numerator == 0 {
        return Err(tempo_rejection(Rejection::rule(
            Field::TempoValue,
            Rule::GreaterThanZero,
        )));
    }
    let places = u32::try_from(decimals.len()).map_err(|_| ExactError::Overflow)?;
    let denominator = 10_i128.checked_pow(places).ok_or(ExactError::Overflow)?;
    Ok(ExactFraction::new(numerator, denominator)?)
}

/// Splits a ratio tempo text, digits then one slash then digits, into its two
/// digit strings as supplied. A sign, a space, a decimal point, an exponent, a
/// second slash and a missing part give `None`; only ASCII digits count.
fn split_ratio(text: &str) -> Option<(&str, &str)> {
    let (numerator, denominator) = text.split_once('/')?;
    (digits_only(numerator) && digits_only(denominator)).then_some((numerator, denominator))
}

/// Reads a ratio tempo text (contract 0.5) as an exact fraction, in lowest
/// terms: `800/6` is exactly `400/3`.
///
/// The digits are counted as supplied, before any normalizing, as for the
/// decimal tempo: `0000000000001/7` has 13 numerator digits. The checks run in
/// this order, and the first problem ends the request: the shape, the numerator
/// digits, the denominator digits, a zero denominator, then a zero numerator.
///
/// # Errors
/// A [`TimelineError::Rejected`] on `tempo.value` with the rule
/// `TempoRatioText`, `TempoRatioDenominator` or `GreaterThanZero`, or the limit
/// `TempoNumeratorDigits` or `TempoDenominatorDigits`; [`TimelineError::Exact`]
/// if the digits cannot be held exactly (only possible with digit limits far
/// above the documented ones).
pub fn parse_ratio_tempo(text: &str, limits: &Limits) -> Result<ExactFraction, TimelineError> {
    let Some((numerator, denominator)) = split_ratio(text) else {
        return Err(tempo_rejection(Rejection::rule(
            Field::TempoValue,
            Rule::TempoRatioText,
        )));
    };
    if numerator.len() > limits.tempo_numerator_digits {
        return Err(tempo_rejection(Rejection::limit(
            Field::TempoValue,
            LimitName::TempoNumeratorDigits,
        )));
    }
    if denominator.len() > limits.tempo_denominator_digits {
        return Err(tempo_rejection(Rejection::limit(
            Field::TempoValue,
            LimitName::TempoDenominatorDigits,
        )));
    }
    let numerator: i128 = numerator.parse().map_err(|_| ExactError::Overflow)?;
    let denominator: i128 = denominator.parse().map_err(|_| ExactError::Overflow)?;
    if denominator == 0 {
        return Err(tempo_rejection(Rejection::rule(
            Field::TempoValue,
            Rule::TempoRatioDenominator,
        )));
    }
    if numerator == 0 {
        return Err(tempo_rejection(Rejection::rule(
            Field::TempoValue,
            Rule::GreaterThanZero,
        )));
    }
    Ok(ExactFraction::new(numerator, denominator)?)
}

/// Reads the tempo text of a request of a given version: the forms the version
/// allows (`forms`, from `ContractVersion::tempo_forms`). A text with no slash
/// is always read by [`parse_tempo`], unchanged; a text with a slash is a ratio
/// only when `forms` allows one, and otherwise is a decimal text that fails
/// (`tempo-text`, the old message).
///
/// # Errors
/// As [`parse_tempo`] and [`parse_ratio_tempo`].
pub fn parse_tempo_forms(
    text: &str,
    limits: &Limits,
    forms: TempoForms,
) -> Result<ExactFraction, TimelineError> {
    if forms == TempoForms::DecimalOrRatio && text.contains('/') {
        parse_ratio_tempo(text, limits)
    } else {
        parse_tempo(text, limits)
    }
}

/// Checks the meter numerator: a whole number from 1 to 32.
///
/// # Errors
/// `AllowedRange` on `meter.numerator` for anything else, of any size.
pub fn check_meter_numerator(value: WholeInput) -> Result<u32, Rejection> {
    value
        .positive()
        .filter(|number| *number <= u64::from(MAX_METER_NUMERATOR))
        .and_then(|number| u32::try_from(number).ok())
        .ok_or(Rejection::rule(Field::MeterNumerator, Rule::AllowedRange))
}

/// Checks the meter denominator: a note value, 1, 2, 4, 8, 16 or 32.
///
/// # Errors
/// `AllowedValue` on `meter.denominator` for anything else, of any size.
pub fn check_meter_denominator(value: WholeInput) -> Result<u32, Rejection> {
    value
        .positive()
        .filter(|number| matches!(number, 1 | 2 | 4 | 8 | 16 | 32))
        .and_then(|number| u32::try_from(number).ok())
        .ok_or(Rejection::rule(Field::MeterDenominator, Rule::AllowedValue))
}

/// Checks the beat grouping against the (already valid) meter numerator.
///
/// First every entry is checked in order (below 1 is `PositiveWholeNumber` at
/// its own place, `beatGrouping[i]`), and only then the sum: an empty list or a
/// sum that differs from the numerator is `GroupingSum` on `beatGrouping`. The
/// sum is never added up unchecked: each entry is first compared with the
/// numerator, and a running sum that would pass it ends the check at once, so
/// an entry of any size, and two entries of the largest 64-bit value, are
/// compared and never added (BR1.4).
///
/// # Errors
/// A [`Rejection`] with `PositiveWholeNumber` or `GroupingSum`.
pub fn check_beat_grouping(entries: &[WholeInput], numerator: u32) -> Result<Vec<u32>, Rejection> {
    for (index, entry) in entries.iter().enumerate() {
        if entry.is_below_one() {
            return Err(Rejection::rule(
                Field::BeatGroupingEntry(index),
                Rule::PositiveWholeNumber,
            ));
        }
    }
    let failed = Rejection::rule(Field::BeatGrouping, Rule::GroupingSum);
    let mut running = 0_u32;
    let mut grouping = Vec::with_capacity(entries.len().min(MAX_METER_NUMERATOR as usize));
    for entry in entries {
        let value = entry
            .positive()
            .and_then(|number| u32::try_from(number).ok())
            .filter(|number| *number <= numerator)
            .ok_or(failed)?;
        running = running
            .checked_add(value)
            .filter(|sum| *sum <= numerator)
            .ok_or(failed)?;
        grouping.push(value);
    }
    if grouping.is_empty() || running != numerator {
        return Err(failed);
    }
    Ok(grouping)
}

/// Checks the sample rate: a whole number of 1 or more, at most the supplied
/// limit.
///
/// # Errors
/// `PositiveWholeNumber` below 1; the `SampleRate` limit above the maximum, of
/// any size. A value exactly at the limit is accepted.
pub fn check_sample_rate(value: WholeInput, limits: &Limits) -> Result<u64, Rejection> {
    value.positive_within(Field::SampleRate, LimitName::SampleRate, limits.sample_rate)
}
