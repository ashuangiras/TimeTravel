# B8 checkpoint: u7-viewer-recorded-mode

The short summary of Bolt 8 (the viewer's recorded mode), kept in the Bolt's squash commit. The full evidence is in the AI-DLC record of this unit (`checkpoint-evidence.md`). Run on an Apple M1 Pro, macOS 26.7.3, Rust 1.93.1, Chrome 158.0.8127.108 **headless**, on 2026-12-03. No other platform or browser was run. The candidate commit is `c0aeeb2` (the first candidate, `88f43d4`, was returned by the independent review; see "A review fix").

## What U7 delivers

- **A separate `recorded` build** (`--features recorded`, `index-recorded.html`, `dist/viewer-recorded`). It opens live; adding `?recorded` to the address switches to recorded mode. The shipped viewer does not contain the feature, any fixture name or any recorded-mode text (checked by `scripts/check-shipped-markers.sh`, called once from `check.sh`).
- **Recorded mode:** every request is answered from the committed fixtures by exact key, one animation frame later, with no bridge loader, worker or engine Wasm. A miss keeps the previous grid, selection and evidence, shows one alert and writes one console line. A banner in words says RECORDED RESPONSE; the inspector shows the source fixture of a selected tick, kept when the selection is kept.
- **Two pin fixtures** in `fixtures/viewer/` (`fixtures/grid/` is untouched), made with `measure/make-fixture.mjs`, which checks the name (1 to 80 of `a-z`, `0-9`, `-`), passes the exact request to the built command line tool and writes a fixture only after a valid success result.
- **Plain address of the recorded build:** the first live request waits for the bridge loader; a failed loader takes the existing failed-start message.
- **`scripts/check-recorded.sh`:** build, native tests, lint, marker proof, test variants, 13 Chrome checks and coverage (coverage timed apart), with the ten-minute aim as a measurement. Exit 3 means the browser steps were not run. The report is `target/check-recorded/report-<commit>-<UTC time>.txt`.

## Checks run on the candidate `c0aeeb2`

| Check | Result |
|-------|--------|
| `cargo test --workspace --locked` | 906 passed, 11 ignored (unchanged); 620 in the two viewer crates with the feature on |
| Node tests (5 files) | 83 of 83 |
| Shell tests | markers 18 of 18, `check-recorded.sh` 35 of 35, delivery check 28 of 28 |
| `bash scripts/check.sh` | **PASSED in 6 min 39 s** (the checkpoint's own re-run: 7 min 35 s; aim about five minutes: missed again); engine coverage 97.69 %; the marker call is part of step 3 (28 s with the build) |
| Shipped viewer, Chrome | **96 of 96** |
| Frame rate | p95 16.7 to 16.8 ms. 60.0 FPS met on workloads 1, 2, 4a and 4b. **Workload 3 (heaviest Fit view) read "missed" at a rounded 60.0 FPS in two of its three runs on this candidate, and "met" in the third and on `88f43d4`** (a target, not a gate; not explained) |
| Shipped viewer Wasm | 1,268,050 bytes (B7: 1,267,498; +552) |
| `bash scripts/check-recorded.sh` | **PASSED**: steps before coverage 2 min 50 s against the ten-minute aim; coverage 1 min 31 s apart; whole script 4 min 23 s; 13 of 13 browser checks |
| Delivery check, `c0aeeb2` | **Full run: yes**, passed in 4 min 31 s |

Engine, bridge, contract, worker and loader files and `fixtures/grid/` are unchanged from `main`.

## A review fix

The independent review of `88f43d4` found that `check-shipped-markers.sh` read its lists through here-documents, and on this machine a here-document of 512 bytes or more hangs (the fixture-name list was 445 bytes, so about three more fixtures would have hung `check.sh`). It is fixed in `c0aeeb2` with loops over a variable, and three new tests with about 3,000 bytes of names run under a hang guard (they hung before the fix). The same commit makes a test-seam run of `check-recorded.sh` end with "SEAM RUN, NOT A REAL RUN", names the report by commit and time, widens the stale-build check to `fixtures/` and the build inputs, lets a selection cleared and chosen again at the same position alert again, and adds a plain test that the planner's pin requests equal the two pin fixtures.

## After the merge

Merged as `e9f690c` (the merged tree equals the candidate `c0aeeb2` apart from documents). On that exact commit:

- `bash scripts/check.sh` **passed in 8 min 33 s** (aim about five minutes: missed; the machine was slower than in the earlier runs, lint 32 s and tests 2 min 49 s).
- `bash scripts/check-recorded.sh` **passed**: 13 of 13 browser checks; steps before coverage 3 min 22 s against the ten-minute aim; coverage 1 min 27 s apart; whole script 4 min 50 s.
- The delivery check was a **full run, passed** in 4 min 25 s (Full run: yes, all ten steps). The checkout the script was started from had the hook-written audit file modified; the verified clone had no uncommitted changes.

If a later run is not a full pass, `main` is not accepted.

## Notes

- A first 60 FPS attempt stopped on the 10 s frame guard ("no animation frame in 10000 ms") because the display had gone to sleep (display sleep is 10 minutes). The runs were repeated under `caffeinate -d -i`. This is the stall seen in B7, now with the frame guard shown to fire.
- Coverage of the viewer crates (72.5 % in total) is reported only; the 80 % floor applies to the engine, EngineApi, the shared contract and the decoder.

## Unverified

Safari; Firefox for everything after B2; screen readers and VoiceOver; normal (non-headless) windows; a real trap outside headless Chrome and Node; the manual walkthrough at about 164 frames; recorded mode in any browser but headless Chrome; any platform other than Apple-silicon macOS.
