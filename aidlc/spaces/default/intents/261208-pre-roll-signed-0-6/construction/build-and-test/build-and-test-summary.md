# Build and Test summary: TimeTravel contract 0.6 (B3)

## Status

- **Tested commit:** `1bff7292e5d7c5a022007ecf4635b28f3ac4e5ae` on `b3-u2-pre-roll-0-6` (base `main` at `a040fae`). Branch head `1cd574ae55c5f8886c82a2df0f0a20ba1a94a4bc` differs from it by one documentation file (`docs/checkpoints/b3-u2-pre-roll-0-6.md`) and the intent record; the owner asked for the passing results to be reused, so nothing was rerun.
- **Build:** success.
- **Tests:** `bash scripts/check.sh` PASSED at `1bff729` (22 min 18 s); `bash scripts/check-recorded.sh` PASSED at `1bff729` (6 min 00 s, browser step in headless Chrome).
- **Coverage:** 97.89 percent lines for the engine, EngineApi, contract and decoder; the 80 percent floor is met and was not lowered.
- **Readiness:** build-ready yes; test-ready yes; deployment-ready not applicable (local delivery). The squash merge, the clean-delivery check on the exact squash commit (`Full run: yes` required) and the push are pending; each needs the owner's separate approval.

## Test type inventory (Minimal strategy, `bugfix` floor, custom ordering)

| Type | File | Status |
|---|---|---|
| Build | `build-instructions.md` | written, run |
| Unit, contract and cross-surface tests | `code-generation/unit-test-instructions.md` | run inside `check.sh` steps 4, 4b, 4c, 5 |
| Integration, performance, security instruction files | none written (Minimal strategy); native and Node/Wasm measurements are recorded in `test-results.md` as measurements | |

## Coverage expectations

80 percent line coverage for the engine, EngineApi, shared contract and decoder (project-wide floor, full-suite run). No per-Unit target (no Units).

## Target Verification Matrix

