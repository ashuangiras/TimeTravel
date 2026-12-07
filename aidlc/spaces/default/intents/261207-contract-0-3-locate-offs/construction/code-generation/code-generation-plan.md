# Code Generation plan: TimeTravel contract 0.3 (locate with quantization, offset)

## Summary

- Builds: contract 0.3 (`locate` with optional quantization, `offset`, the version gate and the `before-origin` rule) with its 0.1 and 0.2 compatibility checks, three-surface agreement and API docs
- Touches: the contract, engine, CLI and bridge crates, `fixtures/` (41 new files, one changed), the contract summary, `docs/`, `scripts/check.sh` (two one-line edits), one measurement script; the viewer is untouched
- Tests: about 110 new Rust tests plus 41 new fixture files and a new frozen 0.2 record, run on the library, the CLI and the compiled Wasm bridge; every existing test stays green
- Not built: MIDI ticks, a request-wide `by`, `phase`, `coincidence`, `window`, `count`, the viewer, GitHub Actions

## Sources

- The accepted 0.3 contract: [docs/proposals/contract-0.3.md](../../../../../../../docs/proposals/contract-0.3.md). The owner approved D-1 to D-6 and the clarifications on 2026-12-07. It is the requirements input.
- The shipped 0.2 contract and code at `main` (048b583), the 20 shared inverse fixtures in `fixtures/inverse/`, the wire reference and the integration guide, and the 0.2 Code Generation plan of the closed intent `261204-contract-0-2-operations`, whose structure this plan reuses.
- No requirements or unit-of-work artifact exists: Requirements Analysis and Units Generation are skipped by the approved plan. The owner accepted the two advisories. This is one stage-level piece of work with no Units.

## Testing Contract (resolved)

Custom posture, `bugfix` scope floor, Standard strategy. For the engine and the contract, the exact-value, range-boundary and cross-surface tests are written before the behaviour they check (Steps 3 and 5 are red before Steps 4 and 6). Wiring, scripts and documents follow their implementation. The existing runner and commands are verified in Step 1; the exact commands are in `unit-test-instructions.md`. The 80% line-coverage floor (engine, EngineApi, contract, decoder) is checked by Build and Test on the full suite and is never lowered.

## Decisions this plan relies on (all approved)

| ID | Decision | Where it lands |
|----|----------|----------------|
| D-1 | Quantization is part of `locate` (`divisions` plus optional `frameRounding`), not a separate operation | Steps 3 to 6 |
| D-2 | A tick is nearest by exact distance; a tie goes to the later tick; residual is input time minus tick time, in frames (a tie is always negative) | Steps 5, 6 |
| D-3 | Five offset units (`frames`, `seconds`, `wholeNotes`, `bars`, `spans`), `by` per item; MIDI ticks and a request-wide `by` deferred | Steps 3 to 6 |
| D-4 | Origin and edges: `before-origin` at `items[i].by`; a bar above 1,010,000 is `bar-number` (also when the true nearest tick lies in bar 1,010,001) | Steps 3 to 6 |
| D-5 | Operations are version-gated: `locate` and `offset` exist from 0.3 only; 0.1 and 0.2 answers stay byte-identical; `version-99-0` is the one existing fixture that changes; every unsupported version lists `["0.1","0.2","0.3"]` | Steps 3, 4, 8 |
| D-6 | No request-wide duration in 0.3 | Out of scope |
| C1 | The 2^127 − 1 bound applies to required reduced outputs only; wide intermediates never refuse; the residual's reduced denominator divides the lcm of the time and tick denominators | Steps 5, 6 |
| C2 | `offset-source-beyond-bound-target-fits` holds a span item (−1/(2^127 − 1) spans) and a frame item (−60,000,000,000,000/(2^127 − 1) frames) reaching the same target | Steps 2, 5, 6 |
| C3 | Item cap (10,000) and encoded byte cap (1,048,576 bytes) stay distinct; the valid 6,951-item offset batch replaces the invalid 10,000-item one; the 10,000-item offset output is a theoretical bound only | Step 10 |
| C4 | The `"0.9"` fixture stays unsupported when 0.4 ships; its list and message will still change then | Steps 2, 8 |

## Verification map

This table is the one place that says what is checked, against what, and which local check runs it. The steps below carry the detail.

