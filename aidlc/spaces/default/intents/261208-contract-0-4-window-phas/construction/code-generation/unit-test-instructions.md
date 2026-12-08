# Unit test instructions: TimeTravel contract 0.4

This is zero-Unit, stage-level work, so these commands are scoped to the test targets this work adds or changes. Every command runs as written from the workspace root. Build and Test runs the whole suite and the coverage floor; nothing here replaces it.

## Test strategy

Standard, with the `bugfix` floor (a targeted regression, with the existing suite green) and the project's custom ordering: for the engine and the contract, the exact-value, range-boundary and cross-surface tests are written first and fail before the behaviour exists. About 170 new tests in all (a planning figure; the acceptance checks and the 80% engine coverage floor are the gates).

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
| Contract, integration: version gate, the five request shapes, results, vocabulary, fixture formats | `cargo test -p timetravel-contract --locked --test window --test timing --test operations --test decoder --test error_matrix --test vocabulary --test fixtures_format` | about 45 |
| Contract, unit | `cargo test -p timetravel-contract --locked --lib` | existing |
| Contract, doctests | `cargo test -p timetravel-contract --locked --doc` | existing; the `version.rs` supported-list doctest changes |
| Engine, integration: window, count, cycle, coincidence, exact helpers, fixtures, the frozen records | `cargo test -p timetravel-engine --locked --test window --test count --test cycle --test coincidence --test exact --test fixtures --test compat_0_4 --test compat_0_3 --test compat_0_2 --test compat --test operations --test timing --test inverse` | about 90 |
| Engine, integration, wide path forced | `cargo test -p timetravel-engine --features force-wide --locked --test window --test count --test cycle --test coincidence --test exact --test compat_0_4 --test operations` | the same targets |
| Engine, unit | `cargo test -p timetravel-engine --locked --lib` | existing |
| Engine, doctests | `cargo test -p timetravel-engine --locked --doc` | existing; examples for the new entries |
| CLI and compiled Wasm, integration: agreement | `cargo test -p timetravel-cli --locked --test agreement --test process` | about 30 new |
| CLI, unit (the runner) | `cargo test -p timetravel-cli --locked --lib` | existing |
| CLI, doctests | `cargo test -p timetravel-cli --locked --doc` | existing |
| Bridge, unit | `cargo test -p timetravel-bridge --locked --lib` | 3 changed or new |
| Bridge, doctests | `cargo test -p timetravel-bridge --locked --doc` | existing |
| Matrix, step 4c: the 821 requests on three surfaces against the 0.1 baseline, the replays under 0.2, 0.3 and 0.4, and the seeded 0.4 matrix | `cargo test -p timetravel-cli --locked --test matrix -- --ignored` | the declared count (12 at 0.3) plus the new ignored tests; the count is confirmed against the actual ignored list before the full run |
| Matrix, the model half | `cargo test -p timetravel-engine --locked --test reference_model -- --ignored` | existing plus the new model checks |
| Viewer core still compiles against the contract | `cargo test -p timetravel-viewer-core --locked --no-run` | none (untouched) |

The matrix commands are the ones step 4c of `scripts/check.sh` runs.

### Baseline and generated files, run on purpose and never by a check

The 0.3 baseline is captured once, on the unchanged tree at `dc25b11`, before any source edit. The test refuses to run on edited sources and refuses to overwrite the files:

```bash
cargo test -p timetravel-engine --locked --test compat_0_4 -- --ignored --exact capture_outcomes_0_3
```

The fixture files are derived by the independent Python model under `fixtures/derivation/` (not run by any check; see its README). The Rust reference model never writes a fixture; it must reproduce them.

### Do the new targets run in the existing local checks? (to be confirmed from the output)

| Local check | What it runs | New targets covered |
|-------------|--------------|---------------------|
| Step 4 | `cargo test --workspace --locked` | every target above except the ignored ones |
| Step 4b | `cargo test -p timetravel-engine --features force-wide --locked` | every engine target, including `window`, `count`, `cycle`, `coincidence`, `compat_0_4` |
| Step 4c | the ignored matrix commands, with declared counts | the new ignored matrix tests |
| Step 5 | `cargo llvm-cov test` for the contract, engine, CLI, bridge and viewer-core packages | every target above except the ignored ones |

No manifest sets `autotests = false`, so a file under `crates/*/tests/` is a target without being listed. Two one-line edits to `scripts/check.sh` are needed (the matrix count, and the new frozen record files in the required test data); the checks themselves are unchanged. To confirm, list the tests before the full run and compare with the `check.sh` output:

```bash
cargo test --workspace --locked -- --list
cargo test -p timetravel-cli --locked --test matrix -- --ignored --list
```

## What the tests must show

