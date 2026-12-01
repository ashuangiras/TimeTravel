# Checkpoint Evidence — u3-surfaces (Bolt 3)

The full evidence for the B3 checkpoint, as of plan Steps 1 to 12 (Step 13, the final check and commit, follows). Machine: Apple M1 Pro (10 logical processors, 32 GiB), macOS 26.7.3, 2026-12-01. Branch `bolt-3-u3-surfaces` from `main` at `dd1015f`; the code commits are `267ebea`, `07608b6`, `109497c`, `e74c7de`, `4bb1dd3` and `2012f7d`, and the checkpoint summary commit follows them. The short summary kept in the squash commit is `docs/checkpoints/b3-u3-surfaces.md`.

## 1. What U3 delivered

- **The tool takes no arguments.** `timetravel` refuses any argument (an ordinary one, `--help`, an empty one, one that is not valid UTF-8, or several) with exit 2, nothing on standard output and one `malformed-request` line with the rule `unexpected-argument` on standard error. It never reads standard input in that case, so a caller that holds the input open does not hang the tool. The message shows the invocation and never repeats the argument.
- **One additive contract entry:** the rule `unexpected-argument` under the existing code `malformed-request`, with no field. The contract version stays `0.1`.
- **The cross-surface proof grew:** tempo 121, a request of exactly 1,048,576 bytes, a request over the cap by one byte made of multibyte characters, and a test that names the cases the bridge cannot take.
- **Two real-process tests:** the tool ends within a bound while standard input stays open (three argument kinds), and a closed standard output gives exit 1 and one `internal-failure` (the broken pipe, on case d).
- **A third measurement program, `cli_measure`,** that times the real executable end to end and measures its peak memory under `/usr/bin/time -l`. It prints baselines and no verdict.
- **Nothing in the engine, the decoder or the bridge changed.** `scripts/check.sh` gained no step. `Cargo.lock` did not change. The viewer is untouched.

## 2. The check command

`bash scripts/check.sh` on the finished branch (head `2012f7d`): **PASSED, 3 min 00 s** (aim: about 5 min).

| Step | Name | Time | Result |
|------|------|------|--------|
| 0 | environment | 1 s | pass |
| 1 | format | 0 s | pass |
| 2 | lint | 5 s | pass |
| 2b | lint (engine, `force-wide`) | 0 s | pass |
| 3 | build and shipped-build marker checks | 15 s | pass |
| 3b | dependency confinement | 2 s | pass |
| 3c | test-data size and presence | 0 s | pass |
| 4 | tests (includes the new real-process tests, the agreement additions and the measurement-helper tests) | 36 s | pass |
| 4b | tests (engine, `force-wide`) | 49 s | pass |
| 5 | coverage | 1 min 11 s | pass: **97.39 %** lines (regions 95.16 %, functions 96.74 %); floor 80 % |
|   | total | 3 min 00 s | aim: about 5 min |

Coverage by file (scope: the engine, `EngineApi`, the shared contract and the decoder; the tool, the bridge and the measurement program are covered by their required tests, as the team said): `decode.rs` 97.81 %, `encode.rs` 95.35 %, `error.rs` 93.75 %, `fixtures.rs` 96.67 %, `messages.rs` 99.36 %, `number.rs` 93.62 %, `scan.rs` 100 %, `version.rs` 100 %, `api.rs` 92.97 %, `exact.rs` 98.12 %, `exact_wide.rs` 100 %, `generator.rs` 97.52 %, `input.rs` 100 %, `range.rs` 99.16 %, `timeline.rs` 96.69 %. The change from U2's 97.38 % is the new `unexpected_argument` constructor and nothing else in scope.

The Step 1 baseline run (before any edit) was recorded by the earlier developer in the plan's Step 1; its time is not repeated here. The earlier whole-bolt checks of Step 8 also passed.

## 3. Tests

