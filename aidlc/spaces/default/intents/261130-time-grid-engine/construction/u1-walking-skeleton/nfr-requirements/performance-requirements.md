# Performance Requirements — u1-walking-skeleton

How fast the engine answers and how smoothly the viewer zooms, for the walking skeleton (Bolt 1, unit U1). The targets come from the project requirements; U1 takes an early measured baseline and does not use them as merge gates. Each requirement has a detailed ID that extends its inception ID (for example NFR3.1 extends NFR3).

## Sources

- **REQ** `../../../inception/requirements-analysis/requirements.md`: NFR3 (engine speed), NFR4 (viewer smoothness), NFR5 (browser support), NFR6 (accessibility).
- **NQ** `nfr-requirements-questions.md`: Q1 (measurements, answered A) and the confirmation notes.
- **FD** `../functional-design/functional-spec.md` and `frontend-components.md`: the default two-bar request, the zoom path (three Zoom in presses from the overview to the first beat) and the accessibility basics U1 includes.
- **UW** `../../../inception/units-generation/unit-of-work.md`: what U1 verifies and what later units finish.
- **DP** `../../../inception/delivery-planning/bolt-plan.md` and `risk-and-sequencing-rationale.md`: the targets are measured, not merge gates; a miss is recorded with a proposed fix.

## Engine speed

| ID | Requirement | How it is verified | Source |
|----|-------------|--------------------|--------|
| NFR3.1 | The typical request is the default two-bar request: start bar 1, two bars, 120 quarter-note BPM, 4/4 grouped 1+1+1+1, 48 kHz, divisions 2 to 6. | Fixed by the U1 fixture for the two-bar case. | REQ NFR3, NQ Q1 |
| NFR3.2 | Through the native library, the warm 95th-percentile (p95) time for that request is measured over repeated requests after warm-up, and recorded. The target is under 50 ms. | A repeatable benchmark run at the U1 checkpoint on the owner's M1 Pro MacBook; the count of runs, p50, p95 and the machine are recorded. | REQ NFR3, NQ Q1 |
| NFR3.3 | Through the initialized WebAssembly bridge, the same measurement is taken for the whole call, including the conversion of the result into the form the viewer reads. The target is under 50 ms p95. | The same benchmark driven through the bridge in a browser; the browser and its version are recorded. | REQ NFR3, NQ Q1 |
| NFR3.4 | Start-up (loading and initializing the WebAssembly module) is measured separately and is not part of the 50 ms figure. | Recorded as its own number at the checkpoint. | REQ NFR4, NQ Q1 |
| NFR3.5 | The 50 ms target is not a merge gate. If it is missed, the measurement is recorded and a fix is proposed. | Checkpoint report. | REQ NFR3, DP |

## Viewer smoothness

| ID | Requirement | How it is verified | Source |
|----|-------------|--------------------|--------|
| NFR4.1 | While zooming from the two-bar overview to the first beat (three Zoom in presses), the browser frame rate is measured and recorded. This is an early baseline for the 60 frames-per-second (FPS) target. | A recorded measurement in the browser used for the demo, with the browser version. | REQ NFR4, NQ Q1 |
| NFR4.2 | The 60 FPS target is kept separate from the 50 ms engine target; neither is derived from the other, and neither is a merge gate. A miss is recorded with a proposed fix. | Checkpoint report lists the two targets in separate rows. | REQ NFR4, NQ Q1, DP |
| NFR4.3 | **Handed to U5 and U6.** Panning is not part of U1, so it is not measured here; the Bolt that adds panning measures it. | Recorded as a handoff in `traceability.json`. | REQ NFR4, NQ Q1 |

## Browser support and accessibility of the viewer

| ID | Requirement | How it is verified | Source |
|----|-------------|--------------------|--------|
| NFR5.1 | The viewer targets current Chrome, Firefox and Safari. At the U1 checkpoint the developer agent runs the manual checks in the browsers it can reach and records each browser's version; the owner covers checks the agent cannot reach. | The checkpoint record lists the versions actually tested. | REQ NFR5, DP |
| NFR5.2 | Any target browser not tested is marked **unverified**; the other browsers' checks continue. | The checkpoint record. | REQ NFR5, DP |
| NFR6.1 | U1 keeps the accessibility basics already designed: one Tab stop on the timeline, keyboard selection of ticks (frames 4,000 and 4,800 selectable by click and by keyboard), visible focus, a text readout of the selected position that does not need hover, and status never shown by colour alone. | The manual browser checklist and the automated viewer tests for the keyboard model. | REQ NFR6, FD |
| NFR6.2 | Text contrast aims at WCAG AA (a published accessibility guideline) as a design aim; it is not a pass or fail check. | Noted in the checklist; no gate. | REQ NFR6 |
| NFR6.3 | **Handed to U5 and U6.** Keyboard operation of range selection, panning and zooming (the keys + and −, 0 to fit) are not part of U1's basic keyboard model. | Recorded as a handoff in `traceability.json`. | REQ NFR6, UW |
| NFR5.4 | **Handed to U5, U6 and U8.** The later viewer Bolts add their own browser-version records and manual checks. | Recorded as a handoff in `traceability.json`. | REQ NFR5, DP |

## Handed to later units

These are also recorded as handoffs in `traceability.json`.

- **Re-measurement of the 50 ms engine target:** natively in U2 and through the bridge in U3, as the Bolt plan assigns. U1's figures are the early baseline. [DP]
- **Re-measurement of the 60 FPS target:** in U5, U6 and U8 as the viewer grows; panning is first measured when U5 and U6 add it (NFR4.3). [DP] [REQ NFR4]
- **Keyboard range selection, panning and zoom accessibility checks (NFR6.3):** U5 and U6. [REQ NFR6]
- **Browser-version records (NFR5.4):** U5, U6 and U8. [DP]

## Assumptions & Open Questions

- The benchmark's exact method (how many warm-up and measured runs, and the tool) is decided in Code Generation; the requirement is repeated warm requests with the p95 recorded. [NQ Q1]
- Whether the engine's 50 ms target holds in the browser's WebAssembly build is unknown until measured; a miss is recorded and a fix proposed. [REQ NFR3] [assumption]
