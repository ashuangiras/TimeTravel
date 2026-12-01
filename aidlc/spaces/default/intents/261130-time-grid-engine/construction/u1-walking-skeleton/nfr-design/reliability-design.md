# Reliability Design — u1-walking-skeleton

How U1 stays correct and how it fails. There are no hosted components, so there is no availability, failover, replication or backup design. The design covers exactness, agreement across the three surfaces and failure handling at the two boundaries (the command line and the browser), as the owner decided.

## Sources

- **NR** `../nfr-requirements/reliability-requirements.md` and `observability-requirements.md`.
- **NDQ** `nfr-design-questions.md`: Q1 (failure handling, A), Q2 (failure tests, A), Q4 (coverage scope, X) and the confirmation notes.
- **CS** `../../../inception/contract-design/contract-summary.md`: error codes, exit codes 0, 1 and 2, the stream rules and the U1 compatibility rule.
- **FD** `../functional-design/rules.md` and `functional-spec.md`: BR6.1 (error wording, message first and code second), the keep-the-last-grid rule and the stale-request rule.
- **ADR** `../../../inception/domain-design/decisions.md`: ADR-002 and ADR-003.

## Correctness and agreement

| ID | Design | Source |
|----|--------|--------|
| NFR1.1 | Exact values are fractions of checked 128-bit integers. Every operation that can overflow returns an error value instead of wrapping or panicking, and `EngineApi` maps it as the contract says (`unrepresentable-value` for a required result beyond `2^127 − 1`). Results are reduced to lowest terms. The bound is tested directly at the exact-value layer because no legal U1 request reaches it. | NR NFR1.1 |
| NFR1.2 | No floating-point type appears in the engine, contract or bridge messages. The only floats are the viewer's pixel coordinates and displayed decimals, which come from exact values by one conversion at the edge. | NR NFR1.2 |
| NFR1.3 | The viewer subtracts the viewport origin as an exact value before it converts to pixels, and the inspector shows the engine's exact frame, position and time. | NR NFR1.3, FD |
| NFR2.1 | One code path serves all surfaces: both adapters call the same `EngineApi` entry point through the same shared decoder. The agreement check feeds the one-bar request to the library, the command line runner and the bridge's text entry and compares the result text byte for byte, and feeds the same bad inputs and compares the error text. | NR NFR2.1, ADR-003 |
| NFR10.1 | The generator builds positions in one fixed order (by exact position, with divisions listed ascending), with no hash-order dependence, so identical requests give identical results. | NR NFR10.1 |
| NFR10.11 | U1's success fixtures and both limit regressions are stored as files and run in U2 as explicit test dependencies. | NR NFR10.11 |

## Failure handling

| ID | Design | Source |
|----|--------|--------|
| NFR10.2 | Every failure is one structured error with a stable code and a plain message. The engine, contract and decoder return errors as values and never panic. | NR NFR10.2, CS |
| NFR10.3 | The **CLI runner** is a library function that takes its reader, its standard-output and standard-error writers and the engine call as parameters. **The runner owns the catch**: it runs the engine call inside a panic catch, replaces the default panic hook with a silent one for the duration of the call and restores it afterwards, and maps a caught panic and any read or write failure to one `internal-failure` error (rule `engine-failure`) on the standard-error writer with return code 1. The shipped `main` is a few lines: build the real streams, call the runner, exit with the code it returns. Because the engine call is a parameter, a test can inject a panicking call through the runner without any switch in the shipped tool. | NR NFR10.3, NDQ Q1, Q2 |
| NFR10.4 | The runner builds the whole result text before writing. On success it writes one newline-terminated result to standard output and returns 0; on a request failure it writes one error to standard error and returns 2; on an internal failure it returns 1 as above. A read failure follows BR5.2 (`internal-failure`, rule `engine-failure`, exit 1). U3 completes the full error and exit-code behaviour, including a test of the partial-write exception below. | NR NFR10.4, CS, FD BR5.2 |
| NFR10.5 | No file, cache or setting is read; the first run needs nothing. | NR NFR10.5 |
| NFR10.12 | The bridge is built as **its own WebAssembly module, separate from the viewer's module**, and the viewer calls it through the loader glue the build tool generates, using an import that turns a thrown JavaScript error into a value (a `catch` import). A Rust panic inside the bridge's module becomes a trap that throws in the viewer, where one guard in `GridSession`'s bridge call converts a failed start (rule `wasm-start-failure`) or a trapped call (rule `engine-failure`) into the shared `internal-failure` error. The guard shows it in the status line message first and code second, writes the detail to the browser console, keeps the previous grid and selection, and **latches** the bridge as failed so later submissions show the same error until the page is reloaded. A trap inside the viewer's own module cannot be caught and is outside this design. | NR NFR10.12, NDQ Q1 |
| NFR10.13 | A failed, trapped or stale request leaves the displayed grid and selection intact; only the newest numbered submission may change them. | NR NFR10.13, FD |

### The I/O exception

Building the result first means standard output stays empty on every failure except one: if writing to standard output fails **after part of the result has been written** (for example the reader of the pipe closes early), that output cannot be taken back. In that case the runner returns exit code 1 and writes one `internal-failure` error to standard error if standard error is still writable; if it is not, it only returns exit code 1. This is the single stated exception to "standard output is empty on failure". It is recorded in the NFR requirements (NFR10.3), the functional design (BR5.2) and the contract's command line failure row, and U3 tests it.

