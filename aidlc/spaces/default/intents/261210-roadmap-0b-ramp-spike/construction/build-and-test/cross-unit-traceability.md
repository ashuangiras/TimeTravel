# Cross-unit traceability: roadmap stage 0b (exact stepped-ramp feasibility spike)

This build is zero-Unit (bugfix scope): the one stage-level Code Generation record is the only "unit". The IDs are the five decisions D1 to D5 of the approved plan (`code-generation-plan.md`); the plan has no FR, NFR or story IDs.

| ID | Decision | Covered | Owning stage | Target |
|---|---|---|---|---|
| D1 | a ramp is a list of exact bar-aligned steps on a lattice | yes | code-generation (stage level) | `aidlc/spaces/default/intents/261210-roadmap-0b-ramp-spike/construction/build-and-test/test-results.md` (spike results) |
| D2 | primary lattice q = 8, other q values as sensitivity runs | yes | code-generation | `aidlc/spaces/default/intents/261210-roadmap-0b-ramp-spike/construction/build-and-test/test-results.md` |
| D3 | the oracle shares no code with the engine | yes | code-generation | `aidlc/spaces/default/intents/261210-roadmap-0b-ramp-spike/construction/code-generation/spike-report.md` |
| D4 | no committed fixture bytes | yes | code-generation | `aidlc/spaces/default/intents/261210-roadmap-0b-ramp-spike/construction/build-and-test/build-instructions.md` |
| D5 | a report with a recommendation; the owner decides; Part 2 stays a separate gate | yes | code-generation | `aidlc/spaces/default/intents/261210-roadmap-0b-ramp-spike/construction/build-and-test/test-results.md` (decisions on record) |

The code is on the branch `roadmap-0b-ramp-spike`, not in the main working tree; the targets above are the record files that name it.
