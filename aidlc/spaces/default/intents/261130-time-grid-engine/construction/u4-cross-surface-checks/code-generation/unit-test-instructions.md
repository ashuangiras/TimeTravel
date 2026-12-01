# Unit Test Instructions — u4-cross-surface-checks

The exact commands that verify U4, in the order they matter. All run from the repository root on the verified platform (Apple-silicon macOS, Rust 1.93.1, Node v26.3.0). For the engine and the contract the tests are written before the behaviour (Testing Contract: custom ordering): the lookup tests against a stub, the completeness test and the recorded-example checks first.

## Commands

| Purpose | Command | Expect |
|---------|---------|--------|
| The unit-scoped test command | `cargo test -p timetravel-contract -p timetravel-engine -p timetravel-cli --locked` | All pass; ignored tests (the matrix, the 24,000/24,001 halves, the writers) are not run |
| Every native test | `cargo test --workspace --locked` | All pass |
| The lookup and build-failure tests alone | `cargo test -p timetravel-contract --test recorded --locked` | All pass; with `-- --nocapture` prints the set build time and the mean lookup time |
| The error-matrix completeness test alone | `cargo test -p timetravel-contract --test error_matrix --locked` | All pass |
| The recorded-example checks alone | `cargo test -p timetravel-engine --test reference_model --locked` | All pass (the ignored writers and the model half are not run) |
| The cross-surface agreement alone (recorded examples, raw and error cases) | `cargo test -p timetravel-cli --test agreement --locked` | All pass; runs the compiled bridge in Node |
| The real-process tests alone | `cargo test -p timetravel-cli --test process --locked` | All pass; each wait ends within its bound |
| **Step 4c, command 1: the matrix** | `cargo test -p timetravel-cli --test matrix --locked -- --ignored` | Exactly one `test result:` line, `ok`, with the declared count passed |
| **Step 4c, command 2: the model half** | `cargo test -p timetravel-engine --test reference_model --locked -- --ignored --exact model_agrees_on_divisions_24000_and_24001` | Exactly one `test result:` line, `ok. 1 passed` |
| Regenerate the recorded files (on purpose, not part of the check) | `cargo test -p timetravel-engine --test reference_model --locked -- --ignored --exact regenerate_recorded_examples` | Writes the twelve files into `fixtures/grid/`; the four U1 files are untouched |
| Lint | `cargo clippy --workspace --all-targets --locked -- -D warnings` | No warnings |
| Format | `cargo fmt --all --check` | No difference |
| Coverage | run by `scripts/check.sh` (step 5) | 80% or more lines on the engine, `EngineApi`, the contract and the decoder |
| The one pre-merge command | `bash scripts/check.sh` | `check: PASSED`; about five minutes; per-step times printed; step 4c expected in 90 seconds or less |

## Expected tests (standard strategy)

A planning figure, not a gate: the acceptance criteria and the 80% floor are the gates.

| Area | Where | Estimated | What it proves |
|------|-------|-----------|----------------|
| Lookup and build failures | `crates/timetravel-contract/tests/recorded.rs` | 14 | S8 to S13; numeric ordering of divisions (large and negative values); the four failure kinds name the example and build no set; the 64-entry limit before deduplication; determinism and read-only use; no panic on a seeded generated set; the timing figure |
| Error-matrix completeness | `crates/timetravel-contract/tests/error_matrix.rs` | 3 | Every reachable (code, rule or limit) pair has a case and every case names a documented pair, in both directions; the limits-table reader |
| Recorded examples | `crates/timetravel-engine/tests/reference_model.rs` | 8 | Regeneration equality; engine versus record on the decoded and the typed path; the model equals the four U1 records; 60,000 bytes per added file; the hand-worked values; the 24,000/24,001 model half (ignored) |
| Folder pins and agreement | `compat.rs`, `fixtures.rs`, `agreement.rs` | 6 (3 changed, 3 new) | The four U1 files stay pinned; other recorded files are allowed; every recorded example and every raw error case agrees across the three surfaces, with the expected document proved first |
| Test support | `crates/timetravel-cli/tests/support/mod.rs` through `process.rs` | 6 | A child that never exits is killed and reaped; a child that fills a pipe is drained; the difference reporter names line, section, surface and offset; the Node runner's answers-directory mode and its unchanged three-argument mode |
| Matrix (step 4c) | `crates/timetravel-cli/tests/matrix.rs` (ignored) | 6 | The tested-range check; 821 requests on three surfaces; the refused section; the CLI half of the 24,000/24,001 check; a difference is reported with its line, section and surface |

## Test configuration

No new runner and no new dependency. Ignored tests carry a reason and are run only by step 4c (`--ignored` on a named test target; the model half with `--exact`), never workspace-wide, so the fixture-writing tests never run in the check. The step captures each command's output and requires exactly one `test result:` line with the declared count. The 80% floor is scoped as the team said (the engine, `EngineApi`, the contract and the decoder), so the lookup counts toward it; the cross-surface files are verified by their tests, not by the percentage. The shared test module carries `#![allow(dead_code)]`.

## Test data

Committed test data stays within the aim of about 2 MB (472,139 bytes today): twelve recorded files of at most about 60,000 bytes each, about ten small raw cases and one small request file. The 24,000/24,001 expected result (about 25 MB) is never committed and never written by the library or the model; the bridge's answer to it passes through a scratch file under `target/agreement/matrix/` that the test clears at the start and removes at the end.

## Not run by the command

The browser checks: U4 changes no viewer code, so Safari, VoiceOver, the three Firefox checks, a real trap in a non-Node engine and normal windows stay unverified. The CLI measurement of U3 is not repeated (U4 changes no program path).
