# Observability Requirements — u3-surfaces

What the tool and the bridge report about themselves, and what the Bolt records, for Bolt 3 (unit U3). Both surfaces write no log, keep no counter and send nothing anywhere.

## Sources

- **REQ** NFR10 (determinism and error handling), NFR8 (quality gates); **FD** `../functional-design/rules.md` (BR1.2, BR2.x); **U2** observability requirements.

## Requirements

| ID | Requirement | How it is verified | Source |
|----|-------------|--------------------|--------|
| NFR10.11 | Every failure at either surface is the contract's structured error: a code, the rule or limit, and a plain-language message. The tool writes it as the one line on standard error (any text on standard error therefore means a failure); the bridge returns it as the outcome document. Neither surface writes a log, a counter or a trace, and neither sends anything over a network. | The stream assertions and full-document comparisons of NFR2.1; inspection. | REQ NFR10, CS C2 |
| NFR10.12 | The argument refusal says how to run the tool: its message shows `timetravel < request.json` and names no argument value. | The message test of the argument refusal. | FD BR1.2 |
| NFR10.13 | The measurements of NFR3.3 and NFR3.4 of the performance requirements (the tool's p50 and p95, its peak process memory and its response bytes for the typical request and cases c, e, f and g), with the machine, the macOS version, the Rust version, the number of warm-up and measured runs and how each figure was read, are recorded in the Bolt's checkpoint evidence, in the same fixed report layout U2 used, and summarised in `docs/checkpoints/`. The figures are also added to the expected-size note of the README with their date and method. | The evidence file in the unit record, the short summary in `docs/checkpoints/` and the README. | NQ Q1, B2 decision |
| NFR8.1 | Each step of `bash scripts/check.sh` prints its own time and the total, and names the step that failed (added in U2's Infrastructure Design); U3's new tests run inside the existing test step and add no step. | The pre-merge command's output. | U2 infrastructure design (check.sh step timing) |

## Assumptions & Open Questions

- A flag or setting that makes the tool verbose is not added: the contract says the tool has none. [CS C2]
