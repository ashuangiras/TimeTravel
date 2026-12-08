# Cross-unit traceability: TimeTravel contract 0.4

**Verdict: PASS.** `aidlc engine sensor-traceability --stage build-and-test` reports `pass: true`, no uncovered element and no hand-offs. This intent has no Units (a zero-Unit scope), so every row is owned by the stage-level Code Generation run. Files and test names per decision are in `construction/code-generation/traceability.json`.

| ID | Decision | Covered | Built in | Verified by |
|---|---|---|---|---|
| D-1 | `window`: half-open membership by exact time in [0, L); `time` and `nearest-frame` assignment; terminal endpoints ⌈L⌉ and ⌈L + 1/2⌉; 200,000-position cap decided from the count | yes | `crates/timetravel-engine/src/window.rs` | engine `window`, `reference_model`, `agreement`, `matrix` (WI5b), fixtures `window/*`, raw terminal cases |
| D-2 | `count`: distinct exact ticks, available above the cap, equal to the window's position count | yes | `crates/timetravel-engine/src/count.rs` | engine `count`, `reference_model`, `matrix` (WS1), fixtures `count/*` |
| D-3 | `phase` and `unphase`: exact inverses, canonical phase in [0, 1), negative indices, no drift | yes | `crates/timetravel-engine/src/cycle.rs` | engine `cycle` (including the anchor-first regression), `reference_model`, fixtures `phase/*`, `unphase/*` |
| D-4 | `coincidence`: shared anchor, `count` 0 returns the period alone, `unit-mix` | yes | `crates/timetravel-engine/src/coincidence.rs` | engine `coincidence` (including the anchor-first regression), `reference_model`, fixtures `coincidence/*` |
| D-5 | version gating; 0.1 to 0.3 answers unchanged; two changed fixtures; frozen 0.3 record | yes | `crates/timetravel-engine/tests/compat_0_4.rs`, `fixtures/compat/outcomes-0-3.tsv`, `generated-0-3.jsonl` | `compat_0_4`, `compat_0_3`, `compat_0_2`, `compat`, `agreement`, `matrix` |
| D-6 | shared anchor only | yes | `docs/proposals/contract-0.4.md` | contract text; no code beyond D-4 |
| D-7 | new names, rule `unit-mix`, limits `cycles-per-request` and `coincidence-count` | yes | `crates/timetravel-contract/src/limits.rs` | contract `error_matrix`, `vocabulary`, `window` |
| D-8 | `unavailableSpans` of `window` and `count` list only the touched spans | yes | `crates/timetravel-engine/src/window.rs` | engine `window`, fixtures `window-skips-an-unavailable-division` |
| D-9 | instants as a coordinate, a frame or seconds; the name `unphase` | yes | `crates/timetravel-contract/src/request.rs` | contract `window`; engine `cycle` |
| D-10 | whole-frame windows and exact sections; supported-case metadata; `loopFrames` as a timing length | yes | `docs/api.md` | engine `window`, `cycle`, fixtures `window-covering-bar-*`, `window-bar-line-dense-bins-*`, `phase-two-span-cycle-in-2-3-2-3` |
| M-1 | native scheduling-preparation measurement (T1 and T2 apart, B1 misses) | yes | `crates/timetravel-measure/src/schedule_measure.rs` | run by hand; `test-results.md`, `measurements/native-scheduling-0-4.md` (built from `aeaf67a`) |
| M-2 | Node/Wasm bulk measurements, apart from the native results | yes | `measure/batch-wasm-0-4.mjs` | run by hand; `test-results.md`, `measurements/node-wasm-bulk-0-4.md` (bridge from `aeaf67a`, script of `044847d`) |

Build and Test also checked the Code Generation review follow-ups: the anchor-first order is documented (BT-9) and the 200,000-position size wording is corrected (the CLI's trailing newline confirmed by a direct byte count).
