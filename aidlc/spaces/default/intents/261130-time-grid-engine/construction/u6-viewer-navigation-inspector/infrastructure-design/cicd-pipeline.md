# Local Delivery Pipeline — u6-viewer-navigation-inspector

The pipeline stays local: one check script run on the owner's Mac before each squash merge, plus Chrome checks and measurements run on request and at the checkpoint. U6 adds **no step** to `scripts/check.sh` (the registered verification command, `bash scripts/check.sh`); it extends one variable and the tests inside existing steps. No hosted CI, deployment, promotion, feature flags or secrets are added.

## Sources

- **NDS** `../nfr-design/` (performance, security and logical components; "How the measurement build's injection reaches the lifecycle"); **NR** `../nfr-requirements/performance-requirements.md` (NFR3 to NFR6), `tech-stack-decisions.md` (NFR8.1 to NFR8.4, NFR9).
- **U5** `../../u5-viewer-session-and-timeline/infrastructure-design/cicd-pipeline.md` and `scripts/check.sh` on `main` (`cbb8a61`): `MEASURE_NAMES` at line 282, `check_marker`, `build_viewer`, `scripts/wasm-guard-check.sh`.
- **TP** `aidlc/spaces/default/memory/team.md` and `project.md`, and the owner's approvals recorded in the Functional Design, NFR Requirements and NFR Design.

## The check script after U6

