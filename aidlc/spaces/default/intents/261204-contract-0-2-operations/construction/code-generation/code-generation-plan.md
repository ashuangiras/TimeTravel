# Code Generation plan: TimeTravel contract 0.2

## Summary

- Builds: contract 0.2 (versioned operation dispatch, `resolve`, `reexpress`, the shared inverse fixtures) with its 0.1 compatibility checks and API docs
- Touches: the contract, engine, CLI and bridge crates, `fixtures/`, the contract summary, `docs/`, one measurement script; the viewer is untouched
- Tests: about 90 new Rust tests plus 36 new fixture files, run on the library, the CLI and the compiled Wasm bridge; every existing test stays green
- Actual at close-out (a note; the planned figures above are left as approved): **123 new tests** (1,049 listed against 926 on the unchanged tree) and **36 new fixture files** (`git diff --name-status 1e5d6a6 HEAD -- fixtures` shows 37 added files: these 36 plus the baseline `fixtures/compat/outcomes-0-1.tsv`; the plan's earlier "37" counted the baseline with the examples)

## Sources

- The approved 0.2 contract: [docs/proposals/contract-0.2.md](../../../../../../../docs/proposals/contract-0.2.md), its unapplied diff [contract-0.2.diff](../../../../../../../docs/proposals/contract-0.2.diff), and the reasoning in [substrate-review.md](../../../../../../../docs/proposals/substrate-review.md). The owner approved D1, D2, D4, D5, D10, D11, D13 and R1 to R3 on 2026-12-04.
- The existing contract summary (the diff's target), the wire reference, the integration guide and the code as it stands at `main` (1e5d6a6).
- No requirements or unit-of-work artifact exists: Requirements Analysis and Units Generation are skipped by the approved plan. The owner accepted the two advisories. The contract draft is the requirements, and this is one stage-level piece of work with no Units.
- Out of scope and left for later releases: `locate`, `quantize`, `offset`, `phase`, `coincidence`, `window`, `count`, and the viewer's migration. GitHub Actions stays out; `scripts/check.sh` stays the merge check.

## Testing Contract (resolved)

Custom posture, `bugfix` scope floor, Standard strategy. For the engine and the contract, the exact-value, range-boundary and cross-surface tests are written before the behaviour they check (Steps 3 and 5 are red before Steps 4 and 6). Wiring, scripts and documents follow their implementation. Existing runner and commands are verified in Step 1, and the exact commands are in `unit-test-instructions.md`. The 80% line-coverage floor (engine, EngineApi, contract, decoder) is checked by Build and Test on the full suite and is never lowered.

## Decisions this plan relies on (all approved)

| ID | Decision | Where it lands |
|----|----------|----------------|
| D1 | `operation` optional, default `grid`, from 0.2 only; a 0.1 request keeps the 0.1 decoder and rejects the field | Steps 4, 8 |
| D2 | A supported identified version goes in the error; errors before identification carry 0.1; only `version-99-0.json` changes | Steps 4, 7, 8 |
| D4 | Results stay exact; only a reduced output beyond 2^127 − 1 is refused; wide intermediates never refuse (RS5) | Steps 5, 6 |
| D5 | All-or-nothing batches; the first failing item under the documented order | Steps 3, 4, 6 |
| D10 | Canonical decimal text required; unreduced fractions accepted and returned reduced | Steps 3, 4 |
| D11 | Limits 10,000 points, bar 1,010,000, eight target rates | Steps 4, 9, 10 |
| D13 | Shared inverse fixtures; the resolve side runs in 0.2 | Steps 2, 5, 6 |
| R1 | A written component above 2^127 − 1 is refused at its own field path, even if the fraction would reduce to fit | Steps 3, 4 |
| R2 | The existing contract summary is amended in the same squash merge | Step 2 |
| R3 | An empty `sampleRates` list is `allowed-range`; `divisions` is always present on resolve results; rates keep their order and repeats | Steps 3, 4, 6 |

## Verification map (revised)

This table is the one place that says what is checked, against what, and where it runs in the existing local checks. The steps below carry the detail.

| Check | Compared against | Surfaces | Test and local check that runs it |
|-------|------------------|----------|-----------------------------------|
| The 0.1 baseline, frozen once from the unchanged build | its own provenance (the source trees it was captured from) | library | `compat_0_2.rs`, step 4 and 4b |
| New dispatcher, legacy requests: 29 raw, 16 grid, 2 viewer, the oversized one | the baseline, results and errors, byte for byte | library, real CLI process, compiled Wasm | `compat_0_2.rs` (library) and `agreement.rs` (CLI and Wasm), step 4, 4b (engine only) and 5 |
| New dispatcher, the 821-request matrix | the baseline | library, real CLI process, compiled Wasm | `matrix.rs`, step 4c |
| `version-99-0` and any other unsupported-version baseline line | its new expected response, apart from the rest | library, CLI, Wasm | `compat_0_2.rs` and `agreement.rs` |
| 0.2 replay with `operation` omitted and with `"operation":"grid"`: 16 grid and 2 viewer requests | the baseline, with only the version changed | library, CLI, Wasm | `compat_0_2.rs` and `agreement.rs` |
| The same replay of the 821 matrix requests | the baseline, with only the version changed | library, CLI, Wasm | `matrix.rs`, step 4c |
| Resolve side of all 20 inverse pairs | the pair's `time` and `elapsedSeconds` | library, CLI, Wasm | `inverse.rs` (library) and `agreement.rs` (CLI, Wasm) |
| RS5 and the other operation fixtures, the 19 new raw errors, the generated 10,001-point request | the recorded result or error | library, CLI, Wasm | `operations.rs`, `agreement.rs` |
| The 10,000-point, eight-rate batch | its own shape and independent arithmetic | compiled Wasm | `measure/batch-wasm.mjs`, run by hand in Step 10 |

## Steps

### Step 1: Branch, runner readiness and the immutable 0.1 baseline (no source edits)

- [x] Create the short-lived branch `contract-0-2-operations` from `main` (team rule: one unit of work per branch, squash-merged after the local checks). The untracked `docs/proposals/` files and the two AI-DLC audit files travel with the working tree; the proposals are committed with the work as its inputs.
- [x] Verify the runner: `wasm-bindgen 0.2.130`, Node v26.3.0, the pinned Rust target, and `cargo test --workspace --locked --no-run`. Record the exact scoped commands in `unit-test-instructions.md`.
- [x] Run the existing workspace tests on the unchanged tree and record the result (the "existing suite stays green" baseline).
- [x] Add `crates/timetravel-engine/tests/compat_0_2.rs` with an ignored capture test, `capture_outcomes_0_1`. It calls only today's `answer_encoded` and `encode_outcome`, and writes one line per case to `fixtures/compat/outcomes-0-1.tsv`: label, kind (`grid-result` or `error`), byte length of the exact response text, its SHA-256, and for an error the full text (errors are small, so a difference prints readably). The cases are the 821 matrix requests, the 29 raw inputs, the 16 grid and 2 viewer requests, and the generated oversized request (869 lines). The SHA-256 comes from `crates/timetravel-measure/src/compat_sha256.rs` through `#[path]`, so no dependency is added.
- [x] The baseline is immutable by construction:
  - The file's header records the commit (1e5d6a6) and the git tree hashes of the `src` folders of the contract, engine, CLI and bridge crates. The capture test holds the same hashes as constants, refuses to run unless the working tree's `src` trees equal them (so it cannot run after any source edit), and refuses to overwrite an existing file.
  - It is run once, on the unchanged tree, and committed alone as the first commit of the branch. The file's SHA-256 is recorded in `code-summary.md`.
  - A normal test, `baseline_is_the_frozen_0_1_capture`, asserts the header equals those constants and the file has its 869 lines. No other test or tool writes the file.
  - Before the squash merge I confirm `git diff <first commit> HEAD -- fixtures/compat/outcomes-0-1.tsv` is empty, and report it.
- [x] The existing observation in `fixtures/compat/` (the four groups, `variants.json`, `frozen-fixtures.sha256`) is also left untouched.

### Step 2: Contract text and fixtures (the red inputs)

- [x] Verify `git apply --check docs/proposals/contract-0.2.diff`, then apply it to `aidlc/spaces/default/intents/261130-time-grid-engine/inception/contract-design/contract-summary.md` (R2). The three tests that read the summary (`error_matrix.rs`, `vocabulary.rs`, `api.rs` limits table) go red by design.
- [x] Replace the typical-size rows of the summary's "Computed sizes of the largest 0.2 results" with valid-input figures: the earlier generator put a fraction of 1 or more on 1,666 of its 10,000 points (an invalid input). With every fraction below 1 the computed typical figures are 2,955,143 bytes for `resolve` (was 2,958,479), 13,002,077 bytes for `reexpress` 10,000 × 8 (was 13,001,150), and 835,838 bytes for the `reexpress` request (unchanged), 685,791 for the `resolve` request. They stay labelled computed; Step 10 adds the measured figure beside them. A one-line correction note is added to `docs/proposals/contract-0.2.md`.
- [x] Add the fixtures, with the exact documents and values of `contract-0.2.md` section 4:
  - `fixtures/envelope/` (2), `fixtures/resolve/` (8, including RS5 and the unreduced-input case), `fixtures/reexpress/` (4);
  - `fixtures/inverse/` (3 files, 20 pairs: IV1 to IV3);
  - `fixtures/raw/`: 19 new cases and the changed `version-99-0.json` (supported list `["0.1","0.2"]` and its message).
- [x] The 17 success documents and the 3 inverse files are written by a new ignored test, `regenerate_operation_examples`, in the existing `reference_model.rs` (the `BigRational` model, a second implementation, as `regenerate_recorded_examples` does for the grid). The 19 error documents are written by hand. All 36 are cross-checked, as parsed values, against the documents already computed with exact Python fractions.
- [x] The 10,001-point request is generated in the tests, never stored (it is 660,241 bytes; stored files stay at most 60,000).

### Step 3: Contract-layer tests, red first

New `crates/timetravel-contract/tests/operations.rs` (about 18 tests), and extensions of `decoder.rs`, `error_matrix.rs`, `vocabulary.rs` and `fixtures_format.rs`:

- [x] Step 3b: `operation` omitted means `grid`; a number is `wrong-type`; `"locate"` is `allowed-value`; in a 0.1 request it is `unknown-field`, even as `"grid"` (D1).
- [x] Unknown fields per operation (`startBar` in `resolve`, `divisions` in `reexpress`), in the documented order, with the operation-specific message.
- [x] Shapes and decimal text: `"01"`, `"-1"` and a non-string are `decimal-text` or `wrong-type` at the component's path; unreduced `2/14` decodes; `item-form` (both, neither, `remainder` without `frame`) at `points[i]` (D10).
- [x] Counts before entries: 10,001 points and nine sample rates (`limit-exceeded` with the limit name) before any entry is read; an empty `sampleRates` is `allowed-range` (R3); a fraction or remainder of 1 or more is `allowed-range`; a denominator of 0 is `positive-whole-number`.
- [x] Item order (D5): shape faults of every point precede value faults of any point; within a step the lowest index wins (the `resolve-shape-before-value` and `resolve-first-failing-point` cases).
- [x] The error version (D2): an identified 0.2 request gets 0.2; duplicate key, not-JSON, version faults and the encoder fallback get 0.1.
- [x] Results: `encode_answer` of a grid result equals `encode_result` byte for byte; `resolve-result` and `reexpress-result` round-trip through the new answer decoder; lists keep request order and repeats.
- [x] Vocabulary and matrix: the supported versions are exactly `0.1` and `0.2`; constructors exist for `decimal-text`, `item-form` and the three new limits; the documented rules and limits equal the cases (`exact-value-bound` leaves the not-reachable list, because `resolve-output-beyond-bound` reaches it; `exact-integer-magnitude` stays excluded).
- [x] Fixture formats: the parsers accept the operation examples and the `InverseCase` shape (strict; pairs canonical and reduced), and refuse a malformed one.

### Step 4: Contract-layer implementation (`crates/timetravel-contract`)

- [x] `limits.rs`: `POINTS_PER_REQUEST` 10,000, `BAR_NUMBER` 1,010,000, `SAMPLE_RATES_PER_REQUEST` 8.
- [x] `version.rs`: the supported set becomes `0.1` and `0.2`. `CURRENT_VERSION` keeps its value `"0.1"` and its role (the version of an error with no identified version); a new constant names the latest version.
- [x] `request.rs` and `decode.rs`: an `Operation` enum, `ResolveRequest`, `ReexpressRequest` and the input types. Exact integers are kept as canonical text, so a value above 2^127 − 1 survives to its limit check. A new entry, `decode_any_request(&[u8]) -> Result<AnyRequest, ContractError>`, applies step 3b only to a 0.2 request. `decode_request` stays as it is for the grid and keeps refusing the other operations with `allowed-value` on `operation`.
- [x] `messages.rs`, `error.rs`: the constructors for the new rules, limits and field paths, with the wording of `contract-0.2.md` section 4.3. `field` is carried on `unrepresentable-value` for items. Version handling follows D2.
- [x] `result.rs`, `encode.rs`: `ResolveResult`, `ReexpressResult`, an `Answer` enum, `encode_answer` and a decoder for tests. `Outcome`, `encode_outcome` and `decode_outcome` are not changed, so the viewer compiles untouched.
- [x] `fixtures.rs`: parsers for operation examples and `InverseCase`.
- [x] Crate documentation (`lib.rs`) updated for 0.1 and 0.2.

### Step 5: Engine-layer tests, red first

New `crates/timetravel-engine/tests/operations.rs` (about 22 tests) and `inverse.rs` (about 4), and extensions of `exact.rs`, `fixtures.rs`, `reference_model.rs`:

- [x] Every `fixtures/resolve/` and `fixtures/reexpress/` document gives its recorded result on the library, including RS5 (the time as one fraction has a 40-digit numerator, yet every reduced output fits).
- [x] The two bound cases: `resolve-output-beyond-bound` is `unrepresentable-value` at `points[1]` with nothing returned for point 0 (D4, D5), and `resolve-input-component-above-bound` at `points[0].fraction.denominator` (R1).
- [x] Inverse fixtures, resolve side (D13), library: all 20 pairs of the three files resolve exactly. For each pair, the coordinate resolves to its `time` and `elapsedSeconds`, and where the coordinate is one the grid reaches, the grid's own position is cross-checked. The `BigRational` model checks both directions (coordinate to time and time to coordinate) when it writes the files. The same 20 pairs run through the CLI and the compiled Wasm in Step 7. The engine ships no locate.
- [x] Exact layer: a new split-time helper keeps whole and remainder apart, so the sum's reduced numerator is never forced into one 128-bit fraction. Tests at the bound and one beyond it, with and without the `force-wide` path.
- [x] Dispatch: an engine request with a 0.2 grid, `resolve` and `reexpress` gives the matching result kind; typed entries give the same results; `answer_encoded` refuses `resolve` with `allowed-value`.
- [x] Reexpress: a frame input needs no bar check; a repeated rate is answered again; a point at its own `sampleRate` comes back exactly.

### Step 6: Engine-layer implementation (`crates/timetravel-engine`)

- [x] `exact.rs`: the split-time helper (`whole` as `i128` plus a remainder in [0, 1)), using the existing checked-then-wide arithmetic. No whole time fraction is built, and the grid's `build_position` is not changed, so 0.1 answers stay byte-identical.
- [x] New `operations.rs`: `resolve_points` and `reexpress_points`. For each point, in order, they compute the frame and remainder, the seconds, `nearestFrame` when asked, and the membership of the requested divisions (an available division d with fraction × d whole). `unavailableSpans` is the grid's list for the same timeline and divisions. The first output component beyond the bound stops the request with `field` naming the point.
- [x] `api.rs`: `answer_any_encoded(&[u8]) -> Result<Answer, ContractError>`, the decoded entries for the two operations and typed entries (`answer_resolve_typed`, `answer_reexpress_typed`). Validation is the shared one: version, timeline fields in their fixed order, then the operation's fields, then derived values. `answer_encoded` and `answer_typed` are unchanged.
- [x] `lib.rs` documentation updated.

### Step 7: CLI, bridge and the three-surface agreement

- [x] `crates/timetravel-cli/src/runner.rs`: `run` and `run_with_args` become generic over a result convertible to `Answer`, so the existing runner tests, which pass `answer_encoded`, are unchanged. `main.rs` passes `answer_any_encoded`. A 0.1 grid request produces the same line, exit code and empty standard error.
- [x] `crates/timetravel-bridge/src/lib.rs`: `handle_request` uses `answer_any_encoded` and `encode_answer`. The `version-99-0` expectation in its tests and the supported-list assertions are updated.
- [x] `crates/timetravel-cli/tests/agreement.rs`, new operation fixtures: every `envelope`, `resolve` and `reexpress` example, the 19 new raw cases and the generated 10,001-point request run through the library, the real CLI process and the compiled Wasm bridge in Node, and the three outputs must be identical and equal to the recorded result or error.
- [x] `agreement.rs`, legacy requests through the new dispatcher (this is where the CLI and the compiled Wasm are shown to run the dispatcher, and not the old entry): the 29 raw inputs, the 16 grid and 2 viewer requests, the oversized request, the exact-cap request and the multibyte over-cap request. Each of the three outputs must equal the frozen baseline line (the exact text for an error, length and SHA-256 for a result). A 0.2 `resolve` request answered by the same CLI process and the same compiled module proves they are running the dispatcher.
- [x] `agreement.rs`, inverse fixtures, resolve side on all three surfaces: each of the 20 pairs is sent as its own single-point `resolve` request (frame rounding omitted), and each of the 3 files as one batch of all its points. The test asserts it used exactly 20 distinct pairs. On the library, the CLI and the compiled Wasm, the result's `time` and `elapsedSeconds` must equal the pair's, and the three outputs must be identical.
- [x] `agreement.rs`, 0.2 replay of the light set: the 16 grid and 2 viewer requests, with `operation` omitted and with `"operation":"grid"` inserted, on all three surfaces (rule in Step 8).

### Step 8: 0.1 compatibility checks

The dispatcher means `answer_any_encoded` followed by `encode_answer`, the entry the CLI and the bridge call.

- [x] **Baseline, library (`compat_0_2.rs`, step 4):** the 29 raw inputs, the 16 grid and 2 viewer requests and the oversized request, answered by the dispatcher, equal the baseline line by line: errors by their exact text, results by length and SHA-256. A mismatch names the line.
- [x] **Baseline, matrix (`matrix.rs`, step 4c, ignored, three new tests):** the 821 requests on the library (dispatcher), the real CLI program and the compiled Wasm, each against its baseline digest. They are in step 4c, not step 4, because the matrix answers total about 160 MB.
- [x] **The version-99-0 exception, separate:** it is not part of the line-by-line comparison.
  - The baseline lines whose code is `unsupported-version` are enumerated by the test. The test fails unless that set is exactly `version-99-0` (all 821 matrix requests are version 0.1, per the matrix manifest).
  - For that line the dispatcher's answer must equal the committed new `version-99-0.json` expected response, on all three surfaces, and equal the baseline error with only two edits: the message sentence `Supported versions: 0.1.` becomes `Supported versions: 0.1, 0.2.` and `"supportedVersions":["0.1"]` becomes `["0.1","0.2"]`.
  - Any other baseline line that differs is a failure.
- [x] **Replay under 0.2, with `operation` omitted and with `"operation":"grid"` inserted after the version (the draft's section 4.4):**
  - The requests are the 16 grid and 2 viewer requests, and all 821 matrix requests, with the leading `"version":"0.1"` rewritten to `"version":"0.2"`. The matrix lines are single-line compact documents.
  - The expected answer is the baseline line with only its `version` changed: `"0.2"` for a result and for an error found after the version was identified, `"0.1"` for an error found before it (`request-bytes`, `empty-input`, `not-utf-8`, `not-json`, `json-nesting-depth`, `duplicate-key`, `not-an-object`, the version's own faults).
  - The test rewrites the leading version of the produced text back to `0.1` and compares length and SHA-256 with the baseline, and also asserts which version was produced.
  - The light set runs on all three surfaces in `agreement.rs`; the matrix runs on all three in `matrix.rs` (step 4c, two more tests). Their cost in step 4c is measured and reported, expected to be a few times the present matrix minute (inferred), and is not hidden.
- [x] **A 0.1 request carrying `operation`** is refused with `unknown-field` on all three surfaces (`operation-in-0-1-request`), and the same holds for each of the 16 grid requests with the field added.
- [x] **Existing checks pass unchanged:** `compat.rs` (its variants also run through the dispatcher with the same class assertions; the `99.0` variants stay in the unsupported-version class, whose class label does not depend on the supported list), `frozen-fixtures.sha256`, the nesting cases and the two limit regressions.
- [x] `git diff --stat` over `fixtures/grid`, `fixtures/viewer`, `fixtures/matrix`, `fixtures/compat/frozen-fixtures.sha256` and `fixtures/raw` shows only `version-99-0.json` changed among existing files.
- [x] Every test that asserts the supported versions or counts the raw fixtures is updated: the `version.rs` doctest, `vocabulary.rs`, `decoder.rs`, engine `api.rs`, the bridge tests and `README.md`'s counts. They are found by search in Step 3, not by guess.

### Step 9: Documentation

- [x] `docs/wire-reference.md`: contract versions 0.1 and 0.2; the `operation` field and step 3b; the two operations; the new rules, limits and field paths; the supported-version example (line 100); X3 replaced by the D2 rule (X1, X2 and X4 stay); the result sizes with computed and measured figures in separate tables.
- [x] `docs/api.md`: the new entries (`answer_any_encoded`, the typed entries, `Answer`), a worked example for each operation on the three interfaces, and the compatibility notes.
- [x] `docs/schema/`: 0.2 request and outcome schemas written from the approved YAML, beside the 0.1 files, which are not changed. They are checked with a one-off validator kept under `target/`, as the 0.1 schemas were, and the check is not added to `check.sh`.
- [x] `README.md`: the compatibility section and the counts.
- [x] `docs/checkpoints/0-2-operations.md`: a short summary for the squash commit. Full evidence stays in the AI-DLC record.

### Step 10: The 10,000-point, eight-rate Wasm run

- [x] New `measure/batch-wasm.mjs`, with the repository's hang guard and a limit of 10 minutes. It loads the compiled bridge built with `wasm-bindgen --target nodejs` and generates one `reexpress` request in memory from valid inputs only:
  - point i has bar 1 + ⌊i/4⌋ (1 to 2,500), span 1 + i mod 4, and a fraction of (1 + i mod 4)/5 for even i and (1 + i mod 6)/7 for odd i, so every fraction is below 1;
  - timeline 128 quarter-note BPM, 4/4, 44.1 kHz; the eight rates 8,000, 11,025, 16,000, 22,050, 32,000, 44,100, 48,000 and 96,000; `frameRounding` `nearest`.
  - Before calling, it asserts every fraction is below 1, every bar and span is in range, and the request is under 1,048,576 bytes.
- [x] **What the run must show about the response.** It parses the response and fails on the first miss:
  - `kind` is `reexpress-result` and `version` is `0.2`;
  - `points.length` is 10,000, and point i answers input i;
  - every point has exactly eight conversions, `atRates.length` is 8, and their `sampleRate` values are the request's, in order (80,000 conversions in all);
  - every conversion's `time`, `frames`, `nearestFrame` and the point's `elapsedSeconds` equal an independent recomputation with BigInt rationals in the script (an extra check the owner did not ask for, cheap at 80,000 conversions, and droppable on request).
- [x] **Measurements** (reported as measured): whether it succeeded, the request size in bytes, the response size in UTF-8 bytes, the WebAssembly linear memory of the module instance before and after the call (the memory never shrinks, so after is the peak), the Node process's resident memory reported apart from the linear memory, and one warm call time with no verdict. A `resolve` request of 10,000 points (divisions 5 and 7, `nearest`) is run beside it as an extra line, with the same checks.
- [x] **Estimates, in a separate table, never mixed with the measurements:**
  - Computed from the same valid generator: response 13,002,077 bytes for `reexpress` 10,000 × 8 and 2,955,143 bytes for `resolve`; requests 835,838 and 685,791 bytes. These replace the earlier typical figures, whose generator put a fraction of 1 or more on 1,666 of its 10,000 points (earlier figures: 13,001,150 and 2,958,479 bytes; the request size was unchanged). The measured response bytes are compared with these.
  - Inferred: about 53 to 70 MiB of WebAssembly memory for a 13 MB response, from 4.3 to 5.6 times the encoded size measured on the U2 grid cases (the 123 to 161 MiB in the draft is for the 30 MB worst-case bound, not this run).
- [x] This is Node, not a browser. Headless Chrome is not run, and browser memory is not claimed: no browser measurement is made. The viewer source is unchanged, but the WebAssembly bridge module it loads changed, so the browser checks and browser latency are unverified for 0.2 (see the Step 11 line on `node measure/browser-checks.mjs`).

### Step 11: Local merge checks

- [x] `cargo fmt --all --check`, `clippy` with warnings as errors (the team rule), then `bash scripts/check.sh`: format, lint, build and shipped-build markers, dependency confinement (no new dependency), test-data size, all tests, the force-wide run, the cross-surface matrix and the 80% coverage floor.
- [x] **The new integration targets run in the existing local checks.** From the unchanged `check.sh` and the manifests (read, not run): no manifest sets `autotests = false`, so every file under `crates/*/tests/` is a target.
  - Step 4 runs `cargo test --workspace --locked`: all new targets (`operations`, `inverse`, `compat_0_2` and the extended `agreement`, `process`, `exact`, `fixtures`, `compat`).
  - Step 4b runs every engine target with `force-wide`, so `operations`, `inverse`, `compat_0_2` also run with the wide path forced and must give identical bytes.
  - Step 5 runs `cargo llvm-cov test` for the contract, engine, CLI, bridge and viewer-core packages, so the same targets run under coverage.
  - Step 4c runs only the ignored matrix tests, with a declared count, so two small edits to `scripts/check.sh` are needed: `MATRIX_TEST_COUNT` from 7 to 10 (the baseline test and the two replay tests), and `fixtures/compat/outcomes-0-1.tsv` added to `TEST_DATA_REQUIRED`, so the baseline's absence fails step 3c. The checks themselves are not changed.
  - **Confirmation, recorded as evidence:** before the full run, `cargo test --workspace --locked -- --list` is read for every new target and test name, and the step 4c names are listed with `-- --ignored --list`. In the `check.sh` output I confirm, for each new target, that it appears under step 4, 4b (engine) and 5, and that step 4c reports `10 passed`. A target that does not appear is a failure.
- [x] `bash scripts/check-recorded.sh`, because the contract crate changes, even though the lookup code and the recorded fixtures do not.
- [ ] `node measure/browser-checks.mjs` is not run for 0.2. The viewer source is unchanged, but the WebAssembly bridge module it loads changed (it now runs the new dispatcher). The full Chrome viewer suite (`node measure/browser-checks.mjs`) and browser latency were not run for 0.2 and are **UNVERIFIED for 0.2**. The Node cross-surface byte-equality tests are Node evidence, not browser evidence. The existing clean-delivery smoke (`scripts/verify-clean-checkout.sh`) is to be run on the exact squash commit at merge time (pending). Safari, Firefox, screen readers, normal windows, the real trap outside Chrome and Node, the 164-frame walkthrough stay unverified.
- [ ] After the owner approves the squash merge: `bash scripts/verify-clean-checkout.sh <exact squash commit>` with no omitted step, and `Full run: yes` recorded before the branch is deleted.

### Step 12: Stage artifacts

- [x] `code-summary.md`, `traceability.json` (decision IDs D1 to R3 to steps, files and tests), and the ticked plan. `source-manifest.json` is not written: this is zero-Unit work.

## Choices in this plan you may overrule at approval

1. The Rust names in Steps 4 and 6 (`Answer`, `answer_any_encoded`, `decode_any_request`, the typed entries). The contract fixes the wire format and left the Rust names to Functional Design, which is skipped here, so this plan fixes them.
2. The frozen `fixtures/compat/outcomes-0-1.tsv` (Step 1), a permanent regression guard for the 0.1 claim, and the two one-line edits to `scripts/check.sh` it needs (Step 11).
3. The 0.2 schema files in `docs/schema/` (Step 9).
4. Working on the branch `contract-0-2-operations` (Step 1).
5. Typed entries for both operations (Steps 4 and 6), for parity with the grid.
6. The independent BigInt recheck of all 80,000 conversions in the Wasm run (Step 10), which goes beyond the counts you asked for.

## Human stops

1. This plan (the approval that follows).
2. The Code Generation completion gate, after the review and the files of Step 12.
3. The Build and Test completion gate.
4. Your squash-merge approval, outside the workflow.

## Rollback

All work is on the branch. Nothing is merged without your approval, and `main` stays at 1e5d6a6 until then.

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