| Check | Compared against | Surfaces | Test and local check that runs it |
|-------|------------------|----------|-----------------------------------|
| Frozen 0.1 baseline (`outcomes-0-1.tsv`, 869 cases, SHA-256 `603067c6…231f7d`), never rewritten | its own header and hash | library | `compat_0_2.rs` (existing), step 4 and 4b |
| New dispatcher, legacy 0.1 requests (raw, grid, viewer, oversized) | the 0.1 baseline, results and errors, byte for byte | library, real CLI process, compiled Wasm | `compat_0_2.rs` and `agreement.rs`, steps 4, 4b (engine), 5 |
| New dispatcher, the 821-request matrix | the 0.1 baseline | library, CLI, Wasm | `matrix.rs`, step 4c |
| Frozen 0.2 baseline (`outcomes-0-2.tsv`), captured from unchanged `048b583` before any source edit | its own header (tree hashes) | library | `compat_0_3.rs`, steps 4 and 4b |
| New dispatcher, 0.2 requests: 14 operation fixtures, the 19 raw cases 0.2 added, 20 inverse coordinates as single and batch `resolve`, about 400 seeded `resolve`/`reexpress` requests | the 0.2 baseline, byte for byte | library, CLI, Wasm | `compat_0_3.rs` (library), `agreement.rs` (CLI, Wasm), steps 4, 4b (engine), 5 |
| `version-99-0` | its new committed answer, apart from every other line; the only differing line of both baselines | library, CLI, Wasm | `compat_0_2.rs`, `compat_0_3.rs`, `agreement.rs` |
| 0.3 replay of the 0.1 corpus (16 grid, 2 viewer, 821 matrix) with `operation` omitted and `"grid"` | the 0.1 answer with only `version` changed | library, CLI, Wasm | `compat_0_3.rs`, `agreement.rs` (light set), `matrix.rs` (821, step 4c) |
| 0.3 replay of the 0.2 corpus (operation requests, generated set) | the 0.2 answer with only `version` changed | library, CLI, Wasm | `compat_0_3.rs`, `agreement.rs` |
| Version gating (0.1, 0.2 naming `locate` or `offset`; 0.3 naming `phase`; unsupported versions) | the exact-error table of the contract, 5.1 | library, CLI, Wasm | `operations.rs` (contract), `agreement.rs` |
| 41 new fixtures (12 locate and quantize, 9 offset, 20 raw) | the recorded result or error | library, CLI, Wasm | `timing.rs` (engine), `agreement.rs` |
| The 20 inverse pairs in the locate direction: from each `time` and each `elapsedSeconds`, locate to the pair's coordinate, resolve back; each pair single and each file as a batch | the pair itself | library, CLI, Wasm | `inverse.rs` (library) and `agreement.rs` (CLI, Wasm) |
| Both wide-intermediate offset items (span-based and frame-based) | the same target (1,000,000 / 1 / 0) | library, CLI, Wasm | `timing.rs`, `agreement.rs` |
| Seeded generated 0.3 matrix, properties qualified to cases whose outputs fit, quantize against a brute-force scan, the 64-division cost test | the independent `BigRational` model | library (matrix also on CLI and Wasm) | `reference_model.rs`, `matrix.rs` |
| The 10,000-time `locate` batch and the largest valid `offset` batch under the byte cap | their own shape and independent BigInt arithmetic | compiled Wasm (Node) | `measure/batch-wasm-0-3.mjs`, by hand in Step 10 |

Existing coverage kept: invalid UTF-8 on the Rust and CLI byte-input paths stays tested there; the Wasm text interface cannot receive raw bytes, so it is not asked to.

## Steps

### Step 1: Branch, runner readiness and the frozen 0.2 baseline (no source edits)

