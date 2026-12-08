# Code Generation plan: B2 (U1), contract 0.5, exact rational tempo

## Summary

- Builds: contract `0.5`: `p/q` accepted inside `tempo.value` (numerator at most 12 digits, denominator at most 7, leading zeros counted as written, unreduced accepted), one version gate (`ContractVersion::tempo_forms`) read by `validate_timeline` for decoded and typed requests alike, four new error entries, the independent model and the 0.5 fixtures in a version-specific directory, the compatibility exceptions checked exactly, replays at 0.5, cross-surface agreement, documents and two schemas
- Touches: `version.rs`, `limits.rs`, `messages.rs` and `error.rs` docs in the contract crate; `input.rs`, `timeline.rs` and `api.rs` in the engine; `bridge/src/lib.rs` (one test); the tests and docs that name the supported list or use `0.5` as an unsupported version; `compat_0_2/0_3/0_4/0_5.rs` (exception assertions only); new test files, the Python and Rust models, `fixtures/contract-0.5/`, `scripts/check.sh` (matrix count), `docs/`; no struct, decoder, lookup key, `recorded.rs` or viewer code changes
- Tests: red tests first (failing run recorded), then about 60 new Rust tests, about 95 new fixture files, three new ignored matrix tests, and agreement on the library, the real CLI and the compiled Wasm bridge; every existing test stays green
- Not built: pre-roll and negative positions, negative rounding, tempo and meter maps, the exact-arithmetic crate, viewer adoption, tempo ramps, any change to the decimal grammar, the recorded-lookup key or a frozen file

## Sources

- The approved contract: `aidlc/spaces/default/intents/261208-tier2-time-structure/inception/contract-design/contract-summary.md` (section numbers below, such as C§4, mean its sections) and the approved delivery plan, B2 (section 4), the bounds (5, 6), the exceptions (7), the data budget (8) and the evidence (9): `.../inception/delivery-planning/implementation-and-verification-plan.md` and `bolt-plan.md` beside it, including the B1 review decisions carried into B2 (R-01, R-02).
- The owner's approval of this intent (2026-12-08): contract 0.5 as approved; new 0.5 fixtures in a version-specific directory; frozen records and hashes preserved; each inventoried compatibility exception verified against its exact expected response; the 2,000,000-byte test-data cap kept; the approved cross-surface checks included; squash merge and push stay separate approvals.
- The code at `main` = `origin/main` = `e1413c825cb8512ed1e4909551f620fa7df525eb` (source identical to the 0.4 baseline `448c679`), read for this plan: `version.rs`, `limits.rs`, `messages.rs`, `timeline.rs:239-300` (`split_tempo`, `parse_tempo`), `input.rs` (`Field`, `Rule`, `LimitName`, `Limits`), `api.rs:554-740` (`documented_limits`, `reject`, `validate_timeline`) and its ten call sites (`api.rs:733, 1261, 1289, 1856, 1887, 2973, 3014, 3046, 3079, 3133`), `reference_model.rs:158` (`tempo_value`), `fixtures/derivation/model.py`, `crates/timetravel-cli/tests/matrix.rs` and `agreement.rs`, and the B1 record `compat_0_5.rs`.
- No requirements or units artifact exists in this intent (Requirements Analysis and Units Generation are skipped; the approved design record above stands in). One stage-level piece of work, no Units.

## Testing Contract (resolved)

Custom posture, `bugfix` scope floor, Minimal strategy, with the project's ordering: for the engine and the contract, exact-value, range-boundary and cross-surface tests are written before the behaviour they check. Step 2 is red before Step 3 is green, and the failing output is recorded. Fixtures are derived by the independent Python model before the engine runs against them, never by the engine. Wiring, documents and measurements follow their implementation. The existing runner is verified in Step 1; the exact commands are in `unit-test-instructions.md`. The 80% line-coverage floor (engine, EngineApi, contract, decoder) is judged by `bash scripts/check.sh` step 5 and no threshold changes.

## Hard rules for this build

