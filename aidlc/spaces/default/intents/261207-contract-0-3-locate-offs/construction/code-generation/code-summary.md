# Code summary: TimeTravel contract 0.3 (locate with quantization, offset)

Written 2026-12-07, at branch `contract-0-3-locate-offset`, HEAD `ccafcd2`, from `main` (`048b583`, the verified 0.2). Zero-Unit, stage-level work: no `source-manifest.json`. Nothing is merged or pushed; `main` and `origin/main` stay at `048b583` until the owner approves.

## What was built, per plan step

| Step | Built | Commit |
|------|-------|--------|
| 1 | Branch; runner readiness; existing suite green on the unchanged tree; the frozen 0.2 baseline `fixtures/compat/outcomes-0-2.tsv` (457 cases) and `generated-0-2.jsonl` (400 seeded requests), captured once from the unchanged 048b583 sources by `capture_outcomes_0_2`, committed alone | `787f607` |
| 2, 3, 4 | Contract crate: versions 0.1/0.2/0.3, `LocateRequest`, `OffsetRequest`, `DurationUnit` (five units), time and duration inputs, `LocateResult`, `OffsetResult`, `Answer::Locate`/`Answer::Offset`, the `before-origin` rule, new field paths and messages, version-gated operation set, fixture parsers; 30 new contract tests (red first); 41 fixtures (12 locate, 9 offset, 20 raw) and the one changed `version-99-0.json`; the contract summary amended | `1aeea77` |
| 5, 6 | Engine: `exact::Num`, `BarLayout`, `Location` (wide fallback only in `exact_wide.rs`), `timing.rs` (`locate_times`, `offset_items`), `answer_locate`, `answer_offset`, `answer_locate_typed`, `answer_offset_typed`; the independent `BigRational` model and `regenerate_timing_examples` in `reference_model.rs`; 48 + 9 timing tests, 14 exact tests, 14 reference-model tests, 4 inverse tests (red first) | `9644a4b` |
| 7, 8 | Three-surface agreement (`agreement.rs`, `process.rs`), `compat_0_3.rs` comparison tests, two new ignored matrix tests, the two `scripts/check.sh` one-line edits | `65ffa00` |
| 9, 10 | `docs/wire-reference.md`, `docs/api.md`, `docs/schema/request-0.3.schema.json` and `outcome-0.3.schema.json`, `README.md`, `docs/checkpoints/0-3-locate-offset.md`; `measure/batch-wasm-0-3.mjs` and its README section | `cabfdad` |
| 9 | Measured Node figures entered in the wire reference and the checkpoint summary | `ccafcd2` |
| 11 | Local merge checks, run at `ccafcd2` (results below) | none |
| 12 | This file, `traceability.json`, the ticked plan | none (AI-DLC record) |

`git diff --stat 048b583 HEAD -- . ':!aidlc'`: 91 files, 16,917 insertions, 525 deletions. By area: contract crate 15 files (+3,024/−161), engine 17 (+8,454/−247), CLI 4 (+1,176/−60), bridge 1 (+5/−4, a doc comment), fixtures 44 (+1,327/−1), docs 6, measure 2, scripts 1 (2 lines), README 1. The viewer crates, `Cargo.toml`, `Cargo.lock` and `Trunk.toml` are untouched (no new dependency). The bridge and CLI sources changed only in doc comments and assertions: both were already generic over the dispatcher.

## Key implementation decisions