`cargo test --workspace --locked`: **444 passed, 0 failed, 1 ignored** (the same on-purpose ignored `regenerate_matrix_files`). U2 ended at 407; **37 tests are new**. `cargo fmt --all --check` and the workspace Clippy with `-D warnings` pass (they are steps 1 and 2 of the check).

| Crate / binary | Passed |
|----------------|--------|
| `timetravel-bridge` (lib) | 9 |
| `timetravel-cli` lib (runner) | 22 |
| `timetravel-cli` `main.rs` | 0 |
| `timetravel-cli` `tests/agreement.rs` | 10 |
| `timetravel-cli` `tests/panic_text.rs` | 2 |
| `timetravel-cli` `tests/process.rs` | 6 |
| `timetravel-contract` `decoder.rs` / `fixtures_format.rs` / `nesting.rs` / `vocabulary.rs` | 18 / 3 / 11 / 13 |
| `timetravel-engine` lib / `api` / `compat` / `exact` / `fixtures` / `generator` / `no_panic` / `range` / `reference_model` / `timeline` | 5 / 40 / 16 / 20 / 9 / 42 / 23 / 18 / 28 (+1 ignored) / 24 |
| `timetravel-measure` `cli_measure` / `compat_observe` / `main` | 18 / 7 / 7 |
| `timetravel-viewer-core` (`grid`, `inspector`, `layout`, `navigation`, `ratio`, `session`, `settings_message`, `viewer`, `viewport`) | 8 / 6 / 5 / 18 / 10 / 12 / 11 / 14 / 9 |
| Doc tests (six crates) | 0 |

The new tests by area (plan estimate: about 30; the acceptance criteria and the 80 % floor are the gates):

| Area | Where | Planned | New | Names |
|------|-------|---------|-----|-------|
| Argument gate through the runner | `crates/timetravel-cli/src/runner.rs` | ~8 | 8 | `runner_an_ordinary_argument_is_refused_without_reading_the_input`, `runner_help_is_an_argument_like_any_other`, `runner_an_empty_argument_is_still_an_argument`, `runner_an_argument_that_is_not_valid_utf_8_is_refused_without_a_panic`, `runner_several_arguments_give_the_same_one_refusal`, `runner_the_refusal_is_one_constant_line_that_never_echoes_an_argument`, `runner_no_arguments_runs_the_tool_as_before`, `runner_a_refusal_with_a_failing_stderr_writer_exits_1_and_writes_nothing_else` |
| Real-process | `crates/timetravel-cli/tests/process.rs` | ~4 | 6 | see section 4 |
| Cross-surface agreement | `crates/timetravel-cli/tests/agreement.rs` | ~5 | 4 (and the Node check now counts the new cases) | see section 5 |
| Contract | `crates/timetravel-contract/tests/vocabulary.rs` | ~3 | 1 new, 1 extended | `vocabulary_unexpected_argument_shows_the_invocation_and_names_no_argument`; `vocabulary_every_documented_rule_can_be_produced_and_no_other_exists` now lists the new constructor and parses the new table row |
| Measurement helpers | `crates/timetravel-measure/src/cli_measure.rs` | ~10 | 18 | stderr line classification (a success and case g), the label parsed exactly once, a missing, repeated or non-numeric label refused, the byte-unit range check, the tally across chunk boundaries and small reads, a right success and a right refusal passing and giving their byte counts, a wrong run refused, the `limit-exceeded`/`positions` check, case g's memory pass needing exit 2 and one error line, the run counts being constants, the case list having every measured letter, the first pass being case g, nearest-rank percentiles, the report having no verdict and both versions, and the command line picking one case or all |
| **Total** | | ~30 | **37** | 407 → 444 |

The red-first order shows in the history: `267ebea` (argument tests against a stub), `07608b6` (real-process tests; the two argument tests fail there on purpose), `109497c` (cross-surface additions, which pass at once because the library and the bridge already agree), then `e74c7de` (contract entry, vocabulary row first), `4bb1dd3` (the gate and `main`) and `2012f7d` (the measurement program).

## 4. The held-open standard input tests and the broken pipe

