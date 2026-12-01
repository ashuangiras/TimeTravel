# Scalability Requirements — u4-cross-surface-checks

How the checks and the lookup grow, for Bolt 4 (unit U4). There is no service, no load and no stored data. The things that can grow are the number of recorded examples, the size of committed test data, and the size of the matrix a pre-merge run must cover. Every requirement has a detailed ID that extends its inception ID.

## Sources

- **REQ** `../../../inception/requirements-analysis/requirements.md`: NFR2 (tested range), NFR8 (quality gates), NFR9.
- **FD** `../functional-design/rules.md` (BR1.2, BR2.x, BR3.2, BR3.3); **NQ** Q2.

## Requirements

| ID | Requirement | How it is verified | Source |
|----|-------------|--------------------|--------|
| NFR2.1 | The success matrix covers the **tested range of NFR2** at 821 requests (18 worked examples, 400 NFR2, 400 seeded, 3 deliberately refused) and the check that the file still covers the range (BR3.2) fails if a sample rate, a tempo band, a meter, a start-bar position or a division group is dropped. The tested range is test coverage, not a limit on accepted values. | The coverage check of BR3.2. | FD BR3.2, REQ NFR2 |
| NFR2.2 | Cross-surface time grows **linearly** with the number of matrix requests (one process per request on the real program; one batch on the bridge). The matrix is **not shrunk** to meet a time aim (NFR3.5 of the performance requirements). | The step 4c timer; the checkpoint report. | FD BR3.3, NQ Q2 |
| NFR2.3 | The recorded set holds **twelve** new small examples beside the four of U1, each **at most about 60 KB** (enforced by a test), and the committed test data as a whole stays within the agreed aim of **about 2 MB** (472 KB today). A later Bolt that records more examples (or changes a result) regenerates the files with the model and stays inside the same bounds. | The size test; step 3c of `scripts/check.sh`. | FD BR1.2, project aim |
| NFR2.4 | `RecordedSet` holds **at most the examples it is given** and does not cap their number; its lookup cost does not depend on how many examples there are beyond one key derivation and one map read. Duplicate names and duplicate keys are refused at build time. | The lookup tests; the performance requirement NFR3.3. | FD BR2.2 |
| NFR2.5 | The 24,000/24,001 request (96,000 positions, about 25 MB) is the largest result any check builds; it stays under the **200,000-position limit** and is never committed (only the bridge's own answer passes through a scratch file under `target/agreement/`, removed after the comparison). Checks that hold a result of this size hold at most the library's text plus one other surface's text at a time. | The size of the request file; the tests. | NQ Q1, U2 NFR3 |

## Not part of U4

The viewer's request budget and the bar-count limit N are set in B5 (bounded windows); this is the handoff NFR4.1 of the performance requirements and of `traceability.json`.

## Assumptions & Open Questions

- The number of recorded examples may grow in U7 (recorded mode); the same bounds apply. [assumption]
