# Code Summary — u2-engine-and-contract (Bolt 2)

What Code Generation built for U2, the complete engine and the complete public contract, as of internal checkpoint 5 (plan Steps 1 to 21; Step 22, the owner's approval of the Bolt, is not done). Branch `bolt-2-u2-engine-and-contract`, from `main` at `17bf5b0`; eight commits (`c88f138` to `5cecbd5`) that the squash merge will fold into one. The full evidence is in `checkpoint-evidence.md` in this folder.

## Files created or modified

Everything is under the repository root. 60 files changed, about 13,000 lines added.

| Path | What changed |
|------|--------------|
| `crates/timetravel-engine/src/exact.rs` | `ExactFraction` and `FramePosition` reduce before they multiply, try checked 128-bit arithmetic first and fall back to the wide path; the bound `2^127 − 1` is applied to the reduced result; one scoped lint allow (below) |
| `crates/timetravel-engine/src/exact_wide.rs` (new) | The wide path, a private child module of `exact` (declared with `#[path]`); the only file that names `num_bigint`; every operation is a `BigInt::checked_*` call; `TT_FORCE_WIDE_MARKER` and the forced mode exist only under the `force-wide` feature |
| `crates/timetravel-engine/src/input.rs` (new) | The shared check vocabulary: `WholeInput` (negative, a 64-bit value, or too large), `Field`, `Rule`, `LimitName`, `Rejection`, `Limits` |
| `crates/timetravel-engine/src/timeline.rs` | Validators for tempo text, counted note, meter numerator and denominator, beat grouping (each entry compared with the numerator before adding, so the sum cannot overflow) and sample rate; the timeline builder |
| `crates/timetravel-engine/src/range.rs` | Start bar and bar count checks; the half-open range rule for any start bar and count |
| `crates/timetravel-engine/src/generator.rs` | `check_divisions`, `plan` (one pattern per distinct group size by a k-way merge, with the weighted early stop at 200,000 before any position is built) and `expand` (patterns reused at each bar's exact offset) |
| `crates/timetravel-engine/src/api.rs` | `TypedGridRequest` (new, additive), `answer_typed`, one internal form for both paths, the fixed field order, the version check first (`"99"` is `invalid-field` `version-format`, `"99.0"` is `unsupported-version`), the U1 narrow limit checks on both paths; the first-slice support check (`recognize`, `SupportedCase`) and its `not-yet-supported` answers are removed. `answer` and `answer_encoded` keep their signatures; `answer_with` now passes the closure a `ValidatedRequest` where U1 passed the removed `SupportedCase` |
| `crates/timetravel-engine/Cargo.toml`, `src/lib.rs`, `Cargo.lock` | `num-bigint =0.5.1` (normal), `num-rational` 0.4.2 (development), the `force-wide` feature (off by default), the `arithmetic_side_effects` lint scoped to non-test code |
| `crates/timetravel-contract/src/messages.rs` | Constructors and wording for every error added in U2 (BR6.3); `not-yet-supported` and `first-slice-subset` stay in the vocabulary, reserved. The contract crate has no other source change |
| `crates/timetravel-engine/tests/` | New: `exact.rs`, `timeline.rs`, `range.rs`, `generator.rs`, `api.rs`, `reference_model.rs` (the independent `BigRational` model, inline modules), `no_panic.rs`, `compat.rs`; `fixtures.rs` updated |
| `crates/timetravel-contract/tests/vocabulary.rs` (new) | New messages, every rule of the vocabulary table, reserved codes, the AC5.1.3 and AC5.1.4 documentation tests |
| `crates/timetravel-measure/` | `compat_observe` (the U1 observation program), `compat_variants.rs`, `compat_sha256.rs`; the native timing program extended to cases a to g with `--once`; a test-only `force-wide` feature; `default-run` set to the timing program |
| `crates/timetravel-cli`, `crates/timetravel-bridge`, `crates/timetravel-viewer-core` | Expected values and raw-case lists only (the three superseded raw cases); no feature added |
| `fixtures/compat/` | The observed U1 answers: `groups.json`, `variants.json`, `frozen-fixtures.sha256`, `README.md` |
| `fixtures/matrix/` | `requests.jsonl` (821 requests) and `manifest.json`: shared cases for U3 and U4 |
| `fixtures/raw/` | `invalid-tempo-text-abc.json` (replaces `not-yet-supported-tempo-121.json`), `frame-rounding-floor.json` (renamed), `large-integer-sample-rate.json` (new expected outcome) |
| `scripts/check.sh`, `scripts/measure-bridge-wide.sh` (new) | Per-step times and total; steps 2b, 3b, 3c and 4b; marker, control-build and confinement checks; the forced-wide bridge measurement build into `target/bridge-measure/` |
| `measure/` | The browser page and scripts extended to cases a to g (`cases.txt`, `case-*.json`); the tempo-121 error cases of the browser checks use tempo `abc` |
| `README.md`, `docs/checkpoints/b2-u2-engine-and-contract.md` | README updated (what U2 changed, the steps of `check.sh`, the measurement and compatibility commands, expected sizes); the short evidence summary for the squash commit |
| Contract summary (record, outside the repository tree) | A subsection "Expected sizes and timings of the largest results (measured in U2)" under the limits |

Not touched: `AGENTS.md`, `.vscode/settings.json`, `.gitignore` (the person's files); the U1 fixtures `fixtures/grid/*` and the nesting-depth raw cases (byte-identical). Written in the AI-DLC record only: the plan's checkboxes, this file, `checkpoint-evidence.md`, `traceability.json` and `source-manifest.json`.

## Key implementation decisions

- **One path, two entry points.** `TypedGridRequest` (tempo text, `u64` whole numbers, `CountedNote` and `FrameRounding` enumerations) is converted once into the decoder's exact-integer request; the decoded and typed calls run the same owners in the contract's fixed order, so the same bad request gives the same error on both. The counted-note and `frameRounding` conversions sit at their own place in that order, not before earlier fields are checked (tested with a bad note beside a bad tempo).
- **Free-function validators.** The checks of BR1.1 are free functions (`parse_tempo`, `check_meter_numerator`, and so on) rather than a constructor returning the failure, because `EngineApi` must put the counted-note conversion between the tempo and the meter. This is a design deviation noted below.
- **Exact arithmetic.** Reduce first, try checked `i128`, repeat an overflowing step on the wide path and reduce, then apply the bound to the reduced result. The whole engine suite also passes with the wide path forced, in a separate `scripts/check.sh` step with a separate Clippy run.
- **The size guard.** A request over 200,000 positions is refused before any position list exists; `GridError::TooManyPositions { pattern_entries_built }` lets the tests bound the work done before the refusal (200,001 entries for a single span, 50,001 for four equal spans, whose first refused total is 200,004). The plan asked for a check that no list is allocated; a counting allocator needs `unsafe`, which the workspace denies, so the bounded-work assertion and the structure of `plan` (it returns `Err` before any `Grid` exists) stand in for it.
- **No new `Limits` field.** The position limit is passed to `plan` and `generate` as an argument, because the checkpoint-2 tests build `Limits` as a struct literal.
- **Compatibility.** The U1 answers were observed on the clean `17bf5b0` build before any engine or contract change (commit `c88f138`); the compatibility test includes the generator source by `#[path]` (no new dependency) and carries a small JSON reader because the engine crate has no JSON dependency.
- **Frame-rounding wording.** "Frame rounding must be nearest." replaces the literal BR6.3 template, which would read "must be one of nearest" for a single allowed word. Accepted by the conductor; listed for the owner.

## Scoped lint allows

The `arithmetic_side_effects` lint covers non-test engine code. There is **one** scoped `#[allow(clippy::arithmetic_side_effects)]`: on `gcd` in `exact.rs`, because the divisor `b` is non-zero inside the loop, so the `u128` remainder cannot panic. Everything else uses `checked_*` or `saturating_*`; `exact_wide.rs` needs no allow because every operation is a `BigInt::checked_*` call. (The design expected about 22 sites.) The decoder in the contract crate stays outside the new lint, as designed.

## Test coverage summary

407 native tests pass, 0 fail, 1 ignored (the test that regenerates `fixtures/matrix/` on purpose). Engine, `EngineApi`, shared contract and decoder line coverage is 97.38% (regions 95.15%, functions 96.73%) against the 80% floor. The U2 test files:

| File | Tests |
|------|-------|
| `crates/timetravel-engine/tests/exact.rs` | 20 |
| `crates/timetravel-engine/tests/timeline.rs` | 24 |
| `crates/timetravel-engine/tests/range.rs` | 18 |
| `crates/timetravel-engine/tests/generator.rs` | 42 |
| `crates/timetravel-engine/tests/api.rs` | 40 |
| `crates/timetravel-engine/tests/reference_model.rs` | 28 (+1 ignored generator) |
| `crates/timetravel-engine/tests/no_panic.rs` | 23 |
| `crates/timetravel-engine/tests/compat.rs` | 16 |
| `crates/timetravel-contract/tests/vocabulary.rs` | 12 |
| unit tests in `src/exact_wide.rs` | 5 |

The run reaches the same results with the wide path forced (`cargo test -p timetravel-engine --features force-wide`). The browser checks (`measure/browser-checks.mjs`) were rerun on the final tree: Chrome 158.0.8127.89, 26 of 26; Firefox 160.0, 23 of 26 with 3 not run. Details by check are in `checkpoint-evidence.md`.

## Tests written but not executed in this stage

None of the native tests was skipped. Not run: AX-15 (focus outline), AX-27/28 (contrast) and AX-29 (1024 px) in Firefox, because headless Firefox cannot show a focus outline and has no colour-scheme or window-size emulation; every check in Safari, which cannot be driven without an administrator's password; the VoiceOver pass (AX-31), which needs a person; Chrome and Firefox in normal (non-headless) windows; a real WebAssembly trap in a browser engine other than Node's.

## Deviations from the plan

1. **Flat file layout.** The file tools cannot create folders and a shell `mkdir` is not permitted, so the wide path is `src/exact_wide.rs` (declared in `exact.rs` with `#[path]`, still a private child and the only file naming `num_bigint`) instead of `src/exact/wide.rs`; the reference model is inline modules of `tests/reference_model.rs` instead of `tests/reference/`; the measurement case files sit in `measure/` as `cases.txt` and `case-*.json` instead of `measure/cases/`.
2. **A new engine module, `input.rs`,** that the plan's module list does not name.
3. **Free-function validators** instead of a constructor that returns the failure (reason above).
4. **No allocation test for refusals** (reason above).
5. **Steps 2b and 4b** of `scripts/check.sh` are separate steps; the design table folds the forced-wide Clippy run and test suite into steps 2 and 4 as separate invocations. A change to the command's steps, reported to the owner.
6. **Extra variant kinds** in `compat_observe` beyond those the plan listed (member order, layout, document white space and a combined set of 1,000 requests); all are accepted by U1 and reduce to their group.
7. **`default-run`** was set to the timing program in the measure manifest so that plain `cargo run -p timetravel-measure` still runs it.
8. **One rule slip.** A developer used a `python3` heredoc once to delete a temporary stub block from `timeline.rs` that it had written itself (the stubs were never committed); every other file was written through the file tools.
9. **Test counts differ from the instructions.** `unit-test-instructions.md` planned about 250 new tests; U2 added about 182 (the new tests in the table above); the workspace total is 407 including U1's 212. The planning figure was not a gate. The instructions file is the approved one and was not rewritten.
10. **The commits do not show the test-first order** (each internal checkpoint is one commit that holds tests and behaviour together); the order is recorded in the next section from the developers' build reports.

## Test-first record (Red then Green)

Recorded from the build reports of each internal checkpoint. "Red" means the new tests were run and failed for the stated reason before the behaviour existed.

| Component | Red (before the behaviour) | Green |
|-----------|----------------------------|-------|
| Exact arithmetic (Step 4) | 4 of 11 new tests failed on U1's arithmetic (an intermediate `checked_add`/`checked_sub` overflowed although the reduced result fits): the cross-product-overflow sum, the sum that overflows before reduction, the exactly-at-the-bound case and a 6,000-pair property test against `BigRational`; the other 7 passed on U1's code (refusals beyond the bound, reduce-first products, the `EngineApi` mapping through the existing seam, nearest-frame cases, zero operands, `WIDE_FORCED`) | 20 passed in the file; 5 more in `exact_wide.rs`, written with the module |
| Timeline (Step 6) | 13 of 24 failed against deliberately wrong stubs (so the failures were assertions): tempo text and digits, meter numerator and denominator, beat grouping, sample rate; the 11 that passed are 6 U1 tests and 5 on timeline construction U1 already satisfied. After implementation one test failed (`TooLarge` entries treated as "below 1"), fixed with `WholeInput::is_below_one` | 24 passed |
| Range (Step 7) | 3 of 18 failed against stubs (start-bar limits, bar-count limits, limits-are-supplied); two other tests failed on an arithmetic mistake in the tests' own expected values (the maximum request ends at 1,009,999 bars from the origin) and were corrected before implementing; the maximum request and the frame-address extreme already passed on U1's `resolve` | 18 passed |
| Grid generator (Step 8) | The test target did not compile (`check_divisions`, `plan`, `GridError`, `GridPlan` and the five-argument `generate` did not exist) | 42 passed on the first run after implementing |
| `TypedGridRequest` and `EngineApi` (Step 9) | The test target did not compile (`TypedGridRequest`, `TypedTempo`, `TypedMeter`, `ValidatedRequest`, `answer_typed` did not exist) | 40 passed |
| Contract vocabulary (Step 10) | 19 errors for the missing constructors | 12 passed |
| Reference model, matrix, no-panic, compatibility (Steps 11 to 14) | They test code that already existed: 23 of 28 reference-model tests passed on the first run (two failures were mistakes in the tests, one too slow, three needed `fixtures/matrix/`, which did not exist yet); 22 of 23 no-panic tests passed (the failure was a wrong expectation: division 1,000,000 at 192 kHz fits no span and is accepted); all 16 compatibility tests passed. **No engine bug was found** by any of them | 28 + 23 + 16 passed |
| Superseded raw cases (Step 15) | The workspace tests and both lint runs went green once the expectations and file names were updated | green |
