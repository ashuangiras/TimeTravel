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
//!   the command line tool and the bridge did in contract 0.1. It answers the
//!   grid only.
//! * [`api::answer`] answers a request already read by [`decode_request`].
//!
//! Contract 0.2 adds two operations beside the grid, `resolve` (coordinates to
//! exact times) and `reexpress` (times at other sample rates), and a request
//! that names its `operation`:
//!
//! * [`api::answer_any_encoded`] answers the bytes of one JSON request of any
//!   operation and returns a [`timetravel_contract::Answer`]: a grid, a resolve
//!   or a reexpress result. It is the entry the command line tool and the
//!   bridge call. A 0.1 request gets exactly the answer [`api::answer_encoded`]
//!   gives.
//! * [`api::answer_resolve_typed`] and [`api::answer_reexpress_typed`] answer a
//!   [`api::TypedResolveRequest`] and a [`api::TypedReexpressRequest`], with
//!   coordinates ([`api::TypedCoordinate`]) and points ([`api::TypedPoint`])
//!   in bounded types; [`api::answer_any`], [`api::answer_resolve`] and
//!   [`api::answer_reexpress`] answer a request already decoded by
//!   [`decode_any_request`].
//!
//! All of them share the semantic validation: the version, each field's value
//! in the fixed order (the timeline fields first, then the operation's own),
//! the derived values and the result size. The JSON path also
//! runs the decoder's input checks, which a typed request cannot fail: size, an
//! empty input, UTF-8, JSON syntax and nesting, repeated keys, the root object,
//! unknown and missing fields, JSON types, and integer spelling. Each returns
//! one result or one [`ContractError`]: the first problem found, never a
//! partial result (a request with `points` is answered for every point or not
//! at all). A `ContractError` implements neither `Display` nor
//! `std::error::Error`; it is a value to match on, by its `code`, with a
//! plain-language `message` to show. The meaning of every field, error and
//! limit is the wire contract's: `docs/wire-reference.md` in the repository,
//! beside the integration guide `docs/api.md`.
//!
//! Contract 0.3 adds two more operations, both from version `"0.3"` only:
//! `locate` (times to coordinates, with optional quantization to the nearest
//! tick of the requested divisions and its exact residual) and `offset` (a
//! coordinate plus a signed duration in frames, seconds, whole notes, bars or
//! spans). [`api::answer_any_encoded`] answers them too, and
//! [`api::answer_locate_typed`] and [`api::answer_offset_typed`] answer a
//! [`api::TypedLocateRequest`] and a [`api::TypedOffsetRequest`] built in Rust;
//! [`api::answer_locate`] and [`api::answer_offset`] answer a request already
//! decoded. [`timetravel_contract::Answer`] gains the variants `Locate` and
//! `Offset`, which breaks an exhaustive `match` on it in a consumer; the grid
//! entries ([`api::answer_typed`], [`api::answer_encoded`], [`api::answer`])
//! stay grid-only and unchanged. The operations never round a musical
//! position: a tick is the nearest by exact distance (the later one on a tie),
//! a quantization is found without building a pattern, and only a required
//! reduced output beyond `2^127 - 1` is refused.
//!
//! Contract 0.4 adds five more operations, all from version `"0.4"` only:
//! `window` (the grid's ticks inside a half-open range of whole frames, assigned
//! by exact time or by nearest frame and restricted to the timeline), `count`
//! (how many ticks such a range holds, without building them), `phase` (the cycle
//! index and exact phase of an instant), `unphase` (the exact inverse) and
//! `coincidence` (where cycles that share an anchor meet, and their period).
//! [`api::answer_window_typed`], [`api::answer_count_typed`],
//! [`api::answer_phase_typed`], [`api::answer_unphase_typed`] and
//! [`api::answer_coincidence_typed`] answer the typed requests, and
//! [`api::answer_window`], [`api::answer_count`], [`api::answer_phase`],
//! [`api::answer_unphase`] and [`api::answer_coincidence`] a request already
//! decoded; [`api::answer_any_encoded`] answers them all. [`timetravel_contract::Answer`]
//! gains five more variants. The typed entries have no JSON, no byte cap and no
//! encoded size, which makes them the path for a scheduler that prepares windows
//! ahead of playback. A window is bounded by its own ticks (at most 200,000, decided
//! from a count before any position is built), never by the bar around it, and
//! `count` answers above that cap.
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
//!     changes: Vec::new(),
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
//! The messages are contract versions 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7 and 0.8 and follow the
//! contract's versioning rules: a request names one exact version, and a later
//! minor version may add fields to results and errors, which a caller ignores. A
//! 0.1 request is answered exactly as before; 0.2 adds the `operation` field and
//! the operations `resolve` and `reexpress`, 0.3 adds `locate` and `offset`, 0.4
//! adds `window`, `count`, `phase`, `unphase` and `coincidence`, 0.5 adds no
//! operation but reads a tempo written as a ratio such as `400/3` (the same text
//! at 0.4 or earlier is the old `tempo-text` error), 0.6 reads positions before
//! bar 1 (bars 0 down to -999, negative frames and times; a typed request takes
//! `i64` bars and `i128` frames) while a request that names 0.1 to 0.5 refuses
//! them as before, 0.7 reads `changes`, a list of tempo and meter changes at bar
//! lines (a typed request takes `changes: Vec<TypedChange>`; the member is an
//! unknown field at 0.1 to 0.6), 0.8 adds `pulses` (the pulses of a train of
//! equal steps in a unit, in a half-open range of frames, at most 10,000) and
//! `pulse-count` (how many there are, without building them): a typed request is
//! [`api::TypedPulsesRequest`] or [`api::TypedPulseCountRequest`], answered by
//! [`api::answer_pulses_typed`] and [`api::answer_pulse_count_typed`] (an
//! exhaustive `match` on [`timetravel_contract::Answer`] gains two arms), and
//! a request with an identified supported version gets its errors in that
//! version. A 0.2 request that names `locate` or `offset` keeps its 0.2 error,
//! and a 0.3 request that names one of the 0.4 operations keeps its 0.3 error.
//! Until contract version 1.0 a new version may
//! also break compatibility. The crates themselves are
//! at 0.1.0 and unpublished (`publish = false`), and make no stability promise
//! for the Rust API: names, types and signatures may change from one commit to
//! the next. They declare Rust 1.93 as their minimum and are verified with Rust
//! 1.93.1.
//!
//! # Internal items
//!
//! These are public so that the workspace's own tests, measurements and tools
//! can reach them. They are not part of the consumer API and may change
//! without notice: the modules [`coincidence`], [`coprime`], [`count`], [`cycle`],
//! [`input`], [`layout`], [`operations`], [`range`], [`timing`] and
//! [`window`]; everything in
//! [`timeline`] and [`generator`] other than [`timeline::CountedNote`] and
//! [`generator::FrameRounding`];
//! [`api::ValidatedRequest`], [`api::answer_with`] and [`api::map_exact_error`];
//! and the crate feature `force-wide`, a test and measurement switch that no
//! shipped build enables.
//!
//! # Design
//!
//! Exact arithmetic, the timeline, the range resolver, the grid generator and
//! the 0.2, 0.3 and 0.4 operations take plain values and know nothing of the wire
//! contract; `api` is the one place that maps between the contract's vocabulary
//! and the engine's (ADR-002). A `resolve` or `reexpress` time is kept as a
//! whole frame and a remainder (`timetravel_exact::SplitTime`), never as one fraction, so
//! a point whose reduced outputs fit is answered even when one fraction for its
//! time would not fit (contract 0.2, decision D4); the intermediates of
//! `locate`, quantization, `offset`, `phase`, `unphase` and `coincidence` are
//! `timetravel_exact::Num` values that are never refused for their size (contract 0.3,
//! decision C1), and the ticks of a window are counted by reduced denominators
//! (a Moebius sum, [`count`]) and enumerated only inside the window ([`window`]).
//! Every operation that can
//! fail returns an error value; nothing in this crate panics on input, wraps on
//! overflow or uses floating point (NFR1.1, NFR1.2, NFR10.8).
//!
//! [`GridResult`]: timetravel_contract::GridResult
//! [`ContractError`]: timetravel_contract::ContractError
//! [`ErrorCode`]: timetravel_contract::ErrorCode
//! [`decode_request`]: timetravel_contract::decode_request
//! [`decode_any_request`]: timetravel_contract::decode_any_request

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
pub mod coincidence;
pub mod coprime;
pub mod count;
pub mod cycle;
pub mod generator;
pub mod input;
pub mod layout;
pub mod operations;
mod pulse;
pub mod range;
mod runs;
pub mod timeline;
pub mod timing;
pub mod window;
