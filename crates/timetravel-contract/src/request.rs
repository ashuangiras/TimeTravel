//! The typed request: the contract's `GridRequest` after the decoder, or built
//! directly by a Rust caller (the typed path of `EngineApi`).
//!
//! Integer fields are [`WholeNumber`]s, exact at any size, so the decoder never
//! narrows a value before its limit has been checked. The tempo is kept as the
//! text that was supplied, and the divisions as the list that was supplied
//! (with duplicates), because the U1 limits count them as supplied (BR1.6).

use crate::limits;
use crate::number::WholeNumber;
use crate::version::ContractVersion;

/// The tempo: a decimal text, the counted note and whether it is dotted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tempo {
    /// The tempo text exactly as supplied (for example `0000000120`).
    pub value: String,
    /// The counted note, as supplied (`quarter`, ...). Not judged by the decoder.
    pub note: String,
    /// Whether the counted note is dotted; `false` when the field is absent.
    pub dotted: bool,
}

/// The meter: numerator and denominator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meter {
    /// The numerator.
    pub numerator: WholeNumber,
    /// The denominator.
    pub denominator: WholeNumber,
}

/// One entry of the `changes` of a contract 0.7 request: a complete definition
/// that takes effect at the start of bar `bar` (2 or more) and holds until the
/// next entry. The request's own tempo, meter and beat grouping hold from the
/// start of time up to the first entry.
///
/// The decoder has read each member in the written form and checked it with the
/// rules of the top-level member of the same name; the engine builds the map from
/// the values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimelineChange {
    /// `at.bar`: the bar at whose start the entry takes effect.
    pub bar: WholeNumber,
    /// The tempo from there on.
    pub tempo: Tempo,
    /// The meter from there on.
    pub meter: Meter,
    /// The beat grouping from there on; it adds up to this entry's own meter
    /// numerator.
    pub beat_grouping: Vec<WholeNumber>,
}

/// One request to the engine in the contract's vocabulary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GridRequest {
    /// The contract version the request names.
    pub version: ContractVersion,
    /// The tempo.
    pub tempo: Tempo,
    /// The meter.
    pub meter: Meter,
    /// The beat grouping, in notes of the meter's denominator.
    pub beat_grouping: Vec<WholeNumber>,
    /// Frames a second.
    pub sample_rate: WholeNumber,
    /// The timeline changes from contract 0.7, in the order written (strictly
    /// ascending bars); empty when `changes` is omitted or `[]`, which are the
    /// same request. Before 0.7 the decoder never fills it (`changes` is an
    /// unknown field there). A Rust caller that builds a request by literal
    /// writes `changes: Vec::new()`.
    pub changes: Vec<TimelineChange>,
    /// The first bar of the range.
    pub start_bar: WholeNumber,
    /// The number of bars.
    pub bar_count: WholeNumber,
    /// The divisions, as supplied (duplicates are removed by the generator).
    pub divisions: Vec<WholeNumber>,
    /// The optional frame-rounding choice, as supplied (`nearest` is the only
    /// value version 0.1 allows).
    pub frame_rounding: Option<String>,
}

/// The operation a 0.2 or later request names in `operation` (`grid` when it is
/// omitted). A 0.1 request has no such field. Which operations a request may
/// name depends on its version ([`ContractVersion::operations`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Operation {
    /// The grid of ticks over a range of bars (the only 0.1 operation).
    Grid,
    /// Coordinates to times (from 0.2).
    Resolve,
    /// Times at other sample rates (from 0.2).
    Reexpress,
    /// Times to coordinates, with optional quantization to the nearest tick
    /// (from 0.3).
    Locate,
    /// A coordinate plus a signed duration (from 0.3).
    Offset,
    /// The cycle index and exact phase of an instant (from 0.4).
    Phase,
    /// The instant of a cycle index and a phase, the inverse of `phase` (from
    /// 0.4).
    Unphase,
    /// Where cycles that share an anchor meet, and their period (from 0.4).
    Coincidence,
    /// The grid's ticks inside a half-open frame range (from 0.4).
    Window,
    /// How many ticks a half-open frame range holds, without building them
    /// (from 0.4).
    Count,
    /// The pulses of one train inside a half-open frame range (from 0.8).
    Pulses,
    /// How many pulses of one train a half-open frame range holds, without
    /// building them (from 0.8).
    PulseCount,
}

