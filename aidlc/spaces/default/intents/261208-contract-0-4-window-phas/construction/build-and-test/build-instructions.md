# Build instructions: TimeTravel contract 0.4

Code under test: branch `contract-0-4-window-phase`, tested commit **`86903b38cd409204c722a3971cd828a8ad78d855`** (`86903b3`; merge base `main` at `dc25b11`). Everything runs locally; GitHub Actions is not used. Which check ran on which commit is in `test-results.md`.

## Prerequisites

- Rust 1.93.1 pinned by `rust-toolchain.toml` (with `rustfmt`, `clippy`, `llvm-tools-preview` and the `wasm32-unknown-unknown` target).
- `cargo-llvm-cov`, `trunk` and `wasm-bindgen` 0.2.130 (installed by the repository's setup command, checked by `scripts/check.sh` step 0).
- Node v26.3.0, used as a local test runner for the compiled Wasm bridge (not a browser).
- Python 3 (standard library only) to rerun the independent derivation under `fixtures/derivation/`; it is not part of `scripts/check.sh`.
- No network is needed after the tools are installed. No environment variables are required. No dependency was added (`Cargo.toml`, `Cargo.lock` and `Trunk.toml` are unchanged, apart from one `[[bin]]` entry in `crates/timetravel-measure/Cargo.toml`).
- Keep the machine on mains power and awake for long runs (`caffeinate -d -i -m -u -t <seconds> <command>`): a laptop on battery goes into maintenance sleep and the wall-clock hang guards then fire on a healthy run (this happened to the first Node/Wasm measurement run).

## Build commands

| Purpose | Command |
|---|---|
| Whole workspace, locked | `cargo build --workspace --locked` |
| Release CLI | `cargo build -p timetravel-cli --release --locked` |
| Compiled bridge | `cargo build -p timetravel-bridge --target wasm32-unknown-unknown --release --locked` |
| Node package of the bridge (batch measurement) | `wasm-bindgen --target nodejs --no-typescript --out-name timetravel_bridge --out-dir target/batch-wasm-0-4/pkg target/wasm32-unknown-unknown/release/timetravel_bridge.wasm` |
| Native scheduling-preparation program | `cargo build -p timetravel-measure --release --locked` |
| All of the build steps plus marker checks | `bash scripts/check.sh` (step 3) |

## Build verification

- `cargo fmt --all --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` must be clean (steps 1, 2 and 2b of `scripts/check.sh`).
- The shipped-build marker checks (step 3) and the dependency confinement check (step 3b) pass.
- Test data size stays below 2,000,000 bytes (step 3c); at 0.4 it is 1,712,938 bytes.

## Troubleshooting

- `check.sh` step 0 names a missing or mismatched tool; run the repository setup command and retry.
- **Coverage step fails far below the floor, with every function listed twice under different crate hashes:** stale instrumented binaries in `target/llvm-cov-target` are counted twice. Run `cargo llvm-cov clean --workspace` and repeat the unchanged command; do not lower the 80% floor.
- A step 4c count mismatch means a matrix test was added or removed without updating `MATRIX_TEST_COUNT` (now 17; confirm with `cargo test -p timetravel-cli --locked --test matrix -- --ignored --list`).
- On this machine a here-document or here-string of 512 bytes or more hangs; do not feed long lists through them. Every long run has a time limit.
- Run a measurement only on a release build made from the commit being reported, and record that commit beside the figures (the programs print `git rev-parse HEAD` and whether the tree has uncommitted changes).
- The plain `cargo test -p timetravel-engine --test reference_model -- --ignored` also runs the four `regenerate_*` tests, which write fixtures; add `--skip regenerate_` (check.sh step 4c runs only the exact `model_agrees_on_divisions_24000_and_24001` test).
