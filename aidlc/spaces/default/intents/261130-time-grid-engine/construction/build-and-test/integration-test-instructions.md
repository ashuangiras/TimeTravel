# Integration Test Instructions — TimeTravel (Standard strategy)

Strategy: **Standard** (`aidlc-state.md` → Test Strategy). Unit tests belong to each unit (`code-generation/unit-test-instructions.md`); this file covers the boundary and cross-unit tests: the library, the command line tool and the compiled WebAssembly bridge agreeing; the contract fixtures; the viewer talking to the real engine through the bridge and its worker in a real browser engine; recorded mode; the delivery check; and the measurements. Every command, count and limit below is taken from `scripts/check.sh`, `scripts/check-recorded.sh`, `scripts/verify-clean-checkout.sh`, `README.md`, `measure/README.md` and the units' `unit-test-instructions.md`; nothing is invented. Nothing was run to write this file.

Where a check ran matters for the verdict. **Node** runs (the compiled bridge in Node, `wasm-guard-check`, the `*.test.mjs` files) and **native Rust tests** are integration evidence, never browser evidence. **Headless Chrome 158** (driven over the DevTools protocol by `measure/*.mjs`) is the only real browser engine this project has run. A target that needs Safari, Firefox after B2, a screen reader, a normal (non-headless) window or a real trap outside headless Chrome and Node can only be `Unverified`.

## 0. Order, prerequisites and limits

1. Tools installed (`build-instructions.md` §2) and `cargo build --workspace --locked` done.
2. `bash scripts/check.sh` first: it builds `dist/viewer` and `dist/viewer-measure`, which every browser script and `check-recorded.sh` need. Do not rebuild `dist/viewer` between it and the browser scripts.
3. Node 22 or later and Google Chrome for every browser command. Run long browser commands under `caffeinate -d -i` (the display sleeps after 10 minutes and stalls frame waits).
4. Every long command gets a time limit; every `measure/` script has a hang guard of its own (`--max-minutes`, default 20, exit 3, never a pass). Never feed a long list through a here-document or here-string of 512 bytes or more (it hangs on this machine).

| # | Boundary | Command | Time limit |
|---|----------|---------|-----------|
| I1 | Library, command line tool, bridge text entry and compiled bridge in Node (step 4 of `check.sh`) | included in `cargo test --workspace --locked`; alone: `cargo test -p timetravel-cli --test agreement --locked` | 900 s |
| I2 | The real-trap and failed-start guard in Node | `bash scripts/wasm-guard-check.sh` (step 4 of `check.sh`) | 300 s |
| I3 | The 821-request matrix on three surfaces and the 24,000/24,001 check (step 4c of `check.sh`) | the two named commands in §1 | 90 s expected, 600 s limit |
| I4 | Engine against the independent reference model; U1 compatibility | `cargo test -p timetravel-engine --test reference_model --locked`; `cargo test -p timetravel-engine --test compat --locked` | 600 s each |
| I5 | Viewer through the bridge and its worker, in Chrome | `caffeinate -d -i node measure/browser-checks.mjs --max-minutes 20` | 1,500 s |
| I6 | Recorded mode against live | `caffeinate -d -i bash scripts/check-recorded.sh` | 1,800 s |
| I7 | The delivery path from a fresh clone | `scripts/verify-clean-checkout.sh <commit>` | 2,400 s |
| I8 | Measurements (engine, bridge, viewer, command line tool) | §6 | per command |

## 1. Library, command line tool and bridge: the cross-surface matrix

**What it proves (NFR2.1 of U1, U3, U4):** the library, the real `timetravel` program (as a process) and the compiled bridge (in Node) return the same full document for the same request, byte for byte, and the same error for the same bad input; every error is the intended error before it is compared.

Agreement (also part of `cargo test --workspace --locked`):

```bash
cargo test -p timetravel-cli --test agreement --locked
cargo test -p timetravel-cli --test process --locked
cargo test -p timetravel-contract --test error_matrix --locked
```

Expected: all pass. `agreement.rs` runs every `fixtures/grid/` example, every raw error case in `fixtures/raw/`, the three `nesting-depth-*` cases, the exact-cap request (1,048,576 bytes: accepted by tool and bridge), the one-byte-over and multibyte over-cap requests (`request-bytes`), tempo 121 (a result on all three surfaces), the argument refusals, with the expected document proved first. The Node run is bounded (300 s); each `timetravel` process wait is bounded at 60 s (10 s in `process.rs`); a hung child is killed and reaped. `error_matrix` requires every reachable (code, rule or limit) pair to have a case and every case to name a documented pair, in both directions.

