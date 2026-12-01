# Observability Design — u2-engine-and-contract

The engine has no telemetry. What can be seen is its structured errors and the evidence the Bolt records.

## Sources

- **NR** `../nfr-requirements/observability-requirements.md`.
- **NDQ** `nfr-design-questions.md`: Q2 (per-step timings).
- **U1** `../../u1-walking-skeleton/nfr-design/observability-design.md`.

## Design

| ID | Design | Source |
|----|--------|--------|
| NFR10.11 | Failures are `ContractError` values (code, field or limit, rule, plain message). The engine writes no log, counter or trace and sends nothing anywhere. | NR NFR10.11 |
| NFR10.12 | The checkpoint evidence (full file in the unit record, short summary in `docs/checkpoints/`) records the baselines a to g, response sizes and memory, dependency versions, licences and dates, the total and per-step times of `scripts/check.sh`, the compatibility evidence, and the browsers rerun with versions. | NR NFR10.12, NDQ Q2 |
| NFR3.18 | Reports name cases by their letters a to g. | NR NFR3.18 |
| NFR8.3 | `scripts/check.sh` prints each step's elapsed time and the total, so a run that passes the five-minute aim can be diagnosed. | NDQ Q2 |

## Assumptions & Open Questions

- None.
