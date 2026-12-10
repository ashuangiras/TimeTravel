# Unit test instructions: contract 0.8, pulse trains (A2)

Run from the repository root. Long commands go through the wall-clock wrapper (`aidlc/spaces/default/intents/261208-baseline-0-4-freeze/construction/code-generation/run-with-timeout.py SECONDS COMMAND`) under `caffeinate -d -i -m -u`; set `PYTHONDONTWRITEBYTECODE=1` for any Python. The test runner is the existing `cargo test` (already configured); no dependency changes and no new tools.

## Setup

None beyond what is installed (`bash scripts/setup-tools.sh` was run for earlier work). The independent values are in `aidlc/spaces/default/intents/261209-pulse-trains-a2/inception/contract-design/pulse_oracle.py` (run read-only, about 7 seconds, it needs `target/release/timetravel` built from the unchanged `a54f9f4` tree).

## Targeted commands (during development)

| Purpose | Command |
|---|---|
| Baseline, before any edit | `cargo build --workspace --locked`, then `cargo test -p timetravel-engine --locked --test compat_0_2 --test compat_0_3 --test compat_0_4 --test compat_0_5 --test compat_0_6 --test compat_0_7 --test compat_0_8 --test replay_0_5 --test replay_0_6 --test replay_0_7` |
| Red tests (expected to fail or not compile) | `cargo test -p timetravel-contract --locked --test pulses_decode` and `cargo test -p timetravel-engine --locked --test pulses --test pulses_typed --test pulses_properties --test pulses_order --test pulses_gate --test pulses_compat --test replay_0_8` |
| The contract crate (checked alone after the contract commit) | `cargo fmt --all --check`, `cargo clippy -p timetravel-contract --all-targets --locked -- -D warnings`, `cargo test -p timetravel-contract --locked` (unit tests, every test file, doctests) |
| **The contract gate** (before engine work and again at the engine commit) | `cargo test -p timetravel-contract --locked --test pulses_decode`: PG2 (0.1 pinned apart), PG3 (the four gates), PG8 (`from_name`, `ALL` still ten, `ALL_0_8` twelve) |
| The engine | `cargo test -p timetravel-engine --locked --test pulses --test pulses_typed --test pulses_properties --test pulses_order --test pulses_gate --test pulses_compat --test replay_0_8`, then the baseline row above, then `cargo test -p timetravel-engine --locked --test maps --test maps_properties --test maps_scope --test maps_typed --test window --test count --test cycle --test coincidence --test operations --test timing --test timing_typed`, `cargo test -p timetravel-engine --locked --doc`, `cargo clippy -p timetravel-engine --all-targets --locked -- -D warnings` and with `--features force-wide` |
| The replay (clarification 1) | `cargo test -p timetravel-engine --locked --test replay_0_8 -- --nocapture` prints each class (L, A, G, P, C, N) apart with its count; `cargo test -p timetravel-engine --locked --test pulses_compat frozen_records_are_untouched` (SHA-256 of every frozen file) |
| Legacy rejection (clarification 2) | `cargo test -p timetravel-engine --locked --test pulses_gate` (PG1 for both names at 0.2 to 0.7 on the decoded, encoded and typed paths; PG2 at 0.1; PG6; PG7) |
| CLI and bridge | `cargo test -p timetravel-cli -p timetravel-bridge --locked`; `bash scripts/build-bridge-module.sh` then the Node agreement step of `scripts/check.sh` step 4 |
| Fixtures and generators | `PYTHONDONTWRITEBYTECODE=1 python3 fixtures/derivation/generate_fixtures.py` (then `_0_5`, `_0_6`, `_0_7`, `probe_results_0_7`, `generate_fixtures_0_8`), each followed by `git diff --stat fixtures/derivation fixtures/raw fixtures/contract-0.5 fixtures/contract-0.6 fixtures/contract-0.7 fixtures/contract-0.8` (only the intended lines change; a second run changes nothing) |
| Test-data size and the 45,000-byte stop rule | `bash -c 'find fixtures -type f; find crates -path "*/tests/*" -type f ! -name "*.rs"' ` summed as `scripts/check.sh` step 3c does: the total must stay at or under 3,000,000 and the additions since `a54f9f4` (2,945,311) at or under 45,000 |
| Oracle cross-check of the expected values | `PYTHONDONTWRITEBYTECODE=1 python3 aidlc/spaces/default/intents/261209-pulse-trains-a2/inception/contract-design/pulse_oracle.py` (exit 0, every case `True` or `ok`) |
| Revision 1: cross-surface PT2, PT13 and GV1 (run-time cases in `agreement.rs`) | `cargo fmt --all --check`, `cargo clippy -p timetravel-cli --all-targets --locked -- -D warnings`, `cargo test -p timetravel-cli --locked --test agreement` (library, real command line, bridge text entry and compiled bridge in Node; each case asserts agreement and the literal expectation), then `cargo test -p timetravel-engine --locked --test pulses` |

No full `check.sh` between steps.

## Full checks (once each, on the frozen SHA)

`cargo llvm-cov clean --workspace`, then `bash scripts/check.sh` (format, lint, force-wide lint, build and shipped-build markers, dependency confinement, test-data size and presence, the downstream example, native tests with the cross-surface agreement, engine coverage at or above 80%), then `bash scripts/check-recorded.sh`. After the freeze, if a later commit changes code, fixtures or verification scripts, only the checks the diff affects are rerun; if only documents and intent records change, the full results carry forward attributed to the tested SHA.

## Expected coverage targets

The Testing Contract's 80% line-coverage floor is scoped to the engine (EngineApi, the shared contract and the decoder) and is measured by Build and Test on the full suite of the assembled project, not by a unit-scoped run; it is never lowered. The approved acceptance cases (PT, PX, CL, CU, PC, PV, PG, GV) are required independently of the percentage.

## Mocking and stubbing

None. Every test calls the real entry points. The expected values are literals taken from `pulse_oracle.py` (exact rationals, no shared code with the engine); where a shipped operation answers the analogous request (`unphase`, `phase`, `coincidence`, `window`) the tests also compare with it.

## Test data

Committed: 8 success and 6 error fixtures under `fixtures/contract-0.8/`, the two original probe requests under `fixtures/contract-0.8/grid/`, and their generator and manifest. Everything else (PT3 to PT12, GV2, GV3, every PV row for both operations, the 10,000-pulse success, the 96,960,000,000 count, the tiling property, the differential, the gate tests) is generated at run time with the expected values in the test source and no committed bytes. The frozen records are read, never written.