impl Operation {
    /// The ten operations of 0.4 to 0.7, in the contract's order (the order the
    /// 0.4 `allowed-value` message lists them in). It does not hold
    /// [`Operation::Pulses`] or [`Operation::PulseCount`]; see
    /// [`Operation::ALL_0_8`].
    pub const ALL: [Self; 10] = [
        Self::Grid,
        Self::Resolve,
        Self::Reexpress,
        Self::Locate,
        Self::Offset,
        Self::Phase,
        Self::Unphase,
        Self::Coincidence,
        Self::Window,
        Self::Count,
    ];

    /// The twelve operations of 0.8: [`Operation::ALL`] and then `pulses` and
    /// `pulse-count`.
    pub const ALL_0_8: [Self; 12] = [
        Self::Grid,
        Self::Resolve,
        Self::Reexpress,
        Self::Locate,
        Self::Offset,
        Self::Phase,
        Self::Unphase,
        Self::Coincidence,
        Self::Window,
        Self::Count,
        Self::Pulses,
        Self::PulseCount,
    ];

    /// The operation as written in `operation`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Grid => "grid",
            Self::Resolve => "resolve",
            Self::Reexpress => "reexpress",
            Self::Locate => "locate",
            Self::Offset => "offset",
            Self::Phase => "phase",
            Self::Unphase => "unphase",
            Self::Coincidence => "coincidence",
            Self::Window => "window",
            Self::Count => "count",
            Self::Pulses => "pulses",
            Self::PulseCount => "pulse-count",
        }
    }

    /// Reads an operation name, or `None` for any other text (the match is
    /// exact: `Grid` and `grid ` are not operations). It knows every name any
    /// version defines; whether the request's version defines it is
    /// [`ContractVersion::operations`].
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL_0_8
            .into_iter()
            .find(|operation| operation.as_str() == name)
    }
}

/// How a `window` or `count` request assigns a tick to a frame (contract 0.4),
/// as written in `assign`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Assign {
    /// By exact time: a tick is in the window when its exact time lies in the
    /// half-open interval `[firstFrame, endFrameExclusive)`, that is, when its
    /// floor frame does. The default.
    Time,
    /// By nearest frame: a tick is in the window when its nearest frame (an
    /// exact half goes to the later frame) lies in `[firstFrame,
    /// endFrameExclusive)`, that is, when its exact time lies in the interval
    /// shifted back by half a frame.
    NearestFrame,
}

impl Assign {
    /// Both rules, in the contract's order.
    pub const ALL: [Self; 2] = [Self::Time, Self::NearestFrame];

    /// The rule as written in `assign`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Time => "time",
            Self::NearestFrame => "nearest-frame",
        }
    }

    /// Reads a rule name, or `None` for any other text (the match is exact).
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|rule| rule.as_str() == name)
    }
}

/// The unit of a duration in an `offset` request (contract 0.3), as written in
/// `by.unit`, and from 0.4 of a cycle length, as written in
/// `cycleLength.unit` and `cycleLengths[i].unit`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DurationUnit {
    /// One sample frame.
    Frames,
    /// One second: the sample rate in frames.
    Seconds,
    /// One whole note (`whole-notes`).
    WholeNotes,
    /// One bar.
    Bars,
    /// One beat span, whatever its length.
    Spans,
}

impl DurationUnit {
    /// The five units, in the contract's order.
    pub const ALL: [Self; 5] = [
        Self::Frames,
        Self::Seconds,
        Self::WholeNotes,
        Self::Bars,
        Self::Spans,
    ];

    /// The unit as written in `by.unit`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Frames => "frames",
            Self::Seconds => "seconds",
            Self::WholeNotes => "whole-notes",
            Self::Bars => "bars",
            Self::Spans => "spans",
        }
    }

    /// Reads a unit name, or `None` for any other text (the match is exact).
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|unit| unit.as_str() == name)
    }
}

/// An exact integer of a 0.2 request, kept as its canonical decimal text:
/// digits only, no sign, no leading zeros, `0` for zero.
///
/// The text is kept at whatever length it was written, so a value above
/// `2^127 - 1` survives the decoder and is refused at its own field path by the
/// engine's value checks ([`ExactText::exceeds_bound`]).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ExactText(String);

