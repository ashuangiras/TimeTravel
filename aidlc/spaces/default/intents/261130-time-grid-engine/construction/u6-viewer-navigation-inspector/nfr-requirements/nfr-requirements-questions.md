# NFR Requirements Questions — u6-viewer-navigation-inspector

Reference: the approved Functional Design of this unit (`../functional-design/functional-spec.md` and `frontend-components.md`), the requirements NFR3 to NFR6 and NFR8 to NFR10 (`../../../inception/requirements-analysis/requirements.md`), and U5's NFR Requirements (`../../u5-viewer-session-and-timeline/nfr-requirements/`, notably NFR3.2, NFR4.1 to NFR4.4, NFR5.2 and NFR6.1 to NFR6.6, where NFR6.6 hands keyboard operation to this unit).

Settled already, so not asked again:
- **Targets stay measured.** 100 ms p95 to first visible ticks, 25 ms for a warm full-budget worker round trip, 150 ms for cold worker startup, 50 ms p95 for the typical request and about 60 FPS for pan and zoom are **separate measured targets, not merge gates**. A miss is recorded with a proposed fix. Frame figures exclude idle window wait and count slow frames caused by parsing, applying or drawing a response.
- **The loader is unchanged.** U6 keeps U5's worker loader, its one live request plus one waiting slot, its priorities and its latch. U6 adds no request type and no new engine call.
- **Bounded state.** U6 adds no session-long history: the focus snapshot, the one pending move, the last blocked announcement and the small map of window failures (cleared at a new epoch, `row_list_changed` and `drop_tentative_row`) are all bounded by the 12 rows and 8 tiles plus 1 pinned tile.
- **Coverage and checks.** The 80% line-coverage floor applies to the engine scope only; the viewer's required tests are written as each interaction is built. `bash scripts/check.sh` stays the registered local verification command, and the Chrome correctness checks and measurements run at the checkpoint outside it.
- **Browsers and assistive technology.** Versions actually tested are recorded. Safari, VoiceOver and any other screen reader (including the real reading of the focus line, the unverified-selection text and the blocked-move line), Firefox, a real trap outside headless Chrome and Node, non-headless windows and the 164-frame manual walkthrough stay **unverified** until run.
- **Security.** The viewer still shows engine and input text only as plain text, builds no markup from it, makes no network request other than loading its own files from 127.0.0.1, and stores nothing. The focus line, the inspector texts and the blocked-move line are built from engine values and fixed words only.
- **Contrast.** Text and focus-mark contrast suited to WCAG AA is a design aim, not a pass or fail check; the focus mark and the selected state are never shown by colour alone.
- **Technology.** No new third-party crate or package is expected: the new logic stays in `timetravel-viewer-core` and the page keeps Leptos, Canvas 2D and Trunk.

Three choices are left.

## Q1. [Quality] Is there a latency target for a keyboard action?

Context: an arrow press inside loaded data is pure computation (a stop search over at most 8 tiles and 12 rows, a reveal, a redraw). A press that needs a window waits for the worker, and U5's targets already cover that wait (100 ms to first visible ticks, 25 ms warm round trip). Nothing yet says how quickly the focus mark should appear after a press, and the cost of the new read-model searches (`stop_after`, `stop_before`, `spans_between`, `status_text`) has not been measured.

- A. **Measure first, no target yet.** Measure, in Chrome on the reference MacBook, the time from the key event to the frame that shows the focus change (p50 and p95) for: Left and Right inside loaded data, Up and Down across 12 rows, `+`, `-` and `0`, and a cross-window Right whose window is already loaded (so no wait). Report a cross-window press that needs a load **separately** as the elapsed time to the focus landing, split into the U5 load time and the U6 part after the response. Measure the native cost of the new searches as a baseline. Report them at the checkpoint with a proposed provisional target. Recommended
- B. **Provisional target now.** p95 of 50 ms from the key event to the frame showing the focus change for a press inside loaded data, measured and reported, not a gate.
- C. **No keyboard latency measurement.** Only frame rate (Q2) is measured.
- X. Other (please specify)

[Answer]: A. Measure key event to the first frame showing the resulting focus or viewport change. Report actions on loaded data separately from actions that wait for a window, and include the wait in the latter's end-to-end latency. Propose a target at the checkpoint. (2026-12-02T06:36:09Z, **Mode:** chat)

## Q2. [Quality] Which keyboard gestures does the frame-rate measurement cover?

Context: U5's four workloads cover drag and wheel. U6 adds keyboard-driven movement: a held arrow key (the operating system repeats about 30 times a second), a reveal that pans the view, the keyboard zoom anchored on the focus, and a pending move that retries after each answer. Each new press cancels or replaces the previous move, so a held key across a window boundary is the worst case for wasted work.

- A. **Two keyboard workloads**, reported separately from U5's four, with the same event rate, three runs and recorded Chrome version and run mode: (5) a held Right across a loaded two-bar view and on to the next window, ending at the range edge, with Left back; (6) `+` and `-` anchored on the focused tick from the full range down to the single-frame close-up and back, with `0` between. Report p50 and p95 active-interaction frame time, frames slower than 16.7 ms, and the idle wait for windows separately. Recommended
- B. Only workload 5.
- C. No keyboard frame-rate workloads; U5's four are enough.
- X. Other (please specify)

[Answer]: A. Run both new workloads and report them separately from U5's four, using held Right across a window boundary and held Left on the return. Report the repeat cadence and idle window waits separately. Count slow frames caused by applying or drawing a response during active interaction. (2026-12-02T06:36:09Z, **Mode:** chat)

## Q3. [Architect] How are the cross-window and failure cases checked on the real page?

Context: scenarios 14, 15 to 18, 19, 19g, 19h and 48 to 52 depend on a window arriving late, being cancelled, failing or being superseded. On the real page the worker answers in a few milliseconds, so the checks cannot hold a window back or fail one without a hook. The pure-logic tests can use a stub read model with a settable load stage (planned, queued, running, received but not applied), but only the real page shows that the planner, the worker and the board agree. U5 already keeps measurement-only hooks out of the shipped build and proves it with the marker check in `scripts/check.sh`.

- A. **Extend the measurement build's hooks.** Add a delay and a failure injection for window requests, present only in the measurement build, and add their names to the shipped-build marker check so `check.sh` fails if they reach the shipped viewer. The scripted Chrome checks at the checkpoint then run the real scenarios (a press while a window is held back, a wheel turn that cancels it, a failed window with the alert and the blocked line) and record what ran. Recommended
- B. **Pure-logic stubs only.** Test the stages with the stub read model and run only the unhindered real-page checks; the held-back and failed cases are carried as unverified on the real page.
- C. Make the delay a user-visible setting (a query parameter in the shipped build). Not recommended: it puts test behaviour in the shipped viewer.
- X. Other (please specify)

[Answer]: A. Put delay and failure injection in the measurement build only. Use it to exercise the real page, planner and request lifecycle in scenarios 14 to 19h and 48 to 52. Keep injected delays out of performance runs. Extend the shipped-build marker check and keep the Chrome suite outside `scripts/check.sh`. (2026-12-02T06:36:09Z, **Mode:** chat)

## Consolidated Summary Confirmation

Does this all look correct before I generate the artifacts?

- Looks correct
- Request changes

[Answer]: Looks correct
