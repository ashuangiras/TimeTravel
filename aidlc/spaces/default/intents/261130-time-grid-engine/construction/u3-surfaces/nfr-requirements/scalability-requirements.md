# Scalability Requirements — u3-surfaces

How the command line tool and the bridge behave as requests and results grow, for Bolt 3 (unit U3). The contract's limits bound every request; U3 adds no limit and no new work proportional to anything.

## Sources

- **REQ** NFR3 (engine speed), NFR10 (error handling); **FD** `../functional-design/rules.md` (BR2.1: the result is built before it is written; BR3.2); **NQ** Q1; **U2** `../../u2-engine-and-contract/nfr-requirements/scalability-requirements.md` and the B2 size findings (a result at the position limit is 54 to 60 MB of text, about 250 MiB of WebAssembly memory).

## Requirements

| ID | Requirement | How it is verified | Source |
|----|-------------|--------------------|--------|
| NFR3.7 | The input a surface accepts is bounded: the tool holds at most 1,048,576 bytes plus one of input, and the bridge receives at most that many bytes of text before refusing. Neither surface keeps anything between requests. | The boundary cases of BR4.2; inspection (no state in either surface). | FD BR2.3, BR3.2 |
| NFR3.8 | The tool builds the **whole result text before writing the first byte** (a decision of U1, kept), so a large result is held in memory as text, and the result structure it was built from is still alive while the text is produced; U3 does **not** change this to streaming. The memory this costs is **measured, not capped**: the peak memory of the tool process is recorded for the typical request and cases c, e, f and g (NFR3.4 of the performance requirements), reported separately from the engine's and the bridge's figures. | The checkpoint report. | NQ Q1, FD BR2.4 |
| NFR3.9 | The 200,000-position limit stays. A result near it is 54 to 60 MB of text, too large for routine viewer interaction; the viewer's bounded windows and its request budget are designed in B5, and the bridge returns what the engine returns, unchanged. U3 adds no windowing to the tool or the bridge. | Recorded as a handoff to U5 in `traceability.json`. | B2 checkpoint decision |
| NFR3.10 | A request refused for size (over 200,000 positions) is refused before any position is built (U2), so the tool and the bridge answer it in milliseconds and with a small error document. | U2's case g measurement and the tool's case g measurement (NFR3.3 of the performance requirements). | U2 NFR3.11 |

## Assumptions & Open Questions

- Writing a large result to a slow consumer is bounded by the consumer: the tool blocks on the write, and a closed pipe is an I/O failure (exit 1, the stated exception). [FD BR2.4]
