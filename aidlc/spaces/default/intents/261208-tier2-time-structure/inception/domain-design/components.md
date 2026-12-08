# Components: the building blocks of Tier 2, "Structure of time"

Design-only. This catalogue describes the logical building blocks (code that is or would be written, never infrastructure) that the four Tier 2 roadmap items touch, as they stand at the shipped 0.4 baseline (`448c679`, with the docs-only `90030ec` on top) and where a Tier 2 item would add or reshape one. It **decides none** of the open choices (tempo spelling, negative-position semantics, rounding, maps, exact-crate sequencing, the first increment); each shows up as a component-boundary option below, to be settled at the later gates.

Status words used below: **existing** (exists as named in the code knowledge base), **existing, reshaped** (a Tier 2 item would change its responsibility), **proposed** (a logical block that does not exist as a unit today; today its logic sits inside an existing component).

Sources: `inception/requirements-analysis/requirements.md` (FR and NFR IDs), `aidlc/spaces/default/codekb/TimeTravel/{architecture,component-inventory}.md`, the developer scan.

## Part A: machine-readable catalogue

```yaml
components:
  - name: ExactArithmetic
    summary: Exact rationals and frame positions, with the one rounding rule (existing; the candidate for a public crate).
    behaviour: >
      Fractions of checked 128-bit integers in lowest terms, with a wide (big-integer) fallback in one private file.
      The bound 2^127 - 1 applies to the reduced result only; a larger intermediate never refuses. floor is toward
      minus infinity, ceil toward plus infinity, nearest sends an exact half to the greater value. FramePosition is a
      whole-frame floor plus a remainder in [0, 1); every constructor refuses a negative value today (Negative),
      and so does SplitTime::new, which is what the wire path builds. The stored form could hold a negative
      position, but no constructor lets one in, and Num::floor_u64 turns a negative into 0.
      Also holds timeline-shaped logic that a standalone crate would not keep: BarLayout, Location, coprime_count
      (with distinct_prime_factors and coprime_count_by_primes) and SplitTime, a time as whole frames plus a
      remainder that carries seconds(sample rate) and scaled(target rate, own rate). An extraction would also have
      to decide about ExactError, the WIDE_FORCED switch and the timetravel-engine/force-wide feature that
      scripts/check.sh and timetravel-measure name.
    responsibilities:
      - exact arithmetic, comparison and the rounding rule
      - the reduced-output bound and the wide intermediate path
      - frame positions as floor plus remainder
    depends_on: []
    dependents:
      - component: TempoValue
        interaction: the tempo is parsed into an exact fraction
      - component: TimelineDefinition
        interaction: lengths of the counted note, whole note, spans and bar
      - component: OriginModel
        interaction: an origin offset is an exact frame position
      - component: TimelineMap
        interaction: joins accumulate exact lengths
      - component: RangeResolver
        interaction: bar starts as (b - 1) x B, positions as floor plus remainder
      - component: GridGenerator
        interaction: tick positions and the merge of divisions
      - component: PositionOperations
        interaction: coordinate to time and back, offsets
      - component: WindowAndCount
        interaction: counting by reduced denominators
      - component: CycleOperations
        interaction: phase, period (gcd and lcm of fractions)
      - component: EngineApi
        interaction: maps an exact overflow to unrepresentable-value
    external_dependencies:
      - name: num-bigint 0.5.1
        kind: other
        purpose: the wide path, named only in exact_wide.rs
    entities:
      - name: ExactFraction
        identifier: reduced numerator and denominator
        attributes: [numerator, denominator]
      - name: FramePosition
        identifier: whole frame and remainder
        attributes: [frame, remainder]
      - name: SplitTime
        identifier: whole frames and remainder, with the sample rate it is read at
        attributes: [frames, remainder, sampleRate]

  - name: TempoValue
    summary: The tempo as an exact rate with its counted note and dotted flag (proposed; today inside TimelineDefinition).
    behaviour: >
      Turns the tempo as written into an exact beats-per-minute fraction. Today: decimal text with at most 6 digits
      before and 6 after the point, counted as supplied, a note value and a dotted flag; refused when not positive.
      A Tier 2 rational tempo would add a second spelling here and own its written limits and its corner cases
      (zero, sign, whitespace, leading zeros, unreduced ratio, two spellings of one tempo). The text as written stays
      available unchanged because other components read it.
    responsibilities:
      - parse a tempo spelling into an exact fraction
      - state which written limits apply to each spelling
    depends_on:
      - component: ExactArithmetic
        interaction: the exact fraction and its bound
        style: sync
    dependents:
      - component: TimelineDefinition
        interaction: builds the counted note and the whole note from it
    external_dependencies: []
    entities:
      - name: TempoValue
        identifier: spelling as written plus note
        attributes: [spelling, countedNote, dotted, exactRate]

  - name: TimelineDefinition
    summary: One tempo, one meter with grouping and one sample rate turned into exact lengths (existing, reshaped).
    behaviour: >
      Builds the counted-note, whole-note, beat-span and bar lengths in frames from the tempo, the meter, its
      beat grouping and the sample rate; checks the meter, the grouping sum and the sample-rate limit. One timeline
      per request; bar 1, beat 1 is frame 0. validate_timeline is a private function in api.rs (EngineApi) that
      builds the Timeline in a fixed order (tempo, counted note, meter, grouping, sample rate), which a TempoValue
      must respect. The built Timeline is then read directly by RangeResolver, GridGenerator, PositionOperations,
      WindowAndCount and CycleOperations (bar_length_frames, whole_note_length_frames, beat_groups, layout).
    responsibilities:
      - exact lengths of the counted note, whole note, spans and bar
      - validation of meter, grouping and sample rate
    depends_on:
      - component: TempoValue
        interaction: the exact tempo
        style: sync
      - component: ExactArithmetic
        interaction: exact lengths
        style: sync
    dependents:
      - component: TimelineMap
        interaction: each segment of a map is one timeline
      - component: EngineApi
        interaction: validate_timeline (private in api.rs) builds a Timeline for all ten operations
      - component: RangeResolver
        interaction: reads the bar length and the layout directly
      - component: GridGenerator
        interaction: reads the beat grouping and span lengths directly
      - component: PositionOperations
        interaction: reads the bar and whole-note lengths directly
      - component: WindowAndCount
        interaction: reads the layout directly
      - component: CycleOperations
        interaction: reads the bar length directly
    external_dependencies: []
    entities:
      - name: Timeline
        identifier: tempo, meter, grouping and sample rate together
        attributes: [beatGroups, barFrames, wholeNoteFrames, sampleRate]
        references:
          - entity: TempoValue
            owned_by: TempoValue
            relationship: each Timeline has one TempoValue

  - name: OriginModel
    summary: Where time starts and how bars are numbered (proposed; today a fixed frame 0 and bar 1).
    behaviour: >
      Today the origin is frame 0 and the first bar is bar 1, implicit across the code. A Tier 2 pre-roll would make
      this explicit: a signed position before a fixed origin, bar 0 and negative bars, or an anacrusis (a pickup
      with bar 1 still at frame 0 or at a moved origin). The choice among these is open. This block would own
      what before-origin means and the numbering of the first bar. Its two attributes fit bar 0 and an anacrusis;
      signed positions before a fixed origin would also change the frame domain itself (FramePosition and
      SplitTime), which belongs to ExactArithmetic, so this block would hold the meaning of the origin and not the
      whole of pre-roll.
    responsibilities:
      - the origin and the numbering of bars
      - the meaning of a position before the origin (refused today)
    depends_on:
      - component: ExactArithmetic
        interaction: the origin as an exact frame position
        style: sync
    dependents:
      - component: RangeResolver
        interaction: bar starts are counted from the origin
    external_dependencies: []
    entities:
      - name: Origin
        identifier: origin frame and first bar number
        attributes: [originFrame, firstBarNumber]

  - name: TimelineMap
    summary: Piecewise-constant tempo and meter changes over one timeline (proposed).
    behaviour: >
      A list of segments, each one Timeline, keeping exact time across a join by carrying the exact frame position
      of each segment start. With one segment it must equal today's single timeline exactly. There is no single
      lookup today to put this behind: five blocks read the built Timeline directly, so introducing a map means
      either a lookup that those five readers move to first (a refactor that changes no answer) or changing each
      of them. Where a change may occur (bar lines only, or any span boundary) is open (FR4.1), so startBar is a
      placeholder for the segment start. The sample rate stays one per request (sample-rate maps are out of scope),
      so a segment varies tempo, meter and grouping only.
      Owns the rules for empty, duplicate, unordered and zero-length changes, and a limit on changes per request.
      Not part of any decision yet: maps are Tier 2 item 3 and a candidate for a later increment.
    responsibilities:
      - segments and change points
      - exact start frame of every segment
      - refusal of invalid change lists
    depends_on:
      - component: TimelineDefinition
        interaction: each segment is a timeline
        style: sync
      - component: ExactArithmetic
        interaction: accumulated exact lengths across joins
        style: sync
    dependents:
      - component: RangeResolver
        interaction: bar starts and span lengths come from the segment that holds the bar
      - component: EngineApi
        interaction: validates a map once per request
    external_dependencies: []
    entities:
      - name: TimelineSegment
        identifier: segment index and start bar
        attributes: [segmentIndex, startBar, startFrame, timeline]
        references:
          - entity: Timeline
            owned_by: TimelineDefinition
            relationship: each TimelineSegment holds one Timeline

  - name: RangeResolver
    summary: Bars, spans and half-open frame ranges (existing, reshaped by pre-roll and maps).
    behaviour: >
      Turns a start bar and bar count into a half-open frame range and the ruler of bars and spans; bar b starts at
      (b - 1) x B today. Refuses bar 0. Locating a time inside a bar and finding a bar from a frame live here and in
      BarLayout. Pre-roll changes the lower end and the numbering; maps replace the single B with a segment lookup
      whose cost must not walk from bar 1 for a short window.
    responsibilities:
      - the ruler of bars and spans
      - bar starts and the located bar of a time
    depends_on:
      - component: TimelineMap
        interaction: segment lookup (one segment today)
        style: sync
      - component: OriginModel
        interaction: origin and bar numbering
        style: sync
      - component: TimelineDefinition
        interaction: reads the bar length and layout of the built timeline
        style: sync
      - component: ExactArithmetic
        interaction: exact starts and positions
        style: sync
    dependents:
      - component: GridGenerator
        interaction: expands bars into ticks
      - component: PositionOperations
        interaction: coordinate and time conversion
      - component: WindowAndCount
        interaction: clips spans to the window
      - component: CycleOperations
        interaction: bar and span counts of an instant
      - component: EngineApi
        interaction: resolves the requested range
    external_dependencies: []
    entities:
      - name: Bar
        identifier: bar number
        attributes: [bar, startFrame, spans]
        references:
          - entity: TimelineSegment
            owned_by: TimelineMap
            relationship: each Bar lies in one TimelineSegment
      - name: BarRange
        identifier: start bar and bar count
        attributes: [startBar, barCount, startFrame, endFrame]

  - name: GridGenerator
    summary: Divisions, availability and the position budget (existing).
    behaviour: >
      Builds one pattern per distinct group size by a merge, drops a division whose step is under one frame in a span,
      and decides the 200,000-position limit from the count before any position is built.
    responsibilities:
      - ticks of the requested divisions with shared membership merged
      - the position budget
    depends_on:
      - component: RangeResolver
        interaction: bars to expand
        style: sync
      - component: TimelineDefinition
        interaction: reads the beat grouping and span lengths
        style: sync
      - component: ExactArithmetic
        interaction: tick positions
        style: sync
    dependents:
      - component: PositionOperations
        interaction: nearest tick for quantization
      - component: CycleOperations
        interaction: reuses the tick merge for cycle points
      - component: WindowAndCount
        interaction: reuses the merge restricted to a window
      - component: EngineApi
        interaction: the grid operation
    external_dependencies: []
    entities:
      - name: GridPosition
        identifier: bar, span and fraction
        attributes: [coordinate, time, frames, nearestFrame, divisions]

  - name: PositionOperations
    summary: resolve, reexpress, locate with quantization and offset (existing).
    behaviour: >
      Coordinate to exact time and back; nearest tick with an exact residual (a tie goes to the later tick); signed
      movement by five units. Refuses a target before bar 1 beat 1 (before-origin) and a bar above 1,010,000
      (bar-number). Pre-roll changes what before-origin means; maps change what a bar or a span is in time.
    responsibilities:
      - coordinate and time conversion
      - quantization and offsets
    depends_on:
      - component: RangeResolver
        interaction: bar layout
        style: sync
      - component: TimelineDefinition
        interaction: reads the bar and whole-note lengths
        style: sync
      - component: GridGenerator
        interaction: tick positions for quantization
        style: sync
      - component: ExactArithmetic
        interaction: exact times and residuals
        style: sync
    dependents:
      - component: CycleOperations
        interaction: phase and unphase use the same placement
      - component: WindowAndCount
        interaction: places the window ends
      - component: EngineApi
        interaction: resolve, reexpress, locate, offset
    external_dependencies: []
    entities:
      - name: Coordinate
        identifier: bar, span and fraction
        attributes: [bar, span, fraction]

  - name: WindowAndCount
    summary: Ticks in a half-open frame range and their exact count (existing).
    behaviour: >
      Membership by exact time or nearest frame inside [0, L); clipped enumeration so a short window never builds
      its whole bar; count by reduced denominators without building positions. A window that crosses zero, and the
      terminal-window rule at the end of the timeline, are affected by pre-roll.
    responsibilities:
      - window membership and the terminal rule
      - exact count
    depends_on:
      - component: RangeResolver
        interaction: spans touched by the window
        style: sync
      - component: GridGenerator
        interaction: the per-span merge
        style: sync
      - component: PositionOperations
        interaction: places the window ends as exact times
        style: sync
      - component: TimelineDefinition
        interaction: reads the layout
        style: sync
      - component: ExactArithmetic
        interaction: coprime counts
        style: sync
    dependents:
      - component: EngineApi
        interaction: window and count
    external_dependencies: []
    entities:
      - name: WindowQuery
        identifier: first frame, end frame and assignment
        attributes: [firstFrame, endFrameExclusive, assign]

  - name: CycleOperations
    summary: phase, unphase and coincidence (existing).
    behaviour: >
      Cycle index and exact phase of an instant from an exact anchor; the inverse; the period of cycles that share an
      anchor (lcm of lengths). A span-count cycle in an uneven meter has no constant frame length; with changing
      tempo a time-unit cycle and a bar-unit cycle stop agreeing, which is why the unit-mix rule exists.
    responsibilities:
      - phase and unphase
      - coincidence period and points
    depends_on:
      - component: PositionOperations
        interaction: placement of instants
        style: sync
      - component: RangeResolver
        interaction: span counts
        style: sync
      - component: GridGenerator
        interaction: tick points of a cycle
        style: sync
      - component: TimelineDefinition
        interaction: reads the bar length
        style: sync
      - component: ExactArithmetic
        interaction: gcd, lcm, floor
        style: sync
    dependents:
      - component: EngineApi
        interaction: phase, unphase, coincidence
    external_dependencies: []
    entities:
      - name: CycleSpec
        identifier: amount, unit and anchor
        attributes: [amount, unit, anchor]

  - name: EngineApi
    summary: The one place that maps the contract's vocabulary to the engine (existing).
    behaviour: >
      The version gate, the fixed field order of validation, written limits (judged on the text as supplied) and
      reduced-output bounds (judged after reduction), the error mapping, ten operations with typed twins, and the
      translation to wire results. Any new field, spelling or limit enters through here and the decoder.
    responsibilities:
      - validation order and limits
      - error mapping
      - the ten answer entries
    depends_on:
      - component: ContractVocabulary
        interaction: versions, limits, messages, request and result types
        style: sync
      - component: ContractDecoder
        interaction: the encoded entry points decode first
        style: sync
      - component: TimelineDefinition
        interaction: validate_timeline for every operation
        style: sync
      - component: TimelineMap
        interaction: validates a map once per request (if maps are built)
        style: sync
      - component: RangeResolver
        interaction: the requested range
        style: sync
      - component: GridGenerator
        interaction: grid
        style: sync
      - component: PositionOperations
        interaction: resolve, reexpress, locate, offset
        style: sync
      - component: WindowAndCount
        interaction: window, count
        style: sync
      - component: CycleOperations
        interaction: phase, unphase, coincidence
        style: sync
      - component: ExactArithmetic
        interaction: overflow to unrepresentable-value
        style: sync
    dependents:
      - component: CompatibilityRecords
        interaction: the frozen records are replayed through its dispatcher
      - component: Surfaces
        interaction: the CLI, the bridge and the measure harness call the encoded entry points
    external_dependencies: []
    entities: []

  - name: Surfaces
    summary: The command-line tool, the WebAssembly bridge and the measure harness (existing; unchanged by this intent unless a wire change reaches them).
    behaviour: >
      Thin callers of the encoded entry points: the CLI reads a request and writes the result, the bridge exposes
      handle_request to the browser as its own module, and the measure crate times both. They carry no timeline
      logic, but the Rust, real-CLI and compiled-Wasm agreement checks run through them, and scripts/check.sh names
      their packages and the timetravel-engine/force-wide feature.
    responsibilities:
      - read and write the encoded request and result
      - the cross-surface agreement path
    depends_on:
      - component: EngineApi
        interaction: calls the encoded entry points
        style: sync
    dependents:
      - component: ViewerCore
        interaction: the viewer's tests call the real engine through the bridge (dev-dependency)
    external_dependencies: []
    entities: []

  - name: ContractVocabulary
    summary: Versions, operation sets, limits, error wording and the request and result types (existing).
    behaviour: >
      Owns the supported-version list, the operation set per version, every numeric limit, every error and its exact
      wording, and the encoder. Each limit is one of three kinds: written (judged on the text or number as supplied,
      before reduction: request size, nesting, tempo digits, list lengths, each exact component, the bar number of a
      supplied coordinate), reduced-output (judged on a reduced required result: 2^127 - 1) and computed (judged on a
      value the engine derives: the 200,000 positions, a derived bar number, the 2,048 unavailable-span entries).
      A rule judged both ways, such as the bar cap, is listed once per kind. A field is usable only under the
      version that defines it; unknown-field lists are keyed by operation, not by version.
    responsibilities:
      - versions and operation sets
      - limits and their classification
      - error vocabulary and wording
    depends_on: []
    dependents:
      - component: EngineApi
        interaction: limits and types
      - component: ContractDecoder
        interaction: the types it fills
      - component: RecordedLookup
        interaction: the request type as key
      - component: ViewerCore
        interaction: builds the 0.1 grid request
      - component: CompatibilityRecords
        interaction: the version list and messages
    external_dependencies:
      - name: serde and serde_json
        kind: other
        purpose: encoding and decoding
    entities:
      - name: ContractVersion
        identifier: version string
        attributes: [version, operations, supportedList]
      - name: LimitRule
        identifier: limit name
        attributes: [name, value, kind (written, reduced-output or computed), judgedOn]

  - name: ContractDecoder
    summary: The one decoder for every surface (existing).
    behaviour: >
      Size, UTF-8, JSON, nesting, repeated keys, version, operation, unknown fields, shapes, in that order; the tempo
      is kept as the original text. A new request field or a new tempo spelling enters in its field arrays and read
      functions, with a version-aware field list so an older version cannot use it.
    responsibilities:
      - steps 1 to 5 of the check order
    depends_on:
      - component: ContractVocabulary
        interaction: request types and error constructors
        style: sync
    dependents:
      - component: EngineApi
        interaction: decoded requests
      - component: CompatibilityRecords
        interaction: replays through the shared decoder
    external_dependencies: []
    entities: []

  - name: RecordedLookup
    summary: The viewer's recorded-response lookup (existing).
    behaviour: >
      Keyed by the grid request: the version, the tempo text as written with its note and dotted flag, the meter,
      the beat grouping, the sample rate, the start bar, the bar count, the divisions sorted numerically and
      deduplicated, and frameRounding as supplied. A request with more than 64 division entries as supplied has no
      key. The key must not change for existing requests, and a second tempo spelling that means the same tempo is
      a different key. The code lives in timetravel-contract/src/recorded.rs, so a change to the Tempo type is a
      change to this block.
    responsibilities:
      - fixture formats and the lookup key
    depends_on:
      - component: ContractVocabulary
        interaction: the request type
        style: sync
    dependents:
      - component: ViewerCore
        interaction: recorded mode
    external_dependencies: []
    entities:
      - name: LookupKey
        identifier: the grid request as a key
        attributes: [version, tempoText, note, dotted, meter, beatGrouping, sampleRate, startBar, barCount, divisions, frameRounding]

  - name: ViewerCore
    summary: The viewer's logic (existing; out of scope, shown for its assumptions).
    behaviour: >
      Builds the one 0.1 grid request (CURRENT_VERSION is 0.1, so the viewer's version does not move with the
      latest contract), keeps the tempo text as typed, assumes one bar length read from the first loaded bar,
      estimates sizes with its own i128 fraction, and rounds display decimals half away from zero. It is out of
      scope, but it is coupled in two ways that the first increment cannot ignore: settings.rs builds the Tempo
      struct as a literal, so a new field on Tempo stops viewer-core compiling; and viewer-core's tests call the
      real engine through the bridge. Tempo maps or negative positions would also break its assumptions, so any
      viewer adoption is its own decision.
    responsibilities:
      - the viewer's request building, estimates and display
    depends_on:
      - component: ContractVocabulary
        interaction: the version and the request, including the Tempo struct literal
        style: sync
      - component: RecordedLookup
        interaction: recorded mode
        style: sync
      - component: Surfaces
        interaction: tests call the real engine through the bridge (dev-dependency)
        style: sync
    dependents: []
    external_dependencies: []
    entities:
      - name: ViewerFraction
        identifier: numerator and denominator
        attributes: [numerator, denominator]

  - name: CompatibilityRecords
    summary: The frozen answers of 0.1 to 0.3 and the replay checks (existing; a 0.4 record is still to be captured).
    behaviour: >
      Frozen records with their capture tests: a capture refuses to run unless git diff HEAD shows nothing under
      crates/ and the four recorded source-tree hashes match. A new 0.4 capture test is itself a new file under
      crates/timetravel-engine/tests/, which the guard tolerates only because it lies outside the four source
      trees and is untracked or already committed; so the baseline is captured from the unchanged 448c679 source
      trees before any edit to a source folder, and the capture test file is not edited afterwards. Replays rewrite
      only the version field.
    responsibilities:
      - the frozen records and their hashes
      - capture and replay tests
    depends_on:
      - component: EngineApi
        interaction: replays through the dispatcher
        style: sync
      - component: ContractDecoder
        interaction: replays through the decoder
        style: sync
      - component: ContractVocabulary
        interaction: version list and messages
        style: sync
    dependents: []
    external_dependencies: []
    entities:
      - name: FrozenRecord
        identifier: record file name
        attributes: [file, version, sha256, sourceTreeHashes, caseCount]
```