- **Operations are version-gated.** `locate` and `offset` are recognized from 0.3 only. A 0.2 request naming either keeps the exact 0.2 `allowed-value` error with the 0.2 three-name message, a 0.1 request keeps `unknown-field` on `operation`; a 0.3 request naming `phase` gets the five-name message. The difference in 0.3 is that the two operations are recognized; a 0.3 request still has to pass field validation.
- **Unit spelling.** The contract (draft 2.2/2.6) spells the unit `whole-notes`; the approved plan's decision table wrote `wholeNotes`. The contract text is what was built and fixtured.
- **Exactness.** `exact::Num` is an unbounded exact rational that tries `i128` first and falls back to the wide path in `exact_wide.rs`. Only required reduced outputs (the point, the tick, the residual, the offset target) are bound-checked against 2^127 − 1; intermediates never refuse. Both wide-intermediate offset items (span-based and frame-based) reach bar 1,000,000, span 1, 0/1.
- **Check order.** One pass per item: the located bar, then the tick's bar, then an unrepresentable output, lowest failing index reported (draft 2.7 step 7).
- **Quantization** uses per-span neighbour search (floor and ceil neighbour in each span), availability from `split_by_availability`; 64 divisions of 1,000,000 are answered without building a pattern.
- **Item cap versus byte cap.** A 10,001-item `offset` request is refused as `request-bytes` before the count is read (an item is at least 142 bytes); the `points-per-request` limit on items is tested on the typed path. A 10,001-time `locate` request reaches the count check.
- **Replay exclusion.** Under the 0.3 replay the only excluded request is `raw/operation-not-in-0-2` (it names `locate`). It is verified unchanged under 0.2 on all three surfaces; rewritten to 0.3 it is recognized as `locate` and refused at its first unknown field: `{"kind":"error","version":"0.3","code":"invalid-field","field":"startBar","rule":"unknown-field","message":"The request has a field the locate operation does not define: startBar."}`.

## Corrections made on the way (findings, with evidence)

1. **The accepted draft's computed `offset` response size was wrong.** The draft's 2,045,384 bytes came from a generator that put the fraction 5/5 = 1 on 1,158 of its 6,951 items (an invalid coordinate; the engine refuses that batch at `items[4].from.fraction`). For the valid 6,951-item batch (same 1,048,442-byte request) the independent recomputation gives 2,045,065 bytes with the trailing newline (2,045,064 as the bridge returns it), and the compiled bridge measures 2,045,064. Corrected in `docs/proposals/contract-0.3.md` and the contract summary, with a note; the approved plan and test instructions still quote the old figure (planning text, left as approved).
2. **The first full `check.sh` run failed at the coverage step (78.89%), then passed at 97.56%.** The first report listed every contract function twice, under two crate hashes with shifted line numbers: stale instrumented binaries from intermediate development runs were still in `target/llvm-cov-target`, and their never-run copies inflated the denominator. After `cargo llvm-cov clean --workspace` the unchanged command reported 97.56% and a second full `scripts/check.sh` passed. No threshold or check was changed. The exact-commit clean-checkout verification builds in a fresh clone, so it is not affected.
3. **The `item-form` message for `locate` times was misleading and is changed (owner decision at the Code Generation gate, R-02).** It read "Times[0] must give either a frame or seconds, not both." even for a time with neither form or a remainder without a frame. The 0.3 `locate` message is now one text for all three faults: "Times[0] must use one form: a frame with an optional remainder, or seconds." The `resolve` and `reexpress` point messages of 0.2 and every 0.1 and 0.2 error text are unchanged. Changed in `crates/timetravel-contract/src/messages.rs`, `fixtures/raw/locate-item-form.json` and the two contract tests that pin it; the contract test `a_time_needs_exactly_one_form_or_it_is_item_form_at_the_time` already covers both forms supplied, neither, a remainder alone, and a remainder with seconds.
4. **Stale doc comments** in `timetravel-cli/src/main.rs` and `timetravel-bridge/src/lib.rs` (still named 0.1 and 0.2) were updated.
5. **The "at most 7,331 offset items fit under the byte cap" ceiling was also imprecise** (found by the reviewer, confirmed here): 7,331 is the figure for the 142-byte item (unit `frames`, 4/4 at 120); the shortest item uses the unit `bars` (140 bytes) and a valid 7,435-item request is accepted, 7,436 refused. The conclusion (10,000 offset items can never be encoded) is unchanged. Corrected to 7,435 in the wire reference, the API guide, the checkpoint summary, the draft and the contract summary; the loose output bound of 8,403,698 B and the measurement script's printed draft-figures table still quote 7,331 as the draft's own computation.

