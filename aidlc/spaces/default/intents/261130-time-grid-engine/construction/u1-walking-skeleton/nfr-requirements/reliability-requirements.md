# Reliability Requirements — u1-walking-skeleton

How U1 behaves when something goes wrong, and the exactness and agreement guarantees it must keep. There is no availability target: nothing here is a hosted service, and everything runs locally.

## Sources

- **REQ** `../../../inception/requirements-analysis/requirements.md`: NFR1 (exactness), NFR2 (consistency), NFR8 (quality gates), NFR10 (determinism and error handling).
- **CS** `../../../inception/contract-design/contract-summary.md`: error codes, exit codes 0, 1 and 2, the stream rules (stdout and stderr), and the U1 compatibility rule.
- **NQ** `nfr-requirements-questions.md`: Q3 (JSON and arithmetic) and Q5 (failure handling, answered A).
- **FD** `../functional-design/rules.md` and `functional-spec.md`: the exactness rules, the keep-the-last-grid rule and the stale-request rule.

## Correctness and agreement

| ID | Requirement | How it is verified | Source |
|----|-------------|--------------------|--------|
| NFR1.1 | Musical positions and elapsed times are exact: they use exact fractions over checked 128-bit integers and never floating point. An overflow is detected and reported, never wrapped. | Tests at the exact-value layer, including the `2^127 − 1` boundary directly, because no legal U1 request reaches it. | REQ NFR1, NQ Q3 |
| NFR1.2 | No floating-point value is used for any musical position, elapsed time or frame in the engine, the contract or the bridge messages. | A code search and a lint rule or test at the checkpoint. | REQ NFR1 |
| NFR1.3 | The viewer may approximate pixel positions and display decimals, but it subtracts the viewport origin exactly before projecting to pixels, and the inspector reports the engine's exact values. | Viewer tests for the 4,000 and 4,800 readout. | REQ NFR1, CS |
| NFR2.1 | The library, the command line tool and the bridge return identical results for the one-bar request, and the same errors for the same bad input. | The automated cross-surface check from U1. | REQ NFR2, NQ Q3 |
| NFR10.1 | Identical requests under the same contract version produce identical results in the same order on every surface. | The cross-surface check and the recorded fixtures. | REQ NFR10 |
| NFR10.11 | Every request U1 accepts is also accepted by U2 with the same result, and both limit regressions give the same `limit-exceeded` errors in U2. | The U1 success fixtures and regressions, run in U2 as explicit test dependencies. | CS, UW |

## Failure handling

| ID | Requirement | How it is verified | Source |
|----|-------------|--------------------|--------|
| NFR10.2 | Every failure is one structured error with a stable code and a plain-language message, never a partial or silent result. | Fixtures for each error code U1 can produce. | REQ NFR10, CS |
| NFR10.3 | Recoverable internal failures and caught panics in the command line tool become one `internal-failure` error on standard error with exit code 1. Standard output stays empty, except in the one I/O case of NFR10.4: a standard-output write that fails after part of the result was written. The default panic text must not add a second message. | A test that forces an internal failure and checks the exit code, the one error line, empty stdout and no extra panic text. | NQ Q5, CS |
| NFR10.4 | The command line tool exits 0 on success, 1 for internal failure, and 2 for request failures, as the contract states. U1 tests exit 0 for the one-bar request, exit 2 for a request failure (including the two limit regressions and the first error examples) and exit 1 through the forced internal-failure test of NFR10.3. U1 does not assert standard error on success (AC6.1.1); U3 completes the full error and exit-code behaviour. **I/O exception:** if writing the result to standard output fails after part of it has been written, the output cannot be taken back; the tool then exits 1 and reports one `internal-failure` on standard error if that is still writable. This is the only case where standard output is non-empty on failure (owner decision, NFR Design Q1). | Command line tests for exits 0, 1 and 2; U3 tests the partial-write exception. | CS, UW, NDQ Q1 |
| NFR10.5 | The skeleton runs with no prior data, cache or configuration. The clean-checkout run is U8's. | A run on a fresh working copy at the checkpoint; U8 verifies the documented clean checkout. | REQ NFR10, UW |
| NFR10.12 | In the viewer, a failed WebAssembly start or a trapped call is reported in the status line through the same error shape (`internal-failure`, message first and code second), the detail goes only to the browser console, and the previous grid and selection are kept when one exists. | A viewer test that simulates a failed start and a trapped call. | NQ Q5, FD |
| NFR10.13 | A failed or stale request leaves the displayed grid and selection intact; only the latest submission may change them. | Viewer tests for the failed and stale cases. | FD |

## Quality gates

| ID | Requirement | How it is verified | Source |
|----|-------------|--------------------|--------|
| NFR8.4 | Engine behaviour is tested before it is written (exact values, range boundaries, cross-surface); viewer behaviour is tested as it is built. | The test history in the Bolt branch and the Code Generation plan. | REQ NFR8, TP |
| NFR8.5 | The approved acceptance checks (the one-bar cross-surface case and the two-bar viewer with frames 4,000 and 4,800 selectable by click and by keyboard) are required independently of the coverage percentage. | The checkpoint demonstration. | REQ NFR8 |

## Handed to later units

- **To U3 (NFR10.4):** the complete command line error and exit-code behaviour, malformed input and the library's errors, standard error empty on success (AC6.1.2 to AC6.1.4), and a test of the partial-write exception (a standard-output write that fails after part of the result was written). [UW] [NDQ Q1]
- **To U8 (NFR10.5):** the documented clean-checkout run (AC6.1.5). [UW]
- **To U2 (NFR10.11):** the success fixtures and limit regressions run in U2. [CS]

## What does not apply

- Availability targets, backup, recovery, failover and disaster recovery: there is no hosted service and no stored data. [REQ NFR9] [NQ Q4]
- Timeouts and automatic retries: the contract defines none. A caller may resend the same deterministic request. [CS]

## Assumptions & Open Questions

- A panic in the WebAssembly build cannot be caught and arrives as a trap; the viewer reports it as `internal-failure` after the call fails, as the owner described. Whether any panic handler can improve the message is a Code Generation detail. [NQ Q5] [assumption]
