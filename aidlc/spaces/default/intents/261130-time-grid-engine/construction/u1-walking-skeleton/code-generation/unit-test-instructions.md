# Unit Test Instructions — u1-walking-skeleton (Bolt 1)

How to run and what to expect from the tests of the walking skeleton. Every command runs as written from the workspace root. They name this unit's packages exactly. U1 builds the whole first workspace, so these are also the packages U1 owns.

## Test framework and setup

- **Framework:** Rust's built-in test harness through Cargo, with `cargo-llvm-cov` for line coverage. No other test tool is added for the Rust code.
- **Toolchain:** `rust-toolchain.toml` pins Rust 1.93.1 with `rustfmt`, `clippy`, `llvm-tools-preview` and the `wasm32-unknown-unknown` target; `scripts/setup-tools.sh` installs it and the Cargo tools at the versions in `scripts/tool-versions.env` (once per machine, needs the network).
- **Runner readiness (plan Step 4):** the commands below run on the empty workspace with zero tests and succeed before the first test-first cycle. Plan Step 4 confirms each command exactly as recorded here and corrects this file if a flag differs on the installed tool version, before any test is written against it.
- **Order:** the engine and the contract get their tests before the behaviour (exact values, range boundaries, cross-surface agreement). The viewer's tests are written with each interaction as it is built.

## Commands

Run all of U1's native tests:

```bash
cargo test -p timetravel-contract -p timetravel-engine -p timetravel-cli -p timetravel-bridge -p timetravel-viewer-core
```

Run one component's tests (each has its own test module or file):

```bash
cargo test -p timetravel-engine exact
cargo test -p timetravel-engine timeline
cargo test -p timetravel-engine range
cargo test -p timetravel-engine generator
cargo test -p timetravel-engine api
cargo test -p timetravel-contract
cargo test -p timetravel-cli --lib
cargo test -p timetravel-cli --test panic_text
cargo test -p timetravel-cli --test agreement
cargo test -p timetravel-bridge
cargo test -p timetravel-viewer-core
```

Run the fixtures through the library, the command line tool, the bridge's text entry and the compiled WebAssembly bridge loaded in Node (the cross-surface agreement check; Node is a required local test runner for it, and `scripts/check.sh` runs it):

```bash
cargo test -p timetravel-cli --test agreement
```

Check formatting, lint and build for this unit's packages:

```bash
cargo fmt --check -p timetravel-contract -p timetravel-engine -p timetravel-cli -p timetravel-bridge -p timetravel-viewer-core -p timetravel-viewer -p timetravel-measure
cargo clippy -p timetravel-contract -p timetravel-engine -p timetravel-cli -p timetravel-bridge -p timetravel-viewer-core -p timetravel-viewer -p timetravel-measure --all-targets -- -D warnings
```

The coverage floor has a command of its own, because its threshold can fail with every test passing; nothing follows it in this file:

```bash
cargo llvm-cov test -p timetravel-contract -p timetravel-engine -p timetravel-cli -p timetravel-bridge -p timetravel-viewer-core --ignore-filename-regex 'crates/timetravel-(cli|bridge|viewer-core|viewer|measure)/' --fail-under-lines 80
```

## Expected tests (standard strategy)

| Component | Test location | Tests | Kinds |
|-----------|---------------|-------|-------|
| `ExactArithmetic` | `crates/timetravel-engine`, module `exact` | 8 | Reduction, checked operations, floor and ceiling, the `2^127 − 1` bound tested directly, nearest-frame rounding (82,687.5 and 24,000/7), overflow as an error value; plus a property test that results are always in lowest terms |
| `TimelineDefinition` | module `timeline` | 6 | 120 BPM at 48 kHz gives 24,000 and 96,000; the dotted and undotted counted note; beat groups |
| `RangeResolver` | module `range` | 8 | Half-open ceiling rule, one and two bars, the 128 BPM and 44.1 kHz boundary at 82,687.5, adjacent ranges do not overlap or leave a gap |
| `GridGenerator` | module `generator` | 8 | Tick positions, shared membership at 12,000, 8,000, 16,000, 6,000 and 18,000, beat starts, ascending order, unavailable-span entry (component-level) |
| `EngineApi` | module `api` | 8 | Support recognized before timeline arithmetic, `not-yet-supported`, the two narrow limits and their order, the optional `frameRounding`, the mapping of a supplied boundary error to `unrepresentable-value`, the typed and decoded paths agree |
| `GridContract` and decoder | `crates/timetravel-contract` | 22 | Each raw-input case in the plan, the check order, `"99"` against `"99.0"`, `1.0` and `1e0`, the large integer, repeated keys, the generated oversized input, round trips of the request, result and error |
| Fixtures | `fixtures/grid/`, `fixtures/raw/`, run by a library test | 10 | The two success fixtures, each with and without `frameRounding`, and every raw-input case including the two limit regressions, which never match a success fixture |
| CLI runner | `crates/timetravel-cli`, library tests | 10 | Exits 0, 1 and 2; read failure; panicking engine call; write failure before and after a partial write; failing error writer; the byte cap while reading |
| CLI helper | `crates/timetravel-cli/tests/panic_text.rs` | 2 | The test-only helper program's real standard error holds only the structured error and no default panic text |
| Bridge text entry | `crates/timetravel-bridge` | 7 | Malformed JSON, invalid fields, the UTF-8 byte cap, success and error documents, a failed start |
| Cross-surface agreement | `crates/timetravel-cli/tests/agreement.rs` | 6 | The one-bar request and each error case are byte-identical across the library, the `timetravel` program, the bridge's text entry and the compiled bridge in Node |
| Viewer logic | `crates/timetravel-viewer-core` | 30 | Settings to request, the digits-only rule, numbering and the stale rule, the changed-request rule, messages, the latch, zoom clamps and the three-press path, keyboard moves, selecting 4,000 and 4,800 independently, click tolerance and tie-break, the inspector readout |

