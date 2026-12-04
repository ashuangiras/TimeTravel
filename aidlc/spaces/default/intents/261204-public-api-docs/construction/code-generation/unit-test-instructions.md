# Unit Test Instructions: public API and integration guide (documentation only)

This work changes no product code. Its executable checks are the new rustdoc examples (doctests) and the downstream quickstart program. Every command runs from the repository root, offline, with the pinned toolchain (Rust 1.93.1 from `rust-toolchain.toml`), except command 3, the fresh downstream project, which runs outside the checkout, online, with the default toolchain.

## Test framework and configuration

- **Doctests:** Rust's built-in test harness through rustdoc (`cargo test --doc`). No configuration is added; the doctests use only the crates' normal dependencies.
- **Downstream quickstart:** `examples/rust-quickstart/`, a package with its own `[workspace]` table, so Cargo builds it outside the TimeTravel workspace with path dependencies on `crates/timetravel-engine` and `crates/timetravel-contract`. Its `Cargo.lock` is seeded from the root `Cargo.lock` (`cp Cargo.lock examples/rust-quickstart/Cargo.lock`), so it builds offline with the same dependency versions. The program exits non-zero when any documented value differs.

## How to run this work's tests

The runner is verified before the first example is written: command 1 runs on the unchanged tree and reports 0 doctests.

1. Doctests of the three changed crates:

   ```bash
   cargo test --doc --locked --offline -p timetravel-contract -p timetravel-engine -p timetravel-bridge
   ```

2. The downstream quickstart (expected: range `0` to `96000`, `96000` frames; first 1/6 tick at frame `4000`; first 1/5 tick at frame `4800`; tempo `abc` refused with `invalid-field`, field `tempo.value`, rule `tempo-text`; exit 0):

   ```bash
   cargo run --manifest-path examples/rust-quickstart/Cargo.toml --locked --offline
   ```

3. The fresh downstream project, added at the owner's request on 2026-12-04. It follows the published quickstart in `docs/api.md` outside the checkout, in this session's scratch folder `~/.copilot/session-state/<session>/files/fresh-quickstart/`, which is never committed. No `rust-toolchain.toml` applies there, so Cargo uses the default toolchain (`stable`, rustc 1.93.1 on this machine), and no lockfile is copied, so Cargo resolves the dependencies afresh, online.

   ```bash
   rustup show active-toolchain
   rustc -V
   cargo -V
   cargo new grid-demo
   # grid-demo/Cargo.toml: step 1's lines under its one [dependencies] heading, /path/to/TimeTravel replaced by this checkout's path
   # grid-demo/src/main.rs: replaced by step 2's block, then compared byte for byte with the block
   cargo run    # in grid-demo
   ```

   Expected: exit 0 and the same five lines as command 2. Record the toolchain, each command, the full output, the exit status and the dependency versions in the new `grid-demo/Cargo.lock`. Before step 1 is followed, the same project shows once the error `cargo run` gives when step 1's block is pasted as a second `[dependencies]` heading. If the build is blocked, record the exact blocker; command 2 is then the verified example.

After the owner's change request of 2026-12-04, the reruns are commands 1 and 2, the rustdoc, format and clippy checks of the three crates, and the one-off helper, with command 3 new. The example project does not change, so its own format and clippy checks are not rerun.

After the owner's later change request (plan Steps 21 to 25), command 3 runs again in a new folder, `~/.copilot/session-state/<session>/files/fresh-quickstart-2/`. Step 1's local-path snippet no longer has a `[dependencies]` line; it is pasted whole under the heading `cargo new` wrote, and its `/path/to/TimeTravel` placeholder is replaced. Command 1, the rustdoc, format and clippy checks of the three crates, and the one-off helper are rerun with it. Command 2 is not rerun, because the program and the example project do not change, and command 3 builds and runs the same program against the same crates.

Checks that go with them (not tests, but required for this work):

```bash
cargo fmt --manifest-path examples/rust-quickstart/Cargo.toml --check
cargo clippy --manifest-path examples/rust-quickstart/Cargo.toml --locked --offline -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked --offline -p timetravel-contract -p timetravel-engine -p timetravel-bridge
cargo fmt --all --check
cargo clippy --locked --offline -p timetravel-contract -p timetravel-engine -p timetravel-bridge --all-targets -- -D warnings
```

One-off helper, kept in the git-ignored `target/aidlc-scratch/` folder and removed at closeout (links and anchors, the quickstart copy in `docs/api.md` against `examples/rust-quickstart/src/main.rs`, and the JSON Schema files against the fixtures):

```bash
node target/aidlc-scratch/check-docs.mjs
```

## Expected volume

About 9 doctests across `timetravel-engine`, `timetravel-contract` and `timetravel-bridge`, and one downstream program, run in the repository (`examples/rust-quickstart/`) and once in a fresh project outside the checkout. Each documented example is checked once:

- happy path: the one-bar range and ticks (typed and JSON requests, the bridge's result document, reading an outcome document, the supported versions);
- edge case: the fractional 1/7 tick between frames 3,428 and 3,429, with its nearest frame;
- error cases: tempo `abc` (`invalid-field`, `tempo-text`) on the typed path and through the bridge, and empty input (`malformed-request`, `empty-input`) at the decoder.

External links are not fetched by the one-off helper: the private repository URL (`https://github.com/ashuangiras/TimeTravel`) is the one `gh repo view` returned on 2026-12-04, and nothing has been pushed to it, so no Git dependency is built in this work.

## Expected coverage targets

The team floor is 80 % line coverage on the engine, `EngineApi`, the shared contract and the decoder. Build and Test measures it on the full suite with `bash scripts/check.sh` (step 5); Build and Test is not in this plan, and no source line changes here, so the accepted figure (97.69 % on `3ead3d0`) stands. `scripts/check.sh` checks it again before the merge, which is a separate decision. Doctests do not count toward the figure.

## Mocking and stubbing

None. Every example calls the real engine, decoder or bridge entry.

## Test data

The examples copy their values from the committed fixtures and change none of them: `fixtures/grid/one-bar-divisions-5-6.json`, `fixtures/grid/one-seventh-of-a-beat-and-nearest.json` and `fixtures/raw/invalid-tempo-text-abc.json`. No file is added under `fixtures/` or `crates/*/tests/`, so the committed test-data size check (step 3c of `scripts/check.sh`) is unaffected.