## Part B: human-readable view

### Component diagram

```mermaid
graph TD
  EngineApi --> ContractVocabulary
  EngineApi --> ContractDecoder
  EngineApi --> TimelineDefinition
  EngineApi --> TimelineMap
  EngineApi --> RangeResolver
  EngineApi --> GridGenerator
  EngineApi --> PositionOperations
  EngineApi --> WindowAndCount
  EngineApi --> CycleOperations
  EngineApi --> ExactArithmetic
  ContractDecoder --> ContractVocabulary
  RecordedLookup --> ContractVocabulary
  ViewerCore --> ContractVocabulary
  ViewerCore --> RecordedLookup
  CompatibilityRecords --> EngineApi
  CompatibilityRecords --> ContractDecoder
  CompatibilityRecords --> ContractVocabulary
  Surfaces --> EngineApi
  ViewerCore --> Surfaces
  CycleOperations --> PositionOperations
  CycleOperations --> GridGenerator
  CycleOperations --> RangeResolver
  CycleOperations --> TimelineDefinition
  CycleOperations --> ExactArithmetic
  WindowAndCount --> PositionOperations
  WindowAndCount --> RangeResolver
  WindowAndCount --> GridGenerator
  WindowAndCount --> TimelineDefinition
  WindowAndCount --> ExactArithmetic
  PositionOperations --> GridGenerator
  PositionOperations --> RangeResolver
  PositionOperations --> TimelineDefinition
  PositionOperations --> ExactArithmetic
  GridGenerator --> RangeResolver
  GridGenerator --> TimelineDefinition
  GridGenerator --> ExactArithmetic
  RangeResolver --> TimelineMap
  RangeResolver --> OriginModel
  RangeResolver --> TimelineDefinition
  RangeResolver --> ExactArithmetic
  TimelineMap --> TimelineDefinition
  TimelineMap --> ExactArithmetic
  TimelineDefinition --> TempoValue
  TimelineDefinition --> ExactArithmetic
  TempoValue --> ExactArithmetic
  OriginModel --> ExactArithmetic
```

