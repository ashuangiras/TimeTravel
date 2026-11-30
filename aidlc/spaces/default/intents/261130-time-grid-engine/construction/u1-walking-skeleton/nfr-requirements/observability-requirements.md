# Observability Requirements — u1-walking-skeleton

TimeTravel is a local tool with no service to watch, so U1 has no monitoring, tracing or alerting. What it needs is that every failure is visible to the person using it, and that the measurements and tested versions are recorded as evidence. The owner chose no telemetry and no verbose mode.

## Sources

- **REQ** `../../../inception/requirements-analysis/requirements.md`: NFR3, NFR4, NFR5 (what is measured and recorded) and NFR10 (specific errors).
- **CS** `../../../inception/contract-design/contract-summary.md`: the error shape and the stream rules.
- **NQ** `nfr-requirements-questions.md`: Q1 (measurements), Q2 (coverage versions) and Q5 (no telemetry, no verbose CLI mode).
- **DP** `../../../inception/delivery-planning/bolt-plan.md`: the checkpoint demo and what is recorded.

## Requirements

| ID | Requirement | How it is verified | Source |
|----|-------------|--------------------|--------|
| NFR10.14 | No logging, telemetry, analytics or verbose mode is added to the engine, the command line tool or the viewer. The one permitted output beyond results and errors is the viewer writing the detail of a failed WebAssembly start or trapped call to the browser console (NFR10.12); no other console output is allowed. The command line tool writes only the result to standard output or one error to standard error. | A check of the command line tool's streams, a review that no logging dependency is present, and a viewer test that only those failures write to the console. | NQ Q5 |
| NFR10.15 | The viewer shows every engine error in the status line, message first and code second, as text. Internal detail (for a failed WebAssembly start or trapped call) goes only to the browser console. | Viewer tests and the manual checklist. | NQ Q5, CS |
| NFR3.8 | The checkpoint report records, for each measurement: what was measured, the number of warm-up and measured runs, the p50 and p95 times, the machine and the browser with its version. The 50 ms and 60 FPS targets are shown in separate rows with a met or missed note and, for a miss, a proposed fix. | The checkpoint report. | NQ Q1, REQ NFR3, NFR4 |
| NFR5.3 | The versions actually used or tested are recorded at the checkpoint: Rust, Cargo, the WebAssembly target, Trunk, `wasm-bindgen`, Leptos, `serde`, `serde_json`, `cargo-llvm-cov`, the LLVM tools component, and each browser tested. Untested browsers are marked unverified. | The checkpoint report and the external dependency map's version column. | NQ Q2, REQ NFR5 |
| NFR8.6 | The pre-merge command prints the engine line-coverage percentage and fails below 80%, so the result is visible each time it runs. | Running the command at the checkpoint. | NQ Q2, REQ NFR8 |

## What does not apply

- Dashboards, alerts, distributed tracing and SLI or SLO definitions: there is no service. [REQ NFR9]

## Assumptions & Open Questions

- None.
