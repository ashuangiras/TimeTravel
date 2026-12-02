# Security Requirements — u5-viewer-session-and-timeline

How the viewer behaves with hostile or broken input and with its own failures, and that it keeps nothing and sends nothing. TimeTravel has no accounts, no stored data and no network at run time, so authentication, authorization and compliance do not apply. U5 adds more text the person can type (the settings fields, the Add row field), more text that comes from the engine and from the viewer's own states, and pointer, wheel and size events, so the risks are unsafe display, crashes on odd values, and runaway memory.

## Sources

- **REQ** `../../../inception/requirements-analysis/requirements.md`: NFR7 (local platform), NFR9 (cost and local delivery), NFR10 (determinism and error handling).
- **FD** `../functional-design/functional-spec.md` (R1 refusals, W5b, W5c, W7, M4, the over-budget texts) and `frontend-components.md`.
- **U1** `../../u1-walking-skeleton/nfr-requirements/security-requirements.md` (plain-text display, no unsafe in the engine and contract crates, the server on 127.0.0.1, no storage).
- **NQ** `nfr-requirements-questions.md`: the settled items at its head (plain text, no network, no storage).

## Threats considered

| Threat | Where it could occur | Handled by |
|--------|----------------------|------------|
| Engine, error or typed text interpreted as page markup | Messages, row labels, the Add field's echo, the settings messages | NFR10.2 |
| A very long or odd value typed into a field | The settings fields and the Add row field | NFR10.3 |
| Pointer, wheel or size events with strange numbers (not a number, infinite, huge, zero width) | The timeline, the scrollbar | NFR10.4 |
| A failure that leaves the page half-updated or silent | A failed window, row or membership fetch; a trapped bridge | NFR10.5 |
| Results that differ between runs of the same inputs | The planner, eviction, drawing | NFR10.6 |
| Unbounded memory or requests from a long session of panning | Tiles, fetches, rows | NFR10.7 |
| Data leaving the machine or being kept | Anywhere in the page | NFR9.3 |
| The local server reachable from other machines | The development server | NFR7.3 |

## Requirements

| ID | Requirement | How it is verified | Source |
|----|-------------|--------------------|--------|
| NFR10.1 | The viewer's pure-logic crate (`timetravel-viewer-core`) forbids `unsafe` code, as the engine and contract crates do. The page crate avoids it unless a tool requires it, and any use is recorded with a reason. | A crate-level `forbid(unsafe_code)` setting checked by the build; the list of any exception at the checkpoint. | U1 NFR10.6, NFR10.1 |
| NFR10.2 | **All text from the engine, from the viewer's own messages and from what the person typed is shown as plain text.** No page markup is built from it, including row labels ("1/{d} beat"), the over-budget texts with their computed numbers, the Add field's refusal and the settings messages. | Tests that feed text containing markup characters (including a typed tempo and a typed Add value) and check it is shown literally, in the logic tests and in the scripted browser check. | U1 NFR10.9, REQ NFR10 |
| NFR10.3 | **Typed text is passed on or refused with the specific text, never cut and never fatal.** The viewer adds no length limit of its own. Any text typed into a settings field or the Add field, however long, is either refused by the viewer's own check with its specific message (S2, S3, S3b, R1: a non-digit, a value over 1,000,000 or 1,000, a number too long for the integer type) or passed to the engine, which answers with its own result or `limit-exceeded` or `invalid-field` error (for example a 10,000-character tempo, or a request over the 1 MiB cap at the bridge). It never overflows, panics or is silently shortened. | Logic tests with a 30-digit division, a 100,000-digit Start bar and Bars to show, non-digit text, and a 10,000-character tempo (each with its expected message or engine error), and one scripted browser check that a long tempo gives the engine's error text. | FD R1, S1 to S3b, U4 |
| NFR10.4 | **Event values are sanitized.** A **press** is used only if its x and y are finite and inside the canvas box, and a **wheel** event only if inside the box with `deltaY` finite and non-zero (only its sign is used, one step a notch). **During an active gesture** a captured pointer's coordinates are used even outside the box, clamped to the canvas, and the gesture **still ends on `pointerup` or `pointercancel`**; a non-finite coordinate during a gesture is ignored. A track width below 1 CSS pixel draws nothing and divides by nothing; a resize to any width is handled, and the scripted check resizes the window to 320 CSS pixels wide and back. A value that fails these tests is ignored without changing the view, and a step whose exact arithmetic would overflow leaves the view unchanged. | Logic tests with NaN, infinite, negative, out-of-box and zero values, including a gesture whose pointer leaves the canvas and releases outside it; the scripted resize check. | FD T5, T8, T12 |
| NFR10.5 | **Every failure is specific and visible, and none leaves a partial state.** A failed update, window, row or membership fetch shows its message and code once (U4, M4, R2); a failed Add drops its tentative row; over-budget and load-failed rows say why in words (W3, T1); a trapped or failed-to-start bridge latches and refuses further fetches with the latched wording, including when the trap happened in a superseded call (W5c); no failure is shown only by colour or only in a console. | Logic tests for each failure path of scenarios 8d, 13, 17, 26a, 29 and the latched cases; the scripted check that the text appears. | REQ NFR10, FD |
| NFR10.6 | **The viewer is deterministic.** The planner, the row states and the drawing plan are pure functions of the applied settings, the rows, the view, the tiles and the selection; no wall-clock time and no randomness decide anything; eviction order uses a logical counter, not a timer. The same inputs give the same requests in the same order. | Logic tests that run the same sequence twice and compare the requests and the drawing plan. | REQ NFR10 |
| NFR10.7 | **Resources are bounded.** One request is at most 10,000 estimated positions; at most **eight tiles are held, and the pinned selection tile is held in addition** (so at most nine tiles, about 90,000 estimated positions); membership queries hold no tile (they keep only a status per row); at most 12 rows; at most one live fetch; the request is never built over the budget. The memory of a full cache is a measurement (performance NFR3.7), not a limit. | Logic tests of each limit (including the ninth unpinned tile being evicted and the pinned tile surviving). | FD W3, W5, W7, W8; performance NFR3.7 |
| NFR9.3 | **The viewer keeps nothing and sends nothing.** It uses no local storage, session storage, cookies or IndexedDB, makes no request except for its own files from the local server, and loads no outside font, script or image. | A scripted check of the requests the page makes (all to 127.0.0.1) and that the storage areas are empty after a session. | REQ NFR9, U1 NFR9.3 |
| NFR7.3 | The local viewer server binds to `127.0.0.1` only (inherited; U5 adds no server). | The serve command's address, recorded at the checkpoint. | U1 NFR7.2 |

## What does not apply

- Authentication, authorization, user data, secrets and compliance mapping: there are no accounts, no stored data and no network at run time. [REQ NFR9]
- No secret or credential is needed by any step. [NQ]

## Assumptions & Open Questions

- The viewer's memory in a long session is measured (performance NFR3.7), not capped by a gate; if a measurement shows growth beyond the bounds of NFR10.7, it is recorded with a proposed fix. [B2 decision]
- NFR10.3 replaces the 64-character bound first drafted: the Functional Design already defines the refusals, so no new visible rule is added. [FD]
