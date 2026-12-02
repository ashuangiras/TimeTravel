# Interaction Specification — TimeTravel Browser Viewer

Terms such as tick, row, beat group, canvas, live region, tab stop and keyboard trap are explained in plain language in the Glossary in `mockups.md`.

Sources: `mockups.md` (the screens, the wording and the one list of messages), the approved rough mockups (**WF** `../../ideation/rough-mockups/wireframes.md`, **UF** `../../ideation/rough-mockups/user-flow.md`), the approved requirements (**REQ** `../requirements-analysis/requirements.md`), the approved user stories (**US** `../user-stories/stories.md`), the team practices (**TP** `../practices-discovery/team-practices.md`) and the answered questions (**RM1–RM11**, `refined-mockups-questions.md`; RM11 records the owner's decisions after the first review). Component specifications follow the component template of the design agent's knowledge base (a standard table layout for states, inputs and accessibility). The viewer is built with Leptos (a Rust web framework) and Canvas 2D; the component names here are working names for the design and not a code structure. [REQ] [RM6]

Still open and not decided anywhere in this document: the bar-count limit N (Functional Design), the rule and rounding for converting a between-frame position to an integer frame address (contract design), and the wire format (contract design). [REQ] [RM5]

## Overview of Components

| Component | Category | Story |
|-----------|----------|-------|
| SkipLink | navigation | US7.3, US7.4 |
| SettingsBar (tempo, note value, meter, grouping, sample rate, Start bar, Bars to show, Update grid) | input | US7.1 |
| TimelineControls (Zoom in, Zoom out, Fit range, the Add field and Add button) | input | US7.2, US7.3 |
| RowLabels (one label and one **Remove** button per subdivision row) | input | US7.2 |
| Timeline (ruler, subdivision rows, ticks, unavailable spans, density bands, scrollbar) | display | US7.2, US7.3, US7.4 |
| Inspector (selected tick, keyboard focus text, source line) | display | US7.4, US6.3 |
| StatusMessage (loading and error text, "Previous result" label) | feedback | US7.5 |
| RecordedBanner | feedback | US6.3 |

## Update Lifecycle

Changed settings or a changed range are applied only when the user chooses Update grid. Only the latest submitted Update grid request may change the viewer's result or status; the result of an earlier request that arrives later is discarded. Adding or removing a row is a separate, direct action (see Rows below). [REQ FR7.9] [REQ FR7.10] [US AC7.5.4] [RM11]

| Moment | On screen | Selection | Keyboard focus | Announced as text |
|--------|-----------|-----------|----------------|-------------------|
| First open | Pre-filled settings (120 quarter-note BPM, 4/4 grouped 1+1+1+1, 48,000 Hz, Start bar 1, Bars to show 2), the rows for the next grid with their Remove controls, and an empty timeline ("No grid yet") | None; the inspector says "Nothing selected yet" | Starts at the top of the page; the skip link is the first stop | Nothing |
| Update pending, a previous grid exists | The last valid grid inside a solid border, labelled "Previous result" and drawn at 75% strength; Update grid reads "Updating ..." | Kept | Stays where it was (on Update grid) | "Updating grid. The previous result stays shown." |
| Update pending, no previous grid | The timeline stays empty; the status area shows the loading message; no "Previous result" label | None | Stays on Update grid | "Updating grid." |
| Update fails, a previous grid exists | The previous grid with border and label, then "Problem: <message>" and "Code: <code>" | Kept | Stays on Update grid | "Update failed. The previous result is still shown." |
| Update fails, no previous grid | "Grid not computed" with "Problem: <message>" and "Code: <code>"; the timeline stays empty | None | Stays on Update grid | "Grid not computed. Check the settings and try again." |
| Invalid value submitted, a previous grid exists | The previous grid with border and label stays visible; the message appears under the settings bar | Kept | Moves to the first invalid field | "Settings problem. <Field> needs correcting." |
| Invalid value submitted, no grid yet | The timeline stays empty with no "Previous result" label; the message appears under the settings bar | None | Moves to the first invalid field | "Settings problem. <Field> needs correcting." |
| Update succeeds, changed settings or a changed range | The new grid; the "Previous result" label and border are gone | Cleared; the inspector says "Nothing selected yet" | Stays on Update grid; the timeline's focused tick is cleared with the selection | "Grid updated." |
| Pan, zoom | The same grid at a new view | Kept | Stays where it was | Nothing |

The engine reports an error as a plain-language message and a stable code; the viewer shows the message first, then the code, both as text. The code values and their wording are fixed by the contract (contract design). [RM9] [REQ FR6.3]

## Rows: Add and Remove

Every subdivision row has a **Remove** button on its label, named for its division ("Remove 1/5 beat row"), and Timeline controls has the Add field and Add button for a new whole-number division. [RM11] [US AC7.2.2]

- **Before the first grid:** Add and Remove only change the list of rows for the next Update grid; nothing is requested from the engine, and the list is shown with its Remove controls above the empty timeline.
- **After a grid is shown:** Add and Remove apply to the displayed grid directly, with the timeline settings that were last applied. Changes in the settings fields wait for Update grid and are not used by a row change.
- **Pending:** while a row change is being computed, the previous rows and selection stay on screen, and "Updating rows. The previous rows stay shown." is announced.
- **Failure:** if the row change fails (an engine refusal for a request that is too large, or an engine error), the previous rows and the selection stay and "Row change failed. The previous rows are still shown." is announced, then "Problem: <message>" and "Code: <code>".
- **Selection:** kept if a remaining row still reaches the selected position (the inspector's "Shared by" list is updated). Cleared, with the inspector saying "Nothing selected yet. The row for the selected tick was removed.", only when the engine's own membership says that no remaining row reaches it. If no remaining row reaches it but some could not be checked (a row too large to ask for on its own, a check not yet answered, or a failed check), the last selection is **kept with an explicit unverified status** that names those rows, and is decided again when their membership is known; a fetch, an eviction or a failed check alone never clears it. The exact inspector wording of the unverified status is U6's. A row change is not a change of settings or range, so it does not clear the selection by itself. [amended 2026-12-02, U5 Code Generation]
- **Invalid or repeated Add:** a value that is not a whole number of 1 or more (for example 1.5, -1 or 0) is refused with "That row was not added. Enter a whole number of 1 or more."; a division that is already shown gets "Row 1/7 beat is already shown."; the rows do not change in either case.
- **Focus after Remove:** if the focused control is the removed row's Remove button, focus moves to the next row's Remove button (the row that took its place); if that was the last row, to the preceding row's Remove button; if no rows remain, to the Add field. If the timeline's focused tick was in the removed row, it moves to the next row by the Up and Down rule below (the tick at the same exact position, else the first visible tick), then to the preceding row, then to the Add field.
- **Focus after Add or a failed row change:** stays on the control that was used.

## Selection and Focus

- **Selected tick:** the one the inspector describes. Click, or Enter on the focused tick, selects it. A selection is kept while panning, zooming, pending updates, failed updates and row changes that still reach it, and stays until Enter is pressed on another tick or a successful update with changed settings or a changed range, or a row removal that the engine's own membership shows leaves no row reaching it, clears it. A row removal that leaves no row known to reach it but some that could not be checked keeps it, marked unverified, until their membership is known. [REQ FR7.7] [REQ FR7.9] [RM3] [RM11]
- **Focused tick:** where the keyboard cursor is. Focus moves with the arrow keys and never changes the selection. The inspector always states the focus as text ("Keyboard focus: ... frame ..."). [REQ FR7.5]
- **Both:** a tick that is both shows as [X], and both inspector lines say so. [REQ FR7.7]
- **The path used in the acceptance check:** from the selected 1/6 tick at frame 4,000, Up lands on the 1/5 row's first visible tick (frame 0, because that row has no tick at frame 4,000), Right moves to the tick at frame 4,800, and Enter selects it. The checkpoints are the frame labels 4,000 and 4,800 in the focus text. [RM3] [RM11] [UF]
- **Where focus lands after Up or Down:** on the tick at the same exact position if the new row has one; otherwise on the new row's first visible tick; if the new row has no visible ticks, on the row's label or status (a density band, or an unavailable span), so the reason can be read. [RM3]
- **Moving on from a label or status:** the position of the last focused tick is remembered. From a label or status, Up and Down move to the neighbouring row by the rule above, using the remembered position. Left and Right move along the row through its stops, which are its ticks and its unavailable spans in order (so in the 7/8 example Right from group 1's span goes to group 2's span, then to the first tick in group 3). A density band has no stops of its own: Left and Right do nothing there and the status reads "zoom in to see ticks". [RM11]
- **Focus and the visible view:** a focused tick that scrolls out of view stays logically focused and the focus text still describes it; the next arrow key moves from it and brings the destination into view (proposed detail, see Assumptions). Keyboard zoom keeps the focused tick in view. A selected tick that is out of view stays selected and the inspector still describes it. [RM2]
- **Hover:** optional. Hover over a tick adds a brief position preview for pointer users; everything the preview shows is also in the inspector without hover. Nothing in the keyboard path depends on hover. [REQ FR7.7] [US AC7.4.5]

## Keyboard Map

The shortcuts work only while focus is on the timeline, so typing in a settings field is never affected (a + , − or 0 typed in a field is just a character). [WF] [US AC7.3.7]

| Key | Where focus is | Action |
|-----|----------------|--------|
| Tab | Anywhere | The "Skip to timeline" link is the first stop; then the settings fields in reading order, Update grid, the Timeline controls (including the Add field and Add button), the Remove buttons from the top row to the bottom row, the timeline (one tab stop), then the inspector. Tab leaves the timeline; there is no keyboard trap |
| Enter | On the skip link | Focus moves to the first visible tick in the first visible subdivision row |
| + or − | Timeline | Zoom in or out, keeping the focused tick in view |
| 0 | Timeline | Fit range: show the selected bars |
| Left, Right | Timeline | Previous or next stop along the row (ticks and unavailable spans, in order) |
| Up, Down | Timeline | Neighbouring row, by the focus rule above |
| Enter | Timeline | Select the focused tick |
| Shift+Left, Shift+Right | Timeline | Pan by a quarter of the visible width toward earlier or later time |
| Home, End | Timeline | Move the view to the start or the end edge of the selected range |
| Enter or Space | A button | Activate it, including a Remove button |

**Panning rules.** Shift+Left and Shift+Right move the view by a quarter of the visible width. Home and End move the view to the range's edges, frame 0 and the exclusive end of the selected range (for Start bar 1 and Bars to show 2 at 120 BPM, 4/4 and 48 kHz: frames 0 and 192,000). Panning past an edge is not possible: further panning in that direction leaves the view unchanged. Panning keeps the focused and selected ticks and the inspector as they are, even when they are out of view. At Fit range the whole range is already in view, so panning has nothing to move; the keyboard-pan check starts zoomed in and pans toward later time so the ruler visibly moves, then approaches each edge (see Screen 2c in `mockups.md`). [RM2] [US AC7.3.4] [US AC7.3.5]

**Pointer.** Drag pans; the wheel zooms around the pointer; the Zoom in, Zoom out and Fit range buttons and the horizontal scrollbar do the same as the keys. Fit range shows the selected bars; zoom changes the detail within them. Pointer zoom anchors on the pointer. [REQ FR7.4] [UF]

**Zoom range.** From the whole selected range (Fit range) down to single-frame detail, where the adjacent frames (for example 3,999, 4,000 and 4,001) are visible. [REQ FR7.6] [US AC7.3.6]

## Density Bands

Ticks too close together to draw are replaced by a density band with the prompt "zoom in to see ticks". The rule is per row: a row switches to a band when neighbouring ticks in its visible part would be closer than **4 CSS pixels** (proposed threshold); other rows keep their ticks. When the beats themselves are that close, the ruler shows bar labels only and notes that beat labels are hidden. A band is a visual indicator only; zooming in brings the ticks back, and the row's label or status can take focus so its reason can be read. Every row keeps its Remove button. The threshold is confirmed or changed when the viewer is built and measured. [RM4] [REQ FR7.6] [US AC7.3.6] [US AC7.5.8]

## Unavailable Spans

A division finer than one frame in some beat groups of an irregular meter is drawn across the whole bar and marked unavailable (hatched) in the groups where one step is under one frame. In 7/8 grouped 2+2+3 at 120 quarter-note BPM and 48 kHz, a 1/30,000 division is 0.8 frames per step in groups 1 and 2 (unavailable) and 1.2 frames per step in group 3 (available). Each unavailable span is a stop on the row; focusing it with the arrow keys, or hovering it, shows why as text. [REQ FR4.4] [REQ FR7.3] [US AC7.2.3]

## Component Specifications

### SkipLink

| Field | Value |
|---|---|
| Component | SkipLink |
| Description | The first stop in the tab order; jumps to the timeline |
| Category | navigation |

| State | Description | Trigger |
|---|---|---|
| default | Visually hidden until focused | page load |
| focus | Visible with a 2 px outline | Tab key |
| activated | Focus moves to the first visible tick of the first visible row, or to the first row's status when no tick is visible | Enter |

Accessibility: a link whose name is "Skip to timeline"; it is the first focusable element; activating it sets focus on the timeline and updates the focus text. [WF] [REQ FR7.5]

### SettingsBar

| Field | Value |
|---|---|
| Component | SettingsBar |
| Description | The form that defines a timeline and its range, ending with Update grid |
| Category | input |

| Field | Type | Required | Default | Rule |
|-------|------|----------|---------|------|
| Tempo | text | yes | 120 | Base-10 digits with an optional decimal point followed by digits, greater than 0; read exactly (133.3 is exactly 1333/10); a sign, an exponent or a bare decimal point is refused. Whitespace and leading zeros follow the contract (contract design) |
| Counts | select | yes | quarter | Whole, half, quarter, eighth, sixteenth or thirty-second note, with or without one dot |
| Meter | select | yes | 4/4 | Numerator 1 to 32; denominator 1, 2, 4, 8, 16 or 32 |
| Grouping | select | yes | 1+1+1+1 | Positive whole numbers adding up to the numerator (for example 3+3 for 6/8, 2+2+3 for 7/8) |
| Sample rate | select with entry | yes | 48000 | A positive whole number of frames per second |
| Start bar | text | yes | 1 | A whole number of 1 or more |
| Bars to show | text | yes | 2 | A whole number of bars from 1 through N − 1 (N open for Functional Design); 0 is refused whatever N is |
| Update grid | button | n/a | n/a | Applies the settings; disabled while its own request is pending |

| State | Description | Trigger |
|---|---|---|
| default | Pre-filled values | page load |
| focus | Visible focus ring on the field | Tab key / click |
| error | The message under the bar, the field marked with a text marker and the message linked to the field | invalid submission |
| loading | The button reads "Updating ..." | Update grid chosen |

Responsive behaviour: desktop windows 1024 CSS pixels wide and up; below that the layout is kept and the page scrolls sideways. [RM7]

Accessibility: the bar sits in the header landmark (a named region of the page) under an h2 "Timeline settings"; every field has a visible label; the page title is the one h1 ("TimeTravel"). On an invalid submission, focus moves to the first invalid field and the message is announced as an alert (a message a screen reader reads out at once). Fields are checked when Update grid is chosen, so typing is never interrupted. The messages for every field are in the one list in `mockups.md`. [WF] [REQ FR7.10]

Keyboard check: with only the keyboard, set Start bar 2 and Bars to show 1 and activate Update grid; the ruler then shows bar 2 (frames 96,000 through 191,999 at the default tempo, meter and sample rate; Screen 1b). [US AC7.1.3]

### TimelineControls and RowLabels

| Field | Value |
|---|---|
| Component | TimelineControls, RowLabels |
| Description | Buttons for zoom and fit, the Add field, and a label with a Remove button on every row |
| Category | input |

| Control | Action |
|---------|--------|
| Zoom in + / Zoom out − | Zoom around the focused tick, or the view centre when nothing is focused |
| Fit range 0 | Show the selected bars |
| Add row 1/[n] with Add | Adds a row for the whole-number division n (see Rows: Add and Remove) |
| Remove (one per row) | Removes that row; its accessible name is "Remove <division> beat row", such as "Remove 1/5 beat row" |

| State | Description | Trigger |
|---|---|---|
| default | Visible text label | page load |
| focus | Visible focus ring | Tab key |
| pending | The control stays enabled; a row change in progress shows "Updating rows." | Add or Remove |

Accessibility: Timeline controls is a region with the accessible name "Timeline controls"; buttons have visible text labels; the Add field is labelled "Add row 1/"; each Remove button is a real button in the row's label column (it is not drawn on the canvas), reachable with the Tab key and activated with Enter or Space. [WF] [US AC7.2.2]

### Timeline

| Field | Value |
|---|---|
| Component | Timeline |
| Description | The pinned ruler of bars and beats, the subdivision rows and the horizontal scrollbar, drawn on a canvas (the browser's drawing area) |
| Category | display |

| State | Description | Trigger |
|---|---|---|
| empty | "No grid yet" | first open, or an engine error with no earlier grid |
| ready | Ruler, rows, ticks, selection, guide line | successful update |
| previous | The last valid grid inside a solid border, labelled "Previous result", drawn at 75% strength | update pending or failed |
| dense | A row shows a density band | neighbouring ticks closer than 4 CSS pixels |
| unavailable | A hatched span with an explanation | division finer than one frame in a beat group |
| focus | A dashed bracket on the focused tick | keyboard |
| selected | A taller tick with a circled X, and the guide line | Enter or click |

Accessibility: the timeline is a single tab stop (the place the Tab key stops; the arrow keys then move inside it) inside the main landmark, under an h2 "Timeline"; it has an accessible name; the focused tick and the selected tick are always described as text in the inspector, so the canvas needs no hover and no sight; the exact pattern by which assistive technology reads the canvas is decided in Functional Design (see `accessibility-checklist.md`). The single-frame inset is an h3 "Single-frame zoom" inside the timeline. [REQ NFR6]

### Inspector

| Field | Value |
|---|---|
| Component | Inspector |
| Description | A text panel under the timeline that describes the selected tick and states the keyboard focus |
| Category | display |

Content when a tick is selected: bar, beat and fraction of a beat; the exact musical position; the elapsed time from the origin; the frame the position falls on, or the two frames it lies between (no rounded frame); the divisions that share the position; the keyboard focus text. When the tick is between frames: "Between frames 3,428 and 3,429". When a recorded response is shown, one more line: "Source: recorded response <name>". [REQ FR7.8] [US AC7.4.4] [RM8]

| State | Description | Trigger |
|---|---|---|
| empty | "Nothing selected yet. Select a tick on the timeline, or move focus to the timeline and press Enter." | first open, or a successful changed update |
| selected | The selected tick's description | click or Enter |
| kept | The same selected tick, while panning, zooming, pending or failed updates, and row changes that still reach it | pan, zoom, update pending or failed, row change |
| retained as unverified | The same selected tick, with an explicit unverified status that names the remaining rows that could not be checked (wording is U6's); decided again when their membership is known | Remove, with no remaining row known to reach the position and at least one that could not be checked |
| cleared by a row removal | "Nothing selected yet. The row for the selected tick was removed." | Remove, with every remaining row known not to reach the position |

Accessibility: a labelled region under an h2 "Selected tick", fixed at 132 CSS pixels high so selecting never resizes the timeline; the focus line is a live region (a part of the page a screen reader reads out when its text changes) that changes only when focus moves. Shared positions are also shown by a guide line and distinct X markers, so colour is never the only cue. [WF] [US AC7.4.3]

### StatusMessage and RecordedBanner

| Field | Value |
|---|---|
| Component | StatusMessage, RecordedBanner |
| Description | Loading, error and "Previous result" text; the recorded-response banner |
| Category | feedback |

- Loading text is a polite status message; errors and validation problems are alert messages. Both are text, never colour alone. The one list of messages is in `mockups.md`. [REQ FR7.10] [REQ NFR6]
- "Previous result" is a text label at full strength on a bordered grid drawn at 75% strength; dimming alone never carries the meaning. [US AC7.5.1]
- Recorded-response mode is a developer setting at build or start-up, with no control for ordinary users. While it is on, the banner "RECORDED RESPONSE: <name>" sits above the timeline in every state (empty, pending, failed and unmatched) and the inspector carries the source line, so nobody mistakes it for a live grid. If the settings match no recorded response, the viewer says "No recorded response matches these settings. Recorded mode is still on; nothing was computed live.", stays in recorded mode and computes nothing live. It stays a should-have. [RM8] [RM11] [US AC6.3.1]

## Traceability

| Requirement or story criterion | Where in this specification |
|--------------------------------|------------------------------|
| FR7.1 settings bar and defaults | SettingsBar, Update Lifecycle (first open) |
| FR7.2 Bars to show 1 through N − 1 | SettingsBar (N open) |
| FR7.3 rows, add or remove, unavailable spans | Rows: Add and Remove, TimelineControls and RowLabels, Unavailable Spans |
| FR7.4 pan, zoom, Fit range, scrollbar | Keyboard Map, Pointer |
| FR7.5 timeline keys, panning keys open for browser design | Keyboard Map (panning keys decided: Shift+Left and Shift+Right, Home, End) |
| FR7.6 overview to single frame, density band | Zoom range, Density Bands |
| FR7.7 click, Enter, hover optional, [X] | Selection and Focus |
| FR7.8 inspector | Inspector |
| FR7.9 pending and failed updates, selection rules | Update Lifecycle, Rows: Add and Remove (selection after a row removal) |
| FR7.10 invalid submission, announcements, latest request wins | Update Lifecycle, SettingsBar |
| FR7.11 the five states | Update Lifecycle, `mockups.md` Screen 3 |
| FR6.6 and AC6.3.1 recorded responses | StatusMessage and RecordedBanner |
| NFR6 accessibility | `accessibility-checklist.md` |
| AC7.2.2 add and remove a row | Rows: Add and Remove |
| AC7.3.4, AC7.3.5 keyboard panning | Panning rules |
| AC7.4.1, AC7.4.2 frames 4,000 and 4,800 | Selection and Focus; `mockups.md` Screen 2 |

## Assumptions & Open Questions

- Open for later design stages, all with the project owner: the bar-count limit N (Functional Design), the integer-frame conversion rule and rounding (contract design), and the wire format (contract design). [REQ] [RM5]
- Decided by the owner in this stage (RM11), and carried to Functional Design and to the stories as a clarification of AC7.2.2: Add and Remove apply to the displayed grid with its last applied settings, keep the selection while a remaining row reaches the selected position, and otherwise clear it; a failed row change keeps the previous rows and selection. [RM11] Amended 2026-12-02 (U5 Code Generation, with FR7.9 and AC7.2.2): the selection is cleared only when the engine's own membership says no remaining row reaches it; when none reaches it but some rows could not be checked, it is retained with an explicit unverified status that names those rows (a third outcome), and decided again when their membership is known.
- Proposed details to confirm at approval: a focused tick that scrolls out of view stays logically focused until the next arrow key; Zoom in and Zoom out act around the focused tick, or the view centre when nothing is focused; the row remove button is 28 CSS pixels high inside the 36-pixel row. [RM2] [RM3]
- The 4 CSS pixel density threshold is a proposal to confirm when the viewer is built and measured. The performance measurement setup belongs to NFR Requirements. [RM4]
- Whitespace and leading zeros in the tempo, and the limits for division, start bar and bar count, are contract design decisions; the viewer shows the engine's own field-specific message in the same "Settings problem" format. [REQ FR1.7] [REQ FR1.8]
