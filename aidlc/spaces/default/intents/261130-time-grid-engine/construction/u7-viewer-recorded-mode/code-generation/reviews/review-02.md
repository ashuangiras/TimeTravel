## Review

**Verdict:** READY
**Reviewer:** aidlc-architecture-reviewer-agent
**Date:** 2026-12-03
**Iteration:** 2
**Verdict Dictated:** no

### Prior findings

| ID | Now | Severity | Note |
| --- | --- | --- | --- |
| Major: marker script hangs on here-documents of 512 bytes or more | RESOLVED | Major | Both lists are now walked with a `for` loop over a variable split at newlines; no `<<` is left in the four U7 scripts. I ran scripts/test-check-shipped-markers.sh: 18 passed, 0 failed (it has three new cases with long lists under a 20 s guard). My own probe, 150 fixture names plus 2 (over 6,000 bytes) under a 40 s alarm, finished in 5.6 s: exit 1 naming a planted last name and its file, and exit 0 on a clean copy. The old version was killed by the alarm at 600 bytes. |
| Minor 1: a seam run ends with PASSED | RESOLVED | Minor | A seam run now ends `check-recorded: SEAM RUN, NOT A REAL RUN - report: ...` (exit 0, an explicit "not a real run"), and the tests assert that `check-recorded: PASSED` never appears in a seam run. Passing runs end with PASSED and the report path. |
| Minor 2: fixed report.txt, overwritten | RESOLVED | Minor | The report is `report-<short commit>-<UTC>.txt`; `nocommit` is used when the folder is not the top of a repository (so a scratch folder inside another repository does not borrow its commit). Tests cover both names and that it is the only report. |
| Minor 3: unused variables, SC2120 | RESOLVED | Minor | `failed_step` and `browser_status` are removed in the diff; the run of test-check-recorded.sh is clean. |
| Minor 4: stale-build check only looked at crates/ | RESOLVED | Minor | It now covers crates/, fixtures/, Cargo.toml, Cargo.lock, Trunk.toml, rust-toolchain.toml, scripts/build-bridge-module.sh and scripts/tool-versions.env, with one test per input class (all pass). The message names the first newer file. |
| Minor 5: check_alerted never reset | RESOLVED | Minor | `set_pin` clears `check_alerted` (feature `recorded` only) when the pinned coordinate changes or the pin is cleared; a kept selection leaves it unchanged, so a row removal or an Update that keeps the selection still alerts once. `set_pin` is called only from `after_selection_change` when the wanted coordinate differs from the current one, so a repeated call with the same tick resets nothing. New test x4_a_selection_cleared_and_chosen_again_is_a_new_selection_with_its_own_once passes, and x4_pin_miss_is_one_alert_per_selection_not_one_per_request still passes. |
| Minor 6: pin request text not compared natively | RESOLVED | Minor | recorded_pin_requests.rs has three non-ignored tests: the planner's request text for a tick in bar 1 and bar 2 equals the `request` of each pin fixture, with a guard that the two requests differ. They pass. The comparison is on trimmed text, which is the same lookup key the planner uses. |
| Minor 7: time cost of the marker call not recorded | RESOLVED | Minor | The owner reports it in checkpoint-evidence.md (28 s inside step 3 with the build). I did not read that file again; I take the figure as stated and it is consistent with my earlier 32 s reading. |

### New findings

| Severity | Location | Finding | Required action |
| --- | --- | --- | --- |
| none | n/a | No findings. | n/a |

### Validation Tool Results

| Tool | Result | Interpretation |
| --- | --- | --- |
| `bash scripts/test-check-shipped-markers.sh` | 18 passed, 0 failed (18 s) | Includes 60 long names and 40 long strings (over 2,000 bytes each) and the last-entry plants. |
| Own probe: marker script with 152 names (over 6,000 bytes), 40 s alarm | 5.6 s; exit 1 with the planted name and file, exit 0 when clean | The hang is gone. |
| `bash scripts/test-check-recorded.sh` | 35 passed, 0 failed (66 s) | Covers the seam ending, the report name, each stale-build input, the exit code 3 path, the hang guard and the unset extra-dir variable. |
| `grep '<<'` in the four U7 scripts | no matches | No here-document is left. |
| `cargo test --offline --locked -p timetravel-viewer-core --features recorded` | all suites ok, no failure, including recorded_miss (22), recorded_pin_requests (3), recorded_errors (6) and recorded_fixtures | Confirms the item 5 reset breaks no kept-selection or miss test. |
| `git diff --name-status 0602d2c c0aeeb2` for the shipped viewer page, loader, client core, style.css, fixtures/grid, engine, bridge, contract and CLI crates | no entry other than the viewer-core and viewer-crate files named below; none of those shipped files, fixtures/grid or the engine, bridge, contract and CLI crates appear | Unchanged, as asked. |
| `.aidlc/bin/aidlc-engine sensor-traceability --stage code-generation` (from iteration 1; the traceability file is unchanged) | pass: true, no gaps, orphans or invalid targets | AC6.3.1 and AC6.3.2 remain covered. |
| Evidence taken from the owner, not re-run by me: check.sh 6m39s, 96/96 shipped Chrome checks, check-recorded.sh 13/13, delivery check Full run: yes, shipped wasm 1,268,050 bytes | not re-run | Reported only. |

**Evidence checked (not findings).**

- The fix commit c0aeeb2 changes only session.rs (the reset), recorded_miss.rs, recorded_pin_requests.rs, four scripts and two documents; nothing else of the code moved since 88f43d4.
- The set_pin reset is inside `#[cfg(feature = "recorded")]`, so the shipped (feature off) build is unchanged by it.
- Against 0602d2c the code changes to shipped paths are the viewer-core files for the feature (inspector.rs, lib.rs, membership.rs, message.rs, navigation.rs, session.rs, tiles.rs, viewer.rs) and the viewer crate's app.rs, bridge.rs, lib.rs, measure.rs and scheduler.rs; the page, loader, client core, stylesheet, engine, bridge crate and fixtures/grid are not touched.
- Workload 3 reading "missed" at a rounded 60.0 FPS (your question): the shipped code the diff adds is an optional `source` field on `Tile` and on `Selection` and `Tile::source_of`, which `Navigation::select` calls once per selection (`model.tick_source`, a linear search of the loaded tiles). All other additions are behind the `recorded` feature or are test code. Nothing in the diff touches the drawing, planning or per-frame path, and `tick_source` is not called per frame or on hover. The one shipped change that runs per frame is none. I did not run the workloads, so I cannot name the cause, but I see no plausible link to the diff. A reading that is "missed" at a rounded 60.0 in two of three runs but met in the third and on 88f43d4 looks like measurement noise at the target's edge; a repeat on 0602d2c next to c0aeeb2, run back to back, would settle it.
- The Selection equality still ignores `source`; TickRef is unchanged.

### Summary

The Major (the here-document hang in the marker script) is fixed and I confirmed it with my own run on several thousand bytes of names; the seven Minors are resolved, and I found no new problem. The verdict is READY, with no open Major, and the traceability sensor result stands as in iteration 1 (pass: true, no gaps).

### Findings

| ID | Severity | Location | Finding | Required action | Status |
|---|---|---|---|---|---|
| - | - | - | No findings | No action required | Resolved |
