# Integration test instructions: TimeTravel contract 0.3

Integration here means agreement across the Rust library, the real `timetravel` program and the compiled WebAssembly bridge, run in Node. It is not browser evidence. Strategy: Standard.

## Commands (all run by `bash scripts/check.sh`)

| What | Command | check.sh step |
|---|---|---|
| Library, CLI and Wasm agreement: 41 new fixtures, 20 inverse pairs (located from `time` and from `elapsedSeconds`, then resolved back), both wide-intermediate offset items, frozen 0.1 and 0.2 records, `version-99-0` exception, version gating | `cargo test -p timetravel-cli --locked --test agreement` | 4 and 5 |
| Real-process behaviour (exit codes, stderr, broken pipe, the new operations) | `cargo test -p timetravel-cli --locked --test process` | 4 and 5 |
| Dispatcher against the frozen 0.1 record (library) | `cargo test -p timetravel-engine --locked --test compat` and `--test compat_0_2` | 4, 4b, 5 |
| Dispatcher against the frozen 0.2 record and the 0.3 replays, version gating | `cargo test -p timetravel-engine --locked --test compat_0_3` | 4, 4b, 5 |
| `locate`, `offset`, exact arithmetic, typed forms, inverse pairs | `cargo test -p timetravel-engine --locked --test timing`, `timing_typed`, `exact`, `inverse` | 4, 4b, 5 |
| Contract layer (decoding, messages, limits, fixtures) | `cargo test -p timetravel-contract --locked --test timing` | 4 and 5 |
| 821-request matrix: 0.1 baseline and the 0.2 and 0.3 replays (`operation` omitted and `grid`) on all three surfaces, plus the independent model | `cargo test -p timetravel-cli --locked --test matrix -- --ignored` (12 tests) and `cargo test -p timetravel-engine --locked --test reference_model -- --ignored` (1 test) | 4c |
| Large batches through the compiled Wasm bridge (`locate` 10,000 times; `offset` 6,951 items; over-cap 6,952 refused) | build as in `build-instructions.md`, then `node measure/batch-wasm-0-3.mjs target/batch-wasm-0-3/pkg --max-minutes 10` | by hand (not in check.sh) |

## Expected results

- Every test passes; step 4c reports `12 passed` for the matrix command and `1 passed` for the reference model.
- `compat_0_3` shows the 0.2 record answered as recorded, `version-99-0` apart (the one changed line of each baseline), the replays equal apart from the `version` field, and the one excluded request (`raw/operation-not-in-0-2`, which names `locate`) unchanged under 0.2.
- The Wasm batch script exits 0 only if every result equals its independent BigInt recomputation.

## Test data

Committed under `fixtures/` (`locate`, `offset`, `raw`, `inverse`, `compat`, and the earlier sets). The frozen records `fixtures/compat/outcomes-0-1.tsv`, `outcomes-0-2.tsv` and `generated-0-2.jsonl` must never be regenerated; their SHA-256 values are in `test-results.md`. The large batch requests are generated in memory.

## Not covered here

Real browser behaviour of the rebuilt bridge (Chrome viewer suite, browser latency, Safari, Firefox, screen readers) is not run for 0.3 and is recorded as unverified in `test-results.md`.