- [x] Create the short-lived branch `contract-0-3-locate-offset` from `main` at 048b583. The untracked `docs/proposals/contract-0.3.md` and the AI-DLC audit shards travel with the working tree; the proposal is committed with the work as its input, the audit shards never.
- [x] Verify the runner: `wasm-bindgen 0.2.130`, Node v26.3.0, the pinned Rust target, `cargo test --workspace --locked --no-run`. Run the existing workspace tests on the unchanged tree and record the result (the "existing suite stays green" baseline). Record the exact scoped commands in `unit-test-instructions.md`.
- [x] Add `crates/timetravel-engine/tests/compat_0_3.rs` with an ignored capture test, `capture_outcomes_0_2`. It calls only today's `answer_any_encoded` and `encode_answer` and writes `fixtures/compat/outcomes-0-2.tsv` (one line per case: label, kind, byte length of the exact response, its SHA-256, and for an error the full text) and the stored generated requests `fixtures/compat/generated-0-2.jsonl`. The cases are the 14 operation fixtures, the 19 raw cases 0.2 added, `version-99-0` in its 0.2 form, the 20 inverse coordinates as single and as batch `resolve` requests, and about 200 `resolve` and 200 `reexpress` requests from a seeded generator inside the test crate (no engine source touched).
- [x] The record is immutable by construction, as the 0.1 record is: its header names commit 048b583 and the git tree hashes of the `src` folders of the contract, engine, CLI and bridge crates; the capture test holds the same hashes, refuses to run unless the working tree's `src` trees equal them (so never after a source edit) and refuses to overwrite an existing file. It is run once on the unchanged tree and committed alone as the first commit of the branch. The SHA-256 of both files is recorded in `code-summary.md`. A normal test, `baseline_is_the_frozen_0_2_capture`, checks the header and the line count. Before the squash merge I confirm `git diff <first commit> HEAD -- fixtures/compat/outcomes-0-2.tsv fixtures/compat/generated-0-2.jsonl fixtures/compat/outcomes-0-1.tsv` is empty and report it.
- [x] Nothing else in `fixtures/compat/` is touched.

### Step 2: Contract text and fixtures (the red inputs)

- [x] Amend `aidlc/spaces/default/intents/261130-time-grid-engine/inception/contract-design/contract-summary.md` from sections 2.1 to 2.8 of the accepted draft (versions, the operation set per version, the `locate` and `offset` schemas, the check order, `before-origin`, the field paths, the sizes table with the valid 6,951-item batch). The three tests that read the summary (`error_matrix.rs`, `vocabulary.rs`, `api.rs` limits table) go red by design.
- [x] Add the 41 fixtures with the documents and values of draft section 6, in the existing `RecordedExample` shape:
  - `fixtures/locate/` (12): `locate-origin-and-first-frames`, `locate-span-and-bar-boundaries`, `locate-bar-line-between-frames`, `locate-seconds-and-frames-agree`, `locate-last-representable-bar`, `locate-wide-intermediate-fits`, `quantize-5-6-ties-and-residuals`, `quantize-tie-across-a-beat`, `quantize-tie-across-a-bar-line`, `quantize-skips-spans-with-no-available-division`, `quantize-no-division-available`, `quantize-with-nearest-frame-and-seconds`;
  - `fixtures/offset/` (9): `offset-to-and-from-the-origin`, `offset-lands-on-span-and-bar-boundaries`, `offset-push-over-a-bar-line`, `offset-spans-in-7-8`, `offset-dotted-eighth-over-a-beat`, `offset-bars-seconds-frames-agree`, `offset-with-divisions-and-nearest`, `offset-last-nameable-bar`, `offset-source-beyond-bound-target-fits` (two items, span-based and frame-based, one target);
  - `fixtures/raw/` (20 new): the 0.3 rule and path cases (including `before-origin`, `bar-number` on a located time, a quantized tick and an offset target, `locate-output-beyond-bound`, `offset-target-beyond-bound`), the version-gating cases (`operation-locate-in-0-1-request`, `operation-offset-in-0-2-request`, `operation-not-in-0-3`, `grid-0-3-error-carries-0-3`) and `unsupported-version-0-9`;
  - the one changed existing file, `fixtures/raw/version-99-0.json` (list `["0.1","0.2","0.3"]`, message ending "Supported versions: 0.1, 0.2, 0.3.", envelope version still `0.1`).
- [x] The 21 success documents are written by a new ignored test, `regenerate_timing_examples`, in `reference_model.rs` (the `BigRational` model, a second implementation, as `regenerate_operation_examples` does for 0.2). The 20 error documents are written by hand. All 41 are cross-checked, as parsed values, against the documents already computed with an independent Python `Fraction` model (the check is one-off, outside the repository).
- [x] The 20 inverse files are not touched. Stored files stay within the existing test-data size limit, read from `scripts/check.sh` before committing.

### Step 3: Contract-layer tests, red first

New `crates/timetravel-contract/tests/timing.rs` (about 28 tests), and extensions of `decoder.rs`, `error_matrix.rs`, `vocabulary.rs` and `fixtures_format.rs`:

