# Logical Components — u5-viewer-session-and-timeline

Where the NFR patterns apply in U5: the pieces it adds or changes, what can fail in each and how far a failure reaches. These are logical components; file names are fixed in Code Generation within these rules. Numbering continues after U4's LC28.

## Sources

- **NR** `../nfr-requirements/`; **ND** the other files in this folder (PD = performance design, SC = security design); **NDQ** `nfr-design-questions.md` (Q1 C, the worker).
- **FD** `../functional-design/functional-spec.md` and `frontend-components.md` (the components, the rules W, T, R, S, U, M); **U1 to U4** `../../u1-walking-skeleton/nfr-design/logical-components.md`, `../../u4-cross-surface-checks/nfr-design/logical-components.md`.

## Component inventory

| # | Logical component | Contains | Kind | Change in U5 | NFR patterns that apply |
|---|-------------------|----------|------|--------------|-------------------------|
| LC29 | Estimate and planner | `estimate.rs`, `planner.rs` in `timetravel-viewer-core`: the estimate `E`, the fitted rows, wanted items, requests, `failed` and `suppressed` keys | Library (pure) | **New** | Pure function of state (SC11); never builds a request over the budget (SC10); tested against the 821-request matrix (NFR2.1) |
| LC30 | Tiles | `tiles.rs`: compact parsed tiles, the pinned tile, logical-counter LRU, visible queries by binary search | Library (pure) | **New** | PD6, PD7; eight plus one tile bound (SC10) |
| LC31 | Rows and membership | `rows.rs`, `membership.rs`: the row list, tentative row, `rowset`, `members` statuses stamped with the row-set number | Library (pure) | **New** | FD R2 to R6; evidence belongs to the current row set (SC11) |
| LC32 | Viewport and scrollbar | `viewport.rs` (changed): exact origin and span, `zoom_at`, `pan_by`, clamps, floor, scrollbar maths | Library (pure) | **Changed** | Exact times (NFR1.1); sanitized values (SC3) |
| LC33 | Settings and messages | `settings.rs`, `message.rs` (changed): S2 to S3b, R1 texts, the new texts and the latched wording | Library (pure) | **Changed** | Plain text (SC1); no length limit of its own (SC2) |
| LC34 | Hit test and drawing plan | `hit.rs`, `drawing_plan.rs`: click versus drag, the hit shapes, the list of shapes for a view | Library (pure) | **New** | PD5, PD7, PD8; sanitized events (SC3) |
| LC35 | Bridge gate | `bridge_gate.rs` in `timetravel-viewer-core`: one request in the worker, one waiting (the planner sets or withdraws its own window or row fetch on each run; a pending Update or membership query is not withdrawn by it, PD2), priorities, superseded ids; it reports outcomes and owns **no latch** | Library (pure) | **New** | PD2, PD3; one live request; a trap latches even if superseded (SC9) |
| LC36 | Session | `session.rs` (changed): numbered updates, `epoch`, `rowset`, supersession, the answer disposition (live, superseded, discard), the **single latch owner**, the `handling` set of request keys (received, not yet applied), the `Bridge` seam kept | Library (pure) | **Changed** | PD3, PD4; FD U1 to U5, W5 to W7 |
| LC37 | Page | `timetravel-viewer/src/app.rs`, `draw.rs`, a pointer module and a scheduler: components of the page, event handlers, the draw scheduler (one draw per frame when flagged), the three response-handling tasks | Page (shipped) | **Changed** | PD4, PD5, PD9; text nodes only (SC1); event sanitizing (SC3) |
| LC38 | Page bridge client | `bridge.rs` (changed): `call_bridge` awaits a `JsFuture`, maps a rejection to `BridgeAnswer::Trapped` and a start failure to `StartFailed`, applies the answer cap as `BridgeAnswer::TooLarge` (the worker checks it before posting; a request failure, no latch), reports receipt and apply to the session (which owns the `handling` set), drives the gate | Page (shipped) | **Changed** | PD1, PD3, PD4, PD4a; SC5, SC9 |
| LC39 | Page shim | `bridge-loader.js` (changed): the `timetravelBridge` global; creates the module worker and hands it to `bridge-client-core.js` | JavaScript asset (shipped) | **Changed** | PD1; SC4 |
| LC47 | Bridge client core | `bridge-client-core.js` (new, pure): matches replies to requests by `id`, validates every message, maps a worker `error`, `messageerror`, protocol failure or start failure to one rejection (the request in the worker, or the next `handleRequest` and `whenReady` if idle; it records the first failure and ignores later events), with an **injectable worker factory**; the core takes an optional **extension table** (extra message types and an extra answer field), which only the measurement files (`bridge-loader-measure.js`, `bridge-worker-measure.js`) pass in to add the `memory` message and `engineMs`, so the shipped core and its closed message check name neither; run by the Node guard check with a fake worker (a superseded trap, a worker failure with a call in the worker, a worker failure while idle, a malformed message); the three cores (`bridge-client-core.js`, `bridge-worker-core.js`, and the existing loader core) are **import-free** so the Node check can load each from its text, and receive their dependencies as parameters | JavaScript asset (shipped) | **New** | PD3; SC4, SC9 |
| LC40 | Worker | `bridge-worker.js` (new, a **module worker**) imports `bridge-loader-core.js` and `bridge-worker-core.js` (new, the message handler, run by the Node check with a stub): loads the bridge by dynamic `import`, answers `request`, reports `ready`, `start-failed`, `trap` | JavaScript asset (shipped) | **New** | PD1, PD3; SC4; the trap guard is `bridge-loader-core.js` unchanged |
| LC41 | Bridge module | The engine's WebAssembly module (`timetravel_bridge`), the text contract `0.1` | Existing, shipped | Unchanged (now runs inside the worker) | Contract text unchanged; trap still a catchable exception |
| LC42 | Measurement layer | `#[cfg(feature = "measure")]` code in the page; `bridge-loader-measure.js`, `bridge-worker-measure.js` and `index-measure.html`; the marks (`tt:request-wanted`, `tt:request-sent`, `tt:response-received`, `tt:parsed`, `tt:applied`, `tt:first-draw`, `tt:draw-start`, `tt:draw-end`, `tt:worker-created`, `tt:worker-ready`), `engineMs`, `__ttMeasure` and `__ttBridgeMemoryBytes` | Measurement build only | **New** | SC8; PD10; the shipped build contains none of it |
| LC43 | Browser check and measurement scripts | `measure/browser-checks.mjs`, `frame-rate.mjs` (extended), a new window-latency script, cases **h** and **i** in `measure/cases.txt` and the native timing program; the step-3 marker search names include the new marks and `engineMs` | Developer tools | **Extended** | Run on request and at the checkpoint, not in `check.sh` (NFR8.2); reuse `cdp.mjs`, no package (NFR9.1) |
| LC44 | Pre-merge command | `scripts/check.sh`: `build_viewer()` copies the new JavaScript files into `dist/viewer` (its required-file list gains `bridge-client-core.js`, `bridge-worker.js` and `bridge-worker-core.js`) and builds the measurement dist from `index-measure.html`; step 3's marker check is extended to the new names and proves them present in the measurement build; the existing Node guard check `scripts/wasm-guard-check.mjs` is extended to run `bridge-client-core.js` and `bridge-worker-core.js` with fakes and to cover a superseded trap, a worker failure while a call is in the worker and a worker failure while idle | Developer tool | **Extended** | No new step; SC8, SC9; times printed as before (NFR8.4) |
| LC45 | Documents | The interaction spec, the mockup state row, `unit-of-work.md`, `components.md` (retain-as-unverified outcome), FR7.9 and AC7.2.2 | Documents | **Updated in Code Generation** | Carried from the Functional Design |
| LC46 | Unchanged | The engine, `EngineApi`, the decoder, the contract crate, the command line tool, the recorded set, the local server | Existing | Unchanged | — |
| LC48 | Loader core | `bridge-loader-core.js` (`createBridgeLoader`, the trap guard and start-failure text), now loaded by the worker | JavaScript asset (shipped) | Unchanged | PD1; the guard is exactly as in U1 |

