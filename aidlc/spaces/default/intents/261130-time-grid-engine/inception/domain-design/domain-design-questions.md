# Domain Design — Questions

Reference: the approved requirements (`../requirements-analysis/requirements.md`), the approved user stories (`../user-stories/stories.md`), the team practices (`../practices-discovery/team-practices.md`) and the approved refined mockups (`../refined-mockups/`). This stage names the logical building blocks (the pieces of code we write), who owns each piece of data, and who calls whom. It does not group them into things that are built and delivered separately (Units Generation does that), and it does not choose tools or technology (later stages do). The bar-count limit N, integer-frame rounding and the wire format stay open and are not decided here.

A short vocabulary used below: a **component** is a building block with its own rules and its own data; the **engine** is the Rust code that computes grids; a **surface** is a way of calling the engine (the Rust library, the command line tool, the browser bridge); the **viewer** is the browser application.

## Q1. [Architect] How should the engine be divided into building blocks?

Context: the engine turns a request (tempo, meter with beat grouping, sample rate, a bar range and a list of divisions) into exact positions and frame ranges. Its work has four natural parts: exact number handling (no floating-point rounding), the timeline definition and its validation, resolving a bar range to frames with the half-open rule, and generating subdivision positions with their shared memberships and unavailable spans. A single entry point composes them into one result. The 80% engine coverage floor and the test-first practice apply to all of it.

