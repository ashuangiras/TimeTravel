# Code summary: B5 (U5, U6), the public exact-arithmetic crate

## What changed

One delivery, five source commits after the baseline: the 0.7 baseline frozen first (`e093d1e`), red tests (`c8ee0a1`), **U5** the restructure (`9f355c9`: `BarLayout`, `Location` and the coprime counting leave `exact.rs` for the engine's `layout.rs` and `coprime.rs`), **U6** the extraction (`968ab23`: `exact.rs` and `exact_wide.rs` become `crates/timetravel-exact/src/{lib,wide}.rs`), the API tiers, crate docs, example and documents (`7183b97`), comment wording (`9e29b2b`), and the checkpoint (`8f8106e`). Contract 0.7, every wire answer, the fixtures, schemas, CLI, bridge and viewer source are unchanged.

## Files created or modified

* New crate `crates/timetravel-exact` (`Cargo.toml`, `src/lib.rs`, `src/wide.rs`, `tests/{exact,api_surface,failure_conditions}.rs`, `examples/downstream.rs`).
* Engine: `src/{layout,coprime}.rs` new; `exact.rs`/`exact_wide.rs` moved out; imports changed in 12 source files and the tests; `Cargo.toml` (dependency moved, `force-wide` forwarded); `tests/exact_bound_api.rs` (the one test that needs the engine API), `tests/layout.rs` (moved tests), `tests/compat_0_8.rs` (baseline).
* `crates/timetravel-measure` (import and dependency), root `Cargo.toml`, `Cargo.lock`, `scripts/check.sh` (text: package lists, big-integer file and tree checks, step 3d), `scripts/verify-exact-example.sh`.
* Data: `fixtures/compat/outcomes-0-7.tsv`, `generated-0-7.jsonl` (89,140 bytes, 70 cases).
* Documents: `docs/api.md`, `README.md`, `docs/checkpoints/b5-u5-u6-exact-crate.md`; record: `decision-record.md` (the ADR-004 exception and decisions D1 to D8).

## Plan deviations (stated, not hidden)

* **Baseline size.** The plan's size S (10 per operation, estimated about 63 KB) measured 124,771 bytes, over the 100,000-byte stop rule; it was reduced to 5 per operation (89,140 bytes). The estimate was low because `changes` requests are long. Cap unchanged; 54,689 bytes spare.
* **The 17/18 example.** The plan said "bar 18 answers, bar 19 refuses" about the sum; the tests showed the refusal belongs to the resolved output components (the elapsed seconds), while the sum as one fraction refuses earlier (16 terms). The docs and the baseline say so.
* **Crate lint block.** The engine's crate-level clippy `deny` block (`unwrap_used`, `expect_used`, `panic`, `indexing_slicing`, float lints, `arithmetic_side_effects`) was copied to the new crate so the moved code is linted as strictly as before.
* **Step 3d** registers the standalone-package check in `check.sh` (the plan's addition).

## Known limits

Viewer adoption, publishing, a facade crate and `#[non_exhaustive]` on `ExactError` are not in this delivery. `Num`'s `Result`-returning operations that "never fail in this version" keep their `Result` type: the documented guarantee is behaviour in this version, pinned by tests, not a type-level promise.
