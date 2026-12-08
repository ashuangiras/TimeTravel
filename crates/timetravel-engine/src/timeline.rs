//! The timeline definition (`TimelineDefinition`): one tempo, one meter with its
//! beat grouping and one sample rate for the whole timeline (BR2.2).
//!
//! Bar 1, beat 1 is the origin (time 0, frame 0). Every length is computed
//! exactly from the inputs; no length is a stored constant. The component
//! accepts any tempo, counted note, meter and grouping it is given (BR2.4), and
//! owns the checks of the fields it builds from (BR1.2 to BR1.5): the tempo
//! text, the meter, the beat grouping and the sample rate.
//!
//! For a caller of the engine, only [`CountedNote`] (the counted note of a
//! typed request) belongs to the consumer API. Everything else here is
//! internal: public for the workspace's own tests, and it may change without
//! notice.

use crate::exact::{BarLayout, ExactError, ExactFraction};
use crate::input::{Field, LimitName, Limits, Rejection, Rule, WholeInput};
use timetravel_contract::TempoForms;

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

        Ok(Self {
            groups,
            bar_length_frames,
            whole_note_frames: frames_per_whole_note,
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
        let lengths: Vec<ExactFraction> =
            self.groups.iter().map(BeatGroup::length_frames).collect();
        BarLayout::new(self.bar_length_frames, &lengths)
    }

    /// Frames a second.
    #[must_use]
    pub const fn sample_rate(&self) -> u64 {
        self.sample_rate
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
