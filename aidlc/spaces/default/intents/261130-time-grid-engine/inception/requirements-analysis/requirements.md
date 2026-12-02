# Requirements — TimeTravel (MVP)

Sources: the approved intent statement (**IS**, `../../ideation/intent-capture/intent-statement.md`), the scope document (**SD**, `../../ideation/scope-definition/scope-document.md`), the team practices (**TP**, `../practices-discovery/team-practices.md`), the constraint register (**CR**, `../../ideation/feasibility/constraint-register.md`), the rough mockups (**WF** `../../ideation/rough-mockups/wireframes.md`, **UF** `../../ideation/rough-mockups/user-flow.md`) and the answered questions (**RA1–RA9**, `requirements-analysis-questions.md`; RA9 records the decisions the person confirmed when asking for changes after the first review). Terms are defined in the Glossary in `wireframes.md`; the ones this document leans on most are repeated below.

## Intent Analysis

- **Goal:** generate, represent and visualize the complete time grid for a requested musical range: every sample frame in the range, plus exact musical positions (bars, beats, subdivisions) on one timeline, including positions that fall between two frames. [IS]
- **Customers:** people who explore the grid in a browser, and developers whose tools need the same grid from a library or command line. One person may be both. [IS]
- **Shape:** one tempo, one repeating meter and one sample rate per timeline, with a shared origin for musical time and sample time. The same versioned public contract serves the Rust library, the command line tool and the WebAssembly interface, and a Leptos and Canvas 2D browser viewer explores the result. [IS] [SD] [CR]
- **Deployment shape:** a single-user tool that runs locally; there are no accounts, tenants, personal data or network services, so identity and personal-data conditions do not apply. [SD] [CR] [RA8]

Terms used below: a **tick** is a mark that shows a position on the grid; a **subdivision** (division) splits a beat into equal parts; the **origin** is where timeline time and frame numbering start (bar 1, beat 1, time 0, frame 0); a **sample frame** (frame) is one numbered position on the sample clock; the **exclusive end** of a range is the first frame just outside it; the **wire format** is how requests and results are encoded; a **beat span** is one beat group of the bar, which is the unit that is subdivided.

## Functional Requirements

### FR1 Timeline definition

The engine shall accept the settings that define one timeline. [IS]

- **FR1.1** The tempo is a positive number, which may be fractional, together with the note value it counts. The counted note is a whole, half, quarter, eighth, sixteenth or thirty-second note, optionally with one dot. [IS] [RA1] [RA2]
- **FR1.2** The time signature has a numerator from 1 through 32 and a denominator of 1, 2, 4, 8, 16 or 32. [RA2]
- **FR1.3** The beat grouping is a list of positive whole numbers that add up to the numerator, measured in notes of the denominator (for example 6/8 grouped 3+3, or 7/8 grouped 2+2+3). Each group is a beat span for subdivision. [IS] [RA2] [SD]
- **FR1.4** The sample rate is a positive whole number of frames per second. [IS] [RA1]
- **FR1.5** Bar numbering starts at 1, and bar 1, beat 1 is the origin: time 0 and frame 0. One tempo, one meter and one sample rate apply to the whole timeline. [IS] [RA1]
- **FR1.6** The tempo is written as base-10 digits with an optional decimal point followed by digits, and is interpreted exactly: 133.3 means exactly 1333/10. Other notations (a sign, an exponent, a decimal point with no digits after it or none before it) are rejected as invalid. [RA9] [CR]
- **FR1.7** An invalid or unrepresentable value is rejected with a structured error that names the field and the rule it broke; no partial result is returned. Invalid means, for example, a tempo that is zero, negative or not written as in FR1.6, a sample rate that is zero, negative or fractional, a denominator that is not allowed, a numerator outside 1 to 32, or a beat grouping that does not add up to the numerator. A value is unrepresentable when it, or a value derived from it (for example the end bar), exceeds the contract's documented exact input or arithmetic limits; it is rejected, and exactness is never given up to accept it. [RA1] [RA2] [RA9]
- **FR1.8** The contract documents the exact input and arithmetic limits, and they are decided in contract design. A value at a limit is accepted and a value just beyond it is rejected, and both cases are tested. [RA9]

