# Functional Spec — u2-engine-and-contract

The behaviour of Bolt 2: the complete engine and the complete public contract. This file is the source of truth for the workflows (the numbered step sequences) and the request lifecycle. Its entity diagram and rules summary are derived from `entities.md` and `rules.md`, which hold the source of truth for data shape and decision logic.

## Sources

- **UW** `../../../inception/units-generation/unit-of-work.md` and `unit-of-work-story-map.md` (U2's responsibilities and its acceptance criteria); **US** `../../../inception/user-stories/stories.md`; **REQ** `../../../inception/requirements-analysis/requirements.md`; **CMP** `../../../inception/domain-design/components.md`; **CS** `../../../inception/contract-design/contract-summary.md`.
- **FDQ** `functional-design-questions.md` (Q1 to Q6, confirmed in the summary); **U1** `../../u1-walking-skeleton/functional-design/functional-spec.md`.

## What this unit delivers

U2 makes the engine and the contract complete. A caller can ask, through the Rust library, the command line tool and the browser bridge (both of the latter already call `EngineApi`, so they answer the general requests as soon as U2 is merged; U2 changes only the expected values in their existing tests and adds no CLI or bridge feature, which stays U3's work), for any valid timeline (any tempo, counted note with one dot, meter from 1/1 to 32/32, beat grouping, sample rate), any range (start bar and bar count), and any set of divisions, and gets the exact ruler, the exact positions with their shared divisions, the unavailable spans, or exactly one error. Everything U1 accepted gets the same answer as before.

**Stories implemented (USx.y):** US1.1, US1.2, US2.1, US3.1, US4.1, US4.2 and US5.1. Their acceptance criteria are traced in `traceability.json`; the first-slice criteria (AC1.1.1, AC2.1.1, AC3.1.1, AC4.1.1, AC5.1.1) were built minimally in U1 and are extended here.

## Request lifecycle

An encoded request is decoded first (U1's shared decoder: size, UTF-8, JSON with the 64-level nesting limit and repeated keys, root object, version, unknown fields and the shape of each field). A typed request skips the decoder and has its version checked. Both then follow the same states.

| State | Meaning | Next |
|-------|---------|------|
| Received | A decoded or typed request is in EngineApi | Field check |
| Field check | BR1.1 to BR1.6 in the fixed order | Invalid: **Refused** with one error. Valid: Derived |
| Derived | Timeline, bar length, spans, range and boundaries are computed exactly (BR2, BR3) | Beyond the exact bound: **Refused** (unrepresentable-value). Otherwise: Sized |
| Sized | Patterns of each distinct group size are built with the stop rule and the total is counted (BR4.2, BR4.9) | Over 200,000: **Refused** (limit-exceeded, positions). Otherwise: Expanded |
| Expanded | The patterns are placed at each bar's exact offset; unavailable spans are listed (BR4.7, BR4.10) | **Answered** |
| Answered | One grid-result in the contract's form | End |
| Refused | One error; no partial result | End |

There is no state in which the answer is `not-yet-supported`.

## Workflows

### W1. Answer a request

1. Receive the request (decoded or typed). A typed request: check the version (BR1.8).
2. Check each field value in the fixed order and stop at the first problem (BR1.1 to BR1.7).
3. Build the timeline: the tempo as an exact fraction (BR1.2), the counted-note value (BR2.1), the length of one denominator note u (BR2.2), the beat groups with their lengths and offsets (BR2.3). Exact arithmetic reduces first and widens an intermediate when the checked 128-bit path overflows (BR5.1 to BR5.3).
4. Resolve the range: start, end, first frame, exclusive end and frame count (BR3.1), and the ruler: for every bar, its start and end and its beat spans' starts and ends (BR2.4, BR3.2).
5. Prepare the divisions: remove duplicates, ascending (BR4.5).
6. For each distinct group size, find the available divisions (BR4.1) and build its pattern with the stop rule (BR4.2, BR4.4, BR4.9). Add the pattern sizes over one bar, multiply by the bar count, and refuse above 200,000 before expanding anything.
7. List the unavailable spans: each requested division, ascending, and each beat span number, ascending, where the division is not available (BR4.7).
8. Expand: for each bar, each span, each pattern entry, compute the exact time, the coordinate, the elapsed seconds, the frame or frames (BR4.10, BR4.11) and, when requested, the nearest frame (BR4.12). The result is strictly ascending in exact time (BR4.6).
9. Return the grid-result with the version `0.1` (BR1.8).

### W2. A position between two frames

1. 120 quarter-note BPM, 4/4, 48,000 Hz, division 7 (one seventh of the first beat).
2. u = 24,000 frames (BR2.2); the position is 24,000/7 frames from the origin.
3. time is frame 3,428 with remainder 4/7; `frames` is 3,428 and 3,429; elapsedSeconds is 1/14; with rounding requested nearestFrame is 3,429 (BR4.11, BR4.12).
4. Division 24,000 at frame 3,429 is a different position with a different exact coordinate, even though it maps to the same frame address (BR4.3).

### W3. Prove U1 compatibility (Code Generation of U2, a required first step)

1. **Before any engine change**, on a clean checkout of the verified main at `17bf5b0`: write the reproducible variant generator (fixed seed, no new dependency) and run each generated request through the U1 build. Rounding omitted and `frameRounding: "nearest"` are separate groups for each of the two cases (one bar with {5, 6}; two bars with {2, 3, 4, 5, 6}), so four groups.
2. Variants cover the tempo spellings that U1 read as 120 (`120`, `0120`, `000120`, `120.0`, `120.000000`), the dot omitted and written false, frameRounding omitted, division order and repeats up to 64 entries (64 accepted, 65 refused), and every other field written explicitly. Exhaustive enumeration of division sequences is not practical, so order and repetition are sampled systematically and by seed; rule BR6.4 documents why every accepted variant is one of the two cases.
3. Record the observed answers: the four success fixtures in `fixtures/grid` (already the observed canonical answers) are frozen with a digest list in `fixtures/compat`; the observed answer text of each generated group and the generator's identity are recorded beside them.
4. Make the engine changes.
5. A generated test regenerates the variants, checks that normalization holds (each variant reads as the canonical case), and checks that U2's answer for each equals the observed U1 answer. The four fixtures, both limit regressions (tempo `0000000120`; 65 division entries reducing to {5, 6}, both limit-exceeded) and the three nesting-depth fixtures must give the same results and errors as at `17bf5b0`. The first differing request is named.
6. At the U2 checkpoint the evidence shows: U1's success fixtures return identical results, the limit regressions still pass, and the generated groups agree (rule BR6.5).

### W4. A request that is too large

1. 120 quarter-note BPM, 4/4 grouped 1+1+1+1, 96,000 Hz (u = 48,000), division 30,000 across 2 bars: available (30,000 is not above 48,000).
2. Pattern per beat group: 30,000 entries; four groups give 120,000 per bar; two bars give 240,000, above 200,000 (BR4.9).
3. The request is refused with limit-exceeded, limit `positions` (200000) and the suggestion to ask for a narrower range, fewer rows or a coarser division. No positions were allocated.
4. At 48,000 Hz the same division is unavailable (24,000 < 30,000), so it is reported as an unavailable span and the request is accepted with no positions. A request for division 1 across 10,000 bars (40,000 positions) is accepted: the compact frame range does not count.

## Scenarios (worked examples the tests must reproduce)

| # | Setting | Request | Expected |
|---|---------|---------|----------|
| S1 | 120 quarter, 4/4 (1+1+1+1), 48 kHz | bars 5 to 8, no divisions | firstFrame 384,000, last frame 767,999, endFrameExclusive 768,000; 4 bars in the ruler (BR3.1) |
| S2 | 128 quarter, 4/4, 44.1 kHz | bar 1; bar 2; bars 1 and 2 | 0 to 82,687 (exclusive end 82,688); 82,688 to 165,374 (exclusive end 165,375); together 0 to 165,374; frame 82,687 only in bar 1, 82,688 only in bar 2 (BR3.2) |
| S3 | 120 quarter, 4/4, 48 kHz | bar 5 alone and bars 5 to 8, division 2 | bar 5 has identical positions in both (BR3.3) |
| S4 | tempo `133.3` | any valid | tempo is exactly 1333/10 (BR1.2) |
| S5 | tempo counts a dotted quarter, an eighth, a thirty-second | valid | accepted; a note outside whole to thirty-second, or a second dot, is refused (BR1.3) |
| S6 | 6/8 grouped 3+3, 40 dotted-quarter BPM, 48 kHz | bar 1, division 3 | u = 24,000 frames per eighth; spans of 72,000; positions at 0, 24,000 and 48,000 in each span (BR2.2, BR4.2) |
| S7 | 7/8 grouped 2+2+3, 120 quarter, 48 kHz | bar 1, division 30,000 | spans of 24,000, 24,000, 36,000 frames; unavailable in spans 1 and 2 (framesPerStep 4/5); available in span 3 (1.2 frames per step) (BR4.1, BR4.7) |
| S8 | 120 quarter, 4/4, 48 kHz | divisions 24,000 and 24,001 | 24,000 available (step exactly one frame); 24,001 unavailable in each of the four groups, framesPerStep 24000/24001 (BR4.1) |
| S9 | 120 quarter, 4/4, 48 kHz | divisions 2, 4, 6, one bar | the half-beat at frame 12,000 appears once, naming 2, 4 and 6; the pattern holds 0, 1/6, 1/4, 1/3, 1/2, 2/3, 3/4, 5/6 per beat with the shared ones named (BR4.2, BR4.3) |
| S10 | 120 quarter, 4/4, 48 kHz | divisions 4, 2, 4 | treated as 2 and 4; a request with 65 entries reducing to {5, 6} is limit-exceeded, 64 entries accepted (BR4.5, BR1.6) |
| S11 | 120 quarter, 4/4, 48 kHz | division 7, rounding omitted and nearest | frame 3,428 remainder 4/7; `frames` 3,428 and 3,429; with nearest, nearestFrame 3,429 (BR4.11, BR4.12) |
| S12 | 128 quarter, 4/4, 44.1 kHz | division 5, nearest | the first 1/5 tick is 4,134 and 3/8; nearestFrame 4,134; bar 2's start boundary 82,687 and 1/2, nearestFrame 82,688 (BR4.12, BR5.4) |
| S13 | any valid | `divisions: []` | the range and the full ruler; empty positions and unavailable spans (BR4.8) |
| S14 | at both maxima | startBar 1,000,000, barCount 10,000, `divisions: []` | accepted; inclusive end bar 1,009,999, exclusive end bar 1,010,000 (BR3.4) |
| S15 | each limit | the limit, then one beyond | sample rate, start bar, bar count and division at the limit accepted and one beyond limit-exceeded; tempo whole digits 6 accepted and 7 limit-exceeded; tempo decimal digits 6 accepted and 7 limit-exceeded; divisions 64 entries accepted and 65 limit-exceeded; `99999999999999999999999` is limit-exceeded; below 1 is positive-whole-number (BR1.2, BR1.5, BR1.6) |
| S16 | validation | `1e2`, `-120`, `+120`, `.5`, `120.`; zero tempo; `0.0000000`; 4/3, 0/4, 33/4; grouping 1+1+1+2 and `[0, 3]`; sample rate 0 | each refused with the field and rule of BR1; `0.0000000` is limit-exceeded (decimal digits) first; `[0, 3]` fails at `beatGrouping[0]` (BR1.2 to BR1.5) |
| S17 | version | `"99.0"`; `"99"` | unsupported-version with version 0.1 (the highest supported), requestedVersion `99.0` and supportedVersions `0.1`; invalid-field (version-format) with version 0.1 and requestedVersion `99` (BR1.8) |
| S18 | exact bound | wide intermediate that reduces to a valid result; a reduced result above 2^127 - 1; results exactly at the bound and one beyond | kept; unrepresentable-value; kept and refused (BR5.3) |
| S19 | size, at 120 quarter-note BPM, 4/4 grouped 1+1+1+1 | division 30,000 across 2 bars at 96,000 Hz; the same division across 300 bars at 96,000 Hz; division 1 across 10,000 bars at 48,000 Hz; grouping 1+1+1+1 with a pattern that reaches the limit exactly and one position more | limit-exceeded `positions` with the suggestion (240,000 positions; stopped as soon as the first weighted pattern passes the limit, for 300 bars); accepted (40,000 positions); the stop at 200,000 and 200,001 is weighted by the four spans of one size (BR4.9) |
| S20 | determinism | the same request twice, typed and decoded | identical results in the same order (BR1.7, BR4.6) |
| S21 | compatibility | the generated U1 variants; the four fixtures; both limit regressions; the nesting-depth fixtures | equal to the observed U1 answers (BR6.4, BR6.5) |

## Entity relationships (derived from `entities.md`)

```mermaid
erDiagram
    GridRequest ||--|| Timeline : defines
    GridRequest ||--|| BarRange : asks-for
    GridRequest ||--o{ Division : asks-for
    Timeline ||--|| CountedNote : has
    Timeline ||--|{ BeatGroup : has
    BarRange ||--|{ Bar : has
    Bar ||--|{ BeatSpan : has
    BeatSpan }o--|| BeatGroup : instance-of
    Division ||--o{ PatternEntry : listed-by
    PatternEntry ||--o{ GridPosition : placed-as
    Grid ||--|| BarRange : has
    Grid ||--o{ GridPosition : has
    Grid ||--o{ UnavailableSpan : has
    GridResult ||--|| Grid : encodes
    GridRequest }o--o| ContractError : refused-with
```

## Rules summary (derived from `rules.md`)

Validate in one fixed order, first problem wins (BR1); compute the timeline, bar and spans exactly (BR2); resolve a half-open range with no gap between adjacent ranges (BR3); build one pattern per beat-group size, share positions, report unavailable spans and refuse over 200,000 positions before expanding (BR4); reduce before multiplying, widen when needed and apply the exact bound to the reduced result (BR5); support every valid request, return one error, keep the vocabulary complete, and give every U1-accepted request the same result, proved against the observed U1 build (BR6).

## Order of the work inside the unit

First, the compatibility observation on the clean U1 build (W3 steps 1 to 3: the generator, the observed answers and the digests of the frozen fixtures, recorded before any change to the engine or the contract crates), as the owner confirmed. Then the exact-value layer (reduce-first arithmetic, the wide fallback, the bound at and beyond its limit, nearest frame), the timeline (every note, meter and grouping), the range (any start bar and count, adjacent ranges), the grid (availability, patterns, shared positions, unavailable spans, the size guard, expansion), the validation order and the complete vocabulary (EngineApi calling the owning blocks, the contract's messages), the update of the existing tests that asserted not-yet-supported, and last the compatibility test (W3 step 5) and the limits at and beyond each boundary.

## Existing U1 tests and fixtures that change

Two raw fixtures recorded a not-yet-supported answer that U2 supersedes (rule BR6.1, BR6.5):

| U1 raw fixture | U1 outcome | U2 outcome |
|----------------|-----------|-----------|
| `not-yet-supported-tempo-121` (tempo 121, reference settings otherwise) | not-yet-supported | a grid result (a valid request) |
| `not-yet-supported-frame-rounding-floor` (frameRounding floor) | not-yet-supported | invalid-field, rule allowed-value, field frameRounding |

The tests that assert the old outcome are updated for expected values only: `crates/timetravel-cli/tests/agreement.rs` (the two raw cases), `crates/timetravel-cli/src/runner.rs` (the tempo-121 exit-code case), `crates/timetravel-bridge/src/lib.rs` (the bridge's raw cases) and, in the engine crate, `tests/api.rs` and `tests/fixtures.rs`. These are the only edits to the CLI and bridge crates in U2. Tests that create a not-yet-supported error through its constructor (the contract's decoder and fixture-format tests and the viewer-core tests) stay as they are, because the code stays in the vocabulary.

## Assumptions & Open Questions

- The choice of the big-integer crate is for NFR Requirements. [FDQ Q1]
- The order of the `unavailableSpans` entries (ascending division, then span) is fixed by this design and added to the contract summary. [assumption]
- The viewer's bar-count limit N stays open for browser design. [REQ]
