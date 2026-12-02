# Monitoring Design — u6-viewer-navigation-inspector

There is no running service to watch, so monitoring means the evidence the pre-merge command and the checkpoint give, and what the viewer itself shows a person when something fails. Nothing alerts anyone; a failed check stops the merge, and a missed performance figure is reported with a proposal, never gated. This document also traces the unit's **measurement evidence**, **bounded state** and **failed-load recovery**, because U6 has no separate scalability, reliability or observability design. Everything is tabular.

## Sources

- **NDS** `../nfr-design/performance-design.md` ("The runtime path of a key press that waits for a window", "What `tt:focus-frame` ends on", "How the measurement build's injection reaches the lifecycle", "How each figure is measured", "Budget"), `security-design.md`, `logical-components.md` (LC56 to LC59); **NR** `../nfr-requirements/performance-requirements.md` (NFR3, NFR4, NFR6) and `security-requirements.md` (NFR10.5, NFR10.7, NFR10.8); **U5** `../../u5-viewer-session-and-timeline/infrastructure-design/monitoring-design.md`.
- **OWN** The owner's clarifications: five consecutive latency phases from one browser run with re-targeted moves reported apart; `tt:focus-frame` ends on the draw showing the state change caused by the press; U5's window and frame workloads re-run on the U6 build and reported beside the B5 baseline; injection non-latching, measurement-only and never active in a performance run; the native baseline is reported separately and never subtracted.

## Metrics and indicators (recorded at the checkpoint; none is a merge gate unless stated)

| Metric | Source | Threshold | Why it matters |
|--------|--------|-----------|----------------|
| Key to frame on loaded data, per action: p50, p95, runs | `tt:key-down` to `tt:focus-frame`, keyboard-latency script, measurement build, Chrome; 200 runs after 20 per action | No target; proposes a provisional p95 at the checkpoint | What a person feels on a press (NFR3.2) |
| Key to focus with a window wait: end-to-end p50 and p95 and phases **A** key handling, **B** wait for the planner, **C** the U5 load, **D** U6 work after the response, **E** drawing, from the same run | the five marks of one run; 50 runs after 5; cache reset before each run; no injection | No target; the marks must occur in order; runs that exit or drop and runs that re-target are listed **apart** | Shows where the wait goes without mixing runs (NFR3.3) |
| Re-target count per run | the `retargets` field of the `tt:move-completed` detail | Reported | A re-target repeats B and C and must not hide in the average (NFR3.3) |
| Native cost of the new searches (`stop_after`, `stop_before`, `spans_between`, `status_text`, `load_outstanding`, `failure_covering`) | The native timing program or ignored test in `timetravel-viewer-core`, release mode, 1,000 runs after 100 over a full cache of 12 rows, commit hash recorded | Baseline only; **never subtracted** from a browser figure | The attribution rule (NFR3.4) |
| Workload 5: held Right across a window boundary and held Left on the return | `frame-rate.mjs`, measurement build; 60 presses each way at about 33 ms; cache reset before each repetition; three runs, at least 600 frames | About 60 FPS target (NFR4.1); active-interaction p50 and p95, frames over 16.7 ms, the **repeat cadence** and the **idle window waits** each reported separately; frames in which a response is parsed, applied or drawn are counted | The keyboard smoothness target with the owner's exclusion rule |
| Workload 6: `+`/`-` anchored on the focused tick, `0` at both ends | `frame-rate.mjs`; one press per frame; three runs | Same as above (NFR4.2) | Keyboard zoom smoothness |
| U5 re-run on the U6 build: window workloads (b) and (c), time to first visible ticks, the four frame-rate workloads | the U5 scripts, same method | Reported beside the **B5 baseline**, labelled pre-fix, headless-Chrome measurements the reviewer did not reproduce; against 100 ms, 25 ms and 60 FPS; the 150 ms startup and 50 ms figures stand | U6 changes the apply and draw paths (NFR3.1) |
| Injection counter | `__ttInject.count()` read at the start and end of each performance run (fresh page) | **Zero both times**; a run that finds otherwise is discarded and listed | Proves injection never entered a figure (NFR4.4) |
| Pre-merge time: whole script and each step | The step table `scripts/check.sh` prints | Aim about five minutes (B5 took 5 m 25 s on its first full run, 6 m 05 s to 6 m 47 s after the review fixes and 6 m 28 s on `main`); recorded, not gates; the slowest steps named if an aim is missed | The agreed running-time aims (NFR8.4) |
| Engine-scope line coverage | Step 5 | At least 80%, never lowered | The affirmed floor (NFR8.3) |
| `timetravel-viewer-core` line coverage | `cargo llvm-cov test -p timetravel-viewer-core --locked --summary-only`, read from the per-file rows | Reported, **not** a gate | The posture scopes the floor to the engine (NFR8.3) |
| Shipped-build cleanliness | Step 3 marker check with the ten new names | Every measurement-only name absent from `dist/viewer`, present in `dist/viewer-measure` | Keeps the hook and marks out of the product (NFR4.4, NFR10.8) |

