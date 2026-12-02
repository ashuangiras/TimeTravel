# Code Summary — u6-viewer-navigation-inspector (Bolt 6)

What Code Generation built for U6, plan Steps 1 to 22. Branch `bolt-6-u6-viewer-navigation-inspector`, from `main` at `cbb8a61`; the commits fold into one squash commit after the owner approves the Bolt. The full evidence (every step time, figure, finding and the unverified list) is in `checkpoint-evidence.md` in this folder; the short summary is `docs/checkpoints/b6-u6-viewer-navigation-inspector.md`.

The engine, the decoder, the contract crate, the bridge crate and the U5 loader (`bridge-*.js`, the worker, the measurement loader) did not change; the public contract stays `0.1`. `Cargo.lock` did not change and no dependency was added.

## Files created or modified

| Path | What changed |
|------|--------------|
| `crates/timetravel-viewer-core/src/navigation.rs` | Replaced by the new `Navigation`: the key table, stops (tick, span, status), the focus snapshot, the pending move with the `RetryOutcome` answers (`Completed`, `Waiting`, `Advanced`, `Exited`, `Dropped`), reveal and zoom calls, the selection and its unverified state, announcements, the queued blocked-move line and its suppression rule |
| `crates/timetravel-viewer-core/src/session.rs`, `tiles.rs`, `planner.rs` | Strict and inclusive stop searches over ticks and spans, the four neighbour answers with `Beyond { wanted_bar }`, `spans_between`, `status_text`, `unchecked_reason`, `rowset`, the window-failure map (window failures only, three clearing sites), `load_outstanding` through every load stage, and the two read-only shipped accessors (`Outgoing::is_plain_window()`, the received-but-unapplied read) |
| `crates/timetravel-viewer-core/src/viewport.rs`, `viewer.rs`, `inspector.rs`, `message.rs`, `hit.rs`, `drawing_plan.rs`, `membership.rs`, `lib.rs` | Exact reveal and span reveal with the 24 px margin, zoom with a revealable anchor; the keyboard entry points; the inspector readout and the unverified lines; the unverified and blocked-move messages and the canvas instruction constant; `Hit::Span` with its bar and the hover hit; the three focus shapes and `[X]` |
| `crates/timetravel-viewer-core/tests/` (new: `stops.rs`, `failure_map.rs`, `navigation_moves.rs`, `selection.rs`, `viewer_moves.rs`, `search_timing.rs` (ignored), `common/rig.rs`, `common/stub_model.rs`; changed: the others) | The pure-logic tests, written first against compiling stubs; U1's key and click tests kept (three assertions changed by the approved design, marked CHANGED); the native timing of the new searches |
| `crates/timetravel-viewer/src/app.rs`, `scheduler.rs`, `pointer.rs`, `draw.rs`, `guard_check.rs`, `style.css` | The key, focus and blur handlers; the frame order width, planner and `pump`, retry, selection, hover, one draw; the focus line, inspector and hover preview; the three focus shapes; the skip link to the timeline; the guard check adapted to the new keyboard functions |
| `crates/timetravel-viewer/src/measure.rs`, `inject.rs` (new), `measure_logic.rs` (new), `lib.rs` | Measurement build only: six marks, the focus-frame token, `__ttInject` (`delayWindows`, `failNextWindow`, `holdApplied`, `clear`, `count`), `__ttMeasure.gate()`, the fixed refused fixture (tempo `0000000120`) and 12 native tests of the arming rules |
| `scripts/check.sh` | `MEASURE_NAMES` gains ten names; two comments reworded |
| `measure/` (`cdp.mjs`, `viewer-driver.mjs`, `browser-checks.mjs`, `frame-rate.mjs`, `window-latency.mjs`, `keyboard-latency.mjs` (new), `README.md`) | The Chrome scripts outside `check.sh`: held-key helper, 34 new checks (94 in all), workloads 5 and 6, the keyboard-latency script, the U5 re-run beside B5, zero-injection readings |
| `README.md`, `docs/checkpoints/b6-u6-viewer-navigation-inspector.md` | The keyboard table, the Bolt 6 commands and the Bolt summary |

## Key implementation decisions

- Pure logic first: the planner runs before every retry; one press survives planned, queued, running and received-but-unapplied; cancelled or superseded work cannot move focus, view or selection (tests at every stage and on the real page).
- A duplicate blocked-move announcement is suppressed only by a newer window failure that covers the bar that blocks the move (the search's `Blocked { bar }`, which after a re-target or a loaded window with no stop can differ from the original target) and already raised the alert; the evidence is the bounded window-failure map and the pending move.
- The injection is measurement-build only, one-shot and consumed only by a plain window request; a pin fetch (also kind `Window`) is excluded through `is_plain_window()`.
- `tt:focus-frame` ends on the first draw showing the state change; for an arrow that waits it is armed at `tt:move-completed`.

## Test coverage summary

`cargo test --workspace --locked`: 906 passed, 11 ignored (B5: 711 passed; 899 before the post-checkpoint repairs); viewer-core 498. Node guard check 61 of 61. Chrome 96 of 96 (headless). Engine coverage gate 97.69 % (floor 80 %); viewer-core 94.80 % (reported only, measured before the repairs).

## Repairs after the first Bolt checkpoint (2026-12-03)

- The blocked-move suppression now judges the covering window failure against the **blocking bar** (the search's `Blocked { bar }`), not the move's original target; two new native tests.
- The pointer-press flag in `app.rs` is also cleared on blur and lost pointer capture; Chrome check PR1 (verified to fail without the reset).
- The Zoom in and Zoom out buttons anchor on the focus like `+` and `-` (`Navigation::zoom_step`); with nothing focused they keep the left edge so the Q9 walkthrough still works (one point for the owner to confirm); native tests and Chrome check ZB1; the interaction spec, README and measure README corrected.
- Traceability repointed (AC7.2.1 to `tests/drawing_plan.rs`, with a new alignment test; NFR3.5 to NFR3.7, NFR5.1 and NFR5.2 to the measurement script or the evidence file). The evidence's "about 190 added native tests" is corrected to 188 (711 to 899).
- Owner decisions recorded: a blocked key press while Update grid is pending may stay silent; the three U1 assertion changes, the pinned wording and scenario 33 are accepted; provisional targets 34 ms p95 (loaded data), 100 ms p95 (waiting for a window) and 60 FPS; the five-minute aim is kept. `check.sh` after the repairs: PASSED in 6 min 26 s (aim missed again; step 4c 1 min 04 s).

## Tests written but not executed in this stage

- The native timing `search_timing` is `#[ignore]`d on purpose and was run once in release mode (figures in the evidence).
- Screen readers, Safari, Firefox, a real trap outside headless Chrome and Node, a normal (non-headless) window and the 164-frame manual walkthrough were not run (unverified).
- Scenarios 17, 18 and 19h (a), (b), (d) run as logic tests only; 19b to 19d, 50 and 51 cannot be produced on the page.

## Deviations from the plan

- Checkpoint 3 and 4 were built in sub-parts (3a, 3b, 4a, 4b-i, 4b-ii); the order of the plan's steps was kept.
- Three U1 assertions changed because the approved design changes them (Right reaches and reveals 24,000; zoom no longer moves a hidden focus; focus regain reveals a hidden stored focus); scenario 51's expected view corrected in the functional spec; the check X4 was stabilised test-side; workload 5 opens a fresh page before each repetition after the first. All are listed in `checkpoint-evidence.md` for the owner.
- The total time of `check.sh` (6 min 51 s) missed the five-minute aim.
