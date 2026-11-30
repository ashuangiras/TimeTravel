# Units Generation — Questions

Reference: the approved component catalogue and decisions (`../domain-design/components.md`, `decisions.md`), the requirements (`../requirements-analysis/requirements.md`), the user stories (`../user-stories/stories.md`), the refined mockups (`../refined-mockups/mockups.md`, `interaction-spec.md`) and the team practices (`../practices-discovery/team-practices.md`). A **Unit** is a slice of the work that is built, tested and merged on its own: each Unit is a short-lived branch that is squash-merged to `main` after the local checks pass, and Units with no dependency between them may be built at the same time, each in its own copy of the project. This stage decides the Units, what each owns, and what depends on what. It does not choose the order to build them in or a critical path; Delivery Planning does that. The bar-count limit N (browser design), integer-frame rounding, the wire format, the numeric limits and the numeric exit codes (contract design) stay open.

The team's affirmed practice is to build the thin end-to-end slice first: the same one-bar request (120 quarter-note BPM, 4/4, 48 kHz, divisions 1/5 and 1/6) through the Rust library, the command line tool and the browser bridge, with the 1/5 and 1/6 ticks selected in the viewer at frames 4,800 and 4,000. The first Unit is therefore that slice.

## Q1. [Architect] How should the work be divided into Units?

Context: the catalogue has 15 components in three groups: the engine (ExactArithmetic, TimelineDefinition, RangeResolver, GridGenerator, EngineApi) with its contract (GridContract), the surfaces (CommandLineTool, BrowserBridge) with the shared recorded examples (RecordedResponses), and the viewer (SettingsForm, GridSession, TimelineView, Navigation, Inspector, Messages). The decisions in `decisions.md` keep the engine, the contract and the adapters separate.

- A. First the thin end-to-end slice as one Unit; then Units that follow the component groups, widening the slice (the contract, the engine, each surface, the cross-surface checks, the viewer parts), and last a Unit for the local build and delivery documents
- B. Units by user story (one Unit per story, each a vertical slice through every layer)
- C. Units by layer only (engine, then surfaces, then viewer), with the thin slice made inside the first of them
- D. Not yet defined
- X. Other (please specify)

[Answer]: A. Build the thin slice first, then widen it by capability. Preserve the logical boundaries between the public contract, engine, adapters, and viewer even when one unit delivers changes to several of them. (2026-11-30T19:14:50Z, **Mode:** chat)

## Q2. [Architect] What does the first Unit (the thin slice) contain?

Context: the slice must run end to end and exercise the integration path, but stay small. It has to work before the local pre-merge check exists for later Units, so the check itself is part of it. The tools for the Rust, WebAssembly and Leptos build path are chosen in later stages and are not decided here.

- A. A working project with the one documented local pre-merge command (format, lint, build, tests and coverage, with clippy warnings failing it); a first, minimal version of the contract for the one-bar request; just enough engine to give the 1/5 and 1/6 ticks exactly for 4/4 at 120 quarter-note BPM and 48 kHz; the command line tool and the browser bridge for that request; a basic viewer that opens with the defaults, shows the rows and lets the ticks at frames 4,000 and 4,800 be selected and read in the inspector; and an automated check that the three surfaces agree on that request
- B. The same, but the viewer waits for a later Unit; the slice runs through the library, the command line tool and the browser bridge only
- C. Not yet defined
- X. Other (please specify)

[Answer]: A. Include the local pre-merge command and the full one-bar path through the Rust library, CLI, and WebAssembly bridge. Automate agreement across all three. In the basic viewer, verify that the `1/5` and `1/6` ticks can be selected independently and report frames 4,800 and 4,000. Apply the 80% engine line-coverage floor from this unit. (2026-11-30T19:14:50Z, **Mode:** chat)

## Q3. [Architect] How fine-grained should the Units be?

Context: each Unit is built, checked and merged on its own, and the team runs the pre-merge check before each squash merge. More Units mean smaller merges and more that can be built at the same time, but more to coordinate. The stories each reach several components, so a Unit's row in the story map may name only part of a story.

