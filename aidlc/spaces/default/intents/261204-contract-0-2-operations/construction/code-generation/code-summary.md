# Code summary: TimeTravel contract 0.2

Written 2026-12-04T18:53:29Z, at branch `contract-0-2-operations`, HEAD `dcaa8ca`, from `main` (`1e5d6a6`). Zero-Unit, stage-level work: no `source-manifest.json`. Nothing is merged; `main` stays at `1e5d6a6` until the owner approves the squash merge.

## What was built, per plan step

| Step | Built | Commit |
|------|-------|--------|
| 1 | Branch; runner readiness; existing suite on the unchanged tree (915 passed, 0 failed, 11 ignored); the frozen 0.1 baseline `fixtures/compat/outcomes-0-1.tsv` and its capture test, run once on the unchanged tree | `6219684` |
| 2 | `docs/proposals/` committed as inputs; the contract summary amended (R2); valid-input size figures; 14 operation examples (2 envelope, 8 resolve, 4 reexpress), 3 inverse files (20 pairs), 19 new raw error cases, `version-99-0.json` changed; the model writer `regenerate_operation_examples` | `3139dad` |
| 3, 4 | Contract crate: limits, supported versions, `Operation`, `ResolveRequest`, `ReexpressRequest`, `decode_any_request`, exact integers as canonical text, new messages and error constructors (D2 version rule), `ResolveResult`, `ReexpressResult`, `Answer`, `encode_answer`, fixture parsers, crate docs. Tests written first (red) | `3b5beea` |
| 5, 6 | Engine: `exact::SplitTime`, `operations.rs` (`resolve_points`, `reexpress_points`), `answer_any_encoded`, `answer_resolve_typed`, `answer_reexpress_typed`, crate docs. Tests written first (red: E0432 on the missing entries) | `2ec21da` |
| 7 | CLI runner generic over `Into<Answer>`, `main.rs` and the bridge on the dispatcher; `agreement.rs` operation, inverse, legacy-baseline and replay tests on the library, the real CLI process and the compiled Wasm | `31cee21` |
| 8 | Compatibility checks: `compat_0_2.rs` baseline comparison, `version-99-0` exception apart, 0.2 replay with `operation` omitted and as `grid`, `operation` in a 0.1 request; three new ignored matrix tests; the two `scripts/check.sh` edits | `e45b6aa` |
| 10 | `measure/batch-wasm.mjs` and a section in `measure/README.md` | `7da38d5` |
| 9 | `docs/wire-reference.md`, `docs/api.md`, `docs/schema/request-0.2.schema.json` and `outcome-0.2.schema.json`, `README.md` compatibility section and counts, `docs/checkpoints/0-2-operations.md` | `dcaa8ca` |
| 11 | Local merge checks, run at `dcaa8ca` (results below) | none (no file change) |
| 12 | This file, `traceability.json`, the ticked plan | none (AI-DLC record, not committed) |

`git log --oneline 1e5d6a6..HEAD`:

```
dcaa8ca 0.2: API docs, wire reference, 0.2 schemas, README compatibility section, checkpoint summary
7da38d5 0.2: 10,000-point eight-rate batch through the compiled Wasm bridge (measure/batch-wasm.mjs)
e45b6aa 0.2: compatibility checks on the dispatcher; matrix replay under 0.2; check.sh declared counts
31cee21 0.2: CLI runner and bridge on the dispatcher; three-surface agreement tests
2ec21da 0.2: engine (resolve, reexpress, dispatcher, split-time exact helper)
3b5beea 0.2: contract crate (operation envelope, resolve and reexpress requests, answers, vocabulary)
3139dad 0.2: contract text, fixtures and the proposal inputs (red inputs)
6219684 0.2: freeze the 0.1 baseline (outcomes-0-1.tsv)
```

## Files by area

From `git diff --stat 1e5d6a6 HEAD -- . ':!aidlc'`: 86 files changed, 14,275 insertions, 395 deletions. The viewer crates, `Cargo.toml`, `Cargo.lock` and `Trunk.toml` are untouched (no new dependency).

