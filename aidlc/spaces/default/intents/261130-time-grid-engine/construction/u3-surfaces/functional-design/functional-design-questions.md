# Functional Design Questions — u3-surfaces

Reference: the unit definition (`../../../inception/units-generation/unit-of-work.md`, `unit-of-work-story-map.md`), the stories and acceptance criteria (`../../../inception/user-stories/stories.md`), the requirements, the component catalogue and the contract (`../../../inception/contract-design/contract-summary.md`, section "The command line surface").

This is Bolt 3: the complete command line tool and the complete browser bridge. Most of the surfaces already exist: U1 built both, and U2 made the engine behind them complete, so every request now flows to a result or an error through them. What U3 adds is the surfaces' own behaviour for everything that can go wrong at their boundary, and the proof that they match the library. U3 adds no musical logic and no validation of its own.

Settled already, so not asked again: standard input is read up to the 1 MiB cap and one byte more, then refused as `limit-exceeded`; invalid UTF-8 is a request failure; success is one result line on standard output, standard error empty, exit code `0`; failure is one error line on standard error, standard output empty, exit code `2` for every request failure and `1` for an internal failure (a caught panic, a failed read or a failed write); a failure while writing the result is the one stated exception (the partial output stays, the tool exits `1`, and reports one `internal-failure` on standard error if it can); empty or malformed input is a request failure (`malformed-request`); the tool has no flag or environment setting that changes behaviour; the bridge takes one request as text, returns one outcome as text, measures the UTF-8 byte length against the cap, and is its own WebAssembly module so that a trap can be caught; the result text keeps every exact value as a string so the viewer can subtract exactly; the 200,000-position limit stays, and the viewer's bounded windows are designed in B5.

Three things are genuinely open.

## Q1. [Architect] What should the command line tool do when it is given arguments?

Context: the tool is run as `timetravel < request.json`, and today it ignores everything on its command line. Someone who types `timetravel request.json` or `timetravel --help` gets no answer: the tool waits for standard input, which looks like a hang, and then, if input is piped, quietly ignores the argument. The contract has no error code for "wrong command line", and a failure must be one contract error on standard error.

- A. Keep ignoring arguments (the tool has no options, as the contract says) and document it in the README: "the request is read from standard input". Smallest, but the file-name mistake still looks like a hang
- B. Refuse any argument: write one `malformed-request` error that says the tool takes no arguments and the request is read from standard input, with exit code `2`, before reading anything. Fast, clear failure and it keeps the one-error-on-standard-error rule; it adds one message and one rule name (not a new error code)
- C. Support `--help` (a short usage text on standard output, exit `0`) and refuse every other argument as in B. Friendlier, but it is a second kind of output and a flag, which the contract says the tool does not have
- X. Other (please specify)

[Answer]: B. Reject CLI arguments before reading stdin. Any argument, including a filename or `--help`, returns one structured `malformed-request` error on stderr, leaves stdout empty, and exits `2`. Use a stable rule such as `unexpected-argument` and show the intended invocation: `timetravel < request.json`. Test that the process exits even when stdin remains open with no data. (2026-12-01T14:48:32Z, **Mode:** chat)

## Q2. [Architect] Should the bridge also accept the request as raw bytes?

Context: the bridge takes the request as a text string, and a JavaScript string cannot hold invalid UTF-8, so "invalid UTF-8" is tested at the decoder and the command line tool but cannot occur through the bridge. U1 left the question of a second entry that takes bytes to U3. The viewer builds its request as text, and recorded-response mode (U7) looks requests up as text.

- A. No: keep the single text entry. Invalid UTF-8 cannot reach it, and the contract's "invalid UTF-8" rule is exercised at the decoder and the tool. Smallest surface, nothing for the viewer to misuse
- B. Add a second entry that takes bytes, so the browser can send exactly what the command line tool would read (for example a file the person chose) and gets the same error for bad UTF-8. More surface, no current user, and one more function to keep identical to the tool
- X. Other (please specify)

[Answer]: A. Keep the WebAssembly bridge text-only. Test invalid UTF-8 through the library's byte decoder and the real CLI. Mark that case inapplicable to the text bridge. Keep the 1 MiB UTF-8 byte limit on the bridge. (2026-12-01T14:48:32Z, **Mode:** chat)

## Q3. [Architect] How much of "the surfaces agree" does U3 prove, and how much is left to U4?

Context: U4 runs the shared cases (worked examples, the matrix of 821 requests) through the library, the command line tool and the bridge and compares the success results. For U3, the library's errors must equal the tool's errors (AC6.1.4), and the bridge must return the same error documents. There are 19 raw-input cases in `fixtures/raw/` (malformed JSON, empty input, invalid UTF-8, oversized input, every kind of invalid field, both limit regressions and the nesting-depth cases), and the three U1 cases whose outcome changed in U2.

- A. U3 runs every raw-input case through the library, the command line tool (the real program, its exit code and both streams) and the bridge (compiled and run in Node), and compares the error document, the exit code and that standard output is empty. U4 then adds the success matrix. Every error path is proved once, in U3, and U4 does not repeat it
- B. U3 proves only the error kinds the tool and the bridge can differ on (size cap, empty input, malformed input, invalid UTF-8) and trusts the library for the rest; U4 runs the whole matrix and the errors together. Less in U3, but a wrong error mapping at a surface would wait until U4
- C. As A, and also run a seeded sample of the invalid requests (the no-panic set of U2) through the real command line program, to see exit codes and streams on thousands of inputs. More coverage, longer pre-merge run: this adds a process start per request
- X. Other (please specify)

[Answer]: A. Verify every applicable raw-input fixture in U3. Compare full error documents across the library, real CLI, and compiled WebAssembly bridge in Node. For the CLI, also assert the exit code and both streams. Test argument rejection and I/O failures at the CLI boundary, and assert the current U2 outcomes for the three superseded U1 cases. Leave the full success matrix to U4 and keep U3's regression checks in `bash scripts/check.sh`. (2026-12-01T14:48:32Z, **Mode:** chat)