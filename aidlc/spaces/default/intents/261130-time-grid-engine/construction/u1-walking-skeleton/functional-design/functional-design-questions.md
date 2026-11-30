# Functional Design Questions — u1-walking-skeleton

Reference: the unit definition and what U1 verifies (`../../../inception/units-generation/unit-of-work.md`, `unit-of-work-story-map.md`), the stories and their acceptance criteria (`../../../inception/user-stories/stories.md`), the requirements (`../../../inception/requirements-analysis/requirements.md`), the component catalogue (`../../../inception/domain-design/components.md`), the contract (`../../../inception/contract-design/contract-summary.md`), the refined mockups (`../../../inception/refined-mockups/mockups.md`, `interaction-spec.md`) and the Bolt plan (`../../../inception/delivery-planning/bolt-plan.md`).

This is Bolt 1: the walking skeleton, the smallest version that runs the whole way through. At 120 quarter-note BPM, 4/4 grouped 1+1+1+1 and 48 kHz it must handle two requests (one bar with divisions 5 and 6; two bars with divisions 2 to 6), through the Rust library, the command line tool and the browser bridge, and in a basic viewer that can zoom from the overview to the first beat and select the 1/6 and 1/5 ticks at frames 4,000 and 4,800. This stage designs what U1 does, in plain terms and without code. The bar-count limit N stays open for browser design: U1 has no upper bound on Bars to show beyond what the engine supports, and N is decided before Bolt 5 (U5).

Settled already, so not asked again: the half-open range rule; the contract (JSON messages, exact values as text, versions, errors, exit codes 0, 1 and 2, standard error empty on success); U1's staged validation (decoder checks and two narrow limits, then `not-yet-supported`); the fixed viewer rows 1/2 to 1/6; keep Update grid enabled and focused while a request is pending and apply only the latest result; the inspector's content (bar, beat and fraction, exact coordinate, elapsed time, frame); and the focus and selection look from the refined mockups.

## Q1. [Architect] How much of the general engine does U1 build?

Context: U1 only has to answer two requests, but the later units (U2) must widen it without rewriting it. The contract's support check already returns `not-yet-supported` for any other valid request, so the engine core could be general behind that check, or it could do only what the two cases need.

- A. A general exact core behind the support check: positions are computed with exact fractions from any tempo, counted note, meter, grouping and sample rate, for any bar and division, and the support check then allows only the two cases. U2 mostly adds validation and removes the check, so nothing is rewritten. U1 is larger
- B. Only what the two cases need: the fixed timeline (a beat is 24,000 frames), bar 1 or bars 1 and 2, and divisions 2 to 6, with U2 generalizing it later. U1 is smaller, but U2 rewrites part of the engine
- C. A middle path: the exact fraction arithmetic and the position rule (a position is the start of a beat group plus a fraction of its length, merged by exact value) are written in general form, because they are small, but the timeline is limited to 4/4 grouped 1+1+1+1 and the range to bars starting at 1; U2 widens meters, groupings, start bars and validation
- X. Other (please specify)

[Answer]: C. Implement reusable exact fraction arithmetic, half-open range resolution, and subdivision generation with shared membership. Keep the public U1 entry point limited to the two agreed cases. U2 widens the supported inputs using the same position model. (2026-11-30T20:47:09Z, **Mode:** chat)

## Q2. [Architect] What can be typed into the viewer's settings in U1, and what happens with a setting the engine does not support yet?

Context: the mockups have a full settings bar. U1's engine supports only the two cases, so a different tempo, meter or sample rate comes back as `not-yet-supported`. The full set of states (the labelled previous result, field-by-field messages and focus on the first invalid field) is U5.

- A. All settings controls are shown and editable as in the mockup. If a field cannot even be turned into a request (text where a number is needed), the viewer shows one plain "Settings problem" line naming the field and does not call the engine. Otherwise the request is sent, and an engine error (including `not-yet-supported`) is shown as one line, message first and code second, while the current grid stays on screen unchanged
- B. The settings are shown as pre-filled text that cannot be edited, except the Update grid button, so U1 can never send an unsupported request
- C. Only Start bar and Bars to show are editable; the other settings are fixed and shown as text
- X. Other (please specify)

