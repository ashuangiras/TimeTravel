# Test results: TimeTravel contract 0.6 (B3)

## Evidence base

- **Tested commit:** `1bff7292e5d7c5a022007ecf4635b28f3ac4e5ae` on `b3-u2-pre-roll-0-6` (base `main` at `a040fae`). `bash scripts/check.sh` and `bash scripts/check-recorded.sh` each ran on it once and passed.
- **Reuse (owner instruction, 2026-12-09):** the results below are reused. The branch head is now `1cd574ae55c5f8886c82a2df0f0a20ba1a94a4bc`; `git diff 1bff729 HEAD -- . ':!aidlc'` shows one file, `docs/checkpoints/b3-u2-pre-roll-0-6.md` (documentation only, +97 lines: the reexpress frame exception, the replay groups, the review notes), so no check was rerun. The intent record files after `1bff729` are documents. Earlier results on `ba0de6e` are superseded by the runs on `1bff729`.
- **Build in this stage:** `cargo build --workspace --locked` on `1cd574a` finished without warnings.

## Build

Success (workspace debug build above; release CLI, release Wasm bridge and the shipped-build marker checks ran in `check.sh` step 3 at `1bff729`, 1 min 09 s).

## `bash scripts/check.sh` at `1bff729`: PASSED, 22 min 18 s

| Step | Time | Result |
|---|---|---|
| 0 environment | 2 s | rust 1.93.1, cargo-llvm-cov 0.9.2, wasm-bindgen 0.2.130, node v26.3.0, trunk 0.21.14 |
| 1 format | 1 s | clean |
| 2 lint, 2b lint (engine, force-wide) | 13 s, 26 s | clean (`-D warnings`) |
| 3 build and shipped-build marker checks | 1 min 09 s | passed |
| 3b dependency confinement | 2 s | passed |
| 3c test-data size and presence | 4 s | 2,385,457 bytes of 2,400,000; all required files present |
| 4 tests | 8 min 51 s | passed |
| 4b tests (engine, force-wide) | 4 min 16 s | passed |
| 4c cross-surface matrix | 3 min 17 s | passed (`MATRIX_TEST_COUNT` 23, the 821 requests at 0.1 to 0.6 and the seeded sets) |
| 5 coverage | 3 min 57 s | 97.89 percent lines (7,123 lines, 150 missed); floor 80 percent met, not lowered |

Machine: Apple M1 Pro, AC power, kept awake, coverage artifacts cleaned (`cargo llvm-cov clean --workspace`) before the run. **Runtime miss: 22 min 18 s against the five-minute aim** (25 min 37 s on the earlier candidate `ba0de6e`; earlier Bolts 7 to 19 minutes); the cause is not examined. A measured miss, not a gate.

## `bash scripts/check-recorded.sh` at `1bff729`: PASSED, 6 min 00 s

Steps: stale-build, tools, cli-build, recorded-build, native-tests (178 s), clippy, marker-proof, test-variant, browser (17 s), coverage (79 s): all ok; steps before coverage 4 min 40 s against the ten-minute aim. The browser step ran in headless Chrome; report `target/check-recorded/report-1bff729-20261209T002713Z.txt`.

## Targeted results of the new work (on the commits that carried them; all inside the `check.sh` run above)

| Evidence | Result |
|---|---|
| Red 1, engine decoded (`tests/preroll.rs`) before any source edit | 20 tests: 19 failed (0.6 unsupported), 1 passed (the guard that 0.1 to 0.5 keep their refusals); green after: 20 of 20 |
| Red 2, typed entries (`tests/preroll_typed.rs`) | could not compile before the signed types; after: 2 of 2 (17 cases at 0.5 all refused, at 0.6 16 answered, one refused as allowed-range; decoded and typed identical) |
| The 95 fixtures of `fixtures/contract-0.6/` (7 grid, 56 ops, 32 raw) | library decoded and typed (`fixtures.rs`) and on four surfaces (`agreement.rs`: library, real CLI, bridge text entry, compiled Wasm in Node), equal to the committed files; derived by the independent Python model first; the model reproduced all 200 recorded 0.5 generated results byte for byte |
| Seeded properties (`tests/preroll_properties.rs`, 480 cases) | `locate` inverts `resolve` (bars -999 to 12, four timelines); nearest frame translates by whole frames on both sides of zero; `count` additive across zero and `window` lists exactly the counted ticks, in order and inside the window; offset by bars and back returns to the start |
| `tests/compat_0_6.rs` | frozen 0.5 baseline: header, labels, hashes; the 0.5 build's answers replayed as written (339 cases); E2 original bytes and the 0.6 answer asserted |

## Replays, reported in three separate groups

1. **851 additional 0.6 rewrite cases** (`replay_0_6.rs`, the version of a recorded request changed to 0.6; the answer equals the record with only the version changed): 16 grid fixtures of the 0.1 record, 414 generated requests and examples of the 0.2 record, 421 of the 0.3 record. Also rewritten and equal: the 0.4 record (every line but the four that name an operation or version their own did not know and the three E3 lines) and the 0.5 baseline (every line but the 45 E3 lines and the five that do not name 0.5 once). These two are not part of the 851.
2. **The 821 matrix requests**, replayed at 0.6 (operation omitted, and named `grid`) on the library, the program and the compiled bridge, equal to the 0.1 baseline but the version (`matrix.rs`, step 4c). Reported apart from group 1.
3. **The earlier raw cases, replayed under their original versions** (`compat_0_2` to `compat_0_5`, `compat_0_6`): the same refusals as recorded; only the six E1 lines (supported-version list, each compared exactly with the recorded text with two replacements and with the literal six-version text) and the E2 probe differ, as inventoried.
4. **E3**: the 54 recorded position-domain refusals (9 frozen, 45 baseline) have the model's 0.6 answer in `fixtures/contract-0.6/e3-expected.tsv` (48 results, 6 refusals); the engine's answers equal them.

## Measurements (reports, never gates; attributed to their commits)

- Native grid case a (25,305 bytes; 500 runs after 100 warm-up), `main` build `a040fae` against the candidate, alternated three times: p50 0.099 ms on both; p95 0.104 to 0.109 ms on `main`, 0.103 to 0.105 ms on the candidate. Against the 50 ms target: met by a wide margin.
- Node v26.3.0 and the compiled bridge (`code-generation/measure-wasm-signed.mjs`, 10,000 runs after 1,000, candidate build; Node evidence, not browser evidence): grid, resolve of 10 points and quantized locate cost the same at 0.5 bar 1, 0.6 bar 1 and 0.6 before bar 1 (for example resolve p50 56.4, 55.7 and 57.8 microseconds).
- Result sizes at 0.6: computed, not measured (a negative number adds at most one byte per exact-integer field; at most 1,000,000 bytes at the 200,000-position limit).
- Frame-rate measurements were not re-run (the viewer is unchanged).

## Advisory review (Code Generation, on `ba0de6e`, READY)

R-01 (Major, the 0.1 to 0.3 rewrite replay) fixed in `1bff729`; R-02 (the reexpress frame carve-out) accepted by the owner on 2026-12-09 and recorded; R-03 and R-04 (wording, three stale comments) fixed; R-05 (schemas not checked by a committed test) kept as a limitation; R-06 (runtime and fixture headroom) carried here.

## Failures

None. No loop-back.
