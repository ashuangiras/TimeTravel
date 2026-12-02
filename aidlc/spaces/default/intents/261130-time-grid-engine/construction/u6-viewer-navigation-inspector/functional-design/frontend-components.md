# Frontend Components — u6-viewer-navigation-inspector

The components of Bolt 6: who owns the focus, the selection, the keys and the inspector text, what they read from U5, what they call, and how the page connects them. The behaviour, rules and numbers are in `functional-spec.md` (rule ids K, F, N, P, Z, S, I, H, A refer to it). Terms such as component, props, tab stop and live region are explained in the Glossary of `../../../inception/refined-mockups/mockups.md`.

## Sources

- **FS** `functional-spec.md` (this folder); **FDQ** `functional-design-questions.md`; **U5FC** `../u5-viewer-session-and-timeline/functional-design/frontend-components.md` ("Read model for U6", "Events between components", and note C1, which lets U6 add fields); **RM** `../../../inception/refined-mockups/` (`interaction-spec.md` component specifications for Timeline and Inspector, `accessibility-checklist.md`); **DD** `../../../inception/domain-design/components.md` (`Navigation`); **UW** `../../../inception/units-generation/unit-of-work.md` (U6).
- **Code:** `crates/timetravel-viewer-core/src/` (`navigation.rs`, `viewer.rs`, `inspector.rs`, `session.rs`, `viewport.rs`, `drawing_plan.rs`, `message.rs`, `hit.rs`) and `crates/timetravel-viewer/src/` (`app.rs`, `pointer.rs`, `draw.rs`) on `main` at `f2c94bf`.

## Where the code lives

| Crate | Holds | Tested |
|-------|-------|--------|
| `timetravel-viewer-core` (no browser; native tests) | every decision of U6: the stops and their order, the focus and its snapshot, the pending move, the reveal arithmetic, the key map, the selection decision and its texts, the focus-line function | natively, tests first |
| `timetravel-viewer` (Leptos page and Canvas 2D) | the key and blur handlers, the live region, the unverified lines, the hover preview element, the call to `retry_pending` after each applied answer, turning the focus mark into canvas calls | the page build, headless-Chrome checks written as each interaction is built, and the manual checklist |

The page holds no rule: it passes events in and shows what comes out.

## Component hierarchy

```
App (page)
|- SkipLink                          Enter -> Navigation.skip_to_timeline()
|- ... (U5 components)
|- TimelineView (U5)                 draws focus mark, selection marker, guide line from supplied state
|   |- key handler                   passes handled keys to Navigation; stops the default action only for handled keys
|   |- blur / focus handlers         Navigation.focus_gained() / focus_lost()
|   `- HoverPreview (U6)             one small DOM element, aria-hidden, never live
`- InspectorPanel (U6)               h2 "Selected tick": the selected tick's lines, the unverified lines, the focus line (live)
```

## Components

### Navigation  [FS K, F, N, P, Z, S]

State (in `viewer-core`, `navigation.rs`; every field is read only outside `Navigation`):

