# Story Map — TimeTravel (MVP)

Sources: `unit-of-work.md` (the eight Units), `unit-of-work-dependency.md`, the user stories (**US** `../user-stories/stories.md`), the requirements (**REQ** `../requirements-analysis/requirements.md`), the component catalogue (**CMP** `../domain-design/components.md`), the refined mockups (`../refined-mockups/mockups.md`, `interaction-spec.md`) and the answered questions (**UQ1–UQ6**, `units-generation-questions.md`). Every row is a user story, keyed `USx.y`, and names the Units that build part of it. The Units are U1 `u1-walking-skeleton`, U2 `u2-engine-and-contract`, U3 `u3-surfaces`, U4 `u4-cross-surface-checks`, U5 `u5-viewer-session-and-timeline`, U6 `u6-viewer-navigation-inspector`, U7 `u7-viewer-recorded-mode` and U8 `u8-local-delivery`. Every Unit a row names traces all of that row's acceptance criteria in its Functional Design, so the criterion tables below show exactly which Unit verifies which criterion.

## Stories and Units

| Story | Unit | Directory |
|-------|------|-----------|
| US1.1 | U1; U2 | u1-walking-skeleton; u2-engine-and-contract |
| US1.2 | U2 | u2-engine-and-contract |
| US2.1 | U1; U2 | u1-walking-skeleton; u2-engine-and-contract |
| US3.1 | U1; U2 | u1-walking-skeleton; u2-engine-and-contract |
| US4.1 | U1; U2 | u1-walking-skeleton; u2-engine-and-contract |
| US4.2 | U2 | u2-engine-and-contract |
| US5.1 | U1; U2 | u1-walking-skeleton; u2-engine-and-contract |
| US6.1 | U1; U3; U8 | u1-walking-skeleton; u3-surfaces; u8-local-delivery |
| US6.2 | U1; U4 | u1-walking-skeleton; u4-cross-surface-checks |
| US6.3 | U4; U7 | u4-cross-surface-checks; u7-viewer-recorded-mode |
| US7.1 | U1; U5 | u1-walking-skeleton; u5-viewer-session-and-timeline |
| US7.2 | U1; U5; U6 | u1-walking-skeleton; u5-viewer-session-and-timeline; u6-viewer-navigation-inspector |
| US7.3 | U1; U5; U6 | u1-walking-skeleton; u5-viewer-session-and-timeline; u6-viewer-navigation-inspector |
| US7.4 | U1; U6 | u1-walking-skeleton; u6-viewer-navigation-inspector |
| US7.5 | U5; U6 | u5-viewer-session-and-timeline; u6-viewer-navigation-inspector |

Reached through: every story has a Unit that is untyped or a `ui` Unit in its row, so each is reached through the library, the command line tool, the bridge or the viewer that those Units build; no story's row holds only `library`, `spec` or `packaging` Units.

## Acceptance Criteria by Unit

This table makes clear which criteria the walking skeleton verifies and which later Unit extends or completes each story. A criterion is verified in the Unit shown. First-slice criteria are the ones tagged first slice in the stories.