- **The frozen records are immutable.** `outcomes-0-1.tsv` (869 cases, SHA-256 `603067c635e1d3881d8d74e793528001cc1e20bf17d9ab67a0be7cd838231f7d`), `outcomes-0-2.tsv` (`444803b0dfaee1eb824681fad642d96c08451869354e040fc0a954662d403236`), `generated-0-2.jsonl` (`0dd68cc508b1e4351d7d65aad12b01165b3ff7d1f429dfeda9d31d2bc365da62`) and the new 0.3 record never change. The 0.1, 0.2 and 0.3 requests through the 0.4 dispatcher give answers equal to them on native Rust, the real CLI process and the compiled Wasm: errors by exact text, results by length and SHA-256.
- **The two exceptions, apart.** The unsupported-version lines of the records are enumerated and must be exactly `version-99-0` (all records) and `unsupported-version-0-9` (the 0.3 record). Each equals its committed new answer (list `["0.1","0.2","0.3","0.4"]` and the message sentence changed) on all three surfaces; any other unsupported version gets the same list.
- **Replay under 0.4.** The grid, viewer and 821 matrix requests, and the 0.2 and 0.3 operation requests, with the version rewritten to `0.4`, give the record's answer with only the version changed. Requests naming an operation 0.4 newly recognizes are excluded, listed (the excluded set is asserted exactly) and verified unchanged under their own version.
- **Version gating.** 0.1, 0.2 and 0.3 naming a later operation keep their exact errors; 0.4 naming anything else is `allowed-value` with the ten-name message.
- **Window.** Membership by exact time in a half-open interval cut to [0, L), both assignments, adjacent windows tile (including to the endpoint), clipped enumeration equals a brute-force scan, touched unavailable spans only, distinct ticks in one sample are distinct positions, WI3, WI5 against WI5c, and the terminal rule: the last tick retrievable, the endpoints ⌈L⌉ and ⌈L + 1/2⌉ valid, one frame beyond is `bar-number`, on a whole-number L (TA) and a fractional L (TF).
- **Count.** Equals the window's position count for every materializable query; an otherwise valid window above 200,000 positions is refused with `positions` while `count` answers (CT2, CT3, the cap files); shared membership merged.
- **Exact sections.** The covering window [⌊a⌋, ⌈b⌉) with `time`, filtered on exact time, equals a brute-force exact selection (BL3, BL4, seeded); sample-bin scheduling by `nearest-frame` puts the bar-line tick in the bin of its nearest frame (BL1, BL2).
- **Phase and unphase.** Exact inverses over supported inputs in both directions; phase in [0, 1) and never 1; negative cycle indices within the timeline; derived from the exact anchor (UP1 to cycle 1,009,999 with no drift); equal to `offset` of the anchor by (cycle + phase) × length; the metadata only in the supported cases (PH4b).
- **Coincidence.** The period equals a brute-force search; every cycle is at phase 0 at every point; `count` 0 returns the period alone; the anchor is the first occurrence; `unit-mix` and the bounds.
- **Agreement.** Every new fixture and raw case gives identical output on the three surfaces, equal to its record, which was derived independently of the engine. Invalid UTF-8 stays tested on the Rust and CLI byte-input paths; the Wasm text interface cannot receive those bytes.

## Coverage

The floor is 80% line coverage on the engine, EngineApi, the shared contract and the decoder (`COVERAGE_PACKAGES` in `scripts/check.sh`), and the approved acceptance checks are required whatever the percentage. Build and Test checks the floor on the full suite with step 5 of `bash scripts/check.sh`, after `cargo llvm-cov clean --workspace`. A scoped run does not judge it, and no threshold is changed to make a run pass.

## Mocking and test data

No mocks are used. The CLI runner keeps its injected readers and writers. Two independent implementations check the fixtures: the Python exact-fraction model under `fixtures/derivation/` (which derives them) and the Rust `BigRational` model in `reference_model.rs` (which must reproduce them). Fixtures live in `fixtures/window`, `count`, `phase`, `unphase`, `coincidence` and `raw`; the frozen records are in `fixtures/compat/`; the 821-request matrix and the earlier fixtures are not edited (except the two changed raw files). The seeded 0.4 matrix stores its requests and computes its expected output with the Rust model at test time.

## Verification run, outside the unit tests

Two measurement runs, by hand, never gates and never in one report. Both run under the existing hang guards.

```bash
cargo build -p timetravel-measure --release --locked
cargo run -p timetravel-measure --release --locked --bin schedule_measure -- --max-minutes 20
```

The native program (Step 12 A) reports, apart: T1 and T2 for repeated edits, first-window misses at B1 = 1, 2 and 5 ms, the short-window and section workloads, the terminal and cap cases and the 64-value high-divisor `count` workload; each case with its workload, machine, build profile, event counts, sample count, p50, p95, p99 and worst observed time.

```bash
cargo build -p timetravel-bridge --target wasm32-unknown-unknown --release --locked
wasm-bindgen --target nodejs --no-typescript --out-name timetravel_bridge --out-dir target/batch-wasm-0-4/pkg target/wasm32-unknown-unknown/release/timetravel_bridge.wasm
node measure/batch-wasm-0-4.mjs target/batch-wasm-0-4/pkg --max-minutes 10
```

The Node/Wasm script (Step 12 B) fails unless every result equals an independent recomputation, and reports request and response bytes, WebAssembly linear memory before and after, and Node resident memory, apart from each other and apart from the native report. Measured and estimated figures are never in one table. This is Node evidence, not browser evidence.
