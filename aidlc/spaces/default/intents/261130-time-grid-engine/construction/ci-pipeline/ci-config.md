# CI Pipeline Configuration — TimeTravel

The pipeline for TimeTravel is **local**: a short, documented set of commands run on the owner's Mac before a merge and again on the exact squash commit after it. There is no hosted CI, no workflow file, no artifact repository, no deployment and no secret (owner decisions Q1 A and Q4 A, 2026-12-04). This file is the pipeline's configuration, the equivalent of a workflow file for a hosted tool; `quality-gates.md` defines each gate.

## Sources

- **Q1 to Q4 and the confirmation:** `ci-pipeline-questions.md` (the owner's answers: Q1 A, Q2 A, Q3 B, Q4 A; "Looks correct" with the clarification on exact squash commits).
- **Build and Test:** `../build-and-test/build-and-test-summary.md` (150 targets: 139 Met, 2 Not Met, 8 Unverified, 1 N/A), `../build-and-test/test-results.md`, `../build-and-test/build-instructions.md` and `../build-and-test/cross-unit-traceability.md`.
- **Code Generation:** each unit's `code-generation/code-summary.md` and `unit-test-instructions.md` (U1 to U8).
- **Infrastructure Design:** each unit's `infrastructure-design/cicd-pipeline.md` (a local pipeline; hosted CI optional).
- **Team and project rules:** `aidlc/spaces/default/memory/team.md` (short-lived branches, squash merge, local checks before each merge) and `project.md` (nothing paid or closed-source in the required toolchain; performance targets are measured, not gates; the delivery run must be a full pass).
- **Closeout rule:** this closeout reuses the accepted Build and Test evidence. No test, benchmark or delivery check was rerun to write it.

## Pipeline at a glance

| Stage | When it runs | Command | Time limit used | Detail |
|-------|--------------|---------|-----------------|--------|
| 0. Tool setup | once per machine, and after a pinned version changes | `bash scripts/setup-tools.sh` | needs the network once | installs the pinned toolchain and the three Cargo tools of `scripts/tool-versions.env`; `check.sh` step 0 names anything missing |
| 1. Pre-merge check | before every merge, on the branch | `bash scripts/check.sh` | 1,800 s | format, clippy `-D warnings`, builds, all tests, cross-surface matrix, 80 % engine coverage, shipped-build marker checks |
| 2. Recorded-mode check | before the merge, when the change can affect recorded mode | `caffeinate -d -i bash scripts/check-recorded.sh` | 1,800 s | recorded build, its tests, marker proof, test variants and 13 Chrome checks |
| 3. Viewer Chrome checks | before the merge, when viewer behaviour changes | `caffeinate -d -i node measure/browser-checks.mjs --max-minutes 20` | 1,500 s | the shipped viewer in headless Chrome (96 checks today) |
| 4. Merge | after the owner approves | squash-merge the branch into `main` | | one commit named by the Bolt or change |
| 5. Post-merge check | on the exact squash commit, before the branch is deleted | `bash scripts/check.sh`; `check-recorded.sh` when stage 2 applied | as above | the same commands, on the commit that is now `main` |
| 6. Delivery check | on the exact squash commit, every merge, before the branch is deleted | `caffeinate -d -i scripts/verify-clean-checkout.sh <squash commit>` | 2,400 s | a fresh clone of that commit: set up, build, run, serve, browser smoke; **`Full run: yes` is required** |
| 7. Delete the branch | only after stages 5 and 6 pass | `git branch -D <branch>` | | |

The registered verification command is **`bash scripts/check.sh`, and it stays unchanged** (owner, 2026-12-04); this pipeline calls it and edits nothing in it.

## Merge procedure (Q2 A)

1. Start from the approved `main` and create one short-lived branch for the Bolt or change.
2. Write the failing test before the behaviour for the engine and contract; viewer tests and checks follow each interaction as it is built (team practice).
3. Run stages 1 to 3 on the branch as they apply and write the checkpoint evidence (the full record in the AI-DLC unit record, a short summary in `docs/checkpoints/`).
4. The owner reviews the checkpoint. **Nothing merges and no later Bolt starts without that approval.**
5. Squash-merge the branch into `main` as one commit.
6. Run stage 5 and stage 6 on that exact squash commit, not on the branch tip. If any of them fails, `main` is **not accepted**: the owner decides whether to repair forward or revert; the branch is kept until then.
7. Delete the branch only when stage 5 passes and stage 6 prints `Full run: yes` and `Result: passed`.
8. Commit the post-merge results and the learnings as a documents-only commit.

A hosted remote and pull requests are optional later additions (team practice); when a remote is added, the same stages run in a hosted job or before the pull request is merged. That is a new, small piece of work and is not part of this pipeline today.

## What each command covers, and what it does not

| Command | Covers | Does not cover |
|---------|--------|----------------|
| `check.sh` | format, lint, build for native and WebAssembly, every Rust test, the library/CLI/bridge agreement and the 821-request matrix, the Node WebAssembly guard, 80 % line coverage of the engine, EngineApi, contract and decoder, the shipped-build marker checks | the `recorded` feature (it is not compiled), any browser, performance |
| `check-recorded.sh` | the `recorded` feature's tests, lint and coverage report, the recorded build and test variants, the marker proof, 13 Chrome checks in headless Chrome | the shipped viewer's own Chrome checks, performance |
| `browser-checks.mjs` | the shipped viewer in headless Chrome: keyboard, pointer, inspector, accessibility structure, failure paths (96 checks) | other browsers, screen readers, normal windows |
| `verify-clean-checkout.sh` | that the exact commit builds, runs and serves from a clean clone with the pinned tools | tests, performance |
| Not run by the pipeline | frame-rate and latency measurements, the 164-frame walkthrough, Safari, Firefox, VoiceOver, normal windows | |

## Environment and limits

- **Platform:** Apple-silicon macOS is the only verified platform; anything else is unverified.
- **Prerequisites:** the pinned tools of `scripts/tool-versions.env`; Node 22 or later; Google Chrome for the browser stages (Chrome missing means "not run", which is a failure of the gate, never a pass).
- **Every command has a time limit,** and a browser run uses `caffeinate -d -i` because the display sleeps after 10 minutes of inactivity and stalls frame waits.
- **Scripts never feed an unbounded list through a here-document or here-string** of 512 bytes or more (it hangs on this machine); loop over a variable or read a file.
- **No secret, token or credential** is used by any stage; the only network use is `setup-tools.sh` and Trunk's pre-build hook.

## Evidence the pipeline leaves

- The command output and the report files under `target/` (`target/check-recorded/report-<commit>-<time>.txt`, `target/verify-clean-checkout/<commit>-<time>.txt`); `target/` and `dist/` stay git-ignored (no artifact repository, Q4 A).
- The Bolt's unit record (`checkpoint-evidence.md`) and the `docs/checkpoints/` summary, committed with the squash commit, and the post-merge results committed afterwards.
- `docs/browser-support.md`, which records which browsers and versions were actually run and keeps every other browser marked unverified.

## CI obligation of the Testing Contracts

Each unit's Testing Contract carried the line "Run the selected tests in CI before merge". Build and Test recorded it as `TC-CI` with Owning Stage `ci-pipeline`. It is **satisfied by the local pre-merge process above**: the selected tests run in stages 1 to 3 before the merge and again on the exact squash commit in stages 5 and 6, before the branch is deleted. No hosted CI exists and none is claimed.

## Accepted limitations carried with the pipeline

These stay visible in the record and are not hidden by any gate:

- **Two measured aims are missed and accepted:** the five-minute `check.sh` aim (7 min 45 s on the final Build and Test run; 6 min 24 s to 8 min 33 s over recent runs) and frame-rate workload 3 (reads "missed" at a rounded 60.0 FPS in about half the runs on both the pre-B8 and the current build; cause not found). Performance targets remain measurements.
- **Eight checks stay unverified:** Safari, Firefox after B2 (AX-15, AX-27/28, AX-29, module-worker support, pointer and wheel), screen readers including VoiceOver, normal non-headless windows, a real WebAssembly trap outside headless Chrome and Node, the 164-frame manual walkthrough, and any platform other than Apple-silicon macOS. All browser evidence is headless Chrome 158.
- **Step 4c's duration** (`check.sh`, expectation 90 s or less) is not captured for the final Build and Test run; earlier runs on the same code printed 1 min 00 s to 1 min 05 s.
- **The delivery check** can download through Trunk's pre-build hook even with `--offline` (recorded apart as downloads allowed and occurred); it verifies a fresh clone of the commit, not the uncommitted files of the source checkout.
