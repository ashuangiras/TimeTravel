# Build and Test summary: TimeTravel contract 0.7 (B4, tempo and meter maps)

## Status

- **Tested commit:** `f0762fab004e2b1e4965337b8670e100dcd66c7c` on `b4-u3-u4-tempo-meter-maps-0-7` (base `main` at `bc36cfe`). Both full checks ran on it, once each.
- **Branch head:** `4d92ad1f921ff4a40d7b2c6e1b00457eef3b56ad`. Its non-record diff from `f0762fa` is three files: the checkpoint document, one wire-reference line and three added tests in `crates/timetravel-engine/tests/maps.rs` (revision R1). No source, fixture, script or schema file changed.
- **Attribution kept apart.** The full-check results (`check.sh`, `check-recorded.sh`, coverage, the data total, the replay and agreement counts) belong to `f0762fa`. The R1 results (the `maps` suite at 59 of 59, `cargo fmt --check`, `cargo clippy -p timetravel-engine --locked --tests -- -D warnings`) belong to `4d92ad1`. Nothing was rerun for this gate (owner instruction, 2026-12-09).
- **Build:** success (the runs below built the workspace, the release CLI, the release Wasm bridge and the viewer).
- **Tests:** `bash scripts/check.sh` PASSED at `f0762fa` (30 min 02 s); `bash scripts/check-recorded.sh` PASSED at `f0762fa` (7 min 49 s, browser step in headless Chrome).
- **Coverage:** 97.94 percent lines for the engine, EngineApi, contract and decoder (8,477 lines, 175 missed); the 80 percent floor is met and was not lowered.
- **Readiness:** build-ready yes; test-ready yes; deployment-ready not applicable (local delivery). The squash merge, the clean-delivery check on the exact squash commit (`Full run: yes` required) and the push are pending; each needs the owner's separate approval.

## Test type inventory (Minimal strategy, `bugfix` floor, custom ordering)

| Type | File | Status |
|---|---|---|
| Build | `build-instructions.md` | written; build ran inside both full checks |
| Unit, contract and cross-surface tests | `code-generation/unit-test-instructions.md` | run inside `check.sh` steps 4, 4b, 4c, 5 at `f0762fa`; the three R1 tests run at `4d92ad1` |
| Integration, performance, security instruction files | none written (Minimal strategy); native and Node/Wasm measurements are recorded in `test-results.md` as measurements | |

## Coverage expectations

80 percent line coverage for the engine, EngineApi, shared contract and decoder (project-wide floor, full-suite run). No per-Unit target (no Units).

## Target Verification Matrix

| Target ID | Source | Expected | Actual | Evidence | Owning Stage | Verdict |
|---|---|---|---|---|---|---|
| BT-1 | team.md Testing Posture; plan Testing Contract | 80 percent line-coverage floor on the full suite | 97.94 percent lines (8,477 lines, 175 missed) | `check.sh` step 5 at `f0762fa`; `test-results.md` | build-and-test | Met |
| BT-2 | `bugfix` scope floor | existing suite stays green; targeted regressions present | all `check.sh` steps passed at `f0762fa`; red tests (`changes`, `maps`, `timeline_map`) written first and green after the behaviour; the R1 regression tests pass at `4d92ad1` | `test-results.md`; `code-generation/red-green-evidence.md` | build-and-test | Met |
| BT-3 | approved plan (compatibility) | frozen records and hashes untouched; the five replay classes inventoried apart; original-version replay and rewritten-version replay both pass | the 0.6 baseline (329 cases, 137,055 bytes) was added first; 0.1 to 0.6 records unchanged; 1,939 lines rewritten to 0.7 and equal; L 8, A 2, G 9 (14 as the plan words it), P 54, C 30 compared apart; the 30 captured 0.6 `changes` requests return the recorded 0.6 `unknown-field` as written | `compat_0_2` to `compat_0_7`, `replay_0_7.rs`, `matrix.rs`; `test-results.md` | build-and-test | Met |
| BT-4 | team.md Testing Posture | cross-surface checks (library, CLI, Wasm bridge) automated | 67 grid and ops fixtures, 41 raw cases and the 30 `changes` probes identical on library (decoded and typed), real CLI, bridge text entry and compiled Wasm (`agreement`, 51 tests); the 821 matrix requests at 0.7 in four variants (27 matrix tests) | `agreement.rs`, `fixtures.rs`, `matrix.rs` in steps 4 and 4c at `f0762fa` | build-and-test | Met |
| BT-5 | team.md Testing Posture | one documented local command runs format, lint, build, tests, coverage | `bash scripts/check.sh` PASSED at `f0762fa`; edits to it: cap 3,000,000, `MATRIX_TEST_COUNT` 27, the new data files registered | `check.sh` at `f0762fa` | build-and-test | Met |
| BT-6 | approved plan (independent expectations) | every new fixture and the new regression derived without the engine | `model_0_7.py` first reproduced 200 recorded 0.6 results byte for byte and derived the fixtures and probe expectations; one wrong hand-derived red-test constant was corrected after an independent Python check; the three R1 tests use values from `remainder-threshold.py` (Python fractions) | `fixtures/derivation/`; `code-generation/remainder-threshold.py`; review `review-02.md` re-derived them | build-and-test | Met |
| BT-7 | approved plan (data cap) | test data at most 3,000,000 bytes | 2,856,171 bytes (143,829 spare); the R1 tests add no counted bytes (`.rs` files are not counted and R1 adds no fixture); re-counted at `4d92ad1` with the `check.sh` function: 2,856,171 | `check.sh` step 3c at `f0762fa`; a count at `4d92ad1` | build-and-test | Met |
| BT-8 | project.md (50 ms p95 target) | typical grid request p95 under 50 ms; measured, not a gate | native case a p95 0.103 to 0.106 ms (0.103 to 0.110 on `main`) | `test-results.md` | build-and-test | Met |
| BT-9 | approved plan (map cost, far versus near) | a 256-change map costs the same at the far end as at bar 1; measured apart for benign and high-entropy maps | benign Node/Wasm: about 2.4 ms for 256 changes at bar 1 and at bar 999,000; reviewer's high-cost case reported separately (0.41 s, release CLI, one run, not reproduced) | `code-generation/measure-wasm-maps.mjs`; `test-results.md` | build-and-test | Met (a measurement, not a gate) |
| BT-10 | approved plan (lookup refactor) | the internal `TimelineMap` changes no answer before the wire changes | commit `4f35490`: every frozen record, the 0.6 baseline and the 95 contract-0.6 fixtures equal byte for byte; `reference_model` green | `code-generation/red-green-evidence.md` | build-and-test | Met |
| BT-11 | owner decision, 2026-12-09 | exact refusal (`unrepresentable-value`) for a required result above 2^127 - 1; no approximation; a wide intermediate alone never refuses | implemented; pinned by the 16-segment and 4-coprime fixtures and, at `4d92ad1`, by the one-decimal tests (bar 18 answers, bar 19 refused at `points[18]`; 256 alternating changes answer bar 257) | `maps.rs` 59 of 59; `docs/wire-reference.md` | build-and-test | Met |
| BT-12 | team.md Testing Posture (browser acceptance) | browser behaviour of 0.7 in a real browser; 60 FPS pan and zoom | not run: the viewer is unchanged and still sends 0.1 decimal requests, so no 0.7 browser path exists; only the recorded-mode browser step of `check-recorded.sh` ran, in headless Chrome at `f0762fa`; frame rate not re-measured | `check-recorded.sh` at `f0762fa` | build-and-test | Unverified (said at the gate; the only gap is that no 0.7 browser path exists to test) |
| BT-13 | plan Testing Contract ("CI before merge") | CI execution before merge | not applicable: the plan runs no CI Pipeline (`ci-pipeline` is `SKIP`); hosted CI is out of scope | `aidlc-state.md` | build-and-test | N/A |

