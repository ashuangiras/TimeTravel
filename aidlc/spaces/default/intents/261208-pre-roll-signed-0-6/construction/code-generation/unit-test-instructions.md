# Unit test instructions: B3, contract 0.6

Zero-Unit, stage-level work: every command is scoped to the test targets this work adds or changes and runs as written from the workspace root. Every long command is wrapped in the wall-clock limit and kept awake:

```bash
python3 aidlc/spaces/default/intents/261208-baseline-0-4-freeze/construction/code-generation/run-with-timeout.py <SECONDS> caffeinate -d -i -m -u -t <SECONDS> <command...>
```

(below, `W(<seconds>) <command>` stands for that wrapper). During development only the targeted commands below run. The whole suite, the coverage floor and the recorded-mode check run **once**, on the final committed candidate (plan Step 9).

## Test strategy

Minimal, with the `bugfix` floor (a targeted regression, existing suite green) and the project's custom ordering: for the engine and the contract the exact-value, range-boundary and cross-surface tests are written first and fail before the behaviour exists; wiring, documents and measurements follow their implementation.

## Runner readiness (Step 1)

```bash
W(900) cargo test -p timetravel-engine --locked --no-run
W(900) cargo test -p timetravel-contract --locked --no-run
```

Expected: both build their tests. The cross-surface tests need the `wasm32-unknown-unknown` target and `wasm-bindgen` (`bash scripts/setup-tools.sh`; already present).

## Per-layer commands

| Layer | Command | New or changed tests |
|---|---|---|
| Baseline integrity, replay as written (Step 1; red before the record exists) | `W(900) cargo test -p timetravel-engine --locked --test compat_0_6` | new |
| Baseline capture, once, on the unchanged tree | `W(1500) cargo test --release -p timetravel-engine --locked --test compat_0_6 -- --ignored --exact capture_outcomes_0_5` | the only run of the capture |
| Red run, contract (recorded; may fail to compile) | `W(900) cargo test -p timetravel-contract --locked --test preroll` | new |
| Red run, engine, decoded and typed (recorded) | `W(900) cargo test -p timetravel-engine --locked --test preroll` | new |
| Contract, integration | `W(1200) cargo test -p timetravel-contract --locked --test preroll --test tempo_ratio --test timing --test operations --test decoder --test vocabulary --test window --test recorded --test error_matrix --test nesting` | new `preroll`; changed lists and probes |
| Engine, integration | `W(1800) cargo test -p timetravel-engine --locked --test preroll --test rational_tempo --test fixtures --test timeline --test generator --test range --test api --test timing --test timing_typed --test operations --test window --test count --test cycle --test coincidence --test compat --test compat_0_2 --test compat_0_3 --test compat_0_4 --test compat_0_5 --test compat_0_6 --test replay_0_5 --test replay_0_6` | new and changed |
| Equivalence and the model | `W(1500) cargo test -p timetravel-engine --locked --test reference_model` | the signed branch of the model (not an ignored test; the ignored regenerators are not run) |
| Bridge | `W(900) cargo test -p timetravel-bridge --locked` | list and comment only |
| Cross-surface agreement (library, real CLI, bridge text entry, compiled Wasm in Node) | `W(1800) cargo test -p timetravel-cli --locked --test agreement` | the 0.6 fixtures; the version lists |
| Matrix, step 4c | `W(2400) cargo test -p timetravel-cli --locked --test matrix -- --ignored` | the 0.6 replays and the seeded signed set; the count is confirmed with `-- --ignored --list` |
| Lint and format | `W(900) cargo fmt --all -- --check` and `W(1200) cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |

## Final candidate (once)

```bash
W(2700) bash scripts/check.sh
W(1800) bash scripts/check-recorded.sh
```

`check.sh` includes the format, lint, build, shipped-build marker checks, dependency confinement, the test-data size check (the cap in force), all tests, the force-wide engine tests, the cross-surface matrix and the coverage floor. Before the run, `cargo llvm-cov clean --workspace` is run so the coverage table is not polluted by stale artifacts (a command, not a change to `check.sh`).

## Coverage and data

- Coverage floor: 80% lines for the engine, EngineApi, the shared contract and the decoder; no threshold changes.
- Test data: step 3c of `check.sh` counts the whole `fixtures/` tree and the non-Rust test files; the cap in force is the one the owner approves (proposed 2,400,000 bytes); measured after Step 1 and after Step 6.

## Mocking and data guidance

No mocks. Fixtures are derived by the Python model before the engine runs against them. A model-versus-engine difference is a finding to investigate, never a reason to regenerate from the engine. Generated requests are built at run time or recorded once by the capture, never both.

## Measurements (reports, never gates)

Native p95 of the same decimal request on `main` and on the candidate, a signed-versus-unsigned micro-measurement, Node and compiled-Wasm timing, each with its commit and machine, never subtracted from one another. This is Node and native evidence, not browser evidence.
