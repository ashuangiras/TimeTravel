# Performance Design — u6-viewer-navigation-inspector

How a keyboard action runs through the viewer, where each mark of the five-phase latency split is emitted, how the measurement build's injection reaches the real request lifecycle, and the budget the design aims at. U6 adds no request type and changes neither the worker, the bridge nor the engine; it adds decisions (`Navigation`, the read-model searches) and a measurement-only injection. Nothing here is a merge gate.

## Sources

- **NFR** `../nfr-requirements/performance-requirements.md` (NFR3.1 to NFR3.7, NFR4.1 to NFR4.5, NFR5.x, NFR6.x), `security-requirements.md` and `tech-stack-decisions.md` in the same folder; **NQ** `nfr-design-questions.md` (Q1 to Q3, answered A) and the settled items at its head.
- **FD** `../functional-design/functional-spec.md` (K, F, N1 to N7, Z, scenarios 13, 14, 19, 48 to 52) and `frontend-components.md` (page wiring, read-model additions).
- **U5** `../../u5-viewer-session-and-timeline/nfr-design/performance-design.md` (the window request path, the marks and `__ttMeasure`) and the code on `main`: `crates/timetravel-viewer/src/scheduler.rs` (`pump`, `send`, `received`, `parsed`, `applied`, `draw_now`), `bridge.rs`, `measure.rs`; `crates/timetravel-viewer-core/src/session.rs`, `planner.rs`.

## The runtime path of a keyboard action on loaded data

1. The browser delivers a `keydown` to the canvas. The page's handler marks `tt:key-down` (measurement build) and passes the key, its modifiers and `repeat` to `Navigation` (K1, K2). Typing in a field never reaches it.
2. `Navigation.key` answers from loaded tiles: a stop search (`stop_after` or `stop_before`) reads each tile of the row with a binary search over its sorted tick array, merges the row's unavailable spans, and returns `Stop`, `Beyond`, `Blocked` or `RangeEnd` (N1). For a `Stop` it updates the focus snapshot (F3), computes the exact reveal with `Ratio` arithmetic (N4, NFR1.1) and returns what changed. No loop runs over all ticks of a row.
3. The handler marks `tt:move-started` (the press is finished, or a pending move is recorded) and calls the scheduler's `request_plan` (a reveal or a recorded move changes the view or what is wanted, so the plan flag is set and a draw is requested; a press that changes only the focus requests a draw alone). A press that landed at once arms the focus-frame token (below).
4. At the next animation frame the scheduler's `frame()` runs, in this order: width sync; if the plan flag is set, the planner (`ViewerState::view_changed`, which runs `replan` inside the session and may mark `tt:request-wanted`) and then `pump` (which only sends the request the planner wants, if the worker is free); then, if a move is pending and either the plan flag was set or an answer was applied or failed since the last frame (a retry flag set in `received` and `applied`), `retry_pending`; then `refresh_selection`; then one draw. The planner therefore has run **before** every retry: in the same frame when the plan flag is set (a view change), and, on a frame where only the retry flag is set (an answer was applied or failed), inside `answer_applied` itself, which runs the planner as it stores the answer, before that frame's retry. A move whose reveal has just changed the view therefore finds its load already planned (`load_outstanding` reads the live plan, NFR3.3). `Completed`, `Dropped` and `Exited` set the draw flag for the **same** frame, so phase E is at most that frame's draw and is not inflated; `Advanced` (a re-target whose reveal changes the view) sets the plan flag for the **next** frame, which is the Functional Design's retry after the move's own reveal.
5. `draw_now` draws once from the exact state and, if the focus-frame token is armed, marks `tt:focus-frame` and clears it.

A held key repeats step 1 to 3 once per event (about every 33 ms); each event replaces the pending move, nothing is queued and nothing is coalesced, so no press is skipped (NFR10.3). A frame never draws twice.

## The runtime path of a key press that waits for a window

```
tt:key-down ─A─ tt:move-started ─B─ tt:request-wanted ─C─ tt:applied ─D─ tt:move-completed ─E─ tt:focus-frame
   key handling      wait for the planner      the U5 load            U6 work after the response   drawing
```