impl ExactText {
    /// Reads canonical decimal text (`^(0|[1-9][0-9]*)$`), or `None` for any
    /// other spelling: empty, a sign, a leading zero, a decimal point, an
    /// exponent, whitespace or a non-ASCII digit.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let canonical = match text.as_bytes() {
            [b'0'] => true,
            [b'1'..=b'9', rest @ ..] => rest.iter().all(u8::is_ascii_digit),
            _ => false,
        };
        canonical.then(|| Self(text.to_owned()))
    }

    /// The text, canonical.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether the value is above `2^127 - 1` ([`limits::EXACT_INTEGER_MAGNITUDE`]).
    /// Canonical text has no leading zeros, so a longer text is larger and
    /// texts of the same length compare as text.
    #[must_use]
    pub fn exceeds_bound(&self) -> bool {
        let bound = limits::EXACT_INTEGER_MAGNITUDE;
        (self.0.len(), self.0.as_str()) > (bound.len(), bound)
    }
}

impl std::fmt::Display for ExactText {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// A signed exact integer of a 0.3 request (the numerator of a duration's
/// `amount`), kept as canonical decimal text with an optional leading `-`:
/// digits with no leading zeros, `0` for zero. `-0`, a plus sign and a leading
/// zero are not spellings of it.
///
/// Like [`ExactText`], it keeps the text at any length, so a magnitude above
/// `2^127 - 1` survives the decoder and is refused at its own field path by the
/// engine's value checks ([`SignedExactText::exceeds_bound`]).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SignedExactText {
    negative: bool,
    magnitude: ExactText,
}

impl SignedExactText {
    /// Reads canonical signed decimal text (`^(0|-?[1-9][0-9]*)$`), or `None`
    /// for any other spelling: empty, `-0`, `+1`, a leading zero, a decimal
    /// point, an exponent, whitespace or a non-ASCII digit.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text.strip_prefix('-') {
            Some(digits) => {
                let magnitude = ExactText::parse(digits)?;
                (magnitude.as_str() != "0").then_some(Self {
                    negative: true,
                    magnitude,
                })
            }
            None => ExactText::parse(text).map(|magnitude| Self {
                negative: false,
                magnitude,
            }),
        }
    }

    /// Whether the value is below zero (never true for zero).
    #[must_use]
    pub const fn is_negative(&self) -> bool {
        self.negative
    }

    /// The digits of the value without its sign, canonical.
    #[must_use]
    pub const fn magnitude(&self) -> &ExactText {
        &self.magnitude
    }

    /// Whether the magnitude is above `2^127 - 1`
    /// ([`limits::EXACT_INTEGER_MAGNITUDE`]).
    #[must_use]
    pub fn exceeds_bound(&self) -> bool {
        self.magnitude.exceeds_bound()
    }
}

impl From<ExactText> for SignedExactText {
    fn from(magnitude: ExactText) -> Self {
        Self {
            negative: false,
            magnitude,
        }
    }
}

impl std::fmt::Display for SignedExactText {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.negative {
            formatter.write_str("-")?;
        }
        formatter.write_str(self.magnitude.as_str())
    }
}

/// A fraction in a 0.2 request: any terms (`2/14` reads as `1/7`). The decoder
/// checks only the spelling of the two components; the denominator, the bound
/// and the range are value checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FractionInput {
    /// The numerator, canonical decimal text.
    pub numerator: ExactText,
    /// The denominator, canonical decimal text (a value check requires 1 or more).
    pub denominator: ExactText,
}

/// A musical coordinate in a 0.2 request, written as results write it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoordinateInput {
    /// The bar, counting from 1 (a value check, up to [`limits::BAR_NUMBER`]).
    pub bar: WholeNumber,
    /// The beat span within the bar, counting from 1 (a value check).
    pub span: WholeNumber,
    /// The fraction of the span, at least 0 and below 1 (a value check).
    pub fraction: FractionInput,
}

/// One point of a `reexpress` request: a coordinate, or a frame position at the
/// request's `sampleRate`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReexpressPoint {
    /// `{ "coordinate": {...} }`, resolved to a time first.
    Coordinate(CoordinateInput),
    /// `{ "frame": "...", "remainder": {...} }`: `frame + remainder` frames at
    /// `sampleRate`. A missing `remainder` is `0/1`.
    Frame {
        /// The whole frame.
        frame: SignedExactText,
        /// The part of a frame after it, as written; `None` when omitted.
        remainder: Option<FractionInput>,
    },
}

