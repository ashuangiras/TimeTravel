# Code Generation plan: B4, contract 0.7, tempo and meter maps (with the lookup refactor and the frozen 0.6 baseline)

## Summary

- Builds: contract `0.7` as specified in `contract-proposal.md` beside this plan (a `changes` list of complete definitions at bar lines, bar 1 and all pre-roll in segment 1, exact joins, one measure per unit for `offset`, `phase`, `unphase` and `coincidence`, `window` and `count` that never walk from bar 1, `unavailableSpans` with bar runs when there are changes, version gate `ContractVersion::timeline_changes()`); the internal timeline lookup (`TimelineMap`) as its own commit on the same branch, proven unchanged by every frozen record before any wire change; the 0.6 baseline frozen in the **first commit**; the independent model and the 0.7 fixtures in a version-specific directory; the compatibility exceptions checked exactly; cross-surface agreement on the library, the real CLI and the compiled Wasm bridge; documents and two schemas
- Touches (expected; the Step 2 inventory is the gate): contract `version.rs`, `limits.rs`, `messages.rs`, `request.rs`, `result.rs`, `decode.rs`, `encode.rs`, `recorded.rs`; engine `timeline.rs` (the map), `exact.rs`, `range.rs`, `generator.rs`, `operations.rs`, `timing.rs`, `cycle.rs`, `coincidence.rs`, `window.rs`, `count.rs`, `input.rs`, `api.rs`; about 100 request struct literals in tests, the CLI support code, the viewer-core settings and the measure crate (one field added); the tests and docs that list six versions or use `"0.7"` as unsupported; `compat_0_2` to `compat_0_6.rs` (exception assertions only); new test files and a model; `fixtures/contract-0.7/`; two new compat files; `scripts/check.sh` (two required files, the matrix count, the cap constant); `docs/`
- Tests: red tests first (failing run recorded), then about 120 new Rust tests, about 105 new fixture files, new ignored matrix tests, and agreement on the library, the CLI and the compiled Wasm bridge; every existing test stays green
- Adds: 3 elements no requirement asks for: the result members `periodBars` and `periodWholeNotes`, and the limit `unavailable-entries`; see Assumptions
- Not built: the public exact-arithmetic crate, tempo ramps, sample-rate changes, viewer migration (the viewer keeps sending 0.1), changes before bar 2, changes inside a bar, differently anchored cycles, any change to the tempo grammar or the recorded-lookup key

## Sources

