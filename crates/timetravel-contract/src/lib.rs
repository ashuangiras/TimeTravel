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
