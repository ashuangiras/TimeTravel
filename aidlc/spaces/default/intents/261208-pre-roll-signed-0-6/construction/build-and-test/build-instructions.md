# Build instructions: TimeTravel contract 0.6 (B3)

## Prerequisites

- macOS or Linux with the pinned Rust toolchain (`rust-toolchain.toml`: Rust 1.93.1, components `rustfmt`, `clippy`, `llvm-tools-preview`, target `wasm32-unknown-unknown`).
- Cargo tools at the verified versions: `cargo-llvm-cov` 0.9.2, `wasm-bindgen` 0.2.130, `trunk` 0.21.14. Node 22 or later (the run used v26.3.0) for the compiled-bridge checks. Chrome for `check-recorded.sh`.
- One setup command installs and verifies everything: `bash scripts/setup-tools.sh` (already done on this machine; `check.sh` step 0 reports the versions).
- No environment variables or services are needed. No dependency changed in this work (`Cargo.lock` is unchanged).

## Build

From the repository root:

```bash
cargo build --workspace --locked                                              # all crates, debug
cargo build --release -p timetravel-cli --locked                              # the program
cargo build -p timetravel-bridge --target wasm32-unknown-unknown --release --locked   # the bridge
```

`bash scripts/check.sh` step 3 also builds the shipped artifacts and checks that no test-only marker is in them.

## Build verification

1. `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` are clean (also the bridge and viewer wasm variants and the engine with `--features force-wide`, as `check.sh` steps 2 and 2b run them).
2. The program answers a 0.6 request: `echo '{"version":"0.6","operation":"resolve","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"points":[{"bar":0,"span":4,"fraction":{"numerator":"0","denominator":"1"}}]}' | target/release/timetravel` prints a `resolve-result` whose point is bar 0, frame `-24000`.
3. The same request naming `0.5` prints the 0.5 refusal `positive-whole-number` at `points[0].bar`.

## Troubleshooting

- *A stale coverage folder inflates the coverage table.* Run `cargo llvm-cov clean --workspace` before `check.sh` (this was done before both final runs).
- *A typed-API caller does not compile after this change.* The typed entries are signed now: see the migration note in `docs/api.md` (bars `i64`, frames `i128`, seconds `TypedSignedFraction`).
- *`check.sh` stops at step 3c.* The test-data total is 2,385,457 bytes of 2,400,000; adding more than 14,543 bytes of fixtures needs an owner decision.
- *Long commands on this machine.* Wrap them in `aidlc/spaces/default/intents/261208-baseline-0-4-freeze/construction/code-generation/run-with-timeout.py SECONDS COMMAND` and `caffeinate -d -i -m -u`; never feed a list of 512 bytes or more through a here-document.