**Original plan estimates beside the corrected figures** (the approved plan and test instructions keep the original text; these are the corrections):

| Quantity | Original plan or draft estimate | Corrected | Basis of the correction |
|---|---|---|---|
| `offset` response, 6,951-item valid batch | 2,045,384 B (computed) | **2,045,065 B** with the newline (2,045,064 B from the bridge) | independent exact recomputation, and the compiled bridge's measured response; the first figure came from a batch with 1,158 invalid items |
| Largest encoded `offset` batch under the byte cap | 7,331 items (item at least 142 B) | **7,435 items** (item at least 140 B, unit `bars`; 7,436 refused) | a valid 7,435-item request accepted and 7,436 refused by the engine, found by the reviewer; the typical-item batch is still 6,951 items |
| Memory for the large responses | inferred about 39 MiB (`locate`) and about 12 MiB (`offset`) from the 0.2 ratio | **measured** 31.13 MiB and 12.44 MiB linear memory | Node measurement; the inference is kept only as an estimate and is not quoted as an expectation |
| `locate` response | 6,757,228 B (computed, with newline) | 6,757,227 B measured (no trailing newline from the bridge) | unchanged apart from the newline |

## Test coverage summary

- 1,208 tests listed by `cargo test --workspace -- --list` against 1,049 at the 0.2 close-out: +159 (a count of listed tests, not a gate). New: contract `timing` 30, engine `timing` 48, `timing_typed` 9, `exact` +14, `inverse` +4, `reference_model` +14, `compat_0_3` +9 (13 in the file), `agreement` +13, `process` +1, two ignored matrix tests, plus extensions of existing contract tests.
- Verification map, as run (evidence about the frozen records and the specified replays, not a proof for every possible request): the 0.1 record (869 cases, SHA-256 `603067c635e1d3881d8d74e793528001cc1e20bf17d9ab67a0be7cd838231f7d`) and the 0.2 record (457 cases) through the 0.3 dispatcher on the library, the real CLI process and the compiled Wasm, an error by exact text and a result by byte length and SHA-256; `version-99-0` apart in both baselines (the one documented exception); the replay under 0.3 of the 16 grid, 2 viewer and 821 matrix requests, whose expected answer is the record's with only the `version` field changed (`0.3` where the version was identified, `0.1` before); the one request excluded from the replay (`operation-not-in-0-2`, which names `locate`) verified unchanged under 0.2; version gating; all 20 inverse pairs located from `time` and from `elapsedSeconds` (40 single requests, 6 batches), then resolved back; both wide-intermediate offset items; 41 fixtures identical on three surfaces; the seeded 0.3 matrix, qualified properties and the 64-division cost test.
- Cross-check of the 21 success documents: the Python `Fraction` model (outside the repository), the Rust `BigRational` model and the engine agree as parsed values; the Rust model's output is also byte-identical to the committed files.
- Engine line coverage floor: 97.56% of lines (floor 80%).

## Local merge checks (run at `ccafcd2`)

| Check | Result |
|-------|--------|
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |
| `bash scripts/check.sh` | **PASSED**, 8 min 55 s (the five-minute aim is a measured miss, not a gate): step 4 2 m 32 s, 4b 1 m 13 s, 4c **12 passed** 1 m 32 s, 5 coverage 2 m 38 s at 97.56%. A first run at the same commit failed at step 5 on stale coverage artifacts (finding 2) |
| Step 4c count | `matrix --ignored --list` lists exactly 12 tests; `MATRIX_TEST_COUNT` is 12 |
| New targets in the checks | `timing`, `timing_typed`, `compat_0_3` appear in step 4 (workspace), step 4b (force-wide, engine) and step 5 (coverage); the contract `timing` target in steps 4 and 5 |
| `bash scripts/check-recorded.sh` | PASSED at `ccafcd2`, 5 min 22 s (browser checks inside it ran) |
| `bash scripts/verify-clean-checkout.sh <exact squash commit>` | pending: runs on the exact squash commit after the owner approves the merge; `Full run: yes` is the only accepted evidence |

