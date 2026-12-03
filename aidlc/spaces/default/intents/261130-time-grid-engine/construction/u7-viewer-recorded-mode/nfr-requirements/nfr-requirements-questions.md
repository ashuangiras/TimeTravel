# NFR Requirements Questions — u7-viewer-recorded-mode

Reference: the functional design (`../functional-design/functional-spec.md`, rules M, L, D, X, S, B, I, V, P, A1 to A17; `frontend-components.md`), the inception NFRs NFR1 to NFR10 (`../../../inception/requirements-analysis/requirements.md`), U5's and U6's NFR requirements (`../../u5-viewer-session-and-timeline/nfr-requirements/`, `../../u6-viewer-navigation-inspector/nfr-requirements/`), U8's delivery requirements (`../../u8-local-delivery/nfr-requirements/`), and the carry-forward notes of `aidlc/spaces/default/memory/project.md` (B6, B7).

Settled already, so not asked again:
- **NFR1 and NFR10 (exactness, determinism).** The viewer does no arithmetic: a recorded answer is the stored outcome encoded unchanged (FD L3), so the same request gives the same grid data in the same order, live or recorded. AC6.3.2 is the check (FD V2).
- **NFR4 (smoothness).** Still a measured target, never a gate. U7 adds nothing to the draw or pan and zoom paths.
- **NFR5 and the unverified list.** Chrome (headless) is the only browser U7's checks run in. Safari, VoiceOver and other screen readers, Firefox after B2, normal windows, a real trap outside headless Chrome and Node, and the 164-frame walkthrough stay **unverified**, and the browser record says so.
- **NFR6 (accessibility).** The banner is plain text read before the timeline, not a live region (FD B4, A7); the miss alerts are announced (AX-39). The banner's colours join the existing contrast and "not colour alone" checks. No new required check beyond AX-39 and the banner being present in every state.
- **NFR7 (platform).** Verified on Apple-silicon macOS only; `scripts/check-recorded.sh` is a macOS script like the others.
- **NFR8 (quality gates).** `bash scripts/check.sh` stays the registered verification command with its steps unchanged, plus the marker check on the shipped viewer (FD V5). `scripts/check-recorded.sh` is a separate Bolt 8 checkpoint command (approved by the owner). The 80% floor stays on the engine scope; the coverage of the viewer crates with the feature is reported at the checkpoint, not a gate.
- **NFR9 (cost, delivery, privacy).** No new crate, no npm package, no network at run time and none in the new scripts; the page keeps nothing and sends nothing, in the recorded build too, and the server stays on `127.0.0.1`. The fixtures are embedded at build time; `TT_RECORDED_EXTRA_DIR` is a build-time setting only and never reaches a shipped build.
- **Hang guards (B7 rule).** Every browser step of `check-recorded.sh` has a time limit, default 900 s, overridable per step by an environment variable; nothing waits without a limit.
- **Text from fixtures is plain text.** Fixture names, request texts and messages are shown and logged as plain text; no page markup is built from them (as NFR10.2 of U6).

Four choices are left.

## Q1. [Architect] What shows that the shipped viewer is unchanged in speed and behaviour?

Context: U7 puts a small amount of plain data into shared code (an optional source on a tile and on the selection, one read-model accessor) and everything else behind the `recorded` feature. The shipped viewer's wasm file is 1,267,498 bytes today. Earlier viewer Bolts re-ran the frame-rate workloads beside the previous Bolt's figures (B6 beside B5), and the B7 run of the 60 FPS script met 60.0 FPS on all five workloads.

- A. **Marker check, `check.sh`, and one re-run of the frame-rate and browser checks on the shipped viewer.** The marker check (FD V5) proves the shipped files hold nothing of U7; `check.sh` and the existing Chrome checks (96 today) must pass unchanged; the five frame-rate workloads are run once on the shipped build at the checkpoint and reported beside B7's figures (60.0 FPS, p95 16.7 to 16.8 ms) as measurements, not gates; the shipped wasm size is reported beside 1,267,498 bytes. Recommended.
- B. **Marker check and `check.sh` only.** No new measurement. Cheaper, but a slowdown from the plain-data change could pass unseen.
- X. Other (please specify)

