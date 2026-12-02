# Accessibility Checklist — TimeTravel Browser Viewer

Terms such as screen reader, live region, canvas, tab stop, keyboard trap, landmark and heading level are explained in plain language in the Glossary in `mockups.md`.

Sources: `mockups.md`, `interaction-spec.md`, `design-system-mapping.md`, the approved requirements (**REQ** `../requirements-analysis/requirements.md`, especially NFR6), the approved rough mockups (**WF** `../../ideation/rough-mockups/wireframes.md`), the user flow (**UF** `../../ideation/rough-mockups/user-flow.md`), the approved user stories (**US** `../user-stories/stories.md`) and the answered questions (**RM1–RM11**, `refined-mockups-questions.md`). [RM6] [RM11]

## How to Read This Checklist

NFR6 separates two kinds of item. **Required** items are acceptance checks that are tested: keyboard operation of range selection, panning, zooming and tick inspection; visible focus; a text readout of the selected position that does not need hover; and status never shown by colour alone. **Design aim** items are not pass or fail checks: text contrast suited to WCAG AA (a published level of web accessibility guidance), with no formal conformance target. **Recommended** items are extra spot checks that are not required. Every item starts as *not yet verified*; the version of each browser actually tested is recorded when the check is run, and the rest are marked unverified. [REQ NFR6] [REQ NFR5]

The checks are run by hand in current Chrome, Firefox and Safari on the reference MacBook; browser automation is decided later. [TP]

## Page Structure

| ID | Item | How to check | Source | Kind | Status |
|----|------|--------------|--------|------|--------|
| AX-01 | The page title is the one h1 ("TimeTravel"); the settings form is under an h2 "Timeline settings", the timeline under an h2 "Timeline", the inspector under an h2 "Selected tick"; the inset is an h3 "Single-frame zoom" | Read the heading outline | WF | Recommended | Not yet verified |
| AX-02 | Landmarks: the settings form in the header, a region named "Timeline controls", the timeline in main, and a labelled inspector region | List the landmarks | WF | Recommended | Not yet verified |
| AX-03 | The page language is declared | Inspect the page | REQ NFR6 | Recommended | Not yet verified |
| AX-04 | Every settings field has a visible label | Look at each field | REQ NFR6 | Recommended | Not yet verified |

## Keyboard (required)

| ID | Item | How to check | Source | Kind | Status |
|----|------|--------------|--------|------|--------|
| AX-05 | The "Skip to timeline" link is the first stop when Tab is pressed; Enter puts focus on the timeline: a stored stop is kept (and brought into view if it is off screen), otherwise the first visible tick in the first row that has one, else the first visible unavailable span, else the first row's status [amended 2026-12-03, U6] | Press Tab once, then Enter | WF, REQ FR7.5 | Required | Not yet verified |
| AX-06 | Tab order is the skip link, the settings fields, Update grid, Timeline controls (with the Add field and Add button), the Remove buttons from the top row to the bottom row, the timeline, then the inspector; Tab leaves the timeline (no keyboard trap) | Tab through the whole page, including past the timeline | REQ NFR6 | Required | Not yet verified |
| AX-07 | Range selection by keyboard only: set Start bar 2 and Bars to show 1, activate Update grid, and the ruler shows bar 2 (frames 96,000 through 191,999 at 120 quarter-note BPM, 4/4, 48 kHz) | Follow the steps with the keyboard only | US AC7.1.3 | Required | Not yet verified |
| AX-08 | An invalid value (0 for Start bar or Bars to show) moves focus to the first invalid field, a text message names the rule, and the previous grid stays visible | Submit 0 in each field | US AC7.1.2, AC7.5.2 | Required | Not yet verified |
| AX-09 | Zooming by keyboard: + and − (also = and the keypad keys) zoom, anchored on the focused stop (a tick's time, a span's midpoint, or the view centre), and 0 fits the range; the focus stays in view after + and − [amended 2026-12-03, U6] | Press each key with focus on the timeline | US AC7.3.3 | Required | Not yet verified |
| AX-10 | Panning by keyboard: zoomed in on the first beat with the frame 4,000 tick selected, Shift+Right pans toward later time; the visible ruler positions move, focus stays in the timeline and the inspector still shows frame 4,000 | Press Shift+Right several times | US AC7.3.4 | Required | Not yet verified |
| AX-11 | At the range edges: End (and repeated Shift+Right) stops at the exclusive end of the range (frame 192,000 for two bars at the default settings), Home (and repeated Shift+Left) stops at frame 0; further panning leaves the view unchanged and the inspector keeps the selected tick | Pan to each edge, then press the key again | US AC7.3.5 | Required | Not yet verified |
| AX-12 | Tick inspection by keyboard: with the 1/6 tick at frame 4,000 selected and focused, press Up (focus lands on frame 0, the first visible tick of the 1/5 row), then Right until the focus text reads "frame 4,800" (the inspector still reports frame 4,000), then Enter; the inspector reports frame 4,800 and the tick shows as [X] | Follow the key path table in `mockups.md` Screen 2 and the walkthrough in `user-flow.md` | US AC7.4.1, AC7.4.2 | Required | Not yet verified |
| AX-13 | Shortcut keys do nothing while focus is in a settings field: a +, − or 0 is typed as a character and the view does not change | Type each key in the Tempo field | US AC7.3.7 | Required | Not yet verified |
| AX-14 | Up or Down moves to the tick at the same exact position if the new row has one, otherwise to the first visible tick; on a row with no visible ticks, focus goes to its label or status so the reason can be read. From a label or status, Up or Down use the remembered position; Left or Right move through the row's stops (ticks and unavailable spans in order); on a density band they do nothing and the status reads "zoom in to see ticks" | Try rows with a shared tick, with none, and with a density band; in the 7/8 example (Screen 4) press Right from group 1's span (next stop: group 2's span, then group 3's first tick) and Up or Down from it | RM3, RM11 | Required | Not yet verified |

