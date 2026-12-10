# Build and Test summary: contract 0.8, pulse trains (A2)

## Overall status

**Build: success. Tests: passed. Every applicable target `Met`.** Candidate for approval: `fe823b0f70111c5a52449974aeb491a7790fffe3` on branch `a2-pulse-trains`, 82 files changed from `a54f9f4` (`origin/main`). Full-check and differential evidence is attributed to the frozen code `6e84039`, the targeted results to `8943501`, and the final documents-only change to `fe823b0` (see `test-results.md`, "Attribution").

Prerequisites: the pinned toolchain of `rust-toolchain.toml` and `bash scripts/setup-tools.sh` (done); no new dependency.

## Test type inventory (Standard strategy)

| Type | File or command |
|---|---|
| Build | `build-instructions.md` |
| Unit, contract, engine, property and compatibility tests | the unit test instructions of Code Generation (`construction/code-generation/unit-test-instructions.md`); results in `test-results.md` |
| Integration (cross-surface agreement, cross-unit) | `integration-test-instructions.md` |
| Independent oracle comparison, 0.8 schema validation | `oracle_compare.py`, `validate_schemas_0_8.py` (this folder) |
| Performance, security | none generated: the Standard strategy does not call for them, the plan runs no Performance Validation stage, and no NFR artifact exists for this bugfix-scope build |

## Coverage expectations

Project: 80% line coverage scoped to the engine (exact arithmetic, engine, EngineApi, shared contract, decoder), measured by the full-suite command of `check.sh` step 5: 97.89% on `6e84039`. The unit (this build is zero-Unit, one stage-level record) has no separate coverage target.

## Target Verification Matrix

| Target ID | Source | Expected | Actual | Evidence | Owning Stage | Verdict |
|---|---|---|---|---|---|---|
| TC-1 scope floor: existing suite stays green | Testing Contract, `scope_floor` | no failing existing test | 1,871 passed, 0 failed (1,869 on `6e84039`) | `cargo test --workspace --locked --no-fail-fast` on `fe823b0`; `check.sh` step 4 on `6e84039` | build-and-test | Met |
| TC-2 scope floor: targeted regression for the change | Testing Contract, `scope_floor` | tests that fail without the change | 8 new test files (contract 38, engine 101) plus 6 agreement and 4 fixture tests; the red tests of commit C1 failed before C2 and C3 | `test-results.md`, "Tests"; code-summary commits C1 to C4 | build-and-test | Met |
| TC-3 Standard strategy volume | Testing Contract, `strategy_volume` | five to eight tests per component, unit plus integration at key boundaries | contract decoder 38, engine entry points 101, cross-surface 6 and fixtures 4; boundaries: the four surfaces, the 0.1 to 0.7 gates, the limits | `test-results.md` | build-and-test | Met |
| TP-1 coverage floor | `team.md` Testing Posture; project rules | 80% line coverage, engine scope | 97.89% (regions 94.73%, functions 96.50%) | full-suite `check.sh` step 5 on `6e84039` (reused by instruction; `git diff 6e84039..fe823b0` touches no production file) | build-and-test | Met |
| TP-2 approved acceptance checks, independent of the percentage | `team.md` Testing Posture; design cases PT, PX, CL, CU, PC, PV, PG, GV | every case passes | all cases run: `pulses.rs`, `pulses_order.rs` (25 competing-error rows), `pulses_gate.rs`, `pulses_decode.rs`, fixtures and agreement; PT2, PT13 and GV1 literals equal the oracle field by field | `test-results.md`, "Oracle comparison" (`oracle_compare.py`, exit 0) | build-and-test | Met |
| TP-3 cross-surface contract checks automated | `team.md` Testing Posture | library, CLI and WebAssembly bridge agree | 57 agreement tests passed, including PT1, PT2, PT13, GV1, PT8b, CL4, the limit refusal, PC3 and the legacy gates, on all four surfaces (compiled bridge run in Node) | `cargo test -p timetravel-cli --test agreement` on `8943501` and `fe823b0` | build-and-test | Met |
| TP-4 one documented local command | `team.md` Testing Posture | `scripts/check.sh` runs format, lint, build, tests, coverage and passes | passed | `check.sh` on `6e84039`; to be run again on the exact squash commit before the push request | build-and-test | Met |
| TP-5 clippy warnings fail | `team.md` Code Style | no warning | clean (workspace, force-wide, and the CLI crate on `8943501`) | `check.sh` steps 2 and 2b on `6e84039`; targeted clippy on `8943501` | build-and-test | Met |
| TP-6 browser acceptance manual checklist | `team.md` Testing Posture | run in Chrome, Firefox and Safari; record versions; mark the rest unverified | not applicable to this change: no viewer, viewer-core or bridge-source logic changed (tree hashes equal to `a54f9f4`); the earlier unverified items are unchanged | `git rev-parse` tree hashes (checkpoint, "No viewer change") | build-and-test | N/A (no browser behaviour changed) |
| PR-1 compatibility 0.1 to 0.7 | design section 10; `project.md` U1-to-U2 compatibility rule | every earlier request gives its recorded answer | frozen records untouched (SHA-256 pinned in `pulses_compat.rs`); replay under original versions and rewritten to 0.8 pass; differential 0 differences over 20,000 requests | `check.sh` on `6e84039`; `differential-a54f9f4.py` | build-and-test | Met |
| PR-2 0.8 JSON Schemas | design section 7; plan Step 3 | the schemas accept every valid 0.8 request and answer and refuse the invalid ones | 84 requests and 90 outcomes accepted; 6 refusals as intended | `validate_schemas_0_8.py` on `fe823b0`, `test-results.md` | build-and-test | Met |
| PR-3 test data cap | `scripts/check.sh` step 3c; project rules | at most 3,000,000 bytes | 2,990,126 bytes (9,874 spare) | step 3c on `6e84039`; the same measurement on `fe823b0` (no fixture changed after) | build-and-test | Met |
| PR-4 fixture additions stop rule | Code Generation plan | at most 45,000 bytes added since `a54f9f4` | 44,815 bytes | step 3c method; manual measurement, not enforced by `check.sh` | build-and-test | Met |
| PR-5 viewer and exact crates unchanged | design scope | tree hashes equal `a54f9f4` | equal for viewer, viewer-core, exact and measure | `git rev-parse <rev>:crates/<name>` | build-and-test | Met |
| CI-1 run the selected tests in CI before merge | Testing Contract / memory note | applies only when the plan runs CI Pipeline | the plan runs no CI Pipeline (`ci-pipeline` is `SKIP`); the local pipeline rules (`check.sh` on the exact squash commit) apply and are scheduled | `aidlc-state.md`, Stages to Skip | n/a | N/A (the plan runs no CI Pipeline) |

