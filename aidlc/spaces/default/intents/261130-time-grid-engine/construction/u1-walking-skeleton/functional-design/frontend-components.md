# Frontend Components — u1-walking-skeleton

This file describes the viewer part of the walking skeleton: which building blocks make it up, what each one holds and does, how they pass information to each other, and how the form is checked. It is the basic version that U5 and U6 widen. It uses the approved building blocks (`SettingsForm`, `GridSession`, `Messages`, `TimelineView`, `Navigation` and `Inspector`) and contains no code. The **browser bridge** is the WebAssembly call that lets the viewer ask the Rust engine for a grid.

## Sources

- **CMP** the component catalogue and its dependency directions: `../../../inception/domain-design/components.md` (the `components` artifact); **CS** the contract and the viewer-internal handoffs H1 to H7: `../../../inception/contract-design/contract-summary.md`.
- **UW** the unit: `../../../inception/units-generation/unit-of-work.md` (the `unit-of-work` artifact); **MCK** the refined mockups and interaction rules: `../../../inception/refined-mockups/mockups.md`, `interaction-spec.md`.
- **ENT** `entities.md`, **RUL** `rules.md`, **FS** `functional-spec.md`, **FDQ** `functional-design-questions.md`.

## The building blocks and how they depend on each other

The dependency runs one way and has no loop:

