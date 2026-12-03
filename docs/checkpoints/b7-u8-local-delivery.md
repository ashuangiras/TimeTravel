# B7 checkpoint: u8-local-delivery

The short summary of Bolt 7 (local delivery), kept in the Bolt's squash commit. The full evidence is in the AI-DLC record of this unit (`checkpoint-evidence.md`). Run on an Apple M1 Pro, macOS 26.7.3, Rust 1.93.1, Chrome 158.0.8127.108 **headless**, on 2026-12-03. No other platform or browser was run.

## What U8 delivers

- **One delivery path:** the [README](../../README.md) is the single guide from a clean checkout to a built, run and served TimeTravel, with five marked commands (set up, build, run the tool, build the viewer, serve it). The old reference text is kept below it.
- **`scripts/verify-clean-checkout.sh [<commit>]`:** clones that exact commit into an empty folder, checks that the five commands match the README of that commit, then runs them in order and checks the AC6.1.1 result, a browser smoke (empty viewer, Update grid draws the default grid, empty console, requests and storage inspected) and the cleanup of the server it started. It writes a plain-text report under `target/verify-clean-checkout/`, edits no tracked file, and says **Full run: yes** only when no step was left out. It is outside `scripts/check.sh`; `check.sh` is unchanged.
- **`docs/browser-support.md`:** which browsers were actually run, with commit, version, mode and date; everything else is marked unverified.
- **Tests:** 28 cases for the script and 14 for the smoke's logic.

## Checks run

- **Delivery check, candidate `3656117`: Full run: yes, passed in 4 min 07 s.** Also `e0e6ed4` and `18d6fec` (their downloads lines said "not allowed" for the viewer build and serve, which was wrong and is superseded by this run; the other results stand). The AC6.1.1 values were read (frames 0, 96,000, 96,000; 4,800 and 4,000); the smoke passed (11 requests, all the viewer's own files; no storage used); no download was seen in any step that shows them (the command line run's Cargo output is quiet, so it is recorded as not observable); the viewer build and serve were allowed to download through Trunk's pre-build hook; the tools and Cargo's download cache were reused, the build folder started empty.
- `bash scripts/check.sh`: **PASSED in 6 min 18 s** (aim about five minutes: missed again; steps unchanged). 906 tests passed, 11 ignored; engine coverage 97.69 %.
- Script tests 28 of 28; smoke tests 14 of 14.
- **Chrome: 96 of 96 browser checks passed.**
- **60 FPS re-run:** 60.0 FPS met on all five workloads, p95 16.7 to 16.8 ms, 0 frames over 20 ms (headless Chrome; a measurement, not a gate; not reproduced by the reviewer).

## A fix made along the way

The 60 FPS script had no time limit, and the first attempt ran for over three hours. The whole run now stops after 20 minutes (`--max-minutes`) with exit code 3, and each wait for the next animation frame (`Input.nextFrame`) fails after 10 s. The same command finished in about five minutes afterwards, so the viewer is not slow; the likely cause of the stall is a page that stopped drawing (for example a sleeping display), which is not proven. The 20-minute limit was shown to fire; the 10 s frame limit was not.

## After the merge

Merged as `bc3b4a8`. On that commit `bash scripts/check.sh` passed (7 min 16 s) and the delivery check was a **full run, passed** (4 min 28 s). The checkout the script was started from had the hook-written audit file modified; the verified clone had no uncommitted changes. If a later run is not a full pass, `main` is not accepted.

## Unverified

Safari; Firefox for everything after B2; screen readers and VoiceOver; normal (non-headless) windows; a real trap outside headless Chrome and Node; the manual walkthrough at about 164 frames; any platform other than Apple-silicon macOS.
