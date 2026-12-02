# B6 checkpoint: u6-viewer-navigation-inspector

The short summary of Bolt 6 (keyboard navigation and the inspector), kept in the Bolt's squash commit. The full evidence (every figure, the design findings, the unverified list) is in the AI-DLC record of this unit (`checkpoint-evidence.md`). Run on an Apple M1 Pro (10 logical processors), macOS, Rust 1.93.1, Chrome 158.0.8127.108 **headless**, on 2026-12-03. No other platform or browser was run.

## What U6 delivers

- **Keyboard on the timeline:** arrows, Enter, `+` `=` `-` `0` (and keypad aliases), Shift+Left and Shift+Right, Home and End. A focus that is a tick, an unavailable span or a row's status, with a snapshot that survives eviction.
- **A pending move** that completes when the next stop loads, survives planned, queued, running and received-but-unapplied, and is cancelled by any newer action; cancelled or superseded work cannot move focus, view or selection. A duplicate blocked-move announcement is suppressed only by a newer window failure that covers the move's current target and already raised the alert.
- **Reveal and keyboard zoom** anchored on the focus; `0` fits and keeps the logical focus.
- **Selection and inspector:** the three outcomes after a row removal, the unverified state shown in the inspector and announced once, the focus line, the hover preview (hidden from assistive technology).
- **Measurement build only:** six marks, `__ttInject` (one-shot, plain-window-only, non-latching) and `__ttMeasure.gate()`, plus the Chrome scripts outside `scripts/check.sh`.

## Checks run

After the repairs of 2026-12-03 (below): `bash scripts/check.sh`: **PASSED in 6 min 26 s** (aim about five minutes: missed again; slowest steps coverage 2 min 19 s, tests 1 min 19 s, matrix 1 min 04 s). Step 4c: **1 min 04 s** (aim 90 s: met).

- `cargo test --workspace --locked`: **906 passed, 0 failed, 11 ignored** (B5: 711; U6 added 195, 188 of them before the repairs). Viewer-core alone 498. Node guard check: 61 of 61 cases.
- Coverage gate (engine, `EngineApi`, contract, decoder): **97.69 %**, floor 80 %. Viewer-core, reported only: **94.80 %** lines (measured before the repairs).
- **Chrome: 96 of 96 checks passed** (B5: 60; 94 before the repairs plus PR1 and ZB1), including the injection scenarios 13 to 16, 19, 19g, 19h (c), 20, 44, 48, 49 and 52 at the running, queued and received-but-unapplied stages, and scenario 36 on shipped controls at about 164 frames. Scenarios 17, 18, 19h (a), (b), (d) are logic tests only; 19b to 19d, 50 and 51 cannot be produced on the page (windows are 119 bars wide).

## Repairs after the first Bolt checkpoint (2026-12-03)

- The blocked-move suppression is judged against the **blocking bar**, not the move's original target (two new native tests).
- The pointer-press flag is also cleared on blur and lost pointer capture (Chrome check PR1; it fails without the reset).
- The Zoom in and Zoom out buttons anchor on the focus like `+` and `-`; with nothing focused they keep the left edge so the Q9 walkthrough still works (**please confirm this one point**; the view centre is a one-line change). Native tests and Chrome check ZB1.
- Traceability repointed (AC7.2.1 now at a new alignment test in `tests/drawing_plan.rs`).
- Decisions recorded: a blocked key press while Update grid is pending may stay silent when the status already explains the wait; the three U1 assertion changes, the pinned wording and scenario 33 are accepted; provisional targets 34 ms p95 on loaded data, 100 ms p95 waiting for a window, 60 FPS; the five-minute aim is kept.

## Measured (targets proposed, not gates; headless Chrome, the reviewer did not reproduce them; `__ttInject.count()` read 0 at the start and end of every performance run)

| Figure | Result |
|--------|--------|
| Key press on loaded data to the first frame showing the change | p50 5 to 13 ms, p95 15 to 19 ms (one display frame), every action class |
| Right press that waits for a window, end to end (50 fresh pages) | p50 / p95 29.8 / 37.2 ms: A+B 0.1 / 0.2, C the U5 load 25.7 / 33.3, D 0.7 / 11.0, E 0.5 / 0.6 ms |
| Frame rate: workload 5 (held Right across a window boundary, held Left on the return), workload 6 (keyboard zoom) | p50 16.7 ms, p95 16.7 / 16.8 ms, 60.0 FPS met; 9 idle window waits p50 24.8 ms reported apart |
| U5's four workloads re-run beside B5 | p95 16.7 to 16.8 ms; workload 3 showed 4 frames over 20 ms on one run (59.9 FPS) and 0 on a repeat; B5 had 0 |
| U5 window round trips (a), (b), (c) beside B5 | 15.5 / 16.1, 9.7 / 10.3, 18.0 / 18.9 ms against 15.8 / 16.4, 9.8 / 10.4, 18.2 / 19.1 ms |
| Trigger to first visible ticks p95 beside B5 | 32.9, 50.7, 34.8 ms against 33.1, 50.4, 34.6 ms |
| Native searches (12 rows, full cache, p50) | `stop_after` about 2.5 µs, session search with the plan about 6.5 µs, `status_text` 31 µs |

Proposed provisional keyboard targets: key on loaded data p95 34 ms (two frames); key that waits for a window p95 100 ms end to end; 60 FPS kept as a separate target.

## Shipped changes made for testing

Two read-only core accessors (`Outgoing::is_plain_window()`, the received-but-unapplied read) with a gate-state snapshot, and the canvas instruction text as a constant in `timetravel-viewer-core`; all behaviour-neutral. The injection and marks exist only in the measurement build; `scripts/check.sh` now also proves the shipped build has none of the ten new names.

## Accepted at the checkpoint

Three U1 assertions changed by the approved design (Right reaches and reveals 24,000; zoom no longer moves a hidden focus; focus regain reveals a hidden stored focus); the pinned wording of the unverified and blocked-move texts; scenario 33 (a keyboard-entry reveal does not rewrite the focus line). The Zoom buttons now anchor on the focus (see the repairs); the one open point is their fallback with nothing focused.

## Unverified

Screen readers (VoiceOver and others); Safari; Firefox (module-worker support, AX-15, AX-27/28, AX-29, keyboard, pointer, wheel); a real trap outside headless Chrome and Node; Chrome in a normal (non-headless) window; the manual walkthrough at about 164 frames; the scroll cause for hover removal.