| Field | Meaning |
|-------|---------|
| `browser_focus` | the timeline holds the browser focus |
| `focus: Option<Focus>` | `Focus { stop, snapshot }`; `stop` is `Tick(TickRef)`, `Span { division, bar, group }` or `Status { division }`; `snapshot` holds the division, the exact position (a span's start and end), the anchor and the focus-line text |
| `selection: Option<Selection>` | `Selection { position, pin, shared_by, unverified }`; `unverified` is a flag; the rows and `UncheckedReason`s are derived from the read model each time (S4) |
| `pending: Option<PendingMove>` | at most one; `{ direction, from, target_bar, action, failure_serial }`; `target_bar` can be re-targeted by `retry_pending` (N3) |
| `action` | a counter used by N3; the row-set number is read from `model.rowset()`, never copied |
| `last_blocked` | `None`, or the last `(division, status text)` announced by N7, for repeat suppression |
| `hover` | `None`, or the hit under the pointer, for the preview only |

Operations (pure; each returns what changed so the page can update the live region and the pin):

| Operation | Input | Effect |
|-----------|-------|--------|
| `key(press, model, view_ops)` | a key with its modifiers | handled or not (K1, K2); exactly: Left, Right, Up, Down, Enter, `+`, `-`, `0` (and `=` and the keypad forms), Shift+Left, Shift+Right, Home, End |
| `focus_gained(source, model, view_ops)`, `focus_lost()` | browser focus events; `source` is keyboard or pointer | F5, F6 (a view reveal only for the keyboard) |
| `skip_to_timeline(model, view_ops)` | Enter on the skip link | K3 |
| `click(hit, model, view_ops)` | a `Hit` from U5 | H1 |
| `retry_pending(model, view_ops)` | called by the page after every applied or failed answer and every view change | completes, waits, or drops the pending move (N3) |
| `refresh_selection(model)` | called by the page after every applied or failed answer | decides the selection again by S3 (a failed membership query pushes no event) |
| `on_event(event, model)` | `SettingsApplied`, `RowsAdded`, `RowsRemoved`, `MembershipChanged` | S2, S3; returns the notice and the announcement, if any |
| `view_changed_by_other()` | wheel, drag, scrollbar, Zoom and Fit buttons | invalidates a pending move (N3) |

Reads (read model, U5 plus the additions below): `rows`, `loaded`, `visible_ticks`, `tick`, `membership`, `membership_state`, `row_state` (per-segment `RowPlan`), `spans`, `range`, `frames_per_bar` (U5), and **added by U6**: `stop_after`, `stop_before` (with an `inclusive` flag; a tick or span, `Beyond { wanted_bar }`, `Blocked` or `RangeEnd`; from a status stop the anchor is an inclusive origin and an unheld bar is never skipped), `spans_between`, `status_text(division, Option<bar>)`, `failure_serial()`, `failure_covering(division, bar)` (window failures only; the greatest covering serial), `load_outstanding(division, bar)`, `unchecked_reason`, `rowset`.

Calls (U5 view operations, all exact and clamped): `zoom_at`, `pan_quarter`, `home`, `end`, `fit_range`, and **added by U6**: `reveal(point, margin_px)` and `reveal_span(start, end, margin_px, forward)`. Calls to U5 session: `set_pin(Option<TickRef>)`. U5's `Hit::Span` gains the span's `bar`.

Supplies: to U5's drawing input the focus mark and the selected tick (U5 T9); to U5's messages the `SelectionNotice` (now with `Unverified { rows }`), the announcement texts (I3) and the N7 status `Message::blocked_move(division, text)`. `key` and `retry_pending` return that message (or none) with their other results; the page adds it to the message list so U5's `MessageBoard` shows it in the polite region (functional-spec.md N7 says how it shares a batch and when it is suppressed).

### InspectorPanel  [FS I1 to I4, A1]

| Part | Content |
|------|---------|
| Selected tick | U1's lines (bar, beat and fraction; exact position; elapsed time; frame or "Between frames X and Y"; shared by); the empty text from the notice (M2); the **unverified lines** (I3) under the tick's lines when the selection is unverified |
| Focus line | the polite live region; text from the focus snapshot and the selected flag (I2); written only when it changes (A1) |
| Hover | none: the hover preview is a separate element |

`readout(model, navigation)` stays a pure function returning `Readout { selected, unverified, focus_line }`; the page renders it. The panel is a labelled region under an h2 "Selected tick", fixed at 132 CSS pixels high so selecting never resizes the timeline (U1 interaction spec); the unverified lines fit inside that height and scroll inside the region if a long row list needs more.

### HoverPreview  [FS H2, I4]

One DOM element beside the canvas: `aria-hidden="true"`, `pointer-events: none`, never a live region. The page asks `hit_at` once per animation frame while the pointer moves with no button down and shows `I4`'s text next to the pointer for a tick or a span; it hides on leave, press, key, wheel and scroll. It changes no focus and no selection and writes nothing to the message list.

### Page wiring

- **Key handler** on the canvas: reads `key`, `shiftKey`, `ctrlKey`, `metaKey`, `altKey`; hands a handled press to `Navigation`; stops the default action only when handled. Keypad keys and `=` are mapped in the page's key table (K1). Settings fields and buttons never reach it (K2).
- **Focus and blur** on the canvas call `focus_gained` and `focus_lost`.
- **After every applied or failed answer** (U5's `Applied`/`Answered`) the page runs U5's planner, then `retry_pending`, then `refresh_selection`, in that order, once per animation frame (U5's scheduler). The page also runs `retry_pending` **once more right after the move's own reveal** (N2, scenario 19a), because the reveal changes the view and so the plan; a bar not yet in the plan then becomes `Waiting` with a load outstanding, or the move exits as a stalled wait.
- **Events from U5** (`SettingsApplied`, `RowsAdded`, `RowsRemoved`, `MembershipChanged`) are drained by the page each frame and given to `on_event`; the returned notice goes to Messages and the pin to U5.
- **Live region**: the focus line element is written only when `Readout.focus_line` differs from what is shown and the cause is a landing or a selected-state change (I2, A1).

## Events between components

| From | To | What |
|------|----|------|
| Page (key, blur, click, hover) | Navigation | key presses, focus events, `Hit` values, view-changed-by-other |
| TimelineView (U5, `pointer.rs`) | Navigation (through the page) | `Hit::Tick`, `Hit::Span`, `Hit::RowLabel`, `Hit::None` (click); a hover hit (new, once per frame) |
| GridSession (U5) | Navigation | `SettingsApplied`, `RowsAdded`, `RowsRemoved`, `MembershipChanged` and the read model |
| Navigation | U5 view operations | `zoom_at`, `pan_quarter`, `home`, `end`, `fit_range`, `reveal`, `reveal_span` |
| Navigation | GridSession | `set_pin` |
| Navigation | Messages | `SelectionNotice`, the unverified announcement, the selection-cleared announcement, the blocked-move line (queued and appended at the end of the frame's batch, N7) |
| Navigation | TimelineView (drawing input) | the focus mark and the selected tick |

The reverse direction does not exist: no U5 module imports `Navigation`. The plain values both sides use (`TickRef`, `SelectionNotice`, the focus mark, `UncheckedReason`) live in `viewer-core` modules that U5 owns, so there is no cycle.

## Existing tests that change

| Test file | Why |
|-----------|-----|
| `crates/timetravel-viewer-core/tests/navigation.rs`, `viewer.rs`, `inspector.rs` | the interim port is replaced by the new `Navigation`; U1's expectations (the keys, the Q9 path, the click tolerance, [X], the focus line) are kept with the same assertions; row identity is by division |
| `.../tests/session.rs`, `.../tests/membership.rs`, `.../tests/timeline_state.rs` | the read-model additions and the notice with reasons |
| `.../tests/drawing_plan.rs` | the focus mark has three shapes (tick, span, status) |
| `.../tests/settings_message.rs` | `selection_unverified` takes rows with reasons; each new text of I3 is pinned |
| `crates/timetravel-viewer/src/guard_check.rs`, `measure.rs` | unchanged unless the key handler or live region changes a counted draw |
| `measure/browser-checks.mjs` | the keyboard checks (A3, the Q9 path) keep passing; new checks are added as each interaction is built (see below) |

## Test plan summary (the detail is made in Code Generation)

| Area | Tests, first (pure logic) | Checks after (page, headless Chrome unless stated) |
|------|---------------------------|----------------------------------------------------|
| Keys and modifiers | the key table, Ctrl, Meta and Alt refused, `=` and keypad keys, typing in a field (scenarios 5 to 7) | the same on the real page: a key in a settings field changes nothing; a handled key stops the default action |
| Focus and snapshot | landing rules F6 and K3; snapshot survives eviction with no change in text (scenarios 1, 21, 22, 42); blur keeps focus | Tab, skip link, a long pan and eviction with the real worker |
| Moving along and between rows | N1 to N7 against a stub read model with `Beyond`, `Blocked`, `RangeEnd`; the reveal arithmetic (scenarios 8, 9, 13, 36, 43, 48, 49, 50, 51, 52); every blocked state and its one announcement, repeat suppression and the silent cases (19 to 19h, 44 to 52); invalidation by a changed update and by removing the focused row (17, 18: pure logic only, because the Update and Remove buttons blur the canvas first); Up and Down incl. spans and status (3, 34, 35, 43) | Right at a window edge on the real worker: waits, completes, slow answer, failed answer, superseding key, blur, wheel or drag during the load (13 to 16, 19, 20, 44); pointer-gained focus does not move the view (33b, 33d); a label click does not move the view (46) |
| Unavailable spans | the stops and their order; the two-span walkthrough with exact views (36); Enter does nothing (37); band at Fit (38) | the walkthrough on the real page, with the focus line read from the live region at each landing |
| View keys | `+`, `-` anchors incl. off-screen (8, 9), `0` (10), Shift+arrows, Home and End and both edges (11, 12) | AC7.3.3, AC7.3.4, AC7.3.5 by keyboard only |
| Selection | S2 table; S3 with every U5 scenario 8 to 8e; unverified texts and one announcement (23 to 29); AC7.5.1 and AC7.5.3 (30 to 32) | remove rows with a selection; the unverified wording for the over-budget row (26); the unverified status with the live region's content counted |
| Inspector | I1, I2 and I3 texts each pinned by one test | the readout after each selection; the live region changes only when it should |
| Pointer | click on tick, span, label, none (41, 40); hover text (39) | hover preview shown, not announced (not in the accessibility tree), hidden on key and wheel |
| Accessibility | the focus line text for tick, span, status, none | manual checklist (AX items); VoiceOver, Safari and the three Firefox checks stay **unverified** until run |
| Pending move handoff (owner carry-forward) | the planner runs before every `retry_pending`; one press survives each stage of the load (planned, queued in the waiting slot, running, received but not applied) against a stub with a settable load stage; cancelled, superseded, blurred, view-changed and stalled moves cannot move focus, view or selection; the existing U5 loader is kept unchanged (scenarios 14, 15 to 18, 44, 48 to 52) | the real worker: a press while a window is queued behind another, and a press cancelled by a wheel turn |
| Announcement suppression (owner carry-forward) | a duplicate is suppressed only when a **newer window** failure covers the move's **current** target and already raised the alert; row, pin, membership, older and unrelated window failures leave the line eligible; the board update shows the line once in the last refresh of the frame (scenarios 19, 19g, 19h, 51) | the alert and the polite line in the live region; actual screen-reader behaviour stays **unverified** until tested |

## Assumptions & Open Questions

- See `functional-spec.md`, "Assumptions & Open Questions" (A1 to A10). A1 (which actions invalidate a pending move), A2 (a click on a row label), A3 (revealing an off-screen focus when the timeline gains the focus by the keyboard) and A4 (a blocked arrow move announces its reason once, N7) were decided by the owner on 2026-12-02; none changes a component boundary. Navigation keeps one more small piece of state for N7: the last `(division, status text)` announced.
- **C1.** The read-model additions, the viewport `reveal` operations, the focus mark in the drawing input and the changed notice are made in U5's modules in Code Generation, tests first; no U5 behaviour changes except what "Existing U1 and U5 behaviour that changes" in the spec lists.
- **C2.** The hover preview is a DOM element, not a canvas shape, so it is outside the accessibility tree by construction; the drawing plan gains no hover shape.
