# Checkpoint: B5, the public exact-arithmetic crate (U5 restructure, U6 extraction)

**Status: frozen candidate `1743b5f3aef013d2cfdeb6fc23bec42b4ceced25`; verified; waiting for the owner's approvals.** Base `main` = `origin/main` = `1b32b28da50bad72e1683e30ded895ce13db827f` (B4). Branch `b5-u5-u6-exact-crate`. The advisory review and its source fixes came before the freeze (below); `check.sh` and `check-recorded.sh` then ran once each on the frozen SHA. Every later commit changes documents and the intent record only. Nothing is merged or pushed. **Tier 2 is not recorded as complete by this document:** that happens in a separate closeout record after B5 reaches `origin/main`.

## What changed

* **One new workspace crate, `timetravel-exact`** (`crates/timetravel-exact`, `publish = false`, workspace version): the exact rational arithmetic (`ExactFraction`, `Num`, `ExactError`, `MAX_MAGNITUDE`, the hidden support types `FramePosition` and `SplitTime`, and the wide fallback in `wide.rs`, the only file that names num-bigint). `#![forbid(unsafe_code)]`.
* **The engine keeps the timeline logic.** `BarLayout`, `Location` (now `timetravel_engine::layout`) and the coprime counting (`timetravel_engine::coprime`) moved out of `exact.rs` first (U5), then the arithmetic moved to the crate (U6). `timetravel_engine::exact` no longer exists (it was documented as internal); a migration note is in `docs/api.md`.
* **No answer changed.** Contract 0.7, every wire answer, the fixtures, the schemas, the CLI, the bridge and the viewer are untouched in source. Outside the engine and the new crate only these changed: manifests and `Cargo.lock` (new package, moved edge), `scripts/check.sh` text and the new `scripts/verify-exact-example.sh`, the one import line in `crates/timetravel-measure/src/main.rs`, `README.md` and `docs/api.md`, the two new baseline fixtures, and this checkpoint.
* **Minimal public Rust API, two tiers.** Stable: `MAX_MAGNITUDE`, `ExactError`, `ExactFraction` (13 operations), `Num` (15 operations). Support (`#[doc(hidden)]`, no promise): `FramePosition`, `SplitTime`, `WIDE_FORCED`, and seven `Num` helpers the engine needs. Stability policy: pre-1.0, path or git-revision use inside this repository family, no registry publishing, stable-tier changes only with an owner-approved entry in `docs/api.md` ("Exact crate changes"). See the crate docs and `docs/api.md`.
* **`Num` failure conditions are documented apart from the size bound** (crate docs, `docs/api.md`, pinned by `tests/failure_conditions.rs`, 22 tests): `divided_by` fails on a zero divisor; `gcd` and `lcm` fail on a negative operand, then on zero; `plus`, `minus`, `times`, `negated`, `floor` and `ceil` return a `Result` but no input makes them fail in this version; only `to_fraction` applies the reduced-result bound.
* **Sequence-dependent refusal, recorded as an example and not a limit.** The bound applies to each reduced output component, so whether a result is refused depends on the numbers combined and the component asked for. With one-decimal tempos 100.0, 100.1, ... the start of bar 18 is exact and bar 19 is refused (its elapsed seconds need a numerator above 2^127 - 1); a 256-change map alternating 100.0 and 100.1 answers bar 257. 256 changes is an input limit. (Found while writing the tests: summed as a single fraction the bar lengths already refuse at 16 terms; the 17/18 boundary belongs to the resolved components, and both facts are pinned.)
* **One downstream example, three uses:** `crates/timetravel-exact/examples/downstream.rs` is the crate's example, its doctest (`include_str!`), and the program of a temporary standalone package (`scripts/verify-exact-example.sh`, registered as `check.sh` step 3d) whose only direct dependency is `timetravel-exact` by path.

## Commits (from `1b32b28`)

