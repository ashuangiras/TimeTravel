# Design System Mapping — TimeTravel Browser Viewer

Terms such as canvas, live region, tab stop, CSS pixel and design token are explained in plain language in the Glossary in `mockups.md`.

Sources: `mockups.md`, `interaction-spec.md`, the approved requirements (**REQ** `../requirements-analysis/requirements.md`), the approved rough mockups (**WF** `../../ideation/rough-mockups/wireframes.md`), the user flow (**UF** `../../ideation/rough-mockups/user-flow.md`), the approved user stories (**US** `../user-stories/stories.md`), the team practices (**TP** `../practices-discovery/team-practices.md`) and the answered questions (**RM1–RM11**, `refined-mockups-questions.md`). The static page `main-screen.html` uses the tokens below, so the values can be seen on a screen. [RM1] [RM6] [RM11]

## Starting Point

There is no existing design system or component library. The viewer is built with Leptos (a Rust web framework) and Canvas 2D, and the required toolchain is open source with no paid services, so this document defines a small set of design tokens (named values for type, spacing and colour) and maps each working component to them. One layout serves light and dark themes; both follow the system setting, and the control for switching themes is left for later design. [REQ] [TP] [RM6]

## Tokens

Sizes are in CSS pixels. The token names are working names, written as CSS custom properties.

### Typography

| Token | Value | Used for |
|-------|-------|----------|
| `--font` | System font stack (`system-ui`, `-apple-system`, `Segoe UI`, `Roboto`, `Helvetica`, `Arial`, `sans-serif`) | Text |
| `--mono` | A monospaced font stack (`ui-monospace`, `SF Mono`, `Menlo`, `Consolas`, `monospace`) | Frame numbers, exact positions, the focus text, ruler labels |
| Body | 14 | Text and field values |
| Label | 13 | Field labels, row labels, ruler labels, notes |
| h1 | 20, bold | Page title ("TimeTravel") |
| h2 | 16, bold | Timeline settings, Timeline, Selected tick |
| h3 | 14, bold | Status headings and the single-frame inset |
| Frame readout | 18, monospaced, bold | The frame number in the inspector, so frames 4,000 and 4,800 are easy to compare |

### Spacing and sizes

| Token | Value | Used for |
|-------|-------|----------|
| `--s1` … `--s5` | 4, 8, 12, 16, 24 | Gaps and padding |
| Control height | 44 | Buttons, fields and selects |
| Row Remove button | 28 high | The Remove button on each row label; it sits inside the 36-high row so rows do not grow, and its hit area is at least 24 by 24 |
| `--row-h` | 36 | One subdivision row |
| `--label-w` | 150 | The row-label column: the division label and its Remove button |
| Ruler | 56 | Bars row and beats row together |
| Inspector | 132 (fixed) | Selecting a tick never resizes the timeline |
| Minimum width | 1024 | Below it the page scrolls sideways at page level |
| `--previous-opacity` | 0.75 | The strength at which a previous result grid is drawn |

### Colour roles

