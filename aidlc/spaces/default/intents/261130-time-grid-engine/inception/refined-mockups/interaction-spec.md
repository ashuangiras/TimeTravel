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
- **Selection:** kept if a remaining row still reaches the selected position (the inspector's "Shared by" list is updated). Cleared, with the inspector saying "Nothing selected yet. The row for the selected tick was removed.", only when the engine's own membership says that no remaining row reaches it. If no remaining row reaches it but some could not be checked (a row too large to ask for on its own, a check not yet answered, or a failed check), the last selection is **kept with an explicit unverified status** that names those rows, and is decided again when their membership is known; a fetch, an eviction or a failed check alone never clears it. The exact inspector wording of the unverified status is given under Inspector (decided in U6, 2026-12-03). A row change is not a change of settings or range, so it does not clear the selection by itself. [amended 2026-12-02, U5 Code Generation; amended 2026-12-03, U6 / Bolt 6]
- **Invalid or repeated Add:** a value that is not a whole number of 1 or more (for example 1.5, -1 or 0) is refused with "That row was not added. Enter a whole number of 1 or more."; a division that is already shown gets "Row 1/7 beat is already shown."; the rows do not change in either case.
- **Focus after Remove:** if the focused control is the removed row's Remove button, focus moves to the next row's Remove button (the row that took its place); if that was the last row, to the preceding row's Remove button; if no rows remain, to the Add field. If the timeline's focused stop was in the removed row, it moves to the next row by the Up and Down rule above (the tick at the same remembered position, else the first visible tick, else the first span, else the row's status), then to the preceding row, then it is cleared and focus goes to the Add field; a pending move of the removed row is cancelled. [amended 2026-12-03, U6 / Bolt 6]
- **Focus after Add or a failed row change:** stays on the control that was used.

## Selection and Focus

- **Selected tick:** the one the inspector describes. Click, or Enter on the focused tick, selects it. A selection is kept while panning, zooming, pending updates, failed updates and row changes that still reach it, and stays until Enter is pressed on another tick or a successful update with changed settings or a changed range, or a row removal that the engine's own membership shows leaves no row reaching it, clears it. A row removal that leaves no row known to reach it but some that could not be checked keeps it, marked unverified, until their membership is known. [REQ FR7.7] [REQ FR7.9] [RM3] [RM11]
- **Focused stop:** where the keyboard cursor is. A stop is a **tick**, an **unavailable span** or a row's **status** (the one stop a row has when it shows no tick or span at the current zoom). Focus moves with the arrow keys and never changes the selection. The inspector always states the focus as text ("Keyboard focus: ..."). [REQ FR7.5] [amended 2026-12-03, U6 / Bolt 6]
- **Both:** a tick that is both shows as [X], and both inspector lines say so. [REQ FR7.7]
- **The path used in the acceptance check:** from the selected 1/6 tick at frame 4,000, Up lands on the 1/5 row's first visible tick (frame 0, because that row has no tick at frame 4,000), Right moves to the tick at frame 4,800, and Enter selects it. The checkpoints are the frame labels 4,000 and 4,800 in the focus text. [RM3] [RM11] [UF]
- **Where focus lands after Up or Down:** in this order, on (1) the tick at the same exact position as the last focused tick if the new row has one in view; (2) the new row's first visible tick; (3) its first visible unavailable span; (4) the row's status stop, so the reason can be read. Landing on a tick sets the remembered position to that tick's time; landing on a span or a status keeps the old one. Up and Down never move the view. [RM3] [amended 2026-12-03, U6 / Bolt 6]
- **Moving on from a status or a span:** the remembered position is the tick that was last focused (or the view centre when there was none). From a span or a status, Up and Down use it. Left and Right move along the row through its stops, which are its ticks and its unavailable spans in time order (so in the 7/8 example Right from a tick before group 1 goes to group 1's span, then group 2's span, then the first tick in group 3). From a status stop Right goes to the first stop at or after the remembered position and Left to the last one at or before it, which is how a keyboard user leaves "No tick of this row is in view". A density band has no stops of its own: its row offers only its status, whose text says "zoom in to see ticks", and Left and Right do nothing there. [RM11] [amended 2026-12-03, U6 / Bolt 6]
- **Stops are remembered, not looked up:** when focus lands, the viewer keeps a snapshot of the stop (the row's division, its exact position, the remembered position and the focus-line text). Loading more of the timeline, evicting a part of it, a pan, a zoom or a pending move never changes the focus, the snapshot or the focus line, and says nothing. A stop that is out of view or not loaded is simply not drawn. Rows are identified by their division, never by their place in the list, so a row change cannot move a focus onto another row. [amended 2026-12-03, U6 / Bolt 6]
- **A move into data that is not loaded yet (a pending move):** Left or Right whose next stop is in a bar that is not loaded keeps the focus where it is, moves the view just enough to show the edge of that bar (so the viewer asks for it), and completes by itself when the data arrives, with one announcement, if nothing newer has happened. Any newer key, a click, a blur, a changed update, the removal of the focused row, a wheel turn, a drag, the scrollbar, Zoom in, Zoom out and Fit range cancel it, and a late answer then moves nothing. A move that can never load (the bars failed to load, are over the budget or are a density band) does nothing and says why once, in U5's words ("1/2 beat row. ..."), unless the person has just heard the same cause as the "Ticks could not be loaded" alert; the same reason is not repeated until the focus lands elsewhere, the row's text changes, a move completes or a view key is pressed. A press at the range end, a move that was replaced by a newer one and a wait that can no longer be satisfied do nothing and say nothing. [amended 2026-12-03, U6 / Bolt 6]
- **Focus and the visible view:** a focused stop that scrolls out of view stays logically focused and the focus text still describes it; the next Left or Right brings the destination into view. A **keyboard** entry to the timeline (Tab, Shift+Tab, the skip link) brings an off-screen stored focus into view; a **pointer** entry (a press on the canvas) moves nothing. Keyboard zoom (+, −) is anchored on the focus (a tick's time, a span's midpoint, or the view centre for a status or when nothing is focused); an anchor outside the view is first brought in, as one change. A selected tick that is out of view stays selected and the inspector still describes it. [RM2] [amended 2026-12-03, U6 / Bolt 6]
- **Selection retained as unverified:** when a row removal leaves no remaining row known to reach the selected position but some rows could not be checked, the position stays selected and pinned and **nothing is drawn for it on the timeline** (no marker and no guide line, because no shown row has a tick there). The inspector shows the unverified lines (see Inspector) and one polite message is announced when the state begins; a later check that finds a row reaching it ends the state silently, one that finds none clears the selection with the removal message. [amended 2026-12-03, U6 / Bolt 6]
- **Clicks:** a click on a tick selects it and focuses it; a click on an unavailable span focuses that span and leaves the selection alone; a click on a row's label focuses the row by the landing rule above, moves no view and leaves the selection alone; a click on empty canvas lands nothing unless the press gave the timeline the browser focus and no focus was stored, in which case the first stop is focused. Every click cancels a pending move. [amended 2026-12-03, U6 / Bolt 6]
- **Hover:** optional. Hover over a tick or an unavailable span (never a label or empty canvas) adds a brief text preview beside the pointer for pointer users; it is hidden from assistive technology, is never announced, goes away on a key press, a wheel turn, a press and when the pointer leaves, and changes neither focus nor selection. Everything the preview shows is also available without hover (the inspector for a selected tick; the focus line and the row's description for a span). Nothing in the keyboard path depends on hover. [REQ FR7.7] [US AC7.4.5] [amended 2026-12-03, U6 / Bolt 6]

## Keyboard Map

The shortcuts work only while focus is on the timeline, so typing in a settings field is never affected (a + , − or 0 typed in a field is just a character). Exactly the keys in the table are handled, and the page stops the browser's own action only for a key it handled. A key pressed with Ctrl, Meta (Command) or Alt held, and a key pressed while an input method is composing text, is **not handled**, so the browser's own zoom shortcuts keep working. A held key is a new press each time it repeats. [WF] [US AC7.3.7] [amended 2026-12-03, U6 / Bolt 6]

| Key | Where focus is | Action |
|-----|----------------|--------|
| Tab | Anywhere | The "Skip to timeline" link is the first stop; then the settings fields in reading order, Update grid, the Timeline controls (including the Add field and Add button), the Remove buttons from the top row to the bottom row, the timeline (one tab stop), then the inspector. Tab leaves the timeline; there is no keyboard trap |
| Enter | On the skip link | Focus moves to the timeline, and the stored stop is kept (brought into view if it is off screen); with none stored, to the first visible tick of the first row that has one, else the first visible unavailable span, else the first row's status |
| + or − (also = and the numeric keypad + and −) | Timeline | Zoom in or out, anchored on the focus (a tick's time, a span's midpoint, or the view centre for a status or when nothing is focused); an anchor outside the view is brought in first, as one change; at the zoom limit nothing changes |
| 0 (also the keypad 0) | Timeline | Fit range: show the selected bars; focus and selection are kept |
| Left, Right | Timeline | Previous or next stop along the row (ticks and unavailable spans, in time order), bringing the destination into view; a stop in a bar not loaded yet is reached by a pending move that completes when the bar arrives |
| Up, Down | Timeline | Neighbouring row, by the focus rule above; never moves the view |
| Enter | Timeline | Select the focused tick; on an unavailable span or a status it does nothing |
| Shift+Left, Shift+Right | Timeline | Pan by a quarter of the visible width toward earlier or later time (Shift with Up, Down, Enter, Home or End is not handled; Shift does not change what +, − and 0 do) |
| Home, End | Timeline | Move the view to the start or the end edge of the selected range |
| Enter or Space | A button | Activate it, including a Remove button |

**Panning rules.** Shift+Left and Shift+Right move the view by a quarter of the visible width. Home and End move the view to the range's edges, frame 0 and the exclusive end of the selected range (for Start bar 1 and Bars to show 2 at 120 BPM, 4/4 and 48 kHz: frames 0 and 192,000). Panning past an edge is not possible: further panning in that direction leaves the view unchanged. Panning keeps the focused and selected ticks and the inspector as they are, even when they are out of view. At Fit range the whole range is already in view, so panning has nothing to move; the keyboard-pan check starts zoomed in and pans toward later time so the ruler visibly moves, then approaches each edge (see Screen 2c in `mockups.md`). [RM2] [US AC7.3.4] [US AC7.3.5]

**Pointer.** Drag pans; the wheel zooms around the pointer; the Zoom in, Zoom out and Fit range buttons and the horizontal scrollbar change the view as the keys do (the Zoom buttons anchor on the focus exactly as the + and − keys do: a focused tick keeps its place on the track, a focused span its midpoint, a row's status stop the view centre, an off-screen focus is revealed first; with nothing focused they keep the left edge of the view fixed [amended 2026-12-03, repair after the first Bolt checkpoint]). Fit range shows the selected bars; zoom changes the detail within them. Pointer zoom anchors on the pointer. Every drag, wheel turn, scrollbar action and Zoom or Fit button press cancels a pending move. [REQ FR7.4] [UF] [amended 2026-12-03, U6 / Bolt 6]

**Zoom range.** From the whole selected range (Fit range) down to single-frame detail, where the adjacent frames (for example 3,999, 4,000 and 4,001) are visible. [REQ FR7.6] [US AC7.3.6]

## Density Bands

Ticks too close together to draw are replaced by a density band with the prompt "zoom in to see ticks". The rule is per row: a row switches to a band when neighbouring ticks in its visible part would be closer than **4 CSS pixels** (proposed threshold); other rows keep their ticks. When the beats themselves are that close, the ruler shows bar labels only and notes that beat labels are hidden. A band is a visual indicator only; zooming in brings the ticks back, and the row's label or status can take focus so its reason can be read. Every row keeps its Remove button. The threshold is confirmed or changed when the viewer is built and measured. [RM4] [REQ FR7.6] [US AC7.3.6] [US AC7.5.8]

## Unavailable Spans

A division finer than one frame in some beat groups of an irregular meter is drawn across the whole bar and marked unavailable (hatched) in the groups where one step is under one frame. In 7/8 grouped 2+2+3 at 120 quarter-note BPM and 48 kHz, a 1/30,000 division is 0.8 frames per step in groups 1 and 2 (unavailable) and 1.2 frames per step in group 3 (available). Each unavailable span is a stop on the row; focusing it with the arrow keys, or hovering it, shows why as text. [REQ FR4.4] [REQ FR7.3] [US AC7.2.3]

Amended 2026-12-03 (U6 / Bolt 6 Code Generation): the words, and what each input does.

| Input | Result |
|-------|--------|
| Left or Right onto a span | The focus line reads "Keyboard focus: bar {bar}, beat group {n}. 1/{d} beat is unavailable in this beat group: one step is shorter than one frame ({f} frames a step)." (beat groups are counted from 1; {f} is the engine's exact value). One announcement per landing |
| Right from a tick before group 1 in the 7/8 example (1/1000 row) | Group 1's span, then group 2's span, then the first tick of group 3; Left walks the path back. A span that does not fit in the view has its start (going right) or its end (going left) placed at the margin, 24 pixels from the view's edge |
| Enter on a span or a status | Nothing: no selection, no announcement; the inspector still describes the selected tick |
| Click on a span | The focus goes to that span (announced as above); the selection is kept |
| Hover over a span | The preview reads "Bar {bar}, beat group {n}. " followed by the same explanation |
| A span's row turns into a density band (a zoom where neighbouring steps are under 4 pixels apart) | The spans are no longer drawn or stops; the row's one stop is its status, whose text says to zoom in |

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
| activated | Focus moves to the timeline: the stored stop is kept (and brought into view if it is off screen); with none stored, to the first visible tick of the first row that has one, else the first visible unavailable span, else the first row's status | Enter |

Accessibility: a link whose name is "Skip to timeline"; it is the first focusable element; activating it sets focus on the timeline and writes the focus line. [WF] [REQ FR7.5] [amended 2026-12-03, U6 / Bolt 6]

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
| Zoom in + / Zoom out − | Zoom by a factor of two, anchored on the focus as the + and − keys are (a focused tick keeps its place on the track, a focused span its midpoint, a row's status stop the view centre; an off-screen focus is revealed first); with nothing focused, the left edge of the view stays fixed (amended 2026-12-03) |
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
| focus | A dashed bracket on the focused stop: around the tick, around the hatched area of an unavailable span, or around the row's label cell for a status stop (the status text is spoken and shown outside the canvas, never drawn on it) | keyboard or click |
| selected | A taller tick with a circled X, and the guide line; drawn [X] when also focused. A selection retained as unverified is not drawn on the timeline | Enter or click |

Accessibility: the timeline is a single tab stop (the place the Tab key stops; the arrow keys then move inside it) inside the main landmark, under an h2 "Timeline"; it has an accessible name ("Timeline") and an accessible description, the instruction text above it, which lists the arrow keys and Enter, + and − (zoom), 0 (fit), Shift with Left or Right (pan), Home and End and says that unavailable spans are stops too; the focused stop and the selected tick are always described as text in the inspector, so the canvas needs no hover and no sight; the exact pattern by which assistive technology reads the canvas is decided in Functional Design (see `accessibility-checklist.md`). The single-frame inset is an h3 "Single-frame zoom" inside the timeline. Each row's label carries a description that is always current and, when every bar in view shows ticks but none lies in view and nothing else needs saying, reads "No tick of this row is in view. Press Left or Right to move along the row." [REQ NFR6] [amended 2026-12-03, U6 / Bolt 6]

### Inspector

| Field | Value |
|---|---|
| Component | Inspector |
| Description | A text panel under the timeline that describes the selected tick and states the keyboard focus |
| Category | display |

Content when a tick is selected: bar, beat and fraction of a beat; the exact musical position; the elapsed time from the origin; the frame the position falls on, or the two frames it lies between (no rounded frame); the divisions that share the position; the keyboard focus line. When the tick is between frames: "Between frames 3,428 and 3,429". When a recorded response is shown, one more line: "Source: recorded response <name>". [REQ FR7.8] [US AC7.4.4] [RM8]

The **focus line** is the inspector's polite live region. Its text depends only on the focus snapshot and on whether the focused tick is the selected one: "Keyboard focus: 1/{d} beat tick, frame {n} (press Enter to select it)" or "... (selected, shown as [X])" for a tick; "Keyboard focus: bar {bar}, beat group {n}. 1/{d} beat is unavailable in this beat group: one step is shorter than one frame ({f} frames a step)." for a span; "Keyboard focus: 1/{d} beat row. {the row's text}" for a status stop (the row's text is U5's words for the row, for example "zoom in to see ticks", "Loading ticks ...", "Ticks could not be loaded for these bars." or "No tick of this row is in view. Press Left or Right to move along the row."); "Keyboard focus: none" when nothing is focused. It is written, and so announced once, only when focus lands on a different stop or Enter or a click changes whether the focused tick is selected (and "none" when the focus is cleared). A load, an eviction, a view change, a pending move, a keyboard-entry reveal of the stored focus and a blocked move do not rewrite it. [amended 2026-12-03, U6 / Bolt 6]

**The unverified lines.** While a selection is retained as unverified, the selected tick's lines (when its tile is loaded) are followed by these lines, built from the engine's evidence each time they are shown: "Unverified selection: no shown row is known to reach this position." then one sentence for each reason that has rows, each row in one sentence only, rows written "1/{d} beat", ascending, joined with ", ": "Not checked yet: {rows}."; "Cannot be checked here: {rows}. One bar of such a row has too many ticks for the viewer to ask the engine about it on its own (the viewer's limit is 10,000 positions in one request)."; "The check failed for: {rows}." The wording never says an answer is coming except for rows that are really not checked yet. When the selected tick's tile is not loaded, the inspector shows only these lines (the empty text "Nothing selected yet" is not shown, because something is selected). [amended 2026-12-03, U6 / Bolt 6]

| State | Description | Trigger |
|---|---|---|
| empty | "Nothing selected yet. Select a tick on the timeline, or move focus to the timeline and press Enter." | first open, or a successful changed update |
| selected | The selected tick's description | click or Enter |
| kept | The same selected tick, while panning, zooming, pending or failed updates, and row changes that still reach it | pan, zoom, update pending or failed, row change |
| retained as unverified | The same selected tick, then the unverified lines above, which name the remaining rows that could not be checked and why; decided again when their membership is known. One polite message when the state begins: "Selection kept. Not yet checked whether {rows} reaches the selected tick." when every unchecked row is only not checked yet, otherwise "Selection kept as unverified. " followed by the sentences "Not checked yet: {rows}.", "Cannot be checked here: {rows}." and "The check failed for: {rows}." for the reasons that apply. No message when the rows or reasons change while it stays unverified (the lines update in place) or when it ends because a row reaches the position | Remove, with no remaining row known to reach the position and at least one that could not be checked |
| cleared by a row removal | "Nothing selected yet. The row for the selected tick was removed." | Remove, with every remaining row known not to reach the position |

Accessibility: a labelled region under an h2 "Selected tick", with a fixed region of 132 CSS pixels for the selected tick's lines and the unverified lines (it scrolls inside itself when they are longer, and takes no tab stop) so selecting never resizes the timeline; the focus line is a live region (a part of the page a screen reader reads out when its text changes) that changes only when focus lands or the selected state of the focused tick changes. Shared positions are also shown by a guide line and distinct X markers, so colour is never the only cue. [WF] [US AC7.4.3] [amended 2026-12-03, U6 / Bolt 6]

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
- Proposed details to confirm at approval: a focused tick that scrolls out of view stays logically focused until the next arrow key; Zoom in and Zoom out act around the focused tick, or the left edge of the view when nothing is focused (the `+` and `-` keys use the view centre when nothing is focused; confirmed by the owner 2026-12-03, see the correction note below); the row remove button is 28 CSS pixels high inside the 36-pixel row. [RM2] [RM3]
- The 4 CSS pixel density threshold is a proposal to confirm when the viewer is built and measured. The performance measurement setup belongs to NFR Requirements. [RM4]
- Whitespace and leading zeros in the tempo, and the limits for division, start bar and bar count, are contract design decisions; the viewer shows the engine's own field-specific message in the same "Settings problem" format. [REQ FR1.7] [REQ FR1.8]
- **Amended 2026-12-03 (U6 / Bolt 6 Code Generation)** with the approved U6 Functional Design (rules K, F, N, P, Z, S, I, H, A and scenarios 1 to 52). Changed here: Selection and Focus (stops are ticks, unavailable spans and a row's status; the snapshot; the pending move and its cancellation; the blocked-move line; the unverified selection; clicks; hover), Keyboard Map (the exact key table with `=` and the keypad keys, Ctrl, Meta and Alt not handled), Inspector (the focus line for each stop, the unverified lines and message), Unavailable Spans (the words and what each input does) and the Pointer paragraph. The "proposed details" two bullets above are now decided: a focused stop that scrolls away stays focused (A3), and the + and − keys anchor on the focus (FDQ Q5); the Zoom buttons are U5's and keep the left edge fixed.
- **Differences from the earlier text, found when the built page was compared with this document (2026-12-03).** (1) The Zoom in and Zoom out **buttons** were described as zooming around the focused tick; they keep the left edge of the view (U5's behaviour, unchanged) and only the + and − keys anchor on the focus. (2) Entering the timeline by the keyboard with a stored focus that is off screen brings it into view but does **not** rewrite or announce the focus line, because the stop has not changed (the focus line changes only on a landing or a change of the selected state; the native test and check CL1 pin this; the design's scenario 33 had said "announced once"). (3) The status stop's text is spoken and shown outside the canvas and the bracket is drawn around the row's label cell; a status stop of a row that is not in the plan draws no bracket. (4) The first Left, Right, Up or Down with nothing focused lands the first stop instead of doing nothing (the design was silent). (5) The inspector's 132-pixel region scrolls inside itself and takes no tab stop. Safari, VoiceOver and other screen readers, Firefox, the 164-frame manual walkthrough, normal non-headless windows and a real trap outside headless Chrome and Node are still **unverified**; the U6 keyboard checks run in headless Chrome only.
- **Corrected 2026-12-03 (repair after the first Bolt checkpoint).** Difference (1) above and the sentence "the Zoom buttons are U5's and keep the left edge fixed" in the 2026-12-03 amendment were wrong against the approved design. The Zoom in and Zoom out **buttons** anchor on the focus exactly as the + and − keys do (Z1): a focused tick keeps its place on the track, a focused span its midpoint, a row's status stop the view centre, and an anchor outside the view is revealed first, as one change. **One deliberate difference:** with nothing focused the buttons keep the left edge of the view fixed (U5's behaviour) instead of the view centre the keys use, so the Q9 walkthrough (Update grid, then Zoom in three times to the first beat, then select the 1/6 and 1/5 ticks) still works with the mouse alone; this was the one point to confirm and the owner confirmed it at the B6 checkpoint on 2026-12-03. The wheel stays anchored on the pointer. Pinned by the native tests `view_keys_z1_the_zoom_buttons_anchor_on_the_focus_exactly_as_plus_and_minus_do` and `viewer_the_zoom_buttons_keep_the_focused_tick_where_it_is_as_the_plus_and_minus_keys_do`, and by the Chrome check ZB1.