- A. Eleven Units: **u1-walking-skeleton**, **u2-public-contract** (GridContract), **u3-engine** (ExactArithmetic, TimelineDefinition, RangeResolver, GridGenerator, EngineApi), **u4-command-line-tool**, **u5-browser-bridge**, **u6-cross-surface-checks** (RecordedResponses and the automated checks), **u7-viewer-session** (SettingsForm, GridSession, Messages), **u8-timeline-view** (TimelineView), **u9-navigation-inspector** (Navigation, Inspector), **u10-viewer-recorded-mode** (the viewer's recorded-response mode, should have) and **u11-local-delivery** (the local build and run documentation and clean-checkout verification)
- B. Eight Units: **u1-walking-skeleton**, **u2-engine-and-contract**, **u3-surfaces** (command line tool and browser bridge), **u4-cross-surface-checks**, **u5-viewer-session-and-timeline**, **u6-viewer-navigation-inspector**, **u7-viewer-recorded-mode** and **u8-local-delivery**
- C. Fewer, larger Units: the thin slice, one engine-and-surfaces Unit, one viewer Unit and one delivery Unit
- D. Not yet defined
- X. Other (please specify)

[Answer]: B. Use eight units. Keep the contract and engine as distinct responsibilities within `u2-engine-and-contract`. The cross-surface checks unit expands the automated checks already in the skeleton. The viewer's recorded-response mode stays Should have. (2026-11-30T19:14:50Z, **Mode:** chat)

## Q4. [Architect] How should dependencies between Units be set?

Context: a Unit depends on every Unit whose code its own code or tests need to build or pass. Units with no edge between them can be built at the same time, each in a copy of the project that has none of the others' work. Every Unit after the first widens the slice, so it depends on it.

- A. Only real build and test dependencies, so independent Units can run in parallel (for example the command line tool and the browser bridge, once the engine and contract exist); the contract is the shared interface between Units and no Unit shares mutable data with another
- B. A strict chain, one Unit after another, even when two Units do not need each other
- C. Not yet defined
- X. Other (please specify)

[Answer]: A. Record actual build and test dependencies. The CLI and browser bridge can each be extended against the shared contract. Keep the dependency map separate from Delivery Planning's build and merge order. (2026-11-30T19:14:50Z, **Mode:** chat)

## Q5. [Architect] What is the deployment model?

Context: delivery is reproducible and local; hosting and registry publishing are later decisions. The engine is shared code: the command line tool and the browser bridge both embed it, and the viewer is served locally.

- A. Everything is built from one project and delivered locally; the engine is embedded in the command line tool and in the browser bridge, and the viewer is served by a local server; no Unit is deployed on its own
- B. Each surface is an independently delivered Unit
- C. Not yet defined
- X. Other (please specify)

[Answer]: A. Deliver one local project. The Rust library and CLI are usable without the viewer. The browser calls the same engine through WebAssembly, and a local server serves the viewer. (2026-11-30T19:14:50Z, **Mode:** chat)

## Q6. [Architect] What kind is each Unit?

Context: a Unit's kind says what it is, and so which design artifacts Construction owes it: `service` (a runnable program), `spec` (a contract or data consumed in place), `ui` (a frontend surface), `packaging` (build and delivery artefacts) or `library` (reusable code with no program of its own).

- A. u1-walking-skeleton `service`; u2-public-contract `library`; u3-engine `library`; u4-command-line-tool `service`; u5-browser-bridge `library`; u6-cross-surface-checks `spec`; u7-viewer-session, u8-timeline-view, u9-navigation-inspector and u10-viewer-recorded-mode `ui`; u11-local-delivery `packaging` (kinds follow the Unit set in Q3; adjust if another set is chosen)
- B. Leave the kind off for the Units where none fits, so they keep the full set of design artifacts
- C. Not yet defined
- X. Other (please specify)

[Answer]: B. Assign a kind where it describes the unit accurately. Leave the cross-cutting skeleton and mixed units untyped where a single kind would hide relevant design work. (2026-11-30T19:14:50Z, **Mode:** chat)

## Q7. [Architect] Which findings from the architecture review should be fixed, and how?

Context: the review of the first draft found two major and seven minor findings (R-01 to R-09). The owner asked to keep the eight Units, to resolve the hidden dependency and to make the walking skeleton's scope match the acceptance criteria it claims.

- A. Fix all findings as the review suggested
- B. Fix only the two major findings
- X. Other (please specify)

[Answer]: X. Keep the eight units and fix R-01 to R-09 with the owner's own wording. Dependency (R-01): U5 owns `Messages` and its input for displaying a selection-cleared notice; U6 owns `Navigation` and supplies the notice when it reconciles selection; U5 must be buildable and testable without U6. First slice (R-02, R-04, R-07): the eleven first-slice criteria stay; at the fixed 120 quarter-note BPM, 4/4 and 48 kHz configuration, U1 supports the one-bar CLI and cross-surface case and the two-bar default viewer with rows 1/2 through 1/6, and includes a working zoom control that takes the viewer from the overview to a close-up where the 1/6 and 1/5 ticks can be selected independently at 4,000 and 4,800; the 80% engine coverage floor stays; U1 is sized XL for planning. Drawing and interaction (R-03, R-08): U5 owns drawing the focus bracket, selection marker and guide line from supplied state; U6 owns focus, selection and reconciliation; AC7.2.3 and AC7.5.1 have one final verification owner in U6, with the supporting U5 work linked as a dependency. Encoding (R-05): Contract Design precedes implementation and defines the first-slice encoding as the initial subset of the shared wire contract, which later units extend under its versioning rules. Metadata (R-06, R-09): U4 is left untyped because it includes automated checks, shared fixtures and the recorded-response lookup used by U7; U7 stays Should have; U7 and U8 can proceed independently once their own prerequisites are met. The unit definitions, dependency map, story map and traceability are updated together. (2026-11-30T19:28:01Z, **Mode:** chat)

## Consolidated Summary Confirmation

- Boundaries: build the thin slice first, then widen it by capability; the logical boundaries between the public contract, the engine, the adapters and the viewer are preserved even when one unit delivers changes to several of them (Q1)
- First unit: `u1-walking-skeleton` holds the local pre-merge command and the full one-bar path (120 quarter-note BPM, 4/4, 48 kHz, divisions 1/5 and 1/6) through the Rust library, the command line tool and the WebAssembly bridge, with agreement across all three automated; in the basic viewer the 1/5 and 1/6 ticks can be selected independently and report frames 4,800 and 4,000; the 80% engine line-coverage floor applies from this unit (Q2)
- Units: eight, `u1-walking-skeleton`, `u2-engine-and-contract` (the contract and the engine stay distinct responsibilities inside it), `u3-surfaces` (command line tool and browser bridge), `u4-cross-surface-checks` (expands the automated checks already in the skeleton, with the recorded responses), `u5-viewer-session-and-timeline`, `u6-viewer-navigation-inspector`, `u7-viewer-recorded-mode` (should have) and `u8-local-delivery` (Q3)
- Dependencies: only real build and test dependencies are recorded, so independent units can run in parallel; the command line tool and the browser bridge can each be extended against the shared contract; the dependency map is separate from Delivery Planning's build and merge order (Q4)
- Delivery: one local project; the Rust library and the command line tool are usable without the viewer; the browser calls the same engine through WebAssembly; a local server serves the viewer; no unit is deployed on its own (Q5)
- Unit kinds: a kind is assigned only where it describes the unit accurately; the cross-cutting skeleton and the mixed units stay untyped so that no single kind hides relevant design work (Q6)
- Still open for their design stages: N (browser design), integer-frame rounding, the wire format, the numeric limits and the numeric command line exit codes (contract design)
- Review changes: the eight units stay. U5 owns `Messages` and its input for showing a selection-cleared notice, U6 owns `Navigation` and supplies the notice when it reconciles selection, and U5 is buildable and testable without U6. At the fixed 120 quarter-note BPM, 4/4 and 48 kHz configuration, U1 supports the one-bar command line and cross-surface case and the two-bar default viewer with rows 1/2 through 1/6, includes a working zoom control from the overview to a close-up where the 1/6 and 1/5 ticks are selected independently at frames 4,000 and 4,800, keeps the eleven first-slice criteria and the 80% engine coverage floor, and is sized XL. U5 owns drawing the focus bracket, selection marker and guide line from supplied state; U6 owns focus, selection and reconciliation; AC7.2.3 and AC7.5.1 have one final verification owner, U6, with the supporting U5 work linked as a dependency. Contract Design precedes implementation and defines the first-slice encoding as the initial subset of the shared wire contract, which later units extend under its versioning rules. U4 is untyped because it holds automated checks, shared fixtures and the recorded-response lookup that U7 uses; U7 stays should have; U7 and U8 can proceed independently once their own prerequisites are met. The unit definitions, dependency map, story map and traceability are updated together (Q7)

Does this all look correct before I generate the artifacts?

- Looks correct
- Request changes

[Answer]: Looks correct
