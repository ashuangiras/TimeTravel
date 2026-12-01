//! The documented input limits of contract version 0.1, in one place
//! (`contract-summary.md`, "Limits, in one place").
//!
//! A value at a limit is accepted and the first value beyond it is refused.

/// The encoded request, in UTF-8 bytes (command line and bridge only).
pub const REQUEST_BYTES: usize = 1_048_576;
/// How deeply JSON objects and arrays may be nested in the encoded request
/// (command line and bridge, and the shared decoder).
///
/// Depth is the number of objects and arrays open at the same time. The root
/// value, the request's own top-level object, is depth 1; each object or array
/// inside another adds 1; strings, numbers, `true`, `false` and `null` add no
/// level. A document may nest at most 64 levels; the first level beyond, 65, is
/// refused as `limit-exceeded` (`json-nesting-depth`). A request is a shallow
/// document (its deepest legitimate value is at depth 3), so the cap only
/// stops hostile input.
pub const JSON_NESTING_DEPTH: usize = 64;
/// Digits before the decimal point in the tempo text, counted as supplied.
pub const TEMPO_WHOLE_DIGITS: usize = 6;
/// Digits after the decimal point in the tempo text, counted as supplied.
pub const TEMPO_DECIMAL_DIGITS: usize = 6;
/// The sample rate in Hz.
pub const SAMPLE_RATE: u64 = 1_000_000;
/// The start bar.
pub const START_BAR: u64 = 1_000_000;
/// The number of bars.
pub const BAR_COUNT: u64 = 10_000;
/// One division number.
pub const DIVISION: u64 = 1_000_000;
/// Divisions supplied, before duplicates are removed.
pub const DIVISIONS_PER_REQUEST: usize = 64;
/// The length of `positions` after exact deduplication, span starts included.
pub const POSITIONS: usize = 200_000;
/// The largest magnitude of a normalized exact integer component, `2^127 - 1`,
/// as the decimal text the contract uses for it.
pub const EXACT_INTEGER_MAGNITUDE: &str = "170141183460469231731687303715884105727";
