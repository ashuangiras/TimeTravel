# Build and Test Results — TimeTravel (all eight units)

Step 9 of stage 3.6, run by the conductor on 2026-12-04 on the main tip `3ead3d0` (a documents-only commit on top of `e9f690c`, the verified code commit of B8; the code is identical to the approved candidate `c0aeeb2`). Machine: Apple M1 Pro, macOS 26.7.3, Rust 1.93.1, Trunk 0.21.14, wasm-bindgen 0.2.130, cargo-llvm-cov 0.9.2, Node v26.3.0, Google Chrome 158.0.8127.108 **headless**. Browser and accessibility evidence below is from headless Chrome only; every Node-only check is integration evidence, not browser evidence. Conversation language: English.

The working tree had the hook-written `aidlc-state.md` and audit file modified and the new Build and Test records uncommitted; no source file was modified. Every long run had a time limit and browser runs ran under `caffeinate -d -i`.

## Build status

`cargo build --workspace --locked`: **success** (exit 0, 4 s incremental; `target/debug/timetravel` 2,096,536 bytes). The shipped viewer, the measurement viewer, the bridge module (311,899 bytes of WebAssembly) and the `recorded` build were built by `check.sh`, `check-recorded.sh` and the delivery check from a fresh clone, all passing.

## Commands run (Step 9)

Numbers are those of `## Step 9 commands` in `target-inventory.md`. Counts are test results of the command itself. Commands 3 to 7 were run with `--no-fail-fast` added (the pass criterion is the same: no failed test).