## Known limitations and outstanding items

- **Original-version-only replay cases.** Of the 1,409 recorded lines not rewritten to 0.7, 1,235 are covered at 0.7 by another test (821 matrix lines by the matrix variants, 414 repeated 0.2 lines by the 0.2 rewrite). **174 have no 0.7 rewrite comparison** and are covered only by original-version replay: 133 distinct cases (raw 61, inverse 23, inverse-locate 46, viewer 2, oversized request 1) plus 41 lines that list the 0.2 inverse and raw cases again in the 0.3 record.
- **Schema check limitation.** `docs/schema/request-0.7.schema.json` and `outcome-0.7.schema.json` are checked by no committed test or tool (no validator is installed). A one-off hand-written script (`check-schemas-0-7.py`) accepted the 67 grid and ops fixtures and the other inputs listed in the wire reference; it is not part of `check.sh`.
- **Runtime miss, not a gate.** `check.sh` took 30 min 02 s at `f0762fa` (22 min 18 s in B3; about 7 to 8 minutes on earlier `main`) against the five-minute aim; the cause is not examined. `check-recorded.sh` took 7 min 49 s.
- **Exact-refusal reach** (accepted by the owner, 2026-12-09). 256 changes is an input limit only; the refusal point depends on the number of distinct tempos: reviewer evidence from one run refuses at 30 distinct integer tempos or 18 distinct one-decimal tempos; the one-decimal point is now pinned by run-time tests. Raising the reach needs a different representation of bar starts, a later increment.
- **High-entropy map cost.** About 0.41 s for a one-frame `count` over a 256-entry map of distinct 12-digit ratio tempos (reviewer, release CLI, one run, not reproduced); reported apart from the benign benchmark.
- **Fixture headroom.** 143,829 bytes of the 3,000,000-byte cap; a later Bolt that adds more needs an owner decision.
- **Unverified:** browser behaviour for 0.7 (no viewer path), Safari, Firefox after B2, screen readers and VoiceOver, normal non-headless windows, a real trap outside headless Chrome and Node, the 164-frame manual walkthrough. All browser evidence is headless Chrome only; the Node/Wasm benchmark is Node evidence, not browser evidence.
- **Typed Rust API source break** (accepted): every Rust caller of the typed entries adds `changes: Vec::new()`; migration note in `docs/api.md`; crate versions unchanged and the request structs are not `#[non_exhaustive]` (owner kept this policy).
- **Pending at merge time:** the comparison of the squash commit with the tested commit `f0762fa` (reuse of `check.sh` and `check-recorded.sh` only if the differences are the approved tests, documentation and intent records); `bash scripts/verify-clean-checkout.sh <exact squash commit>` with `Full run: yes`; then push, each on the owner's separate approval.
- **Not built:** tempo ramps, sample-rate changes, viewer adoption of `changes`, the public exact-arithmetic crate, a wider output bound.
