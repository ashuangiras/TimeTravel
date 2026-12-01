# Entities — u4-cross-surface-checks

The logical model for Bolt 4: the recorded examples, the lookup that finds the one that matches a request, and the automated checks that run recorded, matrix and error cases through all three surfaces. U4 adds no musical entity: requests, results and errors are the ones U1 and U2 defined and U3 completed at the surfaces. What this unit models is the data it keeps and the one lookup it builds.

## Sources

- **UW** `../../../inception/units-generation/unit-of-work.md` (U4) and `unit-of-work-story-map.md`; **US** `../../../inception/user-stories/stories.md` (US6.2: AC6.2.2, AC6.2.3; US6.3 uses what U4 records); **CMP** `../../../inception/domain-design/components.md` (`RecordedResponses`); **CS** `../../../inception/contract-design/contract-summary.md` (C4, H7, the limits table and the rule vocabulary).
- **FDQ** `functional-design-questions.md` (Q1 to Q6, answered); **U2** and **U3** entities (`../../u2-engine-and-contract/functional-design/entities.md`, `../../u3-surfaces/functional-design/entities.md`).

```yaml
# source-of-truth: the entity model for u4-cross-surface-checks
entities:
  - name: RecordedExample
    description: One recorded request with the one outcome expected for it, kept as one JSON file under `fixtures/grid/`. This is the contract's own C4 shape; U4 adds files of it and reads them, it does not change the shape.
    owner: RecordedResponses
    attributes:
      - { name: name, type: text, required: true, unique: true, constraints: "stable; unique across the set" }
      - { name: description, type: text, required: true }
      - { name: request, type: GridRequest (as written), required: true, constraints: "must decode as a contract request; it is written exactly as it would be sent" }
      - { name: expected, type: GridResult or ContractError, required: true, constraints: "for every example U4 adds, a GridResult written by the reference model (rule BR1.3); the four U1 examples keep the results U1 recorded" }
    constraints:
      - "A recorded example is small enough to read: none of the examples U4 adds is larger than about 60 KB (rule BR1.2)."
    relationships:
      - { to: GridRequest, kind: holds, cardinality: "1" }
      - { to: GridResult, kind: holds, cardinality: "0..1" }

  - name: RecordedSet
    description: The set of recorded examples a caller supplies as text, with the lookup over them. Built once; read-only afterwards; no file access and no knowledge of the viewer.
    owner: RecordedResponses
    attributes:
      - { name: examples, type: list of RecordedExample, required: true, constraints: "names unique; keys unique (rule BR2.2)" }
    constraints:
      - "It is built from fixture texts the caller supplies (the tests read the files, the viewer embeds them); building it fails with a RecordedSetError instead of keeping a set that could answer a request with two records."
    relationships:
      - { to: RecordedExample, kind: holds, cardinality: "0..*" }
      - { to: LookupKey, kind: indexes by, cardinality: "1 per example" }

  - name: LookupKey
    description: The form of a request in which two requests are "the same" for the lookup (rule BR2.3). Derived from a GridRequest; never written to a file.
    owner: RecordedResponses
    attributes:
      - { name: version, type: text, required: true }
      - { name: tempo_text, type: text, required: true, constraints: "exactly as supplied: `120.0` and `120` are different keys" }
      - { name: note, type: text, required: true }
      - { name: dotted, type: boolean, required: true, defaults: "false when omitted" }
      - { name: meter, type: two whole numbers, required: true }
      - { name: beat_grouping, type: list of whole numbers, required: true, constraints: "in the order supplied" }
      - { name: sample_rate, type: whole number, required: true }
      - { name: start_bar, type: whole number, required: true }
      - { name: bar_count, type: whole number, required: true }
      - { name: divisions, type: sorted list of whole numbers without duplicates, required: true }
      - { name: frame_rounding, type: text or absent, required: true, constraints: "omitted and `nearest` are different keys" }
    relationships:
      - { to: GridRequest, kind: derived from, cardinality: "1" }

  - name: LookupAnswer
    description: What `lookup` returns for one request: the matching record, or a miss. A miss is a plain value, not a contract error.
    owner: RecordedResponses
    attributes:
      - { name: kind, type: text, required: true, allowed: [found, miss] }
      - { name: record, type: RecordedExample, required: false, constraints: "present only when kind is found" }
    relationships:
      - { to: RecordedExample, kind: returns, cardinality: "0..1" }

  - name: RecordedSetError
    description: Why a set could not be built.
    owner: RecordedResponses
    attributes:
      - { name: kind, type: text, required: true, allowed: [unreadable-example, unkeyable-request, duplicate-name, duplicate-key] }
      - { name: detail, type: text, required: true, constraints: "names the example or examples involved" }
    relationships: []

  - name: MatrixRequest
    description: One line of `fixtures/matrix/requests.jsonl`: a contract request in compact JSON. Its expected outcome is not stored; the library's answer is the comparison point and the three marked refused lines expect `limit-exceeded` on `positions`.
    owner: CrossSurfaceVerification
    attributes:
      - { name: line, type: whole number, required: true, constraints: "1 to 821; named in every failure message" }
      - { name: section, type: text, required: true, allowed: [worked-examples, nfr2-matrix, seeded, deliberately-refused] }
      - { name: text, type: text, required: true }
    relationships: []

  - name: ErrorCase
    description: One raw input (text or bytes) with the one error every surface that can take it must return, in the contract's RawInputCase shape under `fixtures/raw/`. U4 adds cases to the 19 of U1 to U3 so that every documented rule and limit a request can trigger has one.
    owner: CrossSurfaceVerification
    attributes:
      - { name: name, type: text, required: true, unique: true }
      - { name: input, type: text or bytes, required: true }
      - { name: expected, type: ContractError, required: true, constraints: "the full committed error document; its code and its rule or limit name are the case's intended failure (rule BR4.2)" }
    relationships:
      - { to: ContractError, kind: expects, cardinality: "1" }

  - name: SurfaceAgreementRun
    description: One check's run of one case through the surfaces: the library's text, the real program's text and the compiled bridge's text, with the verdict. The unit of every failure message.
    owner: CrossSurfaceVerification
    attributes:
      - { name: case, type: text, required: true, constraints: "the example name, the matrix line number or the error case name" }
      - { name: surfaces, type: list of surfaces, required: true, allowed: [library, command line, bridge], defaults: "all three; the invalid UTF-8 case omits the bridge" }
      - { name: verdict, type: text, required: true, allowed: [agree, differ] }
    relationships:
      - { to: MatrixRequest, kind: runs, cardinality: "0..1" }
      - { to: RecordedExample, kind: runs, cardinality: "0..1" }
      - { to: ErrorCase, kind: runs, cardinality: "0..1" }

  - name: GridRequest
    description: The contract's request (U1, U2). Unchanged.
    owner: GridContract
    attributes: []
    relationships: []

  - name: GridResult
    description: The contract's result (U1, U2). Unchanged.
    owner: GridContract
    attributes: []
    relationships: []

  - name: ContractError
    description: The contract's structured error (U1 to U3). Unchanged.
    owner: GridContract
    attributes: []
    relationships: []
```

