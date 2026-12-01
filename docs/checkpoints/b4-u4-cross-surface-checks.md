# B4 checkpoint: u4-cross-surface-checks

The short summary of Bolt 4 (the recorded-response lookup and the cross-surface checks), kept in the Bolt's squash commit. The full evidence (every report, test names, deviations, decisions for the owner) is in the AI-DLC record of this unit. Run on an Apple M1 Pro (10 logical processors, 32 GiB), macOS 26.7.3, Rust 1.93.1, on 2026-12-01. No other platform was run.

## What U4 delivers

- **`RecordedSet`,** the recorded-response lookup, in the contract crate (`crates/timetravel-contract/src/recorded.rs`): `RecordedSet::new` over fixture texts and `lookup(&request)` returning the record or a plain miss. The key is the tempo text exactly as supplied, defaults applied (an omitted `dotted` is `false`), the divisions sorted numerically and without duplicates, and `frameRounding` as supplied (omitted and `"nearest"` are two keys). The 64-entry division limit is checked on the supplied list before sorting, so the 65-entry request that reduces to {5, 6} is a miss although the {5, 6} example is in the set. Building refuses an unreadable text, a request that cannot be keyed, duplicate names and duplicate keys, naming the examples (an unreadable text by its place in the list), and builds no set. No `unwrap`, `expect`, `panic` or indexing; no new dependency.
- **Twelve recorded examples** in `fixtures/grid/`, each at most 60,000 bytes, written by the independent reference model (`cargo test -p timetravel-engine --test reference_model -- --ignored --exact regenerate_recorded_examples`). The four U1 files are untouched and still pinned by digest. A test fails if a committed file differs from what the model writes.
- **Step 4c of `scripts/check.sh`:** the 821-request matrix on the library, the real `timetravel` program and the compiled bridge, and the 24,000/24,001 check. It runs two named cargo commands with declared test counts (7 and 1), requires exactly one `test result:` line each and refuses a count of zero. It has its own timer.
- **The 24,000/24,001 check:** one committed request (`fixtures/matrix/divisions-24000-24001.json`); the library's result equals the independent model's (engine crate), and the real program and the bridge equal the library's (CLI crate). Division 24,000 is available; division 24,001 is unavailable with `framesPerStep` 24,000/24,001.
- **The error matrix:** ten new raw cases (rules `required`, `positive-whole-number`, `greater-than-zero`, `allowed-range`, `grouping-sum`; limits `tempo-decimal-digits`, `start-bar`, `bar-count`, `division`, `positions`), 29 in all. For each, the library's answer equals the committed `expected` document first, then the real program and the bridge equal it. A completeness test compares the (code, rule or limit) pairs of the cases with the contract summary's rule and limits tables in both directions.
- **Shared test support** (`crates/timetravel-cli/tests/support/mod.rs`): the bounded wait (60 s per program run, kill and reap), the stream classification, the Node runner (300 s bound, optional answers directory) and the difference reporter (line, section, surface, offset, 80-byte window).
- Nothing in the engine, the decoder, the bridge, the program or the viewer changed; `Cargo.lock` is unchanged; the contract version stays `0.1` (the contract summary's C4 gained the lookup key rule and the 24,000/24,001 sentence below).

## Checks run

`bash scripts/check.sh`: **PASSED, 4 min 28 s** (aim about 5 minutes); the checkpoint's own run after the review fixes also passed, in 4 min 50 s. Step 4c: **56 s** both times (expected 90 s or less).

| Step | Time | Result |
|------|------|--------|
| 0 environment | 0 s | pass |
| 1 format | 1 s | pass |
| 2 lint, 2b lint (engine, `force-wide`) | 4 s, 0 s | pass |
| 3 build and shipped-build marker checks | 12 s | pass |
| 3b dependency confinement | 2 s | pass |
| 3c test-data size and presence | 1 s | pass: 605,113 bytes (aim about 2 MB, limit 2,000,000) |
| 4 tests | 41 s | pass |
| 4b tests (engine, `force-wide`) | 58 s | pass |
| **4c cross-surface matrix** | **56 s** | pass (matrix 45 s, model half 9 s) |
| 5 coverage | 1 min 33 s | pass: **97.69 %** lines; floor 80 % |

`cargo test --workspace --locked`: **489 passed, 0 failed, 10 ignored** (U3 ended at 444 passed and 1 ignored). 45 tests are new: 25 lookup and build-failure tests, 4 error-matrix tests, 8 recorded-example tests in `reference_model.rs`, 7 test-support tests in `process.rs`, 1 in `agreement.rs`. The 10 ignored are the 7 matrix tests, the model half, `regenerate_matrix_files` and `regenerate_recorded_examples`; none runs in steps 4 or 5.

Step 4c's guard was shown to fail: with the model half pointed at a wrong test name (`0 passed … 39 filtered out`), with a wrong declared count (8 against 7 passed) and with a declared count of zero; each stopped the check at step 4c with the command named. The correct script then passed.

## Matrix and error matrix

- **821 requests** (18 `worked-examples`, 400 `nfr2-matrix`, 400 `seeded`, 3 `deliberately-refused`) each answered by the library, a fresh `timetravel` process and the compiled bridge in Node, compared text for text; the three refused lines are `limit-exceeded` on `positions` on every surface and every other line is a grid result. The tested-range check (sample rates, tempo band with fractional tempos, the four meters, near-origin and hundreds-of-bars start positions, division groups, section counts) passes.
- **Recorded examples:** all 16 files (the four U1 and the twelve added) agree on the three surfaces and equal their records.
- **Raw cases:** 29 on the library and the real program; 28 on the bridge (the invalid UTF-8 case is bytes, which the text-only bridge cannot take), plus the generated oversized request.

## The lookup

25 tests, including S8 to S13, numeric ordering of values above `u64` and below zero, determinism and read-only use, no panic on seeded generated requests and damaged texts. Timing on the test build (unoptimised, an indication only): building a set of 16 examples took 11.9 ms; the mean lookup was 3.5 µs over 32,000 lookups. `recorded.rs` has 100 % line coverage.

## Data

Committed test data: 605,113 bytes (472,139 at U3's end), within the aim of about 2 MB. The twelve added recorded files are at most 20,394 bytes each (`bars-5-to-8.json` is the largest); the 24,000/24,001 result (about 25 MB) is never committed.

## Departure from the inception documents

Divisions 24,000 and 24,001 are **not** recorded examples (the owner's decision, U4 Functional Design Q2): the eligible result is about 25 MB, far over the 60 KB per file the team agreed. They are checked at run time against the model instead, as above. This departs from AC6.2.2, the unit definition, `components.md` and the earlier wording of C4; C4 is amended, the others keep their wording.

## Unverified

U4 changes no viewer code. Still unverified: Safari; VoiceOver; the three outstanding Firefox checks (AX-15, AX-27/28, AX-29); a real WebAssembly trap in a browser engine other than Node's; Chrome and Firefox in normal (non-headless) windows. The compiled bridge was exercised in Node only.

## Versions

Rust and Cargo 1.93.1; `wasm32-unknown-unknown`; cargo-llvm-cov 0.9.2; wasm-bindgen 0.2.130; Node v26.3.0; Trunk 0.21.14; macOS 26.7.3 on Apple M1 Pro.
