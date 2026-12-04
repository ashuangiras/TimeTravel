//! The documented input limits of contract version 0.1, in one place
//! (`contract-summary.md`, "Limits, in one place").
//!
//! A value at a limit is accepted and the first value beyond it is refused.
//! A refusal is `limit-exceeded` naming the limit (`limit.name`, in brackets
//! below), except for [`EXACT_INTEGER_MAGNITUDE`], which is
//! `unrepresentable-value`.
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
/// Beyond it is `unrepresentable-value`; no request within the other limits
/// reaches it.
pub const EXACT_INTEGER_MAGNITUDE: &str = "170141183460469231731687303715884105727";
