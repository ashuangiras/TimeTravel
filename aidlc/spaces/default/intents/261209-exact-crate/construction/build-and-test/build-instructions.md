# Build instructions: TimeTravel B5, the public exact-arithmetic crate

## Prerequisites

- macOS or Linux with the pinned Rust toolchain (`rust-toolchain.toml`: Rust 1.93.1, components `rustfmt`, `clippy`, `llvm-tools-preview`, target `wasm32-unknown-unknown`).
- Cargo tools at the verified versions: `cargo-llvm-cov` 0.9.2, `wasm-bindgen` 0.2.130, `trunk` 0.21.14. Node 22 or later (the runs used v26.3.0) for the compiled-bridge checks. Chrome for `check-recorded.sh`.
- One setup command installs and verifies everything: `bash scripts/setup-tools.sh` (already done on this machine; `check.sh` step 0 reports the versions).
- No environment variables or services are needed. No dependency version changed: `Cargo.lock` differs only by the new `timetravel-exact` package, `num-bigint` moving from the engine to it, and `num-rational` appearing under the crate's dev-dependencies.

## Build

From the repository root:

```bash
cargo build --workspace --locked                                              # all crates, debug (now including timetravel-exact)
cargo build --release -p timetravel-cli --locked                              # the program
cargo build -p timetravel-bridge --target wasm32-unknown-unknown --release --locked   # the bridge
```

`bash scripts/check.sh` step 3 also builds the shipped artifacts and checks that no test-only marker is in them.

## Build verification

1. `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` are clean (also the bridge and viewer wasm variants, and the engine and exact crate with `--features force-wide`, as `check.sh` steps 2 and 2b run them).
2. The documentation builds without warnings: `RUSTDOCFLAGS="-D warnings" cargo doc -p timetravel-exact --no-deps --locked`.
3. The downstream example runs from a standalone package: `bash scripts/verify-exact-example.sh` (also `check.sh` step 3d). It prints `verify-exact-example: ok` after four checks (one direct dependency, no engine or support-tier name, the three expected output lines, `num-bigint v0.5.1` only through `timetravel-exact`).
4. The unchanged wire behaviour: `echo '{"version":"0.7","operation":"resolve","tempo":{"value":"140","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[2,2],"sampleRate":48000,"changes":[{"at":{"bar":3},"tempo":{"value":"90","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[3,2,2]}],"points":[{"bar":3,"span":2,"fraction":{"numerator":"1","denominator":"2"}}]}' | target/release/timetravel` prints a `resolve-result` at frame 228571 with remainder 3/7, as at B4.

## Using the crate from another Rust program

`docs/api.md`, section "The exact-arithmetic crate": a path dependency on `crates/timetravel-exact`, the stable and support tiers, the stability policy, the two failure tables and the example (`crates/timetravel-exact/examples/downstream.rs`).

## Troubleshooting

- *A stale coverage folder inflates the coverage table.* Run `cargo llvm-cov clean --workspace` before `check.sh`.
- *Stray `.pyc` files under `fixtures/` inflate step 3c.* Run Python with `PYTHONDONTWRITEBYTECODE=1`.
- *Rust code that imported `timetravel_engine::exact` does not compile.* The module was documented as internal and no longer exists: use `timetravel_exact` (migration note in `docs/api.md`); `BarLayout`, `Location` and the coprime helpers are `timetravel_engine::layout` and `timetravel_engine::coprime`.
- *`check.sh` stops at step 3c.* The test-data total is 2,945,311 bytes of 3,000,000; adding more than 54,689 bytes of fixtures needs an owner decision.
- *Step 3d cannot resolve offline.* It copies the workspace `Cargo.lock` into a temporary package under `target/exact-example/`; run `cargo fetch --locked` once with network if the registry cache is missing.
- *Long commands on this machine.* Wrap them in `aidlc/spaces/default/intents/261208-baseline-0-4-freeze/construction/code-generation/run-with-timeout.py SECONDS COMMAND` and `caffeinate -d -i -m -u`; never feed a list of 512 bytes or more through a here-document.