- **Branch.** `b2-u1-rational-tempo-0-5`, cut from `main` at `e1413c8` after confirming `git rev-parse main origin/main` agree. Local commits only; **no squash merge, no push**.
- **Frozen, untouched.** `fixtures/compat/outcomes-0-1/2/3/4.tsv`, `generated-0-2/3/4.jsonl`, `groups.json`, `variants.json`, `frozen-fixtures.sha256`, and every hash in `compat_*.rs`. After every step `git diff --stat main -- fixtures/compat` shows nothing, and the hash tests stay green.
- **`compat_0_5.rs` (the B1 capture).** The capture function, generators, seed, case constants, header, `SOURCE_TREES` and digests are **not edited**. Its replay assertion changes **only** for the one inventoried exception, `raw/version-99-0` (Step 4). All other 0.5 replays go into a new file (`replay_0_5.rs`).
- **Exceptions are exact.** An inventoried exception is never skipped: its expected response is a literal text (the recorded 0.4 answer with the supported list written out as five versions), the recorded line is also derived by replacing exactly two substrings, each asserted to occur once, and the live answer must equal both.
- **New 0.5 fixtures live only in `fixtures/contract-0.5/`** (`grid/`, `ops/`, `raw/`). Nothing is added to `fixtures/grid`, `viewer`, `raw`, `matrix` or an operation folder, so every existing folder count and the 0.1 to 0.4 record assertions (31, 13, 12, 6, 11 operation fixtures; 29 raw of 0.1; 16 grid and 2 viewer; 821 matrix lines) stay valid.
- **Decimal path byte for byte.** A tempo text without a slash is judged by the unchanged decimal code in every version, with the unchanged rules, limits and messages.
- **Data cap.** The 2,000,000-byte test-data cap stays. Today 1,837,222 bytes are used (headroom 162,778). B2's upper estimate is 105,000. The running total of `fixtures/contract-0.5/` is measured after generation (Step 5) and reported at the checkpoint; **150,000 bytes is a reporting threshold, not a stop** (owner decision, 2026-12-08): crossing it is reported with the measured total. **If `check.sh` step 3c would pass 2,000,000 bytes, stop and bring the measured totals to the owner**; the cap is never changed here.
- **Not staged, ever:** the audit shards, `docs/time-travel-capabilities.md`, `aidlc/spaces/default/intents/intents.json`, `aidlc/spaces/default/memory/project.md`.
- **Machine hazards.** Every long command runs under the wall-clock wrapper (`aidlc/spaces/default/intents/261208-baseline-0-4-freeze/construction/code-generation/run-with-timeout.py SECONDS COMMAND`) and `caffeinate -d -i -m -u`, on AC power. No here-document of 512 bytes or more; files are written with the file tools. Every result is attributed to the commit it ran on.

## The contract this plan implements (C§1 to C§5, as approved)

| Item | Rule |
|---|---|
| Version | `0.5` is supported. `SUPPORTED_VERSIONS` has five entries; `LATEST_VERSION` is `0.5`; `CURRENT_VERSION` stays `0.1` (D2); `operations()` maps `0.5` to all ten operations |
| Gate | `ContractVersion::tempo_forms()`: decimal only for 0.1 to 0.4, decimal or ratio for 0.5. `validate_timeline` takes the request's `&ContractVersion`; all ten call sites pass `&request.version`. A typed request is gated by the same field (`TypedGridRequest.version` and its siblings), so decoded and typed requests share one code path |
| Grammar | no slash: the unchanged decimal grammar. A slash: `digits "/" digits`, exactly one slash, both parts non-empty, ASCII digits only (no sign, space, point or exponent). Leading zeros accepted and counted as written. Unreduced accepted (`800/6` is 400/3). The tempo is exactly numerator ÷ denominator counted notes a minute |
| Limits | `tempo-numerator-digits` 12 and `tempo-denominator-digits` 7, written, counted as supplied, before any value is read |
| Check order inside `tempo.value` | 1 shape (`invalid-field`, rule `tempo-ratio-text`); 2 numerator digits (`limit-exceeded`, `tempo-numerator-digits` = `12`); 3 denominator digits (`tempo-denominator-digits` = `7`); 4 denominator zero (`invalid-field`, rule `tempo-ratio-denominator`); 5 numerator zero (`greater-than-zero`, existing). The tempo is still checked first among the timeline fields. The five messages are those of C§4 |
| At 0.1 to 0.4 | `400/3` is `invalid-field`, `tempo.value`, rule `tempo-text`, **the old message**, with the request's version |
| Lookup | `recorded.rs`, the key and the viewer are not touched: the tempo text as written is already part of the key; `400/3`, `800/6` and `0400/3` are three keys |
| Struct shapes | `Tempo`, `TypedTempo` and every request struct are unchanged; only the doc comment of `TypedTempo.value` changes |

