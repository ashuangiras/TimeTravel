# Functional Spec — u3-surfaces

The behaviour of Bolt 3: the complete command line tool and the complete browser bridge. This file is the source of truth for the workflows (the numbered step sequences) and the request lifecycle at the two surfaces. Its entity diagram and rules summary are derived from `entities.md` and `rules.md`, which hold the source of truth for the data shape and the decisions.

## Sources

- **UW** `../../../inception/units-generation/unit-of-work.md` and `unit-of-work-story-map.md` (U3: `CommandLineTool` and `BrowserBridge`; AC6.1.2 to AC6.1.4, with AC6.1.1 first built in U1 and AC6.1.5 in U8); **US** `../../../inception/user-stories/stories.md` (US6.1); **REQ** `../../../inception/requirements-analysis/requirements.md`; **CS** `../../../inception/contract-design/contract-summary.md` (C2, C3); **CMP** `../../../inception/domain-design/components.md`.
- **FDQ** `functional-design-questions.md` (Q1 to Q3, answered); **U1** and **U2** functional specs in `../../u1-walking-skeleton/functional-design/` and `../../u2-engine-and-contract/functional-design/`.

## What this unit delivers

Both surfaces exist since U1 and call the shared decoder and `EngineApi`, so they already answer every request U2's engine accepts and refuse every request it refuses. U3 completes them at their own boundaries and proves they agree with the library:

- **The command line tool** refuses any argument before reading anything (new), and keeps its settled stream and exit-code behaviour for success, request failures, empty or malformed input and I/O failures, each now tested end to end.
- **The browser bridge** stays a text-only entry with the 1 MiB UTF-8 byte cap; nothing is added to it.
- **Verification:** every applicable raw-input case is run through the library, the real program and the compiled bridge in Node, inside `bash scripts/check.sh`.

U3 adds no musical logic, no validation and no engine code. The only change to a shared crate is one rule name in the contract vocabulary.

**What already exists, and what is new.** The raw-input agreement check (`crates/timetravel-cli/tests/agreement.rs`) already runs every case of `fixtures/raw/` and a generated oversized case through the library, the real program and the compiled bridge in Node, inside `bash scripts/check.sh`. The runner already tests the settled stream, exit-code and I/O-failure behaviour. U3's new work is therefore small and specific: the argument refusal and its tests (including the real process with an open, silent standard input), tempo 121 (now a success) and the two exact-cap boundary requests added to the cross-surface set, the written list of what is inapplicable to the bridge, and the contract, README and message text for the new rule.

## Request lifecycle at the command line

1. The program starts. If it has any argument, go to W2.
2. It reads standard input up to 1,048,576 bytes plus one; one byte more means the request is oversized.
3. It calls the shared decoder and `EngineApi` through the runner, inside the panic catch.
4. It builds the whole outcome (result line, or error line and exit code), then writes it (W1).

## Workflows

### W1. Run the tool with a request on standard input

1. The tool is started with no arguments; standard input carries the request.
2. Read the input up to the cap (BR2.3). A read failure ends the run as an internal failure (BR2.4).
3. Call the shared decoder and `EngineApi`. An engine call that panics is caught and becomes one internal failure (BR2.4).
4. If the answer is a result: encode it, write it as one line to standard output, leave standard error empty, exit 0 (BR2.1).
5. If the answer is an error other than `internal-failure`: encode it, write it as one line to standard error, leave standard output empty, exit 2 (BR2.2).
6. If the answer is `internal-failure`: write it as one line to standard error, leave standard output empty, exit 1 (BR2.4).
7. If a write to standard output fails after part of a result was written: keep what was written, write one `internal-failure` line to standard error if it can, exit 1 (BR2.4).

### W2. Run the tool with an argument

1. The tool is started with one or more arguments of any kind.
2. Without reading standard input, build the `malformed-request` error with rule `unexpected-argument` (BR1.2).
3. Write it as one line to standard error, leave standard output empty, exit 2 (BR1.1).
4. The process ends at once, whether or not anything is ever sent on standard input.

### W3. Call the bridge

1. The viewer (or a test) calls `handleRequest(text)`.
2. If the UTF-8 length of the text is above 1,048,576 bytes, return the `limit-exceeded` (`request-bytes`) document (BR3.2).
3. Otherwise pass the bytes of the text to the shared decoder and `EngineApi` and return the encoded outcome as text (BR3.3).
4. The caller tells a result from an error by `kind`. A trap is the viewer guard's concern.

### W4. Prove the surfaces agree (the pre-merge check)

1. For every case of `fixtures/raw/` (and the generated oversized case), take its input and its committed expected outcome. This test exists since U1; U3 keeps it and extends it as in steps 3, 5 and 7.
2. Run it through the library's byte entry; compare the full document with the expected one.
3. Run it through the real program as a process; compare the error line (or result line), the exit code, that standard output is empty (or standard error is empty on success) and that the other stream holds exactly one line (BR2.1, BR2.2) (new per case).
4. Run it through the compiled bridge in Node unless the input is not valid text (the invalid UTF-8 case, inapplicable by BR3.1); compare the full document (BR4.1, BR4.2).
5. Run the argument refusal through `run_with_args` with injected streams (including an argument that is not valid UTF-8) and through the real process with standard input held open and silent, which must end within a bounded time (BR1.1) (new).
6. Run the I/O failures through the runner with injected streams (BR2.4) (exists).
7. Assert the three superseded U1 cases at their current outcomes: frame rounding `floor` and the large sample rate from their committed raw fixtures, and tempo 121, which has no fixture, built in the test from the one-bar request and compared with the library's result (BR4.2).

