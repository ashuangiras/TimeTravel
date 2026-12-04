# Checkpoint Evidence — u7-viewer-recorded-mode (Bolt 8)

Candidate commit: `c0aeeb2320b12cf92b68e01fb0ff5530624cc6d3` (`c0aeeb2`), branch `bolt-8-u7-viewer-recorded-mode`, from `main` at `0602d2c`. It follows the review-fix commit rule: the first candidate `88f43d4` was returned NOT-READY by the independent review (iteration 1) and `c0aeeb2` is the fix (see "Review iteration 1"). Machine: Apple M1 Pro, macOS 26.7.3, Rust 1.93.1, Trunk 0.21.14, wasm-bindgen 0.2.130, cargo-llvm-cov 0.9.2, Node v26.3.0, Google Chrome 158.0.8127.108 **headless**. Date: 2026-12-03. Every run below had a time limit; none was stopped by it except the one noted under "A stalled frame-rate run".

## Test-first record

| Commit | Content | Red / green |
|--------|---------|-------------|
| `2eafc49` | skeleton and every new test | native with the feature on: 95 of 107 new failing on behaviour (7 guards already held, 5 ignored); Node: 64 failing; shell: 26 of 26 failing |
| `7016bc5` | name rule, `build.rs`, core logic, `make-fixture.mjs`, pin fixtures, page-side logic | native 614 of 615 passing (the banner source guard waited for the page) |
| `88f43d4` | page, live-path wait, refactors, `recorded-checks.mjs`, marker script, `check-recorded.sh`, README | everything green (first candidate) |
| `c0aeeb2` | review fixes: tests first (3 marker cases hung at the 20 s guard, 8 stale-build cases and the seam, report-name and re-selection cases red), then the fixes | everything green (candidate) |

## Results on the candidate `c0aeeb2`

| Check | Command | Result | Time |
|-------|---------|--------|------|
| Format | `cargo fmt --all -- --check` | clean (agent run; clean on `88f43d4` by me) | — |
| Lint | clippy `-D warnings`, feature off, on, wasm (off, `recorded`) | clean (agent run) | — |
| Rust tests, feature off | `cargo test --workspace --locked --offline` | 906 passed, 0 failed, 11 ignored (unchanged; agent run) | — |
| Rust tests, feature on | viewer-core and viewer with `recorded`, `--no-fail-fast` | 620 passed, 0 failed (agent run; I ran the equivalent on `88f43d4`: 1,012 across the workspace) | — |
| Node | `node --test measure/*.test.mjs` | 83 of 83 (agent run; mine on `88f43d4`) | 8 s |
| Shell | the three `scripts/test-*.sh` | 18 of 18, 35 of 35, 28 of 28 (agent run) | — |
| `check.sh` | `bash scripts/check.sh` | **PASSED**; engine coverage 97.69 % (floor 80 %) | **6 min 39 s** (aim about 5 min: missed, reported; steps unchanged apart from the marker call, which is part of step 3, 28 s together with the build; on `88f43d4` step 3 was 32 s) |
| Shipped viewer in Chrome | `node measure/browser-checks.mjs --max-minutes 20` | **96 of 96 passed** | about 5 min 30 s |
| Frame rate | `node measure/frame-rate.mjs --max-minutes 20` | p95 16.7 to 16.8 ms. 60.0 FPS "met" on workloads 1, 2, 4a, 4b. **Workload 3 (heaviest Fit view): "missed" at a rounded 60.0 FPS in two of its three runs on `c0aeeb2` (the full run and one of two repeats), "met" in the third; "met" on `88f43d4`.** Not a gate; cause not found | about 5 min per full run |
| Shipped Wasm size | `ls -l dist/viewer/*.wasm` | **1,268,050 bytes** (B7 1,267,498; +552); engine module 311,899 bytes as before | — |
| Unchanged files | `git diff --name-only 0602d2c c0aeeb2` over the engine, bridge, contract, loader and client files, shipped `index.html`, `fixtures/grid/`, `Trunk.toml`, `tool-versions.env`, `setup-tools.sh`, `verify-clean-checkout.sh` | empty | — |
| Recorded check | `bash scripts/check-recorded.sh` | **PASSED**; 13 of 13 browser checks; report `target/check-recorded/report-c0aeeb2-20261203T231948Z.txt` | steps before coverage **2 min 50 s** (aim 10 min: within); coverage 1 min 31 s timed apart; whole script **4 min 23 s** |
| Delivery check | `scripts/verify-clean-checkout.sh c0aeeb2` | **Full run: yes**, all ten steps passed | 4 min 31 s |

## What you asked to see