| # | Step | What U6 adds to it | Gate |
|---|------|--------------------|------|
| 1, 2 | Format, lint | New Rust in `timetravel-viewer-core` and the page crate (including the `measure` feature's injection module) is formatted and passes Clippy with warnings as errors over every target. The accessor `Outgoing::is_plain_window()` is a boolean so the private `Purpose` type is not exposed (no `private_interfaces` warning) | Fails the check |
| 2b | Lint, engine force-wide | Unchanged (U6 changes no engine code) | Fails the check |
| 3 | Build and shipped-build marker checks | `build_viewer` and its required-file list are unchanged (no new shipped file). **`MEASURE_NAMES` gains ten names**: `__ttInject`, `delayWindows`, `failNextWindow`, `holdApplied`, `tt:key-down`, `tt:move-started`, `tt:move-completed`, `tt:focus-frame`, `tt:inject-held`, `tt:inject-released`. `check_measure_names` (called from `build_viewer`) searches the shipped `dist/viewer` for each and requires each to be **present** in `dist/viewer-measure` (so each must be a string literal in the measurement output; see the infrastructure specification). `clear`, `count` and `gate` are not searched | Fails, listing the files |
| 3b, 3c | Dependency confinement, test-data size | Unchanged; no dependency is added, no committed data is added | Fails |
| 4 | Tests | `cargo test --workspace --locked` runs the new native tests of `timetravel-viewer-core`: the key table, `Navigation` (focus snapshot, pending move, reveal, zoom anchors, selection decision, announcements), the read-model searches, `load_outstanding`, the window-failure map and its clearing points, the inspector texts and the board feed, against a **stub read model with a settable load stage** (planned, queued, running, received but not applied). The Node guard check is **unchanged in its JavaScript cases**: U6 changes no JavaScript. `guard_check.rs` (the test-only page module that drives the real `ViewerState`) imports `Key` and calls `ViewerState::key`, `focus_gained` and others, which U6 replaces and extends, so it is expected to need updating in Code Generation; the adaptation is listed at the checkpoint and the four real-trap and failed-start scenarios keep running | Fails |
| 4b, 4c | Forced-wide engine run, cross-surface matrix | Unchanged; U6 changes no engine, contract or CLI code, so these are rerun as regression only | Fails |
| 5 | Coverage | Unchanged: `cargo llvm-cov test` with `COVERAGE_IGNORE` as today (it excludes `timetravel-viewer-core`), 80% floor on the engine scope. The `timetravel-viewer-core` figure is **reported** at the checkpoint by the separate on-demand command `cargo llvm-cov test -p timetravel-viewer-core --locked --summary-only`, read from the per-file rows | Fails below 80% |

The Chrome checks, the keyboard-latency measurement, the frame-rate workloads and the native timing of the new searches are **not** steps of this script (NFR8.2, owner Q3 A); they need a browser and the measurement build, which the script builds, and they run at the checkpoint.

## Chrome checks and measurements (outside `check.sh`)

| Item | Design |
|------|--------|
| When | On request, and once at the checkpoint after `bash scripts/check.sh` passes on the branch (so `dist/viewer` and `dist/viewer-measure` are current) |
| Two kinds of run, never mixed | **Correctness runs** (`browser-checks.mjs`, injection allowed). **Performance runs**: one measured run of one figure by `measure/window-latency.mjs` (the U5 re-run of windows (b) and (c) and time to first visible ticks), the keyboard-latency script or `frame-rate.mjs` (one repetition of one workload), each starting from a **fresh page** and reading `__ttInject.count()` at the start and the end, requiring zero both times; a run that finds otherwise is **discarded and listed**, and the repetition is made again. The two kinds are separate invocations, so an armed injection cannot carry over |
| What runs | `measure/browser-checks.mjs` (extended: the keys and the focus line, announcement counts, scenario 36 on shipped controls, the injection scenarios 14, 15, 16, 19, 19a to 19g where reachable, 20, 44 and 48 to 52, plain-window eligibility, network, storage, console); `measure/frame-rate.mjs` (workloads 5 and 6, and U5's four re-run); `measure/window-latency.mjs` (U5's windows (b) and (c) and time to first visible ticks, re-run); a new keyboard-latency script (key to frame on loaded data; key to focus with a window wait, in five phases); the native timing of the new searches; `measure/cdp.mjs` (held-key helper and the missing K1 keys) |
| Re-run of U5's figures | U5's window workloads (b) and (c), its time to first visible ticks and its four frame-rate workloads run once on the U6 build with the same method, and are reported beside the B5 baseline, labelled pre-fix, headless-Chrome measurements the reviewer did not reproduce |
| Server | Each script starts its own in-process server with `startServer` from `measure/serve.mjs`, `isolated: false`, mounting `dist/viewer-measure` for injection checks and figures and `dist/viewer` for the checks that judge the shipped page. The coarser clock is recorded with the figures |
| Build command for the measurement variant | Unchanged from U5: `trunk build --release --offline --locked --features measure --dist dist/viewer-measure --html-output index.html crates/timetravel-viewer/index-measure.html`, in `build_viewer`, the `Trunk.toml` header, the `browser-checks.mjs` header, the `frame-rate.mjs` message and `measure/README.md` |
| Browser | Current Chrome on the Mac through `measure/cdp.mjs`; the Chrome version and the run mode are recorded with every figure |
| Output | Printed and copied into the checkpoint evidence file; nothing is committed except that file and the short `docs/checkpoints/b6-u6-viewer-navigation-inspector.md` |
| A failed check | The Bolt is not offered for approval until it is fixed or the owner accepts it with the failure stated |
| Carried unverified | Safari, VoiceOver and other screen readers, the three Firefox checks, keyboard, pointer and wheel paths in Firefox and Safari, a real trap outside headless Chrome and Node, normal non-headless windows, the 164-frame manual walkthrough (NFR5.2) |

## Requirement notes (where each pipeline property is met)

| Requirement | How the pipeline meets it |
|-------------|---------------------------|
| NFR8.1 | The pure logic is specified by tests written first in `timetravel-viewer-core` (the failing-test commit precedes the behaviour commit for each module), run natively in step 4 |
| NFR8.2 | Page interactions are checked in Chrome at the checkpoint; the injection reaches the real lifecycle without touching the shipped build |
| NFR8.3 | The 80% floor stays engine scope; viewer-core coverage is printed for the checkpoint |
| NFR8.4 | No new step; the one script change is the extended `MEASURE_NAMES`; step times are printed as before |
| NFR4.4, NFR10.8 | Step 3 proves the shipped build clean of the injection and the marks and the measurement build complete; performance runs prove zero injection by `count()` |
| NFR10.1, NFR10.6 | `forbid(unsafe_code)` is a build setting; the searches, retry, reveal and queue are pure functions, tested without a clock or a browser; the planner-before-retry order is asserted by a native test |
| NFR10.5 | The handoff through planned, queued, running and received-but-unapplied, cancellation, supersession and the suppression cases are covered by native tests with the stub, and by the real-page checks for the scenarios the page can reach |
| NFR10.7 | Each bound and each clearing point of the window-failure map is asserted by native tests |
| NFR9.1, NFR9.2 | No dependency or tool is added; the confinement step and `Cargo.lock` show it |
| NFR9.3 | The browser check counts requests and reads the storage areas after a keyboard session |
| NFR7.1 to NFR7.3 | Apple-silicon macOS, Leptos on Canvas 2D built by Trunk, the server bound to `127.0.0.1`; the checkpoint states the versions and the address |

## Procedure for U6 (order matters)

| Step | What happens |
|------|--------------|
| 1 | Start from the verified `main` at `cbb8a61` (the verified B5 code is `f2c94bf`) and create one short-lived branch `bolt-6-u6-viewer-navigation-inspector`. |
| 2 | Tests first for the pure logic (key table, `Navigation`, read-model searches, `load_outstanding`, the window-failure map, inspector and board feed) with the stub read model: commit the failing tests with compiling stubs so the red commit fails on behaviour. Include the planner-before-retry order, the four-stage handoff, cancelled and superseded moves, the suppression matrix and the board update. |
| 3 | Implement the pure logic until the tests pass, including the two shipped accessors. |
| 4 | Build the page: the key, blur and hover handlers, the frame order, the focus line and inspector; write each interaction's browser check as it is built. |
| 5 | Add under the `measure` feature the injection module, the new marks, `__ttMeasure.gate()` and the refused fixture; extend `MEASURE_NAMES`; add the held-key helper to `measure/cdp.mjs`. Confirm the measurement build contains every new name. |
| 6 | Run `bash scripts/check.sh`; record each step time and the total against the aims. |
| 7 | Run the correctness checks, then the performance runs and the U5 re-run in separate invocations; record the figures, the Chrome version and run mode and the injection counter readings; propose provisional keyboard targets; list the unverified items. |
| 8 | Update the interaction spec, the mockup notes, `unit-of-work.md` and `components.md` where U6 settles them; write the checkpoint evidence (full file in the unit record, short summary in `docs/checkpoints/`, README notes). |
| 9 | The owner approves at the checkpoint; only then is the branch squash-merged into `main` as one commit, `bash scripts/check.sh` is run on the merged commit, and the branch is deleted. Nothing is merged and no later unit is started before that approval. |

## Registering the command

`bash scripts/check.sh` stays registered; U6 adds no step to it, so no change to the registered command is proposed. The extended name list is part of approving the Bolt at its checkpoint.

## Rollback, deployment and secrets

| Topic | Design |
|-------|--------|
| Deployment, promotion, feature flags, artifacts, hosted CI | None, as in U1 to U5; the CI Pipeline stage, if it runs, documents this local check |
| Rollback | Revert the Bolt's single squash commit on `main`; delete an unmerged branch. The injection is not feature-flagged in the product: it does not exist there |
| Hung browser | The Chrome scripts bound every wait and close the browser they started |
| Secrets | None |

## Stage to gate mapping

| Pipeline step | Requirement it gates | Gate or recorded |
|---------------|----------------------|------------------|
| Format, lint | NFR10.1, NFR8.1 | Gate |
| Build, required files, marker check | NFR4.4, NFR10.8, NFR8.4 | Gate |
| Tests: pure logic | NFR1.1, NFR2.1, NFR10.2 to NFR10.7, NFR8.1 | Gate |
| Coverage (engine scope) | NFR8.3 | Gate (80%) |
| Chrome correctness checks | NFR6.1 to NFR6.7, NFR8.2, NFR9.3, NFR10.4, NFR10.5, NFR10.8 | Required at the checkpoint, not in `check.sh` |
| Keyboard latency, frame rate, U5 re-run | NFR3.1 to NFR3.4, NFR3.7, NFR4.1 to NFR4.3 | Recorded; no keyboard target is set |
| Injection counter zero in performance runs | NFR4.4 | Required at the checkpoint |
| Pre-merge time | NFR8.4 | Recorded, not a gate |

## Assumptions & Open Questions

- The extended name list adds nothing measurable to step 3's time; the total is known only after the first implementation run and is reported with proposals if the five-minute aim is missed (the 821-request matrix is never trimmed). [OWN]
- The exact command lines of the Chrome scripts are fixed in Code Generation and documented in `measure/README.md`. [NDS LC58]
