# Infrastructure Specification — u6-viewer-navigation-inspector

TimeTravel is a local tool, so "infrastructure" is the developer's Mac, the toolchain, the build output of the viewer and the way the browser reaches it. U6 adds no hosted resource, service, network, storage, secret or environment, no crate, no npm package, no new tool and **no new shipped JavaScript file**. What it adds to the delivery is Rust inside the two viewer crates (decisions in `timetravel-viewer-core`, handlers and the measurement-only injection in `timetravel-viewer`), two read-only accessors in the shipped core, new measurement names, and the extension of the Chrome scripts. No questions were needed: every decision was settled by the owner's answers (Functional Design Q1 to Q6 and A1 to A4, NFR Requirements Q1 to Q3, NFR Design Q1 to Q3) and the approvals of those stages.

## Sources

- **NDS** `../nfr-design/` (`performance-design.md`, `security-design.md`, `logical-components.md` LC49 to LC60), **NR** `../nfr-requirements/` (all files), **FD** `../functional-design/functional-spec.md` and `frontend-components.md`.
- **CMP** `../../../inception/domain-design/components.md`; **CS** `../../../inception/contract-design/contract-summary.md` (the `0.1` text contract, unchanged).
- **U5** `../../u5-viewer-session-and-timeline/infrastructure-design/` (the page delivery, the measurement variant and the checks this unit extends) and the workspace on `main` at `cbb8a61` (the verified B5 code is `f2c94bf`): `Trunk.toml`, `crates/timetravel-viewer/index.html`, `index-measure.html`, `bridge-worker-measure.js`, `scripts/check.sh` (`MEASURE_NAMES`, `check_measure_names`, `build_viewer`), `measure/cdp.mjs`, `measure/serve.mjs`.
- **OWN** The owner's approvals recorded in the Functional Design, NFR Requirements and NFR Design: the U5 loader is unchanged; injection is measurement-build only, never active in a performance run, one-shot and never eligible on a pin, row or membership request; the real-page and pure-logic scenario split; screen-reader behaviour and the manual walkthrough stay unverified.

## What exists and what U6 changes

| Resource | State after U6 | Requirement |
|----------|----------------|-------------|
| Developer machine | Apple-silicon macOS with the existing toolchain (Rust 1.93.1, `wasm32-unknown-unknown`, `cargo-llvm-cov` 0.9.2, `wasm-bindgen` 0.2.130, Trunk 0.21.14, Node v26.3.0, Chrome 158.0.8127.89 at B5); unchanged. The checkpoint records the installed versions and the Chrome version | NFR7.1 |
| Crate and npm dependencies | None added; `Cargo.lock` unchanged. The scripts use only Node and `measure/cdp.mjs` | NFR9.1, NFR9.2 |
| Pure logic crate | `timetravel-viewer-core` gains `Navigation` (replacing the interim port), the read-model additions, the window-failure map, the inspector and board additions and **two read-only, behaviour-neutral accessors** the injection needs (`Outgoing::is_plain_window()` and a read of the ids received and not yet applied; the bridge gate already exposes `in_worker()` and `waiting_kind()`), because the crate has no `measure` feature. It keeps `#![forbid(unsafe_code)]` and is tested natively | NFR10.1, NFR8.1, NFR10.6, NFR10.8 |
| Page crate | `timetravel-viewer` (`app.rs`, `scheduler.rs`, `pointer.rs`, `draw.rs`, `measure.rs`) changes: the key, blur and hover handlers, the frame order, and under the `measure` feature a new injection module and the new marks. The `measure` feature stays off by default. It remains the only crate Trunk builds | NFR4.4, NFR7.2, NFR10.8 |
| Shipped JavaScript | **None added or changed.** `bridge-loader.js`, `bridge-loader-core.js`, `bridge-client-core.js`, `bridge-worker.js` and `bridge-worker-core.js` are U5's, unchanged (the owner's rule) | NFR3.1, NFR7.2 |
| Measurement-only files | `bridge-loader-measure.js`, `bridge-worker-measure.js` and `index-measure.html` are U5's, **unchanged**: the injection acts in the page crate's `send` and apply path, not in the worker | NFR4.4, NFR10.8 |
| Build output | `dist/viewer` (shipped) and `dist/viewer-measure` (measurement) stay git-ignored; `build_viewer` keeps its three Trunk builds in the same order, shipped last, so `dist/viewer` is what the check judges and what `trunk serve` shows | NFR4.4, NFR8.4 |
| Local server | `trunk serve --offline` on `127.0.0.1:8080` (`Trunk.toml`, unchanged). The Chrome scripts each start their own in-process server with `startServer` from `measure/serve.mjs`, `isolated: false`, bound to `127.0.0.1`, mounting `dist/viewer-measure` for the injection checks and the figures and `dist/viewer` for the checks that must judge the shipped page | NFR7.3, NFR9.3 |
| Browser tools | `measure/cdp.mjs` gains a **held-key helper** (`keyDown` events with `autoRepeat: true` at a set cadence and a final `keyUp`, beside the existing `press()`) and **key support it lacks today**: Home and End (sent as text now), `+`, `-` and `0` (they fall through to a path with wrong key codes) and the aliases `=` and the keypad keys; Shift with the arrows already works through `press()`'s `modifiers`; `browser-checks.mjs`, `frame-rate.mjs` and `window-latency.mjs` (the U5 re-run) are extended; one new keyboard-latency script; all reuse Node only, run on request and at the checkpoint, and are not part of `check.sh` | NFR8.2, NFR9.1 |
| Native timing of the new searches | A small release-mode program or an ignored timing test in `timetravel-viewer-core` (no dependency), 1,000 runs after 100 over a full cache of 12 rows, with the commit hash of the binary recorded | NFR3.4 |
| Pre-merge script | `scripts/check.sh` gains **no step**. Step 3's `MEASURE_NAMES` gains ten names (below); its two controls (absent from `dist/viewer`, present in `dist/viewer-measure`) are unchanged. Steps 4 and 5 run the new native tests and the existing coverage | NFR8.4, NFR10.8 |
| Scratch and results | Runs write only under `target/` (git-ignored); figures go into the checkpoint evidence file. Nothing is written outside `target/` and `dist/` except the committed source files, the checkpoint documents and the README | NFR9.1 |
| Hosted resources, storage, network, secrets, environments | None | NFR9.1 |

