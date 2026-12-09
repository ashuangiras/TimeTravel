# Code Generation plan: Tier 2 final increment, the public exact-arithmetic crate (U5 restructure, U6 extraction)

**Revision 1 (owner's Request Changes, 2026-12-09).** Changes: (1) the advisory review and any source fixes now come **before** the final candidate is frozen, and the one full run of each check is on that frozen SHA (Steps 6 and 7); the U5 gate is explicit (Step 3); (2) the downstream example is verified from a temporary standalone Cargo package whose only direct dependency is `timetravel-exact` by path, and the same file is the crate's doctest; (3) the `SplitTime` exception to ADR-004 is recorded in the B5 decision record (`decision-record.md`, beside this plan), and `Num`'s failure conditions are documented apart from the reduced-result size bound. Unchanged: one delivery, separate source commits for U5 and U6, `SplitTime` and `FramePosition` as support types, no `timetravel_engine::exact` with a migration note, `timetravel-exact` with `publish = false`, the size-S baseline under the existing cap, separate merge and push approvals.

## Summary

One delivery, two source commits: **U5** moves the timeline-shaped items out of `exact.rs` inside the engine (no new crate, nothing else changes), then **U6** moves the now self-contained arithmetic into a new workspace crate, `timetravel-exact`. Contract 0.7, every wire answer, the viewer, the fixtures and the schemas stay as they are. Rust only. Base: `main` = `origin/main` = `1b32b28da50bad72e1683e30ded895ce13db827f` (B4, verified, pushed). Branch: `b5-u5-u6-exact-crate`.

The crate is the last open Tier 2 item (`docs/proposals/substrate-review.md` §3, Tier 2 item 4; Tier 2 requirements FR5; units U5 and U6 of `261208-tier2-time-structure`). **Tier 2 is recorded as complete only after B5 (this delivery) is on `origin/main`**, by a separate docs-only closeout record (Step 10).

## Sources

`docs/proposals/substrate-review.md` (Tier 2, §7 step 5, D12, A8, and the Tier 1 closeout record); `261208-tier2-time-structure/inception/units-generation/{unit-of-work.md, tier2-roadmap-and-first-increment.md}` (U5, U6, §2, §5, §6); `domain-design/decisions.md` ADR-004; `requirements.md` FR5, FR6.5; the code at `1b32b28` (`crates/timetravel-engine/src/exact.rs` 1,370 lines, `exact_wide.rs` 494, `tests/exact.rs` 1,544, `scripts/check.sh`); the B4 checkpoint and Build and Test records.

## Approval gates (all of them)

1. **This plan** (Plan Approval). No code, test, fixture or script is edited before it.
2. **Code Generation completion**, after the advisory review and its fixes, the freeze, and the one full run of each required check on the frozen SHA.
3. **Build and Test.**
4. **Squash merge**, **push** (each separate); after the merge, the diff check against the tested commit and `verify-clean-checkout.sh` on the exact squash SHA (`Full run: yes`) before the push request.
5. **Tier 2 closeout record**, a separate docs-only change after B5 is on `origin/main`, with its own merge and push approval.

Skipped: Reverse Engineering, Requirements Analysis (the approved Tier 2 design record stands in); the plan runs no CI Pipeline (the local command is the check). The advisory architect review runs **once, before the freeze** (Step 6); it asks nothing of you.

## Decisions this plan makes (change any at approval)

| ID | Decision | Why |
|---|---|---|
| D1 | `SplitTime` and `FramePosition` **move with the crate**, as the support tier (below). `BarLayout`, `Location`, `coprime_count`, `coprime_count_by_primes` and `distinct_prime_factors` **stay in the engine**. This is an **exception to ADR-004** (it names `SplitTime` as timeline-shaped), recorded in the B5 decision record (`decision-record.md`: the ADR's text, the exception, the reason, the consequences, the alternatives rejected). ADR-004 itself is not edited. | `Num::from_split_time` and `Num::to_split_time` name `SplitTime`, and `SplitTime` uses the private wide module and `ExactFraction`'s private fields (`exact.rs` lines 739, 912, 447). A whole-plus-remainder number takes a plain divisor or ratio (`seconds(u64)`, `scaled(u64, u64)`): it has no tempo, meter, bar or span in it. Moving it to the engine would need a redesign of `Num`'s conversions, a larger and riskier change. |
| D2 | **No re-export.** `timetravel_engine::exact` ceases to exist; the engine's tests and `timetravel-measure` import `timetravel_exact`. | `exact.rs` says "Internal: not part of the consumer API"; `docs/api.md` promises no stability. A re-export would publish the support tier twice. A one-paragraph migration note goes in `docs/api.md`. |
| D3 | Crate `timetravel-exact` at `crates/timetravel-exact`, library name `timetravel_exact`. `publish = false`, `version.workspace` (0.1.0). | Matches the other crates and team.md ("hosting and publishing are later decisions"). |
| D4 | The engine keeps a `force-wide` feature that forwards to the crate's (`force-wide = ["timetravel-exact/force-wide"]`). | `check.sh`, `timetravel-measure` and the shipped-build proofs name `timetravel-engine/force-wide`; they keep working unchanged in meaning. |
| D5 | The 0.7 baseline is **size S** (10 seeded requests for each of the ten operations, plus 20 arithmetic corner cases), measured at capture, with a stop rule. Cap stays 3,000,000. | See "Fitting the evidence in the cap". |
| D6 | The Tier 2 closeout is **not** part of this delivery. | The owner's instruction: complete only after B5 ships. |
| D7 | The advisory review and every source fix it causes come **before the freeze**; the full checks run once on the frozen SHA. | Owner's request; it removes the B4 pattern of a review after the full run. |
| D8 | The downstream example is **one file** used three ways: the crate's example, its doctest (`include_str!`), and the program of a **temporary standalone package** that depends on `timetravel-exact` alone, by path. | Owner's request; it proves the documented stable API is enough for a real outside caller. |

## The minimal public Rust API

Two tiers in one crate, both public to Rust, with different promises.

**Stable tier** (documented, the only part a downstream caller should use):

| Item | Surface |
|---|---|
| `MAX_MAGNITUDE: i128` | `2^127 - 1`, the bound on a **reduced** result |
| `ExactError` | `Overflow`, `DivisionByZero`, `Negative` (unchanged; `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`) |
| `ExactFraction` | `new`, `from_integer`, `numerator`, `denominator`, `is_zero`, `is_integer`, `floor`, `ceil`, `nearest`, `checked_add`, `checked_sub`, `checked_mul`, `checked_div`; `Ord`, `Hash`, `Copy` |
| `Num` | `from_integer`, `from_fraction`, `plus`, `minus`, `times`, `divided_by`, `negated`, `floor`, `ceil`, `compare`, `is_zero`, `is_negative`, `gcd`, `lcm`, `to_fraction`; `Display`, `Clone`. Never refused for size; only `to_fraction` judges the bound |

**Support tier** (`#[doc(hidden)]`, public only because the engine, in another crate, needs it; **no promise, may change in any commit**): `FramePosition`, `SplitTime`, `WIDE_FORCED`, `Num::from_split_time`, `Num::to_split_time`, `Num::floor_u64`, `Num::floor_i64`, `Num::ceil_u64`, `Num::ceil_i64`, `Num::distance`. The rest of `ExactFraction`/`Num` that the engine alone uses stays in the stable list above only if it is listed there; anything not listed is `pub(crate)` or hidden.

Never public: the wide representation, the big-integer crate, any timeline vocabulary (tempo, meter, bar, span, sample rate). `#![forbid(unsafe_code)]`; num-bigint pinned `=0.5.1` and named in one file only.

**Stability policy** (written into the crate docs and `docs/api.md`):
1. Pre-1.0, **path or git-revision use inside this repository family only**; no registry publishing, no semver promise to third parties.
2. The stable tier changes only with an owner-approved entry in `docs/api.md` ("Exact crate changes") and a migration note. Its **behaviour** is frozen by the moved arithmetic tests and the recorded 0.1 to 0.7 answers: exactness, floor and nearest rules (an exact half goes to the later value), the `2^127 - 1` bound on reduced results only, and "a wide intermediate alone never refuses".
3. The support tier may change without notice. `ExactError` gains a variant only as a stable-tier change.
4. The `force-wide` feature is a test and measurement switch, not part of the API; a shipped build never enables it (the existing `check.sh` proofs remain).
5. Rust 1.93 (`rust-version`), edition 2024, as the workspace.

**Failure conditions, documented apart from the size bound.** Two different things can make an operation return `Err`, and the crate docs, `docs/api.md` and a pinning test (`tests/failure_conditions.rs`, written red first in Step 2) keep them apart:

- **An operation fault**: a division by zero or a negative operand where the operation needs a positive one. These do not depend on size.
- **The reduced-result size bound** (`MAX_MAGNITUDE`, `2^127 - 1`): applied only where a value becomes a bounded **output**, never to an intermediate. A wide intermediate alone never refuses.

`Num` (never refused for size, except by `to_fraction`), read from the code at `1b32b28`:

| Operation | Returns | Can it fail before `to_fraction`? | Error and condition |
|---|---|---|---|
| `from_integer`, `from_fraction`, `compare`, `is_zero`, `is_negative` | plain value | no | infallible |
| `plus`, `minus`, `times`, `negated`, `floor`, `ceil` (and the support-tier `distance`, `ceil_i64`, `ceil_u64`) | `Result` | **no input makes them fail in this version** | the `Result` is kept for the arithmetic's own checked steps; a 128-bit overflow is taken over by the wide path, so no size refusal here. Callers handle the `Result`; an `Ok` says nothing about the bound |
| `divided_by` | `Result` | **yes** | `DivisionByZero` when the divisor is zero (checked first) |
| `gcd`, `lcm` | `Result` | **yes** | `Negative` when either operand is negative (checked first); `DivisionByZero` when either is zero; never for size |
| `to_fraction` | `Result` | the size bound itself | `Overflow` when the reduced numerator or denominator exceeds `MAX_MAGNITUDE`. The only size refusal in `Num`'s stable API |

`ExactFraction` (the bounded type: its results are outputs, so the bound applies to them):

| Operation | Error and condition |
|---|---|
| `new` | `DivisionByZero` for a zero denominator; `Overflow` for a component of magnitude `2^127` (`i128::MIN`) |
| `from_integer` | `Overflow` for `i128::MIN` |
| `checked_add`, `checked_sub`, `checked_mul` | `Overflow` when the **reduced** result is beyond the bound (a wide intermediate alone is not refused) |
| `checked_div` | `DivisionByZero` for a zero divisor; otherwise as above |
| `ceil`, `nearest` | `Overflow` only if the result would leave the `i128` range, which cannot happen for a value inside the bound |
| `numerator`, `denominator`, `is_zero`, `is_integer`, `floor` | infallible |

**Sequence-dependent refusal, stated as an example, not a limit.** The bound applies to **reduced outputs**, so whether an exact sum is refused depends on the numbers added in order. With one bar per segment and one-decimal tempos 100.0, 100.1, ... the start of bar 18 is exact and the start of bar 19 is `Overflow`; a 256-change map that alternates 100.0 and 100.1 answers bar 257. 256 changes is an input limit; the refusal point depends on the tempo sequence (B4 tests `remainder_one_decimal_distinct_tempos_*` and `remainder_a_256_change_map_*`). This goes in the crate docs and into two of the baseline's corner cases, labelled as such.

## A working example for a downstream Rust caller

`crates/timetravel-exact/examples/downstream.rs` is **one file with three uses** (D8):
1. the crate's example (`cargo run -p timetravel-exact --example downstream`);
2. the crate's **doctest**, by `#![doc = include_str!("../examples/downstream.rs")]` inside a fenced block of the crate docs, so the documented snippet cannot drift from the file (the smaller snippets in the failure tables are separate short doctests);
3. the `main.rs` of a **temporary standalone Cargo package**, below.

It uses only the stable tier, asserts its own results (so the doctest checks them too) and prints them:

```rust
use timetravel_exact::{ExactError, ExactFraction, Num};

fn main() -> Result<(), ExactError> {
    // 400/3 quarter notes a minute at 48 kHz: frames per quarter = 60 * 48000 / (400/3).
    let tempo = ExactFraction::new(400, 3)?;
    let frames_per_minute = ExactFraction::from_integer(60 * 48_000)?;
    let per_quarter = frames_per_minute.checked_div(tempo)?;
    assert_eq!((per_quarter.numerator(), per_quarter.denominator()), (21_600, 1));
    println!("frames per quarter: {}", per_quarter.floor());
    // Exact, never float: 1/3 + 1/6 = 1/2.
    let half = ExactFraction::new(1, 3)?.checked_add(ExactFraction::new(1, 6)?)?;
    assert_eq!((half.numerator(), half.denominator()), (1, 2));
    println!("1/3 + 1/6 = {}/{}", half.numerator(), half.denominator());
    // A wide intermediate is fine; only a reduced result beyond 2^127 - 1 is refused.
    let wide = Num::from_integer(i128::MAX).times(&Num::from_integer(4))?;
    assert!(wide.to_fraction().is_err()); // 2^129 - 4: beyond the bound as an output
    let back = wide.divided_by(&Num::from_integer(8))?; // i128::MAX / 2: fits
    assert!(back.to_fraction().is_ok());
    println!("wide intermediate refused as an output, reduced result kept: true");
    Ok(())
}
```

Expected stdout (derived by hand, not by running the crate first): `frames per quarter: 21600`, `1/3 + 1/6 = 1/2`, `wide intermediate refused as an output, reduced result kept: true`.

**Standalone verification (D8; a new `scripts/verify-exact-example.sh`, run as `check.sh` step 3d and on its own during development).** It creates, under `target/exact-example/` (inside the project, outside the workspace, removed at the end), a package with its own empty `[workspace]` table whose manifest names **exactly one dependency**, `timetravel-exact = { path = "../../crates/timetravel-exact" }`, copies `examples/downstream.rs` to `src/main.rs`, and then: (a) `cargo metadata --no-deps` shows that one direct dependency and nothing else; (b) a search proves the file names no `timetravel_engine`, `timetravel_contract` or support-tier item (`FramePosition`, `SplitTime`, `WIDE_FORCED`, `from_split_time`, `to_split_time`, `floor_u64`, `floor_i64`, `ceil_u64`, `ceil_i64`, `distance`); (c) `cargo run --offline` builds and prints exactly the three expected lines; (d) `cargo tree` shows `num-bigint v0.5.1` below `timetravel-exact` only. The workspace `Cargo.lock` is copied in to pin the versions. `docs/api.md` gets "Using the exact crate from another Rust program" with this manifest and example.

## Steps (commits on `b5-u5-u6-exact-crate`, in order)

### Step 1: freeze the 0.7 baseline (commit 1, no `src` change)

Captured **from the unchanged tree**, before any edit under `crates/`, by a new test `crates/timetravel-engine/tests/compat_0_8.rs` (the name follows the sequence: it captures 0.7, as `compat_0_7.rs` captured 0.6), which refuses to run unless the four `src` trees (`timetravel-contract`, `-engine`, `-cli`, `-bridge`) hash to the values it records and `git diff --quiet HEAD -- crates` is clean. Files: `fixtures/compat/outcomes-0-7.tsv` and `generated-0-7.jsonl` (a SplitMix64 seed recorded in the header, 10 requests for each of the ten operations at version 0.7, 20 arithmetic corner cases). **The corner cases:** requests that force the wide path (tempo and rate corners), reduced outputs at the bound and one past it, the B4 one-decimal map (bars 17, 18 and 19 as a sequence-dependent example), the four coprime 12-digit tempos, and a map that alternates two tempos to bar 257. A result is recorded by byte length and SHA-256, an error by exact text. `TEST_DATA_REQUIRED` gains the two files. The record is never edited afterwards.

### Step 2: red tests (commit 2)

Written first, against the intended paths (they do not compile or fail until Steps 3 and 4, as the B3 typed tests did):
- `crates/timetravel-engine/tests/layout.rs`: `BarLayout`, `Location`, `coprime_count*` at `timetravel_engine::{layout, coprime}`, with the same cases as the ones in `tests/exact.rs` today (moved, not rewritten).
- `crates/timetravel-exact/tests/api_surface.rs`: the stable tier compiles and behaves as the table says.
- `crates/timetravel-exact/tests/failure_conditions.rs`: one assertion per row of the two failure tables (which operations can fail, with which error, and that `plus`, `times` and the like do not refuse a wide intermediate), including inputs past the bound.
- `scripts/verify-exact-example.sh` (the standalone-package check, below), which fails until the crate and the example exist.
Failing output is recorded in `red-green-evidence.md`.

### Step 3: U5, the restructure (commit 3, still one crate)

Move `BarLayout`, `Location`, `coprime_count`, `coprime_count_by_primes` and `distinct_prime_factors` out of `exact.rs` into `layout.rs` and `coprime.rs` of the engine; update `timeline.rs`, `timing.rs`, `count.rs`. Nothing else changes.

**The U5 gate (all must hold before Step 4 starts; a failure stops the work and goes back to you):**
1. `exact.rs` and `exact_wide.rs` contain no `crate::` path, no `use` of an engine module and no timeline word (tempo, meter, bar, span, sample rate), checked by a search and by the compiler.
2. `layout.rs` and `coprime.rs` use `exact` only through its public items (the same items the crate will export), so nothing private crosses the future crate boundary.
3. `cargo test -p timetravel-engine --locked` limited to the targeted set (layout, timeline, timeline_map, count, the fast part of `reference_model`) passes, and the replays of **every frozen record, including the new 0.7 baseline**, pass with no exception.
4. `git diff -M` shows the moved items as moves (bodies unchanged apart from paths and imports).
5. `cargo fmt --all -- --check` and clippy on the engine are clean.

### Step 4: U6, the extraction (commit 4)

`git mv` `exact.rs` to `crates/timetravel-exact/src/lib.rs` and `exact_wide.rs` to `src/wide.rs` (the `#[path]` line goes); `tests/exact.rs` moves to the crate (imports renamed); add the crate to the workspace; the engine depends on it, and `num-bigint` moves from the engine's manifest to the crate's (the engine keeps `num-rational` as a dev-dependency); `force-wide` forwarding (D4); `timetravel-measure` imports `timetravel_exact::WIDE_FORCED`; `Cargo.lock` changes only by the new package and the moved dependency edge; `scripts/check.sh` follows (below). No behavioural edit: a diff of the moved files shows renames and imports only.

### Step 5: API tiers, example and documents (commit 5)

`#[doc(hidden)]` on the support tier and the visibility pass that leaves only the stable table public; the crate docs (what it is, the bound, the two tiers, the stability policy, the two failure tables, the sequence-dependent refusal example, the doctest by `include_str!`); `examples/downstream.rs`; `scripts/verify-exact-example.sh` made green and registered as `check.sh` step 3d; `docs/api.md` (the section "Using the exact crate from another Rust program", the failure conditions, the migration note for `timetravel_engine::exact`), `README.md` crate list, comments that say "the engine's exact module"; the B5 decision record `decision-record.md` finalized (D1 to D8, the ADR-004 exception); the checkpoint `docs/checkpoints/b5-u5-u6-exact-crate.md`.

### Step 6: the advisory review and its fixes, before the freeze

One advisory architect review of the whole branch (`aidlc-architecture-reviewer-agent`) is requested through the engine's review step **now**, with the checkpoint and records already written. Its findings are fixed in **separate source commits** (each with its targeted checks), then the review's verdict is recorded. The review asks for no approval from you. Only documents and intent records may change after the freeze. If the engine refuses to record a review at this point, the same review runs here as an advisory pass and is recorded at the gate with its date; the position before the freeze is what matters.

### Step 7: the freeze and the one full run

The frozen candidate is the branch head after Step 6. `cargo llvm-cov clean --workspace`, then `bash scripts/check.sh` and `bash scripts/check-recorded.sh` **once each on that exact SHA**, with the wall-clock wrapper and `caffeinate`. The SHA is recorded as the tested commit. Everything later reuses those results (rules below).

### Step 8: records

`code-summary.md`, `traceability.json`, `red-green-evidence.md`, the checkpoint's results section, written after the run (documents only, so the tested-SHA attribution stands).

### Step 9: Build and Test, merge, push (separate approvals)

Build and Test reuses the evidence, attributed to the tested SHA. Merge: one squash commit including the intent record, leaving out the audit shards, `docs/time-travel-capabilities.md`, `intents.json`, `memory/project.md` and the two raw run logs. After the merge: the squash is compared with the tested commit and the full results are reused only if the differences are the approved documentation and intent records (otherwise I stop and show the diff); then `bash scripts/verify-clean-checkout.sh <exact squash SHA>` with no step omitted (`Full run: yes`); then the push request.

### Step 10: Tier 2 closeout (after B5 is on `origin/main`)

A docs-only change adds the Tier 2 closeout record to `docs/proposals/substrate-review.md` (what shipped: 0.5, 0.6, 0.7 and the crate, with commits and evidence; what stays deferred: viewer adoption, ramps, sample-rate changes, pickup bar). It is the first and only place Tier 2 is called complete, and it needs its own merge and push approval.

## Checks while developing (targeted) and the one full run

| After | Targeted command |
|---|---|
| Step 1 | `cargo test --release -p timetravel-engine --locked --test compat_0_8 -- --ignored --exact capture_outcomes_0_7` (once), then the replay tests of `compat_0_2` to `compat_0_8` |
| Step 2 | `cargo test -p timetravel-engine --locked --test layout` (expected to fail to compile); `bash scripts/verify-exact-example.sh` (expected to fail) |
| Step 3 | **the U5 gate** above: the search, `cargo test -p timetravel-engine --locked` on `layout`, `timeline`, `timeline_map`, `count`, `compat_0_2` to `compat_0_8`, `replay_0_5` to `replay_0_7`, the fast part of `reference_model`; `git diff -M`; `cargo fmt --check`; clippy on the engine |
| Step 4 | `cargo test -p timetravel-exact --locked`, `cargo test -p timetravel-engine --locked --features force-wide --test compat_0_8`, `cargo tree -p timetravel-engine --locked` (the num-bigint edge), the `check.sh` steps 3 and 3b in isolation |
| Step 5 | the doctest (`cargo test -p timetravel-exact --doc --locked`), `bash scripts/verify-exact-example.sh`, `cargo run -p timetravel-exact --example downstream --locked`, `cargo doc -p timetravel-exact --no-deps`, `failure_conditions` |
| Step 6 fixes | only the checks the fix touches, plus the U5-gate search if `exact` changed |

No full `check.sh` between steps. **Rule after the freeze:** if a later commit changes code, fixtures or verification scripts, only the checks the diff affects are rerun; if only documentation and intent records change, the full results carry forward attributed to the tested SHA.

## How unchanged 0.7 behaviour is verified

1. **The frozen 0.7 baseline** (Step 1) replays equal on the extracted build: every result by byte length and SHA-256, every error by exact text, no inventoried exception (there is no version bump, so the exceptions inventory must be empty and any difference stops the work).
2. **Every earlier record** (`compat_0_2` to `compat_0_7`, `replay_0_5` to `replay_0_7`) and the 821-request matrix in its four variants, unchanged, with no edit to a frozen file or hash.
3. **The 0.7 fixtures** (108 files) and the 30 `changes` probes on the four surfaces (library decoded and typed, real CLI, bridge text entry, compiled Wasm), the seeded properties, the reference model, and the arithmetic tests moved with the crate, each also under `force-wide` (check.sh step 4b).
4. **A one-off pre/post differential, zero committed bytes:** the release CLI is built from `1b32b28` in a temporary worktree inside `target/` and compared with the candidate's on 20,000 seeded requests (all ten operations, versions 0.1 to 0.7, the corner cases). The count and a digest of the answers go in the checkpoint; the worktree is removed.
5. **What must not change, proven by the tree:** the `src` tree hashes of `timetravel-contract`, `-cli`, `-bridge`, `-viewer-core` and `-viewer` equal those at `1b32b28` (only Cargo manifests and `Cargo.lock` differ), `git diff 1b32b28 -- fixtures docs/schema` is empty except the baseline's two new files, and `docs/wire-reference.md` is untouched. The engine's `src` changes by moves and imports only (checked by a rename-aware diff).

## Fitting the evidence in the existing fixture cap

Test data is 2,856,171 of 3,000,000 bytes (143,829 spare). The last baseline (0.6, 329 cases) took 137,055 bytes: nearly all the spare room. **Estimate for the 0.7 baseline** from that record's per-line averages (generated request about 355 bytes, outcome line about 168 bytes):

| Size | Cases | Generated | Outcomes | Total | Spare after |
|---|---|---|---|---|---|
| M (20 per operation plus the 30 probes of 0.6's design) | about 230 | about 82 KB | about 39 KB | about 121 KB | about 23 KB |
| **S (10 per operation plus 20 corner cases), proposed** | about 120 | about 43 KB | about 20 KB | **about 63 KB** | **about 80 KB** |

The 108 contract-0.7 fixtures and 30 probes already carry committed, independently derived expectations, so the baseline does not copy them; the differential (point 4 above) covers breadth at no committed cost. The moved Rust tests carry no counted data (`.rs` files are not counted) and the example is a source file. **Stop rule:** the baseline is measured when captured; if it exceeds 100,000 bytes the case count is reduced (5 per operation) before commit 1 and the measured total is shown to you; the cap (3,000,000) is not touched in this work. The projected total is about 2.92 MB.

## `scripts/check.sh` changes (Step 4, the registered command's text, not its meaning)

- `COVERAGE_PACKAGES` gains `-p timetravel-exact` (the new crate stays inside the 80 percent floor and out of the ignore pattern).
- `BIGINT_ONLY_FILE` becomes `crates/timetravel-exact/src/wide.rs`; the tree checks say the big-integer crate is reached **only through `timetravel-exact`**, whose only dependent is the engine; `direct=` reads the crate's manifest.
- The `force-wide` proofs are unchanged in meaning (the engine feature forwards); the marker is compiled into the crate under the feature.
- Steps 2, 2b, 4 and 4b include `-p timetravel-exact`; step 3c's required list gains the two baseline files; `MATRIX_TEST_COUNT` is unchanged (no new matrix variant).
- New **step 3d, downstream example (standalone package)**: runs `scripts/verify-exact-example.sh` (checks (a) to (d) above), a few seconds, offline; its package directory under `target/exact-example/` is removed afterwards.

## Risks and how they are held

| Risk | Held by |
|---|---|
| The restructure changes an answer | Step 3 is its own commit; the baseline and all records must stay green before Step 4 |
| `SplitTime` and `Num` coupling surfaces a private-field dependency | they move together (D1), so no private field crosses the boundary |
| The shipped-build proofs (marker, features) break | targeted run of `check.sh` steps 3 and 3b after Step 4, then the one full run |
| The baseline eats the cap | size S, measured, stop rule, cap untouched |
| A downstream caller depends on `timetravel_engine::exact` | documented as internal; migration note in `docs/api.md` (D2) |
| The long full run hangs or the Mac sleeps | the wall-clock wrapper and `caffeinate`; results attributed to commits |
| The viewer is changed by accident | tree-hash check of the viewer crates (point 5) |
| The standalone package cannot resolve offline, or secretly relies on the workspace | its own `[workspace]` table, one dependency (checked by `cargo metadata`), the workspace lock copied in and `num-bigint v0.5.1` confirmed by `cargo tree`; a failure is reported, never skipped |
| The advisory review finds something after the freeze | not possible by construction: the review is Step 6, before the freeze; only documents change afterwards |

Not in this delivery: viewer adoption (its own decision, with the WebAssembly-size and latency measurements first), publishing the crate, a facade crate (A8), `#[non_exhaustive]` on `ExactError`, any wire change, the Tier 2 closeout.

## Assumptions

- The B4 squash `1b32b28` is the base and `origin/main` equals it (verified at push).
- A rename-aware git diff (`-M`) is enough to show that the moved files changed only by imports and paths.
- Browser behaviour is unaffected (no viewer, bridge-source or contract change); the browser step of `check-recorded.sh` still runs, in headless Chrome only, and the unverified browser items stay unverified.

## Testing Contract

```json
{
  "version": 1,
  "methodology": "custom",
  "source": "team",
  "ordering": "For the engine and the contract, exact-value, range-boundary and cross-surface tests are written before the corresponding behaviour, and for the browser viewer, tests and checks follow each interaction as it is built, including keyboard navigation and tick inspection.",
  "scope": "bugfix",
  "test_strategy": "minimal",
  "project_type": "brownfield",
  "applicable_notes": [
    {
      "layer": "org",
      "text": "We treat tests as a first-class deliverable in every Bolt. The specific\nmethodology (TDD, BDD, ATDD, or classic test-after) is affirmed at\npractices-discovery and recorded in `team.md` under this heading with explicit\n`Methodology` and `Ordering` fields; Code Generation resolves those fields\nindependently from coverage, tooling, and scope notes.\n\nWhen no posture has been affirmed, our default per scope is:\n- **Methodology**: test-after\n- **Ordering**: implement each applicable testable layer, then write and run\n  that layer's tests.\n- `mvp`, `enterprise`, `feature`, `infra` add an 80% line-coverage\n  floor and CI execution before merge.\n- `bugfix`, `security-patch` add a targeted regression for the specific\n  bug/vulnerability and require the existing suite to remain green.\n- `express` uses the Minimal strategy: requirement-driven unit tests (one per\n  requirement, with a happy-path floor per component); existing tests remain\n  green.\n- `poc`, `refactor`, `workshop`, `classic` add no extra new-test floor and require the\n  existing suite to remain green.\n\nThe active `Test Strategy` still applies in every scope and determines test\nvolume/types. Scope floors are additive; they never reduce or replace the\nselected strategy.\n\nBuild and Test verifies defined coverage floors and affirmed quality targets;\nthey may not be weakened to make a step pass.\n\nAffirm a stricter posture in `team.md` if the team commits to one."
    },
    {
      "layer": "team",
      "text": "- **Methodology**: custom\n- **Methodology evidence**: the interview answer mixes two cadences. The engine\n  and the contract are test-first, and the browser viewer is test-after, so the\n  answer fits none of tdd, bdd, atdd or test-after alone.\n- **Ordering**: For the engine and the contract, exact-value, range-boundary and cross-surface tests are written before the corresponding behaviour, and for the browser viewer, tests and checks follow each interaction as it is built, including keyboard navigation and tick inspection.\n- Coverage: an 80% line-coverage floor, scoped to the engine. Line coverage is the\n  share of source lines that tests execute.\n- One documented local command runs formatting, lint, build, tests and coverage.\n  We run it before each merge.\n- The approved acceptance checks are required independently of the coverage\n  percentage. Reaching 80% does not replace them.\n- Cross-surface contract checks (library, CLI and WebAssembly bridge) are\n  automated from the first slice.\n- Browser acceptance is a manual checklist run in current Chrome, Firefox and\n  Safari first. We record which browser versions were actually tested and mark\n  the rest as unverified. Browser automation is decided later."
    }
  ],
  "obligations": {
    "strategy": "minimal",
    "strategy_volume": [
      "One verifiable test per requirement at the narrowest effective level.",
      "At least one happy-path unit test per component.",
      "Unit tests are the default; a bugfix/security scope floor may require an integration or E2E regression when that is the narrowest level that reproduces the defect."
    ],
    "scope_floor": [
      "Include a targeted regression for the bug or vulnerability.",
      "Keep the existing test suite green."
    ],
    "combination_rule": "Apply every selected-strategy obligation and every scope-floor obligation; neither replaces the other, and a targeted scope regression may add the narrowest necessary test type beyond the strategy default."
  },
  "plan_profile": {
    "methodology": "custom",
    "runner_step": "Verify the existing test runner/configuration and record the exact unit-scoped command.",
    "runner_ready_before_first_test": true,
    "testable_layers": [
      "Data model / database behavior",
      "Repository / data access",
      "Business logic",
      "API / endpoint",
      "Frontend behavior"
    ],
    "steps": [
      "Project structure and production configuration skeleton.",
      "Verify the existing test runner/configuration and record the exact unit-scoped command.",
      "Custom ordering - For the engine and the contract, exact-value, range-boundary and cross-surface tests are written before the corresponding behaviour, and for the browser viewer, tests and checks follow each interaction as it is built, including keyboard navigation and tick inspection.",
      "Implementation and tests - preserve that exact ordering; do not convert it to layer-local TDD.",
      "Environment/build configuration.",
      "Documentation and traceability."
    ]
  },
  "input_sha256": "sha256:9f709a573d82d2917bc40b8709fde2c4c254a46aaacc0cf2893cd231d7b46def",
  "contract_sha256": "sha256:f919b068e92e2095ce8ec4f5818fc718b7b029f621bfa96c48cb19aef74a0aef"
}
```
