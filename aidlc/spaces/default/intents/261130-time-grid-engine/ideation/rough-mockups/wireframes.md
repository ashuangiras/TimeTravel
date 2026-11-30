# Wireframes — TimeTravel Browser Viewer

Sources: the approved intent statement (**IS**, `../intent-capture/intent-statement.md`), the scope document (**SD**, `../scope-definition/scope-document.md`), the intent backlog (**IB**, `../scope-definition/intent-backlog.md`) and the answered questions (**RQ1–RQ11**, `rough-mockups-questions.md`). These are low-fidelity wireframes in plain text. Tick positions are approximate on the character grid; the real viewer draws exact positions. Names such as "Start bar" and "Bars to show" are working labels. Three decisions are still open and are not given values anywhere in these mockups: the bar-count limit N (browser design), the rule and rounding for converting a between-frame position to an integer frame address (contract design), and the exact wire format (contract design). [IS] [RQ10] [RQ11]

## Glossary

- **Tick:** a mark that shows a position on the grid. [RQ11]
- **Subdivision:** a split of a beat into equal parts, such as halves, thirds or fifths. [RQ11]
- **Origin:** where timeline time and frame numbering start. [RQ11]
- **Sample frame (frame):** one numbered position on the sample clock. [RQ11]
- **Wire format:** how grid requests and results are encoded when they are sent between the engine and a caller. [RQ11]
- **WebAssembly:** lets the browser run the Rust engine. [RQ11]
- **Inspector:** the text panel that describes the selected tick. [RQ2]
- **Guide line:** the vertical line through every row at the selected position. [RQ5]
- **Density band:** a visual indicator that stands in for ticks too close together to draw, with a prompt to zoom in. [RQ9]
- **Command line (CLI):** a text interface that lets other tools request a grid from the terminal. [IS]

## Information Architecture

One screen with four regions, top to bottom. [RQ1]

- **Settings bar:** tempo and the note value it counts, meter and beat grouping, sample rate, Start bar, Bars to show, and Update grid. A "Skip to timeline" link comes first in the keyboard order. [RQ1] [RQ9]
- **Timeline controls:** a region with the accessible name "Timeline controls": Zoom in, Zoom out, Fit range, and a field to add or remove a subdivision row. [RQ3] [RQ4] [RQ11]
- **Timeline:** a pinned ruler of bars and beats, aligned subdivision rows labeled as fractions of a beat, and a horizontal scrollbar. [RQ1] [RQ3] [IS]
- **Inspector:** a compact text panel below the timeline, so selecting a tick never resizes the timeline. [RQ1] [RQ2]

Light and dark themes share this one layout; the control for switching themes is left for later design. Desktop and laptop screens only; tablet layouts come later. [RQ7] [RQ9]

## Focus and Selection

Two different things are shown on the timeline. A **selected tick** is the one the inspector describes, marked X with a guide line through every row. A **focused tick** is where the keyboard cursor is, marked with brackets, [|]; focus moves with the arrow keys and does not change the inspector until Enter selects it. When one tick is both, it shows as [X]. Hover is optional: it adds a brief position preview for mouse users, and nothing in the keyboard path depends on it. [RQ2] [RQ8] [RQ10]

The keyboard path is the same everywhere. The "Skip to timeline" link focuses the first visible tick in the first visible subdivision row; the beat ruler above the rows is not a focus target. The inspector area shows the focused tick as text ("Keyboard focus: ... frame ..."), so a user can confirm where focus is without seeing the canvas. [RQ11]

| Key (while focus is on the timeline) | What it does |
|--------------------------------------|--------------|
| + | Zoom in |
| - | Zoom out |
| 0 | Fit range |
| Left, Right | Move focus to the previous or next tick along the row |
| Up, Down | Move focus to the neighbouring subdivision row |
| Enter | Select the focused tick |

These shortcuts work only while focus is on the timeline, so typing in the settings fields is never affected. The key choices were proposed by the designer and confirmed by the person. [RQ11]

## Screen 1: Overview with Aligned Rows (selection shown)

The same selected bars (Start bar 1, Bars to show 2, 120 quarter-note BPM, 4/4, 48 kHz) are used here and in Screen 2. A half-beat tick is selected: the guide line runs through every row, and X marks the rows that share the position. [RQ8] [RQ5]

