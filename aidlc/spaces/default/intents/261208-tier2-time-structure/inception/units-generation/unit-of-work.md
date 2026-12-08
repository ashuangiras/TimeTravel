# Units of work: Tier 2, "Structure of time"

Design-only. A unit here is a candidate piece of later work, sized so it can be built, tested and shipped on its own. Nothing below is built in this intent. The units follow the four roadmap items in `docs/proposals/substrate-review.md` (§3 "Tier 2: structure of time"), split where the code and the domain design (`components.md`, ADR-001 to ADR-007) show a separable step. This stage describes the topology only; the owner-requested recommendation of one first increment is in the separate [`tier2-roadmap-and-first-increment.md`](./tier2-roadmap-and-first-increment.md), and the sequencing of that increment's plan is Delivery Planning's.

Shipped baseline: `448c679` (contract 0.4). The docs-only commit `90030ec` sits on top and changes no source tree.

Sources: `inception/requirements-analysis/requirements.md` (FR1 to FR7, NFR1 to NFR7), `inception/domain-design/components.md`, `inception/domain-design/decisions.md`, `inception/reverse-engineering/developer-scan.md`.

## Unit table

| Unit ID | Directory | Kind | Complexity | Wire change | Roadmap item |
|---|---|---|---|---|---|
| U0 | `u0-baseline-0-4` | spec | S | none | prerequisite of every code unit (FR6.1, ADR-006) |
| U1 | `u1-rational-tempo` | library | M | yes (new tempo spelling) | item 1, "Exact rational tempo" |
| U2 | `u2-preroll` | library | L | yes (signed values; the bar rule depends on the option chosen) | item 2, "Pre-roll and negative positions" |
| U3 | `u3-timeline-lookup` | library | M | none (Rust only) | the first step of item 3 |
| U4 | `u4-tempo-meter-maps` | library | L | yes (a change list; the meaning of `unavailableSpans`, `bars` and `spans` across a change) | item 3, "Tempo and meter maps" |
| U5 | `u5-exact-types-split` | library | M | none (Rust only) | the first step of item 4 (ADR-004) |
| U6 | `u6-exact-crate` | library | M | none (Rust only) | item 4, "Public exact crate" |

Viewer adoption of any of these (a shared fraction crate, maps, negative positions, a new `Tempo` shape) is **not** a unit: the roadmap and the owner treat it as its own decision with its own measurements (FR5.3, ADR-007), so it is listed as out of scope.

## Unit definitions

### U0: freeze the 0.4 baseline (`u0-baseline-0-4`)

- **Description.** Capture the answers of the shipped 0.4 contract, for every operation and every error path, as a frozen record with a capture test and a replay test, in the same form as the 0.1 to 0.3 records.
- **Owns.** `CompatibilityRecords` and `FrozenRecord` (components.md). The record files, their hashes, the capture test and its replay.
- **Boundary.** Captured from the **unchanged `448c679` source trees**, before any edit to one of the four recorded `src` folders (ADR-006). The new capture test is itself a new file under `crates/timetravel-engine/tests/`; the guard (`git diff --quiet HEAD -- crates`, called at `compat_0_3.rs:471` and `compat_0_4.rs:641`; ADR-006 cites the doc comment at `compat_0_3.rs:469`) tolerates it only because it lies outside the four `src` trees and is untracked or already committed, so the test file is not edited afterwards. The pinned commit stays available if a clean checkout is needed.
- **Precedent for later versions.** Each release so far froze the *previous* version before changing code (`compat_0_3.rs` freezes 0.2, `compat_0_4.rs` freezes 0.3). U0 is that freeze for 0.4. Each wire unit built after the first needs the same freeze of the version before it; that freeze rides with the unit that supersedes it, not as a separate unit.
- **Deployment.** Embedded (test data and tests only; ships no product code).
- **Cost to plan for.** 374,371 bytes of the 2,000,000-byte test-data cap remain, and the 0.3 record alone is 315,541 bytes, so a comparable 0.4 record would use most of the headroom. The projected size and the options for fitting within, or changing, the cap are shown at Gate 6.
- **Constraints.** The same unit applies whether or not the first increment changes the wire (FR6.1).

### U1: exact rational tempo (`u1-rational-tempo`)

