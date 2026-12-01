//! The typed result: the contract's `GridResult` and its parts (C1).
//!
//! Every exact number is written as the contract specifies: frame addresses,
//! frame counts and fraction components are canonical decimal strings; only the
//! small bounded fields (bar, span, division numbers) are JSON integers. Field
//! order is the contract's, so every surface writes identical text.

use serde::{Deserialize, Serialize};

use crate::error::ContractError;

/// A fraction in lowest terms with a positive denominator; `0/1` for zero.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fraction {
    /// The numerator, a canonical decimal string.
    pub numerator: String,
    /// The denominator, a canonical decimal string, greater than zero.
    pub denominator: String,
}

/// A point in time: `frame + remainder` frames from the origin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FramePosition {
    /// The whole-frame address (the floor), a canonical decimal string.
    pub frame: String,
    /// The leftover fraction of one frame, at least 0 and less than 1.
    pub remainder: Fraction,
}

/// A bar or beat-span boundary in the ruler.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoundaryPoint {
    /// The whole-frame address.
    pub frame: String,
    /// The leftover fraction of one frame.
    pub remainder: Fraction,
    /// The nearest whole frame; present only when `frameRounding` was requested.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nearest_frame: Option<String>,
}

/// A position's bar, beat span and exact fraction of that span.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MusicalCoordinate {
    /// The bar number.
    pub bar: u64,
    /// The beat-span number within the bar.
    pub span: u64,
    /// The fraction of that span, at least 0 and less than 1.
    pub fraction: Fraction,
}

/// The resolved range, half-open: `[firstFrame, endFrameExclusive)`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Range {
    /// The first bar.
    pub start_bar: u64,
    /// The number of bars.
    pub bar_count: u64,
    /// The first whole frame at or after the range start.
    pub first_frame: String,
    /// The first whole frame at or after the range end, not in the range.
    pub end_frame_exclusive: String,
    /// The number of frames in the range.
    pub frame_count: String,
}

/// A beat span in the ruler.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BeatSpan {
    /// The beat-span number within the bar.
    pub span: u64,
    /// Where the span starts.
    pub start: BoundaryPoint,
    /// Where the span ends.
    pub end: BoundaryPoint,
}

/// A bar in the ruler.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Bar {
    /// The bar number.
    pub bar: u64,
    /// Where the bar starts.
    pub start: BoundaryPoint,
    /// Where the bar ends.
    pub end: BoundaryPoint,
    /// The bar's beat spans.
    pub beat_spans: Vec<BeatSpan>,
}

/// One tick, held once however many divisions reach it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Position {
    /// Bar, beat span and fraction.
    pub coordinate: MusicalCoordinate,
    /// The exact point on the timeline.
    pub time: FramePosition,
    /// The exact elapsed seconds, `(frame + remainder) / sampleRate`.
    pub elapsed_seconds: Fraction,
    /// One frame when the position lies on a frame, otherwise the frame before
    /// and the frame after.
    pub frames: Vec<String>,
    /// The nearest whole frame; present only when `frameRounding` was requested.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nearest_frame: Option<String>,
    /// Every requested division that reaches the position, ascending.
    pub divisions: Vec<u64>,
}

/// A division too fine for a beat group, for that group in every bar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnavailableSpan {
    /// The division.
    pub division: u64,
    /// The beat-group number within a bar.
    pub span: u64,
    /// Always `step-shorter-than-one-frame`.
    pub reason: String,
    /// The exact length of one step, in frames.
    pub frames_per_step: Fraction,
}

/// The answer to a supported request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GridResult {
    /// The version of the request this answers.
    pub version: String,
    /// The resolved range.
    pub range: Range,
    /// The ruler: every bar of the range, always present.
    pub bars: Vec<Bar>,
    /// Every distinct tick, in ascending exact musical order.
    pub positions: Vec<Position>,
    /// The divisions too fine for a beat group.
    pub unavailable_spans: Vec<UnavailableSpan>,
}

/// One outcome document: a result or an error, told apart by `kind`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum Outcome {
    /// A `GridResult` (`kind: "grid-result"`).
    #[serde(rename = "grid-result")]
    GridResult(GridResult),
    /// A `ContractError` (`kind: "error"`).
    #[serde(rename = "error")]
    Error(ContractError),
}
