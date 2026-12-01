# Checkpoint Evidence — u4-cross-surface-checks (Bolt 4)

The full evidence for the B4 checkpoint, as of plan Steps 1 to 14. Machine: Apple M1 Pro (10 logical processors, 32 GiB), macOS 26.7.3, 2026-12-01; no other platform was run. Branch `bolt-4-u4-cross-surface-checks` from `main` at `95d3aed`. Code commits: `38ee227` (Step 2), `cb4a829` (3), `6352aaa` and `5636df2` (4), `e758f61` (5), `8f2f49d` (6), `b49814a` (7), `5453edc` (8), `ba7733b` (9, with the Step 10 check), `bba9003` (11), `1d30063` (12); the Step 14 summary commit follows them. The short summary kept in the squash commit is `docs/checkpoints/b4-u4-cross-surface-checks.md`. Nothing is merged; U5 has not started.

## 1. What U4 delivered

- **`RecordedSet`** (`crates/timetravel-contract/src/recorded.rs`): `new(&[&str]) -> Result<RecordedSet, RecordedSetError>` and `lookup(&self, &GridRequest) -> Option<&RecordedExample>`. The key is the tempo text as supplied, the defaults applied, the divisions sorted numerically (any size, any sign) and deduplicated, and `frameRounding` as supplied. The 64-entry limit applies to the supplied list before sorting. Building refuses, in this order, an unreadable text, a request that cannot be keyed, duplicate names and duplicate keys, each naming the example, and never returns a partly built set. The module obeys the crate lints (no `unwrap`, `expect`, `panic`, indexing) and adds no dependency.
- **Twelve recorded examples** in `fixtures/grid/`, written by the independent reference model through one on-purpose command; the four U1 files are untouched and pinned by digest.
- **Step 4c** in `scripts/check.sh`, with its own timer.
- **The 24,000/24,001 check** in two halves (model half in the engine crate, CLI half in the CLI crate) over one committed request file.
- **Ten new raw error cases**, the two-step proof for every raw case, and a completeness test against the contract summary's tables.
- **Shared test support** and an optional answers directory in `scripts/wasm-agreement.mjs`.
- **Nothing in the engine, the decoder, the bridge, the program or the viewer changed.** `Cargo.lock` is unchanged. No dependency was added. The contract version stays `0.1`.

## 2. The check command

`bash scripts/check.sh` on the finished branch (head `1d30063`, before the Step 14 commit, which adds only a document): **PASSED, 4 min 28 s** (aim about 5 min). Step 4c: **56 s** (expected 90 s or less). Both aims were met; nothing was trimmed. The checkpoint's own verification run on head `06ad58e` (after the review fixes) also **PASSED**: total **4 min 50 s**, step 4c **56 s**, engine-scope coverage 97.69%; the total moves with machine load (steps 4, 4b and 5 are the slow ones), so the five-minute aim is met with little margin.

| Step | Name | Time | Result |
|------|------|------|--------|
| 0 | environment | 0 s | pass |
| 1 | format | 1 s | pass |
| 2 | lint | 4 s | pass |
| 2b | lint (engine, `force-wide`) | 0 s | pass |
| 3 | build and shipped-build marker checks | 12 s | pass |
| 3b | dependency confinement | 2 s | pass |
| 3c | test-data size and presence | 1 s | pass: 605,113 bytes |
| 4 | tests | 41 s | pass |
| 4b | tests (engine, `force-wide`) | 58 s | pass |
| **4c** | **cross-surface matrix** | **56 s** | pass |
| 5 | coverage | 1 min 33 s | pass: **97.69 %** lines (regions 95.52 %, functions 97.20 %); floor 80 % |
|   | total | 4 min 28 s | aim: about 5 min (U3: 3 min 00 s) |

Step 4c by command (a separate run on a warm build): the matrix command 45.3 s wall clock (the test itself 44.9 s; the matrix test alone is the bulk, with one fresh `timetravel` process per request and one Node batch), the model half 9.1 s (the test 8.7 s). The script's own timer adds up to 56 s including cargo's small rebuild (about 3 s per command) and the output capture.