## Wasm batch measurements (Node, not a browser)

Commit `cabfdad` (code identical to `ccafcd2`), Node v26.3.0, wasm-bindgen 0.2.130, rustc 1.93.1, macOS arm64 (Apple M1 Pro). Measured, apart from the computed and inferred figures:

| | `locate`, 10,000 times | `offset`, 6,951 items | over the byte cap (6,952 items) |
|---|---|---|---|
| Every item equals the independent BigInt recomputation | yes (10,000) | yes (6,951) | refused `request-bytes` |
| Request / response bytes | 705,674 / 6,757,227 | 1,048,442 / 2,045,064 | 1,048,593 / 174 |
| Response against the viewer worker cap (8,388,608 UTF-16 code units) | 80.6% | 24.4% | — |
| Linear memory before / after | 1.06 / 31.13 MiB | 1.06 / 12.44 MiB | 1.06 / 2.13 MiB |
| Node resident peak (separate from linear memory) | 165.41 MiB | 113.88 MiB | 81.08 MiB |
| One warm call (no verdict) | 85.6 ms | 73.8 ms | 2.2 ms |

Computed: 705,674 B request and 6,757,228 B response (with newline) for `locate`; 6,951 items, 1,048,442 B request and **2,045,065 B** response for `offset` (corrected, finding 1); the 10,000-item `offset` output of 11,315,577 B is a theoretical bound no request reaches (at most 7,331 items fit under the byte cap). Inferred: the memory scaled from the 0.2 ratio (6.05×) was not reliable for 0.3 (the measured ratios are 4.83× for `locate` and 6.38× for `offset`), so it is not quoted as an expectation. The batches are sizes and memory at the item and byte caps; the `locate` batch contains no exact ties (3,333 times are ticks), which the fixtures and engine tests cover instead.

## Not verified, not run

- **Browser evidence for 0.3 is unverified.** The viewer source is unchanged, but the bridge module it loads changed, so the full Chrome viewer suite (`node measure/browser-checks.mjs`) and browser latency were not run; Safari, Firefox, screen readers, normal windows, a real trap outside Node and the 164-frame walkthrough also stay unverified. `check-recorded.sh` ran its own browser checks of recorded mode; that is not the full viewer suite.
- **Constraint for future viewer integration:** the viewer worker refuses an answer over 8,388,608 UTF-16 code units. A maximal 10,000-time `locate` answer (6.76 million) fits; the theoretical bounds do not (23.7 million for `locate`, 11.3 million for `offset`). Recorded, not changed.
- Schema validation of the 0.3 files was a one-off Node subset checker under `target/` (not committed, not part of `scripts/check.sh`); no JSON Schema validator is installed, and no new validator or CI step is planned (owner decision, R-03).
- Tests written but not executed in this stage: none. The ignored capture and regenerate tests are run by hand on purpose (`capture_outcomes_0_2` ran once; `regenerate_timing_examples` ran into a scratch folder and matched).

## Deviations from the plan

- Typed-entry tests are in `timing_typed.rs`, not in `timing.rs`, so the dispatcher tests' red run was not hidden by a compile failure.
- `regenerate_timing_examples` is a top-level test in `reference_model.rs` and honours `TIMETRAVEL_REGENERATE_DIR` for scratch runs; the 21 success documents were first produced by the independent Python model and committed in Step 2, and the Rust model reproduces them byte for byte (the plan had the Rust model writing them).
- The plan's Step 7 bridge unit-test count ("3 changed or new") was not met with new bridge unit tests; the bridge is covered through the agreement checks and its existing unit tests.
- `fixtures/compat` is touched only by the two new frozen files; the plan's "git diff against the first commit is empty" confirmation holds: the 0.1 and 0.2 records and `generated-0-2.jsonl` are byte-identical to their capture (SHA-256 `603067c6…231f7d`, `444803b0…403236`, `0dd68cc5…da62`).
- Process slips noted: one `sed -i` on a test file and one empty heredoc were run by a build agent; the result is identical to an edit-tool change and no file was written by the heredoc.
