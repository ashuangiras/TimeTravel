# Units of Work — TimeTravel (MVP)

Sources: the approved component catalogue and decisions (**CMP** `../domain-design/components.md`, **ADR** `../domain-design/decisions.md`), the requirements (**REQ** `../requirements-analysis/requirements.md`), the user stories (**US** `../user-stories/stories.md`), the refined mockups (**MCK** `../refined-mockups/mockups.md`, `interaction-spec.md`), the team practices (**TP** `../practices-discovery/team-practices.md`) and the answered questions (**UQ1–UQ6**, `units-generation-questions.md`). A **Unit** is a slice of the work that is built, tested and merged on its own: a short-lived branch squash-merged to `main` after the local pre-merge check passes. This document describes what each Unit is and owns. The dependency map is in `unit-of-work-dependency.md` and the story map in `unit-of-work-story-map.md`. It does not choose a build order or a critical path; Delivery Planning does that.

The decisions still open stay open, each with the stage that owns it: the bar-count limit N (browser design, within Functional Design); the integer-frame rule and rounding, the wire format, the numeric exact input, arithmetic and size limits, and the numeric command line exit codes and error encoding (contract design). The half-open range-membership rule is settled. [REQ] [UQ1]

## The Eight Units

| Unit ID | Directory | Kind | Complexity | Deployment model | What it is |
|---------|-----------|------|------------|------------------|------------|
| U1 | u1-walking-skeleton | (untyped: cross-cutting) | XL | Standalone project; the engine is embedded in the command line tool and the bridge, and a local server serves the viewer | The thin end-to-end slice and the local pre-merge command |
| U2 | u2-engine-and-contract | (untyped: contract and engine are distinct responsibilities in one Unit) | XL | Shared library, embedded in the command line tool and the browser bridge | The complete public contract and the complete engine |
| U3 | u3-surfaces | (untyped: a program and a WebAssembly interface) | M | The command line tool is standalone; the bridge is embedded in the viewer build | The complete command line tool and the complete browser bridge |
| U4 | u4-cross-surface-checks | (untyped: automated checks, shared fixtures and the recorded-response lookup the viewer uses) | M | Shared test assets and a lookup, used in place by the test suite and by U7 | The recorded responses, their lookup, and the full automated cross-surface checks |
| U5 | u5-viewer-session-and-timeline | ui | XL | Embedded in the viewer build, served by a local server | The settings, the session state, the messages and the timeline view |
| U6 | u6-viewer-navigation-inspector | ui | L | Embedded in the viewer build | Keyboard and pointer navigation, selection and the inspector |
| U7 | u7-viewer-recorded-mode | ui | S | Embedded in the viewer build; a developer setting | The viewer's recorded-response mode (should have) |
| U8 | u8-local-delivery | packaging | S | The documents and checks for building, running and serving from a clean checkout | The local build and delivery documentation and its verification |

Kinds follow UQ6: a kind is assigned only where it describes the Unit accurately, and the cross-cutting skeleton and the mixed Units (U1, U2, U3 and U4) stay untyped so that no single kind hides relevant design work. U4 holds automated checks, shared fixtures and the recorded-response lookup that the viewer runs, which is more than a spec. Delivery is one local project; no Unit is deployed on its own (UQ5). The Rust library and the command line tool are usable without the viewer; the browser calls the same engine through WebAssembly, and a local server serves the viewer. [UQ5] [UQ6]

## The Walking Skeleton and What Later Units Extend

The walking skeleton, **U1**, is the smallest working integrated slice. It is fixed to one configuration: 120 quarter-note BPM, 4/4 grouped 1+1+1+1 and 48 kHz. Within it, U1 supports two requests:

