# Test results: TimeTravel contract 0.7 (B4, tempo and meter maps)

## Evidence base

- **Tested commit for the full checks:** `f0762fab004e2b1e4965337b8670e100dcd66c7c` on `b4-u3-u4-tempo-meter-maps-0-7` (base `main` at `bc36cfe`). `bash scripts/check.sh` and `bash scripts/check-recorded.sh` each ran on it once and passed.
- **Reuse (owner instruction, 2026-12-09):** no check was rerun for this gate. The branch head is `4d92ad1f921ff4a40d7b2c6e1b00457eef3b56ad`. `git diff f0762fa HEAD -- . ':!aidlc'` shows three files: `crates/timetravel-engine/tests/maps.rs` (+89, three tests, no source), `docs/checkpoints/b4-u3-u4-tempo-meter-maps-0-7.md` (+95) and `docs/wire-reference.md` (2 lines). No source, fixture, script, schema or `Cargo` file changed, so the full-check results carry forward attributed to `f0762fa`.
- **Targeted results for revision R1, attributed to `4d92ad1`** (run before the commit that fixed two wording findings; those later commits changed documents only): `cargo test -p timetravel-engine --locked --test maps` 59 of 59 (56 before); `cargo fmt --all -- --check` clean; `cargo clippy -p timetravel-engine --locked --tests -- -D warnings` clean. The advisory re-review (`review-02.md`, READY) also reran the `maps` suite, 59 of 59.
- **Build in this stage:** not rerun. The builds ran inside the two full checks at `f0762fa`.

## Build

Success (workspace, release CLI, release Wasm bridge, viewer build and the shipped-build marker checks ran in `check.sh` step 3 and in `check-recorded.sh` at `f0762fa`).

## `bash scripts/check.sh` at `f0762fa`: PASSED, 30 min 02 s

| Step | Time | Result |
|---|---|---|
| 1 format, 2 and 2b lint | short | clean (`-D warnings`) |
| 3 build and shipped-build marker checks, 3b dependency confinement | short | passed |
| 3c test-data size and presence | short | 2,856,171 bytes of 3,000,000; all required files present |
| 4 tests | 11 min 42 s | passed |
| 4b tests (engine, force-wide) | 6 min 29 s | passed |
| 4c cross-surface matrix | 4 min 07 s | passed (`MATRIX_TEST_COUNT` 27: the 821 requests at 0.7 with the operation omitted, named `grid`, and each with `changes: []`, plus the seeded sets) |
| 5 coverage | 4 min 58 s | 97.94 percent lines (8,477 lines, 175 missed); regions 94.73, functions 96.68; floor 80 percent met, not lowered |

Machine: Apple M1 Pro, AC power, kept awake, coverage artifacts cleaned before the run. **Runtime miss: 30 min 02 s against the five-minute aim**; the cause is not examined. A measured miss, not a gate.

## `bash scripts/check-recorded.sh` at `f0762fa`: PASSED, 7 min 49 s

All steps ok, browser step in headless Chrome. Report `target/check-recorded/report-f0762fa-20261209T061448Z.txt`.

## Targeted results of the new work

| Evidence | Result |
|---|---|
| Red tests first (`changes.rs` 25, `changes_gate.rs`, `maps.rs`, `timeline_map.rs` 15), commit `1c845be` | written against hand-derived values before the behaviour; green after steps 4 to 6 (`maps.rs` 56 of 56 at `6ef26e5`, one wrong constant corrected after an independent Python check) |
| Lookup refactor, `4f35490` | no answer changed: every frozen record, the 0.6 baseline and the 95 contract-0.6 fixtures equal byte for byte; `reference_model` green |
| Fixtures of `fixtures/contract-0.7/` (8 grid, 59 ops, 41 raw) and the 30 `changes` probes | library decoded and typed (`fixtures.rs`, `maps_typed`) and four surfaces (`agreement`, 51 tests: library, real CLI, bridge text entry, compiled Wasm in Node); derived by `model_0_7.py` first, which reproduced all 200 recorded 0.6 generated results byte for byte |
| Seeded properties (`maps_properties.rs`, 400 random maps each) | resolve/locate inverses, offset by n and back, phase/unphase, `count` versus `window`, tiling, and a no-op map equal to no `changes` on the 200 recorded 0.6 requests |
| `maps_scope.rs` (7) | `unavailableSpans` scope per operation, run merging, cap and its precedence |
| `compat_0_7.rs` | frozen 0.6 baseline: header, labels, hashes; the 0.6 build's answers replayed as written |
| R1, `4d92ad1` (`maps.rs`, run-time requests, no fixture bytes) | `remainder_one_decimal_distinct_tempos_stay_exact_to_bar_18`, `..._refuse_bar_19_at_its_point` (`unrepresentable-value`, `exact-value-bound`, `points[18]`), `remainder_a_256_change_map_of_two_repeating_tempos_stays_exact_at_bar_257`; expectations from `remainder-threshold.py` |

