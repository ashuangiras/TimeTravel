# Code summary: TimeTravel contract 0.4 (window, count, phase, unphase, coincidence)

Branch `contract-0-4-window-phase`, from `main` at `dc25b11`. Nothing is merged or pushed. This is zero-Unit work: one body of work, no Units, no `source-manifest.json`.

## Tested commit

**`044847db3b64f2dbb64373e35e8be2d22cd55b07`** (committed 2026-12-08T09:21:34+01:00). `scripts/check.sh` and `scripts/check-recorded.sh` ran on exactly this commit with a clean working tree for source, scripts, fixtures and docs. The only uncommitted files were the AI-DLC record, the hook-written audit shards and `docs/time-travel-capabilities.md` (left uncommitted on purpose).

## What was built

- **Contract 0.4** (`crates/timetravel-contract`): version 0.4 (supported list 0.1 to 0.4), ten operation names with the exact ten-name message, the five request shapes (`window`, `count`, `phase`, `unphase`, `coincidence`) with `InstantInput`, `CycleLengthInput`, `WindowSpec` and `Assign`, the five results, the rule `unit-mix`, the limits `cycles-per-request` (16) and `coincidence-count` (1,000).
- **Engine** (`crates/timetravel-engine`): new modules `window.rs`, `count.rs`, `cycle.rs`, `coincidence.rs` and `exact` additions (the wide fallback only in `exact_wide.rs`). Terminal-window rule (membership in [0, L); endpoints ⌈L⌉ for `time` and ⌈L + 1/2⌉ for `nearest-frame`; `bar-number` beyond), the 200,000-position cap decided from the count before any position is built, `count` by Möbius over reduced denominators (available above the cap), touched-only `unavailableSpans`, exact-anchor cycles, supported-case metadata only.
- **CLI and bridge**: no source change. Both already forward every operation through `answer_any_encoded`.
- **Fixtures**: 111 new files (31 window, 13 count, 12 phase, 6 unphase, 11 coincidence, 38 raw) and two changed (`version-99-0`, `unsupported-version-0-9`), all derived by the independent Python model before any engine code existed. The frozen 0.3 record (`outcomes-0-3.tsv`, `generated-0-3.jsonl`) was captured from the unchanged `dc25b11` sources.
- **Documentation**: `docs/wire-reference.md`, `docs/api.md` (including the fractional bar-line example of contract 3.2 and the 3.1 section sizes and execution model), `README.md`, `docs/schema/request-0.4.schema.json`, `docs/schema/outcome-0.4.schema.json`, `docs/checkpoints/0-4-window-phase.md`.
- **Measurement programs**: `crates/timetravel-measure/src/schedule_measure.rs` (native) and `measure/batch-wasm-0-4.mjs` (Node/Wasm). Outside `scripts/check.sh`.

## Commits on the branch

| Commit | Time | What |
|---|---|---|
| `ea1b71a` | 2026-12-08T01:50:02+01:00 | Frozen 0.3 baseline, captured from the unchanged `dc25b11` sources |
| `1720fc2` | 2026-12-08T02:08:08+01:00 | **The independent Python derivation scripts under `fixtures/derivation/`, the 111 new and 2 changed fixtures, the manifest, and the contract-summary amendment** |
| `692e3ca` | 2026-12-08T02:08:12+01:00 | `docs/proposals/contract-0.4.md` (requirements input) |
| `e615169` | 2026-12-08T02:32:02+01:00 | Contract crate. The tests were written first and run red in the working tree (the agent reported the failing lists: the supported-version and operation-set assertions, and 94 compile errors in the new `window.rs` test), but the tests and the implementation were **committed together**, so the repository history does not show a red commit |
| `cb26fd7` | 2026-12-08T03:18:32+01:00 | Engine. Same: red first in the working tree (the engine did not compile against the five new `Answer` variants, so every engine test target failed to build), committed together with the implementation. No red run is kept as a file |
| `1caa7e0` | 2026-12-08T03:30:39+01:00 | Three-surface agreement tests |
| `5d0f563` | 2026-12-08T03:45:13+01:00 | Rust `BigRational` reference model |
| `6e2aa2a` | 2026-12-08T04:02:23+01:00 | Compatibility checks, seeded matrix, WI5b and WS1, the two `check.sh` edits |
| `86ad3ec` | 2026-12-08T04:02:23+01:00 | Measurement programs |
| `aeaf67a` | 2026-12-08T04:09:10+01:00 | Documentation, schemas, three stale comments |
| `044847d` | 2026-12-08T09:21:34+01:00 | Node/Wasm script stall detection; corrected 200,000-position response size in the docs (**the tested commit**) |
| `9ba5e35` | 2026-12-08T09:56:08+01:00 | Removes two Python bytecode files that had been committed by mistake in `1720fc2` (review finding); no other change |