## Entity summary

| Entity | Owner | What it is |
|--------|-------|------------|
| `RecordedExample` | `RecordedResponses` | One request and its expected outcome, one file in `fixtures/grid/` (the contract's C4 shape) |
| `RecordedSet` | `RecordedResponses` | The examples a caller supplies as text, with the lookup; no file access |
| `LookupKey` | `RecordedResponses` | The form in which two requests are the same for the lookup |
| `LookupAnswer` | `RecordedResponses` | A found record or a miss |
| `RecordedSetError` | `RecordedResponses` | Why a set could not be built (unreadable, unkeyable request, duplicate name, duplicate key) |
| `MatrixRequest` | cross-surface verification | One of the 821 lines of `fixtures/matrix/requests.jsonl` |
| `ErrorCase` | cross-surface verification | A raw input with its one expected error, in `fixtures/raw/` |
| `SurfaceAgreementRun` | cross-surface verification | One case through the surfaces, with the verdict |
| `GridRequest`, `GridResult`, `ContractError` | `GridContract` | Unchanged |

## Assumptions & Open Questions

- The `RecordedSet` and its lookup live in the contract crate, in a new module (owner's answer, Q3). The module only reads text; the contract crate already depends on `serde_json` for the existing fixture readers. [FDQ Q3]
- The set of examples is listed in `rules.md` BR1.2 by name; the final file names are fixed in Code Generation. [assumption]
