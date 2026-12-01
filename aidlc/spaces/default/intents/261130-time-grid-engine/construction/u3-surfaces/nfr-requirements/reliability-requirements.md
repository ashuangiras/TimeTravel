# Reliability Requirements — u3-surfaces

What must always hold at the two surfaces, for Bolt 3 (unit U3): one outcome per run, the same answer on every surface, the exit codes, and the I/O failure cases. Every requirement has a detailed ID that extends its inception ID.

## Sources

- **REQ** NFR1 (exactness), NFR2 (consistency), NFR8 (quality gates), NFR10 (determinism and error handling); **FD** `../functional-design/rules.md` (BR1 to BR4); **CS** C2, C3; **U1** and **U2** reliability requirements.

## Requirements

| ID | Requirement | How it is verified | Source |
|----|-------------|--------------------|--------|
| NFR2.1 | The library, the command line tool and the bridge give **the same result and the same error** for the same request, compared as full documents. For the tool: a success is one result line on standard output, an empty standard error and exit code 0; a failure is one error line on standard error, an empty standard output and exit code 2 (1 for an internal failure). Every case of `fixtures/raw/`, the generated oversized case, the two exact-cap boundary requests and tempo 121 (a success) are checked on every applicable surface; the invalid UTF-8 case is inapplicable to the text-only bridge and is checked through the library's byte decoder and the real tool. | The agreement test (`crates/timetravel-cli/tests/agreement.rs`) run by `bash scripts/check.sh` step 4: library, real program as a process, compiled bridge in Node. | FD BR4.1, BR4.2, REQ NFR2 |
| NFR2.2 | The three U1 cases whose outcome changed in U2 stay asserted at their current outcomes: frame rounding `floor` is `invalid-field` (`allowed-value`, `frameRounding`), a very large sample rate is `limit-exceeded` (`sample-rate`), tempo 121 is a grid result. | The same test. | FD BR4.2 |
| NFR2.3 | The success matrix, the worked examples and the recorded results across the surfaces belong to U4; U3 does not repeat them. | Recorded as a handoff in `traceability.json`. | UW |
| NFR10.7 | Exit codes are stable: 0 success, 1 internal failure (a failed read, a failed write or flush, a caught panic, the contract's `internal-failure`), 2 every request failure including the new argument refusal. Request failures never share the code of an internal failure. | The runner tests with injected streams (every contract code exits 2; an internal-failure code and each I/O failure exit 1). | FD BR2.2, BR2.4 |
| NFR10.8 | The argument refusal is **prompt and cannot hang**: the process ends at once, whatever standard input does. The test that proves it must itself be unable to hang the pre-merge command: it keeps the pipe open, waits for the process for a bounded time of **10 seconds**, and if the process has not ended **kills it, reaps it** (collects its exit status, so no process is left behind) and fails. | The real-process argument test (NFR10.1 of the security requirements). | FD BR1.1 |
| NFR10.9 | The stated write exception is kept: a failure writing the result to standard output after part of it was written leaves that output, exits 1 and reports one `internal-failure` on standard error if it can. A failing standard error writer exits 1 and writes nothing else. A read that fails part way never reaches the engine. | The runner tests (they exist since U1) for the logic; plus one **real-process test added in U3** in which the program's standard output is piped into a consumer that closes it after one byte, and the test asserts exit 1 and one `internal-failure` line on standard error. | FD BR2.4 |
| NFR10.10 | The same request always gives the same bytes on every surface and across runs (determinism). | The agreement test compares the surfaces; the compatibility test of U2 compares across builds. | REQ NFR10 |
| NFR1.1 | Exact values cross both surfaces as the decimal strings of the contract; neither surface converts a value to a floating-point number or rounds one. | The full-document comparisons of NFR2.1; inspection (BR3.3). | REQ NFR1, FD BR3.3 |

## Assumptions & Open Questions

- Behaviour when standard output is closed early by the consumer (a broken pipe) is the I/O failure of NFR10.9: the Rust runtime ignores the broken-pipe signal, so the write returns an error and the tool exits 1 with one `internal-failure` line. This was checked on the real program (its output piped into a consumer that closes after one byte) during review; the runner tests with an injected failing writer cover the logic but not the process-level behaviour, so Code Generation adds a real-process test of it. [reviewed, test to add]