**Step 4c, the two named commands** (the only way to run these `#[ignore]`d tests; never `--ignored` for the whole workspace, which also runs the fixture-writing tests):

```bash
cargo test -p timetravel-cli --test matrix --locked -- --ignored
cargo test -p timetravel-engine --test reference_model --locked -- --ignored --exact model_agrees_on_divisions_24000_and_24001
```

Expected: command 1 prints exactly one `test result:` line reading `ok. 7 passed; 0 failed` (`MATRIX_TEST_COUNT=7`); command 2 prints exactly one line reading `ok. 1 passed; 0 failed`. A count of zero, a renamed test, a filter that matches nothing, or a second `test result:` line fails the step. Step 4c is expected in **90 seconds or less** (a measured expectation, not a gate; U4 NFR3.4).

The matrix (`fixtures/matrix/requests.jsonl`, manifest `fixtures/matrix/manifest.json`) holds **821 requests**: 18 worked examples, 400 NFR2 requests (sample rates 44.1, 48, 88.2, 96 and 192 kHz; tempos 20 to 400 BPM including fractional; near the origin and hundreds of bars in; meters 4/4, 3/4, 6/8 grouped 3+3 with a dotted-quarter tempo, and 7/8 grouped 2+2+3), 400 seeded and 3 deliberately refused. A coverage check fails if a sample rate, tempo band, meter, start-bar position or division group is dropped. Divisions **24,000 and 24,001** (120 BPM, 4/4, 48 kHz, one bar; 96,000 positions, about 25 MB) are compared at run time against the independent model (engine half, `fixtures/matrix/divisions-24000-24001.json`) and against the real program and bridge (CLI half); the owner approved this runtime comparison instead of recorded files (AC6.2.2 exception). Both halves assert the same request file's content. The 25 MB result is never committed; the bridge's answer goes through a scratch file under `target/agreement/matrix/` that the test clears and removes. A difference is reported as line number, section (`worked-examples`, `nfr2-matrix`, `seeded`, `deliberately-refused`), surface, both lengths and the first differing offset (not the whole text).

Failure handling: a missing Node, `wasm-bindgen` or wasm32 target fails with the fix named; it never skips.

## 2. Contract fixtures

| Data | Check | Expected |
|------|-------|----------|
| `fixtures/grid/` (4 U1 files + 12 added in U4; request and expected result each) | `cargo test -p timetravel-engine --test reference_model --locked` and `--test compat`, `--test fixtures` | every committed file equals what the independent reference model writes; the engine on the decoded and the typed path equals the record; the four U1 files are pinned by digest (`fixtures/compat/frozen-fixtures.sha256`); each added file is at most **60,000 bytes** |
| `fixtures/raw/` (raw error inputs, including the two limit regressions: tempo `0000000120`, and 65 division entries reducing to {5, 6}; `nesting-depth-*`; `invalid-tempo-text-abc`, `not-yet-supported-frame-rounding-floor`, `large-integer-sample-rate`) | `cargo test -p timetravel-cli --test agreement --locked`, `cargo test -p timetravel-engine --test compat --locked` | each gives its documented error on all three surfaces; both limit regressions give `limit-exceeded`; the 65-entry request never matches the {5, 6} success fixture |
| `fixtures/compat/` (what unchanged U1 answered at `17bf5b0`) | `cargo test -p timetravel-engine --test compat --locked` (also in `check.sh` step 4) | regenerated variants (rounding omitted and `nearest` as separate groups) equal the observed U1 answers: every request U1 accepts, the engine accepts with the same result |
| `fixtures/viewer/` (2 pinned-tile fixtures for recorded mode) | `cargo test --locked -p timetravel-viewer-core -p timetravel-viewer --features recorded` | each equals the engine library's answer for its request |
| Committed test data size | `check.sh` step 3c | total of `fixtures/` and non-source files under `crates/*/tests/` at most **2,000,000 bytes**; required files `fixtures/matrix/requests.jsonl`, `fixtures/matrix/manifest.json`, `fixtures/compat/groups.json`, `fixtures/compat/variants.json`, `fixtures/compat/frozen-fixtures.sha256` present and non-empty (472,139 bytes at B4) |
| Recorded lookup | `cargo test -p timetravel-contract --test recorded --locked -- --nocapture` | all pass (S8 to S13, numeric order of divisions, the four build-failure kinds, the 64-entry limit before deduplication, no panic); prints the set build time and the mean lookup time: expected one-time build **well under 50 ms**, lookup **well under 1 ms** (an expectation, not a gate) |
| Half-open range (project carry-forward) | engine `range` tests (in `cargo test --workspace --locked`) | 128 quarter-note BPM, 4/4, 44.1 kHz: bar 1 = frames 0 to 82,687, bar 2 = frames 82,688 to 165,374; adjacent queries do not overlap or leave a gap |
| Contract documents in step with code | `cargo test -p timetravel-contract --test vocabulary --locked` | the documented rule `unexpected-argument` is produced and no undocumented rule exists |