- [x] Version gate: a 0.3 request names any of five operations (`grid`, `resolve`, `reexpress`, `locate`, `offset`); `phase` is `allowed-value` with the five-name message; 0.2 naming `locate` or `offset` keeps the 0.2 `allowed-value` message and the 0.2 three-name wording; 0.1 stays `unknown-field` on `operation`; parameterized over operation names and field order.
- [x] `locate` shapes: each time exactly one of `{frame, remainder?}` or `{seconds}` (`item-form` at `times[i]`); `frame` and `remainder` decimal text; `seconds` a fraction; negative frame, remainder not below 1, zero denominator; `divisions` and `frameRounding` as in `grid`.
- [x] `offset` shapes: `items[i].from` a coordinate, `by` with signed fraction and one of the five units (`-0`, a plus sign, a missing `by` and an unknown unit are refused at their paths); unreduced amounts decode.
- [x] Counts before entries (`points-per-request` counts `times` and `items`), item order (shape faults of every item before value faults of any item, lowest index first), unknown fields per operation.
- [x] Error version rule: an identified 0.3 request gets 0.3; errors before identification get 0.1; the encoder fallback keeps 0.1.
- [x] Results: `locate-result` and `offset-result` encode and round-trip through the answer decoder; optional `nearestTick` and `residual` appear only when allowed; `unavailableSpans` and `divisions` always present.
- [x] Vocabulary and matrix: supported versions are exactly `0.1`, `0.2`, `0.3`; `before-origin` and the new field paths exist; every new rule and limit has a raw case; the supported list in every unsupported-version error is the three versions.
- [x] Fixture formats: parsers accept the 21 success documents and refuse malformed ones.

### Step 4: Contract-layer implementation (`crates/timetravel-contract`)

- [x] `version.rs`: supported set `0.1`, `0.2`, `0.3`; latest `0.3`; `CURRENT_VERSION` keeps its role for errors before identification.
- [x] `request.rs`, `decode.rs`: `LocateRequest`, `OffsetRequest`, time and duration input types, `DurationUnit` (five units); the operation set is chosen by the identified version. Exact integers stay canonical text so a component above 2^127 − 1 survives to its limit check. `decode_any_request` gains the two operations for 0.3 only; `decode_request` (grid) is unchanged.
- [x] `messages.rs`, `error.rs`: the `before-origin` rule and the new messages and field paths, with the wording of the accepted draft; the supported-version list and sentence updated.
- [x] `result.rs`, `encode.rs`: `LocateResult`, `OffsetResult`, `Answer::Locate` and `Answer::Offset`, encoders and a test decoder. `Outcome`, `encode_outcome` and `decode_outcome` are not changed, so the viewer compiles untouched. This breaks an exhaustive `match` on `Answer` in a consumer; the Rust API carries no stability promise, and the grid entries stay grid-only.
- [x] `fixtures.rs`: parsers for the new examples. `lib.rs` documentation updated.

### Step 5: Engine-layer tests, red first

New `crates/timetravel-engine/tests/timing.rs` (about 30 tests) and extensions of `inverse.rs`, `reference_model.rs`, `exact.rs`, `fixtures.rs`:

- [x] Every `fixtures/locate/` and `fixtures/offset/` document gives its recorded result on the library, including both wide-intermediate offset items reaching the same target and the two bound cases (`locate-output-beyond-bound` and `offset-target-beyond-bound` refuse at their items; the source-beyond-bound case succeeds).
- [x] Inverse pairs, locate direction: all 20 pairs, from each `time` (frame and remainder) and from each `elapsedSeconds` (as `seconds`), locate to the pair's coordinate and resolve back to the time, including the last pair at bar 1,010,000.
- [x] Quantization: tie to the later tick with negative residual; a tick quantizes to itself with residual 0; the nearest tick across a span boundary and a bar line; spans with no available division are skipped; no division available gives neither `nearestTick` nor `residual`; a true nearest tick in bar 1,010,001 is `bar-number` at `times[i]`; the result equals a brute-force scan of nearby ticks in the model.
- [x] Offset: all five units agree where they describe the same distance; the dotted-eighth value; spans count in uneven 7/8 meter; landing on the origin is valid, before it is `before-origin` at `items[i].by`; a target above bar 1,010,000 is `bar-number` at `items[i].by`; an unrepresentable target is `unrepresentable-value` at `items[i]`.
- [x] Exact layer: the new time-to-coordinate and distance helpers at the bound and one beyond it, with and without `force-wide`.
- [x] Properties (seeded, qualified): asserted only for requests whose required reduced outputs fit; the residual's reduced denominator divides the lcm; offset of 0 is the identity; offsets compose when both targets are valid outputs; locate then resolve and resolve then locate. The four bound fixtures pin both sides of the line.
- [x] Cost: a request with 64 divisions of 1,000,000 and many times is answered without building a pattern (bounded time and memory).
- [x] Dispatch: a 0.3 request of each operation gives the matching result kind; the typed entries give the same results; `answer_encoded` (grid only) refuses `locate` with `allowed-value`.

