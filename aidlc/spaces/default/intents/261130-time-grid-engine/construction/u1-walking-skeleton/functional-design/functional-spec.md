# Functional Specification — u1-walking-skeleton

This is the behavioural specification of the walking skeleton (Bolt 1, unit U1): the numbered step sequences each use case follows, and the states the viewer moves through. It is the source of truth for workflows and state machines; `entities.md` is the source of truth for the data and `rules.md` for the decisions (rule numbers such as BR2.1 point to it). It is written in plain language and contains no code. The skeleton runs at 120 quarter-note BPM, 4/4 grouped 1+1+1+1 and 48 kHz, for two requests: **one bar with divisions 5 and 6** (the command line and cross-surface case) and **two bars with divisions 2 to 6** (the default viewer case). A **beat** is 24,000 frames at these settings and a bar is 96,000 frames.

## Sources

- **US** the stories this unit implements (the first-slice criteria): US1.1, US2.1, US3.1, US4.1, US5.1, US6.1, US6.2, US7.1, US7.2, US7.3 and US7.4, in `../../../inception/user-stories/stories.md`; the story map `../../../inception/units-generation/unit-of-work-story-map.md` and the unit `../../../inception/units-generation/unit-of-work.md` (the `unit-of-work` artifact).
- **REQ** `../../../inception/requirements-analysis/requirements.md` (the `requirements` artifact); **CMP** `../../../inception/domain-design/components.md` (the `components` artifact); **CS** `../../../inception/contract-design/contract-summary.md` (the `contract-summary` artifact); **MCK** `../../../inception/refined-mockups/mockups.md` and `interaction-spec.md`.
- **FDQ** `functional-design-questions.md` (Q1 to Q5 and the owner's two clarifications); **ENT** `entities.md`; **RUL** `rules.md`; **FC** `frontend-components.md`.

## What the skeleton does and does not do

- **Does:** decodes an encoded request and applies the two narrow limits (BR1); recognizes its two cases before any timeline arithmetic (BR2.1); computes the exact range, ruler, positions and shared memberships for them with reusable components (BR2.2 to BR4.6); answers through the library, the command line tool `timetravel` and the bridge identically (BR5.1 to BR5.4); records its own fixtures, the two success cases, the two limit regressions and its first error examples (BR5.5); and shows the grid in a basic viewer that can zoom from the overview to the first beat and select the 1/6 tick (frame 4,000) and the 1/5 tick (frame 4,800) independently by click and by keyboard (BR7).
- **Does not do (handed to other units):** any other timeline, start bar or division, and the full validation of values (U2); the complete command line and bridge error paths, equivalence and the decision on a bytes entry (U3); the other worked examples, the recorded results for them and the tested-range checks (U4); settings checks by field, the labelled previous result, Add and Remove rows, panning, single-frame zoom, density bands and unavailable spans (U5); the full keyboard rules, shortcut keys, hover and the selection-cleared notice (U6); the clean-checkout documents (U8); the viewer's recorded-response mode (U7). The bar-count limit N stays open for browser design and is decided before U5.
- **Rules that U1's two cases cannot reach** are verified on their component and not through the public entry: the 2^127 - 1 bound (BR2.3), unavailable spans (BR4.5), positions between two frames and the two-frame readout (BR4.1, BR7.10), and the reusable components' generality (BR2.4). U2 verifies their public behaviour.

## Workflows

### W1. Run the command line tool (US6.1, US6.2)

1. A person runs `timetravel < request.json`.
2. The tool reads standard input to its end, stopping with `limit-exceeded` (`request-bytes`) if it exceeds 1,048,576 bytes (BR1.1, BR5.2). If standard input cannot be read, the failure is an `internal-failure` with exit code 1.
3. The shared decoder checks the document (BR1.2), the version (BR1.3), unknown fields (BR1.4) and the shape of each field in the fixed order (BR1.5).
4. The engine entry applies the two narrow limits (BR1.6) and then recognizes the request as one of the two supported cases or answers `not-yet-supported` (BR2.1).
5. For a supported case the engine builds the timeline (BR2.2), resolves the range (BR3.1), generates the ruler and positions (BR3.2, BR4.1 to BR4.5) and forms one result (BR4.6).
6. On success the tool writes the result as one newline-terminated line on standard output, leaves standard error empty and exits with 0. On any request failure it writes one error line on standard error, leaves standard output empty and exits with 2; on an internal failure it exits with 1 (BR5.2).

For the one-bar request the result's range starts at frame 0 and holds 96,000 frames, and the first nonzero ticks are at frame 4,800 (1/5) and frame 4,000 (1/6).

### W2. Call the library (US6.1, US6.2)

1. A caller sends a request, either typed or as an encoded document.
2. An encoded document goes through the decoder (W1 step 3); a typed request starts at the narrow limit checks (W1 step 4).
3. The same entry validates and answers it (BR5.1) and returns one result or one error.

### W3. Call the bridge from the viewer (US6.2)

1. The viewer sends the request as text. The bridge measures its UTF-8 length against the 1,048,576-byte limit and passes it to the decoder (BR5.3).
2. If the WebAssembly module cannot load or start, the bridge returns `internal-failure` (rule `wasm-start-failure`) in the error shape.
3. Otherwise the answer is the same result or error that the library and the command line tool give, as text, with `kind` telling them apart. U1's bridge takes text only; whether to add an entry that takes bytes is decided in U3's design.

### W4. The automated agreement check (US6.2)

1. For the one-bar request, send the same request through the library, the command line tool and the bridge.
2. Compare every musical position and sample position; any difference fails the check (BR5.4).
3. Also run the two-bar request.
4. Run both cases again with `frameRounding` set to `"nearest"` through all three surfaces, and see that every position and every bar and beat boundary carries `nearestFrame` equal to its frame.
5. Run a request with `frameRounding` set to `"floor"` and see `not-yet-supported` from every surface.
6. Run the two limit regressions, tempo `0000000120` and 65 division entries that reduce to {5, 6}, and see `limit-exceeded` from every surface that can take them.

### W5. Record U1's fixtures (US6.2)

1. Record the one-bar and two-bar requests, each with its expected result, as grid fixtures in the contract's format (BR5.5).
2. Record the two limit regressions as raw-input cases, outside the viewer's recorded-response lookup, so the 65-entry request never matches the {5, 6} success fixture.
3. Record one raw-input case for each first error U1 can produce: empty input, malformed JSON, a repeated key, a wrong field type, an unknown field, the version `"99"` and the version `"99.0"`, and a request that is not yet supported. An over-long request is generated in the test and not stored; invalid UTF-8 is a raw-input case of bytes.
4. Keep the compatibility check for the implementation: U2 must return the same results for the success fixtures and the same `limit-exceeded` errors for the two regressions, and every request U1 accepts must be accepted by U2 with the same result.

### W6. Open the viewer (US7.1, US7.2)

1. The viewer opens with 120, quarter note, 4/4, grouping 1+1+1+1, 48000, Start bar 1 and Bars to show 2 filled in (BR7.1).
2. The timeline says "No grid yet", the inspector says "Nothing selected yet", and no engine call has been made.

### W7. Update grid (US7.1, US7.2)

1. The person chooses Update grid. The press takes the next sequence number (BR7.3).
2. If Start bar, Bars to show or Sample rate is not one or more digits (after leading and trailing spaces are removed), one settings-problem line names the field, for example "Settings problem. Start bar must be a whole number, written with digits only." No engine call is made, the displayed grid, selection and tick focus stay as they are, and any request still pending is superseded: its answer will be ignored (BR7.2, BR7.3). Digits of any length are accepted and sent as an exact whole-number token; the engine decides the limits.
3. Otherwise the request is built from the settings (version `0.1`, the tempo text as typed, the counted note, the meter, the grouping, the sample rate, Start bar, Bars to show as the bar count and the fixed row divisions 2 to 6) and sent through the bridge, and the status line reads "Updating grid..." (BR7.2, BR7.3).
4. Update grid stays enabled and keeps the browser's keyboard focus while the request is pending.
5. When an answer arrives for a press that is not the latest, it is ignored (BR7.3).
6. When the latest press's answer is a result, it replaces the displayed grid and the status reads "Grid updated.". The built request is compared with the previous displayed request field by field, whole numbers by value and the tempo text as typed. If it differs, the selection is cleared (the inspector says "Nothing selected yet"), the stored tick focus is reset (see W11) and the viewport returns to Fit range; if it is identical, the selection, the tick focus and the viewport are kept. The browser's keyboard focus stays where it is, which is on Update grid when it was pressed (BR7.4).
7. When the latest press's answer is an error, the displayed grid, selection, tick focus and viewport are unchanged and one line shows the message first and the code second (for example "This build supports only 120 quarter-note BPM, 4/4 and 48000 Hz from bar 1 with the first-slice division sets. (not-yet-supported)") (BR7.4, BR6.1).

With the default settings the grid for two bars appears, frames 0 through 191,999 (US7.1). Changing only the tempo text from `120` to `120.0` is a changed request that still succeeds in U1 (it reads as exactly 120), so it is the reachable way to see a selection cleared by a successful update.

### W8. See the grid (US7.2)

1. The ruler shows the bars and the beats of the range, pinned above the rows.
2. Five rows are shown, labelled "1/2 beat", "1/3 beat", "1/4 beat", "1/5 beat" and "1/6 beat", each with its ticks.
3. A tick at an exact position that several rows reach is drawn at the same horizontal position on each: the 1/2 tick at frame 12,000 sits at one position on the 1/2, 1/4 and 1/6 rows (BR7.5, BR4.3).

### W9. Zoom (US7.3)

1. At first the whole range is visible (192,000 frames for two bars).
2. Zoom in halves the visible span from the left edge; three presses reach the first beat (24,000 frames); one more press changes nothing (BR7.6).
3. Zoom out doubles the span; at the whole range it changes nothing.
4. Fit range shows the whole selected range again.
5. The selection is preserved through every zoom, and the stored tick focus stays if its tick is still visible, otherwise it moves to the first visible tick of the same row (BR7.9). A tick is visible in the half-open interval from the left edge up to but not including the left edge plus the visible span, so at the first-beat close-up the tick at frame 24,000 is not visible.
6. Pixel positions come from the exact offset from the left edge, so no position is rounded before it is drawn (BR7.7).

At the first-beat close-up the 1/6 tick (frame 4,000) and the 1/5 tick (frame 4,800) are 800 frames apart and can be selected separately (US7.3). The viewer can only show the two-bar range, so the one-bar zoom path (two presses of Zoom in) is verified on the viewport component with a one-bar result.

### W10. Select a tick by click (US7.4)

1. The person clicks the timeline. The tick of the clicked row nearest the pointer, within 8 CSS pixels, becomes the selection (the earlier tick if two are equally near); if none is that close the selection and the tick focus stay as they are, and the timeline still takes browser focus (BR7.8).
2. The click also moves the tick focus to that tick, and the timeline takes the browser's keyboard focus.
3. The inspector describes it: bar, beat and fraction of the beat, the exact position, the elapsed time as an exact fraction of a second and in milliseconds, the frame, and the divisions that reach it (BR7.10).
4. Selecting the 1/6 tick reports frame 4,000 (1/12 s, about 83.333 ms); selecting the 1/5 tick then reports frame 4,800 (1/10 s, 100 ms). The two selections are independent and exactly 800 frames apart.

### W11. Select a tick by keyboard (US7.4)

1. When the timeline gains the browser's keyboard focus by Tab or Shift+Tab, a stored tick focus is kept if its tick is visible; otherwise it moves to the first visible tick of its row; with none stored, it lands on frame 0 of the 1/2 row (BR7.9). Tabbing away leaves the stored tick focus in place.
2. Left and Right move to the previous or next visible tick of the focused row and stop at the ends. Up and Down move to the adjacent row without wrapping: to the tick at the same exact position if the row has one, otherwise to the row's first visible tick.
3. The focused tick is drawn with a bracket, the selected tick with a marker, and a tick that is both as [X]; the inspector says in text which is which. Moving focus never changes the selection.
4. Enter selects the focused tick (BR7.8).
5. Example from a fresh start: Tab lands on frame 0 on the 1/2 row. Down three times reaches the 1/5 row at frame 0 (1/3, 1/4, 1/5). Right moves to frame 4,800; Enter selects it and the inspector reports frame 4,800. Down once more reaches the 1/6 row at frame 0 (4,800 is not on that row, so its first visible tick), Right moves to frame 4,000, Enter selects it and the inspector reports frame 4,000.
6. Example, click then keyboard: click the 1/6 tick at frame 4,000, which selects it and puts the tick focus on it. Up moves to the 1/5 row, which has no tick at frame 4,000, so focus lands on that row's first visible tick, frame 0. Right moves to frame 4,800 and Enter selects it. This is the walk-through in the refined mockups.
7. When a successful answer to a changed request resets the tick focus while the timeline holds the browser's keyboard focus, the tick focus is immediately put back on frame 0 of the 1/2 row and the browser's focus does not move. If the browser focus is elsewhere, there is no tick focus until the timeline next gains it.

### W12. The acceptance demonstration (Bolt 1)

1. Run the one-bar request through the library, the command line tool and the bridge and see the automated check agree (W4).
2. Open the viewer, choose Update grid, zoom in three times and see the first beat.
3. Select the 1/6 tick and read frame 4,000, then select the 1/5 tick and read frame 4,800, by click and then by keyboard (W10, W11).
4. Run the one local command and see it pass with engine coverage at or above 80%.

## State machines

### The grid session (GridSession)

The session holds these things: the **latest sequence number**, the **pending sequence number** (none or one), the **displayed grid** (none, or a result with its request) and one **line** (none, "Updating grid...", a settings problem, an engine error or "Grid updated."). The table lists each event and what it does, whatever the displayed grid is.

| Event | Condition | What changes |
|-------|-----------|--------------|
| Update grid | Every field readable | Latest sequence number + 1; pending = that number; line = "Updating grid..."; request sent; displayed grid, selection and tick focus untouched |
| Update grid | A whole-number field not readable | Latest sequence number + 1; pending = none (any earlier request is superseded); line = the settings problem; no call; displayed grid, selection and tick focus untouched |
| Answer arrives | Its number is not the latest | Ignored; nothing changes |
| Answer arrives | Latest, a result, request changed | Pending = none; displayed grid replaced; line = "Grid updated."; selection cleared; tick focus reset; viewport to Fit range |
| Answer arrives | Latest, a result, request identical | Pending = none; displayed grid replaced by the identical result; line = "Grid updated."; selection, tick focus and viewport kept |
| Answer arrives | Latest, an error | Pending = none; line = the engine error, message first and code second; displayed grid, selection, tick focus and viewport unchanged |

The browser's keyboard focus is not part of this table and stays where it is in every row; when the person pressed Update grid, that is on Update grid. "Request changed" compares the built request with the previous displayed request (BR7.4); with no displayed grid yet, the first successful answer counts as changed.

### The viewport (zoom)

| Visible span | Zoom in | Zoom out | Fit range |
|--------------|---------|----------|-----------|
| The whole range (192,000 frames for two bars) | Half (96,000) | No change | No change |
| Between the first beat and the whole range | Half, but not below 24,000 | Double, but not above the whole range | The whole range |
| The first beat (24,000 frames) | No change | Double | The whole range |

For one bar the whole range is 96,000 frames, so two presses of Zoom in reach the first beat. The left edge is always the range's first frame. A tick is visible when its position is from the left edge up to but not including the left edge plus the visible span.

### Tick focus and selection

The browser's keyboard focus (whether the timeline holds it) is separate from the stored tick focus and from the selection.

| State or event | Result |
|----------------|--------|
| The timeline gains the browser's keyboard focus (Tab, Shift+Tab or a click), a tick focus is stored and its tick is visible | The stored tick focus is kept |
| The same, a tick focus is stored but its tick is not visible | It moves to the first visible tick of its row |
| The same, no tick focus is stored | It is set to the first visible tick of the first row (frame 0 on 1/2) |
| The timeline loses the browser's keyboard focus | The stored tick focus and the selection are kept |
| Left or Right (timeline focused) | The previous or next visible tick of the row; unchanged at the ends |
| Up or Down (timeline focused) | The adjacent row; the same exact position if the row has it, otherwise its first visible tick; unchanged at the first and last row |
| Enter (timeline focused, a tick focused) | The selection becomes that position; the tick focus stays |
| A click on a tick | The selection becomes that position, the tick focus moves to that tick, and the timeline takes the browser's keyboard focus |
| A click with no tick within 8 CSS pixels | Nothing changes |
| Zoom | The selection is unchanged; the tick focus is kept if visible, otherwise it moves to the first visible tick of its row |
| A successful answer to a changed request, the timeline does not hold the browser's focus | The selection is cleared and the tick focus is reset to none |
| A successful answer to a changed request, the timeline holds the browser's focus | The selection is cleared; the tick focus is set to frame 0 on the 1/2 row; the browser's focus does not move |
| An error, a stale answer or an answer to an identical request | The selection and the tick focus are unchanged |

## Scenarios and corner cases

| # | Scenario | Expected behaviour |
|---|----------|--------------------|
| S1 | One-bar request at the default settings with divisions 5 and 6 | Range frames 0 to 95,999 (96,000 frames); 1/6 ticks at 4,000, 8,000, 12,000, 16,000 and 20,000 and 1/5 ticks at 4,800, 9,600, 14,400 and 19,200 in the first beat; the start of each beat is shared by both divisions |
| S2 | Two-bar viewer request, divisions 2 to 6 | Frames 0 to 191,999; the position at frame 12,000 appears once with divisions 2, 4 and 6 |
| S3 | The request repeats a division (for example 5, 5, 6, 6) | It is recognized as {5, 6}; the answer is the same as for {5, 6} |
| S4 | Tempo `0000000120`, or 65 division entries that reduce to {5, 6} | `limit-exceeded` before the request is recognized, in the library, the command line tool and the bridge |
| S5 | Tempo `abc`, tempo 121, a start bar of 2, a different sample rate | `not-yet-supported`, never a partial result; in the viewer the grid stays |
| S6 | Empty input, invalid JSON, a repeated key, a wrong field type, an unknown field | The matching `malformed-request` or `invalid-field` error, one line, with the field path; the wrong-type message names the expected type and the type sent, never the value |
| S7 | Version `"99"`, then `"99.0"` | `invalid-field` (version-format), then `unsupported-version` listing 0.1 |
| S8 | Update grid is pressed twice quickly | Two numbered presses; only the second may change the result or status |
| S9 | Update grid with the same settings after a grid is shown, with a tick selected | The grid is replaced by the identical result; the selection, tick focus and viewport are kept |
| S10 | A tick is selected, the tempo text is changed from `120` to `120.0` and Update grid succeeds | A changed request that succeeds (it reads as exactly 120): the selection is cleared ("Nothing selected yet"), the tick focus is reset, the viewport returns to Fit range, and the browser focus stays on Update grid |
| S11 | A tick is selected, then an update fails | The grid, the selection, the tick focus and the viewport stay; one error line appears |
| S12 | Zoom while a tick is selected out of view | The selection is kept and the inspector still describes it |
| S13 | A click far from any tick | Nothing changes |
| S14 | A position shared by several rows is selected | One selected position; the inspector lists every division that reaches it |
| S15 | Empty list of divisions | Not a supported case in U1, so `not-yet-supported` after the decoder; U2 handles the empty list (a result with the range and the ruler only) |
| S16 | Update grid is pressed, then before the answer arrives Start bar is changed to `x` and Update grid is pressed again | The second press takes the next number, shows the settings problem and supersedes the first; the first answer is ignored; the displayed grid stays |
| S17 | Bars to show is changed to 1 in the viewer | The request has one bar and divisions 2 to 6, which is not a supported case, so one `not-yet-supported` line appears and the grid stays |
| S18 | Both cases with `frameRounding` "nearest" | The same positions, plus `nearestFrame` equal to each frame, on every position and every bar and beat boundary |
| S19 | A request with `frameRounding` "floor", or "nearest" on a request that is not a supported case | `not-yet-supported` |
| S20 | Click the 1/6 tick, then use the keyboard | The click selected frame 4,000 and put the tick focus on it; Up reaches frame 0 on the 1/5 row; Right reaches 4,800; Enter selects it |
| S21 | Tab to the timeline, Tab away, then a changed request succeeds | The selection is cleared and no tick focus is stored; the next Tab onto the timeline lands on frame 0 on the 1/2 row |
| S22 | At the first-beat close-up, Right on the 1/2 row from frame 12,000 | Stays at frame 12,000, because the tick at frame 24,000 is outside the visible interval |
| S23 | Start bar `1.0`, `+2`, `-1`, `48,000`, empty, or `1e0` | A settings problem naming the field; no engine call |
| S24 | Start bar ` 1 `, `01` or a very long run of digits | The spaces are removed and `01` is sent as 1; the long digits are sent exactly and the engine answers `not-yet-supported` in U1 |
| S25 | The viewer is used while the bridge cannot start | One `internal-failure` line (message first, then code); no grid; Update grid stays enabled |

## Entity-relationship view (derived from `entities.md`)

```mermaid
erDiagram
    GridRequest ||--o| SupportedCase : "recognized as"
    GridRequest }o--|| ContractVersion : names
    SupportedCase ||--|| Timeline : "builds"
    Timeline ||--|{ BeatGroup : defines
    BarRange ||--|{ Bar : contains
    Bar ||--|{ BeatSpan : holds
    BeatSpan }o--|| BeatGroup : places
    GridResult ||--|| BarRange : holds
    GridResult ||--o{ GridPosition : holds
    GridResult ||--o{ UnavailableSpan : holds
    GridPosition }o--|| BeatSpan : "lies in"
    GridPosition }o--|{ Division : "reached by"
    UnavailableSpan }o--|| Division : about
    SettingsDraft ||--o{ Submission : becomes
    Submission ||--o| GridRequest : carries
    DisplayedGrid ||--|| GridResult : holds
    Viewport ||--|| DisplayedGrid : shows
    Row ||--|| Division : shows
    Selection }o--o| GridPosition : names
    TickFocus }o--o| GridPosition : "rests on"
    RecordedExample ||--|| GridRequest : holds
    RawInputCase ||--|| ContractError : expects
```

## Rules summary (derived from `rules.md`)

| Rule | In one line |
|------|-------------|
| BR1.1 | An encoded request is at most 1,048,576 bytes |
| BR1.2 | One non-empty UTF-8 JSON document, no repeated key, root an object |
| BR1.3 | A supported version written as major.minor; the result repeats it |
| BR1.4 | Unknown request fields are refused |
| BR1.5 | Field shape in a fixed order; integer spelling first; large integers kept exact |
| BR1.6 | Tempo digits (6 and 6) and divisions count (64) are limited as supplied |
| BR1.7 | One error, the first problem, no partial result |
| BR2.1 | The two cases are recognized before any timeline arithmetic; anything else is not yet supported |
| BR2.2 | The timeline and its beat lengths are computed exactly from the inputs |
| BR2.3 | All arithmetic is exact, checked, never floating point (the bound is component-level) |
| BR2.4 | The range resolver, generator and arithmetic are reusable and tested beyond the two cases |
| BR3.1 | The half-open range |
| BR3.2 | The ruler is always in the result |
| BR4.1 | A position is exact: coordinates, frame plus remainder, exact elapsed time |
| BR4.2 | A division splits each beat group into equal parts; the start counts, the end does not |
| BR4.3 | Each position once, ascending, naming every division that reaches it |
| BR4.4 | Nearest frame is opt-in and separate from range membership |
| BR4.5 | A too-fine division is an unavailable span (component-level; none in U1) |
| BR4.6 | The result has the contract's shape and is identical on every surface |
| BR5.1 | One library entry for typed and decoded requests |
| BR5.2 | The command line tool's streams, exit codes and input and output failures |
| BR5.3 | The bridge takes and returns text with the same meaning; text-only in U1 |
| BR5.4 | An automated check that the three surfaces agree, including nearest frame and the limit regressions |
| BR5.5 | The fixtures U1 records, kept apart from the viewer's lookup, and the U1-to-U2 compatibility check |
| BR6.1 | Message first, code second; wording fixed for U1's cases |
| BR7.1 | The viewer opens pre-filled with an empty timeline |
| BR7.2 | Update grid builds one request; whole-number fields are digits only; everything else is the engine's |
| BR7.3 | Every press is numbered; only the latest counts; a settings problem supersedes a pending request |
| BR7.4 | A successful changed request clears selection, tick focus and viewport without moving the browser's focus; failures and stale answers change nothing |
| BR7.5 | Ruler and five rows; shared ticks at one horizontal position |
| BR7.6 | Zoom halves or doubles from the left edge between the first beat and the whole range |
| BR7.7 | Pixels come from the exact offset from the viewport origin |
| BR7.8 | Select by click or Enter; independent; a click also moves the tick focus |
| BR7.9 | Keyboard tick focus, its transitions, the visible interval and [X] |
| BR7.10 | The inspector's text readout |

## Assumptions & Open Questions

- The bar-count limit N is decided in browser design before U5 builds the Bars to show check; U1 sets no upper bound beyond what the engine supports. [REQ]
- The inspector shows the elapsed time as an exact fraction of a second with its decimal in milliseconds; the exact layout follows the refined mockups. [assumption] [MCK]
- The click tolerance of 8 CSS pixels and the earlier-tick tie-break are proposals that U5 may tune with pointer zoom. [assumption]
- A click that selects also moves the tick focus, so a keyboard user continues from the clicked tick; the refined mockups' walk-through (Up from the selected 1/6 tick lands on frame 0 of the 1/5 row) relies on it. [assumption] [MCK]
- The error wording in BR6.1 and the status text "Updating grid..." and "Grid updated." are drafted here and are for the project owner to correct at the Bolt's checkpoint. [assumption]
- Where U1 records its fixtures (a shared fixtures folder) is decided in Code Generation. [assumption]
