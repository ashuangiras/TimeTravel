# Unit test instructions: TimeTravel contract 0.2

This is zero-Unit, stage-level work, so these commands are scoped to the test targets this work adds or changes. Every command runs as written from the workspace root. Build and Test runs the whole suite and the coverage floor; nothing here replaces it.

## Test strategy

Standard, with the `bugfix` floor (a targeted regression, with the existing suite green) and the project's custom ordering: for the engine and the contract, the exact-value, range-boundary and cross-surface tests are written first and fail before the behaviour exists. About 90 new tests in all.

## Runner readiness (Step 1)

```bash
cargo test --workspace --locked --no-run
wasm-bindgen --version
node --version
```

Expected: the workspace builds its tests, `wasm-bindgen 0.2.130` and Node v26.3.0 (recorded from the unchanged tree). The cross-surface tests need the `wasm32-unknown-unknown` target and `wasm-bindgen`, which `bash scripts/setup-tools.sh` installs at the versions in `scripts/tool-versions.env`.

## Per-layer commands

Integration targets, unit tests (`--lib`) and doctests (`--doc`) are separate commands, so a failure names its kind. Each runs as written from the workspace root.

| Layer | Command | New or changed tests |
|-------|---------|----------------------|
| Contract, integration: decoder, vocabulary, matrix, results, fixture formats | `cargo test -p timetravel-contract --locked --test operations --test decoder --test error_matrix --test vocabulary --test fixtures_format` | about 24 |
| Contract, unit | `cargo test -p timetravel-contract --locked --lib` | existing |
| Contract, doctests | `cargo test -p timetravel-contract --locked --doc` | existing; the `version.rs` supported-list doctest changes |
| Engine, integration: operations, RS5, inverse fixtures (library), exact split, fixtures, 0.1 baseline | `cargo test -p timetravel-engine --locked --test operations --test inverse --test exact --test fixtures --test compat_0_2 --test compat` | about 40 |
| Engine, integration, wide path forced | `cargo test -p timetravel-engine --features force-wide --locked --test operations --test inverse --test exact --test compat_0_2` | the same targets |
| Engine, unit | `cargo test -p timetravel-engine --locked --lib` | existing |
| Engine, doctests | `cargo test -p timetravel-engine --locked --doc` | existing; examples for the new entries |
| CLI and compiled Wasm, integration: agreement | `cargo test -p timetravel-cli --locked --test agreement --test process` | about 14 new |
| CLI, unit (the runner) | `cargo test -p timetravel-cli --locked --lib` | existing, unchanged, plus 2 |
| CLI, doctests | `cargo test -p timetravel-cli --locked --doc` | existing |
| Bridge, unit | `cargo test -p timetravel-bridge --locked --lib` | 3 changed or new |
| Bridge, doctests | `cargo test -p timetravel-bridge --locked --doc` | existing |
| Matrix, step 4c: the 821 requests on three surfaces against the baseline, and the 0.2 replay with `operation` omitted and `grid` | `cargo test -p timetravel-cli --locked --test matrix -- --ignored` | 10 tests (7 existing, 3 new) |
| Matrix, the model half of the 24,000/24,001 check | `cargo test -p timetravel-engine --locked --test reference_model -- --ignored --exact model_agrees_on_divisions_24000_and_24001` | 1 existing |
| Viewer core still compiles against the contract | `cargo test -p timetravel-viewer-core --locked --no-run` | none (untouched) |

The two matrix commands are the ones step 4c of `scripts/check.sh` runs. Its declared count for the first changes from 7 to 10.

### Baseline and generated files, run on purpose and never by a check

The 0.1 baseline is captured once, on the unchanged tree, before any source edit. The test refuses to run on edited sources and refuses to overwrite the file:

```bash
cargo test -p timetravel-engine --locked --test compat_0_2 -- --ignored --exact capture_outcomes_0_1
```

The model writes the success documents on purpose:

```bash
cargo test -p timetravel-engine --locked --test reference_model -- --ignored --exact regenerate_operation_examples
```

### Do the new targets run in the existing local checks? (confirmed from the unchanged files, to be shown again in the output)

| Local check | What it runs | New targets covered |
|-------------|--------------|---------------------|
| Step 4 | `cargo test --workspace --locked` | every target above except the ignored ones |
| Step 4b | `cargo test -p timetravel-engine --features force-wide --locked` | every engine target, including `operations`, `inverse`, `compat_0_2` |
| Step 4c | the two ignored matrix commands, with declared counts | the three new matrix tests, so the declared count becomes 10 |
| Step 5 | `cargo llvm-cov test` for the contract, engine, CLI, bridge and viewer-core packages | every target above except the ignored ones |