Text fallback: `ExactArithmetic` is at the bottom and depends on nothing in the workspace. `TempoValue` and `OriginModel` sit on it; `TimelineDefinition` sits on `TempoValue`; `TimelineMap` on `TimelineDefinition`. The operation blocks read the built timeline directly: `RangeResolver` (on `TimelineMap`, `OriginModel` and `TimelineDefinition`), `GridGenerator` (on `RangeResolver`), `PositionOperations` (on `GridGenerator`), `CycleOperations` (on `PositionOperations` and `GridGenerator`) and `WindowAndCount` (on `PositionOperations` and `GridGenerator`); every one of them also reads `TimelineDefinition` and `ExactArithmetic`. `EngineApi` calls them all and the contract blocks; `Surfaces` (the CLI, the bridge and the measure harness) sit on `EngineApi`. `ContractVocabulary` has no workspace dependency; the decoder, the lookup, the viewer and the compatibility records sit on it, and the viewer also sits on `Surfaces` through its tests. There is no cycle.

### Component summary

| Component | Status | Purpose | Depends On | Dependents | Entities Owned |
|---|---|---|---|---|---|
| ExactArithmetic | existing (candidate crate) | exact rationals, the rounding rule, frame positions, SplitTime | none | TempoValue, TimelineDefinition, OriginModel, TimelineMap, RangeResolver, GridGenerator, PositionOperations, WindowAndCount, CycleOperations, EngineApi | ExactFraction, FramePosition, SplitTime |
| TempoValue | proposed | tempo as an exact rate with spelling | ExactArithmetic | TimelineDefinition | TempoValue |
| TimelineDefinition | existing, reshaped | one tempo, meter, rate to exact lengths | TempoValue, ExactArithmetic | TimelineMap, EngineApi, RangeResolver, GridGenerator, PositionOperations, WindowAndCount, CycleOperations | Timeline |
| OriginModel | proposed | origin and bar numbering | ExactArithmetic | RangeResolver | Origin |
| TimelineMap | proposed | piecewise-constant changes | TimelineDefinition, ExactArithmetic | RangeResolver, EngineApi | TimelineSegment |
| RangeResolver | existing, reshaped | bars, spans, ranges | TimelineMap, OriginModel, TimelineDefinition, ExactArithmetic | GridGenerator, PositionOperations, WindowAndCount, CycleOperations, EngineApi | Bar, BarRange |
| GridGenerator | existing | divisions, availability, budget | RangeResolver, TimelineDefinition, ExactArithmetic | PositionOperations, CycleOperations, WindowAndCount, EngineApi | GridPosition |
| PositionOperations | existing | resolve, reexpress, locate, offset | RangeResolver, TimelineDefinition, GridGenerator, ExactArithmetic | CycleOperations, WindowAndCount, EngineApi | Coordinate |
| WindowAndCount | existing | window and count | RangeResolver, GridGenerator, PositionOperations, TimelineDefinition, ExactArithmetic | EngineApi | WindowQuery |
| CycleOperations | existing | phase, unphase, coincidence | PositionOperations, RangeResolver, GridGenerator, TimelineDefinition, ExactArithmetic | EngineApi | CycleSpec |
| EngineApi | existing | vocabulary to engine, validation, limits | ten components | CompatibilityRecords, Surfaces | none |
| Surfaces | existing | CLI, bridge, measure harness | EngineApi | ViewerCore | none |
| ContractVocabulary | existing | versions, limits, errors, types | none | EngineApi, ContractDecoder, RecordedLookup, ViewerCore, CompatibilityRecords | ContractVersion, LimitRule |
| ContractDecoder | existing | the shared decoder | ContractVocabulary | EngineApi, CompatibilityRecords | none |
| RecordedLookup | existing | recorded-response key | ContractVocabulary | ViewerCore | LookupKey |
| ViewerCore | existing, out of scope | viewer logic | ContractVocabulary, RecordedLookup, Surfaces | none | ViewerFraction |
| CompatibilityRecords | existing | frozen records and replays | EngineApi, ContractDecoder, ContractVocabulary | none | FrozenRecord |

