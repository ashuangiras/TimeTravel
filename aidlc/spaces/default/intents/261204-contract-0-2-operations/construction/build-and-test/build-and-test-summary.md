# Build and Test summary: TimeTravel contract 0.2

## Status

- **Build:** success at `1311a65` (workspace, release CLI, release Wasm bridge).
- **Tests:** `bash scripts/check.sh` PASS (2,323 passed, 0 failed, 9 min 03 s); `bash scripts/check-recorded.sh` PASS (13 browser checks on recorded responses).
- **Coverage:** 97.58% lines; the 80% floor is met and was not lowered.
- **Readiness:** build-ready yes; test-ready yes; deployment-ready not applicable (local delivery; the squash merge and `verify-clean-checkout.sh` on the exact squash commit are pending and need the owner's separate approval).

## Test type inventory (Standard strategy)

| Type | File | Status |
|---|---|---|
| Build | `build-instructions.md` | written, run |
| Unit and contract tests | `code-generation/unit-test-instructions.md` | run (steps 4, 4b, 5 of `check.sh`) |
| Integration (library, CLI, compiled Wasm in Node) | `integration-test-instructions.md` | run |
| Performance, security | none written: Standard strategy; the Wasm batch measurement is recorded in `test-results.md` as a measurement |  |

## Coverage expectations

80% line coverage for the engine, EngineApi, contract and decoder (project-wide floor, full-suite run). No per-Unit target (no Units).

## Target Verification Matrix

| Target ID | Source | Expected | Actual | Evidence | Owning Stage | Verdict |
|---|---|---|---|---|---|---|
| BT-1 | team.md Testing Posture; plan Testing Contract | 80% line coverage floor on the full suite | 97.58% lines (95.22% regions, 96.06% functions) | `check.sh` step 5 at `1311a65`; `test-results.md` | build-and-test | Met |
| BT-2 | bugfix scope floor; plan Testing Contract | existing suite remains green | 2,323 passed, 0 failed; existing fixtures unchanged except `raw/version-99-0.json` | `check.sh` PASS; `git diff 1e5d6a6 HEAD` over existing fixtures | build-and-test | Met |
| BT-3 | bugfix scope floor (targeted regressions); approved verification scope | 0.1 baseline match, `version-99-0` apart, 0.2 replays, RS5, 20 inverse pairs, 0.1 request with `operation` refused | all pass on library, CLI and compiled Wasm; baseline unchanged (SHA-256 `603067c6...231f7d`) | `compat_0_2`, `compat`, `agreement`, `matrix` (step 4c: 10 passed), `operations`, `inverse` | build-and-test | Met |
| BT-4 | team.md Testing Posture | cross-surface contract checks (library, CLI, Wasm bridge) automated | `agreement` 23 tests and `matrix` 10 tests run in `check.sh` | steps 4, 4c, 5 | build-and-test | Met |
| BT-5 | team.md Testing Posture | one documented local command runs format, lint, build, tests, coverage | `bash scripts/check.sh` PASS, only the two approved edits | `test-results.md` | build-and-test | Met |
| BT-6 | approved verification scope (D11) | 10,000-point, eight-rate batch through the compiled Wasm bridge: success, all results present, actual size and memory reported apart from estimates | succeeded twice; 10,000 points and 80,000 conversions equal to an independent BigInt recomputation; response 13,002,076 B; linear memory 75.06 MiB (above the 53.3 to 69.4 MiB inference); Node, not a browser | `measure/batch-wasm.mjs` output recorded in `test-results.md` | build-and-test | Met |
| BT-7 | team.md Testing Posture (browser acceptance); owner decision at the Code Generation gate | Chrome viewer suite and browser latency on the rebuilt bridge | not run for 0.2 (owner accepted recording as unverified); only recorded-response browser checks ran (13 passed) | `check-recorded.sh` report; see Known limitations | build-and-test | Unverified (browser gap only; stated at the gate) |
| BT-8 | plan Testing Contract ("run the selected tests in CI before merge") | CI execution before merge | not applicable: the plan runs no CI Pipeline | `aidlc-state.md` plan | build-and-test | N/A |

## Closure (owner approval, 2026-12-05)

Approved on the evidence from commit `1311a65`. Hosted CI is out of scope for 0.2 (GitHub Actions is not used); the local pre-merge checks (`bash scripts/check.sh` and `bash scripts/check-recorded.sh`) passed on the tested commit `1311a65`. The nine-minute `check.sh` runtime stays recorded as a measured miss against the five-minute aim. The full Chrome viewer suite and browser latency stay unverified for 0.2. `bash scripts/verify-clean-checkout.sh <exact squash commit>` stays pending and must report `Full run: yes`; the squash merge and push need the owner's separate approval.

## Known limitations and outstanding items

- **Unverified for 0.2:** the full Chrome viewer suite, browser latency, Safari, Firefox, screen readers, normal windows and the 164-frame walkthrough. The viewer source is unchanged; the bridge module it loads changed. Node results are not browser evidence.
- **Pending at merge time:** `bash scripts/verify-clean-checkout.sh <exact squash commit>` with `Full run: yes`; this includes the existing clean-delivery smoke.
- **Constraint for later viewer work:** the viewer worker refuses answers above 8,388,608 UTF-16 code units, below the 13,002,076-character 10,000 x 8 `reexpress` answer. The 0.2 limits are unchanged.
- **Measured, not gates:** `check.sh` takes about 9 minutes against the five-minute aim; step 4c grew from about 38 s to about 1 min 30 s with the new matrix tests; linear memory for the large batch is above its inference.
- The 0.2 schemas were validated by a one-off script outside `check.sh`; no validator or CI step was added.
- Not re-run after the last commits: `node measure/browser-checks.mjs`, by the owner's decision.
