# Checkpoint evidence: u5-viewer-session-and-timeline (Bolt 5)

Branch `bolt-5-u5-viewer-session-and-timeline`, built from `main` at `1388eb1`; measured at commit `b195010`. Apple M1 Pro (10 logical processors, 32 GiB), macOS 26.7.3, Rust 1.93.1, cargo-llvm-cov 0.9.2, wasm-bindgen 0.2.130, Trunk 0.21.14, Node v26.3.0, Google Chrome 158.0.8127.89 **headless** (real mouse, wheel and key events through the Chrome DevTools Protocol; window 1400 x 913 CSS px, device pixel ratio 1, canvas 1350 px, track 1200 px). Run on 2026-12-02. No other platform or browser was run.

## 1. What was built

| Area | Result |
|------|--------|
| Pure logic (`timetravel-viewer-core`) | New `estimate`, `planner`, `tiles`, `rows`, `membership`, `hit`, `drawing_plan`, `bridge_gate`, `board`; changed `viewport`, `settings`, `message`, `session`, `layout`, `grid`, `viewer`, `navigation`, `inspector`. U1's navigation and click behaviour is ported onto the read model with its tests intact and no new key behaviour |
| Engine call | Moved into a **module Web Worker** behind the existing bridge interface; contract `0.1` unchanged. One live request plus one waiting slot, priority Update grid, row fetch, window fetch, membership query; a superseded call finishes and is discarded; the session is the single latch owner and a trap latches even when superseded; no watchdog |
| Answer cap | 8,388,608 UTF-16 code units, checked in the worker before posting; `too-large` fails one request, keeps the previous grid and does not latch. Tested at exactly 8,388,608 (passes) and 8,388,609 (fails) in Node |
| Viewer | Checked settings (1 to 1,000 bars, N = 1,001), numbered updates, up to 12 rows with Add and Remove, windows within 10,000 estimated positions, eight reusable tiles plus one pinned tile, pointer-anchored wheel zoom, drag pan with clamps, scrollbar, 24 px floor between adjacent frames, density bands (4 px per row), and distinct unavailable, waiting, over-budget and load-failed rows |
| Build | `bash scripts/check.sh` builds `dist/viewer` and the measurement variant `dist/viewer-measure` (from `index-measure.html`); the marker check proves the 16 measurement-only names are absent from the shipped build and present in the measurement build |
| Chrome scripts | `measure/browser-checks.mjs` (60 checks), `window-latency.mjs`, `frame-rate.mjs`, `viewer-driver.mjs`; `cdp.mjs` attaches to workers; `serve.mjs` `override` accepts a content type; cases **h** and **i** added to `cases.txt` |
| Documents | FR7.9 and AC7.2.2 amended together (third outcome: retain as unverified); the outcome carried into the interaction spec, the mockup state row, the unit definition and the component catalogue; README viewer section |

## 2. Checks run (Step 22)

`bash scripts/check.sh` on the branch: **PASSED**. The first run, before the independent review, took **5 min 25 s**. The review found a defect (section 8), and after its fixes the check passed twice more: **6 min 47 s** straight after the edits (a rebuild of the viewer crates) and **6 min 05 s** warm. Aim: about 5 minutes; step 4c aim: 90 s. The aim is missed in the two later runs; steps that the fixes did not touch (4b, 4c) were 5 to 10 % slower too, so part of the gap is machine load, not code. The slowest steps are listed below and nothing was dropped.

| Step | First run | Warm run after review fixes | Baseline on `main` (5 min 19 s) |
|------|------|------|------|
| 0 environment | 1 s | 1 s | 1 s |
| 1 format | 1 s | 0 s | 1 s |
| 2 lint | 4 s | 6 s | 10 s |
| 2b lint (engine, force-wide) | 1 s | 1 s | 0 s |
| 3 build and shipped-build marker checks | 16 s | 20 s | 18 s |
| 3b dependency confinement | 1 s | 3 s | 2 s |
| 3c test-data size and presence | 1 s | 1 s | 0 s |
| 4 tests | 1 min 24 s | 1 min 35 s | 1 min 11 s |
| 4b tests (engine, force-wide) | 50 s | 59 s | 1 min 00 s |
| **4c cross-surface matrix** | **56 s** (aim 90 s: met) | **1 min 01 s** (met) | 1 min 05 s |
| 5 coverage | 1 min 50 s | 1 min 58 s | 1 min 31 s |
| **Total** | **5 min 25 s** | **6 min 05 s** | 5 min 19 s |

