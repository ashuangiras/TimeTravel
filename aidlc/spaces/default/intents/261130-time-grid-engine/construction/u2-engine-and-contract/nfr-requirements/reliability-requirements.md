# Reliability Requirements — u2-engine-and-contract

What the complete engine must get right every time: exact values, one outcome per request, no panic, and no change to anything U1 already answered. TimeTravel is a local tool, so availability, backup and recovery do not apply; correctness and failure handling are the reliability questions. The detailed IDs extend NFR1 (exactness), NFR2 (consistency and tested range) and NFR10 (determinism and error handling). Each ID is defined once in this unit's six documents; U1's IDs are written "U1 NFRx.y".

## Sources

- **REQ** `../../../inception/requirements-analysis/requirements.md`: NFR1, NFR2, NFR10.
- **CS** `../../../inception/contract-design/contract-summary.md`: exactness rules, the bound `2^127 − 1`, the check order, the error vocabulary.
- **FD** `../functional-design/rules.md`: BR1 (validation), BR5 (exact arithmetic), BR6 (entry point and U1 compatibility).
- **NQ** `nfr-requirements-questions.md`: Q1 (crate), Q4 (reference tests), Q5 (dependencies and failure handling), all answered A.
- **TS** `tech-stack-decisions.md`: the crate (NFR1.7), the reference-model dependency (NFR2.6) and the lints (NFR8.2).
- **U1** `../../u1-walking-skeleton/nfr-requirements/traceability.json`: the handoffs U2 answers (U1 NFR1.4, U1 NFR2.3, U1 NFR10.11).

## Exactness

| ID | Requirement | How it is verified | Source |
|----|-------------|--------------------|--------|
| NFR1.1 | No musical or sample position, length or elapsed time is a floating-point number anywhere in the engine or the contract. The lint that denies floating-point arithmetic stays on for both crates. | The lint in the pre-merge command. | REQ NFR1, FD BR5.5 |
| NFR1.2 | Exact operations reduce common factors before multiplying, so a result is in lowest terms and fits whenever the reduced result fits. The bound `2^127 − 1` is applied to the **reduced result** only. | Exact-value tests: results exactly at the bound are kept and one beyond is refused. | FD BR5.1, BR5.3, NQ Q1 |
| NFR1.3 | When a checked 128-bit step overflows, the operation is repeated in a wider form using the crate chosen in `tech-stack-decisions.md` (NFR1.7) and the result is reduced. The checked 128-bit path stays the fast path, and the wide form never appears outside the exact-arithmetic module. The wide path never divides by zero: every wide division is by a gcd or by a denominator already shown to be positive, and uses the crate's checked division, so the wide path cannot panic. | Direct unit tests of the wide path (no feature needed, so they run in the default test run and count towards coverage); a run of the engine's whole test suite with the `force-wide` harness on (NFR3.5), which must give identical results; the confinement check of NFR10.9. | FD BR5.2, NQ Q1 |
| NFR1.4 | **Entry condition for the wide range.** Before the engine accepts the full range of inputs, exact-value tests show (a) a wide intermediate that reduces to a valid result is **kept**, (b) a reduced result that genuinely exceeds the bound is **refused** as unrepresentable-value, and (c) `EngineApi` maps a supplied boundary error to unrepresentable-value. These tests are written first. | The tests exist, fail before the arithmetic is changed, and pass; the order is recorded in the code summary. | U1 NFR1.4 handoff, FD BR5.3, TP |
| NFR1.5 | The nearest frame is exact: floor(x + 1/2), an exact half going to the later frame (82,687.5 gives 82,688; 24,000/7 gives 3,429). It is separate from range membership. | Exact-value tests with the examples of the Functional Design. | FD BR5.4, BR4.12 |
| NFR1.6 | A position keeps the same exact coordinate and elapsed time in a one-bar request and in a longer one, and two positions that differ in exact value stay distinct even when they map to one frame address. | Tests S3 and AC3.1.4 of the Functional Design. | FD BR3.3, BR4.3 |

## Consistency and the tested range

