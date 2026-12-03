## Review

**Verdict:** NOT-READY
**Reviewer:** aidlc-architecture-reviewer-agent
**Date:** 2026-12-03
**Iteration:** 1
**Verdict Dictated:** no

### Prior findings

| ID | Now | Severity | Note |
| --- | --- | --- | --- |
| none | n/a | n/a | None, first review of this stage. |

### New findings

| Severity | Location | Finding | Required action |
| --- | --- | --- | --- |
| Major | scripts/check-shipped-markers.sh > the two `while read ... done <<EOF` loops (fixed marker list, about line 75; fixture-name list, about line 115); called from scripts/check.sh build_viewer (step 3) | The script feeds its lists to `while read` loops through here-documents. With the bash that is first on PATH here (Homebrew 5.2.37) a here-document of 512 bytes or more never finishes. The fixture-name list is 445 bytes with today's 18 names. I reproduced the hang: running the script with the test-seam folders and 30 longer names did not return and was killed by a 20-second alarm (exit 142). With 480 bytes it finished. The marker script therefore fails by hanging, not by failing, once about three more fixtures are added. Adding fixtures is the documented workflow for a missed request (rule X6, `make-fixture.mjs`). The hang would stall `scripts/check.sh` step 3 and the whole checkpoint, with no message. It also breaks the project's own rule from the B7 records (here-documents under 500 bytes). The existing 15 marker tests all use short lists, so none catches this. | Replace both here-documents with a pipe, a `for` loop over the array, or parameter expansion, so the list size does not matter. Add a test to scripts/test-check-shipped-markers.sh that gives the script more than 600 bytes of fixture names and a hang guard, and expects a normal pass or fail. |
| Minor | scripts/check-recorded.sh > final line in a test-seam run; scripts/test-check-recorded.sh line 273 | A run that used the test seam says "test seam used: not a real run" earlier in the output, but still ends with `check-recorded: PASSED` and exit 0. The design says the seam must never give a real-looking pass. The test only checks that the word "seam" is announced. | End a seam run with a different last line, for example `check-recorded: SEAM RUN (not a real run)`, or exit non-zero. Make the test assert that the line `check-recorded: PASSED` is absent. |
| Minor | scripts/check-recorded.sh > report file | The report is written to a fixed `target/check-recorded/report.txt` and overwritten each run. The infrastructure and monitoring design say it is named by commit and UTC time. A later run therefore erases the evidence of the candidate. | Name the file by commit and UTC time, or update the design documents to say the report is overwritten and that the checkpoint evidence must copy it. |
| Minor | scripts/check-recorded.sh > unused variables `failed_step`, `browser_status`; scripts/test-check-recorded.sh `run()` | shellcheck warns on the unused variables and on SC2120 for `run()`. They suggest half-built reporting (for example the failing step is not named in the final line). | Remove them, or use `failed_step` in the final summary line. |
| Minor | scripts/check-recorded.sh > stale-build check | The check that dist/viewer-recorded is not older than the source compares file times under `crates/` only. A change to fixtures/, index-recorded.html or scripts leaves a stale build undetected, although fixtures are embedded in the build. | Include fixtures/ (and Trunk.toml, the recorded HTML and CSS) in the comparison. |
| Minor | crates/timetravel-viewer-core/src (session.rs `say_check_miss`, `check_alerted`) | The once-per-selection alert is deduplicated by position, and `check_alerted` is never reset. After a selection is cleared and made again at the same position, a later miss may show no new alert. The tests cover a new selection at a different position only (x4_pin_miss_is_one_alert_per_selection_not_one_per_request). | Reset the dedupe when the selection is cleared or replaced, or add a test and a sentence in the spec that fixes the intended behaviour. |
| Minor | crates/timetravel-viewer-core/tests/recorded_requests_helper.rs; crates/timetravel-viewer-core/tests/recorded_fixtures.rs | The pin fixtures' request text is not compared in a normal test with what the planner builds. recorded_fixtures.rs proves each file equals the engine's answer for its own request, not that the request equals `pin_request` for the default rows. The match is proved only by the browser checks (R2 and R3 hit the fixtures), and the helper that writes the planner's text is ignored by design. A later planner change would show only in Chrome. | Add a plain native test that selects a tick in bar 1 and bar 2 of the default grid and asserts that the planner's request text equals the `request` field of each pin fixture (parsed, not text-compared). |
| Minor | scripts/check.sh > build_viewer marker call | The marker check adds about 32 s to step 3 with the build, and the evidence says the five-minute aim of check.sh is missed (6 m 45 s). This is accepted and reported, but the share caused by this change is not stated in the evidence. | Record the added time of the marker call in the checkpoint evidence so the owner sees what U7 costs. |

### Validation Tool Results

