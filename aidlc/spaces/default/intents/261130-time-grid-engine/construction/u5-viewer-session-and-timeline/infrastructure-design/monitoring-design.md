# Monitoring Design — u5-viewer-session-and-timeline

There is no running service to watch, so monitoring means the evidence the pre-merge command and the checkpoint give, and what the viewer itself shows a person when something fails. Nothing here alerts anyone; a failed check stops the merge, and a missed performance figure is reported with a proposal, never gated. Everything is tabular.

## Sources

- **NDS** `../nfr-design/performance-design.md` (PD1 to PD10, "How each figure is measured", "Budget"), `security-design.md` (SC8, SC9), `logical-components.md` (LC42 to LC44); **NR** `../nfr-requirements/performance-requirements.md` (NFR3 and NFR4), `tech-stack-decisions.md` (NFR8); **U4** `../../u4-cross-surface-checks/infrastructure-design/monitoring-design.md`.
- **OWN** The owner's clarifications: active-interaction frame figures exclude idle window wait and count slow frames caused by parsing, applying or drawing a response; full-gesture figures are labelled separately; native baseline and browser timings are never subtracted from each other; worker startup is reported apart from warm latency.

## Metrics and indicators (recorded at the checkpoint; none is a merge gate unless stated)

| Metric | Source | Threshold | Why it matters |
|--------|--------|-----------|----------------|
| Typical request, warm p95 through the viewer's worker round trip | The window-latency script, measurement build, Chrome | **Reported beside the 50 ms line**, with the native and initialized-bridge baselines. The NFR3.1 target (under 50 ms p95) stays on its approved path, the native library and the initialized bridge; the worker round trip adds the message copies and is reported, not judged | Shows what the worker costs a person without moving the approved target (NFR3.1) |
| Full-budget window (119 bars, rows 2 to 6): p50, p95 | Same script; marks `tt:request-sent`, `tt:response-received`, `tt:parsed`, `tt:applied`, `tt:first-draw` | No target; used to **propose a provisional window target** at the checkpoint | The owner decides the target from measured figures (NFR3.4) |
| First window of the 1,000-bar view: p50, p95 | Same script | No target; reported | The worst first paint a person sees |
| Phase breakdown: native engine time (separate baseline), worker's inside-call time (`engineMs`), combined worker round trip, parse, apply, draw | Marks and the worker's `engineMs` field; the native timing program for the baseline | Reported separately; native time is **never subtracted** from browser time to claim a transfer time; where phases cannot be separated one combined duration is reported | The attribution rule the owner approved (NFR3.2) |
| Worker startup | `tt:worker-created` to `tt:worker-ready` | No target; reported apart from warm latency | Cold cost of the worker and the bridge module load (NFR3.2, owner Q1 C) |
| Time to first visible ticks | Triggering event to `tt:first-draw` | No target; reported | What a person experiences, including the wait (NFR3.2) |
| Idle window wait | `tt:request-wanted` to `tt:applied` | No target; reported as its own figure | Separates waiting from interaction cost (NFR4.2) |
| Response bytes and position count per window | `detail` of `tt:response-received` and `tt:parsed` | The 2.3 MB and 278-bytes-a-position estimates are replaced by the measured figures | Checks the size estimate against reality (NFR3.3) |
| Frame time in the four workloads: active-interaction p50 and p95, frames over 16.7 ms, frames measured, Chrome version and run mode; **separately labelled** full-gesture p50 and p95 including idle wait | `frame-rate.mjs`, measurement build, in Chrome; the number of rounds is the script's `--rounds` value, recorded with the figures; the run mode (headless or not) is recorded | About 60 frames per second is the target (NFR4.1). **Active-interaction** frames are every frame from the first event to 20 frames after the last, **except idle-wait frames** (between `tt:request-wanted` and `tt:applied`, with no event dispatched and none of the three response tasks running, PD "Frame time"); frames in which a response is parsed, applied or drawn **are counted** | The smoothness target, with the owner's exclusion rule |
| Memory: viewer module, bridge module (read inside the worker), tile count and pinned tile, whole-browser memory | `__ttMeasure.memory()` (asynchronous) and `ps`; reported separately | No target; reported for the full-budget window and a full cache of eight tiles plus the pinned one | Memory is a measurement (NFR3.7) |
| Pre-merge time: whole script and each step | The step table `scripts/check.sh` prints | Aim about five minutes; step 4c expectation 90 seconds or less; recorded, not gates; the slowest steps named if an aim is missed | The agreed running-time aims carried from B4 (NFR8.4) |
| Engine-scope line coverage | Step 5 | At least 80%, never lowered | The affirmed floor; scope unchanged (NFR8.3) |
| `timetravel-viewer-core` line coverage | `cargo llvm-cov test -p timetravel-viewer-core --locked --summary-only` (no ignore pattern; step 5 itself excludes this crate), run once at the checkpoint; read from the per-file rows under `crates/timetravel-viewer-core/` (the TOTAL line is not the figure) | Reported, **not** a gate | The team's posture scopes the floor to the engine (NFR8.3) |
| Shipped-build cleanliness | Step 3 marker check | Every measurement-only name absent from `dist/viewer` and present in `dist/viewer-measure` | Keeps the measurement code out of the product (NFR4.4) |

