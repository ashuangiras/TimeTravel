# Dependency map: Tier 2 units

Design-only. This file describes **what can depend on what**, not an implementation order. The one thing the owner asked for at Gate 4, a recommended first increment, is in [`tier2-roadmap-and-first-increment.md`](./tier2-roadmap-and-first-increment.md); the plan for it is Delivery Planning's.

A Unit depends on every Unit whose code or tests it needs in order to build or pass. Other couplings are listed in the second table, in two groups: **hard** (cannot be avoided or the work is wrong) and **helpful** (ordering that lowers cost or risk but is not required). The code decides which group a coupling is in; where the answer depends on a choice the owner has not made, the entry says so.

## Dependency DAG (edges of the code)

```mermaid
graph TD
  u1-rational-tempo --> u0-baseline-0-4
  u2-preroll --> u0-baseline-0-4
  u3-timeline-lookup --> u0-baseline-0-4
  u5-exact-types-split --> u0-baseline-0-4
  u4-tempo-meter-maps --> u3-timeline-lookup
  u6-exact-crate --> u5-exact-types-split
```

Text fallback: U0 (the frozen 0.4 baseline) is the root. U1, U2, U3 and U5 each depend on U0 only. U4 (maps) depends on U3 (the lookup) and, through it, on U0. U6 (the crate) depends on U5 (the type move) and, through it, on U0. There is no cycle.

```yaml
units:
  - name: u0-baseline-0-4
    kind: spec
    depends_on: []
  - name: u1-rational-tempo
    kind: library
    depends_on: [u0-baseline-0-4]
  - name: u2-preroll
    kind: library
    depends_on: [u0-baseline-0-4]
  - name: u3-timeline-lookup
    kind: library
    depends_on: [u0-baseline-0-4]
  - name: u4-tempo-meter-maps
    kind: library
    depends_on: [u3-timeline-lookup]
  - name: u5-exact-types-split
    kind: library
    depends_on: [u0-baseline-0-4]
  - name: u6-exact-crate
    kind: library
    depends_on: [u5-exact-types-split]
```

## Hard dependencies and helpful refactors

