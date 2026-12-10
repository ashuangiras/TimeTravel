//! The documented input limits of contract versions 0.1 to 0.8, in one place
//! (`contract-summary.md`, "Limits, in one place").
//!
//! A value at a limit is accepted and the first value beyond it is refused.
//! A refusal is `limit-exceeded` naming the limit (`limit.name`, in brackets
//! below), except for [`EXACT_INTEGER_MAGNITUDE`], which is
//! `unrepresentable-value`. [`POINTS_PER_REQUEST`], [`BAR_NUMBER`] and
//! [`SAMPLE_RATES_PER_REQUEST`] exist from contract 0.2, [`CYCLES_PER_REQUEST`]
//! and [`COINCIDENCE_COUNT`] from 0.4, [`TEMPO_NUMERATOR_DIGITS`] and
//! [`TEMPO_DENOMINATOR_DIGITS`] from 0.5, [`PRE_ROLL_BARS`] from 0.6,
//! [`CHANGES_PER_REQUEST`] and [`UNAVAILABLE_ENTRIES`] from 0.7, [`PULSES`] from
//! 0.8; the others are
//! 0.1's. From 0.4
//! [`POSITIONS`] also bounds the positions of a `window`, and
//! [`POINTS_PER_REQUEST`] also counts the `points` of `phase` and the `items`
//! of `unphase`.
//!
//! Where they apply: [`REQUEST_BYTES`] and [`JSON_NESTING_DEPTH`] bound every
//! **encoded** (JSON) request, whichever way it arrives: the command line tool,
//! the bridge and the library's encoded path
//! (`timetravel_engine::api::answer_encoded` and [`crate::decode_request`]),
//! which share the one decoder. They never apply to a typed Rust request,
//! which has no encoded form. Every other limit applies to every request,
//! typed or encoded.

/// The encoded request, in UTF-8 bytes (`request-bytes`). Every encoded
/// request: the command line tool, the bridge and the shared decoder (so the
/// library's encoded path too); never a typed request.
pub const REQUEST_BYTES: usize = 1_048_576;
/// How deeply JSON objects and arrays may be nested in the encoded request
/// (`json-nesting-depth`). Every encoded request, as [`REQUEST_BYTES`]; never a
/// typed request.
///
/// Depth is the number of objects and arrays open at the same time. The root
/// value, the request's own top-level object, is depth 1; each object or array
/// inside another adds 1; strings, numbers, `true`, `false` and `null` add no
/// level. A document may nest at most 64 levels; the first level beyond, 65, is
/// refused as `limit-exceeded` (`json-nesting-depth`). A request is a shallow
/// document (its deepest legitimate value is at depth 3), so the cap only
/// stops hostile input.
pub const JSON_NESTING_DEPTH: usize = 64;
/// Digits before the decimal point in the tempo text, counted as supplied
/// (`tempo-whole-digits`).
pub const TEMPO_WHOLE_DIGITS: usize = 6;
/// Digits after the decimal point in the tempo text, counted as supplied
/// (`tempo-decimal-digits`).
pub const TEMPO_DECIMAL_DIGITS: usize = 6;
/// From contract 0.5: digits before the slash of a ratio tempo (`400/3`),
/// counted as supplied, leading zeros included (`tempo-numerator-digits`). The
/// largest decimal tempo, `999999.999999`, is `999999999999/1000000`.
pub const TEMPO_NUMERATOR_DIGITS: usize = 12;
/// From contract 0.5: digits after the slash of a ratio tempo, counted as
/// supplied, leading zeros included (`tempo-denominator-digits`). The smallest
/// decimal tempo, `0.000001`, is `1/1000000`.
pub const TEMPO_DENOMINATOR_DIGITS: usize = 7;
/// The sample rate in Hz (`sample-rate`).
pub const SAMPLE_RATE: u64 = 1_000_000;
/// The start bar (`start-bar`).
pub const START_BAR: u64 = 1_000_000;
/// The number of bars (`bar-count`).
pub const BAR_COUNT: u64 = 10_000;
/// One division number (`division`).
pub const DIVISION: u64 = 1_000_000;
/// Divisions supplied, before duplicates are removed (`divisions-per-request`).
pub const DIVISIONS_PER_REQUEST: usize = 64;
/// The length of `positions` after exact deduplication, span starts included
/// (`positions`). It is checked before any position is built, and the error
/// carries a suggestion.
pub const POSITIONS: usize = 200_000;
/// The largest magnitude of a normalized exact integer component, `2^127 - 1`,
/// as the decimal text the contract uses for it (`exact-integer-magnitude`).
/// Beyond it is `unrepresentable-value`; no grid request within the other
/// limits reaches it. From contract 0.2 a `resolve` or `reexpress` request can:
/// an exact integer it writes above this magnitude, or a point whose reduced
/// output needs one, is refused with the component or point named.
pub const EXACT_INTEGER_MAGNITUDE: &str = "170141183460469231731687303715884105727";
/// From contract 0.2: the entries of `points` in a `resolve` or `reexpress`
/// request, counted as supplied and before the entries are read
/// (`points-per-request`).
pub const POINTS_PER_REQUEST: usize = 10_000;
/// From contract 0.2: the bar of a coordinate in a request (`bar-number`). It
/// is the first bar past the largest grid range (start bar 1,000,000 and
/// 10,000 bars), so a coordinate can name the end of that range.
pub const BAR_NUMBER: u64 = 1_010_000;
/// From contract 0.6: the bars a position may lie before bar 1 (`pre-roll-bars`).
/// The lowest bar is 1 - 999 = -999 (bar 0 is the first bar before bar 1), the
/// lowest time is 1,000 bars before frame 0, and the start of the first bar a
/// request may name is the lowest start a window may have.
pub const PRE_ROLL_BARS: u64 = 1_000;
/// From contract 0.2: the entries of `sampleRates` in a `reexpress` request,
/// counted as supplied and before the entries are read
/// (`sample-rates-per-request`). Each target rate is also bounded by
/// [`SAMPLE_RATE`].
pub const SAMPLE_RATES_PER_REQUEST: usize = 8;
/// From contract 0.4: the entries of `cycleLengths` in a `coincidence`
/// request, counted as supplied and before the entries are read
/// (`cycles-per-request`). An empty list is `allowed-range`, not this limit.
pub const CYCLES_PER_REQUEST: usize = 16;
/// From contract 0.4: the `count` of a `coincidence` request, the number of
/// coincidence points to list (`coincidence-count`). `0` is allowed and lists
/// no point; a count below `0` is `allowed-range`.
pub const COINCIDENCE_COUNT: usize = 1_000;
/// From contract 0.7: the entries of `changes` in a request, counted as
/// supplied and before any entry is read (`changes-per-request`). An empty list
/// is accepted. Each entry's `at.bar` is also bounded by [`BAR_NUMBER`].
pub const CHANGES_PER_REQUEST: usize = 256;
/// From contract 0.7: the entries of the `unavailableSpans` list of one answer,
/// counted after equal runs of bars are merged (`unavailable-entries`). It is a
/// computed bound on a derived list, so its error names no field. Only a
/// request with `changes` can reach it: without them a list has at most 2,048
/// entries. It is the last refusal decided before an answer is returned.
pub const UNAVAILABLE_ENTRIES: usize = 10_000;
/// From contract 0.8: the positions of one `pulses` answer, decided from the
/// count before any pulse is built (`pulses`). The error names no field and
/// carries a suggestion; `pulse-count` has no such limit.
pub const PULSES: usize = 10_000;
