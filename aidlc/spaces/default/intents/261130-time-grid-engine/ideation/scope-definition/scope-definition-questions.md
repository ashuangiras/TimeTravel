# Scope Definition & Prioritization — Questions

Reference: the approved intent statement (`../intent-capture/intent-statement.md`), the feasibility assessment (`../feasibility/feasibility-assessment.md`) and the constraint register (`../feasibility/constraint-register.md`). The workflow scope is `mvp`. The first version generates, represents and visualizes the grid with one tempo, one repeating meter and one sample rate per timeline, and leaves out sequencing, playback, phase alignment and editing or saving content.

Candidate capabilities drawn from the intent, used by the questions below:

- **CAP-1 Timeline model:** take tempo (with the note value it counts), time signature with beat grouping, and sample rate, and relate musical time to sample time from a shared origin.
- **CAP-2 Range resolution:** resolve a requested range (for example bars 5–8) to a first frame, a frame count and exact musical positions.
- **CAP-3 Subdivision grids:** generate a requested division (halves, thirds, quarters, fifths and finer) on demand, with one position identifying every division that reaches it.
- **CAP-4 Public contract:** a versioned definition of requests and results (musical coordinates, sample addresses, range boundaries, division membership).
- **CAP-5 Command line:** a CLI that lets other tools request a grid.
- **CAP-6 Browser bridge:** the WebAssembly interface the browser calls.
- **CAP-7 Range selection in the browser:** choose a starting bar and a number of bars.
- **CAP-8 Pan and zoom:** move from a bar overview down to individual sample frames.
- **CAP-9 Tick inspection:** select a tick and see its exact musical position, elapsed time, which rows share it, and its place relative to the sample grid.
- **CAP-10 Recorded grid responses:** saved results the browser can iterate against without the engine running.
- **CAP-11 Viewer usability:** keyboard-operable controls, visible focus and a text readout of the selected position.
- **CAP-12 Cross-surface checks:** tests proving the library, CLI and WebAssembly interface agree, using the worked example and the 1/5-beat and 1/6-beat acceptance case.

## Q1. [Product owner] What is the smallest first slice that still delivers value?

Context: the success picture needs both the browser exploration and a separate tool getting the same positions without the browser. This sets what the very first working version must demonstrate end to end.

- A. A thin end-to-end slice first: one timeline from the engine through the contract to a basic viewer, then widen each part
- B. The engine, contract, library and CLI complete first; the browser viewer after
- C. The engine and the browser viewer together first; the CLI afterwards
- D. Not yet defined
- X. Other (please specify)

[Answer]: A. Thin end-to-end slice. Use the known 120 quarter-note BPM, 4/4, 48 kHz example. Resolve one bar, generate its `1/5` and `1/6` grids, and render them in a basic browser viewer. Run the same request through the CLI to verify that the engine is usable independently. (2026-11-30T16:35:20Z, **Mode:** chat)

## Q2. [Product owner] Which capabilities are must-have, should-have, could-have or not in this version?

Context: my proposal is **Must have:** CAP-1 to CAP-9 and CAP-12 (they carry the success picture and the cross-surface agreement). **Should have:** CAP-10 recorded grid responses and CAP-11 viewer usability (the feasibility answers already set keyboard, focus and text-readout targets). **Could have:** none. **Won't have this time:** sequencing, playback, phase alignment, editing or saving content, tempo, meter or sample-rate changes within a timeline.

- A. Accept this classification
- B. Change it (say which capability moves and where)
- C. Not yet defined
- X. Other (please specify)

[Answer]: B. Move CAP-11 to Must have. Keyboard-operable controls, visible focus, and a text readout are already agreed usability targets. Must have: CAP-1 through CAP-9, CAP-11, and CAP-12. Should have: CAP-10 as a dedicated fixture mode for the viewer; keep representative recorded responses for parity tests under CAP-12. Out of scope: sequencing, playback, phase alignment, editing or saving musical content, and tempo, meter, or sample-rate changes within one timeline. (2026-11-30T16:35:20Z, **Mode:** chat)

## Q3. [Product owner] Are the dependencies between capabilities right?

Context: my reading is that the timeline model (CAP-1) comes first, then range resolution and subdivisions (CAP-2, CAP-3), then the contract (CAP-4), which the CLI, the browser bridge and the cross-surface checks (CAP-5, CAP-6, CAP-12) build on, and the viewer (CAP-7 to CAP-9, CAP-11) sits on the bridge. The recorded responses (CAP-10) depend on the contract only.

- A. Yes, that ordering is right
- B. Change it (say what)
- C. Not yet defined
- X. Other (please specify)

[Answer]: B. Define the contract alongside the timeline model. Agree on the public meaning of exact positions, frame addresses, ranges, and subdivision membership before the CLI and browser depend on it. Build the CLI and WebAssembly bridge against that shared contract. Keep `N`, integer-frame rounding, and wire format deferred to their agreed design stages. (2026-11-30T16:35:20Z, **Mode:** chat)

