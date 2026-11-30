# Monitoring Design — u1-walking-skeleton

There is no running service to monitor, so there are no alerts, dashboards, log aggregation or tracing. Monitoring for U1 means the **evidence the checkpoint records**: what was measured, what was checked and what is unverified. This file implements the observability design (`../nfr-design/observability-design.md`) on the local environment. The owner chose no telemetry and no verbose mode.

## Sources

- **NDS** `../nfr-design/observability-design.md`, `performance-design.md` and `reliability-design.md`.
- **NR** `../nfr-requirements/observability-requirements.md` and `performance-requirements.md`.
- **IDQ** `infrastructure-design-questions.md` (Q4: full evidence in the AI-DLC unit record, a short summary in `docs/checkpoints/`).
- **TP** `aidlc/spaces/default/memory/team.md` and `project.md` (the 80% floor, the separate targets, not merge gates).

## Metrics & KPIs

These are measured at the U1 checkpoint and recorded. Targets that are not gates are marked.

| Metric | Source | Threshold | Why it matters |
|--------|--------|-----------|----------------|
| Engine request time, native, warm p50 and p95 for the two-bar request | The native timing program (NFR3.2) | Target under 50 ms p95; **not a merge gate** | The typical-request speed target (NFR3). |
| Engine request time through the WebAssembly bridge, warm p50 and p95, including boundary copy and result conversion | The browser measurement page (NFR3.3) | Target under 50 ms p95; **not a merge gate** | The same target, as the viewer will experience it. |
| WebAssembly download and initialization time | The browser measurement page (NFR3.4) | Recorded only | Kept separate from request time. |
| Frames and milliseconds from each Zoom in press to the redraw, and the frame rate computed from them | The frame-rate script, using the draw count of the test and measurement build (NFR4.1) | Target about 60 FPS; **not a merge gate**; a baseline for continuous pan and zoom | The smoothness target, kept separate from engine speed (NFR4). |
| Engine line coverage (engine, `EngineApi`, shared contract, decoder) | `cargo-llvm-cov` in `scripts/check.sh` (NFR8.1, NFR8.6) | At least 80% (**gate**) | The quality floor. |
| Clippy warnings | `scripts/check.sh` lint step (NFR8.2) | Zero (**gate**) | Lint warnings fail the check. |
| Pre-merge result | `scripts/check.sh` (NFR8.3) | Every step passes (**gate**) | Merge only after the checks pass. |
| Acceptance checks: the one-bar cross-surface case; frames 4,000 and 4,800 selectable by click and by keyboard | Automated tests and the manual checklist (NFR8.5) | Each is its own pass or fail line (**gate**, independent of coverage) | The approved acceptance behaviour. |
| Tool and browser versions | The tools' own version commands and the browsers as seen (NFR5.3) | Recorded; an unreached browser is **unverified** | Reproducibility and honest coverage. |

## Alerts

| Alert | Condition | Severity | Routes to |
|-------|-----------|----------|-----------|
| Check step failed | A step of `scripts/check.sh` exits with an error | Blocks the merge | The terminal of whoever ran it, naming the failed step; the developer agent fixes it before the checkpoint. |
| Tool missing or at the wrong version | The environment step of `scripts/check.sh` finds it | Blocks the check | The same terminal, naming the tool and the setup command. |
| Target missed | A measured figure is above 50 ms p95 or below 60 FPS | Information only; not a gate | The checkpoint report, with a proposed fix (NFR3.5, NFR4.2). |

No paging, email or hosted alerting exists or is wanted.

## SLIs / SLOs

There is no service, so there are no service-level objectives. The targets above are measured baselines.

| SLI | SLO target | Measurement window |
|-----|-----------|--------------------|
| Engine p95, native and bridge | Under 50 ms (a target, not an SLO or a gate) | Warm repeated runs at the checkpoint, counts printed |
| Pan and zoom frame rate | About 60 FPS (a target, not an SLO or a gate) | The three Zoom in presses at the checkpoint; panning later |

## Logs & Tracing

- **Logs and tracing:** none. The command line tool writes only its result or one error; the engine writes nothing; the only console write is the failed-start or trapped-call detail from the viewer's bridge-call guard (NFR10.14). [NDS]
- **Dashboards:** none. The evidence is a document.
- **Evidence documents (Q4):** the full report lives in the AI-DLC unit record (the construction folder for U1). A short summary goes in `docs/checkpoints/`, one Markdown file per Bolt, inside that Bolt's squash commit. Both record the checks run, the measured timings, the tool and browser versions, and anything unverified.

| Section of the checkpoint report | Content |
|----------------------------------|---------|
| Checks run | The result of `scripts/check.sh` by step, with the coverage figure and its scope |
| Acceptance | The pass or fail line for each approved acceptance check |
| Measurements | The fixed layout of NFR3.8: what, run counts, p50, p95, machine, browser and version, then separate rows for the 50 ms and 60 FPS targets with a met or missed note and a proposed fix for a miss |
| Versions | Rust, Cargo, the WebAssembly target, Trunk, `wasm-bindgen`, `cargo-llvm-cov`, the LLVM tools component, the resolved Leptos, `serde` and `serde_json`, and each browser |
| Unverified | Browsers or checks not reached, with the reason |
| Open proposals | The four NFR Design proposals pending at this checkpoint |

## Assumptions & Open Questions

- None.
