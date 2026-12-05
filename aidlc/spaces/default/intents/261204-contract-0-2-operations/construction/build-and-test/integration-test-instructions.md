# Integration test instructions: TimeTravel contract 0.2

Integration here means agreement across the Rust library, the real `timetravel` program and the compiled WebAssembly bridge, run in Node. It is not browser evidence.

## Commands (all run by `bash scripts/check.sh`)

| What | Command | check.sh step |
|---|---|---|
| Library, CLI and Wasm agreement: operation fixtures, frozen baseline, `version-99-0` exception, 20 inverse pairs (resolve side), 0.2 replay with `operation` omitted and `grid`, 0.1 request carrying `operation` | `cargo test -p timetravel-cli --locked --test agreement` | 4 and 5 |
| Real-process behaviour (exit codes, stderr, broken pipe) | `cargo test -p timetravel-cli --locked --test process` | 4 and 5 |
| Dispatcher against the frozen baseline (library) | `cargo test -p timetravel-engine --locked --test compat_0_2` and `--test compat` | 4, 4b, 5 |
| Operations, RS5, error matrix | `cargo test -p timetravel-engine --locked --test operations` and `cargo test -p timetravel-contract --locked --test operations` | 4, 4b (engine), 5 |
| Inverse pairs, resolve side | `cargo test -p timetravel-engine --locked --test inverse` | 4, 4b, 5 |
| 821-request matrix: baseline and 0.2 replays (omitted and `grid`) on all three surfaces, plus the independent model | `cargo test -p timetravel-cli --locked --test matrix -- --ignored` and `cargo test -p timetravel-engine --locked --test reference_model -- --ignored` | 4c |
| 10,000-point, eight-rate batch through the compiled Wasm bridge | build as in `build-instructions.md`, then `node measure/batch-wasm.mjs target/batch-wasm/pkg` | by hand (not in check.sh) |

## Expected results

- Every test passes; step 4c reports `10 passed` for the matrix command.
- `compat_0_2` shows the baseline match, the `version-99-0` exception apart (the unsupported-version baseline set is exactly `{raw/version-99-0}`), and the single `0.2` variant that now succeeds.
- The Wasm batch exits 0 only if all 10,000 points and all 80,000 conversions equal the script's independent BigInt recomputation.

## Test data

Committed under `fixtures/` (`envelope`, `resolve`, `reexpress`, `inverse`, `raw`, `compat`). The baseline `fixtures/compat/outcomes-0-1.tsv` is frozen and must never be regenerated. The 10,000-point requests are generated in memory.

## Not covered here

Real browser behaviour of the rebuilt bridge (Chrome viewer suite, browser latency, Safari, Firefox, screen readers) is not run for 0.2 and is recorded as unverified in `test-results.md`.
