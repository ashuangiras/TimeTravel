# Rules — u3-surfaces

The business rules of Bolt 3: the complete command line tool and the complete browser bridge. The contract (`../../../inception/contract-design/contract-summary.md`, sections C2 and C3) already fixes the streams, the exit codes and the bridge call; U1 built both surfaces and U2 made the engine behind them complete. These rules record what the surfaces must do at their boundaries, including the three decisions of this stage, and what must be proved.

## Sources

- **UW** the unit: `../../../inception/units-generation/unit-of-work.md` (U3) and `unit-of-work-story-map.md`; **US** `../../../inception/user-stories/stories.md` (AC6.1.1 to AC6.1.5); **REQ** the requirements (FR6.1 to FR6.5, NFR10): `../../../inception/requirements-analysis/requirements.md`; **CS** the contract, C2 and C3.
- **FDQ** `functional-design-questions.md` (Q1 to Q3, answered); **U1** `../../u1-walking-skeleton/functional-design/rules.md`; **U2** `../../u2-engine-and-contract/functional-design/rules.md`.

```yaml
# source-of-truth: business rules for u3-surfaces
rules:
  # ---------- BR1 command line arguments (decision Q1) ----------
  - id: BR1.1
    statement: The command line tool takes no arguments. Any argument is refused before anything is read from standard input.
    category: validation
    applies_to: [CommandLineTool]
    trigger: The program starts.
    logic: "IF the program was started with one or more arguments, of any kind (a file name, --help, -, an empty text, an argument that is not valid UTF-8) THEN refuse the run with the error of BR1.2 and do not read, or wait for, standard input. ELSE continue with BR2.1. The arguments are read as operating-system strings (`args_os`), never as text, so an argument that is not valid UTF-8 is refused like any other and cannot panic the program before the runner's panic catch. The runner keeps its present entry `run` (reader, two writers, engine call) unchanged; a new entry `run_with_args` takes the arguments (without the program name) beside the same parameters, makes this check first and otherwise calls `run`. The program passes it `args_os` minus the program name."
    violation: One malformed-request error on standard error, empty standard output, exit code 2; the process ends at once even when standard input stays open and delivers nothing.
    source: [FR6.2, FR6.3, AC6.1.2, FDQ Q1]

  - id: BR1.2
    statement: The refusal of an argument is a structured contract error that tells the person how to run the tool.
    category: policy
    applies_to: [CommandLineTool, GridContract]
    trigger: BR1.1 refuses a run.
    logic: "THEN the error has code malformed-request, rule unexpected-argument and a plain-text message that says the tool takes no arguments and shows the invocation `timetravel < request.json`. The rule name is added to the contract's vocabulary table under malformed-request (it is not a new code), is returned only by the command line tool, and has no field. The message names no argument value, so an argument that is secret or not valid text is never echoed. Versioning: the contract's policy covers new optional fields and says that below 1.0 a version may break compatibility; it says nothing about a new rule name. This design treats a new rule name under an existing code as an additive vocabulary entry that keeps version 0.1, because the rule is returned only by the tool, before any request exists, and so never appears in the answer to a request of any version; Code Generation adds one sentence to the contract's additive-change paragraph saying that a caller treats an unknown rule under a known code as that code, and an arguments line to C2 and to the README. The owner confirms this at the Bolt checkpoint."
    violation: A different code, a free-text message on standard error that is not the contract's error line, or a message that repeats the argument.
    source: [FR6.3, NFR10, AC6.1.2, FDQ Q1]

  # ---------- BR2 command line streams and exit codes (already settled; restated so they are tested here) ----------
  - id: BR2.1
    statement: A request that succeeds gives one result line on standard output, an empty standard error and exit code 0.
    category: policy
    applies_to: [CommandLineTool]
    trigger: There are no arguments; the input read within the cap decodes and the engine returns a result.
    logic: "THEN write the result as one newline-terminated line on standard output, write nothing to standard error, exit 0. The result is fully built before the first byte is written."
    violation: Anything on standard error, more or fewer than one line, or an exit code other than 0.
    source: [FR6.1, FR6.2, AC6.1.1]

  - id: BR2.2
    statement: A request that is refused gives one error line on standard error, an empty standard output and exit code 2, which differs from the code for an internal failure.
    category: policy
    applies_to: [CommandLineTool]
    trigger: The engine or the decoder returns any contract error other than internal-failure, including an oversized request.
    logic: "THEN write the error as one newline-terminated line on standard error, write nothing to standard output, exit 2. The error line is the error document the library returns, byte for byte, followed by one newline. Every code the contract names exits 2 (malformed-request, invalid-field, unsupported-version, limit-exceeded, unrepresentable-value, not-yet-supported), whatever the rule or limit."
    violation: Anything on standard output, more or fewer than one line on standard error, exit 0, or exit 1 for a request failure.
    source: [FR6.2, FR6.3, AC6.1.2]

  - id: BR2.3
    statement: Empty or malformed input is an invalid request, not an internal failure.
    category: validation
    applies_to: [CommandLineTool]
    trigger: Standard input delivers no bytes, or bytes that are not valid UTF-8 or not one valid JSON document.
    logic: "THEN the shared decoder returns malformed-request (empty-input, not-utf-8, not-json, duplicate-key or not-an-object) and BR2.2 applies. Reading stops one byte past the 1,048,576-byte cap, and the oversized request is limit-exceeded (request-bytes)."
    violation: An internal-failure answer, a hang, or any output on standard output.
    source: [FR6.3, AC6.1.3]

  - id: BR2.4
    statement: An input or output failure in the tool is an internal failure with exit code 1, and the one write exception is kept.
    category: policy
    applies_to: [CommandLineTool]
    trigger: A read of standard input fails, a write to standard output or standard error fails, a flush fails, or the engine call panics.
    logic: "THEN the tool exits 1 and writes one internal-failure error line to standard error if it can. A read that fails part way never reaches the engine. If a write to standard output fails after part of the result was written, that output stays (it cannot be taken back), standard error then carries the one internal-failure line, and the exit code is 1. If standard error is not writable either, the tool exits 1 and writes nothing else. The panic catch and the silent hook live in the runner; the program has no test switch."
    violation: Exit 0 or 2 for an I/O failure, a second line, or a panic message on standard error.
    source: [FR6.3, NFR10]

  # ---------- BR3 the browser bridge ----------
  - id: BR3.1
    statement: The bridge has one entry that takes the request as text and returns one outcome document as text (decision Q2).
    category: constraint
    applies_to: [BrowserBridge]
    trigger: The viewer or a test calls `handleRequest`.
    logic: "THEN the call returns the result document on success or the error document on failure, told apart by kind. There is no entry that takes bytes. Invalid UTF-8 cannot reach the bridge, because a text string cannot hold it; that case is verified through the library's byte decoder and the real command line tool, and is inapplicable to the bridge (BR4.2)."
    violation: A second entry for bytes, or any outcome that is not one document.
    source: [FR6.4, AC6.2.1, FDQ Q2]

  - id: BR3.2
    statement: The bridge keeps the 1,048,576-byte limit, measured as the UTF-8 length of the text.
    category: constraint
    applies_to: [BrowserBridge]
    trigger: `handleRequest` receives a text.
    logic: "IF the UTF-8 byte length of the text is above 1,048,576 THEN return limit-exceeded (request-bytes), the same error document as the library and the tool, without decoding. A text of exactly the cap is passed on to the decoder. The length counts bytes, not characters or UTF-16 units."
    violation: A cap measured in characters, or a different error document for the same oversized request.
    source: [FR6.4, NFR10, FDQ Q2]

  - id: BR3.3
    statement: The bridge has no logic of its own and keeps every exact value as text.
    category: constraint
    applies_to: [BrowserBridge]
    trigger: Any call.
    logic: "THEN the bridge measures the byte length (BR3.2), calls the shared decoder and EngineApi, and returns what they return, encoded by the contract's encoder. Apart from that one length measurement it does no validation, and no musical validation, rounding, number conversion or parsing of its own, so the viewer receives the exact decimal strings of the contract and can subtract the viewport origin exactly. It keeps no state between calls. It never panics on any input; a trap is the viewer guard's concern (U1)."
    violation: Any value converted to a floating-point number in the bridge, any validation other than the byte-length measurement of BR3.2, or state kept between calls.
    source: [FR6.4, FR5.2, NFR1]

  # ---------- BR4 the surfaces agree ----------
  - id: BR4.1
    statement: The library, the command line tool and the bridge give the same result and the same error for the same request.
    category: policy
    applies_to: [CommandLineTool, BrowserBridge, EngineApi]
    trigger: One request is sent through each surface.
    logic: "THEN the error document the library returns, the error line on the tool's standard error (minus its newline) and the document the bridge returns are the same text, and a success result is the same text on all three. The library is the comparison point."
    violation: Any difference in the document, the code, the rule, the field, the limit or the message.
    source: [FR6.4, FR6.5, AC6.1.4, AC6.2.1]

  - id: BR4.2
    statement: U3 keeps and completes the verification of every applicable raw-input case across the three surfaces (decision Q3).
    category: policy
    applies_to: [CrossSurfaceVerification]
    trigger: The pre-merge check runs.
    logic: "What already exists (built in U1 and extended in U2, in `crates/timetravel-cli/tests/agreement.rs`, run by `bash scripts/check.sh` step 4): every case of `fixtures/raw/` and one generated case one byte over the cap are run through (a) the library's byte entry, (b) the real command line program and (c) the compiled bridge in Node, and the full documents are compared; the floor, tempo-text, large-sample-rate and the two limit-regression outcomes are pinned. U3 keeps that test and adds to it: (1) the argument refusal (BR1.1), through `run_with_args` with injected streams (an ordinary argument, `--help`, an empty argument, an argument that is not valid UTF-8, several arguments) and through the real process, which must end, with the one error line and exit 2, although its standard input is held open and delivers nothing (the test keeps the pipe open, polls for the end of the process for a bounded time and kills it and fails if it has not ended; it must not use a helper that closes standard input first); (2) the per-case stream and exit-code assertion in the real program (the existing `command_line` helper of `agreement.rs` already checks one stream, one line and the exit code for every case; U3 keeps it and states that it is part of this requirement, with the successful cases checked for an empty standard error); (3) the explicit statement of which cases are inapplicable to which surface: the invalid UTF-8 case is inapplicable to the bridge (BR3.1), and a case that cannot be written as text is run through (a) and (b) only; (3b) two generated boundary cases added to the set run on every applicable surface: a request of exactly 1,048,576 bytes (decoded normally, S7) and a request whose multibyte characters put its UTF-8 length one byte over the cap while its character count stays under it (S9); (4) the three U1 cases whose outcome changed in U2 asserted at their current outcomes: frame rounding `floor` is invalid-field (allowed-value, frameRounding) and a very large sample rate is limit-exceeded (sample-rate), both committed in `fixtures/raw/` and already pinned, and tempo 121, which no longer has a committed fixture, is built in the test from the one-bar request with its tempo changed to 121, added to the set of cases that run on every surface, must be a success on all three surfaces, and is compared with the library's result (the library is the comparison point). The I/O failures (BR2.4) stay tested at the command line boundary through the runner. The full success matrix and the recorded results belong to U4. All of this runs in `bash scripts/check.sh`."
    violation: A raw case that is not run, an applicable surface that is skipped without being named inapplicable, or a check that is not part of the pre-merge command.
    source: [FR6.4, FR6.5, AC6.1.2, AC6.1.3, AC6.1.4, FDQ Q3]
```

