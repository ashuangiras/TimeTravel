# Rules — u2-engine-and-contract

The business rules of Bolt 2: the complete public contract and the complete engine. Every rule below is a decision the code must follow. The contract (`../../../inception/contract-design/contract-summary.md`) already fixes the wire format, the limits, the check order and the error vocabulary; these rules restate what U2 must do with them in a form that can be tested, and add the engine's own calculation and generation rules. Rule groups: BR1 validation, BR2 the timeline, BR3 the range, BR4 the grid, BR5 exact arithmetic, BR6 the entry point, the contract and U1 compatibility.

## Sources

- **UW** the unit: `../../../inception/units-generation/unit-of-work.md` and `unit-of-work-story-map.md`; **US** the stories and acceptance criteria: `../../../inception/user-stories/stories.md`; **REQ** the requirements (FR1 to FR5, NFR1, NFR2, NFR10): `../../../inception/requirements-analysis/requirements.md`; **CMP** the component catalogue: `../../../inception/domain-design/components.md`; **CS** the contract: `../../../inception/contract-design/contract-summary.md`.
- **FDQ** the answered questions of this stage: `functional-design-questions.md` (Q1 to Q6, confirmed in the summary).
- **U1** the walking skeleton's design and build: `../../u1-walking-skeleton/functional-design/rules.md` (the rule groups BR1 to BR7 of U1's file) and the merged code at `17bf5b0`.