- **The one-bar cross-surface case:** bar 1 with divisions 1/5 and 1/6, run through the Rust library, the command line tool and the WebAssembly bridge, with agreement across the three checked automatically (AC6.1.1, AC6.2.1, AC2.1.1, AC3.1.1, AC4.1.1, AC5.1.1, AC1.1.1).
- **The two-bar default viewer:** Start bar 1 and Bars to show 2 with rows 1/2 through 1/6, so the engine answers that request too (AC7.1.1, AC7.2.1). The viewer includes a working zoom control (Zoom in, Zoom out and Fit range) that takes it from the overview to a close-up of the first beat, where the 1/6 and 1/5 ticks can be selected independently and report frames 4,000 and 4,800 (AC7.3.1, AC7.4.1).

Every tick at these divisions (2 to 6) falls exactly on a frame, so no integer-frame rule is needed in U1. **U1 returns shared membership:** for the two-bar request, the first half-beat position at frame 12,000 is reported as reached by divisions 2, 4 and 6, so the viewer can place it at one position on all three rows (AC7.2.1). Contract Design defines how that membership is encoded in the result. U2 extends the same result model under the contract's versioning rules (adding deduplication of a repeated division, memberships for every division, unavailable spans and the errors) and does not replace it. The general timeline (other tempos, meters, groupings and sample rates), any start bar and bar count, any division, the full membership rules, and full semantic validation of field values, the errors and limits are U2. **Staged validation.** U1 speaks the agreed `0.1` contract from the start and implements the shared decoder checks (request size, UTF-8, JSON including duplicate keys, version, unknown fields and the basic shape of each field: missing, wrong type, integer spelling) and two narrow limit checks so that U2 keeps accepting everything U1 accepts: the tempo digit limits (6 whole, 6 fractional) on the tempo text as supplied, before normalizing, and the 64-entry divisions limit before removing duplicates. It answers the two cases above and accepts the optional `frameRounding: "nearest"` on both. A request that passes those checks and falls outside the two cases returns `not-yet-supported`, so U1 has **not** established full semantic validity: a `not-yet-supported` answer does not mean the request is valid, and U2 may answer the same request with `invalid-field` or `limit-exceeded`. U2 completes field validation, general grid generation and the derived-value and result-size checks. **Every request U1 accepts, U2 accepts** with the same result; the tempo `0000000120` and 65 division entries that reduce to {5, 6} are `limit-exceeded` in both. The local pre-merge command and the 80% engine line-coverage floor apply from U1. It is not an isolated design document or a single layer: it exercises the whole integration path. [TP] [UQ2] [UQ7] (the contract: `../contract-design/contract-summary.md`)

**The acceptance criteria U1 verifies** (the criteria tagged first slice in the stories) and **the Unit that extends each story**:

| Criterion verified in U1 | Story | What U1 shows | Extended later by |
|--------------------------|-------|---------------|-------------------|
| AC1.1.1 | US1.1 | 120 quarter-note BPM, 4/4 grouped 1+1+1+1 and 48,000 Hz are accepted; bar 1 begins at the origin | U2 (all other tempos, notes, meters and groupings) |
| AC2.1.1 | US2.1 | Bar 1 starts at frame 0, holds frames 0 through 95,999, exclusive end 96,000 (the one-bar case); the two-bar default range for the viewer | U2 (any start bar and bar count, the half-open boundary examples, invalid bars) |
| AC3.1.1 | US3.1 | The first 1/5 and 1/6 ticks are at frames 4,800 and 4,000, 800 frames apart, each exactly on its frame | U2 (the half-beat, one seventh of a beat, distinct positions) |
| AC4.1.1 | US4.1 | Divisions 5 and 6 give the ticks at frames 4,800 to 19,200 and 4,000 to 20,000; divisions 2 to 6 give the viewer's rows, and the half-beat at frame 12,000 is returned with its shared membership (divisions 2, 4 and 6) | U2 (the same result model extended: memberships for every division, deduplication, unavailable spans, empty list, invalid divisions) |
| AC5.1.1 | US5.1 | The one-bar request names a supported version and the result names it too | U2 (unsupported versions, definitions, version policy, determinism) |
| AC6.1.1 | US6.1 | The command line tool reads the one-bar request on standard input and writes one parseable result, exit code 0, range from frame 0 of 96,000 frames, first ticks at 4,800 and 4,000; successful standard-error output is not asserted | U3 (errors, malformed input, the library's errors), U8 (clean checkout) |
| AC6.2.1 | US6.2 | The library, the command line tool and the WebAssembly interface give identical positions for the one-bar request, checked automatically | U4 (the worked examples, the recorded results, the tested ranges) |
| AC7.1.1 | US7.1 | The viewer opens with the pre-filled settings and an empty timeline; Update grid shows the two default bars (the engine answers the two-bar request) | U5 (invalid values, keyboard range selection) |
| AC7.2.1 | US7.2 | The ruler and rows 1/2 to 1/6 are shown, and the 1/2 tick at frame 12,000 sits at one horizontal position on every row that reaches it | U5 (add and remove rows), U6 (unavailable-span explanations by keyboard) |
| AC7.3.1 | US7.3 | The working zoom control takes the viewer from the overview to the first beat, where the 1/5 and 1/6 ticks can both be selected separately | U5 (pointer pan and zoom, single frames and density bands), U6 (keyboard zoom and pan) |
| AC7.4.1 | US7.4 | The 1/6 tick then the 1/5 tick are selected and the inspector reports frame 4,000 and then frame 4,800, exactly 800 frames apart | U6 (the keyboard path, shared positions, between-frame positions, hover) |

The skeleton's pieces are deliberately minimal: a first, small contract, just enough engine for the fixed configuration, and a basic viewer. Every later Unit widens one of them and does not rewrite the slice. **Contract Design precedes implementation.** It defines the first-slice encoding (the request, the result and the error for the one-bar and the two-bar requests, and the exit codes the slice uses) as the initial subset of the shared wire contract; later Units extend that contract under its versioning rules and do not replace it. The integer-frame rule is not needed by U1 because every skeleton tick falls exactly on a frame. [UQ2] [UQ7] [REQ FR5.6]

## Unit Definitions

### U1 — u1-walking-skeleton

**Description.** The thin end-to-end slice, plus the project and the local pre-merge command. Untyped because it spans every layer. Complexity XL for planning: it holds the minimum of every component, the project and its checks, and a viewer with a working zoom.

**Boundaries.** U1 is fixed to 120 quarter-note BPM, 4/4 grouped 1+1+1+1 and 48 kHz. It contains the minimum of every component the slice touches, and nothing the later Units add. It owns no rule that is not exercised by the one-bar cross-surface case or the two-bar default viewer, except the shared decoder checks on the encoded request (size, UTF-8, JSON, version, unknown fields and basic field shape), which it implements so that it speaks the `0.1` contract from the start. It does not establish full semantic validity: value rules, most input limits, derived-value and result-size checks are U2's. The two limits U1 does enforce (the tempo digit limits and the 64-entry divisions limit) exist so that every request U1 accepts stays accepted in U2.

**Responsibilities.**
- **Project and checks:** a working project; the one documented local pre-merge command that runs formatting, linting, build, tests and coverage, with clippy warnings failing it and the 80% engine line-coverage floor enforced, so every later Unit is merged under the same check (NFR8, TP).
- **Contract and engine (minimal):** a first version of `GridContract` that Contract Design defines as the initial subset of the shared wire contract, including the shared decoder's checks for request size, UTF-8, JSON (and duplicate keys), version, unknown fields and basic field shape, plus two narrow limits, the tempo digit limits on the supplied text and the 64-entry divisions limit, so that U2 keeps accepting every request U1 accepts; just enough `ExactArithmetic`, `TimelineDefinition`, `RangeResolver`, `GridGenerator` and `EngineApi` to answer, exactly and for the fixed configuration only, (a) the one-bar request with divisions 5 and 6 and (b) the viewer's default request: start bar 1, two bars, and divisions 2 to 6, returning shared membership for the first half-beat at frame 12,000 (reached by divisions 2, 4 and 6). Both requests may carry the optional `frameRounding: "nearest"`, which adds `nearestFrame` equal to each on-frame tick's frame. Any other request that passes the decoder checks and those two limits returns `not-yet-supported`.
- **Surfaces (minimal):** the `CommandLineTool` and the `BrowserBridge` for those requests; each enforces the byte cap at its own boundary and calls the shared decoder.
- **Viewer (basic):** the settings bar with the pre-filled values and Update grid (`SettingsForm`); a session that submits one request and keeps its result (`GridSession`); the ruler and the rows 1/2 to 1/6 for the two default bars, and a working zoom control (Zoom in, Zoom out and Fit range) from the overview to a close-up of the first beat (`TimelineView`); selecting a tick by click or Enter, and the inspector's readout of frame, exact position and elapsed time (`Navigation`, `Inspector`).
- **Cross-surface agreement:** the automated check that the library, the command line tool and the bridge agree on the one-bar request.

**Acceptance criteria verified.** The eleven first-slice criteria listed above: the one-bar cross-surface case (AC1.1.1, AC2.1.1, AC3.1.1, AC4.1.1, AC5.1.1, AC6.1.1, AC6.2.1) and the two-bar default viewer with the zoom control (AC7.1.1, AC7.2.1, AC7.3.1, AC7.4.1).

**Implementation notes and constraints.** Built after Contract Design has defined the first-slice encoding. No rounding of any musical position is introduced. The basic viewer omits the Bars to show upper bound, which waits for N. The 80% floor is measured on the engine and the approved acceptance checks are required independently of it. Any request outside the fixed configuration is outside U1 and is U2's; U1 answers it with `not-yet-supported` once it has passed the decoder checks and its two narrow limits (the tempo digit limits and the 64-entry divisions limit). U1's success fixtures must still pass in U2, as must every request U1 accepts; U1 records two limit regressions (`0000000120` and 65 division entries that reduce to {5, 6}, both `limit-exceeded`).

### U2 — u2-engine-and-contract

**Description.** The complete public contract and the complete engine. They stay distinct responsibilities inside one Unit: the contract does not depend on the engine and the engine's blocks do not depend on the contract; `EngineApi` is the only place that maps between them (ADR-001, ADR-002). Untyped because it holds two responsibilities of different kinds. Complexity XL.

**Boundaries.** Everything about computing a grid and the public vocabulary for asking for one. No program, no browser code and no viewer.

**Responsibilities.**
- `GridContract`: the version policy and supported versions, the request, result and error vocabulary, the stable error codes, the public expression of positions and unavailable spans, and the documented public limits (division, start bar, bar count, exact input and arithmetic). U1 already delivers the shared decoder's checks for the encoded request (size, UTF-8, JSON, version, unknown fields, basic field shape); U2 completes the contract's vocabulary, error codes and rule and limit names for the whole validation order.
- `ExactArithmetic`: checked exact operations (add, subtract, multiply, divide, compare, ceiling, floor, the whole-frame test) under limits it is given.
- `TimelineDefinition`: every counted note (whole to thirty-second, one dot), every time signature (numerator 1 to 32, denominator 1, 2, 4, 8, 16 or 32), beat groupings, the exact tempo notation, the sample rate, and field-specific errors.
- `RangeResolver`: the half-open range rule for any start bar and bar count, adjacent ranges with no gap and no overlap, and the errors for invalid bars.
- `GridGenerator`: every whole-number division, shared memberships in ascending order for every division (U1 returns the membership of the frame 12,000 half-beat; U2 extends the same result model), deduplication of a repeated division in an engine request (the only place it is deduplicated), unavailable spans, the empty list, between-frame positions with the two frames, and the result-size guard before expansion.
- `EngineApi`: the one entry point; it checks the version for typed requests, runs semantic validation for decoded and typed requests alike (field rules and limits, derived values and result size, which U1 does not establish), translates in both directions, composes the result and supplies the documented limits to the engine logic that enforces them.

**Acceptance criteria.** AC1.1.2 to AC1.1.5, AC1.2.1 to AC1.2.5, AC2.1.2 to AC2.1.6, AC3.1.2 to AC3.1.4, AC4.1.2 to AC4.1.6, AC4.2.1, AC4.2.2 and AC5.1.2 to AC5.1.5 (in addition to U1's criteria, which it extends).

**Implementation notes and constraints.** Test-first for exact values, range boundaries and the contract (TP). The numeric limits, the integer-frame rule and rounding, and the wire format come from Contract Design (`../contract-design/contract-summary.md`) and are not decided here. The engine never depends on the contract (ADR-002). U2 keeps U1's success fixtures valid, and `not-yet-supported` fixtures recorded in U1 may be superseded when U2 answers the same request with a validation error or a result. The `2^127 − 1` boundary is tested directly in the exact-value layer, and `EngineApi`'s mapping to `unrepresentable-value` is tested with a supplied boundary error.

### U3 — u3-surfaces

**Description.** The complete command line tool and the complete browser bridge, each extended against the shared contract. Untyped because it holds a program and a WebAssembly interface. Complexity M.

**Boundaries.** Thin adapters only (ADR-003): no timeline, range or grid logic and no musical validation.

**Responsibilities.**
- `CommandLineTool`: reading one request from standard input and enforcing the byte cap while reading, then the shared decoder; one parseable result on standard output with exit code zero; one machine-readable error on standard error with a stable code and a message, empty standard output and a non-zero exit code on failure; empty or malformed input as an invalid request; different non-zero exit codes for invalid requests and internal failures.
- `BrowserBridge`: the WebAssembly entry, the call into `EngineApi` and the conversion of results and errors for the browser, within the typical-request time target.
- Equivalence of the Rust library's results and errors with the command line tool's.

**Acceptance criteria.** AC6.1.2, AC6.1.3 and AC6.1.4 (and the bridge's side of AC6.2.1, already in U1).

**Implementation notes and constraints.** The numeric exit codes, the error encoding and whether a successful call may write to standard error come from Contract Design. The bridge must preserve enough information for the viewer's exact viewport subtraction (a constraint on the wire format).

### U4 — u4-cross-surface-checks

**Description.** The recorded responses, the lookup of the record that matches a request, and the full automated cross-surface checks, expanding the check that U1 already runs. Untyped (UQ7): it holds automated checks, shared fixtures and product code that the viewer runs (the lookup), which no single kind describes. Complexity M.

**Boundaries.** Records of requests and expected results in the contract's vocabulary, the lookup by request, and the automated checks that run each request through the library, the command line tool and the WebAssembly interface and compare.

**Responsibilities.**
- `RecordedResponses`: two fixture formats. **Recorded examples** are typed request and result pairs (the worked examples: bars 5 to 8, the half-beat at frame 12,000, one seventh of a beat, the 1/5 and 1/6 ticks, the 128 BPM bar boundary, divisions 24,000 and 24,001, the four agreed meters, and representative recorded results) used by the cross-surface grid checks and the viewer's recorded mode, with the lookup of the record that matches a request and the reporting of a miss. **Raw-input error cases** let boundary tests supply raw JSON text or bytes (malformed JSON, invalid UTF-8, wrong field types, unknown fields); oversized input is generated in the test. Raw-input cases are used only through the command line tool and the shared byte decoder; the same invalid-UTF-8 case runs through the public WebAssembly bridge only if the bridge accepts bytes, and a text-only bridge runs the malformed-JSON and invalid-field cases.
- The cross-surface checks over those records and over the tested range (sample rates 44.1, 48, 88.2, 96 and 192 kHz; tempos 20 to 400 BPM including fractional ones; positions near the origin and hundreds of bars in; the four meters). The tested range is test coverage, not a limit on accepted values.

**Acceptance criteria.** AC6.2.2 and AC6.2.3 (U1 verifies AC6.2.1).

**Implementation notes and constraints.** The records are regenerated if the contract changes in a breaking version. Live grid generation never depends on them.

### U5 — u5-viewer-session-and-timeline

**Description.** The viewer's settings, session state, messages and timeline. Kind `ui`. Complexity XL.

**Boundaries.** The viewer's screens, controls and states, except focus, selection and reconciliation, the inspector and the shortcut keys (U6) and the recorded-response mode (U7). U5 is buildable and testable without U6: everything it needs from U6 arrives as supplied state or through an input that U5 owns (see the interface note below).

**Responsibilities.**
- `SettingsForm`: all fields; parse checks; the Bars to show limit of 1 through N − 1; Update grid; messages and focus on the first invalid field; the Tab order through the controls.
- `GridSession`: numbered submissions with latest-wins; the displayed grid and the previous result (kept visible inside a solid border and labelled "Previous result"); the row list and the Add row checks (a nonpositive, fractional or already-present division is refused before calling the engine); row changes applied to the displayed grid with its last applied settings; status.
- `Messages`: the one list of messages and their announcements, and **an input through which a selection-cleared notice is shown** (the "Nothing selected yet" wording and its reasons). U5 owns the input and the wording; it is exercised in U5's tests with supplied notices.
- `TimelineView`: the ruler and rows, the viewport (pointer pan and zoom, the Zoom in, Zoom out and Fit range controls, the scrollbar), single-frame zoom, density bands (the proposed 4 CSS pixel threshold), unavailable spans, the timeline controls and the row labels with their Remove buttons, and the exact viewport-origin subtraction. **It draws the focus bracket, the selection marker ([X] when both), the taller selected tick and the guide line from state it is given** (the focused and selected positions are supplied; U5 does not decide them).

**Acceptance criteria.** AC7.1.2, AC7.1.3, AC7.2.2, AC7.3.2, AC7.3.6, AC7.5.2, AC7.5.4, AC7.5.5, AC7.5.6 and AC7.5.8. U5 also builds the supporting work for AC7.2.3 (drawing the unavailable spans) and AC7.5.1 (the previous result and the status), whose final verification is in U6.

**Interface note (one way).** `Navigation` in U6 supplies the focus and selection state and the selection-cleared notice; `TimelineView` and `Messages` in U5 draw and show what they are given. No U5 code calls U6 code, and U5's tests use supplied state and supplied notices, so U5 builds and passes its tests with only its own code and the Units it depends on (U3).

**Implementation notes and constraints.** Built against the bridge and the contract. N is decided in browser design before the Bars to show limit is built. The viewer does no musical arithmetic: it uses the engine's positions and memberships (ADR-006). Carried to Functional Design: Update grid stays enabled and focused while pending; one row change at a time, paused while an update is pending; in recorded mode a row change needs a matching record.

### U6 — u6-viewer-navigation-inspector

**Description.** Keyboard and pointer navigation, selection and the inspector. Kind `ui`. Complexity L.

**Boundaries.** Focus, selection, reconciliation, the shortcut keys and the text readout. It sends pan and zoom actions to `TimelineView`, supplies the focus and selection state and the selection-cleared notice to U5's components, and reads the grid from `GridSession`; it does no drawing of its own.

**Responsibilities.**
- `Navigation`: focus that never changes the selection; selecting by click or Enter; the shortcut keys (+, −, 0, the arrow keys, Shift+Left, Shift+Right, Home, End) applied only while the timeline has focus and turned into pan and zoom calls; the Up and Down focus rule; unavailable spans as focus stops; reconciling focus and selection when a new grid or row set is committed (cleared by a successful changed update; through a row change, kept while a remaining row still reaches it, cleared only when the engine's own membership says no remaining row reaches it, and **retained with an explicit unverified status that names the rows that could not be checked** when none is known to reach it but some could not be checked, decided again when their membership is known), and **supplying the selection-cleared notice to `Messages`' input when it clears the selection**; the skip link and where it lands. [amended 2026-12-02, U5 Code Generation]
  - **Amended 2026-12-03 (U6 / Bolt 6 Code Generation), as built:** focus is a **stop** (a tick, an unavailable span, or a row's status) kept with a snapshot, so a window load or an eviction changes nothing and announces nothing; Left and Right move across bars that are not loaded yet by a **pending move** that completes by itself when the data arrives (it survives each stage of the load, one outcome per retry) and is cancelled by any newer action, a blur, a changed update, a removed focused row, a wheel turn, a drag, the scrollbar, Zoom in, Zoom out and Fit range; a move that can never load says why once; keyboard zoom is anchored on the focus; the exact key table (also `=` and the keypad keys; Ctrl, Meta and Alt not handled); the three outcomes after a row removal with the unverified state and its one polite announcement; clicks on a tick, a span and a row label; the hover preview of a tick or a span. The selection notice (cleared or unverified) is supplied to `Messages`' input as before.
- `Inspector`: the readout of the selected tick (bar, beat and fraction, exact position, elapsed time, the frame or the two frames, sharing divisions), the focus line, and the hover preview whose content is also in the inspector. **Amended 2026-12-03 (U6 / Bolt 6):** the focus line also describes an unavailable span and a row's status, and is written only on a landing or a change of the selected state; the unverified lines (and their wording) belong here; the hover preview is hidden from assistive technology.

**Acceptance criteria.** AC7.3.3, AC7.3.4, AC7.3.5, AC7.3.7, AC7.4.2, AC7.4.3, AC7.4.4, AC7.4.5, AC7.5.3 and AC7.5.7 (U1 verifies AC7.4.1). U6 is the **final verification owner** of AC7.2.3 (the unavailable-span explanation reachable by keyboard) and AC7.5.1 (a pending or failed update keeps the selection and the inspector's description); the supporting drawing and status work is U5's, and U6 depends on U5 for it.

**Implementation notes and constraints.** Hit positions reach `Navigation` by subscription from `TimelineView`. The panning keys are settled (Shift+Left, Shift+Right, Home, End). A position between two frames shows the two frames and no rounded frame.

### U7 — u7-viewer-recorded-mode

**Description.** The viewer's recorded-response mode. **Should have.** Kind `ui`. Complexity S.

**Boundaries.** A developer setting at build or start-up; no control for ordinary users.

**Responsibilities.**
- `GridSession` chooses live or recorded mode; in recorded mode it asks `RecordedResponses` for the matching record, keeps the current grid and reports a mismatch ("No recorded response matches these settings"), and stays in recorded mode.
- The banner identifying the recorded response in every state, and the source line in the inspector.

**Acceptance criteria.** AC6.3.1 and AC6.3.2.

**Implementation notes and constraints.** Depends on the records from U4. The viewer works without this Unit.

### U8 — u8-local-delivery

**Description.** The local build and delivery documentation and its verification from a clean checkout. Kind `packaging`. Complexity S.

**Boundaries.** Documents and checks only; no product behaviour.

**Responsibilities.**
- The documented prerequisites and one command each to build the engine, run the command line tool and serve the viewer, and their verification on Apple-silicon macOS from a clean checkout; other systems documented as unverified (NFR7).
- The first-run check: a clean checkout with no prior data, cache or configuration produces the result AC6.1.1 describes (AC6.1.5), and the viewer opens to its empty state (NFR10).
- The record of which Chrome, Firefox and Safari versions were actually tested, and which are unverified (NFR5).

**Acceptance criteria.** AC6.1.5.

**Implementation notes and constraints.** The 80% coverage floor and the pre-merge command already live in U1. Hosting and registry publishing are later decisions.

## Mockup Elements and the Unit That Builds Each

Every screen, control and command in the refined mockups belongs to a Unit whose responsibilities say it builds it.

| Element in the mockups | Unit |
|------------------------|------|
| Settings bar (all fields, Update grid), pre-filled values, Tab order | U1 (basic), U5 |
| Page landmarks, headings and the "Timeline controls" region | U5 |
| Skip to timeline link and where it lands | U6 |
| Ruler, rows, ticks, scrollbar (Screen 1, Screen 1b) | U1 (basic), U5 |
| Timeline controls: Zoom in, Zoom out, Fit range (a working zoom control from the overview to a close-up) | U1 (basic), U5 |
| Timeline controls: Add row | U5 |
| Row labels and the Remove buttons (Screen 2b) | U5 |
| Close-up of the first beat and the single-frame inset (Screen 2) | U1 (basic), U5 |
| Density bands and the dense overview (Screen 3) | U5 |
| Unavailable spans: drawing (Screen 4) | U5 |
| Unavailable spans: keyboard focus and explanation | U6 (final verification, AC7.2.3), with the drawing and the supplied state from U5 |
| Focus bracket, selection marker, [X], the taller selected tick and the guide line: drawing | U1 (basic), U5 |
| Focus and selection: the state, the rules and reconciliation | U1 (basic), U6 |
| The keyboard path and the shortcut keys, panning to a range edge (Screen 2c) | U6 |
| Inspector, its variants and the focus line | U1 (basic), U6 |
| Hover preview | U6 |
| Update states: first open, pending, failed, validation error, engine error, previous result (Screen 3) | U5 (building), U6 (final verification of AC7.5.1) |
| Selection kept, cleared or retained as unverified across updates and row changes | U6 (rules and the notice it supplies), U5 (commit events, the engine's membership for the selected position, and the notice input) |
| Message list and announcements, and the selection-cleared notice input | U5 |
| Recorded-response banner, source line and unmatched request (Screen 3) | U7 |
| Command line tool (the standard input request, result, error and exit codes) | U1 (basic), U3 |
| Browser bridge | U1 (basic), U3 |

## Engineering Work

| Engineering work | Unit |
|------------------|------|
| The one documented local pre-merge command (format, lint, build, tests, coverage; clippy warnings fail) and the 80% engine line-coverage floor | U1 |
| The automated cross-surface agreement for the one-bar request | U1 |
| The recorded responses and the full cross-surface checks | U4 |
| The reproducible local build and run commands, documented and verified from a clean checkout | U8 |
| The browser acceptance checklist and the record of versions tested | U8 |

## Assumptions & Open Questions

- Open for their design stages, all with the project owner: the bar-count limit N (browser design, within Functional Design); the integer-frame rule and rounding, the wire format, the numeric limits and the numeric command line exit codes (contract design). The half-open range-membership rule is settled. Contract Design precedes implementation and defines the first-slice encoding as the initial subset of the shared wire contract, which later Units extend under its versioning rules. [REQ] [UQ1] [UQ7]
- The performance targets (under 50 ms at the 95th percentile and about 60 frames per second) are measured and set up in NFR Requirements; they are not owned by a Unit here. [REQ NFR3] [REQ NFR4]
- The Units' internal build and merge order, the demo and the real integrated check for the skeleton belong to Delivery Planning. [TP]
- Amended 2026-12-02 (U5 Code Generation, with FR7.9 and AC7.2.2): a row removal has three selection outcomes, not two. U6's `Navigation` keeps the selection while a remaining row reaches it, clears it only when the engine's own membership says none does, and retains it with an explicit unverified status when none is known to reach it but some rows could not be checked. U5 supplies the engine's membership for the selected position (`membership_state`, including `Unverified`); U6 decides. [REQ FR7.9] [US AC7.2.2]
- Amended 2026-12-03 (U6 / Bolt 6 Code Generation): the U6 responsibilities above are updated to the built behaviour. U6 added no engine call and no request type; U5 gained only small read-model additions, the reveal operations on the viewport, the window-failure map and two behaviour-neutral accessors (`Outgoing::is_plain_window()` and a read of the answers received and not yet applied). The keyboard half of AC7.2.3 is checked by the two-span walkthrough: a native test at the exact 225-frame view and a headless-Chrome check on the shipped controls at about 164 frames (check SP1 in `measure/browser-checks.mjs`; its result is recorded in the checkpoint evidence). The 164-frame walkthrough by a person, screen readers, Safari, Firefox, non-headless windows and a real trap outside headless Chrome and Node stay **unverified**. **Difference from the earlier text:** none in this unit's boundaries (the three shapes of the focus mark are drawn by U5's drawing plan from the state it is given); the canvas instruction text moved into `timetravel-viewer-core` as a constant so one native test can pin it. [REQ NFR6]