All in `crates/timetravel-cli/tests/process.rs`; the program is `env!("CARGO_BIN_EXE_timetravel")`. The wait for a child polls `try_wait` for at most 10 seconds, then kills and reaps the child and fails, so a failing test cannot hang `bash scripts/check.sh` or leave a process behind. The six tests together take 0.9 s (1.7 s when run one at a time; the longest is the broken pipe, about 1.5 s alone).

| Test | What it proves |
|------|----------------|
| `process_help_ends_at_once_with_the_refusal_while_standard_input_is_open` | `timetravel --help` with standard input open and silent ends well inside the bound (about 0.5 s including the process spawn) with exit 2, empty standard output and one `unexpected-argument` line; the pipe is closed only afterwards. The tool never waited for input |
| `process_an_ordinary_argument_ends_at_once_while_standard_input_is_open` | The same for an ordinary argument |
| `process_an_argument_that_is_not_valid_utf_8_ends_at_once_with_the_refusal` | The same for an argument built from bytes that are not UTF-8: no panic, no lossy text in the message |
| `process_a_closed_standard_output_is_one_internal_failure_with_exit_1` | The broken pipe on case d (10,000 bars of 4/4, generated in the test from the parameters of `measure/case-d-ruler-10000-bars-4-4.json`): the test first asserts through the library that the whole encoded result is larger than 1 MiB, reads exactly one byte, drops the handle, and the tool exits 1 with exactly one `internal-failure` line on standard error (the partial-stdout exception of C2) |
| `process_the_bounded_wait_kills_and_reaps_a_child_that_never_ends` | The helper itself: a long-lived harmless child is killed and reaped when the bound passes |
| `process_the_bounded_wait_returns_the_status_of_a_child_that_ends` | The helper returns the real status of a child that ends in time (an extra test, see deviations) |

## 5. The cross-surface agreement

`cargo test -p timetravel-cli --test agreement --locked`: 10 passed in 0.8 s. The set that runs on every surface is now 27 cases: the 4 grid fixtures, the 19 raw-input cases, the generated oversized request, and the three cases added in U3. Each runs through the library (typed call and byte decoder), the real program (`target/debug/timetravel`, a fresh process) and the compiled bridge in Node. The comparison point is the library; every surface must give byte-identical text.

| Case | Result on all three surfaces |
|------|------------------------------|
| Tempo 121 (S10): the one-bar request with its tempo changed to 121 | A grid result (U1 refused it as `not-yet-supported`); also anchored to an independently worked value |
| Exactly 1,048,576 bytes (S7): a valid request padded with spaces | A success on every surface |
| 1,048,577 bytes made of multibyte characters, under the cap in characters (S9) | `limit-exceeded` with limit name `request-bytes` on every surface: the bridge measures bytes, not characters |
| Invalid UTF-8 (`raw/invalid-utf-8`), **inapplicable to the bridge** | A text string cannot hold the bytes, so the bridge takes no such input. The named test asserts the inapplicable set is exactly `["raw/invalid-utf-8"]`, that Node was not asked for it, and that the library and the real tool agree on `malformed-request` / `not-utf-8`; every other case reached Node |

`agreement_the_compiled_bridge_really_ran_in_node` now counts the text cases (every case but the invalid UTF-8 one, so 26 of 27), and requires the three U3 generated cases among Node's answers. Existing cases and assertions are unchanged.

## 6. The argument refusal shown by real runs

`target/release/timetravel` run with each argument and standard input from `/dev/null` (the process tests above cover standard input held open):

| Argument | Exit | Standard output | Standard error |
|----------|------|-----------------|----------------|
| `--help` | 2 | 0 bytes | `{"kind":"error","version":"0.1","code":"malformed-request","rule":"unexpected-argument","message":"The tool takes no arguments. Send the request on standard input: timetravel < request.json"}` |
| `request.json` | 2 | 0 bytes | the same line |
| `--` | 2 | 0 bytes | the same line |
| an empty argument | 2 | 0 bytes | the same line |