| Area | Files | Lines (+/-) |
|------|-------|-------------|
| Contract crate source | `decode.rs` 459, `encode.rs` 45, `error.rs` 49, `fixtures.rs` 347, `lib.rs` 74, `limits.rs` 24, `messages.rs` 174, `request.rs` 193 (new types), `result.rs` 131, `version.rs` 38 | about 1,530 changed |
| Contract crate tests | new `operations.rs` (1,346, 30 tests); extended `decoder.rs`, `error_matrix.rs`, `fixtures_format.rs`, `vocabulary.rs` | about 1,740 changed |
| Engine source | new `operations.rs` (401); `api.rs` 868, `exact.rs` 243, `exact_wide.rs` 89, `lib.rs` 68, `generator.rs` 2 (`split_by_availability` made `pub(crate)`) | about 1,670 changed |
| Engine tests | new `operations.rs` (1,073, 30 tests), `inverse.rs` (196, 4 tests), `compat_0_2.rs` (759, 8 tests); extended `api.rs`, `compat.rs`, `exact.rs`, `fixtures.rs`, `reference_model.rs` (943) | about 3,500 changed |
| CLI source | `runner.rs`, `main.rs`, `lib.rs` | about 107 changed |
| CLI tests | `agreement.rs` (834), `matrix.rs` (269), `support/mod.rs` | about 1,120 changed |
| Bridge | `crates/timetravel-bridge/src/lib.rs` (85) | |
| Fixtures | `envelope/` 2, `resolve/` 8, `reexpress/` 4, `inverse/` 3, `raw/` 19 new + 1 changed, `compat/outcomes-0-1.tsv` (877 lines: 8 header lines + 869 data lines) | 36 new example files plus the baseline (37 added files under `fixtures/` in all, by `git diff --name-status 1e5d6a6 HEAD -- fixtures`) |
| Documentation | `README.md`, `docs/api.md`, `docs/wire-reference.md`, `docs/schema/*-0.2.schema.json` (2), `docs/checkpoints/0-2-operations.md`, `docs/proposals/` (3, inputs) | |
| Scripts and measurement | `scripts/check.sh` (4 lines: `MATRIX_TEST_COUNT` 7 to 10, `outcomes-0-1.tsv` in `TEST_DATA_REQUIRED`), `measure/batch-wasm.mjs` (507), `measure/README.md` | |
| AI-DLC record, outside the stat | the contract summary of `261130-time-grid-engine` amended by the diff (R2), committed in `3139dad` | |

## Test counts

Read from `cargo test --workspace --locked -- --list` at `dcaa8ca`, summed with `awk` over the `: test` lines: **1,049 tests listed** (including ignored ones). The unchanged tree had 926 (915 passed plus 11 ignored, from the Step 1 baseline run), so **123 tests are new**. The plan said "about 90"; the plan's own estimate was low, and the count above is the listed one.

