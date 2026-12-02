# Code Summary — u5-viewer-session-and-timeline (Bolt 5)

What Code Generation built for U5, plan Steps 1 to 24. Branch `bolt-5-u5-viewer-session-and-timeline`, from `main` at `1388eb1`; the commits fold into one squash commit after the owner approves the Bolt. The full evidence (every step time, figure, finding and the unverified list) is in `checkpoint-evidence.md` in this folder; the short summary is `docs/checkpoints/b5-u5-viewer-session-and-timeline.md`.

The engine, the decoder, the contract crate and the bridge crate did not change; the public contract stays `0.1`. `Cargo.lock` did not change and no dependency was added.

## Files created or modified

| Path | What changed |
|------|--------------|
| `crates/timetravel-viewer-core/src/estimate.rs`, `planner.rs`, `tiles.rs` (new) | The position estimate and window width; the window planner (W1 to W8: fitting in ascending division, both over-budget kinds, reuse, coalescing, follow-ups, no retry of a failed key, eviction with every tile in view); eight tiles plus one pinned tile with logical-counter eviction |
| `crates/timetravel-viewer-core/src/rows.rs`, `membership.rs` (new) | The row list (R1 refusals, the 12-row cap, tentative rows, wait text); membership evidence stamped with the row-set number and the three outcomes (reached, none reaches, unchecked) |
| `crates/timetravel-viewer-core/src/bridge_gate.rs`, `board.rs`, `hit.rs`, `drawing_plan.rs` (new) | The one-live-plus-one-waiting gate with priorities; the message board; click versus drag and the hit test; the drawing plan as a pure function of state (every row state distinct in shape and text, scenarios 28 to 28e) |
| `crates/timetravel-viewer-core/src/session.rs`, `viewport.rs`, `settings.rs`, `message.rs`, `layout.rs` | Numbered updates, `epoch` and `rowset`, supersession, the single latch, the `handling` set, `TooLarge`; an exact moving origin with pointer-anchored zoom, drag, clamps, the floor and the scrollbar formulas; checked settings S1 to S5; the new message texts; row-count heights |
| `crates/timetravel-viewer-core/src/grid.rs`, `viewer.rs`, `navigation.rs`, `inspector.rs`, `lib.rs` | U1's navigation, state, inspector and grid read from the loaded tiles through a read model; behaviour unchanged, no new key behaviour |
| `crates/timetravel-viewer-core/tests/` (17 files, one `common` helper) | The pure-logic tests, written first against stubs; the U1 tests kept and fed by tile loaders |
| `crates/timetravel-viewer/src/app.rs`, `draw.rs`, `bridge.rs`, `lib.rs` | The page structure and settings form, timeline controls and rows, the canvas replaying the drawing plan, the awaiting bridge call and its rejection names |
| `crates/timetravel-viewer/src/pointer.rs`, `scheduler.rs` (new) | Pointer, wheel and scrollbar handling with sanitized values; one draw per frame and the parse, apply and draw response tasks |
| `crates/timetravel-viewer/src/measure.rs`, `guard_check.rs` | The measurement-build marks, `__ttMeasure` and the memory reads; the guard check on a promise-returning bridge |
| `crates/timetravel-viewer/bridge-client-core.js`, `bridge-worker-core.js`, `bridge-worker.js` (new), `bridge-loader.js` | The import-free client and worker cores, the module worker, and the loader that creates it |
| `crates/timetravel-viewer/bridge-loader-measure.js`, `bridge-worker-measure.js`, `index-measure.html` (new), `index.html`, `style.css`, `Cargo.toml` | The measurement variant; `copy-file` links; layout styles; the `measure` feature |
| `crates/timetravel-measure/src/main.rs` | Cases **h** and **i** (the full-budget window and the first window of the 1,000-bar view) as the native baseline |
| `scripts/check.sh`, `scripts/wasm-guard-check.sh`, `scripts/wasm-guard-check.mjs` | The build of both viewers and the marker check over 16 measurement-only names; the 61 Node cases |
| `measure/` (13 files) | `browser-checks.mjs` (60 checks), `window-latency.mjs`, `frame-rate.mjs`, `viewer-driver.mjs`, `cdp.mjs` (worker targets), `serve.mjs` (content type override), the two case request files, `cases.txt`, `README.md` and small report changes |
| `README.md`, `Trunk.toml`, `docs/checkpoints/b5-u5-viewer-session-and-timeline.md` | The viewer's run and check commands; the measurement build command in the header; the checkpoint summary |
| Inception and unit documents | FR7.9 and AC7.2.2 amended together; the retain-as-unverified outcome in the interaction spec, the mockup state row, the unit definition and the component catalogue; the functional spec erratum and notes A11 and A12 |

## Key implementation decisions

- Window requests are a pure function of state with no clock and no randomness; the estimate is an upper bound (never below the engine's count over the 821-request matrix), and the budget is never loosened to fit.
- The worker is the only place the engine runs; the session owns the single latch, so a trap in a superseded call latches and a start failure latches. There is no watchdog (a silent stall may need a reload).
- The answer cap is 8,388,608 UTF-16 code units checked in the worker; exactly that size passes and one above fails only that request.
- Selection after a row change is decided only from engine evidence for the current row set, read from every tile that holds the position; otherwise it is retained as unverified and names the unchecked rows.
- A waiting Update that is replaced or cleared is never sent, so its number stops counting as pending (found by the independent review; fixed with tests written first).
- A `RulerFrame` drawing shape was added for the ruler's frame labels (A6), which the plan had not assigned a shape.
- Status lines ("Loading ticks...", "Updating rows...") clear silently when the load ends; the spec had no end-of-load wording (to confirm).

## Test coverage

- `cargo test --workspace --locked`: 711 passed, 0 failed, 10 ignored (B4 ended at 489); viewer-core 315 passed. Node guard check: 61 of 61 cases. Chrome: 60 of 60 checks.
- Coverage gate (engine, `EngineApi`, contract, decoder): 97.69 % lines against the 80 % floor. Viewer-core, reported only: 94.05 % lines.
- `bash scripts/check.sh`: PASSED in 5 min 25 s before the review and in 6 min 05 s warm after its fixes (aim about 5 minutes; baseline 5 min 19 s); step 4c 56 s to 1 min 01 s (aim 90 s).

## Tests written but not run in this stage

The Chrome scripts run at the checkpoint outside `scripts/check.sh`; they did run and are reported in the evidence. Not run, and carried as **unverified**: Safari, VoiceOver, Firefox (module-worker support, AX-15, AX-27/28, AX-29, pointer and wheel), a real trap in a non-Node, non-Chrome engine, Chrome in a normal non-headless window, and the manual walkthrough at about 164 frames. No test is left to CI.

## Deviations from the plan

- Scenario 8b uses 2,496 rather than 2,490 (2,490 fits the budget and would need no query); the functional spec carries an erratum line.
- Follow-up requests (W2 step 5) cannot occur at the 1,200 px track; the test uses a 20,000 px track.
- Case 8c (a remaining row that can never be queried) has no native viewer-core test; Chrome check N6 covers it. Scenario 21 is native-only.
- A checkpoint-1 test that delivered the malformed-request document was corrected in checkpoint 2.
- The canvas fills up to 1,350 px with a track of at most 1,200 px.
