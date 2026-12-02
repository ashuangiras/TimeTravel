# User Stories — TimeTravel (MVP)

Sources: the approved requirements (**REQ**, `../requirements-analysis/requirements.md`, FR and NFR IDs), the personas (**PER**, `personas.md`), the team practices (**TP**, `../practices-discovery/team-practices.md`), the scope document (**SD**, `../../ideation/scope-definition/scope-document.md`), the rough mockups (**WF**, **UF**) and the answered story plan (**UQ1–UQ5**, `user-stories-questions.md`). Acceptance criteria use Given/When/Then and carry the worked examples already in the requirements. Terms are defined in the Glossary in `../../ideation/rough-mockups/wireframes.md`.

## How to Read This Document

- **Story IDs** are `US{group}.{seq}`; **acceptance criterion IDs** are `AC{group}.{seq}.{n}`. Groups follow the requirement groups. [UQ2]
- **Priority** is must have, should have, could have or won't have, taken from the approved scope. [SD] [UQ5]
- **First slice** marks an acceptance criterion that the thin end-to-end slice needs: one bar at 120 quarter-note BPM, 4/4 and 48 kHz run through the Rust library, the command line tool and the browser bridge, with the 1/5 and 1/6 ticks selected independently in the viewer to verify frames 4,800 and 4,000. The library, the command line tool and the bridge run the one-bar request; the viewer path uses the viewer's pre-filled two bars, whose first bar is that same bar. Only the marked criteria are in the slice; the rest of each story is built later. [TP] [UQ2]
- **Requirements** lists the FR and NFR IDs a story covers.

## Story Map

| Group | Story | Persona | Priority | Requirements | In first slice |
|-------|-------|---------|----------|--------------|----------------|
| US1 Timeline definition | US1.1 Define a timeline | Tool developer | Must have | FR1.1–FR1.6, NFR1 | AC1.1.1 |
| | US1.2 Get clear errors for invalid or unrepresentable values | Tool developer | Must have | FR1.7, FR1.8 | none |
| US2 Range resolution | US2.1 Resolve a bar range to frames | Tool developer | Must have | FR2.1–FR2.7 | AC2.1.1 |
| US3 Exact positions | US3.1 Read exact positions, including between frames | Tool developer | Must have | FR3.1–FR3.4, NFR1 | AC3.1.1 |
| US4 Subdivision grids | US4.1 Request subdivision grids on demand | Tool developer | Must have | FR4.1–FR4.5, FR4.7, FR4.8 | AC4.1.1 |
| | US4.2 Be protected from oversized requests | Tool developer | Must have | FR4.6 | none |
| US5 Public contract | US5.1 Rely on one versioned contract | Tool developer | Must have | FR5.1–FR5.6, NFR10 | AC5.1.1 |
| US6 Library, CLI and bridge | US6.1 Use the library and the command line tool | Tool developer | Must have | FR6.1–FR6.3, NFR10 | AC6.1.1 |
| | US6.2 Trust that the three surfaces agree | Tool developer | Must have | FR6.4, FR6.5, NFR2, FR5.2 | AC6.2.1 |
| | US6.3 Develop the viewer against recorded grid responses | Grid explorer | Should have | FR6.6 | none |
| US7 Browser viewer | US7.1 Choose settings and a range and see the grid | Grid explorer | Must have | FR7.1, FR7.2, NFR6 | AC7.1.1 |
| | US7.2 See aligned subdivision rows and adjust them | Grid explorer | Must have | FR7.3, NFR6 | AC7.2.1 |
| | US7.3 Pan and zoom from overview to single frames | Grid explorer | Must have | FR7.4–FR7.6, NFR6 | AC7.3.1 |
| | US7.4 Inspect a tick | Grid explorer | Must have | FR7.7, FR7.8, NFR6 | AC7.4.1 |
| | US7.5 Keep my place through updates, failures and errors | Grid explorer | Must have | FR7.9–FR7.11, NFR6 | none |

The requirement groups roll up to their stories: FR1 to US1.1 and US1.2; FR2 to US2.1; FR3 to US3.1; FR4 to US4.1 and US4.2; FR5 to US5.1; FR6 to US6.1, US6.2 and US6.3; FR7 to US7.1 through US7.5. [REQ]