## Focus and Selection (required)

| ID | Item | How to check | Source | Kind | Status |
|----|------|--------------|--------|------|--------|
| AX-15 | Focus is visible on every interactive element: at least a 2 pixel outline | Tab to each control and to the timeline | REQ NFR6 | Required | Not yet verified |
| AX-16 | A focused tick looks different from a selected tick; a tick that is both shows as [X] | Compare Step A and Step B of the close-up | REQ FR7.7 | Required | Not yet verified |
| AX-17 | Focus never changes the selection: moving focus leaves the inspector as it was until Enter is pressed | Move focus between ticks and watch the inspector | UF | Required | Not yet verified |
| AX-18 | The selection is kept through pan and zoom (frame 4,000 stays described), and through pending and failed updates, and is cleared by a successful update with changed settings or a changed range | Select a tick, then pan, zoom, fail an update and change the range | US AC7.5.1, AC7.5.3, AC7.5.7 | Required | Not yet verified |
| AX-19 | The frames 4,000 and 4,800 are selectable independently and exactly 800 frames apart; the two readouts are easy to compare | Select each and read the inspector | US AC7.4.1 | Required | Not yet verified |

## Text Readout and Status (required)

| ID | Item | How to check | Source | Kind | Status |
|----|------|--------------|--------|------|--------|
| AX-20 | The inspector describes the selected tick in text (bar, beat, fraction, exact position, elapsed time, frame or the two frames, sharing divisions) without hover | Select a tick and do not use the pointer over it | REQ FR7.8, NFR6 | Required | Not yet verified |
| AX-21 | The keyboard focus is stated as text ("Keyboard focus: ... frame ..." for a tick, the span's explanation for a span, the row's words for a status, "Keyboard focus: none" when nothing is focused) [amended 2026-12-03, U6] | Move focus and read the inspector | WF | Required | Not yet verified |
| AX-22 | Loading and error messages are announced as text, from the one list of messages in `mockups.md`: "Updating grid ...", "Grid updated.", "Update failed ...", "Grid not computed ...", "Settings problem ..." (including Tempo and Sample rate), the row messages, and "No recorded response matches these settings ..." | Run each state with a screen reader or a live-region log | REQ FR7.10 | Required | Not yet verified |
| AX-23 | "Previous result" is a text label, not dimming alone | Look at a pending and a failed update | US AC7.5.1 | Required | Not yet verified |
| AX-24 | An unavailable span's explanation can be reached by keyboard and by pointer | Focus a hatched span with the arrow keys; hover it | US AC7.2.3 | Required | Not yet verified |
| AX-25 | Status is never shown by colour alone: selection, focus, shared positions, unavailable spans, density bands, previous result and errors each have a shape, a pattern or text | Check each against the table in `design-system-mapping.md` | REQ NFR6 | Required | Not yet verified |
| AX-26 | Hover is optional: a brief preview may appear, and everything it shows is also available without hover | Use the viewer with no pointer | US AC7.4.5 | Required | Not yet verified |