Acceptance:
- Given 120 quarter-note BPM, 4/4 grouped 1+1+1+1 and 48,000 Hz, when the timeline is created, then it is accepted.
- Given the tempo "133.3", when the timeline is created, then the tempo is exactly 1333/10 quarter notes per minute.
- Given the tempo "1e2", "-120", "+120", ".5" or "120.", when the timeline is created, then it is rejected with an error naming the tempo and the accepted notation.
- Given a 4/4 timeline with grouping 1+1+1+2, when it is created, then it is rejected with an error naming the grouping and saying the parts must add up to 4.
- Given a time signature of 4/3, 0/4 or 33/4, when it is created, then it is rejected with an error naming the time signature.
- Given a start bar and bar count whose sum exceeds the contract's documented limit, when the range is requested, then it is rejected with a structured error naming the field and the limit, and the same request one step inside the limit is accepted.
- Boundary values: sample rate 1 is accepted; sample rate 0 and a negative or fractional sample rate are rejected; tempo just above 0 (for example 0.1) is accepted; tempo 0 is rejected.

### FR2 Range resolution

The engine shall resolve a requested range of whole bars to sample frames and exact musical positions. [IS]

- **FR2.1** A range is a start bar and a number of bars. Both are positive whole numbers. [IS] [RA1]
- **FR2.2** A range is half-open, [start, end), measured in exact frame coordinates. A sample frame belongs to the range when its timestamp is at or after the start and strictly before the end. The first frame is ceil(start) and the exclusive end is ceil(end), where ceil rounds up to the next whole frame. The result states the first frame, the frame count and the exclusive end, so the complete frame range is represented without listing every frame. [RA9] [IS] [SD]
- **FR2.3** Every frame in the range is part of the event space and is addressable. [IS]
- **FR2.4** A position keeps the same musical coordinate and elapsed time from the origin whether it is asked for in a single bar or inside a longer range. [IS]
- **FR2.5** A range of one bar is valid; a range that starts at bar 1 begins at frame 0. [RA1]
- **FR2.6** Querying adjacent bars together gives exactly the same frames as querying them separately, with no gap and no overlap, including when a bar boundary falls between two frames. [RA9]
- **FR2.7** The range-membership rule of FR2.2 only decides which whole frames belong to a range. It does not round an individual musical position, which stays exact and is governed by FR3.4. [RA9]

Acceptance:
- Given 120 quarter-note BPM, 4/4 and 48,000 Hz (a beat is 24,000 frames, a bar is 96,000), when bars 5 to 8 are requested, then the result starts at frame 384,000, covers frames 384,000 through 767,999, and has an exclusive end of 768,000, which is 8 to 16 seconds from the origin.
- Given the same settings, when bar 5 is requested alone and when bars 5 to 8 are requested, then bar 5 has the same positions in both results.
- Given 128 quarter-note BPM, 4/4 and 44,100 Hz (a beat is 20,671.875 frames, so the first bar ends at frame coordinate 82,687.5), when bar 1 is requested, then it holds frames 0 through 82,687 with an exclusive end of 82,688; when bar 2 is requested, then it holds frames 82,688 through 165,374 with an exclusive end of 165,375.
- Given the same settings, when bars 1 and 2 are requested together, then the result holds frames 0 through 165,374, which are exactly the frames of bar 1 followed by the frames of bar 2, with no gap and no overlap; frame 82,687 is in bar 1 only and frame 82,688 is in bar 2 only.
- Given a start bar of 0 or a bar count of 0, when the range is requested, then it is rejected with a field-specific error.

### FR3 Exact positions

The engine shall represent every musical position exactly and relate it to the sample frames. [IS]

- **FR3.1** A musical position is an exact point on the timeline, given by its bar, beat span and fraction of the beat span, together with its exact elapsed time from the origin. [IS]
- **FR3.2** A position that falls exactly on a frame reports that frame. A position between two frames reports the two frames it lies between and stays exact; it is never rounded silently. [IS] [WF]
- **FR3.3** Two distinct musical positions remain distinct even when a conversion maps them to the same frame address. [IS]
- **FR3.4** Where an integer frame address is needed for a between-frame position, the public contract defines the conversion and its rounding. That rule is an open contract-design decision, separate from the range-membership rule of FR2.2, and the conversion is tested separately once the rule is defined. [IS] [RA9]