## Correctness evidence (Chrome, at the checkpoint, outside `check.sh`)

| Check | Source | Pass condition |
|-------|--------|----------------|
| Keys and focus line | `browser-checks.mjs` extended; held-key helper | Each K1 key does what the Functional Design says, only those keys are handled, a key typed in a field changes nothing, the timeline stays one Tab stop (NFR6.1) |
| Announcement counts | `browser-checks.mjs`: scenarios 19g, 36 and 47 (19h is a logic test) | The text changes of the focus-line, status and alert areas are counted and match the design; actual screen-reader behaviour stays **unverified** (NFR6.3) |
| Window waits on the real page | `browser-checks.mjs` with `__ttInject` and `__ttMeasure.gate()`: scenarios 14, 19, 19a to 19f where the injection reaches them, 20 and 48 to 52 | One press completes when the held window arrives and is still current; a status-stop press never skips an unloaded bar; a failed window drops the move with focus, view and selection unchanged. The report lists **which stage the delay actually reached** (planned, queued behind another request, running, received but not applied) and which scenarios ran on the page and which only as logic tests (17, 18, 19h and any 19a to 19f the injection cannot reach) (NFR6.7) |
| Scenario 36 on shipped controls | `browser-checks.mjs` against `dist/viewer`, real `+` presses to about 164 frames | Stops, focus-line texts and one announcement per landing; Enter on a span leaves the selection untouched (NFR6.6) |
| `delayWindows`: delivery held after the worker returns | `browser-checks.mjs` with `__ttInject`, `__ttMeasure.gate()`, the marks | Read by the held request id: `tt:inject-held` marked, the id is `inFlight`, `tt:response-received` not yet marked; then the move completes when it is released and is current (NFR6.7) |
| `holdApplied`: held between receipt and apply | same | `tt:response-received` marked, the id is in `receivedUnapplied` and not `inFlight`; a current move completes after release, a cancelled or superseded move cannot change focus (NFR6.7) |
| `failNextWindow`: a real engine refusal as the original request's outcome | same | Only that request fails and the alert is raised once; the bridge is not latched; the next valid window request, for a different window, completes (NFR10.5) |
| Plain-window eligibility | same, with a selected tick (so a pin fetch exists) and a row change | A pin, row or membership request leaves every arm armed; the next plain window request consumes it (NFR10.8) |
| Cancellation during a load | `browser-checks.mjs`: scenarios 15, 16, 44 | A newer key, a blur, a wheel turn, a drag, a zoom or Fit button cancels the move; the late window changes neither focus, view nor selection |
| Hover preview | `browser-checks.mjs`: a pointer move over a tick and over a span, then a key press and a wheel turn | The preview shows the same words as the focus line or inspector, is absent from the accessibility tree (`aria-hidden`), and is removed on a key, a wheel turn and when the pointer leaves (NFR6.4) |
| Network, storage, console | `browser-checks.mjs` | Every request to 127.0.0.1, no storage area used, console holds only the bridge guard's lines (NFR9.3) |
| Scenarios 17, 18, 19h and the page-unreachable cases of 19a to 19g | native tests in `check.sh` | Listed in the checkpoint report as logic tests |