### Entity ownership

| Entity | Owning Component | Identifier | Attributes | References |
|---|---|---|---|---|
| ExactFraction | ExactArithmetic | reduced numerator and denominator | numerator, denominator | none |
| FramePosition | ExactArithmetic | whole frame and remainder | frame, remainder | none |
| SplitTime | ExactArithmetic | whole frames and remainder, with the sample rate it is read at | frames, remainder, sampleRate | none |
| TempoValue | TempoValue | spelling as written plus note | spelling, countedNote, dotted, exactRate | none |
| Timeline | TimelineDefinition | tempo, meter, grouping and sample rate | beatGroups, barFrames, wholeNoteFrames, sampleRate | TempoValue (owned by TempoValue) |
| Origin | OriginModel | origin frame and first bar number | originFrame, firstBarNumber | none |
| TimelineSegment | TimelineMap | segment index and start bar | segmentIndex, startBar, startFrame, timeline | Timeline (owned by TimelineDefinition) |
| Bar | RangeResolver | bar number | bar, startFrame, spans | TimelineSegment (owned by TimelineMap) |
| BarRange | RangeResolver | start bar and bar count | startBar, barCount, startFrame, endFrame | none |
| GridPosition | GridGenerator | bar, span and fraction | coordinate, time, frames, nearestFrame, divisions | none |
| Coordinate | PositionOperations | bar, span and fraction | bar, span, fraction | none |
| WindowQuery | WindowAndCount | first frame, end frame and assignment | firstFrame, endFrameExclusive, assign | none |
| CycleSpec | CycleOperations | amount, unit and anchor | amount, unit, anchor | none |
| ContractVersion | ContractVocabulary | version string | version, operations, supportedList | none |
| LimitRule | ContractVocabulary | limit name | name, value, kind (written, reduced-output or computed), judgedOn | none |
| LookupKey | RecordedLookup | the grid request as a key | version, tempoText, note, dotted, meter, beatGrouping, sampleRate, startBar, barCount, divisions, frameRounding | none |
| ViewerFraction | ViewerCore | numerator and denominator | numerator, denominator | none |
| FrozenRecord | CompatibilityRecords | record file name | file, version, sha256, sourceTreeHashes, caseCount | none |

