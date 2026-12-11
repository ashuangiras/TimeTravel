# Build instructions: roadmap stage 0b (exact stepped-ramp feasibility spike)

Run from the repository root of the `roadmap-0b-ramp-spike` branch (frozen `8eb5607`; worktree `target/wt-0b`, base `9162421`). The toolchain is pinned by `rust-toolchain.toml` (Rust 1.93.1); the Cargo tools and Node are those of `scripts/tool-versions.env`.

## Setup

- No new dependency, crate, tool or environment variable in the product. The experiment `experiments/ramp-spike/` is a standalone package with its own `[workspace]`, so `scripts/check.sh` neither builds nor tests it; it depends by path on `timetravel-exact`, `timetravel-contract` and `timetravel-engine` only.
- Its own `Cargo.lock` was written by hand to the repository lock's exact versions (15 registry packages), because `serde 1.0.229` is marked yanked and offline `cargo update --precise` cannot select it. Only `--locked` builds protect it; a build without `--locked` could re-resolve.
- Python 3 (standard library only) runs the generator, oracle and driver.

## Build

| Purpose | Command |
|---|---|
| The release command-line tool the spike drives | `cargo build --release -p timetravel-cli --locked` |
| The experiment, clean, offline, locked | `cd experiments/ramp-spike && CARGO_TARGET_DIR=<fresh dir> cargo build --release --offline --locked` |
| Format and lint of the experiment | `cd experiments/ramp-spike && cargo fmt --check && cargo clippy --all-targets --offline --locked -- -D warnings` |
| Rust self-test | `cd experiments/ramp-spike && cargo run --release --offline --locked -- --check-only` |

## Build verification

1. The clean offline locked release build finishes (13.6 s), and fmt, clippy `-D warnings` and the 14-check self-test pass.
2. All 15 registry packages in the experiment lock equal the repository `Cargo.lock` in version, source and checksum (0 differences); the four path packages are `ramp-spike` and the three workspace crates.
3. The shipped tree is unchanged: `git diff --stat 9162421 -- crates scripts docs/schema fixtures README.md Cargo.lock Cargo.toml` is empty.