| # | Command (short) | Exit | Result | Time |
|---|-----------------|------|--------|------|
| 1 | `cargo build --workspace --locked` | 0 | build ok | 4 s |
| 2 | `bash scripts/check.sh` | 0 | **PASSED**; steps 0 to 5 all ran; engine line coverage **97.69 %** against the 80 % floor (regions 95.52 %, functions 97.20 %); step times: 0 1 s, 1 1 s, 2 5 s, 2b 0 s, 3 19 s, 3b 1 s, 4 2 min 37 s, 4b 58 s, 5 2 min 37 s; **total 7 min 45 s** (aim about 5 min: missed) | 7 min 45 s |
| 3 | scoped `cargo test` (contract, engine, cli, bridge, viewer-core) | 0 | 862 passed, 0 failed, 11 ignored | — |
| 4 | scoped `cargo test` (contract, cli, bridge, measure) | 0 | 163 passed, 0 failed, 7 ignored | — |
| 5 | scoped `cargo test` (contract, engine, cli) | 0 | 355 passed, 0 failed, 10 ignored | — |
| 6 | `cargo test -p timetravel-viewer-core` | 0 | 498 passed, 0 failed, 1 ignored | — |
| 7 | `cargo test -p timetravel-viewer-core -p timetravel-viewer --features recorded` | 0 | 620 passed, 0 failed, 3 ignored | — |
| 8 | `cargo test -p timetravel-contract --test recorded -- --nocapture` | 0 | 25 passed; build of 16 examples 11.25 ms; mean lookup 3.54 µs over 32,000 lookups | — |
| 9 | `cargo tree ... {p} {l}` | 0 | 245 distinct lines; every third-party crate lists an open-source licence (MIT, Apache-2.0, Unicode-3.0, Zlib, Unlicense/MIT); the only lines without a licence are the workspace's own crates; none proprietary; no logging or telemetry crate | — |
| 10 | `node --test` (5 measure test files) | 0 | 83 of 83 passed | — |
| 11 | `scripts/test-check-shipped-markers.sh` | 0 | 18 of 18 | — |
| 12 | `scripts/test-check-recorded.sh` | 0 | 35 of 35 | — |
| 13 | `scripts/test-verify-clean-checkout.sh` | 0 | 28 of 28 | — |
| 14 | `node measure/browser-checks.mjs --max-minutes 20` | 0 | **96 of 96 checks passed**, headless Chrome 158 (a real browser engine) | about 5 min 30 s |
| 15 | `bash scripts/check-recorded.sh` | 0 | **PASSED**; browser checks ran; 13 of 13; steps before coverage 1 min 56 s against the ten-minute aim; coverage 1 min 31 s apart; whole script 3 min 28 s | 3 min 28 s |
| 16 | `ls -l dist/viewer/*_bg.wasm` | 0 | 1,268,050 bytes (B7 1,267,498; +552) | — |
| 17 | `node measure/frame-rate.mjs` (five workloads) | 0 | p95 16.7 to 16.8 ms; workloads 1, 2, 4a, 4b "met" at 60.0 FPS; **workload 3 "missed" at a rounded 60.0 FPS**; `__ttInject.count()` 0 at start and end of every workload | 17 to 19 together 6 min 27 s |
| 18 | `node measure/frame-rate.mjs --workloads 5,6` | 0 | workload 5 p95 16.8 ms, 2,476 frames, "met" at 60.0 FPS; workload 6 p95 16.7 ms, 1,878 frames, "met"; injection count 0 | (in the 6 min 27 s above) |
| 19 | `node measure/frame-rate.mjs --baseline` | 0 | three Zoom in presses: 63.9, 64.3, 87.3 FPS; overall 70.3 FPS "met" | — |
| 20 | `node measure/window-latency.mjs --native` | 0 | see "Latency figures" | 1 min 30 s |
| 21 | `node measure/window-latency.mjs --only memory` | 0 | five runs: viewer module 12.9 to 15.0 MiB (full-budget window) and 32.0 to 34.8 MiB (full cache, 9 tiles, pinned), bridge module 7.9 MiB, whole-browser peak 1,018 to 1,131 MiB; recorded, not limited | — |
| 22 | `node measure/keyboard-latency.mjs` | 0 | see "Latency figures"; injection count 0 to 0 on every page | 21 and 22 together 2 min 03 s |
| 23 | `cargo run --release -p timetravel-measure -- --all` | 0 | native cases a, c to i (see "Latency figures") | 46 s |
| 24 | `... --features force-wide ... --case b` | 0 | case b p50 0.148 ms, p95 0.199 ms | — |
| 25 | `/usr/bin/time -l ... --case c/d/e/f --once` | 0 | peak resident set size: c 261,128,192; d 49,446,912; e 294,223,872; f 285,212,672 bytes | — |
| 26 | `build-bridge-module.sh && measure-bridge-wide.sh` | 0 | bridge module 311,899 bytes; wide bridge 308,977 bytes, contains `TT_FORCE_WIDE_MARKER` | — |
| 27 | `node measure/page-report.mjs --cases a,b,c,d,e,f,g` | 0 | Chrome bridge figures (see "Latency figures") | 2 min |
| 28 | `cargo build --release -p timetravel-cli` | 0 | built at commit `3ead3d0` | — |
| 29 | `cargo run --release -p timetravel-measure --bin cli_measure` | 0 | every run checked; baseline with no target (see "Latency figures") | — |
| 30 | `search_timing` (release, `--ignored`) | 0 | six searches and helpers, 1,000 runs after 100, commit `3ead3d0`: `stop_after`/`stop_before` p95 2,375 to 2,625 ns on a loaded cache and 6,625 to 6,875 ns with the plan's Blocked decision, `status_text` p95 33,792 ns for the row-level words, `spans_between` p95 42 to 125 ns, `load_outstanding` p95 42 ns held and 4,375 ns unheld, `failure_covering` p95 42 ns; baseline, no target | — |
| 31 | `cargo llvm-cov test -p timetravel-viewer-core --summary-only` | 0 | viewer-core line coverage **91.29 %** (regions 89.98 %, functions 92.18 %; B5: 94.05 %); reported, not a gate | — |
| 32 | `scripts/verify-clean-checkout.sh 3ead3d0` | 0 | **Full run: yes**, `Result: passed`, all ten steps; AC6.1.1 values read (frames 0, 96,000, 96,000; first nonzero ticks at frames 4,800 and 4,000); downloads allowed and occurred recorded apart (none occurred in the steps that show them); the source checkout had uncommitted record files, not part of what is verified | 4 min 28 s |
| 33 | `git diff --stat e9f690c^ e9f690c -- <engine, bridge, five bridge-*.js>` | 0 | empty | — |
| 34 | `git show --stat bc3b4a8 -- scripts/check.sh scripts/tool-versions.env` | 0 | no file listed | — |
| 35 | `grep -i "expected sizes" README.md <contract-summary.md>` | 0 | a match in each (2 and 1) | — |
| 36 | `grep ... docs/browser-support.md` | 0 | the Chrome 158 rows list version, run mode, date, commit and checks; Safari "not run"; every unverified item listed | — |
| 37 | `grep forbid(unsafe_code)` | 0 | three matches (contract, engine, viewer-core) | — |

Two details of command 2: the step-4c and step-3c lines were dropped by my output filter in this run, so the **step 4c time (target 90 s or less) is recorded as not captured for the final run**. Earlier runs on the same code printed 1 min 05 s (post-merge on `e9f690c`), 1 min 00 s (`c0aeeb2`) and 1 min 04 s (B8 checkpoint), and the row is marked Met on those and on the step passing; `check.sh` exits non-zero if step 4c's two counts (7 passed, 1 passed) are wrong, and it passed.

## Latency figures (headless Chrome 158 and native; measurements the reviewer did not reproduce; targets are measured targets, not gates)