| Phase | From → to | What runs | Emitted at |
|-------|-----------|-----------|------------|
| **A** key handling | `tt:key-down` → `tt:move-started` | the key table, `stop_after`, the pending move is recorded, the reveal of the neighbouring bar's edge (N2) | the top and the end of the key handler |
| **B** wait for the planner | `tt:move-started` → `tt:request-wanted` | the reveal has changed the view; the plan flag is set and `view_changed` (the planner) runs at the next frame and decides a window is wanted | U5's `planned()` in `pump` |
| **C** the U5 load | `tt:request-wanted` → `tt:applied` | the request is sent (`tt:request-sent`), the worker answers (`tt:response-received`), the answer is parsed (`tt:parsed`) and applied; unchanged from U5 | U5's marks in `scheduler.rs` |
| **D** U6 work after the response | `tt:applied` → `tt:move-completed` | the planner has already run (this frame's `view_changed`, or `answer_applied` for an applied answer) and `retry_pending` runs at the next frame's retry step; the read model now returns a stop; the focus moves and is revealed (N3, N4) | `retry_pending`'s `Completed` outcome, in the page after the call |
| **E** drawing | `tt:move-completed` → `tt:focus-frame` | the first draw that shows the completed focus move | `draw_now` |

A move that re-targets (N3, `Advanced`) goes through B and C again for each further bar. **Phase C of a re-target run is the sum of its `tt:request-wanted` → `tt:applied` pairs** (the `tt:applied` that ends the last pair is the one just before `tt:move-completed`), and B likewise; the number of re-targets is the `retargets` field of the detail of `tt:move-completed` (no new name, so no `MEASURE_NAMES` entry), and the report lists a run with a re-target apart from a run without. A run that exits or drops ends with no `tt:move-completed` and is listed apart (NFR3.3). The script checks that the marks of every counted run occur in the order above.

## What `tt:focus-frame` ends on

`tt:focus-frame` is tied to **the state change caused by the measured key press**, not to the next draw:

| Press | The measured state change | When the token is armed | The mark is emitted by |
|-------|---------------------------|-------------------------|------------------------|
| An arrow, Home, End or Enter that lands at once | the focus moved (or the selection changed) | in the handler, when the press has changed the state | the next `draw_now` |
| An arrow that **waits for a window** | the **completed focus move** | at `tt:move-completed`, **not at the press**: the loading frame, which may show the revealed view and the waiting rows, does **not** end the measurement | the first `draw_now` after `tt:move-completed` |
| `+`, `-`, `0`, Shift+arrows | the **resulting viewport** | in the handler, when the view has changed | the next `draw_now` (it shows the new viewport even if rows are still waiting) |
| A press that changes nothing (Enter on a span, `RangeEnd`) | none | never | none: the figure ends at the next animation frame and is reported as a no-op (NFR3.2) |

A draw always reads the current state synchronously, so the first draw after the token is armed necessarily shows the state change; a draw that happens before the token is armed cannot end the measurement. The token carries the key's sequence number so that a later press cannot be mistaken for it: **a second measured press before the first has been drawn replaces the token, and the first press's measurement is discarded and listed as superseded**. The measured runs of NFR3.2 and NFR3.3 send one press at a time and wait for its focus-frame, so this does not occur in them; the held-key workloads measure frame times and use no token. The token exists only in the measurement build.

## Performance patterns

| Pattern | Design | Serves |
|---------|--------|--------|
| On-demand stop search | binary search per tile over sorted ticks, merged with the row's spans; no per-row index to keep in step with eviction; cost is rows × tiles × log n at most (12 × 9 tiles) | NFR3.2, NFR3.4 |
| One draw per frame | the scheduler's changed-since-last-draw flag from U5; a held key marks it once per frame | NFR4.1, NFR4.3 |
| Retry as a pure function | `retry_pending` re-asks the read model from the move's origin and returns one outcome; no timers, no polling between frames | NFR3.3, NFR10.6 |
| Exact reveal arithmetic | `Ratio` with checked arithmetic; pixels only at drawing; an overflow leaves the view unchanged | NFR1.1 |
| No new request type | U6 only changes what the planner is asked about when the view changes; the loader, the slot and the priorities are U5's | NFR3.1 |

## How the measurement build's injection reaches the lifecycle

The injection is one measurement-only module in the page crate (`#[cfg(feature = "measure")]`, beside `measure.rs`), reached from three places in `scheduler.rs` that already carry `cfg` blocks for the marks. It exposes `window.__ttInject` with `delayWindows(ms)`, `failNextWindow()`, `holdApplied(ms)`, `clear()` and `count()`.

- **Arming is one-shot and kind-aware.** Each of the three arms is consumed by **the next eligible plain window request**. The kind alone is not enough: U5's `planned_fetch` gives the pin fetch of a selected tick `RequestKind::Window` too, and only the session's private `Purpose` tells a pin from a plain window. U6 therefore adds one **read-only accessor on `Outgoing`**, a boolean `is_plain_window()` (a boolean so the private `Purpose` type is not exposed), a small shipped addition that changes no behaviour; `send` treats a request as eligible only when `kind == Window` and `is_plain_window()` is true (not a `Pin`). A row, pin or membership request leaves every arm untouched. `clear()` disarms all. The names say "windows" but each call arms **one** request. The request's identity (`outgoing.id`), its supersession and the stale-response checks are exactly U5's: the injection changes only **when** and **with what answer** `received` is called, never which request the answer belongs to.
- **`delayWindows(ms)` holds delivery after the worker returns.** `send` makes the real worker call, awaits it, marks `tt:inject-held`, waits `ms`, marks `tt:inject-released`, then calls `received`. **The worker has finished** during the wait, but **the session still sees the request as outstanding** (the gate releases only in `answer_received`), so the waiting slot stays occupied and a second request queues behind it: the *running* stage of the carry-forward, and the *queued* stage when a newer request is made meanwhile.
- **`holdApplied(ms)` acts after receipt and before apply.** `received` has run (the gate is free, the answer is stored for parsing, the next request may go out at once, because `received` calls `pump`) and `parsed` has run; the injection postpones the `applied` task by `ms` (`tt:inject-held` with stage "apply", then `tt:inject-released`). **The held request's id is kept in one value** (at most one request is held, because each arm is one-shot); it is cleared when the request is applied, and also when the request is discarded as superseded (the `discarded` hook), so a discarded request never leaves a hold behind. This is the *received-but-unapplied* stage. The staleness rules are re-checked by `answer_applied` after the release, as U5 designs, so a **current move completes after the release** and a **cancelled or superseded move cannot change focus** (its invalidation happened before; `retry_pending` finds no pending move).
- **`failNextWindow()` returns a real engine refusal as the original request's outcome.** `send` makes the real worker call with **one fixed refused fixture** (a constant in the measurement module, chosen in Code Generation from the existing refused-input fixtures and required to be refused by the real engine under contract 0.1; the raw `tempo 0000000120` limit regression is the intended one) and reports the engine's own error document to `received` under the **original** request's id. Only that request fails; the worker is not trapped and the bridge is not latched (no `StartFailed` or `Trapped`); the next valid window request is sent normally and succeeds. U5 then marks that window failed and raises its alert once, as in production.
- **The distinction is verified on the real page.** A new read in the measurement hook, `__ttMeasure.gate()`, returns `{ inFlight, waiting, receivedUnapplied }` from the session, where `inFlight` is the id of the request in the worker's slot (or none), `waiting` is a boolean for a request in the waiting slot (it has no id until it is sent) and `receivedUnapplied` is the list of ids that have been received and not yet applied. The checks read **by the id of the held request**, because the next request may already be in flight: (1) during `delayWindows`: `tt:inject-held` has been marked for that id, the id is `inFlight`, the worker's answer has already come back and `tt:response-received` is not yet marked for it; (2) during `holdApplied`: `tt:response-received` is already marked for that id, the id is in `receivedUnapplied` and is **not** `inFlight` (a different id may be); (3) after `failNextWindow`: only the original request's rows show the failure, the id is no longer `inFlight`, and the next valid window request, **for a different window than the failed one** (the failed key stays failed, U5 W5b), is sent and completes.
- **Injection is unused in every performance run.** `count()` is a monotonic count of arms and consumptions since the page loaded, never reset by `clear()`. Each performance run loads a fresh page, **reads `count()` at its start and at its end, and requires both to be zero**; a run that finds a non-zero count is discarded and listed. The script that runs the correctness checks and the one that runs the performance runs are separate invocations, so an armed injection cannot carry over.
- **Names for the marker check.** `check.sh`'s `MEASURE_NAMES` gains `__ttInject`, `delayWindows`, `failNextWindow`, `holdApplied`, `tt:key-down`, `tt:move-started`, `tt:move-completed`, `tt:focus-frame`, `tt:inject-held` and `tt:inject-released`. `clear`, `count` and `gate` are too generic to search for, as `setView` and `memory` are for U5.

## How each figure is measured (design of NFR3.2, NFR3.3, NFR3.4, NFR4.1, NFR4.2)

| Figure | Setup | Source of the numbers |
|--------|-------|-----------------------|
| Key to frame on loaded data (NFR3.2) | the default grid loaded, every window the action needs already held; 200 runs after 20 warm-ups per action; real key events | `tt:key-down` to `tt:focus-frame` per the table above |
| Key to focus with a wait (NFR3.3) | cache reset by Update grid before each run, focus placed on the last tick of the first window by the keyboard, the next bar outside the view and not held; 50 runs after 5; no injection | the five phases A to E from the marks of the same run; the native cases h and i beside C, never subtracted |
| Native baseline of the searches (NFR3.4) | a small release-mode program or an ignored timing test in `timetravel-viewer-core` over a full cache, 12 rows; 1,000 runs after 100 | its own output with the commit hash |
| Workload 5 (NFR4.1) | held Right, 60 presses, then held Left, 60 presses, at 33 ms, the boundary crossed once each way; cache reset before every repetition | frame times between `requestAnimationFrame` timestamps, idle window waits and the cadence reported apart |
| Workload 6 (NFR4.2) | `+` and `-` anchored on the focused tick from the full range to the floor and back, `0` between, one press per frame | frame times |
| U5's re-run (NFR3.1) | U5's workloads (b) and (c) and its four frame-rate workloads on the U6 build, same method | reported beside the B5 figures, labelled headless-Chrome measurements the reviewer did not reproduce |

## Budget (design aims, not gates)

| Aim | Value | Source |
|-----|-------|--------|
| A press on loaded data shows its focus change at the next frame | one frame (about 16.7 ms) | measured, no target (NFR3.5) |
| A press that waits for a window | U5's window targets (100 ms to first visible ticks, 25 ms warm round trip) plus phases A, B, D and E | measured, no target (NFR3.5) |
| Pan and zoom by keyboard | about 60 FPS in workloads 5 and 6 | NFR4.1, NFR4.2 (measured target) |
| Native search cost | a small fraction of a frame at 12 rows × 9 tiles | NFR3.4 (baseline only) |

## Not designed (with the reason)

- A prefetch or a second request slot for keyboard moves: the owner keeps U5's loader unchanged. [owner]
- A per-row stop index or a cache of search answers: the tiles are at most nine and a cache would have to follow eviction. [decision]
- Coalescing of held-key events: it would skip stops. [decision]
- A watchdog for a stalled worker: none in U5, none added. [U5 NFR Design]

## Assumptions & Open Questions

- The core crate has no `measure` feature, so the session's read of the gate state (the id in flight, whether a request waits, the ids received and not yet applied) is a small read-only, behaviour-neutral snapshot in the shipped core, together with `Outgoing::is_plain_window()`; these two accessors are the only shipped additions the injection needs, and `__ttMeasure.gate()` itself, which wraps the snapshot, is compiled only for the measurement build. [assumption]
- The refused fixture is chosen in Code Generation and verified there to be refused by the real engine at contract 0.1; if it is not, another existing refused-input fixture is used. [assumption]
- The counts of re-targets and the two new marks `tt:inject-held` and `tt:inject-released` are additions to the NFR Requirements' mark list, made by this design and listed in the traceability handoffs. [decision]