## Steps

### Step 1: starting point, runner and the mechanical inventory

1. Confirm `git branch --show-current` is `main`, `git rev-parse HEAD origin/main` are `e1413c825cb8512ed1e4909551f620fa7df525eb`, `git diff --quiet 448c679 HEAD -- crates/*/src` is clean, and cut `b2-u1-rational-tempo-0-5`.
2. Verify the runner: `cargo test -p timetravel-engine --locked --no-run` and `cargo test -p timetravel-contract --locked --no-run`.
3. **Inventory, by search, not by memory.** The design inventory (delivery plan §7) was taken at `448c679`; B1 and code the design did not read add sites (for example `crates/timetravel-bridge/src/lib.rs`, `reference_model.rs`, `recorded.rs`, the decoder docs). Search the repository outside `fixtures/compat`, `aidlc`, `target`, `docs/proposals` and `docs/checkpoints` for (a) the four-version list in every spelling (`"0.1","0.2","0.3","0.4"`, `0.1, 0.2, 0.3, 0.4`, `[&str; 4]`, `FOUR_VERSIONS`, a multi-line array of four `to_owned()` strings), and (b) `"0.5"` used as a requested version. Record both lists in `code-summary.md` as the checklist Step 4 closes, and state each difference from the design count. The Definition of Done for the inventory: after Step 4, (a) finds only historical documents, the frozen files and tests that deliberately keep the old text as "the old answer"; (b) finds only the new positive tests.

### Step 2: red tests, written first, one commit

All through the public entry points that compile on the unchanged tree, so they fail for the right reason (the version `0.5` is unsupported, the ratio is `tempo-text`) and not for a missing symbol:

- `crates/timetravel-engine/tests/rational_tempo.rs` (new): every row of the C§4 tables on the decoded path (`answer_any_encoded`) and on the typed path (`answer_typed` and the other typed entry points, with `TypedTempo.value` set to the text and the version string set to `"0.5"` or `"0.4"`); `400/3` quarter at 4/4 and 48 kHz gives exactly 21,600 frames a quarter note and an 86,400-frame bar; `800/6` and `120/1` equal `400/3` and `120`; `0400/3` accepted; the decimal rows (`0.0000000`, `0000000120`, `abc`, `120.`, `.5`) identical to 0.4 except the version; `400/3` at `0.1`, `0.2`, `0.3`, `0.4` gives the old `tempo-text` answer with the request's version on both paths; the error order (a bad ratio before a bad note or meter); the other nine operations accept `400/3` at 0.5.
- `crates/timetravel-contract/tests/tempo_ratio.rs` (new): the version list and constants, the gate method, the four messages and limit names. It names `tempo_forms` and the new constants, so it does not compile before Step 3: that compile failure is recorded as such, apart from the runtime failures of the first file.
- `unit-test-instructions.md` lists the failing commands. The failing output of both is recorded in `code-summary.md` and committed as the first commit.

### Step 3: the behaviour (the red tests turn green)