| Figure | Result | Target |
|--------|--------|--------|
| Typical request, native library p95 (case a) | 0.107 ms | under 50 ms |
| Typical request, bridge in Chrome p95 | 0.290 ms | under 50 ms |
| Typical request through the viewer's worker (workload a), round trip p95 | 16.0 ms | under 50 ms |
| Native case b (forced wide path) p95 / Chrome bridge b p95 | 0.199 ms / 0.340 ms | at most 1 ms / 2 ms |
| Native heavy cases p95: c / e / f | 242.4 / 197.6 / 211.9 ms | at most 500 ms |
| Native case d p95 / case g p95 | 30.8 ms / 2.9 ms | at most 60 ms / 10 ms |
| Chrome bridge p95: c / e / f | 592.4 / 404.7 / 511.6 ms | at most 1,000 ms |
| Chrome bridge d p95 / g p95 | 67.2 ms / 7.6 ms | at most 150 ms / 20 ms |
| Full-budget window (b), worker round trip p95 | 12.5 ms | 25 ms (provisional) |
| Time to first visible ticks p95: typical / full-budget / 1,000-bar | 32.7 / 51.2 / 35.3 ms | 100 ms (provisional) |
| Cold worker start-up p95 | 120.9 ms | 150 ms (provisional) |
| Key to focus frame on loaded data, worst class p95 (Down 18.6 ms; Right 17.2; Enter 17.6; `+` 17.0) | 18.6 ms | 34 ms (provisional) |
| Key press that waits for a window, end to end p95 | 40.9 ms (p50 34.8) | 100 ms (provisional) |
| Case a CLI end to end p95 (baseline) | 15.457 ms (p50 6.380); case c 831.2; e 801.3; f 858.4; g 17.5 | none (baseline) |
| Recorded set build (16 examples) / mean lookup | 11.25 ms / 3.54 µs | well under 50 ms / well under 1 ms |

Beside the B5 baseline (same method): typical round trip p95 16.0 against 16.4 ms; window b 12.5 against 10.4 ms; window c 19.0 against 19.1 ms; cold start-up p95 120.9 against 81.6 ms (a larger spread, still under its 150 ms target).

## Workload 3 investigation (target "about 60 FPS", not a gate)

The frame-rate script printed "missed" for workload 3 (heaviest Fit view) in command 17 although it prints 60.0 FPS, p95 16.7 ms. To tell whether B8 caused this, the pre-B8 main `0602d2c` was built as a measurement variant in a scratch worktree and workload 3 was run alternately on both, four runs each (three rounds per run):

| Build | Runs reading "missed" | Runs reading "met" |
|-------|-----------------------|--------------------|
| `0602d2c` (before B8) | 2 (runs 1 and 4) | 2 |
| `e9f690c` (current code) | 2 (runs 3 and 4) | 2 |

Earlier runs on the current code read missed in 2 of 3 (`c0aeeb2`) and in command 17, and met on `88f43d4`. The reading flips at the rounding edge on both builds at the same rate, so this is measurement noise at 60.0 FPS and not a B8 regression; the cause of the edge reading is still not found. The scratch worktree and its build were removed.

## Test totals

Cargo workspace (`check.sh` step 4): 906 passed, 11 ignored (earlier counts on the same code; this run's step 4 passed). Feature-gated viewer crates (`recorded`): 620 passed. Node: 83 of 83. Shell: 18 + 35 + 28 of 18 + 35 + 28. Chrome: 96 of 96 (shipped viewer) and 13 of 13 (recorded build), headless Chrome 158 only. No failed test in any command.

## Failure analysis

Build and test commands: **no command failed.** The finalized matrix in `build-and-test-summary.md` has **no unfinished** rows. Under the stage's failure predicate (any `Not Met` or `Unverified` target is a failure), the run is **not clean**:

- **Not Met (2):** `U4-NFR3.5` (the whole `check.sh` takes 7 min 45 s against the aim of about 5 minutes; every recent run 6 min 24 s to 8 min 33 s, slowest steps tests and coverage; a known, owner-accepted miss of a measured target) and `U5-NFR4.1-W3` (workload 3 read "missed" at a rounded 60.0 FPS; the same on the pre-B8 build).
- **Unverified (8):** `UNV-SAFARI`, `UNV-FF-AX`, `UNV-FF-WORKER`, `UNV-SR`, `UNV-WINDOW`, `UNV-TRAP`, `UNV-WALK`, `UNV-PLATFORM`: they need a real Safari, Firefox, screen reader, normal window, a trap outside headless Chrome and Node, a person's manual walkthrough, or another platform, none of which a script on this machine provides.

No candidate fix exists that this stage can estimate for the eight `Unverified` rows (they need hardware or a person). For the two `Not Met` rows the only candidate fixes change code that the owner approved and accepted at eight Bolt checkpoints (restructure `check.sh` to run steps in parallel; chase the 60.0 FPS rounding edge with no known cause); no weakening of a target is proposed. The failure is therefore taken to the owner as a halt-and-ask before the approval gate, with no loop-back started.

## Accepted failure

On 2026-12-04 the owner chose **Accept failure and go to the approval gate** (no loop-back, no abort). The two Not Met aims (`U4-NFR3.5`, `U5-NFR4.1-W3`) and the eight Unverified rows are accepted as known and carried forward unchanged: no target is lowered or removed. Loop-backs used: 0 of 3.
