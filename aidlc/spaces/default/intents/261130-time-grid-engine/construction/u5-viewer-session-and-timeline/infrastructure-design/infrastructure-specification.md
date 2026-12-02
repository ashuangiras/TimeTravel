# Infrastructure Specification — u5-viewer-session-and-timeline

TimeTravel is a local tool, so "infrastructure" is the developer's Mac, the toolchain, the build output of the viewer and the way the browser reaches it. U5 adds no hosted resource, service, network, storage, secret or environment, no crate, no npm package and no new tool. What it adds to the delivery is the worker's JavaScript files, a second page for the measurement build, and the extension of two existing checks. No questions were needed: every decision was settled by the owner's answers (Functional Design Q1 to Q6, NFR Requirements Q1 to Q3, NFR Design Q1 C) and the NFR Design approval.

## Sources

- **NDS** `../nfr-design/` (`performance-design.md` PD1 to PD10, `security-design.md` SC1 to SC12, `logical-components.md` LC29 to LC48), **NR** `../nfr-requirements/` (all files), **FD** `../functional-design/functional-spec.md` and `frontend-components.md`.
- **CMP** `../../../inception/domain-design/components.md`; **CS** `../../../inception/contract-design/contract-summary.md` (the `0.1` text contract, unchanged).
- **U1, U4** `../../u1-walking-skeleton/infrastructure-design/` and `../../u4-cross-surface-checks/infrastructure-design/` (the local-delivery pattern), and the workspace on `main` at `1388eb1`: `Trunk.toml`, `crates/timetravel-viewer/index.html`, `bridge-loader.js`, `bridge-loader-core.js`, `scripts/check.sh` (`build_viewer`), `scripts/wasm-guard-check.sh`, `scripts/wasm-guard-check.mjs`, `measure/serve.mjs`.
- **OWN** The owner's approval of the NFR Design (module worker, session-owned latch, no watchdog, answer cap of 8,388,608 UTF-16 code units checked in the worker, worker-trap and Firefox and Safari worker checks unverified).

## What exists and what U5 changes

