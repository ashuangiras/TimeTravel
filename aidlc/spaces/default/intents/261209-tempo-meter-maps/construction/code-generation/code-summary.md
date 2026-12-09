# Code summary: B4 (U3, U4), tempo and meter maps in contract 0.7

## What changed

Contract 0.7 adds one optional request member, `changes`: a list of at most 256 complete definitions (`at.bar`, `tempo`, `meter`, `beatGrouping`), each in force from the start of a bar of 2 or more until the next entry. The request's own definition is segment 1 and covers every pre-roll bar and bar 1 (bar 1 stays at frame 0). Time is exact across a join. Musical durations (`whole-notes`, `bars`, `spans`) move through the map in their own measure; `frames` and `seconds` are elapsed time. `offset`, `phase`, `unphase` and `coincidence` follow that rule; `window` and `count` work per segment and never walk from bar 1. `unavailableSpans` gains `firstBar`/`lastBar` runs, scoped to the bars each operation reports, when a request has changes, with a 10,000-entry cap. A request without `changes` (or with `changes: []`) gets its 0.6 answer. The lookup is an internal `TimelineMap`, built first and proven unchanged.

## Files created or modified

| Area | Change |
|------|--------|
| `crates/timetravel-engine/src/timeline.rs` | `TimelineMap` and `Segment`: bar starts, `locate` (binary search), spans per bar, the five measures and their inverses, per-segment access |
| `crates/timetravel-engine/src/{range,generator,operations,timing,window,count,cycle,coincidence}.rs` | every reader moved onto the map (correct for many segments); `window`/`count` per segment; `offset`/`phase`/`unphase` through the measure; coincidence classes |
| `crates/timetravel-engine/src/runs.rs` (new) | `unavailableSpans` runs per reported bar, merged arithmetically, counted to the cap |
| `crates/timetravel-engine/src/api.rs` | `changes` validation (decoded and typed, one gate), map building, span ranges per bar, `TypedChange` and `changes` on every typed request, coincidence period members, the cap |
| `crates/timetravel-contract/src/{version,limits,messages,request,result,decode,error,lib}.rs`, `decode/changes.rs` (new) | `timeline_changes()`, seven versions, `changes-per-request` and `unavailable-entries`, `change-order`, `TimelineChange`, `changes` on the ten request types, `firstBar`/`lastBar`, `periodBars`/`periodWholeNotes`, the `changes` decoder |
| about 63 struct-literal sites | `changes: Vec::new()` (engine and contract tests, CLI support code, viewer-core settings, measure crate, the quick-start example) |
| `crates/timetravel-engine/tests/compat_0_7.rs`, `maps.rs`, `maps_typed.rs`, `maps_scope.rs`, `maps_properties.rs`, `timeline_map.rs`, `replay_0_7.rs`; contract `changes.rs`, `changes_gate.rs` | the frozen 0.6 baseline (commit 1) and its class L/A handling; the red tests and their green state; the two-check replay with five classes; seeded map properties |
| `crates/timetravel-engine/tests/compat_0_2` to `compat_0_6.rs`, `fixtures.rs`, `crates/timetravel-contract/tests/*`, `crates/timetravel-cli/tests/{agreement,matrix}.rs`, the bridge test | the seven-version lists and the 0.7-named probes (classes L and A); the 0.7 fixtures on four surfaces; four matrix variants |
| `fixtures/contract-0.7/` | 106 files (8 grid, 59 ops, 41 raw; two of the grid files are the class A result files) and `changes-probes-expected.tsv` (30 rows) |
| `fixtures/compat/` | the frozen 0.6 baseline (commit 1): `outcomes-0-6.tsv` and `generated-0-6.jsonl`, 137,055 bytes; nothing else touched except the README text |
| `fixtures/derivation/` | `model_0_7.py`, `generate_fixtures_0_7.py`, `probe_results_0_7.py`, `MANIFEST-0.7.sha256`; the 0.1 to 0.6 generators and manifests for the seven-version list and the retargeted probes |
| `fixtures/raw/version-99-0.json`, `unsupported-version-0-9.json`, `fixtures/contract-0.5/raw/tempo-ratio-at-0-6.json`, `fixtures/contract-0.6/raw/version-0-7-is-unsupported.json` | the only four live fixtures that changed (class L twice, class A twice) |
| `scripts/check.sh` | cap 3,000,000, the baseline and the probe-expectation files registered, `MATRIX_TEST_COUNT` 23 to 27 |
| `docs/` | `wire-reference.md`, `api.md` (with the typed-API migration note), `request-0.7.schema.json`, `outcome-0.7.schema.json`, `docs/checkpoints/b4-u3-u4-tempo-meter-maps-0-7.md`, `README.md`, the compat and derivation READMEs |

