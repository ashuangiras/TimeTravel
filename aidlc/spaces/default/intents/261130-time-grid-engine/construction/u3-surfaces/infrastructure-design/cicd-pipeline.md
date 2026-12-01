# Local Delivery Pipeline — u3-surfaces

The pipeline stays local: one check script run on the owner's Mac before each squash merge. U3 adds **no step** to `scripts/check.sh` (the registered verification command, `bash scripts/check.sh`); its new tests run inside the existing test step. No hosted CI, deployment, promotion, feature flags or secrets are added.

## Sources

- **NDS** `../nfr-design/reliability-design.md` (RD3, RD4), `security-design.md` (SC6), `performance-design.md` (PD2, PD6), `logical-components.md` (LC10 to LC17).
- **NDQ** `../nfr-design/nfr-design-questions.md`; **NR** `../nfr-requirements/tech-stack-decisions.md` (NFR8.2, NFR9.2).
- **U2** `../../u2-engine-and-contract/infrastructure-design/cicd-pipeline.md` (the steps 0 to 5 and the sub-steps 2b, 3b, 3c, 4b) and `scripts/check.sh` on `main`.
- **TP** `aidlc/spaces/default/memory/team.md` and `project.md`.

## The check script after U3

Unchanged in its steps, their order, their gates and their timing output. Where the new work lands:

| # | Step | What U3 adds to it | Gate |
|---|------|--------------------|------|
| 1, 2 | Format, lint | New code is formatted and passes Clippy with warnings as errors over every target, including the new `cli_measure` binary and its shared module (unused items are handled as the performance design PD2 says) | Fails the check |
| 3 | Build | Builds the new binary with the rest of the workspace; the shipped-build checks of U2 are unchanged | Fails |
| 4 | Tests | `cargo test --workspace --locked` now also runs: the argument-gate tests through `run_with_args` with injected streams; the real-process argument test with standard input held open (10-second bound, kill and reap); the real-process broken-pipe test on case d; the extended agreement test (raw cases, argument cases, exact-cap, multibyte and tempo-121 requests across the library, the real program and the compiled bridge in Node); the message and vocabulary tests; the unit tests of the measurement helpers | Fails |
| 4b | Forced-wide engine run | Unchanged; it does not run U3's tests | Fails |
| 5 | Coverage | The step's package list includes `timetravel-cli`, so the new agreement and real-process tests also run there, instrumented; U3 does not change the step. The 10-second bound still applies to them, and the checkpoint records the step's time against the five-minute aim | Fails below 80% |

Steps 0 (environment), 2b, 3b and 3c (the U2 sub-steps) are unchanged and not listed above.

`cli_measure` is **not** part of the script (NFR3.5): it needs a release build and takes minutes. It is run by hand **from the repository root** at the checkpoint: `cargo build --release -p timetravel-cli` (step 3 of the script already makes the same build), then `cargo run --release -p timetravel-measure --bin cli_measure`. The command is also added to `measure/README.md` beside the timing program's.

## Procedure for U3 (order matters)

| Step | What happens |
|------|--------------|
| 1 | Start from the verified `main` at `dd1015f` and create one short-lived branch `bolt-3-u3-surfaces`. |
| 2 | Tests first at the command line boundary, written against the current surfaces: the per-case stream and exit-code assertions, tempo 121, the exact-cap and multibyte requests and the broken-pipe test pass at once (they show what already holds); for the argument gate, first commit the tests together with a stub `run_with_args` that accepts and ignores its arguments, so the red commit compiles and the argument tests fail on behaviour, not on a missing function (team practice: failing test before the behaviour for the engine and contract layers). |
| 3 | Add the `unexpected-argument` vocabulary entry and message to the contract, then `run_with_args` and the program's `main`; the vocabulary test and the documents (contract summary rule table, additive-change sentence, C2, README) follow. |
| 4 | Add `cli_measure` and its helper module; verify first, as the owner asked, that `/usr/bin/time -l` passes the exit status through (case g, exit 2) and reports bytes, before recording any figure. |
| 5 | Run `bash scripts/check.sh` before the checkpoint, then the CLI measurement, and record the pre-merge run time. |
| 6 | Write the checkpoint evidence (full file in the unit record, short summary in `docs/checkpoints/`, README note). |
| 7 | The owner approves at the checkpoint; only then is the branch squash-merged into `main` as one commit, `bash scripts/check.sh` is run on the merged commit, and the branch is deleted. |

## Registering the command

`bash scripts/check.sh` stays registered, with no change to its steps in U3.

## Rollback, deployment and secrets

| Topic | Design |
|-------|--------|
| Deployment, promotion, feature flags, artifacts, hosted CI | None, as in U1 and U2; the CI Pipeline stage, if it runs, documents this local check |
| Rollback | Revert the Bolt's single squash commit on `main`; delete an unmerged branch |
| Hung test process | A real-process test kills and reaps its child after 10 seconds, so no process outlives a failing run |
| Secrets | None |

## Stage to gate mapping

| Pipeline step | Requirement it gates | Gate or recorded |
|---------------|----------------------|------------------|
| Format, lint | NFR8.2, NFR10.6 (no `unsafe` is added; the lint and review keep it so) | Gate |
| Tests: argument gate and real-process tests | NFR10.1, NFR10.8, NFR10.9, NFR10.12, NFR10.7 | Gate |
| Tests: agreement across the surfaces | NFR2.1, NFR2.2 (the three superseded U1 outcomes), NFR10.3 (exact-cap, one-byte-over and multibyte requests), NFR10.5, NFR10.10, NFR1.1 (full-document comparison) | Gate |
| Tests: vocabulary and message | NFR8.3, NFR10.12 | Gate |
| Coverage | NFR8.2 | Gate (80%) |
| CLI measurement, sizes, memory | NFR3.3, NFR3.4, NFR10.13 | Recorded, not a gate |

## Assumptions & Open Questions

- The checkpoint run time of the pre-merge command is recorded and compared with the five-minute aim; U3's tests are small and are not expected to move it. [NDQ of U2, NFR8.2]