The slowest steps are coverage (about 2 min), tests (1 min 24 s to 1 min 35 s) and 4c (about 1 min); step 4 grew by 13 to 24 s with the viewer tests and the Node cases. The 821-request matrix is intact. Every earlier internal checkpoint run also passed (5 min 42 s, 5 min 10 s, 5 min 53 s, 6 min 03 s, 5 min 02 s).

- `cargo test --workspace --locked`: **711 passed, 0 failed, 10 ignored** (B4 ended at 489 passed). The 10 ignored are the matrix tests, the model half and the file writers; none runs in steps 4 or 5.
- `cargo test -p timetravel-viewer-core --locked`: 315 passed, 0 failed (312 before the review fixes; 3 tests were added for them).
- Node guard check (`scripts/wasm-guard-check.sh`): **61 of 61 cases pass**, including the real trap and the failed starts through the real loader, a worker failure with a call in the worker and while idle, a malformed message, the extra-field refusal (`engineMs` and `memory` on the shipped core), `too-large` not latching, the cap boundary, and one call in the worker.
- **Coverage gate** (engine, `EngineApi`, contract, decoder): **97.69 %** lines; floor 80 %. Unchanged from B4, as no engine or contract code changed.
- **Viewer-core coverage** (reported, not a gate; `cargo llvm-cov test -p timetravel-viewer-core --locked --summary-only`, per-file rows): **94.05 %** lines (4,218 lines, 251 missed). Lowest files: `layout.rs` 81.01 %, `grid.rs` 91.12 %, `planner.rs` 91.82 %, `session.rs` 92.28 %, `inspector.rs` 92.66 %, `viewport.rs` 91.34 %. 100 %: `board.rs`, `bridge_gate.rs`, `settings.rs`.
- The estimate is never below the engine's count over the 821-request matrix, so no widening was needed (A1).

## 3. Chrome correctness checks (Step 23)

`node measure/browser-checks.mjs`: **60 of 60 checks passed** on Chrome 158.0.8127.89 headless, none skipped and none reported as a GAP. The checks are named by scenario and criterion in the script's output (for example F3 scenarios 28 to 28d, F4 scenario 28e, P3 to P6 drag, wheel, click and scrollbar, N1 to N7 windows, rows and failure paths), plus AX-01/03/04, AX-13, AX-15, AX-16, AX-18, AX-20/21/22/25, AX-27/28 (contrast, a design aim, nothing below target) and AX-29 (usable at 1,024 px).

| Check | Result |
|-------|--------|
| **X4 real WebAssembly trap inside the real module worker** (a hand-assembled `unreachable` for tempo 77, served by a test-only replacement of the bridge module) | **Passed**: one latch, one message ("The engine failed. Reload the page to try again. (internal-failure)"), one console line, grid kept, Zoom in, wheel and drag still worked, 20 animation frames in 300 ms, a second Update grid showed the same wording with no second console line |
| **X5 worker start failure** (the server answers 500 for the `.wasm` file) | **Passed**: "The engine could not start in the browser. Reload the page to try again.", one console line, page responsive |
| X1 network and storage | All 11 requests to 127.0.0.1 (4 from the worker); no storage on the page or the worker |
| X2 console | A full session leaves the page and worker console empty; a probe line in the worker is seen |
| X3 focus | One Tab stop on the Timeline, no announcement on focus, not a live region, focus ring at least 2 px |
| X6 measurement build | The ten marks and `memory()` exist; the shipped page has none |

Under `trunk serve --offline` (debug build, `127.0.0.1:8080`): the page, `bridge-loader.js`, `bridge-worker.js`, `bridge-client-core.js`, `bridge-worker-core.js` and `bridge/timetravel_bridge.js` are served as `text/javascript`, the `.wasm` as `application/wasm`, the page as `text/html`; the worker starts and V1, A1, A3, X1 and X2 pass against it (5 of 5).

## 4. Measurements (Step 23; measured targets, not gates)