Acceptance:
- Given 120 quarter-note BPM, 4/4 and 48,000 Hz, when the half-beat of the first beat is requested, then it is at 250 ms and exactly on frame 12,000.
- Given the same settings, when one seventh of the first beat is requested, then it is exactly 24,000/7 frames from the origin and lies between frames 3,428 and 3,429, whatever integer-frame rule is chosen later.
- Given the same settings, when the first one-fifth-of-a-beat tick and the first one-sixth-of-a-beat tick are requested, then they are at frames 4,800 and 4,000, which are 800 frames apart (about 16.67 ms).

### FR4 Subdivision grids

The engine shall generate subdivision positions on demand. [IS] [SD]

- **FR4.1** A caller can request any whole-number division of a beat span, where division 1 is the beat itself, down to one-frame spacing. A division that is zero, negative or fractional is rejected with a field-specific error. [SD] [RA9]
- **FR4.2** Only the requested divisions are generated; finer grids in the range are not expanded unless asked for. [IS]
- **FR4.3** When two or more requested divisions reach the same exact point, the result holds one position that names every requested division that reaches it. [IS]
- **FR4.4** A division whose step is exactly one frame or more inside a beat span is available there. A division whose step is less than one frame inside a beat span is reported as unavailable for that span, with the reason; it is not dropped silently. [SD] [WF] [RA9]
- **FR4.5** Asking for the same division twice returns it once. [RA9]
- **FR4.6** A request that would produce more subdivision positions than a stated limit is rejected before the subdivisions are expanded. The error names the limit and suggests a narrower range, fewer subdivision rows or a coarser division. The limits are set in contract design. The compact frame range of FR2.2 does not count towards the limit. [RA3]
- **FR4.7** Positions are returned in ascending exact musical order, and each position lists its division memberships in ascending order, so the same request always gives the same list. [RA9]
- **FR4.8** An empty list of divisions is valid. The result holds the range and its bar and beat structure, without subdivision ticks. [RA9]

Acceptance:
- Given 120 quarter-note BPM, 4/4 and 48,000 Hz and the divisions 2, 4 and 6, when the first beat is requested, then the half-beat at frame 12,000 appears once and names divisions 2, 4 (as 2/4) and 6 (as 3/6), in ascending order.
- Given the divisions 4, 2 and 4, when the first beat is requested, then division 4 appears once and the divisions are treated as 2 and 4.
- Given 7/8 grouped 2+2+3 at 120 quarter-note BPM and 48,000 Hz, so that the beat spans are 24,000, 24,000 and 36,000 frames, when division 30,000 is requested, then it is reported unavailable in the first two spans (0.8 frames per step) and available in the third (1.2 frames per step).
- Given 120 quarter-note BPM, 4/4 and 48,000 Hz, so that a beat is 24,000 frames, when division 24,000 is requested, then it is available with a step of exactly one frame, and when division 24,001 is requested, then it is unavailable in that beat group.
- Given a division of 0, -2 or 2.5, when it is requested, then it is rejected with a field-specific error.
- Given an empty list of divisions, when bar 1 is requested, then the result holds the range and its bar and beat structure and no subdivision ticks.
- Given a request for a 1/30,000 division across several hundred bars, when the result would exceed the stated limit, then the request is rejected with the limit named and no subdivisions are expanded.

### FR5 Public contract

The engine shall expose one stable, versioned contract for grid requests and results. [IS]