- `SettingsForm` calls `GridSession` (to submit) and `Messages` (for its wording).
- `GridSession` calls the bridge; `Messages`, `TimelineView`, `Navigation` and `Inspector` read what it holds.
- `TimelineView` reads `GridSession`, draws what `Navigation` supplies and publishes hit positions that `Navigation` subscribes to. It never calls `Navigation`.
- `Navigation` reads `GridSession`, sends zoom actions and queries to `TimelineView`, supplies the focus and selection state, and keeps the selection-cleared behaviour (in U1 only the inspector's "Nothing selected yet").
- `Inspector` reads `GridSession` and `Navigation`.

In U1 the zoom actions come from the three zoom controls, and the keyboard keys that `Navigation` handles are only Tab, Left, Right, Up, Down and Enter.

## Page structure

| Region | Holds | Notes |
|--------|-------|-------|
| Heading | The application name | One top-level heading |
| Settings bar | The seven settings and the Update grid button | A group named "Settings"; Tab reaches every control; focus is visible |
| Status line | One engine-error, settings-problem or status line | Announced as text; never colour alone |
| Timeline controls | Zoom in, Zoom out and Fit range | A group named "Timeline controls"; each is a button reachable by Tab |
| Timeline | The pinned ruler and the five rows | One Tab stop; the timeline has an accessible name |
| Inspector | The selected-tick description and the focus line | Below the timeline; plain text, no hover needed |

## SettingsForm

- **State:** a `SettingsDraft` with the seven fields: Tempo (text, default 120), Counts (choice, default quarter note), Meter (choice, default 4/4), Grouping (choice, default 1+1+1+1), Sample rate (text, default 48000), Start bar (text, default 1) and Bars to show (text, default 2).
- **Actions:** Update grid.
- **Validation (BR7.2):** only Start bar, Bars to show and Sample rate are checked, and each must be one or more ASCII digits after leading and trailing spaces are removed (pass: `48000`, ` 48000 `, `01`; fail: empty, `+2`, `-1`, `1.0`, `1e0`, `48,000`). A failing field gives "Settings problem. {Field} must be a whole number, written with digits only." from `Messages` and no request is made. Digits of any length are sent as an exact whole-number token and never narrowed by the viewer. Everything else (the tempo, the note, the meter, the grouping, the values) is sent as typed, with the tempo text not trimmed, and judged by the engine; in U1 a value outside the two cases comes back as `not-yet-supported`.
- **Typing:** a typed +, − or 0 goes into the field and never zooms the view (the keys are not handled while a settings field has focus). The typed text is never lost on an error.
- **Update grid:** stays enabled and keeps the browser's keyboard focus while a request is pending and after any answer (BR7.3, BR7.4).

## GridSession

- **State:** the latest sequence number, the pending sequence number (none or one), the displayed grid with the request that produced it (empty at first), the fixed row set (divisions 2 to 6) and the status line.
- **Actions:** every Update grid press takes the next sequence number. With readable fields it sends the request through the bridge and shows "Updating grid..."; with an unreadable field it shows the settings problem, makes no call and supersedes any pending request, so that its answer will be ignored while the displayed grid stays.
- **On an answer:** if its number is not the latest, ignore it. A result replaces the displayed grid and shows "Grid updated."; whether the built request differs from the previous displayed request (whole numbers by value, the tempo text as typed) is reported to `Navigation` and `TimelineView` so they can clear the selection, reset the tick focus and return the viewport to Fit range. An error leaves the displayed grid unchanged and is handed to `Messages` (BR7.3, BR7.4).
- **Source of the displayed grid:** `live` only (U7 adds recorded). The bridge in U1 takes text only.
- **Bridge failure (added in NFR Design):** the bridge call goes through one guard, and a failed start or a trap counts as the error answer for the submission that made the call, so a stale submission's failure is ignored like any stale answer. A failed WebAssembly start (rule `wasm-start-failure`) or a trapped call (rule `engine-failure`) is shown as an `internal-failure` error through `Messages`, leaves the displayed grid and selection as they are, and latches the bridge as failed: later submissions show the same error without calling the bridge until the page is reloaded. The guard builds the error for a failed start, because a bridge that did not load cannot return one. The latch is one extra piece of `GridSession` state (scenario S25 is its first case); the wording for a latched failure is proposed in `../nfr-design/reliability-design.md` for the owner to confirm.

## Messages

- **State:** one line: an engine error ("message first, then code": for example `This build supports only 120 quarter-note BPM, 4/4 and 48000 Hz from bar 1 with the first-slice division sets. (not-yet-supported)`), a settings problem, or a short status such as "Grid updated.".
- **Rules:** the wording is the one list in BR6.1; loading and error text is announced as text and never shown by colour alone; the line is replaced by the next message, and a successful update replaces it with "Grid updated.". While a request is pending the line reads "Updating grid...".
- **Not in U1:** the selection-cleared notice input (U5 owns it; U6 supplies the notice), the labelled previous result and the other update states.

## TimelineView

- **State:** a `Viewport` (origin always the range's first frame; visible span between the first beat's length and the whole range's length) and what it draws from `GridSession` (the ruler and the positions) and from `Navigation` (the tick focus and the selection).
- **Draws:** the pinned ruler (bars and beats); five rows labelled "1/2 beat" to "1/6 beat"; one tick per position on each row that reaches it, at the same horizontal position on every such row; the focus bracket and the selection marker from the state it is given (BR7.5, BR7.9).
- **Actions:** Zoom in (halve), Zoom out (double), Fit range, each clamped between the first beat and the whole range (BR7.6). It answers which ticks are visible.
- **Pixels:** positions come from the exact offset from the viewport origin, never from a rounded absolute position (BR7.7).
- **Hit testing:** a click is reported to `Navigation` as a tick of a row (the nearest within 8 CSS pixels) or as no hit.
- **Not in U1:** pointer pan and zoom, the scrollbar, single-frame zoom, density bands, unavailable spans, Add and Remove row.
- **Draw count (test and measurement build only):** in the test and measurement build, the timeline element exposes a read-only count of completed grid draws as a plain attribute, so the frame-rate script and the viewer tests can tell when a redraw has finished. The shipped viewer does not carry it (owner decision at Infrastructure Design), and it does not affect what the person sees.

## Navigation

- **State:** the `TickFocus` (a row and a position, or none) and the `Selection` (a position and its reaching divisions, or none), kept separate from each other and from the browser's keyboard focus.
- **Keys (timeline focused):** when the timeline gains the browser's keyboard focus, a stored tick focus is kept if its tick is visible, otherwise it moves to the first visible tick of its row, and with none stored it lands on the first visible tick of the first row (frame 0 on 1/2). Left and Right move along the focused row and stop at the ends; Up and Down move to the adjacent row without wrapping (to the same exact position if it exists, otherwise to the row's first visible tick); Enter selects the focused tick. A tick is visible in the half-open interval from the viewport origin up to but not including origin plus the visible span (BR7.9, BR7.8). The focused tick is drawn with a bracket, the selected one with a marker, and one that is both as [X].
- **Pointer:** a click selects the reported tick (the earlier one if two are equally near), moves the tick focus to it and gives the timeline the browser's keyboard focus.
- **Reconciliation (BR7.4):** after a successful answer to a changed request, clear the selection and reset the stored tick focus, without moving the browser's keyboard focus; if the timeline holds the browser's keyboard focus at that moment, set the tick focus at once to frame 0 on the 1/2 row. After an error, a stale answer or an answer to an identical request, change nothing. After a zoom, keep the tick focus if its tick is still visible, otherwise move it to the first visible tick of the same row; the selection is kept.
- **Not in U1:** shortcut keys (+, −, 0, Shift and arrows, Home, End), panning to keep the focus in view, the label and status fallback and the unavailable-span stops (U6).

## Inspector

- **Reads:** the selection and the tick focus.
- **Shows (BR7.10):** with nothing selected, "Nothing selected yet. Select a tick on the timeline, or move focus to the timeline and press Enter."; otherwise the bar, the beat and the fraction of the beat, the exact position, the elapsed time as an exact fraction of a second with its decimal in milliseconds, the frame (or the two frames for a position between frames), and the divisions that reach it. A focus line states in text which tick is focused. Selecting the 1/6 tick reports frame 4,000 and the 1/5 tick frame 4,800.

## Interaction flows

| Flow | Steps |
|------|-------|
| Open | The viewer shows the pre-filled settings, "No grid yet" and "Nothing selected yet" (W6) |
| Update | Choose Update grid; the request is built and sent; the answer replaces the grid or shows one error line (W7) |
| Zoom to the first beat | Press Zoom in three times from the two-bar overview (W9) |
| Select by click | Click the 1/6 tick, read frame 4,000; click the 1/5 tick, read frame 4,800 (W10) |
| Select by keyboard | Tab to the timeline (frame 0 on the 1/2 row); Down three times to the 1/5 row; Right to frame 4,800; Enter reads frame 4,800; Down once, Right to frame 4,000; Enter reads frame 4,000 (W11) |
| Click then keyboard | Click the 1/6 tick (frame 4,000); Up lands on frame 0 of the 1/5 row; Right to frame 4,800; Enter reads frame 4,800 (W11) |

## Accessibility basics included in U1

- Every function (the settings, Update grid, the zoom controls, tick focus and selection) works by keyboard. Focus is visible on every control, and the focused tick and the selected tick look different.
- Status and selection are never shown by colour alone; the inspector and the status line are text.
- The full accessibility set (the skip link, the landmarks check, hover content parity, reduced motion and the checklist) is built with U5 and U6.

## Assumptions & Open Questions

- The inspector layout and the exact wording of its lines follow the refined mockups; U1 builds the basic version. [MCK] [assumption]
- The bar-count limit N is decided in browser design before U5; U1 has no upper bound check on Bars to show. [REQ]