```
+--------------------------------------------------------------------------------+
| [Skip to timeline]   TimeTravel                                                |
+--------------------------------------------------------------------------------+
| Tempo [120] BPM counts [quarter v]   Meter [4/4 v]   Grouping [1+1+1+1 v]      |
| Sample rate [48000 v] Hz    Start bar [1]   Bars to show [2]   [Update grid]   |
+--------------------------------------------------------------------------------+
| Timeline controls: [Zoom in +] [Zoom out -] [Fit range 0] Add row 1/[ 7 ] [Add]|
+--------------------------------------------------------------------------------+
| Bar      Bar 1                           Bar 2                                 |
| Beat     1   :   2       3       4       1       2       3       4             |
| (beats)  |...:...|.......|.......|.......|.......|.......|.......|.......      |
| 1/2 beat |...X...|...|...|...|...|...|...|...|...|...|...|...|...|...|...      |
| 1/3 beat |..|:|..|..|.|..|..|.|..|..|.|..|..|.|..|..|.|..|..|.|..|..|.|..      |
| 1/4 beat |.|.X.|.|.|.|.|.|.|.|.|.|.|.|.|.|.|.|.|.|.|.|.|.|.|.|.|.|.|.|.|.      |
| 1/5 beat |.||:||.|.||.||.|.||.||.|.||.||.|.||.||.|.||.||.|.||.||.|.||.||.      |
| 1/6 beat ||.|X|.|||.|||.|||.|||.|||.|||.|||.|||.|||.|||.|||.|||.|||.|||.|      |
|          [####----------------------------------------------------------]      |
| Legend: X selected tick   : guide line   [|] focused tick (keyboard only)      |
+--------------------------------------------------------------------------------+
| Inspector: selected tick (kept while panning and zooming)                      |
| Bar 1, beat 1, 1/2 of a beat     Exact position: 1/2 beat from the origin      |
| Elapsed from origin: 0.25 s      Frame 12,000                                  |
| Shared by: 1/2 beat, 1/4 beat (2/4), 1/6 beat (3/6)   Markers: X on those rows |
+--------------------------------------------------------------------------------+
```

- Click, or Enter on a focused tick, selects it and updates the inspector; panning and zooming keep the selection. [RQ2]
- Whole beats are on the ruler; rows start with 1/2, 1/3, 1/4, 1/5 and 1/6 of a beat, and the user adds or removes any whole-number division through the field. [RQ3]
- Drag pans and zooming centres on the pointer; the visible buttons and scrollbar have keyboard equivalents. Fit range shows the selected bars; zoom changes detail within them. [RQ4]
- Shared positions use the guide line, a distinct marker (X) and the inspector list together, so colour is never the only cue. [RQ5]

## Screen 2: Close-up of the First Beat (keyboard selection of the 1/6 and 1/5 ticks)

Same selected bars, zoomed to the first beat (frames 0 to 24,000 at 120 quarter-note BPM, 4/4, 48 kHz). Both the 1/6-beat tick (frame 4,000) and the 1/5-beat tick (frame 4,800) can be selected on their own at this zoom. [RQ8] [RQ10] [IS]

Step A: the 1/6-beat tick is selected (X). The keyboard focus has moved up to the 1/5 row and, with Right, onto the tick whose focus text reads frame 4,800 ([|]); it is focused but not yet selected, so the inspector still describes the 1/6 tick. [RQ10] [RQ11]

```
+--------------------------------------------------------------------------------+
| Same settings as the overview: start bar 1, bars to show 2   [Fit range]       |
| Zoomed to the first beat (frames 0 to 24,000)                                  |
+--------------------------------------------------------------------------------+
| Beat     Beat 1                                                Beat 2          |
| Frame    0                          12,000                    24,000           |
| 1/2 beat |.........:...................|.............................|         |
| 1/3 beat |.........:.........|...................|...................|         |
| 1/4 beat |.........:....|..............|..............|..............|         |
| 1/5 beat |.........:[|]..........|...........|...........|...........|         |
| 1/6 beat |.........X.........|.........|.........|.........|.........|         |
| Legend: X selected tick   : guide line   [|] focused tick (keyboard only)      |
+--------------------------------------------------------------------------------+
| Inspector: selected tick                                                       |
| Bar 1, beat 1, 1/6 of a beat     Exact position: 1/6 beat from the origin      |
| Elapsed from origin: 1/12 s (0.0833 s)   Frame 4,000                           |
| Shared by: 1/6 beat only (no other shown row reaches this position)            |
| Keyboard focus: 1/5 beat tick, frame 4,800 (Enter selects it)                  |
+--------------------------------------------------------------------------------+
```