- **FR5.1** Every request and every result names the contract version. [RA4]
- **FR5.2** The library, the command line tool and the WebAssembly interface give the same meaning to the same declared version, so a given request produces the same musical positions and sample positions through each. Identical requests under the same contract version produce identical grid data across the three. [IS] [RA4] [RA9]
- **FR5.3** The contract defines musical coordinates, sample addresses, range boundaries (including the exclusive end) and how a result expresses division membership. [IS]
- **FR5.4** Before version 1.0 a new version may break compatibility; from 1.0 on, a change that breaks callers needs a new major version. [RA4]
- **FR5.5** A request that names an unsupported version is rejected with an error that lists the supported versions. [RA4]
- **FR5.6** The wire format, the integer-frame conversion rule and the numeric limits of FR4.6 are decided in contract design, and nothing in the requirements fixes them. [IS] [RA3]

Acceptance:
- Given a request that names version 99, when it is sent, then it is rejected and the error lists the supported versions.
- Given the same request through the library, the command line tool and the WebAssembly interface, when the results are compared, then every musical position and sample position is identical.

### FR6 Library, command line tool and browser bridge

- **FR6.1** The engine is available as a Rust library. [IS]
- **FR6.2** The command line tool reads one request from standard input and writes one parseable result on standard output with exit code zero. [RA9] [RA8]
- **FR6.3** On failure the command line tool writes one machine-readable error on standard error, with a stable error code and a human-readable message, leaves standard output empty, and exits non-zero. Empty or malformed input is an invalid request. Invalid requests and internal failures use different non-zero exit codes. The encoding and the numeric exit codes are decided in contract design. [RA8] [RA9]
- **FR6.4** A WebAssembly interface lets the browser call the engine with the same requests and results. [IS]
- **FR6.5** Cross-surface checks that the three surfaces agree are automated from the first slice. They cover the worked example, the 1/5-beat and 1/6-beat acceptance case, the four agreed meters and representative recorded results. [TP] [SD]
- **FR6.6** Recorded grid responses are kept so the browser's layout, zoom and navigation work can be developed and checked against the same contract. [IS]

Acceptance:
- Given a valid request, when the command line tool runs, then standard output holds exactly one result, standard error is empty and the exit code is 0.
- Given an invalid request, when the command line tool runs, then standard output is empty, standard error holds exactly one error with a code and a message, and the exit code is non-zero and differs from the code for an internal failure.

### FR7 Browser viewer

The viewer shall let a person choose a range, explore it and inspect the grid. [IS] [SD]

- **FR7.1** The settings bar holds tempo and the note value it counts, meter and beat grouping, sample rate, Start bar, Bars to show and an Update grid action. It opens with 120 quarter-note BPM, 4/4 grouped 1+1+1+1, 48,000 Hz, Start bar 1 and Bars to show 2 filled in, and an empty timeline until Update grid is chosen. [WF] [RA5]
- **FR7.2** Bars to show is a whole number of bars from 1 through N − 1. The value of N is an open browser-design decision. A value outside the allowed range is rejected with a plain-language message that names the rule. [IS] [WF]
- **FR7.3** The timeline shows a pinned ruler of bars and beats and aligned subdivision rows labeled as fractions of a beat. It starts with the 1/2, 1/3, 1/4, 1/5 and 1/6 rows, and the person can add or remove any whole-number division. Spans where a division is unavailable are marked and explained. [IS] [WF] [SD]
- **FR7.4** The person can pan by dragging and zoom around the pointer. Visible Zoom in, Zoom out and Fit range controls and a horizontal scrollbar do the same. Fit range shows the selected bars; zoom changes detail within them. [WF] [UF]
- **FR7.5** With the focus on the timeline, the keys + and − zoom, 0 fits the range, Left and Right move focus between ticks, Up and Down move focus between subdivision rows, and Enter selects the focused tick. Keyboard zoom keeps the focused tick in view. The keys for keyboard panning are settled in browser design, and NFR6 requires keyboard panning to be available. These keys work only while focus is on the timeline. [WF] [UF] [TP] [RA9]
- **FR7.6** The person can go from a bar overview down to individual sample frames, and a single-frame view shows adjacent frames. When ticks are too close together to draw, a density band stands in for them with a prompt to zoom in. [IS] [WF]
- **FR7.7** A tick can be selected by click or by Enter on the focused tick. Hover may add a brief preview, but nothing depends on it. The selected tick and the focused tick look different, and a tick that is both shows as [X]. [WF] [UF]
- **FR7.8** The inspector, a text panel below the timeline, describes the selected tick: bar, beat and fraction of a beat; the exact musical coordinate; the elapsed time from the origin; the frame it falls on, or the two frames it lies between; and the divisions that share the position. It does not claim a rounded frame. Positions shared by several rows are also shown by a guide line and distinct markers, so colour is never the only cue. [IS] [WF]
- **FR7.9** Changed settings apply only when Update grid is chosen. While an update is pending or after it fails, the last valid grid stays visible, dimmed and labelled as the previous result. The selection is kept during panning, zooming, pending updates and failed updates, and is cleared when changed settings or a changed range are applied successfully. Removing a row clears the selection only if the engine's own membership says that no remaining row reaches the selected position; if no remaining row reaches it but some could not be checked, the last selection is kept with an explicit unverified status that names those rows, and it is decided again when their membership is known. A fetch, an eviction or a failed check alone never clears the selection. [WF] [UF] [amended 2026-12-02, U5 Code Generation, with AC7.2.2]
- **FR7.10** On an invalid submission, focus moves to the first invalid field and the previous grid stays visible. Loading and error messages are announced as text. Only the latest submitted Update grid request may change the viewer's result or status; the result of an earlier request that arrives later is discarded. [WF] [UF] [RA9]
- **FR7.11** The viewer shows the empty, loading, validation-error, engine-error and dense-overview states described in the mockups. [WF]

