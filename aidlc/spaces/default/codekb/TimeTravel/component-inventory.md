# Component inventory

Snapshot `90030ec` (shipped contract 0.4 at `448c679`). Component names are the ones the project itself uses (`ExactArithmetic`, `TimelineDefinition`, `RangeResolver`, `GridGenerator`, `EngineApi` appear in code comments and records) plus names added here for the 0.2 to 0.4 modules. "Depth" says how closely this scan read the component.

## Engine components

### ExactArithmetic
- **Files**: `crates/timetravel-engine/src/exact.rs` (1,328 lines), `exact_wide.rs` (478).
- **Responsibility**: exact rationals: `ExactFraction` (bounded to 2^127 − 1 on reduced results), `FramePosition` and `SplitTime` (whole frame plus remainder), `Num` (unbounded intermediates), floor, ceil, nearest (half to the later value), gcd and lcm of fractions, `coprime_count`.
- **Also holds timeline logic**: `BarLayout` and `Location` (time to coordinate and back).
- **Depends on**: `num-bigint 0.5.1` (only `exact_wide.rs`); nothing else in the workspace.
- **Used by**: ten engine source files (`generator`, `range`, `timeline`, `timing`, `operations`, `cycle`, `coincidence`, `window`, `count`, `api`), engine tests (`generator`, `range`, `timeline`, `api`, `exact`), `timetravel-measure` (`WIDE_FORCED`).
- **Depth**: deep.

### TimelineDefinition
- **File**: `timeline.rs` (379). **Responsibility**: one tempo (counted note, dotted), one meter with grouping, one sample rate, turned into exact lengths: counted note, whole note W, beat spans, bar B; `parse_tempo`; checks of meter, grouping and sample rate. Bar 1, beat 1 is frame 0.
- **Depends on**: `ExactArithmetic`, `input.rs`. **Depth**: deep.

### RangeResolver
- **File**: `range.rs` (266). **Responsibility**: start bar and bar count to a half-open frame range, ruler of bars and spans; bar `b` starts at `(b − 1) × B`. **Depth**: deep.

### GridGenerator
- **File**: `generator.rs` (648). **Responsibility**: divisions, availability (a step under one frame is unavailable), one pattern per distinct group size built by a k-way merge, the 200,000-position budget checked before any position exists, expansion into bars. **Depth**: deep.

### PositionOperations
- **Files**: `operations.rs` (433: `resolve`, `reexpress`), `timing.rs` (613: `locate` with quantization, `offset`, the shared `Context`). **Responsibility**: coordinate to time, time to coordinate, nearest tick and residual, signed movement; bar cap and before-origin faults. **Depth**: deep (both files read in full).

### WindowAndCount
- **Files**: `window.rs` (421), `count.rs` (271). **Responsibility**: ticks inside a half-open frame range by exact time or nearest frame; counting by reduced denominators (Möbius sum) so size is known before enumeration. **Depth**: deep (both files read in full).

### CycleOperations
- **Files**: `cycle.rs` (460: `phase`, `unphase`), `coincidence.rs` (259: `coincidence`). **Responsibility**: cycle index and exact phase (negative index before the anchor), inverse, period of cycles sharing an anchor (lcm of lengths), `unit-mix` refusal when spans differ. **Depth**: deep (both files read in full).

### EngineApi
- **File**: `api.rs` (3,181). **Responsibility**: the one place that maps the contract's vocabulary to the engine's: version gate, the fixed field order, limits, error mapping, ten `answer_*` functions with typed twins, translation to wire results. **Depends on**: `timetravel-contract`, all engine modules. **Depth**: deep on dispatch, validation and mapping; typed wrappers skimmed.

## Contract components

### ContractVocabulary
- **Files**: `version.rs`, `limits.rs`, `request.rs`, `result.rs`, `error.rs`, `messages.rs`, `number.rs`, `encode.rs`. **Responsibility**: versions and the operation set each defines, every numeric limit, request and result types, every error and its exact wording, the encoder. **Depends on**: serde, serde_json. **Depth**: deep for `version`, `limits`, `number`; partial for the rest.

### ContractDecoder
- **File**: `decode.rs` (1,443), with `scan.rs` (iterative JSON validity and depth). **Responsibility**: the one decoder for every surface: size, UTF-8, JSON, nesting, repeated keys, version, operation, unknown fields (per-operation lists), shapes. **Depth**: deep on steps 3 to 5 and the entry points.

### RecordedLookup
- **File**: `recorded.rs` (257), with `fixtures.rs` (645). **Responsibility**: fixture formats and the viewer's recorded-response lookup keyed by the grid request, including the tempo text as written. **Depth**: deep on the key, partial on the formats.

## Adapters

### CliRunner
- **Files**: `crates/timetravel-cli/src/{lib,main,runner}.rs`. Reads input with a cap, calls `answer_any_encoded`, writes one line, exits 0, 1 or 2. **Depth**: shallow (signatures and test names).

### WasmBridge
- **File**: `crates/timetravel-bridge/src/lib.rs` (488). `handle_request` and the `handleRequest` export; a start-failure document. **Depth**: shallow.

## Viewer components

### ViewerEstimate
- **File**: `crates/timetravel-viewer-core/src/estimate.rs` (152). Estimate `E = w × g × (1 + Σd)`, budget 10,000, `window_width`, `fit_rows`, `range_extent`, `bar_of`. Assumes one group count and one bar length. **Depth**: deep.

### ViewerRatio
- **File**: `ratio.rs` (219). The viewer's own `i128` fraction (`Option` on overflow); display decimals round half away from zero. **Depth**: deep.

### ViewerSettings
- **File**: `settings.rs` (370). Builds the one 0.1 grid request (`ContractVersion::current()`); keeps the tempo text as typed; limits Start bar 1 to 1,000,000, Bars to show 1 to 1,000. **Depth**: deep on request building.

### ViewerCore
- **Files**: the other 17 files in `viewer-core/src` (session, tiles, planner, navigation, viewport, drawing, selection, messages). Tiles read one bar length from the first loaded bar; the planner builds window requests from it. **Depth**: skimmed (planner and tiles in targeted ranges).

### ViewerPage
- **Path**: `crates/timetravel-viewer/` (Leptos, Canvas 2D, workers). **Depth**: not scanned (manifest and five greps).

## Verification components

### CompatibilityRecords
- **Files**: `fixtures/compat/*`, `crates/timetravel-engine/tests/compat*.rs` (four files, 5,148 lines). Frozen answers of 0.1, 0.2 and 0.3, their capture tests with git-tree guards, the replay tests. **Depth**: deep on `fixtures/compat/`; the test files were read for headers, constants, guards and test names.

### CheckScript
- **File**: `scripts/check.sh` (767). Steps 0 to 5 including dependency confinement, test-data cap, force-wide build and tests, matrix, coverage. **Depth**: deep (read in full). Related scripts `check-recorded.sh`, `verify-clean-checkout.sh`, `check-shipped-markers.sh`: header comments only.

### AgreementAndModels
- **Files**: `crates/timetravel-cli/tests/{agreement,matrix,process}.rs`, `support/*.rs`; `crates/timetravel-engine/tests/{reference_model,support_0_4}.rs`. Cross-surface byte agreement and three independent exact models. **Depth**: module docs and names only.