## The measurement names the shipped-build check must know

`check.sh` searches `dist/viewer` for each name in `MEASURE_NAMES` and requires each to be present in `dist/viewer-measure` (`check_measure_names`, called from `build_viewer`; `check_marker` is the unrelated force-wide check). U6 adds ten, so that the variable becomes the U5 names plus:

| Name | Kind | Where it appears in the measurement build |
|------|------|-------------------------------------------|
| `__ttInject` | the hook object on `window` | a string in the injection module's setup (the property name set on `window`) |
| `delayWindows`, `failNextWindow`, `holdApplied` | members of the hook | strings set as properties of the hook |
| `tt:key-down`, `tt:move-started`, `tt:move-completed`, `tt:focus-frame` | marks | string literals passed to `performance.mark` |
| `tt:inject-held`, `tt:inject-released` | marks | string literals passed to `performance.mark` |

Two consequences for Code Generation. **Each name must exist as a string literal in the measurement build's output** (a Rust identifier does not survive compilation), otherwise the presence control fails and the check cannot be trusted; the hook members are therefore set by string name (`Reflect::set` or `js_name`). **`clear`, `count` and `gate` are not searched** (too generic, as `setView` and `memory` are for U5); `count` and `clear` are members of `__ttInject` and `gate` a member of `__ttMeasure`, and their absence from the shipped build follows from the absence of the hook objects. The two shipped accessors in the core carry no measurement name.

## Page delivery (what the browser fetches)

Unchanged from U5: the shipped page is `index.html`, the hashed stylesheet and viewer module Trunk writes, the five shipped bridge JavaScript files, and the folder `bridge/` (`timetravel_bridge.js`, `timetravel_bridge_bg.wasm`); the worker is created from `bridge-loader.js` by a relative URL; every request is to `127.0.0.1`; nothing is cached across runs by the measurement server. The viewer module grows by U6's code; no file is added to the list that `build_viewer` requires.

| Facet | Design | Rationale |
|-------|--------|-----------|
| Content types | `.js` as JavaScript and `.wasm` as `application/wasm` by `measure/serve.mjs`; `trunk serve --offline` behaves the same (confirmed by U5's checkpoint for the shipped page) | U5, unchanged |
| Isolation headers | None. The scripts start their servers with `isolated: false`, so measurements use Chrome's coarser clock (about 100 microseconds). Key-to-frame figures are in milliseconds and frame times are frame-scale, so the limit does not matter materially; it is recorded with every figure, as in U5 | NFR3.2 |
| Two kinds of run, never mixed | **Correctness runs** (injection allowed) and **performance runs** (injection forbidden) are separate invocations of the scripts; a performance run loads a fresh page of `dist/viewer-measure` and reads `__ttInject.count()` at its start and end, requiring zero both times | NFR4.4 |

## Environments

| Environment | Use |
|-------------|-----|
| Developer Mac, `main` | The verified state; `bash scripts/check.sh` must pass on it after each squash merge |
| Developer Mac, the Bolt branch `bolt-6-u6-viewer-navigation-inspector` | Where the Bolt is built and checked; short-lived, created from `main` at `cbb8a61` |
| `dist/viewer` | The shipped viewer, served by `trunk serve`, judged by the marker checks |
| `dist/viewer-measure` | The measurement variant, served by the scripts' own servers; never shipped, never judged as the product |

No staging or production exists (hosting is a later decision, as in U1 to U5).

## Browsers and unverified checks

U6 runs the Chrome correctness checks and measurements at the checkpoint, outside `check.sh`. Carried forward as **unverified** until actually run: Safari, VoiceOver and every other screen reader (including how a polite text is read or repeated), the three Firefox checks (AX-15, AX-27/28, AX-29), module-worker support and pointer, wheel and keyboard paths in Firefox and Safari, a real trap outside headless Chrome and Node, normal non-headless windows, and the **164-frame manual walkthrough** by a person. The checkpoint report lists each with its state. (NFR5.2)

## Assumptions & Open Questions

- The ten new names are found by the presence control only if each is a string literal in the measurement output; the first measurement build in Code Generation confirms it, and any name that is not is set through a string-keyed property instead. [assumption]
- The two shipped accessors (`Outgoing::is_plain_window()` and the received-but-unapplied ids read) are read-only and change no behaviour; the checkpoint lists them as the only shipped changes made for the measurement build's benefit. [NDS]
- The held-key helper's cadence (about every 33 ms) and `autoRepeat` flag are the Chrome DevTools Protocol's own; whether Chrome delivers `keydown` events with `repeat: true` for them is confirmed by the first keyboard run and recorded. [assumption]
- The tool-generated upstream list for this stage may omit some NFR IDs the NFR Design covers (as in U5); every one of the 41 is mapped in `traceability.json`. [OWN]
