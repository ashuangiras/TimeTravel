//! The typed result: the contract's `GridResult` and its parts (C1).
//!
//! Every exact number is written as the contract specifies: frame addresses,
//! frame counts and fraction components are canonical decimal strings; only the
//! small bounded fields (bar, span, division numbers) are JSON integers. Field
//! order is the contract's, so every surface writes identical text.
//!
//! Frames count from the origin, bar 1 beat 1, which is frame 0. No component
//! of a result is negative, except the numerator of a `locate` residual (0.3),
//! and none is above `2^127 - 1`.

use serde::{Deserialize, Serialize};

use crate::error::ContractError;

/// A fraction in lowest terms with a positive denominator; `0/1` for zero.
///
/// Both parts are canonical decimal strings: base 10, no sign, no leading
/// zeros, `"0"` for zero. Read them as exact integers; for example `1/12`
/// seconds stays `1/12`, never `0.0833`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fraction {
    /// The numerator, a canonical decimal string.
    pub numerator: String,
    /// The denominator, a canonical decimal string, greater than zero.
    pub denominator: String,
}

/// A point in time: `frame + remainder` frames from the origin.
///
/// A frame is a sample frame: one time step of the audio across all its
/// channels (one sample per channel at the same instant), so a sample rate of
/// 48 kHz is 48,000 frames a second whatever the number of channels.
///
/// `frame` is the floor, the last whole frame at or before the point, and
/// `remainder` is the exact part of a frame after it. One seventh of a beat at
/// 120 quarter-note BPM and 48 kHz is frame `3428` with remainder `4/7`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FramePosition {
    /// The whole-frame address (the floor), a canonical decimal string.
    pub frame: String,
    /// The leftover fraction of one frame, at least 0 and less than 1.
    pub remainder: Fraction,
}

/// A bar or beat-span boundary in the ruler.
///
/// It is a [`FramePosition`] with, only when `frameRounding: "nearest"` was
/// requested, the nearest whole frame.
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
    /// The bar number, counting from 1; from contract 0.6 bar 0 and below are the
    /// bars before bar 1.
    pub bar: i64,
    /// The beat-span number within the bar, counting from 1: one span per
    /// entry of the request's beat grouping.
    pub span: u64,
    /// The fraction of that span, at least 0 and less than 1.
    pub fraction: Fraction,
}

/// The resolved range, half-open: `[firstFrame, endFrameExclusive)`.
///
/// `first_frame` is the first whole frame at or after the range start (its
/// ceiling) and `end_frame_exclusive` the first whole frame at or after the
/// range end, so every frame from the first up to, not including, the end is
/// in the range, and adjacent ranges meet with no gap and no overlap. At 128
/// quarter-note BPM, 4/4 and 44.1 kHz a bar is 82,687.5 frames: bar 1 is
/// frames 0 to 82,687 (end `82688`) and bar 2 starts at frame 82,688.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Range {
    /// The first bar.
    pub start_bar: i64,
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
///
/// The end of one span is the start of the next; the last span of a bar ends
/// where the next bar starts.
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
    pub bar: i64,
    /// Where the bar starts.
    pub start: BoundaryPoint,
    /// Where the bar ends.
    pub end: BoundaryPoint,
    /// The bar's beat spans, one for each entry of the beat grouping, in order.
    pub beat_spans: Vec<BeatSpan>,
}

/// One tick, held once however many divisions reach it.
///
/// A division's ticks split each beat span into equal parts, counting the
/// span's start and not its end, which belongs to the next span. A span's
/// start is a position only when at least one requested division is available
/// in that span, and then every available requested division reaches it.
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
    ///
    /// The position is never replaced by a rounded frame: a tick at frame 3,428
    /// plus 4/7 has the frames `3428` and `3429`.
    pub frames: Vec<String>,
    /// The nearest whole frame; present only when `frameRounding` was requested.
    /// An exact half goes to the later frame.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nearest_frame: Option<String>,
    /// Every requested division that reaches the position, ascending.
    pub divisions: Vec<u64>,
}