| ID | Requirement | How it is verified | Source |
|----|-------------|--------------------|--------|
| NFR2.1 | A typed request and the same request decoded from JSON give identical results and identical errors, in the same order, for every value both can hold. | A test that feeds one set of requests through both paths and compares. | FD BR1.7, REQ NFR10 |
| NFR2.2 | A **reference model** written separately from the engine (it uses none of the engine's arithmetic, range or subdivision code) computes the same grid with exact rational arithmetic from the test-only dependency (NFR2.6). The engine's results are compared with it. | The reference model and its comparison tests. | NQ Q4 |
| NFR2.3 | The comparison covers the worked examples of the Functional Design and the full NFR2 matrix: sample rates 44.1, 48, 88.2, 96 and 192 kHz; tempos from 20 to 400 BPM including fractional ones; positions near the origin and hundreds of bars in; and the four agreed meters (4/4, 3/4, 6/8 grouped 3+3 with a dotted-quarter tempo, and 7/8 grouped 2+2+3). The tested range is test coverage, not a limit on accepted values. | The matrix as a table-driven test. | REQ NFR2, NQ Q4 |
| NFR2.4 | The comparison also covers a **seeded, reproducible** set of generated requests. The seed is fixed in the test and printed on failure, and the same set is **materialised as data** (NFR2.5), so other Units can run it without the generator. | The generated test and the data files. | NQ Q4 |
| NFR2.5 | **Handed to U3 and U4.** The worked examples, the NFR2 matrix and the materialised seeded set are stored as shared cases in `fixtures/matrix/`: JSON Lines files (`requests.jsonl`, one request per line, in the contract's request form) with a small manifest recording the seed and how each file was made. **Expected outputs are not stored**: U3 and U4 run each request through the library, the command line tool and the bridge and compare the three outputs byte for byte (the library is the comparison point); U2's own tests compare the library with the reference model. | Recorded as a handoff in `traceability.json`; the files exist at the checkpoint. | NQ Q4, REQ NFR2 |

## Determinism and failure handling

| ID | Requirement | How it is verified | Source |
|----|-------------|--------------------|--------|
| NFR10.1 | Every request ends in exactly one outcome: one result or one error, never a partial result and never silence. | A generated test over valid and invalid requests asserts exactly one outcome. | REQ NFR10, NQ Q5 |
| NFR10.2 | Neither the engine nor the decoder panics. A **seeded, reproducible** set of valid and invalid requests, plus explicit boundary cases for every limit (at the limit and one beyond), is run on **both paths**: through the decoder as raw text (including malformed, truncated, oversized and deeply nested text) and as typed requests. Each gives one result or one structured error. | The generated test and the boundary table. | NQ Q5 |
| NFR10.3 | Input-dependent failure paths are denied by lint in the engine crate (the rules and the way they are scoped are in `tech-stack-decisions.md`, NFR8.2): `unwrap`, `expect`, `panic` and failing indexing are already denied since U1, and **`arithmetic_side_effects` is new**. The pre-merge command fails if one appears in non-test engine code. The decoder in the contract crate keeps its existing lints and is **outside the new arithmetic lint** in U2 (its input is bounded by 1 MiB and it is covered by NFR10.2); extending the lint to the contract crate is left to the owner. | The lint configuration and the pre-merge command. | NQ Q5 |
| NFR10.4 | The first problem found is the one error returned, in the contract's fixed order, and the same bad request always gives the same error. | The validation-order tests of the Functional Design (S16, S17). | CS, FD BR6.2 |
| NFR10.5 | **Every request U1 accepted gets the same result from U2.** U1's answers are observed on the clean U1 build at `17bf5b0` before any engine or contract change; the four success fixtures are frozen by a digest list; both limit regressions and the nesting-depth fixtures stay as raw cases; generated variants (rounding omitted and nearest as separate groups) are compared with the observed answers. The check is part of the pre-merge command. | The compatibility test (rule BR6.5) and its evidence at the checkpoint. | U1 NFR10.11 handoff, FD BR6.4, BR6.5 |
| NFR10.6 | The error texts follow the contract's wording and U1's label function, so the same error reads the same on every surface. | The message tests of the Functional Design (BR6.3). | FD BR6.3 |

## Assumptions & Open Questions

- The seed and the size of the generated sets are chosen in Code Generation so that the whole run stays well within the pre-merge command's time. [assumption]
