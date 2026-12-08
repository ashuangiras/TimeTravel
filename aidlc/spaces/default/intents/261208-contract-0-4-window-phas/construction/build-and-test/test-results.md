# Test results: TimeTravel contract 0.4

Branch `contract-0-4-window-phase`, merge base `main` at `dc25b11`. Every result below names the commit it ran on. The tested commit is **`86903b38cd409204c722a3971cd828a8ad78d855`** (`86903b3`).

## Which check ran on which commit

| Check or measurement | Ran on | Result | Evidence |
|---|---|---|---|
| `bash scripts/check.sh` (the Build and Test run) | `86903b3`, tree clean for source, scripts, fixtures and docs, on mains power under `caffeinate -d -i -m -u` | **PASSED**, 15 min 03 s | `code-generation/local-checks/check-sh-86903b3.log`, `provenance-86903b3.txt` |
| `bash scripts/check-recorded.sh` (the Build and Test run) | `86903b3`, same conditions | **PASSED**, 5 min 04 s | `local-checks/check-recorded-86903b3.log`; report `target/check-recorded/report-86903b3-20261208T095004Z.txt` |
| `bash scripts/check.sh` (Code Generation run) | `044847d` | PASSED, 19 min 29 s, line coverage 97.75% | `local-checks/check-sh-044847d.log` |
| `bash scripts/check-recorded.sh` (Code Generation run) | `044847d` | PASSED, 5 min 35 s | `local-checks/check-recorded-044847d.log` |
| Native scheduling-preparation measurement | release `schedule_measure` built from the tree at `aeaf67a` (uncommitted record files only) | exit 0, report written | `code-generation/measurements/native-scheduling-0-4.md` |
| Node/Wasm bulk measurement, **second run** (the reported one) | bridge built from the tree at `aeaf67a`; script as committed in `044847d` | exit 0, every check passed | `measurements/node-wasm-bulk-0-4.md` |
| Node/Wasm bulk measurement, **first run** | same bridge; script before the stall detection | stopped by the 10-minute hang guard (exit 3): the laptop on battery went into maintenance sleep | `measurements/node-wasm-bulk-0-4-run1-stopped-by-sleep.md` (kept as evidence) |
| Direct byte count of the real CLI output for the 200,000-position window | release `timetravel` (sources identical to `aeaf67a`), checked during Build and Test | 51,381,005 bytes, ending `]}` and a newline | this file, below |

**Changes after the measured commit `aeaf67a`** (checked with `git diff --stat aeaf67a HEAD`): no change in `crates/*/src`, in `crates/timetravel-measure`, in `scripts/`, `Cargo.toml` or `Cargo.lock`, and none in `fixtures/` except the removal of two tracked Python bytecode files (`9ba5e35`). What did change: `measure/batch-wasm-0-4.mjs` (stall detection, progress lines and a `--cases` option, `044847d`; the reported Node/Wasm run used this version), `docs/wire-reference.md` and `docs/checkpoints/0-4-window-phase.md` (size wording, `044847d` and `86903b3`), `docs/proposals/contract-0.4.md` and the contract summary (the anchor-first order, `86903b3`), and two new regression tests in `crates/timetravel-engine/tests/cycle.rs` and `coincidence.rs` (`86903b3`). The native and Node/Wasm measurements are therefore tied to the engine, contract, CLI and bridge sources that are also at `86903b3`; the figures were **not** re-measured and are reported with their original attribution.

## Build

`bash scripts/check.sh` at `86903b3` built the workspace, the release CLI and the release Wasm bridge (577,250 bytes of WebAssembly) and passed the shipped-build marker checks (step 3), the dependency confinement check (3b) and the test-data check (3c: **1,625,629 bytes** against the 2,000,000-byte cap; 1,047,878 at 0.3). `cargo fmt --all --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` were clean (steps 1, 2 and 2b).

## Tests at `86903b3` (`bash scripts/check.sh`)

- **3,351 test results passed, 0 failed, 69 ignored**, summed over every `test result` line the script prints (steps 4, 4b, 4c and 5; the same tests run again under `--features force-wide` and under coverage, so this is not a count of distinct tests). The matrix command reported **17 passed** (step 4c; `MATRIX_TEST_COUNT` 17 was read from the ignored list before it was set). For comparison, 0.3 reported 2,736.
- The two regression tests added after the Code Generation review, `phase_and_unphase_judge_an_invalid_anchor_before_an_invalid_cycle_summary` and `coincidence_judges_an_invalid_anchor_before_an_invalid_period`, ran and passed in all three runs of the engine suite (steps 4, 4b and 5). They pin the existing behaviour: an invalid anchor is refused (`limit-exceeded`, `bar-number`, at `anchor` or `anchor.coordinate.bar`) before an invalid cycle summary or period (`unrepresentable-value` at `cycleLength` or `cycleLengths`), and with a valid anchor the same cycle gives the summary or period error. No engine source changed.
- **Step times:** environment 1 s, format 2 s, lint 13 s, lint force-wide 3 s, build and marker checks 23 s, dependency confinement 2 s, test data 2 s, tests 5 min 34 s, tests force-wide 2 min 22 s, matrix 2 min 02 s, coverage 4 min 19 s, **total 15 min 03 s against the five-minute aim**. The aim is missed and measured, not a gate (19 min 29 s at `044847d`; 14 min 10 s at 0.3). Lint and build took far less than at `044847d` (13 s against 1 min 52 s for lint); the cause is not isolated (a warm build cache is the likely one).