| Criterion | Story | Verified in | First slice |
|-----------|-------|-------------|-------------|
| AC1.1.1 | US1.1 | U1 | yes |
| AC1.1.2, AC1.1.3, AC1.1.4, AC1.1.5 | US1.1 | U2 | no |
| AC1.2.1, AC1.2.2, AC1.2.3, AC1.2.4, AC1.2.5 | US1.2 | U2 | no |
| AC2.1.1 | US2.1 | U1 | yes |
| AC2.1.2, AC2.1.3, AC2.1.4, AC2.1.5, AC2.1.6 | US2.1 | U2 | no |
| AC3.1.1 | US3.1 | U1 | yes |
| AC3.1.2, AC3.1.3, AC3.1.4 | US3.1 | U2 | no |
| AC4.1.1 | US4.1 | U1 | yes |
| AC4.1.2, AC4.1.3, AC4.1.4, AC4.1.5, AC4.1.6 | US4.1 | U2 | no |
| AC4.2.1, AC4.2.2 | US4.2 | U2 | no |
| AC5.1.1 | US5.1 | U1 | yes |
| AC5.1.2, AC5.1.3, AC5.1.4, AC5.1.5 | US5.1 | U2 | no |
| AC6.1.1 | US6.1 | U1 | yes |
| AC6.1.2, AC6.1.3, AC6.1.4 | US6.1 | U3 | no |
| AC6.1.5 | US6.1 | U8 | no |
| AC6.2.1 | US6.2 | U1 | yes |
| AC6.2.2, AC6.2.3 | US6.2 | U4 | no |
| AC6.3.1, AC6.3.2 | US6.3 | U7 (records from U4) | no |
| AC7.1.1 | US7.1 | U1 | yes |
| AC7.1.2, AC7.1.3 | US7.1 | U5 | no |
| AC7.2.1 | US7.2 | U1 | yes |
| AC7.2.2 | US7.2 | U5 | no |
| AC7.2.3 | US7.2 | U6 (final verification: the keyboard explanation); supported by U5 (drawing the unavailable spans) | no |
| AC7.3.1 | US7.3 | U1 | yes |
| AC7.3.2, AC7.3.6 | US7.3 | U5 | no |
| AC7.3.3, AC7.3.4, AC7.3.5, AC7.3.7 | US7.3 | U6 | no |
| AC7.4.1 | US7.4 | U1 | yes |
| AC7.4.2, AC7.4.3, AC7.4.4, AC7.4.5 | US7.4 | U6 | no |
| AC7.5.2, AC7.5.4, AC7.5.5, AC7.5.6, AC7.5.8 | US7.5 | U5 | no |
| AC7.5.1 | US7.5 | U6 (final verification: a pending or failed update keeps the selection and the inspector); supported by U5 (previous result and status) | no |
| AC7.5.3, AC7.5.7 | US7.5 | U6 | no |

Where a criterion has two Units, the first named is its single final verification owner and the second is a dependency that supplies the supporting work: U5 draws and shows what U6 supplies, and U6 depends on U5, never the reverse.

Amended 2026-12-02 (U5 Code Generation): AC7.2.2 (U5) and AC7.5.3 (U6) read with the amended FR7.9 and AC7.2.2 in `requirements.md` and `stories.md`. A row removal has three selection outcomes: kept, cleared only when the engine's own membership says no remaining row reaches the position, or retained with an explicit unverified status. U5 supplies the engine's membership; U6 decides the outcome.

The walking skeleton, U1, therefore verifies exactly the eleven first-slice criteria: AC1.1.1, AC2.1.1, AC3.1.1, AC4.1.1, AC5.1.1, AC6.1.1, AC6.2.1, AC7.1.1, AC7.2.1, AC7.3.1 and AC7.4.1. It covers them at the fixed 120 quarter-note BPM, 4/4 and 48 kHz configuration, for two requests: the **one-bar CLI and cross-surface case** (AC1.1.1, AC2.1.1, AC3.1.1, AC4.1.1, AC5.1.1, AC6.1.1, AC6.2.1) and the **two-bar default viewer** with rows 1/2 through 1/6 (AC7.1.1, AC7.2.1, AC7.3.1, AC7.4.1), including a working zoom control from the overview to a close-up where the 1/6 and 1/5 ticks are selected independently at frames 4,000 and 4,800. Everything else extends one of them in a later Unit. U1 also carries the local pre-merge command, the 80% engine line-coverage floor and the automated agreement of the library, the command line tool and the WebAssembly bridge. Contract Design precedes implementation and defines the first-slice encoding as the initial subset of the shared wire contract, which later Units extend under its versioning rules. **Staged validation:** U1 implements the shared decoder checks (size, UTF-8, JSON, version, unknown fields, basic field shape) and two narrow limits (the tempo digit limits and the 64-entry divisions limit, so that every request U1 accepts stays accepted in U2), supports the two cases above (and the optional `frameRounding: "nearest"` on both) and returns `not-yet-supported` for any other request that passes those checks. It does not establish full semantic validity; U2 adds field validation, general grid generation, and the derived-value and result-size checks, and every request U1 accepts, U2 accepts with the same result.

## Rows That Span Several Units (cross-cutting)