/// A division too fine for a beat group, for that group in every bar.
///
/// A division whose step in a beat group is shorter than one frame is reported
/// here, never dropped silently, and adds no positions in that group. One entry
/// per division and beat-group number applies to every bar of the range, so
/// there are at most 2,048 entries (64 divisions by 32 groups), listed by
/// division and then by span. A step of exactly one frame or more is
/// available.
///
/// From contract 0.7, in an answer to a request that has `changes`, an entry is
/// one **run** of consecutive bars (`first_bar` to `last_bar`, inclusive) in
/// which that division is unavailable in that span with that step, taken from the
/// bars the operation reports; the two members are absent otherwise, and then an
/// entry applies to every bar, as above.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnavailableSpan {
    /// The division.
    pub division: u64,
    /// The beat-group number within a bar.
    pub span: u64,
    /// The first bar of the run (0.7, requests with `changes`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_bar: Option<i64>,
    /// The last bar of the run, inclusive (0.7, requests with `changes`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_bar: Option<i64>,
    /// Always `step-shorter-than-one-frame`.
    pub reason: String,
    /// The exact length of one step, in frames.
    pub frames_per_step: Fraction,
}

/// The answer to a supported request.
///
/// The same request under the same version gives identical data through the
/// library, the command line tool and the bridge.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GridResult {
    /// The version of the request this answers.
    pub version: String,
    /// The resolved range.
    pub range: Range,
    /// The ruler: every bar of the range, always present.
    pub bars: Vec<Bar>,
    /// Every distinct tick, in ascending exact musical order, at most 200,000
    /// (more is refused with `limit-exceeded`, limit `positions`). It is empty
    /// when the request has no divisions.
    pub positions: Vec<Position>,
    /// The divisions too fine for a beat group.
    pub unavailable_spans: Vec<UnavailableSpan>,
}

/// One outcome document: a result or an error, told apart by `kind`.
///
/// The command line tool writes one of these per run and the bridge returns
/// one per call; [`crate::decode_outcome`] reads it. It covers the grid only;
/// [`AnswerOutcome`] covers every operation of contract 0.2.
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

/// The answer to a `resolve` request (contract 0.2): one entry for each
/// coordinate of the request, in the request's order, repeats kept.
///
/// Each entry has the shape and the meaning of a grid [`Position`], and
/// `divisions` is always present (`[]` when the request names none).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolveResult {
    /// The version of the request this answers.
    pub version: String,
    /// Entry `i` answers `points[i]` of the request.
    pub points: Vec<Position>,
    /// The divisions too fine for a beat group: the list a grid request with
    /// the same timeline and divisions returns.
    pub unavailable_spans: Vec<UnavailableSpan>,
}

/// One time at one target sample rate (contract 0.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RateEntry {
    /// The target rate, in Hz, as the request gave it.
    pub sample_rate: u64,
    /// The exact time at that rate: `elapsedSeconds` times the rate, as a whole
    /// frame and the part of a frame after it.
    pub time: FramePosition,
    /// One frame when the time lies on a frame, otherwise the frame before and
    /// the frame after.
    pub frames: Vec<String>,
    /// The nearest whole frame; present only when `frameRounding` was requested.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nearest_frame: Option<String>,
}

/// One point of a `reexpress` answer: its exact elapsed seconds and its time at
/// each target rate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReexpressedPoint {
    /// The point's time divided by the request's `sampleRate`, exactly.
    pub elapsed_seconds: Fraction,
    /// Entry `j` answers `sampleRates[j]`, in the request's order, repeats kept.
    pub at_rates: Vec<RateEntry>,
}

/// The answer to a `reexpress` request (contract 0.2): one entry for each point
/// of the request, in the request's order, repeats kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReexpressResult {
    /// The version of the request this answers.
    pub version: String,
    /// Entry `i` answers `points[i]` of the request.
    pub points: Vec<ReexpressedPoint>,
}

/// A signed fraction in lowest terms with a positive denominator; `0/1` for
/// zero (contract 0.3). Like [`Fraction`], both parts are canonical decimal
/// strings, and the numerator has a leading `-` when it is negative (never for
/// zero: there is no `-0`). It is the residual of a quantized time, in frames.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignedFraction {
    /// The numerator, a canonical decimal string with an optional leading `-`.
    pub numerator: String,
    /// The denominator, a canonical decimal string, greater than zero.
    pub denominator: String,
}