**Out of scope for the first version**, as listed under "Out of Scope" in `../requirements-analysis/requirements.md`, with the requirement each one bounds where there is one. [REQ] [UQ5]

| Excluded | Bounds |
|----------|--------|
| Tempo, meter or sample-rate changes within one timeline | FR1.5 (one tempo, one meter and one sample rate for the whole timeline) |
| Settings persistence between visits and shareable links | FR7.1 (the viewer opens with the pre-filled settings and an empty timeline) |
| Hosting, registry publishing, and operating systems other than Apple-silicon macOS (documented as unverified) | NFR7, NFR9 |
| A general threshold for "nearly coincident" ticks (the 1/5-beat and 1/6-beat case is the measurable check) | FR3.3, FR4.3 |
| A theme-switch control (one layout serves light and dark themes) and tablet layouts | FR7 (viewer layout); no single requirement ID |
| Sequencing, audio playback, phase alignment, and editing or saving musical content | The product goal; no requirement ID |

## US1 Timeline Definition

### US1.1 Define a timeline

**As a** tool developer, **I want** to define a timeline from a tempo, a meter with beat grouping and a sample rate, **so that** every position I ask for is exact and reproducible. [PER] [REQ]

Priority: Must have. Requirements: FR1.1, FR1.2, FR1.3, FR1.4, FR1.5, FR1.6, NFR1. [UQ5]

Acceptance criteria:
- **AC1.1.1** (first slice) Given 120 quarter-note BPM, 4/4 grouped 1+1+1+1 and 48,000 Hz, when the timeline is created, then it is accepted, bar 1 begins at the origin (time 0, frame 0), and one tempo, one meter and one sample rate apply to the whole timeline.
- **AC1.1.2** Given the tempo "133.3", when the timeline is created, then the tempo is exactly 1333/10 quarter notes per minute.
- **AC1.1.3** Given a tempo that counts a dotted quarter note, an eighth note or a thirty-second note, when the timeline is created, then it is accepted; given a note value outside whole, half, quarter, eighth, sixteenth and thirty-second (with at most one dot), then it is rejected.
- **AC1.1.4** Given 6/8 grouped 3+3 with a dotted-quarter tempo, 3/4, and 7/8 grouped 2+2+3, when each timeline is created, then each is accepted, and each beat group is a beat span for subdivision.
- **AC1.1.5** Given a sample rate of 1, when the timeline is created, then it is accepted; boundary values for the other fields are covered in US1.2.

### US1.2 Get clear errors for invalid or unrepresentable values

**As a** tool developer, **I want** an invalid or unrepresentable value rejected with a specific error, **so that** I never receive a partial or silently wrong result. [PER] [REQ]

Priority: Must have. Requirements: FR1.7, FR1.8, FR1.6. [UQ5]

Acceptance criteria:
- **AC1.2.1** Given the tempo "1e2", "-120", "+120", ".5" or "120.", when the timeline is created, then it is rejected with an error naming the tempo and the accepted notation.
- **AC1.2.2** Given a 4/4 timeline with grouping 1+1+1+2, when it is created, then it is rejected with an error naming the grouping and saying the parts must add up to 4.
- **AC1.2.3** Given a time signature of 4/3, 0/4 or 33/4, when it is created, then it is rejected with an error naming the time signature.
- **AC1.2.4** Given a tempo of 0, a sample rate of 0, a negative sample rate or a fractional sample rate, when the timeline is created, then it is rejected with an error naming the field; given a tempo just above 0 (for example 0.1), then it is accepted.
- **AC1.2.5** Given any numeric input (tempo, sample rate, start bar, bar count, a division) or a value derived from it (for example the end bar), when its value is at the contract's documented limit, then it is accepted, and when it is one step beyond the limit, then it is rejected with a structured error naming the field and the limit. For a start bar and bar count whose sum exceeds the limit, the error names the field and the limit, and the same request one step inside the limit is accepted. The numeric limits are decided in contract design, and for every numeric input the limit and a value just beyond it are both tested.

## US2 Range Resolution

### US2.1 Resolve a bar range to frames

**As a** tool developer, **I want** to resolve a range of bars to the sample frames it contains, **so that** I can do my own work on exactly those frames. [PER] [REQ]