The table above is the **original estimate** (about 125 tests), a planning figure only: the acceptance criteria and the 80% engine line-coverage floor are the gates, not the count. The first version of this file said that the viewer's interface crate and the measurement program have no unit tests of their own; the interface crate has none (it is covered by the browser checks and the measurements), but the measurement program has three.

### Observed results (final run of `bash scripts/check.sh`, 2026-12-01)

212 tests, 0 failed, engine-scope line coverage 96.97 % against the 80 % floor. The full native command is `cargo test --workspace --locked`; the five-package command at the top of this file leaves out `timetravel-measure` (3 tests), so it runs 209.

| Component | Estimated | Observed | Note |
|-----------|-----------|----------|------|
| `ExactArithmetic` | 8 | 9 | |
| `TimelineDefinition` | 6 | 6 | |
| `RangeResolver` | 8 | 8 | |
| `GridGenerator` | 8 | 11 | |
| `EngineApi` | 8 | 10 | |
| `GridContract` and decoder | 22 | 32 | decoder 18, fixture formats 3, nesting depth 11 (`tests/nesting.rs`, added when the 64-level cap became `limit-exceeded`) |
| Fixtures | 10 | 9 | fixtures library test |
| CLI runner | 10 | 14 | |
| CLI helper | 2 | 2 | |
| Bridge text entry | 7 | 9 | includes the depth cases |
| Cross-surface agreement | 6 | 6 | also runs the three `nesting-depth-*` raw fixtures |
| Viewer logic | 30 | 93 | grid 8, inspector 6, layout 5, navigation 18, ratio 10, session 12, settings and message 11, viewer 14, viewport 9 |
| Measurement program (`timetravel-measure`) | 0 | 3 | nearest-rank percentile and report layout |

Beyond the native tests, `scripts/check.sh` also runs the real WebAssembly trap check (`scripts/wasm-guard-check.sh`, 4 scenarios: a real trap, a failed start from bytes that are not a module, a failed start from a module missing the export, and a good start), which is not counted above.

### Not verified (carried as unverified)

Safari 27.2 and VoiceOver (AX-31); Firefox on the revised build (Firefox 160.0 ran 23 of 26 before the rework, 3 not run: AX-15, AX-27/28, AX-29); and a real trap in a browser engine other than Node's V8. Chrome 158.0.8127.89 passed 26 of 26 after the rework.

### Carried into U2

U2 runs U1's success fixtures (`fixtures/grid/`) and both limit regressions (`fixtures/raw/`: tempo `0000000120`, and 65 division entries reducing to {5, 6}) unchanged and must return the same results and the same `limit-exceeded` errors. The three `nesting-depth-*` raw fixtures, the exact-value test of intermediate calculations up to `2^127 − 1` and the U1-to-U2 compatibility check (every request U1 accepts, U2 accepts with the same result) are also U2 test dependencies.

## Checks that run in a real browser page

The developer agent runs these in its browser session at the checkpoint and records the result and the browser version (these are the checks that need a page and that no native test can make):

- Engine and error text containing markup characters is shown literally.
- The browser console is written only by the bridge-call guard, only for a failed start or a trapped call.
- A stub that makes the bridge fail to start, and one that traps, produce the `internal-failure` error, keep the previous grid, and latch until reload.
- The draw count exists in the measurement build and not in the shipped output.
- The viewer is reachable only at `127.0.0.1`.
- The manual checklist: keyboard operation, visible focus, the text readout, status not shown by colour alone, and frames 4,000 and 4,800 selectable by click and by keyboard.

## Expected coverage

- **Target:** at least **80%** line coverage on the engine, `EngineApi`, the shared contract and the decoder. The command above measures every package's tests against only those files.
- **Build and Test checks this floor on the full suite** of the assembled project. A run of this unit's tests alone does not judge it, and the threshold is never changed to make a run pass.
- The adapter, bridge and viewer code is verified by its own tests and acceptance checks and is outside the percentage (NFR Design Q4).

## Mocking and stubbing

- The CLI runner's reader, writers and engine call are parameters, so tests pass failing or panicking ones; the shipped `timetravel` program has no test switch.
- The viewer's bridge call is a replaceable seam, so viewer logic tests use a stub that returns a result, an error, a failed start or a trap.
- No network, file or clock is faked inside the engine or contract; they use none.

## Test data

- `fixtures/grid/` holds one file per request and result pair; `fixtures/raw/` holds raw text or byte inputs with the expected error. The oversized input is generated in the test and never stored.
- The two limit regressions (`0000000120` and 65 division entries reducing to {5, 6}) stay in `fixtures/raw/`, outside the grid fixtures, so that the 65-entry request never matches the {5, 6} success fixture. U2 runs them unchanged.
