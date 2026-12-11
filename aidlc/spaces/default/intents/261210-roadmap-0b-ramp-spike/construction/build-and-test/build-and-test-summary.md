# Build and test summary: roadmap stage 0b (exact stepped-ramp feasibility spike)

Frozen SHA `8eb5607bab03cc564543d3829c81ee3d8e3fce65` on `roadmap-0b-ramp-spike` (base `9162421`, four commits, only `experiments/ramp-spike/` changed). The full-check evidence is reused from Code Generation; this stage adds one independent re-run of a primary case.

## Verdict

Ready for your squash-merge decision. Nothing is merged and nothing is pushed.

## What was verified

- `bash scripts/check.sh` (unchanged) **PASSED** on `8eb5607`, 22 min 04 s; the 80% coverage floor was met; the shipped tree is unchanged.
- 26 known-answer tests pass; the mutation check detects 3 of 3; the Rust self-test passes (14 checks); the clean offline locked build, fmt and clippy succeed; the hand-edited experiment lock has 0 differences from the repository lock over its 15 registry packages.
- The spike results by failure class: primary lattice 11,292 requests with 0 input-limit failures, 0 exact-output refusals and 0 oracle mismatches; sensitivity runs 63,988 requests with 56 input-limit steps (q = 64 at 96 kHz) and 0 refusals or mismatches; controls reproduce the documented reach, with finding G1 as four explained class (c) cases.
- One primary case re-run at this stage (R1, 48 kHz, q = 8) matches the recorded result: 941 requests ok, 0 / 0 / 0.
- G1 reproduces from `tools/g1_repro.py` (exit 0).

Detail: `test-results.md`, `build-instructions.md`, `integration-test-instructions.md`, `performance-test-instructions.md`, `security-test-instructions.md`, and `spike-report.md` in the Code Generation folder.

## Decisions on record

- Part 1 is a **provisional** go for the tested bar-aligned ramps only (owner, 2026-12-10); Part 2 stays a separate gate after 0.11; no ramp decision is recorded in `docs/proposals/substrate-review.md`; no ramp implementation was started.
- G1 stays open with its reproducer. The refusal is observed; the cause (the next bar start taken as one fraction) is an inference.

## What was not verified

Timings have no raw file in `evidence/`; `run.py` compares only the refusal `code`; the evidence is one map family on one machine with `locate` unquantized and divisions 2 and 3 only; `check-recorded.sh` was not run (nothing it covers changed); the five-minute `check.sh` aim was missed (22 min 04 s, measured, not a gate).

## Next, each a separate approval

1. Squash merge of `roadmap-0b-ramp-spike` into local `main` (with the record files to include and exclude proposed alongside).
2. After the merge: `check.sh` and `scripts/verify-clean-checkout.sh` on the exact squash SHA (`Full run: yes`).
3. Switching the GitHub account, then verifying the private repository and remote `main`, then a fast-forward push.
