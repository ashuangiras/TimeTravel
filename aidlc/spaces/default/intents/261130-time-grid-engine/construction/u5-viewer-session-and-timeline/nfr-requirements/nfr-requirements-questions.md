# NFR Requirements Questions — u5-viewer-session-and-timeline

Reference: the approved Functional Design of this unit (`../functional-design/functional-spec.md` and `frontend-components.md`), the requirements NFR3 to NFR6 and NFR8 to NFR10 (`../../../inception/requirements-analysis/requirements.md`), and what U1 to U4 measured (`../../u1-walking-skeleton/nfr-requirements/`, `../../u2-engine-and-contract/nfr-requirements/`, `../../u3-surfaces/nfr-requirements/`, `../../u4-cross-surface-checks/nfr-requirements/`).

Settled already, so not asked again:
- **Targets.** 50 ms p95 for the typical library and WebAssembly request, and about 60 FPS for pan and zoom, stay **separate measured targets, not merge gates**. A miss is recorded with a proposed fix.
- **Memory and size.** Response size and memory are **measurements**, reported separately for native peak, WebAssembly linear memory and whole-browser memory. The 2.3 MB figure for a full window is an estimate (about 278 bytes a position in the committed example, so about 2.8 MB for 9,996 positions); U5 measures the real sizes and records them.
- **Windows and limits.** N = 1,001, the 10,000-position viewer budget, the 200,000-position engine limit, one live fetch at a time, at most 8 loaded windows (tiles), at most 12 rows.
- **Coverage and checks.** The 80% line-coverage floor applies to the engine scope only. The viewer's required tests and checks follow each interaction as it is built. `bash scripts/check.sh` stays the registered local verification command, and the required toolchain is open source with no paid service. Chrome and Safari are compatibility targets, not toolchain.
- **Browser versions.** Versions actually tested are recorded; Safari, VoiceOver, the three Firefox checks (AX-15, AX-27/28, AX-29), a real trap in a non-Node engine and normal non-headless windows stay **unverified** until run.
- **Security.** The viewer shows engine and input text only as plain text, builds no markup from it, makes no network request other than loading its own files from the local server on 127.0.0.1, and stores nothing. (Detailed in `security-requirements.md`.)
- **Technology.** No new third-party crate or package is expected: the pure logic stays in `timetravel-viewer-core`, and the page keeps Leptos, Canvas 2D and Trunk as in U1.

Three choices are left.

## Q1. [Quality] Is there a latency target for loading one window?

Context: panning or zooming past what is loaded asks the engine for a window of up to 9,996 estimated positions (scenario 3 of the design: bars 442 to 560 with five rows). While it loads, the rows show "Loading ticks ..." instead of ticks, so this wait is what a person sees. We know two figures: the typical two-bar request is 0.101 ms native and 0.250 ms in Chrome, and the 200,000-position heavy cases are at most 1,000 ms in Chrome. A window of 9,996 positions is about 1/20 of the heavy case, but its time in Chrome (engine, response transfer, parsing into tiles) has not been measured.

- A. **Measure first, no target yet.** Measure the full-budget window (scenario 3), the first window of the 1,000-bar case (scenario 2) and the typical request, through the real bridge in Chrome: p50 and p95, response bytes, and the split into engine, transfer and parsing. Report them at the checkpoint with a proposed provisional target, as was done for U2's heavy cases. The 50 ms p95 target stays on the typical request only. Recommended
- B. **Provisional target now.** p95 of 100 ms for a full-budget window in Chrome on the reference MacBook, measured and reported, not a gate.
- C. **No latency measurement for windows.** Only frame rate (Q2) is measured.
- X. Other (please specify)

[Answer]: A. Measure the typical request, a full-budget window and the first window of the 1,000-bar view. Record p50, p95 and actual response bytes; break out engine execution, transfer where applicable and parsing; also record the elapsed time until ticks are first visible. Use the results to propose a provisional window target at the checkpoint. Keep the existing 50 ms p95 target for the typical request. (2026-12-01T21:02:30Z, **Mode:** chat)

## Q2. [Quality] Which gestures does the 60 FPS measurement cover?

Context: U1 measured the zoom from the two-bar overview to the first beat. U5 adds drag panning, wheel zoom, density bands, up to 12 rows, and views from 1,000 bars down to a 46-frame close-up. The draw cost differs a lot between them, so one number would hide the worst case. The target stays measured, not a gate.

- A. **Four workloads**, each reported separately as p50 and p95 frame time and the number of frames slower than 16.7 ms, in Chrome on the reference MacBook with the Chrome version recorded: (1) drag pan and wheel zoom at the default two-bar grid; (2) the same on the 1,000-bar range, where most rows are density bands; (3) the heaviest drawn view, 12 eligible rows with the most ticks the 4 px rule allows; (4) the close-up at the single-frame floor. Panning that waits for a window load is reported with its load time (Q1), not counted as a slow frame. Recommended
- B. Only workload 1, as in U1.
- C. Workloads 1 and 3 only.
- X. Other (please specify)

[Answer]: A. Report all four workloads separately with p50 and p95 frame time, frames over 16.7 ms, and the Chrome version and run mode. Report idle waiting for a window separately; count any slow frame caused by parsing, applying or drawing the response during active interaction. (2026-12-01T21:02:30Z, **Mode:** chat)

## Q3. [Architect] Where do the automated browser checks of this unit run?

Context: the manual browser checklist is the team's acceptance method, and browser automation was deferred. U1 added `measure/browser-checks.mjs`, a script that drives Chrome, run on request and at checkpoints, kept out of `bash scripts/check.sh`. U5 adds checks that are easier to run by script than by hand: drag and wheel anchoring, click versus drag, density and unavailable states (including the exact 225-frame view of AC7.2.3), focus order, and the accessibility checks that can be scripted (names, descriptions, live-region text, visible focus). The pure logic is already tested natively and stays in `check.sh`.

- A. **Extend the existing Chrome script**, run on request and at the checkpoint, and keep it out of `check.sh` so the pre-merge command needs no browser. The pure-logic tests stay in `check.sh`; the script's results and the Chrome version go in the checkpoint evidence, and the manual checklist still covers what scripting cannot. Recommended
- B. **Also run the script in `check.sh`** (needs Chrome installed; makes the pre-merge command depend on a browser, which the team treats as a compatibility target, not toolchain).
- C. Manual checklist only, no scripted browser checks for U5.
- X. Other (please specify)

[Answer]: A. Extend the existing Chrome script and run it on request and at the checkpoint. Keep pure-logic tests in `scripts/check.sh` and retain the manual checklist. Carry forward each unverified browser and assistive-technology check until it has actually been run. Latency and frame rate remain measured targets. (2026-12-01T21:02:30Z, **Mode:** chat)
