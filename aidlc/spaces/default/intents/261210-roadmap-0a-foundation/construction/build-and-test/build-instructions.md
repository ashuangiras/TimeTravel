# Build instructions: roadmap stage 0a (schema validation and conformance foundation)

Run from the repository root of the `roadmap-0a-foundation` branch (frozen `3c69d4e`; worktree `target/wt-0a`). The toolchain is pinned by `rust-toolchain.toml` (Rust 1.93.1, `rustfmt`, `clippy`, `llvm-tools-preview`, target `wasm32-unknown-unknown`); the Cargo tools and Node are those of `scripts/tool-versions.env`.

## Setup

- One command installs the pinned toolchain and tools: `bash scripts/setup-tools.sh` (unchanged by this stage; `scripts/check.sh` step 0 reports rust 1.93.1, cargo-llvm-cov 0.9.2, wasm-bindgen 0.2.130, Trunk 0.21.14, Node 26.3.0).
- **One new dependency**, test-only: `jsonschema = { version = "=0.64.1", default-features = false }`, a dev-dependency of `timetravel-conformance` and of nothing else. `Cargo.lock` gains 40 entries (the crate and 39 third-party packages).
- **Cold cache.** With an empty cargo cache even `--offline` fails (the registry index is missing, as for today's dependencies). Run `cargo fetch --locked` once, online. After it the offline locked commands below work. The step is documented in the crate documentation and the decision record, not scripted; `scripts/setup-tools.sh` and `scripts/check.sh` are unchanged.
- **What was and was not verified.** The offline checks of this stage ran with a **populated** cache. A cold-cache `cargo fetch --locked` rehearsal from an empty cache was **not** run and is unverified.
- Python 3 (standard library only) runs `scripts/differential.py`.

## Build

| Purpose | Command |
|---|---|
| Whole workspace, offline (the validator is not compiled: the new crate has an empty library) | `cargo build --workspace --offline --locked` |
| The new crate's tests (compiles the validator) | `cargo test -p timetravel-conformance --offline --locked` |
| The release command-line tool (used by `scripts/differential.py`) | `cargo build --release -p timetravel-cli --locked` |
| Everything, with the shipped-build marker checks | `bash scripts/check.sh` (unchanged) |

## Build verification

1. `cargo build --workspace --offline --locked` finishes with no warning; `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo clippy -p timetravel-conformance --all-targets --locked -- -D warnings` are clean.
2. The validator is in no shipped dependency tree: `cargo tree -p timetravel-cli -e normal,dev --locked` (29 lines), `cargo tree -p timetravel-bridge --target wasm32-unknown-unknown -e normal --locked` (38) and `cargo tree -p timetravel-viewer --target wasm32-unknown-unknown -e normal --locked` (498) name neither `jsonschema` nor `timetravel-conformance`; the contract's direct dependencies are `serde` and `serde_json`.
3. The lockfile difference against `9162421` is 40 added `[[package]]` entries and 0 removed; the only changes to existing lines are three dependency references that now name a version because second versions of `r-efi` and `getrandom` exist.
4. `scripts/differential.py --self-test` prints `self-test: ok`.
