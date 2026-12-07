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
}

impl Operation {
    /// Every operation any version defines, in the contract's order.
    pub const ALL: [Self; 5] = [
        Self::Grid,
        Self::Resolve,
        Self::Reexpress,
        Self::Locate,
        Self::Offset,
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
        }
    }

    /// Reads an operation name, or `None` for any other text (the match is
    /// exact: `Grid` and `grid ` are not operations). It knows every name any
    /// version defines; whether the request's version defines it is
    /// [`ContractVersion::operations`].
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|operation| operation.as_str() == name)
    }
}

/// The unit of a duration in an `offset` request (contract 0.3), as written in
/// `by.unit`.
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
        frame: ExactText,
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
        frame: ExactText,
        /// The part of a frame after it, as written; `None` when omitted.
        remainder: Option<FractionInput>,
    },
    /// `{ "seconds": {...} }`: `seconds × sampleRate` frames, exactly.
    Seconds(FractionInput),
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
    /// The items, as supplied: all of them, in order, with repeats.
    pub items: Vec<OffsetItem>,
    /// The divisions, as supplied; empty when the request names none.
    pub divisions: Vec<WholeNumber>,
    /// The optional frame-rounding choice, as supplied.
    pub frame_rounding: Option<String>,
}

/// A decoded request of any operation (`decode_any_request`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnyRequest {
    /// A `grid` request: every 0.1 request, and a 0.2 or 0.3 request that omits
    /// `operation` or names `grid`.
    Grid(GridRequest),
    /// A `resolve` request (0.2 and later).
    Resolve(ResolveRequest),
    /// A `reexpress` request (0.2 and later).
    Reexpress(ReexpressRequest),
    /// A `locate` request (0.3).
    Locate(LocateRequest),
    /// An `offset` request (0.3).
    Offset(OffsetRequest),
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
        }
    }
}