### External dependencies

| Component | Dependency | Kind | Purpose |
|---|---|---|---|
| ExactArithmetic | num-bigint 0.5.1 | other | the wide path, confined to `exact_wide.rs` (`check.sh` step 3b) |
| ContractVocabulary | serde, serde_json | other | encoding and decoding |

### Rationale

| Component | Why a separate building block | Change rate |
|---|---|---|
| ExactArithmetic | the only block with no workspace dependency, the one rounding rule and the reduced-output bound, used by ten engine files; the natural candidate for a shared crate | low |
| TempoValue | a tempo has its own spelling rules, written limits and corner cases; today they sit inside `parse_tempo` and the decoder; a second spelling would otherwise spread across both | would change with item 1 |
| TimelineDefinition | the exact lengths from one tempo, meter and rate; the unit every segment of a map reuses | changes with items 1 and 3 |
| OriginModel | the meaning of "before the origin" and of bar numbering is implicit in six places (`FramePosition::from_fraction`, `range.rs`, `timing.rs`, `cycle.rs`, `window.rs`, the viewer); naming it makes pre-roll a decision about one block | would change with item 2 |
| TimelineMap | the single-timeline assumption is shared by every operation, and five blocks read the built Timeline directly rather than through one lookup; a map is one concept with its own validation and limits, and must reduce to today's timeline with one segment | would change with item 3 |
| RangeResolver | bar starts and the located bar are computed in five places today; one block lets pre-roll and maps change one lookup | changes with items 2 and 3 |
| GridGenerator, PositionOperations, WindowAndCount, CycleOperations | four operation families with distinct logic and tests, sharing `RangeResolver`; none changes its own logic for items 1 and 2 | low |
| EngineApi | the single mapping point and validation order; any new field or limit enters here | changes with every item |
| ContractVocabulary, ContractDecoder | the wire contract and its decoder; version-aware field lists are needed for any field added after 0.2 | changes with every wire item |
| RecordedLookup, ViewerCore | the consumers whose assumptions a Tier 2 change would break; kept so the dependency is visible, out of scope here | low |
| Surfaces | the cross-surface agreement path and the package names in `scripts/check.sh` (including the `force-wide` feature); thin, but a wire change reaches them and the viewer's tests | low |
| CompatibilityRecords | the evidence that old answers stay intact; the 0.4 record must be captured first | grows with every version |

