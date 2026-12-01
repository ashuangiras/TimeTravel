# Scalability Design — u2-engine-and-contract

How the engine keeps work and memory proportional to the answer and refuses oversized requests early. There are no servers or users to scale.

## Sources

- **NR** `../nfr-requirements/scalability-requirements.md`.
- **NDQ** `nfr-design-questions.md`: Q3 (test data under about 2 MB).
- **FD** `../functional-design/rules.md`: BR4.2, BR4.7, BR4.9, BR4.10.

## Design

| ID | Design | Source |
|----|--------|--------|
| NFR3.10 | Work is proportional to the answer: one pattern per distinct group size, then placement per bar. The ruler (at most 320,000 beat-span entries) and the positions (at most 200,000) are the only large allocations. | NR NFR3.10 |
| NFR3.11 | Refusal before expansion: the pattern builds (and their counts) happen first, the weighted total is compared with 200,000 after every entry, and only a request that passes is expanded. A refused request allocates no position list. | NR NFR3.11 |
| NFR3.12 | Each contract limit is a named constant supplied by `EngineApi` to the checking block, tested at the limit and one beyond (S14, S15, S19). No limit changes in U2. | NR NFR3.12 |
| NFR3.13 | Sizes are measured, not limited: the encoded response bytes and peak native memory for cases c, d, e, f; through the bridge, response bytes and WebAssembly linear memory (read from the module's memory after the call) reported apart from whole-browser memory. | NR NFR3.13 |
| NFR3.14 | The pair 10,000 bars 4/4 division 5 (accepted, exactly 200,000) and division 6 (refused, 240,000) is a library-level test, then carried into U3 and U4. | NR NFR3.14 |
| NFR3.15 | After the figures exist, one step of Code Generation writes them as expected sizes into the contract summary (a note under the limits) and the README, with date, machine and method; the checkpoint evidence lists the lines added. | NR NFR3.15 |
| NFR3.16 | If a figure looks unsafe for the browser, the report proposes a fix (for example a smaller viewer bar limit N) and no limit is added. | NR NFR3.16 |
| NFR3.17 | The figures go to U5's browser design (limit N before B5) and U8's README. | NR NFR3.17 |
| NFR2.5 | **Committed test data stays under about 2 MB** (owner decision, Q3): the compatibility records and `fixtures/matrix/` (JSON Lines requests, one per line, plus a manifest with the generation command, seed and case counts). Expected outputs are **not stored**: tests generate them with the reference model, and U3 and U4 compare the three surfaces with each other. The U1 fixtures are preserved except the three superseded raw cases that BR6.5 replaces (`not-yet-supported-tempo-121`, `not-yet-supported-frame-rounding-floor`, `large-integer-sample-rate`), which are listed in the code summary with their new expected results; the four success fixtures, both limit regressions and the nesting-depth fixtures stay unchanged. A check in the pre-merge command counts the bytes of all files under `fixtures/` and fails above 2,000,000 bytes. | NDQ Q3, NR NFR2.5 |

## Assumptions & Open Questions

- The exact set sizes of the matrix are chosen in Code Generation to fit both the 2 MB data aim and the five-minute run aim. [NDQ Q2, Q3]
