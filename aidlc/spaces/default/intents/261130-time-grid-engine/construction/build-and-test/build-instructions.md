# Build Instructions — TimeTravel (all units, U1 to U8)

How to install the tools, set up the environment, build every artifact and verify the build, from the repository root `/Users/angirasa/TimeTravel`. Every command and value below comes from the real files: `README.md` (the delivery path), `scripts/setup-tools.sh`, `scripts/tool-versions.env`, `rust-toolchain.toml`, `Trunk.toml`, `scripts/check.sh`, `scripts/check-recorded.sh`, `scripts/verify-clean-checkout.sh` and `measure/README.md`. Nothing was run to write this file; the Step 9 run records what actually happens.

Code under test: main tip `3ead3d0` (documents only on top of `e9f690c`, the verified code commit of B8). Verified platform: Apple-silicon macOS only. Every other system is unverified (README, "Prerequisites").

## 1. Prerequisites

| Need | Version / rule | Where it is fixed |
|------|----------------|-------------------|
| macOS on Apple silicon | the only verified platform (the record: Apple M1 Pro, macOS 26.7.3) | README "Prerequisites", `docs/browser-support.md` |
| `rustup` | any current; install from <https://rustup.rs>. Current rustup (1.28 and later) does **not** install the toolchain `rust-toolchain.toml` names on first use, so the setup script installs it explicitly | `scripts/setup-tools.sh` header |
| Rust toolchain | `1.93.1`, profile `minimal`, components `rustfmt clippy llvm-tools-preview`, target `wasm32-unknown-unknown` | `rust-toolchain.toml` and `RUST_TOOLCHAIN`, `RUST_COMPONENTS`, `RUST_WASM_TARGET` in `scripts/tool-versions.env` (the two must be equal; `check.sh` step 0 reports a mismatch) |
| `cargo-llvm-cov` | `0.9.2` (`CARGO_LLVM_COV_VERSION`) | `scripts/tool-versions.env` |
| `wasm-bindgen-cli` | `0.2.130` (`WASM_BINDGEN_VERSION`), and it must equal the `wasm-bindgen` library version in `Cargo.lock` exactly | `scripts/tool-versions.env` |
| Trunk | `0.21.14` (`TRUNK_VERSION`), the newest release that builds with the pinned toolchain (0.22 needs Rust 1.96.1 or later) | `scripts/tool-versions.env` |
| Node | 20 or later for the WebAssembly agreement check and the guard check (`NODE_MIN_MAJOR=20`); **22 or later** for the `measure/` tools, the delivery browser smoke and the recorded checks. The record was made with Node v26.3.0 | `scripts/tool-versions.env`, README, `measure/README.md` |
| System tools | `git`, `lsof`, `curl`, `node`, `shasum`, `ps`, `df` (the delivery check uses them); `caffeinate` for long browser runs | README "Prerequisites" |
| Google Chrome (current) | **only** for the browser scripts, the delivery browser smoke and the recorded checks; the build, the command line tool and the server need no browser. Recorded runs: headless Chrome 158. `TT_VERIFY_CHROME` names a Chrome that is not at `/Applications/Google Chrome.app/Contents/MacOS/Google Chrome` | README, `scripts/check-recorded.sh` |
| Network | needed once for setup (`rustup` contacts the Rust distribution server even when the toolchain is installed) and for any crate Cargo's cache does not hold. After that `check.sh` runs offline | README, `scripts/check.sh` header |
| Disk | about 11 GB free for a build; the delivery check requires 15 GB free (`TT_VERIFY_MIN_FREE_GB` changes it) | README |

All required tools are open source; Chrome is a compatibility test target and test runner, never part of the required toolchain (project rule, `NFR9.1`).

## 2. Install the tools (once per machine)

```bash
scripts/setup-tools.sh
```

