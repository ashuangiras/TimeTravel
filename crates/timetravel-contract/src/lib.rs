//! The shared TimeTravel contract, its limits and the one decoder.
//!
//! This crate owns the messages (request, result, error) of contract versions
//! 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7 and 0.8, the documented limits, the error wording (BR6.1) and the
//! **one** shared decoder that the command line tool and the browser bridge both
//! use, so they cannot diverge (C1). It is the only crate that reads or writes
//! JSON (NFR10.16). It knows nothing of musical arithmetic: the engine depends
//! on this crate, never the reverse.
//!
//! Errors are values. Nothing here panics on input, and no operation on input
//! text can overflow or index out of bounds (NFR10.8).
//!
//! # What a caller uses
//!
//! To answer a request, use the engine crate (`timetravel-engine`); its entry
//! points take or return these types, which it does not re-export.
//!
//! * The grid result: [`GridResult`] and its parts [`Range`], [`Bar`],
//!   [`BeatSpan`], [`BoundaryPoint`], [`Position`], [`MusicalCoordinate`],
//!   [`FramePosition`], [`Fraction`] and [`UnavailableSpan`].
//! * From 0.2, the other results: [`ResolveResult`] (its entries are grid
//!   [`Position`]s) and [`ReexpressResult`] with [`ReexpressedPoint`] and
//!   [`RateEntry`]; from 0.3 [`LocateResult`] (with [`LocatedTime`] and the
//!   signed [`SignedFraction`] residual) and [`OffsetResult`], all five as an
//!   [`Answer`]; from 0.4 the results [`WindowResult`] (with [`WindowBounds`]),
//!   [`CountResult`], [`PhaseResult`] (with [`PhasePoint`]), [`UnphaseResult`]
//!   and [`CoincidenceResult`]; from 0.8 [`PulsesResult`] (with
//!   [`PulsePosition`]) and [`PulseCountResult`].
//! * The error: [`ContractError`], whose fields are those of [`ErrorBody`],
//!   with [`ErrorCode`] and [`Limit`].
//! * Text: [`Outcome`], [`encode_result`], [`encode_error`],
//!   [`encode_outcome`], [`decode_outcome`] and [`OutcomeError`] for grid
//!   outcome documents; [`encode_answer`], [`encode_answer_outcome`],
//!   [`decode_answer`] and [`AnswerOutcome`] for the outcome of any operation.
//!   For requests, [`decode_request`] and [`encode_request`] with the decoded
//!   grid request [`GridRequest`], [`Tempo`], [`Meter`], [`WholeNumber`] and
//!   [`ContractVersion`]; from 0.2, [`decode_any_request`] with [`AnyRequest`],
//!   [`Operation`], [`ResolveRequest`], [`ReexpressRequest`] and the exact
//!   inputs [`CoordinateInput`], [`FractionInput`], [`ReexpressPoint`] and
//!   [`ExactText`]; and from 0.3 [`LocateRequest`] with [`TimeInput`], and
//!   [`OffsetRequest`] with [`OffsetItem`], [`DurationInput`],
//!   [`DurationUnit`], [`SignedFractionInput`] and [`SignedExactText`]; and
//!   from 0.4 [`WindowRequest`] and [`CountRequest`] with [`WindowSpec`] and
//!   [`Assign`], [`PhaseRequest`], [`UnphaseRequest`] with [`UnphaseItem`], and
//!   [`CoincidenceRequest`], with the shared inputs [`InstantInput`] and
//!   [`CycleLengthInput`].
//! * Versions and limits: [`CURRENT_VERSION`], [`LATEST_VERSION`],
//!   [`SUPPORTED_VERSIONS`], [`is_major_minor`] and the constants of [`limits`].
//!
//! Frame addresses, frame counts and fraction components in a result are
//! canonical decimal strings: base 10, no leading zeros, `"0"` for zero, never
//! a floating-point value. Before 0.6 none of them has a sign except the
//! residual of a `locate` result (a [`SignedFraction`] whose numerator may start
//! with `-`) and the cycle index of a `phase` result. From 0.6 a position may lie before bar 1 (frame 0), so a frame,
//! the numerator of `elapsedSeconds` and a range bound may start with `-` too
//! (canonical text: no `-0`, no `+`, no leading zero), and a bar is an `i64` that
//! may be 0 or negative, down to bar -999 ([`limits::PRE_ROLL_BARS`]). Read the
//! strings as exact integers. Span and division numbers are `u64`. The
//! meaning of every field, error and limit is the wire contract's:
//! `docs/wire-reference.md` in the repository.
//!
//! # Compatibility
//!
//! The messages are contract versions 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7 and 0.8, and a request
//! names one exact version. Request fields are strict: a field the version does
//! not define is refused. A 0.1 request is a grid request and is answered
//! exactly as in 0.1, and `operation` is an unknown field in it. A 0.2 request
//! may name its operation (`grid`, `resolve` or `reexpress`; `grid` when
//! omitted), and a 0.2 grid request is a 0.1 request with the new version. A
//! 0.3 request may also name `locate` or `offset`, which exist from 0.3 only: a
//! 0.2 request that names one is refused with the 0.2 error, and a 0.3 `grid`,
//! `resolve` or `reexpress` request is the 0.2 request with the version
//! `"0.3"`. A 0.4 request may also name `phase`, `unphase`, `coincidence`,
//! `window` or `count`, which exist from 0.4 only: a 0.3 request that names one
//! keeps the 0.3 error, and a 0.4 request of an older operation is the 0.3
//! request with the version `"0.4"`. A 0.5 request is a 0.4 request with the
//! version `"0.5"`, except that its tempo text may also be a ratio such as
//! `400/3` ([`ContractVersion::tempo_forms`]); the same text at 0.4 or earlier is
//! refused as it always was. A 0.6 request is a 0.5 request that may also name
//! positions before bar 1 ([`ContractVersion::position_domain`]); a request that
//! names 0.1 to 0.5 refuses a bar below 1, a signed frame and a time before bar 1
//! as it always did. A 0.7 request is a 0.6 request that may also carry `changes`,
//! a list of tempo and meter changes at bar lines
//! ([`ContractVersion::timeline_changes`]); the member is an unknown field at 0.1
//! to 0.6. A 0.8 request is a 0.7 request that may also name `pulses` or
//! `pulse-count`, which exist from 0.8 only: a 0.2 to 0.7 request that names one
//! keeps that version's own `allowed-value` error, and at 0.1 `operation` is an
//! unknown field. An error carries the request's version
//! once the decoder has identified a supported one, and `0.1` before that
//! ([`CURRENT_VERSION`]). Result and error documents are open: a later minor
//! version may add fields, and a caller ignores the ones it does not know, as
//! [`decode_outcome`] and [`decode_answer`] do. Until contract version 1.0 a new
//! version may also break compatibility. The crate itself is at 0.1.0 and
//! unpublished, with no stability promise for its Rust API: adding an operation
//! adds a variant to [`Answer`] and [`AnyRequest`].
//!
//! # Internal items
//!
//! The [`fixtures`] module and the recorded-response lookup ([`RecordedSet`],
//! [`RecordedExample`], [`RecordedSetError`] and [`RecordedSetErrorKind`]) are
//! public for TimeTravel's own tests and for the viewer's recorded mode. The
//! constructor functions of `ContractError`, such as
//! `ContractError::version_format` and `ContractError::engine_failure`, are
//! public because TimeTravel builds its own errors with them. None of these is
//! part of the consumer API, and they may change without notice.
//!
//! # Example
//!
//! ```
//! use timetravel_contract::{ErrorCode, Outcome, decode_outcome};
//!
//! // The document the command line tool writes on standard error, and the
//! // bridge returns, for a tempo of `abc` (`fixtures/raw/invalid-tempo-text-abc.json`).
//! let text = r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"tempo.value","rule":"tempo-text","message":"Tempo must be written as digits with an optional decimal point and digits, such as 120 or 133.3."}"#;
//! match decode_outcome(text) {
//!     Ok(Outcome::GridResult(_)) => panic!("this document is an error"),
//!     Ok(Outcome::Error(error)) => {
//!         assert_eq!(error.code, ErrorCode::InvalidField);
//!         assert_eq!(error.field.as_deref(), Some("tempo.value"));
//!         assert_eq!(error.rule.as_deref(), Some("tempo-text"));
//!     }
//!     Err(problem) => panic!("not an outcome document: {}", problem.0),
//! }
//! ```