**The derivation scripts were committed in `1720fc2` at 2026-12-08T02:08:08+01:00**, before any engine code (the first engine-side commit is `e615169`, 24 minutes later). The plan did not state a time; this one is from `git log`.

## Correctness evidence

All of it on `044847d`, from `bash scripts/check.sh` (**PASSED**, 19 min 29 s) and `bash scripts/check-recorded.sh` (**PASSED**, 5 min 35 s, browser checks ran).

- **Frozen records**: `outcomes-0-1.tsv`, `outcomes-0-2.tsv`, `generated-0-2.jsonl`, `outcomes-0-3.tsv`, `generated-0-3.jsonl` unchanged (hash test). The 0.4 dispatcher gives, on native Rust, the real CLI process and the compiled Wasm, the recorded answer for every line of the three records (errors by exact text, results by length and SHA-256). The only differing lines are the two unsupported-version ones, `version-99-0` (all records) and `unsupported-version-0-9` (0.3 record), each equal to its committed new answer listing `["0.1","0.2","0.3","0.4"]`.
- **Replays under 0.4** (`operation` omitted and named): the recorded answer with only the `version` field changed. Excluded set, asserted exactly: `raw/operation-not-in-0-2` (under 0.4 an `unknown-field` on `startBar`) and `raw/operation-not-in-0-3` (under 0.4 an `unknown-field` on `times`); both are also verified unchanged under their own version. The other recorded lines that are not requests of the record's version are listed in the tests.
- **New fixtures**: all 73 result fixtures and 38 new raw cases equal their committed, independently derived files on the library (decoded and typed), the real process, the bridge text entry and the compiled Wasm in Node.
- **Reference model**: the Rust `BigRational` model reproduces every committed window, count, phase, unphase and coincidence file byte for byte and never writes one. No disagreement with the Python derivation or the engine was found.
- **Matrix (step 4c)**: 17 ignored tests (12 at 0.3), including the two 0.4 replays of the 821 requests and a seeded 288-request matrix against an independent model; WI5b (200,000 positions succeed, 200,001 refused with `positions`) and WS1 (320 and 1,280 positions equal to `count`). The count 17 was confirmed from `--ignored --list` before it was set in `check.sh`. Step 4c took 2 min 04 s.
- **Coverage**: line coverage 97.75% (functions 95.68%, regions 94.02%) over the engine, EngineApi, contract and decoder; the 80% floor is unchanged and met (97.56% at 0.3).
- **Step times** of `check.sh` (aim about 5 min, **missed and measured, not a gate**): format 2 s, lint 1 m 52 s, lint force-wide 17 s, build and marker checks 1 m 08 s, tests 6 m 57 s, tests force-wide 3 m 12 s, matrix 2 m 04 s, coverage 3 m 51 s, total 19 m 29 s. The log is in `local-checks/check-sh.log`; the recorded-mode log in `local-checks/check-recorded.log`.
- **Test-data size**: 1,712,938 bytes against the 2,000,000-byte cap (1,047,878 at 0.3).

## Measurements (two separate reports; measurements, not gates)

Both ran alone on this machine (MacBook Pro M1 Pro, 32 GiB, macOS 26.7.3, release profile, no `[profile]` tuning). Native and Node/Wasm results are never merged. Browser evidence: none.

### A. Native scheduling-preparation report (`measurements/native-scheduling-0-4.md`)

Built from the working tree at `aeaf67a`; the files that change after it are test-free: the script `measure/batch-wasm-0-4.mjs`, `docs/wire-reference.md` and `docs/checkpoints/0-4-window-phase.md`, none of which the native program reads. Exit status 0. Heavy cases stopped at the 30-second case limit and print the sample count they took (for example 28 samples for the 32-bar dense tiled case).