| Tool | Result | Interpretation |
| --- | --- | --- |
| `.aidlc/bin/aidlc-engine sensor-traceability --stage code-generation` on U7's code-generation/traceability.json | pass: true; gaps, orphans, missing, invalid entries and invalid targets all empty; findings_count 0 | Every NFR and AC id in the table maps to an existing target. AC6.3.1 and AC6.3.2 are covered. |
| `node --test measure/*.test.mjs` | 83/83 pass | Matches the evidence. |
| `bash scripts/test-check-shipped-markers.sh` | 15/15 pass | Passes, but no test uses a list over 512 bytes (see the Major). |
| `bash -n` on check-recorded.sh and check-shipped-markers.sh | OK | Syntax is valid. |
| `shellcheck -S warning` on the four new shell scripts | Only unused `failed_step`, `browser_status` and SC2120 on `run()` | Minor, listed above. |
| Hang probe: check-shipped-markers.sh with test-seam folders and 30 names (more than 512 bytes of here-document) under a 20 s alarm | Killed by the alarm, exit 142 | Confirms the Major. |
| Evidence not re-run (taken from checkpoint-evidence.md): check.sh 6m45s, 96/96 shipped Chrome checks, 60.0 FPS on five workloads, check-recorded.sh 13/13, Rust 906 and 1,012 tests | Not re-run by me | Reported as the author's evidence only. |

**Evidence checked (not findings).**

- At `/?recorded` the inline script in index-recorded.html sets `timetravelBridgeReady` to a resolved promise and imports nothing. `scheduler.send` calls `call_recorded` and never `call_worker`, so on a hit and on a miss no loader, worker or engine wasm is requested. R1, R2, R6 and R8 check this in Chrome with request and storage observation (`expectWorker=false`).
- At the plain address of the recorded build the inline script adds the module script for `./bridge-loader.js` and resolves on its `load` event. A failed load rejects, and `bridge.rs` `loader_failure()` is awaited before `start_failure()`, so the existing failed-start path is taken. R10 (late loader) and R11 (HTTP 500 loader) cover both cases.
- The shipped index.html, bridge-loader.js, bridge-client-core.js, bridge-worker files and style.css are not in the diff.
- A pin miss (`apply_miss` with `Purpose::Pin`) only marks the key failed and says the alert once. `next_member_query` is unchanged and needs the held pinned tile, so no query is asked. Evidence and failed-check states are unchanged (tests x4_pin_miss_* assert the states before and after). A membership miss gives `UncheckedReason::NoRecording` for that row only. Scenario 10b makes the pinned tile complete first, then the miss.
- `Selection.source` is copied at selection time from the drawn tile through `ReadModel::tick_source` and `TileStore::source_of`, which searches unpinned tiles only, so a pin fixture's name never becomes the source. `Selection::eq` is written by hand and ignores source. `TickRef` is unchanged. The inspector omits the source line only when none was captured.
- build.rs: the feature-off build declares rerun triggers and returns; `TT_RECORDED_EXTRA_DIR` is read only with the feature on through `extra_dir`, which is tested. The stem of every `*.json` file in fixtures/grid, fixtures/viewer and the extra folder is checked against the name rule (1 to 80 characters of a-z, 0-9 and "-", a leading hyphen allowed, markup characters rejected). A rejected name stops the build and names the file. The Rust and Node rules are held to the shared tests/name-cases.txt.
- make-fixture.mjs: it validates the name before running anything, passes the exact request text to the CLI on stdin, accepts only exit 0 with empty stderr and one `grid-result` line, never overwrites without `--force` (`wx` flag), defaults to fixtures/viewer/ and target/debug/timetravel. The tests assert nothing is written on failure.
- The markup-string rendering tests (recorded_boundary.rs) pass markup-like strings directly to the rendering boundary and are separate from the name-validation tests; a scan test also checks that app.rs, recorded.rs and scheduler.rs do not use `inner_html`.
- The two ignored tests in recorded_requests_helper.rs are request-writing helpers and ignored by design; no other ignored test hides a gap.
- check-shipped-markers.sh fails on an empty fixed list, an unreadable fixture folder and fewer than 18 names, and check.sh calls it once with the seam variables unset. check-recorded.sh has exit codes 0/1/2/3 (3 means the browser steps did not run, never a pass), a hang guard on every long step, and coverage runs last and is timed apart. The seam requires `--repo` to name another repository.
- Pin fixtures in fixtures/viewer/: two files, request fields in the expected shape (version 0.1, tempo "120" quarter, 4/4, grouping [1,1,1,1], 48000 Hz, barCount 1, divisions [2..6]); each equals the engine's answer (recorded_fixtures.rs).
- The accepted items (eviction retention of a source tested natively only, headless Chrome only, viewer-crate coverage 72.5% reported and not a gate, the missed five-minute aim) are not counted as findings.

### Summary

The implementation does what the owner asked at `/?recorded`: nothing is loaded on a hit or a miss, the live path waits for the loader, a pin miss and a membership miss are separate and tested, and a selection keeps its original source. It is NOT-READY because check-shipped-markers.sh hangs without a message once its fixture-name list passes 512 bytes, which about three more fixtures will cause, and this would stall the check.sh step that U7 added. Fix the Major and the review can be READY; the seven Minors do not block.

### Findings

| ID | Severity | Location | Finding | Required action | Status |
|---|---|---|---|---|---|
| - | - | - | No findings | No action required | Resolved |
