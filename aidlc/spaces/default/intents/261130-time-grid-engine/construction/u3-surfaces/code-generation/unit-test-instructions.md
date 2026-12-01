# Unit Test Instructions — u3-surfaces

The exact commands that verify U3, in the order they matter. All run from the repository root on the verified platform (Apple-silicon macOS, Rust 1.93.1, Node v26.3.0). The tests for the contract entry and the cross-surface behaviour are written before the behaviour (Testing Contract: custom ordering); the measurement program's helpers are tested alongside it.

## Commands

| Purpose | Command | Expect |
|---------|---------|--------|
| The unit-scoped test command | `cargo test -p timetravel-contract -p timetravel-cli -p timetravel-bridge -p timetravel-measure --locked` | All pass (the engine, the decoder and the bridge are unchanged; the engine's own suite runs in the workspace command) |
| Every native test | `cargo test --workspace --locked` | All pass |
| The new real-process tests alone | `cargo test -p timetravel-cli --test process --locked` | All pass; the held-open standard input test ends within its 10-second bound |
| The cross-surface agreement alone | `cargo test -p timetravel-cli --test agreement --locked` | All pass; runs the compiled bridge in Node |
| Lint | `cargo clippy --workspace --all-targets --locked -- -D warnings` | No warnings |
| Format | `cargo fmt --all --check` | No difference |
| Coverage | run by `scripts/check.sh` | 80% or more lines on the engine, `EngineApi`, the contract and the decoder |
| The one pre-merge command | `bash scripts/check.sh` | `check: PASSED`; about five minutes; per-step times printed |
| The CLI measurement (by hand, not part of the pre-merge command) | `cargo build --release -p timetravel-cli`, then `cargo run --release -p timetravel-measure --bin cli_measure` | A baseline report per case; no verdict |

## Expected tests (standard strategy)

A planning figure, not a gate: the acceptance criteria and the 80% floor are the gates.

| Area | Where | Estimated | What it proves |
|------|-------|-----------|----------------|
| Argument gate through the runner | `crates/timetravel-cli/src/runner.rs` (test module) | 8 | An ordinary argument, `--help`, an empty argument, a non-UTF-8 argument and several arguments each give exit 2, empty standard output, one `unexpected-argument` line, the message shows `timetravel < request.json` and no argument text, and the reader is never read; no arguments delegates to `run`; a failing standard error writer gives exit 1 |
| Real-process tests | `crates/timetravel-cli/tests/process.rs` | 4 | Held-open standard input: the program ends within 10 seconds (ordinary, `--help` and non-UTF-8 arguments); broken pipe on case d (result over 1 MiB, one byte read, exit 1, one `internal-failure`); the bounded wait kills and reaps a child that never ends |
| Cross-surface agreement | `crates/timetravel-cli/tests/agreement.rs` | 5 | Tempo 121 (a result on all three surfaces), the exact-cap request (a result), the multibyte over-cap request (`request-bytes`), the named inapplicable cases, Node counts the new cases; existing cases unchanged |
| Contract | `crates/timetravel-contract/tests/vocabulary.rs` | 3 | The documented rule `unexpected-argument` is produced and no undocumented rule exists; the message shows the invocation and names no argument; code, rule and no field |
| Measurement helpers | `crates/timetravel-measure/src/` (unit tests) | 10 | stderr line classification for a success and for case g, the `maximum resident set size` label parsed once, a missing or repeated label refused, the byte-unit range check, the stream tally, a wrong run refused, constants used instead of the case file's counts |

## Test configuration

No new runner and no new dependency. The real-process tests use `std::process` with the program Cargo builds for the tests (`CARGO_BIN_EXE_timetravel`), a bounded wait by polling `try_wait` and a kill-and-reap on timeout, so a failing test cannot leave a process behind or hang `bash scripts/check.sh`. The 80% floor is scoped as the team said; the tool, the bridge and `cli_measure` are verified by the tests above, not by the percentage.

## Not run by the command

The CLI measurement (needs the release build and takes minutes) and the browser checks: U3 changes no viewer code, so Safari, VoiceOver, the three Firefox checks, a real trap in a non-Node engine and normal windows stay unverified.
