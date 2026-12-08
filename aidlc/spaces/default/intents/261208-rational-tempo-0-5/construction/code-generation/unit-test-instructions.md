# Unit test instructions: B2 (U1), contract 0.5

This is zero-Unit, stage-level work, so these commands are scoped to the test targets this work adds or changes. Every command runs as written from the workspace root. **Every long command is wrapped in the wall-clock limit and kept awake:**

```bash
python3 aidlc/spaces/default/intents/261208-baseline-0-4-freeze/construction/code-generation/run-with-timeout.py <SECONDS> caffeinate -d -i -m -u -t <SECONDS> <command...>
```

(below, `W(<seconds>) <command>` stands for that wrapper). Build and Test is skipped for this intent; Step 8 of the plan runs the whole suite, the coverage floor and the recorded-mode check once, on the committed candidate.

## Test strategy

Minimal, with the `bugfix` floor (a targeted regression, with the existing suite green) and the project's custom ordering: for the engine and the contract the exact-value, range-boundary and cross-surface tests are written first and fail before the behaviour exists. About 60 new Rust tests, about 95 new fixture files and three new ignored matrix tests (planning figures; the acceptance checks, the byte-for-byte replays and the 80% engine coverage floor are the gates).

## Runner readiness (Step 1)

```bash
W(900) cargo test -p timetravel-engine --locked --no-run
W(900) cargo test -p timetravel-contract --locked --no-run
```

Expected: both build their tests. The cross-surface tests need the `wasm32-unknown-unknown` target and `wasm-bindgen`, which `bash scripts/setup-tools.sh` installs at the versions in `scripts/tool-versions.env` (already present on this machine).

## Per-layer commands

| Layer | Command | New or changed tests |
|---|---|---|
| Red run, decoded and typed, before the behaviour (recorded) | `W(900) cargo test -p timetravel-engine --locked --test rational_tempo` | fails at runtime: `0.5` is unsupported on the unchanged tree |
| Red run, the contract's new items (recorded; does not compile before Step 3) | `W(900) cargo test -p timetravel-contract --locked --test tempo_ratio` | compile failure, recorded as such |
| Contract, integration | `W(1200) cargo test -p timetravel-contract --locked --test tempo_ratio --test timing --test operations --test decoder --test vocabulary --test window --test recorded --test error_matrix --test nesting` | new `tempo_ratio`, changed list and `0.6` probes |
| Contract, unit and doctests | `W(900) cargo test -p timetravel-contract --locked --lib` and `... --doc` | the `version.rs` doctest changes |
| Engine, integration: ratio, fixtures, exceptions, compatibility | `W(1500) cargo test -p timetravel-engine --locked --test rational_tempo --test fixtures --test timeline --test generator --test range --test api --test timing --test timing_typed --test operations --test window --test cycle --test compat --test compat_0_2 --test compat_0_3 --test compat_0_4 --test compat_0_5 --test replay_0_5` | new, plus the mechanical `Limits` fields and the exception assertions |
| Engine, wide path forced | `W(1800) cargo test -p timetravel-engine --features force-wide --locked` | the same targets |
| Engine, unit and doctests | `W(900) cargo test -p timetravel-engine --locked --lib` and `... --doc` | existing; the `TypedTempo.value` doc comment |
| Reference model, the decimal-equivalence property | `W(1500) cargo test -p timetravel-engine --locked --test reference_model reference_a_ratio` | the property over the generated set (818 success cases and 3 refused, about 40 s); not an ignored test |
| CLI and compiled bridge: agreement | `W(1500) cargo test -p timetravel-cli --locked --test agreement --test process` | new tests over `fixtures/contract-0.5` |
| Bridge, unit | `W(900) cargo test -p timetravel-bridge --locked --lib` | one list assertion |
| Matrix, step 4c: 821 requests at 0.5 on three surfaces, the seeded ratio set, LD-3 | `W(2400) cargo test -p timetravel-cli --locked --test matrix -- --ignored` | three new ignored tests; count confirmed with `-- --ignored --list` |
| Viewer core still compiles; recorded mode | `W(900) cargo test -p timetravel-viewer-core --locked --no-run`, then `W(1800) bash scripts/check-recorded.sh` | none (untouched) |
| The whole local check, once, on the committed candidate | `W(3600) bash scripts/check.sh` | steps 1 to 5; step 3c holds test data at or under 2,000,000 bytes |