### Step 6: Engine-layer implementation (`crates/timetravel-engine`)

- [x] `exact.rs`, `exact_wide.rs`: exact time-to-coordinate (the inverse of resolve) and exact distances in frames, using the existing checked-then-wide arithmetic; wide fallback only in `exact_wide.rs`; no floating point.
- [x] `timeline.rs`: per-span availability queries (which requested divisions are available in a span, from distinct span lengths per bar) and the span and bar arithmetic for W and B (frames in a counted note, dotted ×3/2) used by offset units.
- [x] New `timing.rs`: `locate_times` and `offset_items`. Locate converts each time to its coordinate, then, when divisions are given, searches the nearest ticks on each side (all requested divisions' ticks in the span, the span start when a division is available there, crossing span and bar lines, skipping spans with none) and compares exact distances (later tick on a tie), returning `nearestTick` and the residual. Offset resolves `from`, adds the exact distance of `by` in its unit, rejects a result before the origin, and re-expresses the target as a coordinate. Required reduced outputs are bound-checked; intermediates are not.
- [x] `api.rs`: `answer_any_encoded` handles the two operations for 0.3; typed and decoded entries `answer_locate_typed`, `answer_offset_typed`, `answer_locate`, `answer_offset`. Validation is the shared one: version, timeline fields in fixed order, then the operation's fields, then derived values.
- [x] `lib.rs` documentation updated.

### Step 7: CLI, bridge and the three-surface agreement

- [x] `crates/timetravel-cli`: `run` and `run_with_args` are already generic over `Answer`; `main.rs` keeps `answer_any_encoded`. A 0.1 or 0.2 request gives the same line, exit code and empty standard error. Tests that assert the supported list are updated.
- [x] `crates/timetravel-bridge/src/lib.rs`: `handle_request` keeps the dispatcher; the `version-99-0` expectation and the supported-list assertions are updated.
- [x] `agreement.rs`, new fixtures: every `fixtures/locate/`, `fixtures/offset/` document and the 20 new raw cases run on the library, the real CLI process and the compiled Wasm bridge in Node; the three outputs must be identical and equal to the recorded result or error.
- [x] `agreement.rs`, legacy requests through the new dispatcher: the 0.1 set (29 raw, 16 grid, 2 viewer, the oversized, exact-cap and multibyte over-cap requests) against the 0.1 baseline, and the 0.2 set against `outcomes-0-2.tsv`, on all three surfaces (errors by exact text, results by length and SHA-256). A 0.3 `locate` request answered by the same CLI process and the same compiled module proves they run the new dispatcher.
- [x] `agreement.rs`, inverse fixtures in the locate direction on all three surfaces: each pair from its `time` and from its `elapsedSeconds` as a single-item request, and each of the 3 files as a batch; the test asserts it used exactly 20 distinct pairs and that locating then resolving returns the pair.
- [x] `agreement.rs`, 0.3 replay of the light set (rule in Step 8).

### Step 8: 0.1 and 0.2 compatibility checks

The dispatcher means `answer_any_encoded` followed by `encode_answer`, the entry the CLI and the bridge call.

- [x] **0.1 baseline, library (`compat_0_2.rs`, existing, plus the dispatcher change):** the same line-by-line comparison; only the `version-99-0` expectation moves to the three-version list.
- [x] **0.2 baseline, library (`compat_0_3.rs`):** the 0.2 cases answered by the dispatcher equal `outcomes-0-2.tsv` line by line; errors by exact text, results by length and SHA-256. A mismatch names the line.
- [x] **The `version-99-0` exception, separate, in both baselines:** the unsupported-version lines are enumerated and the set must be exactly `version-99-0` (the 0.1 record's line and the 0.2 record's line). For each, the dispatcher's answer equals the committed new `version-99-0.json` and equals the baseline error with only the supported list and the message sentence changed. Any other differing line is a failure.
- [x] **Replay under 0.3, with `operation` omitted and with `"operation":"grid"` inserted where the request is a grid request:** the 16 grid and 2 viewer requests, all 821 matrix requests and every 0.2 operation request, with the leading version rewritten to `"0.3"`. The expected answer is the baseline line with only its `version` changed: `0.3` for a result and for an error found after the version was identified, `0.1` for an error found before it. **Requests that name an operation 0.3 now recognizes are excluded from the replay and listed by the test:** `operation-not-in-0-2` names `locate`, and a 0.3 rewrite would be recognized as that operation. The difference in 0.3 is that the operation is recognized, not that such a request succeeds: a 0.3 request still has to pass field validation, and this one, which carries grid fields, would be refused at its first unknown field. Each excluded request is instead verified unchanged under 0.2 (the exact 0.2 error, unrewritten, on all three surfaces) and by the gating test. The excluded set must be exactly the requests naming `locate` or `offset`. Any other mismatch is a failure.
- [x] **Matrix (`matrix.rs`, step 4c, ignored, two new tests):** the 821 requests with the version rewritten to `0.3`, with `operation` omitted and with `grid`, on the library, the real CLI program and the compiled Wasm. The declared count in `scripts/check.sh` moves from 10 to 12; I confirm it against the actual ignored list before the full run and report the runtime added, without reducing the matrix.
- [x] **Version gating:** a 0.1 request naming `locate` or `offset`, with or without its fields, is `unknown-field` on `operation`; a 0.2 request naming either is the exact 0.2 `allowed-value` error; a 0.3 request naming `phase` is `allowed-value` with the five-name message; every still-unsupported version (`"99.0"`, `"0.4"`, `"0.9"`) lists `["0.1","0.2","0.3"]` with envelope version `0.1`. Checked on all three surfaces.
- [x] **Existing checks pass unchanged:** `compat.rs` (its variants also through the dispatcher), `frozen-fixtures.sha256`, the nesting cases, the two limit regressions, the 0.2 operation fixtures and the inverse fixtures.
- [x] `git diff --stat` over `fixtures/grid`, `fixtures/viewer`, `fixtures/matrix`, `fixtures/envelope`, `fixtures/resolve`, `fixtures/reexpress`, `fixtures/inverse`, `fixtures/compat` (except the two new files) and `fixtures/raw` shows only `version-99-0.json` changed among existing files.
- [x] Every test that asserts the supported versions or counts the raw fixtures is updated (the `version.rs` doctest, `vocabulary.rs`, `decoder.rs`, engine `api.rs`, the bridge tests, `README.md` counts); found by search in Step 3, not by guess.

### Step 9: Documentation

- [x] `docs/wire-reference.md`: versions 0.1, 0.2 and 0.3; the `locate` and `offset` shapes; `before-origin` and the new field paths; the supported-version example; the item cap and the encoded byte cap kept apart; computed, inferred and measured sizes in separate tables.
- [x] `docs/api.md`: the new entries (`answer_locate`, `answer_offset`, the typed forms, the new `Answer` variants and the exhaustive-match note), a worked example for each operation on the three interfaces, and the compatibility notes.
- [x] `docs/schema/`: `request-0.3.schema.json` and `outcome-0.3.schema.json` written from the accepted YAML, beside the existing files, which are not changed. Checked with a one-off validator kept under `target/`, as before; the check is not added to `check.sh`.
- [x] `README.md`: the compatibility section and the counts. `docs/checkpoints/0-3-locate-offset.md`: a short summary for the squash commit; full evidence stays in the AI-DLC record.
- [x] The stale GitHub and delivery wording in `docs/api.md` and the README is a listed follow-up, not part of this work.

### Step 10: Wasm batch measurements (Node, not a browser)

- [x] New `measure/batch-wasm-0-3.mjs`, with the repository's hang guard and a limit of 10 minutes, loading the compiled bridge built with `wasm-bindgen --target nodejs`. It sends, each with every item succeeding and every result checked against an independent BigInt recomputation:
  - a 10,000-time `locate` request (timeline 128 quarter-note BPM, 4/4, 44.1 kHz, divisions [5, 7], `nearest`): it fails unless `kind` is `locate-result`, `version` is `0.3`, `located.length` is 10,000 in request order and each item has its point, `nearestTick` and `residual`;
  - the largest valid `offset` batch under the encoded byte cap (6,951 items in the computed example, found by the script, not assumed): it fails unless all items succeed and the encoded request is at most 1,048,576 bytes;
  - one request a single item over the byte cap, to show `request-bytes`.
- [x] Measurements, reported as measured and apart from estimates: success, request and response bytes, WebAssembly linear memory before and after (it never shrinks, so after is the peak), Node resident memory apart from linear memory, and one warm call time with no verdict.
- [x] Estimates, in separate tables: the computed sizes of the accepted draft (typical `locate` response 6,757,228 bytes; 6,951-item `offset` response 2,045,384 bytes; the 10,000-item `offset` output of 11,315,577 bytes labelled a theoretical bound that no request reaches) and the inferred memory from the measured 0.2 ratio (about 39 MiB and about 12 MiB), each marked computed or inferred and replaced by the measured figure beside it.
- [x] This is Node, not a browser. The viewer source is unchanged, but the bridge module it loads changed, so the full Chrome viewer suite and browser latency are not run and are **unverified for 0.3**. CLI timing is not measured here; if I add one it uses a release build with its commit recorded beside the figures. The viewer worker's response cap (8,388,608 UTF-16 code units) is a constraint for any future viewer integration of these operations, recorded, not changed.

### Step 11: Local merge checks

- [ ] `cargo fmt --all --check`, `cargo clippy` with warnings as errors, then `bash scripts/check.sh` (format, lint, build and shipped-build markers, dependency confinement with no new dependency, test-data size, all tests, the force-wide run, the cross-surface matrix and the 80% coverage floor).
- [ ] **The new integration targets run in the existing local checks.** No manifest sets `autotests = false`, so every file under `crates/*/tests/` is a target: step 4 (`cargo test --workspace --locked`) runs `timing`, `compat_0_3` and the extended targets; step 4b runs every engine target with `force-wide`; step 5 runs them under `cargo llvm-cov test`. Step 4c runs only the ignored matrix tests with a declared count, so two small edits to `scripts/check.sh` are needed: `MATRIX_TEST_COUNT` from 10 to 12 and `fixtures/compat/outcomes-0-2.tsv` and `fixtures/compat/generated-0-2.jsonl` added to `TEST_DATA_REQUIRED`. The checks themselves are not changed. Before the full run I list `-- --list` for every new target and `-- --ignored --list` for the matrix and confirm the step 4c count against the actual ignored tests; in the `check.sh` output I confirm each new target appears under steps 4, 4b (engine) and 5 and that step 4c reports `12 passed`.
- [x] `bash scripts/check-recorded.sh`, because the contract crate changes.
- [x] `node measure/browser-checks.mjs` is not run for 0.3 (see Step 10): the full Chrome viewer suite and browser latency are marked unverified.
- [ ] After the owner approves the squash merge: `bash scripts/verify-clean-checkout.sh <exact squash commit>` with no omitted step and `Full run: yes` recorded before the branch is deleted.

### Step 12: Stage artifacts

- [ ] `code-summary.md`, `traceability.json` (decision IDs D-1 to C4 to steps, files and tests), and the ticked plan. `source-manifest.json` is not written: this is zero-Unit work.

## Choices in this plan you may overrule at approval

1. The Rust names in Steps 4 and 6 (`answer_locate`, `answer_offset`, the typed forms, the `Answer` variants, `LocateRequest`, `OffsetRequest`, `DurationUnit`); the contract fixes the wire format and leaves the Rust names to this plan.
2. The frozen `fixtures/compat/outcomes-0-2.tsv` and its stored requests `generated-0-2.jsonl` (Step 1), a permanent regression guard for the 0.2 claim, and the two one-line edits to `scripts/check.sh` they need (Step 11).
3. The 0.3 schema files in `docs/schema/` (Step 9).
4. Working on the branch `contract-0-3-locate-offset` (Step 1).
5. A new `timing.rs` module in the engine and a new `measure/batch-wasm-0-3.mjs` instead of extending the 0.2 files (Steps 6 and 10).
6. Excluding from the 0.3 replay the requests that name `locate` or `offset` (Step 8), because 0.3 recognizes those operations (their fields must still validate); they are verified unchanged under 0.2.

## Human stops

1. This plan (the approval that follows).
2. The Code Generation completion gate, after the review and the files of Step 12. It is separate from this plan approval.
3. The Build and Test completion gate.
4. Your squash-merge approval, outside the workflow.
5. Your push approval, outside the workflow.

## Rollback

All work is on the branch. Nothing is merged or pushed without your approval, and `main` stays at 048b583 until then.

## Testing Contract

```json
{
  "version": 1,
  "methodology": "custom",
  "source": "team",
  "ordering": "For the engine and the contract, exact-value, range-boundary and cross-surface tests are written before the corresponding behaviour, and for the browser viewer, tests and checks follow each interaction as it is built, including keyboard navigation and tick inspection.",
  "scope": "bugfix",
  "test_strategy": "standard",
  "project_type": "brownfield",
  "applicable_notes": [
    {
      "layer": "org",
      "text": "We treat tests as a first-class deliverable in every Bolt. The specific\nmethodology (TDD, BDD, ATDD, or classic test-after) is affirmed at\npractices-discovery and recorded in `team.md` under this heading with explicit\n`Methodology` and `Ordering` fields; Code Generation resolves those fields\nindependently from coverage, tooling, and scope notes.\n\nWhen no posture has been affirmed, our default per scope is:\n- **Methodology**: test-after\n- **Ordering**: implement each applicable testable layer, then write and run\n  that layer's tests.\n- `mvp`, `enterprise`, `feature`, `infra` add an 80% line-coverage\n  floor and CI execution before merge.\n- `bugfix`, `security-patch` add a targeted regression for the specific\n  bug/vulnerability and require the existing suite to remain green.\n- `express` uses the Minimal strategy: requirement-driven unit tests (one per\n  requirement, with a happy-path floor per component); existing tests remain\n  green.\n- `poc`, `refactor`, `workshop`, `classic` add no extra new-test floor and require the\n  existing suite to remain green.\n\nThe active `Test Strategy` still applies in every scope and determines test\nvolume/types. Scope floors are additive; they never reduce or replace the\nselected strategy.\n\nBuild and Test verifies defined coverage floors and affirmed quality targets;\nthey may not be weakened to make a step pass.\n\nAffirm a stricter posture in `team.md` if the team commits to one."
    },
    {
      "layer": "team",
      "text": "- **Methodology**: custom\n- **Methodology evidence**: the interview answer mixes two cadences. The engine\n  and the contract are test-first, and the browser viewer is test-after, so the\n  answer fits none of tdd, bdd, atdd or test-after alone.\n- **Ordering**: For the engine and the contract, exact-value, range-boundary and cross-surface tests are written before the corresponding behaviour, and for the browser viewer, tests and checks follow each interaction as it is built, including keyboard navigation and tick inspection.\n- Coverage: an 80% line-coverage floor, scoped to the engine. Line coverage is the\n  share of source lines that tests execute.\n- One documented local command runs formatting, lint, build, tests and coverage.\n  We run it before each merge.\n- The approved acceptance checks are required independently of the coverage\n  percentage. Reaching 80% does not replace them.\n- Cross-surface contract checks (library, CLI and WebAssembly bridge) are\n  automated from the first slice.\n- Browser acceptance is a manual checklist run in current Chrome, Firefox and\n  Safari first. We record which browser versions were actually tested and mark\n  the rest as unverified. Browser automation is decided later."
    }
  ],
  "obligations": {
    "strategy": "standard",
    "strategy_volume": [
      "Five to eight tests per component.",
      "Unit tests plus integration tests for key boundaries.",
      "Add E2E, performance, or security tests when requirements demand them."
    ],
    "scope_floor": [
      "Include a targeted regression for the bug or vulnerability.",
      "Keep the existing test suite green."
    ],
    "combination_rule": "Apply every selected-strategy obligation and every scope-floor obligation; neither replaces the other, and a targeted scope regression may add the narrowest necessary test type beyond the strategy default."
  },
  "plan_profile": {
    "methodology": "custom",
    "runner_step": "Verify the existing test runner/configuration and record the exact unit-scoped command.",
    "runner_ready_before_first_test": true,
    "testable_layers": [
      "Data model / database behavior",
      "Repository / data access",
      "Business logic",
      "API / endpoint",
      "Frontend behavior"
    ],
    "steps": [
      "Project structure and production configuration skeleton.",
      "Verify the existing test runner/configuration and record the exact unit-scoped command.",
      "Custom ordering - For the engine and the contract, exact-value, range-boundary and cross-surface tests are written before the corresponding behaviour, and for the browser viewer, tests and checks follow each interaction as it is built, including keyboard navigation and tick inspection.",
      "Implementation and tests - preserve that exact ordering; do not convert it to layer-local TDD.",
      "Environment/build configuration.",
      "Documentation and traceability."
    ]
  },
  "input_sha256": "sha256:d4bd7968d2178af029d49fc32301c94808e1866af7480d7f0469d934b4a45628",
  "contract_sha256": "sha256:b6bf71141050f5379cfd16e06a83d7ccee3be4350e738092897046f04665ac1b"
}
```