## Contrast and Presentation (design aim)

| ID | Item | How to check | Source | Kind | Status |
|----|------|--------------|--------|------|--------|
| AX-27 | Text contrast suited to WCAG AA: at least 4.5:1 for text on the page background and the panel surface, in light and dark themes | Measure each text role (the values in `design-system-mapping.md` are the starting point) | REQ NFR6 | Design aim | Not yet verified |
| AX-28 | Graphic roles (ticks, the selected marker, the focus ring, borders) at least 3:1 against their background in both themes | Measure each graphic role | REQ NFR6 | Design aim | Not yet verified |
| AX-29 | The layout is usable at 1024 CSS pixels wide; below that the page scrolls sideways and the controls stay reachable | Resize the window | RM7 | Recommended | Not yet verified |
| AX-30 | Both themes follow the system setting with the same layout | Switch the system theme | RM6 | Recommended | Not yet verified |

## Recommended Spot Check

| ID | Item | How to check | Source | Kind | Status |
|----|------|--------------|--------|------|--------|
| AX-31 | A screen-reader pass on the reference MacBook (VoiceOver with Safari): the headings, landmarks, settings form, status messages and the inspector are read in a sensible order; how the canvas is exposed is a Functional Design decision | Read the page with the screen reader | NFR6 | Recommended | Not yet verified |

## Rows and Focus After Outcomes (required)

| ID | Item | How to check | Source | Kind | Status |
|----|------|--------------|--------|------|--------|
| AX-32 | Every row has a Remove button reachable with Tab and activated with Enter or Space, named for its division ("Remove 1/5 beat row"); the button is a real button in the label column, with a visible focus ring | Tab to each Remove button and read its name | RM11, US AC7.2.2 | Required | Not yet verified |
| AX-33 | Removing a row while a remaining row still reaches the selected position keeps the selection; the inspector's "Shared by" list drops the removed row; "Row 1/4 beat removed." is announced | Select frame 12,000, remove the 1/4 row | RM11 | Required | Not yet verified |
| AX-34 | Removing the only row that reaches the selected position clears the selection; the inspector reads "Nothing selected yet. The row for the selected tick was removed."; "Row 1/5 beat removed. Selection cleared." is announced | Select frame 4,800, remove the 1/5 row | RM11 | Required | Not yet verified |
| AX-35 | Focus after Remove: the next row's Remove button; if the last row was removed, the preceding row's; if no rows remain, the Add field. A focused tick in the removed row moves to the next row by the Up and Down rule | Remove a middle row, the last row and the only row | RM11 | Required | Not yet verified |
| AX-36 | A failed row change keeps the previous rows and the selection, announces the message, then the code, and leaves focus on the control that was used | Force a refusal (for example a very fine division) | RM9, RM11 | Required | Not yet verified |
| AX-37 | Add and Remove before the first grid only change the list of rows for the next Update grid and need no engine call | Add and remove rows on first open, then Update grid | RM11 | Required | Not yet verified |
| AX-38 | Focus after each outcome: stays on Update grid while pending, after success and after a failure; moves to the first invalid field after a validation failure; stays on Add after an added row | Run each outcome and note where focus is | RM11 | Required | Not yet verified |
| AX-39 | A recorded response that does not match the request is announced, recorded mode stays on, and the banner is visible in every state | Request settings with no recording | RM8, RM11 | Required (when recorded-response mode is built) | Not yet verified |

## Keyboard Navigation, Spans and the Unverified Status (U6, required)

Added 2026-12-03 (U6 / Bolt 6 Code Generation), with the approved U6 Functional Design. Each item names the headless-Chrome check in `measure/browser-checks.mjs` that drives it with real key events, where one exists; that check is not a person's pass: the **Status** column stays "Not yet verified" until a person runs the item with the browsers and screen readers named in the first section, and the results of the headless runs are in the Bolt 6 checkpoint evidence.