1. **Contract.** `version.rs`: `SUPPORTED_VERSIONS` of length 5, `LATEST_VERSION = "0.5"`, `operations()` for `"0.5"`, the public `TempoForms` enum and `ContractVersion::tempo_forms`, doc text and the doctest (assert `0.5` supported, `0.6` not). `limits.rs`: `TEMPO_NUMERATOR_DIGITS = 12`, `TEMPO_DENOMINATOR_DIGITS = 7`. `messages.rs`: `tempo_ratio_text`, `tempo_numerator_digits`, `tempo_denominator_digits`, `tempo_ratio_denominator` with the C§4 wording; `error.rs` and `lib.rs` doc lists. The decoder is not touched (it carries `tempo.value` as written).
2. **Engine.** `input.rs`: `Rule::TempoRatioText`, `Rule::TempoRatioDenominator`, `LimitName::TempoNumeratorDigits`, `LimitName::TempoDenominatorDigits`, and two `Limits` fields. `timeline.rs`: a new `parse_tempo_forms(text, limits, forms)` that sends a text with no slash to the **unchanged** `parse_tempo` and a text with a slash to the ratio branch (check order above; digits counted as written; numerator and denominator read as `i128`, at most 12 and 7 digits so they fit; `ExactFraction::new` reduces). `parse_tempo` itself keeps its signature and body. `api.rs`: `documented_limits` supplies the two limits; `reject` maps the four new pairs; `validate_timeline` gains `version: &ContractVersion` and calls `parse_tempo_forms(..., version.tempo_forms())`; the ten call sites pass `&request.version`; the doc comment of `TypedTempo.value` describes both forms. `bridge/src/lib.rs`'s list assertion is updated in Step 4.
3. The existing direct callers of `Limits { .. }` (`tests/generator.rs` at lines 25 and 518, `tests/range.rs` at 15 and 310, `tests/timeline.rs` at 20 and 355) gain the two fields (mechanical; no assertion changes).
4. Run the Step 2 targets: green. Run `cargo clippy` for the two crates under the project's warning-fails rule.

### Step 4: the compatibility exceptions (driven by the Step 1 inventory)

Two kinds differ, and only these (delivery plan §7):

- **7a. Answers that list the supported versions gain `0.5`.** Live raw fixtures `fixtures/raw/version-99-0.json` and `unsupported-version-0-9.json` (expected answers become the five-version list; their expected text is first derived by the Python derivation, `generate_fixtures.py`, then compared with the engine); `fixtures/derivation/MESSAGES.md`, `README.md` and `generate_fixtures.py`; every test that asserts the four-version list (the Step 1 list, in the contract, engine, CLI and bridge tests). The **frozen record lines** are not edited. They are checked apart, in the existing replay tests, by this exact rule: for each of the six lines (`outcomes-0-1.tsv` `raw/version-99-0`; `outcomes-0-2.tsv` `raw/version-99-0`; `outcomes-0-3.tsv` `raw/unsupported-version-0-9`, `raw/version-99-0`, `0-2/raw/version-99-0`; `outcomes-0-4.tsv` `raw/version-99-0`), the live answer must equal (a) the recorded text with the two list substrings replaced (`"supportedVersions":[...]` and `Supported versions: ...`), each replacement asserted to happen exactly once, **and** (b) a literal constant holding the full expected five-version text; the answer's envelope version stays `0.1`. The tests that today assert `["0.1","0.2","0.3","0.4"]` for the new build (`compat_0_2.rs` 2 sites, `compat_0_3.rs` 3, `compat_0_4.rs` 4, and the one line in `compat_0_5.rs`) change to the five-version literal and nothing else.
- **7b. Probes that use `0.5` itself, which becomes valid.** About 24 sites in about 15 files (Step 1 gives the real list) change from `"0.5"` to `"0.6"`, the next well-formed unsupported version; each keeps its other assertions. A positive assertion that `0.5` is supported is added where the list is asserted. Not probes, left alone: the decimal tempo `"0.5"` in `fixtures/matrix/requests.jsonl` and `timeline.rs`, `0.5` in `hang-guard.test.mjs`, the `num-bigint 0.5.1` in `Cargo.lock`.
- **Check.** After this step: the frozen-hash tests are green; `git diff --stat main -- fixtures/compat` is empty; the diff of `compat_0_2.rs`, `compat_0_3.rs`, `compat_0_4.rs` and `compat_0_5.rs` contains only the exception hunks (the diff is read and the stat recorded); the Step 1 searches meet their Definition of Done.