```yaml
# source-of-truth: business rules for u2-engine-and-contract
rules:
  # ---------- BR1 field validation (check order steps 6 and 8) ----------
  - id: BR1.1
    statement: Field values are validated in one fixed order, each by the block that owns the field, and the first problem found is the one error returned. EngineApi owns only the order of the calls and supplies the documented limits; it owns no musical rule.
    category: validation
    applies_to: [EngineApi, TimelineDefinition, RangeResolver, GridGenerator]
    trigger: A request has passed the decoder (steps 1 to 5 for an encoded request) or is a typed request.
    logic: "IF the request is typed THEN check the version first (a version that is not in the supported set is unsupported-version). THEN check field values in this order: tempo.value (BR1.2), tempo.note, tempo.dotted, meter.numerator, meter.denominator, beatGrouping, sampleRate, startBar, barCount, divisions, frameRounding (BR1.3 to BR1.6). Only when every field is valid are derived values and the result size checked (BR2.5, BR4.9). The first failing check ends the request with one error. Owners: TimelineDefinition checks the tempo, the counted note, the meter, the beat grouping and the sample rate (its constructor returns a typed failure naming the field and rule); RangeResolver checks the start bar and the bar count; GridGenerator checks the divisions (the count and each entry) and owns the result-size guard. The engine's own types for the counted note and the frame rounding are enumerations that cannot hold an invalid value, so the one vocabulary check EngineApi performs itself is turning the wire text of those two fields into the enumeration, reporting allowed-value. EngineApi calls the owners in the order above, supplies the limits to them, and maps their failures to ContractError; GridContract owns only the decoder's checks (steps 1 to 5) and the wire vocabulary, not the semantic checks."
    violation: One ContractError naming the field and the rule or limit; never a partial result.
    source: [FR1.7, FR4.1, FR5.5, NFR10]

  - id: BR1.2
    statement: The tempo is exact decimal text, and its digits are counted as supplied.
    category: validation
    applies_to: [TimelineDefinition, EngineApi]
    trigger: The tempo.value field is checked.
    logic: "IF the text is not digits, then optionally a decimal point and digits (a sign, an exponent, a space, '.5' and '5.' are refused) THEN invalid-field, rule tempo-text. ELSE IF the digits before the decimal point number more than 6, counted as supplied before any normalizing, THEN limit-exceeded, tempo-whole-digits. ELSE IF the digits after it number more than 6 THEN limit-exceeded, tempo-decimal-digits. ELSE IF the value is zero THEN invalid-field, rule greater-than-zero. A tempo such as '0000000120' is therefore limit-exceeded although it reads as 120, and '0.0000000' is limit-exceeded (decimal digits) before it is judged zero. Leading zeros within 6 whole digits are accepted ('0120'). The accepted tempo is the exact fraction digits over ten to the number of decimal digits, in lowest terms (133.3 is exactly 1333/10)."
    violation: invalid-field (tempo-text, greater-than-zero) or limit-exceeded (tempo-whole-digits, tempo-decimal-digits) on tempo.value.
    source: [FR1.1, FR1.6, FR1.7, AC1.1.2, AC1.2.1, AC1.2.4, AC1.2.5]

  - id: BR1.3
    statement: The counted note, the dot, the meter and the frame rounding must be allowed values.
    category: validation
    applies_to: [TimelineDefinition, EngineApi]
    trigger: tempo.note, tempo.dotted, meter.numerator, meter.denominator and frameRounding are checked, in that order.
    logic: "IF tempo.note is not whole, half, quarter, eighth, sixteenth or thirty-second THEN invalid-field, allowed-value. IF meter.numerator is outside 1 to 32 THEN invalid-field, allowed-range (a rule, not a limit). IF meter.denominator is not 1, 2, 4, 8, 16 or 32 THEN invalid-field, allowed-value. IF frameRounding is present and is not 'nearest' THEN invalid-field, allowed-value. The dot is a boolean; its wrong type was already refused by the decoder, and an absent dot means not dotted. A typed request uses enumerations for the note and the rounding, so only the numeric rules can fail on that path."
    violation: invalid-field naming the field and the rule.
    source: [FR1.1, FR1.2, FR1.7, AC1.1.3, AC1.2.3]

  - id: BR1.4
    statement: The beat grouping must be a non-empty list of positive whole numbers that add up to the meter numerator.
    category: validation
    applies_to: [TimelineDefinition, EngineApi]
    trigger: beatGrouping is checked after the meter numerator is valid.
    logic: "FIRST check every entry in order: an entry below 1 is invalid-field, positive-whole-number, at its own path such as beatGrouping[0]. ONLY THEN compare the sum with the numerator: IF the list is empty or the sum differs THEN invalid-field, grouping-sum on beatGrouping. So [0, 3] in 4/4 fails at beatGrouping[0], not with grouping-sum. Method (no overflow on either path): the running sum starts at 0 and each entry is first compared with the already valid numerator (at most 32); an entry above the numerator, or a running sum that would pass it, ends the check at once with grouping-sum, before anything is added. So a decoded entry of any size (above 2^64) and two typed entries of the largest 64-bit value are compared, never added. A list longer than the numerator cannot add up to it. Each group is a beat span for subdivision."
    violation: invalid-field with the rule positive-whole-number (entry path) or grouping-sum.
    source: [FR1.3, FR1.7, AC1.1.4, AC1.2.2]

  - id: BR1.5
    statement: The sample rate, start bar and bar count are whole numbers of 1 or more, within their documented limits.
    category: validation
    applies_to: [TimelineDefinition, RangeResolver, EngineApi]
    trigger: sampleRate, startBar and barCount are checked, in that order.
    logic: "IF the value is below 1 THEN invalid-field, positive-whole-number. IF it is a correctly spelled whole number above its maximum, of any size, THEN limit-exceeded with the limit name and value: sample-rate 1000000, start-bar 1000000, bar-count 10000. A value exactly at a limit is accepted. A decoded integer is held exactly until this check (U1's decoder), so 99999999999999999999999 is limit-exceeded, not an overflow. A typed value is a bounded unsigned integer: zero is below 1 and anything above the maximum is limit-exceeded. There is no separate limit on the sum of start bar and bar count; the largest request has an inclusive end bar of 1,009,999 and an exclusive end bar of 1,010,000, which cannot reach the exact bound (BR3.4)."
    violation: invalid-field (positive-whole-number) or limit-exceeded (sample-rate, start-bar, bar-count) naming the field.
    source: [FR1.4, FR2.1, FR1.7, FR1.8, AC1.1.5, AC1.2.4, AC1.2.5, AC2.1.6]

  - id: BR1.6
    statement: Divisions are whole numbers of 1 or more, at most 64 are supplied, and each is at most 1,000,000.
    category: validation
    applies_to: [GridGenerator, EngineApi]
    trigger: divisions is checked.
    logic: "FIRST IF more than 64 entries were supplied, counted before duplicates are removed, THEN limit-exceeded, divisions-per-request (this is checked before any entry). THEN each entry in order: below 1 is invalid-field, positive-whole-number at divisions[i]; above 1,000,000, of any size, is limit-exceeded, division, at divisions[i]. An empty list is valid. A fractional division (2.5) is refused by the decoder as whole-number. A repeated division is not an error; it is returned once (BR4.5)."
    violation: invalid-field (positive-whole-number) or limit-exceeded (divisions-per-request, division).
    source: [FR4.1, FR4.5, FR4.8, FR1.8, AC4.1.3, AC4.1.6, AC1.2.5]

  - id: BR1.7
    statement: The typed request and the decoded request are validated by the same rules and the same code.
    category: policy
    applies_to: [EngineApi]
    trigger: A request enters EngineApi either as a decoded request or as a typed Rust request.
    logic: "The internal form is the exact-integer form the shared decoder already produces (the existing public GridRequest: whole numbers held exactly at any size, the counted note and the frame rounding as text). The typed Rust request is a separate public type whose fields mirror the wire request: the tempo is its text, whole numbers are bounded unsigned integers, the counted note and the frame rounding are enumerations. EngineApi converts a typed request into the internal form once, before BR1.1 (an unsigned integer becomes an exact whole number; an enumeration becomes its wire text; the tempo text is carried unchanged), and then runs BR1.1 to BR1.6 once, on the internal form, for both paths. A typed value above the type's own limit cannot occur, so the equivalence test (one request fed through both paths with identical results and identical errors) covers the values both paths can hold; values beyond the typed range are covered on the decoded path only. A typed value that the type can hold is checked against the same limits and is never wrapped or narrowed silently. The two paths differ only before BR1.1: an encoded request has been through the decoder; a typed request has its version checked."
    violation: Not applicable (design constraint verified by tests that feed one request through both paths and compare).
    source: [FR5.2, NFR10, FDQ Q3]

  - id: BR1.8
    statement: Version 0.1 is the only supported version, and the contract documents how versions may change.
    category: policy
    applies_to: [GridContract, EngineApi]
    trigger: A request or a result names a version.
    logic: "The supported versions are exactly ['0.1']. A well-formed unsupported version (such as '99.0') is unsupported-version and lists the supported versions; a malformed one ('99') is invalid-field (version-format). A result names the version it answers. An error's version is the requested version when it is supported, and otherwise (missing, malformed or unsupported) the highest supported version; requestedVersion carries what was asked whenever it can be read as a string. So the unsupported-version error for '99.0' has version 0.1, requestedVersion '99.0' and supportedVersions ['0.1']. U2 adds no wire field. The contract documents the policy: before 1.0 a new version may break compatibility; from 1.0 on a change that breaks callers needs a new major version. The error code not-yet-supported and its rule first-slice-subset stay in the vocabulary, reserved, and U2 never returns them."
    violation: unsupported-version (with supportedVersions) or invalid-field (version-format).
    source: [FR5.1, FR5.4, FR5.5, AC5.1.2, AC5.1.4, FDQ Q4]

  # ---------- BR2 the timeline ----------
  - id: BR2.1
    statement: A counted note has an exact value as a fraction of a whole note.
    category: calculation
    applies_to: [TimelineDefinition]
    trigger: A timeline is built.
    logic: "whole = 1, half = 1/2, quarter = 1/4, eighth = 1/8, sixteenth = 1/16, thirty-second = 1/32. IF dotted THEN the value is multiplied by 3/2 (one dot only). The value of the note a meter denominator names is 1 over the denominator."
    violation: Not applicable (inputs are validated first).
    source: [FR1.1, FR1.2, AC1.1.3]

  - id: BR2.2
    statement: The length of one denominator note, in frames, is computed exactly.
    category: calculation
    applies_to: [TimelineDefinition]
    trigger: A timeline is built from a valid request.
    logic: "u = (60 x sampleRate) / (tempo x countedNoteValue x denominator), where tempo is the exact fraction of BR1.2 (counted notes per minute) and countedNoteValue is BR2.1. Check: 120 quarter-note BPM, 4/4, 48,000 Hz gives u = 60 x 48000 / (120 x 1/4 x 4) = 24,000 frames. 6/8 grouped 3+3 with a dotted-quarter tempo: u = 60 x sr / (T x 3/8 x 8) is the length of one eighth note. Every value is an ExactFraction (BR5); nothing is a floating-point number."
    violation: A result beyond the exact bound is unrepresentable-value (BR2.5).
    source: [FR1.1, FR1.5, NFR1, AC1.1.1, AC1.1.4]

  - id: BR2.3
    statement: A bar is a repeating sequence of beat spans, one per group of the beat grouping, and the same in every bar.
    category: calculation
    applies_to: [TimelineDefinition]
    trigger: A timeline is built.
    logic: "The beat span of a group of g denominator notes has length L(g) = g x u frames. The bar length is B = numerator x u. Span k of a bar starts at the sum of the lengths of the spans before it. One tempo, one meter and one sample rate apply to the whole timeline, so spans of the same group size have the same length in every bar. 7/8 grouped 2+2+3 at 120 quarter-note BPM and 48 kHz has spans of 24,000, 24,000 and 36,000 frames."
    violation: Not applicable.
    source: [FR1.3, FR1.5, AC1.1.4, AC4.1.5]

  - id: BR2.4
    statement: Bar numbering starts at 1 and bar 1 begins at the origin.
    category: constraint
    applies_to: [TimelineDefinition, RangeResolver]
    trigger: A bar start is needed.
    logic: "The start of bar b is (b - 1) x B exactly. Bar 1 starts at time 0 and frame 0. A position keeps the same musical coordinate and elapsed time whether it is asked for alone or inside a longer range."
    violation: Not applicable.
    source: [FR1.5, FR2.4, AC1.1.1, AC2.1.3]

  - id: BR2.5
    statement: A value derived from valid inputs that is beyond the exact bound is refused and never rounded.
    category: constraint
    applies_to: [EngineApi, ExactArithmetic]
    trigger: Derived values (u, B, bar starts, the range, span boundaries) are computed, before the result size is checked.
    logic: "IF any reduced component of a required exact result exceeds 2^127 - 1 THEN unrepresentable-value, rule exact-value-bound, limit exact-integer-magnitude, with the field where it can be named. Within the documented field limits no legal request reaches the bound (the largest frame address is about 6.2 x 10^22), so the guard is verified directly at the exact-value layer and through EngineApi by supplying a boundary error (BR5.3)."
    violation: unrepresentable-value.
    source: [FR1.7, FR1.8, NFR1, AC1.2.5]

  # ---------- BR3 the range ----------
  - id: BR3.1
    statement: A range is half-open, measured in exact frame coordinates.
    category: calculation
    applies_to: [RangeResolver]
    trigger: A start bar and a bar count are resolved.
    logic: "start = (startBar - 1) x B and end = (startBar - 1 + barCount) x B, both exact. firstFrame = ceil(start), endFrameExclusive = ceil(end), frameCount = endFrameExclusive - firstFrame. A frame belongs to the range when it is at or after start and strictly before end. 120 quarter-note BPM, 4/4, 48 kHz, bars 5 to 8: firstFrame 384,000, last frame 767,999, endFrameExclusive 768,000."
    violation: Not applicable (inputs validated).
    source: [FR2.1, FR2.2, FR2.3, AC2.1.1, AC2.1.2]

  - id: BR3.2
    statement: Adjacent ranges meet with no gap and no overlap, including when a boundary falls between two frames.
    category: constraint
    applies_to: [RangeResolver]
    trigger: Two ranges that meet are resolved separately and together.
    logic: "Because the end of one range is the start of the next and both use ceil, the exclusive end of bar n equals the first frame of bar n + 1. 128 quarter-note BPM, 4/4, 44,100 Hz: B = 82,687.5, so bar 1 is frames 0 to 82,687 (exclusive end 82,688) and bar 2 is frames 82,688 to 165,374 (exclusive end 165,375); bars 1 and 2 together are frames 0 to 165,374. Frame 82,687 is in bar 1 only and frame 82,688 in bar 2 only. This is a pass or fail check for adjacent queries. The rule decides which whole frames are in a range; it never rounds a musical position (BR5.4)."
    violation: Not applicable.
    source: [FR2.6, FR2.7, AC2.1.4, AC2.1.5]

  - id: BR3.3
    statement: A position and a bar boundary are the same in a one-bar request and in a longer request.
    category: constraint
    applies_to: [RangeResolver, GridGenerator]
    trigger: A bar is asked for alone and as part of a longer range.
    logic: "Bar 5 requested alone and inside bars 5 to 8 has identical positions, coordinates, times and memberships, because every value is computed from the bar's own exact start."
    violation: Not applicable.
    source: [FR2.4, AC2.1.3]

  - id: BR3.4
    statement: There is no separate limit on the sum of the start bar and the bar count; each has its own limit.
    category: policy
    applies_to: [RangeResolver, EngineApi]
    trigger: The largest range is requested.
    logic: "startBar at most 1,000,000 and barCount at most 10,000 (BR1.5), so the largest inclusive end bar is 1,000,000 + 10,000 - 1 = 1,009,999 and the largest exclusive end bar is 1,010,000. A request at both maxima with an empty list of divisions is accepted and returns the 10,000-bar ruler. The sentence of AC1.2.5 about a start bar and bar count whose sum exceeds the limit does not apply because the approved contract defines no such limit (owner decision, FDQ Q6)."
    violation: Not applicable.
    source: [FR1.8, FR2.1, AC1.2.5, FDQ Q6]

  # ---------- BR4 the grid ----------
  - id: BR4.1
    statement: A division is available in a beat span when its step is one frame or more, and unavailable when it is less.
    category: calculation
    applies_to: [GridGenerator]
    trigger: A requested division is considered for a beat span of length L.
    logic: "The step is L / d frames. IF L / d >= 1 (that is d <= L, compared exactly) THEN the division is available in that span; OTHERWISE it is unavailable there, with the reason step-shorter-than-one-frame. Division 24,000 on a 24,000-frame beat has a step of exactly one frame and is available; division 24,001 is unavailable. 7/8 grouped 2+2+3, division 30,000: unavailable in the two 24,000-frame spans (0.8 frames per step) and available in the 36,000-frame span (1.2 frames per step). Division 1 is the span itself."
    violation: Not applicable (unavailability is a result, not an error).
    source: [FR4.1, FR4.4, AC4.1.4, AC4.1.5]

  - id: BR4.2
    statement: The positions of a beat group are one pattern per group size, computed once and merged by exact value.
    category: calculation
    applies_to: [GridGenerator]
    trigger: The grid for a valid request is built.
    logic: "For each distinct group size g, let A(g) be the requested divisions that are available in a span of that size (BR4.1). The pattern of g is the set of fractions j/d, for d in A(g) and j = 0 to d - 1, reduced to lowest terms p/q and merged so that each distinct fraction appears once, in ascending order. Each entry lists every division d in A(g) for which q divides d (that division reaches p/q as j/d), in ascending order. 4/4 with divisions 2, 4, 6: the entry 1/2 names divisions 2, 4 and 6; 1/4 names 4; 1/6 names 6; 1/3 names 6; 2/3 names 6; 3/4 names 4; 5/6 names 6; 0 names 2, 4 and 6. Groups of different sizes can admit different divisions, so each distinct group size has its own pattern. The pattern is built with a k-way merge over at most 64 divisions and never expands a division it could not use."
    violation: Not applicable.
    source: [FR4.2, FR4.3, FR4.7, AC4.1.2, AC4.1.5]

  - id: BR4.3
    statement: A position shared by several requested divisions appears once and names all of them.
    category: constraint
    applies_to: [GridGenerator]
    trigger: Two or more available divisions reach the same exact point.
    logic: "The result holds one position whose divisions list is every available requested division that reaches it, ascending. The half-beat at frame 12,000 of the two-bar viewer request names divisions 2, 4 and 6. Two positions that differ in exact value stay distinct even when a conversion maps them to the same frame address (the tick at frame 3,429 for division 24,000 and one seventh of the beat, 24,000/7 = 3,428 and 4/7 frames, are two positions)."
    violation: Not applicable.
    source: [FR3.3, FR4.3, AC3.1.4, AC4.1.2]

  - id: BR4.4
    statement: The start of a beat span is a position only when at least one requested division is available in that span.
    category: constraint
    applies_to: [GridGenerator]
    trigger: The pattern of a group size is built.
    logic: "The fraction 0 is in the pattern of g exactly when A(g) is not empty, and then it names every division in A(g) (every division starts at the span start). The end of a span is not in its pattern; it is the start of the next span. When no requested division is available in a span, its start is not in positions, and the boundary stays in the ruler (bars and beatSpans are always returned)."
    violation: Not applicable.
    source: [FR4.3, FR4.4, AC4.1.1, AC4.1.4]

  - id: BR4.5
    statement: Asking for the same division twice returns it once, and only the generator removes duplicates.
    category: constraint
    applies_to: [GridGenerator, EngineApi]
    trigger: The divisions of a valid request are prepared.
    logic: "The 64-entry limit (BR1.6) is applied to the divisions as supplied, before duplicates are removed. GridGenerator then treats the list as a set, ascending. Divisions 4, 2, 4 are treated as 2 and 4. EngineApi and the decoder never remove duplicates. A request with 65 entries that reduce to {5, 6} is limit-exceeded (divisions-per-request); the same request with 64 entries is accepted."
    violation: Not applicable (the limit error is BR1.6).
    source: [FR4.5, AC4.1.3]

  - id: BR4.6
    statement: Positions are listed in ascending exact musical order and the same request always gives the same list.
    category: constraint
    applies_to: [GridGenerator, GridContract]
    trigger: A grid is composed.
    logic: "Order by bar, then beat span number, then the exact fraction of the span (ascending). Because span ends belong to the next span, the resulting list is strictly ascending in exact time. Division memberships within a position are ascending. Identical requests under the same version give identical data, in the same order, every time and on every surface."
    violation: Not applicable.
    source: [FR4.7, FR5.2, AC4.1.2, AC5.1.5]

  - id: BR4.7
    statement: Unavailable spans are reported once per division and beat span number and apply to every bar of the range.
    category: calculation
    applies_to: [GridGenerator]
    trigger: The divisions are checked against every beat span of one bar.
    logic: "For every requested division d, ascending, and every beat span number k from 1 to the number of groups, ascending, IF d is not available in span k (BR4.1) THEN add one entry with division d, span k, the reason step-shorter-than-one-frame and framesPerStep L / d as an exact fraction (24,001 on a 24,000-frame beat gives 24000/24001). There are at most 64 x 32 = 2,048 entries however large the range or however empty the positions are. A division that is available in some spans of the bar and unavailable in others has entries only for the spans where it is unavailable."
    violation: Not applicable.
    source: [FR4.4, AC4.1.4, AC4.1.5]

  - id: BR4.8
    statement: An empty list of divisions is valid.
    category: constraint
    applies_to: [GridGenerator, EngineApi]
    trigger: divisions is [].
    logic: "The result holds the range and the full ruler (every bar with its beat spans), with empty positions and empty unavailableSpans. This is also the result at both maximum limits (BR3.4)."
    violation: Not applicable.
    source: [FR4.8, AC4.1.6, AC1.2.5]

  - id: BR4.9
    statement: A request that would produce more than 200,000 distinct positions is refused before the positions are expanded.
    category: constraint
    applies_to: [GridGenerator, EngineApi]
    trigger: The patterns of the distinct group sizes are known, before any bar is expanded.
    logic: "positionsPerBar is the sum over the beat spans of one bar of the size of that group's pattern (BR4.2), and the total is positionsPerBar x barCount. Each distinct pattern is built with a stop. The running total weights every pattern, finished or partly built, by the number of spans of that group size in one bar (4/4 grouped 1+1+1+1 has four spans of one size, so each entry of its pattern counts four times per bar), and as soon as that weighted total times barCount would exceed 200,000 the build stops and the request is refused. IF the total exceeds 200,000 THEN limit-exceeded, limit positions (200000), with the suggestion to ask for a narrower range, fewer subdivision rows or a coarser division. The count includes span starts that are positions and counts a shared position once. The compact frame range and the ruler do not count. No position is allocated for a refused request. A request for a few divisions across the largest range is accepted (division 1 across 10,000 bars of 4/4 gives 40,000 positions); a very fine division is refused (at 120 quarter-note BPM, 4/4 grouped 1+1+1+1 and 96,000 Hz a beat is 48,000 frames, so division 30,000 across 2 bars gives 4 x 30,000 x 2 = 240,000, and across several hundred bars it is refused as soon as the first weighted pattern passes the limit)."
    violation: limit-exceeded, positions, with a suggestion.
    source: [FR4.6, AC4.2.1, AC4.2.2, NFR2]

  - id: BR4.10
    statement: The result places each pattern at every bar's exact offset.
    category: calculation
    applies_to: [GridGenerator]
    trigger: The size check has passed.
    logic: "For bar b, span k of group size g, and pattern entry p/q: the exact time is (b - 1) x B + spanStart(k) + (p/q) x L(g), where spanStart(k) is the sum of the lengths of the earlier spans. The coordinate is bar b, span k and the fraction p/q (reduced, 0/1 for the span start). The pattern itself is not recomputed per bar."
    violation: Not applicable.
    source: [FR3.1, FR2.4, NFR1]

  - id: BR4.11
    statement: A position states its exact coordinate, its exact time, its elapsed time and the frame or frames it touches.
    category: calculation
    applies_to: [GridGenerator, GridContract]
    trigger: A position is composed.
    logic: "time is the exact time as a frame (the floor) plus a remainder in [0, 1). elapsedSeconds is exactly time / sampleRate as a fraction. frames holds the one frame when the remainder is 0, and otherwise the frame before and the frame after (floor and floor + 1); a position between two frames is never replaced by a rounded frame. 120 quarter-note BPM, 4/4, 48 kHz: the half-beat of the first beat is at 1/4 second and exactly on frame 12,000; one seventh of the beat is 24,000/7 frames, between frames 3,428 and 3,429."
    violation: Not applicable.
    source: [FR3.1, FR3.2, FR3.3, AC3.1.2, AC3.1.3, AC3.1.4]

  - id: BR4.12
    statement: Only when frame rounding is requested does every position and ruler boundary carry the nearest whole frame.
    category: calculation
    applies_to: [GridGenerator, ExactArithmetic, GridContract]
    trigger: The request has frameRounding nearest.
    logic: "nearestFrame is the nearest whole frame to the exact time, with an exact half going to the later frame: 82,687.5 gives 82,688; 24,000/7 gives 3,429; 4,134 and 3/8 gives 4,134. It is added to every position and to the start and end points of every bar and beat span in the ruler, and it changes nothing else: coordinate, time, frames, divisions and range are the same as without it. Without the option the field is omitted everywhere. A request with the option and the same request without it are two separate cases, in the tests and in the compatibility check."
    violation: Not applicable.
    source: [FR3.4, FR5.3, AC3.1.3, AC1.1.1]

  # ---------- BR5 exact arithmetic ----------
  - id: BR5.1
    statement: Exact operations reduce common factors before they multiply.
    category: calculation
    applies_to: [ExactArithmetic]
    trigger: Two ExactFractions are multiplied, divided or compared.
    logic: "A product a/b x c/d is computed as (a/g1 x c/g2) / (b/g2 x d/g1) with g1 = gcd(a, d) and g2 = gcd(c, b), so the result is already in lowest terms and fits whenever the reduced result fits. Division multiplies by the reciprocal the same way. The sum of a/b and c/d uses the common divisor g = gcd(b, d) and then a final reduction. Comparison is by exact cross-multiplication in a wide form."
    violation: Not applicable.
    source: [NFR1, FDQ Q1]

  - id: BR5.2
    statement: An intermediate that does not fit the checked 128-bit path is computed in a wider form, and the result is still exact.
    category: calculation
    applies_to: [ExactArithmetic]
    trigger: A checked 128-bit step overflows.
    logic: "The 128-bit checked path is tried first. IF a step overflows THEN the operation is repeated with a big-integer crate, which is confined to the exact-arithmetic module of the engine (the crate is chosen in NFR Requirements: open source, maintained, permissively licensed, able to build for WebAssembly, and subject to the project rule against paid or closed-source dependencies), and the result is reduced. The wider form is an internal detail: no other component and no public type exposes it. The performance impact of the fallback is measured and recorded as a baseline."
    violation: Not applicable.
    source: [NFR1, FDQ Q1]

  - id: BR5.3
    statement: The exact bound 2^127 - 1 applies to the reduced result, and only to it.
    category: constraint
    applies_to: [ExactArithmetic, EngineApi]
    trigger: An ExactFraction result is produced.
    logic: "IF a reduced numerator or denominator of the result is above 2^127 - 1 THEN the operation fails with an overflow error that EngineApi maps to unrepresentable-value (exact-value-bound, exact-integer-magnitude). A result whose reduced parts fit is kept even when an intermediate product was larger. Required tests at the exact-value layer: (a) a wide intermediate that reduces to a valid result is kept; (b) a reduced result that really exceeds the bound is refused; (c) results exactly at the bound are kept and one beyond it is refused. EngineApi's mapping is tested by supplying a boundary error to it."
    violation: unrepresentable-value.
    source: [FR1.7, FR1.8, NFR1, FDQ Q1]

  - id: BR5.4
    statement: Rounding to the nearest frame is a conversion for a single position and is separate from range membership.
    category: calculation
    applies_to: [ExactArithmetic]
    trigger: nearestFrame is computed (BR4.12).
    logic: "nearest(x) is floor(x + 1/2) for a non-negative exact x, so an exact half goes to the later frame. The range rule ceil(start) (BR3.1) is a different rule and is never replaced by it."
    violation: Not applicable.
    source: [FR3.4, FR2.7, AC2.1.4]

  - id: BR5.5
    statement: No musical or sample position is ever held as a floating-point number, and no unsafe code is used in the engine or the contract.
    category: constraint
    applies_to: [ExactArithmetic, TimelineDefinition, RangeResolver, GridGenerator, EngineApi, GridContract]
    trigger: Always.
    logic: "Every tempo, length, position and time is an ExactFraction. The lint that denies floating-point arithmetic stays on for the engine and the contract, and both crates keep forbidding unsafe code in their own source. A third-party crate used inside the exact-arithmetic module does not change this."
    violation: The lint or the compiler refuses the code.
    source: [NFR1, NFR10]

  # ---------- BR6 the entry point, the contract and U1 compatibility ----------
  - id: BR6.1
    statement: Every valid request is supported, and not-yet-supported is no longer returned.
    category: policy
    applies_to: [EngineApi]
    trigger: A request has passed BR1.1 to BR1.6 and the derived-value checks.
    logic: "EngineApi no longer recognizes two cases. It builds the timeline, the range and the grid for the request as it is and returns the result. The step 5b narrow limit checks of U1 are replaced by the same two limits inside BR1.2 and BR1.6, in the same order for the fields they cover. A request that U1 answered not-yet-supported is now answered with a result or with a validation error; a not-yet-supported fixture recorded in U1 may be superseded."
    violation: Not applicable.
    source: [FR5.2, UW U2]

  - id: BR6.2
    statement: Exactly one error is returned, the first problem found, and no partial result is ever returned.
    category: policy
    applies_to: [EngineApi, GridContract]
    trigger: A request is invalid.
    logic: "The checks run in the contract's order: size, UTF-8, JSON including repeated keys and the 64-level nesting limit, root object, version, unknown fields, the shape of each field, then BR1.1 (field values), then derived values (BR2.5), then the result size (BR4.9). The same bad request always gives the same error. A tempo of abc is invalid-field (tempo-text) from U2; a request with both a bad tempo and a bad sample rate reports the tempo."
    violation: One ContractError.
    source: [FR1.7, NFR10, AC1.2.1]

  - id: BR6.3
    statement: The public vocabulary is complete for the whole validation order and every message is plain language.
    category: policy
    applies_to: [GridContract]
    trigger: An error is built.
    logic: "The messages added in U2 use the same label function U1's build already has (the request path with its first letter capitalized and an index kept: Tempo value, Tempo note, Meter numerator, Meter denominator, Beat grouping, Beat grouping[1], Sample rate, Start bar, Bar count, Divisions, Divisions[2], Frame rounding) and the contract's own example wording where the contract gives one, so the texts are one-to-one with the contract and with U1's label function; the viewer shows the message first and the code second: tempo-text 'Tempo must be written as digits with an optional decimal point and digits, such as 120 or 133.3.'; greater-than-zero 'Tempo must be greater than zero.'; allowed-value '{Label} must be one of {the allowed values}.' (Tempo note: whole, half, quarter, eighth, sixteenth or thirty-second; Meter denominator: 1, 2, 4, 8, 16 or 32; Frame rounding: nearest); allowed-range 'Meter numerator must be from 1 to 32.'; grouping-sum 'Beat grouping must add up to the meter numerator, {numerator}, with every part 1 or more.'; positive-whole-number '{Label} must be a whole number of 1 or more.' and, for a beat grouping entry, the contract's 'Each beat grouping entry must be a whole number of 1 or more.'; each field limit '{Label} is above the limit of {value}.' (Sample rate, Start bar, Bar count, Divisions[i]); positions the contract's 'This request would produce more than 200000 positions.' with the suggestion 'Use a narrower range, fewer subdivision rows or a coarser division.'. The unrepresentable-value text and the other U1 texts are unchanged. Every limit name in the contract's limits table is returned by at least one request, and the rule names not-yet-supported and first-slice-subset are kept as reserved. Documentation criteria: AC5.1.3 (the contract defines musical coordinates, sample addresses, range boundaries including the exclusive end, and division membership) is satisfied by the contract summary's sections 'What each position and field means' and the schema, and AC5.1.4 (the version policy) by the policy in BR1.8 written into the contract summary; a documentation test asserts that the contract summary contains each named section and the policy sentence."
    violation: Not applicable.
    source: [FR1.7, FR5.3, FR5.5, AC1.2.1, AC1.2.2, AC1.2.3, AC1.2.4, AC4.2.1, AC5.1.3, AC5.1.4]

  - id: BR6.4
    statement: Every request that U1 accepted gets the same result from U2.
    category: constraint
    applies_to: [EngineApi, GridContract, GridGenerator]
    trigger: A request that U1 answers with a result is sent to U2.
    logic: "U1 answered a request with a result only when it was one of two cases: 120 quarter-note BPM (not dotted), 4/4 grouped 1+1+1+1, 48,000 Hz, start bar 1, and either one bar with the divisions {5, 6} or two bars with {2, 3, 4, 5, 6}, with frameRounding absent or 'nearest'. The tempo is read as 120 when its whole digits, with leading zeros removed, are 120 and every decimal digit is zero (so 120, 0120, 000120, 120.0 and 120.000000 are the same tempo; the digit limits of 6 and 6 still apply). The divisions are compared as a set, so any order and any repeats up to 64 entries give the same case; a dot written as false is the same as omitted. None of these spellings appears in the result, so U2 returns for each the same result as for the canonical request. The two cases also differ with and without frameRounding, which adds nearestFrame, so the rounded and unrounded requests are separate cases with separate results."
    violation: A difference is a defect in U2, found by the compatibility check (BR6.5).
    source: [FR5.2, UW U2, US U1-to-U2]

  - id: BR6.5
    statement: The compatibility with U1 is checked against what the U1 build actually returned, observed before the engine is changed.
    category: policy
    applies_to: [EngineApi, GridContract]
    trigger: Code Generation of U2 begins, before any change to the engine, and again in every later run of the check script.
    logic: "STEP 1, before any change at all to the engine or the contract crates, on a clean checkout of the verified main at 17bf5b0 (the first work item of Code Generation, ahead of the exact-arithmetic changes): a reproducible generator (fixed seed, no new dependency) lists equivalent requests for each case, with rounding omitted and with frameRounding nearest kept as separate groups, covering tempo spellings (BR6.4), the dot omitted and written false, frameRounding omitted, division order and repeats up to the 64-entry boundary (64 accepted, 65 refused), and the other fields written explicitly. Each is run through the U1 build and the observed answers are recorded in the project (the four success fixtures in fixtures/grid are the observed canonical answers; fixtures/compat records the observed answer text of each generated group and the generator's identity). Exhaustive enumeration of division sequences up to 64 entries is not practical, so the generator samples order and repetition systematically and by seed, and the documented rule BR6.4 explains why every accepted variant reduces to the same two cases. STEP 2, in U2: the four success fixtures must still pass unchanged and are frozen (a digest list in fixtures/compat makes any edit to them fail a test); both limit regressions (tempo 0000000120, and 65 division entries reducing to {5, 6}, both limit-exceeded) and the nesting-depth fixtures stay as raw-input cases outside the viewer's recorded-response lookup and must give the same errors; a generated test regenerates the variants and checks that U2's answer for each equals the observed U1 answer, and that normalization (BR6.4) holds. U1's two not-yet-supported raw fixtures are superseded by BR6.1: not-yet-supported-tempo-121 (tempo 121, otherwise the reference settings) now returns a grid result, and not-yet-supported-frame-rounding-floor (frameRounding floor) now returns invalid-field with rule allowed-value on frameRounding; the fixtures are replaced by cases with the new expected outcomes (the exact names are chosen in Code Generation) and the existing tests that assert the old outcome are updated for expected values only: the CLI agreement test, the CLI runner test and the bridge test (crates/timetravel-cli/tests/agreement.rs, crates/timetravel-cli/src/runner.rs, crates/timetravel-bridge/src/lib.rs) and the engine tests and fixtures test (crates/timetravel-engine/tests/api.rs, tests/fixtures.rs). These are the only edits U2 makes to the CLI and bridge crates: expected values in existing tests, no new feature (the complete CLI and bridge error paths are U3's). Tests that build a not-yet-supported error through its constructor (the contract decoder and fixture-format tests and the viewer-core tests) stay valid, because the code remains in the vocabulary. The test fails with the first differing request."
    violation: A failing test blocks the Bolt.
    source: [FR5.2, UW U2, FDQ Q5]

  - id: BR6.6
    statement: The engine never depends on the contract, and EngineApi is the only place that maps between them.
    category: constraint
    applies_to: [EngineApi, ExactArithmetic, TimelineDefinition, RangeResolver, GridGenerator, GridContract]
    trigger: Always.
    logic: "The engine's blocks work on their own model and know nothing of the wire request, the result or the contract's errors. EngineApi translates in both directions, supplies the documented limits to the checks that enforce them, and maps the engine's failures to contract errors. The contract crate does not depend on the engine."
    violation: A compile-time dependency cycle or a failing architecture test.
    source: [CMP ADR-001, CMP ADR-002, UW U2]
```

