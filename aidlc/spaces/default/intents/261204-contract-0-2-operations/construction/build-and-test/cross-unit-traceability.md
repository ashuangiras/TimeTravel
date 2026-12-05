# Cross-unit traceability: TimeTravel contract 0.2

**Verdict: PASS.** `aidlc engine sensor-traceability --stage build-and-test` reports no uncovered element and no hand-offs. This intent has no Units (a zero-Unit scope), so every row is owned by the stage-level Code Generation run.

| ID | Decision | Covered | Built in | Verified by |
|---|---|---|---|---|
| D1 | optional `operation`, default `grid`; 0.1 refuses the field | yes | `crates/timetravel-contract/src/decode.rs` | `compat_0_2` (0.1 request with `operation`), `agreement` |
| D2 | identified supported version in the error; 0.1 before identification | yes | `crates/timetravel-contract/src/error.rs` | `compat_0_2` (`version-99-0` apart), contract `operations` |
| D4 | exact results; only a reduced output above 2^127 - 1 is refused | yes | `crates/timetravel-engine/src/operations.rs` | RS5 in engine `operations`, `agreement` |
| D5 | all-or-nothing batches, first failing item | yes | `crates/timetravel-engine/src/api.rs` | engine and contract `operations`, raw fixtures on three surfaces |
| D10 | canonical decimal text; unreduced fractions accepted, reduced returned | yes | `crates/timetravel-contract/src/decode.rs` | contract `operations` |
| D11 | 10,000 points, bar 1,010,000, eight rates | yes | `crates/timetravel-contract/src/limits.rs` | 10,001-point request in `agreement` and engine `api`; `measure/batch-wasm.mjs` |
| D13 | shared inverse fixtures; resolve side in 0.2 | yes | `crates/timetravel-engine/tests/inverse.rs` | 20 pairs on Rust, CLI and Wasm |
| R1 | written component above 2^127 - 1 refused at its own field path | yes | `crates/timetravel-engine/src/api.rs` | contract and engine `operations` |
| R2 | contract summary amended in the same squash merge | yes | `.../261130-time-grid-engine/inception/contract-design/contract-summary.md` | three tests that parse the summary |
| R3 | empty `sampleRates` is `allowed-range`; `divisions` always on resolve results; order and repeats kept | yes | `crates/timetravel-engine/src/api.rs` | engine `operations`, `reexpress` fixtures |

Files and test names per decision are in `construction/code-generation/traceability.json`. Closeout items R-01 to R-05 from the Code Generation review are applied: viewer evidence wording, `compat.rs` allowance narrowed to the one `"0.2"` request, counts corrected (123 new tests, 36 new fixture files), the one-off schema check noted, and the viewer worker cap recorded as a constraint.