## Alerts

| Alert | Condition | Severity | Routes to |
|-------|-----------|----------|-----------|
| Pre-merge command fails | Any step exits non-zero | Blocks the merge | The terminal, naming the failed step |
| A measurement name is in the shipped viewer, or missing from the measurement build | Step 3 marker check over the extended `MEASURE_NAMES` | Blocks the merge | The terminal, listing the files |
| A required shipped file is missing | `build_viewer` required-file list | Blocks the merge | The terminal |
| A performance run found injection in use | `__ttInject.count()` not zero at the start or end | The run is discarded and listed | The checkpoint report |
| A time aim is missed | Total above about five minutes, or step 4c above 90 seconds | Reported at the checkpoint with proposals; the owner decides | The checkpoint report |
| A browser check fails or cannot run | `browser-checks.mjs` | The Bolt is not offered for approval until the failure is fixed or the owner accepts it | The checkpoint report |

## What a person sees at run time

| Event | Shown | Where |
|-------|-------|-------|
| A window the move waits for fails | U5's "Ticks could not be loaded" alert once, when the failure occurs; the move is dropped and focus, view and selection stay; a later deliberate press may announce the reason once, unless a newer covering window failure already raised the alert | Alert area and the focus-line region |
| A key that cannot move (range end) | Nothing | — |
| A move is cancelled or superseded | Nothing; the late answer changes nothing | — |
| The bridge latches | U5's "The engine failed. Reload the page to try again." and one console line; a pending move is dropped | Alert area and console |
| Selection kept but unverified | Inspector text and one polite announcement naming the unchecked rows | Inspector, live region |

## SLIs and SLOs

| SLI | SLO target | Measurement window |
|-----|------------|--------------------|
| Pre-merge run passes on the merged commit | 100% before a Bolt is done | Once per Bolt, on `main` after the squash merge |
| Pan and zoom frame rate, by pointer (U5's four workloads, re-run) and by keyboard (workloads 5 and 6) | About 60 frames per second (target, not a gate) | The checkpoint run |
| Key to frame, on loaded data and with a window wait | Measured; a provisional p95 is proposed at the checkpoint | The checkpoint run |
| Shipped viewer free of measurement names | 100% | Every run of step 3 |

## Logs and tracing

No logs are kept and no tracing service exists. The `tt:` marks and `__ttInject` exist only in the measurement build; the scripts read them, and the checkpoint evidence file in the unit record (with a short summary in `docs/checkpoints/b6-u6-viewer-navigation-inspector.md`) holds the figures, the machine and tool versions, the Chrome version and run mode, the injection counter readings, and the unverified list. No dashboards.

## Bounded state (how it is evidenced)

| State | Bound | Evidence |
|-------|-------|----------|
| Focus snapshot, pending move, `last_blocked`, hover value | One each | Native tests of each bound |
| Window-failure map | One entry per failed window request; cleared at a new epoch, `row_list_changed` and `drop_tentative_row` | Native tests of each clearing point and of a failure sequence that returns the size to zero |
| Unverified-selection state | At most 12 rows | Native test |
| Tiles, rows, requests | U5's limits (eight plus one tiles, 12 rows, one live request) | U5's tests, unchanged |

## Assumptions & Open Questions

- The keyboard figures are known only after the first implementation run; provisional targets are proposed at the checkpoint, not set here. [NR NFR3.5]
- Chrome's `Input.dispatchKeyEvent` with `autoRepeat` may deliver `keydown` events whose `repeat` property differs from a real held key; the first keyboard run records what the page actually receives, and the cadence is reported from the events as they arrived. [assumption]