| Resource | State after U5 | Requirement |
|----------|----------------|-------------|
| Developer machine | Apple-silicon macOS with the existing toolchain (Rust 1.93.1, `wasm32-unknown-unknown`, `cargo-llvm-cov` 0.9.2, `wasm-bindgen` 0.2.130, Trunk 0.21.14, Node v26.3.0, current Chrome); unchanged. The checkpoint records the installed versions and the Chrome version | NFR7.1 |
| Crate and npm dependencies | None added; `Cargo.lock` unchanged unless Code Generation finds that a feature of an existing crate must be enabled for the page (then it is a feature of that crate, listed at the checkpoint with the lock file). The worker uses the browser's own `Worker`; the scripts use only Node and `measure/cdp.mjs` | NFR9.1, NFR9.2 |
| Pure logic crate | `timetravel-viewer-core` grows the planner, tiles, rows, viewport, settings, hit test, drawing plan, bridge gate and session changes (LC29 to LC36); it keeps `#![forbid(unsafe_code)]` and is tested natively | NFR10.1, NFR8.1, NFR10.6 |
| Page crate | `timetravel-viewer` (`bridge.rs`, `app.rs`, `draw.rs`, the page) changes; the `measure` feature stays off by default and now also gates the marks and the hook. It remains the only crate Trunk builds | NFR4.4, NFR7.2 |
| Shipped JavaScript (new) | `bridge-client-core.js` (pure client core), `bridge-worker.js` (the module worker), `bridge-worker-core.js` (the worker's message handler); `bridge-loader.js` changes to create the worker and `bridge-loader-core.js` is unchanged. All are copied into `dist/viewer/` **unhashed** by `copy-file` links in `index.html` (the same way the loader is), because the worker is created from a stable file name | NFR10.5, NFR9.3 |
| Measurement-only files (new) | `bridge-loader-measure.js`, `bridge-worker-measure.js` and `index-measure.html`, in `crates/timetravel-viewer/`. They are loaded only by the measurement page and copied only into `dist/viewer-measure/` | NFR4.4 |
| Build output | `dist/viewer` (shipped) and `dist/viewer-measure` (measurement) stay git-ignored. The measurement variant is built from `index-measure.html` with `--html-output index.html` so it is served as the site root; the three Trunk builds of `build_viewer` (shipped, measurement, shipped again) keep their order, and the shipped build is last so `dist/viewer` is what the check judges and what `trunk serve` shows | NFR4.4, NFR8.4 |
| Local server | `trunk serve --offline` on `127.0.0.1:8080` (`Trunk.toml`, unchanged) serves the shipped page. A module worker and its imports are same-origin files from the same server, so no header, proxy or second origin is needed. The browser-check and frame-rate scripts do **not** use the `serve.mjs` command line: each starts its own in-process server with `startServer` from `measure/serve.mjs` (as `browser-checks.mjs` and `frame-rate.mjs` do today), mounting `dist/viewer-measure` (and `dist/viewer` for the checks that judge the shipped page) on `127.0.0.1` only | NFR7.3, NFR9.3 |
| Browser tools | The existing Chrome DevTools Protocol helper `measure/cdp.mjs` (**extended** to auto-attach to dedicated worker targets, so worker requests and worker console output can be observed) and the scripts `browser-checks.mjs`, `frame-rate.mjs`, `page-report.mjs` are extended, plus one new window-latency script; they reuse Node only, run on request and at the checkpoint, and are not part of `check.sh` | NFR8.2, NFR9.1 |
| Pre-merge script | `scripts/check.sh` gains **no step**. `index.html` and `index-measure.html` carry the Trunk `copy-file` links that copy the new JavaScript (Trunk does the copying, not `build_viewer`); `build_viewer` requires the new shipped files, builds the measurement variant from `index-measure.html`, and step 3's marker check searches for the new measurement-only names; step 4's Node guard check gains worker-core and client-core cases (see `cicd-pipeline.md`) | NFR8.4 |
| Places that spell the measurement-build command | The command that builds the measurement variant changes (it now names `index-measure.html` and `--html-output index.html`). Four places carry the old command and are updated in Code Generation so nobody builds a measurement page without the marks: the header comment of `Trunk.toml`, the header comment of `measure/browser-checks.mjs`, the missing-dist message in `measure/frame-rate.mjs`, and `measure/README.md` (two places); `build_viewer` in `scripts/check.sh` is the fifth and is the one that runs | NFR4.4, NFR8.4 |
| Scratch and results | Test and measurement runs write only under `target/` (git-ignored); figures go into the checkpoint evidence file. Nothing is written outside `target/` and `dist/` except the committed source files, the checkpoint documents and the README | NFR9.1 |
| Hosted resources, storage, network, secrets, environments | None | NFR9.1 |

## Page delivery (what the browser fetches)

| Facet | Design | Rationale |
|-------|--------|-----------|
| Files of the shipped page | `index.html`, the hashed stylesheet and viewer module Trunk writes, `bridge-loader.js`, `bridge-loader-core.js`, `bridge-client-core.js`, `bridge-worker.js`, `bridge-worker-core.js`, and the folder `bridge/` (`timetravel_bridge.js`, `timetravel_bridge_bg.wasm`) | The complete list is what `build_viewer` requires and what the network check expects (NFR9.3) |
| Worker creation | `bridge-loader.js` creates the worker from a URL resolved against its own location (`new Worker(new URL("./bridge-worker.js", import.meta.url), { type: "module" })`); the worker imports its sibling files by relative path and loads `./bridge/timetravel_bridge.js` by dynamic `import`, as the loader does on the page today | Same origin, no query, no `data:` or `blob:` URL (SC4) |
| Content types | The local server must give `.js` a JavaScript type (a module worker refuses other types) and `.wasm` the `application/wasm` type. `measure/serve.mjs` does (its `TYPES` table). `trunk serve` is expected to behave the same; that is **not yet recorded as evidence** and is confirmed by the first worker start in Chrome against the shipped page, which fails visibly if the type is wrong | Failure is visible, not silent (NFR10.5) |
| Requests | Every request, from the page and from the worker, is to `127.0.0.1`; no outside font, script, image or storage use (the browser check reports the requests it can observe from both targets) | NFR9.3 |
| Caching | Nothing is cached across runs by design; the measurement server sends no-cache headers as it does today, so worker startup includes the download | NFR3.2 |
| Isolation headers | None, for the shipped page or the measurement build. The scripts start their servers with `isolated: false` (as `browser-checks.mjs` and `frame-rate.mjs` do today), so the measurement runs of U5 use the browser's **coarser clock** (Chrome without cross-origin isolation rounds `performance.now()` to about 100 microseconds, against about 5 with the headers). That is a **stated limit of the figures**, recorded with them: it does not affect frame times or the millisecond-scale window figures materially, but it limits the resolution of the typical request's native-scale phases. Only the older `measure/index.html` bridge page keeps the isolated site. The design does not turn isolation on for U5; doing so would first need a check that the module worker and the WebAssembly still load under the isolation headers | NFR3.2 |

## Environments

| Environment | Use |
|-------------|-----|
| Developer Mac, `main` | The verified state; `bash scripts/check.sh` must pass on it after each squash merge |
| Developer Mac, the Bolt branch `bolt-5-u5-viewer-session-and-timeline` | Where the Bolt is built and checked; short-lived |
| `dist/viewer` | The shipped viewer, served by `trunk serve`, judged by the marker checks |
| `dist/viewer-measure` | The measurement variant, served by `measure/serve.mjs`; never shipped, never judged as the product |

No staging or production exists (hosting is a later decision, as in U1 to U4).

## Browsers and unverified checks

U5 runs the Chrome correctness checks and measurements at the checkpoint, outside `check.sh`. Carried forward as **unverified** until actually run: Safari, VoiceOver, the three Firefox checks (AX-15, AX-27/28, AX-29), a real trap in a non-Node engine, normal non-headless windows, and the new ones: **a real trap inside a real Web Worker** (the Node guard check covers the logic with a fake worker only), **module-worker support in Firefox and Safari**, and the pointer and wheel behaviour in Safari and Firefox. The checkpoint report lists each with its state. (NFR5.2)

## Assumptions & Open Questions

- Trunk 0.21.14 is assumed to accept the measurement page as its target (`trunk build … --features measure --dist dist/viewer-measure --html-output index.html crates/timetravel-viewer/index-measure.html`) and to copy the `bridge/` folder and the measurement JavaScript the same way as for `index.html`. The first build in Code Generation confirms it; if not, the measurement page is assembled by a copy step in `build_viewer` and the result is recorded. [assumption]
- The scripts' in-process servers already take a mounts list, so serving `dist/viewer-measure` (and `dist/viewer`) needs no change to `measure/serve.mjs`; confirmed on the first run. [assumption]
- `measure/cdp.mjs` today records console and log events for the one page session only. It must be extended with auto-attach to worker targets (`Target.setAutoAttach` with flattened sessions) for worker requests and worker console output to be seen. If the extension cannot obtain a worker session, the network and console checks report the **page only** and the gap is listed as unverified rather than passed. [assumption]
- The tool-generated upstream list for this stage has 31 IDs (those textually referenced by the NFR Design). NFR3.5, NFR4.3, NFR5.1, NFR8.1, NFR8.3 and NFR9.2 are not in it but are met by the same documents (pipeline notes in `cicd-pipeline.md`). [OWN]
- The names of the three new shipped JavaScript files and the measurement files are those of the NFR Design; a change in Code Generation is recorded in the checkpoint evidence. [NDS LC39 to LC48]
