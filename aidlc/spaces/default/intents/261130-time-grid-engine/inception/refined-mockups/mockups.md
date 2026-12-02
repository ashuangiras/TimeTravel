# Refined Mockups — TimeTravel Browser Viewer

Sources: the approved rough mockups (**WF** `../../ideation/rough-mockups/wireframes.md`, **UF** `../../ideation/rough-mockups/user-flow.md`), the approved requirements (**REQ** `../requirements-analysis/requirements.md`), the approved user stories (**US** `../user-stories/stories.md`), the team practices (**TP** `../practices-discovery/team-practices.md`) and the answered questions (**RM1–RM11**, `refined-mockups-questions.md`; RM11 records the owner's decisions after the first review). The same layout, shortcuts and wording are used in `interaction-spec.md`, `design-system-mapping.md`, `accessibility-checklist.md` and the static page `main-screen.html`, which can be opened in any browser to see real type, spacing, the focus marker, the selection marker and the Remove controls. [RM1]

These mockups are plain-text sketches. Tick positions are approximate on the character grid; the real viewer draws exact positions. Three decisions are still open and are not given values anywhere in them: the bar-count limit N (Functional Design), the rule and rounding for converting a between-frame position to an integer frame address (contract design), and the exact wire format (contract design). [REQ] [RM5]

## Glossary

The other documents in this folder point back to this glossary.

- **Tick:** a mark that shows a position on the grid.
- **Subdivision (division):** a split of a beat into equal parts, such as halves, thirds or fifths. "1/5 beat" is the first of five equal parts of a beat.
- **Row:** one line of the timeline that shows the ticks of one division. Each row has a label and a **Remove** control.
- **Beat group (group):** one beat of the bar, the unit that is subdivided. In 4/4 every group is one beat long; in 7/8 grouped 2+2+3 the three groups have different lengths.
- **Origin:** where timeline time and frame numbering start (bar 1, beat 1, time 0, frame 0).
- **Sample frame (frame):** one numbered position on the sample clock.
- **Wire format:** how grid requests and results are encoded when they are sent between the engine and a caller.
- **WebAssembly:** lets the browser run the Rust engine.
- **Inspector:** the text panel that describes the selected tick.
- **Guide line:** the vertical line through every row at the selected position.
- **Density band:** a visual indicator that stands in for ticks too close together to draw, with a prompt to zoom in.
- **BPM (beats per minute):** the tempo, counted in the note value the tempo field names (quarter note by default).
- **CSS pixel:** the pixel unit web pages are laid out in; it does not change with screen sharpness, so sizes and thresholds are the same on every screen.
- **Canvas:** the drawing area the browser uses for the timeline. A screen reader cannot read what is drawn on it, so everything the canvas shows is also available as text (the inspector and the status messages).
- **Live region:** a part of the page that a screen reader reads out automatically whenever its text changes, without the user moving to it. Status and error messages use one.
- **Screen reader:** software that reads a page aloud for people who cannot see it.
- **Tab stop:** a place on the page that the Tab key can move focus to. The whole timeline is one tab stop; the arrow keys move around inside it.
- **Keyboard trap:** a place where keyboard focus gets stuck. The viewer has none: Tab always leaves the timeline.
- **Landmark:** a named region of the page (such as the header, the main area or a labelled panel) that a screen reader can jump to.
- **Heading level:** the rank of a heading (h1 is the page title, h2 a section, h3 a part of a section); screen readers use it to show the page outline.
- **WCAG AA:** a published level of web accessibility guidance. Here text contrast aims at it as a design aim; it is not a pass or fail check and there is no formal conformance target. [REQ NFR6]

## Stories on the Screens

| Story | What it shows | Where in these mockups |
|-------|---------------|------------------------|
| US7.1 Choose settings and a range and see the grid | Settings bar, pre-filled values, empty timeline, Update grid, Start bar 2 and Bars to show 1 by keyboard | Screen 1, Screen 1b, Screen 3 (first open, validation error) |
| US7.2 See aligned subdivision rows and adjust them | Rows 1/2 to 1/6, add a row, Remove control on every row, unavailable spans | Screens 1, 2b and 4 |
| US7.3 Pan and zoom from overview to single frames | Overview, close-up, single-frame inset, keyboard pan to a range edge, density bands | Screens 1, 2, 2c and 3 |
| US7.4 Inspect a tick | Focus versus selection, inspector, frames 4,000 and 4,800 | Screen 2, Inspector variants |
| US7.5 Keep my place through updates, failures and errors | First open, pending, failed, validation error, engine error, kept selection, row changes | Screens 2b and 3 |
| US6.3 Develop the viewer against recorded grid responses (should have) | The recorded-response banner, the source line, an unmatched request | Screen 3 (recorded response) |

## Layout and Measurements

One screen with four regions, top to bottom, the same for light and dark themes (the theme-switch control is left for later design). Sizes are in CSS pixels. [WF] [RM6] [RM7]

| Region | Content | Size |
|--------|---------|------|
| Settings bar (header) | "Skip to timeline" link first, page title, then tempo, note value, meter, grouping, sample rate, Start bar, Bars to show and Update grid | Two rows of controls, 44 high each, 12 apart |
| Timeline controls | A region named "Timeline controls": Zoom in, Zoom out, Fit range, and a field with an Add button for a new row | One row, 44 high |
| Timeline (main) | Pinned ruler of bars and beats; aligned subdivision rows, each with its label and a Remove control; a horizontal scrollbar; the status area for previous-result and error text | Ruler 56 high, each row 36 high, label column 150 wide (label and Remove control), scrollbar 16 high |
| Inspector | Compact text panel under the timeline: the selected tick, the keyboard focus text, and the source line when a recorded response is shown | Fixed 132 high, so selecting a tick never resizes the timeline |

- **Remove control:** every row label carries a **Remove** button whose accessible name says which row it removes, such as "Remove 1/5 beat row". It is 28 high inside the 36-high row (the row's own height, so rows do not grow) and reachable with the Tab key. Before the first grid, the rows to be used for the next Update grid are listed with the same Remove controls. [RM11]
- **Supported width:** desktop and laptop windows 1024 CSS pixels wide and up. Below that, the page keeps its layout and scrolls sideways at page level, so the controls stay reachable. There is no tablet or small-screen design in the first version. [RM7] [WF]
- **Type:** the system font stack for text; a monospaced font for frame numbers, exact positions and the focus text. Body 14, labels 13, inspector values 14 monospaced, headings 20 (h1), 16 (h2) and 14 bold (h3).
- **Tick marks:** 2 wide and 14 high in a row. The **selected tick** is taller: 3 wide and the full row height, with a circled X and a guide line through every row. The **focused tick** has a dashed bracket around it. A tick that is both shows as [X]. In the plain-text sketches the selected tick is an X on the row. [WF] [REQ FR7.7] [RM11]

## Focus and Selection

Two different things are shown on the timeline. A **selected tick** is the one the inspector describes: a taller tick with a circled X (X in the sketches) and a guide line through every row. A **focused tick** is where the keyboard cursor is, marked with a dashed bracket ([|] in the sketches); focus moves with the arrow keys and does not change the inspector until Enter selects a tick. When one tick is both, it shows as [X]. Hover is optional: it adds a brief position preview for mouse users, and nothing in the keyboard path depends on it. [WF] [REQ FR7.7]

| Marker | Meaning | Shape cue | Text cue |
|--------|---------|-----------|----------|
| X | Selected tick | A taller tick with a circled X, and a guide line through every row | The inspector says "Selected tick" and names it |
| [\|] | Focused tick (keyboard only) | A dashed bracket around the tick | The inspector shows "Keyboard focus: ..." as text |
| [\|] on a span | Focused unavailable span | A dashed bracket around the hatched area | The focus line reads "Keyboard focus: bar 1, beat group 1. 1/30,000 beat is unavailable in this beat group: one step is shorter than one frame (4/5 frames a step)." |
| [\|] on a label | Focused row status (the row shows no tick or span in view) | A dashed bracket around the row's label cell; nothing is drawn on the canvas for the status text | The focus line reads "Keyboard focus: 1/3 beat row. " followed by the row's text, and the row's label description says the same |
| [X] | Both focused and selected | The circled X inside the bracket | Both lines of the inspector say it |
| X on several rows | A position shared by several rows | An X on each sharing row, linked by the guide line | The inspector lists every sharing division |
| /// | An unavailable span | A diagonal hatch | An explanation reachable by keyboard and pointer |
| ### | A density band | A dense fill with a text prompt | "zoom in to see ticks" |
| [>Remove<] | A Remove control that has keyboard focus | A visible focus ring around the button | The control's name, such as "Remove 1/5 beat row" |

Colour is never the only cue: every state above also has a shape, a pattern or text. [REQ NFR6] [RM6]

## Keyboard Summary

The same keys everywhere; the shortcuts work only while focus is on the timeline, so typing in the settings fields is never affected. [WF] [UF] [RM2] [RM3]

| Key (focus on the timeline) | What it does |
|-----------------------------|--------------|
| Tab, then Enter on "Skip to timeline" | The skip link is the first stop; Enter puts focus on the timeline: a stored stop is kept (brought into view if off screen), otherwise the first visible tick of the first row that has one, else the first visible unavailable span, else the first row's status |
| + / − (also = and the keypad + and −) | Zoom in / out, anchored on the focused stop (a tick's time, a span's midpoint, or the view centre for a status or when nothing is focused) |
| 0 (also the keypad 0) | Fit the range; focus and selection are kept |
| Left, Right | Move focus to the previous or next stop along the row (ticks and unavailable spans, in order), bringing it into view; into a bar not loaded yet, a pending move completes when the bar arrives |
| Up, Down | Move focus to the neighbouring row: to the tick at the same exact position if the new row has one in view, otherwise its first visible tick, otherwise its first visible span; if the row shows none, to the row's status stop so the reason can be read. Never moves the view |
| Enter | Select the focused tick; on a span or a status it does nothing; the selection stays until Enter is pressed on another tick |
| Shift+Left, Shift+Right | Pan by a quarter of the visible width; the focused and selected ticks and the inspector are kept |
| Home, End | Move the view to the start or the end edge of the selected range; further panning in that direction stops there |

The Remove buttons and the Add field are ordinary controls in the Tab order, after "Timeline controls" and before the timeline (see `interaction-spec.md`). Pointer zoom anchors on the pointer; keyboard zoom anchors on the focused stop. A key pressed with Ctrl, Meta or Alt held is not handled, so the browser's own zoom shortcuts keep working. [UF] [RM2] [amended 2026-12-03, U6 / Bolt 6]

## Screen 1: Overview with Aligned Rows

The same selected bars are used here and in Screen 2: Start bar 1, Bars to show 2, 120 quarter-note BPM, 4/4, 48 kHz. The 1/6-beat tick at frame 4,000 is selected, as it is at the start of Screen 2. The "Close-up covers" line marks the part of the range that Screen 2 shows, the first beat, and the 1/6 and 1/5 ticks at frames 4,000 and 4,800 are the first ticks of that beat on their rows. Keyboard focus is on a different tick, the first 1/3-beat tick of beat 2, and the inspector still describes the selected tick. Every row label has a Remove control. [WF] [REQ FR7.3] [RM11]

```
+----------------------------------------------------------------------------------------------+
| [Skip to timeline]   TimeTravel                                                              |
| -------------------------------------------------------------------------------------------- |
| Tempo [120] BPM counts [quarter v]   Meter [4/4 v]   Grouping [1+1+1+1 v]                    |
| Sample rate [48000 v] Hz   Start bar [1]   Bars to show [2]   [Update grid]                  |
| -------------------------------------------------------------------------------------------- |
| Timeline controls: [Zoom in +] [Zoom out -] [Fit range 0]   Add row 1/[7] [Add]              |
| -------------------------------------------------------------------------------------------- |
| Timeline (bars 1 and 2, whole range in view)                                                 |
| Bar                 Bar 1                           Bar 2                                    |
| Beat                1       2       3       4       1       2       3       4                |
| (beats)             |.......|.......|.......|.......|.......|.......|.......|.......         |
| 1/2 beat [Remove]   .:..|.......|.......|.......|.......|.......|.......|.......|...         |
| 1/3 beat [Remove]   .:.|.|....[|]|.....|.|.....|.|.....|.|.....|.|.....|.|.....|.|..         |
| 1/4 beat [Remove]   .:|.|.|...|.|.|...|.|.|...|.|.|...|.|.|...|.|.|...|.|.|...|.|.|.         |
| 1/5 beat [Remove]   .:||.||...||.||...||.||...||.||...||.||...||.||...||.||...||.||.         |
| 1/6 beat [Remove]   .X.|||.|.|.|||.|.|.|||.|.|.|||.|.|.|||.|.|.|||.|.|.|||.|.|.|||.|         |
| Close-up covers     [=======]                                                                |
| Scrollbar          [###########--------------------------------------------]                 |
| Legend: X selected tick (taller)  : guide line  [|] focused tick  [X] both                   |
| -------------------------------------------------------------------------------------------- |
| Selected tick (kept while panning and zooming)                                               |
| Bar 1, beat 1, 1/6 of a beat      Exact position: 1/6 beat from the origin                   |
| Elapsed from origin: 1/12 s (0.0833 s)       Frame 4,000                                     |
| Shared by: 1/6 beat only                                                                     |
| Keyboard focus: 1/3 beat tick, beat 2 (Enter selects it)                                     |
+----------------------------------------------------------------------------------------------+
```

- Click, or Enter on a focused tick, selects it and updates the inspector; panning and zooming keep the selection. [REQ FR7.7] [REQ FR7.9]
- Whole beats are on the ruler. Rows start with 1/2, 1/3, 1/4, 1/5 and 1/6 of a beat. The user adds a row through the field and Add button in Timeline controls, and removes one with the Remove control on its label; a value that is not a whole number (for example 1.5 or -1) is refused with a plain-language message and the rows do not change. Screen 2b shows what happens to the selection and keyboard focus. [REQ FR7.3] [US AC7.2.2] [RM11]
- The 1/2 tick at frame 12,000 sits at the same horizontal position on every row that reaches it (1/2, 1/4 and 1/6); Inspector variants shows that shared position. [US AC7.2.1]

## Screen 1b: Choosing a Range by Keyboard (bar 2)

With the keyboard only, type Start bar 2 and Bars to show 1 and press Enter on Update grid. The ruler then shows bar 2: frames 96,000 through 191,999, with the range ending at frame 192,000. Nothing is selected, because a successful update with a changed range clears the selection. [US AC7.1.3] [REQ FR7.9]

```
+----------------------------------------------------------------------------------------------+
| Keyboard only: type Start bar 2 and Bars to show 1, then press Enter on Update grid          |
| -------------------------------------------------------------------------------------------- |
| Tempo [120] BPM counts [quarter v]   Meter [4/4 v]   Grouping [1+1+1+1 v]                    |
| Sample rate [48000 v] Hz   Start bar [2]   Bars to show [1]   [Update grid]                  |
| -------------------------------------------------------------------------------------------- |
| Timeline (bar 2 only, whole range in view)                                                   |
| Bar                 Bar 2                                                                    |
| Beat                1               2               3               4               end      |
| Frame               96,000          120,000         144,000         168,000         192,000  |
| 1/2 beat [Remove]   |.......|.......|.......|.......|.......|.......|.......|.......|        |
| 1/3 beat [Remove]   |....|.....|....|....|.....|....|....|.....|....|....|.....|....|        |
| 1/4 beat [Remove]   |...|...|...|...|...|...|...|...|...|...|...|...|...|...|...|...|        |
| 1/5 beat [Remove]   |..|..|...|..|..|..|..|...|..|..|..|..|...|..|..|..|..|...|..|..|        |
| 1/6 beat [Remove]   |..|.|..|..|.|..|..|.|..|..|.|..|..|.|..|..|.|..|..|.|..|..|.|..|        |
| Scrollbar          [###########--------------------------------------------]                 |
| -------------------------------------------------------------------------------------------- |
| Selected tick                                                                                |
| Nothing selected yet. Select a tick on the timeline, or move focus to the timeline and       |
|   press Enter.                                                                               |
| Range: bar 2, frames 96,000 through 191,999 (the range ends at 192,000)                      |
+----------------------------------------------------------------------------------------------+
```

## Screen 2: Close-up of the First Beat

Same bars as the overview (Start bar 1, Bars to show 2), zoomed to the first beat: frames 0 to 24,000 at 120 quarter-note BPM, 4/4 and 48 kHz. The close-up starts with the same selected tick as the overview, the 1/6-beat tick at frame 4,000. At this zoom both the 1/6-beat tick (frame 4,000) and the 1/5-beat tick (frame 4,800) can be selected on their own; any zoom level where both are selectable satisfies the check. Each step has its own readout inside it, directly under its view. [WF] [REQ FR7 acceptance] [US AC7.4.1] [RM11]

**Step A.** The close-up opens with the 1/6-beat tick selected and focused, shown as [X]. The inspector reports frame 4,000.

```
+----------------------------------------------------------------------------------------------+
| Same bars as the overview: Start bar 1, Bars to show 2   [Fit range]                         |
| Zoomed to the first beat (frames 0 to 24,000)                                                |
| -------------------------------------------------------------------------------------------- |
| Beat                Beat 1                                                          Beat 2   |
| Frame               0                               12,000                          24,000   |
| 1/2 beat [Remove]   |..........:....................|...............................|        |
| 1/3 beat [Remove]   |..........:.........|.....................|....................|        |
| 1/4 beat [Remove]   |..........:....|...............|...............|...............|        |
| 1/5 beat [Remove]   |..........:.|............|...........|............|............|        |
| 1/6 beat [Remove]   |.........[X]........|..........|..........|.........|..........|        |
| Legend: X selected tick (taller)  : guide line  [|] focused tick  [X] both                   |
| -------------------------------------------------------------------------------------------- |
| Selected tick: 1/6 beat       Frame 4,000      Elapsed 1/12 s (0.0833 s)                     |
| Keyboard focus: the selected 1/6 beat tick, frame 4,000 (shown as [X])                       |
+----------------------------------------------------------------------------------------------+
```

**Step B.** Up from the selected 1/6 tick moves focus to frame 0, the first visible tick of the 1/5 row (it has no tick at frame 4,000, so the rule lands on the row's first visible tick; the focus text reads "1/5 beat tick, frame 0"). Right moves focus to the 1/5-beat tick at frame 4,800 ([|]). Focus has moved but selection has not, so the inspector still describes the 1/6 tick.

```
+----------------------------------------------------------------------------------------------+
| Same bars as the overview: Start bar 1, Bars to show 2   [Fit range]                         |
| Zoomed to the first beat (frames 0 to 24,000)                                                |
| -------------------------------------------------------------------------------------------- |
| Beat                Beat 1                                                          Beat 2   |
| Frame               0                               12,000                          24,000   |
| 1/2 beat [Remove]   |..........:....................|...............................|        |
| 1/3 beat [Remove]   |..........:.........|.....................|....................|        |
| 1/4 beat [Remove]   |..........:....|...............|...............|...............|        |
| 1/5 beat [Remove]   |..........:[|]...........|...........|............|............|        |
| 1/6 beat [Remove]   |..........X.........|..........|..........|.........|..........|        |
| Legend: X selected tick (taller)  : guide line  [|] focused tick  [X] both                   |
| -------------------------------------------------------------------------------------------- |
| Selected tick: 1/6 beat       Frame 4,000      Elapsed 1/12 s (0.0833 s)                     |
| Keyboard focus: 1/5 beat tick, frame 4,800 (press Enter to select it)                        |
+----------------------------------------------------------------------------------------------+
```

**Step C.** Enter selects the focused 1/5-beat tick. It now shows as [X] (focused and selected), the guide line moves to it, and the inspector reports frame 4,800.

```
+----------------------------------------------------------------------------------------------+
| Same bars as the overview: Start bar 1, Bars to show 2   [Fit range]                         |
| Zoomed to the first beat (frames 0 to 24,000)                                                |
| -------------------------------------------------------------------------------------------- |
| Beat                Beat 1                                                          Beat 2   |
| Frame               0                               12,000                          24,000   |
| 1/2 beat [Remove]   |............:..................|...............................|        |
| 1/3 beat [Remove]   |............:.......|.....................|....................|        |
| 1/4 beat [Remove]   |............:..|...............|...............|...............|        |
| 1/5 beat [Remove]   |...........[X]...........|...........|............|............|        |
| 1/6 beat [Remove]   |..........|.:.......|..........|..........|.........|..........|        |
| Legend: X selected tick (taller)  : guide line  [|] focused tick  [X] both                   |
| -------------------------------------------------------------------------------------------- |
| Selected tick: 1/5 beat       Frame 4,800      Elapsed 0.1 s                                 |
| Keyboard focus: the selected 1/5 beat tick, frame 4,800 (shown as [X])                       |
+----------------------------------------------------------------------------------------------+
```

**The keyboard path, step by step.** Focus text and inspector after each key; the two checkpoints are the frame labels 4,000 and 4,800. [REQ NFR6] [US AC7.4.2]

| Key | Focus text | Inspector (selected tick) |
|-----|------------|---------------------------|
| (start) | The selected 1/6 beat tick, frame 4,000, shown as [X] | Frame 4,000 |
| Up | 1/5 beat tick, frame 0 | Frame 4,000 (focus is not selection) |
| Right | 1/5 beat tick, frame 4,800 | Frame 4,000 |
| Enter | The selected 1/5 beat tick, frame 4,800, shown as [X] | Frame 4,800 |

**The two readouts side by side.** The inspector reports each tick independently; the readouts differ only in their position. [REQ NFR6] [US AC7.4.1]

| Readout | 1/6-beat tick (Steps A and B) | 1/5-beat tick (Step C) |
|---------|-------------------------------|------------------------|
| Frame | **4,000** | **4,800** |
| Exact position | 1/6 beat from the origin | 1/5 beat from the origin |
| Elapsed from origin | 1/12 s (0.0833 s) | 0.1 s |
| On a frame? | Exactly on frame 4,000 | Exactly on frame 4,800 |
| Shared by | 1/6 beat only | 1/5 beat only |
| Distance between the two | 800 frames (about 16.67 ms) | |

Inset: single-frame zoom around the 1/6-beat tick, showing the adjacent frames 3,999, 4,000 and 4,001. [WF] [US AC7.3.6]

```
+----------------------------------------------------------------------------------------------+
| Single-frame zoom around frame 4,000 (each frame is one sample)                              |
| Frame     3,999           4,000           4,001                                              |
| Samples   |               |               |                                                  |
| 1/6 beat                  X                                                                  |
| The 1/6 beat tick sits exactly on frame 4,000; 3,999 and 4,001 are its neighbours.           |
| Arrow keys step along the 1/6 row, Enter selects.                                            |
+----------------------------------------------------------------------------------------------+
```

## Screen 2c: Panning up to the Range Edge

Zoomed in on the last beat of the two-bar range, End (or repeated Shift+Right) leaves the view at the end of the range, frame 192,000. Pressing the key again leaves the view unchanged. The selected tick (frame 4,000) is out of view but still selected, and the inspector still describes it; focus stays in the timeline. Home and Shift+Left work the same way at the start edge, frame 0. [US AC7.3.4] [US AC7.3.5] [RM2]

```
+----------------------------------------------------------------------------------------------+
| After End (or repeated Shift+Right): the view is at the end of the range                     |
| Zoomed in on the last beat of bar 2 (frames 168,000 to 192,000)                              |
| -------------------------------------------------------------------------------------------- |
| Beat                Bar 2, beat 4                                                   end      |
| Frame               168,000                         180,000                         192,000  |
| 1/2 beat [Remove]   |...............................|...............................|        |
| 1/3 beat [Remove]   |....................|.....................|....................|        |
| 1/4 beat [Remove]   |...............|...............|...............|...............|        |
| 1/5 beat [Remove]   |............|............|...........|............|............|        |
| 1/6 beat [Remove]   |..........|.........|..........|..........|.........|..........|        |
|                                                                           range end ^        |
| Further panning to the right leaves the view unchanged.                                      |
| -------------------------------------------------------------------------------------------- |
| Selected tick (out of view, kept): 1/6 beat, bar 1 beat 1, Frame 4,000                       |
| Keyboard focus: still in the timeline (Shift+Left pans back toward earlier time)             |
+----------------------------------------------------------------------------------------------+
```

## Screen 2b: Adding and Removing Rows

Every row label has a **Remove** control, named for its division ("Remove 1/5 beat row"). Add and Remove are applied to the displayed grid directly, using the timeline settings that were last applied (changes in the settings fields wait for Update grid). Before the first grid, they only change the list of rows for the next Update grid (see First open in Screen 3). The outcomes: [RM11]

| Situation | Selection | Keyboard focus | Announced as text |
|-----------|-----------|----------------|-------------------|
| A row is removed and a remaining row still reaches the selected position | Kept; the inspector's "Shared by" list drops the removed row | Moves to the Remove control of the next row (the row that took its place) | "Row 1/4 beat removed." |
| A row is removed and no remaining row reaches the selected position | Cleared; the inspector says so | Moves to the Remove control of the next row | "Row 1/5 beat removed. Selection cleared." |
| A row is removed, no remaining row reaches the selected position, but the engine could not check some remaining rows (too large to ask for on their own, not yet answered, or a failed check) | Kept and marked unverified; the inspector names the rows that could not be checked (wording under Inspector Variants, decided 2026-12-03, U6); decided again when their membership is known, and never cleared by a fetch, an eviction or a failed check alone | Moves to the Remove control of the next row | "Row 1/5 beat removed." |
| The removed row was the last one in the list | Kept or cleared by the same rule | Moves to the Remove control of the preceding row | As above |
| The removed row was the only row | Cleared | Moves to the Add field | "Row 1/2 beat removed. Selection cleared. No rows are shown." |
| The timeline's focused tick was in the removed row | As above | The focused tick moves to the next row by the Up/Down rule (the tick at the same exact position, else the first visible tick), then the preceding row, then the Add field | As above |
| A row is added | Kept | Stays on the Add field | "Row 1/7 beat added." |
| The row change fails (engine refusal or error) | Kept | Stays on the control that was used | "Row change failed. The previous rows are still shown." then Problem and Code |

**Removing a row that is not the selected position's only row.** The selected position is frame 12,000, reached by the 1/2, 1/4 and 1/6 rows. After Remove 1/4 beat row, the 1/2 and 1/6 rows still reach it, so it stays selected and the inspector lists the two remaining rows. Focus moves to the Remove control of the next row, the 1/5 row, which took the removed row's place. [RM11]

```
+----------------------------------------------------------------------------------------------+
| After Remove 1/4 beat row (the selected position is frame 12,000)                            |
| -------------------------------------------------------------------------------------------- |
| Beat                Beat 1                                                          Beat 2   |
| Frame               0                               12,000                          24,000   |
| 1/2 beat [Remove]   |...............................X...............................|        |
| 1/3 beat [Remove]   |....................|..........:..........|....................|        |
| 1/5 beat [>Remove<] |............|............|.....:.....|............|............|        |
| 1/6 beat [Remove]   |..........|.........|..........X..........|.........|..........|        |
| Legend: [>Remove<] = the Remove control that has keyboard focus                              |
| -------------------------------------------------------------------------------------------- |
| Selected tick (kept: the 1/2 and 1/6 rows still reach it)                                    |
| Bar 1, beat 1, 1/2 of a beat    Frame 12,000    Shared by: 1/2 beat, 1/6 beat (3/6)          |
| Keyboard focus: Remove 1/5 beat row (the next row took the removed row's place)              |
| Announced as text: Row 1/4 beat removed.                                                     |
+----------------------------------------------------------------------------------------------+
```

**Removing the only row that reaches the selected position.** The selected position is frame 4,800, reached only by the 1/5 row. After Remove 1/5 beat row, no remaining row reaches it, so the selection is cleared (every remaining row is known not to reach it; if some remaining row could not be checked, the selection would instead be kept and marked unverified, as in the table above), the guide line goes, and the inspector says why. Focus moves to the Remove control of the next row, the 1/6 row. [RM11]

```
+----------------------------------------------------------------------------------------------+
| After Remove 1/5 beat row (the selected position was frame 4,800, shared by no other row)    |
| -------------------------------------------------------------------------------------------- |
| Beat                Beat 1                                                          Beat 2   |
| Frame               0                               12,000                          24,000   |
| 1/2 beat [Remove]   |...............................|...............................|        |
| 1/3 beat [Remove]   |....................|.....................|....................|        |
| 1/4 beat [Remove]   |...............|...............|...............|...............|        |
| 1/6 beat [>Remove<] |..........|.........|..........|..........|.........|..........|        |
| Legend: [>Remove<] = the Remove control that has keyboard focus                              |
| -------------------------------------------------------------------------------------------- |
| Selected tick                                                                                |
| Nothing selected yet. The row for the selected tick was removed.                             |
| Keyboard focus: Remove 1/6 beat row (the next row took the removed row's place)              |
| Announced as text: Row 1/5 beat removed. Selection cleared.                                  |
+----------------------------------------------------------------------------------------------+
```

**A row change that fails.** The previous rows and the selection stay, and the agreed message is shown first, then the stable code, both as text. [RM9] [RM11]

```
+----------------------------------------------------------------------------------------------+
| Row change failed (for example Add row 1/7): the previous rows and the selection stay        |
| -------------------------------------------------------------------------------------------- |
| Beat                Beat 1                                                          Beat 2   |
| Frame               0                               12,000                          24,000   |
| 1/2 beat [Remove]   |..........:....................|...............................|        |
| 1/3 beat [Remove]   |..........:.........|.....................|....................|        |
| 1/4 beat [Remove]   |..........:....|...............|...............|...............|        |
| 1/5 beat [Remove]   |..........:.|............|...........|............|............|        |
| 1/6 beat [Remove]   |..........X.........|..........|..........|.........|..........|        |
| -------------------------------------------------------------------------------------------- |
| ! Row change failed. The previous rows are still shown.                                      |
|   Problem: <plain-language message from the engine>                                          |
|   Code: <stable error code>                                                                  |
| Selected tick (kept): 1/6 beat, Frame 4,000                                                  |
| Keyboard focus: stays on the Add row field                                                   |
+----------------------------------------------------------------------------------------------+
```

## Inspector Variants

A position shared by several rows lists every sharing division; a position between two frames shows the two frames it lies between, with no rounded frame, because the integer-frame rule is still open for contract design. [WF] [REQ FR7.8] [US AC7.4.3] [US AC7.4.4]

```
+----------------------------------------------------------------------------------------------+
| Selected tick - shared by several rows (frame 12,000)                                        |
| Bar 1, beat 1, 1/2 of a beat     Exact position: 1/2 beat from the origin                    |
| Elapsed from origin: 0.25 s      Frame 12,000                                                |
| Shared by: 1/2 beat, 1/4 beat (2/4), 1/6 beat (3/6)   (X on each of those rows)              |
+----------------------------------------------------------------------------------------------+
```

```
+----------------------------------------------------------------------------------------------+
| Selected tick - a position between two frames (division 1/7 added by the user)               |
| Bar 1, beat 1, 1/7 of a beat     Exact position: 1/7 beat from the origin                    |
| Elapsed from origin: 1/14 s      Between frames 3,428 and 3,429                              |
| Shared by: 1/7 beat only   (no rounded frame shown; the rule is still open)                  |
+----------------------------------------------------------------------------------------------+
```

When a recorded response is shown, the inspector adds one source line: "Source: recorded response <name>" (see Screen 3). [RM8]

**The focus line for each kind of stop, and the unverified status** (added 2026-12-03, U6 / Bolt 6). The focus line is the last line of the panel and the one polite live region in it; it is written only when focus lands on a different stop or the selected state of the focused tick changes. [US AC7.4.2] [US AC7.5.3]

```
+----------------------------------------------------------------------------------------------+
| Selected tick - retained as unverified (frame 12,000; rows 1/2, 1/4 and 1/6 were removed)    |
| Bar 1, beat 1, 1/2 of a beat     Exact position: 12,000 frames from the origin               |
| Elapsed from origin: 0.25 s      Frame 12,000                                                |
| Unverified selection: no shown row is known to reach this position.                          |
| Not checked yet: 1/2496 beat.                                                                |
| Keyboard focus: 1/3 beat tick, frame 8,000 (press Enter to select it)                        |
+----------------------------------------------------------------------------------------------+
```

The same state with a row that is too large to ask for on its own reads "Cannot be checked here: 1/24000 beat. One bar of such a row has too many ticks for the viewer to ask the engine about it on its own (the viewer's limit is 10,000 positions in one request)." and a check that failed reads "The check failed for: 1/2496 beat." Nothing on the timeline marks an unverified selection, and the "Shared by" line is empty because no shown row is known to reach the position. The one polite message when the state begins is "Selection kept. Not yet checked whether 1/2496 beat reaches the selected tick." for a row not checked yet, or "Selection kept as unverified. Cannot be checked here: 1/24000 beat." for a row too large to ask. When the selected tick's data is not loaded, the panel shows only the unverified lines.

```
+----------------------------------------------------------------------------------------------+
| Keyboard focus on an unavailable span (7/8 grouped 2+2+3, 1/1000 row, group 2)               |
| Keyboard focus: bar 1, beat group 2. 1/1000 beat is unavailable in this beat group: one      |
| step is shorter than one frame (3/4 frames a step).                                          |
+----------------------------------------------------------------------------------------------+
| Keyboard focus on a row's status (a loaded row with no tick in view)                         |
| Keyboard focus: 1/3 beat row. No tick of this row is in view. Press Left or Right to move   |
| along the row.                                                                               |
+----------------------------------------------------------------------------------------------+
| Keyboard focus on a row's status (a density band)                                            |
| Keyboard focus: 1/1000 beat row. zoom in to see ticks                                        |
+----------------------------------------------------------------------------------------------+
| Nothing focused                                                                              |
| Keyboard focus: none                                                                         |
+----------------------------------------------------------------------------------------------+
```

The hover preview for a tick reads "1/5 beat tick: Bar 1, beat 1, 1/5 of a beat, frame 4,800", and for a span "Bar 1, beat group 2. 1/1000 beat is unavailable in this beat group: one step is shorter than one frame (3/4 frames a step)."; it appears beside the pointer (14 pixels away, at most 340 pixels wide), is hidden from assistive technology and is never announced.

## Screen 3: States

Every state keeps the skip link first and announces loading and error messages as text. The selection is kept while panning, zooming, pending updates and failed updates, and is cleared only when changed timeline settings or a changed range are applied successfully (or, after a row removal, when the engine's own membership says no remaining row reaches it; see Screen 2b), after which the inspector says "nothing selected yet". Where focus goes after each outcome is in the table at the end of this screen. [REQ FR7.9] [US AC7.5.1 to AC7.5.7] [RM11]

**First open (empty).** The settings hold the pre-filled values and the timeline is empty until Update grid is chosen. The rows for the next grid are listed with their Remove controls, and Add and Remove change that list. [REQ FR7.1] [US AC7.5.5] [RM11]

```
+----------------------------------------------------------------------------------------------+
| [Skip to timeline]   TimeTravel                                                              |
| -------------------------------------------------------------------------------------------- |
| Tempo [120] BPM counts [quarter v]   Meter [4/4 v]   Grouping [1+1+1+1 v]                    |
| Sample rate [48000 v] Hz   Start bar [1]   Bars to show [2]   [Update grid]                  |
| -------------------------------------------------------------------------------------------- |
| Timeline controls: [Zoom in +] [Zoom out -] [Fit range 0]   Add row 1/[7] [Add]              |
| Rows for the next grid (Add and Remove change these rows until Update grid):                 |
|   1/2 [Remove]  1/3 [Remove]  1/4 [Remove]  1/5 [Remove]  1/6 [Remove]                       |
| -------------------------------------------------------------------------------------------- |
| Timeline                                                                                     |
|   No grid yet                                                                                |
|   The settings above are pre-filled. Choose [Update grid] to see the grid.                   |
| -------------------------------------------------------------------------------------------- |
| Selected tick                                                                                |
| Nothing selected yet. Select a tick on the timeline, or move focus to the timeline and       |
|   press Enter.                                                                               |
+----------------------------------------------------------------------------------------------+
```

**Update pending.** The last valid grid stays visible inside a solid border, labelled "Previous result" in full-strength text, with the grid itself drawn at 75% strength; the selection is kept. When there is no earlier grid, the timeline stays empty and the message alone is announced. [US AC7.5.1] [US AC7.5.6] [RM11]

```
+----------------------------------------------------------------------------------------------+
| [Skip to timeline]   TimeTravel                                                              |
| -------------------------------------------------------------------------------------------- |
| Tempo [120] BPM counts [quarter v]   Meter [4/4 v]   Grouping [1+1+1+1 v]                    |
| Sample rate [48000 v] Hz   Start bar [1]   Bars to show [2]   [Updating ...]                 |
| -------------------------------------------------------------------------------------------- |
| Timeline                                                                                     |
|   PREVIOUS RESULT (bars 1 and 2, 120 BPM, 4/4, 48 kHz) - updating                            |
|   +--------------------------------------------------------------------------------------+   |
|   | the previous grid, drawn at 75% strength inside a solid border                       |   |
|   | Bar                 Bar 1                           Bar 2                            |   |
|   | 1/6 beat            .|.|X|.|.|.|||.|.|.|||.|.|.|||.|.|.|||.|.|.|||.|.|.|||.|.|.|||.| |   |
|   +--------------------------------------------------------------------------------------+   |
|   Announced as text: Updating grid. The previous result stays shown.                         |
| -------------------------------------------------------------------------------------------- |
| Selected tick (kept until the update succeeds)                                               |
| Bar 1, beat 1, 1/6 of a beat    Frame 4,000                                                  |
+----------------------------------------------------------------------------------------------+
```

**Update failed.** The previous grid stays visible with the same label and border, the selection is kept, and the engine's plain-language message is shown first, then its stable error code, both announced as text. [US AC7.5.1] [RM9]

```
+----------------------------------------------------------------------------------------------+
| [Skip to timeline]   TimeTravel                                                              |
| -------------------------------------------------------------------------------------------- |
| Tempo [120] BPM counts [quarter v]   Meter [4/4 v]   Grouping [1+1+1+1 v]                    |
| Sample rate [48000 v] Hz   Start bar [1]   Bars to show [2]   [Update grid]                  |
| -------------------------------------------------------------------------------------------- |
| Timeline                                                                                     |
|   PREVIOUS RESULT - the update failed, so this is not the new grid                           |
|   +--------------------------------------------------------------------------------------+   |
|   | the previous grid, drawn at 75% strength inside a solid border                       |   |
|   | Bar                 Bar 1                           Bar 2                            |   |
|   | 1/6 beat            .|.|X|.|.|.|||.|.|.|||.|.|.|||.|.|.|||.|.|.|||.|.|.|||.|.|.|||.| |   |
|   +--------------------------------------------------------------------------------------+   |
|   Problem: <plain-language message from the engine>                                          |
|   Code: <stable error code>                                                                  |
|   Announced as text: Update failed. The previous result is still shown.  Focus stays on      |
|     Update grid.                                                                             |
| -------------------------------------------------------------------------------------------- |
| Selected tick (kept)                                                                         |
| Bar 1, beat 1, 1/6 of a beat    Frame 4,000                                                  |
+----------------------------------------------------------------------------------------------+
```

**Validation error.** On an invalid submission, focus moves to the first invalid field, here Bars to show, and the previous result stays visible with the selection kept (with no earlier grid, the timeline stays empty and no label is shown). Zero is invalid whatever N turns out to be, so the example does not imply a value for N. Every settings field uses the same format; the Tempo example follows. [US AC7.1.2] [US AC7.5.2] [REQ FR7.10] [RM11]

```
+----------------------------------------------------------------------------------------------+
| [Skip to timeline]   TimeTravel                                                              |
| -------------------------------------------------------------------------------------------- |
| Tempo [120] BPM counts [quarter v]   Meter [4/4 v]   Grouping [1+1+1+1 v]                    |
| Sample rate [48000 v] Hz   Start bar [1]   Bars to show [0*]   [Update grid]                 |
| ! Settings problem: Bars to show must be a whole number of bars from 1 through N - 1         |
|   (N is still to be decided). Focus is on the Bars to show field.                            |
|   Announced as text: Settings problem. Bars to show needs correcting.                        |
| -------------------------------------------------------------------------------------------- |
| Timeline                                                                                     |
|   PREVIOUS RESULT (bars 1 and 2) stays visible; the selection is kept                        |
|   (with no earlier grid, the timeline stays empty and no label is shown)                     |
+----------------------------------------------------------------------------------------------+
```

```
+----------------------------------------------------------------------------------------------+
| [Skip to timeline]   TimeTravel                                                              |
| -------------------------------------------------------------------------------------------- |
| Tempo [0]* BPM counts [quarter v]   Meter [4/4 v]   Grouping [1+1+1+1 v]                     |
| Sample rate [48000 v] Hz   Start bar [1]   Bars to show [2]   [Update grid]                  |
| ! Settings problem: Tempo must be digits with an optional decimal point and digits,          |
|   such as 120 or 133.3, and greater than 0. Focus is on the Tempo field.                     |
|   Announced as text: Settings problem. Tempo needs correcting.                               |
+----------------------------------------------------------------------------------------------+
```

**Engine error with nothing to show** (no earlier grid exists). [US AC7.5.6] [RM9]

```
+----------------------------------------------------------------------------------------------+
| [Skip to timeline]   TimeTravel                                                              |
| -------------------------------------------------------------------------------------------- |
| Tempo [120] BPM counts [quarter v]   Meter [4/4 v]   Grouping [1+1+1+1 v]                    |
| Sample rate [48000 v] Hz   Start bar [1]   Bars to show [2]   [Update grid]                  |
| -------------------------------------------------------------------------------------------- |
| Timeline                                                                                     |
|   ! Grid not computed. There is no previous result.                                          |
|   Problem: <plain-language message from the engine>                                          |
|   Code: <stable error code>                                                                  |
|   Check the settings, then choose [Update grid] to try again.                                |
|   Announced as text: Grid not computed. Check the settings and try again.                    |
|   Focus stays on Update grid.                                                                |
+----------------------------------------------------------------------------------------------+
```

**Dense overview.** A generic dense view with many bars, within the allowed range; no value of N is implied. The rule is per row: a row shows a density band when its neighbouring ticks in the visible part are closer than 4 CSS pixels, and the other rows keep their ticks. The 4-pixel figure is proposed, and a band is a visual indicator only. When the beats themselves are that close, the ruler shows bar labels only and notes that the beat labels are hidden. Each row keeps its Remove control. [RM4] [US AC7.3.6] [US AC7.5.8]

```
+----------------------------------------------------------------------------------------------+
| [Skip to timeline]   TimeTravel                                                              |
| -------------------------------------------------------------------------------------------- |
| Start bar [1]  Bars to show [many]  (a generic dense view; N not implied)                    |
| Timeline controls: [Zoom in +] [Zoom out -] [Fit range 0]                                    |
| Rule: a row shows a density band when its neighbouring ticks are closer than 4 CSS pixels;   |
| the other rows keep their ticks. The ruler shows bars only when the beats are that close.    |
| -------------------------------------------------------------------------------------------- |
| Bar                 Bar 1        Bar 2        Bar 3        Bar 4        Bar 5                |
| Beat                (beat labels hidden: too dense at this zoom)                             |
| 1/2 beat [Remove]   |....|....|....|....|....|....|....|....|....|....|....|....|...         |
| 1/3 beat [Remove]   |...|...|...|...|...|...|...|...|...|...|...|...|...|...|...|...         |
| 1/4 beat [Remove]   |..|..|..|..|..|..|..|..|..|..|..|..|..|..|..|..|..|..|..|..|..|         |
| 1/5 beat [Remove]   ######## density band: zoom in to see ticks ########                     |
| 1/6 beat [Remove]   ######## density band: zoom in to see ticks ########                     |
| The band is a visual indicator only; zooming in brings the ticks back.                       |
+----------------------------------------------------------------------------------------------+
```

**Recorded response (should have).** A developer setting at build or start-up turns it on; there is no control for ordinary users. While it is on, the recorded response is identified above the timeline and in the inspector, so nobody mistakes it for a live grid, and the banner stays in every state (empty, pending, failed and unmatched). The layout is otherwise identical to a live grid. [RM8] [RM11] [US AC6.3.1] [US AC6.3.2]

```
+----------------------------------------------------------------------------------------------+
| [Skip to timeline]   TimeTravel                                                              |
| -------------------------------------------------------------------------------------------- |
| Tempo [120] BPM counts [quarter v]   Meter [4/4 v]   Grouping [1+1+1+1 v]                    |
| Sample rate [48000 v] Hz   Start bar [1]   Bars to show [2]   [Update grid]                  |
| -------------------------------------------------------------------------------------------- |
| RECORDED RESPONSE: <name>  (not computed live; developer setting is on)                      |
| -------------------------------------------------------------------------------------------- |
| Timeline (same layout as a live grid)                                                        |
| Selected tick  - Source: recorded response <name>                                            |
| Bar 1, beat 1, 1/6 of a beat    Frame 4,000                                                  |
+----------------------------------------------------------------------------------------------+
```

**Recorded response that does not match the request.** When the settings do not match any recorded response, the viewer says so, stays in recorded mode, and computes nothing live. The previous result, if any, stays visible and labelled as in a failed update. [RM11]

```
+----------------------------------------------------------------------------------------------+
| [Skip to timeline]   TimeTravel                                                              |
| -------------------------------------------------------------------------------------------- |
| Tempo [120] BPM counts [quarter v]   Meter [4/4 v]   Grouping [1+1+1+1 v]                    |
| Sample rate [48000 v] Hz   Start bar [1]   Bars to show [5]   [Update grid]                  |
| -------------------------------------------------------------------------------------------- |
| RECORDED RESPONSE: <name>  (the banner stays in every state)                                 |
| -------------------------------------------------------------------------------------------- |
| Timeline                                                                                     |
|   ! No recorded response matches these settings. Recorded mode is still on; nothing          |
|     was computed live. Choose settings that match a recording, or ask a developer.           |
|   Announced as text: No recorded response matches these settings.                            |
+----------------------------------------------------------------------------------------------+
```

**Narrow window (under 1024 CSS pixels).** The layout is unchanged and the page scrolls sideways, so every control stays reachable; there is no separate small-screen design in the first version. [RM7]

**Where keyboard focus goes after each outcome.** [RM11]

| Outcome | Focus |
|---------|-------|
| Update grid chosen (pending) | Stays on Update grid |
| Update succeeds | Stays on Update grid; the timeline's focused tick is cleared along with the selection, and the next Tab or the skip link reaches the first visible tick of the new grid |
| Update fails or the engine reports an error | Stays on Update grid, so the user can try again; the message is announced |
| Invalid value submitted | Moves to the first invalid field |
| Row added | Stays on the Add field |
| Row removed | Next row's Remove control, then the preceding row's, then the Add field (Screen 2b) |
| Row change fails | Stays on the control that was used |
| Recorded response does not match | Stays on Update grid |

Selection rules across states: kept while panning, zooming, pending updates, failed updates and row changes that still reach it; cleared when changed timeline settings or a changed range are applied successfully, or when the engine's own membership says no remaining row reaches the selected position after a row is removed; if no remaining row reaches it but some could not be checked, it is kept and marked unverified (naming those rows) until their membership is known. [REQ FR7.9] [RM11] [amended 2026-12-02, U5 Code Generation]

## Screen 4: Irregular Meter, Unavailable Spans

At 120 quarter-note BPM and 48 kHz, 7/8 grouped 2+2+3 has beat groups of 24,000, 24,000 and 36,000 frames, because one eighth note is 12,000 frames. A 1/30,000 division gives 0.8 frames per step in the short groups and 1.2 frames per step in the long group, so the row is drawn across the whole bar, marked unavailable in groups 1 and 2 and available in group 3. The 1/2 beat tick in group 3 is centred in its group. [WF] [REQ FR4.4] [US AC4.1.5] [US AC7.2.3]

```
+----------------------------------------------------------------------------------------------+
| 120 quarter-note BPM, 48 kHz, meter 7/8 grouped 2+2+3, one bar shown                         |
| One eighth note is 12,000 frames; the groups (beat groups) span 24,000, 24,000 and 36,000.   |
| -------------------------------------------------------------------------------------------- |
| Group               G1 24,000 fr    G2 24,000 fr    G3 36,000 fr                             |
| 1/2 beat [Remove]   |.......+.......|.......+.......|...........+...........|                |
| 1/30,000 [Remove]   |///////////////|///////////////|..|..|..|..|..|..|..|..|                |
| + = the 1/2 beat tick of each group (the third is centred in its group)                      |
| /// = unavailable: 0.8 frames per step in groups 1 and 2 (finer than a frame)                |
| Group 3: 1.2 frames per step, so its ticks are available (drawn schematically).              |
| -------------------------------------------------------------------------------------------- |
| Keyboard focus: bar 1, beat group 1. 1/30,000 beat is unavailable in this beat group: one   |
| step is shorter than one frame (4/5 frames a step).                                          |
| Right moves to the next stop (group 2's span, then group 3's ticks); Up or Down changes row. |
+----------------------------------------------------------------------------------------------+
```

Unavailable spans are stops along the row, in order with the ticks. Focusing one with the arrow keys, or hovering it, explains why no ticks are drawn there; the explanation is available by keyboard as well as by pointer. Enter on a span selects nothing; a click on it focuses it. A span that does not fit in the view has its start (going right) or its end (going left) placed 24 pixels from the view's edge when it is focused. [RM3] [RM10] [amended 2026-12-03, U6 / Bolt 6]

## Messages

One list for the whole viewer. Every message is announced as text and none is shown by colour alone. Text in angle brackets comes from the engine; the code values are fixed by the contract (contract design). Loading messages are status messages; errors and problems are alerts. [REQ FR7.10] [REQ NFR6] [RM9] [RM11]

| Moment | Message | Where it appears |
|--------|---------|------------------|
| Update pending, a previous grid exists | "Updating grid. The previous result stays shown." | Timeline status area |
| Update pending, no previous grid | "Updating grid." | Timeline status area |
| Update succeeded | "Grid updated." | Timeline status area (announced only) |
| Update failed | "Update failed. The previous result is still shown." then "Problem: <message>" and "Code: <code>" | Timeline status area |
| Engine error, no earlier grid | "Grid not computed. Check the settings and try again." then "Problem: <message>" and "Code: <code>" | Timeline status area |
| Invalid Tempo | "Settings problem. Tempo needs correcting." with the rule: digits with an optional decimal point and digits, such as 120 or 133.3, and greater than 0 | Under the settings bar; focus moves to the field |
| Invalid Counts, Meter or Grouping | "Settings problem. <Field> needs correcting." with the rule (for example, the Grouping parts must add up to the top number of the meter, such as 3+3 for 6/8) | Under the settings bar; focus moves to the field |
| Invalid Sample rate | "Settings problem. Sample rate needs correcting." with the rule: a whole number of frames per second, 1 or more | Under the settings bar; focus moves to the field |
| Invalid Start bar | "Settings problem. Start bar needs correcting." with the rule: a whole number of 1 or more | Under the settings bar; focus moves to the field |
| Invalid Bars to show | "Settings problem. Bars to show needs correcting." with the rule: a whole number of bars from 1 through N − 1 | Under the settings bar; focus moves to the field |
| A field the engine refuses (a limit or an unrepresentable value) | "Settings problem. <Field> needs correcting." then "Problem: <message>" and "Code: <code>", in the same format | Under the settings bar; focus moves to the first such field |
| Row added | "Row 1/7 beat added." | Beside the Add field (announced) |
| Invalid row to add | "That row was not added. Enter a whole number of 1 or more." | Beside the Add field; the rows do not change |
| Row to add is already shown | "Row 1/7 beat is already shown." | Beside the Add field; the rows do not change |
| Row removed | "Row 1/4 beat removed." | Timeline status area (announced) |
| Row removed and the selection cleared | "Row 1/5 beat removed. Selection cleared." and, in the inspector, "Nothing selected yet. The row for the selected tick was removed." | Timeline status area and inspector |
| Selection cleared later, when a check answers that no shown row reaches it | "Selection cleared. No row shown reaches the selected tick." and the same inspector text | Timeline status area and inspector (added 2026-12-03, U6) |
| Row removed and the selection kept as unverified | "Selection kept. Not yet checked whether 1/2496 beat reaches the selected tick." (rows only not checked yet), or "Selection kept as unverified. " then "Not checked yet: {rows}.", "Cannot be checked here: {rows}." and "The check failed for: {rows}." for the reasons that apply; the inspector shows the unverified lines (see Inspector Variants) | Timeline status area (announced once, when the state begins) and inspector (added 2026-12-03, U6) |
| An arrow move that cannot happen (the row is a density band, over the budget or its bars failed to load) | "1/2 beat row. " followed by the row's own words, for example "zoom in to see ticks" or "Ticks could not be loaded for these bars." Said once; not repeated for the same reason until focus lands elsewhere, the row's text changes, a move completes or a view key is pressed; not said when the focused status already carries it, or when "Ticks could not be loaded. The ticks already shown stay." has just been heard for the same bars | Timeline status area (added 2026-12-03, U6) |
| Row change pending | "Updating rows. The previous rows stay shown." | Timeline status area |
| Row change failed | "Row change failed. The previous rows are still shown." then "Problem: <message>" and "Code: <code>" | Timeline status area |
| Nothing selected | "Nothing selected yet. Select a tick on the timeline, or move focus to the timeline and press Enter." | Inspector |
| Previous result | "PREVIOUS RESULT" label, in text, on a bordered grid | Timeline |
| Unavailable span | "Bar <bar>, beat group <n>. 1/<d> beat is unavailable in this beat group: one step is shorter than one frame (<f> frames a step)." (the focus line adds "Keyboard focus: " before it; the hover preview is the same words) [amended 2026-12-03, U6: this is the one wording, replacing "One step is <n> frames, finer than one frame, so no ticks are drawn here. It is available in <where>."] | Inspector focus line, on focus; the preview on hover for pointer users, and the row's description |
| A row with no tick in view | "No tick of this row is in view. Press Left or Right to move along the row." (added 2026-12-03, U6) | The row's status stop (focus line "Keyboard focus: 1/<d> beat row. ..."), and the row's label description; not drawn on the canvas |
| Density band | "zoom in to see ticks" | On the band; also the row's status when focused |
| Recorded response does not match | "No recorded response matches these settings. Recorded mode is still on; nothing was computed live." | Timeline status area; the banner stays |

## Assumptions & Open Questions

- Still open, all with the project owner: the bar-count limit N (Functional Design), the rule and rounding for converting a between-frame position to an integer frame address (contract design), and the wire format (contract design). The mockups use "N" and show no rounded frame. [REQ] [RM5]
- Adding and removing a row is an addition decided in this stage: it applies to the displayed grid with its last applied settings, keeps the selection while a remaining row reaches it, and otherwise clears it. It is not a change of timeline settings or range, so it does not by itself clear the selection under FR7.9. The origin is the owner's decision RM11, and it is carried to Functional Design and to the stories as a clarification of AC7.2.2. Amended 2026-12-02 (U5 Code Generation, with FR7.9 and AC7.2.2): "otherwise clears it" now has two cases. It clears the selection only when the engine's own membership says no remaining row reaches it; when none reaches it but some rows could not be checked, the selection is kept with an explicit unverified status that names those rows and is decided again when their membership is known. [REQ FR7.9] [US AC7.2.2] [RM11]
- The 4 CSS pixel density threshold is proposed here and is confirmed or changed when the viewer is built and measured. The performance measurement setup is owned by NFR Requirements. [RM4] [US]
- **Amended 2026-12-03 (U6 / Bolt 6 Code Generation)**, with the approved U6 Functional Design: the Focus and Selection table gains the span and status brackets; the Keyboard Summary gives the exact keys (`=` and the keypad keys, Ctrl, Meta and Alt not handled); Inspector Variants gains the unverified status and the focus line for a span, a status and no focus; the Messages table gains the three new announcements and the one wording of the unavailable-span explanation; the Screen 4 sketch uses the built focus-line words. **Differences from the earlier text:** the Screen 4 sketch's "Why: one step is 0.8 frames ..." line and the earlier span message ("One step is <n> frames, finer than one frame, so no ticks are drawn here. It is available in <where>.") are replaced by the single wording the engine's exact value fills in; a status stop's text is spoken and shown outside the canvas, never drawn on it.
- The theme-switch control and tablet layouts are left for later design. [WF] [RM6] [RM7]
- How a screen reader reads the canvas (the exact accessibility pattern for the single timeline widget) is decided in Functional Design; the requirement, a keyboard path plus text readouts, is fixed here. See `accessibility-checklist.md`. [REQ NFR6]

