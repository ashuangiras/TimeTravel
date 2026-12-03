## Review

**Verdict:** READY
**Reviewer:** aidlc-architecture-reviewer-agent
**Date:** 2026-12-03
**Iteration:** 2
**Verdict Dictated:** no

### Prior findings

| ID | Now | Severity | Note |
| --- | --- | --- | --- |
| F1 | Resolved | Major | `downloads_allowed` now says "yes (--offline stops only Trunk's own Cargo call; the pre-build hook <script> runs cargo without --offline)" for a `trunk` command when the clone's `Trunk.toml` hook runs `cargo` without `--offline`. `step_2` reads the hook once while the clone exists and prints it. The new report (`3656117e27e9-20261203T155403Z.txt`) shows "allowed: yes (…build-bridge-module.sh runs cargo without --offline); occurred: none" for viewer-build and serve, and `viewer-build.err` holds the hook's own Cargo lines ("Compiling timetravel-bridge"), so the "occurred" reading does see the hook's output. The detection is a line-based heuristic; its limits are a new Minor finding (N1). |
| F2 | Resolved | Minor | The Firefox row now reads 2026-12-01, "Bolt 1 before its rework (an earlier state than its squash commit `17bf5b0`), and Bolt 2 (`dd1015f`)", "At Bolt 2: 23 of 26 passed, 3 not run (AX-15, AX-27/28, AX-29)", not re-run for Bolts 3 to 7. This matches the B1 and B2 checkpoint documents. Safari stays "not run". |
| F3 | Partly | Minor | The Chrome row now names the build ("the viewer built by `bash scripts/check.sh` from `e0e6ed4`; the viewer code is the same in every later Bolt 7 commit") and lists eight accessibility checks by id. I checked the list against `measure/browser-checks.mjs`: it holds exactly eight `check("AX-…")` entries, with the same ids. The viewer code is unchanged after `e0e6ed4` (only scripts and docs changed, `git diff`). But `checkpoint-evidence.md` still says only "96 of 96 passed, about nine minutes" for that run, with no commit or build, so the record states something the evidence does not. |
| F4 | Partly | Minor | The committed summary now says the cause is "not proven", and that "the 20-minute limit was shown to fire; the 10 s frame limit was not". The evidence also states that the 10 s limit is on `Input.nextFrame`, used by every workload. The committed summary still says "each wait for an animation frame fails after 10 s". The baseline tick loop (`frame-rate.mjs` 636-638) and the double `requestAnimationFrame` in `openViewer` have no per-wait limit. |
| F5 | Resolved | Minor | Three cases were added (28 in all): a script or smoke checksum mismatch gives "Full run: no" with a separate reason each, plus an identical-copy control; the test seam is a usage error (exit 2) for the script's own repository and when `--repo` is missing; a Trunk-shape case with and without a hook. The `/bin/bash` 3.2 subset is stated in the evidence as a subset ("Not changed"), which the finding allowed. I ran `bash -n` under 3.2 and 5.2 and `shellcheck -S warning` on both scripts: all clean. You re-ran the 28 cases; I did not. |
| F6 | Partly | Minor | The summary now prints "Working tree before the run: clean" or "has uncommitted changes (listed in step 1 …)". The new report shows the audit file as modified. The evidence says so plainly. The README still says recorded runs are "started from a clean working tree", which is not true of the recorded runs, and the owner chose to keep the sentence. The printing is done; the sentence and the evidence disagree. |
| F7 | Resolved | Minor | The removal advice uses `printf '%q'` in both places (the kept clone and "kept clone from an earlier run"). The new case runs a failed step in a repository whose name contains a space and requires the quoted form and the absence of the unquoted one. |
| F8 | Resolved | Minor | For a command with ` -q ` or ` --quiet ` whose logs show nothing, "occurred" now reads "not observable (cargo run -q prints no download lines)" instead of "none". The new report shows it for cli-run, and a test requires it. |

### New findings

