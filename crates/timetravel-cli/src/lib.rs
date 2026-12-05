//! The command line runner of the `timetravel` tool (BR5.2, NFR10.3, NFR10.4).
//!
//! The runner is a library function that takes its reader, its two writers and
//! the engine call as parameters, so every failure path can be tested through
//! injected streams and an injected (even panicking) engine call, with no test
//! switch in the shipped program. `main` builds the real streams and calls it.
//! The engine call may return any result that converts to a contract `Answer`
//! (a grid result, or the answer of any operation of contract 0.2), and the
//! runner writes it as one line with `encode_answer`.

mod runner;

pub use runner::{EXIT_INTERNAL_FAILURE, EXIT_OK, EXIT_REQUEST_FAILURE, run, run_with_args};