## Dependencies between components

```mermaid
flowchart TB
    subgraph core[timetravel-viewer-core, pure, no browser]
        LC29[LC29 estimate and planner]
        LC30[LC30 tiles]
        LC31[LC31 rows and membership]
        LC32[LC32 viewport]
        LC33[LC33 settings and messages]
        LC34[LC34 hit test and drawing plan]
        LC35[LC35 bridge gate]
        LC36[LC36 session]
    end
    subgraph page[timetravel-viewer, shipped page]
        LC37[LC37 page]
        LC38[LC38 bridge client]
    end
    subgraph js[shipped JavaScript]
        LC39[LC39 page shim]
        LC47[LC47 bridge client core]
        LC40[LC40 worker]
        LC48[loader core, existing]
    end
    LC41[LC41 bridge module]
    LC36 --> LC29 & LC30 & LC31 & LC33 & LC35
    LC29 --> LC30 & LC31
    LC34 --> LC30 & LC32 & LC31 & LC33
    LC37 --> LC36 & LC34 & LC32 & LC38
    LC38 --> LC36 & LC35 & LC39
    LC39 --> LC47
    LC47 -.->|posts messages| LC40
    LC40 --> LC48
    LC48 --> LC41
    LC42[LC42 measurement layer] -.-> LC37 & LC38 & LC39 & LC40 & LC47
```