/// A `resolve` request: coordinates to times (contract 0.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolveRequest {
    /// The contract version the request names.
    pub version: ContractVersion,
    /// The tempo.
    pub tempo: Tempo,
    /// The meter.
    pub meter: Meter,
    /// The beat grouping, in notes of the meter's denominator.
    pub beat_grouping: Vec<WholeNumber>,
    /// Frames a second.
    pub sample_rate: WholeNumber,
    /// The timeline changes (contract 0.7); empty when there are none.
    pub changes: Vec<TimelineChange>,
    /// The coordinates, as supplied: all of them, in order, with repeats.
    pub points: Vec<CoordinateInput>,
    /// The divisions, as supplied; empty when the request names none.
    pub divisions: Vec<WholeNumber>,
    /// The optional frame-rounding choice, as supplied.
    pub frame_rounding: Option<String>,
}

/// A `reexpress` request: times at other sample rates (contract 0.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReexpressRequest {
    /// The contract version the request names.
    pub version: ContractVersion,
    /// The tempo.
    pub tempo: Tempo,
    /// The meter.
    pub meter: Meter,
    /// The beat grouping, in notes of the meter's denominator.
    pub beat_grouping: Vec<WholeNumber>,
    /// Frames a second: the rate of every frame-position point.
    pub sample_rate: WholeNumber,
    /// The timeline changes (contract 0.7); empty when there are none.
    pub changes: Vec<TimelineChange>,
    /// The points, as supplied: all of them, in order, with repeats.
    pub points: Vec<ReexpressPoint>,
    /// The target rates, as supplied: in order, with repeats, an empty list kept.
    pub sample_rates: Vec<WholeNumber>,
    /// The optional frame-rounding choice, as supplied.
    pub frame_rounding: Option<String>,
}

/// A signed fraction in a 0.3 request (a duration's `amount`): any terms, so
/// `-6/16` reads as `-3/8`. The decoder checks only the spelling of the two
/// components; the denominator and the bound are value checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedFractionInput {
    /// The numerator, canonical signed decimal text.
    pub numerator: SignedExactText,
    /// The denominator, canonical unsigned decimal text (a value check requires
    /// 1 or more).
    pub denominator: ExactText,
}

/// One time of a `locate` request (contract 0.3): exactly one of a frame
/// position and an amount of seconds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TimeInput {
    /// `{ "frame": "...", "remainder": {...} }`: `frame + remainder` frames at
    /// the request's `sampleRate`. A missing `remainder` is `0/1`.
    Frame {
        /// The whole frame.
        frame: SignedExactText,
        /// The part of a frame after it, as written; `None` when omitted.
        remainder: Option<FractionInput>,
    },
    /// `{ "seconds": {...} }`: `seconds × sampleRate` frames, exactly.
    Seconds(SignedFractionInput),
}

/// The duration of an `offset` item (contract 0.3): a signed amount in a unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurationInput {
    /// The signed amount, as written.
    pub amount: SignedFractionInput,
    /// The unit as written. Whether it is one of the five ([`DurationUnit`]) is
    /// a value check, so a unit that is text always decodes.
    pub unit: String,
}

/// One item of an `offset` request: a coordinate and a duration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OffsetItem {
    /// The coordinate to start from.
    pub from: CoordinateInput,
    /// The duration to move by.
    pub by: DurationInput,
}

/// A `locate` request: times to coordinates, with optional quantization to the
/// nearest tick of the requested divisions (contract 0.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocateRequest {
    /// The contract version the request names.
    pub version: ContractVersion,
    /// The tempo.
    pub tempo: Tempo,
    /// The meter.
    pub meter: Meter,
    /// The beat grouping, in notes of the meter's denominator.
    pub beat_grouping: Vec<WholeNumber>,
    /// Frames a second: the rate of every frame time.
    pub sample_rate: WholeNumber,
    /// The timeline changes (contract 0.7); empty when there are none.
    pub changes: Vec<TimelineChange>,
    /// The times, as supplied: all of them, in order, with repeats.
    pub times: Vec<TimeInput>,
    /// The divisions, as supplied; empty when the request names none.
    pub divisions: Vec<WholeNumber>,
    /// The optional frame-rounding choice, as supplied.
    pub frame_rounding: Option<String>,
}