[Answer]: A. Show all settings prefilled and editable, with an empty timeline until Update grid. If a field can't be turned into a request, name it in a plain-language message. Otherwise, send the request and show any engine error with the message first and code second. Keep the last successful grid and selection on failure. Only the latest submission may change the result or status. (2026-11-30T20:47:09Z, **Mode:** chat)

## Q3. [Architect] How does zooming work in U1, before panning exists?

Context: the overview shows two bars (192,000 frames); the close-up needs the first beat (24,000 frames), where the 1/5 and 1/6 ticks are 800 frames apart and can be told apart. Panning (by drag, keys and scrollbar) arrives in U5 and U6, and pointer-anchored zoom in U5. U1 needs a working Zoom in, Zoom out and Fit range.

- A. Each Zoom in or Zoom out step halves or doubles the visible span, keeping the **left edge of the view** fixed, so repeated Zoom in from the start of the range reaches the first beat; Fit range shows the whole selected range again. Zoom stops at a documented minimum span, so the visible span never goes below the single-frame detail U5 builds
- B. The same, but the zoom keeps the **selected tick** in view when one is selected and otherwise the left edge
- C. Include a simple horizontal scrollbar or drag in U1, so any part can be reached
- X. Other (please specify)

[Answer]: A. Halve or double the visible span from the left edge, clamped between the first beat and the full selected range. From the two-bar overview, three Zoom in presses reach the first beat. Fit range restores both bars. Preserve selection during zoom. Panning and finer zoom come later. (2026-11-30T20:47:09Z, **Mode:** chat)

## Q4. [Architect] What keyboard use does U1 include?

Context: the unit definition says U1 can select "by click or Enter". Moving focus between ticks, between rows, the shortcut keys and the full focus rules belong to U6, which replaces whatever U1 adds.

- A. Click selects. The timeline is one Tab stop. With the focus on it, Left and Right move the focus to the previous or next visible tick of the focused row (starting on the first row), and Enter selects the focused tick. No Up and Down, no shortcut keys: U6 adds them and keeps these as a subset
- B. Click only in U1. All keyboard selection waits for U6
- X. Other (please specify)

[Answer]: X. Use one timeline Tab stop. Left and Right move between visible ticks in a row. Include basic Up and Down so keyboard users can reach both the `1/5` and `1/6` rows. Move to the same exact position when the destination row has it, otherwise to that row's first visible tick. Enter selects the focused tick. Verify that both 4,000 and 4,800 can be selected independently by keyboard and by click. U6 adds the full navigation and shortcut set. (2026-11-30T20:47:09Z, **Mode:** chat)

## Q5. [Architect] What is the command line tool called?

Context: the contract does not need a name or any options: the tool reads one request on standard input and writes one result or error. The name is chosen now so the demo, the documents and the tests all use it.

- A. `timetravel`, used as `timetravel < request.json`
- B. `timetravel-grid`
- C. `tt`
- X. Other (please specify)

[Answer]: A. Use `timetravel`, as in `timetravel < request.json`. (2026-11-30T20:47:09Z, **Mode:** chat)

`N` stays open until browser design.

## Consolidated Summary Confirmation

