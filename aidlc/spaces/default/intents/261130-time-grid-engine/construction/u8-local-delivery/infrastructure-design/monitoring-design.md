# Monitoring Design — u8-local-delivery

There is no running service to watch, so monitoring means the evidence the delivery check gives and the words it prints when something fails. Nothing alerts anyone: a failed step stops the check, and no time is a gate. This document traces how the delivery claims are evidenced and what is recorded where.

## Sources

- **NDS** `../nfr-design/security-design.md` ("Pass, omitted step, not run, failed", "The report (Q4)", "The browser smoke (Q3)", "Downloads and the network") and `traceability.json`.
- **NR** `../nfr-requirements/security-requirements.md` (NFR9.2, NFR10.1 to NFR10.3) and `tech-stack-decisions.md` (NFR5.1, NFR6.1, NFR8.2).
- **OWN** The owner's details: the B7 candidate and merged `main` evidence must come from full runs; downloads allowed are recorded apart from downloads that occurred; the harness reports which requests and storage surfaces it actually observed; results are copied by hand into the checkpoint evidence and the browser record.
- **FS** No `functional-spec` exists for this unit (Functional Design was skipped).

## Indicators recorded (none is a merge gate; only the pass or failure of a step is)

| Indicator | Source | Threshold | Why it matters |
|-----------|--------|-----------|----------------|
| Result of each of the ten steps | The report | A step fails or is not run: the run is not a pass | NFR10.2 |
| **Full run** yes or no | The report summary | Both recorded runs must say **yes** | AC6.1.5 evidence must not come from a run with an omitted or not-run step |
| Commit verified | The report (`git rev-parse HEAD` of the clone) | Equals the named commit | NFR7.2 |
| Tool versions before and after setup | Step 1 and step 4 | Equal to `scripts/tool-versions.env` after setup | NFR7.1 |
| Cargo configuration check | Step 1 | No file and no variable applies | NFR10.1 |
| README parity | Step 3 | Every listed command found verbatim in one marked block of the clone's README, both ways | NFR7.4 |
| AC6.1.1 values | Step 6 | Exit 0, one parseable line, empty standard error, frames 0 to 96,000 (exclusive), ticks at 4,800 and 4,000 | NFR10.1 |
| Setup ran or skipped; downloads **allowed** and downloads that **occurred** | Steps 4 to 8 logs | Reported, never gated | NFR9.2 |
| Which build the smoke ran against, and whether the script and smoke file match the clone's | Step 9 and the checksums | Matching is required for a recorded run | NFR7.2 |
| Requests the page and worker made, a same-origin dev-server connection listed apart, storage surfaces inspected | Step 9 | All requests to `127.0.0.1` and for viewer files; no storage used; a surface the harness could not observe is reported as not observed (not a pass of that part) | NFR9.2 |
| Time of each step and the total | The report | **Recorded, not gated** (hang guards only stop a stuck step) | NFR8.2 |

## Where the evidence goes

| Evidence | Where | Who writes it |
|----------|-------|---------------|
| The plain-text report | `target/verify-clean-checkout/<commit>-<UTC timestamp>.txt` (untracked) | The script |
| The results that matter (candidate run and merged `main` run) | `aidlc/.../u8-local-delivery/code-generation/checkpoint-evidence.md` and the short summary `docs/checkpoints/b7-u8-local-delivery.md`, naming each report file | By hand, from the reports |
| The browser record | `docs/browser-support.md`: commit, version, run mode, date and checks actually run, with Firefox 160.0, Safari 27.2 and the unverified items | By hand, from the reports and the earlier checkpoint evidence |
| The accessibility list | The same record, from `measure/browser-checks.mjs`, tied to the commit it ran on | By hand |

The script edits no tracked file (NFR10.3).

## Alerts

None. A failed step stops the check with the step named and a non-zero status; the person reads it. A step that could not run says so and the run is not a pass (exit status 3).

## What a person sees at run time

A summary of every step with its result and time, the result line (**passed**, **passed with omitted step: <name>**, **FAILED at step <n> <name>** or **NOT A PASS: step <name> not run: <reason>**), **Full run: yes/no**, and the report's path. A failed run keeps its clone and prints where it is.

## SLIs and SLOs

None are defined: this is a local project with no service. The service-level statement is the pass criterion above (every step ran and passed on the named commit, on the reference machine).

## Logs and tracing

The report is the log. The build, setup and serve logs are kept next to it under `target/verify-clean-checkout/` for the run and are read for the downloads that occurred.

## Assumptions & Open Questions

- The report format is plain text and stable enough to compare the candidate run with the merged `main` run by eye; a machine-readable form is not required. [assumption]
- Keeping the logs of a successful run under `target/` is harmless because `target/` is untracked; a later run's names never collide with them (timestamped). [assumption]
