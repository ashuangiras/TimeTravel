# Unit test instructions: exact crate delivery (U5, U6)

Run from the repository root. Long commands go through the wall-clock wrapper (`aidlc/spaces/default/intents/261208-baseline-0-4-freeze/construction/code-generation/run-with-timeout.py SECONDS COMMAND`) under `caffeinate -d -i -m -u`; set `PYTHONDONTWRITEBYTECODE=1` for any Python.

## Setup

None beyond `bash scripts/setup-tools.sh` (already done). No dependency version changes; `Cargo.lock` changes only by the new `timetravel-exact` package and the moved `num-bigint` edge.

## Targeted commands (during development)

| Purpose | Command |
|---|---|
| Capture the 0.7 baseline, once, on the unchanged tree | `cargo test --release -p timetravel-engine --locked --test compat_0_8 -- --ignored --exact capture_outcomes_0_7` |
| Replay every frozen record | `cargo test -p timetravel-engine --locked --test compat_0_2 --test compat_0_3 --test compat_0_4 --test compat_0_5 --test compat_0_6 --test compat_0_7 --test compat_0_8` |
| Restructured items (U5), the **U5 gate** | the search that `exact.rs` and `exact_wide.rs` contain no `crate::` path and no timeline word; `cargo test -p timetravel-engine --locked --test layout --test timeline --test timeline_map --test count` and the replays above; `git diff -M` shows moves only; `cargo fmt --all -- --check`; clippy on the engine. Step 4 starts only when all hold. |
| The crate (U6) | `cargo test -p timetravel-exact --locked` (unit tests, `exact`, `api_surface`, `failure_conditions`, doctests) |
| Failure conditions | `cargo test -p timetravel-exact --locked --test failure_conditions` (one assertion per row of the two tables) |
| The example, doctest and standalone package | `cargo test -p timetravel-exact --doc --locked`; `cargo run -p timetravel-exact --example downstream --locked`; `bash scripts/verify-exact-example.sh` (temporary package under `target/exact-example/`, one direct dependency `timetravel-exact` by path, three expected output lines, no engine or support-tier name in the file) |
| Wide path forced | `cargo test -p timetravel-engine --locked --features force-wide --test compat_0_8` and `cargo test -p timetravel-exact --locked --features force-wide` |
| The example | (covered above) the example prints exactly: `frames per quarter: 21600`, `1/3 + 1/6 = 1/2`, `wide intermediate refused as an output, reduced result kept: true` |
| Dependency edge | `cargo tree -p timetravel-engine --locked` (num-bigint 0.5.1 only below `timetravel-exact`) |
| Format and lint | `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo clippy -p timetravel-engine -p timetravel-exact --all-targets --features force-wide --locked -- -D warnings` |
| Shipped-build proofs | `bash scripts/check.sh` steps 3 and 3b, run on their own after Step 4 |

## Order of the end of the work

Advisory review and its source fixes (each with the targeted checks it touches) come **first**; then the branch head is **frozen**; then `bash scripts/check.sh` and `bash scripts/check-recorded.sh` run **once each on that exact SHA**. After the freeze only documents and intent records change; if anything else must change, only the checks the diff affects are rerun.

## The required full checks (once each, on the frozen candidate)

`bash scripts/check.sh` (now including step 3d, the standalone example) and `bash scripts/check-recorded.sh`. Expected: both pass; line coverage at or above the 80 percent floor for the engine, EngineApi, contract, decoder **and the new crate**; test data at most 3,000,000 bytes (projected about 2.92 MB).

## Expected coverage

The 80 percent line floor applies to the whole measured set including `timetravel-exact`; Build and Test checks it on the full suite. The moved `tests/exact.rs` (51 tests) keeps the crate's coverage at its current level.

## One-off differential (not part of `check.sh`, nothing committed)

Build the release CLI from `1b32b28` in a temporary worktree under `target/`, build the candidate's release CLI, feed both 20,000 seeded requests (ten operations, versions 0.1 to 0.7, the corner cases) and require byte-identical stdout, stderr and exit status. Record the count and a digest of the answers in the checkpoint; remove the worktree.

## Test data

Two new frozen files (`fixtures/compat/outcomes-0-7.tsv`, `generated-0-7.jsonl`), estimated about 63,000 bytes together, measured at capture; stop rule at 100,000 bytes. No other fixture bytes.