Priority: Must have. Requirements: FR2.1, FR2.2, FR2.3, FR2.4, FR2.5, FR2.6, FR2.7. [UQ5]

Acceptance criteria:
- **AC2.1.1** (first slice) Given 120 quarter-note BPM, 4/4 and 48,000 Hz (a beat is 24,000 frames, a bar is 96,000), when bar 1 is requested, then it starts at frame 0, holds frames 0 through 95,999 and has an exclusive end of 96,000.
- **AC2.1.2** Given the same settings, when bars 5 to 8 are requested, then the result starts at frame 384,000, covers frames 384,000 through 767,999, and has an exclusive end of 768,000, which is 8 to 16 seconds from the origin.
- **AC2.1.3** Given the same settings, when bar 5 is requested alone and when bars 5 to 8 are requested, then bar 5 has the same positions in both results.
- **AC2.1.4** Given 128 quarter-note BPM, 4/4 and 44,100 Hz (the first bar ends at frame coordinate 82,687.5), when bar 1 and bar 2 are requested, then bar 1 holds frames 0 through 82,687 (exclusive end 82,688) and bar 2 holds frames 82,688 through 165,374 (exclusive end 165,375).
- **AC2.1.5** Given the same settings, when bars 1 and 2 are requested together, then the result holds frames 0 through 165,374, exactly the frames of bar 1 followed by the frames of bar 2, with no gap and no overlap; frame 82,687 is in bar 1 only and frame 82,688 is in bar 2 only. This stays a pass/fail check for adjacent queries.
- **AC2.1.6** Given a start bar or a bar count of 0, -1 or 1.5, when the range is requested, then it is rejected with an error naming that field; a range of one bar is valid.

## US3 Exact Positions

### US3.1 Read exact positions, including between frames

**As a** tool developer, **I want** each musical position as an exact point with its exact elapsed time, **so that** nothing is rounded before I decide how to round it. [PER] [REQ]

Priority: Must have. Requirements: FR3.1, FR3.2, FR3.3, FR3.4, NFR1. [UQ5]

Acceptance criteria:
- **AC3.1.1** (first slice) Given 120 quarter-note BPM, 4/4 and 48,000 Hz, when the first one-fifth-of-a-beat tick and the first one-sixth-of-a-beat tick are requested, then they are at frames 4,800 and 4,000, which are 800 frames apart (about 16.67 ms), and each is exactly on its frame.
- **AC3.1.2** Given the same settings, when the half-beat of the first beat is requested, then it is at 250 ms and exactly on frame 12,000.
- **AC3.1.3** Given the same settings, when one seventh of the first beat is requested, then it is exactly 24,000/7 frames from the origin and lies between frames 3,428 and 3,429, and the result gives the two frames, not a rounded one.
- **AC3.1.4** Given the same settings, when the position at frame 3,429 (division 24,000, one frame per step) and one seventh of the first beat (about frame 3,428.571, about 0.43 of a frame earlier) are requested, then they are two distinct positions with different exact coordinates, even though a conversion that rounds to the nearest frame would give both the address 3,429.

## US4 Subdivision Grids

### US4.1 Request subdivision grids on demand

**As a** tool developer, **I want** to ask for exactly the divisions I need and see which positions they share, **so that** I can compare grids without receiving every finer grid. [PER] [REQ]

Priority: Must have. Requirements: FR4.1, FR4.2, FR4.3, FR4.4, FR4.5, FR4.7, FR4.8. [UQ5]

