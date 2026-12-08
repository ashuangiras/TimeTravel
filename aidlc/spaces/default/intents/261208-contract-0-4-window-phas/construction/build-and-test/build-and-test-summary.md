# Build and Test summary: TimeTravel contract 0.4

## Status

- **Tested commit:** `86903b38cd409204c722a3971cd828a8ad78d855` on branch `contract-0-4-window-phase` (merge base `main` at `dc25b11`).
- **Build:** success (workspace, release CLI, release Wasm bridge).
- **Tests:** `bash scripts/check.sh` PASSED at `86903b3` (3,351 test results passed, 0 failed, 69 ignored, 15 min 03 s); `bash scripts/check-recorded.sh` PASSED at `86903b3` (13 browser checks on recorded responses in headless Chrome, 5 min 04 s). The same two scripts also passed at `044847d` during Code Generation.
- **Coverage:** 97.75% lines (95.68% functions, 94.05% regions) at `86903b3`; the 80% floor is met and was not lowered.
- **Readiness:** build-ready yes; test-ready yes; deployment-ready not applicable (local delivery). The squash merge, the clean-delivery check on the exact squash commit and the push are pending and each needs the owner's separate approval.

## Test type inventory (Standard strategy)

| Type | File | Status |
|---|---|---|
| Build | `build-instructions.md` | written, run |
| Unit and contract tests | `code-generation/unit-test-instructions.md` | run (steps 4, 4b, 5 of `check.sh`) |
| Integration (library, CLI, compiled Wasm in Node) | `integration-test-instructions.md` | run |
| Performance, security | none written (Standard strategy); the native and Node/Wasm measurements are recorded in `test-results.md` as measurements, not tests | |

## Coverage expectations

80% line coverage for the engine, EngineApi, contract and decoder (project-wide floor, full-suite run). No per-Unit target (no Units).

## Target Verification Matrix

| Target ID | Source | Expected | Actual | Evidence | Owning Stage | Verdict |
|---|---|---|---|---|---|---|
| BT-1 | team.md Testing Posture; plan Testing Contract | 80% line-coverage floor on the full suite | 97.75% lines (95.68% functions, 94.05% regions) | `check.sh` step 5 at `86903b3`; `test-results.md` | build-and-test | Met |
| BT-2 | bugfix scope floor; plan Testing Contract | existing suite remains green; existing fixtures unchanged apart from the two approved | 3,351 test results passed, 0 failed; the only existing fixtures changed are `raw/version-99-0.json` and `raw/unsupported-version-0-9.json` | `check.sh` PASSED at `86903b3`; `git diff --name-status dc25b11 HEAD -- fixtures` | build-and-test | Met |
| BT-3 | bugfix scope floor (targeted regressions); approved compatibility scope | frozen 0.1, 0.2 and 0.3 records answered as recorded with the unsupported-version lines apart; replays equal apart from the version field; the excluded set asserted exactly and unchanged under its own version; prior-version gating exact | all pass on library, CLI and compiled Wasm; the five frozen files unchanged (hashes in `test-results.md`) | `compat`, `compat_0_2`, `compat_0_3`, `compat_0_4`, `agreement`, `matrix` (step 4c: 17 passed) | build-and-test | Met (for the frozen records and the specified replays; not a proof for every possible request) |
| BT-4 | team.md Testing Posture | cross-surface contract checks (library, CLI, Wasm bridge) automated | 73 result fixtures and 38 raw cases identical on every surface and equal to the committed files | `agreement`, `process`, `matrix` in steps 4, 4c, 5 | build-and-test | Met |
| BT-5 | team.md Testing Posture | one documented local command runs format, lint, build, tests, coverage | `bash scripts/check.sh` PASSED at `86903b3`; only the two approved edits to `check.sh` (`MATRIX_TEST_COUNT=17`, two record files in the required list) | `local-checks/check-sh-86903b3.log` | build-and-test | Met |
| BT-6 | approved plan (independent expectations) | every new fixture derived without the engine; a second independent model reproduces them | Python derivation committed at `1720fc2` before any engine commit; the Rust `BigRational` model reproduces all 73 result fixtures | `fixtures/derivation/`, `reference_model` at `86903b3` | build-and-test | Met |
| BT-7 | approved plan, M-1 (informational thresholds B1 = 1, 2, 5 ms; not gates) | native scheduling-preparation report: T1 and T2 apart, first-window misses at each B1, workload, machine, build profile, event counts, sample count, p50, p95, p99, worst | reported; T1 misses 0 of 1,000 at each B1; dense short windows miss 1 ms | `measurements/native-scheduling-0-4.md`, built from `aeaf67a`, engine sources unchanged at `86903b3` | build-and-test | Met (measurement reported; the thresholds are not gates; not re-measured at `86903b3`) |
| BT-8 | approved plan, M-2 | compiled-Wasm bulk measurements and response sizes, reported apart from the native results, every result equal to an independent recomputation | all six cases passed; 200,000-position response 51,381,004 bytes, linear memory 222.3 MiB | `measurements/node-wasm-bulk-0-4.md` (bridge from `aeaf67a`, script of `044847d`); first run lost to machine sleep and kept apart | build-and-test | Met (Node, not a browser) |
| BT-9 | Code Generation review R-03; owner request at the Code Generation approval | the anchor-first error order documented in the contract and pinned by a regression test with both the anchor and the cycle summary invalid, behaviour unchanged | documented in `docs/proposals/contract-0.4.md`, the contract summary and `docs/wire-reference.md`; two regression tests pass in steps 4, 4b and 5 | `86903b3`; `cycle.rs`, `coincidence.rs` | build-and-test | Met |
| BT-10 | team.md Testing Posture (browser acceptance); owner decision at the Code Generation gate | full Chrome viewer suite and browser latency on the rebuilt bridge | not run for 0.4; only the 13 recorded-mode checks ran in headless Chrome | `check-recorded.sh` at `86903b3`; see Known limitations | build-and-test | Unverified (browser gap only; stated at the gate) |
| BT-11 | plan Testing Contract ("run the selected tests in CI before merge") | CI execution before merge | not applicable: the plan runs no CI Pipeline; hosted CI is out of scope | `aidlc-state.md` plan | build-and-test | N/A |