- **Description.** A second spelling of the tempo that expresses a ratio such as 400/3 quarter-note BPM exactly, next to the existing decimal text, in a new minor version.
- **Owns.** `TempoValue` (ADR-001), the tempo grammar and its written limits per spelling, the corner cases of FR2.5 (zero or negative components, sign, whitespace, leading zeros, an unreduced ratio, two spellings of one tempo), and the re-derivation of the magnitude guarantee for a rational tempo.
- **Touches.** `parse_tempo` (`timeline.rs:272`, called once at `api.rs:677`; the helper `split_tempo` is at `timeline.rs:246`), the decoder's field arrays and a version-aware field list, `ContractVocabulary` (version list, messages), `RecordedLookup` (a second spelling of one tempo is a different key), the request encoder. **Does not touch** any result type (results never echo the tempo) or any frame-domain type.
- **Does not change.** Every answer to an existing decimal-tempo request (FR2.4), the decimal rules, the meaning of counted-note and dotted.
- **Constraint from struct literals.** `Tempo { value, note, dotted }` is built as a literal in `viewer-core/src/settings.rs:317`, `timetravel-contract/src/fixtures.rs:616` and `decode.rs:766`, and `engine/src/api.rs:232` (`wire_tempo`). The engine's public typed surface `TypedTempo { value: String, note, dotted }` (`api.rs:113`) is a second struct, built as a literal in about twenty files: the engine's own tests, the CLI test support (`typed_0_4.rs`), `timetravel-measure`, `examples/rust-quickstart` and others (a search for `Tempo {` and `TypedTempo {` matches about twenty files). A spelling that adds a field to either struct is therefore a compile break for every one of them and a **public typed-API break** for Rust callers; a spelling carried inside the existing `value` string changes no struct. Neither struct is marked `#[non_exhaustive]`. The choice of spelling is made at Gate 5 (ADR-007 recorded only the viewer).
- **Deployment.** Shared (library plus contract text and fixtures).

### U2: pre-roll and negative positions (`u2-preroll`)

- **Description.** Positions before the start of bar 1 beat 1. Two separate things are decided under this name and must not be conflated: **elapsed time** (is a frame, a second, a remainder allowed to be negative) and **bar numbering** (which bars exist, and what they are called). The three roadmap options differ in how they combine the two, shown in [`tier2-roadmap-and-first-increment.md`](./tier2-roadmap-and-first-increment.md) §3.
- **Owns.** `OriginModel` (ADR-002) if the origin becomes explicit, the frame-domain behaviour of `FramePosition` and `SplitTime`, the meaning of `before-origin` for old and new requests, the half-tie rule for negative exact halves (the engine's `nearest` sends an exact half to the greater value, so −1/2 becomes 0 and −3/2 becomes −1, while the viewer's display rounds away from zero), half-open windows that cross zero.
- **Touches.** `ExactArithmetic` (constructors that refuse a negative today), `RangeResolver` (`BarLayout::time_of` and `locate`), `PositionOperations`, `WindowAndCount`, `CycleOperations`, the request and result types, `ContractDecoder`, the `bar-number` limit.
- **Does not change.** Every request valid under 0.1 to 0.4 keeps its answer, and an offset or unphase that lands before bar 1 beat 1 keeps `before-origin` under a request naming a version that has it (FR3.5).
- **Deployment.** Shared.

### U3: the timeline lookup (`u3-timeline-lookup`)

- **Description.** A behaviour-preserving refactor that puts the bar-start, bar-length and span-length reads behind one lookup, so a later map can vary them. Every answer stays byte-identical, proven by the frozen records and the cross-surface agreement checks.
- **Why it is needed at all.** There is no single lookup today. `RangeResolver`, `GridGenerator`, `PositionOperations`, `WindowAndCount` and `CycleOperations` all read the built `Timeline` directly (`bar_length_frames()` at `operations.rs:302`, `cycle.rs:249`, `coincidence.rs:218`, `timing.rs:497`; `beat_groups()` at `generator.rs:463`, `cycle.rs:193`; `whole_note_length_frames()` at `timing.rs:495`; `timeline.layout()` at `timing.rs:284`), and bar starts are computed as `(b - 1) x B` in `range.rs`, `exact.rs`, `operations.rs`, `count.rs` and the viewer's `tiles.rs` (ADR-003).
- **Owns.** The seam only. No segment, no map field, no wire change.
- **Deployment.** Embedded in the engine.

### U4: tempo and meter maps (`u4-tempo-meter-maps`)