To regenerate the twelve added recorded files on purpose (not part of any check; never rewrites the four U1 files): `cargo test -p timetravel-engine --test reference_model --locked -- --ignored --exact regenerate_recorded_examples`.

## 3. Engine, bridge and viewer through the real bridge in a browser (Chrome only)

`caffeinate -d -i node measure/browser-checks.mjs --max-minutes 20` drives headless Chrome with real mouse, wheel and key events against `dist/viewer` and `dist/viewer-measure` (it starts its own server on `127.0.0.1`). The viewer calls the real engine through the bridge in a module Web Worker.

Expected: exit 0; every check reported `PASS`; none `FAIL`; a `GAP` (partial observation) or `SKIP` is listed as unverified, never passed. The count was **96 of 96** at B7 and B8 (the script prints the real count; record it). Content: the key table, focus line and announcement counts, the two-span walkthrough on shipped controls (four real `+` presses to about 164 frames, then Down five times, Right, Right, Left, Left; scenarios 36, 37), pointer and wheel anchoring, density/unavailable/waiting/over-budget states, the round trip through the worker, requests and storage (every request goes to `127.0.0.1`; seven storage surfaces empty), console output (only the bridge guard may write), announcements, the real worker trap (X4: a hand-assembled `unreachable` module inside the real module worker, tempo 77) and a worker start failure (X5: the server answers 500 for the `.wasm` file), the injection scenarios IJ1 to IJ9 (`__ttInject`, never armed in performance runs), the accessibility checks AX-01 to AX-29 that Chrome can run, the Q9 acceptance case (frame 4,800 for the 1/5-beat tick and 4,000 for the 1/6-beat tick, each selectable separately, by click and by keyboard), and the contrast helper (WCAG AA is a design aim, never a pass or fail check).

Limits and honesty: these run in headless Chrome 158 only. Safari, Firefox after B2 (including AX-15, AX-27/28, AX-29, module-worker support, pointer and wheel), VoiceOver and other screen readers, normal windows, a real trap outside headless Chrome and Node, and the 164-frame manual walkthrough stay **Unverified**; the scripted two-span check is the shipped-control Chrome version of it, not the manual one. A `--browser firefox` run exists but Firefox has not been run since B2.

The Node guard check (`bash scripts/wasm-guard-check.sh`, part of `check.sh` step 4) is **Node evidence**: the viewer's real bridge guard against a real WebAssembly trap and real failed starts, 4 scenarios plus the JavaScript case list of the two worker cores (61 Node guard cases counted at B5). It is not a browser result.

## 4. Recorded mode against live

```bash
caffeinate -d -i bash scripts/check-recorded.sh
```

Run after `bash scripts/check.sh` (it stops, naming `bash scripts/check.sh`, when `dist/viewer` is missing or older than the sources). Steps, in order, each under a hang guard (`TT_RECORDED_TIMEOUT`, default 900 s, coverage 1,800 s): `stale-build`, `tools`, `cli-build`, `recorded-build`, `native-tests` (the two viewer crates with the feature on), `clippy` (native and wasm32, `-D warnings`), `marker-proof` (the marker check must fail on a planted string and a planted fixture name and pass on `dist/viewer`), `test-variant`, `browser` (`node measure/recorded-checks.mjs`) and `coverage` (reported, not gated).