Acceptance criteria:
- **AC4.1.1** (first slice) Given 120 quarter-note BPM, 4/4 and 48,000 Hz and the divisions 5 and 6, when the first beat is requested, then the ticks of division 5 are at frames 4,800, 9,600, 14,400 and 19,200 and the ticks of division 6 are at frames 4,000, 8,000, 12,000, 16,000 and 20,000, each after the start of the beat.
- **AC4.1.2** Given the divisions 2, 4 and 6, when the first beat is requested, then the half-beat at frame 12,000 appears once and names divisions 2, 4 (as 2/4) and 6 (as 3/6), in ascending order, and positions are in ascending exact musical order.
- **AC4.1.3** Given the divisions 4, 2 and 4, when the first beat is requested, then division 4 appears once and the divisions are treated as 2 and 4.
- **AC4.1.4** Given 120 quarter-note BPM, 4/4 and 48,000 Hz, so that a beat is 24,000 frames, when division 24,000 is requested, then it is available with a step of exactly one frame, and when division 24,001 is requested, then it is unavailable in that beat group, with the reason.
- **AC4.1.5** Given 7/8 grouped 2+2+3 at 120 quarter-note BPM and 48,000 Hz, so that the beat spans are 24,000, 24,000 and 36,000 frames, when division 30,000 is requested, then it is reported unavailable in the first two spans (0.8 frames per step) and available in the third (1.2 frames per step).
- **AC4.1.6** Given a division of 0, -1 or 1.5, when it is requested, then it is rejected with an error naming the division field; given an empty list of divisions, when bar 1 is requested, then the result holds the range and its bar and beat structure and no subdivision ticks.

### US4.2 Be protected from oversized requests

**As a** tool developer, **I want** an oversized request refused before it is expanded, **so that** my tool is never flooded or frozen. [PER] [REQ]

Priority: Must have. Requirements: FR4.6. [UQ5]

Acceptance criteria:
- **AC4.2.1** Given a request for a 1/30,000 division across several hundred bars, when the result would exceed the stated limit, then the request is rejected, the error names the limit and suggests a narrower range, fewer subdivision rows or a coarser division, and no subdivisions are expanded.
- **AC4.2.2** Given a request whose frame range is large but whose subdivisions are few, when it is requested, then it is accepted, because the compact frame range does not count towards the limit. The numeric limits are decided in contract design.

## US5 Public Contract

### US5.1 Rely on one versioned contract

**As a** tool developer, **I want** every request and result to name a contract version with stable meaning, **so that** my tool keeps working as the product grows. [PER] [REQ]

Priority: Must have. Requirements: FR5.1, FR5.2, FR5.3, FR5.4, FR5.5, FR5.6, NFR10. [UQ5]

Acceptance criteria:
- **AC5.1.1** (first slice) Given a one-bar request for bar 1 at 120 quarter-note BPM, 4/4 and 48,000 Hz that names a supported contract version, when it is sent, then the result names the same version and gives the range as starting at frame 0 with 96,000 frames.
- **AC5.1.2** Given a request that names version 99, when it is sent, then it is rejected and the error lists the supported versions.
- **AC5.1.3** Given the contract, when it is read, then it defines musical coordinates, sample addresses, range boundaries including the exclusive end, and how a result expresses division membership.
- **AC5.1.4** Given the policy for versions, when a version is below 1.0, then a new version may break compatibility; from 1.0 on, a change that breaks callers needs a new major version.
- **AC5.1.5** Given identical requests under the same contract version, when they are sent twice, then the grid data is identical and in the same order. The wire format, the integer-frame rule and the numeric limits are decided in contract design and nothing in the stories fixes them.

## US6 Library, Command Line Tool and Browser Bridge

### US6.1 Use the library and the command line tool

**As a** tool developer, **I want** to call the engine from Rust or run a command line tool, **so that** I get the grid without opening the browser. [PER] [REQ]

Priority: Must have. Requirements: FR6.1, FR6.2, FR6.3, NFR10. [UQ5]

Acceptance criteria:
- **AC6.1.1** (first slice) Given one request on standard input for bar 1 at 120 quarter-note BPM, 4/4 and 48,000 Hz with the divisions 1/5 and 1/6, when the command line tool runs, then the exit code is 0 and standard output holds exactly one parseable result. In that result the range starts at frame 0 and holds 96,000 frames, and the first nonzero ticks are at frame 4,800 for 1/5 and frame 4,000 for 1/6. This check does not assert anything about standard error on success: whether a successful call may write diagnostics there is decided in contract design.
- **AC6.1.2** Given an invalid request, when the command line tool runs, then standard output is empty, standard error holds exactly one machine-readable error with a stable error code and a human-readable message, and the exit code is non-zero and differs from the code for an internal failure.
- **AC6.1.3** Given empty or malformed input on standard input, when the command line tool runs, then it is treated as an invalid request.
- **AC6.1.4** Given the Rust library, when a request is made through it, then the same result and the same errors as the command line tool are returned. The error encoding and the numeric exit codes are decided in contract design.
- **AC6.1.5** Given a clean checkout with no prior data, cache or configuration, when the request of AC6.1.1 is sent for the first time, then the result is the one AC6.1.1 describes.

