# Browser support record

This file says which browsers the viewer was actually checked in, and how. It records what ran, not what is expected to work. Anything with no evidence is marked **unverified**. The delivery path is in the [README](../README.md); the browser smoke that the delivery check runs is described there too.

The viewer is checked by people and scripts on one machine (Apple M1 Pro, macOS 26.7.3, Node 26.3.0). No other platform was run.

## What was run

| Browser | Version | Run mode | Date | Commit | Checks actually run | Result |
|---------|---------|----------|------|--------|---------------------|--------|
| Google Chrome | 158.0.8127.108 | headless, fresh profile | 2026-12-03 | the viewer built by `bash scripts/check.sh` from `e0e6ed4`; the viewer code is the same in every later Bolt 7 commit | `node measure/browser-checks.mjs`: 96 checks, including 8 accessibility checks (AX-01/03/04, AX-13, AX-15, AX-16, AX-18, AX-20/21/22/25, AX-27/28, AX-29) | 96 of 96 passed |
| Google Chrome | 158.0.8127.108 | headless, fresh profile | 2026-12-03 | `e0e6ed4`, `18d6fec` and `3656117` (the candidate), each from a fresh clone | the delivery check's browser smoke (`measure/delivery-smoke.mjs`) against `trunk serve --offline` on `127.0.0.1:8080`: empty page, Update grid renders the default grid, empty console, page and worker requests (11, all the viewer's own files), no browser storage used (10 of 10 surfaces inspected) | passed, all three times |
| Google Chrome | 158.0.8127.108 | headless, fresh profile | 2026-12-03 | `e0e6ed4` | `node measure/frame-rate.mjs`: five workloads, three runs each, one input event per animation frame | 60.0 FPS met on every workload; p95 16.7 to 16.8 ms |
| Google Chrome | 158.0.8127.108 | headless, fresh profile | 2026-12-03 | the candidate `c0aeeb2` (Bolt 8, recorded mode; `88f43d4` gave the same results before the review fixes) | the shipped viewer from `bash scripts/check.sh`: `node measure/browser-checks.mjs` (96 of 96); `node measure/frame-rate.mjs` (five workloads, three runs each; workload 3 run three times more) | 96 of 96 passed; 60.0 FPS met on workloads 1, 2, 4a and 4b; **workload 3 (heaviest Fit view) read "missed" at a rounded 60.0 FPS in two of its three runs on `c0aeeb2` and "met" in the third, and "met" on `88f43d4` (p95 16.7 ms each time; a target, not a gate)**; shipped viewer Wasm 1,268,050 bytes (B7: 1,267,498) |
| Google Chrome | 158.0.8127.108 | headless, fresh profile | 2026-12-03 | the candidate `c0aeeb2`, the `recorded` build (`dist/viewer-recorded`, its test variants) | `node measure/recorded-checks.mjs`, run by `bash scripts/check-recorded.sh`: 13 checks. At `/?recorded` on a hit and on a miss no bridge loader, worker or engine Wasm is requested and 7 of 7 storage surfaces are inspected; banner words and contrast (13.69:1); the plain address with a deliberately late loader and with a loader answering HTTP 500; a set that cannot be built | 13 passed, 0 failed, 0 not run (same on `88f43d4`); the delivery check on `c0aeeb2`: Full run: yes (4 min 31 s) |
| Firefox | 160.0 | headless | 2026-12-01 | Bolt 1 before its rework (an earlier state than its squash commit `17bf5b0`), and Bolt 2 (`dd1015f`) | the 26 browser checks of those Bolts | At Bolt 2: 23 of 26 passed, 3 not run (AX-15 focus outline, AX-27/28 contrast, AX-29 1024 px width: headless Firefox lacks the features). Not re-run for Bolts 3 to 7 |
| Safari | 27.2 | not run | — | — | none | **unverified**: it cannot be driven without `safaridriver --enable`, which needs an administrator's password |

The frame-rate figures are measurements, not gates. They come from headless Chrome and were not reproduced by anyone else. The first two delivery-check runs (`e0e6ed4`, `18d6fec`) recorded the viewer build and serve downloads as "not allowed"; that was wrong (Trunk's pre-build hook can download) and the run on `3656117` supersedes it.

## Unverified

- **Safari**, in any mode.
- **Firefox** for everything added after B2: module-worker support in the viewer, keyboard navigation, pointer, wheel, the inspector, and the three checks above.
- **Screen readers**, including VoiceOver. The accessibility checks that ran are the scripted ones in Chrome; none was run with an assistive technology.
- **Chrome and Firefox in a normal (non-headless) window**, where real focus events and the real display apply.
- **A real WebAssembly trap** in an engine other than headless Chrome and Node.
- **The manual walkthrough at about 164 frames** (the Zoom in walkthrough at the single-frame floor) in a normal window.
- **Chrome versions other than 158.0.8127.108** and any platform other than macOS on Apple silicon.

Each of these stays unverified until a record is added to the table above with its commit, version, run mode, date and the checks that ran.
