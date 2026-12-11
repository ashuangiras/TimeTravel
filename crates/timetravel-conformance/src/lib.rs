//! Conformance checks for the TimeTravel wire contract.
//!
//! This crate is **test-only**: its library is empty and everything it does is in
//! `tests/`. It is `publish = false`, no shipped crate depends on it, and its
//! only third-party test dependency, the JSON Schema validator `jsonschema`
//! (pinned `=0.64.1`, default features off), is a dev-dependency here and
//! nowhere else. `cargo build --workspace` therefore never compiles the
//! validator; `cargo test --workspace` and `cargo clippy --workspace
//! --all-targets` do.
//!
//! # Running the checks
//!
//! ```text
//! cargo test -p timetravel-conformance --locked
//! cargo test -p timetravel-conformance --locked --test schemas_build
//! cargo test -p timetravel-conformance --locked --test request_corpus
//! cargo test -p timetravel-conformance --locked --test outcome_corpus
//! ```
//!
//! # A cold cargo cache
//!
//! With an empty cargo cache even `--offline` fails, because the registry index is
//! missing; this is true of today's dependencies too. Run **once, online**:
//!
//! ```text
//! cargo fetch --locked
//! ```
//!
//! After it, `cargo test -p timetravel-conformance --offline --locked` and
//! `cargo build --workspace --offline --locked` work with no network. The step is
//! documented here and in the decision record
//! (`docs/proposals/substrate-review.md`); `scripts/setup-tools.sh` and
//! `scripts/check.sh` do not run it.
//!
//! # What each test file checks
//!
//! * `tests/schemas_build.rs`: the sixteen files of `docs/schema/` are valid Draft-07
//!   documents, refer only to their own definitions, and compile with no network.
//! * `tests/request_corpus.rs`: each request schema against positive and negative corpora
//!   of its version: what the library answers must validate; an operation, member, ratio
//!   tempo or signed position a version does not have must be refused; structural mutations
//!   (every node of a coverage-chosen sample given a wrong type, removed, or an unknown member
//!   added) and substituted values (an unlisted value at every enumerated position, a bad
//!   spelling at every string, a value just outside and on the bounds at every integer, every
//!   array emptied) must be judged as the library judges them; the rules
//!   `docs/wire-reference.md` says a schema cannot express are counted and printed.
//! * `tests/outcome_corpus.rs`: each outcome schema against the answers and errors the
//!   library produces for the same requests (and the fixtures' recorded documents), against
//!   kinds and versions introduced later, and against seeded structural mutations.
//! * `tests/sensitivity.rs`: the checks above can fail. In-memory copies of schemas are weakened
//!   (widened enumerations, loosened bounds, a dropped required member, an opened object, in
//!   several versions, for requests and outcomes) and each weakening must make the matching
//!   judgment find something, while the unweakened control finds nothing.
//! * `tests/support/mod.rs` and `tests/support/judges.rs`: the literal version table, the
//!   seeded generator, the corpus builders, the oracles and the judgments (functions of a set of
//!   validators, so the sensitivity tests can run them on a weakened copy). Nothing in them reads
//!   a validator verdict to decide an expectation.
//!
//! # What the checks do and do not establish
//!
//! * With one documented exception, no schema is stricter than the library: a request or answer
//!   the library produces validates. The exception is the `unsupported-version` error, which
//!   lists the versions of the build that made it, so `outcome-0.4` to `outcome-0.7` refuse it
//!   (56 validations are excluded from the positive check for that reason, and a test prints
//!   the verdict of every outcome schema).
//! * A widening of an enumeration by a value no test tries cannot be noticed. The values tried
//!   are every word any schema lists in an `enum` or `const`, a list of near misses, and the
//!   integers up to 70 and round numbers above.
//! * The outcome schemas are open and type `rule`, `limit.name` and `field` only as strings, so
//!   no unlisted-value check exists for them beyond the `kind`, error `code` and `frames` rows.
//! * Which refused documents are replayed at every version is decided by the size of their answer
//!   (more than 256 KiB: own version only), not by elapsed time, so the corpus is the same on
//!   every machine. The corpus floors in the tests are fixed counts.
//! * Carried notes: a coordinate's `span` above the number of beat spans is accepted by every
//!   request schema (the schema states only a minimum); the version of an outcome is only a
//!   pattern before 0.4; a derived position before bar 1 is `before-origin` below 0.6 and no
//!   schema can say so.
//!
//! # The conformance checklist for a new feature
//!
//! A change that adds an operation, a member, a limit or a version to the contract is done
//! when each of these exists, in the crate that owns it:
//!
//! 1. **Oracle model.** An independent model of the rule, written apart from the engine (as
//!    `reference_model.rs` and the pulse oracle are), and exact-value tests against it.
//! 2. **Literal tables.** The documented cases written out as literal expected answers, not
//!    computed by the code under test.
//! 3. **Seeded property.** A fixed-seed generator (a linear congruential generator, as in
//!    `pulses_properties.rs`) checking an invariant over many generated cases.
//! 4. **Run-time cross-surface cases.** Requests built at run time and answered by the
//!    library, the command line tool and the WebAssembly bridge, with byte-for-byte
//!    agreement. Committed fixture bytes are a last resort: the committed test data has a
//!    cap, and cases built at run time cost none of it.
//! 5. **Differential.** `scripts/differential.py` against a build of the previous release:
//!    no difference except the intended ones, which the script derives from the binaries.
//!    Run at the freeze, not in `scripts/check.sh`.
//! 6. **Schema validation.** The request and outcome schemas of the new version exist and
//!    this crate's tables are extended with them: the version in `MINORS`, the operation in
//!    `OPERATION_INTRO` and the outcome kinds in `KIND_INTRO` of `tests/support/mod.rs`, so
//!    the new feature has negatives against every earlier schema. When a version is added,
//!    `the_unsupported_version_error_of_this_build_is_judged_by_every_outcome_schema` in
//!    `tests/outcome_corpus.rs` and `the_repository_holds_exactly_the_sixteen_schema_files_of_the_version_table`
//!    in `tests/schemas_build.rs` fail until the table is extended (their messages say so; the
//!    file names in `all_schema_names` follow the table), and the new schemas need sensitivity
//!    cases in `tests/sensitivity.rs` for the members the version adds.
//! 7. **Older-version gate tests.** The new feature is refused, byte for byte as an unknown
//!    one, at every earlier version, on every surface.
//!
//! # Test data
//!
//! No fixture bytes are committed for these checks (the committed test data is
//! capped at 3,000,000 bytes). Every document is generated at run time from the
//! existing fixtures, which are only read, and from cases built in the test.
