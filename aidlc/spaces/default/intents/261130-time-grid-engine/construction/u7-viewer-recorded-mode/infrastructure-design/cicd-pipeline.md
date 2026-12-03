# CI/CD Pipeline — u7-viewer-recorded-mode

How Bolt 8 is built, checked, approved and merged. There is no hosted CI, no deployment, no environment promotion and no secret: the pipeline is the order of the commands below, run locally, with the owner's approval at the Bolt checkpoint. It follows the B6 and B7 procedure and the B7 lessons (full runs, hang guards, nothing waits without a limit).

## Sources

- **NFR design** `../nfr-design/performance-design.md` (P1, P3) and `security-design.md` (S4, S6, S11); **NFR requirements** `../nfr-requirements/` (NFR8.4 to NFR8.6, NFR10.4).
- **Infrastructure specification and monitoring design** in this folder.
- **Earlier pipelines** U8's `../../u8-local-delivery/infrastructure-design/cicd-pipeline.md` and `docs/checkpoints/b7-u8-local-delivery.md`.
- **Project notes** `aidlc/spaces/default/memory/project.md`: the squash-merge practice, the carry-forward notes of B6 and B7, the evidence rule (a full delivery run on the candidate and on merged `main`).

## Stages

| Stage | What runs | Gate |
|-------|-----------|------|
| 0. Code plan | The Code Generation plan (steps, internal checkpoints, the Testing Contract) is written for this unit | **The owner's plan approval**; nothing is built before it |
| 1. Branch | `bolt-8-u7-viewer-recorded-mode` from `main` at the tip after the U7 design records are committed | None |
| 2. Tests first | The native tests (feature `recorded`), the Node tests of `make-fixture.mjs`, the name cases and the `delivery-smoke.mjs` option tests are written first and shown failing | The plan's internal checkpoint, committed as `bolt-8 checkpoint 1: ... (red)` |
| 3. Implementation | The name rule and `build.rs`; the session, message, inspector and selection changes (page behaviour tested with Chrome checks as it is built, NFR8.2); the page side and `index-recorded.html`; the live-wait promise (below); `make-fixture.mjs` and the two pin fixtures; `recorded-checks.mjs`, `contrast.mjs`, the exports of `delivery-smoke.mjs` and the `--max-minutes` guard of `browser-checks.mjs`; `check-shipped-markers.sh` and its call in `check.sh`; `check-recorded.sh`; the README section | Internal checkpoints, each committed by the developer agent |
| 4. Candidate commit | The final code commit; everything after it changes documents only (checked with `git diff --name-only <candidate>..HEAD`) | The plan's step "format, lint, tests" |
| 5. Evidence on the candidate | In this order, each run alone and **each under a limit** (below): `bash scripts/check.sh`; `node measure/browser-checks.mjs` (96 and unchanged); `node measure/frame-rate.mjs` (all five workloads once, B7 beside it); the shipped wasm size beside 1,267,498 bytes; **the no-engine-change proof: `git diff --stat main..HEAD` over `crates/timetravel-engine`, `crates/timetravel-bridge` and the worker and loader files (`bridge-*.js`) is empty**; `bash scripts/check-recorded.sh` (steps, aim, coverage time, full elapsed time); `scripts/verify-clean-checkout.sh <candidate>` with no omitted step | All of: check.sh PASSED; 96 of 96; the empty diff; the recorded checks pass with the browser steps run; the delivery run is **Full run: yes** (the README gained a section and `check.sh` a call) |
| 6. Independent code review | `log review` for the code-generation stage; the reviewer reads the diff, the design and the reports | READY, or fixes and a rerun |
| 7. Bolt checkpoint | `bolt checkpoint --action verify` (re-runs `check.sh`), then `--action ask`; the evidence file and `docs/checkpoints/b8-u7-viewer-recorded-mode.md` are presented with the unverified list and every figure beside its B7 baseline | The owner's explicit approval |
| 8. Merge | Squash-merge into `main` with the Co-authored-by trailer | Only after approval |
| 9. Post-merge record | On the merged commit: `bash scripts/check.sh`, `bash scripts/check-recorded.sh` and `scripts/verify-clean-checkout.sh <merged commit>` with no omitted step; the results go into the records | A delivery run that is not a full pass means `main` is not accepted |
| 10. Close | Delete the branch; persist the B8 learnings into `project.md`; the plan's remaining stages follow | None |