## Replays, reported in separate groups

1. **As written, original version** (`compat_0_2` to `compat_0_7`): every recorded request of the 0.1 to 0.6 records on the 0.7 build equals its record except classes L and A. The 30 captured 0.6 requests that carry `changes` return the exact 0.6 `unknown-field` at `changes`, as recorded.
2. **Rewritten to 0.7** (`replay_0_7.rs`): 1,939 lines in all, 851 of them from the 0.1 to 0.3 records (0.1: 16, 0.2: 414, 0.3: 421, 0.4: 505, 0.5 baseline: 289, 0.6 baseline: 294).
3. **The five classes, each apart:** L supported-list changes 8; A version-activation probes 2; G inherited operation-gating lines 9 apart from L and A (14 as the plan words it); P inherited position-domain lines 54; C probes carrying `changes` 30 (20 give a result at 0.7, 10 a refusal; each against `fixtures/contract-0.7/changes-probes-expected.tsv`).
4. **The 821 matrix requests** replayed at 0.7 by the cross-surface matrix, reported apart.
5. **Not rewritten, 1,409 lines, by family:** 1,235 covered at 0.7 by another test (821 matrix; 414 repeated 0.2 `gen` and `op` lines); **174 with no 0.7 rewrite comparison, covered only by original-version replay** (133 distinct cases: raw 61, inverse 23, inverse-locate 46, viewer 2, oversized request 1; 41 repeated 0.2 inverse and raw lines).

## Measurements (reports, never gates; attributed to their commits)

- **Native** (`timetravel-measure`, case a, same no-change decimal request), `main` `bc36cfe` against `f0762fa`, alternated three times: p50 0.099 ms on `main`, 0.100 to 0.101 ms on the candidate; p95 0.103 to 0.110 ms on `main`, 0.103 to 0.106 ms on the candidate (target 50 ms: met). Heavy cases once each, p95 `main` vs candidate: c 231.4 vs 233.6 ms, d 29.3 vs 29.9 ms, h 5.42 vs 5.33 ms.
- **Benign Node and compiled Wasm** (`measure-wasm-maps.mjs`, 3,000 runs after 300 warm-up, `f0762fa`; four repeating tempos; Node evidence, not browser evidence): grid with no changes 29.0 / 33.2 microseconds (p50 / p95); 256 changes about 2,370 / 2,469 at bar 1 and 2,373 / 2,468 at bar 999,000; `count` and `window` far and near within about 4 percent of each other. The far end costs the same as the near end.
- **High-cost map, reviewer's measurement, kept apart** (release CLI, one run, not reproduced, from the advisory review of `f0762fa`): about 0.41 s for a one-frame `count` over a 256-entry map of distinct 12-digit ratio tempos; 0.05 to 0.15 s for one-decimal tempos. It is not comparable with the benign table and no figure from one stands for the other.
- Frame rate was not re-measured (the viewer is unchanged).

## Advisory reviews

Code Generation review of `f0762fa` (READY): R-01 (Major, the exact-refusal reach) documented and now pinned for one-decimal tempos by the R1 tests; R-02 and R-13 (the not-rewritten bucket) accounted for by family; R-06 (high-entropy cost) reported apart; R-03 to R-05, R-07 to R-10, R-12 carried as limitations or notes in `code-summary.md`. The review of R1 (`review-02.md`, READY) found two Minor wording points, fixed.

## Failures

None. No loop-back.
