# Security Design — u3-surfaces

How the command line tool and the bridge keep untrusted input and untrusted arguments from doing anything but producing one structured answer. Decisions are numbered SC1 to SC7. This is a design, not code.

## Sources

- **NR** `../nfr-requirements/security-requirements.md` (NFR10.1 to NFR10.6, NFR9.1), `../nfr-requirements/tech-stack-decisions.md` (NFR9.2, NFR7.2); **NDQ** `nfr-design-questions.md` (Q3 A).
- **FD** `../functional-design/rules.md` (BR1.1, BR1.2, BR2.3, BR3.2); **CS** C2, C3; **U1** and **U2** security designs.

## Decisions

| ID | Decision | Serves |
|----|----------|--------|
| SC1 | **Argument gate first.** `run_with_args(arguments, input, stdout, stderr, engine)` takes the arguments as an iterator of `OsString` (the program passes `std::env::args_os()` without the program name). If it yields anything, it builds the contract's `unexpected-argument` error, writes it with the runner's existing error writer and returns exit code 2. It touches `input` **not at all**: the reader is never read, so a silent open standard input cannot block it. With no arguments it calls the existing `run` unchanged. | NFR10.1 |
| SC2 | **Arguments are never text.** They stay `OsString`; nothing converts, prints, logs or interprets one (no `to_string_lossy`, no `--help` branch, no file open). An argument that is not valid UTF-8 and any number of arguments therefore take the same path. The error message is a constant defined in the contract crate: it says the tool takes no arguments and shows `timetravel < request.json`, and contains no argument value. | NFR10.1, NFR10.12 |
| SC3 | **One new contract entry, nothing else.** The rule name `unexpected-argument` under `malformed-request` and its constructor are added to the contract crate (additive, contract version stays `0.1`); the contract summary's rule table, additive-change sentence and C2 gain the same text, and the vocabulary test, which parses that table, keeps them in step. No decoder, engine or bridge code changes. | NFR10.1, NFR8.3 |
| SC4 | **Input cap and bridge cap are unchanged and now tested at their edges.** The tool still stops reading one byte past 1,048,576 bytes; the bridge still compares the UTF-8 byte length of its text with the same cap before decoding. The agreement test adds the exact-cap request (accepted), the request one byte over (refused) and the multibyte request that is over by bytes but not by characters (refused), on every applicable surface. | NFR10.3 |
| SC5 | **No new reach.** The tool reads only standard input and writes only the one result or error line (plus the stated internal-failure line in the write-failure exception); no file, environment variable or network is used, and no panic text leaves the process (the runner's catch and silent hook stay). U3 adds no dependency and no `unsafe`; the new tests and `cli_measure` use `std::process` only. | NFR10.2, NFR10.4, NFR9.1, NFR10.6 |
| SC6 | **Test processes cannot outlive a failing test.** Every real-process test spawns the program with piped streams, waits with a **10-second bound** by polling `try_wait`, and on a miss **kills the process, reaps it** with `wait` and fails. The held-open-stdin argument test keeps the stdin handle alive for the whole wait. A test never leaves a child running and never blocks the pre-merge command. | NFR10.8, NFR10.1 |
| SC7 | **The bridge keeps no logic and no conversion.** Exact values remain the contract's decimal strings in both directions; the bridge neither parses nor rounds them, and text from the tool and the bridge stays plain text for the viewer (U5). | NFR10.5 |

## Threat map

| Threat | Design answer |
|--------|---------------|
| Secret, path or very long string passed as an argument, then echoed or read | SC1, SC2: refused unread and unechoed |
| Non-UTF-8 argument crashes the program before the panic catch | SC2: never decoded |
| Silent open standard input hangs an argument-refused run | SC1: reader untouched; SC6: bounded test |
| Oversized input exhausts memory | SC4: read capped one byte past the limit |
| Panic text leaks internals | SC5: existing catch and silent hook |

## Assumptions & Open Questions

- The viewer's handling of text it receives is U5's. [U5]
- The exact wording of the message is fixed in Code Generation within SC2. [assumption]