/// An `offset` request: a coordinate plus a signed duration, item by item
/// (contract 0.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OffsetRequest {
    /// The contract version the request names.
    pub version: ContractVersion,
    /// The tempo.
    pub tempo: Tempo,
    /// The meter.
    pub meter: Meter,
    /// The beat grouping, in notes of the meter's denominator.
    pub beat_grouping: Vec<WholeNumber>,
    /// Frames a second.
    pub sample_rate: WholeNumber,
    /// The timeline changes (contract 0.7); empty when there are none.
    pub changes: Vec<TimelineChange>,
    /// The items, as supplied: all of them, in order, with repeats.
    pub items: Vec<OffsetItem>,
    /// The divisions, as supplied; empty when the request names none.
    pub divisions: Vec<WholeNumber>,
    /// The optional frame-rounding choice, as supplied.
    pub frame_rounding: Option<String>,
}

/// An instant of a 0.4 request (the `anchor` and the `points` of `phase`, the
/// `anchor` of `unphase` and `coincidence`): exactly one of three forms. A
/// value that has none of them, or more than one, or a `remainder` without a
/// `frame`, is `item-form`, so the decoder never builds one.
///
/// Before 0.6 an instant is never negative: the decoder reads every number in it as
/// unsigned text. From 0.6 a `frame` and the numerator of `seconds` may be negative.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstantInput {
    /// `{ "coordinate": {...} }`: the time of that coordinate, as `resolve`
    /// computes it.
    Coordinate(CoordinateInput),
    /// `{ "frame": "...", "remainder": {...} }`: `frame + remainder` frames
    /// from the origin. A missing `remainder` is `0/1`.
    Frame {
        /// The whole frame.
        frame: SignedExactText,
        /// The part of a frame after it, as written; `None` when omitted.
        remainder: Option<FractionInput>,
    },
    /// `{ "seconds": {...} }`: `seconds × sampleRate` frames, exactly.
    Seconds(SignedFractionInput),
}

/// A cycle length of a 0.4 request (`cycleLength`, and each entry of
/// `cycleLengths`): an unsigned amount in a unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CycleLengthInput {
    /// The amount, as written (unsigned; that it is above zero is a value
    /// check).
    pub amount: FractionInput,
    /// The unit as written. Whether it is one of the five ([`DurationUnit`]) is
    /// a value check, so a unit that is text always decodes.
    pub unit: String,
}

/// The `window` of a `window` or `count` request (contract 0.4): two whole
/// frames, `[firstFrame, endFrameExclusive)`. That the end is at or after the
/// first frame and at most the endpoint of the timeline are value checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowSpec {
    /// The first frame of the window.
    pub first_frame: SignedExactText,
    /// The first frame after the window.
    pub end_frame_exclusive: SignedExactText,
}

/// A `window` request: the grid's ticks inside a half-open frame range
/// (contract 0.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowRequest {
    /// The contract version the request names.
    pub version: ContractVersion,
    /// The tempo.
    pub tempo: Tempo,
    /// The meter.
    pub meter: Meter,
    /// The beat grouping, in notes of the meter's denominator.
    pub beat_grouping: Vec<WholeNumber>,
    /// Frames a second.
    pub sample_rate: WholeNumber,
    /// The timeline changes (contract 0.7); empty when there are none.
    pub changes: Vec<TimelineChange>,
    /// The window.
    pub window: WindowSpec,
    /// The divisions, as supplied; empty when the request names none.
    pub divisions: Vec<WholeNumber>,
    /// The assignment rule as written (`time` or `nearest-frame`, see
    /// [`Assign`]); `None` when omitted, which means `time`. Whether it is one
    /// of the two is a value check.
    pub assign: Option<String>,
    /// The optional frame-rounding choice, as supplied.
    pub frame_rounding: Option<String>,
}

/// A `count` request: how many ticks a half-open frame range holds (contract
/// 0.4). It is a `window` request without `frameRounding`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CountRequest {
    /// The contract version the request names.
    pub version: ContractVersion,
    /// The tempo.
    pub tempo: Tempo,
    /// The meter.
    pub meter: Meter,
    /// The beat grouping, in notes of the meter's denominator.
    pub beat_grouping: Vec<WholeNumber>,
    /// Frames a second.
    pub sample_rate: WholeNumber,
    /// The timeline changes (contract 0.7); empty when there are none.
    pub changes: Vec<TimelineChange>,
    /// The window.
    pub window: WindowSpec,
    /// The divisions, as supplied; empty when the request names none.
    pub divisions: Vec<WholeNumber>,
    /// The assignment rule as written; `None` when omitted, which means `time`.
    pub assign: Option<String>,
}

