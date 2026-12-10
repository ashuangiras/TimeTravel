# Build instructions: contract 0.8, pulse trains (A2)

Run from the repository root. The toolchain is pinned by `rust-toolchain.toml` (Rust 1.93.1, `rustfmt`, `clippy`, `llvm-tools-preview`, target `wasm32-unknown-unknown`); the Cargo tools and Node are those of `scripts/tool-versions.env`.

## Setup

- One command installs the pinned toolchain and tools: `bash scripts/setup-tools.sh` (already done on this machine; `scripts/check.sh` step 0 reports the versions it found: rust 1.93.1, cargo-llvm-cov 0.9.2, wasm-bindgen 0.2.130, Trunk 0.21.14, Node 26.3.0).
- No new dependency, crate, tool or environment variable was added by A2. No network access is needed for the build.
- Python 3 (standard library only) runs the fixture generators and the oracle. The schema check of this stage also needs `jsonschema` (MIT licence, open source), installed once into the git-ignored `target/schema-validate` with `python3 -m pip install --target target/schema-validate jsonschema`; no project file depends on it.

## Build

| Purpose | Command |
|---|---|
| Whole workspace (library, CLI, bridge, viewer crates) | `cargo build --workspace --locked` |
| The release command-line tool (used by the oracle, the differential and the schema check) | `cargo build --release -p timetravel-cli --locked` |
| The compiled WebAssembly bridge and the shipped viewer, with the shipped-build marker checks | `bash scripts/check.sh` step 3 |

## Build verification

1. `cargo build --workspace --locked` finishes with no warning (clippy then runs with `-D warnings`: `cargo clippy --workspace --all-targets --locked -- -D warnings`, and force-wide: `check.sh` step 2b).
2. `target/release/timetravel` answers a 0.8 request: `echo '{"version":"0.8","operation":"pulse-count","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"cycleLength":{"amount":{"numerator":"3","denominator":"8"},"unit":"whole-notes"},"window":{"firstFrame":"0","endFrameExclusive":"144000"}}' | target/release/timetravel` prints `{"kind":"pulse-count-result","version":"0.8","window":{"firstFrame":"0","endFrameExclusive":"144000","frameCount":"144000"},"count":"4"}`.
3. A 0.7 request that names `pulses` is refused exactly like an unknown operation (the 0.7 `allowed-value` message listing ten names).

## Documented local build, test and delivery commands

- Format, lint, build, tests, coverage: `bash scripts/check.sh` (about 23 minutes on this machine for this change: see `test-results.md`); recorded mode: `bash scripts/check-recorded.sh`; a fresh clone of an exact commit: `bash scripts/verify-clean-checkout.sh <commit>` (`Full run: yes` is the only accepted result).
- The fixture generators, in this order: `generate_fixtures.py`, `_0_5`, `_0_6`, `probe_results_0_7.py`, `_0_7`, `generate_fixtures_0_8.py` (all in `fixtures/derivation/`, `PYTHONDONTWRITEBYTECODE=1 python3 <file>`); a rerun changes nothing.

## Troubleshooting

- A 12-digit decimal tempo is refused by the engine (6-digit limit); write it as a ratio (`"999999999989/1"`).
- A here-document of 512 bytes or more hangs on this machine: write files with the editor, not the shell, and give every long run a wall-clock limit (`aidlc/spaces/default/intents/261208-baseline-0-4-freeze/construction/code-generation/run-with-timeout.py SECONDS COMMAND`, under `caffeinate -d -i`).
- Run `cargo llvm-cov clean --workspace` before `check.sh` so the coverage step starts clean.
- If `check.sh` step 3c reports the test data over 3,000,000 bytes, move cases to run-time tests; the cap is not raised without the owner.
