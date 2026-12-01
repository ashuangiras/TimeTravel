# Reliability Requirements — u4-cross-surface-checks

What must stay true when the lookup is wrong input, a fixture is damaged, or a check meets a failure, for Bolt 4 (unit U4). The product has no availability target (local, offline). Reliability here means: one answer or one structured failure, checks that cannot pass by accident, and checks that cannot hang. Every requirement has a detailed ID that extends its inception ID.

## Sources

- **REQ** `../../../inception/requirements-analysis/requirements.md`: NFR1, NFR2, NFR10.
- **FD** `../functional-design/rules.md`; **NQ** Q1, Q2.

## Requirements

| ID | Requirement | How it is verified | Source |
|----|-------------|--------------------|--------|
| NFR10.7 | **One outcome.** A lookup gives one record or a plain miss; a set that could give two records cannot be built, and a failed build gives no set. A miss is never an error and never a partial result. | The lookup tests S8 to S13. | FD BR2.2, BR2.4, REQ NFR10 |
| NFR10.8 | **A damaged or drifted fixture fails loudly.** A recorded file that differs from what the independent reference model writes, an engine answer that differs from its record, a matrix line on which one surface differs, or a case that no longer produces its intended error fails the check and names the example or the line, its section and the surface. | The regeneration-equality test, the engine-versus-record test, the matrix test and the error-matrix test. | FD BR1.3, BR3.1, BR4.2 |
| NFR10.9 | **The oldest records are frozen.** The four U1 examples and the two U1 limit regressions stay byte for byte, pinned by their digests, and the model's answer for each U1 example equals what U1 recorded. | The compatibility test (changed to allow the new files beside the four) and the model-versus-U1 test. | FD BR1.1, BR2.5 |
| NFR10.10 | **Checks cannot pass by being skipped.** A missing tool (Node, wasm-bindgen, the pinned toolchain) fails the step with the fix named; the matrix and 24,000/24,001 tests are marked ignored for steps 4 and 5 only so that step 4c runs them, and **step 4c fails if it runs zero tests** (so a renamed test or a wrong filter cannot make it vacuously green). | The step's check on the number of tests it ran; the existing missing-tool messages. | FD BR3.3, U1 NFR7.2 |
| NFR10.11 | **The split model check cannot drift.** The engine test (library equals model) and the CLI test (real program and bridge equal library) read the **same** committed request file, and the two tests each fail if the file's content is not the expected request (divisions 24,000 and 24,001, 120 BPM, 4/4, 48 kHz, one bar), so changing the file in one place cannot leave the other half checking a different request. | A digest or content assertion in both tests. | NQ Q1 |
| NFR10.12 | **Process failures are reported, not hidden.** A child that exits with the wrong code, writes to the wrong stream, writes more than one line, hangs (60 s bound), or cannot be started fails its check with the case name and both streams' summary. A broken pipe or a write failure in the real program stays the U3 behaviour and is not part of this check. | The helper's own tests, including a child that never exits. | FD BR3.5, BR4.3 |
| NFR10.13 | **Every error case states its own intent.** The committed expected document of each case is its intent (its code and rule or limit name), and the completeness test fails when a documented reachable entry has no case or a case names an entry that does not exist. | BR4.1 and BR4.2 tests. | FD BR4.1 |
| NFR1.1 | Exactness is preserved: recorded results and model results use exact decimal strings and fractions, never floating point; the hand-worked values are asserted independently of the model and the engine. | The hand-worked test (BR1.4). | FD BR1.4, REQ NFR1 |

## Assumptions & Open Questions

- Recovery, backup and availability do not apply: there is no running service and no stored data. [REQ NFR9]