### Failure paths, as the runner tests exercise them

| Injected through the runner's parameters | Expected result |
|------------------------------------------|-----------------|
| A reader that fails part-way | One `internal-failure` error (rule `engine-failure`) on standard error, exit 1, empty standard output (BR5.2) |
| An engine call that panics | The same, with exactly one line written to the injected standard-error writer |
| A standard-output writer that fails before any byte is written | The same |
| A standard-output writer that fails after a partial write | Exit 1; the error on standard error if writable; the partial output stays (the exception above) |
| A standard-error writer that fails while reporting | Exit 1, nothing else (an assumption, see below) |
| Oversized, truncated, malformed and non-UTF-8 input | The matching request error, exit 2, empty standard output |

The runner's tests prove the error content and the single line. That the **default panic text is not printed** cannot be seen through injected writers, because the default hook writes to the process's real standard error. It is checked by a test-only helper program, built only for the test target and not part of the shipped tool, that calls the runner with a panicking engine call and checks that its real standard error holds only the one structured error. The shipped command line tool has no flag, environment variable or build option to force a failure.

## Quality gates

| ID | Design | Source |
|----|--------|--------|
| NFR8.4 | Test-first for the engine and the contract: the exact-value, range-boundary and cross-surface tests exist before the behaviour. The viewer's tests are added as each interaction is built. | NR NFR8.4 |
| NFR8.5 | The approved acceptance checks (the one-bar cross-surface case; the two-bar viewer with frames 4,000 and 4,800 selectable by click and by keyboard) are listed in the checkpoint report as separate pass or fail lines, independent of the coverage percentage. | NR NFR8.5 |
| NFR8.1 | The 80% line-coverage floor applies to the engine, `EngineApi`, the shared contract and the decoder only. The CLI runner, the bridge and the viewer have required tests and acceptance checks but no percentage in the engine figure. | NR NFR8.1, NDQ Q4 |

## Not designed (with the reason)

- Circuit breakers, retries with backoff, health checks, failover, replication and backup: no remote calls or stored data exist. The contract defines no timeout or retry; a caller may resend the same deterministic request. [NR] [CS]
- A browser restart of the WebAssembly module without a reload: the owner chose that a reload is required to retry. [NDQ Q1]

## Assumptions & Open Questions

- Separating the bridge into its own WebAssembly module, loaded through generated glue so a trap can be caught, is my design rule to make the owner's "retain the previous grid on a trapped call" achievable; the owner decided the behaviour, not the module split. Whether the chosen build tool builds two modules cleanly is first tried at B1's third internal checkpoint and confirmed at the fourth; if it does not, a small hand-written loader is the fallback, and the decision is reported at the checkpoint. [NDQ Q1] [assumption]
- The silent panic hook is installed by the runner for the duration of the call, and the test-only helper program checks the real standard error; both are my design details under the owner's Q2 answer (no switch in the shipped CLI). [NDQ Q2] [assumption]
- A failing standard-error writer returns exit 1 with nothing else. [NDQ Q1] [assumption]
- The functional design's text for `engine-failure` is "The engine failed. Try again.", which suits a retry but not a failure latched until reload. The viewer shows "The engine failed. Reload the page to try again." for a latched trap and, on the owner's instruction at the U1 checkpoint (2026-12-01), "The engine could not start in the browser. Reload the page to try again." for a failed start; the command line tool keeps "The engine failed. Try again." [NDQ Q1] [owner decision]
- `GridSession` gains one piece of state, the latched bridge failure, which the functional design did not carry; it is recorded in `../functional-design/frontend-components.md` as part of this stage. [NDQ Q1]
- A WebAssembly trap in the viewer's own module cannot be caught; the design relies on the bridge being a separate module. [NDQ Q1] [assumption]
- The viewer's tests need the bridge call to be replaceable: `GridSession` calls the bridge through a seam that tests replace with a stub that fails to start or traps, so the guard, the latch and the kept grid are tested without a real trap. [NDQ Q1] [assumption]
- A bridge that failed to load cannot return an error document, so for a failed start the guard (not the bridge) builds the `wasm-start-failure` error in the shared shape; for a trapped call it builds `engine-failure`. A trap is not a numbered answer: it is handled as an error answer for the submission that made the call, so a stale submission's trap is ignored like any stale answer, and the latch is set only by a trap or failed start of the newest submission; once latched, every new press shows the latched error without calling the bridge. [NDQ Q1] [assumption]
- The runner swaps the process-wide panic hook only for the duration of its catch, which wraps decoding and the engine call; tests that call the runner take a lock so parallel tests cannot interleave hooks, and the runner restores the previous hook in every case. [NDQ Q2] [assumption]
- The two-module build is first tried when the bridge is built (B1 checkpoint 3) with the build tool's WebAssembly bundling, and its use by the viewer is confirmed at checkpoint 4 when Trunk and Leptos arrive; the hand-written loader remains the fallback, reported at the checkpoint. [NDQ Q1] [assumption]
- The draw-count instrumentation is kept in the test and measurement build only, as the owner decided at Infrastructure Design; the shipped viewer does not carry it. It is recorded in `../functional-design/frontend-components.md` (TimelineView). [NDQ Q3] [IDQ]
- The shipped command line build keeps the default panic strategy that allows catching a panic; this is set in Code Generation. [NDQ Q1] [assumption]
