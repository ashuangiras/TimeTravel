# Code structure

Snapshot `90030ec` (shipped contract 0.4 at `448c679`). Line counts are `wc -l` of the working tree. Scan depth is in `inception/reverse-engineering/developer-scan.md` (Scan Coverage).

## Workspace layout

| Path | Role | Source classification |
|---|---|---|
| `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `Trunk.toml` | workspace, lockfile, pinned toolchain, viewer build | Configuration |
| `crates/timetravel-contract/src/` (13 files, 5,945 lines) | wire vocabulary and the one decoder | Model, Utility, Configuration (limits) |
| `crates/timetravel-engine/src/` (14 files, 9,146 lines) | exact arithmetic, timeline, grid, ten operations | Service, Utility |
| `crates/timetravel-cli/src/` (3 files, 850 lines) | runner and `timetravel` program | Controller |
| `crates/timetravel-bridge/src/lib.rs` (488 lines) | WebAssembly text entry | Controller |
| `crates/timetravel-viewer-core/src/` (20 files, 10,652 lines) | viewer logic in plain Rust | Service, Model |
| `crates/timetravel-viewer/src/` | Leptos page (shallow in this scan) | Controller, Static |
| `crates/timetravel-measure/` | timing and compat observation programs (shallow) | Utility |
| `crates/*/tests/` | tests and test support | Test |
| `fixtures/` (253 tracked files) | recorded examples, raw inputs, frozen records, matrix | Test data |
| `scripts/` | check, delivery, recorded-mode and marker scripts, Node WebAssembly checks | Configuration, Test |
| `docs/` | API guide, wire reference, schemas, checkpoints, proposals | Static |
| `measure/`, `examples/rust-quickstart/` | measurement scripts, a sample consumer (not scanned) | Utility, Static |

## Engine modules (`crates/timetravel-engine/src/`)

| File | Lines | Purpose |
|---|---|---|
| `lib.rs` | 218 | crate docs, lint policy, `pub mod` list |
| `api.rs` | 3,181 | `EngineApi`: dispatch, validation order, error mapping, typed wrappers, translation to wire results |
| `exact.rs` | 1,328 | `ExactFraction`, `FramePosition`, `SplitTime`, `Num`, `BarLayout`, `Location`, counting helpers |
| `exact_wide.rs` | 478 | the big-integer fallback; only file naming `num_bigint` |
| `timeline.rs` | 379 | `Timeline`, `CountedNote`, `parse_tempo`, meter, grouping and sample-rate checks |
| `input.rs` | 191 | `WholeInput`, `Field`, `Rule`, `LimitName`, `Limits`, `Rejection` |
| `range.rs` | 266 | bar range to frames and ruler |
| `generator.rs` | 648 | divisions, availability, per-group-size patterns, budget, expansion |
| `operations.rs` | 433 | `resolve`, `reexpress` |
| `timing.rs` | 613 | `locate` with quantization, `offset`, the shared `Context` |
| `window.rs` | 421 | `window`, `count_ticks` |
| `count.rs` | 271 | counting ticks without building them |
| `cycle.rs` | 460 | `phase`, `unphase` |
| `coincidence.rs` | 259 | `coincidence` |

## Contract modules (`crates/timetravel-contract/src/`)

`version.rs` (versions and per-version operation sets), `limits.rs` (every numeric limit), `request.rs` (request types and `Operation`), `decode.rs` (the decoder; per-operation field tables), `number.rs` (`WholeNumber`), `messages.rs` (every error constructor and its wording), `error.rs`, `result.rs` (wire results), `encode.rs`, `fixtures.rs`, `recorded.rs` (recorded-response lookup), `scan.rs` (iterative JSON scan), `lib.rs`.

## Patterns

- **Checked, total functions**: no panics, no unchecked arithmetic (engine), no floats; every failure is an error value (`engine/src/lib.rs:193-205`).
- **Fixed check order, first problem wins**: decoder steps 1 to 5, then `api.rs` steps 6 and 7, documented in `docs/wire-reference.md:508-523`.
- **Version-gated operations**: `ContractVersion::operations` (`version.rs:96-117`); errors carry the request's version once identified (`api.rs:537-548`).
- **Two entry paths, one rule set**: a decoded request and a typed Rust request share `validate_*`; only the decoder-only checks (size, JSON, spelling) differ.
- **Parallel exact types by need**: `ExactFraction` (bounded, grid), `SplitTime` (whole frame plus remainder, 0.2), `Num` (unbounded intermediates, 0.3 and later). The viewer has its own `Ratio`.
- **Independent oracles**: three separate models check the engine (`BigRational` in `tests/reference_model.rs` and `tests/support_0_4.rs`, an `i128` model in `cli/tests/support/model_0_4.rs`, Python derivations under `fixtures/derivation/`).
- **Record-then-replay compatibility**: `fixtures/compat/outcomes-0-N.tsv`, captured by an ignored test that refuses to run after any source edit.

## Known structural smells

See `code-quality-assessment.md`: four copies of the bar-start formula, `exact.rs` carrying timeline logic, `api.rs` size.