## Rules summary

| Group | Rules | What they decide |
|-------|-------|------------------|
| BR1 Field validation | BR1.1 to BR1.8 | One fixed order, first problem wins; tempo text and its digit counts as supplied; allowed notes, meters and rounding; beat grouping entries first, then the sum; whole numbers and their limits; divisions (count first, then each); one rule set for typed and decoded requests; version `0.1` only and the version policy |
| BR2 The timeline | BR2.1 to BR2.5 | Exact counted-note values; the length of one denominator note, the beat spans and the bar; bar 1 at the origin; the exact bound on derived values |
| BR3 The range | BR3.1 to BR3.4 | Half-open range from `ceil`; adjacent ranges with no gap or overlap; the same bar alone or in a longer range; no separate start-plus-count limit (inclusive end bar 1,009,999, exclusive 1,010,000) |
| BR4 The grid | BR4.1 to BR4.12 | Availability (step of one frame or more); one pattern per group size; shared positions; span starts only when a division is available; duplicates removed once; ascending order; unavailable spans once per division and span; the empty list; the 200,000 guard before expansion; placing patterns at each bar's offset; the fields of a position; opt-in nearest frame |
| BR5 Exact arithmetic | BR5.1 to BR5.5 | Reduce before multiplying; a wide fallback for large intermediates; the bound applies to the reduced result; nearest frame separate from range membership; no floats, no unsafe |
| BR6 Entry point and compatibility | BR6.1 to BR6.6 | Every valid request supported; one error, fixed order; complete vocabulary and messages; every request U1 accepted gets the same result; compatibility observed on the U1 build before any change; the engine never depends on the contract |

Notable readings of the acceptance criteria: AC5.1.2 says version 99 lists the supported versions; under the approved contract '99' is malformed (invalid-field, version-format) and '99.0' is well formed but unsupported (unsupported-version listing 0.1), and both are tested; the sum-of-start-bar-and-bar-count sentence of AC1.2.5 is not applicable (BR3.4).

## Assumptions & Open Questions

- The big-integer crate (BR5.2) is chosen in NFR Requirements; this design does not name one. [FDQ Q1]
- The pattern for a group size is built once per distinct size; the bound on its size comes from BR4.9. The exact merge structure (a heap over at most 64 divisions) is an implementation detail for Code Generation. [assumption]
- The order of the entries in `unavailableSpans` (ascending division, then span number) is not stated in the contract; this design fixes it so that results are deterministic, and the contract summary is updated with it. [assumption]
- The bar-count limit N of the viewer stays open for browser design and is not part of U2. [REQ]