- The proposal in this folder (`contract-proposal.md`), which this plan implements; the approved Tier 2 design under `aidlc/spaces/default/intents/261208-tier2-time-structure/` (ADR-003 maps behind a lookup, ADR-005 limit kinds, FR4.1 to FR4.6, NFR2 and NFR3, the roadmap's section on the lookup as a helpful refactor); the B1 to B3 records (`261208-baseline-0-4-freeze`, `261208-rational-tempo-0-5`, `261208-pre-roll-signed-0-6`) for the capture pattern, the exception method, the replay groups and the review notes carried forward.
- The code at `main` = `origin/main` = `bc36cfe9b63b1d27b85151e3bec31d707ee851e7`, read for this plan: `timeline.rs`, `exact.rs` (`BarLayout`), `timing.rs` (`Context`), `window.rs`, `count.rs`, `cycle.rs`, `coincidence.rs`, `generator.rs` (`UnavailableSpan`), `api.rs` (`validate_coordinate`, `validate_bar`), the request and result types, `limits.rs`, `version.rs`.
- The owner's standing rules: frozen records and hashes preserved; exact compatibility checks across Rust, the CLI and compiled Wasm; focused checks while building and the required full checks once on the final candidate; the data cap is changed only by an explicit decision (this approval decides it); squash merge, the clean-delivery run on the exact squash SHA and the push are separate approvals.
- No requirements or units artifact exists in this intent (earlier stages are skipped; the approved design record stands in). One stage-level piece of work, no Units.

## Approval gates (all of them, in one list)

1. **Plan Approval (this one):** the contract and plan, before any edit.
2. **Code Generation completion approval.** Engine-required; it follows the build and is asked on the evidence of the one full run on the final candidate.
3. **Build and Test approval:** the verification approval before merge. It reuses that evidence and its tested SHA; the affected checks rerun only if code, fixtures or scripts changed since.
4. Then, each separately: the **squash merge** (then the diff check, and the full clean-delivery run on the exact squash SHA) and the **push**.

No other approval is required by the engine. An advisory architect review runs once on the final candidate (no approval). Skipped: Reverse Engineering, Requirements Analysis and the deployment stages (the approved design record stands in); the plan runs no CI Pipeline stage (the local command is the check).

## Testing Contract (resolved)

Custom posture, `bugfix` scope floor, Minimal strategy, with the project's ordering: for the engine and the contract, exact-value, range-boundary and cross-surface tests are written before the behaviour they check. Step 3 is red before Steps 4 to 6 turn it green and the failing output is recorded; the lookup refactor (Step 4) is preservation work and is checked by the frozen records, which already exist. Fixtures are derived by the independent Python model before the engine runs against them, never by the engine. Wiring, documents and measurements follow their implementation. The exact commands are in `unit-test-instructions.md`. The 80% line-coverage floor (engine, EngineApi, contract, decoder) is judged by `bash scripts/check.sh` step 5 and no threshold changes.

## Hard rules for this build

- **Branch.** `b4-u3-u4-tempo-meter-maps-0-7`, cut from `main` at `bc36cfe` after confirming `git rev-parse main origin/main` agree. Local commits only; **no squash merge, no push**.
- **Commit 1 is the baseline freeze and changes no `src` file.** Its capture refuses to run unless the four `src` trees equal the pinned hashes (contract `1818d134d42bb7bed06e84965d786a6f42850976`, engine `bfe677c37e61951c3fcf6af9c9c3592f0f22e990`, CLI `35c0ca3d65731ae967f7ccbf6016809df1a3e286`, bridge `92ce30d81ba885cf29e1d3c4dd5246c9e9b56e77`) and the working tree is clean for `crates`; it is run once; the capture, generators, seed, constants, header and digests are never edited afterwards.
- **The lookup refactor changes no answer.** Step 4 is its own commit. Before Step 5 starts, every frozen record, the 0.6 baseline and the 95 `contract-0.6` fixtures replay byte for byte and the targeted engine tests pass; a difference stops the build.
- **Frozen, untouched.** Every `fixtures/compat/*` file and every hash in `compat_*.rs`; after every step `git diff --stat bc36cfe -- fixtures/compat` shows only the two new files of Step 1 (and the README text of Step 11). The only edits to `compat_0_2` to `compat_0_6.rs` are the inventoried exception assertions, each compared exactly.
- **Exceptions are exact, never skipped.** Compatibility is two checks (proposal section 4): **as written** (original version) and **rewritten to 0.7**, with five classes inventoried apart: **L** supported-list changes, **A** version-activation probes, **G** inherited operation-gating exceptions, **P** inherited position-domain lines (0.6's 54), **C** the probes that carry `changes`. Every excepted line has an explicit expected response: the literal text, and for L the recorded line is also derived by replacing exactly two substrings, each asserted to occur once, and the live answer must equal both. A line in two classes is a finding.
- **New 0.7 fixtures live only in `fixtures/contract-0.7/`** (`grid/`, `ops/`, `raw/`, and `changes-probes-expected.tsv`); no existing folder gains a file. The one edit to an existing fixture is the inventoried class **A** retargeting of `contract-0.5/raw/tempo-ratio-at-0-6` to `0.8` (and any other live fixture the scan finds naming 0.7), with its manifest line; the original request bytes are preserved by the baseline's request digest and a literal in the replay test.
- **The gate is one function.** `ContractVersion::timeline_changes()` is read by the decoder and by the typed `validate_*` functions; no other place compares a version string.
- **Data cap.** Today 2,385,457 bytes (14,543 spare). **Decision (unchanged): a 3,000,000-byte total test-data cap for this delivery** (proposal section 7; the constant in `scripts/check.sh` changes in the commit that needs it, never silently). Rules: the baseline is measured before it is committed and 330,000 bytes are reserved for the new data; **baseline M** (200 generated requests, 30 probes; about 152,000 bytes) is used if it fits, else **S** (100; about 90,000), else stop and bring the measured totals; the new data is measured after generation (Step 9); 150,000 and 220,000 bytes are reporting thresholds, not stops; **stop if `check.sh` step 3c would pass 3,000,000**.
- **Not staged, ever:** the audit shards, `docs/time-travel-capabilities.md`, `aidlc/spaces/default/intents/intents.json`, `aidlc/spaces/default/memory/project.md`.
- **Machine hazards.** Every long command runs under the wall-clock wrapper (`aidlc/spaces/default/intents/261208-baseline-0-4-freeze/construction/code-generation/run-with-timeout.py SECONDS COMMAND`) and `caffeinate -d -i -m -u`. Files are written with the file tools; no here-document of 512 bytes or more. Every result is attributed to the commit it ran on.

## Steps

### Step 1: freeze the 0.6 baseline (commit 1, no `src` change)

1. Verify `main` = `origin/main` = `bc36cfe`, cut the branch, verify the runner (`cargo test -p timetravel-engine --locked --no-run`).
2. Write `crates/timetravel-engine/tests/compat_0_7.rs` on the pattern of `compat_0_6.rs`: the pinned `SOURCE_TREES`, the ignored capture, the integrity and hash tests, the replay of the record **as written** (naming 0.6) on the unchanged build. Red first: with the record absent the integrity and replay tests fail (recorded).
3. The record: (a) the 95 `contract-0.6` fixtures by label **plus** the live fixtures that name a version above 0.6 (class A candidates), each line carrying the **SHA-256 of the request bytes** as well as the answer's length, SHA-256 and (for an error) text; (b) seeded 0.6 requests, 20 per operation across the ten operations (200), stored in the record's own jsonl; (c) **30 probes** that name 0.6 and carry `changes`: each of the ten operations with an empty list, one valid entry and one malformed entry, labelled `c06/changes/<operation>-<empty|valid|malformed>`, whose answers are today's `unknown-field` refusals at `changes`. A result is kept as its length and SHA-256, an error as its text.
4. The replay as written reads each (a) request from the live fixture file and asserts its SHA-256 equals the recorded request digest; the expected mismatches are the class A labels after Step 8 retargets them, for which the test carries the original request as a literal (its SHA-256 equals the recorded digest). A test asserts that the mismatching labels are exactly the class A list.
5. Capture once from the unchanged tree (release mode, wall-clock limit). Measure the two files; apply the cap rules; verify digests and replay; commit the record, the test and the `check.sh` registration of the two files. Report the measured sizes, case counts, digests and the replay result at the checkpoint.

### Step 2: the mechanical inventory

A search that lists every site that holds the six-version list, uses `"0.7"` as an unsupported or `"0.6"` as the latest, constructs a request struct by literal (the contract's ten request types and the typed ones), reads `bar_length_frames`, `layout()`, `beat_groups()` or `whole_note_length_frames` (the lookup readers), or builds a `Timeline` or `Context`; **and the five exception classes of proposal section 4, inventoried separately** (one section and one list each, a line in two classes is a finding): **L** supported-list changes (every recorded answer that lists the supported versions); **A** version-activation probes (every request, in a record or a live fixture, that names 0.7); **G** inherited operation-gating exceptions (the lines that name an operation or field their own version did not know: the four of the 0.4 record, the five of the 0.5 baseline, `raw/version-99-0`, and the 0.6 baseline's equivalents, each by label); **P** inherited position-domain lines (the 54 of 0.6, asserted equal to the keys of `fixtures/contract-0.6/e3-expected.tsv`); **C** every recorded request that carries `changes` (asserted equal to the 30 baseline probes, so no frozen record holds one). The scan also asserts that every other line names its own version exactly once and equals its record when rewritten. The result is `step2-inventory.md` in this folder, the checklist Steps 5 to 8 close. The design's counts are a guide; the checklist is the gate.

### Step 3: red tests, written first, one commit

- Contract (`crates/timetravel-contract/tests/changes.rs`): `timeline_changes`, the decoding of every case of proposal 3.1 (the whole refusal table, with code, rule and field path), `changes` at 0.1 to 0.6 as an unknown field on every operation, an empty list equal to absence, the limits `changes-per-request` and `bar-number` at their boundaries, the check order.
- Engine, map unit tests (`crates/timetravel-engine/tests/timeline_map.rs`): a one-segment map equals today's `Timeline` and `BarLayout` for `bar_start`, `locate`, `time_of` and the span count over a seeded set (including pre-roll); a two-segment map gives the proposal's join (1,152,000/7), bar 4 and bar 5; `locate` on both sides of the join; the measure and its inverse for every unit, round trip exact, continuous at the join.
- Engine, behaviour (`crates/timetravel-engine/tests/maps.rs`, decoded and typed): the whole worked example of proposal section 2 (every row); `offset` in `bars`, `spans`, `whole-notes` and `frames` across the join, `+n` then `−n` returning the start; `phase`/`unphase` in `bars` (cycle 1, phase 1/2), exact inverse; `coincidence` (3 and 4 bars: 12 bars; `periodBars`), `unit-mix` for mixed classes with changes and the 0.6 answer without; `window` tiling across the join for both assignment rules; `count` of 240,001 above the position cap with the two `unavailableSpans` runs; a **window at the far end of a 256-change map answers without walking** (a counter of segments visited, not a timing); the `span` of a coordinate judged against its own bar's segment; the accumulated-remainder pair (a representable 16-segment map; four coprime 12-digit tempos refused at the fifth bar start); the version gate on the typed path (a typed request below 0.7 with a non-empty list gets the decoded error).
- Engine, the revised decisions (`crates/timetravel-engine/tests/maps.rs`, decoded and typed): **(a) absent, empty, no-op:** omitted `changes` and `changes: []` give byte-identical answers for all ten operations; a no-op map (the top-level definition repeated at bars 2 and 5) keeps every timing member equal to the no-map answer and differs only in the three families of proposal 3.8 (`unavailableSpans`, `coincidence` classes and period members, `cycleFrames`/`loopCycles`/`loopFrames`), each asserted against its explicit expected form; **(b) `unavailableSpans` scope:** one test per emitting operation (`grid`, `resolve`, `locate`, `offset`, `unphase`, `coincidence`, `window`, `count`) naming its reported bars, including a `resolve` of two points in bars 2 and 100 that lists runs `[2, 2]` and `[100, 100]` and nothing between, and `reexpress` and `phase` carrying no member; **(c) the cap:** exactly 10,000 entries allowed and 10,001 refused (built at run time), the error shape (`limit-exceeded`, name `unavailable-entries`, value 10,000, no `field`, suggestion present), and one precedence test per family (a `positions` failure beats it for `grid` and `window`; an item failure beats it for `resolve`, `offset`, `unphase`, `locate` and `coincidence`; `count` after the endpoint); **(d) the last supported bar and terminal window against 0.6:** on a timeline whose `L` is fractional, a no-op map gives the same `L`, both endpoints (`⌈L⌉` for `time`, `⌈L + 1/2⌉` for `nearest-frame`: accepted, one more refused with `bar-number` at `window.endFrameExclusive`), the same first-frame floor, bar 1,010,000 accepted and 1,010,001 refused for a coordinate, a located time and an offset target, all equal to the unchanged 0.6 answers; and a change at bar 1,010,000 moves `L` and both endpoints to the model's values.
- Run on the tree as it is: the recorded failing output (or compile failure) is the evidence.

### Step 4: the internal lookup (commit 3), no wire change

Introduce `TimelineMap` in `timeline.rs` (a list of segments, each a `Timeline`, its `BarLayout`, its start bar and exact start time, and the divisions available per span), with a one-segment map equal to today's timeline: `bar_start`, `segment_of_bar`, `spans_in_bar`, `locate` (binary search on start times), the measure `m` and its inverse for the five units. Move the readers to it, one file at a time, running the targeted checks after each: `range.rs`, `generator.rs` (availability per segment), `operations.rs`, `timing.rs` (`Context` holds the map; `first_after` and `last_before` cross segments), `window.rs` and `count.rs` (per-segment whole-bar counts, the at most two cut bars), `cycle.rs` and `coincidence.rs`. **Gate: every frozen record (0.1 to 0.6), the 0.6 baseline and the 95 contract-0.6 fixtures replay byte for byte, and the one-segment map tests of Step 3 are green, before Step 5.** A native p95 of the typical request is measured here against `main` (report only).

### Step 5: the contract (commit 4)

`version.rs` (`timeline_changes()`, `LATEST_VERSION` and `SUPPORTED_VERSIONS` gain 0.7); `limits.rs` (`CHANGES_PER_REQUEST` 256, `UNAVAILABLE_ENTRIES` 10,000, documented); `messages.rs` (`changes-per-request`, `unavailable-entries`, the `change-order` message); `request.rs` (`TimelineChange` and the `changes` field on the ten request types); `result.rs` (`firstBar` and `lastBar` on `UnavailableSpan`, skipped when absent; `periodBars` and `periodWholeNotes` on the coincidence result, skipped when absent); `decode.rs` and `encode.rs` (the shared decoder reads the identified version; the check order of 3.1); `recorded.rs` (the key ignores `changes`, pinned by a test). The mechanical edit of every request struct literal (`changes: Vec::new()`; the Step 2 list) lands here so the workspace builds; every existing test stays green.

### Step 6: the behaviour (the red tests turn green), by layer

1. `api.rs`: `validate_changes` builds the `TimelineMap` (the first failure wins, in the order of 3.1); `validate_coordinate`, `validate_points` and the other span checks read the bar's own span count; the typed API (`TypedChange`, `changes` on each typed request) and the one gate; `answer_*` pass the map.
2. `generator.rs`, `count.rs` and the per-operation result builders: availability and unavailable-span runs per segment, merged across equal segments and scoped to each operation's reported bars (proposal 3.7); `unavailable-entries` checked last before the result is returned, with no `field` and the precedence of 3.7.
3. `timing.rs`, `cycle.rs`, `coincidence.rs`, `window.rs`: the measure rule (3.4), the coincidence classes and `periodBars`/`periodWholeNotes` (3.6), the segment-wise window and count (3.5). `ItemFault::BeforeOrigin` stays reachable only for 0.3 to 0.5.
4. `bridge` and `cli`: tests and doc comments only. After each sub-step run the targeted tests; clippy and format stay clean.

### Step 7: documents of record (no behaviour): the migration note

`docs/api.md` gains the typed-API migration note (the one added field) for owner acceptance; nothing else in the docs yet.

### Step 8: the compatibility exceptions (driven by the Step 2 inventory)

Every six-version list and `"0.7"` probe is updated (an unsupported probe moves to `0.8`) and the five classes of proposal section 4 are closed **separately**, each against its own list and counts from Step 2:

- **L, supported-list changes.** Each recorded unsupported-version line is compared exactly (two substring replacements, each once, equal a literal text, and the live answer equals both); the live raw fixtures that carry the list are regenerated. As written only.
- **A, version-activation probes.** The live fixture is retargeted to `0.8` (asserted to differ only in that version string; the expected answer is the seven-version unsupported error; its manifest line changes). Separately the replay asserts that the **original bytes** (the literal, digest equal to the baseline's recorded request digest, which the unchanged 0.6 build answered with the unsupported error) now give the committed model-derived 0.7 result, compared exactly. The two assertions never share an expected value.
- **G, inherited operation-gating exceptions.** Carried forward by label from `replay_0_6.rs` (the 0.4 record's four, the 0.5 baseline's five) and extended by the scan with the 0.6 baseline's equivalents: replayed as written only; the constant is asserted equal to the scan's list.
- **P, inherited position-domain lines.** The 54 lines of 0.6's class: as written at their own versions (the same refusal), and rewritten to 0.7 against `fixtures/contract-0.6/e3-expected.tsv` with the version rewritten (no new bytes); asserted equal to that file's keys.
- **C, requests that carry `changes`.** The 30 baseline probes: **as written** the exact 0.6 `unknown-field` at `changes` as recorded; **rewritten to 0.7** each against its explicit expected response in `fixtures/contract-0.7/changes-probes-expected.tsv` (empty: the answer to the same request without `changes`; valid: its map result; malformed: its refusal with code, rule and field path).

### Step 9: the independent model and the 0.7 fixtures

`fixtures/derivation/model_0_7.py` and `generate_fixtures_0_7.py` derive about 105 files into `fixtures/contract-0.7/` (`grid/`, `ops/`, `raw/`), `changes-probes-expected.tsv` and `MANIFEST-0.7.sha256`, before the engine runs against them. **Gate first:** the model reproduces the 200 recorded 0.6 generated results of the baseline byte for byte, and then every number of proposal section 2. The set: the worked example (one file per row), joins (windows tiling under both rules, quantized `locate` across a join, a small grid across a join), pre-roll with a later change, a span count that differs per bar, every refusal of 3.1 (including 256 against 257 entries), **the unavailable-span scope for each emitting operation (including the two-point `resolve` at bars 2 and 100 and a window that touches part of a run)**, the unavailable-entry limit and its precedence cases, **the terminal pair for a no-op map and for a change at bar 1,010,000** (`⌈L⌉` accepted and one more refused, for `time` and `nearest-frame`; bar 1,010,000 and 1,010,001), the accumulated-remainder pair, `unit-mix`, a no-op map beside its no-map twin, a ratio tempo in a map, the class A original-probe result, and the 30 class C expected responses. Big claims are stored as `count` where possible. The bytes are measured after generation.

### Step 10: tests over the fixtures, replays, agreement

The 0.7 fixtures on the library (decoded and typed); `replay_0_7.rs` with the **two checks kept apart** and the five classes **reported in separate groups**: **(1) as written**, every frozen record (0.1 to 0.5 and the 0.6 baseline) replayed on the 0.7 build equal to its record except L and A, the 30 `changes` probes returning the exact 0.6 `unknown-field`; **(2) rewritten to 0.7**, every line that names its own version once equal to its record with the version changed, except G (as written only), P (against the 0.6 expected outcomes) and C (against `changes-probes-expected.tsv`); a typed-versus-decoded gate test for all ten operations at 0.6 and 0.7; the 821-request matrix at 0.7 (operation omitted and `grid`, no `changes`; and with `changes: []`, identical); a seeded map set checked against the model (a one-segment map equal to no `changes`; a no-op map equal on timing; `+n` then `−n`; `phase` and `unphase` inverse; `count` equal to the length of `window` below the cap); `agreement.rs` over `fixtures/contract-0.7` on the library, the real CLI, the bridge text entry and **the compiled bridge in Node**; `MATRIX_TEST_COUNT` raised to the `--list` count.

### Step 11: documents and schemas

`docs/wire-reference.md` (the 0.7 map model, the refusal table, the measures, the unavailable-span runs, `coincidence` classes, the accumulated-remainder limit, the version negotiation), `docs/api.md`, `README.md`, `fixtures/compat/README.md` and `fixtures/derivation/README.md`, new `docs/schema/request-0.7.schema.json` and `outcome-0.7.schema.json` (as at 0.6, no validator checks them; the limitation is carried), and `docs/checkpoints/b4-u3-u4-tempo-meter-maps-0-7.md` (short: what changed, the exception inventory result, the baseline and fixture sizes and the data-cap total, the red-then-green record, the results, the measurements apart, the unverified list).

### Step 12: the final candidate, verified once

Commit; then, once, under the wrapper and `caffeinate`: `bash scripts/check.sh` and `bash scripts/check-recorded.sh` (the contract's lookup code changed), attributed to the **exact tested SHA**; the advisory review. Measurements, reported and never gates and each with its commit: native p95 for the same no-change request on `main` and on the candidate; a `count` and a `window` at the far end of a 256-change map against the same near bar 1 (no walk from bar 1); Node and compiled-Wasm timing. **Reuse:** the results are reused at every later gate while the tested files are identical (`git diff <tested SHA> HEAD` is empty outside approved documents and intent records, and a squash is checked the same way). If code, fixtures or scripts change after these runs, only the checks the diff affects are rerun and the new SHA's evidence replaces the old.

### Step 13: commits and records

Local commits in this order: (1) baseline freeze, (2) red tests, (3) the lookup, (4) the contract, (5) the behaviour, (6) the exceptions and the migration note, (7) models and fixtures, (8) replays, agreement and matrix, (9) documents and schemas, (10) the checkpoint. `code-summary.md` and `traceability.json` are written in this folder. **No squash merge and no push.**

### Step 14: revision R1 after the Code Generation review (owner request, 2026-12-09)

Tests and documents only; no behaviour, fixture, script or crate-version change; the request struct policy and the accepted Rust migration are unchanged. (1) A runtime-generated regression in `crates/timetravel-engine/tests/maps.rs` for the advisory review's one-decimal tempo map (4/4, 48 kHz, one bar per segment, tempo of bar k = (1000 + k)/10): one nearby case that answers exactly and one that returns `unrepresentable-value` at the expected point, with expectations derived independently in Python (`remainder-threshold.py` in this folder) and no committed fixture bytes; plus a map that cycles two tempos through all 256 changes and stays representable. (2) The wire reference and the proposal state that 256 changes is an input limit and that the observed refusal point depends on the tempo sequence. (3) The checkpoint accounts for the 1,409 not-rewritten lines by family, saying which another test or the original-version replay covers and which have no 0.7 rewrite comparison, and keeps the reviewer's high-cost CLI measurement apart from the benign Node/Wasm benchmark. Only the targeted test and the checks the diff affects run; the full `check.sh` and `check-recorded.sh` results on `f0762fa` carry forward with their attribution, because only tests and documents change.

## Open points the plan states rather than decides

- **The exact counts** of the five exception classes (L, A, G, P, C), probes and fixture files: fixed by the Step 2 inventory and the Step 9 generation, reported at the checkpoint.
- **Browser evidence.** The viewer is unchanged (decimal 0.1 requests); no browser claim beyond the existing recorded-mode check. Safari, Firefox, screen readers, non-headless windows and the 164-frame walkthrough stay unverified.
- **The schemas** are checked by no committed test (carried from 0.6).

## Assumptions

- `periodBars` and `periodWholeNotes` (Step 5, `result.rs`): the owner asked for `coincidence` when durations vary; reporting the period in the cycles' own unit needs a member for it. The developer's call; the alternative is to refuse `bars` and `whole-notes` cycles with changes (proposal section 8).
- `unavailable-entries` (Step 5, `limits.rs`): a result-size guard for the unavailable-span list over many segments (up to about 526,000 entries); 10,000 is the developer's figure, and its error carries no `field` (a computed bound, like `positions`) and is the last refusal before the result. The owner may set another figure.
- Python 3 with the standard library is available for the derivation scripts, which are not run by any check.
- `Num` is exact at any size, so a map is a change of `Context`, the readers and the types, not of the arithmetic.
- `check.sh` keeps its run time near the last runs (22 min 18 s at 0.6, against the 5-minute aim, missed and not examined); this work's own cost is stated apart.

## Risks and how they are held

| Risk | Hold |
|---|---|
| The lookup refactor changes an existing answer or slows the common path | Step 4 is its own commit, gated on the five frozen records, the 0.6 baseline and the 95 fixtures byte for byte; the one-segment map tests; a native p95 before and after |
| A frozen file or hash changes | the hash tests; `git diff --stat bc36cfe -- fixtures/compat` after every step |
| The typed and decoded paths diverge | one gate; a test of all ten operations at 0.6 and 0.7 on both paths |
| An exception is skipped instead of compared | the five classes inventoried apart (L, A, G, P, C), each with an explicit expected response; the literal text and the two-replacement check for L; the Step 2 scan asserts every other line equals its record when rewritten |
| A `changes` probe replays only as the 0.6 error and its 0.7 meaning goes unchecked | the two checks kept apart; class C has an explicit 0.7 expected response for each of the 30 probes |
| A no-op map silently differs from no map | the 3.8 split asserted field by field: timing equal, the three metadata families against explicit forms, nothing else allowed to differ |
| The terminal window or last bar drifts from 0.6 | the endpoint and bar-1,010,000 tests on a fractional `L` against the unchanged 0.6 answers, and the change-at-1,010,000 fixture |
| The measure rule is wrong at a join | the worked example, the seeded round-trip properties (`+n` then `−n`, `phase`/`unphase`, `locate`/`resolve`), the model derived first |
| A window or count walks from bar 1 | the segment-visit counter test and the far-end measurement |
| Accumulated remainders pass the bound | exact `Num` sums; an output above 2^127 − 1 refused, never approximated; the committed fixture pair |
| The cap is exceeded | measured in Steps 1 and 9; the stop rule; the 0.6 overshoot priced in |
| About 100 literal edits hide a mistake | the compiler plus the Step 2 list; the existing tests stay green after Step 5 |
| The long run hangs or the Mac sleeps | the wrapper and `caffeinate`; results attributed to commits |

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