## Rules summary

| Group | Rules | What it fixes |
|-------|-------|---------------|
| BR1 Arguments | BR1.1, BR1.2 | Any argument is refused first, with `malformed-request` / `unexpected-argument`, exit 2, without reading standard input (Q1) |
| BR2 Command line streams | BR2.1 to BR2.4 | One result line and exit 0; one error line and exit 2; empty or malformed input is a request failure; I/O failures and panics are exit 1 |
| BR3 Bridge | BR3.1 to BR3.3 | Text-only entry, UTF-8 byte cap, no logic of its own, exact values as text (Q2) |
| BR4 Agreement | BR4.1, BR4.2 | Identical documents on all three surfaces; every applicable raw case verified in U3 (Q3) |

## Assumptions & Open Questions

- The contract's vocabulary table (and the matching error constructors) gains the rule name `unexpected-argument` under `malformed-request`; this is the only contract change in U3, made in Code Generation, and it does not change the contract version `0.1` because it adds a rule name and no field or code. [assumption]
- The exact wording of the message of BR1.2 is chosen in Code Generation within the constraints of that rule. [assumption]
- A result at the 200,000-position limit is 54 to 60 MB; the bridge returns it unchanged and the viewer's bounded windows are designed in B5. [owner decision at the B2 checkpoint]
- The numeric exit codes and the error encoding were settled in Contract Design (C2); this unit does not change them. [CS]
- The bridge's typical-request time target (50 ms at the 95th percentile) was measured in U1 and U2 (the typical request: 0.25 ms in Chrome, 0.30 ms in Firefox) and is not a U3 check; U3 changes nothing in the bridge's path. [U2 evidence]