| Story | Why it spans Units |
|-------|--------------------|
| US1.1, US2.1, US3.1, US4.1, US5.1 | The first-slice criterion is built minimally in U1 (with the shared decoder checks for the encoded request) and the rest of the story, including full semantic validation, is the complete engine and contract in U2 |
| US6.1 | The first-slice criterion is U1; the command line tool's errors and the library equivalence are U3; the clean-checkout first run is U8 |
| US6.2 | The one-request agreement check is U1; the worked examples, recorded results and tested range are U4 |
| US6.3 | The recorded examples and the lookup are U4; the viewer's recorded mode is U7 |
| US7.1 | The default open and Update grid (the two-bar default) are U1; invalid values and keyboard range selection are U5 |
| US7.2 | The rows 1/2 to 1/6 are U1; adding and removing rows are U5; the keyboard explanation of an unavailable span is U6 (final verification of AC7.2.3, with the drawing from U5) |
| US7.3 | The working zoom control from the overview to the first beat is U1; pointer pan and zoom, single frames and bands are U5; keyboard zoom and pan are U6 |
| US7.4 | Selecting the 1/6 and 1/5 ticks is U1; the keyboard path, shared positions, between-frame positions and hover are U6 |
| US7.5 | States, previous results, validation focus, latest-wins and the selection-cleared notice input are U5; reconciliation of focus and selection and the final verification of AC7.5.1 are U6 |

## Mockup Screens, Controls and Commands

Every screen, control and command in the refined mockups is built by a Unit whose responsibilities in `unit-of-work.md` name it. The full table is in that document under "Mockup Elements and the Unit That Builds Each". In short: the settings, the session, the messages (including the input for the selection-cleared notice), the timeline and its drawing of the focus bracket, selection marker and guide line, the controls, the rows and their Remove buttons, the density bands and the update states are U5; navigation (focus, selection and reconciliation), the skip link, the shortcut keys and the inspector are U6; the recorded-response banner and source line are U7; the command line tool and the bridge are U3, in minimal form U1. A basic version of the settings, timeline, selection and inspector exists in U1 for the slice.

## Implementation Order Within Each Unit

Each list is the order in which the Unit's own parts are built; it says nothing about the order between Units, which Delivery Planning decides.

- **U1:** Contract Design's first-slice encoding in place first; the project and the local pre-merge command with the coverage floor; the minimal contract (with the shared decoder checks for the encoded request); the minimal engine for the fixed configuration (the one-bar request and the two-bar request with divisions 2 to 6, returning shared membership for the half-beat at frame 12,000, reached by divisions 2, 4 and 6; U2 extends the same result model under the contract's versioning rules); the command line tool and the bridge for them; the three-surface agreement check; the basic viewer (defaults, rows, the working zoom control, selecting the 1/6 and 1/5 ticks, the inspector).
- **U2:** `ExactArithmetic` and the contract's version and error vocabulary; `TimelineDefinition`; `RangeResolver`; `GridGenerator` (divisions, memberships, unavailable spans, the size guard); `EngineApi` and its translation and limits.
- **U3:** the command line tool's error paths; the bridge's full result conversion; the library equivalence checks.
- **U4:** the recorded worked examples; the tested-range checks; the lookup of a matching record.
- **U5:** `SettingsForm` and its checks; `GridSession` (latest-wins, previous result, rows); `Messages` and its selection-cleared notice input; `TimelineView` (viewport, rows, controls, density bands, unavailable spans, drawing the focus bracket, selection marker and guide line from supplied state). Built and tested without U6.
- **U6:** `Navigation` (focus, selection, shortcuts, reconciliation and supplying the selection-cleared notice); `Inspector`; the skip link and hover preview.
- **U7:** the live or recorded choice and the mismatch message; the banner and the source line. U7 and U8 can proceed independently once their own prerequisites are met.
- **U8:** the build, run and serve commands and documents; the clean-checkout verification; the record of browser versions tested.

## Coverage Verification

- All 15 stories are assigned: US1.1, US1.2, US2.1, US3.1, US4.1, US4.2, US5.1, US6.1, US6.2, US6.3, US7.1, US7.2, US7.3, US7.4 and US7.5.
- All eight Units have rows: U1 (eleven stories), U2 (seven), U3 (one), U4 (two), U5 (four), U6 (four), U7 (one) and U8 (one).
- Every acceptance criterion has a Unit that verifies it; the first-slice criteria are in U1.
- No story's row names only a `library`, `spec` or `packaging` Unit without a Unit that is untyped or `ui`.
- A story's finished Unit keeps its built work as it is; no later Unit adds a story or criterion to it.

## Assumptions & Open Questions

- Open for their design stages: the bar-count limit N (browser design, within Functional Design); the integer-frame rule and rounding, the wire format, the numeric limits and the numeric exit codes (contract design). The half-open range-membership rule is settled. Contract Design precedes implementation and defines the first-slice encoding as the initial subset of the shared wire contract. [REQ]
- NFR3 and NFR4 (the performance targets) and NFR5, NFR7, NFR8 and NFR9 are handed to NFR Requirements by the stories; the engineering work for NFR7 and NFR8 sits in U8 and U1. [US]
