# Observability Design — u1-walking-skeleton

U1 has no service to watch, so there are no metrics, structured logs, traces, alerts or dashboards. What it has is **visible failures** and **recorded evidence**. The owner chose no telemetry and no verbose mode.

## Sources

- **NR** `../nfr-requirements/observability-requirements.md` and `tech-stack-decisions.md`.
- **NDQ** `nfr-design-questions.md` (Q1, Q3) and the NFR Requirements answers Q1, Q2 and Q5.
- **CS** `../../../inception/contract-design/contract-summary.md`: the error shape and the stream rules.
- **FD** `../functional-design/rules.md`: BR6.1 (message first, code second).
- **DP** `../../../inception/delivery-planning/bolt-plan.md`: what the checkpoint records.

## Output channels

| Surface | What it may output | Nothing else |
|---------|--------------------|--------------|
| Command line tool | One result on standard output, or one error on standard error | No logging, no verbose flag, no progress text, no default panic text |
| Engine, contract, decoder | Nothing (they return values) | No printing, no logging |
| Browser bridge | The result text or the error text it returns | No console output |
| Viewer | The status line (message first, code second), the inspector, and the console write described below | No other console output; no telemetry or analytics request |

## Design

| ID | Design | Source |
|----|--------|--------|
| NFR10.14 | There is no logging library in any dependency list. The one permitted write beyond results and errors is the detail of a failed WebAssembly start or trapped call to the browser console, made by the bridge-call guard (`reliability-design.md`, NFR10.12). A viewer test checks that normal operation and ordinary engine errors write nothing to the console and that only those two failures do. | NR NFR10.14, NDQ Q1 |
| NFR10.15 | Every engine error and every internal failure is shown in the status line as text, message first and code second, and is also available to assistive technology as text. Colour is never the only carrier. | NR NFR10.15, FD |
| NFR3.8 | The timing program and the measurement page print one fixed layout: what was measured, warm-up and measured run counts, p50, p95, the machine, and the browser with its version, then a met or missed row for each of the two targets in separate rows. The frame-rate script prints per-press and overall figures in its own rows. The developer agent pastes these unchanged into the checkpoint report, with a proposed fix for any miss. | NR NFR3.8, NDQ Q3 |
| NFR5.3 | The checkpoint report has a **versions** section, filled in from the tools' own version commands (Rust, Cargo, the WebAssembly target, Trunk, `wasm-bindgen`, `cargo-llvm-cov`, the LLVM tools component), the resolved Leptos, `serde` and `serde_json` versions from the lock file, and each browser's version as seen. A browser not reached is marked **unverified**. | NR NFR5.3 |
| NFR8.6 | The local pre-merge command prints the engine line-coverage percentage, with the scope named (engine, `EngineApi`, shared contract, decoder), and fails below 80%. | NR NFR8.6, NDQ Q4 |

## Not designed (with the reason)

- Metrics collection, structured logging, distributed tracing, correlation identifiers, alerting rules, escalation, dashboards, and SLI or SLO tracking: there is no running service, and the owner chose no telemetry. [NR]

## Assumptions & Open Questions

- Where the checkpoint report is stored is decided in Code Generation. [NR]
