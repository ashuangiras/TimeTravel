# User Flow — TimeTravel

Sources: the approved intent statement (**IS**, `../intent-capture/intent-statement.md`), the scope document (**SD**, `../scope-definition/scope-document.md`), the intent backlog (**IB**, `../scope-definition/intent-backlog.md`), the wireframes (**WF**, `wireframes.md`) and the answered questions (**RQ1–RQ11**, `rough-mockups-questions.md`). Terms such as tick, subdivision, origin, sample frame, wire format and WebAssembly are defined in the Glossary in `wireframes.md`. [RQ11]

## Core Flow (Happy Path, Browser)

Hover is optional: it adds a brief position preview for mouse users, and every step has a keyboard route. [RQ10] [RQ2]

```mermaid
flowchart TD
    A[Open the viewer] --> B[Enter tempo, meter, sample rate, Start bar and Bars to show]
    B --> C[Choose Update grid]
    C --> D[Overview: ruler of bars and beats with aligned subdivision rows]
    D --> E[Add or remove subdivision rows]
    E --> D
    D --> F[Pan and zoom toward individual frames]
    F --> H[Select a tick: click, or move focus with arrow keys and press Enter]
    F -. optional .-> G[Hover to preview a tick]
    G -. optional .-> H
    H --> I[Inspector shows exact position, elapsed time, sharing rows and frame relationship]
    I --> F
    I --> J[Change the settings]
    J --> C
```

The happy path follows the intent's browser experience: choose a range, explore it, inspect the grid. [IS] [RQ1] [RQ2] [RQ4]

## Update Rules: Pending, Success and Failure

Changed settings or a changed range are applied only when the user chooses Update grid. [RQ9]

| Moment | What is on screen | The selection | Source |
|--------|-------------------|---------------|--------|
| Update pending | The last valid grid, dimmed and labelled "Previous result" | Kept | [RQ9] |
| Update fails | The last valid grid with the same label, plus the engine's plain-language reason, announced as text | Kept | [RQ9] [RQ8] [RQ11] |
| An invalid value is submitted | Focus moves to the first invalid field; a plain-language message is announced as text; the last valid grid stays visible | Kept | [RQ11] [RQ9] |
| Update succeeds with changed timeline settings or a changed range | The new grid | Cleared; the inspector shows "nothing selected yet" | [RQ9] |
| Panning or zooming | The same grid at a new view | Kept | [RQ2] [RQ9] |

## Acceptance Walk-through (the 1/5-beat and 1/6-beat check, by keyboard)

Settings: 120 quarter-note BPM, 4/4, 48 kHz, Start bar 1, Bars to show 2, then Update grid. The walk-through uses only the keyboard. The shortcut keys work only while focus is on the timeline: + zooms in, - zooms out, 0 fits the range, Left and Right move along a row, Up and Down move between subdivision rows, Enter selects. The focus text in the inspector area ("Keyboard focus: ... frame ...") confirms where focus is, so the two checkpoints are the frame labels 4,000 and 4,800, not any rule about where focus lands after a row change. [RQ8] [RQ10] [RQ11] [WF]

| Step | Key | Result |
|------|-----|--------|
| 1 | Tab to the "Skip to timeline" link (the first stop), then Enter | Focus is on the first visible tick in the first visible subdivision row: the 1/2 row, frame 0. The focus text reads "1/2 beat tick, frame 0". |
| 2 | + until the first beat fills the view | The close-up (Screen 2), with the focused tick kept in view. Any zoom level where both ticks are selectable satisfies the check. |
| 3 | Down four times (1/2, then 1/3, 1/4, 1/5, 1/6) | Focus is on the 1/6 row, on whichever tick it lands. |
| 4 | Right or Left until the focus text reads "1/6 beat tick, frame 4,000" | Checkpoint 1: the focus bracket [\|] is on the tick at frame 4,000. |
| 5 | Enter | The tick is selected (X); the inspector reports Frame 4,000. |
| 6 | Up once | Focus is on the 1/5 row, on whichever tick it lands; the inspector still reports Frame 4,000 because focus is not selection. |
| 7 | Right or Left until the focus text reads "1/5 beat tick, frame 4,800" | Checkpoint 2: the bracket is on the tick at frame 4,800. |
| 8 | Enter | The tick is selected and focused, shown as [X]; the inspector reports Frame 4,800. |
| 9 | Optional: + to the single-frame inset | Adjacent frames 3,999, 4,000 and 4,001 are visible around the 1/6 tick. |