The matrix commands are the ones step 4c of `scripts/check.sh` runs. `MATRIX_TEST_COUNT` in `scripts/check.sh` is changed in Step 6 to the `--list` count, and nothing else in `check.sh` changes.

### Searches that must come back as the plan says (Steps 1 and 4)

```bash
grep -rnE '"0\.1", ?"0\.2", ?"0\.3", ?"0\.4"|0\.1, 0\.2, 0\.3, 0\.4|\[&str; 4\]|FOUR_VERSIONS' <repository, minus fixtures/compat, aidlc, target, docs/proposals, docs/checkpoints>
grep -rn '"0\.5"' <the same>
```

(run with the repository search tool). Before Step 3 they list the checklist; after Step 4 the first finds only historical documents, frozen files and tests that deliberately keep the old text, and the second only the new positive tests.

## What the tests must show

- **Grammar and errors.** Every row of the C§4 tables, on the decoded path and the typed path, with the exact code, field, rule or limit, and message: the shape rule, the 12- and 7-digit limits (counted as written, leading zeros included), the zero denominator before the zero numerator, the unchanged decimal rules and messages.
- **Exact value.** `400/3` quarter at 4/4 and 48 kHz is exactly 21,600 frames a quarter note and an 86,400-frame bar; `800/6`, `0400/3` and `120/1` equal their reduced or decimal twins; the C§9 example's coordinates and frames match the Python model exactly.
- **The gate.** `400/3` at `0.1` to `0.4` returns the old `tempo-text` answer with the request's version, on the library, the real CLI and the compiled bridge, and through the typed API; at `0.5` the ratio is read; the same code path decides both.
- **Decimal unchanged.** The decimal rows at 0.5 are the 0.4 answers with only the version changed; every decimal text's exact ratio gives byte-identical results (the property, over the model's generated set); every frozen request replayed at 0.5 gives its recorded answer with only the version changed.
- **Frozen records.** `outcomes-0-1/2/3/4.tsv`, `generated-0-2/3/4.jsonl` and their SHA-256 values are unchanged; every line replays as recorded (an error by exact text, a result by byte length and SHA-256), except the six listed `unsupported-version` lines, each of which equals its exact expected five-version answer (literal, and the recorded text with two substrings replaced exactly once).
- **Fixtures.** Every file of `fixtures/contract-0.5` gives its committed, independently derived expectation on the library (decoded and typed), the real CLI and the compiled bridge; LD-1 and LD-2 emit and refuse as stated; the threshold pairs are exact and `unrepresentable-value` where the rule says so; no folder outside `fixtures/contract-0.5` gains a file.
- **Lookup.** A ratio text is keyed by its exact text; three spellings are three keys; the viewer and `recorded.rs` are unchanged.
- **Data budget.** The test data stays at or under 2,000,000 bytes (step 3c), measured.

## Coverage

The floor is 80% line coverage on the engine, EngineApi, the shared contract and the decoder (`COVERAGE_PACKAGES` in `scripts/check.sh`), and the approved acceptance checks are required whatever the percentage. Step 5 of `bash scripts/check.sh` checks it on the full suite; a scoped run does not judge it, and no threshold is changed to make a run pass.

## Mocking and test data

No mocks. Two independent models check the fixtures: the Python exact-fraction model under `fixtures/derivation/` (derives every file) and the Rust `BigRational` and CLI models (must reproduce them); neither writes a fixture except the Python script. The seeded ratio matrix stores no data: its requests are generated from a fixed seed and its expected text comes from the CLI model at run time.

## Verification run, outside the unit tests

Measurements, never gates and never in one table (Step 8): native grid p95 at 0.4 (the `main` build) and at 0.5 for the same decimal request, a ratio-versus-decimal parse micro-measurement, and Node and compiled-WebAssembly timing, each under the existing hang guards, with its commit and machine recorded. This is Node and native evidence, not browser evidence.
