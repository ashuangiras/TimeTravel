# Security Design — u6-viewer-navigation-inspector

How the viewer's new keyboard and focus code behaves with odd input and with its own failures, how a failed or cancelled load is kept from moving anything, and how the measurement build's test injection is kept out of the shipped viewer. TimeTravel has no accounts, no stored data and no network at run time, so authentication, authorization and compliance do not apply. This document also holds the design of **bounded state and failed-load recovery**, because U6 has no separate scalability, reliability or observability design.

## Sources

- **NFR** `../nfr-requirements/security-requirements.md` (NFR10.1 to NFR10.8, NFR9.3, NFR7.3), `performance-requirements.md` (NFR4.4, NFR6.1 to NFR6.7) and `tech-stack-decisions.md` (NFR8.1, NFR8.2); **NQ** `nfr-design-questions.md`.
- **FD** `../functional-design/functional-spec.md` (K1, K2, F3, F5, N3, N7, H1, H2, A1 to A4, scenarios 14 to 19h, 45 to 52) and `frontend-components.md`.
- **U5** `../../u5-viewer-session-and-timeline/nfr-design/security-design.md` and the code on `main` (`session.rs` `apply_failure` and the clearing points of the failed set, `bridge.rs`, `measure.rs`).

## Defence in depth for what the person types and presses

| Layer | Design | Serves |
|-------|--------|--------|
| 1. The page forwards little | The key handler passes `key`, `shiftKey`, `ctrlKey`, `metaKey`, `altKey` and `repeat` to `Navigation` and nothing else; a key typed in a field or button never reaches it (K2) | NFR10.3 |
| 2. One key table | `Navigation::key` matches the `key` value against the K1 table; Ctrl, Meta and Alt mean not handled; every other key, including a composition key, is not handled; the page stops the browser's default action only for a handled key | NFR10.3 |
| 3. Exact arithmetic | Reveal, anchors and margins use `Ratio` with checked 128-bit arithmetic; an overflow returns `None` and leaves the view unchanged | NFR1.1, NFR10.4 |
| 4. Fixed words and engine values | The focus line, inspector texts, status-stop words, blocked-move line and hover preview are built from fixed phrases and engine values (frames, bars, beats, divisions, error words); the page inserts them as text nodes, never as markup, and the canvas draws no engine text by `innerHTML` | NFR10.2 |
| 5. Pointer values | A click or hover is used only if x and y are finite and inside the canvas box; a row-label click moves the focus only; a zero or tiny track width draws nothing | NFR10.4 |

## Controls