The walk-through works whichever tick focus lands on at steps 3 and 6, because steps 4 and 7 use the frame labels. [RQ11]

## Keyboard Flow

```mermaid
flowchart TD
    K1[Focus starts on the Skip to timeline link, the first stop in the tab order] --> K2[Enter puts focus on the first visible tick in the first visible subdivision row]
    K1 --> K1b[Or Tab on through the settings fields, Update grid and Timeline controls]
    K2 --> K3[Right and Left move focus along a row between ticks]
    K3 --> K4[Up and Down move focus between subdivision rows]
    K4 --> K3
    K3 --> K5[Enter selects the focused tick]
    K4 --> K5
    K5 --> K6[Inspector text updates; focus stays on the timeline]
    K3 --> K7[Plus and minus zoom, 0 fits the range]
```

Focus is always visible, and a focused tick looks different from a selected one. The inspector is plain text that works without hover. The shortcut keys work only while focus is on the timeline, so typing in the settings fields is never affected. [RQ8] [RQ10] [RQ11]

## Branches and Error Recovery

| Situation | What the user sees | How they recover | Source |
|-----------|--------------------|------------------|--------|
| Bars to show is outside the allowed range | Focus moves to the first invalid field; a plain-language message naming the rule (a whole number of bars from 1 through N − 1) is announced as text; the previous result stays on screen and the selection is kept | Correct the value and choose Update grid | [RQ8] [RQ9] [RQ11] [IS] |
| The engine cannot compute the grid | The previous result with a label and the engine's plain-language reason announced as text, or an error message alone when no earlier grid exists | Check the settings and choose Update grid again | [RQ8] [RQ9] [RQ11] |
| Many bars shown at once | Density bands, visual indicators with a prompt to zoom in | Zoom in to reveal ticks | [RQ8] [RQ9] [RQ4] |
| A division is finer than one frame in some beat groups of an irregular meter | Those spans are marked unavailable; an arrow key can focus a marked span and its explanation appears as text, and pointer users see it on hover (for example 1/30,000 of a 24,000-frame group is 0.8 frames per step) | Pick a coarser division, or look at a span where it fits | [RQ3] [RQ10] [RQ11] |
| A tick is focused but the user wants a different one | The focus bracket moves with the arrow keys and the inspector does not change | Press Enter on the tick wanted | [RQ10] |

## Secondary Flow: Another Tool Uses the Engine (No Browser)

This is the non-browser interaction the intent names: a separate tool requests the same range and gets the same positions without opening the browser. [IS] [SD]

```mermaid
flowchart LR
    T[Other tool] -->|request: tempo, meter, sample rate, range, divisions| C[Command line]
    C -->|same public contract| E[Engine]
    E -->|musical positions and sample frames| C
    C -->|result| T
    B[Browser viewer] -->|same request through the WebAssembly interface| E
```

A given request produces the same musical and sample positions through the library, the command line and the browser. [IS]

## Entry Points

- The viewer opens to the empty state with the settings bar ready; the "Skip to timeline" link is the first stop in the keyboard order. [RQ8] [RQ9]
- The command line is entered by another tool's own process; its output format is part of the wire format, which is decided in contract design. [IS]

## Assumptions & Open Questions

Open decisions, all with the project owner: the bar-count limit N (browser design), the integer-frame rule and rounding (contract design), and the wire format (contract design). [IS] [RQ10] [RQ11]

Open detail for the refined mockups: which tick focus lands on after moving to another row is not decided; the walk-through does not depend on it. [RQ11]
