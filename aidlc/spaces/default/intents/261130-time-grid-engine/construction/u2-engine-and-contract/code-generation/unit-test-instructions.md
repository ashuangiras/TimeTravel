# Unit Test Instructions — u2-engine-and-contract

The exact commands that verify U2, in the order they matter. All run from the project folder on the verified platform (Apple-silicon macOS, Rust 1.93.1). The tests are written before the behaviour for the engine and the contract (Testing Contract: custom ordering) and alongside each change for the browser checks.

## Commands

| Purpose | Command | Expect |
|---------|---------|--------|
| The unit-scoped test command | `cargo test -p timetravel-contract -p timetravel-engine -p timetravel-cli -p timetravel-bridge -p timetravel-viewer-core --locked` | All pass. (`timetravel-measure` has its own tests; the full command below includes it.) |
| Every native test | `cargo test --workspace --locked` | All pass |
| The whole engine suite with the wide path forced | `cargo test -p timetravel-engine --features force-wide --locked` | All pass, with the same results as the default run |
| Lint | `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo clippy -p timetravel-engine --all-targets --features force-wide --locked -- -D warnings` | No warnings |
| Format | `cargo fmt --all --check` | No difference |
| Coverage | run by `scripts/check.sh`: `cargo llvm-cov` reported on the engine, `EngineApi`, the contract and the decoder | 80% or more lines |
| The one pre-merge command | `bash scripts/check.sh` | `check: PASSED`; about five minutes; per-step times printed |
| Observation of U1 (once, on the clean build at `17bf5b0`) | `cargo run -p timetravel-measure --bin compat_observe` | Writes `fixtures/compat/` |

## Expected tests (standard strategy)

A planning figure, not a gate: the acceptance criteria, the exact-value entry condition (Step 4) and the 80% floor are the gates.

| Area | Where | Estimated | What it proves |
|------|-------|-----------|----------------|
| Exact arithmetic | `crates/timetravel-engine/tests/exact.rs` | 25 | Wide intermediate kept, reduced result beyond the bound refused, at the bound and one beyond, reduce-first, nearest frame, wide-path safety; the boundary error mapping in `EngineApi` |
| Timeline | `tests/timeline.rs` | 25 | Every note and the dot, meters, groupings, sample rate, validation order inside the timeline, the grouping sum without overflow |
| Range | `tests/range.rs` | 20 | Half-open rule, adjacent ranges, bar alone or in a longer range, limits at and beyond, the maximum request |
| Grid | `tests/generator.rs` | 35 | Availability, patterns, shared positions, unavailable spans and their order, empty list, expansion, nearest frame, the size guard at 200,000 and the first refused totals (200,001 and 200,004), the 10,000-bar pair |
| `EngineApi` and validation order | `tests/api.rs` | 40 | The fixed order, each rule and limit at and beyond, versions (`"99"` and `"99.0"`) on both paths, note and rounding conversions in order, typed-versus-decoded equivalence, messages |
| Reference model comparison | `tests/reference_model.rs` | 30 | Worked examples, the NFR2 matrix, the seeded set |
| No-panic and boundaries | `tests/no_panic.rs` | 15 | One outcome per request on both paths over seeded and boundary inputs |
| U1 compatibility | `tests/compat.rs` | 15 | Frozen fixtures, limit regressions, nesting-depth fixtures, regenerated variants equal to the observed U1 answers |
| Contract | `crates/timetravel-contract/tests/` | 20 | New messages, limit names, reserved codes, documentation test for AC5.1.3 and AC5.1.4 |
| Existing tests updated | CLI, bridge, engine fixtures | 0 new | Expected values for the three superseded raw cases |

The cross-surface agreement check keeps running through `scripts/check.sh` and now covers the new fixtures; the Node WebAssembly guard check stays.

## Test configuration

No new runner. The reference model and generated tests live under `tests/` of the engine crate (outside the engine's lint scope and the coverage percentage). The seeded sets are sized so that `scripts/check.sh` stays near five minutes; committed test data stays under about 2,000,000 bytes.

## Not run by the command

The measurement cases a to g (native program and browser page, including the forced-wide bridge measurement build), and the browser checks in Chrome and Firefox. Safari, VoiceOver and any check not run stay unverified.