- **T1 (edit through the first replacement window)** is 50 to 52 µs at p50 and 64 to 74 µs at p95 for 1 s, 4 s and 16 s of 100 ms windows, with a worst of 434 µs. **First-window misses: 0 of 1,000 at each of B1 = 1, 2 and 5 ms** in all three horizons.
- **T2 (rebuild of the remaining lookahead)**, reported apart: p50 112 µs, 448 µs and 1.76 ms for 1 s, 4 s and 16 s; p95 508 µs, 2.0 ms and 7.9 ms; worst 105.7 ms (1 s horizon, one sample), 3.5 ms and 8.9 ms.
- **Short windows (sparse and medium divisions)** are 9 to 280 µs at p95. **Dense divisions miss the 1 ms threshold**: 4,800 frames (2,240 events) is 1.76 ms at p50 and misses 1 ms in 1,000 of 1,000 samples; 48,000 frames (22,400 events) is 16.6 ms at p50 and misses all three thresholds.
- **Sections**: `count` over 8 and 32 bars is 5 to 19 µs (sparse and medium) and about 50 µs (dense, 358,400 and 1,433,600 events); one `window` of 32 bars medium is 12.2 ms at p50 with a worst of 126.6 ms (p99 13.9 ms).
- **Terminal and cap**: the last 4,800 frames and the `nearest-frame` endpoint window are 11 to 1,760 µs at p50; the 200,000-position window is 108.5 ms at p50; the refusal is 5.6 µs; `count` of a million bars is 5.5 µs (sparse), 40.6 µs (CT3) and 5.0 ms (the 64-value high-divisor workload, 113,712,960,000,000).
- **Worst-case outliers** (126.6 ms and 105.7 ms against p99 of 14 ms and 640 µs) are single samples; their cause is not established.

**What this evidence supports.** On this machine, with sparse and medium divisions, preparing a 100 ms window takes about 12 to 55 µs and a 1 s window about 23 to 250 µs, so a scheduler that prepares upcoming windows ahead of playback has large headroom in these workloads; `count` of whole-bar ranges (including a million bars, and the 64-value high-divisor workload on whole bars from the origin) takes microseconds to milliseconds. `count` or `window` over a range cut inside a bar for the 64-value workload was not measured. **It does not support**: any claim about audio dropouts, other machines, worst-case operating-system scheduling (single worst samples reached 100 ms), dense divisions inside a 1 ms budget, or browsers. It is scheduling-preparation evidence, not an audio-callback measurement.

### B. Node/Wasm bulk report (`measurements/node-wasm-bulk-0-4.md`)

Node v26.3.0, wasm-bindgen 0.2.130, bridge built from the same tree at `aeaf67a`; the script version that ran is the one committed in `044847d` (its stall detection was added after the failed first run, see below). All six cases passed their independent recomputation.

