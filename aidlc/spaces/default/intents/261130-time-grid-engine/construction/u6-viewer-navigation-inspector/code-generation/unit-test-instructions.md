# Unit Test Instructions — u6-viewer-navigation-inspector

The exact commands that verify U6, in the order they matter. All run from the repository root on the verified platform (Apple-silicon macOS, Rust 1.93.1, Node v26.3.0, current Chrome for the browser checks). For the viewer's pure logic the tests are written before the behaviour (adopted at the NFR Requirements, stricter than the team's test-after posture for the page): the failing tests are committed against compiling stubs first. The page's interactions are tested as they are built, and their Chrome checks run at the checkpoint, outside `check.sh`.

## Commands

| Purpose | Command | Expect |
|---------|---------|--------|
| The unit-scoped test command | `cargo test -p timetravel-viewer-core --locked` | All pass; runs the pure logic, U1's kept key and click tests on the new `Navigation`, and the contract-level checks through the bridge's text entry |
| Every native test | `cargo test --workspace --locked` | All pass; ignored tests (the matrix, the 24,000/24,001 halves, the writers, the native timing of the new searches) are not run |
| Read model, failure map and stops alone | `cargo test -p timetravel-viewer-core --test stops --test failure_map --test tiles --test planner --locked` | All pass, including the window-failure map and its three clearing points and `load_outstanding` in every load stage |
| Reveal alone | `cargo test -p timetravel-viewer-core --test viewport --locked` | All pass, including the worked reveal numbers of scenarios 8, 9, 13, 36, 43, 48, 50 and 51 |
| Navigation, moves and selection alone | `cargo test -p timetravel-viewer-core --test navigation --test navigation_moves --test selection --locked` | All pass: the key table, F, N (one press survives planned, queued, running and received-but-unapplied; cancelled or superseded work cannot move focus, view or selection; the suppression matrix), P, Z, S, H against the stub read model |
| Messages, inspector, hit and drawing plan alone | `cargo test -p timetravel-viewer-core --test settings_message --test inspector --test hit --test drawing_plan --test viewer --locked` | All pass, including each text of I3 and the canvas instruction text |
| Session and gate alone | `cargo test -p timetravel-viewer-core --test session --test bridge_gate --locked` | All pass, including `Outgoing::is_plain_window()` and the received-but-unapplied read |
| The Node guard check | `bash scripts/wasm-guard-check.sh` | Every case passes; its JavaScript cases are unchanged; the real trap and failed starts run through the adapted `guard_check.rs` |
| Lint | `cargo clippy --workspace --all-targets --locked -- -D warnings` | No warnings (the page crate and the `measure` feature included) |
| Format | `cargo fmt --all --check` | No difference |
| Build and the shipped-build name check | `bash scripts/check.sh` (step 3) | `dist/viewer` has none of the measurement names (now including `__ttInject`, `delayWindows`, `failNextWindow`, `holdApplied`, `tt:key-down`, `tt:move-started`, `tt:move-completed`, `tt:focus-frame`, `tt:inject-held`, `tt:inject-released`); `dist/viewer-measure` has every one |
| Coverage (the gate) | run by `scripts/check.sh` (step 5) | 80% or more lines on the engine, `EngineApi`, the contract and the decoder |
| Viewer-core coverage (reported, not a gate) | `cargo llvm-cov test -p timetravel-viewer-core --locked --summary-only` | Read the figure from the per-file rows under `crates/timetravel-viewer-core/`; the TOTAL line is not the figure |
| **The one pre-merge command** | `bash scripts/check.sh` | `check: PASSED`; about five minutes; per-step times printed; step 4c expected in 90 seconds or less |

## Chrome checks and measurements (outside `check.sh`, at the checkpoint)

Run after `bash scripts/check.sh` has passed on the branch, so `dist/viewer` and `dist/viewer-measure` are current. The exact command lines are written into `measure/README.md` in Code Generation; the scripts start their own servers on `127.0.0.1`. **Two kinds of invocation, never mixed.**

