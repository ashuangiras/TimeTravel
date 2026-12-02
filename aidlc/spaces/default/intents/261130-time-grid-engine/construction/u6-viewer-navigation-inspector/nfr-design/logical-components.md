# Logical Components — u6-viewer-navigation-inspector

The logical components of Bolt 6, where each NFR pattern lives, what depends on what, and what a failure in each can reach. U6 adds decisions and one measurement-only module; it changes none of U5's loader (the gate, the worker, the client core, the bridge module). Component numbers continue U5's list (LC29 to LC48).

## Sources

- **NFR** `../nfr-requirements/` (all four artifacts) and `performance-design.md`, `security-design.md` in this folder.
- **FD** `../functional-design/frontend-components.md` (component hierarchy, read-model additions, page wiring) and `functional-spec.md`.
- **U5** `../../u5-viewer-session-and-timeline/nfr-design/logical-components.md` (LC29 to LC48) and the code on `main`.

## Component inventory

| # | Logical component | Contains | Kind | Change in U6 | NFR patterns that apply |
|---|-------------------|----------|------|--------------|-------------------------|
| LC49 | Navigation | `navigation.rs` in `timetravel-viewer-core`: the key table, the focus snapshot, the pending move and `retry_pending` (outcomes `Completed`, `Waiting`, `Advanced`, `Exited`, `Dropped`), the reveal, the zoom anchors, the selection decision, `last_blocked` and the queued blocked-move line | Library (pure) | **Replaces** the interim port; U1's keyboard and click behaviour kept with the same assertions | Exact `Ratio` arithmetic (NFR1.1); key table (NFR10.3); bounded state (NFR10.7); determinism (NFR10.6); suppression (NFR10.5) |
| LC50 | Read-model additions | in `session.rs`, `tiles.rs`, `planner.rs`: `stop_after`, `stop_before`, `spans_between`, `status_text`, `unchecked_reason`, `rowset`, `failure_serial`, `failure_covering`, `load_outstanding`; the **window-failure map**, a U6 addition beside U5's failed set (it touches the `Purpose::Window` arm of `apply_failure` and the three clearing sites); the read-only `Outgoing::is_plain_window()` and gate-state accessors | Library (pure) | New, read-only over the tiles and the plan (the map is the one new piece of state) | On-demand binary search (NFR3.4); the engine as the only source (NFR2.1); bounded map and its three clearing points (NFR10.7); the injection's eligibility test (NFR10.8) |
| LC51 | Inspector and focus line | `inspector.rs`: the readout, the focus line, the unverified-selection texts, the status-stop words | Library (pure) | Extended | Plain text built from fixed words and engine values (NFR10.2); one announcement per change (NFR6.3) |
| LC52 | Announcement board feed | `message.rs`, `board.rs`: `Message::blocked_move`, the unverified and selection-cleared announcements, ordering inside a frame's batch | Library (pure) | Extended | Said once, deferred one frame when a selection announcement shares the batch (NFR6.3) |
| LC53 | Hit and hover | `hit.rs` (`Hit::Span` gains the bar), the hover value | Library (pure) | Extended | Sanitised pointer values (NFR10.4); hover not announced (NFR6.4) |
| LC54 | Page key, blur and hover handlers | in `app.rs`, `pointer.rs`: the key and blur handlers, the live region for the focus line, the hover preview element, the status-stop text outside the canvas, the call to `retry_pending` in the frame order | Page | Extended; holds no rule | Forwards little (security layer 1); frame order planner → retry → selection → draw (performance design) |
| LC55 | Scheduler frame order | `scheduler.rs`: width sync, the planner (`view_changed`) and `pump` when the plan flag is set, `retry_pending` when a move is pending and the plan flag was set or an answer was applied or failed, `refresh_selection`, one draw; the key handler calls `request_plan`; `received` and `applied` set a retry flag | Page | Changed to run `retry_pending` after the planner and to emit the new marks | One draw per frame (NFR4.1); planner before retry (NFR3.3, NFR10.6) |
| LC56 | Injection module | `#[cfg(feature = "measure")]` module in the page crate: `__ttInject` with `delayWindows`, `failNextWindow`, `holdApplied`, `clear`, `count`; the fixed refused fixture constant; the marks `tt:inject-held` and `tt:inject-released`; `__ttMeasure.gate()` | Measurement only | **New**; reached from `send` and `parsed`/`applied` in `scheduler.rs` | One-shot, kind-aware, non-latching, absent from the shipped build (NFR10.8, NFR4.4) |
| LC57 | Navigation marks | `tt:key-down`, `tt:move-started`, `tt:move-completed`, `tt:focus-frame` and the re-target counter in `measure.rs`; the focus-frame token | Measurement only | **New** | Five-phase latency (NFR3.3); focus-frame tied to the state change (performance design) |
| LC58 | Browser check and measurement scripts | `measure/browser-checks.mjs` (keyboard, focus line, announcement counts, scenario 36 on shipped controls, real-page scenarios with the injection), `measure/frame-rate.mjs` (workloads 5 and 6, U5's four re-run), a keyboard-latency script, `measure/cdp.mjs` (held-key helper with `autoRepeat`, the missing K1 keys), the native timing of the new searches | Scripts | Extended | NFR3.2, NFR3.3, NFR4.1 to NFR4.4, NFR6.1 to NFR6.7 |
| LC59 | Pre-merge command | `scripts/check.sh`: no new step; step 3's `MEASURE_NAMES` gains the ten new names and its presence-in-measurement-build control covers them | Script | Changed (one variable) | NFR8.4, NFR10.8 |
| LC60 | Documents | interaction spec and mockup notes where U6 settles them (the key map, the focus line wording, the status stop), `unit-of-work.md`, `components.md` | Documents | Updated in Code Generation | — |
| LC36, LC37, LC42 | Session, page and measurement layer of U5 | the session (`session.rs`), the page (`app.rs`, `draw.rs`, `pointer.rs`, `scheduler.rs`) and the `measure` code | Existing, shipped | **Extended** by LC49 to LC57 (the read-model additions and the `Outgoing::is_plain_window()` and gate-state accessors in the session; the handlers and frame order in the page; the new marks and the injection in the measurement layer) | as listed on those rows |
| LC35, LC38 to LC41, LC47, LC48 | U5's loader | the bridge gate, the page bridge client, the shim, the worker, the bridge module, the client core, the loader core | Existing, shipped | **Unchanged** (the owner's rule) | — |
| LC46 | Unchanged | The engine, `EngineApi`, the decoder, the contract crate, the command line tool, the recorded set, the local server | Existing | Unchanged | — |

