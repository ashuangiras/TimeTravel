# Scalability Design — u1-walking-skeleton

U1 has no scaling architecture, because its work is bounded by its support check and runs in one local call. This file records the bounds, the single-latest rule in the viewer and what later units take over, so nothing is implied.

## Sources

- **NR** `../nfr-requirements/scalability-requirements.md` and `traceability.json` (the handoffs).
- **NDQ** `nfr-design-questions.md` (the settled design stance).
- **CS** `../../../inception/contract-design/contract-summary.md`: the limits table.
- **FD** `../functional-design/functional-spec.md`: the submission numbering and the stale-request rule.
- **UW** `../../../inception/units-generation/unit-of-work.md`.

## Design

| ID | Design | Source |
|----|--------|--------|
| NFR3.6 | Work is bounded by construction: the support check admits only the one-bar request (divisions 5 and 6) and the two-bar request (divisions 2 to 6), so a result is at most a few hundred positions. The check runs before any timeline arithmetic; everything else returns `not-yet-supported`. | NR NFR3.6 |
| NFR3.7 | The two narrow limits run on the supplied text and list before any normalizing and before the support check, tempo digits first and then the divisions count, so over-long tempo text and a 65-entry divisions list are refused without any timeline work. The cost is linear in the size-capped input. | NR NFR3.7, CS |
| NFR10.10 | The engine is stateless: each call takes a request and returns a result or an error, and nothing is kept between calls, so any number of calls in any order give the same answers. In the viewer, submissions are numbered, only the newest may change the displayed grid or status, and an older answer is ignored. | NR NFR10.10, FD |
| NFR2.3 | The engine's parts (exact arithmetic, range resolution, subdivision generation) are written in general form behind the support check, so U2 widens the supported inputs and U4 adds the tested ranges without rewriting them. | NR NFR2.3 |
| NFR1.4 | Handed to U2 as an entry condition: before the supported range is expanded, a test at the exact-value layer shows that intermediate calculations keep every exact result whose normalized components fit `2^127 − 1`. U1's design leaves the checked operations where U2 can test them directly. | NR NFR1.4 |
| NFR10.11 | Handed to U2 as a test dependency: U1's success fixtures and both limit regressions are plain files that U2 runs unchanged. | NR NFR10.11 |

## Not designed (with the reason)

- Horizontal or vertical scaling, load balancing, partitioning, sharding, queues, auto-scaling and capacity thresholds: nothing here is a service, and the workload does not grow. [NR]
- Parallel computation inside the engine: the work is far below any size where it would help, and it would put thread support on the WebAssembly path. [NDQ]

## Handed to later units

- U2: the remaining limits (10,000 bars, 200,000 positions, 2,048 unavailable-span entries, field limits) with their tests at the public interfaces, the intermediate-arithmetic entry condition (NFR1.4) and the U1 success fixtures and regressions (NFR10.11). [CS] [NR]
- U4: the tested ranges (NFR2.3). [NR]
- U5: viewer behaviour at large ranges (density bands, pointer pan and zoom). [NR]

## Assumptions & Open Questions

- None.