All figures: Chrome 158 headless, measurement build (`dist/viewer-measure`, release) with the engine in the module worker, `performance.now()` with 0.1 ms steps (not cross-origin isolated). These figures were taken at `b195010`, **before** the review fixes of section 8; the fixes change only session bookkeeping and the selection verdict, not the request, parse, apply or draw path, so the figures were not repeated. The 60 Chrome checks were re-run after the fixes (60 of 60). Native figures come from the release `timetravel-measure` binary built from `b195010` and are **kept apart**: no native figure is subtracted from a browser figure.

### 4.1 Window latency (NFR3.1, NFR3.2)

| Case (runs) | Response | Bridge call as one whole (worker round trip) p50 / p95 | Inside the worker (`engineMs`) p50 / p95 | Parse (page) | Apply (page) | Trigger to first visible ticks p50 / p95 |
|-------------|----------|------|------|------|------|------|
| (a) typical request, 2 bars, rows 2 to 6 (200 after 20) | 25,305 bytes, 96 positions | 15.8 / 16.4 ms | 0.2 / 0.4 ms | 0.3 / 0.4 ms | 0.2 / 0.3 ms | 32.3 / 33.1 ms |
| (b) full-budget window, 119 bars (50 after 5) | 1,554,942 bytes, 5,712 positions | 9.8 / 10.4 ms | 7.1 / 7.6 ms | 8.5 / 8.7 ms | 4.8 / 5.0 ms | 36.1 / 50.4 ms |
| (c) first window of the 1,000-bar view (50 after 5) | 1,531,700 bytes, 5,712 positions | 18.2 / 19.1 ms | 7.1 / 7.3 ms | 8.5 / 8.6 ms | 5.5 / 5.7 ms | 33.5 / 34.6 ms |

- Idle window wait (request wanted to applied) in (b): p50 23.5 ms, p95 24.5 ms. Trigger to applied: (a) 16.7 / 17.4 ms, (b) 26.0 / 40.1 ms, (c) 32.5 / 33.6 ms. One draw: 0.3 to 0.5 ms.
- **Native baseline (kept apart):** case a 0.098 / 0.104 ms (25,305 bytes); case h 5.223 / 5.317 ms (1,554,942 bytes); case i 5.276 / 6.013 ms (1,531,700 bytes). The browser response bytes equal the native ones.
- **Worker startup**, apart from the warm figures (`tt:worker-created` to `tt:worker-ready`, 10 cold page loads): p50 54.4 ms, p95 81.6 ms, min 15.5 ms, max 81.6 ms.
- The 50 ms line (NFR3.1) applies to the typical request on the native library and the initialized bridge: native p95 0.104 ms. Beside it, the browser worker round trip p95 is 16.4 ms. Reported, not judged.
- The round trip for (a) is 15.8 ms although the engine takes 0.2 ms: in headless Chrome the answer reaches the page about one frame later. The cause was not isolated, so it is reported as a combined duration.

### 4.2 Frame rate (NFR4.1, NFR4.3): four workloads, three runs each, active interaction (idle window wait excluded)

| Workload | Frames | p50 / p95 | Over 16.7 ms | Over 20 ms | Slow frames with a response in them | Target 60 FPS |
|----------|--------|-----------|--------------|------------|-------------------------------------|---------------|
| 1 default grid, 2 bars, rows 2 to 6 | 3,249 | 16.7 / 16.8 ms | 1,166 | 0 | 0 | met (60.0 FPS) |
| 2 1,000-bar range, windows load during the gesture | 2,449 | 16.7 / 16.7 ms | 952 | 0 | 3 (run 1; 0 in runs 2 and 3) | met (60.0 FPS) |
| 3 heaviest Fit view, 2 bars and 12 rows | 2,694 | 16.7 / 16.7 ms | 999 | 0 | 0 | met (60.0 FPS) |
| 4a close-up at the single-frame floor from a 2-bar range | 2,862 | 16.7 / 16.8 ms | 1,045 | 0 | 0 | met (60.0 FPS) |
| 4b the same from a 1,000-bar range | 4,105 | 16.7 / 16.7 ms | 1,307 | 0 | 0 | met (60.0 FPS) |