| Control | Design | Serves |
|---------|--------|--------|
| Failed-load recovery | The pending move is a small state machine. `retry_pending` returns one outcome per call: **Completed** (the stop is loaded and the move is still current: focus moves, reveal, one announcement), **Waiting** (a load for the target bar is outstanding per the live plan), **Advanced** (re-target to a later bar, never earlier), **Exited** (cancellation, a stalled wait or the range edge: silent) or **Dropped** (the target segment is `LoadFailed`, over budget or the row is dense, or the bridge has latched: the N7 line may be announced). In every outcome other than Completed the focus, the view and the selection are untouched by the load. | NFR10.5 |
| Invalidation | A newer navigation action, a blur, a view change (wheel, drag, scrollbar, zoom or Fit), a changed update and a removed focused row clear the pending move before any answer can act on it; a late or failed answer therefore finds no move | NFR10.5 |
| Announcement suppression | The duplicate N7 line is suppressed only when a **newer window failure covering the move's current target** already raised U5's alert: the move carries `failure_serial` from its start; U6's window-failure map (a U6 addition beside U5's failed set; it touches the `Purpose::Window` arm of `apply_failure`) holds one serial per failed **window** request; `failure_covering(division, bar)` returns the greatest serial among covering entries. Row, pin, membership, older and unrelated window failures leave the line eligible; its repeats are suppressed by `last_blocked` | NFR10.5 |
| The queue and its batch | The queued blocked-move line and `last_blocked` live in `Navigation`; the page asks for the pending line after the planner and `next_outgoing` and appends it in the frame's last board refresh, so a loading status cannot hide it and a selection announcement defers it by one frame | NFR6.3, NFR10.5 |
| Determinism | The planner runs before every retry; `retry_pending`, the searches, the reveal and the queue are pure functions of the state; the failure serial is a logical counter; no timer or randomness decides anything | NFR10.6 |
| Bounded state | One focus snapshot, at most one pending move, one `last_blocked`, one hover value, an unverified-selection state naming at most 12 rows, and U6's window-failure map (one entry per failed window request, cleared at a new epoch, at `row_list_changed` and at `drop_tentative_row`, the three places U5 already clears its failed set). No history of presses, announcements or failures is kept | NFR10.7 |
| Keeps nothing, sends nothing | No storage API, no cookie, no request except the viewer's own files from the local server; no outside font, script or image | NFR9.3 |
| Local only | The local server binds to `127.0.0.1` (U5's), and U6 adds no server | NFR7.3 |
| `unsafe` | `timetravel-viewer-core` keeps `forbid(unsafe_code)`; the page crate adds none | NFR10.1 |

## The injection and the shipped build

The test injection (`__ttInject`: `delayWindows`, `failNextWindow`, `holdApplied`, `clear`, `count`) and the new marks and the gate read exist only to let the Chrome checks drive the real lifecycle. They are confined as follows.

| Control | Design | Serves |
|---------|--------|--------|
| Compiled only under `measure` | The injection module, the new `tt:` marks, `__ttMeasure.gate()` and the refused fixture constant are inside `#[cfg(feature = "measure")]` in the page crate; no JavaScript file of the shipped build mentions them; the measurement worker and loader (`bridge-worker-measure.js`, `bridge-loader-measure.js`) are unchanged by this design | NFR10.8 |
| One-shot and kind-aware | Each arm is consumed by the next eligible **plain window** request (kind `Window` and purpose `Window`, read through the read-only `Outgoing::is_plain_window()` accessor U6 adds, because a pin fetch is also of kind `Window`); row, pin and membership requests leave it armed; `clear()` disarms. Nothing persists across page loads | NFR10.8, NFR4.4 |
| No way to trap or latch | The injected failure is the engine's own refusal of a fixed request through the real worker and returns as the original request's outcome; there is no hook member that makes the worker trap, fail to start or exceed the cap, so the injection cannot latch the bridge (those stay U5's own checks) | NFR10.5, NFR10.8 |
| Absent from the shipped build, proved | `check.sh` step 3 searches the shipped files for `MEASURE_NAMES` (now also `__ttInject`, `delayWindows`, `failNextWindow`, `holdApplied`, `tt:key-down`, `tt:move-started`, `tt:move-completed`, `tt:focus-frame`, `tt:inject-held`, `tt:inject-released`) and fails if one is present; it also fails if one of them is missing from the measurement build, so a searched name that is never built is caught | NFR10.8, NFR8.4 |
| Not active in a performance run | A performance run loads a fresh page and reads `count()` at its start and end, requiring zero both times; the correctness checks and the performance runs are separate invocations | NFR4.4 |

## Not designed (with the reason)

- Authentication, authorization, encryption, secrets and compliance mapping: there are no accounts, no stored data and no network at run time. [REQ NFR9]
- A user-visible or URL-controlled injection switch in the shipped viewer: rejected in Q3 of the NFR Requirements. [NQ]
- Rate limiting of keys: a held key is bounded by the operating system's repeat rate and each press replaces the last, so no work accumulates. [decision]

## Assumptions & Open Questions

- The `repeat` flag is passed through but does not change behaviour (a held key is a new press each time, K1); it is kept so a later rule can use it. [assumption]
- Whether an input method delivers arrow keys during composition is unverified outside Chrome; a composition key is not in the K1 table and is not handled. [assumption]