Every role has a light and a dark value that follow the system theme (the browser's `prefers-color-scheme` setting, which reports whether the system is in light or dark mode). Contrast ratios are measured against the page background and against the panel surface. The **Type** column separates roles used for **text** (design aim 4.5:1) from roles used for **graphics** such as ticks, borders and markers (design aim 3:1). That is a design aim and not a pass or fail check, and there is no formal conformance target. [REQ NFR6] [RM11]

| Role | Type | Light | Dark | Light ratio (bg / surface) | Dark ratio (bg / surface) |
|------|------|-------|------|----------------------------|---------------------------|
| `--bg` page background | n/a | #FFFFFF | #12151A | n/a | n/a |
| `--surface` panels and rows | n/a | #F3F5F8 | #1B2027 | n/a | n/a |
| `--text` | Text | #1B1F24 | #E8EBEF | 16.56 / 15.16 | 15.30 / 13.69 |
| `--muted` labels and notes | Text | #4A5260 | #AEB6C2 | 7.87 / 7.21 | 8.95 / 8.01 |
| `--error` error text | Text | #B3261E | #FF9C94 | 6.54 / 5.98 | 9.09 / 8.14 |
| `--selected` inspector accent text and the X marker | Text and graphic | #0B57B7 | #7DB8FF | 6.86 / 6.28 | 8.86 / 7.93 |
| `--focus` focus ring and bracket | Graphic | #B45300 | #FFC857 | 5.03 / 4.60 | 11.89 / 10.64 |
| `--tick` | Graphic | #3A4350 | #C3CAD4 | 10.01 / 9.16 | 11.08 / 9.92 |
| `--guide` guide line | Graphic | #0B57B7 | #7DB8FF | 6.86 / 6.28 | 8.86 / 7.93 |
| `--border` field and panel edges | Graphic | #7A8494 | #7C8796 | 3.78 / 3.46 | 5.02 / 4.49 |
| `--unavail` unavailable hatch | Graphic | #6B7280 | #9AA3AF | 4.83 / 4.43 | 7.17 / 6.42 |
| `--band` density band | Graphic | #6B7280 | #9AA3AF | 4.83 / 4.43 | 7.17 / 6.42 |

Read against its own aim, every graphic role is at least 3:1 and every text role is at least 4.5:1 on both the page background and the panel surface, so the lower figures (for example `--unavail` 4.43 on the light panel and `--border` 4.49 on the dark panel) meet the 3:1 graphic aim.

**Previous result.** The old grid is kept readable by three things together: the text label "PREVIOUS RESULT", drawn at full strength in `--text`; a solid 2 px `--border` around the old grid; and the grid itself drawn at `--previous-opacity` (75%) rather than dimmed further. At 75%, `--text` is still at least 7.26:1 on the light page and 8.99:1 on the dark page, and `--tick` at least 4.86:1 and 6.70:1. Labels inside the previous grid use `--text`, not `--muted`, because `--muted` at 75% falls to about 4.14:1 on the light page. [RM11]

Every colour role is paired with a shape, a pattern or text, so colour is never the only cue:

| Meaning | Colour role | Non-colour cue |
|---------|-------------|----------------|
| Selected tick | `--selected` | A taller tick (3 wide, full row height) with a circled X, a guide line, and the text "Selected tick" in the inspector |
| Focused tick | `--focus` | A dashed bracket and the text "Keyboard focus: ..." in the inspector |
| Focused and selected | both | The circled X inside the bracket, drawn as [X] |
| Shared position | `--guide` | An X on each sharing row and the inspector's list of divisions |
| Unavailable span | `--unavail` | A diagonal hatch and an explanation as text |
| Density band | `--band` | A dense fill and the text "zoom in to see ticks" |
| Previous result | `--text` and `--border` | The text label "PREVIOUS RESULT" and a solid border |
| Error | `--error` | The words "Problem" and "Code", and a "!" marker |
| Focused Remove button | `--focus` | A visible focus ring and the button's name ("Remove 1/5 beat row") |

## Component Mapping

| Working component | Element and role | Tokens |
|-------------------|------------------|--------|
| SkipLink | `a` link, first in the tab order | `--surface`, `--border`, focus ring |
| SettingsBar | `header` landmark with a `form`; h1 and h2 above | `--font`, control height 44, `--s3` gaps, `--border` |
| Update grid | `button`, 2 px border, bold | `--border`, `--text`, focus ring |
| TimelineControls | A region named "Timeline controls", with the Add field and Add button | Control height 44, `--s2` gaps |
| RowLabels | A division label and a **Remove** `button` per row, in the label column beside the canvas; the button's accessible name is "Remove 1/5 beat row" | `--muted` label, row Remove button 28 high, `--border`, focus ring |
| Timeline | `main` landmark under an h2 "Timeline"; a canvas with a tab stop | `--surface` rows, `--tick`, `--selected`, `--guide`, `--focus`, `--unavail`, `--band`, `--mono` |
| Inspector | A labelled region under an h2 "Selected tick", fixed 132 high | `--mono`, `--surface`, `--selected` |
| StatusMessage | `role="status"` for loading, `role="alert"` for errors (a polite and an urgent live region, parts of the page a screen reader reads out when their text changes) | `--error`, `--text`, `--surface` |
| RecordedBanner | A bordered line above the timeline, shown in every state | `--text`, `--border`, `--surface` |

## Canvas Drawing Rules

- Draw at the screen's device pixel ratio (how many screen dots make one CSS pixel; sharper screens use more) so ticks stay sharp; the sizes below are in CSS pixels.
- A tick in a row: 2 wide and 14 high, centred in the 36-high row. The selected tick: 3 wide at the full row height, with the circled X marker. The guide line: 2 wide and dashed, through every row, from the first row to the last.
- Focus: a 2-wide dashed bracket 4 outside the tick, drawn in `--focus`; a visible focus ring of at least 2 and at least 3:1 contrast on every interactive element. [REQ NFR6]
- Unavailable spans: a 135-degree hatch with a dashed border. Density bands: a dense vertical hatch with a text prompt on a `--bg` plate.
- A previous result grid: drawn at `--previous-opacity` inside a solid 2 px `--border`, with its label at full strength.
- Text drawn on the canvas uses the `--mono` font at the label size, and all text is also available as text elsewhere on the page (the inspector and the status messages), so nothing is only in the canvas. [REQ FR7.8]

## Themes and System Settings

- Light and dark follow `prefers-color-scheme`; there is no switch control in the first version. [RM6]
- The layout is the same in both themes, and the same tokens carry both sets of values.
- No animation is specified, so reduced-motion settings need no special handling.
- Windows high-contrast or forced-colour modes (system modes that replace a page's colours with the user's own) are a later check; the shape, pattern and text cues above keep the meaning without colour. [REQ NFR6]

## Responsive Behaviour

| Breakpoint | Behaviour |
|------------|-----------|
| Under 1024 | The layout is kept and the page scrolls sideways at page level, so the controls remain reachable; no separate small-screen design |
| 1024 and up (desktop and laptop, default) | The layout in `mockups.md`; the timeline track takes the free width |

Tablet layouts are left for later design. [RM7] [WF]

## Assumptions & Open Questions

- The colour values are proposals chosen to meet the contrast aim; they are confirmed by eye on the reference MacBook and in both themes when the viewer is built. [REQ NFR6]
- The system font stacks are assumed available on the target browsers (Chrome, Firefox and Safari on the reference laptop); the versions actually tested are recorded during acceptance. [REQ NFR5]
- Open for later stages, with the project owner: the bar-count limit N (Functional Design), integer-frame rounding and the wire format (contract design). [REQ]