## The live-path wait (carried into the code plan by the owner, 2026-12-03)

On the recorded build's plain address the **first live request waits for the bridge loader to be ready**: the inline script exports a promise that settles when the loader has created the bridge client (and at once in recorded mode, where no live request is made); the live path awaits it before its first bridge call. **A loader that fails to load** (its script errors or the server answers 500) settles the promise as a failure and the first request takes the existing failed-start path (the existing message and latch); it never hangs. The shipped build is unchanged. **Tests**, in `recorded-checks.mjs` with its own small loopback server: (a) the server **holds the `bridge-loader.js` response for a fixed time** and the check presses Update grid immediately; the grid must arrive with no failed-start message once the loader is ready; (b) the server answers the loader with a **500**; the first Update ends with the existing failed-start message, within the step's limit. At `/?recorded` the loader, the worker, `bridge-client-core.js` and the engine module stay unrequested on hits and on misses (security design S6).

## Limits on every run (the B7 rule)

Nothing waits without a limit. `frame-rate.mjs` and `browser-checks.mjs` stop after 20 minutes (`--max-minutes`, exit 3, never a pass); every browser step of `check-recorded.sh` has its 900 s guard; `check.sh`, which has run 6 to 7 minutes, and the delivery check are run with a stated limit by whoever runs them (30 minutes for `check.sh`, 15 minutes for the delivery check), and a run past its limit is stopped by its process id and reported as stuck, never awaited.

## Build and test commands

| Purpose | Command | Notes |
|---------|---------|-------|
| Shipped viewer and measurement build | `bash scripts/check.sh` (unchanged steps, plus one marker-check call) | Must run before the others |
| Plain recorded build | `env -u TT_RECORDED_EXTRA_DIR trunk build --release --offline --locked --features recorded --dist dist/viewer-recorded --html-output index.html crates/timetravel-viewer/index-recorded.html` | Also the README command |
| Test recorded build | The same with `TT_RECORDED_EXTRA_DIR=<absolute directory under target/>` and `--dist dist/viewer-recorded-test` | Built by `check-recorded.sh` only |
| Native tests with the feature | `cargo test --locked` over the two viewer crates with `--features recorded`, then clippy with the feature | The whole existing suites are included |
| Shipped-viewer markers | `bash scripts/check-shipped-markers.sh dist/viewer` | Called by `check.sh` |
| Recorded checks | `node measure/recorded-checks.mjs` (through `check-recorded.sh`) | Exit 3 with no Chrome |
| Everything recorded | `bash scripts/check-recorded.sh` | Aim about ten minutes, coverage apart, full elapsed time, 900 s guard per browser step |
| Delivery | `scripts/verify-clean-checkout.sh <commit>` | No omit option on the candidate or on `main` |

## Rollback, deployment and secrets

- **Rollback.** Before the merge, discard the branch. After it, `git revert` the squash commit. Nothing was deployed, so nothing else rolls back. The shipped viewer cannot be affected by a recorded variant because the marker check proves it holds nothing of U7 and `Trunk.toml`, `tool-versions.env` and `setup-tools.sh` are unchanged.
- **Deployment and promotion.** None. The recorded variants stay on the developer's machine; the README says so.
- **Secrets.** None exist or are added; no credential, token or key is read or written, and no network is used by the new scripts.
- **Feature flags.** The Cargo feature `recorded` is a build switch, not a runtime flag; the address parameter is a developer setting read once at start-up.

## Evidence packaging

The checkpoint evidence file in the unit record carries every figure and report path, the delivery runs (commit, report path, "Full run: yes"), the `check.sh` and `check-recorded.sh` times, the unverified list, and the process notes; `docs/checkpoints/b8-u7-viewer-recorded-mode.md` is the short summary kept in the squash commit; `docs/browser-support.md` gains the row of NFR5.1. The scripts' own reports under `target/` are copied by hand; the scripts edit no tracked file.

## Decided by the owner at the code-plan approval (2026-12-03)

- **Post-merge verification runs all three** on the exact merged `main` commit: `bash scripts/check.sh`, `bash scripts/check-recorded.sh` and `scripts/verify-clean-checkout.sh <merged commit>` with no omitted step. The ten-minute aim of `check-recorded.sh` stays a measured target, not a gate. The delivery check on the candidate and on merged `main` was already required by stages 5 and 9 and by the B7 carry-forward.