- A. Five building blocks plus one entry point: **ExactArithmetic** (exact fractions, limits, ceiling to a frame), **TimelineDefinition** (tempo, counted note, meter, grouping, sample rate, and their validation), **RangeResolver** (bar range to frames, bars and beats), **GridGenerator** (divisions to positions, memberships, unavailable spans, the size guard), and **EngineApi** (the library's one entry point, which composes the others and owns no rules of its own)
- B. One **Engine** component that holds all of the above, with internal modules but a single boundary
- C. Not yet defined
- X. Other (please specify)

[Answer]: A. Use the named responsibilities inside one Rust engine, with `EngineApi` as the entry point. `ExactArithmetic` supplies exact operations, `RangeResolver` owns the half-open frame-membership rule, and `GridGenerator` checks the result-size limit before expanding positions. (2026-11-30T18:49:49Z, **Mode:** chat)

## Q2. [Architect] Where does the contract live?

Context: the library, the command line tool and the browser bridge must give the same meaning to the same declared version. The contract covers the version, the request and result vocabulary, the error codes and the rule that a version is supported or reported as unsupported. The wire format, the integer-frame rule and the numeric limits are decided later in contract design.

- A. A separate **GridContract** component that owns the version policy, the request and result messages and the error catalogue; the engine's building blocks depend on it, and every surface uses the same one
- B. The contract is part of the engine's entry point (**EngineApi**), with no separate component
- C. Not yet defined
- X. Other (please specify)

[Answer]: A. `GridContract` owns the version policy, request and result vocabulary, and public errors. `EngineApi` translates between the contract and the internal engine model. Keep timeline arithmetic and grid generation independent of the public message layout. (2026-11-30T18:49:49Z, **Mode:** chat)

## Q3. [Architect] What do the command line tool and the browser bridge own?

Context: each surface turns something outside (standard input and output with exit codes; the browser's calls and result conversion) into a call on the engine. Requirements ask that all three surfaces agree exactly, which is easiest if the surfaces carry no musical logic.

- A. **CommandLineTool** and **BrowserBridge** are thin adapters: they read and write their own medium, call **EngineApi** and translate results and errors, but contain no timeline, range or grid logic and no validation beyond what their medium needs (for example, empty or malformed input)
- B. The surfaces may add their own validation or formatting of musical values
- C. Not yet defined
- X. Other (please specify)

[Answer]: A. Both are thin adapters. Each decodes its input, calls the same engine entry point, and reports the result through its own medium. The engine is the authority for musical validation, range resolution, and subdivision eligibility. (2026-11-30T18:49:49Z, **Mode:** chat)

## Q4. [Architect] How are the cross-surface checks and the recorded responses represented?

Context: cross-surface checks are automated from the first slice and need the worked examples and expected results in one place. Recorded grid responses serve those checks and the viewer's recorded-response mode (a should-have). Both are code and data we write, but neither is part of what a user runs.

- A. One **RecordedResponses** component (the recorded requests and their expected results, kept in one place) used by both the checks and the viewer's recorded mode, and one **CrossSurfaceChecks** component (the automated checks that run the same requests through the library, the command line tool and the browser bridge and compare results); both depend on the contract and not on the viewer
- B. Only RecordedResponses is a component; the checks are ordinary tests and not named as a building block
- C. Not yet defined
- X. Other (please specify)

[Answer]: B. Keep one shared set of recorded requests and expected responses. Put cross-surface verification in the automated test suite from the first slice. The optional viewer fixture mode can reuse those records. Live grid generation remains independent of them. (2026-11-30T18:49:49Z, **Mode:** chat)

## Q5. [Architect, informed by the design agent] How should the viewer be divided?

Context: the refined mockups show a settings bar, timeline controls with row controls, a canvas timeline, a text inspector and status messages. The mockups' rules cover the update lifecycle (the latest submission wins, a previous result stays visible), row changes, zoom and pan, keyboard focus and selection, and one list of messages. The Leptos component layout is a Functional Design matter; here the question is which responsibilities belong together.

- A. Six building blocks: **SettingsForm** (fields, checks on submit, the Update grid action), **GridSession** (submissions with latest-wins, the displayed and previous grids, the row list and row changes, the status), **TimelineView** (zoom and pan, layout, drawing of rows, ticks, bands and unavailable spans, hit testing), **Navigation** (keyboard focus, selection, shortcut scoping), **Inspector** (the text readout of the selected tick and the focus line, and the recorded-response source line) and **Messages** (the one message list and the announcements)
- B. Four building blocks: SettingsForm, GridSession (including messages), TimelineView (including navigation) and Inspector
- C. Not yet defined
- X. Other (please specify)

[Answer]: A. Use the six named responsibilities. `GridSession` owns pending requests, committed results, row changes, and status. `Navigation` owns focus and selection and reconciles them when a new grid or row set is committed. `TimelineView` owns the viewport, drawing, and hit testing. The inspector and messages read the corresponding state. (2026-11-30T18:49:49Z, **Mode:** chat)

## Q6. [Architect] How much musical work does the viewer do itself?

Context: the viewer draws approximate pixel positions and shows decimals, but every musical position and elapsed time must stay exact (a hard rule for the project). The viewer needs to know which divisions share a position (to show markers and to decide whether a removed row still reaches the selected position), and to map exact positions to pixels.

- A. The viewer does no musical arithmetic. It displays the exact values it receives from the engine, converts them to approximate numbers only for pixel positions and decimal display, and takes shared positions from the membership lists in the result, including when a row is removed
- B. The viewer may recompute positions or memberships itself when that is simpler
- C. Not yet defined
- X. Other (please specify)

[Answer]: A. Use engine-provided positions and memberships, including after row removal. Use coordinates relative to the viewport before converting to pixels, so deep zoom far from the origin doesn't lose detail. Decimal display and pixel projection are presentation operations. (2026-11-30T18:49:49Z, **Mode:** chat)

## Q7. [Architect] Who owns each entity, and in which component do the main viewer and engine entities live?

Context: every entity has exactly one owning component. The proposed owners follow the decisions above. Entities are captured only by owner, identifier and attribute names here; types, limits and relationships are Functional Design's job. The engine side: Timeline (TimelineDefinition), BarRange (RangeResolver), GridPosition and UnavailableSpan (GridGenerator), and the contract's GridRequest, GridResult and ContractError (GridContract). The viewer side: Submission, DisplayedGrid and RowSet (GridSession), Viewport (TimelineView), Selection and FocusPosition (Navigation), and the recorded RecordedExample (RecordedResponses).

- A. Use the owners above
- B. Make GridPosition an entity of the contract (GridContract), so the engine's result type and its domain type are the same
- C. Not yet defined
- X. Other (please specify)

[Answer]: A. `GridGenerator` owns the meaning of `GridPosition` and `UnavailableSpan`. `GridContract` owns how public results express them. Use the proposed owners for the remaining entities. This assigns responsibility without prescribing duplicate Rust types. (2026-11-30T18:49:49Z, **Mode:** chat)

## Q8. [Architect] Which words does the model use?

Context: the requirements use "beat span", the mockups say "beat group", and the viewer says "row" for a subdivision line. The model's vocabulary should be one set of words, used in code and documents.

- A. **BeatSpan** for the unit that is subdivided (engine and contract), **Division** for the subdivision itself, and **Row** only in the viewer; the glossary maps the mockups' "beat group" to BeatSpan
- B. Use "beat group" everywhere
- C. Not yet defined
- X. Other (please specify)

[Answer]: A. Use `BeatSpan` for the span defined by a meter group, `Division` for the number of equal parts it is split into, and `Row` for the viewer's display of that division. For example, division `5` produces a `1/5 beat` row. (2026-11-30T18:49:49Z, **Mode:** chat)

## Q9. [Architect] Which findings from the architecture review should be fixed, and how?

Context: the review of the first draft found one major and eight minor findings (R-01 to R-09). The major one is that no viewer component owns the checks the viewer makes itself, while the engine stays the authority for musical validity. The owner asked for the ownership gap to be fixed before Units Generation and for the other findings to be resolved in the same pass.

- A. Fix all findings as the review suggested
- B. Fix only the major finding
- X. Other (please specify)

[Answer]: X. Fix R-01 to R-09 with the owner's own wording. Viewer validation (R-01): SettingsForm checks whether fields can be parsed and enforces the browser-only Bars to show limit of 1 through N − 1; GridSession rejects an Add row action for a nonpositive, fractional or already-present division before calling the engine; the engine independently validates every public request; a duplicate Add action in the viewer can be refused while a duplicate division in an engine request is still deduplicated. Exactness and dependencies (R-02, R-03, R-05): TimelineView owns subtracting the exact viewport origin before converting the resulting offset to pixels, and the wire format must preserve enough information for that subtraction; GridContract documents the public limits and EngineApi supplies them to the engine logic that enforces them; ExactArithmetic provides checked rational operations, including division, ceiling and floor where needed; references from contract results to domain concepts are annotated as public representations, with any implied reverse dependency removed. Catalogue and traceability (R-04, R-06 to R-08): the dependency sketch is brought into line with the catalogue and the YAML; Navigation handles keyboard shortcuts and sends pan or zoom actions to TimelineView; TimelineView handles hit testing and passes the hit position to Navigation for focus or selection; GridSession chooses live or recorded mode and handles a missing match; RecordedResponses supplies the matching record; DisplayedGrid carries its source for the viewer to show; the US7.1, US7.2 and US7.5 mappings reflect these owners. Deferred decisions (R-09): N stays open for browser design within Functional Design; integer-frame rounding, the wire format, numeric limits and numeric command line exit codes stay open for contract design; the half-open range-membership rule is settled. Confirmed entities: SettingsDraft under SettingsForm, Message under Messages, BeatSpan under TimelineDefinition, Division under GridGenerator and ContractVersion under GridContract; they are logical model concepts and their Rust representation is decided later. (2026-11-30T19:00:44Z, **Mode:** chat)

## Consolidated Summary Confirmation

- Engine: one Rust engine with named responsibilities and `EngineApi` as its entry point; `ExactArithmetic` supplies exact operations, `TimelineDefinition` owns the timeline and its validation, `RangeResolver` owns the half-open frame-membership rule, and `GridGenerator` checks the result-size limit before expanding positions (Q1)
- Contract: `GridContract` owns the version policy, the request and result vocabulary and the public errors; `EngineApi` translates between the contract and the internal engine model, and timeline arithmetic and grid generation stay independent of the public message layout (Q2)
- Surfaces: the command line tool and the browser bridge are thin adapters that decode their input, call the same engine entry point and report through their own medium; the engine is the authority for musical validation, range resolution and subdivision eligibility (Q3)
- Recorded responses and checks: one shared set of recorded requests and expected responses (`RecordedResponses`) is the only named building block here; cross-surface verification is part of the automated test suite from the first slice and not a component; the optional viewer fixture mode reuses the records, and live grid generation does not depend on them (Q4)
- Viewer: six building blocks, `SettingsForm`, `GridSession` (pending requests, committed results, row changes, status), `TimelineView` (viewport, drawing, hit testing), `Navigation` (focus and selection, reconciled when a new grid or row set is committed), `Inspector` and `Messages`, with the inspector and messages reading the corresponding state (Q5)
- Musical work in the viewer: none; it uses engine-provided positions and memberships, including after a row removal, uses coordinates relative to the viewport before converting to pixels so deep zoom far from the origin loses no detail, and treats decimal display and pixel projection as presentation operations (Q6)
- Entity owners: `GridGenerator` owns the meaning of `GridPosition` and `UnavailableSpan`, `GridContract` owns how public results express them, and the other entities keep the proposed owners; this assigns responsibility without prescribing duplicate Rust types (Q7)
- Vocabulary: `BeatSpan` for the span defined by a meter group, `Division` for the number of equal parts it is split into, `Row` for the viewer's display of that division (division 5 gives a 1/5 beat row) (Q8)
- Still open for later stages: the bar-count limit N, integer-frame rounding of an individual musical position and the wire format; range membership is settled by the half-open rule and is separate from that rounding
- Review changes: SettingsForm checks that fields can be parsed and enforces the browser-only Bars to show limit of 1 through N − 1, and GridSession rejects an Add row action for a nonpositive, fractional or already-present division before calling the engine, while the engine independently validates every public request (a duplicate division in an engine request is still deduplicated). TimelineView subtracts the exact viewport origin before converting the offset to pixels, and the wire format must preserve enough information for that subtraction. GridContract documents the public limits and EngineApi supplies them to the engine logic that enforces them; ExactArithmetic provides checked rational operations including division, ceiling and floor; contract references to domain concepts are marked as public representations with no reverse dependency. Navigation turns keyboard shortcuts into pan and zoom actions for TimelineView; TimelineView does hit testing and passes the hit position to Navigation; GridSession chooses live or recorded mode and handles a missing match; RecordedResponses supplies the matching record; DisplayedGrid carries its source. The dependency sketch and the US7.1, US7.2 and US7.5 mappings are brought into line. N stays open for browser design within Functional Design; integer-frame rounding, the wire format, the numeric limits and the numeric command line exit codes stay open for contract design. The five proposed entities (SettingsDraft, Message, BeatSpan, Division, ContractVersion) are confirmed as logical concepts, with their Rust representation decided later (Q9)

Does this all look correct before I generate the artifacts?

- Looks correct
- Request changes

[Answer]: Looks correct