## Scenarios (worked examples the tests must reproduce)

| # | Situation | Library | Command line tool | Bridge |
|---|-----------|---------|-------------------|--------|
| S1 | The one-bar request (AC6.1.1, from U1) | result | stdout: one result line, stderr empty, exit 0 | result document |
| S2 | `timetravel request.json` with input piped | n/a | stdout empty, stderr: one `malformed-request` / `unexpected-argument` line, exit 2, stdin not read | n/a |
| S3 | `timetravel --help` with stdin open and silent | n/a | the same error, exit 2, the process ends at once | n/a |
| S3b | An argument that is not valid UTF-8, or several arguments | n/a | the same error (the argument is not echoed), exit 2, no panic | n/a |
| S4 | Empty input | `malformed-request` / `empty-input` | stderr one line, stdout empty, exit 2 | same document |
| S5 | Input that is not JSON | `malformed-request` / `not-json` | exit 2 | same document |
| S6 | Invalid UTF-8 bytes | `malformed-request` / `not-utf-8` | exit 2 | **inapplicable** (text cannot hold it) |
| S7 | A request of exactly 1,048,576 bytes | decoded normally | decoded normally | decoded normally |
| S8 | A request one byte over the cap | `limit-exceeded` / `request-bytes` | exit 2 | same document |
| S9 | A 4-byte character that makes the text exceed the cap by UTF-8 length but not by character count | `limit-exceeded` / `request-bytes` | exit 2 | same document (bytes, not characters) |
| S10 | Tempo 121 (a U1 `not-yet-supported` case; built in the test from the one-bar request, no committed fixture) | grid result | one result line, exit 0 | same result |
| S11 | `frameRounding: "floor"` | `invalid-field` / `allowed-value` | exit 2 | same document |
| S12 | A sample rate of 99999999999999999999999 | `limit-exceeded` / `sample-rate` | exit 2 | same document |
| S13 | A failing stdin read | n/a | one `internal-failure` line, exit 1, engine not called | n/a |
| S14 | A stdout write that fails after part of a result | n/a | partial output kept, one `internal-failure` line on stderr, exit 1 | n/a |
| S15 | A panicking engine call | n/a | one `internal-failure` line, exit 1, no panic text | n/a |

## Entity relationships (derived from `entities.md`)

```mermaid
erDiagram
    CommandLineInvocation ||--o| ContractError : reports
    CommandLineInvocation ||--o| GridResult : writes
    CommandLineOutcome ||--|| CommandLineInvocation : decides
    BridgeCall ||--o| ContractError : returns
    BridgeCall ||--o| GridResult : returns
    SurfaceEquivalenceCase ||--o| ContractError : expects
```

## Rules summary (derived from `rules.md`)

BR1 refuses any argument first with `unexpected-argument` (exit 2). BR2 fixes the tool's streams and exit codes: one result line and exit 0, one error line and exit 2, empty or malformed input as a request failure, I/O failures and panics as exit 1. BR3 keeps the bridge a text-only entry with the UTF-8 byte cap and no logic. BR4 makes the three surfaces agree and verifies every applicable raw case in U3.

## Order of the work inside the unit

1. Tests first, at the command line boundary: the argument refusal (`run_with_args` with injected streams, and the real process with open stdin), then the per-case stream and exit-code assertions and the tempo-121 case, written against the current surfaces so that they show what already holds.
2. Add the `unexpected-argument` rule name and message to the contract vocabulary, then the argument check to the runner and the program.
3. Wire the new checks into `bash scripts/check.sh` and update the README's description of the tool.

## Existing U1 and U2 tests that change

- `runner::run` and every test that calls it, including `tests/panic_text.rs`, are unchanged: the new entry `run_with_args` is added beside it and `main.rs` calls it (BR1.1).
- `crates/timetravel-cli/tests/agreement.rs` gains the argument tests, the per-case stream assertions and the tempo-121 case; its existing cases are unchanged.
- The contract vocabulary table in the contract summary, the additive-change paragraph, C2 and the README's description of the tool gain the rule `unexpected-argument` and the "no arguments" line; the vocabulary test gains the rule.
- Nothing in the bridge or in the engine changes.

## Assumptions & Open Questions

- The message wording of the argument error is fixed in Code Generation within the limits of BR1.2. [assumption]
- A new rule name under an existing code keeps contract version `0.1` (rationale in BR1.2); the owner confirms it at the Bolt checkpoint. [assumption]
- A real-process test with standard input left open keeps the pipe open and polls for the end of the process for a bounded time, then kills it and fails, so that a failure to exit cannot hang the pre-merge command; the bound is chosen in Code Generation. [assumption]
- The recorded responses and the success matrix across the surfaces are U4. [UW]