- About a third of frames count as "over 16.7 ms" because the 0.1 ms clock quantisation puts a 16.7 ms frame on either side of the line; none was over 20 ms (a missed vsync). Read the 20 ms column.
- Full-gesture figures (labelled separately) equal the active-interaction ones: the idle-wait frames were 0 of every run. Workload 2 had 3 idle waits in run 1: p50 27.7 ms, p95 40.1 ms; 3 requests, 5,661,987 response bytes.
- Draw time p50 / p95: workload 1 0.2 / 0.3 ms, workload 2 0.5 / 0.7 ms, workload 3 3.4 / 3.6 ms (the heaviest), workload 4a 0.2 / 0.3 ms, workload 4b 0.3 / 0.5 ms.
- These are headless-Chrome figures. They say nothing about a normal window with a real display refresh, which stays unverified.

### 4.3 Memory (NFR3.7), side by side and never summed

Full-budget window (2 tiles): viewer WebAssembly linear memory 12.9 to 15.0 MiB, bridge 7.9 MiB. Full cache (9 tiles, one pinned): viewer 32.0 to 32.6 MiB, bridge 7.9 MiB. Whole browser (resident set of the process tree): 850 to 883 MiB before the page, peak 884 to 915 MiB (five runs).

### 4.4 Provisional window target (accepted by the owner at the B5 approval; a target, not a gate)

The owner accepted the targets below on 2026-12-02. They rest on pre-fix, headless-Chrome figures that the independent reviewer did not reproduce.

| Figure | Measured | Proposed provisional target |
|--------|----------|------------------------------|
| Trigger to first visible ticks, a full-budget or 1,000-bar first window, p95 | 50.4 ms and 34.6 ms | 100 ms |
| Warm worker round trip of a full-budget window, p95 | 10.4 ms | 25 ms |
| Cold worker startup, p95 | 81.6 ms | 150 ms |
| Typical request (NFR3.1) | native p95 0.104 ms | keep the existing 50 ms p95 |
| Frame rate, active interaction | 60.0 FPS pooled, 0 frames over 20 ms | keep 60 FPS |

Each proposal is roughly twice the measured p95 and is for headless Chrome on this machine only.

## 5a. Owner decisions at the B5 approval (2026-12-02)

- **Performance:** the provisional p95 targets in 4.4 are accepted; the 50 ms p95 typical-request and 60 FPS targets stay. The B5 timings are pre-fix, headless-Chrome measurements that the reviewer did not reproduce.
- **Selection and status:** the interim text-only indication for a retained, unverified selection is accepted; the inspector status is carried into U6. Loading and updating messages may clear silently on success; failures still show their error message.
- **Tests:** division 2,496 for scenario 8b and the recorded test counts are accepted. The acceptance criteria, scenarios 1 to 29, the Node cases and the 80 % engine coverage floor remain the gates.

## 5. Findings for the owner (design and process)

1. **Scenario 8b erratum.** With rows 3 and 5 the 2,490-division row costs 4 x (1 + 3 + 5 + 2,490) = 9,996 and fits the budget, so no membership query is needed. The tests use 2,496 (10,020 over the budget; 9,988 alone). The functional spec now says 2,496 (8b, 8c, 8e), with an erratum line.
2. **W2 step 5 follow-up requests** (visible span wider than one window) cannot occur at the 1,200 px track; a 20,000 px track test covers them (note A11).
3. **T5 against scenario 11b:** tested as a clamp, unchanged when already at the edge (note A12).
4. The estimate is never below the engine's count over the 821-request matrix.
5. **A6 ruler frame labels** (frames beside bar numbers at 16 bars or fewer) had no drawing shape; a `RulerFrame` shape was added.
6. **A checkpoint-1 test bug** (a failed-update test delivered the malformed-request document) was found in checkpoint 2 and fixed.
7. **Update grid with an identical request keeps the view** (FD U3), so `window-latency.mjs` sets the view back before each Update.
8. **Status lines** ("Loading ticks...", "Updating rows...") had no end-of-load wording in the spec; a silent clearing entry was added. The design should confirm it.
9. **Interim selection rule on Remove** uses engine evidence (reaches, none reaches, unchecked); a retained selection draws no marker or guide line. Chrome check N6 covers the unverified path with 1/24000 as the only row left: "Selection kept. Not yet checked whether 1/24000 beat reaches the selected tick."
10. The instructions text lists only the keys that work now; U6's keys are left out. Zoom buttons zoom around the origin (U1 behaviour); the anchor on the focused tick belongs to U6.
11. The page `body` has `min-width: 1024px`, so check P7 narrows the `.timeline` element rather than the window.
12. Without cross-origin isolation the rAF clock quantises to 0.1 ms (see 4.2).
13. Case 8c (a remaining row that can never be queried) has no native viewer-core test; Chrome check N6 covers it. Scenario 21 (eviction with every tile in view) is native-only.
14. Process: developers twice wrote files with `python3` or `sed -i` against the rules; both were reported and cleaned up.

