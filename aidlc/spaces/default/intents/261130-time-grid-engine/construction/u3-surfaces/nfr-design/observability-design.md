# Observability Design — u3-surfaces

What the tool and the bridge report about themselves, and what the Bolt records. Neither surface writes a log, keeps a counter or sends anything. Decisions are numbered OD1 to OD4.

## Sources

- **NR** `../nfr-requirements/observability-requirements.md` (NFR10.11, NFR10.12, NFR10.13, NFR8.1); `../nfr-requirements/tech-stack-decisions.md` (NFR8.2).
- **FD** `../functional-design/rules.md` (BR1.2, BR2.x); **U2** observability design.

## Decisions

| ID | Decision | Serves |
|----|----------|--------|
| OD1 | **The error is the only signal.** Every failure is the contract's structured error (code, rule or limit, plain message): one line on standard error from the tool (so any text on standard error means failure), the outcome document from the bridge. No log, counter, trace, verbose flag or network call is added. | NFR10.11 |
| OD2 | **The argument message teaches the invocation**: it shows `timetravel < request.json` and names no argument value. A message test asserts both. | NFR10.12 |
| OD3 | **Measurement is evidence, not telemetry.** The `cli_measure` report (p50, p95, run counts, peak memory, response bytes per case, machine, macOS, Rust, build, how each figure was read) is written into the Bolt's checkpoint evidence in the U2 layout, summarised in `docs/checkpoints/`, and its figures are added to the README's expected-size note with date and method. | NFR10.13 |
| OD4 | **Pre-merge visibility.** `scripts/check.sh` keeps printing each step's time and the total and naming the failed step; U3's tests run inside the existing test step and add no step, so the output layout is unchanged. | NFR8.1, NFR8.2 |

## Assumptions & Open Questions

- No flag or setting makes the tool verbose; the contract says it has none. [CS C2]