## Correctness evidence (Chrome, at the checkpoint, outside `check.sh`)

| Check | Source | Pass condition |
|-------|--------|----------------|
| Scenario checks 1 to 29 of the Functional Design that need a browser, including the exact 225-frame AC7.2.3 view and the 48 kHz over-budget regression | `browser-checks.mjs` (extended), cases **h** and **i** | Each reported as passed, failed or not run; none hidden |
| Worker round trip works; the page stays responsive during a pending window | `browser-checks.mjs` | Pan, zoom and Update grid respond while a window is loading |
| Network and storage | `browser-checks.mjs` with `cdp.mjs` **extended** to auto-attach to worker targets | Every observed request is to 127.0.0.1; no storage area is used (NFR9.3). If the extension cannot obtain a worker session, the check covers the **page only** and the worker requests are listed as a gap, not as passed |
| Console | `browser-checks.mjs`, same extension | Holds only what the bridge guard writes: one line per latch (NFR10.5); worker console output is seen only if the worker session is obtained, otherwise listed as a gap |
| Real worker trap | `browser-checks.mjs`: test-only replacement of `bridge/timetravel_bridge.js` served through the `override` hook (with a JavaScript content type, a Code Generation change to the hook), whose `handle_request` runs a hand-assembled `unreachable` module | The page stays responsive to pan, zoom and Update grid; one latch, one message, one console line. **Unverified until it has run** |
| Worker start failure | `browser-checks.mjs`: the existing forced wasm failure | Page responsive, one latch, one message |
| Announcements | `browser-checks.mjs` counting status and alert text changes | Each message said once; no U5 announcement on timeline focus (NFR6.4) |
| Structure and focus | `browser-checks.mjs` | Name and description of the Timeline canvas, one Tab stop, not a live region, visible focus on every control (NFR6.1, NFR6.3) |

## Alerts

| Alert | Condition | Severity | Routes to |
|-------|-----------|----------|-----------|
| Pre-merge command fails | Any step exits non-zero | Blocks the merge | The terminal, naming the failed step |
| A measurement name is in the shipped viewer, or missing from the measurement build | Step 3 marker check | Blocks the merge | The terminal, listing the files |
| A required shipped file is missing | `build_viewer` required-file list | Blocks the merge | The terminal |
| Node guard check fails | Step 4, any case of the list in `cicd-pipeline.md` "The Node guard check after U5" (real trap and real failed starts, worker and message failures, the extra-field refusal, `too-large`, the cap boundary) | Blocks the merge | The terminal |
| A time aim is missed, or the worker round trip is over the 50 ms line | Step 4c above 90 seconds, or the total above about five minutes; the typical-request worker round trip at or over 50 ms is **reported** with the native and bridge baselines (not a miss of NFR3.1) | Reported at the checkpoint with proposals; the owner decides | The checkpoint report |
| A browser check fails or cannot run | `browser-checks.mjs` | The Bolt is not offered for approval until the failure is fixed or the owner accepts it | The checkpoint report |

## What a person sees at run time

| Event | Shown | Where |
|-------|-------|-------|
| A window, row or membership request fails (including an oversized answer) | The specific message and code, once; the previous grid stays; no retry of the same key | Status or alert area (SC9) |
| The bridge latches (trap, start failure, worker failure, malformed message) | "The engine failed. Reload the page to try again." and one console line; the page keeps what it shows | Alert area and console |
| A silent worker stall | Nothing automatic: there is no watchdog in U5 (owner decision); a reload recovers | — |

## SLIs and SLOs

| SLI | SLO target | Measurement window |
|-----|------------|--------------------|
| Pre-merge run passes on the merged commit | 100% before a Bolt is done | Once per Bolt, on `main` after the squash merge |
| Typical request p95, native library and initialized bridge (the approved NFR3.1 path) | Under 50 ms; the worker round trip is reported beside it | The checkpoint run |
| Pan and zoom frame rate | About 60 frames per second in each of the four workloads (target, not a gate) | The checkpoint run |
| Whole pre-merge time | About five minutes (aim) | The first implementation run and the checkpoint run |

## Logs and tracing

No logs are kept and no tracing service exists. The `tt:` performance marks exist only in the measurement build; the scripts read them and the checkpoint evidence file in the unit record (with a short summary in `docs/checkpoints/b5-u5-viewer-session-and-timeline.md`) holds the figures, the machine and tool versions, the Chrome version and run mode, and the unverified list. No dashboards.

## Assumptions & Open Questions

- The window-time and frame-rate figures are known only after the first implementation run; the provisional window target is proposed at the checkpoint, not set here. [NR NFR3.4]
- The parse cost of a full window (a guess of tens of milliseconds) may show dropped frames; if so the checkpoint reports it and the owner decides whether to move parsing into the worker (PD4 escape hatch). [NDS PD4]
