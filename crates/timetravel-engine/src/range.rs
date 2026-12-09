//! **Internal**: not part of the consumer API; it may change without notice.
//!
//! The range resolver (`RangeResolver`): a start bar and a bar count become the
//! whole sample frames they hold, plus the ruler of bars and beat spans
//! (BR3.1, BR3.2).
//!
//! The range is half-open: its first frame is the first whole frame at or after
//! the range start and its exclusive end is the first whole frame at or after
//! the range end, so adjacent ranges meet with no gap and no overlap. The
//! resolver takes any timeline, start bar and bar count (BR2.4).

use crate::input::{Field, LimitName, Limits, Rejection, WholeInput};
use crate::timeline::{Segment, Timeline, TimelineMap};
use timetravel_exact::{ExactError, ExactFraction, FramePosition};

/// Checks the start bar: a whole number of 1 or more, at most the supplied
/// limit (BR1.5). A value exactly at the limit is accepted.
///
/// # Errors
/// `PositiveWholeNumber` below 1; the `StartBar` limit above the maximum, of any
/// size. There is no limit on the sum of the start bar and the bar count
/// (BR3.4).
pub fn check_start_bar(value: WholeInput, limits: &Limits) -> Result<u64, Rejection> {
    value.positive_within(Field::StartBar, LimitName::StartBar, limits.start_bar)
}

/// Checks the bar count: a whole number of 1 or more, at most the supplied
/// limit (BR1.5).
///
/// # Errors
/// `PositiveWholeNumber` below 1; the `BarCount` limit above the maximum, of any
/// size.
pub fn check_bar_count(value: WholeInput, limits: &Limits) -> Result<u64, Rejection> {
    value.positive_within(Field::BarCount, LimitName::BarCount, limits.bar_count)
}

/// Why a range could not be resolved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeError {
    /// The bar count is zero.
    ZeroBar,
    /// An exact calculation failed (for example beyond the `2^127 - 1` bound).
    Exact(ExactError),
}

impl From<ExactError> for RangeError {
    fn from(error: ExactError) -> Self {
        Self::Exact(error)
    }
}

/// A beat group placed in one bar: what a division splits into equal parts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BeatSpan {
    bar: i64,
    span: u32,
    start_exact: ExactFraction,
    start: FramePosition,
    end: FramePosition,
    length_frames: ExactFraction,
}

impl BeatSpan {
    /// The bar the span lies in.
    #[must_use]
    pub const fn bar(&self) -> i64 {
        self.bar
    }

    /// The beat-group number within the bar, counting from 1.
    #[must_use]
    pub const fn span(&self) -> u32 {
        self.span
    }

    /// Where the span starts.
    #[must_use]
    pub const fn start(&self) -> FramePosition {
        self.start
    }

    /// Where the span ends: the start of the next span (or of the next bar).
    #[must_use]
    pub const fn end(&self) -> FramePosition {
        self.end
    }

    /// The span's start as one exact number of frames.
    #[must_use]
    pub const fn start_exact(&self) -> ExactFraction {
        self.start_exact
    }

    /// The span's length in frames.
    #[must_use]
    pub const fn length_frames(&self) -> ExactFraction {
        self.length_frames
    }
}

/// One bar of the timeline with its beat spans.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bar {
    bar: i64,
    segment: usize,
    start: FramePosition,
    end: FramePosition,
    beat_spans: Vec<BeatSpan>,
}

impl Bar {
    /// The bar number, counting from 1.
    #[must_use]
    pub const fn bar(&self) -> i64 {
        self.bar
    }

    /// The segment of the timeline map the bar is in (0 without changes).
    #[must_use]
    pub const fn segment(&self) -> usize {
        self.segment
    }

    /// Where the bar starts.
    #[must_use]
    pub const fn start(&self) -> FramePosition {
        self.start
    }

    /// Where the bar ends: the start of the next bar.
    #[must_use]
    pub const fn end(&self) -> FramePosition {
        self.end
    }

    /// The bar's beat spans, in order.
    #[must_use]
    pub fn beat_spans(&self) -> &[BeatSpan] {
        &self.beat_spans
    }
}

/// A start bar and a bar count resolved to whole frames.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BarRange {
    start_bar: i64,
    bar_count: u64,
    first_frame: i128,
    end_frame_exclusive: i128,
    frame_count: i128,
    bars: Vec<Bar>,
}

impl BarRange {
    /// The first bar of the range.
    #[must_use]
    pub const fn start_bar(&self) -> i64 {
        self.start_bar
    }

