# Developer scan: TimeTravel, targeted at Tier 2 (structure of time)

Conversation language: English. Run date: 2026-12-08. Intent: `tier2-time-structure`. Depth: Standard.

**Which commit.** The scan read the working tree at `90030ec8aa1c6f6f6b8aa9334354d4a313bad62c` (the snapshot `head_commit`). The shipped baseline is **contract 0.4 at `448c679fcade267248aaba2f42d920321aed285f`** (`main`). `90030ec` is a docs-only commit on top of it: `git diff --stat 448c679 90030ec` shows one file, `docs/proposals/substrate-review.md` (66 insertions, 1 deletion). The four `src` trees that the frozen-record guards check (`crates/timetravel-contract/src`, `-engine/src`, `-cli/src`, `-bridge/src`) have the same git tree hashes at both commits: `fb0b750d…`, `76779853…`, `6ef5222e…`, `57515453…`. One untracked file sits in `docs/`: `docs/time-travel-capabilities.md` (a report on commit `048b583`, contract 0.2). Nothing in the scan ran a build, a test, a measurement or a program.

Line numbers below are current, read from the files at this working tree. The line numbers in `docs/proposals/substrate-review.md` come from commit `1e5d6a6` and are stale. Examples of drift: the substrate review cites `timeline.rs:249` for `parse_tempo` (now `timeline.rs:272`), `generator.rs:427` for `build_position` (still 427), and `contract-summary.md:269` for "every bar of the range" (now `contract-summary.md:623`). `estimate.rs:138` and `:146` are unchanged because the viewer is unchanged since `1e5d6a6`.

## Developer Code Scan Results

### Scan Coverage

This is a first scan with no existing store, so the result is `kind: partial`. Depth varies inside a directory; this list says what was read and how.

- **Analyzed deeply** (read and understood, for the three review areas):
  - `crates/timetravel-engine/src/`: every file was opened. Read in full: `exact.rs`, `timeline.rs`, `range.rs`, `generator.rs`, `timing.rs`, `window.rs`, `input.rs`, `count.rs`, `cycle.rs` (the first 340 lines in one pass and the rest in a second), `coincidence.rs`, `operations.rs`, `lib.rs` (lines 90 to 218). Read in the parts that matter for the questions: `api.rs` (lines 286 to 800 and the dispatch, validation, error-mapping and `answer_*` functions of all ten operations; the typed wrapper structs and doc examples were skimmed), `exact_wide.rs` (lines 1 to 130 and every signature; the bodies of the `Big` helpers were not read line by line).
  - `crates/timetravel-contract/src/`: `limits.rs`, `version.rs`, `number.rs` in full; `decode.rs` (module doc, field tables, steps 3 and 4, `read_tempo`, `read_timeline`, `read_grid`, `decode`, entry points); `recorded.rs` (lines 60 to 257). The files `messages.rs`, `request.rs` and `result.rs` were read in targeted ranges (tempo, version, operation, limit, before-origin, unit-mix and failure messages; request lines 1 to 262; the grid result and unavailable-span types and the signed-field lines) and are counted as skimmed in the scope block; `error.rs`, `encode.rs`, `fixtures.rs`, `scan.rs` were only grepped.
  - `crates/timetravel-viewer-core/src/estimate.rs` and `ratio.rs` in full, and `settings.rs` (lines 1 to 130, 280 to 370).
  - `fixtures/compat/` (hashes, sizes, headers of every file; `README.md` lines 1 to 40) and the root manifests `Cargo.toml`, `rust-toolchain.toml`, `Cargo.lock` (the entries that name the numeric crates, serde and wasm-bindgen), plus the seven crate manifests.
  - `scripts/check.sh` in full.
- **Skimmed only** (read for a specific fact, not understood end to end):
  - `crates/timetravel-viewer-core/src/planner.rs` (lines 300 to 500, signatures), `tiles.rs` (lines 20 to 70, 255 to 300, 600 to 700, 870 to 935), `grid.rs` (signatures), `session.rs` and others (greps for the version, tempo and bar-length words).
  - `crates/timetravel-cli/src/` (`runner.rs` signatures and test names) and `crates/timetravel-bridge/src/lib.rs` (signatures and module doc).
  - Tests: the module docs, constants, guard functions and test names of `crates/timetravel-engine/tests/compat.rs`, `compat_0_2.rs`, `compat_0_3.rs`, `compat_0_4.rs`; the module docs of `reference_model.rs`, `support_0_4.rs`, `crates/timetravel-cli/tests/agreement.rs`, `matrix.rs`, `process.rs` and `support/*.rs`; `tests/exact.rs` (lines 1 to 80, 138 to 190 and greps). No test body was read in full.
  - `scripts/check-recorded.sh`, `scripts/verify-clean-checkout.sh`, `scripts/check-shipped-markers.sh` (header comments only), `scripts/measure-bridge-wide.sh`, `scripts/tool-versions.env`, the other scripts (names and greps).
  - `docs/api.md` (sections "Compatibility and toolchain" and "What is internal"), `docs/wire-reference.md` (the request, tempo text, check order and version negotiation sections), `docs/proposals/substrate-review.md` (the Tier 1 closeout, section 3 Tier 2, 5.0, D6, D9, D12 and section 7), `docs/schema/*.json` (patterns only), `Trunk.toml`.
  - `crates/timetravel-contract/tests/` and `crates/timetravel-viewer-core/tests/` (file names and `#[test]` counts only).