The slowest steps are coverage (1 min 33 s, which runs every ordinary test again under instrumentation), the forced-wide engine run (58 s) and step 4c (56 s). Step 4c and the total are within their aims, so no change is proposed. If the total later becomes a problem, the candidates are the ones named in the design: run the ordinary tests once for steps 4 and 5, or share a debug build; the 821 requests are never trimmed.

Coverage by file (scope: the engine, `EngineApi`, the shared contract and the decoder): `decode.rs` 97.81 %, `encode.rs` 95.35 %, `error.rs` 93.75 %, `fixtures.rs` 98.33 %, `messages.rs` 99.36 %, `number.rs` 100 %, **`recorded.rs` 100 %**, `scan.rs` 100 %, `version.rs` 100 %, `api.rs` 92.97 %, `exact.rs` 98.12 %, `exact_wide.rs` 100 %, `generator.rs` 97.52 %, `input.rs` 100 %, `range.rs` 99.16 %, `timeline.rs` 96.69 %. U3 ended at 97.39 %.

## 3. Tests

`cargo test --workspace --locked`: **489 passed, 0 failed, 10 ignored.** U3 ended at 444 passed and 1 ignored. The workspace run runs none of the ignored tests, and `git status` showed no fixture or source change after it. `cargo fmt --all --check` and the workspace Clippy with `-D warnings` pass (steps 1 and 2).

| Crate / binary | Passed | Ignored |
|----------------|--------|---------|
| `timetravel-bridge` lib | 9 | 0 |
| `timetravel-cli` lib / `agreement` / `matrix` / `panic_text` / `process` | 22 / 11 / 0 / 2 / 13 | 0 / 0 / 7 / 0 / 0 |
| `timetravel-contract` `decoder` / `error_matrix` / `fixtures_format` / `nesting` / `recorded` / `vocabulary` | 18 / 4 / 3 / 11 / 25 / 13 | 0 |
| `timetravel-engine` lib / `api` / `compat` / `exact` / `fixtures` / `generator` / `no_panic` / `range` / `reference_model` / `timeline` | 5 / 40 / 16 / 20 / 9 / 42 / 23 / 18 / 36 / 24 | `reference_model` 3 |
| `timetravel-measure` (three programs) | 18 + 7 + 7 | 0 |
| `timetravel-viewer-core` | 93 | 0 |

