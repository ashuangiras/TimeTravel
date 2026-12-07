# Unit test instructions: TimeTravel contract 0.3

This is zero-Unit, stage-level work, so these commands are scoped to the test targets this work adds or changes. Every command runs as written from the workspace root. Build and Test runs the whole suite and the coverage floor; nothing here replaces it.

## Test strategy

Standard, with the `bugfix` floor (a targeted regression, with the existing suite green) and the project's custom ordering: for the engine and the contract, the exact-value, range-boundary and cross-surface tests are written first and fail before the behaviour exists. About 110 new tests in all (a planning figure; the acceptance checks and the 80% engine coverage floor are the gates).

## Runner readiness (Step 1)

```bash
cargo test --workspace --locked --no-run
wasm-bindgen --version
node --version
```

Expected: the workspace builds its tests, `wasm-bindgen 0.2.130` and Node v26.3.0. The cross-surface tests need the `wasm32-unknown-unknown` target and `wasm-bindgen`, which `bash scripts/setup-tools.sh` installs at the versions in `scripts/tool-versions.env`.

## Per-layer commands

Integration targets, unit tests (`--lib`) and doctests (`--doc`) are separate commands, so a failure names its kind.

| Layer | Command | New or changed tests |
|-------|---------|----------------------|
| Contract, integration: version gate, locate and offset shapes, results, vocabulary, fixture formats | `cargo test -p timetravel-contract --locked --test timing --test operations --test decoder --test error_matrix --test vocabulary --test fixtures_format` | about 32 |
| Contract, unit | `cargo test -p timetravel-contract --locked --lib` | existing |
| Contract, doctests | `cargo test -p timetravel-contract --locked --doc` | existing; the `version.rs` supported-list doctest changes |
| Engine, integration: locate, quantize, offset, inverse pairs, exact helpers, fixtures, 0.1 and 0.2 baselines | `cargo test -p timetravel-engine --locked --test timing --test inverse --test exact --test fixtures --test compat_0_3 --test compat_0_2 --test compat --test operations` | about 50 |
| Engine, integration, wide path forced | `cargo test -p timetravel-engine --features force-wide --locked --test timing --test inverse --test exact --test compat_0_3 --test operations` | the same targets |
| Engine, unit | `cargo test -p timetravel-engine --locked --lib` | existing |
| Engine, doctests | `cargo test -p timetravel-engine --locked --doc` | existing; examples for the new entries |
| CLI and compiled Wasm, integration: agreement | `cargo test -p timetravel-cli --locked --test agreement --test process` | about 20 new |
| CLI, unit (the runner) | `cargo test -p timetravel-cli --locked --lib` | existing |
| CLI, doctests | `cargo test -p timetravel-cli --locked --doc` | existing |
| Bridge, unit | `cargo test -p timetravel-bridge --locked --lib` | 3 changed or new |
| Bridge, doctests | `cargo test -p timetravel-bridge --locked --doc` | existing |
| Matrix, step 4c: the 821 requests on three surfaces against the 0.1 baseline, and the 0.3 replay with `operation` omitted and `grid` | `cargo test -p timetravel-cli --locked --test matrix -- --ignored` | 12 tests (10 existing, 2 new); the count is confirmed against the actual ignored list before the full run |
| Matrix, the model half of the 24,000/24,001 check | `cargo test -p timetravel-engine --locked --test reference_model -- --ignored --exact model_agrees_on_divisions_24000_and_24001` | 1 existing |
| Viewer core still compiles against the contract | `cargo test -p timetravel-viewer-core --locked --no-run` | none (untouched) |

The two matrix commands are the ones step 4c of `scripts/check.sh` runs. Its declared count for the first changes from 10 to 12.

### Baseline and generated files, run on purpose and never by a check

The 0.2 baseline is captured once, on the unchanged tree at 048b583, before any source edit. The test refuses to run on edited sources and refuses to overwrite the files:

```bash
cargo test -p timetravel-engine --locked --test compat_0_3 -- --ignored --exact capture_outcomes_0_2
```

The model writes the success documents on purpose:

```bash
cargo test -p timetravel-engine --locked --test reference_model -- --ignored --exact regenerate_timing_examples
```

### Do the new targets run in the existing local checks? (to be confirmed from the output)

| Local check | What it runs | New targets covered |
|-------------|--------------|---------------------|
| Step 4 | `cargo test --workspace --locked` | every target above except the ignored ones |
| Step 4b | `cargo test -p timetravel-engine --features force-wide --locked` | every engine target, including `timing`, `compat_0_3` |
| Step 4c | the two ignored matrix commands, with declared counts | the two new matrix tests, so the declared count becomes 12 |
| Step 5 | `cargo llvm-cov test` for the contract, engine, CLI, bridge and viewer-core packages | every target above except the ignored ones |

No manifest sets `autotests = false`, so a file under `crates/*/tests/` is a target without being listed. Two one-line edits to `scripts/check.sh` are needed (the matrix count, and the two 0.2 baseline files in the required test data); the checks themselves are unchanged.

To confirm it, list the tests before the full run and compare with the `check.sh` output:

```bash
cargo test --workspace --locked -- --list
cargo test -p timetravel-cli --locked --test matrix -- --ignored --list
```

## What the tests must show

- **The 0.1 baseline is immutable.** `fixtures/compat/outcomes-0-1.tsv` (869 cases, SHA-256 `603067c635e1d3881d8d74e793528001cc1e20bf17d9ab67a0be7cd838231f7d`) is never rewritten. The 0.1 requests through the new dispatcher give answers equal to it on the library, the real CLI process and the compiled Wasm: errors by exact text, results by length and SHA-256. The 821 matrix requests do the same (step 4c).
- **The 0.2 baseline is immutable.** `fixtures/compat/outcomes-0-2.tsv` and `generated-0-2.jsonl` are captured once from the unchanged 048b583 build, carry the git tree hashes of the four crates' sources, and are never rewritten. The 0.2 requests through the 0.3 dispatcher equal them on all three surfaces.
- **The `version-99-0` exception, apart.** The unsupported-version lines of both baselines are enumerated, and the set must be exactly `version-99-0`. Its answer equals the committed new expected response on all three surfaces, and the baseline error with only the supported list and the message sentence changed. Every unsupported version (`"99.0"`, `"0.4"`, `"0.9"`) lists `["0.1","0.2","0.3"]`.
- **Replay under 0.3.** The 16 grid, 2 viewer and 821 matrix requests, and the 0.2 operation requests, with the version rewritten to `0.3` (grid with `operation` omitted and with `grid`), give the baseline answer with only the version changed. Requests naming `locate` or `offset` (operations 0.3 now recognizes; their fields must still validate) are excluded from the rewrite, listed, and verified unchanged under 0.2.
- **Version gating.** 0.1 naming `locate` or `offset` is `unknown-field`; 0.2 naming either keeps the exact 0.2 `allowed-value` error; 0.3 naming `phase` is `allowed-value` with the five-name message; on all three surfaces.
- **Inverse fixtures, locate direction.** All 20 pairs, from each `time` and each `elapsedSeconds`, each as a single-item request and each file as a batch, locate to the pair's coordinate and resolve back, with identical output on the library, the CLI and the compiled Wasm.
- **Wide intermediates.** `offset-source-beyond-bound-target-fits` succeeds with the span-based item (−1/(2^127 − 1) spans) and the frame-based item (−60,000,000,000,000/(2^127 − 1) frames) reaching the same target; `offset-target-beyond-bound` and `locate-output-beyond-bound` refuse at their items.
- **Quantization.** Ties go to the later tick with a negative residual; the result equals a brute-force scan in the model; a nearest tick in bar 1,010,001 is `bar-number`; 64 divisions of 1,000,000 are answered without building a pattern.
- **Agreement.** Every new fixture and every new raw case gives identical output on the three surfaces, equal to its record. Invalid UTF-8 stays tested on the Rust and CLI byte-input paths; the Wasm text interface cannot receive those bytes.

## Coverage

The floor is 80% line coverage on the engine, EngineApi, the shared contract and the decoder (`COVERAGE_PACKAGES` in `scripts/check.sh`), and the approved acceptance checks are required whatever the percentage. Build and Test checks the floor on the full suite with step 5 of `bash scripts/check.sh`. A scoped run does not judge it, and no threshold is changed to make a run pass.

## Mocking and test data

No mocks are used. The CLI runner keeps its injected readers and writers. The reference model in `reference_model.rs` (`BigRational`) is the independent implementation the fixtures are checked against. Fixtures live in `fixtures/locate`, `fixtures/offset` and `fixtures/raw`; the frozen records are `fixtures/compat/outcomes-0-1.tsv` and `outcomes-0-2.tsv`; the 821-request matrix, the grid, viewer, envelope, resolve, reexpress and inverse fixtures are not edited. The seeded generated 0.3 matrix stores its requests and computes its expected output with the model at test time.

## Verification run, outside the unit tests

The 10,000-time `locate` batch and the largest valid `offset` batch under the byte cap, through the compiled Wasm bridge (Step 10), are a measurement run by hand, not a test:

```bash
cargo build -p timetravel-bridge --target wasm32-unknown-unknown --release --locked
wasm-bindgen --target nodejs --no-typescript --out-name timetravel_bridge --out-dir target/batch-wasm-0-3/pkg target/wasm32-unknown-unknown/release/timetravel_bridge.wasm
node measure/batch-wasm-0-3.mjs target/batch-wasm-0-3/pkg
```

The script has a hang guard and a 10-minute limit. It fails unless every item of each request succeeds and equals an independent BigInt recomputation, and unless a request one item over the encoded byte cap is refused with `request-bytes`. It reports, as measured: success, request and response bytes, WebAssembly linear memory before and after, and Node resident memory, apart from each other. The computed sizes (6,757,228 bytes typical `locate`; 2,045,384 bytes for the 6,951-item `offset`; 11,315,577 bytes as a theoretical `offset` bound only) and the inferred memory (about 39 MiB and 12 MiB) are in separate tables. Measured and estimated figures are never in one table. This is Node evidence, not browser evidence.