### Component-boundary options

Each option set below is a boundary choice among viable decompositions. **None settles a caller-visible choice** (tempo spelling, negative-position semantics, rounding, maps, exact-crate sequencing, the first increment); those are put at Gates 4 and 5.

**B1. Where the tempo's spelling lives.**
- Option A, `TempoValue` as its own block (shown above): pros: one place for a new spelling, its written limits and its corner cases; the decoder keeps only the text; reversible (it can be folded back). Cons: one more block; its parse is called from one place today.
- Option B, keep it inside `TimelineDefinition`: pros: no new block; cons: spelling rules stay mixed with meter and sample-rate checks, and the corner cases of requirement FR2.5 have no owner.
- Recommendation: A, because the corner cases (FR2.5) need an owner and the change rate differs from the meter and rate checks. Reversibility is high.

**B2. Where "origin" and bar numbering live.**
- Option A, `OriginModel` as its own block (shown above): pros: pre-roll becomes a decision about one component; the implicit frame 0 and bar 1 become explicit; cons: a block that is trivial today (frame 0, bar 1).
- Option B, fold it into `RangeResolver`: pros: no empty block now; cons: `before-origin` in `PositionOperations`, `CycleOperations` and `WindowAndCount` would still need an owner, and the six places stay implicit.
- Recommendation: A only if pre-roll is in the selected first increment; otherwise keep the origin implicit and add the block when pre-roll is built. Reversible either way.

