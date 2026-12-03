# Performance Requirements — u7-viewer-recorded-mode

What is measured and recorded for Bolt 8 (unit U7, the recorded-response mode), how the browser and accessibility checks are recorded, and where the evidence comes from. Every requirement has a detailed ID that extends its inception ID (NFR4.1 extends NFR4). **Nothing here is a merge gate.** Frame rate and size are measured and reported with a proposed fix when a figure looks unsafe; the time aim of the new command is a measurement too. U7 is a developer aid: it adds nothing to the live viewer's pan, zoom or draw paths, so the live figures are re-taken only to show that nothing moved.

## Sources

- **REQ** `../../../inception/requirements-analysis/requirements.md`: NFR3 (engine speed), NFR4 (viewer smoothness), NFR5 (browser support), NFR6 (accessibility), NFR8 (quality gates).
- **NQ** `nfr-requirements-questions.md`: Q1 (shipped-viewer evidence, answered A), Q2 (nothing measured in recorded mode, answered B), Q3 (a ten-minute aim for `check-recorded.sh`, answered A) and the settled items at its head, with the confirmation notes of 2026-12-03.
- **FS** `../functional-design/functional-spec.md` (rules M, L, D, X, S, B, I, V, P, scenarios 1 to 16) and `frontend-components.md`. **RUL**: U7 is a `ui` unit, so Functional Design wrote no `rules.md`; the rules above in the functional spec are its rules.
- **Baselines (B7)** `docs/checkpoints/b7-u8-local-delivery.md` and the B7 `checkpoint-evidence.md`: the five frame-rate workloads at 60.0 FPS (p50 16.7 ms, p95 16.7 to 16.8 ms, 0 frames over 20 ms), 96 of 96 Chrome checks, and the shipped viewer's wasm file of 1,267,498 bytes.
- **Tools** `measure/README.md` and `measure/frame-rate.mjs` (with its 20-minute `--max-minutes` stop and 10 s frame wait), `measure/browser-checks.mjs`, `measure/cdp.mjs`, `measure/delivery-smoke.mjs`.

## How the figures are taken

- **Run mode.** Headless Chrome, driven over the DevTools protocol with real events, on the owner's Apple M1 Pro MacBook, with the Chrome version, the commit and the date recorded. The reviewer does not reproduce the figures.
- **Builds.** The shipped viewer is the one `check.sh` builds into `dist/viewer`; the measurement build is `dist/viewer-measure`. The recorded variants are built only by `scripts/check-recorded.sh` and are not measured (NFR4.3).
- **Report layout.** As the earlier Bolts: what was measured, the machine, macOS, browser and version, run mode, build, run counts, p50 and p95 by nearest rank.

## Requirements

| ID | Requirement | How it is verified | Source |
|----|-------------|--------------------|--------|
| NFR3.1 | **The engine figures stand.** U7 changes no engine, bridge, worker or live request code, so the typical request (50 ms p95), the window figures and the worker start-up figure are not re-measured. In recorded mode no engine is called at all (FS D2), so there is no engine figure to take. | The diff of the Bolt shows no change under `crates/timetravel-engine`, `crates/timetravel-bridge` or the worker files; the no-engine check (FS V1). | REQ NFR3, NQ settled |
| NFR4.1 | **The shipped viewer's frame rate is re-run once.** At the checkpoint all five workloads of `measure/frame-rate.mjs` run once, with its hang guards, on the shipped build's measurement variant and are reported **beside the B7 baseline** (60.0 FPS met on every workload, p95 16.7 to 16.8 ms, 0 frames over 20 ms). A change is reported and, if a figure looks unsafe, a fix is proposed. It is a measured target, not a gate. | The script's report pasted into the checkpoint evidence with the commit, Chrome version and run mode; the B7 figures beside it. | NQ Q1 A, REQ NFR4 |
| NFR4.2 | **The shipped viewer's size is reported.** The size of the viewer's own wasm file in `dist/viewer` is reported beside B7's 1,267,498 bytes, with the difference. Growth is explained (the optional source on a tile and on the selection and the read-model accessor are the only shipped additions); it is not a gate. | A command in the checkpoint evidence reading the file size, and the explanation of any difference. | NQ Q1 A |
| NFR4.3 | **Nothing is measured in recorded mode.** No latency benchmark of a recorded answer, an Update grid or a pan is taken in recorded mode, and no recorded-mode figure is compared with a live one. The one-frame delivery (FS D1) is a design fact checked for behaviour, not for time. | `traceability.json` records the choice; the Chrome checks of FS V1, V2 and V4 assert behaviour only. | NQ Q2 B |
| NFR5.1 | **The browser record is updated and stays honest.** The checks run for U7 (the recorded checks of FS V1, V2 and V4, the shipped-viewer re-run, the 96 existing checks and the new ones) run in **headless Chrome only**. `docs/browser-support.md` gets a row for them with the commit, version, run mode, date and the checks actually run, and keeps every item **unverified** that it lists now: Safari, VoiceOver and other screen readers, Firefox after B2, normal (non-headless) windows, a real trap outside headless Chrome and Node, the 164-frame walkthrough. | The file as committed with the Bolt, the checkpoint evidence, and the independent review. | REQ NFR5, project notes |
| NFR5.2 | **Node and headless Chrome are prerequisites of the recorded-mode checks.** They are documented beside the command in the README: Node 22 or later, and Google Chrome (the Bolt records its version). Without Chrome, `scripts/check-recorded.sh` reports its browser steps as **not run** and never as a pass; the native steps still run. Other browsers are not prerequisites. | The README section; a run with Chrome made unavailable reports "not run" for those steps. | NQ confirmation, REQ NFR5 |
| NFR6.1 | **The banner is present in every state, and a miss is announced.** In the recorded build at `?recorded` a Chrome check asserts the banner is present and shows the right text when empty (B1), after a hit (B2), when other fixtures were used (B3), while an update is pending, after a failed update, and after an unmatched one; and that the unmatched Update raises the alert of FS X1 (AX-39), with focus left on Update grid. | `check-recorded.sh` Chrome checks (the test variant for B3). | FS B1 to B5, X1, REQ NFR6 |
| NFR6.2 | **The banner's colours are checked.** The banner text and border colours join the existing contrast check against their background (a design aim, not a pass or fail check) and the "not colour alone" check: the banner's meaning is carried by its text. | The existing contrast and colour checks of `measure/browser-checks.mjs` extended to the banner in the recorded build; the contrast figure reported. | REQ NFR6 |
| NFR6.3 | **The banner is not announced.** It is not a live region and has no alert or status role; a change of its text (a new "Also from" name) is not announced. | A Chrome check of the banner's attributes and that the live regions hold only the messages of FS X. | FS B4, A7 |

## What is not required

- **No target for the recorded mode's speed, and none for `check-recorded.sh` as a gate.** Its aim is in `tech-stack-decisions.md` (NFR8.5).
- **No new frame-rate workload.** The five of U5 are re-run; none is added for U7.