## Known limitations and outstanding items

- **Unverified for 0.4:** the full Chrome viewer suite, browser latency, Safari, Firefox after B2, screen readers and VoiceOver, normal (non-headless) windows, a real trap outside headless Chrome and Node, and the 164-frame manual walkthrough. The viewer source is unchanged; the bridge module it loads changed. Node results are not browser evidence; the 13 recorded-mode checks are headless Chrome on one platform.
- **Pending at merge time:** `bash scripts/verify-clean-checkout.sh <exact squash commit>` with `Full run: yes` (this includes the clean-delivery smoke), and `check.sh` on the exact squash commit under the project's local pipeline rules. The squash commit does not exist yet. The squash merge and the push each need the owner's separate approval.
- **Measured miss, not a gate:** `check.sh` took 15 min 03 s at `86903b3` (19 min 29 s at `044847d`) against the five-minute aim; `check-recorded.sh` took 5 min 04 s.
- **Red-first evidence gap:** tests and implementation were committed together in `e615169` and `cb26fd7`; no red run is kept (see `test-results.md`).
- **Measurement attribution:** the native and Node/Wasm figures come from builds of the tree at `aeaf67a`, not from `86903b3`. They were not re-measured; the engine, contract, CLI, bridge and measurement-program sources are unchanged between `aeaf67a` and `86903b3`, and the changes since are listed in `test-results.md`. The first Node/Wasm run was stopped by machine sleep and is kept apart.
- **Measurement findings, not defects:** dense divisions miss the informational 1 ms threshold for a 100 ms window (1.76 ms p50) and a 1 s window (16.6 ms p50); single worst samples of about 100 ms (a 32-bar window, a T2 rebuild) have no established cause; the high-divisor `count` was measured only on whole-bar ranges; a 200,000-position response is 612.5% of the viewer worker's cap, so a viewer must use bounded windows or `count`.
- **One-off schema check:** the 0.4 schemas were checked once with `python3 -c` one-liners (no validator installed; keys and enums only), recorded in `docs/checkpoints/0-4-window-phase.md`; no validator or CI step is planned.
- **Open contract choice, now documented:** `unit-mix` is raised after every cycle length passes its own checks and before the anchor; the anchor is judged before the cycle summary or period.
- **Not built:** MIDI ticks, per-cycle anchors, pulse trains, cursors, a caller-defined minimum step, per-division counts, tempo and meter maps, viewer migration, audio playback, GPU work and GitHub Actions.