Measured aims that are not quality targets of this build, reported under limitations and not in the matrix: the five-minute `check.sh` aim, 50 ms p95 for the typical grid request and 60 FPS for pan and zoom (the grid path and the viewer are unchanged).

## Readiness assessment

- **Build-ready:** yes.
- **Test-ready:** yes; no test written by this work is skipped or ignored.
- **Deployment-ready:** not applicable (local delivery; no hosting or publishing is planned). The squash merge and the push are separate approvals; after merge approval, `check.sh` and `verify-clean-checkout.sh` run on the exact squash commit and `Full run: yes` is confirmed before the push request.

## Known limitations and outstanding items

1. **Runtime miss, measured.** `check.sh` took 23 min 18 s against the five-minute aim (earlier runs 6 to 8 minutes); step 4c alone took 3 min 23 s against about 1 min. The rest of the increase is not explained. Each later squash commit runs it.
2. **Fixture headroom.** 9,874 bytes remain under the 3,000,000-byte cap; only the cap is enforced. Cases were moved to run time (PT2, PT13 and GV1 as run-time cross-surface cases; the 400/3 probe's result derived at run time from the 0.7 fixture).
3. **Plan-record discrepancies, noted without editing the reviewed plan:** (a) the plan's step checkboxes (Steps 1 to 14) are still unchecked although Steps 1 to 14 are done; (b) its Revision 1 Step 13 gives 82 and 83 changed files where git reports 81 at `6e84039` and 82 with the checkpoint document (and 82 at `fe823b0`). The code summary states the correct counts. A third, already documented, difference: the plan's summary names 13 committed success fixtures, 5 were committed (code summary, deviation 1).
4. **Unverified browser and platform items** unchanged by this work: Safari, Firefox after B2, VoiceOver and other screen readers, normal non-headless windows, a real trap outside headless Chrome and Node, the 164-frame walkthrough, other platforms; all browser evidence is headless Chrome 158.
5. **Full-check evidence is attributed to `6e84039`** and was not re-run here; the exact-squash-commit run is the pipeline's rule.
