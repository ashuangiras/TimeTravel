//! The exact TimeTravel grid engine and its `EngineApi`.
//!
//! Given a tempo, a meter, a sample rate and a range of bars, the engine
//! answers which sample frames the bars, the beat spans and the subdivision
//! ticks fall on, keeping every position as an exact fraction. It is the
//! library behind the `timetravel` command line tool and the WebAssembly
//! bridge, and the three give the same answer to the same request.
//!
//! A sample frame is one time step of the audio across all its channels (one
//! sample per channel at the same instant), so a sample rate of 48 kHz is
//! 48,000 frames a second whatever the number of channels.
//!
//! # Using the engine
//!
//! A Rust program depends on this crate and on `timetravel-contract`: this
//! crate takes the request, and the contract crate names the result and the
//! error ([`GridResult`], [`ContractError`], [`ErrorCode`]), which this crate
//! does not re-export. The entry points are in [`api`]:
//!
//! * [`api::answer_typed`] answers an [`api::TypedGridRequest`] built in Rust:
//!   the tempo as exact decimal text, whole numbers as `u64`, and the counted
//!   note ([`timeline::CountedNote`]) and the frame rounding
//!   ([`generator::FrameRounding`]) as enumerations. This is the main path.
//! * [`api::answer_encoded`] answers the bytes of one JSON request, exactly as
//!   the command line tool and the bridge do.
//! * [`api::answer`] answers a request already read by [`decode_request`].
//!
//! The three share the semantic validation: the version, each field's value in
//! the fixed order, the derived values and the result size. The JSON path also
//! runs the decoder's input checks, which a typed request cannot fail: size, an
//! empty input, UTF-8, JSON syntax and nesting, repeated keys, the root object,
//! unknown and missing fields, JSON types, and integer spelling. Each returns
//! one [`GridResult`] or one [`ContractError`]: the first problem found, never
//! a partial result. A `ContractError` implements neither `Display` nor
//! `std::error::Error`; it is a value to match on, by its `code`, with a
//! plain-language `message` to show. The meaning of every field, error and
//! limit is the wire contract's: `docs/wire-reference.md` in the repository,
//! beside the integration guide `docs/api.md`.
//!
//! # Example
//!
//! ```
//! use timetravel_engine::api::{TypedGridRequest, TypedMeter, TypedTempo, answer_typed};
//! use timetravel_engine::generator::FrameRounding;
//! use timetravel_engine::timeline::CountedNote;
//!
//! // One bar of 4/4 at 120 quarter-note BPM and 48 kHz, divisions 5 and 6
//! // (`fixtures/grid/one-bar-divisions-5-6.json`).
//! let request = TypedGridRequest {
//!     version: "0.1".to_owned(),
//!     tempo: TypedTempo {
//!         value: "120".to_owned(),
//!         note: CountedNote::Quarter,
//!         dotted: false,
//!     },
//!     meter: TypedMeter {
//!         numerator: 4,
//!         denominator: 4,
//!     },
//!     beat_grouping: vec![1, 1, 1, 1],
//!     sample_rate: 48_000,
//!     start_bar: 1,
//!     bar_count: 1,
//!     divisions: vec![5, 6],
//!     frame_rounding: FrameRounding::Off,
//! };
//! let result = match answer_typed(&request) {
//!     Ok(result) => result,
//!     Err(error) => panic!("{}: {}", error.code.as_str(), error.message),
//! };
//!
//! // The half-open range [0, 96000): 96,000 frames.
//! assert_eq!(result.range.first_frame, "0");
//! assert_eq!(result.range.end_frame_exclusive, "96000");
//! assert_eq!(result.range.frame_count, "96000");
//!
//! // Forty ticks in ascending order. After the shared tick at frame 0 come the
//! // first 1/6 tick at frame 4,000 and the first 1/5 tick at frame 4,800.
//! assert_eq!(result.positions.len(), 40);
//! assert_eq!(result.positions[0].divisions, [5, 6]);
//! assert_eq!(result.positions[1].time.frame, "4000");
//! assert_eq!(result.positions[1].divisions, [6]);
//! assert_eq!(result.positions[2].time.frame, "4800");
//! assert_eq!(result.positions[2].divisions, [5]);
//! ```
//!
//! # Compatibility
//!
//! The messages are contract version 0.1 and follow the contract's versioning
//! rules: a request names one exact version, and a later minor version may add
//! fields to results and errors, which a caller ignores. Until contract version
//! 1.0 a new version may also break compatibility. The crates themselves are
//! at 0.1.0 and unpublished (`publish = false`), and make no stability promise
//! for the Rust API: names, types and signatures may change from one commit to
//! the next. They declare Rust 1.93 as their minimum and are verified with Rust
//! 1.93.1.
//!
//! # Internal items
//!
//! These are public so that the workspace's own tests, measurements and tools
//! can reach them. They are not part of the consumer API and may change
//! without notice: the modules [`exact`], [`input`] and [`range`]; everything
//! in [`timeline`] and [`generator`] other than [`timeline::CountedNote`] and
//! [`generator::FrameRounding`]; [`api::ValidatedRequest`],
//! [`api::answer_with`] and [`api::map_exact_error`]; and the crate feature
//! `force-wide`, a test and measurement switch that no shipped build enables.
//!
//! # Design
//!
//! Exact arithmetic, the timeline, the range resolver and the grid generator
//! take plain values and know nothing of the wire contract; `api` is the one
//! place that maps between the contract's vocabulary and the engine's
//! (ADR-002). Every operation that can fail returns an error value; nothing in
//! this crate panics on input, wraps on overflow or uses floating point
//! (NFR1.1, NFR1.2, NFR10.8).
//!
//! [`GridResult`]: timetravel_contract::GridResult
//! [`ContractError`]: timetravel_contract::ContractError
//! [`ErrorCode`]: timetravel_contract::ErrorCode
//! [`decode_request`]: timetravel_contract::decode_request

#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::float_arithmetic,
    clippy::float_cmp
)]
// Input-dependent arithmetic is checked (NFR8.2, NFR10.3). Unit tests inside
// `src` are exempt; the integration tests under `tests/` are separate crates and
// are not subject to this attribute.
#![cfg_attr(not(test), deny(clippy::arithmetic_side_effects))]

pub mod api;
pub mod exact;
pub mod generator;
pub mod input;
pub mod range;
pub mod timeline;