/// A `pulses` request: the pulses of one train inside a half-open frame range
/// (contract 0.8). A `window` request with no `divisions`, plus a cycle length
/// and an anchor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PulsesRequest {
    /// The contract version the request names.
    pub version: ContractVersion,
    /// The tempo.
    pub tempo: Tempo,
    /// The meter.
    pub meter: Meter,
    /// The beat grouping, in notes of the meter's denominator.
    pub beat_grouping: Vec<WholeNumber>,
    /// Frames a second.
    pub sample_rate: WholeNumber,
    /// The timeline changes (contract 0.7); empty when there are none.
    pub changes: Vec<TimelineChange>,
    /// The window.
    pub window: WindowSpec,
    /// The step between two pulses.
    pub cycle_length: CycleLengthInput,
    /// Where pulse 0 lies; `None` when omitted, which means bar 1, span 1,
    /// fraction 0 (frame 0).
    pub anchor: Option<InstantInput>,
    /// The assignment rule as written; `None` when omitted, which means `time`.
    pub assign: Option<String>,
    /// The optional frame-rounding choice, as supplied.
    pub frame_rounding: Option<String>,
}

/// A `pulse-count` request: how many pulses of one train a half-open frame
/// range holds (contract 0.8). A `pulses` request without `frameRounding`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PulseCountRequest {
    /// The contract version the request names.
    pub version: ContractVersion,
    /// The tempo.
    pub tempo: Tempo,
    /// The meter.
    pub meter: Meter,
    /// The beat grouping, in notes of the meter's denominator.
    pub beat_grouping: Vec<WholeNumber>,
    /// Frames a second.
    pub sample_rate: WholeNumber,
    /// The timeline changes (contract 0.7); empty when there are none.
    pub changes: Vec<TimelineChange>,
    /// The window.
    pub window: WindowSpec,
    /// The step between two pulses.
    pub cycle_length: CycleLengthInput,
    /// Where pulse 0 lies; `None` when omitted, which means bar 1, span 1,
    /// fraction 0 (frame 0).
    pub anchor: Option<InstantInput>,
    /// The assignment rule as written; `None` when omitted, which means `time`.
    pub assign: Option<String>,
}

/// A `phase` request: the cycle index and exact phase of each instant
/// (contract 0.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhaseRequest {
    /// The contract version the request names.
    pub version: ContractVersion,
    /// The tempo.
    pub tempo: Tempo,
    /// The meter.
    pub meter: Meter,
    /// The beat grouping, in notes of the meter's denominator.
    pub beat_grouping: Vec<WholeNumber>,
    /// Frames a second.
    pub sample_rate: WholeNumber,
    /// The timeline changes (contract 0.7); empty when there are none.
    pub changes: Vec<TimelineChange>,
    /// The cycle length.
    pub cycle_length: CycleLengthInput,
    /// Where cycle 0 starts; `None` when omitted, which means the origin.
    pub anchor: Option<InstantInput>,
    /// The instants, as supplied: all of them, in order, with repeats.
    pub points: Vec<InstantInput>,
}

/// One item of an `unphase` request: a cycle index and a phase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnphaseItem {
    /// The cycle index, signed canonical text (negative before the anchor).
    pub cycle: SignedExactText,
    /// The phase as written (unsigned; that it is below 1 is a value check).
    pub phase: FractionInput,
}

/// An `unphase` request: the instant of each cycle index and phase, the
/// inverse of `phase` (contract 0.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnphaseRequest {
    /// The contract version the request names.
    pub version: ContractVersion,
    /// The tempo.
    pub tempo: Tempo,
    /// The meter.
    pub meter: Meter,
    /// The beat grouping, in notes of the meter's denominator.
    pub beat_grouping: Vec<WholeNumber>,
    /// Frames a second.
    pub sample_rate: WholeNumber,
    /// The timeline changes (contract 0.7); empty when there are none.
    pub changes: Vec<TimelineChange>,
    /// The cycle length.
    pub cycle_length: CycleLengthInput,
    /// Where cycle 0 starts; `None` when omitted, which means the origin.
    pub anchor: Option<InstantInput>,
    /// The items, as supplied: all of them, in order, with repeats.
    pub items: Vec<UnphaseItem>,
    /// The divisions, as supplied; empty when the request names none.
    pub divisions: Vec<WholeNumber>,
    /// The optional frame-rounding choice, as supplied.
    pub frame_rounding: Option<String>,
}

