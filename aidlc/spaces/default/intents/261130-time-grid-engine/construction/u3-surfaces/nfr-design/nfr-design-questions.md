# NFR Design Questions — u3-surfaces

Reference: this unit's NFR Requirements (`../nfr-requirements/`), the Functional Design (`../functional-design/rules.md`, `functional-spec.md`), the contract (`../../../inception/contract-design/contract-summary.md`) and U1's and U2's NFR Design (`../../u1-walking-skeleton/nfr-design/`, `../../u2-engine-and-contract/nfr-design/`).

Settled already, so not asked again: the argument check is a new entry `run_with_args` beside the unchanged `run`, reading arguments as operating-system strings and refusing before any read (BR1.1); the panic catch, the silent hook and the I/O-failure exit codes stay in the runner as U1 built them; the bridge stays its own WebAssembly module, text-only, with no change; no new dependency; the real-process argument test keeps standard input open and waits at most 10 seconds, then kills and reaps the process and fails; the tool is measured with the release build, a fresh process per run, concurrent 64 KiB drains, nearest-rank percentiles and no verdict (NFR3.3, NFR3.4); the measurement is not part of `scripts/check.sh`; every surface comparison stays in the existing agreement test.

Three small design choices are left. Each changes where code goes or how a check is written, not what the tool does.

## Q1. [Architect] Where does the command line measurement program live?

Context: U2 put the in-process timing program in the crate `timetravel-measure` (`src/main.rs`, with the case list in `measure/cases.txt`) and a second program, `compat_observe`, beside it in the same crate, with `default-run` keeping `cargo run -p timetravel-measure` pointing at the timing program. The new measurement starts a separate process per run and drains its output; it shares the case list and the percentile helper but nothing of the timing loop.

- A. A third program in the same crate (`src/cli_measure.rs`, declared as a second `[[bin]]` like `compat_observe`), reusing the case list. The existing timing program is untouched, so U2's evidence and its tests stay valid, and a run of the new program cannot change the old one's output. Recommended
- B. A new mode of the existing timing program (`timetravel-measure cli`). One program to remember, but the old program's argument handling and report layout change, and U2's tests of them are touched
- C. A separate crate. Cleaner isolation, but a new package for about 200 lines, and the case list and the percentile helper would have to be shared or copied
- X. Other (please specify)

[Answer]: A. Add `cli_measure` as a separate binary in `timetravel-measure`. Reuse the case list and percentile helper. Preserve the existing default command and timing report. (2026-12-01T15:43:47Z, **Mode:** chat)

## Q2. [Quality] How is the tool's peak memory read when the tool's own error line is on the same stream as the measuring command's report?

Context: U2 read peak memory from outside, with `/usr/bin/time -l`, which prints its report on standard error after the program ends. NFR3.4 fixes that read for the tool too, in a separate single-run pass per case, wrapped around `timetravel` itself. For cases typical, c, e and f the tool's standard error is empty, so the report is all there is. For case g (refused for size) the tool's one error line is on standard error as well, followed by the report.

- A. The memory pass runs `/usr/bin/time -l target/release/timetravel`, takes standard error as text, splits it at the first newline (the tool's one line, if any) and parses the "maximum resident set size" line from the rest. The pass also checks that what came before the report is exactly what the timing runs expect (empty, or one error line), so a wrong run is not read as a memory figure. Recommended
- B. Run the pass with `/usr/bin/time -l -o <file>`, which writes the report to a file, so the streams never mix. The harness then reads and deletes a scratch file inside the project folder; one more file to manage and clean up, and a failed run could leave it behind
- C. Skip case g in the memory pass: the refused request builds nothing, so its memory is not interesting. Simplest, but the figure for it would be missing from the report layout
- X. Other (please specify)

[Answer]: X. Keep `/usr/bin/time -l` and parse its report by the `maximum resident set size` label. Verify the process exit code and the CLI's stderr separately. Success cases must emit no CLI error, and case g must emit exactly one structured `limit-exceeded` error. A first-newline split would discard a report line on successful runs. (2026-12-01T15:43:47Z, **Mode:** chat)

## Q3. [Quality] How large is the request in the real-process broken-pipe test?

Context: NFR10.9 adds one real-process test: the tool's standard output goes to a consumer that reads one byte and closes it, and the tool must exit 1 with one `internal-failure` line. The pipe between the two holds some tens of kilobytes, so the result must be bigger than that or the write succeeds before the consumer closes and the test proves nothing. U2's heavy cases are 54 to 60 MB (cases c, e and f); case d, a ruler of 10,000 bars of 4/4 (40,000 positions at the 270 to 300 bytes each that U2 found), is estimated at about 11 to 12 MB, to be measured in Code Generation.

- A. Use a request whose result is about ten megabytes (the ruler of 10,000 bars of 4/4, as case d), and assert in the test that the whole result would be larger than 1 MiB, so a future change that shrinks it fails loudly instead of letting the test pass for nothing. Fast, and the tool holds a few tens of megabytes at its peak. Recommended
- B. Use the biggest result (case f, about 54 MB). Surest to exceed any pipe size, but the test takes longer and the tool and the test hold a few hundred megabytes between them in the pre-merge command
- C. Make the pipe small instead of the result large (set a small pipe size on the consumer side). Needs an operating-system call that the standard library does not offer, so it would add a dependency or `unsafe` code, which U3 does not allow
- X. Other (please specify)

[Answer]: A. Use case d, the 10,000-bar 4/4 ruler with no subdivisions (U2 measured its response at about 8.4 MB). Assert that the complete result exceeds 1 MiB, then have the consumer read one byte and close the pipe. Verify exit code 1 and exactly one structured `internal-failure` error on stderr. (2026-12-01T15:43:47Z, **Mode:** chat)