- **200,000-position window**: request 239 bytes, response **51,381,004 bytes** (612.5% of the viewer worker's 8,388,608 cap, so over it); first call 368 ms, second call 226 ms; WebAssembly linear memory 233,111,552 bytes (222.3 MiB); Node resident set size 571 MB. The 200,040-position window is refused (266 bytes) and `count` answers 200,040.
- **`count`**: a million bars (CT3) 5.8 ms first call, the 64-value high-divisor workload 9.5 ms and 7.9 ms for one bar and a million bars; responses under 200 bytes.
- **`phase`, 10,000 instants**: request 660,407 bytes, response 1,526,059 bytes, 66.6 ms first and 45.1 ms second call; **`unphase`, 10,000 items**: request 634,167 bytes, response 3,104,556 bytes, 66.3 ms and 46.8 ms; **`coincidence`, 16 cycles, 1,000 points**: request 1,338 bytes, response 295,295 bytes, 8.1 ms and 2.6 ms.
- **Long timeline**: 1,431 windows sized by `count` read the 1,010,000-bar timeline (40,400,000 positions, 30 windows compared in full); window call p50 31.7 ms, p95 33.2 ms, p99 34.4 ms, worst 40.5 ms; largest response 7,548,458 UTF-16 units; linear memory 40.9 MB.
- This is Node evidence, not browser evidence.

## Findings, deviations and process notes

- **First Node/Wasm run failed, honestly.** It was stopped by the 10-minute hang guard (exit 3) because the laptop, on battery, went into maintenance sleep during the `phase` case. The agent confirmed with `pmset -g log` that the sleeps match; the case itself takes about 1 s awake. The partial report is kept as `measurements/node-wasm-bulk-0-4-run1-stopped-by-sleep.md`. The script now flags calls whose wall time exceeds CPU time; the second run was made under `caffeinate -d -i -m -u` and showed no stall.
- **Contract figure off by one byte.** Contract section 6.1 says the 200,000-position window is 51,381,005 bytes. Four implementations (model, library, process, Wasm) and the Node/Wasm run give 51,381,004 bytes of response text. The CLI's trailing newline is a **probable but unconfirmed** cause. `docs/wire-reference.md` states both figures and `docs/checkpoints/0-4-window-phase.md` says it is not confirmed; the approved proposal text is not edited.
- **Provenance of the evidence.** `local-checks/check-sh.log` and `check-recorded.log` do not print the commit they ran on; they ran on `044847d` (`git rev-parse HEAD` was `044847d…` when `check.sh` started, and `check-recorded.sh`'s own report is named `report-044847d-…`). Both measurement builds were made from a tree whose only uncommitted files were the AI-DLC record and the audit shards (the reports say "uncommitted changes: yes" for that reason); the sleep explanation rests on the agent's reading of `pmset -g log`, which is not saved as a file, and on the second run succeeding under `caffeinate -d -i -m -u` with no stalled call.
- **Anchor versus cycle summary.** The order of an anchor failure against the cycle-summary computation is not stated in the contract and has no dedicated test; the engine reports the anchor first (documented in `docs/wire-reference.md`).
- **High-divisor `count`** was measured on whole-bar windows (one bar and a million bars), not on a window cut inside a bar; the windows in the correctness tests cover the cut cases.
- **`unit-mix` position in the check order**: the contract text and summary do not place it. The engine raises it after every `cycleLengths` entry passes its own checks and before the anchor (documented on `answer_coincidence` and in `docs/wire-reference.md`). Every committed raw fixture agrees.
- **Test-data decisions the plan left open**: the seeded matrix model lives in `crates/timetravel-cli/tests/support/model_0_4.rs` (the CLI crate has no `num-rational`), the seeded set holds 288 requests, and the Rust test helper lives flat in `crates/timetravel-engine/tests/support_0_4.rs` (the file tool cannot create folders, so it is a test target with no tests).
- **Cap and size**: the density of the Node/Wasm response for the 200,000-position window is far above the viewer worker cap (8,388,608 UTF-16 units); the viewer is untouched by 0.4.
- **Stale doc comments** in `crates/timetravel-bridge/src/lib.rs`, `crates/timetravel-cli/src/main.rs` and `crates/timetravel-contract/src/error.rs` were refreshed in `aeaf67a`.
- **Process slips** (content was unaffected, all later verified by tests): the conductor ran `mkdir` once for the six empty fixture folders because the file tool cannot create folders, and used `sed -i` once on one line of `docs/wire-reference.md`.
- **Plan ticks**: the plan boxes for Steps 1, 2, 13 were ticked by the conductor at the end; the sub-agents ticked their own steps.

## Verification gaps (unverified for 0.4)

- The full Chrome viewer suite and browser latency are not run for 0.4 (the viewer is untouched). Safari, Firefox after B2, screen readers and VoiceOver, normal (non-headless) windows, a real trap outside headless Chrome and Node, and the 164-frame manual walkthrough stay unverified. `check-recorded.sh` ran its browser checks (headless Chrome).
- No claim is made about real-time audio behaviour (see the supported conclusions above).
- The one-off schema check was done outside `check.sh` with `python3 -c` one-liners (no validator installed) and covers keys and enums only; it is recorded in `docs/checkpoints/0-4-window-phase.md`.
- The clean-delivery smoke (`scripts/verify-clean-checkout.sh`) is pending for the exact squash commit, which does not exist yet.
- Merge and push each still need your separate approval. Not built: MIDI ticks, per-cycle anchors, pulse trains, cursors, caller-defined minimum step, per-division counts, tempo and meter maps, the viewer, audio playback, GPU work, GitHub Actions.