Step B: Enter selects the focused 1/5-beat tick. It now shows as [X] (focused and selected), the guide line moves to it, and the inspector reports Frame 4,800. [RQ10]

```
+--------------------------------------------------------------------------------+
| Same settings as the overview: start bar 1, bars to show 2   [Fit range]       |
| Zoomed to the first beat (frames 0 to 24,000)                                  |
+--------------------------------------------------------------------------------+
| Beat     Beat 1                                                Beat 2          |
| Frame    0                          12,000                    24,000           |
| 1/2 beat |...........:.................|.............................|         |
| 1/3 beat |...........:.......|...................|...................|         |
| 1/4 beat |...........:..|..............|..............|..............|         |
| 1/5 beat |..........[X]..........|...........|...........|...........|         |
| 1/6 beat |.........|.:.......|.........|.........|.........|.........|         |
| Legend: X selected tick   : guide line   [|] focused tick (keyboard only)      |
+--------------------------------------------------------------------------------+
| Inspector: selected tick                                                       |
| Bar 1, beat 1, 1/5 of a beat     Exact position: 1/5 beat from the origin      |
| Elapsed from origin: 0.1 s       Frame 4,800                                   |
| Shared by: 1/5 beat only (no other shown row reaches this position)            |
| Keyboard focus: the selected 1/5 beat tick, frame 4,800                        |
+--------------------------------------------------------------------------------+
```

Pass condition for the acceptance check, at any zoom level where both ticks are selectable: selecting the 1/6-beat tick reports Frame 4,000 and selecting the 1/5-beat tick reports Frame 4,800. The walkthrough in `user-flow.md` uses the frame labels 4,000 and 4,800 in the focus text as checkpoints, so it does not depend on which tick focus lands on after moving between rows. [IS] [RQ8] [RQ11]

Inset: single-frame zoom around the 1/6-beat tick, showing adjacent frames 3,999, 4,000 and 4,001. [RQ10]

```
+--------------------------------------------------------------------------------+
| Single-frame zoom (inset), around frame 4,000 (each frame is one sample)       |
| Frame    3,999       4,000       4,001                                         |
| Samples  |           |           |                                             |
| 1/6 beat             X                                                         |
| The 1/6 beat tick sits exactly on frame 4,000. Frames 3,999 and 4,001 are its  |
| neighbours; arrow keys step along the 1/6 row and Enter selects.               |
+--------------------------------------------------------------------------------+
```

## Inspector Variants

A position between two frames shows the two frames it lies between; no rounded frame is shown, because the integer-frame rule is still open for contract design. [RQ6] [IS]

```
+--------------------------------------------------------------------------------+
| Inspector - a position between two frames (division 1/7 added by the user)     |
| Bar 1, beat 1, 1/7 of a beat     Exact position: 1/7 beat from the origin      |
| Elapsed from origin: 1/14 s      Between frames 3,428 and 3,429                |
| Shared by: 1/7 beat only   (no rounded frame shown; the rule is still open)    |
+--------------------------------------------------------------------------------+
```

Nothing selected yet:

```
+--------------------------------------------------------------------------------+
| Inspector - nothing selected yet                                               |
| Select a tick on the timeline, or move focus to the timeline and press Enter.  |
| The selected position is shown here as text.                                   |
+--------------------------------------------------------------------------------+
```

The inspector is plain text that works without hover, so it also serves keyboard and screen-reader use. [RQ8]

## Screen 3: States

Empty, before any grid has been requested. [RQ8]

```
+--------------------------------------------------------------------------------+
| [settings bar as in the overview]                                              |
| +---------------------------------------------------------------------------+  |
| |                                                                           |  |
| | No grid yet                                                               |  |
| | Enter a tempo, meter, sample rate, start bar and bars to show,            |  |
| | then choose [Update grid].                                                |  |
| |                                                                           |  |
| +---------------------------------------------------------------------------+  |
+--------------------------------------------------------------------------------+
```

Update pending: the last valid grid stays visible, dimmed and labelled as the previous result, and the selection is kept until the update succeeds. [RQ9]