- Engine scope (Q1): reusable exact fraction arithmetic, half-open range resolution, and subdivision generation with shared membership. The public U1 entry point is limited to the two agreed cases. U2 widens the supported inputs using the same position model.
- Viewer settings (Q2): all settings are shown prefilled and editable, with an empty timeline until Update grid. A field that cannot be turned into a request is named in a plain-language message. Otherwise the request is sent, and any engine error is shown with the message first and the code second. The last successful grid and selection are kept on failure. Only the latest submission may change the result or status.
- Zoom (Q3): each step halves or doubles the visible span from the left edge, clamped between the first beat and the full selected range. From the two-bar overview, three Zoom in presses reach the first beat. Fit range restores both bars. Selection is preserved during zoom. Panning and finer zoom come later.
- Keyboard (Q4): one timeline Tab stop. Left and Right move between visible ticks in a row. Basic Up and Down reach the `1/5` and `1/6` rows: to the same exact position when the destination row has it, otherwise to that row's first visible tick. Enter selects the focused tick. Both 4,000 and 4,800 are verified as selectable independently by keyboard and by click. U6 adds the full navigation and shortcut set.
- Command line tool (Q5): `timetravel`, used as `timetravel < request.json`.
- Still open: N, which browser design decides before B5.
- Details I propose to complete these decisions (confirm or correct):
  - Owner's clarification at confirmation (U1 support first): after the agreed decoder and limit checks, U1 recognizes the two supported cases before any timeline arithmetic. It then computes the beat lengths of the two supported cases exactly from the inputs, and any other request that passes those checks returns `not-yet-supported`. This replaces the earlier wording that said the timeline model was built for any inputs first.
  - Owner's clarification at confirmation (tick focus versus browser focus): a successful changed request clears the selection and resets the stored tick focus, but does not move keyboard focus away from Update grid. Failed and stale requests leave the displayed grid and selection intact. The click and keyboard checks for frames 4,000 and 4,800 stay in U1.
  - The engine's timeline model in U1 computes each beat group's length in frames from the supplied tempo, counted note, meter, grouping and sample rate with exact arithmetic (no hard-coded 24,000), and the public entry then allows only the fixed configuration. Range resolution and subdivision generation work for any bars and divisions of the timeline they are given, but they are reachable only through the two cases in U1. U1's tests cover U1's acceptance criteria and the arithmetic's properties; the other worked examples (bars 5 to 8, the 128 BPM boundary, 24,000 and 24,001) are U2's.
  - The zoom range: the smallest visible span is the length of the first beat group in the result (24,000 frames at the default settings), the largest is the whole selected range, and the view always starts at the range's first frame, since there is no panning. From a one-bar range two presses reach the first beat. Zoom in at the smallest span and Zoom out at the whole range do nothing.
  - Focus basics: the timeline's Tab stop lands on the first visible tick of the first row (1/2), which is frame 0. Left and Right stop at the first and last visible tick of the row and do not wrap. Up and Down move to the adjacent row and do not wrap. After a zoom, focus stays where it is if that tick is still visible and otherwise moves to the first visible tick of the same row. A tick drawn with a bracket is focused and one with a marker is selected; the inspector says in text which tick is focused and which is selected. Focus never changes the selection.
  - Click: a click selects the nearest tick of the clicked row within 8 CSS pixels of the pointer, and does nothing if none is that close. A position shared by several rows is one selected position, and the inspector lists every division that reaches it.
  - After an update: a successful update of a changed request (any changed setting or range) replaces the grid and clears the selection and the focus; a successful update of an identical request keeps both. A failed update changes nothing except the status line.
  - Submissions are numbered; a result that arrives for an older submission is ignored. Update grid stays enabled and keeps its focus while a request is pending.
  - The viewer builds the request from the settings (the version `0.1`, the tempo text, the counted note and dotted choice, the meter, the beat grouping, the sample rate, Start bar, Bars to show as the bar count, the fixed rows 2 to 6 as divisions) and never sends `frameRounding`. It only checks that Start bar, Bars to show and Sample rate can be read as whole numbers; every other rule is the engine's, so a tempo such as `abc` comes back as `not-yet-supported` in U1.
  - The viewer's "Settings problem" line names the field and the rule in plain words, for example "Settings problem. Start bar must be a whole number." Focus does not move to the first invalid field in U1 (that is U5).
  - Error wording is drafted in the rules for the cases U1 can produce (empty or malformed input, a repeated key, an unknown field, a missing field or wrong type, a very large request, an over-long tempo or division list, and not yet supported), message first and code second, and is yours to correct at the checkpoint.
  - Basic Up and Down in U1 are a subset of U6's focus rules: U6 adds the label and status fallback, shortcut keys, panning to keep the focus in view and the unavailable-span stops.
  - Acceptance criteria that other units finish are handed to those units in the traceability file. AC7.4.2 (the full keyboard path) is U6's, but U1's design includes the basic keyboard check you asked for.

Does this all look correct before I generate the artifacts?

- Looks correct
- Request changes

[Answer]: Looks correct
