# Monitoring Design — u4-cross-surface-checks

There is no running service, so monitoring means the evidence the pre-merge command and the checkpoint report give: step times, test counts, coverage, data size and the lookup timing. Nothing here alerts anyone; a failure stops the merge. Everything is tabular.

## Sources

- **NDS** `../nfr-design/observability-design.md` (OD1 to OD8), `performance-design.md` (PD7, PD9); **NR** `../nfr-requirements/observability-requirements.md`; **U3** `../../u3-surfaces/infrastructure-design/monitoring-design.md`.

## Metrics and indicators

| Metric | Source | Threshold | Why it matters |
|--------|--------|-----------|----------------|
| Step 4c time | The step's own timer in `scripts/check.sh` | Expectation 90 seconds or less; recorded, not a gate | The owner's running-time expectation (NFR3.4) |
| Whole pre-merge time | The total printed by `scripts/check.sh` | Aim about five minutes; recorded, not a gate | The agreed aim (NFR3.5) |
| Every other step's time | The step table printed at the end | Reported beside the aim; the slowest are named if an aim is missed | Lets a proposal point at the right step (PD7) |
| Matrix coverage | `matrix.rs` (the tested-range check) | Every part of the NFR2 range present in the 821 requests | Keeps the tested range from shrinking (NFR2.1) |
| Matrix and error-matrix agreement | `matrix.rs`, `agreement.rs` | Zero differences on every surface that can take the case | NFR2, NFR10 |
| Tests passed per step 4c command | Captured cargo output | Equal to the count declared in the script, and not zero | No vacuous pass (NFR10.10) |
| Engine-scope line coverage | Step 5 (`cargo llvm-cov`) | At least 80%; never lowered | NFR8 |
| Committed test data size | Step 3c | At most 2,000,000 bytes; each recorded file at most about 60,000 bytes | NFR2.3 |
| Lookup timing | A lookup test run with `-- --nocapture` once at the checkpoint | Lookup well under 1 ms and set build well under 50 ms; recorded, not gates | NFR3.3 |

## Inherited figures (not re-measured)

| Figure | Where it stays | What U4 does with it |
|--------|----------------|----------------------|
| Library and bridge speed (NFR3.1): typical request native p95 0.101 ms, Chrome bridge p95 0.250 ms | U2 checkpoint evidence | Not re-measured: U4 changes neither path. The checkpoint says so |
| Heavy-case provisional targets and the CLI baselines (NFR3.2) | U2 and U3 checkpoint evidence | Unchanged and cited; CLI timings stay baselines with no verdict |
| All of the above (NFR3.8) | Handed to every later Bolt | A later Bolt that changes the engine, the bridge or the tool re-measures the same cases and the step times and reports any change |

## Alerts

| Alert | Condition | Severity | Routes to |
|-------|-----------|----------|-----------|
| Pre-merge command fails | Any step exits non-zero | Blocks the merge | The terminal, naming the failed step |
| Step 4c ran no test or the wrong number | The captured `test result:` line is missing, shows zero passed, or differs from the declared count | Blocks the merge | The terminal, with the captured output |
| A surface differs | Matrix, recorded-example or error-case comparison fails | Blocks the merge | The terminal, naming line, section and surface (or case or example) |
| A time aim is missed | Step 4c above 90 seconds or the total above about five minutes | Reported at the checkpoint with proposals; the owner decides | The checkpoint report |
| Data size over the limit | Step 3c, or the per-file test | Blocks the merge | The terminal |

## SLIs and SLOs

| SLI | SLO target | Measurement window |
|-----|------------|--------------------|
| Pre-merge run passes on the merged commit | 100% before a Bolt is considered done | Once per Bolt, on `main` after the squash merge |
| Matrix agreement | All 821 requests and all error cases agree across the applicable surfaces | Every pre-merge run |
| Step 4c time | 90 seconds or less (expectation) | The first implementation run and the checkpoint run |
| Whole pre-merge time | About five minutes (aim) | The first implementation run and the checkpoint run |

## Logs and tracing

None are kept. The pre-merge command prints each step and its time; failing tests print what differs (OD2). The checkpoint evidence file in the unit record (with a short summary in `docs/checkpoints/b4-u4-cross-surface-checks.md`) holds the figures: tests and coverage, every step time, matrix and error-matrix counts, the lookup timing, the data size, the departure of divisions 24,000 and 24,001, the machine and tool versions (OD6), and the unverified browser items. No dashboards.

## Assumptions & Open Questions

- None.