| Purpose | Script | Expect |
|---------|--------|--------|
| **Correctness** (injection allowed): keys and the focus line, announcement counts (scenarios 19g, 36, 47), scenario 36 on shipped controls (about 164 frames), hover, the injection scenarios 14, 15, 16, 19, 19a to 19g where reachable, 20, 44 and 48 to 52 read by the held request id, plain-window eligibility, network, storage, console | `measure/browser-checks.mjs` | Each check reported passed, failed or not run; the report states which stage each delay reached (planned, queued, running, received but not applied) and which scenarios ran only as logic tests (17, 18, 19h and any the injection cannot reach); the Chrome version and run mode recorded |
| **Performance** (fresh page; `__ttInject.count()` zero at the start and end of each run): keyboard latency on loaded data, and a key press that waits for a window in five phases (key handling, wait for the planner, the U5 load, U6 work after the response, drawing) with re-targets and exits listed apart | the new keyboard-latency script | p50 and p95 with run counts; the marks in order; native baseline kept apart, never subtracted |
| **Performance:** workload 5 (held Right across a window boundary, held Left on the return) and workload 6 (keyboard zoom anchored on the focus), and U5's four workloads re-run | `measure/frame-rate.mjs` | Active-interaction p50 and p95, frames over 16.7 ms, the repeat cadence and idle window waits reported separately; labelled full-gesture figures; slow frames from response handling counted; the U5 figures beside the B5 baseline |
| **Performance:** U5's windows (b) and (c) and time to first visible ticks, re-run | `measure/window-latency.mjs` | p50 and p95 with the phase breakdown, beside the B5 baseline, labelled headless-Chrome measurements the reviewer did not reproduce |
| Native timing of the new searches | a small release-mode program or ignored test in `timetravel-viewer-core` | Release-built, 1,000 runs after 100 over a full cache of 12 rows, commit hash recorded beside the figures; a baseline with no target |

## Expected tests (standard strategy)

A planning figure, not a gate: the acceptance criteria, scenarios 1 to 52 and the 80% engine floor are the gates.

| Area | Where | Estimated | What it proves |
|------|-------|-----------|----------------|
| Stops and the read model | `crates/timetravel-viewer-core/tests/stops.rs`, `tiles.rs`, `planner.rs` | 20 | Strict and inclusive searches over ticks and spans; the four answers; `wanted_bar` by the walk from the origin's own bar; `Blocked` by the `wanted_bar`'s segment; no stop beyond an unheld bar; `spans_between`, `status_text`, `unchecked_reason` |
| Window-failure map and `load_outstanding` | `tests/failure_map.rs`, `session.rs` | 14 | Only window failures enter the map; serial after the increment; greatest covering serial; the three clearing points; sizes return to zero; `load_outstanding` through the four stages, stale, tile-storing only, latched; `Outgoing::is_plain_window()`; the received-but-unapplied read |
| Reveal | `tests/viewport.rs` | 10 | Tick and span reveals forward and backward, clamps, exactness, the margin ratio, overflow unchanged, the worked numbers |
| Navigation: keys, focus, snapshot | `tests/navigation.rs` | 22 | U1's expectations kept; the exact key table; landing rules; snapshot after eviction with no announcement; blur; changed update |
| Navigation: the pending move | `tests/navigation_moves.rs` | 26 | One outcome per retry; planner before retry; survival through each load stage; re-target and no ping-pong; stalled wait; cancellation by every newer action; cancelled or superseded work moves nothing; the suppression matrix; repeat suppression; the queued line and its deferral |
| Selection and zoom | `tests/selection.rs` | 14 | The three outcomes after a removal; the unverified state with its reasons; `+`/`-` anchors; `0`; Enter on a span or status |
| Messages, inspector, hit, drawing plan | `tests/settings_message.rs`, `inspector.rs`, `hit.rs`, `drawing_plan.rs`, `viewer.rs` | 22 | Each text of I3; `blocked_move`; the focus line for each stop kind; `RowLabel` description; `Hit::Span` bar; hover once per frame; the three focus shapes and `[X]`; the canvas instruction text; plain-text rule |
| Node cases | `scripts/wasm-guard-check.mjs` | unchanged | U6 changes no JavaScript; the adapted `guard_check.rs` keeps the real-trap and failed-start scenarios |

## Test configuration

No new runner and no new dependency. The pure logic runs natively with `cargo test`; the real page runs only in the Chrome scripts. The stub read model with a settable load stage lives in `tests/common/stub_model.rs`. The 80% floor is scoped as the team said (the engine, `EngineApi`, the contract and the decoder); `timetravel-viewer-core` coverage is reported at the checkpoint and is not a gate, and the thresholds are never changed to make a step pass.

## Mocking and stubbing

The stub read model returns loaded tiles, a row plan per segment, `load_outstanding`, the failure map and a **settable load stage** (planned, queued in the waiting slot, running, received but not applied), so a test can hold a move at each stage, release it, cancel it or supersede it. The `Bridge` seam keeps U5's stubs (a document, a failed start, a trap, an answer held back). The real engine is reached natively through the bridge crate's text entry, as the earlier tests do.

## Test data

No committed test data is added. Scenario requests (the 7/8 grouped 2+2+3 at 1,500 Hz case, the 1,000-bar range, the 120 BPM 48 kHz 4/4 grid) are built in the tests; the refused fixture for `failNextWindow()` is an existing refused-input fixture. Scratch files from the Chrome scripts go under `target/`.

## Not run by the command

Safari, VoiceOver and every other screen reader (including how a polite text is read or repeated), Firefox (module-worker support, the three outstanding checks AX-15, AX-27/28 and AX-29, and the keyboard, pointer and wheel paths), a real trap outside headless Chrome and Node, normal non-headless windows and the **164-frame manual walkthrough** by a person stay **unverified** until they are run.
