# Scalability Design — u3-surfaces

How the tool and the bridge behave as requests and results grow. U3 adds no limit, no windowing and no work proportional to anything. Decisions are numbered SD1 to SD4.

## Sources

- **NR** `../nfr-requirements/scalability-requirements.md` (NFR3.7 to NFR3.10), `../nfr-requirements/performance-requirements.md`; **NDQ** Q3 A.
- **FD** `../functional-design/rules.md` (BR2.1, BR2.3, BR3.2); **U2** `../../u2-engine-and-contract/nfr-design/scalability-design.md` and the B2 size findings (54 to 60 MB at the position limit).

## Decisions

| ID | Decision | Serves |
|----|----------|--------|
| SD1 | **Bounded input, no state.** The tool holds at most 1,048,576 bytes plus one of input; the bridge refuses over-cap text by UTF-8 length before decoding. Neither keeps anything between requests, so concurrent or repeated use has no shared state to grow. | NFR3.7 |
| SD2 | **Whole result built before the first byte is written** stays (U1 decision, BR2.1). A large result is therefore held as text while the result structure it came from is still alive; the peak is **measured, not capped** (performance design PD6) and reported separately from the engine's and the bridge's figures. U3 does not stream. | NFR3.8 |
| SD3 | **The 200,000-position limit stays.** The bridge returns what the engine returns; bounded windows and the viewer's request budget are B5's design. A handoff to U5 is recorded in `traceability.json`. | NFR3.9 |
| SD4 | **Size refusal stays cheap.** A request over 200,000 positions is refused by the engine before any position is built (U2), so the tool and the bridge answer it with one small error document; case g in the new measurement shows it. | NFR3.10 |

## Resource use of the new test and measurement code

| Item | Design | Bound |
|------|--------|-------|
| Broken-pipe test (NFR10.9) | Case d (10,000 bars of 4/4, about 8.4 MB), asserted over 1 MiB first | The tool holds tens of megabytes; the test reads one byte |
| `cli_measure` | Reader threads keep a tally, never the result | Two 64 KiB buffers plus the request text |
| Pre-merge command | No measurement in `scripts/check.sh`; the new tests are small | The run stays about five minutes |

## Assumptions & Open Questions

- Writing a large result to a slow consumer is bounded by the consumer; a closed pipe is an I/O failure (exit 1, the stated exception). [FD BR2.4]