```
+--------------------------------------------------------------------------------+
| [settings bar as in the overview]   [Updating ...]                             |
| +---------------------------------------------------------------------------+  |
| | PREVIOUS RESULT (bar 1, 2 bars, 120 BPM, 4/4, 48 kHz) - updating ...      |  |
| | Bar   |Bar 1           |Bar 2           |   (dimmed)                      |  |
| | 1/6   ||.|||.|||.|||.|||.|||.|||.|||.|   (dimmed)                         |  |
| | Selected tick is kept until the update succeeds.                          |  |
| | Announced as text: Updating grid ... the previous result stays shown.     |  |
| +---------------------------------------------------------------------------+  |
+--------------------------------------------------------------------------------+
```

Update failed: the previous grid stays visible with the same label, the selection is kept, and the engine's plain-language reason is shown. [RQ9] [RQ8]

```
+--------------------------------------------------------------------------------+
| [settings bar as in the overview]                                              |
| +---------------------------------------------------------------------------+  |
| | PREVIOUS RESULT - the update failed, so this grid is not the new one      |  |
| | The engine reported: <plain-language message>                             |  |
| | Bar   |Bar 1           |Bar 2           |   (dimmed)                      |  |
| | 1/6   ||.|||.|||.|||.|||.|||.|||.|||.|   (dimmed)                         |  |
| | Selected tick is kept. Check the settings, then choose [Update grid].     |  |
| | Announced as text: Update failed. The previous result is still shown.     |  |
| +---------------------------------------------------------------------------+  |
+--------------------------------------------------------------------------------+
```

Validation error: on an invalid submission, focus moves to the first invalid field, here Bars to show, and the previous result stays visible with the selection kept. The message names the rule in plain words and is announced as text; N has no number yet. [RQ8] [RQ9] [RQ11] [IS]

```
+--------------------------------------------------------------------------------+
| Tempo [120] BPM counts [quarter v]   Meter [4/4 v]   Grouping [1+1+1+1 v]      |
| Sample rate [48000 v] Hz    Start bar [1]   Bars to show [ 0 ]   [Update grid] |
| ! Bars to show: choose a whole number of bars from 1 through N - 1             |
|   (N is still to be decided in browser design). Focus is on this field.        |
| The timeline below shows the PREVIOUS RESULT; the selected tick is kept.       |
| Announced as text: Settings problem. Bars to show needs correcting.            |
+--------------------------------------------------------------------------------+
```

Engine error with nothing to show (no earlier grid exists). [RQ8]

```
+--------------------------------------------------------------------------------+
| [settings bar as in the overview]                                              |
| +---------------------------------------------------------------------------+  |
| | ! The grid could not be computed, and there is no previous result.        |  |
| | The engine reported: <plain-language message>                             |  |
| | Check the settings, then choose [Update grid] to try again.               |  |
| | Announced as text: Grid not computed. Check the settings and try again.   |  |
| +---------------------------------------------------------------------------+  |
+--------------------------------------------------------------------------------+
```

Dense overview: many bars at once, a generic example within the allowed range, so no value of N is implied. Density bands are visual indicators with a prompt to zoom in. [RQ8] [RQ9] [RQ10]

```
+--------------------------------------------------------------------------------+
| Start bar [1] Bars to show [ many ]  Timeline controls: [+] [-] [0 Fit range]  |
| (a large whole number of bars, within the allowed range; no value of N implied)|
| Bar      Bar 1    Bar 2    Bar 3    Bar 4    Bar 5    ...                      |
| Beat     (beat ticks hidden: too dense at this zoom)                           |
| 1/2 beat ############ density band: zoom in to see ticks ##################    |
| 1/5 beat ############ density band: zoom in to see ticks ##################    |
| 1/6 beat ############ density band: zoom in to see ticks ##################    |
| Density bands are visual indicators only; they prompt the user to zoom in.     |
+--------------------------------------------------------------------------------+
```

Selection rules across states: the selection is kept while panning, zooming and when an update fails; it is cleared when changed timeline settings or a changed range are applied successfully, and the inspector then shows "nothing selected yet". [RQ9]

## Screen 4: Irregular Meter, Unavailable Spans

At 120 quarter-note BPM and 48 kHz, 7/8 grouped 2+2+3 has beat spans of 24,000, 24,000 and 36,000 frames, because one eighth note is 12,000 frames. A 1/30,000 division gives 0.8 frames per step in the short groups and 1.2 frames in the long group, so the row is drawn across the whole bar, marked unavailable in groups 1 and 2 and available in group 3. [RQ10] [RQ3]

