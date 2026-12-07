# Build and Test summary: TimeTravel contract 0.3

## Status

- **Tested commit:** `6830163009a8eec80ddc9e54832f1ba1a5665521` on branch `contract-0-3-locate-offset` (merge base `main` at `048b583`).
- **Build:** success (workspace, release CLI, release Wasm bridge).
- **Tests:** `bash scripts/check.sh` PASS (2,736 test results passed, 0 failed, 14 min 10 s); `bash scripts/check-recorded.sh` PASS (13 browser checks on recorded responses, 5 min 05 s).
- **Coverage:** 97.56% lines; the 80% floor is met and was not lowered.
- **Readiness:** build-ready yes; test-ready yes; deployment-ready not applicable (local delivery; the squash merge and `verify-clean-checkout.sh` on the exact squash commit are pending and need the owner's separate approval).

## Test type inventory (Standard strategy)

| Type | File | Status |
|---|---|---|
| Build | `build-instructions.md` | written, run |
| Unit and contract tests | `code-generation/unit-test-instructions.md` | run (steps 4, 4b, 5 of `check.sh`) |
| Integration (library, CLI, compiled Wasm in Node) | `integration-test-instructions.md` | run |
| Performance, security | none written: Standard strategy; the Wasm batch measurement is recorded in `test-results.md` as a measurement | |

## Coverage expectations

80% line coverage for the engine, EngineApi, contract and decoder (project-wide floor, full-suite run). No per-Unit target (no Units).

## Target Verification Matrix

| Target ID | Source | Expected | Actual | Evidence | Owning Stage | Verdict |
|---|---|---|---|---|---|---|
| BT-1 | team.md Testing Posture; plan Testing Contract | 80% line coverage floor on the full suite | 97.56% lines (94.52% regions, 95.86% functions) | `check.sh` step 5 at `6830163`; `test-results.md` | build-and-test | Met |
| BT-2 | bugfix scope floor; plan Testing Contract | existing suite remains green | 2,736 test results passed, 0 failed; the only existing fixture changed is `raw/version-99-0.json` | `check.sh` PASS; `git diff --name-status 048b583 HEAD -- fixtures` | build-and-test | Met |
| BT-3 | bugfix scope floor (targeted regressions); approved verification scope | frozen 0.1 and 0.2 records answered as recorded, `version-99-0` apart, replays equal apart from the version field, the excluded request unchanged under 0.2, 20 inverse pairs, both wide-intermediate offset items | all pass on library, CLI and compiled Wasm; frozen records unchanged (SHA-256 `603067c6...231f7d`, `444803b0...403236`, `0dd68cc5...da62`) | `compat`, `compat_0_2`, `compat_0_3`, `agreement`, `matrix` (step 4c: 12 passed), `timing`, `inverse` | build-and-test | Met (for the frozen records and specified replays; not a proof for every possible request) |
| BT-4 | team.md Testing Posture | cross-surface contract checks (library, CLI, Wasm bridge) automated | `agreement` and `matrix` run in `check.sh`; 41 new fixtures identical on three surfaces | steps 4, 4c, 5 | build-and-test | Met |
| BT-5 | team.md Testing Posture | one documented local command runs format, lint, build, tests, coverage | `bash scripts/check.sh` PASS, only the two approved edits (`MATRIX_TEST_COUNT=12`, two record files in the required list) | `test-results.md` | build-and-test | Met |
| BT-6 | approved verification scope (planned Wasm batch measurements) | large `locate` and `offset` batches through the compiled Wasm bridge: success, results checked, actual size and memory reported apart from estimates | `locate` 10,000 times and `offset` 6,951 items succeeded and equal an independent BigInt recomputation; responses 6,757,227 B and 2,045,064 B; linear memory 31.13 and 12.44 MiB; over-cap request refused as `request-bytes`; measured in Node at `cabfdad`, `crates/` changed since only in one error-message text | `measure/batch-wasm-0-3.mjs` output recorded in `test-results.md` | build-and-test | Met (Node, not a browser) |
| BT-7 | team.md Testing Posture (browser acceptance); owner decision at the Code Generation gate | Chrome viewer suite and browser latency on the rebuilt bridge | not run for 0.3; only recorded-response browser checks ran (13 passed) | `check-recorded.sh` report; see Known limitations | build-and-test | Unverified (browser gap only; stated at the gate) |
| BT-8 | plan Testing Contract ("run the selected tests in CI before merge") | CI execution before merge | not applicable: the plan runs no CI Pipeline; hosted CI is out of scope | `aidlc-state.md` plan | build-and-test | N/A |

## Closure (owner approval, 2026-12-08)

Approved on the evidence from commit `6830163009a8eec80ddc9e54832f1ba1a5665521`, with no further branch reruns. Hosted CI is out of scope; the local pre-merge checks (`bash scripts/check.sh` and `bash scripts/check-recorded.sh`) passed on the tested commit. The 14 min 10 s `check.sh` runtime stays recorded as a measured miss against the five-minute aim. The 0.3 schema validation stays recorded as a one-off check outside `check.sh`. The full Chrome viewer suite and browser latency stay unverified for 0.3. The Node/Wasm batch measurements stay attributed to commit `cabfdad`. `bash scripts/verify-clean-checkout.sh <exact squash commit>` stays pending and must report `Full run: yes`; the squash merge and push need the owner's separate approval.

## Known limitations and outstanding items

- **Unverified for 0.3:** the full Chrome viewer suite, browser latency, Safari, Firefox, screen readers, normal windows and the 164-frame walkthrough. The viewer source is unchanged; the bridge module it loads changed. Node results are not browser evidence.
- **Pending at merge time:** `bash scripts/verify-clean-checkout.sh <exact squash commit>` with `Full run: yes`; this includes the existing clean-delivery smoke.
- **Measured miss, not a gate:** `check.sh` took 14 min 10 s at this commit (8 min 55 s at `ccafcd2`) against the five-minute aim. The extra time is in the compiling steps (2, 3, 4), probably a cold build cache after `cargo llvm-cov clean --workspace`; not isolated with a second run. Step 4c took 1 min 41 s.
- **Constraint for later viewer work:** the viewer worker refuses answers above 8,388,608 UTF-16 code units; a 10,000-time `locate` answer is 6,757,227 characters (80.6% of the cap), and the 0.2 10,000 x 8 `reexpress` answer (13,002,076) already exceeds it. Limits are unchanged.
- **Estimates versus measurements:** the original plan figures (offset response 2,045,384 B, ceiling 7,331 items, inferred memory) are kept beside the corrected and measured ones in `test-results.md` and `code-generation/code-summary.md`. A 10,000-item `offset` request can never be encoded under the byte cap.
- The 0.3 schemas were validated by a one-off script outside `check.sh`; no validator or CI step is planned.
- Not run for 0.3: `node measure/browser-checks.mjs`. The Wasm batches were not re-measured after the one error-message change (success paths unaffected).
- Process notes from Code Generation (one `sed -i` and one empty here-document by a build agent, no effect on results) are in `code-generation/code-summary.md`.
