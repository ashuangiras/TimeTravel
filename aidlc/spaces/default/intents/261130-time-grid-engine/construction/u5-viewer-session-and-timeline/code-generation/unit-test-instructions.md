# Unit Test Instructions — u5-viewer-session-and-timeline

The exact commands that verify U5, in the order they matter. All run from the repository root on the verified platform (Apple-silicon macOS, Rust 1.93.1, Node v26.3.0, current Chrome for the browser checks). For the viewer's pure logic the tests are written before the behaviour (the NFR Requirements adopted this for the viewer, stricter than the team's posture): the failing tests are committed against compiling stubs first. The page's interactions are tested as they are built, and their Chrome checks run at the checkpoint, outside `check.sh`.

## Commands

| Purpose | Command | Expect |
|---------|---------|--------|
| The unit-scoped test command | `cargo test -p timetravel-viewer-core --locked` | All pass; runs the pure logic, the ported U1 navigation tests and the contract-level checks through the bridge's text entry |
| Every native test | `cargo test --workspace --locked` | All pass; ignored tests (the matrix, the 24,000/24,001 halves, the writers) are not run |
| Estimate and planner alone | `cargo test -p timetravel-viewer-core --test estimate --test planner --locked` | All pass, including the upper-bound property over the 821 matrix requests |
| Tiles, rows and membership alone | `cargo test -p timetravel-viewer-core --test tiles --test rows --test membership --locked` | All pass |
| Viewport and scrollbar alone | `cargo test -p timetravel-viewer-core --test viewport --locked` | All pass, including the exact 2-bar and 1,000-bar floor views |
| Settings, messages, hit test, drawing plan alone | `cargo test -p timetravel-viewer-core --test settings_message --test layout --test hit --test drawing_plan --locked` | All pass, including scenarios 28 to 28e |
| Bridge gate and session alone | `cargo test -p timetravel-viewer-core --test bridge_gate --test session --locked` | All pass |
| Ported U1 navigation and viewer | `cargo test -p timetravel-viewer-core --test navigation --test viewer --test inspector --test grid --locked` | All pass, unchanged in behaviour |
| The Node guard check (real trap and failed starts, client core, worker core) | `bash scripts/wasm-guard-check.sh` | Every case of the list in `infrastructure-design/cicd-pipeline.md` passes; prints each case name |
| Lint | `cargo clippy --workspace --all-targets --locked -- -D warnings` | No warnings (the page crate and the `measure` feature included) |
| Format | `cargo fmt --all --check` | No difference |
| Build and the shipped-build marker checks | `bash scripts/check.sh` (step 3) | The shipped viewer has none of the measurement names; the measurement build has all |
| Coverage (the gate) | run by `scripts/check.sh` (step 5) | 80% or more lines on the engine, `EngineApi`, the contract and the decoder |
| Viewer-core coverage (reported, not a gate) | `cargo llvm-cov test -p timetravel-viewer-core --locked --summary-only` | Read the figure from the per-file rows under `crates/timetravel-viewer-core/`; the TOTAL line is not the figure |
| **The one pre-merge command** | `bash scripts/check.sh` | `check: PASSED`; about five minutes; per-step times printed; step 4c expected in 90 seconds or less |

## Chrome checks and measurements (outside `check.sh`, at the checkpoint)

Run after `bash scripts/check.sh` has passed on the branch, so `dist/viewer` and `dist/viewer-measure` are current. The exact command lines are written into `measure/README.md` in Code Generation; the scripts start their own servers on `127.0.0.1`.

| Purpose | Script | Expect |
|---------|--------|--------|
| Correctness checks of the page (scenarios, worker round trip and responsiveness, network and storage, console, announcements, structure and focus, the real worker trap, a worker start failure) | `measure/browser-checks.mjs` | Each check reported passed, failed or not run; none hidden; the Chrome version and run mode recorded |
| Window latency, worker startup, time to first visible ticks, idle window wait, response bytes and position counts, memory | the new window-latency script and `measure/page-report.mjs` | p50 and p95 with the phase breakdown; native baseline kept apart; no subtraction of native from browser time |
| Frame rate, four workloads | `measure/frame-rate.mjs` | Active-interaction p50 and p95, frames over 16.7 ms, frames measured; labelled full-gesture figures; slow frames from response handling counted |
| Native timing baseline | the native timing program (cases **h** and **i** in `measure/cases.txt`) | Release-built binary, commit recorded beside the figures |