### US6.2 Trust that the three surfaces agree

**As a** tool developer, **I want** the library, the command line tool and the browser bridge to give identical results for the same request, **so that** a position I compute means what the browser shows. [PER] [REQ]

Priority: Must have. Requirements: FR6.4, FR6.5, FR5.2, NFR2. [UQ5]

Acceptance criteria:
- **AC6.2.1** (first slice) Given the one-bar request at 120 quarter-note BPM, 4/4 and 48,000 Hz with divisions 5 and 6, when it is sent through the library, the command line tool and the WebAssembly interface, then every musical position and sample position is identical.
- **AC6.2.2** Given the worked examples (bars 5 to 8; the half-beat at frame 12,000; one seventh of a beat; the 1/5 and 1/6 ticks; the 128 BPM bar boundary; the 24,000 and 24,001 divisions) and the recorded results kept for them, when the surfaces are compared, then they agree, and these cross-surface checks run automatically from the first slice. The recorded results needed to run the checks are part of this story.
- **AC6.2.3** Given sample rates 44.1, 48, 88.2, 96 and 192 kHz, tempos from 20 to 400 BPM including fractional ones, queries near the origin and hundreds of bars into the timeline, and the four agreed meters (4/4, 3/4, 6/8 grouped 3+3 with a dotted-quarter tempo, 7/8 grouped 2+2+3), when each is run through all three surfaces, then the results agree. This range is test coverage, not a limit on accepted values.

### US6.3 Develop the viewer against recorded grid responses

**As a** grid explorer, **I want** the viewer to show recorded grid responses exactly as it shows live ones, **so that** the layout, zoom and navigation I rely on stay the same as the viewer keeps improving. [PER] [REQ]

Priority: Should have. Requirements: FR6.6. [UQ5]

Acceptance criteria:
- **AC6.3.1** Given a recorded grid response kept for a worked example, when the viewer is put in its recorded-response mode, then it shows that grid without calling the engine.
- **AC6.3.2** Given a change to layout, zoom or navigation, when the viewer is run against the recorded responses, then the same inspector values appear as for the live engine for those requests.

## US7 Browser Viewer

### US7.1 Choose settings and a range and see the grid

**As a** grid explorer, **I want** to enter a tempo, a meter, a sample rate and a range of bars, **so that** I see the grid for exactly that range. [PER] [REQ]

Priority: Must have. Requirements: FR7.1, FR7.2, NFR6. [UQ5]

Acceptance criteria:
- **AC7.1.1** (first slice) Given the viewer opens, then the settings show the pre-filled values (120 quarter-note BPM, 4/4 grouped 1+1+1+1, 48,000 Hz, Start bar 1, Bars to show 2) and the timeline is empty; when I choose Update grid, then the grid for those two bars (frames 0 through 191,999) appears.
- **AC7.1.2** Given a Start bar of 0 or a Bars to show of 0, when I choose Update grid, then I see a plain-language message naming the rule, whatever the value of N. The upper limit of Bars to show (1 through N − 1) is checked once N is decided in browser design.
- **AC7.1.3** Given only the keyboard, when I set Start bar 2 and Bars to show 1 and activate Update grid, then the ruler shows bar 2 (frames 96,000 through 191,999 at the default tempo, meter and sample rate). Tab reaches every settings control and Update grid, and focus is visible on each.

### US7.2 See aligned subdivision rows and adjust them

**As a** grid explorer, **I want** aligned rows for beat subdivisions, **so that** I can compare grids and see how their ticks line up. [PER] [REQ]

Priority: Must have. Requirements: FR7.3, NFR6. [UQ5]