The line is identical for every argument, which is the proof that the message never repeats one.

## 7. Verification of `/usr/bin/time -l` before any figure

Required by the NFR Design note and done before the measurement was recorded, directly (apart from the program's own refusal check):

- Case g: `/usr/bin/time -l target/release/timetravel < measure/case-g-refused-for-size-division-6.json` printed the tool's one `limit-exceeded` / `positions` line, then the report with `10960896  maximum resident set size`, and the shell's status for the command was **2**: the wrapper passes the tool's exit status through (a wrapper that returned 0 would have shown 0).
- Typical request: `2129920  maximum resident set size` and exit 0. 2,129,920 is 2.0 MiB, the unit is **bytes** (kilobytes would read about 2,080), and it lies between 1 MiB and 1 GiB.
- The program makes both checks itself on every run: its first memory pass is case g and it refuses to continue unless the status is 2; the typical request's figure must lie between 1 MiB and 1 GiB.

## 8. The CLI measurement (a baseline; no target, no verdict)

Method: `cargo build --release -p timetravel-cli`, then `cargo run --release -p timetravel-measure --bin cli_measure` (no arguments: cases a, c, e, f, g), run once on a quiet machine on 2026-12-01 after `bash scripts/check.sh` had finished. Apple M1 Pro, macOS 26.7.3, rustc 1.93.1 release builds. One fresh `timetravel` process per run, request on standard input, both output streams drained; the clock covers the spawn, the run, both streams to end of file and the exit status, so **process start-up is in every figure**. Warm-up 20 and 200 measured runs for a, 3 and 30 for c, e and f, 10 and 100 for g (constants of the program, not the counts of `cases.txt`). Nearest-rank p50 and p95. Memory: peak resident set size of the tool in a separate single run under `/usr/bin/time -l`. Every run, warm-ups included, was checked (exit code, the right stream, one line starting with `{`, byte count equal to the first run's; case g: `limit-exceeded` on `positions`) and none was refused.

| Case | Response (stream) | CLI p50 / p95 (runs) | Peak memory | U2 native p50 / p95 (in process) | U2 Chrome bridge p50 / p95 |
|------|-------------------|----------------------|-------------|----------------------------------|----------------------------|
| a typical (two bars) | 25,306 B (stdout) | 5.151 / 13.074 ms (200) | 2,097,152 B (2.0 MiB) | 0.098 / 0.101 ms | 0.225 / 0.250 ms |
| c 200,000 positions, 1 bar, 192 kHz | 54,458,096 B (stdout) | 241.447 / 257.567 ms (30) | 267,403,264 B (255.0 MiB) | 222.8 / 225.6 ms | 573.5 / 579.4 ms |
| e largest ruler, 10,000 bars of 32/4 | 55,403,599 B (stdout) | 217.585 / 225.833 ms (30) | 294,469,632 B (280.8 MiB) | 181.8 / 183.7 ms | 383.2 / 389.3 ms |
| f 10,000 bars, division 5 (200,000 positions) | 59,819,085 B (stdout) | 233.665 / 240.006 ms (30) | 284,966,912 B (271.8 MiB) | 200.3 / 204.8 ms | 484.6 / 493.6 ms |
| g refused for size, division 6 | 253 B (stderr) | 8.747 / 17.919 ms (100) | 10,993,664 B (10.5 MiB) | 2.77 / 2.92 ms | 7.29 / 7.47 ms |

The response sizes are one byte more than the U2 figures because the tool's line ends with a newline, which the in-process text does not have. The U2 columns are copied from the U2 evidence (section 6 there) for context; they time the text path inside one process or the bridge in a browser, not a fresh process.

Reading the figures:

- **The 50 ms target is scoped to the library and the bridge** (the owner's decision at U1 and NFR3). The command line tool has **no target and no verdict**; `cli_measure` prints none. For orientation only: the typical request through the real tool is 13.1 ms at p95, under 50 ms, but that is not a verdict.
- **Process start-up is about 5 ms** (case a: 5.151 ms p50 against 0.098 ms in process), which is why the small cases look slow beside the library figures. Its p95 (13.1 ms and 17.9 ms for g) is two to three times its p50: a fresh process per run is exposed to scheduler jitter; the heavy cases, which are dominated by work, show p95 about 6 to 7 % above p50.
- **Compared with the U2 provisional heavy-case targets (context only, not applicable to the tool):** native p95 at most 500 ms for c, e and f: the tool's 257.6, 225.8 and 240.0 ms are inside that figure. For g the provisional in-process figure is 10 ms and the tool's p95 is 17.9 ms (p50 8.7 ms), above it, but the tool's figure includes the process start-up the in-process figure does not. Not unsafe; recorded as a baseline.
- **Memory.** The tool holds the whole result in memory before it writes (the NFR3.6 design: no partial output on failure), so the peak is about 270 to 295 MiB for the 54 to 60 MB responses, the same order as the U2 native single-request figures (251 to 281 MiB). Below the provisional 400 MiB figure that U2 kept as a measurement.
- **Nothing looked unsafe.** The one observation worth the owner's eye is the one already decided in U2: the 54 to 60 MB responses and 255 to 295 MiB peak of a request at the limits. The proposed fix is the one already agreed (the viewer asks for bounded windows, B5); no change to the tool is proposed, and streaming the write would give up the "no partial output on failure" rule of C2.

## 9. The contract change

| Item | Value |
|------|-------|
| Addition | The rule `unexpected-argument` under the code `malformed-request`, no field, no limit; constructor `ContractError::unexpected_argument()` in `crates/timetravel-contract/src/messages.rs` |
| Message | "The tool takes no arguments. Send the request on standard input: timetravel < request.json" |
| Contract summary | A vocabulary row `\| \| unexpected-argument \| The tool was started with an argument \|`; a versioning sentence (a new rule name under an existing code is an additive vocabulary entry; a caller that meets an unknown rule under a known code treats it as that code; `unexpected-argument` is returned only by the tool, before any request exists); an Arguments row in C2 |
| Version | Stays `0.1` (the owner confirmed this when the plan was approved) |
| Who returns it | Only the tool. The library, the engine and the bridge never produce it |

## 10. Files changed

From `dd1015f` to `2012f7d`, 14 files, 1,984 insertions and 78 deletions:

| File | Change |
|------|--------|
| `crates/timetravel-cli/src/runner.rs` | `run_with_args` (the gate) and 8 tests |
| `crates/timetravel-cli/src/lib.rs` | exports `run_with_args` |
| `crates/timetravel-cli/src/main.rs` | passes `std::env::args_os().skip(1)` |
| `crates/timetravel-cli/tests/process.rs` | new: the real-process tests (6) |
| `crates/timetravel-cli/tests/agreement.rs` | tempo 121, exact cap, multibyte over cap, the inapplicable-cases test (4 new tests; the Node check counts the new cases) |
| `crates/timetravel-contract/src/messages.rs` | `ContractError::unexpected_argument()` |
| `crates/timetravel-contract/tests/vocabulary.rs` | the new constructor in the vocabulary test and a message test |
| `crates/timetravel-measure/src/cli_measure.rs` | new: the end-to-end measurement and its 18 tests |
| `crates/timetravel-measure/src/shared.rs` | new: the case-list reader and nearest-rank percentile moved from `main.rs` (`pub(crate)`), included by both programs with `#[path]` |
| `crates/timetravel-measure/src/main.rs`, `Cargo.toml` | uses `shared.rs`; the third binary |
| `measure/README.md` | the `cli_measure` command and method (section 1b) |
| `README.md` | the "no arguments" sentence and the refusal message; the CLI baselines (Step 12) |
| `docs/checkpoints/b3-u3-surfaces.md` | new: the short summary (Step 12) |
| contract summary (AI-DLC record) | the vocabulary row, the versioning sentence, the C2 Arguments row |

`AGENTS.md`, `.vscode/settings.json` and `.gitignore` are unchanged. `Cargo.lock` is unchanged. `scripts/check.sh` is unchanged.

## 11. Deviations from the plan and the design

1. **Stderr head size in `cli_measure`.** The program keeps a short head of each run's standard error only to decode case g's one error line: 4 KiB, with a 256 KiB bound for the memory pass's `time` report. The design named the tally and the check; the head sizes are the developer's choice.
2. **The memory passes run before the timing runs, and cases g and a always run.** Even with `--case <letter>`, the first pass is case g (it proves the exit status pass-through) and case a follows (it proves the byte unit); the chosen case's pass comes after. The design said "first for case g"; this makes it hold for a single-case run too.
3. **Warm-ups are checked too.** Every run, warm-ups included, goes through the per-run check, so a wrong run cannot hide among the discarded ones. The design checked the measured runs and the first one's byte count.
4. **The program carries its own case descriptions** (the `Case:` row) instead of reading them from `cases.txt`, because it reads only the letter and the request file; the run counts of `cases.txt` are ignored on purpose (review note).
5. **A `Status:` row** reading "baseline (NFR3.3): no target and no verdict for the command line tool" replaces the verdict rows of the U2 layout.
6. **The tool's path is fixed to `<repo>/target/release/timetravel`.** The program takes no path argument and no environment override, so it measures the one executable `cargo build --release -p timetravel-cli` makes.
7. **More tests than planned:** 18 in `cli_measure` instead of about 10, and one extra process test (the bounded wait returning the status of a child that ends), 6 instead of 4 (the plan's estimate was about 4; the test of the helper's success path was added to the kill-and-reap one).
8. **The echo check uses distinctive arguments rather than `request.json`.** The message itself contains `timetravel < request.json`, so a test that passes `request.json` as the argument cannot tell an echoed argument from the constant message. The runner tests assert that the message contains none of a distinctive argument's text (and the real runs in section 6 show the same line for every argument); `request.json` is still used as the ordinary-argument case for the refusal itself.
9. **The Step 1 baseline time is not repeated in this file** (recorded in the plan step by the earlier developer).

The files the plan's design names for the decisions were not changed: the layout (`tests/process.rs` beside `agreement.rs`; `shared.rs` for the two moved helpers) is as planned.

## 12. Unverified, carried forward

U3 changes no viewer code, so the browser items are exactly as at B2 and stay **unverified**: Safari (cannot be driven without `safaridriver --enable`, which needs an administrator's password); VoiceOver (AX-31); the three outstanding Firefox checks (AX-15 focus outline, AX-27/28 contrast, AX-29 1024 px width); a real WebAssembly trap in a browser engine other than Node's; Chrome and Firefox in normal (non-headless) windows. Also not measured: the viewer's own result conversion and the viewer with results of the size at the limits (its bounded requests belong to B5). The compiled bridge was exercised in **Node** only, for the agreement additions.

## 13. For the owner to confirm at the checkpoint

1. **The message wording:** "The tool takes no arguments. Send the request on standard input: timetravel < request.json". It shows the invocation and never echoes an argument. Confirm or change.
2. **The contract version stays `0.1`** with the unknown-rule sentence in the versioning paragraph (a new rule under a known code is additive; a caller treats an unknown rule as its code).
3. **The test file split:** the real-process tests in `crates/timetravel-cli/tests/process.rs`, the cross-surface comparison in `agreement.rs`.
4. **The helper sharing:** `cli_measure` and the timing program share the case-list reader and the nearest-rank percentile through `crates/timetravel-measure/src/shared.rs`; the timing program's behaviour, report and tests are unchanged.
5. **The CLI baselines** of section 8, as baselines with no target (the typical request 13.1 ms p95 through a fresh process; the heavy cases 226 to 258 ms p95; peak memory 255 to 281 MiB for the large results). Say whether the tool should keep no target, or whether a provisional figure should be set for it as for the library and the bridge.
6. **The deviations** of section 11, in particular 2 and 3 (the memory passes order and the checked warm-ups).
