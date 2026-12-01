# Observability Requirements — u2-engine-and-contract

What the engine lets a person or a test see. TimeTravel has no telemetry, no logging service and no dashboards (a decision carried over from U1), so observability here means: failures are specific and structured, and the measurements and records the project already keeps are extended to the new cases.

## Sources

- **REQ** `../../../inception/requirements-analysis/requirements.md`: NFR3 (the engine-speed record), NFR10 (specific errors).
- **NQ** `nfr-requirements-questions.md`: Q2, Q3 and Q5 (measurements and failure handling, all answered A).
- **PR** `performance-requirements.md` (the cases a to g) and `scalability-requirements.md` (the size figures and where they are published).
- **U1** `../../u1-walking-skeleton/nfr-requirements/observability-requirements.md`: no telemetry; the measurement and evidence records.

## Requirements

| ID | Requirement | How it is verified | Source |
|----|-------------|--------------------|--------|
| NFR10.11 | Every failure is a structured error naming the code, the field or limit and the rule, with a plain-language message (the contract's error body). The engine writes no log, no counter and no trace, and sends nothing anywhere. | The error tests of the Functional Design; inspection that the engine has no output other than its return value. | REQ NFR10, U1 |
| NFR10.12 | The measurements of NFR3.1 to NFR3.4, the response sizes and memory of NFR3.13, and the versions and licences of the new dependencies (NFR9.1) are recorded in the Bolt's checkpoint evidence, in the same fixed report layout U1 used, with the machine, the browser and its version, and the number of runs. The size figures are also published as expected sizes in the contract notes and the README (NFR3.15). | The evidence file in the unit record, the short summary in `docs/checkpoints/` and the two documents. | NQ Q2, Q3, Q5 |
| NFR3.18 | A test or measurement run reports the cases by the letters of NFR3.4 (a to g), so the baselines can be compared in later Bolts. | The report layout. | NQ Q2 |

## Assumptions & Open Questions

- None beyond those in the performance and scalability requirements. [NQ Q2, Q3]