| Severity | Location | Finding | Required action |
| --- | --- | --- | --- |
| Minor | scripts/verify-clean-checkout.sh > functions `find_online_hook_cargo` and `downloads_allowed`; scripts/test-verify-clean-checkout.sh > `case_trunk_offline_is_not_no_downloads` | The hook detection is a line-based heuristic, and where it misses it fails in the unsafe direction, back to "no (--offline)". It reads only a `command_arguments = [...]` array that sits on one line (I fed the same `sed` a multi-line array: nothing is parsed). It looks only at arguments that are files in the clone, so a hook with `command = "cargo"` and arguments such as `build` is not seen (checked the same way). It does not follow a hook script that calls another script. In the other direction it is conservative: a hook line with `cargo ` and no `--offline` on that same line is counted, so a Cargo call whose `--offline` sits on a continuation line gives "yes". For the real `Trunk.toml` it is right (the hook is `bash scripts/build-bridge-module.sh`, which has a plain `cargo build` line). The tests cover a hook that is found and a Trunk.toml with no hook, but not a hook that already passes `--offline`, or a multi-line array. | Say in the script header and the report text that hook detection covers one-line `command_arguments` and the script's own `cargo` lines, so "no (--offline)" means "none found by that reading". Add the two missing tests (a hook with `--offline` on its `cargo` line, and a multi-line array, accepting "yes" or "no" as long as the limit is stated). |
| Minor | docs/checkpoints/b7-u8-local-delivery.md > "Checks run"; docs/browser-support.md > smoke row; aidlc/.../code-generation/checkpoint-evidence.md > "The delivery check" table | The earlier reports (`e0e6ed4`, `18d6fec`) are described as superseded only in `checkpoint-evidence.md`, in the "Review 1" section ("Those two earlier reports are superseded by the run on `3656117`"). The table that lists all three runs, the committed Bolt summary ("Also `e0e6ed4` and `18d6fec`: Full run: yes") and the browser record rows that cite those two commits say nothing about it. Both earlier reports still carry "allowed: no (--offline)" for viewer-build and serve, which was wrong. A reader of the committed summary alone would take them as equally good evidence. | Add one clause to the committed summary and the evidence table: the `e0e6ed4` and `18d6fec` reports have wrong "downloads allowed" lines for the viewer build and serve; the `3656117` report is the AC6.1.5 evidence. |

### Validation Tool Results

| Tool | Result | Interpretation |
| --- | --- | --- |
| `git diff 18d6fec..3656117 -- scripts/` read in full | Changes: hook reader and `downloads_allowed`; quiet-command reading in `downloads_in_logs`; quoted removal advice; "Working tree before the run" line; separate Full-run reasons; three new test cases | Each prior finding's fix matches the description above. No change to step order, exit codes or the process-group code. |
| `git diff 3656117..HEAD -- . ':!aidlc'` | `docs/browser-support.md` and `docs/checkpoints/b7-u8-local-delivery.md` only | The candidate commit is the last code commit; later commits touch documents only. |
| `git diff main..HEAD --stat` on `scripts/check.sh`, `scripts/tool-versions.env`, `scripts/setup-tools.sh`, `Trunk.toml`, `measure/cdp.mjs` | Empty | Still unchanged. |
| `bash -n` under `/bin/bash` 3.2 and bash 5.2; `shellcheck -x -S warning` | OK; no findings | Syntax and warning-level lint are clean on both changed scripts. |
| Read the new report `3656117e27e9-20261203T155403Z.txt` | Ten steps passed, Full run: yes, Result: passed, 4 min 07 s; hook line printed at step 2; "downloads viewer-build / serve: allowed: yes (…); occurred: none"; cli-run "not observable"; "Working tree before the run: has uncommitted changes"; checksums identical; AC6.1.1 values; smoke 11 requests and 10 of 10 storage surfaces | Matches `checkpoint-evidence.md` and the committed summary: 4 min 07 s, the allowed wording, the not-observable wording, the smoke figures (11 requests, all the viewer's own files). The step times given for the candidate in the evidence table (serve 58 s, smoke 5 s) match the report's summary. |
| Probes of the `Trunk.toml` reading (`sed` on a one-line array, a multi-line array, and `command = "cargo"`) | One-line: parsed; multi-line: nothing; direct cargo: arguments are not files | Basis of N1. |
| Not run (as instructed) | Delivery check, `scripts/check.sh`, the 28 script cases | The 28 of 28 figure is yours and the developer's; the 906 tests and 97.69 % coverage are from the evidence for `e0e6ed4`. |

**Evidence checked (not findings).**

- The Firefox, Safari and unverified lists in `docs/browser-support.md` still match the earlier checkpoint documents, and nothing unverified is presented as verified. The smoke row's figures (11 requests, 10 of 10 surfaces) hold for all three reports I read. The README is unchanged since the first review (the `git diff` after the candidate shows only the two documents).
- The documents agree with the new report on the numbers (4 min 07 s, Full run: yes, 28 cases, 14 smoke tests) and on the downloads wording. The committed summary's sentence "no download was seen in any step that shows them (the command line run's Cargo output is quiet, so it is recorded as not observable)" is accurate for the new report.
- The owner's decisions on F6 (print the state, keep the README sentence) and on the 3.2 subset are recorded in the evidence under "Not changed"; neither is hidden.
- No Major finding is open, so the verdict is READY. I changed no file except this review.

### Findings

| ID | Severity | Location | Finding | Required action | Status |
|---|---|---|---|---|---|
| - | - | - | No findings | No action required | Resolved |