| ID | Item | How to check | Source | Kind | Status |
|----|------|--------------|--------|------|--------|
| AX-40 | **The two-span walkthrough** (AC7.2.3, by keyboard only): in 7/8 grouped 2+2+3 at 120 quarter-note BPM and 1,500 Hz, one bar, rows 2 to 6 and 1,000, press + until the 1/1000 row is shown as ticks and spans (about 164 frames visible), Down to the 1/1000 row, then Right, Right, Left, Left. The focus lands on group 1's span, group 2's span, the first tick of group 3, group 2's span, group 1's span; each landing is read once; the focus line for a span reads "Keyboard focus: bar 1, beat group 1. 1/1000 beat is unavailable in this beat group: one step is shorter than one frame (3/4 frames a step)."; Enter on a span selects nothing and says nothing. The walkthrough at the exact 225-frame view is a native test; the 164-frame view is a manual check, **unverified until a person runs it** | Follow the keys with focus on the timeline and read the focus line each time (headless check SP1 uses the shipped controls) | US AC7.2.3, RM3, RM11 | Required | Not yet verified |
| AX-41 | **The focus line on landing:** the inspector's focus line is read once when focus lands on a different stop (tick, span or status) and when Enter or a click changes whether the focused tick is selected; it is not read again for a window loading, a part of the timeline being evicted, a pan, a zoom, a pending move, a blocked move or entering the timeline by keyboard with the same stop stored | Move focus across a window boundary and watch (or listen to) the focus line (headless checks KB4, PM1) | US AC7.4.2, UF | Required | Not yet verified |
| AX-42 | **The unverified announcement:** select the tick at frame 12,000 and remove rows 1/2, 1/4 and 1/6 while a row that cannot be checked yet or at all is shown (1/2496, or 1/24000 at 48 kHz). The selection stays, nothing is drawn for it on the timeline, the inspector reads "Unverified selection: no shown row is known to reach this position." and the sentence for the reason ("Not checked yet: 1/2496 beat." or "Cannot be checked here: 1/24000 beat. One bar of such a row has too many ticks ..."), and **one** polite message is announced ("Selection kept. Not yet checked whether 1/2496 beat reaches the selected tick." or "Selection kept as unverified. Cannot be checked here: 1/24000 beat."); nothing says an answer is coming for the too-large row; a changed set of unchecked rows updates the lines without a second announcement | Follow the steps and read the inspector and the status line (headless check KB6 and the U5 stubs SE2, SE2b) | US AC7.5.1, FR7.9 | Required | Not yet verified |
| AX-43 | **A blocked move says why once:** on a row that is a density band, over the budget or whose bars failed to load, a Left or Right press announces "1/{d} beat row. ..." with the row's words once, and a second press says nothing; it is not announced when the focused status already carries the words or when "Ticks could not be loaded" has just been announced for the same bars; a press at the range end, and a move replaced by a newer one, say nothing | Press Right on each kind of row (headless checks KB5, IJ5, IJ6, IJ9) | RM3, FD N7 | Required | Not yet verified |
| AX-44 | **The hover preview is hidden from assistive technology:** hovering a tick or an unavailable span shows a small text beside the pointer that is not in the accessibility tree, is never announced, goes away on a key press, a wheel turn, a press and leaving the canvas, and changes neither focus nor selection; everything it says is also in the inspector (a selected tick) or the focus line and the row description (a span) | Hover each, then press a key; inspect the accessibility tree (headless check HV1 reads the element's `aria-hidden` and the removal; how a screen reader treats it is unverified) | US AC7.4.5, AX-26 | Required | Not yet verified |
| AX-45 | **A row with no tick in view:** the row offers one stop, its status, whose focus line reads "Keyboard focus: 1/{d} beat row. No tick of this row is in view. Press Left or Right to move along the row." (or the row's other words); the row's label description carries the same sentence; Left or Right leaves it for the nearest stop | Zoom in until a row has no tick in view, then Tab to the timeline and press Right (headless check SP2) | RM3, FD F1 | Required | Not yet verified |
| AX-46 | **Keys that must not be taken:** Ctrl, Meta (Command) and Alt combinations, and keys typed in a settings field or the Add field, change nothing on the timeline and keep their browser meaning (the browser's own zoom shortcuts work) | Press Ctrl+plus, Command+0 and Alt+Left with focus on the timeline; type + - 0 in the Tempo field (headless checks KB1, KB2) | US AC7.3.7, FD K1, K2 | Required | Not yet verified |

Still **unverified until run by a person**: how a screen reader reads or repeats the focus line, the unverified message, the blocked-move line and the alert (including their order and whether an identical polite text is read twice); VoiceOver and Safari; Firefox (module workers, AX-15, AX-27/28, AX-29 and the new keyboard checks above); the 164-frame two-span walkthrough by a person; normal non-headless windows; and a real WebAssembly trap outside headless Chrome and Node.

## Notes for Each Screen and State

The heading, landmark and keyboard entry point for each screen and state. The tab order is the same everywhere: the skip link, the settings fields and Update grid, the Timeline controls, the Remove buttons, the timeline, then the inspector. [WF] [RM11]

| Screen or state | Heading level | Landmark | Keyboard entry point and focus |
|-----------------|---------------|----------|--------------------------------|
| Screen 1: overview, and Screen 1b: bar 2 | h1 page; h2 for settings, timeline and inspector | header, Timeline controls region, main, inspector region | Skip link, then focus on the first visible tick of the first visible row |
| Screen 2: close-up, inset and Screen 2c: range edge | Same as Screen 1; the inset is an h3 "Single-frame zoom" | Same as Screen 1 | Skip link, then Left, Right, Up, Down, Enter and Shift+Left, Shift+Right, Home, End |
| Screen 2b: rows | Same as Screen 1 | Timeline controls region and the row labels in main | Tab to a Remove button; after removing, focus is on the next row's Remove button |
| Inspector variants | h2 "Selected tick" | inspector region | Last stop in the tab order; its text updates without moving focus |
| First open (empty) | h3 "No grid yet" under h2 "Timeline" | main | Skip link (the timeline has no ticks yet), or Tab to the first settings field and Update grid |
| Pending and failed | h3 "Previous result" under h2 "Timeline" | main; the status text is announced | Focus stays on Update grid |
| Validation error | h3 "Settings problem" in the header | header; the message is announced and linked to the field | Focus moves to the first invalid field |
| Engine error, nothing to show | h3 "Grid not computed" under h2 "Timeline" | main; the message is announced | Focus stays on Update grid |
| Dense overview | h2 "Timeline"; density bands are not headings | main | Focus lands on the first visible tick of the first visible row, or on its density band if ticks are hidden |
| Recorded response | The banner is a labelled line above the h2 "Timeline" | main | Same as a live grid; the banner is read before the timeline |
| Screen 4: irregular meter | h2 "Timeline"; each beat group is labelled in text | main | Arrow keys move along each row and can focus an unavailable span, whose explanation appears as text |

## Assumptions & Open Questions

- The exact pattern by which assistive technology reads the canvas (for example a grid with an active descendant, or a hidden mirror of the rows) is decided in Functional Design. The requirement, a full keyboard path plus the text readouts in the inspector, is fixed here. [REQ NFR6]
- The keys for keyboard panning are decided here (Shift+Left, Shift+Right, Home, End); the 4 CSS pixel density threshold is proposed and confirmed when the viewer is built. [RM2] [RM4]
- Still open for later stages, with the project owner: the bar-count limit N (Functional Design), integer-frame rounding and the wire format (contract design). [REQ]
- **Amended 2026-12-03 (U6 / Bolt 6 Code Generation):** AX-05, AX-09 and AX-21 are reworded for the built keys and stops, and AX-40 to AX-46 are new (the two-span walkthrough, the focus line on landing, the unverified announcement, the blocked-move line, the hover preview hidden from assistive technology, a row with no tick in view, and the keys that must not be taken). **Differences from the earlier text:** the canvas is exposed as one focusable group named "Timeline", described by the instruction text above it (the pattern the first bullet above left to Functional Design), with the focus line, the selected-tick lines and the row descriptions as the text alternatives; entering the timeline by keyboard with the same stop stored brings it into view but does not rewrite or announce the focus line. Every item stays "Not yet verified" by a person: the headless-Chrome checks named in the new items do not read what a screen reader says.
