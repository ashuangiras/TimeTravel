# Scalability Requirements — u2-engine-and-contract

How the engine behaves as requests grow, up to the contract's limits. TimeTravel is a single-user local tool, so there are no users, tenants or servers to scale; "scalability" here means that the work and the memory an accepted request needs follow the size of its answer and never the size of the range it asks about, and that a request that is too big is refused before it costs anything. The detailed IDs extend NFR3 (resource use) and NFR10 (error handling).

## Sources

- **REQ** `../../../inception/requirements-analysis/requirements.md`: NFR3, NFR10.
- **CS** `../../../inception/contract-design/contract-summary.md`: the limits table (200,000 positions, 10,000 bars, 64 divisions, division 1,000,000), the ruler bound (at most 320,000 beat-span entries) and the unavailable-span bound (2,048).
- **FD** `../functional-design/rules.md`: BR4.2 (one pattern per group size), BR4.9 (the size guard before expansion), BR4.10 (patterns placed at each bar's offset).
- **NQ** `nfr-requirements-questions.md`: Q3 (response size and memory, answered A).
- **PR** `performance-requirements.md`: the measured cases a to g (NFR3.4).

## Requirements

| ID | Requirement | How it is verified | Source |
|----|-------------|--------------------|--------|
| NFR3.10 | The work for an accepted request is proportional to the size of its answer (positions, ruler entries, unavailable spans), not to the number of frames in the range. A range of a million frames with no divisions costs the ruler only. | A test and the measurement of cases (d) and (e) of NFR3.4. | REQ NFR3, FD BR4.2 |
| NFR3.11 | A request over the 200,000-position limit is refused **before** the positions are expanded, and the work spent before the refusal is bounded: each distinct pattern stops as soon as the weighted total passes the limit, so at most about 200,001 pattern entries are produced for a refused request, however many bars or divisions were asked for. | Tests with the refused cases of the Functional Design (S19), including the four-equal-span case whose first refused total is 200,004; a check that no position list is allocated for a refused request. | FD BR4.9, NQ Q2 |
| NFR3.12 | The contract limits stay unchanged in U2: 1 MiB request, 64 divisions, division 1,000,000, 200,000 positions, 10,000 bars, start bar 1,000,000, 2,048 unavailable-span entries. Each is tested at the limit and one beyond. | The limit tests of the Functional Design (S14, S15, S19). | CS, FD |
| NFR3.13 | The size of the largest answers is **measured and recorded**, not limited. For the cases **(c) 200,000 positions alone, (e) the largest ruler, and (f) both together** (10,000 bars with 200,000 positions) of NFR3.4, and for (d) the 4/4 ruler, the encoded response bytes and the peak native process memory are recorded natively; through the bridge, the response bytes and the WebAssembly linear memory after the call are recorded and reported **separately** from whole-browser memory. Case (g), the refused request, is measured for speed only (NFR3.4); its error answer is small. | The checkpoint report, with the machine, the browser and its version, and how each figure was read. | NQ Q3 |
| NFR3.14 | The combined maximum-size case is fixed: **10,000 bars in 4/4 grouped 1+1+1+1 at 120 quarter-note BPM and 48 kHz with division 5** produces exactly 200,000 positions and is accepted; the same request with division 6 produces 240,000 and is rejected for size. Both are automated tests of the engine. | Two tests at the library level; the same pair is run through the cross-surface checks of U3 and U4. | NQ Q3 |
| NFR3.15 | The measured figures are written into the documents as **expected sizes**: the contract summary (a short note under its limits) and the README each state the response bytes and the memory measured for cases (c), (d), (e) and (f), with the date, the machine and how they were read. This is a step of U2's Code Generation, done once the figures exist, and the checkpoint evidence lists the lines added to each document. | A check at the checkpoint that both documents carry the figures. | NQ Q3 (option A) |
| NFR3.16 | If a measured figure looks unsafe for the browser (for example a response or memory use that the bridge cannot hold), U2 does not add a limit; it records the figure and proposes a fix for the owner's decision, such as a smaller bar limit N for the viewer, which is decided in browser design. | The checkpoint report. | NQ Q3 |
| NFR3.17 | **Handed to U5 and U8.** The recorded sizes go to U5, whose browser design must settle the viewer's bar-count limit N before B5 needs it, and to U8, which completes the README. | Recorded as a handoff in `traceability.json`. | NQ Q3, REQ |

## Assumptions & Open Questions

- The sizes of the largest answers are not known yet; the figures recorded at the U2 checkpoint will show whether any browser-side fix is needed. [NQ Q3]
- The viewer's bar-count limit N stays open for browser design and must be settled before B5. [REQ]