Expected: exit 0 and a last line `PASSED` (a seam run ends `SEAM RUN, NOT A REAL RUN`, which is not a pass); the summary says `Browser checks: ran`; **13 of 13** browser checks (R1 to R13) at B8; steps before coverage within the ten-minute aim (a measured target: 2 min 50 s at B8); a report under `target/check-recorded/`. Exit 1 = a step failed (named), 2 = usage, 3 = browser steps not run (no Chrome), never a pass. What it proves in headless Chrome: at `/?recorded` no bridge loader, worker, client core or engine module is ever requested, on a hit or a miss; recorded and live inspector values for frames 4,000 and 4,800 are equal; each kind of miss keeps what is shown, raises one alert and writes the exact request once to the console; the banner says "RECORDED RESPONSE" in words in every state and is not a live region; the plain address is live; a late loader (held 1.5 s) and a failed loader (HTTP 500) behave; a set that cannot be built never falls back to the engine; the shipped viewer holds none of the recorded texts or fixture names (`scripts/check-shipped-markers.sh`, run by `check.sh` step 3). Together with the 96 shipped checks this is the 109 Chrome checks, in headless Chrome 158 only.

Shell and Node tests of the scripts themselves (no browser needed): `bash scripts/test-check-shipped-markers.sh`, `bash scripts/test-check-recorded.sh`, `node --test measure/make-fixture.test.mjs measure/contrast.test.mjs measure/hang-guard.test.mjs measure/delivery-smoke.test.mjs measure/recorded-checks.test.mjs` (83 of 83 Node tests at B8; shell 18, 35 and 28 cases).

## 5. The delivery check

```bash
scripts/verify-clean-checkout.sh [--skip-setup] [--skip-browser] [--repo <path>] [<commit>]
```