It reads `scripts/tool-versions.env` and installs the pinned toolchain with its components and the wasm32 target (`rustup toolchain install 1.93.1 --profile minimal --component rustfmt --component clippy --component llvm-tools-preview --target wasm32-unknown-unknown`), then `cargo +1.93.1 install --locked` for `cargo-llvm-cov 0.9.2`, `wasm-bindgen-cli 0.2.130` and `trunk 0.21.14`, and prints every installed version. It needs the network. `scripts/setup-tools.sh --through <1-4>` installs only what B1 checkpoints 1 to N needed (1: toolchain and cargo-llvm-cov; 3: also the wasm target and wasm-bindgen; 4: also Trunk); the default 4 is everything, and the build needs everything.

Check the tools without installing: `bash scripts/check.sh` runs "Step 0: environment" first and names any missing or mismatched tool (and `scripts/setup-tools.sh`) before it does anything else.

## 3. Environment

- Run every command from the repository root. No environment variable, config file or local service is required.
- **Must be unset or absent** for a faithful build (the delivery check fails on them): `CARGO_TARGET_DIR`, `RUSTFLAGS`, `CARGO_BUILD_*`, and any `.cargo/config.toml` in the working tree or above it.
- Optional switches: `TT_VERIFY_CHROME` (Chrome path), `TT_RECORDED_TIMEOUT` and `TT_RECORDED_TIMEOUT_<STEP>` (hang guards of `check-recorded.sh`, default 900 s, coverage 1800 s), `TT_RECORDED_AIM_SECONDS` (default 600), `TT_VERIFY_*_TIMEOUT` (hang guards of the delivery check, default 900 s each), `TT_VERIFY_MIN_FREE_GB`. `TT_RECORDED_EXTRA_DIR` must **not** be exported in the shell: only the recorded test variant sets it, and `check-recorded.sh` unsets it for the plain recorded build.
- Ports: the viewer server uses `127.0.0.1:8080` (`Trunk.toml`; the delivery check fails before starting anything if something already listens there); the recorded variant uses `127.0.0.1:8081`; the measure scripts start their own servers on `127.0.0.1` (the bridge measurement page on 8090). Nothing listens beyond the loopback address.
- Generated folders `target/` and `dist/` are git-ignored. `dist/viewer` (shipped), `dist/viewer-measure` (measurement variant), `dist/viewer-recorded` and the recorded test variants are build outputs.

## 4. Build commands

| What | Command | Output |
|------|---------|--------|
| Every crate of the workspace (the documented delivery build) | `cargo build --workspace --locked` | `target/debug/`, including `target/debug/timetravel` |
| The release command line tool | `cargo build --release -p timetravel-cli` | `target/release/timetravel` (the build must produce exactly one program, `timetravel`; `check.sh` step 3 proves it) |
| The bridge as its own WebAssembly module (NFR10.12) | `bash scripts/build-bridge-module.sh` | `target/viewer-bridge/` (`timetravel_bridge.js`, `timetravel_bridge_bg.wasm`). It checks that `wasm-bindgen --version` is `wasm-bindgen 0.2.130`, then runs `cargo build -p timetravel-bridge --target wasm32-unknown-unknown --release --locked` and `wasm-bindgen --target web --no-typescript --out-name timetravel_bridge`. Trunk runs it as its `pre_build` hook, so `trunk build` builds both modules. |
| The shipped viewer (release) | `trunk build --release --offline --locked` | `dist/viewer` (the build `check.sh` judges). `trunk serve --offline` builds a debug build into the same folder and serves it on `127.0.0.1:8080` |
| The measurement variant of the viewer (draw count, `tt:` marks, `__ttMeasure`, `__ttInject`; never shipped) | `trunk build --release --offline --locked --features measure --dist dist/viewer-measure --html-output index.html crates/timetravel-viewer/index-measure.html` | `dist/viewer-measure` |
| The **`recorded`** variant (developer only, answers from recorded fixtures; never shipped) | `trunk build --release --offline --locked --features recorded --dist dist/viewer-recorded --html-output index.html crates/timetravel-viewer/index-recorded.html` | `dist/viewer-recorded`. Serve it with `node measure/serve.mjs --root dist/viewer-recorded --port 8081`; `http://127.0.0.1:8081/` is live, `/?recorded` is recorded. `scripts/check-recorded.sh` builds this and its test and broken-set variants itself |
| Forced-wide bridge (measurement only, case b) | `bash scripts/measure-bridge-wide.sh` | `target/bridge-measure/pkg/` (checks the output holds `TT_FORCE_WIDE_MARKER`) |
| Native measurement programs | `cargo build --release -p timetravel-measure` (or `cargo run --release -p timetravel-measure ...`) | `target/release/timetravel-measure`, `cli_measure`, `compat_observe` |

