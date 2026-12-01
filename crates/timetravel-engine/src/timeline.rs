//! The timeline definition (`TimelineDefinition`): one tempo, one meter with its
//! beat grouping and one sample rate for the whole timeline (BR2.2).
//!
//! Bar 1, beat 1 is the origin (time 0, frame 0). Every length is computed
//! exactly from the inputs; no length is a stored constant. The component
//! accepts any tempo, counted note, meter and grouping it is given (BR2.4); the
//! restriction to U1's two cases lives only in the engine entry.

use crate::exact::{ExactError, ExactFraction};

/// The note value a tempo counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CountedNote {
    /// A whole note.
    Whole,
    /// A half note.
    Half,
    /// A quarter note.
    Quarter,
    /// An eighth note.
    Eighth,
    /// A sixteenth note.
    Sixteenth,
    /// A thirty-second note.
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
    sample_rate: u64,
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
        let grouping_sum: u64 = grouping.iter().map(|entry| u64::from(*entry)).sum();
        if grouping.is_empty()
            || grouping.contains(&0)
            || grouping_sum != u64::from(meter_numerator)
        {
            return Err(TimelineError::InvalidGrouping);
        }

        let frames_per_counted_note =
            ExactFraction::from_integer(60 * i128::from(sample_rate))?.checked_div(tempo)?;
        // A counted note is 1/n of a whole note, or 3/(2n) when dotted.
        let note_value = if dotted {
            ExactFraction::new(3, 2 * counted_note.per_whole_note())?
        } else {
            ExactFraction::new(1, counted_note.per_whole_note())?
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

        Ok(Self {
            groups,
            bar_length_frames,
            sample_rate,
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

    /// Frames a second.
    #[must_use]
    pub const fn sample_rate(&self) -> u64 {
        self.sample_rate
    }
}
