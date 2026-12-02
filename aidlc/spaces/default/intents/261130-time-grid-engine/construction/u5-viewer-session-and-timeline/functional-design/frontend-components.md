# Frontend Components — u5-viewer-session-and-timeline

The components of Bolt 5, their state, the events between them, the form checks and the connection to the engine bridge. The workflows, state transitions and numbers are in `functional-spec.md` (rule ids S, U, R, W, T, M refer to it); this file says who owns what. Terms such as component, props, tab stop and live region are explained in the Glossary of `../../../inception/refined-mockups/mockups.md`.

## Sources

- **FS** `functional-spec.md` (this folder); **FDQ** `functional-design-questions.md`; **RM** `../../../inception/refined-mockups/` (`interaction-spec.md` component specifications, `accessibility-checklist.md`, `design-system-mapping.md`); **DD** `../../../inception/domain-design/components.md` (`SettingsForm`, `GridSession`, `Messages`, `TimelineView`); **UW** `../../../inception/units-generation/unit-of-work.md` (U5).
- **Code:** `crates/timetravel-viewer-core/src/` and `crates/timetravel-viewer/src/` as left by U1 to U4.

## Where the code lives

| Crate | Holds | Tested |
|-------|-------|--------|
| `timetravel-viewer-core` (no browser; native tests) | all decisions: settings checks, the estimate and planner, tiles, the row list, the viewport maths, message text, the row states, the drawing plan (a list of shapes, not pixels) | natively, tests first |
| `timetravel-viewer` (Leptos page and Canvas 2D) | the page structure, event handlers (pointer, wheel, keys, buttons), turning the drawing plan into canvas calls, the bridge call | the page build, the manual checklist and the compiled-bridge Node checks |

The page holds no rule: it passes events in and draws what comes out.

## Component hierarchy

