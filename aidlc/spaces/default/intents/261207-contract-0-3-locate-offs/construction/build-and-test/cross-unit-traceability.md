# Cross-unit traceability: TimeTravel contract 0.3

**Verdict: PASS.** `aidlc engine sensor-traceability --stage build-and-test` reports `pass: true`, no uncovered element and no hand-offs. This intent has no Units (a zero-Unit scope), so every row is owned by the stage-level Code Generation run.

| ID | Decision | Covered | Built in | Verified by |
|---|---|---|---|---|
| D-1 | quantization is part of `locate` (`divisions`, optional `frameRounding`) | yes | `crates/timetravel-engine/src/timing.rs`, `crates/timetravel-contract/src/decode.rs` | contract and engine `timing`, `reference_model`, fixtures `locate/quantize-*` |
| D-2 | nearest tick by exact distance; a tie goes to the later tick; residual is input time minus tick time, in frames | yes | `crates/timetravel-engine/src/timing.rs` | engine `timing`, `reference_model`, `agreement` |
| D-3 | five offset units, per-item `by`; MIDI ticks and request-wide `by` deferred | yes | `crates/timetravel-contract/src/request.rs` | contract and engine `timing`, `reference_model` |
| D-4 | `before-origin` at `items[i].by`; a bar above 1,010,000 is `bar-number` | yes | `crates/timetravel-contract/src/messages.rs` | `error_matrix`, `timing`, `agreement` |
| D-5 | operations gated to 0.3; 0.1 and 0.2 answers unchanged; `version-99-0` the one changed fixture | yes | `crates/timetravel-contract/src/version.rs` | `compat_0_3`, `compat_0_2`, `compat`, `agreement`, `matrix` |
| D-6 | no request-wide duration in 0.3 | yes | `docs/proposals/contract-0.3.md` | contract `timing` |
| C1 | the 2^127 - 1 bound applies to required reduced outputs only; wide intermediates never refuse | yes | `crates/timetravel-engine/src/exact.rs` | engine `exact`, `timing`, `reference_model` |
| C2 | offset fixture whose source is beyond the bound and whose target fits (span-based and frame-based) | yes | `fixtures/offset/offset-source-beyond-bound-target-fits.json` | engine `timing`, `agreement` on three surfaces |
| C3 | item cap and byte cap kept distinct; valid 6,951-item `offset` batch measured | yes | `measure/batch-wasm-0-3.mjs` | run by hand in Node; figures in `test-results.md` |
| C4 | the 0.9 fixture stays unsupported when 0.4 ships (its supported-version list and message will change then) | yes | `fixtures/raw/unsupported-version-0-9.json` | `compat_0_3`, `agreement` |

Files and test names per decision are in `construction/code-generation/traceability.json`. The Code Generation follow-ups are applied: R-02 (the `locate` item-form message), R-03 (schema validation noted as a one-off check outside `check.sh`), R-04 (compatibility evidence described by the frozen records and specified replays, with the documented exception), and the measured-versus-estimate record of the corrected offset size and batch ceiling.