**Which U5 components U6 extends:** LC50 extends LC29 (estimate and planner), LC30 (tiles) and LC36 (session); LC51 and LC52 extend LC33 (settings and messages); LC53 extends LC34 (hit test and drawing plan); LC58 extends LC43 (browser check and measurement scripts); LC59 changes LC44 (the pre-merge command); LC54 and LC55 extend LC37 (page); LC56 and LC57 extend LC42 (measurement layer).

## Dependencies between components

```
key event ─▶ LC54 (handlers) ─▶ LC49 Navigation ─▶ LC50 read model ─▶ tiles (LC30), plan (LC29), failure map
                    │                  │
                    │                  └─▶ LC51 focus line / LC52 board feed ─▶ live regions (LC54)
                    ▼
              LC55 scheduler: width → planner (view_changed) + pump (send) → retry_pending → refresh_selection → draw
                    │
                    ├─▶ U5 loader (gate → client → worker → bridge module)   [unchanged]
                    └─▶ LC56 injection, LC57 marks   [measurement build only, from send / parsed / applied / draw_now]
```

- `timetravel-viewer-core` depends on nothing in the page; every rule is tested natively (NFR8.1).
- `Messages` reads the selection-cleared and unverified inputs and does not depend on `Navigation` (the units-generation decision), so U5 builds and tests without U6.
- The injection and the marks depend on the page and are depended on by nothing in the shipped build.

## Failure domains and blast radius