Order that matters: `bash scripts/check.sh` builds `dist/viewer` and `dist/viewer-measure`; `scripts/check-recorded.sh` and every `measure/` browser script need those folders current. Run `check.sh` first, then the others, and do not rebuild `dist/viewer` in between.

Full local check (format, lint, build, tests, cross-surface matrix, engine coverage), the registered verification command:

```bash
bash scripts/check.sh
```

Its steps, in order: 0 environment, 1 format (`cargo fmt --all --check`), 2 lint (`cargo clippy --workspace --all-targets --locked -- -D warnings`, plus the bridge and the viewer, with and without `--features measure`, for `wasm32-unknown-unknown`), 2b lint of the engine with `force-wide`, 3 build (workspace, release CLI, bridge for wasm32, the viewer and the measurement variant with Trunk, the shipped-build marker checks), 3b dependency confinement, 3c test-data size and presence, 4 tests (`cargo test --workspace --locked` and `scripts/wasm-guard-check.sh`), 4b engine tests with `force-wide`, 4c the cross-surface matrix, 5 coverage (`cargo llvm-cov test ... --fail-under-lines 80`). It stops at the first failure, names the step and exits non-zero; it prints each step's time and the total. Aim about five minutes; recent runs took 6 min 24 s to 8 min 33 s (aim missed, a measured target, not a gate).

## 5. Build verification

A build is good when all of these hold (Step 9 records each):

1. `cargo build --workspace --locked` exits 0 and `target/debug/timetravel` exists.
2. `bash scripts/check.sh` ends with `check: PASSED`, exit 0; step 3 reports "shipped viewer (dist/viewer) contains none of the measurement names ...; the measurement build contains every one", "the shipped viewer does not contain the test-only guard_check module" and the shipped-marker script passes; step 3 also reports that `cargo build --release -p timetravel-cli` builds only the `timetravel` program and that the viewer crate declares no default feature.
3. Files exist: `dist/viewer/index.html`, `bridge-loader.js`, `bridge-loader-core.js`, `bridge-client-core.js`, `bridge-worker.js`, `bridge-worker-core.js`, `bridge/timetravel_bridge.js`, `bridge/timetravel_bridge_bg.wasm`; and in `dist/viewer-measure` the same with `bridge-loader-measure.js` and `bridge-worker-measure.js` in place of the first and fourth.
4. Command line smoke (README delivery step "cli-run"): exit 0, nothing on standard error, one result line, range frames 0 to 96,000, first nonzero ticks at frame 4,800 (1/5 beat) and 4,000 (1/6 beat):
   `printf '%s' '{"version":"0.1","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":1,"divisions":[5,6]}' | cargo run -q -p timetravel-cli --bin timetravel`
5. Serve smoke: `trunk serve --offline` listens on `127.0.0.1:8080` only; <http://127.0.0.1:8080/> shows the viewer; **Update grid** draws the default grid.
6. Recorded build (separate from `check.sh`, which says nothing about it): `bash scripts/check-recorded.sh` exits 0 with "Browser checks: ran" (exit 3 means no Chrome: never a pass).
7. The delivery check from a fresh clone: `scripts/verify-clean-checkout.sh [<commit>]` with no omit option ends `Result: passed` and `Full run: yes`.