[Answer]: A. Run the marker check, `check.sh`, the existing headless Chrome checks and all five frame-rate workloads once. Report the results and the viewer wasm size beside the B7 baselines. (2026-12-03, **Mode:** chat)

## Q2. [Design] Is anything measured in recorded mode itself?

Context: in recorded mode each answer arrives one animation frame after the request (FD D1), so a recorded Update grid is about one frame plus parsing and drawing. Recorded mode is a developer aid, not a performance mode; the figures that matter (NFR3 engine speed, NFR4 smoothness) are about live mode.

- A. **One informational figure.** The Chrome check script reports the interval from pressing Update grid on the default settings to the first frame showing the grid, in the recorded build at `?recorded` and in live mode for comparison, over 50 runs (p50 and p95, nearest rank, headless Chrome, run count beside the figure). No target.
- B. **Nothing measured in recorded mode.** The design fixes the one-frame delay; the checks prove behaviour (V1, V2, V4), not speed. Recommended, to keep U7 small.
- X. Other (please specify)

[Answer]: B. No separate latency benchmark of recorded mode. Keep the hit, miss, provenance and no-engine checks. (2026-12-03, **Mode:** chat)

## Q3. [Design] Does `scripts/check-recorded.sh` get a time aim?

Context: `check.sh` has an aim of about five minutes that it misses (6 to 7 minutes) and reports step by step; `verify-clean-checkout.sh` records step times and gates none. `check-recorded.sh` builds two extra viewer variants (about a minute each), runs the viewer crates' whole native suites with the feature on, and runs several Chrome checks, so it will take several minutes.

- A. **An aim of about ten minutes, reported, not a gate.** The script prints each step's time and the total against the aim, as `check.sh` does, drops no check to save time, and a longer run only says so; the 900 s hang guard per browser step is the only limit. Recommended.
- B. **No aim.** Step times are printed and nothing is compared with a target.
- X. Other (please specify)

[Answer]: A. Aim for about ten minutes for `scripts/check-recorded.sh`. Report the elapsed time and keep the browser timeout. The time aim is a measurement, not a gate. (2026-12-03, **Mode:** chat)

## Q4. [Architect] Are fixture names restricted?

Context: the banner and the inspector show a fixture's name, the console line shows requests, and `TT_RECORDED_EXTRA_DIR` lets a test build add files. Names are plain text already (settled above). All 16 committed names use only lowercase letters, digits and hyphens and are at most 33 characters (for example `two-bar-divisions-2-6`); the two new pin fixtures do too. A very long or odd name could break the banner's layout or confuse a reader of the console.

- A. **A build-time check.** The recorded build fails, naming the file, if a fixture's name is empty, longer than 80 characters or has anything other than lowercase letters, digits and hyphens (starting with a letter or digit). Committed names and the generated test names already satisfy it, and it costs a few lines in `build.rs`. Recommended.
- B. **No restriction.** Any name U4's loader accepts is shown as plain text and may wrap in the banner.
- X. Other (please specify)

[Answer]: A. Require 1 to 80 characters from `a` to `z`, `0` to `9` and `-`. A rejected name identifies the offending fixture. (2026-12-03, **Mode:** chat)

## Consolidated Summary Confirmation

Does this all look correct before I generate the artifacts?

- Looks correct
- Request changes

[Answer]: Looks correct

Confirmation notes (2026-12-03, **Mode:** chat): keep the fixture-name rule as written (a leading hyphen is allowed); record Node and headless Chrome as prerequisites for the recorded-mode checks; browser traffic stays limited to the loopback server; a fixture-set start-up failure shows the M5 alert without starting the live engine.