**45 tests are new** (the plan's planning figure was about 55; the acceptance criteria and the 80 % floor are the gates):

| Area | Where | New | Names or scope |
|------|-------|-----|----------------|
| Lookup and build failures | `crates/timetravel-contract/tests/recorded.rs` | 25 | the four U1 examples found by their own requests; S8 (`[6, 5, 5]`); S9 (tempo `120.0` a miss); S10 (omitted `dotted`, two tests); S11 (omitted rounding and `nearest`, two tests); S12 (65 entries a miss, and the limit at 64 and 65); every part of the key matters; grouping order kept; divisions of any size and sign in any order; S13 (same key, not a fixture, more than 64 entries, does not decode, duplicate name, fixed order and no partly built set); an empty set; determinism and read-only use; no capacity limit; no panic on generated requests; no panic on damaged texts; the timing test |
| Error-matrix completeness | `crates/timetravel-contract/tests/error_matrix.rs` | 4 | the complete comparison in both directions; the table readers find the whole tables; the exclusions are documented and unused; the comparison names a missing and an unknown pair |
| Recorded examples | `crates/timetravel-engine/tests/reference_model.rs` | 8 (+2 ignored writers and model half) | the set is twelve distinct small requests that are not the U1 ones; the folder holds exactly the four U1 and the twelve added files; each committed file equals what the model writes; the engine answers each record on the decoded and the typed path; the model equals each U1 record; at most 60,000 bytes per added file; hand-worked numbers of the U1 and of the added examples |
| Folder pins and agreement | `compat.rs`, `fixtures.rs`, `agreement.rs` | 1 new, 3 changed in place | every recorded example is identical on every surface and equals its record (new); the raw-case test now proves the committed `expected` first |
| Test support | `crates/timetravel-cli/tests/process.rs` over `tests/support/mod.rs` | 7 | a child that never exits is killed and reaped; a child that fills both pipes is drained; standard input is fed while output is drained; an outcome is classified by code, stream and line; the reporter names line, section, surface and offset; Node without the answers directory still prints every answer; Node with it writes files and prints only lengths |
| Matrix (step 4c, ignored) | `crates/timetravel-cli/tests/matrix.rs` | 7 | sections cover every line; tested range; every line agrees on three surfaces; the refused lines; a difference is reported with line, section and surface; the request file holds the agreed request; 24,000 and 24,001 agree between library, program and bridge |
| Model half (step 4c, ignored) | `reference_model.rs` | 1 | `model_agrees_on_divisions_24000_and_24001` |

The red-first order shows in the history: `38ee227` (lookup tests against a stub), `cb4a829` (completeness test, red until the ten cases exist), `8f2f49d` (recorded-example checks, red until the files exist), then the raw cases (`b49814a`), the files (`5453edc`) and the implementation (`ba7733b`).

## 4. Matrix and error-matrix agreement

**The matrix** (`fixtures/matrix/requests.jsonl`, 821 lines): 18 `worked-examples`, 400 `nfr2-matrix`, 400 `seeded`, 3 `deliberately-refused`. Every line was answered by the library, by a fresh `timetravel` process (output drained concurrently; classified by exit code, stream, one line ending in a newline, the other stream empty) and by one Node batch on the compiled bridge, and compared text for text. The three refused lines are `limit-exceeded` on `positions` on every surface and every other line is a grid result. The tested-range check (sample rates, the tempo band with fractional tempos, the four meters, near-origin and hundreds-of-bars start positions, the division groups, the section counts) passes. The Node batch reads its answers one file at a time from `target/agreement/matrix/`, which the test clears first and removes after.

**The 24,000/24,001 request** (`fixtures/matrix/divisions-24000-24001.json`, 120 quarter-note BPM, 4/4, 48 kHz, one bar, divisions 24,000 and 24,001): both halves assert the file's content, so neither can drift to another request. Engine crate: the library's full typed result equals the model's. CLI crate: the program's and the bridge's answers equal the library's, and division 24,001 is unavailable with `framesPerStep` 24,000/24,001. The expected result (about 25 MB) is never committed, and the library and the model never write it.

**Recorded examples:** 16 files (four U1, twelve added) on three surfaces; the library's answer equals the record on the decoded and the typed path.

**The error matrix:** 29 raw cases in `fixtures/raw/` (19 before, ten new): `missing-bar-count` (`required`), `start-bar-zero` (`positive-whole-number`), `tempo-zero` (`greater-than-zero`), `meter-numerator-33` (`allowed-range`), `grouping-sum-3-in-4-4` (`grouping-sum`), `tempo-7-decimal-digits` (`tempo-decimal-digits`), `start-bar-over-limit` (`start-bar`), `bar-count-over-limit` (`bar-count`), `division-over-limit` (`division`) and `positions-over-limit` (`positions`); each intended failure was confirmed by hand against the contract summary's rule and limits tables before its `expected` was committed. For every case the library's answer equals the committed `expected` byte for byte first; then the real program (standard error, exit 2, standard output empty) and the bridge equal it. The invalid UTF-8 case (bytes) runs on the byte decoder and the program only, because the bridge takes text, so the bridge sees 28 of 29. The oversized request is generated in the test (`request-bytes`). The completeness test compares in both directions and passes: every reachable (code, rule or limit) pair has a case, and every case names a documented pair; the named exclusions are `exact-value-bound`, `exact-integer-magnitude`, `first-slice-subset`, `not-yet-supported`, `engine-failure`, `wasm-start-failure` and `unexpected-argument`.

## 5. Step 4c and its guard

Step 4c is a function in the `ENABLE_TESTS` block after 4b. It runs two named cargo commands (never `--ignored` for the workspace), each captured and printed, each required to exit 0 and produce exactly one `test result:` line reading `ok. <declared> passed; 0 failed`, with the count declared beside the command (7 and 1) and a count of zero refused before anything runs. It prints a line per command with its time.

The guard was shown to fail by editing the script temporarily and then restoring it (the committed script is the correct one):

1. **Wrong exact test name** (`model_agrees_on_divisions_24000_and_24002`): the model half ran `0 passed … 39 filtered out` with exit 0, and the step failed: "check: model half of 24,000/24,001: expected 'test result: ok. 1 passed; 0 failed' … got: test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 39 filtered out" and "check: FAILED at step 4c (cross-surface matrix)" (after 48 s).
2. **Wrong declared count** (8 for the matrix): the seven matrix tests passed, and the step failed: "expected 'test result: ok. 8 passed; 0 failed' … got: test result: ok. 7 passed" and "FAILED at step 4c" (after 46 s).
3. **A declared count of zero:** "the declared test count '0' must be a positive whole number (a count of zero would let an empty run pass)" and "FAILED at step 4c" (at once).

Then the unmodified script passed the whole check (section 2).

## 6. The lookup tests and timing

The lookup tests are listed in section 3. The timing test (`recorded_timing_build_and_lookup_of_every_committed_example`, run with `-- --nocapture`, on the ordinary unoptimised test build, so an indication and not a measurement of release speed) printed: **build of 16 examples 11.897 ms; mean lookup 3.528 µs over 32,000 lookups.** NFR3.3 asks for a recorded figure and no gate.

## 7. Data size

Committed test data (the figure step 3c prints; every file under `fixtures/` and every non-source file under `crates/*/tests/`): **605,113 bytes in 52 files**, against the aim of about 2 MB and the limit of 2,000,000 bytes (472,139 bytes at U3's end). The twelve added recorded files are at most 20,394 bytes each (`bars-5-to-8.json`); the largest file in `fixtures/grid/` is the U1 `two-bar-divisions-2-6-nearest.json` at 29,404 bytes.

## 8. The departure for divisions 24,000 and 24,001

The owner's U4 Functional Design Q2 decision: divisions 24,000 and 24,001 are **not** recorded examples, because the eligible result is about 25 MB, far over the 60 KB per file the team agreed. They are checked at run time against the independent reference model (section 4). This departs from AC6.2.2, the unit definition (`unit-of-work.md`), `components.md` and the earlier wording of the contract summary's C4. C4 is amended in this Bolt (the one inception file edited): it now carries the lookup key rule (tempo text exactly as supplied; defaults applied before matching, so an omitted `dotted` equals `false`; the 64-entry division limit checked on the supplied list before sorting and deduplication, so a longer list has no key and is a miss; divisions sorted ascending numerically and deduplicated; `frameRounding` as supplied; duplicate keys, duplicate names, unreadable texts and unkeyable requests refused when a set is built) and a sentence stating that 24,000 and 24,001 are checked at run time through `fixtures/matrix/divisions-24000-24001.json`. The other inception documents keep their wording, with this departure as the record. The contract version stays `0.1`.

## 9. Files changed

From `95d3aed` to `1d30063` (plus the Step 14 document), 37 files, 4,493 insertions and 275 deletions in the product folders:

| File | Change |
|------|--------|
| `crates/timetravel-contract/src/recorded.rs`, `src/lib.rs` | new: `RecordedSet`, `RecordedExample`, `RecordedSetError`; exported |
| `crates/timetravel-contract/tests/recorded.rs` | new: 25 lookup and build-failure tests |
| `crates/timetravel-contract/tests/error_matrix.rs` | new: the completeness test and the limits-table reader (4 tests) |
| `crates/timetravel-engine/tests/reference_model.rs` | the recorded-example writer, the recorded-example checks, the hand-worked values, the model half |
| `crates/timetravel-engine/tests/compat.rs`, `tests/fixtures.rs` | folder pins changed in place (the four U1 files stay pinned; other recorded examples allowed) |
| `crates/timetravel-cli/tests/support/mod.rs` | new: bounded wait, classification, Node runner, difference reporter |
| `crates/timetravel-cli/tests/matrix.rs` | new: 7 ignored step 4c tests |
| `crates/timetravel-cli/tests/agreement.rs`, `tests/process.rs` | use the shared module; recorded examples and the raw-case two-step proof; 7 support tests |
| `scripts/wasm-agreement.mjs` | optional fourth argument, an answers directory |
| `scripts/check.sh` | step 4c; header comment |
| `fixtures/grid/` | twelve recorded files |
| `fixtures/raw/` | ten raw error cases |
| `fixtures/matrix/divisions-24000-24001.json` | new: the one request of the 24,000/24,001 check |
| `README.md` | step 4c, its two on-demand commands, the recorded examples and the regenerate command, the layout row |
| `docs/checkpoints/b4-u4-cross-surface-checks.md` | new: the short summary |
| contract summary (AI-DLC record) | C4 amended (section 8) |

`AGENTS.md`, `.vscode/settings.json` and `.gitignore` are unchanged. `Cargo.lock` is unchanged. The engine, decoder, bridge, program and viewer sources are unchanged.

## 10. Deviations from the plan and the design

1. **Support module path.** The shared test module sits at `crates/timetravel-cli/tests/support/mod.rs`, the path the plan names; it first landed elsewhere and was moved by `5636df2` to the planned path.
2. **The model half sits in `reference_model.rs`, selected with `--ignored --exact`,** not in a test file of its own (the recorded deviation from NFR3.6's own-file wording; the owner confirms it in decision 3 below).
3. **Step 4c prints each command's output after the command finishes,** not as it runs (the design says "captured and printed"), so a long matrix run shows no progress until it ends.
4. **The guard proofs ran through the whole script,** so each cost the steps before 4c (about 2 to 3 minutes). The first proof's output was written to a scratch file under `target/` by a shell redirect, which the working rules did not allow; it was read back, then deleted, and the later proofs were read straight from the tool result. No product file was touched by it.
5. **45 new tests against a planning figure of about 55.** The figure is not a gate; every acceptance check in the plan is covered.
6. **The step 1 baseline of the pre-change check was recorded earlier in the session** and is not repeated here.

## 11. Unverified, carried forward

U4 changes no viewer code, so the browser items are exactly as at B3 and stay **unverified**: Safari (cannot be driven without `safaridriver --enable`, which needs an administrator's password); VoiceOver (AX-31); the three outstanding Firefox checks (AX-15 focus outline, AX-27/28 contrast, AX-29 1024 px width); a real WebAssembly trap in a browser engine other than Node's; Chrome and Firefox in normal (non-headless) windows. The compiled bridge was exercised in Node only. The CLI measurement of U3 was not repeated (U4 changes no program path).

## 12. Machine and tool versions

Apple M1 Pro, 10 logical processors, 32 GiB; macOS 26.7.3; rustc and cargo 1.93.1 (`01f6ddf75` 2026-02-11); target `wasm32-unknown-unknown`; cargo-llvm-cov 0.9.2; wasm-bindgen 0.2.130; Node v26.3.0; Trunk 0.21.14.

## 13. For the owner to confirm at the checkpoint

1. **The twelve recorded examples and their names** (`bars-5-to-8`, `bar-5-alone`, `adjacent-128-bpm-bar-1`, `adjacent-128-bpm-bar-1-nearest`, `adjacent-128-bpm-bar-2`, `adjacent-128-bpm-bar-2-nearest`, `one-seventh-of-a-beat-and-nearest`, `six-eight-3-3-dotted-quarter`, `meter-3-4-divisions-2-3`, `meter-7-8-2-2-3-divisions-2-3`, `fractional-tempo-133-3`, `one-bar-no-divisions`), each written by the independent model.
2. **Step 4c's form** (two named cargo commands with declared counts 7 and 1, never workspace-wide `--ignored`) and its time: 56 s against 90 s, the total 4 min 28 s against about five minutes. Both aims were met.
3. **The model half in `reference_model.rs`** selected with an exact name, rather than a file of its own.
4. **The departure for divisions 24,000 and 24,001** and the amended C4 (section 8).
5. **Approving `bash scripts/check.sh` with step 4c** as the registered local command for the merge, as the design says approval of the step is part of approving the Bolt.