    /// The number of bars in the range.
    #[must_use]
    pub const fn bar_count(&self) -> u64 {
        self.bar_count
    }

    /// The first whole frame at or after the range start.
    #[must_use]
    pub const fn first_frame(&self) -> i128 {
        self.first_frame
    }

    /// The first whole frame at or after the range end, not in the range.
    #[must_use]
    pub const fn end_frame_exclusive(&self) -> i128 {
        self.end_frame_exclusive
    }

    /// The number of whole frames in the range.
    #[must_use]
    pub const fn frame_count(&self) -> i128 {
        self.frame_count
    }

    /// The ruler: every bar of the range, with its beat spans.
    #[must_use]
    pub fn bars(&self) -> &[Bar] {
        &self.bars
    }
}

fn build_bar(segment: &Segment, bar: i64) -> Result<Bar, RangeError> {
    let before = i128::from(bar).saturating_sub(1);
    let bar_start = segment.boundary(before)?.to_fraction()?;
    let bar_end = segment.boundary(i128::from(bar))?.to_fraction()?;

    let groups = segment.timeline().beat_groups();
    let mut beat_spans = Vec::with_capacity(groups.len());
    let mut start = bar_start;
    for group in groups {
        let end = start.checked_add(group.length_frames())?;
        beat_spans.push(BeatSpan {
            bar,
            span: group.span(),
            start_exact: start,
            start: FramePosition::from_fraction(start)?,
            end: FramePosition::from_fraction(end)?,
            length_frames: group.length_frames(),
        });
        start = end;
    }
    Ok(Bar {
        bar,
        segment: segment.index(),
        start: FramePosition::from_fraction(bar_start)?,
        end: FramePosition::from_fraction(bar_end)?,
        beat_spans,
    })
}

/// Resolves `bar_count` bars from `start_bar` (bar 1 starts at frame 0; bar 0 and
/// below, from contract 0.6, come before it) on a timeline.
///
/// `firstFrame = ceil(range start)`, `endFrameExclusive = ceil(range end)` and
/// `frameCount = endFrameExclusive - firstFrame` (BR3.1). The ruler lists every
/// bar and beat span with its exact start and end (BR3.2).
///
/// # Errors
/// [`RangeError::ZeroBar`] for a zero start bar or bar count;
/// [`RangeError::Exact`] when a position is beyond the exact bound.
pub fn resolve(
    timeline: &Timeline,
    start_bar: i64,
    bar_count: u64,
) -> Result<BarRange, RangeError> {
    resolve_map(&TimelineMap::single(timeline.clone()), start_bar, bar_count)
}

/// [`resolve`] on a timeline map: each bar takes its beat spans and length from
/// its own segment, and the range start and end are the exact bar boundaries
/// of the map.
///
/// # Errors
/// As [`resolve`].
pub fn resolve_map(
    map: &TimelineMap,
    start_bar: i64,
    bar_count: u64,
) -> Result<BarRange, RangeError> {
    if bar_count == 0 {
        return Err(RangeError::ZeroBar);
    }
    let before = i128::from(start_bar).saturating_sub(1);
    let range_start = map.bar_boundary(before)?.to_fraction()?;
    let range_end = map
        .bar_boundary(
            before
                .checked_add(i128::from(bar_count))
                .ok_or(ExactError::Overflow)?,
        )?
        .to_fraction()?;
    let first_frame = range_start.ceil()?;
    let end_frame_exclusive = range_end.ceil()?;
    let frame_count = end_frame_exclusive
        .checked_sub(first_frame)
        .ok_or(ExactError::Overflow)?;

    // Bounded up-front allocation: the caller's bar count is not trusted here.
    let capacity = usize::try_from(bar_count.min(1 << 16)).unwrap_or(0);
    let mut bars = Vec::with_capacity(capacity);
    let mut segment = map.segment_of_bar(start_bar);
    for offset in 0..bar_count {
        let offset = i64::try_from(offset).map_err(|_| ExactError::Overflow)?;
        let bar = start_bar.checked_add(offset).ok_or(ExactError::Overflow)?;
        while map
            .segment(segment.saturating_add(1))
            .is_some_and(|next| bar >= next.start_bar())
        {
            segment = segment.saturating_add(1);
        }
        let current = map.segment(segment).unwrap_or_else(|| map.last_segment());
        bars.push(build_bar(current, bar)?);
    }
    Ok(BarRange {
        start_bar,
        bar_count,
        first_frame,
        end_frame_exclusive,
        frame_count,
        bars,
    })
}