Run it **with no omit option** on the exact commit to verify (the candidate, then the merged `main` commit). It clones that commit into `target/verify-clean-checkout/<commit>-<UTC timestamp>/work` with its own empty `target/` and runs ten timed steps: 1 environment (versions, no Cargo configuration from a parent folder or the environment, free disk of at least 15 GB, system tools), 2 clone, 3 README parity (every command of the README's marked blocks found word for word; every marked block is a command the check runs), 4 set up, 5 build, 6 the command line run (exit 0, empty standard error, one result line, frames 0 to 96,000, first nonzero ticks at frames 4,800 and 4,000), 7 viewer build, 8 serve on `127.0.0.1:8080` (after checking nothing listens there), 9 browser smoke (headless Chrome: empty state; **Update grid** draws the default grid; empty console for page and worker; every request to `127.0.0.1` for a viewer file; no storage used), 10 cleanup (stops only its own server, removes the clone, working tree unchanged). Each step has a hang guard of 900 s (`TT_VERIFY_SETUP_TIMEOUT`, `..._BUILD_...`, `..._CLI_RUN_...`, `..._VIEWER_BUILD_...`, `..._SERVE_...`, `..._SMOKE_...`).

Expected: last line `Result: passed`, `Full run: yes`, exit 0; the report `target/verify-clean-checkout/<commit>-<UTC timestamp>.txt` records downloads **allowed** and downloads that **occurred** apart. `Result: passed with omitted step: <name>` (exit 0) is **not** accepted evidence; `FAILED at step <n> <name>` (1), usage (2) and `NOT A PASS: step <name> not run` (3) fail. Step times are recorded, not gated. The clone verifies the exact commit; the source checkout's uncommitted files (the record, the hook-written audit file) are not part of what is verified, so record both conditions apart. The script's own tests (a scratch repository under `target/`, no network, no Chrome): `bash scripts/test-verify-clean-checkout.sh` (every case passes, tree unchanged), `node --test measure/delivery-smoke.test.mjs`.

## 6. Measurements (measured targets, not gates)

All measurement figures are reported with the machine, macOS, Rust, Chrome version and run mode, the build, run counts, p50 and p95 by nearest rank, and the commit the binary or build came from. Browser and native timings are kept apart and never subtracted from each other. Performance targets here are **measured targets, not gates**: the verdict is `Met` or `Not Met` on the measured figure, and a miss is recorded with a proposed fix, never by lowering the target.

| Measurement | Command | Run counts | Targets (provisional ones were approved by the owner) |
|-------------|---------|------------|-------------------------------------------------------|
| Native engine, cases a, c to i | `cargo run --release -p timetravel-measure -- --all` | 500 after 100 (a); 50 after 10 (c to f, h, i); 100 after 20 (g) | typical (a) p95 under 50 ms; c, e, f p95 at most 500 ms; d at most 60 ms; g at most 10 ms |
| Native case b (forced wide) | `cargo run --release -p timetravel-measure --features force-wide --target-dir target/measure-native-wide -- --case b` | 500 after 100 | p95 at most 1 ms |
| Native peak memory per case | `for c in c d e f; do /usr/bin/time -l target/release/timetravel-measure --case $c --once; done` | one process per case | recorded, no limit |
| Bridge in Chrome, cases a to g | `bash scripts/build-bridge-module.sh && bash scripts/measure-bridge-wide.sh`, then `caffeinate -d -i node measure/page-report.mjs --cases a,b,c,d,e,f,g` | as native | a p95 under 50 ms; c, e, f at most 1,000 ms; d at most 150 ms; g at most 20 ms; b at most 2 ms |
| Window latency and worker start-up, first visible ticks, memory | `caffeinate -d -i node measure/window-latency.mjs --native` and `... --only memory` | (a) 200 after 20; (b), (c) 50 after 5 | first visible ticks p95 100 ms; warm full-budget worker round trip p95 25 ms; cold worker start-up p95 150 ms; memory recorded |
| Frame rate (workloads 1, 2, 3, 4a, 4b) | `caffeinate -d -i node measure/frame-rate.mjs --max-minutes 20` | 3 runs of at least 600 frames | about 60 FPS; the B7 baseline is 60.0 FPS, p95 16.7 to 16.8 ms, 0 frames over 20 ms |
| Frame rate, keyboard workloads 5 and 6 | `caffeinate -d -i node measure/frame-rate.mjs --workloads 5,6 --max-minutes 20` | 3 runs of at least 600 frames | 60 FPS held-key pan and keyboard zoom |
| U1 baseline (three Zoom in presses) | `caffeinate -d -i node measure/frame-rate.mjs --baseline --max-minutes 10` | per script | recorded baseline |
| Keyboard latency | `caffeinate -d -i node measure/keyboard-latency.mjs` | 40 presses over 2 fresh pages; 50 waiting runs after 5 | key on loaded data p95 34 ms; key that waits for a window p95 100 ms |
| Command line tool end to end | `cargo build --release -p timetravel-cli`, then `cargo run --release -p timetravel-measure --bin cli_measure` | typical 200 after 20; c, e, f 30 after 3; g 100 after 10 | baseline with no target and no verdict |
| New searches, native | `cargo test -p timetravel-viewer-core --release --test search_timing -- --ignored --nocapture` | 1,000 after 100 | baseline, no target |
| Shipped wasm size | `ls -l dist/viewer/*_bg.wasm` | 1 | reported beside 1,267,498 bytes with the difference explained; not a gate |

Known: frame-rate workload 3 (the heaviest Fit view) read missed at a rounded 60.0 FPS in two of three runs on `c0aeeb2` and met in the third and on `88f43d4`; cause not found; a target, not a gate. Rebuild `timetravel` in release mode before every CLI measurement and record the commit beside the figures (`cli_measure` only checks the binary exists). Many heavy requests in a row keep several GB resident: use `--once` for peak memory.

## 7. Coverage expectations for integration tests

Integration tests have no percentage of their own. The only coverage floor is **80% line coverage on the engine, `EngineApi`, the shared contract and the decoder** (`cargo llvm-cov test -p timetravel-contract -p timetravel-engine -p timetravel-cli -p timetravel-bridge -p timetravel-viewer-core --locked --ignore-filename-regex 'crates/timetravel-(cli|bridge|viewer-core|viewer|measure)/' --fail-under-lines 80`, step 5 of `check.sh`); the cross-surface files are verified by their tests, not by the percentage. Viewer-core and viewer-with-`recorded` coverage is **reported, not a gate**. The approved acceptance checks (the one-bar cross-surface case, frames 4,000 and 4,800 selectable by click and by keyboard, the half-open range example, the Q9 case) are required independently of the percentage.

## 8. Test data and environment

Data is under `fixtures/` (grid, raw, compat, matrix, viewer) and `measure/case-*.json` (cases a to i, listed in `measure/cases.txt`); nothing large is committed. Scratch output goes under `target/` (git-ignored). Every check that starts a process uses fixed arguments and no shell; every server binds `127.0.0.1` only. The measure scripts print the Chrome version and run mode (headless or headed, window, device pixel ratio, track width); `docs/browser-support.md` is the one record of which browser, version, run mode, date and commit were actually run, and keeps every other item marked unverified.

## 9. Not covered by integration tests (carried forward as Unverified)

Safari (including 27.2, AX-31); Firefox after B2 (module-worker support, AX-15, AX-27/28, AX-29, pointer and wheel); VoiceOver and every other screen reader; normal non-headless windows; a real WebAssembly trap outside headless Chrome and Node; the 164-frame manual walkthrough by a person; any system other than Apple-silicon macOS.
