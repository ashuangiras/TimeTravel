# Local Delivery Pipeline — u5-viewer-session-and-timeline

The pipeline stays local: one check script run on the owner's Mac before each squash merge, plus Chrome checks and measurements run on request and at the checkpoint. U5 adds **no step** to `scripts/check.sh` (the registered verification command, `bash scripts/check.sh`); it extends three things inside the existing steps. No hosted CI, deployment, promotion, feature flags or secrets are added.

## Sources

- **NDS** `../nfr-design/` (PD1 to PD10, SC4 to SC12, LC29 to LC48, "Technology and quality-gate design"); **NR** `../nfr-requirements/performance-requirements.md` (NFR3, NFR4), `tech-stack-decisions.md` (NFR8.1 to NFR8.4, NFR9).
- **U4** `../../u4-cross-surface-checks/infrastructure-design/cicd-pipeline.md` and `scripts/check.sh`, `scripts/wasm-guard-check.sh`, `scripts/wasm-guard-check.mjs` on `main` (`1388eb1`).
- **TP** `aidlc/spaces/default/memory/team.md` and `project.md`, and the owner's approvals recorded in the Functional Design, NFR Requirements and NFR Design.

## The check script after U5

| # | Step | What U5 adds to it | Gate |
|---|------|--------------------|------|
| 1, 2 | Format, lint | New Rust in `timetravel-viewer-core` and the page crate is formatted and passes Clippy with warnings as errors over every target, including the `measure` feature build | Fails the check |
| 3 | Build and shipped-build marker checks | `build_viewer`: the required-file list gains `bridge-client-core.js`, `bridge-worker.js` and `bridge-worker-core.js`; the **measurement variant is built from `index-measure.html`** (`--html-output index.html`) with the `measure` feature; the **marker check** now searches the shipped `dist/viewer` for every measurement-only name (`__ttMeasure`, `__ttBridgeMemoryBytes`, `bridge-loader-measure`, `bridge-worker-measure`, `data-draw-count`, `engineMs` and each `tt:` mark by its full name) and requires each to be present in `dist/viewer-measure`; the existing guard_check search stays | Fails, listing the files |
| 3b, 3c | Dependency confinement, test-data size | Unchanged; no dependency is added, so confinement holds, and no committed data is added | Fails |
| 4 | Tests | `cargo test --workspace --locked` runs the new native tests of `timetravel-viewer-core` (estimate, planner, tiles, rows and membership, viewport, settings and messages, hit test and drawing plan, bridge gate, session; including the AC7.2.3 scenarios and the 48 kHz over-budget regression). The same step runs the **Node guard check**, extended as set out in "The Node guard check after U5" below | Fails |
| 4b, 4c | Forced-wide engine run, cross-surface matrix | Unchanged. U5 changes no engine, contract or CLI code, so these are rerun as regression only | Fails |
| 5 | Coverage | Unchanged: `cargo llvm-cov test` over the same packages with `COVERAGE_IGNORE` as today (it excludes `timetravel-viewer-core`, so step 5 judges the engine scope only), 80% floor. The `timetravel-viewer-core` figure is **reported** at the checkpoint, not gated, by a separate on-demand command with no ignore pattern: `cargo llvm-cov test -p timetravel-viewer-core --locked --summary-only` (named here; confirmed on the first run). The figure is read from the per-file rows under `crates/timetravel-viewer-core/`; the TOTAL line also counts the contract, engine and bridge lines the tests reach and is **not** the viewer-core figure | Fails below 80% |

The Chrome checks, the window-latency measurement, the frame-rate workloads and the memory reads are **not** steps of this script (NFR8.2, owner Q3 A). They need a browser and the measurement build, which the script builds, and they run at the checkpoint.

## Chrome checks and measurements (outside `check.sh`)