#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::float_arithmetic,
    clippy::float_cmp
)]

mod decode;
mod encode;
mod error;
mod messages;
mod number;
mod recorded;
mod request;
mod result;
mod scan;
mod version;

pub mod fixtures;
pub mod limits;

pub use decode::{decode_any_request, decode_request};
pub use encode::{
    OutcomeError, decode_answer, decode_outcome, encode_answer, encode_answer_outcome,
    encode_error, encode_outcome, encode_request, encode_result,
};
pub use error::{ContractError, ErrorBody, ErrorCode, Limit};
pub use number::WholeNumber;
pub use recorded::{RecordedExample, RecordedSet, RecordedSetError, RecordedSetErrorKind};
pub use request::{
    AnyRequest, Assign, CoincidenceRequest, CoordinateInput, CountRequest, CycleLengthInput,
    DurationInput, DurationUnit, ExactText, FractionInput, GridRequest, InstantInput,
    LocateRequest, Meter, OffsetItem, OffsetRequest, Operation, PhaseRequest, PulseCountRequest,
    PulsesRequest, ReexpressPoint, ReexpressRequest, ResolveRequest, SignedExactText,
    SignedFractionInput, Tempo, TimeInput, TimelineChange, UnphaseItem, UnphaseRequest,
    WindowRequest, WindowSpec,
};
pub use result::{
    Answer, AnswerOutcome, Bar, BeatSpan, BoundaryPoint, CoincidenceResult, CountResult, Fraction,
    FramePosition, GridResult, LocateResult, LocatedTime, MusicalCoordinate, OffsetResult, Outcome,
    PhasePoint, PhaseResult, Position, PulseCountResult, PulsePosition, PulsesResult, Range,
    RateEntry, ReexpressResult, ReexpressedPoint, ResolveResult, SignedFraction, UnavailableSpan,
    UnphaseResult, WindowBounds, WindowResult,
};
pub use version::{
    CURRENT_VERSION, ContractVersion, LATEST_VERSION, PositionDomain, SUPPORTED_VERSIONS,
    TempoForms, is_major_minor,
};