Targets this work added or changed (listed counts, each target's total):

| Target | Listed | Note |
|--------|--------|------|
| `timetravel-contract` `tests/operations.rs` | 30 | new |
| `timetravel-contract` `decoder` / `error_matrix` / `fixtures_format` / `vocabulary` | 18 / 4 / 8 / 14 | extended |
| `timetravel-engine` `tests/operations.rs` | 30 | new |
| `timetravel-engine` `tests/inverse.rs` | 4 | new |
| `timetravel-engine` `tests/compat_0_2.rs` | 8 | new; includes the ignored `capture_outcomes_0_1` |
| `timetravel-engine` `exact` / `fixtures` / `compat` / `api` / `reference_model` | 27 / 11 / 19 / 40 / 46 | extended; `reference_model` includes the ignored writers and the model half |
| `timetravel-cli` `agreement` / `process` / `matrix` | 23 / 15 / 12 | extended; 10 of `matrix` are the ignored step 4c tests (7 existing, 3 new) |
| `timetravel-cli` lib (runner) / `timetravel-bridge` lib | 24 / 12 | two new runner tests; three changed or new bridge tests |
| Doctests (bridge, contract, engine) | 1 / 5 / 7 | |

Step 4c ignored list (`-- --ignored --list`): 10 tests, the 3 new being `matrix_every_line_equals_its_0_1_baseline_on_the_library_the_program_and_the_bridge`, `..._replayed_under_0_2_with_operation_omitted_...` and `..._with_operation_grid_...`.

## The immutable 0.1 baseline

- `shasum -a 256 fixtures/compat/outcomes-0-1.tsv`: `603067c635e1d3881d8d74e793528001cc1e20bf17d9ab67a0be7cd838231f7d` (88,566 bytes), the value recorded at capture.
- `git diff 6219684 HEAD --stat -- fixtures/compat/outcomes-0-1.tsv`: **empty**. The file is unchanged since its first commit.
- `git diff --stat 1e5d6a6 HEAD -- fixtures/grid fixtures/viewer fixtures/matrix fixtures/compat/frozen-fixtures.sha256 fixtures/raw`: 20 files, 139 insertions, 1 deletion. `--name-status` shows 19 `A` (the new raw cases) and one `M`, `fixtures/raw/version-99-0.json`. Of the existing files, **only `version-99-0.json` changed**; `grid`, `viewer`, `matrix` and `frozen-fixtures.sha256` have no change.

## Verification results (measured at HEAD `dcaa8ca`, 2026-12-04)

- **`bash scripts/check.sh`: PASS.** Started 18:33:21Z, ended 18:42:52Z, script-reported 8m58s. Steps: 0 setup 1s, 1 format 1s, 2 lint 28s, 2b 0s, 3 build and markers 42s, 3b 2s, 3c 1s, 4 tests 2m48s, 4b force-wide 1m19s, 4c matrix 1m28s (10 passed; model half 1 passed), 5 coverage 2m08s.
- 2,319 tests passed counting repeated runs, 0 failed. Test data 775,951 bytes of 2,000,000.
- **New targets in the local checks (the plan's Step 11 confirmation).** `operations`, `inverse` and `compat_0_2` of the engine appear in steps 4, 4b and 5; the contract `operations`, and the CLI `agreement` and `process` appear in steps 4 and 5 (4b runs the engine only); step 4c reports `10 passed`.
- **Coverage (step 5): 95.22% regions, 96.06% functions, 97.58% lines; the 80% floor passed.** No threshold changed.
- **`bash scripts/check-recorded.sh`: PASS** (stale-build, tools, cli-build, recorded-build, native-tests, clippy, marker-proof, test-variant, browser 13 passed 0 failed, coverage). Pre-coverage 3m28s, total 4m37s. Report: `target/check-recorded/report-dcaa8ca-20261204T184256Z.txt`.
- Clippy with warnings as errors passed (check.sh step 2, and the force-wide clippy during Step 8).

### Not run, unverified

- `node measure/browser-checks.mjs`: not run for 0.2. The viewer source is unchanged, but the WebAssembly bridge module it loads changed (it now runs the new dispatcher). The full Chrome viewer suite and browser latency were not run for 0.2 and are **UNVERIFIED for 0.2**. The Node cross-surface byte-equality tests are Node evidence, not browser evidence. Safari, Firefox, screen readers including VoiceOver, normal non-headless windows, a real trap outside headless Chrome and Node, and the 164-frame walkthrough stay unverified.
- `bash scripts/verify-clean-checkout.sh <exact squash commit>` (the existing clean-delivery smoke): pending; to be run on the exact squash commit at merge time. `Full run: yes` is not yet recorded.

## Wasm run: 10,000 points, eight rates (Node, not a browser)

Binary built from `e45b6aa`; `node measure/batch-wasm.mjs`. The script parsed the response and failed on the first miss; it did not fail.

### Measured

| Measurement | `reexpress` 10,000 × 8 |
|-------------|------------------------|
| Request size | 835,838 bytes |
| Response size | 13,002,076 bytes (UTF-8, as returned by `handleRequest`) |
| Checks | `kind` `reexpress-result`, 10,000 points, 80,000 conversions equal the independent BigInt recomputation |
| WebAssembly linear memory | 1,114,112 bytes before, 78,708,736 bytes after (75.06 MiB) |
| Node resident memory (apart from linear memory) | 152.83 MiB after the cold call; peak 272.03 MiB, which includes the script's own parse and recomputation |
| Call time | cold 129.5 ms; warm median 83.8 ms (no verdict) |

### Computed (from the valid-input generator, not measured)

| Figure | Value |
|--------|-------|
| `reexpress` 10,000 × 8 response | 13,002,077 bytes (counts the CLI's trailing newline; measured text is 13,002,076) |
| `resolve` response | 2,955,143 bytes |
| `reexpress` request | 835,838 bytes |
| `resolve` request | 685,791 bytes |

These replace the earlier typical figures (13,001,150 and 2,958,479 bytes), whose generator put a fraction of 1 or more on 1,666 of its 10,000 points.

### Inferred (an estimate, separate from the measurements)

About 53.3 to 69.4 MiB of WebAssembly memory for a 13 MB response, from 4.3 to 5.6 times the encoded size on the U2 grid cases. **The measured 75.06 MiB is above this range** (6.05 times the response). The inference is left as written; the wire reference says so. It also notes that the 123 to 161 MiB inferred for the 30 MB bound is probably low (an extrapolation of about 174 MiB, labelled as such).

## Deviations and open items

Read from `memory.md` of this stage.

1. **`compat.rs` changed, not "unchanged".** Its `version-other` variants include `"0.2"` among ten that U1 refused with `unsupported-version`; with 0.2 supported, that variant gives a 0.2 grid result. The two variant tests and the group-answer test now take the entry as a parameter and run twice (`answer_encoded` and the dispatcher), the one `0.2` variant counts toward the class and its first example accepts a 0.2 grid result; every other class and the `99.0` variants are asserted as before. No assertion was weakened or deleted.
2. **Other assertion changes forced by 0.2**: the engine `api.rs` S17 "0.2 is refused" case (its list now starts at 0.3), the supported-list expectations in `api.rs`, `decoder.rs`, `vocabulary.rs` and the bridge test, `fixtures.rs` raw-case test (now through the dispatcher and requiring 29 + 19 files), and one type annotation in two runner tests (`Err::<GridResult, _>`).
3. **Baseline file is 877 lines, not 869**: 8 `#` header lines plus the 869 data lines. `compat_0_2.rs` changed after the baseline commit (`RAW_ADDED_FOR_0_2`, the 19 new raw names), in `3139dad`; the baseline itself is untouched.
4. **The 1,666-point generator correction.** The draft's typical-size figures used a generator with 1,666 of 10,000 fractions at 1 or more (invalid). The valid figures replace them, and a correction note is in `docs/proposals/contract-0.2.md`.
5. **Step 4c runtime.** The three new matrix tests take about 62 s each alone in a debug build (821 requests, about 160 MB of answers each). The 10 together took 38 s → 69 s in the subagent run (7 → 10 tests) and 1m28s in the full `check.sh` (about 1m00s to 1m05s in earlier runs), reported as measured. Every surface and line was kept rather than sampled.
6. **`check.sh` total, 8m58s, against the five-minute aim**: the aim stays missed (earlier runs 6m34s to 8m33s), a measured target, not a gate.
7. **Measured Wasm memory above the inferred range** (75.06 MiB against 53.3 to 69.4 MiB), reported as measured; the inference is not adjusted.
8. **Wasm script**: the instance is private in `wasm-bindgen --target nodejs` 0.2.130, so the script wraps `WebAssembly.Instance` while loading to read the memory (asserts exactly one instance). Each case runs in its own child process, so the hang guard is in the parent. No `batch-wasm.test.mjs` (the repository has none for its other by-hand measurement scripts).
9. **Doc/code disagreements reported, not fixed:**
   - the 0.1 `docs/schema/outcome-0.1.schema.json` comment on the error `version` (X3) still says every error carries `"0.1"`; true for a 0.1 request, untrue for a 0.2 request's error. The 0.1 schema files were to stay unchanged; the wire reference explains it and the 0.2 outcome schema has the new wording;
   - the draft says the 10,001-point request is added to the error matrix's generated cases, while `points-per-request` is on the matrix's not-reachable list; it is tested outside the matrix (engine `api.rs` limits-table test, `ops_the_point_count_is_checked_before_any_entry_is_judged`, `agreement_the_generated_10001_point_request_is_refused_identically`);
   - the 0.2 request schema follows the approved YAML and accepts `"version":"0.1"` with `"operation":"grid"` (TimeTravel refuses it with `unknown-field`); the wire reference lists it under what the schemas cannot express.
10. **Hand-built 0.1 typed `resolve` or `reexpress` request** (the contract is silent): refused with `unknown-field` on `operation`, version 0.1; tested by `ops_the_typed_entries_refuse_what_the_encoded_ones_refuse`.
11. **Schema check.** No JSON Schema validator is installed and none may be; the 0.2 schemas were checked with a one-off draft-07-subset validator at `target/schema-check-0-2.mjs` (git-ignored, not in `check.sh`), which passed all its expectations (14 operation examples, 16 grid and 2 viewer requests, 821 matrix requests both ways, 48 raw errors, 20 inverse pairs, 24 wrong requests and 8 wrong outcomes refused).
12. **Plan boxes left unticked**, with reasons:
    - Step 11, `node measure/browser-checks.mjs` is not run: a statement of what was not run, not an action done;
    - Step 11, `verify-clean-checkout.sh <exact squash commit>`: needs the owner's squash-merge approval and the squash commit, which do not exist yet.
13. **Three boxes ticked at this close-out, after being left unticked during the build** (not ticked then because the refusals live in a later layer). Each was verified now against the tests:
    - Step 2, the 10,001-point request generated and never stored: built in `ops_the_point_count_is_checked_before_any_entry_is_judged` (engine), `api_every_limit_name_in_the_contracts_limits_table_is_returned_by_a_request` (engine `api.rs`) and `too_many_points_case` of `agreement.rs` (three surfaces); no 10,001-point file exists in `fixtures/`;
    - Step 3, "Counts before entries": the decoder keeps counts, ranges, zero denominators and huge components (contract `the_decoder_keeps_counts_ranges_zero_denominators_and_huge_components_for_step_6`) and EngineApi refuses them (engine `ops_the_point_count_is_checked_before_any_entry_is_judged`, `ops_reexpress_the_rates_are_counted_then_checked_one_by_one`, `ops_a_fraction_is_below_one_and_has_a_positive_denominator`, and the remainder checks of `ops_reexpress_a_frame_at_the_bound_is_accepted_and_beyond_it_is_refused`); the raw cases `resolve-denominator-zero`, `resolve-fraction-not-below-one`, `reexpress-no-rates`, `reexpress-too-many-rates` run on all three surfaces in `agreement_the_nineteen_raw_cases_added_by_0_2_...`. This is covered at the engine and CLI layers, where the plan's text (`limit-exceeded` with the limit name) lives, and not at the contract-decoder layer alone;
    - Step 3, "Item order (D5)": shape faults in contract `shape_faults_are_found_in_the_fixed_order_and_the_lowest_index_wins`, value faults in engine `ops_the_first_failing_point_is_reported_whole_point_by_whole_point`, and the raw cases `resolve-shape-before-value` and `resolve-first-failing-point` in the contract raw-case test and the three-surface agreement.
14. **Checkpoint placeholders.** `docs/checkpoints/0-2-operations.md` (committed in `dcaa8ca`) still has `[PLACEHOLDER]` in its "Local checks" rows (lines 61 to 65), although `check.sh` and `check-recorded.sh` have now passed. It needs a follow-up commit by the owner or Build and Test before the squash merge (the `Full run: yes` row only after the squash commit exists); I did not edit docs in this step.
15. **Before the squash merge**: confirm again that `git diff 6219684 HEAD -- fixtures/compat/outcomes-0-1.tsv` is empty (it was empty at `dcaa8ca`), then run `verify-clean-checkout.sh` on the exact squash commit. The branch's working tree also carries uncommitted AI-DLC audit files and `intents.json`, which are not part of what is verified.
