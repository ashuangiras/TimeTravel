# Build and Test summary: TimeTravel B5, the public exact-arithmetic crate (U5, U6)

## Status

- **Tested commit:** `1743b5f3aef013d2cfdeb6fc23bec42b4ceced25` on `b5-u5-u6-exact-crate` (base `main` = `origin/main` = `1b32b28`). `check.sh` and `check-recorded.sh` ran on it once each, after the advisory review and its fixes.
- **Branch head:** `cd3075f1a78aac74b0778623ec0f8d757c7c5deb`. Confirmed before reuse: `git diff 1743b5f cd3075f -- . ':!aidlc'` is one file, `docs/checkpoints/b5-u5-u6-exact-crate.md` (+18, -3), and no file under `crates`, `scripts`, `fixtures`, `Cargo.toml`, `Cargo.lock` or `docs/schema` differs. The owner asked for the results to be reused, so nothing was rerun for this gate.
- **Build:** success.
- **Tests:** `bash scripts/check.sh` PASSED at `1743b5f` (32 min 02 s); `bash scripts/check-recorded.sh` PASSED at `1743b5f` (7 min 56 s, browser step in headless Chrome).
- **Coverage:** 98.02 percent lines (8,477 lines, 168 missed) for the exact crate, engine, EngineApi, shared contract and decoder; the 80 percent floor is met and was not lowered.
- **Readiness:** build-ready yes; test-ready yes; deployment-ready not applicable (local delivery). The squash merge, the clean-delivery check on the exact squash commit (`Full run: yes` required) and the push are pending; each needs the owner's separate approval. Tier 2 is **not** recorded as complete by this stage: the closeout record is separate, after B5 reaches `origin/main`.

## Evidence kept separate (as the owner asked)

| Result | What it is | Attributed to |
|---|---|---|
| **The 70-case 0.7 baseline** | frozen first, from the unchanged tree: 50 seeded requests (5 for each of the ten operations) and 20 arithmetic corner cases, 89,140 bytes (`fixtures/compat/outcomes-0-7.tsv` 10,043 + `generated-0-7.jsonl` 79,097); the size-S first try (124,771 bytes) exceeded the 100,000-byte stop rule, so it was reduced to 5 per operation before capture; replays equal in `compat_0_8` (10 passed) | captured at `e093d1e`; replayed inside `check.sh` at `1743b5f` |
| **The 20,000-request comparison** | the release CLI built from `1b32b28` against the one built from `1743b5f`: byte-identical stdout, stderr and exit status, **0 mismatches**, 0 timeouts; 14,556 results, 5,444 errors over 44 code and rule pairs; digest `6b93d377...c931` | one-off, on the frozen candidate; script `differential.py` (uncommitted) |
| **The `check.sh` runtime miss** | 32 min 02 s against the five-minute aim (B4: 30 min 02 s; B3: 22 min 18 s); cause not examined; a measured aim, not a gate | `1743b5f` |

## Test type inventory (Minimal strategy, `bugfix` floor, custom ordering)

| Type | File | Status |
|---|---|---|
| Build | `build-instructions.md` | written; build ran inside both full checks |
| Unit, contract and cross-surface tests | `code-generation/unit-test-instructions.md` | run inside `check.sh` steps 3d, 4, 4b, 4c, 5 at `1743b5f` |
| Integration, performance, security instruction files | none written (Minimal strategy); the native timing comparison is recorded in `test-results.md` as a measurement | |

## Coverage expectations

80 percent line coverage for the exact crate, engine, EngineApi, shared contract and decoder (project-wide floor, full-suite run). No per-Unit target (no Units).

## Target Verification Matrix