/// One time of a `locate` answer (contract 0.3): the point the time is at and,
/// when the request quantizes, the nearest tick and how far the time is from it.
///
/// `nearest_tick` and `residual` are present together or not at all: only when
/// the request's `divisions` is not empty **and** at least one of them is
/// available in some span. The residual is the time minus the tick's time, in
/// frames: positive when the time is after the tick, negative when before, and
/// a tie between two ticks (which goes to the later one) is always negative.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocatedTime {
    /// The time's position: the shape of a `resolve` point (the coordinate of
    /// the time, reduced; `divisions` always present).
    pub point: Position,
    /// The nearest tick, in the same shape.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nearest_tick: Option<Position>,
    /// The time minus the tick's time, in frames, exact.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub residual: Option<SignedFraction>,
}

/// The answer to a `locate` request (contract 0.3): one entry for each time of
/// the request, in the request's order, repeats kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocateResult {
    /// The version of the request this answers.
    pub version: String,
    /// Entry `i` answers `times[i]` of the request.
    pub located: Vec<LocatedTime>,
    /// The divisions too fine for a beat group: the list a grid request with
    /// the same timeline and divisions returns; empty when the request names no
    /// divisions.
    pub unavailable_spans: Vec<UnavailableSpan>,
}

/// The answer to an `offset` request (contract 0.3): one point for each item of
/// the request, in the request's order, repeats kept. It has the shape of a
/// [`ResolveResult`]: each point is a grid [`Position`], here the target.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OffsetResult {
    /// The version of the request this answers.
    pub version: String,
    /// Entry `i` answers `items[i]` of the request.
    pub points: Vec<Position>,
    /// The divisions too fine for a beat group, as for `resolve`.
    pub unavailable_spans: Vec<UnavailableSpan>,
}

/// The window a `window` or `count` result answers, as the request gave it
/// (contract 0.4): `[firstFrame, endFrameExclusive)` in whole frames.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowBounds {
    /// The first frame of the window, a canonical decimal string.
    pub first_frame: String,
    /// The first frame after the window, a canonical decimal string.
    pub end_frame_exclusive: String,
    /// `endFrameExclusive - firstFrame`, a canonical decimal string.
    pub frame_count: String,
}

/// The answer to a `window` request (contract 0.4): the grid's positions that
/// the window selects, each identical to the grid's position at the same
/// coordinate, in the grid's order.
///
/// `nearest_frame` of a position is present when the request has
/// `frameRounding: "nearest"` or `assign: "nearest-frame"`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowResult {
    /// The version of the request this answers.
    pub version: String,
    /// The window, with its frame count.
    pub window: WindowBounds,
    /// The distinct ticks of the window, in ascending exact musical order, at
    /// most 200,000 (more is refused with `limit-exceeded`, limit `positions`).
    pub positions: Vec<Position>,
    /// The requested divisions that are unavailable in a beat-span number the
    /// window touches (not the whole grid's list).
    pub unavailable_spans: Vec<UnavailableSpan>,
}

/// The answer to a `count` request (contract 0.4): the number of distinct exact
/// ticks the same `window` request would select, without building them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CountResult {
    /// The version of the request this answers.
    pub version: String,
    /// The window, with its frame count.
    pub window: WindowBounds,
    /// The number of distinct ticks, a canonical decimal string; `"0"` when no
    /// tick is selected. It has no `positions` limit.
    pub count: String,
    /// The requested divisions that are unavailable in a beat-span number the
    /// window touches, as for a [`WindowResult`].
    pub unavailable_spans: Vec<UnavailableSpan>,
}