Acceptance:
- Given the default settings and Update grid, when the first beat is zoomed until both ticks are selectable, the 1/6-beat tick is selected and then the 1/5-beat tick, then the inspector reports frame 4,000 and then frame 4,800. Any zoom level where both ticks can be selected passes.
- Given focus on the 1/6 row, when Right is pressed until the focus text reads "frame 4,000" and then Enter is pressed, then the inspector reports frame 4,000; when Up is pressed and Right or Left until the focus text reads "frame 4,800" and then Enter, then it reports frame 4,800 and the tick shows as [X].
- Given a selected tick and a failed update, when the failure is shown, then the previous grid is labelled "Previous result" and the selected tick is still selected.
- Given a successful update with changed settings, when the new grid appears, then the inspector shows nothing selected.
- Given two Update grid requests submitted one after the other, when the earlier request's result arrives after the later one's, then the viewer still shows the later request's result and status.
- Given an invalid Bars to show value, when Update grid is chosen, then focus is on that field and the previous grid is still visible.

## Non-Functional Requirements

- **NFR1 Exactness.** The engine keeps musical positions and elapsed times exact, with no floating-point rounding, in the engine and across its public interfaces. The viewer may approximate pixel positions and display decimals. [TP] [IS]
- **NFR2 Consistency and tested range.** The library, the command line tool and the WebAssembly interface return identical results for the same request. This is tested at sample rates 44.1, 48, 88.2, 96 and 192 kHz, at tempos from 20 to 400 BPM including fractional ones, near the origin and hundreds of bars into the timeline, and for the four agreed meters (4/4, 3/4, 6/8 grouped 3+3 with a dotted-quarter tempo, and 7/8 grouped 2+2+3). The tested range is test coverage, not a limit on accepted values. [CR] [SD] [RA1] [RA2]
- **NFR3 Engine speed.** A typical request (two bars, 120 quarter-note BPM, 4/4, 48 kHz, the five default subdivision rows) completes in under 50 milliseconds at the 95th percentile on the owner's M1 Pro MacBook, measured as repeated warm requests through the native library and through the initialized WebAssembly interface, including conversion of the result. Both timings are recorded. [RA7]
- **NFR4 Viewer smoothness (measured target).** Panning and zooming from the bar overview down to single-frame detail are measured on the reference laptop, with about 60 frames per second as the target, separately from browser start-up time and engine speed. The measured frame rates are recorded; this target is measured and reported, not a pass or fail gate. [CR] [RA7] [RA9]
- **NFR5 Browser support.** The viewer targets current Chrome, Firefox and Safari. The versions actually tested are recorded and the rest are marked unverified. [CR] [TP]
- **NFR6 Accessibility.** Acceptance checks, required and tested: keyboard operation of range selection, panning, zooming and tick inspection; visible focus; a text readout of the selected position that does not need hover; and status never shown by colour alone. The exact panning keys are settled in browser design. Design aim, not a pass or fail check: text contrast suited to WCAG AA. There is no formal conformance target. [CR] [WF] [RA9]
- **NFR7 Platform and build.** Apple-silicon macOS is the verified platform. The build, the command line tool and the viewer's local server are verified there from a clean checkout, with documented prerequisites and one command each to build the engine, run the command line tool and serve the viewer. Other systems are documented as unverified. [RA6] [TP]
- **NFR8 Quality gates.** Engine line coverage is at least 80%, checked by one documented local command that runs formatting, lint, build, tests and coverage before each merge. Lint warnings fail the check. The approved acceptance checks are required independently of the coverage percentage. Engine behaviour is tested before it is written; viewer interactions are tested as they are built. [TP]
- **NFR9 Cost and delivery.** Delivery is local only. The required build and verification toolchain is open source and uses no paid services. [CR] [TP]
- **NFR10 Determinism and error handling.** Identical requests under the same contract version produce identical grid data, in the same order, across the library, the command line tool and the browser bridge. Every failure is reported as a specific error and never as a partial or silent result. The first run works with no prior data, cache or configuration. [RA9] [RA3] [RA8]