| # | From | On | Kind | Evidence and reasoning |
|---|---|---|---|---|
| 1 | every code unit (U1 to U6) | U0 | **Hard by instruction and by the guard's design** | The owner asked for the baseline to be captured first (FR6.1). The capture guard (`git diff --quiet HEAD -- crates`, at `compat_0_3.rs:471` and `compat_0_4.rs:641`, plus four recorded `src` tree hashes identical at `448c679` and `90030ec`) refuses a capture once any recorded source tree differs, and a Rust-only unit changes those trees as much as a wire change does. The pinned commit would still allow a later capture from a clean checkout, so the code alone does not force the order; the instruction does. Precedent: each release froze the previous version first. ADR-006 cites `compat_0_3.rs:469`, which is a doc comment. |
| 2 | U4 (maps) | a bar-start and length lookup | **Hard that a lookup exists; helpful that it ships alone as U3** | Maps vary the bar length and the span lengths by bar, and five blocks read the built `Timeline` directly, so a map cannot be added without moving those readers behind a lookup (ADR-003). That is unavoidable work. Doing it as its own behaviour-preserving release (U3) is the helpful part: the frozen records and the agreement checks then prove it changed nothing, before any segment exists. Doing both in the map release is possible but puts the refactor and the new behaviour under one set of fixtures. |
| 3 | U6 (crate) | U5 (restructure) | **Helpful, hard only for the recommended boundary** | If the crate is extracted with the boundary of ADR-004 option A (no timeline vocabulary), `BarLayout`, `Location`, `SplitTime`'s sample-rate methods and the coprime-count helpers must leave `exact.rs` first, and `Num`'s conversions to and from `SplitTime` (`exact.rs:728`, `:902`) must be settled, because `Num` stays while `SplitTime` uses the private `wide` module and `ExactFraction`'s private fields. So U5 is a restructure, not a file move, and the U6 to U5 edge is necessary but not sufficient on its own: the `Num`/`SplitTime` seam is U5's design question. Under option B (extract all of `exact.rs`) there is no U5, and the public API would carry `SplitTime::seconds` and `scaled` with a sample rate. The edge in the DAG assumes option A. |
| 4 | U1, U2, U4 among themselves | one linear version list, and shared files | **Hard for version numbers at release; the rest are file overlaps; order open** | Each adds a minor version, so the numbers are strictly linear when released. They also edit the same version list, version-aware unknown-field lists (today keyed per operation, not per version), messages and `MATRIX_TEST_COUNT`, and they draw on one test-data headroom of 374,371 bytes; those are merge conflicts if built in parallel, and the cap is a script constant (`TEST_DATA_LIMIT_BYTES`) that the owner could change at Gate 6. Each wire unit after the first also freezes its predecessor's version as the earlier releases did. Which goes first is not fixed by the code. |
| 5 | U4 (maps) | U1 (rational tempo) | **Helpful** | Each segment of a map carries a tempo. If the tempo spelling is chosen first, a segment embeds the final shape; if maps come first, the segment shape is revisited when a second spelling arrives. Nothing in the code forbids either order. |
| 6 | U4 (maps) | U2 (pre-roll) | **Helpful** | A segment's start position and the bar numbering of segments before the origin depend on the origin model. If maps ship first, segment starts are at or after bar 1, and pre-roll later widens them (an additive change under a later version). If pre-roll ships first, the segment start is signed from the start. Not required. |
| 7 | U6 (crate) | U2 (pre-roll) | **Helpful** | U2 changes the sign domain of `FramePosition` and `SplitTime` (constructors refuse a negative today). Extracting the crate first would make that a change to a public API; extracting it afterwards publishes the final sign domain once. |
| 8 | U5, U6 | `scripts/check.sh` | **Hard (for the text of the verification command)** | The check script does not name `exact.rs`. It names `exact_wide.rs` once (`BIGINT_ONLY_FILE`, line 530), the `timetravel-engine` package in its package lists and coverage, and the `force-wide` feature at lines 414 to 427, 463, 469, 514 and 682, with the num-bigint tree checks near line 530. A unit that moves `exact_wide.rs` or the feature, or adds a package, changes the registered verification command, so its text changes in the same commit. U5 alone, which only moves code between engine files, touches the script only if `exact_wide.rs` moves. |
| 9 | U1, U2, U4 | the `Tempo` and `TypedTempo` struct literals and the recorded lookup | **Hard constraint on the contract shape, not a unit** | `Tempo { value, note, dotted }` is built as a literal in `viewer-core/src/settings.rs:317`, `timetravel-contract/src/fixtures.rs:616`, `decode.rs:766` and `engine/src/api.rs:232`; the typed public struct `TypedTempo` (`api.rs:113`) is built as a literal in about twenty files including the engine tests, the CLI test support, the measure crate and `examples/rust-quickstart`. A new field on either struct is a compile break for all of them and a public typed-API break. `viewer-core` also dev-depends on the bridge and calls the real engine in its tests. The recorded lookup (`timetravel-contract/src/recorded.rs`) keys on the tempo text as written with the note and dotted flag, so a second spelling of one tempo is a different key. The viewer's behaviour does not change in this plan, but a spelling that adds a field would still need its settings literal edited so it compiles. |
| 10 | U2 (pre-roll) | the viewer's `bar_of` and display rounding | **Helpful, out of scope** | `viewer-core/src/estimate.rs:146` returns nothing for a negative offset; the viewer rounds display decimals half away from zero while the engine sends an exact half to the greater value. Only relevant when the viewer adopts pre-roll, which is its own decision. |

## Integration points between units

| Between | Point | Shape |
|---|---|---|
| U0 and every unit | frozen record and capture/replay tests | files under `fixtures/compat/` and `crates/timetravel-engine/tests/`; replayed through the shared decoder and `EngineApi` |
| U1 and `ContractVocabulary` / `ContractDecoder` | version list, field arrays, a version-aware field list | wire contract text, decoder source |
| U1 and `RecordedLookup` | the lookup key | version, tempo text as written, note, dotted, meter, grouping, sample rate, start bar, bar count, divisions sorted and deduplicated, `frameRounding`; no key above 64 entries |
| U2 and `ExactArithmetic` / `RangeResolver` | the sign domain and `BarLayout::time_of` / `locate` | Rust types and the wire's signed text |
| U3 and U4 | the lookup | a Rust interface read by five blocks |
| U5 and U6 | the arithmetic boundary, including the `Num`/`SplitTime` conversions | the public surface of the new crate |
| U6 and `scripts/check.sh` | package lists, the `force-wide` feature, `BIGINT_ONLY_FILE`, the num-bigint tree checks | the verification command |

## Parallel development opportunities

- **No code edge** between U1, U2, U3 and U5 (each needs only U0).
- That is a statement about edges, not about files. U2 and U5 both edit `exact.rs` (constructors, `SplitTime`, `Num`'s conversions), U2 and U3 both edit the five readers of `Timeline`, and **U3 and U5 both touch `BarLayout` and `Timeline::layout`** (U5 relocates `BarLayout`, U3 changes who reads the layout), so they are not independent in a shared tree either. Independent worktrees would need a merge order.
- U1, U2 and U4 are wire units and are serialized for version numbering by row 4, whatever the DAG shows.

## Constraints

- **Each Unit's code and tests pass with its own code, the Units it depends on, and the project as it stands.** U1 passes with only the baseline records and the 0.4 code; it needs no other unit.
- **No unit changes the accepted 0.1 to 0.4 behaviour.** Every unit replays the frozen records for all versions, and a wire unit also keeps prior-version dispatch, results, errors and replays.