## 6. Files changed outside the viewer crates

`scripts/check.sh` (build, marker check), `scripts/wasm-guard-check.sh` and `.mjs` (61 Node cases), `measure/` (`cdp.mjs`, `serve.mjs`, `browser-checks.mjs`, `frame-rate.mjs`, `window-latency.mjs`, `viewer-driver.mjs`, `cases.txt`, the two case request files, `README.md`, `report.js`, `index.html`, `bridge-timing.js`), `Trunk.toml` (header), the root `README.md`, and the inception documents: `requirements.md`, `stories.md`, `interaction-spec.md`, `mockups.md`, `unit-of-work.md`, `unit-of-work-story-map.md`, `components.md`, and this unit's functional spec and traceability. `Cargo.lock` is unchanged and no dependency was added.

## 7. Unverified (carried forward until actually run)

- Safari (not driven: `safaridriver` needs an administrator's password) and VoiceOver.
- Firefox: module-worker support, the three outstanding checks (AX-15, AX-27/28, AX-29), pointer and wheel.
- A real WebAssembly trap and a worker start failure in a browser other than headless Chrome (both **ran and passed in headless Chrome**; a trap in a non-Node, non-Chrome engine is unverified).
- Chrome in a normal (non-headless) window; the 60 FPS figure and latency in a window with a real display refresh.
- Keyboard use beyond arrows and Enter, and the keyboard explanation of AC7.2.3: U6.
- The manual walkthrough at about 164 frames for AC7.2.3 (the automated check uses the exact 225-frame view).

## 8. Independent review of this Code Generation

**Iteration 1: NOT-READY (1 major, 4 minor).** The reviewer ran `cargo test -p timetravel-viewer-core` (312 passed) and the Node guard check (61 of 61) and read the code, the evidence and the traceability.

| Finding | What was done |
|---------|---------------|
| **Major: a replaced or cleared waiting Update left its number in the pending set.** Pressing Update grid twice or more while the worker was busy (or a latch arriving while an Update waited) left "update pending" true for good: the button read "Updating ...", Add and Remove answered "Please wait", and the planner stopped fetching. No test covered it | Fixed in `session.rs`: a waiting Update's number is forgotten when a newer Update replaces it, when the latch clears the slot and when planning is skipped after a latch. Two tests were written first and failed for that reason (three presses with a busy worker; a latch while an Update waits), then pass. Chrome checks re-run: 60 of 60 |
| Minor: the selection verdict after Remove read the engine's list from one tile only, so a row listed by a second tile could be called "checked, does not reach" and the selection cleared without engine evidence | Fixed: the lists of every tile that holds the position are combined (`TileStore::reaching`, `ReadModel::membership`, `Navigation::evidence`). A test with two tiles (rows 1/2 to 1/6 and a row fetch for 1/8) failed first and passes |
| Minor: a retained-as-unverified selection draws no marker or guide line; only the board line "Selection kept. Not yet checked whether ... reaches the selected tick." shows it | **For the owner to confirm** as the interim: the visible status in the inspector belongs to U6 (its wording is U6's). Recorded in section 5, item 9 |
| Minor: two weak traceability targets (NFR7.2, NFR10.2) | NFR7.2 now points at `crates/timetravel-viewer/Cargo.toml`; NFR10.2 at `tests/settings_message.rs` (the typed-text proof; `tests/drawing_plan.rs` has the drawn-text test) |
| Minor: `unit-test-instructions.md` still lists planning counts only | The actual counts are added beside them |

The reviewer also checked and found consistent: the gate priority order, the superseded-call latching, the 8,388,608 cap with a strict `>`, the 10,000-position budget, N = 1,001, the 12-row and 8 + 1 tile limits, the 24 px floor, checked arithmetic in the viewport, no panics, no `innerHTML`, no storage or network use, sanitized pointer values, no measurement-only name in the shipped build, and FR7.9 and AC7.2.2 against R4 and R4a.

A re-check of the fixed work is recorded as iteration 2 (the iteration cap is 2).