| Target ID | Source | Expected | Actual | Evidence | Owning Stage | Verdict |
|---|---|---|---|---|---|---|
| BT-1 | team.md Testing Posture; plan Testing Contract | 80 percent line-coverage floor on the full suite | 97.89 percent lines | `check.sh` step 5 at `1bff729`; `test-results.md` | build-and-test | Met |
| BT-2 | `bugfix` scope floor | existing suite stays green; targeted regressions present | all `check.sh` steps passed; 19 of 20 new engine tests were red before the behaviour and are green; typed entries red then green | `test-results.md`; `code-generation/red-green-evidence.md` | build-and-test | Met |
| BT-3 | approved plan (compatibility) | frozen records and hashes untouched; E1, E2, E3 exact and apart; 0.1 to 0.5 behaviour unchanged | `git diff a040fae -- fixtures/compat`: the two new baseline files and README text; 851 additional rewrite cases, the 821 matrix cases and the earlier raw cases replayed under their original versions all equal their records except the inventoried exceptions | `replay_0_6.rs`, `compat_0_2` to `compat_0_6`, `matrix.rs`; `test-results.md` | build-and-test | Met |
| BT-4 | team.md Testing Posture | cross-surface checks (library, CLI, Wasm bridge) automated | 95 fixtures identical on library (decoded and typed), real CLI, bridge text entry and compiled Wasm, and equal to the committed files | `agreement.rs`, `fixtures.rs` in steps 4 and 4c | build-and-test | Met |
| BT-5 | team.md Testing Posture | one documented local command runs format, lint, build, tests, coverage | `bash scripts/check.sh` PASSED at `1bff729`; edits to it: cap 2,400,000, two files registered, `MATRIX_TEST_COUNT` 23 | `check.sh` at `1bff729` | build-and-test | Met |
| BT-6 | approved plan (independent expectations) | every new fixture derived without the engine | `model_0_6.py` first reproduced 200 recorded 0.5 results byte for byte; the 95 fixtures and 54 E3 lines were derived by it; the engine agreed on first run; the review found no engine-derived expectation | `fixtures/derivation/`; Code Generation review Q5 | build-and-test | Met |
| BT-7 | approved plan (data cap) | test data at most 2,400,000 bytes | 2,385,457 bytes (14,543 spare); 241,533 added after the baseline, above the 150,000 reporting threshold | `check.sh` step 3c | build-and-test | Met |
| BT-8 | project.md (50 ms p95 target) | typical grid request p95 under 50 ms; measured, not a gate | 0.103 to 0.105 ms (0.104 to 0.109 on `main`) | `test-results.md` | build-and-test | Met |
| BT-9 | approved plan (measurements) | native and Node/Wasm timing of requests that do and do not read a position before bar 1, reported apart | no difference of note | `test-results.md`; `code-generation/measure-wasm-signed.mjs` | build-and-test | Met |
| BT-10 | Code Generation review R-01 | 0.1 to 0.3 records replayed at 0.6 | 851 cases replayed and equal | `replay_0_6.rs` | build-and-test | Met |
| BT-11 | owner decision, 2026-12-09 | a `reexpress` frame is judged against the exact-value bound only; the floor stays for operations that locate or address bars | implemented as decided; documented in the wire reference, the proposal addendum and the checkpoint | `contract-proposal.md`; `docs/wire-reference.md` "The floor" | build-and-test | Met |
| BT-12 | team.md Testing Posture (browser acceptance) | browser behaviour of 0.6 in a real browser | not run: the viewer is unchanged and still sends 0.1 decimal requests; only the recorded-mode browser step of `check-recorded.sh` ran, in headless Chrome | `check-recorded.sh` at `1bff729` | build-and-test | Unverified (said at the gate; the only gap is that no 0.6 browser path exists to test) |
| BT-13 | plan Testing Contract ("CI before merge") | CI execution before merge | not applicable: the plan runs no CI Pipeline (`ci-pipeline` is `SKIP`); hosted CI is out of scope | `aidlc-state.md` | build-and-test | N/A |

## Known limitations and outstanding items

- **Schema check limitation.** `docs/schema/request-0.6.schema.json` and `outcome-0.6.schema.json` are checked by no committed test or tool (no validator is installed). A one-off hand-written check at writing time accepted the request and expected document of all 95 fixtures; it is not committed. Review finding R-05 is kept as a limitation.
- **Runtime miss, not a gate.** `check.sh` took 22 min 18 s at `1bff729` (25 min 37 s at `ba0de6e`) against the five-minute aim; earlier Bolts took 7 to 19 minutes; the cause is not examined. `check-recorded.sh` took 6 min 00 s.
- **Fixture headroom.** 14,543 bytes of the 2,400,000-byte cap; a later Bolt that adds fixtures needs an owner decision.
- **Unverified:** browser behaviour for 0.6 (no viewer path), Safari, Firefox after B2, screen readers and VoiceOver, normal non-headless windows, a real trap outside headless Chrome and Node, the 164-frame manual walkthrough. All browser evidence is headless Chrome only.
- **Typed Rust API source break** (accepted): every Rust caller of the typed entries needs the edits in `docs/api.md`; the crates are unpublished and make no stability promise.
- **Accepted exception:** a `reexpress` frame earlier than the pre-roll floor is answered (owner, 2026-12-09).
- **Pending at merge time:** `bash scripts/verify-clean-checkout.sh <exact squash commit>` with `Full run: yes`; the comparison of the squash commit with the tested commit `1bff729` (reuse of `check.sh` and `check-recorded.sh` only if the differences are the approved documentation and intent records); then push, each on the owner's separate approval.
- **Not built:** a pickup or origin field, a first bar number other than 1, more than 1,000 bars of pre-roll, tempo and meter maps, the public exact-arithmetic crate, viewer adoption of 0.6.