```
App (page)
|- SkipLink                         first Tab stop
|- header landmark: h1 "TimeTravel"
|   `- SettingsForm                 h2 "Timeline settings"; Update grid
|- main landmark
|   |- StatusArea (Messages)        polite status + alert; the "Previous result" label text
|   |- TimelineControls             region "Timeline controls": Zoom in, Zoom out, Fit range, Add field, Add
|   |- RowLabels                    one label + Remove button per row (real buttons, outside the canvas)
|   |- TimelineView                 h2 "Timeline"; one canvas; scrollbar; single-frame inset (h3)
|   `- InspectorPanel (U6)          h2 "Selected tick"; focus line live region
`- GridSession                      no markup; holds the state of "State of the viewer"
```

## Components

### SettingsForm  [FS S1 to S5, U1]

| Prop or state | Meaning |
|---------------|---------|
| `fields` (state) | Tempo, Counts, Meter, Grouping, Sample rate, Start bar, Bars to show |
| `invalid` (state) | the first invalid field, if any, and its message |
| `pending` (prop from GridSession) | text on Update grid ("Updating ...") |
| event `submit` | Update grid chosen: `GridSession.update(fields)` |

Form checks (all at submit, never while typing): Start bar digits, 1 to 1,000,000 (S2); Bars to show digits, 1 to 1,000 (S3); Start bar plus Bars to show ending at bar 1,000,000 or earlier (S3b); Tempo, Counts, Meter, Grouping and Sample rate as U1 (`SettingsDraft::build_request`). Checks return the first problem by field order (S1) with a message naming the rule. The button is never disabled. The message sits under the settings bar as an alert, linked to the field by `aria-describedby`, and the field carries a text marker ("Problem:"). Focus goes to the field.

### GridSession  [FS U1 to U5, R1 to R7, W1 to W8, W5b]

State: `applied`, `rows` (0 to 12), `tentative`, `epoch`, `rowset`, `updates` (numbered, may overlap), `fetch` (at most one live window, row or membership fetch), `failed`, `suppressed`, `members` (the selected position's per-row membership status), `tiles` (at most 8), `previous`, and `pin` (the selected tick U6 reports, read only). Operations (pure, in `viewer-core`):

| Operation | Inputs | Result |
|-----------|--------|--------|
| `update(fields)` | the checked settings | the numbered request for the first window (superseding fetches and a tentative row), or the problem |
| `add_row(text)` | the text typed | a refusal message, `Wait`, or `Added { fetch: Option<Request> }` |
| `remove_row(division)` | the division | `Wait`, or the new row list and the event `RowsRemoved { division, remaining }` for U6; supersedes a background fetch (R3) |
| `plan(view, track, tiles, rows, pin, failed)` | the wanted view | `Reuse` or `Fetch(request)` plus the state of each row (W2, W3) |
| `answer(number, epoch, bridge_answer)` | the engine answer | `Discarded`, `Applied` (with `SettingsApplied { changed }`), `FailedKeepingPrevious`, `TileStored`, or `FetchFailed` (recorded in `failed`) |
| `evict()` | tiles | the dropped tile, never the pinned one (W7) |
| `membership_state(position, division)` | a selected position and a division | `Reaches`, `DoesNotReach` or `Unverified`, from the engine's own answers (the pinned tile's membership list, or a single-row membership query); never computed by the viewer (R4) |

Events U5 reports to U6: `SettingsApplied { changed }`, `RowsRemoved { division, remaining }`, `RowsAdded { division }` and `MembershipChanged { rowset }` (a status in `members` changed, R4; U6 ignores one with an older row-set number, R4a). U5 never reports tile loads or evictions.

`Bridge` trait (U1) keeps its three answers (`Document`, `StartFailed`, `Trapped`); its request gains the first bar, the bar count and the division list. A trapped or failed-to-start bridge is the latched failure of U1: after it, no further request is sent and the latched wording is shown. Estimates are computed in the planner and a request over P is never built (W8).

**Read model for U6** (what U6's Navigation may ask of the loaded tiles; all read-only, all exact): `rows()` (the committed divisions in order); `loaded(division, bar)`; `visible_ticks(division, view)`, the loaded ticks of a row in the visible span, in order; `tick_after(division, position)` and `tick_before(division, position)`, the neighbouring loaded tick, or `Beyond` when the neighbour is outside the loaded tiles (U6 then asks the planner's view to move and waits, it never guesses); `membership(position)`, the divisions of the loaded rows that have a tick there, from the engine's lists; `membership_state(position, division)` (above); `row_state(division)` (the T1 state and text); `spans(division)`, the unavailable spans of a row; `range()` and `frames_per_bar()` (`L`) from a loaded tile.

### Messages  [FS M1 to M4]

One list of entries: kind (`Status` polite, `Alert`), text, and an optional field. Inputs from `GridSession` (updating, updated, failed, row events, window events, previous result) and from U6 (`SelectionNotice`: `None`, `RowRemoved`, `SettingsChanged`). Constants stay in `message.rs`; the new texts (the settings rules S2, S3 and S3b, the R1 refusals, the wait message, the W3 over-budget texts and the W7 text, the fetch status) are added there with one test each that pins the wording. No U5 code announces on timeline focus (M3).

### TimelineControls and RowLabels  [FS R1 to R7, T6]

| Control | Event | Behaviour |
|---------|-------|-----------|
| Zoom in, Zoom out | click, Enter, Space | `Viewport.zoom_at(±1, anchor = focused tick or centre)` |
| Fit range | click | `Viewport.fit_range()` |
| Add field, Add | Enter in the field, or click | `GridSession.add_row`; message from R1 on refusal; stays focused (R2) |
| Remove (per row) | click, Enter, Space | `GridSession.remove_row`; focus per R5; accessible name "Remove 1/5 beat row" |

Add and Remove stay enabled and focusable; while an update is pending or a row fetch is in flight, activating one announces the wait message and changes nothing (R6); background pan and zoom loads do not block them. The Add field is labelled "Add row 1/".

### TimelineView  [FS T1 to T12]

| Part | Owner | Notes |
|------|-------|-------|
| `Viewport` (`viewport.rs`) | U5 | exact `origin` and `visible_span` (`Ratio`); `zoom_at(anchor, ±1)`, `pan_by(dx_px)`, `pan_quarter(±1)`, `home`, `end`, `fit_range`; clamps on both edges and an overflowing step leaves the view unchanged (T5); the floor (T7); the whole track width (rounded down). Pixel = `(position - origin) / span * track`, subtraction first (T8) |
| `RowState` | U5 | `Ticks`, `Dense`, `Unavailable { spans }`, `Waiting`, `LoadFailed`, `OverBudget { kind: TooBigOnItsOwn or LeftOutForNow or TooMuchOpen, text }` for each row and bar span (T1) |
| Drawing plan | U5 | a list of shapes: ruler marks, ticks, bands, hatched spans, dotted baselines, the border and the label when `previous`, the scrollbar thumb; plus the supplied focus bracket, selection marker, guide line (T9) |
| Canvas | page | draws the plan; named "Timeline" with `aria-describedby` pointing to the instructions text; one Tab stop; reports pointer, wheel and key events and the track width |
| Scrollbar | U5 | the formulas of functional-spec.md T11 (thumb `max(24 px, track × span ÷ range)`, travel `track − thumb`, thumb start `travel × offset ÷ (range − span)`, thumb drag factor `(range − span) ÷ travel`, a click on the track pages by one visible span toward the click); not a keyboard stop |
| Single-frame inset | U5 | h3 "Single-frame zoom", shown at the floor (adjacent frames at least 24 px apart): one mark per frame in view, labels by the T7 rule, and the ticks at their frames (T7) |

Pointer handlers: `pointerdown` starts a gesture, `pointermove` sends `dx` in whole CSS pixels, and `pointerup` ends it as a **drag** (moved 4 px or more: pan, no hit) or a **click** (less than 4 px: the hit test of T12 runs once and the event is published); `pointercancel` ends the gesture with no hit; `wheel` sends one step per notch (the default page scroll is prevented only over the canvas); a click or drag on the scrollbar uses the T11 rules. A click on a row's label is a DOM event and publishes `Hit::RowLabel`; the Remove button on the label publishes no hit. TimelineView **publishes** `Hit::Tick`, `Hit::Span`, `Hit::RowLabel` and `Hit::None` to a handler registered at set-up (contract H2); the page's set-up connects it to U6's `Navigation`, and TimelineView never calls U6. **U5 adds no key behaviour.** Every shortcut and its focus-only rule belong to U6's `Navigation`, which calls U5's operations `zoom_at`, `pan_quarter`, `home`, `end` and `fit_range`. Until Bolt 6, U1's `Navigation` and `ViewerState` are ported by U5 onto the Read model for U6 with behaviour unchanged (see the functional spec, "Existing U1 behaviour that changes"), and the page passes the canvas's key events to that port.

Accessibility pattern [FDQ Q6]: the canvas is one element with the accessible name "Timeline" and an instructions description (arrow keys move, Enter selects, + − 0 zoom and fit, Shift+arrows pan, Home and End go to the range edges). It is not a live region. The focus line in the inspector is the polite live region and changes only when focus moves (M3). Rows and buttons outside the canvas are real controls. The waiting, over-budget and dense states are in the row label's accessible description and the status text. VoiceOver, Safari and the three Firefox checks stay unverified until run.

## Events between components

| From | To | What |
|------|----|------|
| SettingsForm | GridSession | `submit(fields)` |
| TimelineControls | GridSession, Viewport | `add_row`, `remove_row`, zoom, fit |
| TimelineView | Viewport | drag dx, wheel step at x, scrollbar move |
| TimelineView | its subscribers (U6's `Navigation`, wired at set-up) | `Hit::Tick`, `Hit::Span`, `Hit::RowLabel`, `Hit::None` (T12) |
| Viewport | GridSession | `view_changed(view)` (the planner runs, W2) |
| GridSession | Messages | status and alert entries |
| GridSession | TimelineView | the tiles, the row states, `previous` |
| GridSession | U6 Navigation (events) | `SettingsApplied { changed }`, `RowsRemoved`, `RowsAdded`, `MembershipChanged`; the read model above |
| U6 Navigation | TimelineView, Messages, GridSession | focus, selection, `SelectionNotice`, the pinned position (read only); calls the Viewport operations |

The reverse direction does not exist: no U5 module imports U6 code. The plain values both sides use are defined in U5's `viewer-core` module so U6 can use them without a cycle: `TickRef { coordinate: PositionKey (the engine's bar, beat span and fraction, as in U1's `grid.rs`), division: u32 }` (the pinned and focused tick; its pixel position comes from the engine's `time`, never from a viewer conversion), `SelectionNotice { None, RowRemoved, SettingsChanged }`, and the events above.

## Existing tests that change

| Test file | Why |
|-----------|-----|
| `crates/timetravel-viewer-core/tests/viewport.rs` (25 uses) | origin that moves; zoom anchored on a position; clamping; the floor |
| `.../tests/layout.rs` | height depends on the number of rows (0 to 12) |
| `.../tests/grid.rs`, `.../tests/viewer.rs`, `.../tests/navigation.rs`, `.../tests/inspector.rs` | rows are a list, not the constant `ROW_DIVISIONS`; the viewer state holds tiles; the supplied-state tests keep working |
| `.../tests/session.rs`, `.../tests/settings_message.rs` | requests carry a first bar, a bar count and a division list; the three new settings rules and wording |
| `crates/timetravel-viewer/src/guard_check.rs` | the guard checks the new draw path the same way |
| `crates/timetravel-viewer/src/measure.rs` and the measurement helpers it uses | row height, row count and the zoom floor change |
| `measure/browser-checks.mjs` (checks A1 to A4 and Z1, the fixed pixel constants for the row height and label width, the "three Zoom in presses reach the first beat, a fourth changes nothing" assumption) and the README browser-check lines | the floor, the row height (0 to 12 rows) and the grid model change; the checks are rewritten with the page |
| `crates/timetravel-viewer-core/tests/common` | helpers that load the fixtures as a whole `DisplayedGrid` become tile loaders |
| key and click tests in `.../tests/viewer.rs` and `.../tests/navigation.rs` | kept and passing at the end of Bolt 5: U1's `Navigation` and `ViewerState` are ported onto the Read model for U6 with behaviour unchanged and the tests are fed by tile-loading helpers; U6 later replaces them. U5 adds no key tests |

## Test plan summary (the detail is made in Code Generation)

| Area | Tests, first (pure logic) | Checks after (page) |
|------|---------------------------|---------------------|
| Settings | each S rule, wording, focus target, 0 and 1,001 | keyboard-only AC7.1.3; Tab order |
| Estimate and planner | upper-bound property against the 821-request matrix; scenarios 1 to 5, 8 to 8e, 16 to 18, 21, 25 to 27 and 29; the call that cannot be interrupted (W5c: its result is discarded and the next fetch takes the next slot); reuse; follow-up requests when the visible span does not fit one window; coalescing; stale and superseded answers (update, row change); a failed request is not retried however the view moves; eviction with every tile in view; an over-budget eligible row sends no request once the fitted rows are held; pinned tile and membership queries; `membership_state` against the engine's lists (including a group where a division is unavailable); the range extent `B × L` against the engine for the matrix; the last permitted window at bar 1,000,000 (scenario 18) | measured response sizes for scenarios 1 to 5 |
| Rows | R1 to R7 including the 12-row cap and the wait message | focus after Remove; AC7.2.2 path |
| Viewport and scrollbar | exact origin far from zero; wheel anchor invariant; drag exactness and the clamp; both edges; overflow leaves the view unchanged; floor view of scenarios 19 and 19b (both ranges, and a wider track); scrollbar scenarios 20 and 20b; the hit tests and click-versus-drag cases of scenarios 22 to 24 | drag, wheel and scrollbar in current Chrome; Firefox where run |
| States and messages | all row states (ticks, dense, unavailable, waiting, load failed, over budget) are distinct in drawing plan and text; previous-result states; window statuses | density band and unavailable span views (AC7.2.3 drawing, scenarios 28 to 28e, verified by panning across the groups) |
| Accessibility | accessible name and description present; focus does not announce | manual checklist (AX items), VoiceOver and Safari marked unverified |

## Assumptions & Open Questions

- See `functional-spec.md`, "Assumptions & Open Questions" (A1 to A10); none of them changes a component boundary.
- **C1.** `TickRef`, `SelectionNotice` and the two events live in `viewer-core` and are shared with U6; U6's Functional Design may add fields. Confirm at U6.
- **C2.** The scrollbar is part of `TimelineView` (not a separate control); the Markdown sketches and the HTML mockup are made consistent in the page build, as the mockup carry-forward asks.
