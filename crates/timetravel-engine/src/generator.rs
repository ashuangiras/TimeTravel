//! The grid generator (`GridGenerator`): ticks for each requested division,
//! merged by exact position (BR4.1 to BR4.5).
//!
//! A division splits each beat span into that many equal parts. Its ticks are
//! the part boundaries inside a span, counting the span's start and not its end
//! (which belongs to the next span). Ticks of several divisions that reach the
//! same exact point are one [`GridPosition`] naming every division that reaches
//! it, ascending. A division whose step is under one frame is reported as an
//! [`UnavailableSpan`] and never dropped silently. The generator takes any
//! timeline, range and divisions it is given (BR2.4) and deduplicates the
//! divisions itself.

use crate::exact::{ExactError, ExactFraction, FramePosition};
use crate::range::{BarRange, BeatSpan};
use crate::timeline::Timeline;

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

/// Whether positions also carry the nearest whole frame (BR4.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameRounding {
    /// No nearest frame is computed.
    Off,
    /// Every position carries its nearest frame, an exact half going to the
    /// later frame.
    Nearest,
}

/// One tick of the grid, held once however many divisions reach it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GridPosition {
    bar: u64,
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
    pub const fn bar(&self) -> u64 {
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
/// bar of the range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnavailableSpan {
    division: u64,
    span: u32,
    frames_per_step: ExactFraction,
}

impl UnavailableSpan {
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
}

/// The ticks of one beat group, identical in every bar: each distinct fraction
/// of the span with the divisions that reach it.
type GroupTicks = Vec<(ExactFraction, Vec<u64>)>;

/// Merges the ticks of all available divisions of one beat group by exact
/// fraction (a stable order: by fraction, then by division).
fn group_ticks(available: &[Division]) -> Result<GroupTicks, ExactError> {
    let mut pairs: Vec<(ExactFraction, u64)> = Vec::new();
    for division in available {
        let parts = i128::from(division.get());
        for index in 0..parts {
            pairs.push((ExactFraction::new(index, parts)?, division.get()));
        }
    }
    pairs.sort_unstable();

    let mut merged: GroupTicks = Vec::new();
    for (fraction, division) in pairs {
        match merged.last_mut() {
            Some((last, divisions)) if *last == fraction => divisions.push(division),
            _ => merged.push((fraction, vec![division])),
        }
    }
    Ok(merged)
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
fn split_by_availability(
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
                });
            } else {
                available.push(*division);
            }
        }
    }
    unavailable_spans.sort_by_key(|entry| (entry.division, entry.span));
    Ok((unavailable_spans, available_by_group))
}

/// Generates the grid for `divisions` over `range` on `timeline`.
///
/// Repeated divisions count once. Positions are ordered by bar, beat group and
/// exact fraction, so identical requests give identical data (NFR10.1).
///
/// # Errors
/// An [`ExactError`] when a position is beyond the exact bound.
pub fn generate(
    timeline: &Timeline,
    range: &BarRange,
    divisions: &[Division],
    rounding: FrameRounding,
) -> Result<Grid, ExactError> {
    let mut requested = divisions.to_vec();
    requested.sort_unstable();
    requested.dedup();

    let (unavailable_spans, available_by_group) = split_by_availability(timeline, &requested)?;
    let ticks_by_group = available_by_group
        .iter()
        .map(|available| group_ticks(available))
        .collect::<Result<Vec<GroupTicks>, ExactError>>()?;

    let sample_rate = ExactFraction::from_integer(i128::from(timeline.sample_rate()))?;
    let mut positions = Vec::new();
    for bar in range.bars() {
        for (span, ticks) in bar.beat_spans().iter().zip(&ticks_by_group) {
            for (fraction, reaching) in ticks {
                positions.push(build_position(
                    span,
                    *fraction,
                    reaching,
                    sample_rate,
                    rounding,
                )?);
            }
        }
    }
    Ok(Grid {
        positions,
        unavailable_spans,
    })
}
