# Security Design — u4-cross-surface-checks

How U4 keeps fixture text, requests and processes from becoming a problem. The lookup is a pure function in the contract crate; the checks are Rust tests that start the real program and Node. Detailed IDs are `SE` (this file).

## Sources

- **NR** `../nfr-requirements/security-requirements.md` (NFR10.1 to NFR10.6, NFR9.1); `tech-stack-decisions.md`.
- **FD** `../functional-design/rules.md` (BR2.2, BR2.3, BR3.5, BR4.2); **U3** `../../u3-surfaces/nfr-design/security-design.md`.

## Design decisions

| ID | Decision | Why | Requirements |
|----|----------|-----|--------------|
| SE1 | **Fixture text is parsed as data by the contract's existing fixture reader** (`parse_grid_fixture`), which is strict (`additionalProperties: false`) and returns typed values. `RecordedSet::new` takes `&[(&str /* name hint */, &str /* text */)]`-style input (the exact signature is chosen in Code Generation) and never opens a file, reads an environment variable or the clock. A text that is not a fixture, or whose request does not decode, is a `RecordedSetError` naming the example. | No path or command is ever built from fixture text; the viewer can pass embedded texts. | NFR10.1, NFR10.2 |
| SE2 | **No panic on any set or request.** Keys are built from typed values with no indexing, no `unwrap` on input-derived data and no arithmetic on whole numbers (PD2 compares text). Building returns `Result`; `lookup` returns `Option<&RecordedExample>`. The no-panic claim is tested with unreadable texts, a damaged fixture, the 65-entry request, duplicate names, duplicate keys and a seeded set of generated requests written in the contract crate's own tests. | NFR10.1 is a requirement, and the contract crate forbids `unsafe`. | NFR10.1 |
| SE3 | **A request with more than 64 supplied division entries has no key** and is a miss; the 64-entry limit is checked **before** sorting and deduplication, so work is bounded by 64 entries. | A request the engine refuses for size must not resolve to a success record (U1/U2 limit regressions). | NFR10.3 |
| SE4 | **Duplicate names and duplicate keys are refused when the set is built**, and a failed build returns no set. The error names the examples. | A set that could answer one request with two records is a defect, not a configuration. | NFR10.7 |
| SE5 | **The checks start processes with fixed arguments and no shell.** The real program is the one Cargo builds for the test (`CARGO_BIN_EXE_timetravel`); Node is run as `node scripts/wasm-agreement.mjs <package> <cases-dir> <case-count> [<answers-dir>]` (the optional fourth argument is the new output-directory mode of PD4); request text is written to standard input or to case files the test creates under `target/agreement/`. Nothing from a fixture appears in an argument. | NFR10.5. | NFR10.5 |
| SE6 | **Every wait is bounded and the child is killed and reaped on a miss.** One shared helper in `tests/support/mod.rs` (moved from `process.rs`) waits for a `timetravel` process with a 60 s bound; the Node batch has a 300 s bound. Standard input is written from a separate thread and both output streams are drained while the child runs, so a 25 MB result cannot deadlock the pipe. The helper has its own test (a child that never exits, a child that fills a pipe). The module is compiled into several test binaries (`process.rs`, `agreement.rs`, `matrix.rs`), so it carries `#![allow(dead_code)]` as `crates/viewer-core/tests/common/mod.rs` already does, to keep `clippy --all-targets -D warnings` quiet about items one binary does not use. | A hung child cannot stall the pre-merge command. | NFR3.7, NFR10.12 |
| SE7 | **No new dependency, no `unsafe`, nothing stored or sent.** `Cargo.lock` is unchanged; step 3b's confinement checks (the contract depends only on serde and serde_json and on no `num-*` crate; `num-bigint` 0.5 only through the engine's exact-arithmetic module; `num-bigint` 0.4 only through the engine's test-only `num-rational`) keep passing and are the check for this. The large 24,000/24,001 result is built in memory by the library and the model and never committed to Git; the bridge's answer to it passes through a scratch file under `target/agreement/answers/` (PD4) that the test removes. | NFR9.1, NFR10.6. | NFR9.1, NFR10.6 |
| SE8 | **Committed data holds only requests and results.** The twelve new files and the committed 24,000/24,001 request carry no path, name or machine detail; the regenerate command writes fixed text with no timestamp. Step 3c's size and presence check stays; the staged files are reviewed before the squash commit. | No secret or local detail enters Git. | threats table |

## Not designed

- Sandboxing the child processes beyond fixed arguments and bounds (delivery is local).
- Any authentication, encryption or logging.

## Assumptions & Open Questions

- The exact signature of `RecordedSet::new` is chosen in Code Generation within SE1. [assumption]