**B3. How maps attach.**
- Option A, `TimelineMap` between `RangeResolver` and `TimelineDefinition` (shown above): pros: a one-segment map equals today's timeline, so single-timeline behaviour stays provable; cons: there is no single lookup today, because `RangeResolver`, `GridGenerator`, `PositionOperations`, `WindowAndCount` and `CycleOperations` all read the built `Timeline` directly (for example `bar_length_frames()` at `operations.rs:302`, `cycle.rs:249`, `coincidence.rs:218`, `timing.rs:497`; `beat_groups()` at `generator.rs:463`, `cycle.rs:193`), so the lookup is itself a first refactor step that changes no answer and touches all five, and the cost bound for short windows is a new design obligation (FR4.4).
- Option B, make `Timeline` itself a list of segments: pros: fewer blocks; cons: changes the entity all five readers use, mixes the single-timeline checks with map rules, and is harder to reverse.
- Recommendation: A, with the lookup stated as its own first step. Whether maps are built at all, and when, is not decided here.

**B4. Where the exact-arithmetic boundary falls if a crate is extracted.**
- Option A, extract the pure arithmetic (`ExactFraction`, `FramePosition`, `Num`, `ExactError`, floor, ceil, nearest, gcd, lcm, the wide path) and leave the timeline-shaped items behind: `BarLayout`, `Location`, `SplitTime` (which carries `seconds(sample rate)` and `scaled(target rate, own rate)`) and `coprime_count` with its prime-factor helpers move to the engine's `RangeResolver` side: pros: the public surface has no timeline vocabulary; cons: moves five types or functions out of `exact.rs`, a source change, and `check.sh` (steps 2b, 3, 3b, 4b, 4c, the coverage list and the `force-wide` feature named in `timetravel-measure`) has to follow.
- Option B, extract all of `exact.rs`: pros: no source move; cons: the public API would carry timeline logic (`BarLayout`, `Location`, `SplitTime`) that other consumers should not depend on.
- Option C, do not extract: pros: no packaging change; cons: the viewer keeps its second fraction type (the roadmap's own reason for item 4).
- Recommendation: A if extraction is chosen, with the timeline types moved first as its own step. Whether it is chosen, and when, is not decided here (Gate 4).

**B5. Where written bounds and reduced-output bounds are held.**
- Option A, a `kind` and `judgedOn` attribute on `LimitRule` in `ContractVocabulary`, enforced in `EngineApi` (shown above): pros: every limit, new or old, states what it is judged on (requirement NFR2); cons: an attribute on a table that has none today.
- Option B, leave the classification in prose only: pros: no change; cons: a new limit for a rational tempo could mix the two kinds without anything stopping it.
- Recommendation: A, as documentation in the contract summary first (no code in this intent); whether to carry the attribute in code is a later decision.
