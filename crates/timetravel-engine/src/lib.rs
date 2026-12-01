//! The exact TimeTravel grid engine and its `EngineApi`.
//!
//! Exact arithmetic, the timeline, the range resolver and the grid generator
//! take plain values and know nothing of the wire contract; `api` is the one
//! place that maps between the contract's vocabulary and the engine's
//! (ADR-002). Every operation that can fail returns an error value; nothing in
//! this crate panics on input, wraps on overflow or uses floating point
//! (NFR1.1, NFR1.2, NFR10.8).

#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::float_arithmetic,
    clippy::float_cmp
)]

pub mod api;
pub mod exact;
pub mod generator;
pub mod range;
pub mod timeline;
