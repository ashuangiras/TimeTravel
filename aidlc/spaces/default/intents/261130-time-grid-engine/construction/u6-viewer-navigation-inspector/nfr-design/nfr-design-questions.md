# NFR Design Questions — u6-viewer-navigation-inspector

Reference: the approved NFR Requirements of this unit (`../nfr-requirements/`), the approved Functional Design (`../functional-design/functional-spec.md`, `frontend-components.md`) and the code U1 to U5 left behind on `main` (`crates/timetravel-viewer/src/scheduler.rs`, `bridge.rs`, `measure.rs`, `bridge-worker-measure.js`; `crates/timetravel-viewer-core/src/session.rs`).

Settled already, so not asked again, and carried into the design:
- **The U5 loader is unchanged.** One live request plus one waiting slot, the priority order, the session-owned latch and the worker stay as built. A request is sent from `scheduler.rs`, comes back in three page tasks (received, parsed, applied) and the planner runs inside the session.
- **Latency is five consecutive phases** from the marks of one browser run: key handling, wait for the planner, the U5 load, U6 work after the response and drawing; a move that re-targets repeats the wait and the load and is reported apart. The native baseline stays separate and is never subtracted.
- **Injection is measurement-build only**, never active in a performance run (`count()` must read zero), and the injected failure is a **non-latching** engine failure answer, never a trap or a start failure. `check.sh` `MEASURE_NAMES` is extended to every new name.
- **Real-page and logic split.** The page runs scenarios 14, 15, 16, 19, 19a to 19g where the injection reaches them, 20, 44 and 48 to 52; 17, 18 and 19h stay pure-logic tests. Scenario 36 runs in Chrome on shipped controls (about 164 frames) and natively at the exact 225-frame view. The manual walkthrough and actual screen-reader behaviour stay unverified.
- **Bounded state, plain text, no storage, no network** as in the NFR Requirements.

Design decisions I take myself, with the reason, in the design files (no question):
- **Every key event is handled in order, one draw per frame.** A held key creates one new move per event and each replaces the previous (N3); nothing is queued and nothing is coalesced, because at the operating system's repeat rate (about 30 a second) a frame holds at most one event, and dropping presses would skip stops.
- **`retry_pending` returns an outcome** (`Completed`, `Waiting`, `Advanced`, `Exited`, `Dropped`) so the page can emit `tt:move-completed`, know whether to draw, and run the announcement queue, while the page still holds no rule.
- **Stop searches read the loaded tiles on demand** (a binary search per tile over its sorted tick array, merged with the spans of the same row); no per-row stop index is kept, because the tiles are at most nine and 12 rows and an index would be one more thing to keep in step with eviction.
- **The marks are emitted where the decisions are**: `tt:key-down` at the top of the key handler, `tt:move-started` when the handler has recorded or finished the press, `tt:move-completed` when `retry_pending` or the handler lands the focus, and `tt:focus-frame` in `draw_now` for the first frame drawn after either; the existing U5 marks stay where they are.

Three choices are left, all about how the measurement build's injection reaches the real lifecycle.

## Q1. [Architect] Where does the injection act on a window request?

Context: the page sends a request in `scheduler.rs` (`send`), the real worker runs the engine, and the answer comes back in three page tasks (received, parsed, applied). The measurement build already has its own copy of the worker (`bridge-worker-measure.js`) and its own marks in `scheduler.rs` and `measure.rs`. The injection must delay a **window** request and fail the **next window** request, and leave row, pin and membership requests alone (scenarios 19 and 19h turn on that difference). The worker sees only request text, not what kind of request it is; the page knows the kind (`outgoing.kind`).

- A. **In the page, in the measurement build only.** `send` in `scheduler.rs`, under the `measure` feature, checks the request kind: for a window request it waits the injected time after the real call returns and before it reports the answer (so the session, gate and worker stay genuinely busy for that time), and for the armed failure it makes the real call with a fixed request the engine refuses and reports that answer instead. The shipped worker, the measurement worker and the shipped page code are unchanged apart from the `cfg` blocks already used for the marks. Recommended
- B. **In the measurement worker.** Extend `bridge-worker-measure.js` to hold or replace the next answer. It cannot tell a window request from another one, so the injection would hit whichever request goes next, and scenarios 19 and 19h could not be kept apart.
- X. Other (please specify)

[Answer]: A. Use the measurement-only path in `scheduler.rs`. Arm it for the next eligible window request; row, pin and membership requests leave it armed. Preserve the normal request identity and stale-response checks. (2026-12-02T07:15:17Z, **Mode:** chat)

## Q2. [Quality] Does the injection also hold an answer between arrival and apply?

Context: your carry-forward names four stages a press must survive: planned, queued, running and **received but not applied**. A delay inside the call covers running, and a second request behind it covers queued. The received-but-unapplied stage is the short gap between the page getting the answer and the apply task (the parse and apply tasks each run after a zero-length timer). Reaching it on the real page needs a third member that postpones the apply task.

- A. **Add `holdApplied(ms)`** to `__ttInject`, measurement build only, which postpones the apply task of a window answer by the given time, so the real page can be checked in that stage too. It joins `MEASURE_NAMES`. Recommended
- B. **No third member.** The stage is covered by the logic tests with the stub's settable load stage and the page checks report that it was not reached.
- X. Other (please specify)

[Answer]: A. Add `holdApplied(ms)` to exercise the received-but-unapplied stage on the real page, and include it in `MEASURE_NAMES`. Verify that a current move can complete after release and that a cancelled or superseded move cannot change focus. (2026-12-02T07:15:17Z, **Mode:** chat)

## Q3. [Architect] What does the injected failure look like?

Context: scenarios 19 and 19g need a window answer that is an engine error, so that U5 marks the window failed and raises its alert once; it must not be a trap or a start failure, which latch the bridge. The session decodes an error document and shows it.

- A. **A real engine refusal.** When armed, the page makes the real bridge call with one fixed request that the engine refuses (taken from the existing refused-input fixtures) and reports that real error document as the window's answer. Nothing is hand-written, the text is exactly what the engine says, and the contract is untouched. Recommended
- B. **A canned error document** written into the hook. Simple, but a hand-written copy of an engine answer that can drift from the contract.
- X. Other (please specify)

[Answer]: A. Use a fixed refused fixture through the real worker and return the engine's error document as the original window request's outcome. Verify that only that request fails and the next valid window request succeeds. Keep injection disabled during performance runs. (2026-12-02T07:15:17Z, **Mode:** chat)

## Consolidated Summary Confirmation

Does this all look correct before I generate the artifacts?

- Looks correct
- Request changes

[Answer]: Looks correct