The viewer is built with the committed `Cargo.lock` (`--locked` everywhere); the first build fetches missing crates, then runs offline.

## 6. Troubleshooting

| Symptom | Cause and fix |
|---------|---------------|
| `check.sh` step 0 names a missing tool or a version mismatch | Run `scripts/setup-tools.sh` (network). Rust 1.93.1 must appear in both `rust-toolchain.toml` and `scripts/tool-versions.env` |
| rustup does not install the toolchain on first `cargo` use | Expected with rustup 1.28 and later; `scripts/setup-tools.sh` installs it explicitly |
| `build-bridge-module: wasm-bindgen is 'X', expected 0.2.130` | The CLI and the `wasm-bindgen` library in `Cargo.lock` must match exactly; reinstall with `scripts/setup-tools.sh` |
| Trunk 0.22 or newer fails to build | It needs Rust 1.96.1 or later; keep Trunk 0.21.14 |
| `trunk build --offline` still downloads something | Known: build and serve may download through the Trunk pre-build hook even with `--offline`; the delivery check records downloads **allowed** and downloads that **occurred** apart. The cli-run download reading is not observable because of `cargo run -q` |
| `check-recorded.sh` stops at `stale-build` naming `bash scripts/check.sh` | `dist/viewer` is missing or older than the sources; run `bash scripts/check.sh` again, then `check-recorded.sh` |
| `check-recorded.sh` exit 3 | No Chrome found, or a check could not observe what it claims; set `TT_VERIFY_CHROME`. Never a pass |
| Delivery check fails before anything starts | Something already listens on `127.0.0.1:8080` (stop it), or free disk is under 15 GB, or `CARGO_TARGET_DIR`, `RUSTFLAGS`, `CARGO_BUILD_*` or a parent `.cargo/config.toml` is present |
| Delivery check ends `NOT A PASS: step <name> not run` (exit 3) | A step could not run, for example no Chrome; fix the cause and run again. `--skip-setup` and `--skip-browser` give "passed with omitted step", which is not accepted as release evidence |
| A shell command hangs when fed a long list | On this machine a here-document or here-string of **512 bytes or more hangs**. Never feed unbounded lists through one: loop over a variable or read a file. Give every long run a time limit |
| A browser run stalls, or `frame-rate.mjs` stops with "no animation frame in 10000 ms: the page is not drawing" | The display sleeps after 10 minutes without user activity and stalls frame waits. Run long browser runs under `caffeinate -d -i`, for example `caffeinate -d -i node measure/browser-checks.mjs`. Every measure script carries a hang guard (`frame-rate.mjs` waits 10 s per frame and stops after `--max-minutes`, default 20; `browser-checks.mjs` and `recorded-checks.mjs` have `--max-minutes`, default 20; both exit 3, never a pass) |
| `cargo test --workspace` ran but U7 tests did not | The `recorded` feature is not compiled by `check.sh`; run `cargo test --locked -p timetravel-viewer-core -p timetravel-viewer --features recorded` or `check-recorded.sh` |
| `--ignored` ran fixture-writing tests | Never use `--ignored` workspace-wide. Use the two named commands of `check.sh` step 4c (see `integration-test-instructions.md`) |
| A new committed fixture breaks the shipped-marker check | The marker script lists fixture names; before adding a committed fixture check that the marker script lists still pass |
| `scripts/check.sh` exceeds five minutes | Known and reported (6 min 24 s to 8 min 33 s); slowest steps are coverage, tests and the matrix. A measured target, not a gate; nothing is dropped to save time |
| Many heavy requests in a row keep several GB resident | macOS does not return freed pages at once; use `--once` per case for the peak-memory figure (`measure/README.md`, section 1) |
| Cold rebuild is slow or disk fills | A build needs about 11 GB; `target/` may be removed and rebuilt (`dist/` too) |