Acceptance criteria:
- **AC7.2.1** (first slice) Given the grid is shown, when I look at the timeline, then a pinned ruler of bars and beats and rows for the 1/2, 1/3, 1/4, 1/5 and 1/6 of a beat are shown, each labeled as a fraction of a beat, and the 1/2 tick at frame 12,000 sits at the same horizontal position on every row that reaches it (1/2, 1/4 and 1/6).
- **AC7.2.2** Given the rows, when I add the division 7 and remove the division 3, then the 1/7 row appears and the 1/3 row disappears; when I try to add -1 or 1.5, then it is refused with a plain-language message and the rows do not change. Given a selected tick, when I remove a row, then the selection is cleared only if the engine's own membership says that no remaining row reaches the selected position; if no remaining row reaches it but some could not be checked, the selection is kept with an explicit unverified status that names those rows and is decided again when their membership is known (the inspector wording is U6's); a fetch, an eviction or a failed check alone never clears it. [amended 2026-12-02, U5 Code Generation, with FR7.9]
- **AC7.2.3** Given a division that is finer than one frame in some beat groups of an irregular meter, when the row is shown, then those spans are marked unavailable by text or a pattern and not by colour alone, they are explained, and the explanation can be reached by keyboard as well as by pointer.

### US7.3 Pan and zoom from overview to single frames

**As a** grid explorer, **I want** to pan and zoom from a bar overview down to individual sample frames, **so that** I can see close ticks and single frames. [PER] [REQ]

Priority: Must have. Requirements: FR7.4, FR7.5, FR7.6, NFR6. [UQ5]

Acceptance criteria:
- **AC7.3.1** (first slice) Given the default grid, when I zoom to the first beat, then the 1/5-beat tick and the 1/6-beat tick can both be selected separately at some zoom level.
- **AC7.3.2** Given a pointer, when I drag the timeline and use the wheel, then the view pans and zooms around the pointer; the Zoom in, Zoom out and Fit range controls and the scrollbar do the same, and Fit range shows the selected bars.
- **AC7.3.3** Given only the keyboard with focus on the timeline, when I press + and − and then 0, then the view zooms in and out with the focused tick kept in view, and 0 fits the selected range.
- **AC7.3.4** Given the default grid zoomed in on the first beat, the tick at frame 4,000 selected and focus on the timeline, when I pan toward later time using only the keyboard, then the visible ruler positions move toward later time, focus stays in the timeline and the inspector still shows frame 4,000. The panning keys are decided in browser design; the check is the same for whichever keys are chosen.
- **AC7.3.5** Given the default two-bar grid zoomed in, when I keep panning with the keyboard until I approach each range edge (frame 0 at the start, the exclusive end of frame 192,000 at the other), then further panning stops at the boundary and leaves the view unchanged, and the inspector still shows the selected tick.
- **AC7.3.6** Given the zoom is at single-frame detail, when I look at the timeline, then adjacent frames (for example 3,999, 4,000 and 4,001) are visible; given ticks too close together to draw, a density band stands in for them with a prompt to zoom in. The threshold for when density bands appear is decided in browser design.
- **AC7.3.7** Given focus is in a settings field, when I type a +, − or 0, then the character is typed and the view does not change.

### US7.4 Inspect a tick

**As a** grid explorer, **I want** to select a tick and read its exact position, **so that** I know where it falls relative to the sample clock. [PER] [REQ]

Priority: Must have. Requirements: FR7.7, FR7.8, NFR6. [UQ5]

Acceptance criteria:
- **AC7.4.1** (first slice) Given the first beat is zoomed until both ticks are selectable, when I select the 1/6-beat tick and then the 1/5-beat tick, then each selection is independent: the inspector reports frame 4,000 and then frame 4,800 (exactly 800 frames apart), each with bar, beat and fraction of a beat, the exact coordinate and the elapsed time from the origin.
- **AC7.4.2** Given only the keyboard with focus on the 1/6 row, when I press Right until the focus text reads "frame 4,000" and press Enter, then the inspector reports frame 4,000; when I press Up and then Right or Left until the focus text reads "frame 4,800" and press Enter, then it reports frame 4,800 and the tick shows as [X]. The focused tick and the selected tick look different, and focus is always visible.
- **AC7.4.3** Given a position that two or more rows share (the half-beat at frame 12,000), when I select it, then a guide line, distinct markers and the inspector's list name every sharing division; the selected tick shows a marker (and [X] when it is also focused) and the inspector says in text which tick is selected, so selection is never shown by colour alone.
- **AC7.4.4** Given a selected tick between two frames, when the inspector describes it, then it gives the two frames it lies between and claims no rounded frame.
- **AC7.4.5** Given the pointer, when I hover over a tick, then a brief preview may appear, and everything the preview shows is also available without hover.

