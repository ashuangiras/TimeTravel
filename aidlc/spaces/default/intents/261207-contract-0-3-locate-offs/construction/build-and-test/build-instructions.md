# Build instructions: TimeTravel contract 0.3

Code under test: branch `contract-0-3-locate-offset`, commit `6830163009a8eec80ddc9e54832f1ba1a5665521` (`6830163`; merge base `main` at `048b583`). Everything runs locally; GitHub Actions is not used.

## Prerequisites

- Rust 1.93.1 pinned by `rust-toolchain.toml` (with `rustfmt`, `clippy`, `llvm-tools-preview` and the `wasm32-unknown-unknown` target).
- `cargo-llvm-cov`, `trunk` and `wasm-bindgen` 0.2.130 (installed by the repository's setup command, checked by `scripts/check.sh` step 0).
- Node v26.3.0, used as a local test runner for the compiled Wasm bridge (not a browser).
- No network is needed after the tools are installed. No environment variables are required. No dependency was added (`Cargo.toml`, `Cargo.lock` and `Trunk.toml` are unchanged).

## Build commands

| Purpose | Command |
|---|---|
| Whole workspace, locked | `cargo build --workspace --locked` |
| Release CLI | `cargo build -p timetravel-cli --release --locked` |
| Compiled bridge | `cargo build -p timetravel-bridge --target wasm32-unknown-unknown --release --locked` |
| Node package of the bridge (batch measurement) | `wasm-bindgen --target nodejs --no-typescript --out-name timetravel_bridge --out-dir target/batch-wasm-0-3/pkg target/wasm32-unknown-unknown/release/timetravel_bridge.wasm` |
| All of the above plus marker checks | `bash scripts/check.sh` (step 3) |

## Build verification

- `cargo fmt --all --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` must be clean (steps 1, 2 and 2b of `scripts/check.sh`).
- The shipped-build marker checks (step 3) and the dependency confinement check (step 3b) pass.
- Test data size stays below 2,000,000 bytes (step 3c); at `6830163` it is 1,047,878 bytes.

## Troubleshooting

- `check.sh` step 0 names a missing or mismatched tool; run the repository setup command and retry.
- **Coverage step fails far below the floor, with every function listed twice under different crate hashes:** stale instrumented binaries in `target/llvm-cov-target` are counted twice. Run `cargo llvm-cov clean --workspace` and repeat the unchanged command; do not lower the 80% floor. This happened once during Code Generation (78.89%, then 97.56% after cleaning).
- A step 4c count mismatch means a matrix test was added or removed without updating `MATRIX_TEST_COUNT` (now 12; confirm with `cargo test -p timetravel-cli --locked --test matrix -- --ignored --list`).
- On this machine a here-document or here-string of 512 bytes or more hangs; do not feed long lists through them. Every long run has a time limit.
- Run the Wasm measurement only on a release bridge built from the commit being reported, and record that commit beside the figures.