| Domain | What can fail | Reaches | Contained by |
|--------|---------------|---------|--------------|
| Navigation (LC49, LC50) | A logic defect: a wrong stop, a move that never ends, a stale move acting | The focus, the view or the selection | Pure and tested first against a stub with a settable load stage; invalidation before any answer can act; no ping-pong; every retry has one outcome |
| A failed, late or cancelled load | An engine error, a slow worker, a view change during the wait | One pending move | The move is dropped or exits silently; the focus, view and selection are untouched; U5 shows its own text and alert once |
| The announcement feed (LC52) | A duplicate or hidden line | What a screen reader is told | Per-cause suppression; the line is appended in the frame's last refresh; counted by the scripted checks (screen-reader behaviour stays unverified) |
| The page handlers (LC54) | A wrong key forwarded, a field's key handled | One key press | K1 table; only a handled key's default action is stopped; typing in a field never reaches `Navigation` |
| Drawing (LC55) | A slow or failing draw | One frame | One draw per frame; the plan is a pure function of the state |
| U5's loader (unchanged) | A trap, a start failure, an over-size answer | The request in the worker, or the bridge if latched | U5's guard and latch; U6 only drops a move when the bridge has latched |
| Injection and marks (LC56, LC57) | A defect in a test hook | Measurement and correctness runs only | `cfg(feature = "measure")`; one-shot, kind-aware, non-latching; `count()` zero in every performance run; absent from the shipped build, proved by the marker check |

## Where the NFR patterns are not applied

- No cache, pool, queue, retry policy, circuit breaker or scaling design is needed: U6 holds no I/O of its own and sends no request (NFR3.1). The only retry is the pending move's pure `retry_pending`, which does no work between frames. [REQ NFR9]
- No separate scalability, reliability or observability design: U6 is a viewer unit with no service; bounded state, failed-load recovery and measurement evidence are in `security-design.md`, `performance-design.md` and `traceability.json`. [owner]

## Technology and quality-gate design

- **Code.** Rust in `timetravel-viewer-core` (decisions) and `timetravel-viewer` (page); Leptos on Canvas 2D; Trunk; no new crate or package (NFR9.1).
- **Tests first** for the pure logic (NFR8.1), including the stub read model with a settable load stage, planner-before-retry, the four-stage handoff, the suppression cases and the board update; page checks follow each interaction (NFR8.2) with the injection for the scenarios the page can reach.
- **Pre-merge.** `bash scripts/check.sh` gains no step (NFR8.4); the Chrome checks and measurements run at the checkpoint (NFR3.6).

## Page structure additions (what the NFR6 mappings point at)

| Element | Design | Serves |
|---------|--------|--------|
| Focus line | the polite live region beside the inspector, written only when the focus lands on a different stop or the selected state of the focused tick changes (A1) | NFR6.3 |
| Inspector | h2 "Selected tick" with the selected tick's lines and the unverified lines; the unverified-selection announcement is one polite message | NFR6.2, NFR6.3 |
| Status-stop words | spoken and shown outside the canvas ("No tick of this row is in view. Press Left or Right to move along the row."), never drawn on it | NFR6.2 |
| Hover preview | one element, `aria-hidden="true"`, `pointer-events: none`, removed on a key, a wheel turn and when the pointer leaves | NFR6.4 |
| Canvas | unchanged: one element, accessible name "Timeline", one Tab stop, not a live region; the description gains the key list | NFR6.1 |

## Decisions to confirm

| # | Decision | Where |
|---|----------|-------|
| 1 | `retry_pending` returns an outcome the page uses for marks, drawing and the announcement queue; the page holds no rule | LC49, LC54 |
| 2 | The planner runs before every retry; the frame order is width, planner, retry, selection, draw | LC55 |
| 3 | `tt:focus-frame` ends on the draw that shows the state change caused by the press (the completed move, or the resulting viewport), never on the loading frame | LC57, performance design |
| 4 | `delayWindows` holds delivery after the worker returns while the session still sees the request outstanding; `holdApplied` acts after receipt and before apply | LC56 |
| 5 | Two marks (`tt:inject-held`, `tt:inject-released`), `__ttMeasure.gate()` and `holdApplied` are added to the measurement names | LC56, LC59 |
| 6 | The window-failure map (one serial per failed window request) is a U6 addition beside U5's failed set, touching the `Purpose::Window` arm of `apply_failure` and the three clearing sites; a read-only `Outgoing::is_plain_window()` accessor (a boolean, so the private `Purpose` type is not exposed) and a read-only gate-state snapshot let the injection tell a pin fetch from a plain window and let `__ttMeasure.gate()` read the state; the core crate has no `measure` feature, so these are small shipped, behaviour-neutral additions | LC50 |
