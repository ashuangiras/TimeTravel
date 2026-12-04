//! The shared TimeTravel grid contract, its limits and the one decoder.
//!
//! This crate owns the messages (request, result, error) of contract version
//! 0.1, the documented limits, the error wording (BR6.1) and the **one** shared
//! decoder that the command line tool and the browser bridge both use, so they
//! cannot diverge (C1). It is the only crate that reads or writes JSON
//! (NFR10.16). It knows nothing of musical arithmetic: the engine depends on
//! this crate, never the reverse.
//!
//! Errors are values. Nothing here panics on input, and no operation on input
//! text can overflow or index out of bounds (NFR10.8).
//!
//! # What a caller uses
//!
//! To answer a request, use the engine crate (`timetravel-engine`); its entry
//! points take or return these types, which it does not re-export.
//!
//! * The result: [`GridResult`] and its parts [`Range`], [`Bar`], [`BeatSpan`],
//!   [`BoundaryPoint`], [`Position`], [`MusicalCoordinate`], [`FramePosition`],
//!   [`Fraction`] and [`UnavailableSpan`].
//! * The error: [`ContractError`], whose fields are those of [`ErrorBody`],
//!   with [`ErrorCode`] and [`Limit`].
//! * Text: [`Outcome`], [`encode_result`], [`encode_error`],
//!   [`encode_outcome`], [`decode_outcome`] and [`OutcomeError`] for outcome
//!   documents; [`decode_request`] and [`encode_request`] for request
//!   documents, with the decoded request [`GridRequest`], [`Tempo`], [`Meter`],
//!   [`WholeNumber`] and [`ContractVersion`].
//! * Versions and limits: [`CURRENT_VERSION`], [`SUPPORTED_VERSIONS`],
//!   [`is_major_minor`] and the constants of [`limits`].
//!
//! Frame addresses, frame counts and fraction components in a result are
//! canonical decimal strings: base 10, no sign, no leading zeros, `"0"` for
//! zero, never a floating-point value. Read them as exact integers. Bar, span
//! and division numbers are `u64`. The meaning of every field, error and limit
//! is the wire contract's: `docs/wire-reference.md` in the repository.
//!
//! # Compatibility
//!
//! The messages are contract version 0.1. A request names one exact version,
//! and request fields are strict: a field the version does not define is
//! refused. Result and error documents are open: a later minor version may add
//! fields, and a caller ignores the ones it does not know, as
//! [`decode_outcome`] does. Until contract version 1.0 a new version may also
//! break compatibility. The crate itself is at 0.1.0 and unpublished, with no
//! stability promise for its Rust API.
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

pub use decode::decode_request;
pub use encode::{
    OutcomeError, decode_outcome, encode_error, encode_outcome, encode_request, encode_result,
};
pub use error::{ContractError, ErrorBody, ErrorCode, Limit};
pub use number::WholeNumber;
pub use recorded::{RecordedExample, RecordedSet, RecordedSetError, RecordedSetErrorKind};
pub use request::{GridRequest, Meter, Tempo};
pub use result::{
    Bar, BeatSpan, BoundaryPoint, Fraction, FramePosition, GridResult, MusicalCoordinate, Outcome,
    Position, Range, UnavailableSpan,
};
pub use version::{CURRENT_VERSION, ContractVersion, SUPPORTED_VERSIONS, is_major_minor};