```
+--------------------------------------------------------------------------------+
| 120 quarter-note BPM, 48 kHz, meter 7/8 grouped 2+2+3, one bar shown           |
| One eighth note is 12,000 frames; the groups span 24,000, 24,000 and 36,000.   |
| Group      |  G1 24,000 fr   |  G2 24,000 fr   |       G3 36,000 fr       |    |
| 1/2 group  |........|........|........|........|.................|........|    |
| 1/30,000   ////////////////////////////////////|..|..|..|..|..|..|..|..|..|    |
| 1/30,000 of a group: 0.8 frames per step in groups 1 and 2 (finer than one     |
| frame: unavailable, marked ///); 1.2 frames per step in group 3 (available).   |
| Tick spacing in group 3 is drawn schematically; the real spacing is 1.2 frames.|
| Arrow keys can focus a marked span; its explanation then appears as text in    |
| the inspector area, and pointer users also see it on hover.                    |
+--------------------------------------------------------------------------------+
```

Loading and error messages in every state are announced as text. [RQ11]

Focusing a marked span with the arrow keys, or hovering it with a pointer, explains why no ticks are drawn there; the explanation is available by keyboard as well as by pointer. [RQ3] [RQ10] [RQ11]

## Accessibility Notes (every screen and state)

Common to all screens: the page title is the one h1 ("TimeTravel"); the settings form sits in the header landmark under an h2 "Timeline settings"; the controls strip is a region with the accessible name "Timeline controls"; the timeline sits in the main landmark under an h2 "Timeline"; the inspector is a labelled region under an h2 "Selected tick". The tab order is the same everywhere: the "Skip to timeline" link first, then the settings fields and Update grid, then Timeline controls, then the timeline, then the inspector. Activating the skip link puts focus on the first visible tick in the first visible subdivision row. The shortcut keys (+, -, 0, arrow keys, Enter) work only while focus is on the timeline. Focus is always visible, and a focused tick looks different from a selected tick. Loading and error messages are announced as text. Text contrast aims at WCAG AA, with no formal conformance target. [RQ8] [RQ9] [RQ11]

| Screen or state | Heading level | Landmark | Keyboard entry point |
|-----------------|---------------|----------|----------------------|
| Screen 1: overview | h1 page; h2 for settings, timeline and inspector | header, Timeline controls region, main, inspector region | Skip to timeline link; focus lands on the first visible tick of the first visible subdivision row |
| Screen 2: close-up and inset | same as Screen 1; the inset is an h3 "Single-frame zoom" inside the timeline | same as Screen 1 | Skip to timeline link, then Left, Right, Up, Down and Enter as in the shortcut table |
| Inspector variants | h2 "Selected tick" | inspector region | last stop in the tab order; its text updates without moving focus |
| Screen 3: empty | h3 "No grid yet" under h2 "Timeline" | main | Skip to timeline link (the timeline has no ticks yet), or Tab to the first settings field and Update grid |
| Screen 3: pending and failed | h3 "Previous result" under h2 "Timeline" | main; the status text is announced | Skip to timeline link; focus stays where it was and Update grid is reachable to try again |
| Screen 3: validation error | h3 "Settings problem" in the header | header; the message is announced and linked to the field | focus moves to the first invalid field; Skip to timeline link remains first in the tab order |
| Screen 3: engine error, nothing to show | h3 "Grid not computed" under h2 "Timeline" | main; the message is announced | Skip to timeline link; Update grid is reachable to try again |
| Screen 3: dense overview | h2 "Timeline"; density bands are not headings | main | Skip to timeline link; focus lands on the first visible tick of the first visible subdivision row, or on its density band if ticks are hidden |
| Screen 4: irregular meter | h2 "Timeline"; each group is labelled in text | main | Skip to timeline link; arrow keys move along each row and can focus an unavailable span, whose explanation appears as text |

## Assumptions & Open Questions

Open decisions, all with the project owner: the bar-count limit N (browser design), the rule and rounding for converting a between-frame position to an integer frame address (contract design), and the exact wire format (contract design). [IS] [RQ10] [RQ11]

Open detail for the refined mockups: which tick focus lands on after moving to another row with Up or Down is not decided. The acceptance walkthrough does not depend on it, because it uses the frame labels 4,000 and 4,800 in the focus text as checkpoints. [RQ11]