| Target ID | Source | Expected | Actual | Evidence | Owning Stage | Verdict |
|---|---|---|---|---|---|---|
| BT-1 | team.md Testing Posture; plan Testing Contract | 80 percent line-coverage floor on the full suite, now including `timetravel-exact` | 98.02 percent lines (8,477 lines, 168 missed); `timetravel-exact` `lib.rs` 97.60, `wide.rs` 98.20 | `check.sh` step 5 at `1743b5f`; `test-results.md` | build-and-test | Met |
| BT-2 | `bugfix` scope floor | existing suite stays green; targeted regressions present | all `check.sh` steps passed; red tests written first and green after: `layout` 12, crate `api_surface` 16 and `failure_conditions` 22, the standalone-example script | `test-results.md`; `code-generation/red-green-evidence.md` | build-and-test | Met |
| BT-3 | approved plan (compatibility) | frozen records and hashes untouched; every record replays with no exception | `compat_0_2` to `compat_0_8` and `replay_0_5` to `replay_0_7` pass; no frozen file edited; the 821-request matrix (step 4c) passes | `check.sh` steps 4 and 4c at `1743b5f` | build-and-test | Met |
| BT-4 | approved plan (frozen 0.7 baseline first) | captured from the unchanged tree, hash-verified, in the first commit, within the cap | 70 cases, 89,140 bytes, four `src` tree hashes checked at capture, committed first (`e093d1e`) with no `src` change | `compat_0_8.rs`; `fixtures/compat/outcomes-0-7.tsv` | build-and-test | Met |
| BT-5 | approved plan (unchanged behaviour) | the base and the candidate CLI give identical answers on 20,000 seeded requests | 0 mismatches, 0 timeouts (stdout, stderr, exit status) | `differential.py`; `test-results.md` | build-and-test | Met |
| BT-6 | approved plan (what must not change) | contract, CLI, bridge, viewer-core and viewer `src` trees, fixtures (apart from the two baseline files), schemas and `wire-reference.md` unchanged | identical git tree hashes at `1743b5f` and `1b32b28`; `git diff 1b32b28 -- fixtures docs/schema docs/wire-reference.md` shows only the two baseline files | `test-results.md` | build-and-test | Met |
| BT-7 | team.md Testing Posture | cross-surface checks (library, CLI, Wasm bridge) automated | `agreement` and the 821-request matrix, four-surface, pass inside `check.sh` | `check.sh` steps 4 and 4c | build-and-test | Met |
| BT-8 | team.md Testing Posture | one documented local command runs format, lint, build, tests, coverage | `bash scripts/check.sh` PASSED at `1743b5f`, now with the exact crate in its package lists, step 3b confining num-bigint to `timetravel-exact`, and new step 3d | `check.sh` at `1743b5f` | build-and-test | Met |
| BT-9 | approved plan (public API and its promises) | two tiers as planned; the stable tier documented; the two failure tables (operation faults apart from the size bound) pinned by tests; the downstream example verified from a standalone package | stable and support tiers match the plan; `failure_conditions` 22 tests; 3 doctests (the crate-level one is `downstream.rs`); `cargo doc -D warnings` clean with no support-tier name in the docs; `check.sh` step 3d: one direct dependency, no support-tier name, three expected lines, num-bigint only through the crate | `check.sh` step 3d; crate tests; Code Generation review | build-and-test | Met |
| BT-10 | NFR3.5 / NFR10.9 (force-wide leaves no trace in a shipped build) | the marker proofs hold, now also covering the exact crate | `check.sh` step 3 (shipped outputs have no marker, control builds do; the feature listing now checks the engine and the exact crate) and step 4b (engine and exact tests with `force-wide`) pass | `check.sh` at `1743b5f` | build-and-test | Met |
| BT-11 | approved plan (data cap) | test data at most 3,000,000 bytes | 2,945,311 bytes (54,689 spare) | `check.sh` step 3c | build-and-test | Met |
| BT-12 | project.md (50 ms p95 target) | typical grid request p95 under 50 ms; measured, not a gate | native case a p95 0.090 to 0.102 ms on the base and 0.090 to 0.099 ms on the candidate (see `test-results.md`) | `test-results.md` | build-and-test | Met |
| BT-13 | team.md Testing Posture (browser acceptance) | browser behaviour in a real browser | not run beyond headless Chrome: the viewer, bridge source and wire contract are unchanged; the recorded-mode browser step of `check-recorded.sh` ran in headless Chrome at `1743b5f` | `check-recorded.sh` at `1743b5f` | build-and-test | Unverified (said at the gate; the only gap is that no new browser behaviour exists to test) |
| BT-14 | plan Testing Contract ("CI before merge") | CI execution before merge | not applicable: the plan runs no CI Pipeline (`ci-pipeline` is `SKIP`); hosted CI is out of scope | `aidlc-state.md` | build-and-test | N/A |

## Known limitations and outstanding items

- **Runtime miss, not a gate.** `check.sh` took 32 min 02 s against the five-minute aim; the cause is not examined. `check-recorded.sh` took 7 min 56 s.
- **Baseline size.** The 0.7 baseline is 5 requests per operation plus 20 corner cases (the stop rule fired once); breadth beyond it comes from the older records, the 821-request matrix and the 20,000-request comparison, which commits no data.
- **Native timing, case h.** One heavy-case run (case h, 1.55 MB response) read about 6 percent slower at p50 and 10 percent slower at p95 on the candidate (4.735 / 5.100 ms against 4.480 / 4.612 ms); case a, c and d show no difference. A single run, not repeated; a measurement, not a gate (see `test-results.md`).
- **Fixture headroom.** 54,689 bytes of the 3,000,000-byte cap; a later Bolt that adds more needs an owner decision.
- **Unverified:** browser behaviour beyond headless Chrome (Safari, Firefox after B2, screen readers and VoiceOver, normal non-headless windows, a real trap outside headless Chrome and Node, the 164-frame walkthrough). The two 0.7 schemas are still checked by no committed test (unchanged by this work).
- **Support tier.** `FramePosition`, `SplitTime`, `WIDE_FORCED` and seven `Num` helpers are public for the engine's sake with no promise; the `Result`-returning `Num` operations that "never fail in this version" keep their `Result` type.
- **Source break (documented):** `timetravel_engine::exact` no longer exists (it was documented as internal); migration note in `docs/api.md`.
- **Pending at merge time:** the comparison of the squash commit with the tested commit `1743b5f` (reuse of `check.sh` and `check-recorded.sh` only if the differences are the approved documentation and intent records; otherwise stop and show the diff); `bash scripts/verify-clean-checkout.sh <exact squash commit>` with `Full run: yes`; then push, each on the owner's separate approval. Then, separately, the Tier 2 closeout record.
- **Not built:** viewer adoption of the crate, publishing it, a facade crate, `#[non_exhaustive]` on `ExactError`, any wire change.