## Constraints

- One tempo, one repeating meter and one sample rate per timeline, with a shared origin. [IS]
- Browser stack: Leptos and Canvas 2D; Rust engine; WebAssembly bridge. [IS]
- Local delivery only; no hosting or registry publishing in the first version. [CR] [TP]
- Open-source tooling only; no paid services. [CR] [TP]
- The project owner decides scope, priority and the public contract. [IS] [CR]
- Verified on Apple-silicon macOS only. [RA6]

## Assumptions

- The engine runs inside the browser through the WebAssembly interface, and the local server only serves files; the viewer makes no network calls to compute a grid. Reason: the intent describes a local tool, and the contract is shared by all three surfaces. [IS] [assumption]
- Frame counts and fraction parts in the tested range stay within the largest whole number a browser script holds exactly. Reason: carried from the feasibility assumptions; the wire format must say how larger values travel if this proves false. [CR] [assumption]
- Chrome, Firefox and Safari are available on the reference laptop for testing. Reason: unconfirmed; NFR5 records what was actually tested. [CR] [assumption]
- Identity, tenant and personal-data conditions do not apply, and there is no wall-clock time or network input to handle. Reason: single-user local tool. [IS] [RA8] [assumption]

## Out of Scope

- Sequencing, audio playback, phase alignment, and editing or saving musical content. [IS] [SD]
- Tempo, meter or sample-rate changes within one timeline. [IS] [SD]
- Settings persistence between visits and shareable links. [RA5]
- Hosting, registry publishing and operating systems other than Apple-silicon macOS (documented as unverified). [RA6] [TP]
- A theme-switch control (one layout serves light and dark themes). [WF]
- Tablet layouts. [WF]
- A general threshold for "nearly coincident" ticks; the 1/5-beat and 1/6-beat case is the measurable check. [IS]

## Open Questions

The project owner decides each of these in its design stage. [IS] [RA1] [RA3] [RA8] [RA9]

- The exclusive upper bound N on how many bars the viewer can show (browser design).
- The rule and rounding for converting an individual musical position to an integer frame address (contract design). The range-membership rule of FR2.2 is decided and is separate from this.
- The exact wire format, including how version numbers are written (contract design).
- The numeric exact input and arithmetic limits of FR1.7 and FR1.8 (contract design).
- The numeric size limits of FR4.6 (contract design).
- The numeric exit codes and the error encoding of FR6.3 (contract design).
- The keys for keyboard panning, which NFR6 requires, and which tick keyboard focus lands on after Up or Down (browser design). [WF]
- The remaining minor notes carried into the refined mockups. [WF]
- Which coverage tool and test tools are used, and whether a hosted remote or CI service will ever exist. [TP]
