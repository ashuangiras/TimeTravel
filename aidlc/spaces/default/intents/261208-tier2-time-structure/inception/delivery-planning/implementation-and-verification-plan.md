# Implementation and verification plan: U0 (freeze the 0.4 baseline) then U1 (exact rational tempo, contract 0.5)

Design-only. This is the single implementation and verification plan for the Tier 2 first increment the owner selected at Gate 4 and whose contract the owner approved at Gate 5. **Nothing in this plan has been done.** No production code, test or fixture changes in this intent; the plan is what a later implementation intent would carry out, one approval at a time.

A **Bolt** is one build pass over a piece of the work that ends in something that runs and is verified; this plan has two. The detail of each Bolt (Definition of Done, what it proves, the expected demo) is in `bolt-plan.md`; the ordering reasons are in `risk-and-sequencing-rationale.md`.

Sources: `inception/contract-design/contract-summary.md` (the approved contract; §n below means a section of it), `inception/units-generation/*`, `inception/domain-design/*`, `inception/requirements-analysis/requirements.md` (FR6.1 to FR6.6, NFR2 to NFR4), and the code and data at `448c679` (a reference is `path:line` at that commit). The shipped baseline is `448c679`; local `main` is `90030ec`, a docs-only commit on top that changes none of the four recorded `src` trees and is **not pushed**.

## 1. What is approved, and what this plan must not change

Approved at Gate 5 (the contract, not the build): contract **0.5**; `p/q` inside `tempo.value`; leading zeros accepted and counted as written; numerator at most **12** digits, denominator at most **7**; the wider ratio range (1/9,999,999 to 999,999,999,999 counted notes a minute); the decimal path unchanged; one version gate (`ContractVersion::tempo_forms`, read in `validate_timeline`) for decoded and typed requests; the recorded-lookup key unchanged, with the tempo text as written.

Open and untouched: pre-roll and negative positions, rounding of negative values, tempo and meter maps, the exact crate, viewer adoption. The Tier 1 closeout is intact.

## 2. Order of work

```
B1  U0: capture and freeze the 0.4 baseline        (no source edit; commit, checkpoint, owner approval, squash merge)
B2  U1: contract 0.5, exact rational tempo         (red tests first; then the behaviour; then the exceptions, fixtures, replays, docs; checkpoint)
```

Each Bolt stops at its own checkpoint for the owner. **Squash merge and push are separate approvals**, as are the Build and Test approval and the clean-delivery verification on the exact squash commit (it must report `Full run: yes`). B2 starts only after B1 is merged: the capture guard needs a tree whose four recorded `src` folders are unchanged, and B2 is the first thing that changes them.

**The verification command** for the implementation is the project's already registered local check, `bash scripts/check.sh`, kept unchanged in invocation (project rules; `scripts/check-recorded.sh` also runs for B2 because the contract crate changes). It is not recorded in this intent, which skips Construction.

## 3. B1 (U0): freeze the 0.4 baseline

Taken from the **unchanged `448c679` source tree before any edit**. The pinned commit stays available if a clean checkout is needed. The four recorded `src` tree hashes at `448c679` (identical at `90030ec`): contract `fb0b750d2ca06b35d3100134935852b22f5cfea5`, engine `76779853e4f3e418f641bdf013d4a798b26dce0b`, CLI `6ef5222ee09d57f139503eb310378f8758b3e953`, bridge `575154530edd8956600a57ee3e50284e16b06803`.

