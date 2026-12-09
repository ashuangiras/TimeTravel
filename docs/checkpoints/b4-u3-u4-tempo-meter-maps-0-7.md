# Checkpoint: B4, contract 0.7, tempo and meter maps (with the internal lookup and the frozen 0.6 baseline)

**The tested SHA is `f0762fab004e2b1e4965337b8670e100dcd66c7c`** (branch `b4-u3-u4-tempo-meter-maps-0-7`, base `main` = `origin/main` = `bc36cfe9b63b1d27b85151e3bec31d707ee851e7`). `bash scripts/check.sh` and `bash scripts/check-recorded.sh` were each run once, on it, and passed. Every later commit changes documents and the intent record only, except the revision R1 commit, which also adds three tests to `crates/timetravel-engine/tests/maps.rs` (no source, fixture or script change; see [Revision R1](#revision-r1-after-the-first-approval-request)). The full-check results below are attributed to `f0762fa`. Nothing is merged or pushed.

## What changed

* **Contract 0.7.** One optional request member, `changes`: at most 256 complete definitions (`at.bar`, `tempo`, `meter`, `beatGrouping`), each from the start of a bar of 2 or more. The request's own definition covers every pre-roll bar and bar 1 (bar 1 stays at frame 0). Time is exact across a join (no rounding, no re-anchoring). `offset`, `phase`, `unphase` and `coincidence` measure a musical unit in its own measure through the map; `frames` and `seconds` are elapsed time. `window` and `count` work per segment and never walk from bar 1. `unavailableSpans` gains `firstBar`/`lastBar` runs, scoped to the bars each operation reports, when a request has changes, with a 10,000-entry cap (no `field`, last refusal). A request without `changes` (or with `changes: []`) gets its 0.6 answer. New rule `change-order`; new limits `changes-per-request` (written) and `unavailable-entries` (computed); new coincidence members `periodBars` and `periodWholeNotes`.
* **Internal lookup, first and proven.** `TimelineMap` (internal) replaced direct reads of the one `Timeline` in eight readers; its own commit changed no answer (every frozen record, the 0.6 baseline and the 95 contract-0.6 fixtures byte for byte) before the wire changed.
* **Rust typed API: a source break** (accepted): every request struct gains `changes` (`TypedChange`); callers add `changes: Vec::new()`; migration note in `docs/api.md`.
* Independent model `model_0_7.py` (it first reproduced the 200 recorded 0.6 generated results byte for byte), 106 fixtures, two schemas, documents.

Commits (from `bc36cfe`): `1aeb55b` baseline freeze (first, no source change), `1c845be` red tests, `4f35490` lookup, `096d675` contract layer, `99539e0` and `6ef26e5` behaviour, `0a92a14` exceptions L and A, `c33d078` model and fixtures, `9bf2c16` tests, `f0762fa` documents (tested).

## Results on `f0762fa`

* **`check.sh`: PASSED in 30 min 02 s** (aim about 5 min: missed, cause not examined; step 4 11 min 42 s, 4b 6 min 29 s, 4c 4 min 07 s, 5 4 min 58 s). Line coverage **97.94 percent** (8,477 lines, 175 missed; regions 94.73, functions 96.68) against the 80 percent floor.
* **`check-recorded.sh`: PASSED in 7 min 49 s**, browser step ran; report `target/check-recorded/report-f0762fa-20261209T061448Z.txt`.
* **Measured test data: 2,856,171 bytes** of the 3,000,000 cap (143,829 spare). The 0.6 baseline is 137,055 bytes (329 cases); the new 0.7 data is 333,659 bytes (fixtures 210,336, model/generators/manifests/READMEs about 123,000), above the 220,000-byte reporting threshold and 3,659 bytes over the 330,000 reserve, with the cap holding.

### Replay results (two checks, five classes, each counted apart)

* **As written (original version):** `compat_0_2` to `compat_0_7` replay every recorded request on the 0.7 build and equal the record except classes L and A. The 30 captured 0.6 requests that carry `changes` return the exact 0.6 `unknown-field` at `changes`, as recorded.
* **Rewritten to 0.7** (`replay_0_7.rs`), 1,939 lines in all of which **851** come from the 0.1 to 0.3 records:

| Record | Lines | Rewritten | L | A | G | P | C | Not rewritten |
|---|---|---|---|---|---|---|---|---|
| 0.1 | 869 | 16 | 1 | 0 | 0 | 1 | 0 | 851 |
| 0.2 | 457 | 414 | 1 | 0 | 0 | 1 | 0 | 41 |
| 0.3 | 945 | 421 | 3 | 0 | 0 | 4 | 0 | 517 |
| 0.4 | 512 | 505 | 1 | 0 | 3 | 3 | 0 | 0 |
| 0.5 baseline | 339 | 289 | 0 | 0 | 5 | 45 | 0 | 0 |
| 0.6 baseline | 329 | 294 | 2 | 2 | 1 | 0 | 30 | 0 |
| **Total** | 3,451 | **1,939** | **8** | **2** | **9** | **54** | **30** | 1,409 |

  **L** supported-list changes (compared exactly: two substring replacements, each once, equal a literal), **A** version-activation probes (retargeted to 0.8; original bytes kept by digest and a literal; the original bytes' 0.7 result is model-derived), **G** inherited operation-gating lines (9 apart from L and A; 14 as the plan words it), **P** the 54 inherited position-domain lines (rewritten to 0.7 they equal `fixtures/contract-0.6/e3-expected.tsv` with the version rewritten), **C** the 30 `changes` probes (20 give a result at 0.7 and 10 a refusal; each against its explicit expectation in `fixtures/contract-0.7/changes-probes-expected.tsv`). The 1,409 "not rewritten" lines are accounted for by family below.

#### The 1,409 "not rewritten" lines, by family

Every one of them is checked **as written** (original version) by `compat_0_2` to `compat_0_7`, which equal the record on the 0.7 build except classes L and A. The question is whether a 0.7 rewrite also compares them.

| Record | Family | Lines | Covered by another test at 0.7 | No 0.7 rewrite comparison |
|---|---|---|---|---|
| 0.1 | `matrix/N` (the 821-request matrix) | 821 | **Yes**: the cross-surface matrix replays all 821 at 0.7 (operation omitted, named `grid`, and with `changes: []`) | |
| 0.1 | `raw/...` raw gating and error cases | 27 | | **Yes**, as written only |
| 0.1 | `viewer/...` pinned viewer requests | 2 | | **Yes**, as written only |
| 0.1 | `generated/oversized-request` (built in memory, over the byte limit) | 1 | | **Yes**, as written only |
| 0.2 | `inverse/...` resolve and locate pairs | 23 | | **Yes**, as written only |
| 0.2 | `raw/...` | 18 | | **Yes**, as written only |
| 0.3 | `0-2/gen/...` (the 0.2 record's generated lines, repeated) | 400 | **Yes**: rewritten in the 0.2 record (414 rewritten lines) | |
| 0.3 | `0-2/op/...` (the 0.2 operation examples, repeated) | 14 | **Yes**: rewritten in the 0.2 record | |
| 0.3 | `0-2/inverse/...` (repeats the 0.2 pairs) | 23 | | **Yes**, as written only (the same 23 cases as 0.2) |
| 0.3 | `0-2/raw/...` (repeats the 0.2 raw cases) | 18 | | **Yes**, as written only (the same 18 cases as 0.2) |
| 0.3 | `inverse-locate/...` locate pairs | 46 | | **Yes**, as written only |
| 0.3 | `raw/...` | 16 | | **Yes**, as written only |
| | **Total** | **1,409** | **1,235** (821 matrix + 414 repeated 0.2 lines) | **174** (133 distinct cases, 41 of them listed again in the 0.3 record) |

So **1,235** lines are covered at 0.7 by another test (821 by the matrix, 414 by the 0.2 rewrite) and **174** have no 0.7 rewrite comparison; 133 of those are distinct cases (raw 61, inverse 23, inverse-locate 46, viewer 2, oversized 1). They are covered **only by original-version replay**. The raw cases are gating and error requests: their 0.7 answers are exercised by the 106 contract-0.7 fixtures and the 41 raw cases of `fixtures/contract-0.7/raw/`, but not by a line-for-line rewrite of the old requests. The advisory review's counts (raw 29, 20 and 21, inverse 23, inverse-locate 46, viewer 2) include nine raw cases that are classified L, A or P here and so are compared elsewhere.

### Cross-surface verification

The 106 fixtures plus the 30 class C probes agree on the library (decoded and typed), the real CLI, the bridge text entry and the compiled WebAssembly bridge in Node (`agreement`, 51 tests); the matrix replays the 821 requests at 0.7 with the operation omitted, named `grid`, and each with `changes: []` (27 matrix tests passed, 3 min 45 s inside `check.sh`); `wasm-guard-check` 61 of 61. Typed versus decoded: `maps_typed` (8) for all ten operations and the typed gate. 400-map seeded properties hold (`maps_properties`: resolve/locate, offset ±n, phase/unphase, count versus window, tiling, a no-op map equal to no `changes` on the 200 recorded 0.6 requests).

## Measurements (reports, never gates; each with its commit and machine, Apple M1 Pro)

* **Native** (`timetravel-measure`, same no-change decimal request, case a), `main` `bc36cfe` against the candidate `f0762fa`, alternated three times: p50 0.099 ms on `main`, 0.100 to 0.101 ms on the candidate; p95 0.103 to 0.110 ms on `main`, 0.103 to 0.106 ms on the candidate (target 50 ms: met). Heavy cases once each: c 231.4 vs 233.6 ms, d 29.3 vs 29.9 ms, h 5.42 vs 5.33 ms (p95, `main` vs candidate): no regression from the lookup.
* **Node and compiled Wasm** (`measure-wasm-maps.mjs`, 3,000 runs after 300 warm-up, p50 / p95 in microseconds; Node evidence, not browser evidence; four repeating tempos so the exact sums stay small): grid no changes at 0.7 29.0 / 33.2; one change 46.0 / 52.3; 256 changes 2,370 / 2,469 at bar 1 and 2,373 / 2,468 at bar 999,000; resolve of 10 points 2,419 / 2,510 (bar 1) and 2,444 / 2,533 (far); `count` of 4 bars 2,391 / 2,478 (near) and 2,367 / 2,456 (far); `window` 2,466 / 2,566 and 2,496 / 2,601. The **far end costs the same as the near end**: no walk from bar 1; the 2.4 ms is the cost of building a 256-segment map. (The first case, 0.6 grid, ran first and is slower than the same 0.7 request: an ordering effect, not a result.)

### High-cost map, measured by the reviewer (kept apart from the benchmark above)

The Node/Wasm table above is a **benign** case: four repeating tempos, so the exact sums stay small. It says nothing about maps of many different tempos. The advisory review measured the opposite corner on the **release command line tool** (one run, not reproduced here): about **0.41 s** for a one-frame `count` over a 256-entry map of distinct 12-digit ratio tempos, and 0.05 to 0.15 s for one-decimal tempos. Cost follows the number of distinct tempo values, not the number of changes. No figure from one case stands in for the other, and neither is a gate.

## Findings and decisions for the owner

* **The accumulated-remainder limit reaches further than planned** (advisory review, Major, now documented in the wire reference and the proposal addendum). It depends on the number of DISTINCT tempo values: `resolve` of the last bar of a one-bar-per-segment map was refused (`unrepresentable-value`) once the bar start summed 30 distinct integer tempos or 18 distinct one-decimal tempos (a 30-segment or 18-segment map still answers; one segment more is refused); a 10,000-point `resolve` on a 256-segment map of one-decimal tempos stopped at `points[82]`. A map that cycles among a handful of tempos is unaffected. This is the exact refusal (never an approximation) you accepted, but its practical reach is smaller than the 256-change limit suggests. **Choice for you:** leave it, or plan a later increment that changes what an output may carry (for example a wider output bound). Nothing in 0.7 changes either way. 256 is an input limit only; where the refusal begins depends on the tempo sequence. Reviewer evidence from one run, with one point now pinned by run-time tests (see Revision R1); no committed fixture pins the figures.
* **Typed-API break**: the workspace version is unchanged and the request structs are not `#[non_exhaustive]`; say if the next change should bump the version or mark them.

## Advisory architecture review (one pass, `f0762fa`): READY

One Major (the finding above) and several Minor findings, recorded in `construction/code-generation/reviews/review-01.md`: a sixth replay bucket, the unknown-member position inside `changes[i]`, decoder/engine duplication of the written-form checks, no `changes` base in the no-panic fuzz, the cost of high-entropy maps, the gaps now listed in `code-summary.md`, window ordering and one unreachable branch, and the residual `ExactFraction` to `Num` risk. None changed an answer; none was fixed in code (code and fixtures are frozen at the tested SHA).

## Plan deviations and what stays unverified

* No segment-visit counter for the far-end window (the proposal's counter was not built): exact far-end answers, a 20 s guard and the far-versus-near measurement show it.
* Two hand-derived expected values were corrected after an independent Python check (the 16-segment remainder test).
* The two 0.7 schemas are checked by no committed test (one-off script only). No browser evidence for 0.7 (the viewer still sends decimal 0.1 requests); Safari, Firefox, screen readers, non-headless windows and the 164-frame walkthrough stay unverified. `check.sh` runtime miss (30 min 02 s against about 5 min, cause not examined). Replay and fixture tests stop at the first mismatch.
* `probe_results_0_7.py --check` ends in an assertion on its manifest comparison (the committed manifest is the full one); its two result files match and `shasum -c` passes.

## Revision R1 (after the first approval request)

At the Code Generation gate you asked for a focused revision: keep the 0.7 behaviour, the crate versions and the request struct policy; add a runtime-generated regression for the reviewer's one-decimal tempo map; document that 256 is an input limit; account for the 1,409 lines by family; keep the reviewer's high-cost measurement apart from the benign benchmark.

* **Tests added** (`crates/timetravel-engine/tests/maps.rs`, requests built at run time, **0 committed fixture bytes**; expected values derived with Python fractions in `remainder-threshold.py`, not with the engine): on a map with one bar per segment at (1000 + bar − 1) / 10 BPM, `remainder_one_decimal_distinct_tempos_stay_exact_to_bar_18` (the starts of bars 1 to 18 answer; bar 2 is frame 115,200, bar 3 frame 230,284 with remainder 916/1001, bar 18 frame 1,942,903 with its exact remainder and elapsed seconds); `remainder_one_decimal_distinct_tempos_refuse_bar_19_at_its_point` (`unrepresentable-value`, rule `exact-value-bound`, `points[18]`); and `remainder_a_256_change_map_of_two_repeating_tempos_stays_exact_at_bar_257` (256 changes alternating 100.0 and 100.1: bar 257 is frame 29,476,469, remainder 131/1001, elapsed seconds 3073536/5005). All three passed on first run; the whole `maps` suite is 59 of 59 (it was 56).
* **Documented:** `docs/wire-reference.md` (the accumulated-remainder section) and the proposal addendum say that 256 is an input limit and the refusal point depends on the tempo sequence.
* **Review of R1:** one more advisory pass (`construction/code-generation/reviews/review-02.md`) returned READY with two Minor wording findings (the 17-versus-18 tempo wording and "eight" versus "nine" raw cases), both fixed in the docs. It reran the three new tests (59 of 59) and the independent derivation, and recounted the family table.
* **Not re-run:** `check.sh` and `check-recorded.sh` carry forward attributed to `f0762fa` (30 min 02 s, 97.94 percent; 7 min 49 s). The diff from `f0762fa` is tests and documents only: no engine, contract, CLI, bridge, fixture, script or schema file changed, so no full check is affected; the three new tests add to the `maps` target that `check.sh` step 4 runs. Run now, targeted: `cargo test -p timetravel-engine --locked --test maps` (59 passed), `cargo fmt --all -- --check` and `cargo clippy -p timetravel-engine --locked --tests -- -D warnings` (clean).
