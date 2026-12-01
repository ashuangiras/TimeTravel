//! The typed request: the contract's `GridRequest` after the decoder, or built
//! directly by a Rust caller (the typed path of `EngineApi`).
//!
//! Integer fields are [`WholeNumber`]s, exact at any size, so the decoder never
//! narrows a value before its limit has been checked. The tempo is kept as the
//! text that was supplied, and the divisions as the list that was supplied
//! (with duplicates), because the U1 limits count them as supplied (BR1.6).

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
