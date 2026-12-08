# Integration test instructions: TimeTravel contract 0.4

Integration here means agreement across the Rust library (decoded and typed paths), the bridge text entry, the real `timetravel` program and the compiled WebAssembly bridge, run in Node. It is not browser evidence. Strategy: Standard.

## Commands (all run by `bash scripts/check.sh`, except the last two rows)

| What | Command | check.sh step |
|---|---|---|
| Library, CLI, bridge and Wasm agreement: 73 new result fixtures and 38 new raw cases equal their committed files, the two changed raw files, the three frozen records, the replays under 0.4, version gating, the invalid-UTF-8 byte path | `cargo test -p timetravel-cli --locked --test agreement` | 4 and 5 |
| Real-process behaviour of the five new operations (exit codes, stdout, stderr) | `cargo test -p timetravel-cli --locked --test process` | 4 and 5 |
| Dispatcher against the frozen 0.1, 0.2 and 0.3 records, replays, excluded set, prior-version gating | `cargo test -p timetravel-engine --locked --test compat`, `compat_0_2`, `compat_0_3`, `compat_0_4` | 4, 4b, 5 |
| `window`, `count`, `phase`, `unphase`, `coincidence`, exact arithmetic (including the wide path with `--features force-wide`), typed forms, the anchor-first error order | `cargo test -p timetravel-engine --locked --test window`, `count`, `cycle`, `coincidence`, `exact`, `fixtures` | 4, 4b, 5 |
| Contract layer (decoding, messages, limits, vocabulary, fixture parsers) | `cargo test -p timetravel-contract --locked` | 4 and 5 |
| Independent Rust `BigRational` model reproduces all 73 result fixtures and the seeded properties | `cargo test -p timetravel-engine --locked --test reference_model` | 4 and 5 |
| 821-request matrix: 0.1 baseline and the 0.2, 0.3 and 0.4 replays (`operation` omitted and `grid`) on all three surfaces; the seeded 288-request matrix of the five new operations; WI5b (200,000 positions succeed, 200,001 refused) and WS1 (8- and 32-bar windows equal `count`) | `cargo test -p timetravel-cli --locked --test matrix -- --ignored` (17 tests) and `cargo test -p timetravel-engine --locked --test reference_model -- --ignored --exact model_agrees_on_divisions_24000_and_24001` (1 test) | 4c |
| Independent derivation (Python) against brute force and the shipped 0.3 CLI as a read-only oracle | `python3 fixtures/derivation/check_model.py` | by hand (not in check.sh) |
| Large batches through the compiled Wasm bridge (200,000-position window, `count` over a million bars, 10,000-item `phase` and `unphase`, `coincidence` with 16 cycles and 1,000 points, the long timeline read in windows) | build as in `build-instructions.md`, then `node measure/batch-wasm-0-4.mjs target/batch-wasm-0-4/pkg --max-minutes 10` | by hand (not in check.sh); a measurement, with its own pass/fail on equality with an independent recomputation |

## Expected results

- Every test passes; step 4c reports `17 passed` for the matrix command and `1 passed` for the reference model.
- `compat_0_4` shows the 0.1, 0.2 and 0.3 records answered as recorded, with the only differing lines the unsupported-version ones (`version-99-0` in all three records and `unsupported-version-0-9` in the 0.3 record, each equal to its committed new answer listing four versions), the replays equal apart from the `version` field, and the excluded requests (`raw/operation-not-in-0-2` and `raw/operation-not-in-0-3`, which name an operation that 0.4 newly recognizes) unchanged under their own version.
- The Wasm batch script exits 0 only if every result equals its independent BigInt recomputation.

## Test data

Committed under `fixtures/` (`window`, `count`, `phase`, `unphase`, `coincidence`, `raw`, `compat`, and the earlier sets). The frozen records `fixtures/compat/outcomes-0-1.tsv`, `outcomes-0-2.tsv`, `generated-0-2.jsonl`, `outcomes-0-3.tsv` and `generated-0-3.jsonl` must never be regenerated; their SHA-256 values are in `test-results.md`. The 111 new fixtures and the two changed ones are generated only by `fixtures/derivation/generate_fixtures.py` (listed with their hashes in `fixtures/derivation/MANIFEST.sha256`). The large batch requests are generated in memory.

## Not covered here

Real browser behaviour of the rebuilt bridge (the full Chrome viewer suite, browser latency, Safari, Firefox, screen readers) is not run for 0.4 and is recorded as unverified in `test-results.md`. `scripts/check-recorded.sh` runs recorded-mode browser checks in headless Chrome; that is the only browser evidence.
