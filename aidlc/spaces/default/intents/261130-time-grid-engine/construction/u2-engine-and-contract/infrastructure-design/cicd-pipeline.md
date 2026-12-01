# Local Delivery Pipeline — u2-engine-and-contract

The pipeline stays local: one check script run on the owner's Mac before each squash merge. U2 extends `scripts/check.sh` (the registered verification command, `bash scripts/check.sh`) with new steps and does not replace it. No hosted CI, deployment, promotion, feature flags or secrets are added. Any change to the command's steps is reported to the owner at the checkpoint.

## Sources

- **NDS** `../nfr-design/security-design.md` (the confinement checks and the marker approach), `performance-design.md` (the bridge measurement build, NFR8.3), `scalability-design.md` (the data-size check), `reliability-design.md` (the compatibility procedure), `logical-components.md` (LC8).
- **NDQ** `../nfr-design/nfr-design-questions.md`: Q2 and Q3. **NR** `../nfr-requirements/tech-stack-decisions.md`.
- **U1** `scripts/check.sh` at `17bf5b0`, which already runs steps 0 to 5 (environment, format, lint, build, tests, coverage) plus the wasm guard check and the shipped-output checks.
- **TP** `aidlc/spaces/default/memory/team.md`.

## The check script after U2

The script still stops at the first failure and names the failed step. It now prints each step's time and the total (aim: about five minutes; owner decision). Existing steps keep their behaviour; the additions are in **bold**.

| # | Step | What it does | Gate |
|---|------|--------------|------|
| 0 | Environment | Unchanged; the engine's new crates are fetched by Cargo, so no new tool is installed | Fails the check |
| 1 | Format | `rustfmt` in check mode | Fails |
| 2 | Lint | `clippy` over every crate and target with warnings as errors, including the engine's `arithmetic_side_effects` denial; **plus** `cargo clippy -p timetravel-engine --all-targets --features force-wide -- -D warnings` as a separate invocation | Fails |
| 3 | Build | As in U1; **plus** the shipped-build checks: the shipped CLI and bridge builds are made without `force-wide` and searched for the marker `TT_FORCE_WIDE_MARKER`; a control build of each with `--features timetravel-engine/force-wide` must contain it; `cargo tree -e features` for the shipped CLI and bridge must not list `force-wide` | Fails |
| 3b | **Dependency confinement** | The five checks of `security-design.md` (NFR10.9), except the marker check which is step 3: source search, `cargo tree -e normal` for the engine, CLI and bridge (wasm32), the inverted query `cargo tree -p timetravel-engine -e normal,dev -i num-bigint@0.4` showing `num-rational` as its only dependent, and `cargo tree -p timetravel-contract -e normal`. The source search treats `num-integer` and `num-traits` as direct engine dependencies only if the engine's manifest lists them; if it uses them, it lists them (pinned by the lock file), and otherwise only `num-bigint` is named | Fails |
| 3c | **Test-data size and presence** | Bytes under `fixtures/` and any test-data folder under `crates/*/tests/` must be at most 2,000,000 (all committed test data, as the owner said); `fixtures/matrix/` and its manifest and `fixtures/compat/` and its digest list must exist | Fails |
| 4 | Tests | `cargo test --workspace --locked` as in U1, now including the reference-model comparisons, the seeded no-panic and compatibility tests and the exact-value tests; **plus** `cargo test -p timetravel-engine --features force-wide` (the whole engine suite with the wide path forced, which must pass with identical results) as a separate invocation; the existing agreement and wasm guard checks | Fails |
| 5 | Coverage | As in U1: `cargo llvm-cov` over the default features, reported on the engine, `EngineApi`, the contract and the decoder, failing below 80%; the wide path is counted through its direct tests, not through `force-wide` | Fails below 80% |

The measurement tools (cases a to g, the forced-wide bridge measurement build at `target/bridge-measure/`) are **not** part of the script. The control builds of the marker check are written to their own target directories (`target/marker-cli/`, `target/marker-bridge/`) so they never overwrite `target/release/timetravel` or the bridge output that later steps use; the shipped files searched are `target/release/timetravel` and the shipped bridge `.wasm`. The existing `run_step` function in `scripts/check.sh` is extended to print each step's elapsed time and the running total (a small change to U1's script that this design adds), so a run over five minutes can be diagnosed and the slow steps named with a proposal at the checkpoint, never by dropping the matrix, boundary or compatibility checks. The updated `Cargo.lock` is committed on the Bolt branch before the `--locked` steps run.

## Procedure for U2 (order matters)

| Step | What happens |
|------|--------------|
| 1 | Start from the verified `main` at `17bf5b0` and create one short-lived branch for the Bolt. |
| 2 | **Before any change to the engine or contract crates**, write the variant generator as a stand-alone test-support program under `crates/timetravel-measure/` (or a new test-only folder), not in the engine or contract crates, run it on this clean checkout against the U1 build and commit the observed answers and the digest list under `fixtures/compat/`. |
| 3 | Build in the order of the Functional Design's work order: exact-value tests first, then the engine, then the contract and `EngineApi`, then the existing-test updates (including `measure/browser-checks.mjs` and the README), then the compatibility test, then the limit tests at and beyond each boundary. |
| 4 | Run `bash scripts/check.sh` before the checkpoint, then the measurements, the size notes and the browser reruns. |
| 5 | Write the checkpoint evidence (full file in the unit record, short summary in `docs/checkpoints/`). |
| 6 | The owner approves at the checkpoint; only then is the branch squash-merged into `main` as one commit and deleted. |

## Registering the command

`bash scripts/check.sh` stays registered. If the owner changes the command's steps beyond these additions, the change is proposed at the checkpoint with the reason.

## Rollback, deployment and secrets

| Topic | Design |
|-------|--------|
| Deployment, promotion, feature flags, artifacts, hosted CI | None, as in U1; the CI Pipeline stage, if it runs, documents this local check |
| Rollback | Revert the Bolt's single squash commit on `main`; delete an unmerged branch |
| Secrets | None |

## Stage to gate mapping

| Pipeline step | Requirement it gates | Gate or recorded |
|---------------|----------------------|------------------|
| Format, lint, forced-wide lint | NFR8.2, NFR10.3 | Gate |
| Shipped-build checks | NFR3.5, NFR10.9 | Gate |
| Dependency confinement | NFR10.9, NFR1.7, NFR2.6 | Gate |
| Test-data size and presence | NFR2.5, NFR8.6 | Gate |
| Tests, forced-wide tests | NFR1.1 to NFR1.6, NFR2.1 to NFR2.4, NFR10.1, NFR10.2, NFR10.4, NFR10.5, NFR8.4, NFR8.5 | Gate |
| Coverage | NFR8.1 | Gate (80%) |
| Measurements, sizes, browsers | NFR3.1 to NFR3.4, NFR3.13, NFR5.1 | Recorded, not a gate |

## Assumptions & Open Questions

- The marker string's exact name and the way the control build is made are chosen in Code Generation within this design. [NDS]
- If the five-minute aim is exceeded, which of the larger seeded sets shrinks is decided from the measured step times, with the owner. [NDQ Q2]