- **Left out** (not opened): `target/`, `dist/`; the AI-DLC install and workspace (`.aidlc/`, `aidlc/`, except the three evidence records named by the brief: `261130-time-grid-engine/inception/contract-design/contract-summary.md` lines 34, 623, 1277 to 1355 and the 0.3 and 0.4 records' `test-results.md` and `code-summary.md` greps); `.github/` AI-DLC files; `crates/timetravel-viewer/` (the Leptos page; only five greps for the word "tempo" and the manifest were read); `crates/timetravel-measure/` (manifest and the `WIDE_FORCED` greps only); `measure/`; `examples/rust-quickstart/`; the fixture folders other than `fixtures/compat/` (names listed, contents not read, except one-line greps); `fixtures/derivation/` (names only).

### Packages Found

- `timetravel-contract` — library crate — Rust — the wire contract: request, result and error types, limits, the one decoder, the encoder, fixture formats, the recorded-response lookup. `src` is 5,945 lines (`wc -l` over `src/*.rs`: decode 1,443, messages 1,109, request 732, result 640, fixtures 645, error 219, recorded 257, scan 239, encode 197, lib 156, version 136, number 87, limits 85); the substrate review counted 2,469 at `1e5d6a6`, before 0.2 to 0.4.
- `timetravel-engine` — library crate — Rust — exact arithmetic, timeline, range resolver, grid generator, ten operations, `EngineApi` (`api.rs`, 3,181 lines). `src` is 9,146 lines over 14 files (`wc -l`). Feature `force-wide` (test and measurement only).
- `timetravel-cli` — library plus the `timetravel` binary — Rust — reads one request on standard input, writes one line (`runner.rs`, 812 lines including its tests; `main.rs`, 25 lines).
- `timetravel-bridge` — `cdylib` plus `rlib` — Rust to WebAssembly — `handleRequest(text)` through `wasm-bindgen =0.2.130` (`lib.rs`, 488 lines).
- `timetravel-viewer-core` — library crate — Rust — the viewer's logic in plain Rust, tested natively (`src` 10,652 lines at `1e5d6a6`); has its own fraction type `Ratio` (`ratio.rs`).
- `timetravel-viewer` — Leptos 0.8 page on Canvas 2D — Rust to WebAssembly — shallow in this scan.
- `timetravel-measure` — binaries `timetravel-measure`, `compat_observe`, `cli_measure`, `schedule_measure` — Rust — shallow in this scan.
- Seven workspace members in `Cargo.toml:3-11`; `examples/rust-quickstart/` is outside the workspace.

### Build System

- **Type**: Cargo workspace, resolver 3 (`Cargo.toml:2`), edition 2024, `rust-version = "1.93"`, `publish = false` (`Cargo.toml:15-17`); toolchain 1.93.1 with `rustfmt`, `clippy`, `llvm-tools-preview` and target `wasm32-unknown-unknown` (`rust-toolchain.toml`). Trunk 0.21.14 builds the viewer (`Trunk.toml`); `scripts/check.sh` is the one local pre-merge command.
- **Config Files**: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `Trunk.toml`, `scripts/tool-versions.env` (`RUST_TOOLCHAIN=1.93.1`, `CARGO_LLVM_COV_VERSION=0.9.2`, `WASM_BINDGEN_VERSION=0.2.130`, `TRUNK_VERSION=0.21.14`, `NODE_MIN_MAJOR=20`).
- **Build Dependencies**: `contract` ← `engine` ← `cli`, `bridge`, `measure`; `viewer-core` → `contract` only (dev: `bridge`); `viewer` → `viewer-core` (+ `contract` under feature `recorded`). Workspace lints: `unsafe_code = deny`, clippy `all = deny` (`Cargo.toml:26-34`); the engine and contract also `#![forbid(unsafe_code)]` and deny `unwrap`, `expect`, `panic`, indexing and float arithmetic, and the engine denies unchecked arithmetic outside unit tests (`engine/src/lib.rs:193-205`).

### APIs Discovered

- Library — `timetravel_engine::api` — `answer_any_encoded` and `answer_any` (dispatch over ten operations, `api.rs:1099`, `:1110`), `answer_encoded`/`answer`/`answer_typed` (grid only, `:399`, `:411`, `:447`), one `answer_<op>` and one `answer_<op>_typed` per operation.
- Command line — `timetravel` — no arguments, request on standard input, result line on standard output, error line on standard error, exits 0, 1 and 2 (`cli/src/runner.rs:17-21`).
- Browser — `handleRequest(text)` in the bridge module (`bridge/src/lib.rs:133-143`), the same `answer_any_encoded` plus `encode_answer_outcome` (`:62`, `:113-118`).
- Wire — ten operation names (`grid`, `resolve`, `reexpress`, `locate`, `offset`, `phase`, `unphase`, `coincidence`, `window`, `count`) gated by version (`contract/src/version.rs:96-117`, `request.rs:61-101`). Schemas in `docs/schema/` (eight files).

### Frameworks & Libraries

- serde 1.0.229, serde_json 1.0.154 (contract only; `Cargo.toml:23-24`, `Cargo.lock`).
- num-bigint `=0.5.1` (engine normal dependency, named only in `exact_wide.rs:28`); num-rational 0.4.2 (engine dev-dependency) which pulls a second num-bigint 0.4.8 (`Cargo.lock:867-878`, `:896`).
- wasm-bindgen `=0.2.130` (bridge, wasm32 only), leptos 0.8, web-sys, js-sys (viewer).
- Tooling: cargo-llvm-cov 0.9.2, Trunk 0.21.14, Node 20 or later (WebAssembly agreement runner).

### Test Coverage

- **Test Directories**: `crates/timetravel-engine/tests/` (20 files), `crates/timetravel-contract/tests/` (9), `crates/timetravel-cli/tests/` (3 test files plus `support/`), `crates/timetravel-viewer-core/tests/` (about 30 files plus `common/`, `recorded_support/`), in-`src` unit tests in `exact_wide.rs` (5), `runner.rs` (24), `bridge/src/lib.rs` (14); `fixtures/` (data, 253 tracked files); `scripts/test-*.sh`.
- **Test Frameworks**: libtest; a no-harness test program `panic_text` (`cli/Cargo.toml`); Node scripts for the WebAssembly agreement (`scripts/wasm-agreement.mjs`) and the trap check (`scripts/wasm-guard-check.mjs`). Hand-rolled SHA-256 helper (`compat_sha256`) in the compat tests.
- **Coverage Config**: present. `cargo llvm-cov` over contract, engine, cli, bridge and viewer-core with the viewer-side crates ignored (`check.sh:94-96`, `:751-752`); floor 80% (`check.sh:76`); the 0.4 record reports 97.75% lines at `86903b3` and 3,351 summed `test result` lines (`261208-contract-0-4-window-phas/construction/build-and-test/test-results.md:26`).

### Code Quality Indicators

- **Linting**: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, a second clippy run with `--features force-wide` for the engine, wasm32 clippy for bridge and viewer (`check.sh:264-272`, `:509-516`).
- **CI/CD**: no hosted workflow; the local command `bash scripts/check.sh` (steps 0, 1, 2, 2b, 3, 3b, 3c, 4, 4b, 4c, 5), `scripts/check-recorded.sh` for recorded mode, `scripts/verify-clean-checkout.sh <commit>` for delivery. Aim of five minutes, measured miss (15 min 03 s at `86903b3`).
- **Documentation**: `README.md`, `docs/api.md`, `docs/wire-reference.md`, `docs/browser-support.md`, `docs/checkpoints/*.md`, `docs/proposals/contract-0.2..0.4.md`; extensive `//!` and `///` doc comments with doctests in the engine and contract.

### Technical Debt Signals

- Zero `TODO`, `FIXME`, `HACK`, `XXX` in the five scanned `src` trees; two lint allows: `contract/src/result.rs:616` (`large_enum_variant`) and `engine/src/exact.rs:51` (`arithmetic_side_effects` on `gcd`).
- Large files: `engine/src/api.rs` 3,181 lines (decode-to-engine mapping for all ten operations, typed wrappers, doc examples), `contract/src/decode.rs` 1,443, `exact.rs` 1,328, `messages.rs` 1,109, `viewer-core/src/session.rs` 1,933, `navigation.rs` 1,547, `engine/tests/reference_model.rs` 7,922.
- The bar-start formula `(b - 1) x B + spanStart` exists in four separate implementations (see B-7).
- `docs/api.md:1078` ("What is internal") lists `exact`, `input`, `operations` and `range` but not `coincidence`, `count`, `cycle`, `timing`, `window`, which `engine/src/lib.rs:158-169` lists as internal.
- `contract/src/result.rs:8-9` says no result component is negative except a `locate` residual numerator, but `PhasePoint.cycle` (`result.rs:388-390`) is also signed.
- The 0.4 release shows no frozen record of its own: no `outcomes-0-4.tsv` exists (see C-6).

## Area A: exact arithmetic (facts)

### A-1 Files and what they hold

| File | Lines | Holds |
|---|---|---|
| `crates/timetravel-engine/src/exact.rs` | 1,328 | `MAX_MAGNITUDE`, `WIDE_FORCED`, `ExactError`, `ExactFraction`, `FramePosition`, `SplitTime`, `Num`, `distinct_prime_factors`, `coprime_count_by_primes`, `coprime_count`, `BarLayout`, `Location` |
| `crates/timetravel-engine/src/exact_wide.rs` | 478 (unit tests from line 374) | the wide path; the only file that names the big-integer crate |
| `crates/timetravel-engine/tests/exact.rs` | 1,523, 51 tests | integration tests of the above, using `num_rational::BigRational` as the oracle (`tests/exact.rs:8`) |

`exact_wide.rs` is declared as a child of `exact` with `#[path = "exact_wide.rs"] mod wide;` (`exact.rs:28-29`), so it can reach the private fields of `ExactFraction`. Nothing in it is `pub`; it uses `pub(super)`.

### A-2 Types and constants

- `MAX_MAGNITUDE: i128 = i128::MAX` (`exact.rs:32`), that is 2^127 − 1. `i128::MIN` is refused as an input (`exact.rs:89-91`, `:153-155`).
- `WIDE_FORCED: bool = cfg!(feature = "force-wide")` (`exact.rs:36`).
- `ExactError` (`exact.rs:40-49`): `Overflow`, `DivisionByZero`, `Negative` ("A frame position before the origin has no whole-frame address").
- `ExactFraction` (`exact.rs:74-77`): private `numerator: i128`, `denominator: i128`; always lowest terms, positive denominator, `Copy`. Constructors `new` (`:85`), `from_integer` (`:115`). Checked arithmetic `checked_add` (`:220`), `checked_sub` (`:234`), `checked_mul` (`:242`), `checked_div` (`:257`). `floor` (`:280`), `ceil` (`:289`), `nearest` (`:303`). Total order `Ord` without cross-multiplication (`:326-348`).
- `FramePosition` (`exact.rs:354-357`): `frame: i128` (the floor) and `remainder: ExactFraction` in [0, 1). `from_fraction` (`:364`), `frames` (`:397`), `nearest_frame` (`:411`), `to_fraction` (`:423`).
- `SplitTime` (`exact.rs:446-449`): a non-negative time as whole frame plus remainder, never one fraction (contract 0.2, D4). `new` (`:459`), `from_fraction` (`:481`), `from_product` (`:492`), `plus` (`:527`), `seconds` (`:547`), `scaled` (`:577`), `position` (`:613`).
- `Num` (`exact.rs:685`): `Repr::Small(ExactFraction)` or `Repr::Wide(wide::Big)`, wide only when a reduced part is beyond the bound (`:689-693`). Methods: `plus`, `minus`, `times`, `divided_by`, `negated`, `floor`, `ceil`, `distance`, `compare`, `is_negative`, `is_zero` (`:749-878`), `to_fraction` (`:887`, refuses wide), `to_split_time` (`:902`), `floor_u64` and `ceil_u64` (`:916`, `:944`, saturating), `lcm` (`:974`), `gcd` (`:992`).
- `BarLayout` (`exact.rs:1147-1151`) and `Location` (`:1156-1160`): the coordinate of a time and the time of a coordinate on one timeline (`new` `:1189`, `time_of` `:1251`, `locate` `:1267`, `span_count_of` `:1293`, `locate_span_count` `:1312`). This is timeline logic that lives in `exact.rs`.
- Free functions: `distinct_prime_factors` (`:1046`), `coprime_count_by_primes` (`:1078`, a Moebius sum), `coprime_count` (`:1123`).

### A-3 Visibility

- `pub` in `exact.rs`: everything listed above; the module is `pub mod exact;` (`engine/src/lib.rs:211`) and documented as internal (`lib.rs:158-169`, `exact.rs:1`).
- Private in `exact.rs`: `gcd` on `u128` (`:52`), `quotient` (`:62`), `gcd_i128` (`:68`), `ExactFraction::zero`, `from_reduced`, `negated`, `add_checked`, `mul_checked` (`:119`, `:152`, `:165`, `:176`, `:197`), `SplitTime::seconds_checked`, `scaled_checked` (`:560`, `:596`), `add_remainders`, `carry_out` (`:640`, `:656`), `small_lcm`, `small_gcd` (`:1006`, `:1025`), `SpanSlot` (`:1133`).
- `pub(crate)`: none in `exact.rs`. The `pub(crate)` items that read it are in `timing.rs` (`Context`, `:200-207`), `count.rs`, `cycle.rs`, `generator.rs:457` (`split_by_availability`).
- `exact_wide.rs`: `pub(super)` `forced` (`:42`, `:48`), `add` (`:125`), `mul` (`:133`), `split_product` (`:168`), `add_remainders` (`:181`), `seconds` (`:199`), `scaled` (`:210`), `Big` (`:229`) with `from_fraction`, `from_integer`, `plus`, `times`, `negated`, `reciprocal`, `is_negative`, `lcm`, `gcd`, `compare`, `floor`, `to_small`, `floor_u64`, `split_time` (`:241-366`).

### A-4 floor, ceil, nearest, gcd, lcm, coprime_count

- `floor` is `numerator.div_euclid(denominator)` (`exact.rs:280-282`): toward −∞ for every sign.
- `ceil` is `floor`, plus 1 unless `rem_euclid == 0` (`:289-297`).
- `nearest`: `floor` and the Euclidean remainder; "an exact half goes to the later (greater) one" (`:300-317`).
- `gcd` and `lcm` on `Num` for two positive fractions: `lcm(a/b, c/d) = lcm(a, c) / gcd(b, d)`, `gcd(a/b, c/d) = gcd(a, c) / lcm(b, d)`; refuse a negative value (`Negative`) and zero (`DivisionByZero`) at `require_positive` (`:953-961`); checked path `small_lcm`, `small_gcd` (`:1006`, `:1025`), wide path `Big::lcm`, `Big::gcd` (`exact_wide.rs:298`, `:307`).
- `coprime_count(q, lo, hi)`: the number of numerators in [lo, hi) coprime to `q`, by an alternating sum over squarefree products of the distinct primes of `q`; `coprime_count(q, 0, q)` is Euler's totient (`:1123-1130`); used by `count.rs:24`.

### A-5 The checked 128-bit then big-integer path

1. Each `ExactFraction` operation reduces common factors before it multiplies (Knuth, `add_checked` `:176-195`; cross-reduction in `mul_checked` `:197-212`).
2. `checked_add` and `checked_mul` call `wide::forced()`; if false they try the checked path and on `ExactError::Overflow` repeat on the wide path (`:220-228`, `:242-250`). `checked_sub` is `checked_add` of the negation (`:234`); `checked_div` multiplies by the reciprocal (`:257-277`).
3. The wide path computes with `num_bigint::BigInt`, reduces to lowest terms (`exact_wide.rs:91-114`), then converts back with `i128::try_from`; a reduced part above the bound is `ExactError::Overflow` (`:116-122`). So the bound applies to the **reduced result only**; an intermediate may be larger (`exact.rs:5-12`).
4. `Num` skips the bound entirely: it falls back to `Big` and stays wide; only `to_fraction` and `to_split_time` apply the bound, as "required outputs" (`exact.rs:887-912`).
5. `SplitTime` has its own wide entries (`split_product`, `add_remainders`, `seconds`, `scaled`) that keep the intermediate unreduced and judge the reduced parts (`exact.rs:492-512`, `exact_wide.rs:143-226`).

### A-6 The force-wide feature and its marker

- Feature `force-wide = []` in `crates/timetravel-engine/Cargo.toml` (`[features]`); `timetravel-measure` forwards it as `force-wide = ["timetravel-engine/force-wide"]` (`measure/Cargo.toml`).
- Under the feature, `forced()` returns true through `black_box(MARKER)` where `MARKER = "TT_FORCE_WIDE_MARKER"` (`exact_wide.rs:35-44`); without it `forced()` is `const fn false` (`:47-50`). Every operation tests `wide::forced()` first (`exact.rs:221`, `:243`, `:496`, `:551`, `:581`, `:644`, `:750`, `:786`, `:976`, `:994`).
- `check.sh` proves the shipped CLI and bridge do not contain the marker and that control builds do (steps in `check.sh:385-470`).

### A-7 What depends on num-bigint

- Source: `exact_wide.rs:28` (`use num_bigint::{BigInt, Sign}`) is the only mention; `engine/Cargo.toml` has `num-bigint = "=0.5.1"`. `Cargo.lock` holds num-bigint 0.5.1 (engine) and 0.4.8 (via num-rational 0.4.2), num-integer 0.1.47, num-traits 0.2.19.
- Tests: `num_rational::BigRational` in `tests/exact.rs:8`, `tests/reference_model.rs:60` (and five more `use` lines at `:2404`, `:3153`, `:4478`, `:5367`, `:6436`), `tests/support_0_4.rs:22`, `tests/coincidence.rs:561`, `:572`, `:701`, `tests/window.rs:455`. `timetravel-cli` has no num-* crate; its `support/model_0_4.rs` uses `i128` only (`support/model_0_4.rs:12-15`).
- `timetravel-contract` depends on serde and serde_json only (`check.sh:600-617`).

### A-8 Who uses `exact`

| User | Evidence |
|---|---|
| `generator.rs` | `use crate::exact::{ExactError, ExactFraction, FramePosition}` (`:37`) |
| `range.rs` | `{ExactError, ExactFraction, FramePosition}` (`:12`) |
| `timeline.rs` | `{BarLayout, ExactError, ExactFraction}` (`:15`) |
| `timing.rs` | `{BarLayout, ExactError, ExactFraction, Location, Num, SplitTime}` (`:57`) |
| `operations.rs` | `{ExactError, ExactFraction, FramePosition, SplitTime}` (`:22`) |
| `cycle.rs` | `{ExactError, ExactFraction, Num, SplitTime}` (`:31`) |
| `coincidence.rs` | `{ExactError, ExactFraction, Num}` (`:36`) |
| `window.rs` | `{BarLayout, ExactError, ExactFraction, Num}` (`:48`) |
| `count.rs` | `{BarLayout, ExactError, Num, coprime_count_by_primes, distinct_prime_factors}` (`:24`) |
| `api.rs` | `{ExactError, ExactFraction, FramePosition, SplitTime}` (`:81`) |
| engine tests | `tests/generator.rs:8`, `tests/range.rs:4` and `:471` (`MAX_MAGNITUDE`), `tests/timeline.rs:7`, `tests/api.rs:20`, `tests/exact.rs:9-13` and `:483` (`WIDE_FORCED`) |
| `timetravel-measure` | `use timetravel_engine::exact::WIDE_FORCED` (`measure/src/main.rs:43`, uses at `:116`, `:267`) |
| viewer-core | none; it keeps its own `Ratio` (`ratio.rs:18-21`): `i128` numerator and denominator, `checked_*` returning `Option`, `floor` (`:126`), `decimal` rounding "half up (half away from zero when negative)" (`:141-169`), a different tie rule from the engine's `nearest` (later frame) |

### A-9 What check.sh names (the engine's exact module or package)

| Line | What it names |
|---|---|
| `check.sh:5-7`, `:19` | header comments: step 2b, step 3 marker checks, "Step 3b keeps the big-integer crate inside the engine's exact-arithmetic file" |
| `:94`, `:96` | `COVERAGE_PACKAGES="-p timetravel-contract -p timetravel-engine …"`; `COVERAGE_IGNORE='crates/timetravel-(cli|bridge|viewer-core|viewer|measure)/'`. A new crate would be measured only if added to the package list and not matched by the ignore pattern |
| `:380`, `:385-470` | `check_force_wide_features`, `check_marker`; `engine_line` greps `^timetravel-engine ` (`:402`); `--features timetravel-engine/force-wide` (`:419`, `:463`, `:469`) |
| `:513-516` | step 2b: `cargo clippy -p timetravel-engine --all-targets --features force-wide` |
| `:530-531` | `BIGINT_ONLY_FILE="crates/timetravel-engine/src/exact_wide.rs"`, `BIGINT_PINNED="num-bigint v0.5.1"` (step 3b) |
| `:536` | `grep -rlE 'num_(bigint|integer|traits|rational)' --include='*.rs' crates/*/src` must print exactly that one path |
| `:548` | looks for `num-integer`/`num-traits` direct dependencies in `crates/timetravel-engine/Cargo.toml` |
| `:556-577`, `:618-620` | `check_bigint_tree` demands num-bigint 0.5.1 in the normal tree of `-p timetravel-engine`, `-p timetravel-cli`, `-p timetravel-bridge --target wasm32…`, reached only through `timetravel-engine` (`:572`) |
| `:583` | `cargo tree -p timetravel-engine -e normal,dev -i num-bigint@0.4` (the test-only copy reached only through num-rational) |
| `:681-684` | step 4b: `cargo test -p timetravel-engine --features force-wide --locked` |
| `:738` | step 4c model half: `-p timetravel-engine --test reference_model … --exact model_agrees_on_divisions_24000_and_24001` |
| `:751-752` | step 5: `cargo llvm-cov test $COVERAGE_PACKAGES … --fail-under-lines 80` |

Other scripts: `scripts/measure-bridge-wide.sh:14-15`, `:37` (`--features timetravel-engine/force-wide`; "a plain `--features force-wide` would fail, because the bridge declares no such feature"), `:45` (the marker). `check-recorded.sh`, `verify-clean-checkout.sh`, `check-shipped-markers.sh` do not name the engine's exact module or package.

### A-10 What a standalone-crate extraction would touch (facts)

- `Cargo.toml:3-11` workspace members list; `Cargo.lock` (a new package; `num-bigint` moves to its dependencies); `workspace.package` `publish = false` (`Cargo.toml:17`) is inherited by each crate manifest through `publish.workspace = true`.
- `crates/timetravel-engine/Cargo.toml`: the `num-bigint` dependency, the `num-rational` dev-dependency, the `force-wide` feature; and `crates/timetravel-measure/Cargo.toml` which forwards `timetravel-engine/force-wide`.
- `crates/timetravel-engine/src/lib.rs:211` `pub mod exact;` and every `use crate::exact::` (ten `src` files, A-8), the `#![cfg_attr(not(test), deny(clippy::arithmetic_side_effects))]` scope (`lib.rs:205`), and the doc list of internal modules and the design paragraph (`lib.rs:158-189`).
- `BarLayout`, `Location` and `coprime_count*` live in `exact.rs` but are timeline and count logic; an extraction has to place them (`SpanSlot`, `BarLayout` use `Num`).
- Tests: `tests/exact.rs` (51 tests), the in-file tests of `exact_wide.rs` (5), the `exact::` imports in five other test files (A-8).
- Scripts: every `check.sh` line in A-9; `scripts/measure-bridge-wide.sh`.
- Docs: `docs/api.md:1074-1078` ("What is internal" names `exact` and `force-wide`), `docs/api.md:1069` ("crates are at version 0.1.0 and unpublished (`publish = false`)"), `docs/api.md:1072` (dependencies you pull in: `num-bigint` pinned to exactly 0.5.1), `docs/api.md:15`, `:179-199` (the two-crate quickstart and the private-repository notes); `examples/rust-quickstart/` (outside this scan) carries a lockfile that the docs mention.
- Package names the checks parse: `timetravel-engine` as a `cargo tree` root and the string `v0.5.1`.

## Area B: timeline model (facts)

### B-1 How tempo text becomes an exact fraction and the lengths

- `parse_tempo(text, limits)` (`timeline.rs:272-303`): `split_tempo` (`:246-255`) accepts `digits` or `digits.digits` (no sign, no exponent, no `.5`, no `5.`, no whitespace); whole digits against `limits.tempo_whole_digits` (`:279`), decimal digits against `limits.tempo_decimal_digits` (`:285`), both counted as supplied; then `format!("{whole}{decimals}").parse::<i128>()` (`:291-293`), zero is `GreaterThanZero` (`:294`), denominator `10^places` (`:300-301`), `ExactFraction::new(numerator, denominator)` (`:302`). The documented limits are 6 and 6 (`contract/src/limits.rs:40`, `:43`), supplied by `api.rs:554-565` (`documented_limits`).
- `Timeline::new` (`timeline.rs:123-187`): refuses tempo ≤ 0 (`:132`), sample rate 0, meter denominator 0, an empty or zero-entry grouping, or a grouping sum different from the numerator (`:135-148`). A counted note is `60 x sampleRate / tempo` frames (`:152-156`); the counted note is `1/n` of a whole note (`CountedNote::per_whole_note`, `:44-53`: 1, 2, 4, 8, 16, 32), `3/(2n)` when dotted (`:158-163`); the whole note W is `counted / note_value` (`:164`); a beat group (span) of entry `g` lasts `W x g / meterDenominator` (`:168-175`); the bar B is `W x meterNumerator / meterDenominator` (`:176-179`).
- Typed path: `TypedTempo { value: String, note: CountedNote, dotted: bool }` (`api.rs:113`); `wire_tempo` (`:232`) turns it into the wire `Tempo` text; `answer_typed` → `to_request` → `answer` (`:399-412`).

### B-2 Where each operation takes its layout

All ten entries call `validate_timeline` then build one `Timeline`: `validate_timeline` is called at `api.rs:733` (grid), `:1261` (resolve), `:1289` (reexpress), `:1856` (locate), `:1887` (offset), `:2973` (window), `:3014` (count), `:3046` (phase), `:3079` (unphase), `:3133` (coincidence); the grid builds its own `Timeline::new` again in `build_result` (`:769`). Operations that need the coordinate of a time use `Timeline::layout()` (`timeline.rs:216-222`) → `BarLayout::new` (`exact.rs:1189`), through `Context::new` (`timing.rs:276-296`).

### B-3 Order of checks in `api.rs` (the engine half, steps 6 and 7)

Version first (`answer_checked` `:537-548`, `answer_operation` `:1237-1247`, `answer_gated` `:1825-1840`); then `validate_timeline` in the fixed order tempo text, counted note, meter numerator, meter denominator, beat grouping, sample rate (`:669-702`); then the operation's fields in table order, then `divisions` (`validate_divisions` `:704-718`), then `frameRounding` (`validate_rounding` `:720-729`); then `Timeline::new`/`.build()`; then derived values. A grid request additionally checks `startBar` and `barCount` (`validate` `:731-762`) and then `resolve_range`, `plan_grid` (size guard), `expand`, `translate` (`build_result` `:765-794`). Errors take the request's version with `at_version` (`:547`, `:1245`, `:1838`).

### B-4 Assumption list (file and line)

**(1) A bar number of at least 1 and an origin at frame 0**

| # | Where | What it assumes |
|---|---|---|
| 1a | `timeline.rs:4-5` | "Bar 1, beat 1 is the origin (time 0, frame 0)" |
| 1b | `engine/src/input.rs:35-37`, `:42-47`, `:60-72` | `is_below_one` is true for `Negative` and `Value(0)`; `positive()` needs ≥ 1; `positive_within` turns below-1 into `PositiveWholeNumber` |
| 1c | `range.rs:23`, `:33` (checks), `:41` (`ZeroBar`), `:190-197` (`build_bar`: `bar.checked_sub(1).ok_or(ZeroBar)`), `:233-238` (`resolve`) | bars count from 1; start of bar `b` is `(b-1) x B` (`bars_to_frames` `:185-188`) |
| 1d | `exact.rs:1253`, `:1297` | `BarLayout::time_of` and `span_count_of`: `bar.checked_sub(1)` else `DivisionByZero` |
| 1e | `exact.rs:1155-1177`, `:1267-1290` | `Location.bar` "counting from 1 (saturating at `u64::MAX`)"; `locate` is `floor(t/B) + 1` (`:1276`) |
| 1f | `exact.rs:916-923`, `:944-948` | `floor_u64` and `ceil_u64` clamp a negative value to 0 |
| 1g | `operations.rs:299-303` | `Placer::time_of` for `resolve`: `bar.checked_sub(1)`, bar start `(b-1) x B`, `SplitTime::from_fraction` (refuses negative) |
| 1h | `generator.rs:434-437` | `build_position`: `start_exact() + fraction x length`, then `FramePosition::from_fraction` |
| 1i | `timing.rs:32`, `:369-396` (`last_before`: `bar.checked_sub(1)`, `filter(|bar| *bar >= 1)`) | "no tick lies before the origin" in quantization |
| 1j | `count.rs:79`, `:119-136` | `clip_span` needs bar ≥ 1; `Bars::of` "does not start below 0" and uses `floor_u64() + 1` |
| 1k | `window.rs:11-12`, `:166-174` | a tick has `0 <= x < L`; the interval is cut to `[0, L)` (`lo` below 0 becomes 0, `hi` above `L` becomes `L`) |
| 1l | `api.rs:1356-1364` | `validate_coordinate`: bar below 1 is `positive-whole-number`, bar above 1,010,000 is `bar-number` |
| 1m | `api.rs:2731-2740` | default anchor is bar 1, span 1, fraction 0 |
| 1n | `contract/src/messages.rs:789-797`, `:1038-1043` | `before-origin` message text says "before the start of bar 1" |
| 1o | `contract/src/result.rs:3-9`, `:64-80`, `:114-118`; `docs/schema/outcome-0.4.schema.json:26-30` | results carry `bar` as a JSON integer (`u64`); frames are unsigned decimal strings |
| 1p | `viewer-core/src/settings.rs:142-145`, `:299-313` | Start bar 1 to 1,000,000, Bars to show 1 to 1,000, range ends at or below bar 1,000,000 (viewer rule S3b) |
| 1q | `viewer-core/src/grid.rs:272` | the viewer's viewport origin is `result.range.first_frame` |

**(2) One tempo, meter and sample rate per request**

| # | Where | What it assumes |
|---|---|---|
| 2a | `timeline.rs:1-2`, `:104-109`, `:189-195`, `:197-208`, `:224-226` | `Timeline` holds one list of beat groups, one `bar_length_frames`, one `whole_note_frames`, one `sample_rate`; "Every bar has the same groups" |
| 2b | `api.rs:292-304` (`ValidatedRequest`), `:641-666` (`ValidTimeline`), `:669-702` | one tempo, one meter, one grouping, one sample rate per request |
| 2c | `contract/src/request.rs:15-31`, `:35-55`; `decode.rs:82-209` (field tables), `:797-812` (`read_timeline`) | `tempo`, `meter`, `beatGrouping`, `sampleRate` appear once per request in every operation |
| 2d | `exact.rs:1137-1151` | `BarLayout` is built once from one bar length and one list of span lengths |
| 2e | `generator.rs:455-456`, `:589-606`, `:355-379`, `:493-500`, `:548-575` | availability "depends on the group only, because every bar has the same groups"; one pattern per distinct group size, weighted by the number of such spans in one bar, multiplied by the bar count; `expand` places the same pattern in every bar |
| 2f | `generator.rs:254-259`; `contract/src/result.rs:164-172` | `UnavailableSpan` is keyed by division and span number only, no bar; `contract-summary.md:623` states it applies "in every bar of the range" |
| 2g | `range.rs:190-215` | every bar's start and end come from the one `timeline.bar_length_frames()` |
| 2h | `timing.rs:200-207`, `:354-396`, `:488-499` | `Context` carries one layout, one `sample_rate`, one `available` list per span index; `first_after` and `last_before` wrap modulo the constant `spans.len()`; `unit_length` gives one frame, one second, one whole note, one bar |
| 2i | `exact.rs:1293-1308`, `:1312-1328` | the span count of a coordinate is `(bar-1) x spans + span + fraction` with a per-bar constant `spans` |
| 2j | `count.rs:17-18`, `window.rs:350` | "the bars that lie wholly inside [the window] all have the same count" and "the ticks of a whole span are the same in every whole bar" |
| 2k | `cycle.rs:192-199`, `:226-253`; `coincidence.rs:19-27`, `:49-62`; `messages.rs:995-1003` | `equal_spans`, the supported cases of a cycle length in frames, `unit-mix` |
| 2l | `operations.rs:259-310`, `:380-433` | `Placer` computes every span start of one bar once; `reexpress` has one source rate (`own_rate`) and a list of target rates |
| 2m | `api.rs:1366-1372`, `:1436-1457` | a coordinate's span must be within the one grouping's length; target rates are a request list, not a timeline |
| 2n | `viewer-core/src/estimate.rs:10-12`, `:66-70`, `:135-152`; `tiles.rs:282-287`, `:611-613`, `:632-640`, `:655-660` | `E = w x g x (1 + sum d)` with one group count `g`; one bar length `L` read from the first loaded bar; bar starts derived as `anchor + L x (bar - anchor_bar)` |
| 2o | `viewer-core/src/planner.rs:330-334`, `:388-409`, `:473-495`; `tiles.rs:289-300` | `window_width(groups, rows)`, `visible_bars` from `L`, shortest beat span of the first bar |
| 2p | `viewer-core/src/settings.rs:53-110` | Counts, Meter, Grouping each a single selection (3, 4 and 4 options) |

**(3) Non-negative frames and times (where negative values are refused)**

| # | Where | Refusal |
|---|---|---|
| 3a | `exact.rs:364-367` | `FramePosition::from_fraction` returns `ExactError::Negative` for a numerator below 0; pinned by `tests/exact.rs:178-182` |
| 3b | `exact.rs:459-462` | `SplitTime::new` refuses a negative whole frame or remainder; pinned by `tests/exact.rs:665-666` |
| 3c | `exact.rs:492-495` | `SplitTime::from_product` refuses a negative factor |
| 3d | `exact.rs:953-961` | `Num::lcm` and `gcd` refuse a negative value (`Negative`) and zero (`DivisionByZero`); pinned by `tests/exact.rs:1362-1363` |
| 3e | `exact.rs:1267-1270`, `:1312-1315` | `BarLayout::locate` and `locate_span_count` refuse a negative time or count; `tests/exact.rs:1143` |
| 3f | `exact.rs:902-912` | `Num::to_split_time` of a negative value is `Negative` (via `SplitTime::new`); `tests/exact.rs:1032` |
| 3g | `timing.rs:515-519`, `:532-536`; `cycle.rs:163-167`, `:177-181` | `offset` and `unphase` targets below zero are `ItemFault::BeforeOrigin`, "never clamped" |
| 3h | `api.rs:476-481` | `map_exact_error`: `Negative` and `DivisionByZero` map to `internal-failure` (`engine-failure`, `messages.rs:1064-1070`); `Overflow` maps to `unrepresentable-value` |
| 3i | `api.rs:1425`, `:1992`, `:2720` | `SplitTime::new(...).map_err(|_| ContractError::engine_failure())` for a frame input; the decoder makes a negative frame unreachable first (`ExactText` unsigned) |
| 3j | `api.rs:1917`, `:1921`; `:2822-2823` | `BeforeOrigin` maps to `before-origin` at `items[i].by` (offset) or `items[i].cycle` (unphase); `ItemFault::Exact(_)` other than overflow maps to `internal-failure` |
| 3k | `api.rs:485-524` | `BuildFailure::Fault` (from `RangeError::ZeroBar`, a non-exact `TimelineError`) maps to `internal-failure` |
| 3l | `contract/src/request.rs:214-246` (`ExactText`), `decode.rs:845-856`, `messages.rs:430-440` | request exact integers are unsigned canonical text; a sign is `decimal-text` |
| 3m | `request.rs:267-318`, `api.rs:1929-1936`, `:2754-2765` | signed text exists only for an `offset` amount numerator and an `unphase` cycle index |
| 3n | `window.rs:166-171` | a window's lower bound below 0 is clamped to 0, not refused (reachable only through the `nearest-frame` shift of half a frame) |
| 3o | `viewer-core/src/estimate.rs:146-152` | `bar_of` returns `None` for a negative offset |
| 3p | `contract/src/result.rs:384-390` | a `phase` cycle index is signed ("negative before the anchor") and `cycle.rs:308-336` computes it as `floor(position)` with a phase in [0, 1) — the only existing negative-position semantics on the wire |

**(4) The 1,010,000 bar cap and the 2^127 − 1 bound**

- Constants: `START_BAR = 1,000,000` (`limits.rs:47`), `BAR_COUNT = 10,000` (`:49`), `BAR_NUMBER = 1,010,000` ("the first bar past the largest grid range", `:72`), `EXACT_INTEGER_MAGNITUDE` (`:64`), `POSITIONS = 200,000` (`:57`).
- Grid: no limit on the sum of `startBar` and `barCount` is computed (`range.rs:19-21`); the two limits together make the last range end at bar 1,010,000. The viewer applies a stricter sum rule (`settings.rs:309`).
- Operations that compute the bar cap: coordinates in requests (`api.rs:1363`); located time (`timing.rs:466-468`, `ItemFault::LocatedBar`); nearest tick (`timing.rs:451-457`, `TickBar`); offset target (`timing.rs:521-523`, `:538-540`, `OffsetBar`); instants (`cycle.rs:118-120`); `unphase` and `coincidence` targets (`cycle.rs:169-171`, `:183-185`); the window endpoint is `ceil(last_bar x B)` (`window.rs:138-141`, `:155-162`); each call passes `limits::BAR_NUMBER` (`api.rs:1868`, `:1899`, `:2999`, `:3026`, `:3060`, `:3101`, `:3176`).
- The 2^127 − 1 bound: `ExactFraction` operations through `exact_wide.rs:116-122`; request components through `ExactText::exceeds_bound` (`request.rs:246-251`) at `api.rs:1323-1331` and `signed_value` (`:1929-1936`); required outputs through `Num::to_fraction` and `to_split_time` (`exact.rs:887-912`). The grid bound is "a defensive guard that no legal wire request can reach": the largest frame address is about 6.2 x 10^22 (`contract-summary.md:34`); from 0.2 a legal request can reach it.

**(5) Tempo text rule and its limits**

- Tempo is a JSON string (`decode.rs:760`); rules and limits at `timeline.rs:246-303`; limits 6 and 6 at `limits.rs:40`, `:43`; messages hard-code the number 6 in text (`messages.rs:523-541`) and the shape message "such as 120 or 133.3" (`:573-579`); the field name for messages is `tempo.value` (`:107`); the counted note and dotted flag are separate fields (`request.rs:15-22`, `decode.rs:758-771`, `TEMPO_FIELDS` `:210`); note vocabulary at `timeline.rs:27-42` and `messages.rs:601`. `wire-reference.md:73-75` documents the rule.

### B-5 Viewer facts beyond the assumption table

- **Contract version**: the viewer sends only 0.1 grid requests: `version: ContractVersion::current()` at `viewer-core/src/settings.rs:316`; `CURRENT_VERSION` is `"0.1"` (`version.rs:10`). It reads `GridResult` only (`grid.rs:12`, `:236`). It never names `operation`. `docs/api.md:1068` says "The viewer is unchanged by 0.4. It still sends 0.1 grid requests".
- **Recorded-response lookup key**: `LookupKey` (`contract/src/recorded.rs:88-103`) holds `version`, `tempo_text` (the tempo text as written), `note`, `dotted`, meter numerator and denominator, grouping, sample rate, start bar, bar count, divisions (sorted, deduplicated) and `frameRounding`; `LookupKey::of` takes `&GridRequest` only (`:127-150`); `lookup` (`:240-244`). `contract-summary.md:1349` states the rule: `120` and `120.0` are different keys. Any new field of `GridRequest` or a second tempo spelling must be added to the key or two spellings of one tempo are two keys. The key is also the reason a second tempo spelling would create "one tempo with two spellings" in the recorded set.
- **Viewer origin and tick order**: `tiles.rs:425` comments "Musical order is time order for a fixed tempo"; `visible_ticks` sorts by exact time (`tiles.rs:665-672`).

### B-6 Where `unavailableSpans` appears in consumers

- Wire type: `contract/src/result.rs:164-172` (division, span number, reason, `framesPerStep`), present in grid, resolve, locate, offset, window, count, unphase, coincidence results (`result.rs:193`, `:226`, `:313`, `:327`, `:361`, `:378`, `:444`, `:472`).
- Viewer: `tiles.rs:33-42` (`UnavailableGroup`, "for that group in every bar of the tile"), `:878-893` (`unavailable_groups` deduplicated by group), `:895-930` (`unavailable_spans` expanded over `tile.ruler()` bars, loops at `:902-904`), used at `drawing_plan.rs:477`, `:608`, `viewer.rs:509`, `hit.rs:236`, `session.rs:1693`, `:1720`.

### B-7 Four implementations of the bar start formula

`range.rs:185-197` (`bars_to_frames`, `build_bar`, on `ExactFraction`); `exact.rs:1251-1263` (`BarLayout::time_of`, on `Num`); `operations.rs:292-310` (`Placer::time_of`, on `SplitTime`); `count.rs:70-90` (`clip_span`, on `Num`); plus the viewer's `tiles.rs:632-640` (on `Ratio`). `generator.rs:434-437` consumes the first.

## Area C: compatibility (facts)

### C-1 How versions are identified and gated

- `contract/src/version.rs`: `CURRENT_VERSION = "0.1"` (`:10`, the version of every error with no identified version), `LATEST_VERSION = "0.4"` (`:14`), `SUPPORTED_VERSIONS: [&str; 4]` (`:54`), `ContractVersion::operations` (`:96-117`: 0.1 → grid; 0.2 adds resolve and reexpress; 0.3 adds locate and offset; 0.4 → `Operation::ALL`), `is_0_1` (`:115`), `parse` (`:121`), `is_supported` (`:133`), `is_major_minor` (`:63`).
- The ten-name message: `Operation::ALL: [Self; 10]` (`request.rs:90-101`) and `ContractError::operation_allowed_value_in(version)` (`messages.rs:413-425`) lists "that version's own set" through `operation_names` (`messages.rs:170`). The 0.2 wording is hard-coded as "one of grid, resolve or reexpress" (`messages.rs:604`, `operation_allowed_value` `:398-406`); the 0.3 message lists five names; the 0.4 message lists ten. Documented at `wire-reference.md:159` and the fixture row `operation-not-in-0-4` (`wire-reference.md:931`).
- Where `SUPPORTED_VERSIONS` and the four-name list are repeated (a version bump touches each): `messages.rs:510`, `:515` (the error and its message text); tests `contract/tests/{decoder,operations,timing,vocabulary,window}.rs`, `engine/tests/{api,compat_0_2,compat_0_3,compat_0_4,fixtures}.rs`, `cli/tests/agreement.rs`; fixtures `fixtures/raw/version-99-0.json` and `unsupported-version-0-9.json`; `fixtures/derivation/{MESSAGES.md,README.md,generate_fixtures.py}`; docs `docs/api.md`, `docs/wire-reference.md`, `docs/proposals/contract-0.4.md`, `docs/checkpoints/0-4-window-phase.md`, `docs/schema/outcome-0.4.schema.json`, `README.md`.

### C-2 Check order and where a new field or tempo spelling would enter

Steps (`wire-reference.md:508-523`, code in `decode.rs`):

1. Size (`decode.rs:1336-1339`, `limits::REQUEST_BYTES`), 2. document (`:1340-1354`), 3. version (`check_version` `:415-427`), 3b. operation (`read_operation` `:431-444`; `decode` `:1357-1388`), 4. unknown fields (`check_unknown_fields` `:710-756`), 5. shapes (`read_timeline` `:797-812`, `read_<op>` functions `:823-1333`), 6 and 7 in `api.rs` (B-3).

- **Field lists are keyed by operation, not by version**, except for 0.1: `check_unknown_fields` chooses `ROOT_FIELDS` for 0.1 (`decode.rs:716`) and one array per operation for every later version (`:717-726`). `GRID_FIELDS` (`:94`) is the allowed set of a 0.2, 0.3 and 0.4 grid request alike; likewise every other per-operation array (`:106-208`). A field defined from a later version than 0.2 would need a version-aware selection here, or a 0.2 request could use it; the contract text says a field is usable only under the version that defines it (`wire-reference.md:551`). Operations are version-gated (`version.rs:96`); fields are not.
- A **new optional field** (for example a tempo map) enters: the field arrays `decode.rs:82-208`; `check_unknown_fields` (`:710`) and a `reject_unknown_in_*` helper for nested objects (`:446-700`); a `read_*` function and the request type (`request.rs`); `api.rs` `validate_*`; schemas `docs/schema/request-0.x.schema.json`; `wire-reference.md` field table; raw fixtures; and the `RAW_ADDED_FOR_0_x` lists in the compat tests (`compat_0_2.rs:98`, `:124`, `:150`).
- A **new tempo spelling** enters: (a) inside the string, at `split_tempo` (`timeline.rs:246-255`) and `parse_tempo` (`:272-303`) plus the `tempo-text` message (`messages.rs:573-579`) and digit-limit messages; or (b) as a new member of the `tempo` object, at `TEMPO_FIELDS` (`decode.rs:210`), `read_tempo` (`:758-771`), `Tempo` (`request.rs:15-22`), and every reader in Q1. Under (a) a `p/q` string is today `invalid-field` `tempo-text`; under (b) a `ratio` member is today `invalid-field` `unknown-field` at `tempo.ratio`.

### C-3 Frozen records

| File | Cases | Captured from | What it freezes | SHA-256 |
|---|---|---|---|---|
| `fixtures/compat/outcomes-0-1.tsv` (88,566 bytes, 877 lines) | 869: 821 matrix requests, 29 raw inputs, 16 grid and 2 viewer requests, one oversized request | `1e5d6a6` (`compat_0_2.rs:60`) | every 0.1 answer: exact text for an error, byte length and digest for a result | `603067c6…f7d` |
| `fixtures/compat/outcomes-0-2.tsv` (53,880, 466 lines) | 457: 14 operation fixtures, 19 raw cases 0.2 added plus `version-99-0` (0.2 form), 23 inverse `resolve` requests, 400 generated | `048b583` (`compat_0_3.rs:62`) | every 0.2 answer | `444803b0…3236` |
| `fixtures/compat/generated-0-2.jsonl` (169,935, 400 lines) | 200 `resolve` then 200 `reexpress` requests | seed `0x0003_2026_1207_0001` (`compat_0_3.rs:89`) | the requests of the 0.2 record | `0dd68cc5…da62` |
| `fixtures/compat/outcomes-0-3.tsv` (110,815, 955 lines) | 945: 21 operation fixtures, 21 raw cases, 46 inverse `locate` requests, 400 generated, plus the whole 0.2 case list as `0-2/…` | `dc25b11` (`compat_0_4.rs:101`) | every 0.3 answer | `6bf6e122…b9cf` |
| `fixtures/compat/generated-0-3.jsonl` (204,726, 400 lines) | 200 `locate` then 200 `offset` | seed `0x0004_2026_1208_0001` (`compat_0_4.rs:135`) | the requests of the 0.3 record | `24e6577f…9488` |
| `fixtures/compat/frozen-fixtures.sha256` (4 lines) | the four success grid fixtures in `fixtures/grid/` (`one-bar-divisions-5-6`, `…-nearest`, `two-bar-divisions-2-6`, `…-nearest`) | U1 | `sha256sum` format; checked by `compat.rs:405` | n/a |
| `fixtures/compat/groups.json` (94,030), `variants.json` (98,902) | four groups and seeded variants of the U1 observation | U1 (`17bf5b0`) | the U1 outcome class of every variant; read by `compat.rs` | n/a |

The digests above are from `shasum -a 256` (read-only) and equal the constants in `compat_0_4.rs:953-993` (`FROZEN_HASHES`, `BASELINE_DIGEST`, `GENERATED_DIGEST`). Each file has `#`-header lines with the commit, the four source tree hashes, the case count and the generated-file digest (`outcomes-0-3.tsv:1-9`). Each record data line is `label<TAB>kind<TAB>byte length<TAB>SHA-256[<TAB>full error text]`.

The tests that read them: `engine/tests/compat.rs` (12 tests; U1 groups, variants, four digests, the two limit regressions `:721`, `:773`, `:800`), `compat_0_2.rs` (6 tests; 0.1 baseline, 0.1 requests under 0.2, `version-99-0` `:737`), `compat_0_3.rs` (12 tests; 0.2 baseline under 0.3 `:785`, `:1062`, gating tests `:1244-1356`), `compat_0_4.rs` (18 tests; 0.3 baseline, the three records replayed under 0.4 `:1221`, `:1252`, `:1273`, `the_frozen_records_keep_their_hashes` `:966`). `README.md` and `docs/api.md:1062` describe the replay rule: "the recorded answer with only the `version` field changed" (`"0.4"` where identified, `"0.1"` before) and one documented exception (the unsupported-version lines).

### C-4 The agreement tests, the reference model and the check script

- `cli/tests/agreement.rs` (3,434 lines, 46 tests): library, real `timetravel` process, bridge text entry and compiled WebAssembly in Node, byte for byte (`:1-45`); `matrix.rs` (1,390 lines, 17 tests, all `#[ignore]`d, run by step 4c): the 821-request matrix on three surfaces, replays at 0.2, 0.3, 0.4, and three tests of the 0.4 operations against `support/model_0_4.rs`; `process.rs` (15 tests): argument refusal with open standard input, closed standard output.
- `engine/tests/reference_model.rs` (7,922 lines, 82 tests): a `BigRational` model of the grid; `matrix_files_match_the_generator` (`:1863`) rewrites `fixtures/matrix/` only through the ignored `regenerate_matrix_files` (`:1953`); `model_agrees_on_divisions_24000_and_24001` (`:2286-2287`, ignored, run by step 4c). `engine/tests/support_0_4.rs` (698 lines): brute-force window, count and cycle formulas with `BigRational`, "a third source" beside the Python derivations in `fixtures/derivation/`. `cli/tests/support/model_0_4.rs` (1,337 lines): an `i128` model of the five 0.4 operations; `support/typed_0_4.rs` (252 lines): the typed-entry builders.
- `scripts/check.sh`: `MATRIX_TEST_COUNT=17` (`:695`), `MODEL_HALF_TEST_COUNT=1` (`:697`); `run_counted` fails when a command's `test result:` line differs from `ok. <count> passed` (`:700-733`); `TEST_DATA_LIMIT_BYTES=2000000` (`:635`); `TEST_DATA_REQUIRED` lists `fixtures/matrix/requests.jsonl`, `manifest.json`, `fixtures/compat/groups.json`, `variants.json`, `frozen-fixtures.sha256`, `outcomes-0-1.tsv`, `outcomes-0-2.tsv`, `generated-0-2.jsonl`, `outcomes-0-3.tsv`, `generated-0-3.jsonl` (`:636`); `test_data_bytes` sums every file under `fixtures/` and every non-`.rs` file under `crates/*/tests/` (`:638-641`). Computed now (read-only `find` and `wc`): **1,625,629 bytes**, 374,371 bytes of headroom, equal to the 0.4 record's figure (`test-results.md:22`). A `outcomes-0-4.tsv` and `generated-0-4.jsonl` would have to be added to `TEST_DATA_REQUIRED` by hand.
- `scripts/check-recorded.sh` (466 lines): builds and tests the developer-only recorded-response viewer variant; steps `stale-build` … `coverage`; not part of `check.sh`; its stale-build step looks at every file under `crates/` and `fixtures/`. `scripts/check-shipped-markers.sh` fails if the shipped viewer holds a recorded-mode string or any fixture name from `fixtures/grid/` and `fixtures/viewer/`, and requires at least 18 names (`:11-16`); `check.sh` runs it on `dist/viewer` (`:356`). A new committed grid fixture changes both lists. `scripts/verify-clean-checkout.sh` (1,366 lines): ten steps on a fresh clone of one exact commit, "Full run: yes" only with no omitted step (`:1-50`).

### C-5 How 0.2, 0.3 and 0.4 each captured a baseline before source edits

- Each capture is an `#[ignore]` test: `capture_outcomes_0_1` (`compat_0_2.rs:417-418`), `capture_outcomes_0_2` (`compat_0_3.rs:521-522`), `capture_outcomes_0_3` (`compat_0_4.rs:700-701`), run in release mode with `--ignored --exact` (module docs `compat_0_2.rs:35-39`, `compat_0_3.rs:35-39`, `compat_0_4.rs:47-51`).
- Guards: the test asserts the output files do not exist (`create_new`, never overwritten); `require_unchanged_sources()` (`compat_0_2.rs:368-395`, `compat_0_3.rs:470`, `compat_0_4.rs:640-666`) requires `git diff --quiet HEAD -- crates` to be clean, `git rev-parse HEAD:<folder>` of the four `src` folders (contract, engine, cli, bridge) to equal the recorded tree hashes (`SOURCE_TREES`: `compat_0_2.rs:64`, `compat_0_3.rs:66`, `compat_0_4.rs:105`), and `git status --porcelain --untracked-files=all` of each folder to be empty; it runs before and after the case loop. The capture calls only the previous build's own dispatcher, `answer_encoded` and `encode_outcome` for 0.1, `answer_any_encoded` and `encode_answer_outcome` for 0.2 and 0.3 (`compat_0_4.rs:678-698`).
- 0.4's record shows the capture commit: `ea1b71a` "Frozen 0.3 baseline, captured from the unchanged `dc25b11` sources" (`261208-contract-0-4-window-phas/construction/code-generation/code-summary.md:22`).

### C-6 What does not exist

There is **no frozen 0.4 record**: no `outcomes-0-4.tsv`, no `generated-0-4.jsonl` and no `capture_outcomes_0_4`; a grep over `crates`, `scripts`, `fixtures`, `docs` and `README.md` finds neither name. The `src` tree hashes the next capture's guard would record are those of `448c679`/`90030ec` listed at the top of this file. Nothing in the repository at `90030ec` is changed from `448c679` in those four trees, so a 0.4 baseline captured now is still captured "from the unchanged build".

## Questions Q1 to Q6 (facts and evidence)

### Q1 Where would a ratio or `p/q` tempo enter `parse_tempo` and the decoder, and what else reads the original tempo text?

- **Decoder**: the tempo is a string read by `read_tempo` (`decode.rs:758-771`) into `Tempo.value: String` ("exactly as supplied", `request.rs:15-18`); `TEMPO_FIELDS = ["value","note","dotted"]` (`decode.rs:210`); an extra member is `unknown-field` at `tempo.<name>` (`:730-734`). The decoder does not interpret the text.
- **Engine**: the one call is `parse_tempo(&tempo.value, &limits)` in `validate_timeline` (`api.rs:677`); `parse_tempo` (`timeline.rs:272`) returns an `ExactFraction`, and `Timeline::new` takes an `ExactFraction` (`timeline.rs:124`), so a `p/q` spelling needs only a new branch in `split_tempo` (`:246`) or a new parse function, plus its own limits in `Limits` (`input.rs:176`, `api.rs:554-565`) and `LimitName` values (`input.rs:117`). `Timeline::new` rejects tempo ≤ 0 (`:132`).
- **Readers of the original text**:
  - `contract/src/encode.rs:69` (`encode_request` writes `request.tempo.value` as written) and `fixtures.rs:117`, `:617` (the fixture writer and reader).
  - `contract/src/recorded.rs:90`, `:136`: `LookupKey.tempo_text` — the lookup key is the text as written; `contract-summary.md:1349`.
  - `messages.rs:523-541`, `:573-588`, `:107`: error texts and the display name "Tempo value"; the digit-count messages contain the number 6 as literal text.
  - `viewer-core/src/settings.rs:204-205`, `:316-321`, `:10-12`: the viewer keeps the tempo text as typed and sends it untrimmed; `timetravel-viewer/src/app.rs:167-173` is the input element; `timetravel-viewer/src/measure_logic.rs:21` embeds the refused `0000000120` request.
  - `fixtures/raw/limit-regression-tempo-0000000120.json` and `compat.rs:800` pin the ten-digit text as `limit-exceeded`; `compat.rs:6-20` and `variants.json` record 28 spellings of 120.
  - **Result echo**: none. `GridResult` carries `version`, `range`, `bars`, `positions`, `unavailableSpans` (`result.rs:181-194`); no result type echoes the tempo.
- The contract's magnitude figure (about 6.2 x 10^22) assumes a decimal tempo with at most 6 and 6 digits (`contract-summary.md:34`).

### Q2 Which structures carry bar numbers; would bar 0 or a negative bar pass the positive-whole-number checks?

- **They would not pass.** `WholeNumber` can be negative (`number.rs:12-17`, `parse` accepts a leading `-`); `whole_input` maps it to `WholeInput::Negative` (`api.rs:567-576`); `WholeInput::is_below_one` is true for `Negative` and `Value(0)` (`input.rs:35-37`) and `positive_within` returns `PositiveWholeNumber` for them (`input.rs:60-72`). So `startBar` 0 or negative, `barCount` 0 or negative and a coordinate `bar` 0 or negative are `invalid-field` `positive-whole-number` (`api.rs:1356-1358` for coordinates). The request decoder reads `bar`, `span` as `whole_number` (`decode.rs:894-895`).
- Structures carrying a bar number, all `u64`: request `GridRequest.start_bar` and `bar_count` (`WholeNumber`, `request.rs:35-55`); `CoordinateInput.bar` (`request.rs:335`); engine `Coordinate` (`operations.rs`), `BeatSpan.bar`, `Bar.bar` (`range.rs:54`, `:103`), `BarRange.start_bar` (`:138`), `GridPosition.bar` (`generator.rs:189`), `Location.bar` (`exact.rs:1156`), `Tick.bar` (`timing.rs:190`), `Bars` (`count.rs:107`), `Placed.bar` (`cycle.rs:79`); results `Bar`, `MusicalCoordinate` (`result.rs:64`, `:114`); viewer `PositionKey.bar` (`grid.rs:64-86`), `UnavailableSpan.bar` (`tiles.rs:47`), `WindowRequest.first_bar` (`planner.rs:31-35`).
- Engine functions that turn "bar 0" into an error value: `range.rs:234` (`ZeroBar`, mapped to `internal-failure` at `api.rs:485-524`), `exact.rs:1253`, `:1297`, `operations.rs:299`, `count.rs:79` (all `DivisionByZero`, mapped to `internal-failure` by `map_exact_error` `api.rs:476-481`).
- Viewer: `bar_start` takes a signed difference `i128::from(bar) - i128::from(anchor_bar)` (`tiles.rs:632-640`) so arithmetic below the anchor works; `bar_of` returns `None` for a negative offset and requires `u64::try_from(whole)` (`estimate.rs:146-152`).

### Q3 How does `FramePosition { frame, remainder }` store a negative position today?

- The fields are `frame: i128` and `remainder: ExactFraction` with remainder in [0, 1) (`exact.rs:354-357`, doc `:351-353`). `from_fraction` computes `frame = value.floor()` (`div_euclid`) and `remainder = numerator.rem_euclid(denominator) / denominator` (`:364-377`), which for −7/2 would be frame −4 and remainder 1/2 — a valid floor-plus-non-negative-remainder form — but it first refuses `numerator < 0` with `ExactError::Negative` (`:365-367`). `tests/exact.rs:178-182` pins `from_fraction(-1/2) == Err(Negative)` ("a position before the origin has no whole-frame address").
- The type itself can hold a negative `frame`: `SplitTime::position()` builds a `FramePosition` by a struct literal with no check (`exact.rs:613-618`), but `SplitTime::new` refuses negatives (`:459-462`).
- Its methods are sign-correct for the floor form: `frames()` returns `[frame, frame+1]` when the remainder is non-zero (`:397-405`), `nearest_frame()` is `frame` or `frame + 1` by `remainder.nearest()` (`:411-418`), `to_fraction()` is `frame + remainder` (`:423-425`).
- On the wire the result `FramePosition.frame` is a decimal string, unsigned by schema (`result.rs:39-44`, `outcome-0.4.schema.json:26-30`); signed strings exist for the `locate` residual (`SignedFraction`, `result.rs:267-278`; schema `:31-35`) and the `phase` cycle index (`result.rs:384-390`).

### Q4 How do `floor` and `nearest` treat half-ties for negative values?

- `floor`: toward −∞ (`exact.rs:280-282`; `tests/exact.rs:73`: `frac(-1,2).floor() == -1`). `ceil` of −1/2 is 0 (`tests/exact.rs:74`).
- `nearest`: `floor` plus the Euclidean remainder; the remainder is ≥ 0, and the rule `remainder >= denominator - remainder` goes up (`exact.rs:303-317`). So an exact half goes to the **greater** value for every sign: −1/2 → 0, −3/2 → −1, −5/2 → −2 (by the code; computed by hand). The documented rule is "an exact half goes to the later (greater) one" (`:300`).
- The tests of `nearest` use only non-negative values (`tests/exact.rs:141-154`, `:457`); no test pins a negative tie. `FramePosition::nearest_frame` inherits the rule through `remainder.nearest()` (`:411-418`).
- The viewer's display rounding differs: `Ratio::decimal` "rounded half up (half away from zero when negative)" (`ratio.rs:140-170`), so −1/2 displays as −1 while the engine's `nearest` gives 0.

### Q5 Which operations take `startBar`, `barCount`, window or offset in ways a position before frame 0 would break?

- **grid** (`startBar`, `barCount`): `range::resolve` refuses bar 0 (`range.rs:233-238`); `build_bar` builds starts as `FramePosition::from_fraction` (`:204-213`), refusing a negative; `generator.rs:437`; `GridPlan::expand` walks `range.bars()` (`:548-575`). The size guard multiplies by `range.bar_count()` (`:355-379`, `:627`).
- **window / count** (`firstFrame`, `endFrameExclusive`): unsigned on the wire (`decode.rs` `exact_text`; `api.rs:2647-2655`); the interval is clipped to `[0, L)` (`window.rs:166-174`); `Bars::of` assumes `lo >= 0` (`count.rs:119-136`); the endpoint check is `end > ceil(L)` (`window.rs:155-162`); the nearest-frame shift can make `lo` negative and is clamped.
- **offset** (`items[i].from`, `by`): a target below 0 is `before-origin` (`timing.rs:517-518`, `:534-535`); the source coordinate has bar ≥ 1 (`api.rs:1356-1364`); a `spans` offset uses `span_count_of` and `locate_span_count` (`exact.rs:1293-1328`), refused below 0.
- **unphase** (`items[i].cycle`): a position below 0 is `before-origin` (`cycle.rs:165-166`, `:179-180`; `api.rs:2822-2823`).
- **locate** (`times[i]`) and **phase** instants (`points`, `anchor`): frames and seconds are unsigned on the wire; `BarLayout::locate` refuses a negative time (`exact.rs:1267-1270`); `quantize` has no tick before bar 1 (`timing.rs:369-396`).
- **resolve / reexpress**: bar ≥ 1 (`api.rs:1356-1364`); `Placer::time_of` (`operations.rs:292-310`); frames of `reexpress` through `SplitTime::new` (`api.rs:1425`).
- **coincidence**: anchor like `phase`; points are `anchor + k x P` for k ≥ 0 (`coincidence.rs:11-19`).

### Q6 What would change in the viewer or fixtures if tempo or meter could change per bar?

- **Viewer**: `estimate.rs` (`E`, `row_cost`, `window_width`, `fit_rows` take one `groups`; `range_extent` multiplies one `L` by a count: `estimate.rs:66-100`, `:120-140`); `tiles.rs` `bar_length` (first bar), `shortest_beat_span` (first bar), `bar_start` (`anchor + L x (bar - anchor_bar)`), `bar_at` (`:282-300`, `:611-660`); `planner.rs` (`visible_bars` `:388-409`, `first_window` `:330-334`, `is_eligible` `:311-325`, `build_request` `:473-495`); `settings.rs` (single Counts, Meter and Grouping choices `:53-110`, one request per Update); `unavailable_*` in `tiles.rs:878-930` (a group is unavailable "in every bar of the tile"). The planner never reads a bar's own length from the engine, it extrapolates from the first loaded bar, so a change at bar `c` would make `bar_start` wrong beyond `c`. The viewer is grid-only and unchanged since `1e5d6a6` (`docs/api.md:1068`).
- **`unavailableSpans`**: one entry per division and span number, applying to every bar (`result.rs:164-172`; `contract-summary.md:623`). With a per-bar change the same span number could be available in some bars and not in others, so an entry would need a bar or a bar range; every result kind with the field changes (eight, listed in B-6).
- **offset units**: `spans` is a count of spans, with `(bar-1) x spans.len()` (`exact.rs:1293-1308`); `bars` and `whole-notes` are single constants (`timing.rs:495`, `:497`); `frames` and `seconds` are constants of the sample rate (`:493-494`). A map makes `bars` and `whole-notes` varying lengths and `spans` varying per bar.
- **phase `spans`**: "span progress" counts spans, not frames (`cycle.rs:11-18`, `phase_item` `:308-336`); `cycle_frames` returns a frame length only for a time unit, equal spans, or a whole number of bars (`:226-253`).
- **coincidence `unit-mix`**: refused when spans are unequal and units mix (`coincidence.rs:19-27`, `unit_mix_at` `:49-62`, `messages.rs:995-1003`); `lcm_of_cycles` works in spans when all cycles are in spans (`coincidence.rs:105-135`). With a map there is no constant frames-per-span, so `equal_spans` (`cycle.rs:192-199`) and the supported-cases rule of `cycle_frames` would have to be restated.
- **Fixtures**: the frozen records (`outcomes-0-1.tsv` to `outcomes-0-3.tsv`) change only if an existing request's answer changes; a map field added under a new version leaves them as they are. Every fixture folder (`fixtures/grid`, `resolve`, `reexpress`, `locate`, `offset`, `window`, `count`, `phase`, `unphase`, `coincidence`, `inverse`, `envelope`, `raw`) holds one timeline per file; none has a map. The two viewer fixtures (`fixtures/viewer/`, not opened) and the 16 grid fixtures also feed `check-shipped-markers.sh` and the recorded lookup.

## Not determined

- Whether `crates/timetravel-viewer/` (not scanned) reads the contract version, a bar length or the tempo text in a place `viewer-core` does not: only the manifest and five greps for "tempo" were read.
- The content of `fixtures/viewer/`, `fixtures/matrix/requests.jsonl` and the other fixture folders: not opened beyond names, so how many of them carry tempo text with a particular spelling is unknown.
- Whether the in-`src` tests of `runner.rs` or the bridge pin any of the version lists (only test names were read).
- Whether any consumer (`examples/rust-quickstart/`) matches exhaustively on `Answer` or on `ExactError` (not opened).
- Behaviour of `ExactFraction::nearest` for a negative tie is derived by reading the code; no test pins it and nothing was run.

## Handoff Summary

- **Intent-relevant finding**: The model of time is one timeline (one tempo, meter, grouping, sample rate) built once per request, and every operation calls the same `validate_timeline` (ten call sites, `api.rs:733`, `:1261`, `:1289`, `:1856`, `:1887`, `:2973`, `:3014`, `:3046`, `:3079`, `:3133`); the bar start `(b-1) x B` is computed by four separate implementations (`range.rs:185-197`, `exact.rs:1251`, `operations.rs:292-310`, `count.rs:70-90`) plus the viewer's `tiles.rs:632-640`; negative frames are refused in eight places with `ExactError::Negative` (`exact.rs:365`, `:460`, `:494`, `:955`, `:1269`, `:1314`) while `floor` and `nearest` and the `(frame, remainder)` layout are already sign-correct; the wire has no negative frame, the only signed result fields are the `locate` residual and the `phase` cycle index; field lists are per operation and not per version (`decode.rs:716-726`); no frozen 0.4 record exists, and the `src` tree hashes a capture would guard on are those of `448c679` and `90030ec` (identical).
- **Risks / follow-up**: (1) A 0.4 baseline (`outcomes-0-4.tsv`) has to be captured from the unchanged `448c679` sources before any `crates/*/src` edit, with the existing guard (`git diff --quiet HEAD -- crates`, four tree hashes); once any source changes the guard refuses forever. (2) Test data is 1,625,629 of 2,000,000 bytes (`check.sh:635`); a new record counts against it and must be added to `TEST_DATA_REQUIRED` (`:636`). (3) `docs/proposals/substrate-review.md` line numbers are stale; use the ones here. (4) `check.sh` hard-codes `exact_wide.rs`'s path and the package name `timetravel-engine` in steps 2b, 3, 3b, 4b and 4c (A-9); extraction of an exact crate touches all of them. (5) The project rule "ALWAYS preserve exact musical positions and elapsed times in the engine and across its public interfaces" applies to any negative-position or map design: `nearest` for a negative tie and a signed `frame` string are decisions, not inherited behaviour (no test pins a negative tie). (6) The viewer, unchanged since `1e5d6a6`, sends 0.1 grid requests only and extrapolates the bar length from the first loaded bar; browser evidence for every release after 0.1 is limited to the clean-delivery smoke and the 13 recorded-mode checks (`substrate-review.md` Tier 1 closeout), so any viewer change inherits unverified Safari, Firefox and screen-reader checks.
