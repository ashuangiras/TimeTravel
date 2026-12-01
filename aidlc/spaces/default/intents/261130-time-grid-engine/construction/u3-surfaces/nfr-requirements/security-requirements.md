# Security Requirements — u3-surfaces

The security posture of the command line tool and the browser bridge, for Bolt 3 (unit U3). Both are local, offline adapters that take one request and return one answer; there is no authentication, no data store and no network. The relevant concerns are untrusted input at the process and module boundaries, resource use, and what the tool might leak. Every requirement has a detailed ID that extends its inception ID.

## Sources

- **REQ** `../../../inception/requirements-analysis/requirements.md`: NFR9 (cost and delivery), NFR10 (determinism and error handling), NFR8 (quality gates).
- **FD** `../functional-design/rules.md` (BR1.1, BR1.2 arguments; BR2.x streams; BR3.x bridge).
- **CS** the contract C2 and C3; **U1** and **U2** security requirements (`../../u2-engine-and-contract/nfr-requirements/security-requirements.md`).

## Threats considered

| Threat | Where | Handling |
|--------|-------|----------|
| An oversized or never-ending standard input exhausts memory | Command line tool | Reading stops one byte past 1,048,576 bytes and the request is refused (`limit-exceeded`, `request-bytes`); an argument-refused run never reads standard input. An input that is open but silent blocks the tool until end of input, by design (it is a filter, like any program that reads standard input); that is not a defect and only the argument refusal is required to end without input |
| A person or a script passes a secret, a path or a very long string as an argument and the tool echoes it or reads it | Command line tool | Any argument is refused, the error message names no argument value, and the program reads no file, so no argument is ever interpreted (BR1.1, BR1.2) |
| An argument that is not valid UTF-8 crashes the program before the runner's panic catch | Command line tool | Arguments are read as operating-system strings, never as text (BR1.1) |
| A panic message or a stack trace is printed, leaking paths or internals | Command line tool | The runner catches a panic under a silent hook and reports one `internal-failure` line; the program has no test switch |
| An oversized text exhausts the bridge or the page | Bridge | The UTF-8 byte length is measured against the cap before decoding (BR3.2); a larger text returns `limit-exceeded` |
| Engine or error text is rendered as markup by the viewer | Bridge to viewer | Every text from the tool and the bridge is plain text (U1 NFR10.9, unchanged); the viewer shows it as text (U5) |
| A heavy request makes the tool or the bridge use unbounded time or memory | Both | The contract limits bound the work; the 200,000-position guard refuses before expansion (U2); the memory a result needs is measured, not capped (NFR3.4) |

## Requirements

| ID | Requirement | How it is verified | Source |
|----|-------------|--------------------|--------|
| NFR10.1 | The command line tool takes **no arguments**. Any argument, of any kind, ends the run with one `malformed-request` (`unexpected-argument`) error on standard error and exit code 2, **before anything is read** from standard input, and the process ends even though standard input stays open and silent. The message does not contain the argument. | The tests of BR1.1 and BR4.2: through `run_with_args` with injected streams (including an argument that is not valid UTF-8 and several arguments), and through the real process with standard input held open, with a bounded wait that kills the process and fails the test if it has not ended. | FD BR1.1, BR1.2, REQ NFR10 |
| NFR10.2 | The tool reads **only standard input**: no file, no environment variable, no network, no argument is used to decide behaviour, and the program has no flag, environment setting or build option that changes it. It writes nothing but the one result or error line (and, in the stated write-failure exception, the one internal-failure line). | Inspection of `main.rs` and the runner; the stream assertions of the real-process tests (NFR2.1). | REQ NFR9, NFR10, U1 NFR10.3 |
| NFR10.3 | Standard input is read **at most 1,048,576 bytes plus one**; one byte more is the request-too-large error. The bridge measures the UTF-8 byte length of its text against the same cap before decoding. A request of exactly the cap is accepted by both and a request one byte over is refused by both with the same document. | The three boundary cases of BR4.2: S7 (exactly the cap), S8 (one byte over, the existing generated oversized case) and S9 (multibyte characters that put the UTF-8 length one byte over the cap while the character count stays under it), on every applicable surface. | FD BR2.3, BR3.2 |
| NFR10.4 | Neither the tool nor the bridge ever prints or returns a panic message. In the tool a panic is caught and becomes one `internal-failure` line (exit 1); in the bridge the entry does not panic on any input (the contract and engine crates return errors as values), and a trap is the viewer guard's concern. | The runner's panic test and the test-only helper program (U1); no change in U3. | U1 NFR10.12, FD BR2.4, BR3.3 |
| NFR10.5 | The bridge adds **no logic and no value conversion**: every exact value stays the decimal string of the contract, so the viewer can subtract exactly. | The agreement checks compare full documents text for text (NFR2.1). | FD BR3.3, REQ NFR1 |
| NFR9.1 | U3 adds **no dependency** and no network use. Nothing is stored, logged or sent. | The lock file and the dependency checks of `scripts/check.sh` are unchanged; inspection. | REQ NFR9, U2 NFR9.1 |
| NFR10.6 | `unsafe` code stays forbidden in the engine and contract crates and is not introduced in the tool or the bridge, apart from the code the WebAssembly glue macro generates. | The compiler lints and `scripts/check.sh`, unchanged. | U1 NFR10.6 |

## Assumptions & Open Questions

- The viewer's handling of the text it receives is U5's. [U5]
- No hardening of the host (file permissions, sandboxing) is in scope: delivery is local. [REQ NFR9]
