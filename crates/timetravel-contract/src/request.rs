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

/// The operation a 0.2 request names in `operation` (`grid` when it is
/// omitted). A 0.1 request has no such field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Operation {
    /// The grid of ticks over a range of bars (the only 0.1 operation).
    Grid,
    /// Coordinates to times.
    Resolve,
    /// Times at other sample rates.
    Reexpress,
}

impl Operation {
    /// The operation as written in `operation`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Grid => "grid",
            Self::Resolve => "resolve",
            Self::Reexpress => "reexpress",
        }
    }

    /// Reads an operation name, or `None` for any other text (the match is
    /// exact: `Grid` and `grid ` are not operations).
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        [Self::Grid, Self::Resolve, Self::Reexpress]
            .into_iter()
            .find(|operation| operation.as_str() == name)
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

/// A decoded request of any operation (`decode_any_request`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnyRequest {
    /// A `grid` request: every 0.1 request, and a 0.2 request that omits
    /// `operation` or names `grid`.
    Grid(GridRequest),
    /// A `resolve` request (0.2).
    Resolve(ResolveRequest),
    /// A `reexpress` request (0.2).
    Reexpress(ReexpressRequest),
}

impl AnyRequest {
    /// The contract version the request names.
    #[must_use]
    pub const fn version(&self) -> &ContractVersion {
        match self {
            Self::Grid(request) => &request.version,
            Self::Resolve(request) => &request.version,
            Self::Reexpress(request) => &request.version,
        }
    }

    /// The operation the request asks for.
    #[must_use]
    pub const fn operation(&self) -> Operation {
        match self {
            Self::Grid(_) => Operation::Grid,
            Self::Resolve(_) => Operation::Resolve,
            Self::Reexpress(_) => Operation::Reexpress,
        }
    }
}
