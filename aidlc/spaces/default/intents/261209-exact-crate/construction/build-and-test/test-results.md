# Test results: TimeTravel B5, the public exact-arithmetic crate (U5, U6)

## Evidence base

- **Tested commit for the full checks:** `1743b5f3aef013d2cfdeb6fc23bec42b4ceced25` on `b5-u5-u6-exact-crate` (base `main` = `origin/main` = `1b32b28`). `bash scripts/check.sh` and `bash scripts/check-recorded.sh` each ran on it once and passed.
- **Reuse (owner instruction, 2026-12-09):** no check was rerun for this gate. The branch head is `cd3075f1a78aac74b0778623ec0f8d757c7c5deb`; `git diff 1743b5f cd3075f -- . ':!aidlc'` shows one file, `docs/checkpoints/b5-u5-u6-exact-crate.md` (+18, -3, the checkpoint's results section), and nothing under `crates`, `scripts`, `fixtures`, `Cargo.toml`, `Cargo.lock` or `docs/schema`. The full-check results carry forward attributed to `1743b5f`.
- **Build in this stage:** not rerun. The builds ran inside the two full checks.

## Result 1: `bash scripts/check.sh` at `1743b5f`: PASSED, 32 min 02 s

| Step | Time | Result |
|---|---|---|
| 0 environment, 1 format | 2 s | clean |
| 2 lint, 2b lint (engine and exact, force-wide) | 1 min 53 s, 43 s | clean (`-D warnings`) |
| 3 build and shipped-build marker checks | 59 s | passed (shipped outputs have no `force-wide` marker, control builds do; the feature listing covers the engine and the exact crate) |
| 3b dependency confinement | 2 s | passed (num-bigint only in `crates/timetravel-exact/src/wide.rs`, reached only through `timetravel-exact`, whose only dependent is the engine) |
| 3c test-data size and presence | 5 s | 2,945,311 bytes of 3,000,000; all required files present |
| 3d downstream example (standalone package) | 5 s | passed |
| 4 tests | 13 min 51 s | passed (incl. `scripts/wasm-guard-check.sh` 61 of 61) |
| 4b tests (engine and exact, force-wide) | 6 min 32 s | passed |
| 4c cross-surface matrix | 3 min 48 s | passed (`MATRIX_TEST_COUNT` unchanged) |
| 5 coverage | 4 min 32 s | **98.02 percent lines** (8,477 lines, 168 missed; regions 94.83, functions 96.77); floor 80 percent met, not lowered; `timetravel-exact` `lib.rs` 97.60 and `wide.rs` 98.20 |

Machine: Apple M1 Pro, AC power, kept awake, coverage artifacts cleaned before the run.

## Result 2: `bash scripts/check-recorded.sh` at `1743b5f`: PASSED, 7 min 56 s

All steps ok, browser step in headless Chrome (19 s); steps before coverage 6 min 27 s against the ten-minute aim. Report `target/check-recorded/report-1743b5f-20261209T125420Z.txt`.

## Result 3: the frozen 70-case 0.7 baseline

Captured **first** (`e093d1e`, no `src` change), from the unchanged tree: the four `src` tree hashes (contract `8ab97838`, engine `11a3e86a`, CLI `33d1142e`, bridge `0e5fe848`) and a clean `git diff HEAD -- crates` were required by the capture test. Contents: 50 seeded requests (SplitMix64 seed `0x7202612090002`, 5 for each of the ten operations, about half carrying a `changes` map) and 20 arithmetic corner cases (13 results, 7 `unrepresentable-value` refusals: the sequence-dependent bars 17, 18, 19 and 256-alternating examples, four coprime 12-digit tempos, wide-intermediate cases for grid, count, window, coincidence, phase, unphase, reexpress, locate and offset). Size 89,140 bytes (`outcomes-0-7.tsv` 10,043, `generated-0-7.jsonl` 79,097). The plan's size S (10 per operation) measured 124,771 bytes, over the 100,000-byte stop rule, so it was reduced to 5 per operation before capture and captured again. The replay (`compat_0_8`, 10 passed, 1 ignored capture) compares every result by byte length and SHA-256 and every error by exact text; it passes on the extracted build with no exception and ran inside `check.sh` step 4.

## Result 4: the 20,000-request comparison (one-off, zero committed bytes)

The release command line tool built from `1b32b28` and the one built from `1743b5f` (the candidate) gave **byte-identical stdout, stderr and exit status on all 20,000 seeded requests**: **0 mismatches, 0 timeouts**, 182 s with four workers. Seed `0xB5D1FF`; request-set SHA-256 `8b7d087da241099d4a75bbe1cc78bed7025d5f9c76d40d0c29454e670255122c` (reproduced by a second pilot run); 70 requests are the baseline lines, 218 are raw fixtures, 19,712 generated; all ten operations, versions 0.1 to 0.7; 14,556 results and 5,444 errors over 44 distinct code and rule pairs; about a quarter deliberately invalid. Answer digest of the candidate `6b93d377fe0f1bd0166850af8f03b8dca274cf52a29648fbc44ff1a7a0d8c931`. Script `construction/code-generation/differential.py` (uncommitted); the temporary worktree was removed.

## Result 5: the `check.sh` runtime miss (reported apart)

**32 min 02 s against the five-minute aim**, a measured miss, not a gate; the cause is not examined. Earlier Bolts: B4 30 min 02 s, B3 22 min 18 s. The slowest steps at `1743b5f`: step 4 13 min 51 s, 4b 6 min 32 s, 5 4 min 32 s, 4c 3 min 48 s. Nothing was dropped to save time.

## What must not change, proven by the tree

The git tree hashes of `crates/timetravel-contract/src` (`8ab97838`), `-cli/src` (`33d1142e`), `-bridge/src` (`0e5fe848`), `-viewer-core/src` (`e3ba5b0a`), `-viewer/src` (`68c73f25`) and `-viewer/tests` (`af26b9ce`) are the same at `1743b5f` as at `1b32b28`. `git diff 1b32b28 -- fixtures docs/schema docs/wire-reference.md` shows only the two new baseline files. The changed files outside the engine and the new crate are `Cargo.lock`, `Cargo.toml`, `README.md`, `docs/api.md`, `crates/timetravel-measure/{Cargo.toml,src/main.rs}`, `scripts/check.sh`, `scripts/verify-exact-example.sh`, the two baseline files and the checkpoint. The moved items diff as moves (`git diff -M`): bodies identical, apart from paths, imports, `#[doc(hidden)]` on the support tier and comments.

## Targeted results of the new work (on the commits that carried them)

| Evidence | Result |
|---|---|
| Red first (`c8ee0a1`): engine `tests/layout.rs`, the crate's `api_surface.rs` and `failure_conditions.rs`, `scripts/verify-exact-example.sh` | `layout` did not compile (no `layout`/`coprime` modules); the crate tests were validated against the old module under a temporary alias (16 and 22 passed, also under `force-wide`), the script failed (no crate) |
| U5 gate (`9f355c9`) | no `crate::` path or timeline word in `exact.rs`/`exact_wide.rs`; moved bodies identical; `layout` 12, `exact` 40, `timeline` 24, `timeline_map` 15, `count` 19, `api` 40, `generator` 42, `range` 18, `compat_0_2` to `compat_0_8`, `replay_0_5` to `replay_0_7`, `reference_model` 75 passed (8 ignored) |
| U6 (`968ab23`) | the crate's tests passed (5 unit, `api_surface` 16, `exact` 39, `failure_conditions` 22), also under `force-wide`; `cargo tree` num-bigint 0.5.1 only below `timetravel-exact`; `Cargo.lock` diff as planned |
| API, docs and example (`7183b97`, `55b3b67`, `1743b5f`) | 3 doctests (the crate-level one is `downstream.rs`); `cargo doc -D warnings` clean, no support-tier name in the docs; `bash scripts/verify-exact-example.sh` ok (a to d); support-tier names read from the crate (10) |
| Advisory review before the freeze | READY; 5 Minor findings fixed before the freeze; 1 Note (the untracked capabilities document) is the person's file |

## Measurements (reports, never gates; attributed to their commits)

- **Native** (`timetravel-measure`, release builds from `1b32b28` (base) and from `cd3075f`, whose code equals the frozen `1743b5f`; Apple M1 Pro, runs alone; case a is the typical grid request, 25,305 bytes, 500 runs after 100 warm-up, alternated three times). Case a, p50 / p95 in ms, base then candidate: 0.087 / 0.091 then 0.088 / 0.099; 0.088 / 0.102 then 0.086 / 0.090; 0.086 / 0.092 then 0.086 / 0.091 (target 50 ms: met by a wide margin). Heavy cases once each (50 runs after 10 warm-up), base then candidate: case c 193.257 / 207.495 then 192.906 / 205.955; case d 24.580 / 24.980 then 24.484 / 24.886; case h 4.480 / 4.612 then 4.735 / 5.100 (**about 6 percent slower at p50 and 10 percent at p95, one run, not repeated**).
- Node and compiled-Wasm timing, frame rate and the browser measurements were not re-run (no bridge source, contract or viewer change).

## Failures

None. No loop-back.