### US7.5 Keep my place through updates, failures and errors

**As a** grid explorer, **I want** my view and selection kept when an update is slow or fails, **so that** I do not lose my place. [PER] [REQ]

Priority: Must have. Requirements: FR7.9, FR7.10, FR7.11, NFR6. [UQ5]

Acceptance criteria:
- **AC7.5.1** Given a tick is selected and an update is pending or has failed, when the state is shown, then the previous grid stays visible, dimmed and labelled in text "Previous result", the tick is still selected and the inspector still describes it, and the loading or error message is announced as text.
- **AC7.5.2** Given a Start bar or Bars to show of 0, when I choose Update grid, then focus is on the first invalid field, the message names the rule and the previous grid is still visible.
- **AC7.5.3** Given a successful update with changed settings or a changed range, when the new grid appears, then nothing is selected and the inspector says so. A row removal is not a change of settings or range; its selection rule, including the retained-as-unverified outcome, is in AC7.2.2. [amended 2026-12-02, U5 Code Generation]
- **AC7.5.4** Given two Update grid requests submitted one after the other, when the earlier request's result arrives after the later one's, then the viewer still shows the later request's result and status.
- **AC7.5.5** Given the viewer has just opened, when I look at it, then the settings hold the pre-filled values, the timeline is empty, nothing is selected and no "Previous result" label is shown.
- **AC7.5.6** Given the first update, with no earlier grid, is pending or fails, when the state is shown, then the timeline stays empty, a text message announces loading or the error, and no "Previous result" label is shown.
- **AC7.5.7** Given a tick is selected, when I pan and zoom, then the tick stays selected and the inspector still describes it (frame 4,000 in the worked example).
- **AC7.5.8** Given ticks too close together to draw (the dense-overview state), when the view is shown, then the density band behaves as AC7.3.6 describes.

## Engineering Work Linked to Stories

These are not user stories; they serve the stories above and are tracked with them. [TP] [UQ1]

- **Local pre-merge check:** one documented command that runs formatting, lint, build, tests and coverage before each merge; 80% line coverage on the engine; lint warnings fail the check; the approved acceptance checks (the criteria above) are required independently of the percentage. Supports US2.1, US3.1, US4.1 and US6.2. [TP] [REQ NFR8]
- **Reproducible local build:** documented prerequisites and one command each to build the engine, run the command line tool and serve the viewer from a clean checkout on Apple-silicon macOS. Supports US6.1 and US7.1. [TP] [REQ NFR7]

## Requirement Destinations

Every requirement ID has a destination in `traceability.json`, 67 in all: the seven group IDs FR1 to FR7 are parent entries that roll up to their child stories (see the story map), the 50 sub-requirements map to stories, and the ten NFR IDs map to a story or to a named later stage with a reason. The destinations that are not stories: [UQ4]

- **NFR3** (under 50 ms at the 95th percentile for a typical request) and **NFR4** (about 60 frames per second for pan and zoom) go to NFR Requirements as separate measurement targets, which is where the benchmark setup is defined. NFR3 is the speed check; NFR4 is measured and reported, not a pass or fail gate.
- **NFR5** (browser support), **NFR7** (platform and build), **NFR8** (quality gates) and **NFR9** (cost and delivery) go to NFR Requirements, which owns product-wide checks and platform verification.

## Assumptions & Open Questions

Open decisions carried from the requirements, all with the project owner: the bar-count limit N and when density bands appear (browser design), the integer-frame rule, the wire format, the numeric limits and the exit codes (contract design), and the keys for keyboard panning (browser design). [REQ]

Checks to add once the decisions are made:
- After contract design defines the rule for converting a between-frame position to an integer frame address, a separate test of that conversion (the range-membership rule of US2.1 is not that rule). [REQ FR3.4]
- After browser design decides N, a check that Bars to show above N − 1 is rejected with a message naming the rule (see AC7.1.2). [REQ FR7.2]
- Whether a successful command line call may write diagnostics to standard error is decided in contract design; AC6.1.1 deliberately asserts nothing about it. [REQ]
