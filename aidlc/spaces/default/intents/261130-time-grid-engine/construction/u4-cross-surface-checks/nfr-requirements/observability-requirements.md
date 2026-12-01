# Observability Requirements — u4-cross-surface-checks

What the checks must report so a failure or a slow step can be understood, for Bolt 4 (unit U4). The product keeps no logs and no metrics. Observability here is the quality of the check output and the step timings. Every requirement has a detailed ID that extends its inception ID.

## Sources

- **REQ** `../../../inception/requirements-analysis/requirements.md`: NFR8, NFR10.
- **FD** `../functional-design/rules.md` (BR3.1, BR3.3, BR4.2); **NQ** Q2.

## Requirements

| ID | Requirement | How it is verified | Source |
|----|-------------|--------------------|--------|
| NFR8.4 | **Step 4c has its own timer** and prints its time and the running total, like every other step; the final summary lists it. Both the step's time (expected 90 seconds or less) and the total (about five minutes) are recorded at the first implementation run and at the checkpoint. | The output of `bash scripts/check.sh`. | NQ Q2, FD BR3.3 |
| NFR8.5 | **A matrix difference names where it is**: the line number, its section (`worked-examples`, `nfr2-matrix`, `seeded`, `deliberately-refused`), the surface that differs, and the first position at which the texts differ (not the whole 25 MB text). | A test with a deliberately altered surface answer that checks the message. | FD BR3.1, S16 |
| NFR8.6 | **An error-case difference names the case** and the expected and actual code and rule or limit name; a completeness failure names the missing or unknown entry. | The error-matrix tests. | FD BR4.1, BR4.2 |
| NFR8.7 | **A recorded-example difference names the example** (by name) and, for the model check, the field that differs. | The regeneration-equality and engine-versus-record tests. | FD BR1.3 |
| NFR8.8 | **The checkpoint report** shows: the test count and the engine-scope coverage; the time of every step of `scripts/check.sh` with step 4c and the total set against their aims; the agreement results of the matrix and the error matrix (counts of lines and cases and the surfaces covered); the lookup tests; the committed test-data size against the 2 MB aim; the departure of divisions 24,000 and 24,001 from the recorded examples (owner decision Q2 of functional design); and the unverified browser items. | The checkpoint evidence file. | FD, B3 checkpoint format |
| NFR10.14 | The product writes **no log and no metric**, and the lookup prints nothing. Test output is printed only by the test harness and by the step timers. | Inspection. | REQ NFR9, U1 |

## Assumptions & Open Questions

- No dashboards or alerts apply. [REQ NFR9]