/// One pulse of a `pulses` answer (contract 0.8): where it is, on which frames
/// it lies and its cycle index. A pulse is not a grid position, so it has no
/// `divisions`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PulsePosition {
    /// Bar, beat span and fraction.
    pub coordinate: MusicalCoordinate,
    /// The exact point on the timeline.
    pub time: FramePosition,
    /// The exact elapsed seconds, `(frame + remainder) / sampleRate`.
    pub elapsed_seconds: Fraction,
    /// One frame when the pulse lies on a frame, otherwise the frame before and
    /// the frame after.
    pub frames: Vec<String>,
    /// The nearest whole frame; present only when `frameRounding: "nearest"` or
    /// `assign: "nearest-frame"` was requested. An exact half goes to the later
    /// frame.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nearest_frame: Option<String>,
    /// The cycle index, a canonical signed decimal string: 0 at the anchor and
    /// negative before it. Distinct pulses keep distinct indices even when they
    /// round to one frame.
    pub cycle: String,
}

/// The answer to a `pulses` request (contract 0.8): the pulses of one train
/// that the window selects, in ascending exact time, at most 10,000 (more is
/// refused with `limit-exceeded`, limit `pulses`). It has no
/// `unavailableSpans`: a pulse request names no divisions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PulsesResult {
    /// The version of the request this answers.
    pub version: String,
    /// The window, with its frame count.
    pub window: WindowBounds,
    /// The pulses of the window, ascending by exact time.
    pub positions: Vec<PulsePosition>,
}

/// The answer to a `pulse-count` request (contract 0.8): the number of pulses
/// the same `pulses` request would list, without building them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PulseCountResult {
    /// The version of the request this answers.
    pub version: String,
    /// The window, with its frame count.
    pub window: WindowBounds,
    /// The number of pulses, a canonical decimal string; `"0"` when the window
    /// holds none. It has no `pulses` limit.
    pub count: String,
}

/// One instant of a `phase` answer (contract 0.4): where it is and how far
/// through its cycle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhasePoint {
    /// The instant's coordinate, reduced (for a time given as a frame or as
    /// seconds, the coordinate of that time).
    pub coordinate: MusicalCoordinate,
    /// The cycle index, a canonical signed decimal string: the floor of the
    /// instant's position in cycle units, negative before the anchor.
    pub cycle: String,
    /// The exact fraction of the cycle, at least 0 and below 1, in lowest
    /// terms. A cycle boundary is phase 0 of the later cycle; it is never 1.
    pub phase: Fraction,
}

/// The answer to a `phase` request (contract 0.4): one entry for each point of
/// the request, in the request's order, repeats kept.
///
/// The cycle summary (`cycle_frames`, `loop_cycles`, `loop_frames`) is present
/// together or not at all, and only in the contract's supported cases (the
/// unit is not `spans`; or it is `spans` and every beat span is equal; or it is
/// `spans` and the amount is a whole number of bars). Its absence does not mean
/// the cycle is irregular.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhaseResult {
    /// The version of the request this answers.
    pub version: String,
    /// The cycle length in frames, a reduced fraction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cycle_frames: Option<Fraction>,
    /// The smallest number of cycles that last a whole number of frames: the
    /// denominator of `cycle_frames`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loop_cycles: Option<String>,
    /// That many cycles in frames: the numerator of `cycle_frames`. A
    /// sample-aligned timing length; it says nothing about audible seams.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loop_frames: Option<String>,
    /// Entry `i` answers `points[i]` of the request.
    pub points: Vec<PhasePoint>,
}

/// The answer to an `unphase` request (contract 0.4): one point for each item
/// of the request, in the request's order, repeats kept. It has the shape of an
/// [`OffsetResult`] with the cycle summary of a [`PhaseResult`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnphaseResult {
    /// The version of the request this answers.
    pub version: String,
    /// The cycle length in frames, as for a [`PhaseResult`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cycle_frames: Option<Fraction>,
    /// The denominator of `cycle_frames`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loop_cycles: Option<String>,
    /// The numerator of `cycle_frames`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loop_frames: Option<String>,
    /// Entry `i` answers `items[i]` of the request: a grid [`Position`].
    pub points: Vec<Position>,
    /// The divisions too fine for a beat group, as for `offset`.
    pub unavailable_spans: Vec<UnavailableSpan>,
}

