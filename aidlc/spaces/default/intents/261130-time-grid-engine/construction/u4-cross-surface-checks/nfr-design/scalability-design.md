# Scalability Design — u4-cross-surface-checks

How the recorded set, the matrix and the committed data grow without surprises. There is no service to scale; the design is about bounds. Detailed IDs are `SC` (this file).

## Sources

- **NR** `../nfr-requirements/scalability-requirements.md` (NFR2.1 to NFR2.5); `performance-requirements.md`.
- **FD** `../functional-design/rules.md` (BR1.2, BR2.2, BR3.2, BR3.3).

## Design decisions

| ID | Decision | Why | Requirements |
|----|----------|-----|--------------|
| SC1 | **The set holds what it is given.** `RecordedSet` has no capacity limit; lookup cost is one key derivation and one map read whatever the number of examples (PD1). U7 will embed the same files with `include_str!`; adding an example adds a file and one text in the caller's list. | NFR2.4. | NFR2.4 |
| SC2 | **The matrix grows by regeneration, and its coverage is checked, not assumed.** `fixtures/matrix/requests.jsonl` stays the single list of requests (plain-text JSON Lines). The test of BR3.2 reads it and checks the sample rates, tempo band, fractional tempos, meters, near-origin and hundreds-of-bars start positions, and division groups still occur, so a regeneration that drops a part of the tested range fails. | NFR2.1. | NFR2.1 |
| SC3 | **Time grows linearly with the number of matrix requests and the matrix is never trimmed to fit.** One process per request on the real program, one Node batch for the bridge. If the time aim is missed the proposal is about cost per request or shared builds (PD7), never fewer requests. | NFR2.2, owner's Q2 decision. | NFR2.2 |
| SC4 | **Committed data is bounded by a test and by step 3c.** A test in the engine crate checks each new recorded file is at most 60,000 bytes (the size is enforced, not intended); step 3c keeps the total at or under 2,000,000 bytes (472,139 bytes today). The regenerate command refuses to write a file over the limit and names the example. | NFR2.3. | NFR2.3 |
| SC5 | **The largest result any check builds is the 24,000/24,001 result** (96,000 positions, about 25 MB, under the 200,000-position limit). The CLI half holds the library's text and one other surface's text at a time; the engine half holds the library's typed result and the model's. It is never committed; the library's and the model's results are never written, and the bridge's answer goes through a scratch file under `target/agreement/` that the test removes (PD4). | NFR2.5. | NFR2.5 |

## Not designed

- Sharding, queues or caches: nothing in U4 serves load.
- A cap on the number of recorded examples.

## Assumptions & Open Questions

- The number of examples may grow in U7; the same bounds (SC4) apply. [assumption]