| Step | What | Check |
|---|---|---|
| 0.1 | On a branch cut from `main`, confirm `git diff --quiet HEAD -- crates` and the four tree hashes above | the capture guard's own condition |
| 0.2 | Add the capture and replay test file `crates/timetravel-engine/tests/compat_0_5.rs` (the 0.5 release's counterpart of `compat_0_4.rs`), with `capture_outcomes_0_4` as an ignored test. It is a new file outside the four `src` trees, so the guard tolerates it, and it is **not edited afterwards** | `cargo test` compiles it |
| 0.3 | Run the capture once, in release mode, under a time limit, with the machine awake (`caffeinate -d -i -m -u -t <seconds>`; power plugged in): `cargo test --release -p timetravel-engine --locked --test compat_0_5 -- --ignored --exact capture_outcomes_0_4`. It calls only the 0.4 build's `answer_any_encoded` and `encode_answer_outcome`, refuses to overwrite, and writes `fixtures/compat/outcomes-0-4.tsv` and `generated-0-4.jsonl` | the capture refuses on any other tree; a second run would refuse |
| 0.4 | Record the SHA-256 of both files in the test's constants, and add them to `TEST_DATA_REQUIRED` in `scripts/check.sh` | the frozen-hash test |
| 0.5 | **Measure before committing.** Measure the written files (size in bytes, case count), still uncommitted. **Reserve room for the upper estimate of B2's fixture data (105,000 bytes) before committing the frozen files and their hashes**: the cap stays **2,000,000**, so with 1,625,629 bytes used today the measured 0.4 record must be at most **269,371 bytes** (2,000,000 − 1,625,629 − 105,000). If the 400-case record fits with that reserve, commit it. If it does not, delete the uncommitted files, change the generated-request count in the (still uncommitted) capture test from 400 to **200, split evenly across all five new 0.4 operations (40 each, seeded)**, capture again on the same unchanged tree and measure again. If the 200-case record still does not fit with the reserve, **stop and bring the measured totals to the owner before anything changes the cap**. Nothing is committed, hashed or recorded in `TEST_DATA_REQUIRED` until a record fits | measured, not estimated; the rule is a number |
| 0.6 | Replay the 0.1, 0.2, 0.3 and new 0.4 records against the unchanged 0.4 build (the replays that exist today, plus the 0.4 record) | green on the unchanged tree |
| 0.7 | Commit the record and the test as the **first commit**, then the checkpoint summary in `docs/checkpoints/` | `scripts/check.sh`; squash merge only on approval |

**What the 0.4 record holds** (the recipe of the 0.3 record): the 73 operation fixtures 0.4 added (31 `window`, 13 `count`, 12 `phase`, 6 `unphase`, 11 `coincidence`), the 38 raw cases it added, `raw/version-99-0` in its 0.4 form (four versions listed), and 400 seeded generated requests of the five new operations (texts in `generated-0-4.jsonl`). Each response is kept as its byte length and SHA-256, and an error as its full text. **It does not re-answer the 0.3 record's list.** The 0.4 build already matched every line of the 0.1, 0.2 and 0.3 records (`compat_0_4.rs`), so by transitivity a 0.5 build that matches those records and the new 0.4 record matches the 0.4 build on every request the project knows. Re-answering the 0.3 list would add 110,815 bytes and no evidence; it is listed as an option in §8.

## 4. B2 (U1): contract 0.5, exact rational tempo

The team's practice is test-first for the engine and the contract (**Methodology: custom**, ordering from `team.md`), and the earlier red-first evidence gap is not repeated: the failing run is recorded.

| Step | What | Evidence |
|---|---|---|
| 1.1 | **Red tests first**, one commit: the version list and the new probe (`0.6`), the ratio grammar and every error path of §4 of the contract on the decoded and typed paths, the gate at `0.1` to `0.4`, the decimal-equivalence property, the bound fixtures | the failing output of the run, recorded in the checkpoint |
| 1.2 | **The behaviour**: `SUPPORTED_VERSIONS` (array length 5) and `LATEST_VERSION`; `ContractVersion::operations()` maps `0.5` to all ten operations; `ContractVersion::tempo_forms`; two limit constants and two `Limits` fields; `Rule` and `LimitName` variants and the `TimelineError` mapping; the `ContractError` constructors and their messages; `parse_tempo` gains the ratio branch, reached only when the gate allows it and the text contains a slash; `validate_timeline` receives the request's version (ten call sites); the doc comment of `TypedTempo.value` | the red tests turn green |
| 1.3 | **The exceptions** of §7, in test code, derivation files, live raw fixtures and documents, with the frozen files untouched | the inventory of §7 is empty after the change |
| 1.4 | **The independent model** gains the ratio grammar: `crates/timetravel-engine/tests/reference_model.rs`, `crates/timetravel-cli/tests/support/model_0_4.rs`, and the Python derivation (`fixtures/derivation/model.py`, `generate_fixtures.py`, `check_model.py`), so expected values are derived independently of the engine's parser | model and engine agree on every new case |
| 1.5 | **Fixtures** (contract §8): the ratio success set, the ratio error set, the decimal errors at 0.5, the error-order case, the bound fixtures from §5, the lookup cases, the matrix additions | derived by the model, then compared with the engine |
| 1.6 | **Replays and agreement**: `compat_0_5.rs` replays every frozen record at 0.5 (version field rewritten) and at its own version; `MATRIX_TEST_COUNT` rises from 17 to 19 (two matrix replays under 0.5, by the pattern of the two under 0.4; the count is fixed when the tests exist); the Rust, real-CLI and compiled-WebAssembly agreement check covers the new cases | green on all three surfaces |
| 1.7 | **Documents**: `docs/wire-reference.md` (Tempo text, limits, errors), `docs/api.md`, `README.md`, new `docs/schema/request-0.5.schema.json` and `outcome-0.5.schema.json`, `fixtures/derivation/MESSAGES.md` and `README.md`, `MANIFEST.sha256` | link and manifest checks |
| 1.8 | `bash scripts/check.sh`, `bash scripts/check-recorded.sh`, then the checkpoint summary in `docs/checkpoints/` | results attributed to the commit they ran on |

**Not touched:** `Tempo`, `TypedTempo`, any request or result struct, the decoder's tempo handling, the recorded-lookup key and `recorded.rs`, the viewer. **Typed API:** the same gate by the same field (`TypedGridRequest.version`), exercised by the same cases through `answer_typed` and the other typed entry points.

## 5. The exact-output bound for the grid, conservatively

**Purpose.** Show that no legal grid request under the approved limits can make a *required reduced output component* exceed 2^127 − 1. The bound below is **derived**, not searched; the corner search of the design (§6 of the contract) is **fixture evidence** that the derivation is not violated.

**Parameters and their legal maxima** (written limits unless noted):

| Symbol | Meaning | Maximum |
|---|---|---|
| p, q | the ratio's numerator and denominator (a decimal tempo is p/q with q a power of ten) | p < 10^12, q < 10^7 |
| s | sample rate | 1,000,000 |
| j | a division, so a coordinate fraction t/j | 1,000,000 |
| N, d | meter numerator and denominator | 32, 32 |
| g | a beat-span entry, at most N | 32 |
| b | a bar number; a grid range ends at the start of bar 1,010,000 | 1,010,000 |
| k, dot | the counted note is a 2^-k note, dotted or not (k at most 5) | 1/f = 2^(k+dot) / 3^dot, so the numerator is at most 64 |

**Derivation.** A counted note lasts 60·q/p seconds. A whole note is 1/f counted notes, so its length in frames is W = u / (p·3^dot) with the integer u = 60·q·s·2^(k+dot), and u ≤ 60·(10^7−1)·10^6·64 = **3.84 × 10^16**. A span of g beats is g·W/d frames. Let c = 3^dot · d · p, so c ≤ 3·32·(10^12−1) = **9.6 × 10^13**, and every boundary or tick time is a multiple of u/c: a bar boundary is M·u/c with M an integer at most b·N = **3.232 × 10^7**, and a subdivision tick at t/j of a span is V = (M_i·j + t·g)·u / (c·j) with M_i·j + t·g at most M·j.

| Required output component | Conservative bound | Headroom against 2^127 − 1 (1.7014 × 10^38) |
|---|---|---|
| frame address (the floor of any bar, span or tick time; also `frames`, `nearestFrame`, the range's frame fields) | at most M·u = 1.241 × 10^24 | × 1.37 × 10^14 |
| remainder (numerator below denominator) of a bar, span or tick time | denominator at most c·j = 9.6 × 10^19 | × 1.77 × 10^18 |
| `elapsedSeconds` of a tick (V/s) | numerator at most M·j·u/s = 1.241 × 10^24; denominator at most c·j = 9.6 × 10^19 | × 1.37 × 10^14 and × 1.77 × 10^18 |
| `framesPerStep` of an unavailable span | numerator at most N·u = 1.229 × 10^18; denominator at most c·j = 9.6 × 10^19 | × 1.39 × 10^20 and × 1.77 × 10^18 |
| coordinate fraction of a subdivision tick | at most 10^6 | × 1.7 × 10^32 |
| bar and span boundary fractions | numerator at most 1.241 × 10^24, denominator at most 9.6 × 10^13 | × 1.37 × 10^14 |
| **the time as one unreduced fraction** (not an output; shown as the worst product) | numerator at most M·j·u = 1.241 × 10^30 | × 1.37 × 10^8 |

Every bound ignores reduction (a reduced component is never larger), assumes every maximum at once (they cannot all hold at once) and counts every divisor and the dotted-note factor as large as possible. **The conclusion: no required reduced output component of a legal grid request can reach 2^127 − 1, with at least eight orders of magnitude of headroom for every output and about fourteen for the frame addresses.** The decimal tempo is the case q = 10^k with k at most 6 and p at most 10^12, inside these maxima, so the existing guarantee is a special case.

**Where the derivation could be wrong**, and what stops that: a missed output component (the plan's check lists every field of `GridResult` and fails if one is not covered), an arithmetic slip (the constants are recomputed by the independent model), and the cases where simultaneous maxima are not independent (this only loosens the bound).

**The corner search is fixture evidence, not the proof.** The design's exact-fraction search over corner requests (`ratio_bounds.py`, kept in the session files, outside the repository) found a largest reduced component of **6.2054 × 10^23** at the proposed limits, which is the frame address at the end of the last bar at tempo 1/9,999,991, a counted thirty-second note, meter 32/1, sample rate 1,000,000 and bar 1,010,000. It sits a factor of 2.0 under the conservative frame bound above (6.2054 × 10^23 against 1.241 × 10^24), as it must.

**The search's parameters are not all legal emitted grids**, so they are not fixtures as they stand. It also used divisions of 1,000,000, 999,983 and 524,288: on a grid a division of 1,000,000 yields about 10^6 positions per span, over the 200,000-position limit, and a division whose step is under one frame in a span is **unavailable and emits no tick** (`generator.rs:454`, `split_by_availability`). The maximum frame address depends on the bar boundary and not on the division, so the fixtures below use small or verified divisions.

**Fixtures chosen, with availability and emission checked.** LD-1 and LD-2 are **planned B2 fixtures** (to be committed in B2, as `p/q` requests at contract 0.5); LD-3 is a **planned B2 runtime comparison**. None of the three exists yet as a file. What was done during design is a **decimal CLI spot check** and nothing more: each request was run once on the real engine of the unchanged tree (the release CLI built from `90030ec`, whose `src` trees equal `448c679`; contract 0.4, tempo written as the equivalent decimal `p/10^6`, because the 0.5 grammar does not exist yet) and compared in a throwaway script with an independent exact-fraction model. Those spot checks show the chosen divisions are available or unavailable as intended, that the grid emits the intended ticks, and that engine and model agree on the 0.4 build. **They are not 0.5 verification.** The 0.5 verification happens in B2: each fixture becomes a `p/q` request, is derived by the independent model, and must give the same answer as its decimal equivalent by the decimal-equivalence property, on the library, the real CLI and (where stated) the compiled WebAssembly bridge. The spot-check scripts are not part of the repository.

| Fixture | Request (0.4 form, decimal-equivalent) | Decimal CLI spot check on the unchanged 0.4 build (design time, not 0.5 verification) |
|---|---|---|
| **LD-1, planned B2 fixture (committed in B2):** a tick with a large denominator, **emitted** | tempo `999999.999989` (p = 999,999,999,989, prime), counted thirty-second note dotted, meter 31/32, `beatGrouping` [31], sample rate 1,000,000, bar 1, one bar, division **13** | the span is 1,240,000,000,000,000 / 999,999,999,989 ≈ 1,240.00000001 frames, so a step of 13 is available; the grid emits **13 positions** (4,295 bytes, small enough to commit); all 13 times, remainders and `elapsedSeconds` equal the model; the largest reduced denominator is **12,999,999,999,857** (about 1.3 × 10^13) |
| **LD-2, planned B2 fixture (committed in B2):** the extreme of the unavailable-span field, **not emitted** | the same, division **999,983** | the step is 1,240,000,000,000,000 / 999,982,999,989,000,187 frames, under one frame: the division is **unavailable**, the grid emits **0 positions** and reports the unavailable span with exactly that `framesPerStep` (its denominator, 999,982,999,989,000,187, is the largest of any output and still 10^20 below the bound). **This is the case the earlier description of "division 999,983 with p near 10^12" got wrong: it never emits a tick** |
| **LD-3, planned B2 runtime comparison (not committed):** the largest division that is available **and** emitted | tempo `6199.999999` (p = 6,199,999,999), counted thirty-second note dotted, meter 31/32, `beatGrouping` [31], sample rate 1,000,000, bar 1, one bar, division **199,999** | the span is about 200,000.00003 frames, so the step is 1.000005 frames and the division is available; the grid emits **all 199,999 positions** (just under the 200,000 limit; a 64.7 MB response), every one equal to the model; the largest component is 1.24 × 10^15. It runs as a runtime comparison with the independent model, like the existing 24,000 and 24,001 case, on the library and the CLI; the compiled WebAssembly bridge is not asked to run it (199,999 positions need about 250 MiB there), and the existing 24,000/24,001 pattern decides which surfaces run a smaller division |
| the winning frame-address corner, **small division** | the corner of the search written as ratios: tempo `1/9999991` (and `1/9999999`), counted thirty-second note, meter 32/1, `beatGrouping` [32], sample rate 1,000,000, start bar 1,000,000, one bar, division 7; and a `resolve` request at bar 1,010,000 (the exact corner) | the bar boundary and the `resolve` frame are the largest frame addresses a legal request reaches, from the independent model; a grid cannot start later than bar 1,000,000, so the grid fixture is within about 1 percent of the corner and the `resolve` request reaches it |
| `1/9999999` and `999999999999/1` as ratio tempos | slowest and fastest legal tempos | one grid and one non-grid operation each; at the fast end most divisions are unavailable and the fixture says which |
| the decimal extremes written as ratios (`1/1000000`, `999999999999/1000000`) | equality with the decimal results | byte-identical results |

**What the verification shows about the bound.** The reduced values reached by real emitted ticks (1.3 × 10^13 and 1.24 × 10^15) and by the unavailable-span field (9.99983 × 10^17) are all **far below the conservative bound** (9.6 × 10^19 for denominators) because factors of 2, 3, 31 and the sample rate cancel in reduction. The bound is a ceiling, not a prediction; the fixtures show the engine stays below it.

If the model's value at any corner ever exceeded the derived bound, the derivation (not the fixture) would be wrong and the plan stops.

## 6. When a non-grid operation can return `unrepresentable-value`, separately

The grid's guarantee in §5 holds because a grid request carries **no exact component of its own**: every output is built from the limited fields. Nine other operations (`resolve`, `reexpress`, `locate`, `offset`, `window`, `count`, `phase`, `unphase`, `coincidence`) accept exact numbers the caller writes, and the rule for them is unchanged by this contract:

- **Written bound.** An exact integer component as written above 2^127 − 1 is `unrepresentable-value` at its own path (for example `points[0].fraction.denominator`; the fixture `resolve-input-component-above-bound`). Independent of the tempo.
- **Reduced-output bound.** A required output component above 2^127 − 1 after reduction is `unrepresentable-value` naming the item (`rule: exact-value-bound`, limit `exact-integer-magnitude`); a wide intermediate alone never refuses. Existing fixtures pin one case each: `resolve-output-beyond-bound` (elapsed seconds need a 53-digit numerator), `locate-output-beyond-bound`, `offset-target-beyond-bound`, `coincidence-period-beyond-bound`, `phase-cycle-index-beyond-bound`.

| Operation | What can reach the bound | What this plan claims about a ratio tempo |
|---|---|---|
| `resolve`, `reexpress`, `locate`, `offset` | a caller fraction, frame, seconds or duration multiplied by the tempo-derived conversion; the output's frame, remainder, seconds or coordinate fraction | **no general factor is claimed.** A ratio tempo widens the range of the tempo-derived conversion in both directions, so the set of caller inputs whose reduced output exceeds the bound differs from the decimal set; **how it differs is not derived here, operation by operation.** B2 derives the threshold for each operation with the independent model and pins a pair of fixtures per operation: the largest request that succeeds and the smallest that returns `unrepresentable-value`, at a ratio tempo |
| `phase`, `unphase`, `coincidence` | cycle lengths and indices, the least common multiple and gcd of rational lengths (a period can be about 10^40 from two ordinary 10^20 lengths) | the same: no factor is claimed; the model derives the threshold and a pair of fixtures per operation pins it |
| `window`, `count` | the caller's frame bounds, written as integers up to 2^127 − 1 | derived from §5: every position a window returns is a position of the timeline (bar at most 1,010,000), so its time, remainder and `elapsedSeconds` components are the grid's components of §5 and stay far below the bound; the window's `frameCount` is the difference of two written integers and fits; a count is a tick count bounded by the positions the window holds. The only `unrepresentable-value` for these two is a frame bound written above 2^127 − 1 (the written bound) |

**Not claimed:** that these operations cannot return `unrepresentable-value`, or any general factor by which a ratio tempo moves their thresholds. They can return it, deterministically, for requests whose components are large enough, under the two unchanged rules above. The U1 fixtures pin, per operation (not per family), the largest request that succeeds and the smallest that is refused at a ratio tempo, derived by the independent model, so the thresholds are measured and not assumed.

## 7. The compatibility exceptions, inventoried after the baseline is captured

The frozen files are **never edited**. The exceptions are found **in the data by code**, as in the 0.4 release (`compat_0_4.rs`), never listed by hand, and each must equal its committed new answer. Two kinds differ.

### 7a. Messages that gain `0.5` (an answer that lists the supported versions)

A request with a well-formed but unsupported version (`99.0`, `0.9`, `1.0`) gets `unsupported-version`, a message ending `Supported versions: 0.1, 0.2, 0.3, 0.4.` and `"supportedVersions":["0.1","0.2","0.3","0.4"]`; after 0.5 the list gains `0.5` and the message grows by `, 0.5` (5 bytes). **Its envelope version stays `0.1`** (D2).

| Where | Items |
|---|---|
| **Frozen record lines** (kept as they are; checked apart against the supported list rewritten to five versions) | `outcomes-0-1.tsv:855` `raw/version-99-0`; `outcomes-0-2.tsv:43` `raw/version-99-0`; `outcomes-0-3.tsv:51` `raw/unsupported-version-0-9`, `:52` `raw/version-99-0`, `:532` `0-2/raw/version-99-0`; plus **one new line** in the 0.4 record (`raw/version-99-0` in its 0.4 form). Six lines in all |
| Live raw fixtures (expected answers change) | `fixtures/raw/version-99-0.json`, `fixtures/raw/unsupported-version-0-9.json` |
| Derivation | `fixtures/derivation/generate_fixtures.py:624`, `README.md:52`, `MESSAGES.md:73-74`, and two lines of `MANIFEST.sha256` |
| Test code that asserts the list (34 sites in 11 files) | engine: `compat_0_2.rs` (2), `compat_0_3.rs` (3), `compat_0_4.rs` (4), `api.rs` (2 and one comment), `fixtures.rs` (1); contract: `timing.rs` (4), `operations.rs` (2), `vocabulary.rs` (2), `decoder.rs` (2), `window.rs` (3); CLI: `agreement.rs` (9, among them the `FOUR_VERSIONS` array) |
| Doc comments and documents | `version.rs:39`, the contract and engine `lib.rs` docs (3 lines), `README.md`, `docs/api.md`, `docs/wire-reference.md` (4); historical documents (`docs/proposals/contract-0.4.md`, `docs/checkpoints/0-4-window-phase.md`, `docs/schema/outcome-0.4.schema.json`) record 0.4 and are left as they are, with new 0.5 files beside them |

### 7b. Existing probes that use `0.5` itself, which becomes valid

These are different: the **requested version `0.5` is no longer unsupported**, so a request naming it is answered, not refused ("a request that names version 0.5 is the other difference by definition", as `"0.4"` was in the 0.4 release).

| Check | Result |
|---|---|
| Frozen files that contain `0.5` as a version | **none**: a search of `outcomes-0-1/2/3.tsv`, `generated-0-2/3.jsonl`, `groups.json` and `variants.json` finds no request or answer naming `0.5` as a version, and the generator's `version-other` values never use it (the `"0.5"` at `compat_variants.rs:585` is a decimal tempo) |
| Live test probes that name `0.5` as an unsupported version | about 24 sites in 15 files: engine `api.rs:1404`, `operations.rs:859,1008`, `window.rs:930`, `cycle.rs:1339`, `timing.rs:1600,1605`, `timing_typed.rs:238`, `compat_0_3.rs:870`, `compat_0_4.rs:1448`; contract `timing.rs:134,175,1092-1093,1117`, `operations.rs:901-902`, `nesting.rs:228`, `window.rs:190,395,419`, `decoder.rs:544,711`, `version.rs:52` (doctest); CLI `agreement.rs:913,2248` |
| Replacement | **`0.6`**, the next well-formed unsupported version, in each probe. `0.9` and `99.0` in the raw fixtures are unaffected. Each replaced probe keeps its other assertions; a positive assertion that `0.5` is supported is added where the list is asserted |
| Not a probe (left alone) | decimal tempo `"0.5"` in `fixtures/matrix/requests.jsonl:501` and `timeline.rs:259`, `0.5` in `hang-guard.test.mjs`, the `num-bigint` `0.5.1` in a `Cargo.lock` |

**Rule.** A frozen answer changes only if it lists the supported versions, and then only by gaining `0.5`; its other bytes are unchanged. No frozen request changes meaning; none names `0.5`.

**Definition of done for §7:** after the change a search for `"0.5"` as a requested version finds only the new positive tests, and a search for `0.1, 0.2, 0.3, 0.4` as a supported list finds only historical documents, the frozen files and the tests that deliberately keep the old text as the "old answer".

## 8. Projected fixture-data size and the options for the test-data cap

**The budget.** `scripts/check.sh` step 3c holds all committed test data (every file under `fixtures/` and every non-source file under `crates/*/tests/`) at or under **2,000,000 bytes**. Today **1,625,629** bytes are used: **374,371** remain. The compatibility directory is 827,286 bytes of that (the 0.3 record 315,541, the 0.2 record 223,815, the 0.1 record 88,566, `groups.json` and `variants.json` 192,932, the README and digests 6,432).

**How the figures below are built.** From the 0.3 record's own composition and the fixtures on disk; **they are estimates and the capture measures the truth** (step 0.5). In the 0.3 record the outcome lines average 125 bytes for an operation fixture, 300 for a raw case (the full error text), 98 for a generated request, and a generated request text averages about 1.28 to 1.40 times the compact request of the fixtures of its operations (318 bytes for the five 0.4 operations, so about 405 to 445 bytes).

| Part | Estimate (bytes) | Basis |
|---|---|---|
| 0.4 record: operation fixtures (73) | 9,100 | 73 × 125 |
| 0.4 record: raw cases (about 38 added, plus `version-99-0`) | 11,700 | 39 × 300 |
| 0.4 record: outcomes of 400 generated requests | 39,200 | 400 × 98 |
| 0.4 record: `generated-0-4.jsonl` (400 requests) | 170,000 (range 163,000 to 178,000) | 400 × 318 × 1.28 to 1.40 |
| **0.4 record, as proposed (new cases only)** | **about 231,000** | |
| Alternative: also re-answer the whole 0.3 list as the 0.4 build answers it | + about 114,600 | 945 lines, 110,815 bytes, plus a `0-3/` prefix |
| U1's new fixtures (0.5): about 30 success fixtures (10 operations × 3) | 48,000 | about 1.6 KB each |
| U1: about 28 raw error and bound cases | 20,000 | about 0.7 KB each |
| U1: matrix additions (about 40 requests), derivation and manifest updates | 12,000 | 40 × 220 plus 3,000 |
| **U1 total** | **about 80,000** (range 60,000 to 105,000) | |

| Option | Added | Projected total | Against 2,000,000 |
|---|---|---|---|
| **B. The proposed record (new 0.4 cases only, 400 generated) and U1 as above** | about 311,000 | **about 1,936,600** | **under by about 63,000** (range about 20,000 to 100,000) |
| A. Also re-answer the 0.3 list | about 426,000 | about 2,051,600 | **over by about 52,000** |
| C. As B with 200 generated requests instead of 400 | about 206,000 | about 1,831,600 | under by about 168,000 |

**Options for fitting, or changing, the cap**

| # | Option | Effect | Cost and consequence |
|---|---|---|---|
| 1 | **Stay within 2,000,000 with the proposed record (new 0.4 cases only, 400 generated)** (**approved first choice**) | about 63,000 spare | the margin is thin, so it is applied with a **reserve**: the measured record must leave room for the **upper estimate of B2's fixtures (105,000 bytes)**, i.e. be at most 269,371 bytes, before anything is committed (step 0.5) |
| 2 | **The 200-case fallback:** 200 generated requests, split evenly across all five new 0.4 operations (40 each, seeded) (**approved fallback**) | saves about 85,000 | less seeded coverage: 40 per operation, where 0.3 had 200 each for two operations. The five operations keep their 73 fixtures, the 39 raw cases and the model-checked matrix |
| 3 | Raise the cap | would fit every option | **not taken**: the cap stays 2,000,000. If the 200-case record still does not fit with the reserve, the measured totals go to the owner **before** anything changes the cap |
| 4 | Keep the generator's seed and the SHA-256 of the generated text instead of the 400 request texts | saves about 170,000 | departs from the 0.2 and 0.3 precedent that keeps the texts; the record then depends on the generator (`crates/timetravel-measure/src`, outside the four recorded `src` trees) staying unchanged, which only a digest check on regenerated text protects. **Not recommended** |
| 5 | Fewer U1 fixtures (2 per operation) | saves about 16,000 | thinner per-operation coverage of the new grammar |
| 6 | Trim existing data | none | **not allowed**: the frozen records and the raw and grid fixtures are intact by rule |

**Decision (owner, Gate 6): the cap stays at 2,000,000 bytes. The proposed record (new 0.4 cases only, 400 generated requests) is the first choice; the 200-case fallback, covering all five new 0.4 operations, is used if 400 do not fit with the reserve for B2's upper estimate; if that still does not fit, the measured totals go to the owner before the cap is touched.** Options 4 to 6 are not taken. The frozen files and their hashes are not part of any option's trade.

## 9. Evidence: correctness gates, and separate measurements

**Correctness gates** (all must pass; each on the Rust library, the real CLI and the compiled WebAssembly bridge where the surface applies):

| Gate | What it proves |
|---|---|
| Red-then-green record | the new tests failed for the right reasons before the behaviour |
| `bash scripts/check.sh` on the tested commit, and again on the exact squash commit | format, lint, build, tests, 80 percent engine coverage, the shipped-marker and confinement checks, the matrix |
| `bash scripts/check-recorded.sh` | recorded mode is unaffected (contract crate changed) |
| Frozen records replay | every 0.1 to 0.4 request returns its recorded answer (an error by exact text, a result by byte length and SHA-256), with only the §7a lines changed |
| Replays at 0.5 | every frozen request with the version rewritten to 0.5 returns the 0.4 answer with only the version changed |
| Decimal-equivalence property | for every tempo text the decimal grammar accepts, its exact ratio at 0.5 gives byte-identical results, over the model's generated set |
| Gate at 0.1 to 0.4 | `400/3` returns the **old** `tempo-text` answer, with the request's version |
| Typed API | the same cases through the typed entry points |
| Independent model | the ratio grammar and every expected value agree with the engine |
| Bound fixtures | §5 and §6 cases are exact, or `unrepresentable-value` where the rule says so |
| `scripts/verify-clean-checkout.sh <exact squash commit>` | `Full run: yes`, including the clean-delivery browser smoke |

**Measurements, reported separately and never merge gates:**

| Measurement | Why | How it is kept apart |
|---|---|---|
| Native grid p95 for the typical request and the heavy cases, at 0.4 and at 0.5, same decimal request | the decimal path is unchanged; this shows it | release build, commit recorded beside the figures, native scheduling reported apart from any Node or WebAssembly figure |
| The cost of parsing a ratio against a decimal text | the new branch is one function | a micro-measurement, labelled as such |
| Node and compiled-WebAssembly timing for the same requests | the bridge | reported separately from native; no figure is subtracted from another |
| `scripts/check.sh` duration | the five-minute aim has been missed on every recent run | measured and reported, as before |

Targets stay measured targets (50 ms p95 for the typical request, 60 FPS for pan and zoom); the viewer does not change, so the frame-rate measurements are **not re-run** unless the owner asks. Browser behaviour stays as unverified as the Tier 1 closeout records it; this plan adds no browser claim.

## 10. Stop points, approvals and what is not in this plan

1. **This intent stops at the delivery-plan approval.** No code, test or fixture is changed here.
2. In the implementation intent: B1 checkpoint (record measured, size go/no-go) → owner approval → squash merge approval → clean-delivery verification on the exact squash commit → push approval. B2 repeats the sequence, with the Build and Test approval before the merge.
3. `90030ec` (docs only) is still local; pushing it is a separate approval and is not a precondition of the plan.
4. Machine rules: no heredoc or here-string of 512 bytes or more, every long run carries a time limit, long runs under `caffeinate -d -i -m -u` with the power plugged in, results attributed to the commit they ran on.
5. Not in this plan: pre-roll, negative rounding, maps, the exact crate, viewer adoption, hosted CI.