/// The answer to a `coincidence` request (contract 0.4): the period of cycles
/// that share one anchor, and the first `count` coincidence points.
///
/// `period_frames` and `period_seconds` are present together, in the
/// contract's supported cases (every cycle is in a time unit; or the beat spans
/// are all equal; or every cycle is in `spans` and the period is a whole number
/// of bars). `period_spans` is present when every cycle is in `spans`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoincidenceResult {
    /// The version of the request this answers.
    pub version: String,
    /// The period in frames, a reduced fraction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub period_frames: Option<Fraction>,
    /// The period in seconds: `period_frames` divided by the sample rate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub period_seconds: Option<Fraction>,
    /// The period in beat spans, when every cycle is in `spans`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub period_spans: Option<Fraction>,
    /// The period in bars (0.7): present only when every cycle is in `bars` and
    /// the request has `changes`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub period_bars: Option<Fraction>,
    /// The period in whole notes (0.7): present only when every cycle is in
    /// `whole-notes` and the request has `changes`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub period_whole_notes: Option<Fraction>,
    /// The anchor plus `k` periods for `k` from 0 to `count` - 1: empty when
    /// `count` is 0.
    pub points: Vec<Position>,
    /// The divisions too fine for a beat group, as for `offset`.
    pub unavailable_spans: Vec<UnavailableSpan>,
}

/// The answer to a supported request of any operation, told apart by `kind`:
/// `grid-result`, `resolve-result`, `reexpress-result`, from contract 0.3
/// `locate-result` and `offset-result`, and from 0.4 `window-result`,
/// `count-result`, `phase-result`, `unphase-result` and `coincidence-result`,
/// and from 0.8 `pulses-result` and `pulse-count-result`.
///
/// `encode_answer` of an [`Answer::Grid`] is the text `encode_result` writes
/// for that result, byte for byte.
///
/// A consumer that matches on `Answer` exhaustively must handle the 0.4
/// variants: the Rust API carries no stability promise.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum Answer {
    /// A grid result (`kind: "grid-result"`).
    #[serde(rename = "grid-result")]
    Grid(GridResult),
    /// A resolve result (`kind: "resolve-result"`).
    #[serde(rename = "resolve-result")]
    Resolve(ResolveResult),
    /// A reexpress result (`kind: "reexpress-result"`).
    #[serde(rename = "reexpress-result")]
    Reexpress(ReexpressResult),
    /// A locate result (`kind: "locate-result"`, from 0.3).
    #[serde(rename = "locate-result")]
    Locate(LocateResult),
    /// An offset result (`kind: "offset-result"`, from 0.3).
    #[serde(rename = "offset-result")]
    Offset(OffsetResult),
    /// A window result (`kind: "window-result"`, from 0.4).
    #[serde(rename = "window-result")]
    Window(WindowResult),
    /// A count result (`kind: "count-result"`, from 0.4).
    #[serde(rename = "count-result")]
    Count(CountResult),
    /// A phase result (`kind: "phase-result"`, from 0.4).
    #[serde(rename = "phase-result")]
    Phase(PhaseResult),
    /// An unphase result (`kind: "unphase-result"`, from 0.4).
    #[serde(rename = "unphase-result")]
    Unphase(UnphaseResult),
    /// A coincidence result (`kind: "coincidence-result"`, from 0.4).
    #[serde(rename = "coincidence-result")]
    Coincidence(CoincidenceResult),
    /// A pulses result (`kind: "pulses-result"`, from 0.8).
    #[serde(rename = "pulses-result")]
    Pulses(PulsesResult),
    /// A pulse-count result (`kind: "pulse-count-result"`, from 0.8).
    #[serde(rename = "pulse-count-result")]
    PulseCount(PulseCountResult),
}

impl From<GridResult> for Answer {
    fn from(result: GridResult) -> Self {
        Self::Grid(result)
    }
}

impl From<ResolveResult> for Answer {
    fn from(result: ResolveResult) -> Self {
        Self::Resolve(result)
    }
}

impl From<ReexpressResult> for Answer {
    fn from(result: ReexpressResult) -> Self {
        Self::Reexpress(result)
    }
}

impl From<LocateResult> for Answer {
    fn from(result: LocateResult) -> Self {
        Self::Locate(result)
    }
}

impl From<OffsetResult> for Answer {
    fn from(result: OffsetResult) -> Self {
        Self::Offset(result)
    }
}