## Coverage (`86903b3`, step 5)

Full-suite run after `cargo llvm-cov clean --workspace`: **97.75% lines** (6,724 lines, 151 missed), 95.68% functions, 94.05% regions. The 80% floor (engine, EngineApi, shared contract, decoder) is met and was not lowered. At `044847d` the same run gave 97.75% lines (94.02% regions).

## Recorded-mode browser checks (`86903b3`, `bash scripts/check-recorded.sh`)

PASSED: 13 browser checks on recorded responses, 0 failed, 0 not run, in headless Chrome (a real browser engine, one version, one platform: Apple-silicon macOS). The script's coverage and test-variant steps also passed (3 min 36 s before coverage, 5 min 04 s in all). **This is the only browser evidence for 0.4.** The full Chrome viewer suite (`node measure/browser-checks.mjs`) and browser latency were **not run for 0.4**.

## Compatibility with 0.1, 0.2 and 0.3 (frozen records and specified replays)

Described in terms of the frozen records and the specified replays only; this is not a proof for every possible request. All of it passed at `86903b3` (and at `044847d`) on the library, the real CLI process and the compiled Wasm in Node (`compat`, `compat_0_2`, `compat_0_3`, `compat_0_4`, `agreement`, `matrix`).

- **Frozen records, never rewritten** (hashes tested):
  - `outcomes-0-1.tsv` `603067c635e1d3881d8d74e793528001cc1e20bf17d9ab67a0be7cd838231f7d`
  - `outcomes-0-2.tsv` `444803b0dfaee1eb824681fad642d96c08451869354e040fc0a954662d403236`
  - `generated-0-2.jsonl` `0dd68cc5…365da62`
  - `outcomes-0-3.tsv` `6bf6e12205f5ed855107dc11202f5e3acd24f21e8b08765333d46aab8193b9cf`
  - `generated-0-3.jsonl` `24e6577fa559f795e0958719354945a160916063be81c74aa217378446969488`
- **The 0.4 dispatcher answers every recorded line as recorded** (errors by exact text, results by length and SHA-256), apart from the **documented exception**: the unsupported-version lines, `version-99-0` (in all three records) and `unsupported-version-0-9` (in the 0.3 record), each equal to its committed new answer listing `["0.1","0.2","0.3","0.4"]` with the new message sentence. Any other unsupported version, such as "0.5", gets the same four-version list.
- **Replays under 0.4** (`operation` omitted and named `grid`, over the grid, viewer and 821 matrix requests and the 0.2 and 0.3 operation requests): the recorded answer with **only the `version` field changed** to "0.4". The **excluded set is asserted exactly**: `raw/operation-not-in-0-2` (names `locate` with grid fields) and `raw/operation-not-in-0-3` (names `phase` with `times`); under 0.4 each is `unknown-field` (on `startBar` and `times`), and each is verified unchanged under its own version. Requests that are not requests of the record's version are listed in the tests.
- **Prior-version gating:** 0.1, 0.2 and 0.3 naming any later operation keep their exact errors (90 combinations each); 0.4 naming anything else gets the ten-name message.

## Correctness of the new operations at `86903b3`

- All **73 new result fixtures and 38 new raw cases** equal their committed, independently derived files on the library (decoded and typed paths), the bridge text entry, the real process and the compiled Wasm (`agreement`, engine `fixtures`, `window`, `count`, `cycle`, `coincidence`). The two changed raw files list four versions on every surface.
- The Rust `BigRational` model (`reference_model`) reproduces every committed window, count, phase, unphase and coincidence file and the seeded properties (count equals window length; tiling under both assignments including the endpoint; exact sections by covering window; phase and unphase inverse both ways; `unphase` equals `offset` of the anchor; coincidence points at phase 0; the cap decided from the count). The Python derivation (`fixtures/derivation/`, committed in `1720fc2`, 2026-12-08T02:08:08+01:00, before any engine commit) passed its own brute-force checks during Code Generation; it is not part of `check.sh` and was not rerun during Build and Test.
- Run-time checks in step 4c: WI5b (200,000 positions succeed, 200,001 refused with `positions`, `count` answers both) and WS1 (8- and 32-bar windows give 320 and 1,280 positions, equal to `count`); the seeded 288-request matrix equals the independent model on three surfaces.

