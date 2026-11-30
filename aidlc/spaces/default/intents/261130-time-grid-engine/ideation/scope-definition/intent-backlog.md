# Intent Backlog — TimeTravel (MVP)

Sources: the scope document (`scope-document.md`, **SD**), this stage's answered questions (`scope-definition-questions.md`, **SQ1–SQ7**), the intent statement (**IS**, `../intent-capture/intent-statement.md`), the feasibility assessment (**FA**, `../feasibility/feasibility-assessment.md`) and the constraint register (**CR**, `../feasibility/constraint-register.md`).

The backlog lists provisional units of work (proto-Units), ordered risk-first as the person chose. Later stages (Units Generation) may split or merge them; they are not a design. [SQ4] [SD]

## Prioritized Backlog

| Order | Proto-Unit | Capabilities | Priority | Why here | Source |
|-------|-----------|--------------|----------|----------|--------|
| 1 | **Thin slice and risk proof**: one bar at 120 quarter-note BPM, 4/4, 48 kHz, its 1/5 and 1/6 grids, a basic viewer, and the same request through the command line; the Leptos and WebAssembly build path; exact positions for fractional BPM far from the origin across the browser boundary; first pan and zoom measurement on the reference laptop | Early slice of CAP-1 to CAP-9 | Must have | Proves the riskiest parts first (browser build, exact numbers across the bridge, smooth zoom) and shows the engine works without the browser. | [SQ1] [SQ4] [FA] |
| 2 | **Timeline model and public contract**: tempo, meters with beat grouping, sample rate, range resolution, subdivision grids and membership, and the contract meaning of positions, frame addresses, ranges and membership | CAP-1, CAP-2, CAP-3, CAP-4 | Must have | The contract is defined alongside the model and agreed before the command line and browser depend on it. | [SQ3] [SQ6] [SQ7] |
| 3 | **Command line and WebAssembly bridge, with cross-surface checks**: both surfaces built against the contract; library, command line and WebAssembly interface agree on the worked example, the 1/5-beat and 1/6-beat case and representative recorded responses | CAP-5, CAP-6, CAP-12 | Must have | Gives other tools the grid without the browser and gives the browser its entry point. | [SQ2] [SQ3] [IS] |
| 4 | **Browser viewer**: range selection, pan and zoom from bar overview to single frames, tick inspection, keyboard-operable controls, visible focus and a text readout | CAP-7, CAP-8, CAP-9, CAP-11 | Must have | Builds on the bridge; delivers the exploration experience the success picture describes. | [SQ2] [IS] [CR C-06, C-08] |
| 5 | **Viewer fixture mode**: the viewer iterates against recorded grid responses | CAP-10 | Should have | Helps layout, zoom and navigation work proceed against the same contract, but the viewer works without it. | [SQ2] [IS] |

## Not in the Backlog (Won't Have This Time)

Sequencing, audio playback, phase alignment, editing or saving musical content, and tempo, meter or sample-rate changes within one timeline. [SQ2] [IS]

## Acceptance Anchors Carried Into the Backlog

- At 120 quarter-note BPM, 4/4 and 48 kHz: the half-beat at frame 12,000, one seventh of the first beat at exactly 24,000/7 frames, bars 5–8 as frames 384,000 to 767,999, bar 5 identical alone or inside bars 5–8. [IS]
- The first nonzero 1/5-beat and 1/6-beat ticks of the first beat are selectable and the inspector reports frame 4,800 and frame 4,000. [IS] [CR C-07]
- Meters verified: 4/4, 3/4, 6/8 grouped 3+3 with dotted-quarter BPM, 7/8 grouped 2+2+3. [SQ6]

## Dependencies

- Proto-Unit 2 precedes 3; 3 precedes 4; 5 depends on the contract only. Proto-Unit 1 is a thin vertical slice that runs first and is widened by the later ones. [SQ3] [SQ4]
- The three deferred decisions (N, integer-frame rounding, wire format) stay with the project owner and are settled in their design stages. [IS] [CR D-01, D-02, D-03]

## Assumptions & Open Questions

None beyond the three deferred decisions above. [SD]