## Expected tests (standard strategy)

A planning figure, not a gate: the acceptance criteria, scenarios 1 to 29, the Node case list and the 80% engine floor are the gates.

| Area | Where | Estimated | What it proves |
|------|-------|-----------|----------------|
| Estimate and planner | `crates/timetravel-viewer-core/tests/estimate.rs`, `planner.rs` | 30 | The estimate and window width; W3 fitting and both over-budget kinds; the upper bound over the 821 matrix and the range extent against the engine; scenarios 1 to 5, 16 to 18, 21, 25, 29; reuse, coalescing, follow-ups, no retry of a failed key, eviction with every tile in view, no loop for an over-budget eligible row |
| Tiles | `tests/tiles.rs` | 10 | Eight plus one pinned tile, logical-counter eviction, binary-search visible queries, exact times kept |
| Rows and membership | `tests/rows.rs`, `membership.rs` | 24 | R1 to R7 with exact texts and the 12-row cap; `rowset`; `members` stamped with the row-set number; stale queries discarded; `membership_state` against the engine's lists; scenarios 6, 7, 8 to 8e, 12, 26a, 26b, 27 |
| Viewport and scrollbar | `tests/viewport.rs` | 22 | Exact origin; pointer-anchored zoom; drag and clamps; overflow unchanged; the floor for both ranges and a wider track; far-from-origin stability; scrollbar scenarios 20, 20b |
| Settings and messages | `tests/settings_message.rs`, `layout.rs` | 18 | S1 to S3b with texts and focus target; long text refused or passed on; every new text pinned; row-count heights |
| Hit test and drawing plan | `tests/hit.rs`, `drawing_plan.rs` | 20 | Click versus drag; hit shapes; every row state distinct in shape and text; previous-result state; scenarios 28 to 28e and the 48 kHz regression; plain-text rule |
| Gate and session | `tests/bridge_gate.rs`, `session.rs` | 24 | One request plus one waiting; priorities; planner never withdraws an Update or membership query; superseded call finishes and is discarded; a superseded trap latches; `handling` set; `TooLarge` fails one request without latching; latest-wins; Update supersedes fetches |
| Ported U1 tests | `tests/navigation.rs`, `viewer.rs`, `inspector.rs`, `grid.rs` | existing | Behaviour unchanged, fed by tile-loading helpers; the Q9 walkthrough logic |
| Node cases | `scripts/wasm-guard-check.mjs` | 25 | The case list of `cicd-pipeline.md` (real trap and failed starts, client core, worker core including the cap boundary, the extra-field refusal) |

## Test configuration

No new runner and no new dependency. The pure logic runs natively with `cargo test`; the JavaScript cores run in plain Node through `scripts/wasm-guard-check.sh`, loaded from their text (so they are import-free). The real worker and the page run only in the Chrome scripts. The 80% floor is scoped as the team said (the engine, `EngineApi`, the contract and the decoder); `timetravel-viewer-core` coverage is reported at the checkpoint and is not a gate, and the thresholds are never changed to make a step pass.

## Mocking and stubbing

The `Bridge` seam is stubbed in tests: a stub that returns a document, one that fails to start, one that traps, and one that **holds its answer back** to test supersession (a call that cannot be interrupted, its result discarded, a trap still latching). The Node cases use a fake worker (a message queue with injectable `error` and `messageerror`) and a stub `postMessage`. The real engine is reached natively through the bridge crate's text entry, as the U1 tests already do, and in Node through the compiled bridge module.

## Test data

No committed test data is added. The estimate and range-extent tests read `fixtures/matrix/requests.jsonl` (821 requests); scenario requests (the 7/8 grouped 2+2+3 at 1,500 Hz case, the 48 kHz division of 24,001, the 1,000-bar range) are built in the tests. Nothing large is written: scratch files from the Chrome scripts go under `target/`.

## Not run by the command

**Actual counts at the checkpoint** (the table above is the planning figure): 315 viewer-core tests (711 in the workspace, 10 ignored), 61 Node guard cases, 60 Chrome checks, and 94.05 % viewer-core line coverage (reported, not a gate).

Safari, VoiceOver, Firefox (including module-worker support and the three outstanding Firefox checks AX-15, AX-27/28 and AX-29), a real trap in a non-Node engine and normal non-headless windows stay **unverified** until they are run. The real worker trap in Chrome is attempted at the checkpoint and stays unverified until it has actually run.
