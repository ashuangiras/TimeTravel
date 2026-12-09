# Build instructions: TimeTravel contract 0.7 (B4, tempo and meter maps)

## Prerequisites

- macOS or Linux with the pinned Rust toolchain (`rust-toolchain.toml`: Rust 1.93.1, components `rustfmt`, `clippy`, `llvm-tools-preview`, target `wasm32-unknown-unknown`).
- Cargo tools at the verified versions: `cargo-llvm-cov` 0.9.2, `wasm-bindgen` 0.2.130, `trunk` 0.21.14. Node 22 or later (the runs used v26.3.0) for the compiled-bridge checks. Chrome for `check-recorded.sh`.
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
2. The program answers a 0.7 request with a map. The worked example (140 BPM 4/4 grouped [2,2], changing at bar 3 to 90 BPM 7/8 grouped [3,2,2], 48 kHz) resolves bar 3, span 2, fraction 1/2 to frame 228,571 with remainder 3/7:
   `echo '{"version":"0.7","operation":"resolve","tempo":{"value":"140","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[2,2],"sampleRate":48000,"changes":[{"at":{"bar":3},"tempo":{"value":"90","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[3,2,2]}],"points":[{"bar":3,"span":2,"fraction":{"numerator":"1","denominator":"2"}}]}' | target/release/timetravel`
3. The same request naming `0.6` prints the 0.6 refusal `unknown-field` at `changes`.

## Troubleshooting

- *A stale coverage folder inflates the coverage table.* Run `cargo llvm-cov clean --workspace` before `check.sh`.
- *Stray `.pyc` files under `fixtures/` inflate step 3c.* Run Python with `PYTHONDONTWRITEBYTECODE=1` when using the derivation scripts.
- *A Rust caller of the typed entries does not compile after this change.* Every typed request struct gained `changes`; see the migration note in `docs/api.md` (add `changes: Vec::new()`).
- *`check.sh` stops at step 3c.* The test-data total is 2,856,171 bytes of 3,000,000; adding more than 143,829 bytes of fixtures needs an owner decision.
- *`check.sh` is slow.* The last full run took 30 min 02 s (a measured miss against the five-minute aim; the cause is not examined). Wrap long commands in `aidlc/spaces/default/intents/261208-baseline-0-4-freeze/construction/code-generation/run-with-timeout.py SECONDS COMMAND` and `caffeinate -d -i -m -u`; never feed a list of 512 bytes or more through a here-document.
