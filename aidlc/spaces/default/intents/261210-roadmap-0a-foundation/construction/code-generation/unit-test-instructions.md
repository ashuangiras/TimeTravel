# Unit test instructions: roadmap stage 0a (schema validation and conformance foundation)

Run from the repository root. The runner is the existing `cargo test`; the only new dependency is the test-only `jsonschema =0.64.1` (default features off) of `crates/timetravel-conformance`. Long commands go through the wall-clock wrapper (`aidlc/spaces/default/intents/261208-baseline-0-4-freeze/construction/code-generation/run-with-timeout.py SECONDS COMMAND`) under `caffeinate -d -i`; set `PYTHONDONTWRITEBYTECODE=1` for Python.

## Setup

- A cold cargo cache needs one online step before any offline run: `cargo fetch --locked`. With a populated cache `--offline` works. This is documented in the crate's documentation; no script is changed.
- No other tool, service or environment variable.

## Targeted commands (during development)

| Purpose | Command |
|---|---|
| Baseline, before any edit | `cargo test -p timetravel-contract --locked --test vocabulary` |
| The new crate builds and lints | `cargo clippy -p timetravel-conformance --all-targets --locked -- -D warnings` |
| Schemas build (Draft-07, no network) | `cargo test -p timetravel-conformance --locked --test schemas_build` |
| Request schemas, version-specific positive and negative corpora | `cargo test -p timetravel-conformance --locked --test request_corpus` |
| Outcome schemas, version-specific positive and negative corpora | `cargo test -p timetravel-conformance --locked --test outcome_corpus` |
| Offline, after `cargo fetch --locked` | `cargo test -p timetravel-conformance --offline --locked` and `cargo build --workspace --offline --locked` |
| Shipped trees exclude the validator | `cargo tree -p timetravel-cli -e normal,dev --locked`, `cargo tree -p timetravel-bridge --target wasm32-unknown-unknown -e normal --locked`, `cargo tree -p timetravel-viewer --target wasm32-unknown-unknown -e normal --locked` (none lists `jsonschema` or `timetravel-conformance`); `cargo tree -p timetravel-contract -e normal --locked --prefix depth` (direct dependencies `serde` and `serde_json` only) |
| Lockfile additions | `git diff --stat Cargo.lock` and a name-and-version comparison before and after: 40 added entries (the crate and 39 third-party packages), none changed or removed |
| Differential tool self-test | `PYTHONDONTWRITEBYTECODE=1 python3 scripts/differential.py --self-test` |
| Differential, previous release | `PYTHONDONTWRITEBYTECODE=1 python3 scripts/differential.py <old-release-binary> target/release/timetravel 20000 <seed>` (the old build is made in a temporary worktree inside `target/` and removed afterwards) |

No full `check.sh` between steps.

## Full checks (once each, on the frozen SHA)

`cargo llvm-cov clean --workspace`, then `bash scripts/check.sh` (unchanged). `check-recorded.sh` is not re-run (no viewer, bridge-source or lookup change); the reason is recorded. After the squash merge: `check.sh` and `bash scripts/verify-clean-checkout.sh <squash SHA>` (`Full run: yes`).

## Expected coverage targets

The 80% line-coverage floor is scoped to the engine, EngineApi, the shared contract, the decoder and the exact crate, and is measured by Build and Test on the full suite; this work adds tests only and no production code, so the figure does not move. It is never lowered. The new crate is outside the coverage packages by `check.sh`'s own `-p` list.

## Mocking and stubbing

None. The corpora come from real inputs and the real decoder and engine entries; the validator is the real crate. The expectations are derived from the decoder and a version table in the test source, never from the validator under test.

## Test data

No committed bytes. Every document is generated at run time from `fixtures/matrix/requests.jsonl`, `fixtures/compat/generated-0-N.jsonl`, `fixtures/contract-0.7/ops/*.json` (read, never written) and the A2 pulse cases built in the test. The seeded generator is a small fixed-seed linear congruential generator, as in `pulses_properties.rs`.