Commits on `b4-u3-u4-tempo-meter-maps-0-7` (from `main` at `bc36cfe`): `1aeb55b` baseline freeze (first commit, no source change), `1c845be` red tests, `4f35490` the lookup, `096d675` the contract layer, `99539e0` and `6ef26e5` the behaviour, `0a92a14` exceptions L and A, `c33d078` model and fixtures, `9bf2c16` tests over fixtures, replays and agreement, `f0762fa` documents and schemas (the tested candidate).

## Plan deviations (stated, not hidden)

* The engine crate has no `serde_json` dependency (it would change `Cargo.lock`), so the red-test file `maps.rs` carries a small JSON reader.
* The proposal's "visit counter" for a far-end window is not built: "no walk from bar 1" is shown by exact far-end answers (the model derives them) and a 20 s hang guard in the test, and by the far-versus-near measurement.
* Two hand-derived expected values in the red tests were wrong and were corrected after an independent Python check (the 16-segment remainder test: bar 17 is frame 8,011,573, not 7,839,633).
* Step 8's inventory found the plan's G class overlaps L and A in five lines; the inventory lists both counts (G 14 as worded, 9 apart from L and A).
* A scripted edit of a few source files was made by sub-agents outside the file-edit tools (mechanical renames and replacements); the results were checked by the tests and the compiler.

## Gaps the advisory review asked to state here

* **The remainder limit reaches further than the plan said** (review Major): refusals at about 30 distinct integer tempos or 18 distinct one-decimal tempos on a one-bar-per-segment map; see the addendum to `contract-proposal.md` and the wire reference. It is the accepted exact refusal, and it is now measured and documented, not pinned by a fixture.
* **The two 0.7 schemas are checked by no committed test.** Only the one-off script `check-schemas-0-7.py` ran (as for 0.6).
* **No browser evidence for 0.7.** `check-recorded.sh` ran its browser step on the unchanged viewer (decimal 0.1 requests) in headless Chrome; the Node/Wasm timings are not browser runs; Safari, Firefox, screen readers, non-headless windows and the 164-frame walkthrough stay unverified.
* **`check.sh` took 30 min 02 s against the five-minute aim** (22 min 18 s at 0.6); the cause is not examined. A first look: step 4 11 min 42 s, step 4b 6 min 29 s, step 5 4 min 58 s; the new matrix variants and the 400-case property tests add to it.
* **Replay and fixture tests stop at the first mismatch** (they use `assert`), so a failure shows one line; the full sets pass.
* **A sixth replay bucket.** The rewritten-version check leaves 1,409 of the 3,451 recorded lines outside the rewrite (the raw gating cases, inverse pairs, matrix and viewer lines of the 0.1 to 0.3 records, and 41 `0-2/` lines); every one of them is checked as written by the compat tests, and the 821 matrix requests by the four 0.7 matrix variants. Family by family (checkpoint, Revision R1): 1,235 are covered at 0.7 by another test (821 matrix lines by the matrix variants and 414 repeated `0-2/gen` and `0-2/op` lines by the 0.2 rewrite); 174 have no 0.7 rewrite comparison and are covered only by original-version replay (133 distinct cases: raw 61, `inverse` 23, `inverse-locate` 46, `viewer` 2, oversized request 1; 41 of the 174 are the 0.2 `inverse` and `raw` lines listed again in the 0.3 record).
* **Window ordering.** For a request without `changes` the span-touch step of `window`/`count` now runs after the `positions` check; it cannot fail on a legal request, so no recorded answer can differ. One branch of `touched_unavailable` is unreachable (dead code in a covered crate).
* **Arithmetic moved from `ExactFraction` to `Num`** in the readers: a 0.6 request whose intermediate once exceeded 2^127 − 1 while its output fits would now succeed; no recorded request does, and no test builds that shape.
* **Unknown members inside `changes[i]`** are judged after top-level shape faults (the decoder's shape step), unlike `tempo.x`; the proposal does not fix that position.
* **The decoder and the engine each hold the written-form checks of an entry**; they agree today, but nothing but the tests ties them together.
* **Fuzzing** (`no_panic.rs`) has no base request with `changes`; the review's own stress runs found no panic or hang.
* **Cost of a high-entropy map**: a 256-entry map of distinct 12-digit ratio tempos costs about 0.41 s on the release CLI (one-decimal tempos 0.05 to 0.15 s); the 2.4 ms figure is for four repeating tempos.
* **Typed-API break**: the workspace version is unchanged and the request structs are not `#[non_exhaustive]`, so a later added field breaks callers again.

## Revision R1

Three run-time tests were added to `crates/timetravel-engine/tests/maps.rs` (one-decimal distinct tempos: bar 18 exact, bar 19 `unrepresentable-value` at `points[18]`; 256 alternating-tempo changes: bar 257 exact). Expected values come from `remainder-threshold.py` (Python fractions). No fixture bytes, no source change. The wire reference, the proposal addendum and the checkpoint state that 256 is an input limit and the refusal point depends on the tempo sequence; the checkpoint accounts for the 1,409 lines by family and keeps the reviewer's 0.41 s high-cost CLI measurement apart from the Node/Wasm benchmark.