### Step 5: the independent models and the 0.5 fixtures

1. **Python, independent of the engine.** New `fixtures/derivation/model_0_5.py` with an explicit `tempo_fraction(text)` (split at the slash, integers, `Fraction`) and the bound functions of delivery plan §5; new `generate_fixtures_0_5.py` writes `fixtures/contract-0.5/`; `check_model.py` gains a ratio section; `MESSAGES.md`, `README.md` and `MANIFEST.sha256` are updated (new files added, changed files re-hashed).
2. **Rust models.** `reference_model.rs::tempo_value` gains an explicit ratio branch (split at the slash, `BigRational::new(p, q)`), written independently of the engine's parser; `crates/timetravel-cli/tests/support/model_0_4.rs` and its timeline specs gain a tempo-text parameter (ratio timelines) for the seeded matrix.
3. **Fixtures in `fixtures/contract-0.5/`** (names are descriptive; a file's `description` says what it proves):
   - `grid/` (about 12): the C§9 worked example (`400/3`, 4/4, 48 kHz, two bars, division 7: quarter 21,600 frames, bar 2 at frame 86,400, one seventh of the first quarter at frame 3,085 remainder 5/7, `elapsedSeconds` 9/140); `800/6` and `0400/3` equal to `400/3`; `120/1` equal to `120`; a dotted thirty-second at a ratio; the contrast `133.333333` against `400/3`; `1/1000000` and `999999999999/1000000` equal to their decimal spellings; the ratio extremes `1/9999999` and `999999999999/1`; **LD-1** (tempo `999999999989/1000000`, dotted thirty-second, 31/32, `[31]`, 1,000,000 Hz, bar 1, one bar, division 13: 13 positions, largest reduced denominator 12,999,999,999,857) and **LD-2** (the same, division 999,983: unavailable, 0 positions, `framesPerStep` denominator 999,982,999,989,000,187). Both are verified in this step against the model and the engine: the division is available (LD-1) or unavailable (LD-2) as stated, and the grid emits the intended ticks.
   - `ops/` (about 41): for each of the nine other operations, three success fixtures at ratio tempos (`400/3` quarter 4/4 48 kHz; `7/2` dotted eighth in 7/8 grouped 2+2+3; `3/7`), 27 files; and per operation the **threshold pair** the delivery plan §6 requires for `resolve`, `reexpress`, `locate`, `offset`, `phase`, `unphase` and `coincidence` (the largest request that succeeds and the smallest that returns `unrepresentable-value`, found by the Python model on one stated monotone parameter), 14 files. `window` and `count` get no threshold pair: their only `unrepresentable-value` is a frame bound written above 2^127 − 1 (delivery plan §6), which a raw case pins.
   - `raw/` (about 40): every row of the C§4 table at 0.5 (each of the eleven `tempo-ratio-text` spellings, 13-digit numerator, 8-digit denominator, `400/0`, `0/0`, `0/3`); `400/3` at 0.1, 0.2, 0.3 and 0.4 (the old `tempo-text`); the decimal rows at 0.5 (`tempo-whole-digits`, `tempo-decimal-digits`, `0.0000000`, `abc`, `120.`, `.5`); two error-order cases; a `0.6` unsupported-version case; a frame bound above 2^127 − 1 for `window` and for `count` at a ratio tempo.
4. **Measure the data.** `wc -c` over `fixtures/contract-0.5/`, and the total of `check.sh` step 3c; report the figure at the checkpoint and say whether it passed the 150,000-byte reporting threshold (not a stop). Stop only if the total would exceed the 2,000,000-byte cap (hard rules). A fixture count different from the estimate above is reported, not forced.
5. The engine test `fixtures.rs` pattern (library, decoded and typed) reads the three folders and compares each result or error with the committed expectation; every file is derived by the Python model first, then compared with the engine.

### Step 6: replays, agreement and the cross-surface checks

- **New file `crates/timetravel-engine/tests/replay_0_5.rs`.** Every frozen record replays at 0.5: the leading version of each request rewritten to `0.5` (with `operation` omitted and named `grid` for the 0.1 grid and matrix lines, as `compat_0_4.rs` does) gives the record's answer with only the version at the start of the answer changed; and every request replays at its own version, equal to the record except the six exception lines of Step 4. A request that names an operation its own version did not recognize and 0.5 does is excluded from the rewrite by an **explicit named list asserted exactly**, each excluded request is shown to give the recorded answer under its own version, and its exact 0.5 answer is written out (the `compat_0_4.rs` pattern). The data files are only read.
- **Decimal-equivalence property** (`reference_model.rs`, in its ignored model half): for every decimal tempo text of the model's generated set, its exact ratio (the digits as an integer over ten to the number of decimal places) at 0.5 gives byte-identical results to the decimal text at 0.5.
- **Agreement on three surfaces** (`crates/timetravel-cli/tests/agreement.rs`, new tests that add no assertion to existing ones): every file of `fixtures/contract-0.5/{grid,ops,raw}` gives identical output on the library, a real `timetravel` process and the compiled bridge, equal to its committed expectation; the `0.1` to `0.4` gate cases agree too.
- **`crates/timetravel-cli/tests/matrix.rs` (ignored, step 4c):** three new tests: the 821-request matrix replayed under `0.5` with `operation` omitted and named `grid` (the `0.4` pattern), and a seeded set of ratio-tempo requests across the ten operations whose expected text comes from the independent CLI model, byte for byte on the library, the real CLI and the compiled bridge. **LD-3** (tempo `6199999999/1000000`, dotted thirty-second, 31/32, `[31]`, 1,000,000 Hz, one bar, division 199,999: all 199,999 positions, a 64.7 MB response) runs as a runtime comparison with the independent model on the library and the real CLI, like the 24,000/24,001 case, and not on the bridge (about 250 MiB of linear memory). `MATRIX_TEST_COUNT` in `scripts/check.sh` rises from 17 to the number `cargo test -p timetravel-cli --test matrix -- --ignored --list` shows (expected 20), and nothing else in `check.sh` changes.
- **Typed API.** The Step 2 tests plus a typed run of every `fixtures/contract-0.5` file; a typed `"0.4"` with `400/3` gives `tempo-text`, a typed `"0.5"` the ratio result.
- **Recorded lookup** (`crates/timetravel-contract/tests/recorded.rs`, additive): a `0.5` example with a ratio text is keyed and found by its exact text; `400/3`, `800/6` and `0400/3` are three keys; no key code changes. `cargo test -p timetravel-viewer-core --locked --no-run` and `bash scripts/check-recorded.sh` show the viewer and recorded mode are unaffected.

### Step 7: documents and schemas

`docs/wire-reference.md` (versions 0.1 to 0.5, the tempo text, the limits table with a `kind` column, the error table, the version gate), `docs/api.md` (the typed `TypedTempo.value` forms, the five-version list, the ratio example), `README.md` (compatibility section, counts, layout, the new fixture directory), new `docs/schema/request-0.5.schema.json` and `outcome-0.5.schema.json` (the 0.1 to 0.4 files unchanged), `fixtures/derivation/README.md` and `MESSAGES.md`, and the link and manifest checks. The historical documents (`docs/proposals/contract-0.4.md`, `docs/checkpoints/0-4-window-phase.md`, `docs/schema/outcome-0.4.schema.json`) are left as they are. `fixtures/compat/README.md` gains the B1 record (counts, digests, capture commit `448c679`) now that the 0.4 record is frozen (review note R-06).

### Step 8: verification, once, on the candidate commit

1. Scoped targets (`unit-test-instructions.md`), then the force-wide engine run.
2. `caffeinate`-wrapped, wall-clock-limited **`bash scripts/check.sh` once** on the committed candidate, and `bash scripts/check-recorded.sh`; results attributed to the commit SHA. Its duration is reported against the 5-minute aim (B1's run took 20 min 43 s with the cause unverified; whether B2's run is slower or faster is recorded, and any new cost from B2's own tests is stated apart).
3. The bound check of the delivery plan §5, stated apart from the fixtures: the corner search's 6.2054 × 10^23 stays under the conservative derived bound for every fixture, and every required output component of LD-1, LD-2 and the extremes is below 2^127 − 1.
4. **Measurements, reported separately and never gates** (delivery plan §9): native grid p95 for the same decimal request at 0.4 (the `main` build) and at 0.5, the cost of parsing a ratio against a decimal text (a labelled micro-measurement), and Node and compiled-WebAssembly timing for the same requests, each with the commit it was built from and the machine, native and Node figures never subtracted from one another. The frame-rate measurements are not re-run (the viewer does not change).

### Step 9: commits and records

Local commits on the branch, in this order: (1) red tests; (2) behaviour; (3) exceptions; (4) models and fixtures; (5) replays, agreement and matrix; (6) documents; (7) `docs/checkpoints/b2-u1-rational-tempo-0-5.md` (short: what changed, the exception inventory result, the fixture sizes and the data-cap total, the red-then-green record, the replay and agreement results, the `check.sh` and `check-recorded.sh` results with their commit, the measurements apart, and the unverified list). `code-summary.md` and `traceability.json` are written under this intent's record. The reviewer pass is advisory. **No squash merge and no push**; both wait for the owner, and the clean-delivery verification on the exact squash commit (it must report `Full run: yes`) follows the squash approval.

## Revision 1 (owner Request Changes at the Code Generation gate, 2026-12-08)

A focused change on the committed candidate `4c88a67`; nothing else in the plan changes. The separate Build and Test approval, the squash-merge approval and the push approval stay.

1. **Decimal-equivalence test (`crates/timetravel-engine/tests/reference_model.rs`).** Extend `reference_a_ratio_tempo_gives_the_grid_of_the_equal_decimal_tempo` from the worked examples to the planned deterministic generated set, built at run time (no committed fixture bytes): the worked examples, the 400-request NFR2 matrix and the 400 seeded requests (seed `SEED`, count `SEEDED_COUNT`), each meant to succeed, plus the 3 requests meant to be refused for size. For each success case the tempo is answered at 0.5 as the decimal, as the reduced ratio, as the digits over a power of ten (when that is a different text) and as the reduced ratio scaled by a factor that still fits 12 numerator and 7 denominator written digits (unreduced). All spellings must give one result on the decoded and the typed path, equal to the independent model's. A reference-model refusal of a success case fails the test and names the case (section, index, tempo). The refused set must be refused with `limit-exceeded` on `positions` in every spelling. The test asserts minimum counts of cases with a distinct raw and an unreduced spelling, so it cannot pass by skipping.
2. **Coverage cleanup stays as it is for B2.** `scripts/check.sh` is not changed. The checkpoint records the figure `check.sh` printed (92.80 percent, from `check.sh` on `4c88a67`, with stale `target/llvm-cov-target` artifacts merged) and the separate clean result (97.90 percent, from `cargo llvm-cov clean --workspace` then the same coverage command on `4c88a67`) with their provenance.
3. **Wire reference.** `docs/wire-reference.md` distinguishes written limits from reduced-output limits (the limits table gains the `kind` column the plan named, and the Tempo text paragraph keeps the rule) and records the decisive corner check (tempo `1/9999999`, thirty-second note, meter 32/1, 1,000,000 Hz, bars 1,000,000 to 1,009,999: `endFrameExclusive` 620543323545661440000000, 6.2054 × 10^23, headroom 2.74 × 10^14 below 2^127 − 1) as reviewer evidence (re-run by the architect reviewer on the candidate CLI), with the fact that no committed test re-checks it. The checkpoint and the code summary list the `kind` column and the corrections as part of this revision.
4. **Checks rerun on the updated candidate.** The focused tests (`reference_model`, `fixtures`, `replay_0_5`, clippy, format). Because the changed test file is run by `scripts/check.sh` (steps 4, 4b and 5) and by nothing in `scripts/check-recorded.sh` as a test, **`bash scripts/check.sh` is rerun once on the new commit**. `bash scripts/check-recorded.sh` is rerun once as well, because its stale-build guard compares `dist/viewer` with every file under `crates/` (so a test-file change makes the earlier build stale) and it needs the `dist/viewer` that `check.sh` leaves; the report says that its tested code (the viewer crates and fixtures) is unchanged by the diff. The report gives the new SHA, the exact diff from `4c88a67` and which earlier results still apply.

## Open points the plan states rather than decides

- **Build and Test.** This intent skips the Build and Test *stage* in the workflow, but **the separate Build and Test approval agreed in Delivery Planning stays** (owner decision, 2026-12-08). Step 8 runs `bash scripts/check.sh` and `bash scripts/check-recorded.sh` **once each** on the committed candidate, and that evidence is what the Build and Test approval is asked on, together with the coverage floor and the cross-surface results. If the candidate changes after those runs, the affected checks are rerun and the new evidence replaces the old. The squash merge and the push each wait for their own approval after it.
- **LD-3's surfaces** (library and CLI, not the bridge) and **the three seeded-matrix tests** (count expected 20, fixed against `--list`) are named here and confirmed when the tests exist.
- **The threshold parameter per operation** (Step 5, `ops/`) is chosen where the Python model shows a monotone parameter; an operation with none is reported, not forced.

## Assumptions

- Python 3 with the standard library (`fractions`) is available for the derivation scripts, as for the 0.2 to 0.4 fixtures; the scripts are not run by any check.
- `ExactFraction::new` reduces a fraction and returns an error only on overflow, which 12 and 7 digits cannot reach.
- The grid's existing check that the tempo sits first among the timeline fields is unchanged.
- The Step 1 inventory will differ in detail from the design's counts; the checklist, not the design count, is the gate.

## Risks and how they are held

| Risk | Hold |
|---|---|
| A ratio changes a decimal answer | the decimal code is not edited; the decimal rows are byte-compared to 0.4; the decimal-equivalence property; the 0.1 to 0.4 replays |
| A frozen file or hash changes | the hash tests; `git diff --stat main -- fixtures/compat` after every step |
| An exception is skipped instead of compared | the literal five-version constant and the exact substitution, both required |
| New fixtures break old counts | a separate directory; no existing folder gains a file |
| The data cap is exceeded | measured in Step 5; 150,000 bytes is a reporting threshold; stop and report only if the total would pass 2,000,000 |
| A missed site that lists four versions or uses `0.5` | the Step 1 search, repeated after Step 4 |
| The typed path diverges | one gate in `validate_timeline`, tested through both paths |
| The long run hangs or the Mac sleeps | wall-clock wrapper and `caffeinate`; results attributed to commits |

## Testing Contract

```json
{
  "version": 1,
  "methodology": "custom",
  "source": "team",
  "ordering": "For the engine and the contract, exact-value, range-boundary and cross-surface tests are written before the corresponding behaviour, and for the browser viewer, tests and checks follow each interaction as it is built, including keyboard navigation and tick inspection.",
  "scope": "bugfix",
  "test_strategy": "minimal",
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
    "strategy": "minimal",
    "strategy_volume": [
      "One verifiable test per requirement at the narrowest effective level.",
      "At least one happy-path unit test per component.",
      "Unit tests are the default; a bugfix/security scope floor may require an integration or E2E regression when that is the narrowest level that reproduces the defect."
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
  "input_sha256": "sha256:9f709a573d82d2917bc40b8709fde2c4c254a46aaacc0cf2893cd231d7b46def",
  "contract_sha256": "sha256:f919b068e92e2095ce8ec4f5818fc718b7b029f621bfa96c48cb19aef74a0aef"
}
```
