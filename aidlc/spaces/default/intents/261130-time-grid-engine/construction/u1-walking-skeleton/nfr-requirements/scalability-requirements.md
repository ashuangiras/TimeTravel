# Scalability Requirements — u1-walking-skeleton

U1 answers two small, fixed requests, so it has no load, growth or capacity targets of its own. This file records what is bounded in U1 and what the later units take over, so nothing is left implied.

## Sources

- **REQ** `../../../inception/requirements-analysis/requirements.md`: NFR2 (tested range), NFR3 (typical request), NFR10 (determinism).
- **CS** `../../../inception/contract-design/contract-summary.md`: the limits table (1 MiB request, 10,000 bars, 200,000 positions, 2,048 unavailable-span entries, `2^127 − 1` exact bound).
- **UW** `../../../inception/units-generation/unit-of-work.md`: U1 enforces only the decoder checks and two narrow limits; U2 completes the limits.
- **NQ** `nfr-requirements-questions.md`: the settled list (scale starts in U2) and Q3 (the arithmetic carry-forward).

## Requirements

| ID | Requirement | How it is verified | Source |
|----|-------------|--------------------|--------|
| NFR3.6 | U1's workload is bounded by its support check: only the one-bar request with divisions 5 and 6 and the two-bar request with divisions 2 to 6 produce a result, so result size is a few hundred positions at most. No load, throughput or growth target applies. | The support-check fixtures. | REQ NFR3, UW |
| NFR3.7 | The two narrow limits U1 does enforce (the tempo digit limits and the 64-entry divisions limit) hold on the supplied text before any normalizing. | The two limit regressions, kept as raw-input fixtures. | UW, CS |
| NFR2.3 | **Handed to U2 and U4.** The tested range (sample rates 44.1 to 192 kHz, tempos 20 to 400 BPM, four meters, distant bars) is not part of U1. U1's engine parts are written in general form so those tests apply to them without rewriting. | U2 widens the supported inputs; U4 owns the tested-range checks. | REQ NFR2, NQ Q3 |
| NFR1.4 | **Not tested in U1; handed to U2 as an entry condition.** Before U2 broadens the supported range, a test at the exact-value layer shows that every exact result whose normalized components fit `2^127 − 1` is kept through the intermediate steps of a calculation. | A U2 test, run and passing before the supported range is expanded. | NQ Q3, CS |
| NFR10.10 | Concurrency in the viewer is single-latest: only the newest submission may change the displayed grid or status. The engine holds no shared state between requests. | The functional design's submission numbering (verified in viewer tests). | FD, REQ NFR10 |

## Handed to later units

These are also recorded as handoffs in `traceability.json`, so the next unit's NFR Requirements stage inherits them.

- **To U2 (entry condition, NFR1.4):** the intermediate-arithmetic test must pass before U2 expands the supported range. U2's NFR Requirements and its Definition of Done carry it. [NQ Q3]
- **To U2 (test dependency, NFR10.11):** U1's success fixtures and both limit regressions run in U2 with the same results. [CS] [UW]
- **To U2 and U4 (NFR2.3):** the tested range across sample rates, tempos, meters and distant bars. [REQ NFR2]
- The remaining contract limits (10,000 bars, 200,000 positions, 2,048 unavailable-span entries, field limits) and their tests at the public interfaces: U2. [CS] [UW]
- Viewer behaviour at large ranges (density bands, pointer pan and zoom): U5. [REQ]

## Assumptions & Open Questions

- None.