| Commit | What |
|---|---|
| `e093d1e` | Step 1: the frozen 0.7 baseline (`compat_0_8.rs`, `outcomes-0-7.tsv`, `generated-0-7.jsonl`), captured from the unchanged tree, hash-verified; first commit, no `src` change |
| `c8ee0a1` | Step 2: red tests (`tests/layout.rs`, the crate's `api_surface.rs` and `failure_conditions.rs`, `scripts/verify-exact-example.sh`) |
| `9f355c9` | Step 3, **U5**: `BarLayout`, `Location`, coprime counting moved into the engine's `layout.rs` and `coprime.rs` (one crate; U5 gate passed) |
| `968ab23` | Step 4, **U6**: the extraction into `crates/timetravel-exact` (renames and imports; `Cargo.lock`, `check.sh` text) |
| `7183b97` | Step 5: API tiers, crate docs, example, standalone-package check, `docs/api.md`, README |
| `9e29b2b` | comment wording after the move |
| `55b3b67` | review fixes (source and scripts): the `force-wide` proof in `check.sh` also covers the exact crate, the example check reads the support-tier names from the crate, the sum-versus-component refusal in the crate docs |
| `1743b5f` | review fixes (documents): README step list and cap, `docs/api.md`, this checkpoint. **The frozen, tested candidate** |

## Evidence so far (targeted, attributed to the commit that ran it)

* **U5 gate (at `9f355c9`):** `exact.rs` and `exact_wide.rs` have no `crate::` path and no timeline word; the moved bodies diff as identical; `layout` 12, `exact` 40, `timeline` 24, `timeline_map` 15, `count` 19, `api` 40, `generator` 42, `range` 18, `compat_0_2` to `compat_0_8` and `replay_0_5` to `replay_0_7` pass, `reference_model` 75 passed (8 ignored); fmt and clippy clean.
* **At `968ab23`:** `timetravel-exact` tests (5 unit, `api_surface` 16, `exact` 39, `failure_conditions` 22) pass with and without `force-wide`; `cargo tree` shows num-bigint 0.5.1 only below `timetravel-exact`; `Cargo.lock` differs only by the new package and the moved edge; `check.sh` steps 3 (marker checks) and 3b were run in isolation and pass.
* **At `7183b97`:** the three doctests pass (the crate-level one is `downstream.rs`); `cargo doc` with `-D warnings` is clean and shows none of the support-tier names; `bash scripts/verify-exact-example.sh` passes checks (a) to (d).

## The 0.7 baseline: size and the stop rule

The plan's size S (10 seeded requests per operation) measured **124,771 bytes**, over the 100,000-byte stop rule, so it was reduced to **5 per operation** before the capture and captured again: `outcomes-0-7.tsv` 10,043 bytes and `generated-0-7.jsonl` 79,097 bytes, **89,140 bytes for 70 cases** (50 generated, 20 arithmetic corner cases). The estimate (about 63 KB) was low because requests with `changes` are long (the 256-change corner alone is large). Test data is **2,945,311 of 3,000,000 bytes (54,689 spare)**; the cap is unchanged. The 20 corner cases include the sequence-dependent examples (bars 17, 18, 19; alternating 256) and wide-intermediate cases that fit or are refused.

## Advisory review (before the freeze)

One pass by the architect reviewer on the branch at `8f8106e`: **READY**, no Critical or Major finding, five Minor findings and one Note. The Minor findings were all fixed before the freeze (commits `55b3b67` and `1743b5f`): the refusal-of-a-sum wording in the crate docs and `docs/api.md`; the stale `force-wide` comment and a proof that now also covers the exact crate; the README step list and its stale 2,000,000-byte figure; the checkpoint's list of what changed outside the engine; the example check's support-tier list, now read from the crate. The Note (the untracked `docs/time-travel-capabilities.md` links to files that moved) is the person's file and stays out of the merge. Record: `construction/code-generation/reviews/review-01.md`.

## Results on the frozen SHA `1743b5f`

* **`check.sh`: PASSED in 32 min 02 s** (aim about 5 min: missed, cause not examined; step 4 13 min 51 s, 4b 6 min 32 s, 4c 3 min 48 s, 5 4 min 32 s; new step 3d 5 s). Line coverage **98.02 percent** (8,477 lines, 168 missed; regions 94.83, functions 96.77) against the 80 percent floor, now including `timetravel-exact` (`lib.rs` 97.60 and `wide.rs` 98.20 percent of lines). Test data **2,945,311 of 3,000,000 bytes** (54,689 spare).
* **`check-recorded.sh`: PASSED in 7 min 56 s**, browser step ran (headless Chrome); report `target/check-recorded/report-1743b5f-20261209T125420Z.txt`.
* **Pre/post differential (one-off, zero committed bytes):** the release command line tool built from `1b32b28` and the one built from `1743b5f` gave **byte-identical** stdout, stderr and exit status on **20,000 seeded requests** (seed `0xB5D1FF`; request-set SHA-256 `8b7d087d...255122c`; all ten operations, versions 0.1 to 0.7, 14,556 results and 5,444 errors over 44 distinct code and rule pairs, 25 percent deliberately invalid; includes the 70 baseline lines and 218 raw fixtures). Answer digest of the new build `6b93d377fe0f1bd0166850af8f03b8dca274cf52a29648fbc44ff1a7a0d8c931`. 0 mismatches, 0 timeouts, 182 s. Script `construction/code-generation/differential.py` (uncommitted); the temporary worktree was removed.
* **Trees that must not change:** the `src` trees of `timetravel-contract`, `-cli`, `-bridge`, `-viewer-core` and `-viewer` (and `crates/timetravel-viewer/tests`) have the same git tree hashes at `1743b5f` as at `1b32b28`; `git diff 1b32b28 -- fixtures docs/schema docs/wire-reference.md` shows only the two new baseline files. Outside the engine and the new crate, the changed files are `Cargo.lock`, `Cargo.toml`, `README.md`, `docs/api.md`, `crates/timetravel-measure/{Cargo.toml,src/main.rs}`, `scripts/check.sh`, `scripts/verify-exact-example.sh`, the two baseline files and this checkpoint.
* **Replay and agreement:** inside `check.sh` step 4 the frozen records `compat_0_2` to `compat_0_8` and `replay_0_5` to `replay_0_7`, the 821-request matrix (step 4c) and the four-surface agreement checks passed with no exception and no frozen file edited; the same engine and exact-crate tests also passed under `force-wide` (step 4b).
* **Standalone example:** `check.sh` step 3d passed (a standalone package with `timetravel-exact` as its only direct dependency builds offline and prints the three expected lines; num-bigint 0.5.1 only through the crate).

## Known limits carried

Runtime miss (32 min 02 s against the aim, a measured miss, not a gate); the 0.7 baseline was reduced to 5 requests per operation by the stop rule (70 cases, 89,140 bytes); browser behaviour is unchanged and unverified beyond headless Chrome (Safari, Firefox, screen readers, non-headless windows, a real trap outside Chrome and Node, the 164-frame walkthrough); the two 0.7 schemas and the viewer are untouched, so their earlier limits stand (the schemas are checked by no committed test).

## Not in this delivery

Viewer adoption (its own decision, with WebAssembly-size and latency measurements first), publishing the crate, a facade crate, `#[non_exhaustive]` on `ExactError`, any wire change, the Tier 2 closeout. Browser behaviour is unchanged and unverified as before; the browser step of `check-recorded.sh` runs in headless Chrome only.