All arrows point one way: the pure crate depends on nothing in the page; the page depends on the pure crate; the page shim depends on the client core, which talks to the worker only by messages; the worker depends on the loader core and through it the bridge module only. U6's `Navigation` will read LC30 and LC31 through the read model and call LC32 and LC34; nothing in U5 calls U6 (FD interface rule).

## Failure domains and blast radius

| Domain | What can fail | Reaches | Contained by |
|--------|---------------|---------|--------------|
| The engine call (LC41 inside LC40) | A trap, a refusal, a very slow call | The one request in the worker; if a trap, the bridge (latched) | `createBridgeLoader` catches the trap; the worker posts `trap`; the session (the only latch owner) latches; the page keeps what it shows |
| The worker (LC40, LC47) | Start failure, an error event, a malformed message | The request in the worker, or the next request if idle (rejected by the client core); every later request (latched); not what is already on screen | PD3, SC4, SC9 (one message, one latch; the session clears the gate's waiting slot) |
| The gate and session (LC35, LC36) | A logic defect in queue or supersession | Wrong request order or a stale result applied | Pure and tested (scenarios 9, 16, 17, 26a, 26b, 27); a stale result is dropped by id and re-checked at apply time (W6), never by time |
| Response handling (LC37, LC38) | An over-size answer, a parse error | One request (a refusal with its code, the key remembered as failed), **no latch** | PD4a, SC5; FD W5b |
| The tiles (LC30) | Memory growth | The viewer's memory | Eight plus one tiles; logical-counter eviction; memory measured (NFR3.7) |
| Drawing (LC34, LC37) | A slow or failing draw | One frame | One draw per frame; the plan is a pure function; a failure shows no partial state beyond the last full frame |
| Measurement layer (LC42) | A mark or hook defect | Measurement runs only | Absent from the shipped build (SC8) |

## Where the NFR patterns are not applied

- **Scalability, reliability and observability design files**: not produced for a ui unit (the stage file's service-only kinds). The reliability concerns that do apply to a page (the latch, the failure texts, the bounded queue) are in PD3 and SC9; the observability that applies (one console line per latch, the measurement marks) is in PD and SC8. [stage file]
- **Caching, pooling and CDN patterns**: nothing to cache across sessions, no connections to pool, no content to deliver. [REQ NFR9]
- **A worker pool**: one live request at a time (owner, Q1). [NDQ]

## Technology and quality-gate design

- No new dependency (NFR9.1): the worker uses the browser's own `Worker` through the existing JavaScript shim pattern and `wasm-bindgen` externs; if enabling a feature of an existing crate is needed for the page's `JsFuture` or pointer events, it is an existing crate's feature, listed at the checkpoint with the lock file.
- Trunk copies the new JavaScript files (`bridge-client-core.js`, `bridge-worker.js`, `bridge-worker-core.js`) with `copy-file` as it copies the existing loader; the measurement build uses `index-measure.html` (a copy of `index.html` that loads the measurement variants) through a second `trunk build` into `dist/viewer-measure`, which `build_viewer()` in `scripts/check.sh` already builds with `--features measure`; the change there is the page it builds from and the extra files it copies.
- The repository has no JavaScript linter and U5 adds none; the JavaScript is covered by the Node guard check.
- The logic crate's tests run natively in `bash scripts/check.sh`; the client core and the worker's message handler run in the Node guard check with a fake worker and a stub `postMessage`; the real worker runs only in the Chrome script at the checkpoint (NFR8.2).

## Page structure (what the NFR6 mappings point at)

| Element | Design | Serves |
|---------|--------|--------|
| Skip link | First Tab stop; moves focus to `main` | NFR6.1 |
| Landmarks and headings | `header` with h1 "TimeTravel" and h2 "Timeline settings"; `main` with h2 "Timeline", and h3 for the single-frame inset | NFR6.1, NFR6.3 |
| Status area | One polite live region for updates (including "Please wait. The grid is still updating."); one alert region for errors; both fed by the one message list | NFR6.4 |
| Timeline canvas | One element, accessible name "Timeline", accessible description with the instructions, `tabindex=0`, one Tab stop, **not** a live region; no U5 announcement when it takes focus | NFR6.3, NFR6.4 |
| Controls | Real buttons and labelled fields outside the canvas: Update grid, Zoom in, Zoom out, Fit range, Add field, Add, one Remove per row; each has a visible focus ring from the design system | NFR6.1 |
| Row states | Each state (ticks, density band, unavailable span, waiting, load failed, over budget) has a drawn marker **and** visible text, with the same words in the row label's description | NFR6.2 |
| Contrast | Design-system pairs; an aim only | NFR6.5 |

## Decisions to confirm

| # | Decision | Where |
|---|----------|-------|
| 1 | The worker is a **module worker** (not classic), with the Safari and Firefox behaviour unverified | PD1, SC4 |
| 2 | Priority of the one waiting slot: Update grid, then row fetch, then window fetch, then membership query; the planner owns the slot for its own window and row fetches (sets or withdraws them on every run) and never withdraws a pending Update or membership query; a membership query displaced by a higher-priority request is re-asked by the session when it is next wanted (FD W5) | PD2 |
| 3 | A superseded result is discarded; a trap latches, and the session is the single latch owner | PD3 |
| 4 | A response is taken in by three tasks (parse, apply, draw) with the key held in a `handling` set and the staleness rules re-checked at apply time | PD4 |
| 5 | The answer cap is **8,388,608 UTF-16 code units (16 MiB of UTF-16)**, checked in the worker before posting; it fails only that request and keeps the previous grid (confirmed) | PD4a, SC5 |
| 6 | No watchdog on a stuck worker call in U5: a silent worker stall may require a reload (accepted). Parsing stays on the page, with the move into the worker as a later owner decision | PD3, PD4 |

## Assumptions & Open Questions

- The page's `JsFuture` and pointer events need `web-sys` or `js-sys` features that the Leptos dependency may already enable; Code Generation confirms and lists any feature it must switch on. [NFR9.1]
- The filename `bridge-loader.js` is kept for the page shim (the Functional Design calls it the existing interface); the worker is the new file. [assumption]
- A Web Worker in Safari and Firefox, and a real worker trap, are **unverified** until run. [NFR5.2]