/// A `coincidence` request: where cycles that share one anchor meet, and their
/// period (contract 0.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoincidenceRequest {
    /// The contract version the request names.
    pub version: ContractVersion,
    /// The tempo.
    pub tempo: Tempo,
    /// The meter.
    pub meter: Meter,
    /// The beat grouping, in notes of the meter's denominator.
    pub beat_grouping: Vec<WholeNumber>,
    /// Frames a second.
    pub sample_rate: WholeNumber,
    /// The timeline changes (contract 0.7); empty when there are none.
    pub changes: Vec<TimelineChange>,
    /// The cycle lengths, as supplied: all of them, in order, with repeats. All
    /// cycles start at the one anchor. That there are 1 to 16 is a value check.
    pub cycle_lengths: Vec<CycleLengthInput>,
    /// The one shared start; `None` when omitted, which means the origin.
    pub anchor: Option<InstantInput>,
    /// How many coincidence points to list, as supplied; `None` when omitted,
    /// which means 3. Whether it is from 0 to 1,000 is a value check.
    pub count: Option<WholeNumber>,
    /// The divisions, as supplied; empty when the request names none.
    pub divisions: Vec<WholeNumber>,
    /// The optional frame-rounding choice, as supplied.
    pub frame_rounding: Option<String>,
}

/// A decoded request of any operation (`decode_any_request`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnyRequest {
    /// A `grid` request: every 0.1 request, and a 0.2 or later request that
    /// omits `operation` or names `grid`.
    Grid(GridRequest),
    /// A `resolve` request (0.2 and later).
    Resolve(ResolveRequest),
    /// A `reexpress` request (0.2 and later).
    Reexpress(ReexpressRequest),
    /// A `locate` request (0.3 and later).
    Locate(LocateRequest),
    /// An `offset` request (0.3 and later).
    Offset(OffsetRequest),
    /// A `phase` request (0.4).
    Phase(PhaseRequest),
    /// An `unphase` request (0.4).
    Unphase(UnphaseRequest),
    /// A `coincidence` request (0.4).
    Coincidence(CoincidenceRequest),
    /// A `window` request (0.4).
    Window(WindowRequest),
    /// A `count` request (0.4).
    Count(CountRequest),
    /// A `pulses` request (0.8).
    Pulses(PulsesRequest),
    /// A `pulse-count` request (0.8).
    PulseCount(PulseCountRequest),
}

impl AnyRequest {
    /// The contract version the request names.
    #[must_use]
    pub const fn version(&self) -> &ContractVersion {
        match self {
            Self::Grid(request) => &request.version,
            Self::Resolve(request) => &request.version,
            Self::Reexpress(request) => &request.version,
            Self::Locate(request) => &request.version,
            Self::Offset(request) => &request.version,
            Self::Phase(request) => &request.version,
            Self::Unphase(request) => &request.version,
            Self::Coincidence(request) => &request.version,
            Self::Window(request) => &request.version,
            Self::Count(request) => &request.version,
            Self::Pulses(request) => &request.version,
            Self::PulseCount(request) => &request.version,
        }
    }

    /// The operation the request asks for.
    #[must_use]
    pub const fn operation(&self) -> Operation {
        match self {
            Self::Grid(_) => Operation::Grid,
            Self::Resolve(_) => Operation::Resolve,
            Self::Reexpress(_) => Operation::Reexpress,
            Self::Locate(_) => Operation::Locate,
            Self::Offset(_) => Operation::Offset,
            Self::Phase(_) => Operation::Phase,
            Self::Unphase(_) => Operation::Unphase,
            Self::Coincidence(_) => Operation::Coincidence,
            Self::Window(_) => Operation::Window,
            Self::Count(_) => Operation::Count,
            Self::Pulses(_) => Operation::Pulses,
            Self::PulseCount(_) => Operation::PulseCount,
        }
    }
}
