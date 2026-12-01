# Entities — u3-surfaces

The logical model for Bolt 3, the complete command line tool and the complete browser bridge. U3 adds no musical entity: positions, results and errors are the ones U1 and U2 defined (`../../u2-engine-and-contract/functional-design/entities.md`). What this unit models is what crosses the two surfaces' boundaries and where each piece is owned.

## Sources

- **UW** `../../../inception/units-generation/unit-of-work.md` (U3) and `unit-of-work-story-map.md`; **CMP** `../../../inception/domain-design/components.md` (`CommandLineTool`, `BrowserBridge`); **CS** `../../../inception/contract-design/contract-summary.md` (the command line surface, the error vocabulary).
- **FDQ** `functional-design-questions.md` (Q1 to Q3, answered); **U1** `../../u1-walking-skeleton/functional-design/entities.md`; **U2** `../../u2-engine-and-contract/functional-design/entities.md`.

```yaml
# source-of-truth: the entity model for u3-surfaces
entities:
  - name: CommandLineInvocation
    description: One run of the `timetravel` program. Its inputs are the arguments it was started with and the bytes on standard input; its outputs are the bytes on standard output and standard error and the exit code.
    owner: CommandLineTool
    attributes:
      - { name: arguments, type: list of text (any bytes), required: true, constraints: "must be empty (rule BR1.1); the program name is not an argument" }
      - { name: input, type: bytes, required: true, constraints: "read only when there are no arguments; at most 1,048,576 bytes are accepted (the cap, one byte more is read to detect the excess)" }
      - { name: standard_output, type: bytes, required: true, constraints: "exactly one newline-terminated result line on success; empty on every failure, except the partial-write exception of rule BR2.4" }
      - { name: standard_error, type: bytes, required: true, constraints: "empty on success; exactly one newline-terminated error line on failure, when the stream can be written" }
      - { name: exit_code, type: whole number, required: true, allowed: [0, 1, 2] }
    constraints:
      - "The three outputs are decided together, from one outcome, before anything is written (the result or error is fully built first)."
      - "An invocation with arguments reads nothing from standard input and never waits for it."
    relationships:
      - { to: ContractError, kind: reports, cardinality: "0..1" }
      - { to: GridResult, kind: writes, cardinality: "0..1" }

  - name: CommandLineOutcome
    description: The decision the runner reaches for one invocation, before it touches the output streams.
    owner: CommandLineTool
    attributes:
      - { name: kind, type: text, required: true, allowed: [success, request-failure, internal-failure] }
      - { name: exit_code, type: whole number, required: true, defaults: "0 for success, 2 for request-failure, 1 for internal-failure" }
    constraints:
      - "request-failure covers every error the contract names except internal-failure; internal-failure covers a failed read, a failed write, a caught panic and the contract's internal-failure code."
    relationships:
      - { to: CommandLineInvocation, kind: decides, cardinality: "1" }

  - name: BridgeCall
    description: One call of the WebAssembly entry `handleRequest`. The request is a text string; the answer is one outcome document as text, the result document on success or the error document on failure, told apart by `kind`.
    owner: BrowserBridge
    attributes:
      - { name: request_text, type: text, required: true, constraints: "its UTF-8 length is measured against the cap; text cannot hold invalid UTF-8" }
      - { name: outcome_text, type: text, required: true, constraints: "the same document the command line tool writes, without the final newline" }
    constraints:
      - "The bridge has no state between calls."
      - "A call that traps is not a BridgeCall outcome: the viewer's guard handles it (U1, NFR10.12)."
    relationships:
      - { to: ContractError, kind: returns, cardinality: "0..1" }
      - { to: GridResult, kind: returns, cardinality: "0..1" }

  - name: SurfaceEquivalenceCase
    description: One raw input (text or bytes) with the one outcome every surface must give for it. It is the unit of the cross-surface verification this unit owns.
    owner: CrossSurfaceVerification
    attributes:
      - { name: name, type: text, required: true, unique: true }
      - { name: input, type: bytes or text, required: true }
      - { name: expected, type: ContractError or GridResult, required: true }
      - { name: applies_to, type: list of surfaces, required: true, allowed: [library, command line, bridge], defaults: "all three; the invalid UTF-8 case omits the bridge (rule BR4.2)" }
    constraints:
      - "The expected outcome is the committed raw fixture of `fixtures/raw/` where one exists; for the cases built in the test (the generated oversized request and tempo 121) it is the library's own answer, or the contract's stated error for the oversized request. Nothing here recomputes a committed fixture."
    relationships:
      - { to: ContractError, kind: expects, cardinality: "0..1" }

  - name: ContractError
    description: The structured error of the contract (U1 and U2). U3 adds one rule name under the existing code `malformed-request`.
    owner: GridContract
    attributes:
      - { name: code, type: text, required: true }
      - { name: rule, type: text, required: false, constraints: "for malformed-request: empty-input, not-utf-8, not-json, duplicate-key, not-an-object and, new in U3, unexpected-argument" }
      - { name: message, type: text, required: true, constraints: "plain text" }
    constraints:
      - "`unexpected-argument` is a rule under `malformed-request`, not a new code; the command line tool is the only surface that returns it."
    relationships: []
```

## Entity summary

| Entity | Owner | What it is |
|--------|-------|------------|
| `CommandLineInvocation` | `CommandLineTool` | One program run: arguments, input bytes, two output streams, exit code |
| `CommandLineOutcome` | `CommandLineTool` | The decision (success, request failure, internal failure) and its exit code |
| `BridgeCall` | `BrowserBridge` | One text in, one outcome document out; no state |
| `SurfaceEquivalenceCase` | cross-surface verification (U3 for errors, U4 for the success matrix) | A raw input with its one expected outcome and the surfaces it applies to |
| `ContractError` | `GridContract` (U1, U2) | Unchanged, except one new rule name, `unexpected-argument` |