- **Description.** Piecewise-constant tempo and meter changes over one timeline, in a new minor version. Segments keep exact time across a join by carrying the exact frame position of each segment start. The sample rate stays one per request (sample-rate maps are out of scope).
- **Owns.** `TimelineMap` and `TimelineSegment` (ADR-003), the validation of change lists (empty, duplicate, unordered, zero-length), the limit on changes per request (a written bound, counted as supplied), the magnitude analysis for accumulated rational lengths, and the cost bound that keeps a short `window` or `count` on a long map independent of the map's length (FR4.4).
- **Touches.** All of `RangeResolver`, `GridGenerator`, `PositionOperations`, `WindowAndCount`, `CycleOperations`, plus `EngineApi` and the decoder. It also changes the meaning of three existing result fields across a change: `unavailableSpans` (an entry applies to "every bar of the range" today), `bars` and `spans` offsets, and phase and coincidence under changing durations.
- **Where a change may occur** (bar lines only, or any span boundary) is open until Gate 5 (FR4.1).
- **Deployment.** Shared.

### U5: separate the timeline-shaped items from `exact.rs` (`u5-exact-types-split`)

- **Description.** A behaviour-preserving restructure that takes the timeline-shaped items out of `exact.rs` so that what is left has no timeline vocabulary: `BarLayout`, `Location`, `SplitTime`'s sample-rate methods (`seconds(sample rate)` and `scaled(target rate, own rate)`), and `coprime_count` with `distinct_prime_factors` and `coprime_count_by_primes`.
- **It is not a pure move.** The review of this stage found that `Num`, which stays, names `SplitTime` in `Num::from_split_time` (`exact.rs:728`) and `Num::to_split_time` (`exact.rs:902`), and that `SplitTime` uses the private `wide` module and the private fields of `ExactFraction`. So either the whole-plus-remainder core of `SplitTime` goes with the arithmetic and only the sample-rate methods stay behind as engine functions, or the two `Num` conversions leave `Num`. That choice is U5's design question (taken at Gate 5 only if extraction is selected), and it is why U5 is sized M and is not a file move.
- **Why.** The boundary the domain design recommends if a crate is extracted (ADR-004 option A, B4) has no timeline vocabulary in its public surface.
- **Touches.** `exact.rs`, `exact_wide.rs`, and everything importing `BarLayout`, `Location` or `SplitTime` (`range.rs`, `operations.rs`, `timing.rs`, `cycle.rs`, `window.rs`, `api.rs`). `scripts/check.sh` does **not** name `exact.rs`; it names `exact_wide.rs` once (line 530, the only file allowed to name the big-integer crate) and lists packages for coverage.
- **Deployment.** Embedded in the engine.

### U6: the public exact-arithmetic crate (`u6-exact-crate`)

- **Description.** `crates/timetravel-exact`, holding the pure arithmetic (`ExactFraction`, `FramePosition`, `Num`, `ExactError`, the wide path in `exact_wide.rs`), consumed by the engine. Rust only; no wire change.
- **Owns.** The smallest public API, the package and coverage changes in `scripts/check.sh` (the package lists, the `timetravel-engine/force-wide` feature named at lines 419, 463, 469, 514 and 682 and in `timetravel-measure/Cargo.toml`, the `BIGINT_ONLY_FILE` check at line 530 and the num-bigint tree checks around it), and the equivalence tests with no wire version change (FR6.5). `exact.rs` is documented today as **Internal: not part of the consumer API; it may change without notice**, so extraction turns an internal module into a public API with a stability commitment; that is a decision in itself. The detailed public API is **not** specified here: it is defined only if extraction is part of the selected first increment.
- **Keeps.** `#![forbid(unsafe_code)]`, the open-source-only dependency rule, and the num-bigint crate confined to one file.
- **Deployment.** Standalone library crate in the workspace (no registry publishing; hosting and publishing are later decisions).

## Cross-cutting facts that apply to more than one unit

- **Wire-version serialization.** U1, U2 and U4 each change the wire. Each needs its own new minor version, and all three edit the same things: the supported-version list, the operation sets, the version-aware unknown-field lists, the messages, `check.sh`'s `MATRIX_TEST_COUNT`, and one shared test-data cap (374,371 bytes of headroom). The version numbers are strictly linear at release time, which is a hard constraint; the rest are file overlaps that would be merge conflicts if built in parallel, and the test-data cap is a script constant (`TEST_DATA_LIMIT_BYTES`) that the owner could change at Gate 6. The code does not fix which comes first.
- **The frozen 0.4 baseline (U0) comes first for every code unit** by the owner's instruction and the capture guard's design. Even a Rust-only unit changes the engine tree the guard checks. The pinned commit would still allow a later capture from a clean checkout, so the strictness comes from the instruction, not from the code.
- **Old behaviour is replayed, not re-derived.** Every unit reuses the independent exact reference model, the frozen records, and the Rust, real-CLI and compiled-WebAssembly agreement checks (FR6.4).