impl From<WindowResult> for Answer {
    fn from(result: WindowResult) -> Self {
        Self::Window(result)
    }
}

impl From<CountResult> for Answer {
    fn from(result: CountResult) -> Self {
        Self::Count(result)
    }
}

impl From<PhaseResult> for Answer {
    fn from(result: PhaseResult) -> Self {
        Self::Phase(result)
    }
}

impl From<UnphaseResult> for Answer {
    fn from(result: UnphaseResult) -> Self {
        Self::Unphase(result)
    }
}

impl From<CoincidenceResult> for Answer {
    fn from(result: CoincidenceResult) -> Self {
        Self::Coincidence(result)
    }
}

impl From<PulsesResult> for Answer {
    fn from(result: PulsesResult) -> Self {
        Self::Pulses(result)
    }
}

impl From<PulseCountResult> for Answer {
    fn from(result: PulseCountResult) -> Self {
        Self::PulseCount(result)
    }
}

#[derive(Deserialize)]
#[serde(tag = "kind")]
enum AnswerOutcomeWire {
    #[serde(rename = "grid-result")]
    Grid(GridResult),
    #[serde(rename = "resolve-result")]
    Resolve(ResolveResult),
    #[serde(rename = "reexpress-result")]
    Reexpress(ReexpressResult),
    #[serde(rename = "locate-result")]
    Locate(LocateResult),
    #[serde(rename = "offset-result")]
    Offset(OffsetResult),
    #[serde(rename = "window-result")]
    Window(WindowResult),
    #[serde(rename = "count-result")]
    Count(CountResult),
    #[serde(rename = "phase-result")]
    Phase(PhaseResult),
    #[serde(rename = "unphase-result")]
    Unphase(UnphaseResult),
    #[serde(rename = "coincidence-result")]
    Coincidence(CoincidenceResult),
    #[serde(rename = "pulses-result")]
    Pulses(PulsesResult),
    #[serde(rename = "pulse-count-result")]
    PulseCount(PulseCountResult),
    #[serde(rename = "error")]
    Error(ContractError),
}

/// One outcome document of any operation: an [`Answer`] or an error, told apart
/// by `kind`. [`crate::decode_answer`] reads it, and, like the other readers,
/// ignores result fields it does not know.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(from = "AnswerOutcomeWire")]
// The outcome of one request is read once, and callers match on it as
// `AnswerOutcome::Answer(Answer::..)`; boxing the answer would break those
// patterns for a size gap (the 0.4 results made `Answer` 216 bytes) that changes
// no behaviour.
#[allow(clippy::large_enum_variant)]
pub enum AnswerOutcome {
    /// A result of any operation.
    Answer(Answer),
    /// A `ContractError` (`kind: "error"`).
    Error(ContractError),
}

impl From<AnswerOutcomeWire> for AnswerOutcome {
    fn from(wire: AnswerOutcomeWire) -> Self {
        match wire {
            AnswerOutcomeWire::Grid(result) => Self::Answer(Answer::Grid(result)),
            AnswerOutcomeWire::Resolve(result) => Self::Answer(Answer::Resolve(result)),
            AnswerOutcomeWire::Reexpress(result) => Self::Answer(Answer::Reexpress(result)),
            AnswerOutcomeWire::Locate(result) => Self::Answer(Answer::Locate(result)),
            AnswerOutcomeWire::Offset(result) => Self::Answer(Answer::Offset(result)),
            AnswerOutcomeWire::Window(result) => Self::Answer(Answer::Window(result)),
            AnswerOutcomeWire::Count(result) => Self::Answer(Answer::Count(result)),
            AnswerOutcomeWire::Phase(result) => Self::Answer(Answer::Phase(result)),
            AnswerOutcomeWire::Unphase(result) => Self::Answer(Answer::Unphase(result)),
            AnswerOutcomeWire::Coincidence(result) => Self::Answer(Answer::Coincidence(result)),
            AnswerOutcomeWire::Pulses(result) => Self::Answer(Answer::Pulses(result)),
            AnswerOutcomeWire::PulseCount(result) => Self::Answer(Answer::PulseCount(result)),
            AnswerOutcomeWire::Error(error) => Self::Error(error),
        }
    }
}