## Q4. [Product owner] What sequencing do you prefer?

Context: the feasibility assessment lists risks mostly in the browser (smoothness at deep zoom, passing large exact numbers, the not-yet-installed toolchain).

- A. Risk-first: prove the riskiest parts (the browser build path, exact numbers across the bridge, smooth zoom) early, then build out the rest
- B. Dependency-first: build in strict order from the engine upward
- C. Value-first: build the most visible viewer features first
- D. Not yet defined
- X. Other (please specify)

[Answer]: A. Risk-first. Prove the Leptos/WebAssembly build early. Verify that a request with fractional BPM far from the origin preserves exact positions across the browser boundary. Then measure pan and zoom at both bar overview and single-frame detail on the M1 Pro MacBook. Keep 60 FPS as a target. (2026-11-30T16:35:20Z, **Mode:** chat)

## Q5. [Product owner] Are there hard deadlines tied to any capability?

Context: the feasibility answers say there is no fixed deadline or budget.

- A. None; the earlier answer stands
- B. Yes (say which capability and when)
- C. Not yet defined
- X. Other (please specify)

[Answer]: A. No hard deadline. The feasibility answer stands. (2026-11-30T16:35:20Z, **Mode:** chat)

## Q6. [Product owner] Which time signatures and beat groupings must the first version cover?

Context: the intent says beat grouping describes how a bar is felt and divided (for example two groups of three eighth notes in 6/8) and that a tempo can count a dotted-quarter note. This sets how wide the timeline model must be in the first version.

- A. Simple meters such as 4/4 and 3/4, plus compound meters such as 6/8 with explicit beat grouping and dotted-quarter tempos
- B. Any meter with explicit beat grouping, including irregular ones such as 7/8 grouped 2+2+3
- C. Only 4/4 for the first version
- D. Not yet defined
- X. Other (please specify)

[Answer]: B. Include irregular beat groupings. Use one explicit grouping model for simple, compound, and irregular meters. Verify 4/4, 3/4, 6/8 grouped `3+3` with dotted-quarter BPM, and 7/8 grouped `2+2+3`. Each group defines a beat span for subdivision. (2026-11-30T16:35:20Z, **Mode:** chat)

## Q7. [Product owner] Which subdivisions must the first version generate?

Context: the intent names halves, thirds, quarters, fifths and finer divisions, down to one-frame spacing on demand.

- A. Any whole-number division of a beat that the caller asks for, down to one-frame spacing
- B. A fixed set (halves, thirds, quarters, fifths, sixths, sevenths) in the first version, with other divisions later
- C. Not yet defined
- X. Other (please specify)

[Answer]: A. Generate requested whole-number subdivisions on demand. For each beat span, support divisions down to one-frame spacing. The response identifies which requested grids share an exact position. Positions retain their exact coordinates when they fall between frames, and the complete sample-frame range stays available independently of the requested subdivisions. (2026-11-30T16:35:20Z, **Mode:** chat)

## Consolidated Summary Confirmation

- First slice: a thin end-to-end slice using 120 quarter-note BPM, 4/4, 48 kHz; resolve one bar, generate its 1/5 and 1/6 grids, render them in a basic browser viewer, and run the same request through the CLI to show the engine works independently (Q1)
- Priorities: Must have CAP-1 to CAP-9, CAP-11 and CAP-12; Should have CAP-10 as a dedicated viewer fixture mode, with representative recorded responses kept for parity tests under CAP-12; out of scope are sequencing, playback, phase alignment, editing or saving content, and tempo, meter or sample-rate changes within a timeline (Q2)
- Dependencies: define the contract alongside the timeline model (meaning of exact positions, frame addresses, ranges, subdivision membership) before the CLI and browser depend on it; build the CLI and WebAssembly bridge against it; N, integer-frame rounding and wire format stay deferred to their design stages (Q3)
- Sequencing: risk-first; prove the Leptos/WebAssembly build early, verify exact positions for fractional BPM far from the origin across the browser boundary, then measure pan and zoom at overview and single-frame detail on the M1 Pro MacBook with 60 FPS as a target (Q4)
- Deadlines: none (Q5)
- Meters: one explicit grouping model for simple, compound and irregular meters; verify 4/4, 3/4, 6/8 grouped 3+3 with dotted-quarter BPM, and 7/8 grouped 2+2+3; each group defines a beat span for subdivision (Q6)
- Subdivisions: any requested whole-number division of each beat span down to one-frame spacing, generated on demand; the response says which requested grids share an exact position; between-frame positions keep exact coordinates; the full frame range stays available independently of requested subdivisions (Q7)

Does this all look correct before I generate the artifact?

- Looks correct
- Request changes

[Answer]: Looks correct