## Correctness gap recorded: red-first evidence

The team posture is tests first for the engine and the contract. The contract-crate and engine tests were written and run red in the working tree during Code Generation, but the tests and their implementation were **committed together** (`e615169`, `cb26fd7`), and no red run was kept as a file. The history therefore does not show a red commit. This stays a recorded process gap; it does not change any result above.

## One-byte difference in the 200,000-position response size (resolved)

Contract section 6.1 gave 51,381,005 bytes. The response **text** is **51,381,004 bytes** (the model, the library, the real process, the bridge and the Node/Wasm run agree). A direct byte count of the real CLI (`target/release/timetravel`, request: TA, division 6, window [0, 800,000,000), piped to `wc -c`) printed **51,381,005 bytes**, and the last bytes are `]`, `}` and a newline: the extra byte is the trailing newline the CLI adds. Confirmed by this check; `docs/wire-reference.md` and `docs/checkpoints/0-4-window-phase.md` say so.

## Measurements (reported separately, never gates, original commit attribution kept)

Both ran alone on the same machine (MacBook Pro `MacBookPro18,1`, Apple M1 Pro, 10 logical cores, 32 GiB, macOS 26.7.3, Rust 1.93.1, release profile with no `[profile]` tuning, Node v26.3.0, wasm-bindgen 0.2.130). The summaries below are condensed from the two reports.

### Native scheduling-preparation (built from `aeaf67a`; `measurements/native-scheduling-0-4.md`)

- **T1** (edit through the first replacement window): p50 50 to 52 µs, p95 64 to 74 µs, worst 434 µs, for 1 s, 4 s and 16 s of 100 ms windows (1,000 samples). **First-window misses: 0 of 1,000 at each of B1 = 1, 2 and 5 ms** in all three horizons.
- **T2** (rebuild of the remaining lookahead, reported apart): p50 112 µs, 448 µs and 1.76 ms; p95 508 µs, 2.0 ms and 7.9 ms; worst 105.7 ms (1 s horizon, one sample), 3.5 ms and 8.9 ms.
- **Short windows:** sparse and medium divisions 9 to 280 µs at p95. **Dense divisions miss the 1 ms threshold:** 4,800 frames (2,240 events) 1.76 ms at p50 (1,000 of 1,000 samples above 1 ms, 15 of 1,000 above 2 ms, none above 5 ms); 48,000 frames (22,400 events) 16.6 ms at p50, above 1, 2 and 5 ms in every sample.
- **Sections:** `count` over 8 and 32 bars 5 to 19 µs (sparse, medium) and about 50 µs (dense); one 32-bar medium `window` 12.2 ms at p50, p99 13.9 ms, one worst sample 126.6 ms.
- **Terminal and cap:** 200,000-position window 108.5 ms at p50 (276 samples, stopped by the 30 s case limit); refusal 5.6 µs; `count` of a million bars 5.5 µs (sparse), 40.6 µs (CT3), 5.0 ms (64-value high-divisor workload, whole bars only, 113,712,960,000,000).
- **Not shown:** the high-divisor `count` on a range cut inside a bar; the cause of single worst samples of about 100 ms.
- **What this supports:** on this machine, with sparse and medium divisions, preparing a 100 ms window takes about 12 to 55 µs, so a scheduler preparing upcoming windows has large headroom in those workloads, and `count` of whole-bar ranges is cheap. **It does not support** claims about audio dropouts, other machines, worst-case operating-system scheduling, dense divisions inside a 1 ms budget, or browsers. It is scheduling-preparation evidence, not an audio-callback measurement.

### Node/Wasm bulk (bridge built from `aeaf67a`, script of `044847d`; `measurements/node-wasm-bulk-0-4.md`)

- All six cases passed their independent recomputation. **200,000-position window:** response 51,381,004 bytes (612.5% of the viewer worker's 8,388,608-unit cap), first call 368 ms, second 226 ms, linear memory 233,111,552 bytes (222.3 MiB), Node resident set size 571 MB; the 200,040-position window is refused and `count` answers 200,040.
- `count` of a million bars and the 64-value workload: 0.1 to 9.5 ms, responses under 200 bytes. `phase` 10,000 instants: 66.6 ms first call, response 1,526,059 bytes. `unphase` 10,000 items: 66.3 ms, response 3,104,556 bytes. `coincidence` 16 cycles, 1,000 points: 8.1 ms, response 295,295 bytes.
- Long timeline: 1,431 windows read the 1,010,000-bar timeline (40,400,000 positions); window call p50 31.7 ms, p95 33.2 ms, p99 34.4 ms, worst 40.5 ms.
- This is Node evidence, not browser evidence. The first run was lost to machine sleep and is kept apart; the rerun showed no stalled call.

## Target verification

See the matrix in `build-and-test-summary.md`.

## Loop-Back Log

None. No build or test command failed, so no loop-back was needed.