| Item | Design |
|------|--------|
| When | On request, and once at the checkpoint after `bash scripts/check.sh` passes on the branch (so `dist/viewer` and `dist/viewer-measure` are current) |
| What runs | `measure/browser-checks.mjs` (extended: drag and wheel anchoring, click versus drag, density, unavailable, waiting and over-budget states, the exact 225-frame view, row changes during a background load, the worker round trip, network, storage, console, announcements and structure, **a real worker trap** and **a worker start failure** as set out below); `measure/frame-rate.mjs` (four workloads); a new window-latency script; the native timing program for the baseline; cases **h** and **i** in `measure/cases.txt`; `measure/cdp.mjs` extended to auto-attach to worker targets |
| Worker trap and start failure (Chrome) | **Real worker trap:** the script's `override` hook (already used to force a failure of the wasm file) serves a test-only replacement (the hook always answers `text/plain` today, which a module script refuses, so `startServer`'s `override` result gains an optional `contentType` in Code Generation, a small change to `measure/serve.mjs` listed at the checkpoint) for `bridge/timetravel_bridge.js` whose `handle_request` runs the hand-assembled `unreachable` module of `scripts/wasm-guard-check.mjs`; expected: the page stays responsive to pan, zoom and Update grid, one latch, one message, one console line. **Worker start failure:** the existing wasm 500 override; expected: the same. Both are attempted at the checkpoint; the first stays **unverified until it has actually run** (owner's decision) |
| Server | Each script starts its own in-process server with `startServer` (from `measure/serve.mjs`), `isolated: false`, mounting `dist/viewer-measure` for the measurement and the figure-taking runs and `dist/viewer` for the checks that must judge the shipped page. The `trunk serve --offline` server is the one the person uses and is checked once for content types (see the infrastructure specification). The figures therefore use Chrome's coarser clock, which is recorded with them |
| Build command for the measurement variant | `trunk build --release --offline --locked --features measure --dist dist/viewer-measure --html-output index.html crates/timetravel-viewer/index-measure.html`, written in `build_viewer`, the `Trunk.toml` header, the `browser-checks.mjs` header, the `frame-rate.mjs` missing-dist message and `measure/README.md` (assumption: confirmed by the first build) |
| Browser | Current Chrome on the Mac through the DevTools Protocol helper `measure/cdp.mjs`; the Chrome version and the run mode (headless or not) are recorded with every figure |
| Output | Printed and copied into the checkpoint evidence file; nothing is committed except that file and the short `docs/checkpoints/b5-u5-viewer-session-and-timeline.md` |
| Exact commands | Documented in `measure/README.md` and the project README in Code Generation |
| A failed check | The Bolt is not offered for approval until it is fixed or the owner accepts it with the failure stated |
| Carried unverified | The real worker-trap check, Firefox and Safari worker support, Safari and Firefox pointer and wheel behaviour, VoiceOver, the three Firefox checks, normal non-headless windows (NFR5.2) |

## The Node guard check after U5

**How it is run.** `scripts/wasm-guard-check.sh` builds the bridge and the test-only `guard_check` module as today and starts `scripts/wasm-guard-check.mjs` with the same three arguments plus **two more paths**: `<client-core.js>` (`bridge-client-core.js`) and `<worker-core.js>` (`bridge-worker-core.js`). The script loads each of the three JavaScript files from its text through a `data:` URL, as it already does for `bridge-loader-core.js`. That method only works for a file with **no `import` statements**, so the design requires all three cores to be import-free: the worker core receives `createBridgeLoader` (and the cap constant it owns) as parameters, the client core receives the worker factory, and the imports and the dynamic `import()` of the bridge live only in `bridge-worker.js` and `bridge-loader.js`, which the check does not load (they are covered by the Chrome checks).

**The existing real-trap and real-failed-start scenarios stay.** The page's `call_bridge` awaits a promise after U5, so `guard_check.rs` and the four existing scenarios are adapted in Code Generation to a promise-returning `timetravelBridge` (the Node harness wraps `createBridgeLoader` directly, with no worker, so the real WebAssembly trap and the two real failed starts keep running through the real loader, the real `call_bridge` guard and the real `ViewerState`). That adaptation is a change to existing files, listed at the checkpoint.

**One case list, and the layer that proves each case**

| Case | Layer that proves it | Expected result |
|------|----------------------|-----------------|
| Real WebAssembly trap; real failed start (not a module; a module without the export) | Real loader and real `ViewerState` in `guard_check` (as today, adapted to promises) | One failure message and one latch; later requests refused with the latched wording |
| Trap in a **superseded** call still latches | Session tests (native, scripted `Bridge`) for the rule; `guard_check` with the real `ViewerState` for the effect | Latched whatever the request's state |
| A failed key is not retried; a failed Add drops its tentative row | Session tests (native) | As FD W5b and R2 |
| Worker failure with a call in the worker (`error`, `messageerror`) | Client core with a fake worker | The call in the worker rejects once; later events ignored |
| Worker failure while idle | Client core with a fake worker | The failure is recorded; the **next** `handleRequest` (and `whenReady` if not settled) rejects with it |
| Malformed message: unknown `type`, a missing or non-matching `id`, a non-string `text` or `detail` | Client core with a fake worker | Protocol failure, handled as a worker failure |
| An extra field on any message, including `engineMs` on an `answer` and a `memory` message, reaching the **shipped** core | Client core with a fake worker | **Protocol failure** (a field outside the type's declared fields is refused; this closes the format of SC4). With the measurement extension table, the same messages are accepted |
| `too-large` message | Client core with a fake worker; session tests for the effect | Maps to a request failure (`AnswerTooLarge`) that does **not** latch; the previous grid is kept |
| Answer at the cap and just over it | Worker core with a stub `postMessage` | 8,388,608 code units posted as an `answer`; 8,388,609 posted as a text-free `too-large` |
| One request in the worker; a second is not posted | Worker core, and the gate (native tests) | The worker core never has two calls; the gate holds one waiting |

The monitoring alert for this check refers to this list rather than keeping its own.

## Requirement notes (where each pipeline property is met)

| Requirement | How the pipeline meets it |
|-------------|---------------------------|
| NFR8.1 | The pure logic is specified by tests written first in `timetravel-viewer-core`, run natively in step 4 (stricter than the team's test-after posture for the viewer, as adopted at NFR Requirements) |
| NFR8.2 | Browser interaction checks are written as each interaction is built and run at the checkpoint; the pure JavaScript cores are covered in step 4's Node check |
| NFR8.3 | The 80% floor stays engine scope; viewer-core coverage is printed for the checkpoint |
| NFR8.4 | No new step; the one script change is `build_viewer` and the extended marker check, plus the Node cases; step times are printed as before |
| NFR4.4 | Marker check in step 3 proves the shipped build clean and the measurement build complete |
| NFR10.1, NFR10.6 | `forbid(unsafe_code)` in the logic crate is a build setting; Clippy covers the page; the planner and drawing plan are pure functions, so their tests need no clock or browser |
| NFR10.5 | Failure handling is covered by the session tests (a failed window, row and membership key is not retried, a failed Add drops its tentative row, the latch) and by the Node worker cases |
| NFR10.7 | Bounded resources (one request in the worker plus one waiting, eight plus one tiles, 12 rows, the 10,000-position budget) are asserted by native tests and the gate cases; the **answer cap** is asserted by the worker-core boundary cases (8,388,608 code units posted as an `answer`, 8,388,609 posted as a text-free `too-large`) |
| NFR10.12 | The bridge guard is re-hosted behind the worker. Evidence: the extended Node guard check keeps the real trap and the real failed starts through `createBridgeLoader` and the real `ViewerState` latch, and adds the client-core and worker-core cases (below); the Chrome real-trap and start-failure checks add the worker layer at the checkpoint |
| NFR9.1, NFR9.2 | No dependency or tool is added; the confinement step and `Cargo.lock` show it |
| NFR9.3 | The browser check counts requests from the page and the worker and reads the storage areas |
| NFR7.1, NFR7.2, NFR7.3 | Apple-silicon macOS, Leptos on Canvas 2D built by Trunk, the server bound to `127.0.0.1` (as recorded in `Trunk.toml`); the checkpoint states the versions and the address |

## Procedure for U5 (order matters)

| Step | What happens |
|------|--------------|
| 1 | Start from the verified `main` at `1388eb1` and create one short-lived branch `bolt-5-u5-viewer-session-and-timeline`. |
| 2 | Tests first for the pure logic (estimate, planner, tiles, rows and membership, viewport, settings, hit test, drawing plan, gate, session): commit the failing tests with compiling stubs so the red commit fails on behaviour. Include the 225-frame AC7.2.3 scenarios, the 48 kHz over-budget regression and the bar 1,000,000 window. |
| 3 | Implement the pure logic until the tests pass; then the JavaScript cores with their Node cases (written first for the client core and worker core). |
| 4 | Build the page: the worker and shim, `bridge.rs`, the page and drawing, the interactions; write each interaction's browser check as it is built. |
| 5 | Extend `scripts/check.sh` (`build_viewer`, the marker check) and `scripts/wasm-guard-check.sh` and `.mjs`; add the measurement page and files; update the four other places that spell the measurement build command (see the infrastructure specification). |
| 6 | Run `bash scripts/check.sh`; record each step time and the total against the aims. |
| 7 | Run the Chrome checks and measurements; record the figures, the Chrome version and run mode; propose a provisional window target; list the unverified items. |
| 8 | Update the interaction spec, the mockup state row, `unit-of-work.md`, `components.md`, FR7.9 and AC7.2.2 with the retain-as-unverified outcome; write the checkpoint evidence (full file in the unit record, short summary in `docs/checkpoints/`, README notes). |
| 9 | The owner approves at the checkpoint; only then is the branch squash-merged into `main` as one commit, `bash scripts/check.sh` is run on the merged commit, and the branch is deleted. |

## Registering the command

`bash scripts/check.sh` stays registered; U5 adds no step to it, so no change to the registered command is proposed. The extended marker check and Node cases are part of approving the Bolt at its checkpoint.

## Rollback, deployment and secrets

| Topic | Design |
|-------|--------|
| Deployment, promotion, feature flags, artifacts, hosted CI | None, as in U1 to U4; the CI Pipeline stage, if it runs, documents this local check |
| Rollback | Revert the Bolt's single squash commit on `main`; delete an unmerged branch. The worker is not feature-flagged: reverting the commit restores the synchronous bridge |
| Hung browser or worker | The Chrome scripts bound every wait and close the browser they started; there is no watchdog for a stalled worker in the product (owner decision), and a reload recovers it |
| Secrets | None |

## Stage to gate mapping

| Pipeline step | Requirement it gates | Gate or recorded |
|---------------|----------------------|------------------|
| Format, lint | NFR10.1, NFR8.1 | Gate |
| Build, required files, marker check | NFR4.4, NFR8.4 | Gate |
| Tests: pure logic | NFR1.1, NFR2.1, NFR10.2 to NFR10.7, NFR8.1 | Gate |
| Node guard check: client core, worker core | NFR10.5, NFR10.7, NFR4.4, NFR8.2 | Gate |
| Coverage (engine scope) | NFR8.3 | Gate (80%) |
| Chrome correctness checks | NFR6.1 to NFR6.4, NFR8.2, NFR9.3, NFR10.4, NFR10.5 | Required at the checkpoint, not in `check.sh` |
| Window latency, frame rate, memory, worker startup | NFR3.1 to NFR3.4, NFR3.7, NFR4.1, NFR4.2 | Recorded; only the typical-request 50 ms is a target |
| Pre-merge time | NFR8.4 | Recorded, not a gate |

## Assumptions & Open Questions

- The extra Trunk build for the measurement page adds a little to step 3; the total is known only after the first implementation run and is reported with proposals if the five-minute aim is missed (the 821-request matrix is never trimmed). [OWN]
- The exact command lines of the Chrome scripts are fixed in Code Generation and documented in `measure/README.md`. [NDS LC43]