No manifest sets `autotests = false`, so a file under `crates/*/tests/` is a target without being listed. Two one-line edits to `scripts/check.sh` are needed (the matrix count, and `fixtures/compat/outcomes-0-1.tsv` in the required test data); the checks themselves are unchanged.

To confirm it, list the tests before the full run and compare with the `check.sh` output:

```bash
cargo test --workspace --locked -- --list
cargo test -p timetravel-cli --locked --test matrix -- --ignored --list
```

## What the tests must show

- **The 0.1 baseline is immutable.** `fixtures/compat/outcomes-0-1.tsv` (869 lines) is captured once from the unchanged build (commit 1e5d6a6), carries the git tree hashes of the four crates' sources it came from, and is never rewritten. `baseline_is_the_frozen_0_1_capture` checks its header and line count.
- **Legacy requests through the new dispatcher.** The 29 raw inputs, the 16 grid and 2 viewer requests and the oversized, exact-cap and multibyte over-cap requests give, on the library, the real CLI process and the compiled Wasm, answers equal to the baseline: errors by exact text, results by length and SHA-256. The 821 matrix requests do the same on all three surfaces (step 4c).
- **The version-99-0 exception, apart.** The unsupported-version baseline lines are enumerated, and the set must be exactly `version-99-0`. Its answer equals the committed new expected response on all three surfaces, and the baseline error with only the supported list and the message sentence changed.
- **Replay under 0.2.** The 16 grid, 2 viewer and 821 matrix requests, with the version rewritten to `0.2` and with `operation` omitted and then set to `grid`, give the baseline answer with only the version changed: `0.2` where a version was identified, `0.1` for an error found before it.
- **0.1 and `operation`.** A 0.1 request carrying `operation` is `unknown-field` on all three surfaces, for the raw case and for each grid request with the field added.
- **RS5.** The wide-intermediate resolve request succeeds, with frame 239,999,760,000,000,000,000 and remainder 60,000,000,000,000 / 10,000,000,000,000,000,051, and the beyond-bound twin fails at `points[1]`.
- **Inverse fixtures, resolve side.** All 20 pairs, each as a single-point request and each file as a batch, give the pair's `time` and `elapsedSeconds` on the library, the CLI and the compiled Wasm, with identical output.
- **Agreement.** Every operation fixture, every new raw case and the generated 10,001-point request (`limit-exceeded`, `points-per-request`, never stored) give identical output on the three surfaces, equal to their record.

## Coverage

The floor is 80% line coverage on the engine, EngineApi, the shared contract and the decoder (`COVERAGE_PACKAGES` in `scripts/check.sh`), and the approved acceptance checks are required whatever the percentage. Build and Test checks the floor on the full suite with step 5 of `bash scripts/check.sh`. A Unit-scoped run does not judge it, and no threshold is changed to make a run pass.

## Mocking and test data

No mocks are used. The CLI runner keeps its injected readers and writers. The reference model in `reference_model.rs` (`BigRational`) is the independent implementation the fixtures are checked against. Fixtures live in `fixtures/envelope`, `fixtures/resolve`, `fixtures/reexpress`, `fixtures/inverse` and `fixtures/raw`, with the frozen baseline `fixtures/compat/outcomes-0-1.tsv`; the 821-request matrix, the grid and viewer fixtures are not edited.

## Verification run, outside the unit tests

The 10,000-point, eight-rate batch through the compiled Wasm bridge (Step 10) is a measurement run by hand, not a test. Its commands are:

```bash
cargo build -p timetravel-bridge --target wasm32-unknown-unknown --release --locked
wasm-bindgen --target nodejs --no-typescript --out-name timetravel_bridge --out-dir target/batch-wasm/pkg target/wasm32-unknown-unknown/release/timetravel_bridge.wasm
node measure/batch-wasm.mjs target/batch-wasm/pkg
```

The script generates one `reexpress` request from valid inputs only (every fraction below 1, 10,000 coordinates, eight rates, `nearest`) and fails unless the response has `kind` `reexpress-result`, 10,000 points answering the inputs in order, and exactly eight conversions per point in the request's rate order (80,000 in all), each equal to an independent BigInt recomputation. It reports, as measured: success, request and response bytes, WebAssembly linear memory before and after, and Node resident memory, apart from each other. It reports, as separate tables, the computed valid-input figures (13,002,077 and 2,955,143 response bytes, replacing the earlier estimate whose generator put a fraction of 1 or more on 1,666 of 10,000 points) and the inferred memory (about 53 to 70 MiB). Measured and estimated figures are never in one table.