| Request | Evidence |
|---------|----------|
| `/?recorded` loads no bridge loader, worker or engine Wasm on a hit or a miss | Chrome checks R1, R2, R4, R5, R6, R7, R13: each reports "5 requests (page 5, none for the engine)" and 7 of 7 storage surfaces inspected; R12 (the broken set) reports no engine request; R9 is the control: the plain address of the same build makes 7 engine requests (loader, worker, engine module). R1 to R9 were read in a direct run on `88f43d4`; on `c0aeeb2` the report holds 13 passed, 0 failed, 0 not run |
| Immediate Update grid with a delayed loader at the plain address | R10: the loader held about 1.5 s; the first Update grid waited and the grid arrived after about 1.6 s with no failed-start message |
| Failed loader at the plain address | R11: HTTP 500 on the loader; the existing failed-start message "The engine could not start in the browser. Reload the page to try again. (internal-failure)"; the page stayed responsive |
| Pin miss and membership miss tested separately | native `recorded_miss.rs` (scenario 10 for the pin miss, scenario 10b for the membership miss with the pinned tile made complete first); Chrome R6 covers the pin miss |
| A retained selection keeps its original source label | native `recorded_selection.rs` (across eviction, a missed Update and a kept-selection Update); Chrome R4 (source line kept after misses), R6 and R13 (two labels, "Also from" line, a miss that left both labels unchanged) |

## Review iteration 1 (NOT-READY, then fixed)

The reviewer (aidlc-architecture-reviewer-agent) returned **NOT-READY** on `88f43d4`: one major and seven minor findings, in `reviews/review-01.md`.

| Finding | Handling in `c0aeeb2` |
|---------|------------------------|
| Major: `check-shipped-markers.sh` here-document loops hang at 512 bytes or more on this machine; the name list was 445 bytes | `for` loops over a variable; three new cases with about 3,000 bytes of names under a 20 s guard (hung before, pass after); no `<<` left in the U7 scripts |
| Minor 1: a seam run ended "PASSED" | ends "SEAM RUN, NOT A REAL RUN"; tested |
| Minor 2: the report was a fixed name | `report-<shortcommit>-<UTC>.txt`; the old `report.txt` dropped |
| Minor 3: unused variables, SC2120 | removed; shellcheck shows only a pre-existing style note and an info note |
| Minor 4: the stale-build check covered `crates/` only | now `crates/`, `fixtures/`, Cargo files, `Trunk.toml`, `rust-toolchain.toml`, the bridge build script and `tool-versions.env`; one test per input class |
| Minor 5: the once-per-selection alert was never reset | reset when the pinned position changes or is cleared (spec X4: "once per selection"); new native test, red first |
| Minor 6: no plain test that the planner's pin request equals the fixtures | `recorded_pin_requests.rs`, three non-ignored tests |
| Minor 7: the marker call's share of the missed `check.sh` aim | the marker call runs inside step 3 (28 s with the build); it is not the cause of the missed aim (coverage, 2 min 39 s, and the three test steps are) |

Re-review of `c0aeeb2` is the second iteration.

## A stalled frame-rate run

The first frame-rate attempt (on `88f43d4`) stopped during the third workload with "no animation frame in 10000 ms: the page is not drawing" (the 10 s frame guard from B7, shown to fire here). The display sleeps after 10 minutes without user activity, which is the likely cause of the B7 stall too. Later runs used `caffeinate -d -i`. No product code was changed.

## Not measured, not run

- The 96 shipped-viewer checks and the 13 recorded checks ran only in headless Chrome 158. Safari, Firefox after B2, screen readers and VoiceOver, normal (non-headless) windows, a real trap outside headless Chrome and Node, and the 164-frame walkthrough are unverified.
- Recorded mode's eviction retention of a source label is tested natively only.
- Coverage of the viewer crates (72.5 %) is reported, not a gate.
- The 50 ms and 60 FPS targets stay measured targets, not gates; no recorded-mode latency benchmark was asked for. The workload 3 reading above is unexplained; the shipped viewer's code path changed only by the optional source on a tile and on the selection (+552 bytes of Wasm).
- The Rust, Node and shell test counts for `c0aeeb2` come from the developer agent's run; I re-ran them myself on `88f43d4` and ran the heavier checks (`check.sh`, Chrome, frame rate, `check-recorded.sh`, delivery) myself on `c0aeeb2`.

## Owner approval

On 2026-12-04 the owner approved B8 after the second review returned READY. The checkpoint's own re-run of `bash scripts/check.sh` passed in 7 min 35 s (aim about five minutes: missed). The owner recorded workload 3 as mixed (two of three runs on `c0aeeb2` read "missed" at a rounded 60.0 FPS; cause not found) and asked for no back-to-back comparison before the merge. After the merge (`e9f690c`), on that exact commit: `check.sh` PASSED in 8 min 33 s; `check-recorded.sh` PASSED (13 of 13; steps before coverage 3 min 22 s, coverage 1 min 27 s apart, whole script 4 min 50 s); the delivery check was a full run, passed in 4 min 25 s. B8 is closed.

## Documents-only proof

Commits after the candidate touch only documents. `git diff --name-only c0aeeb2..d9ac705` prints exactly `docs/browser-support.md` and `docs/checkpoints/b8-u7-viewer-recorded-mode.md`; the unit record under `aidlc/` is committed separately and is also documents only.
