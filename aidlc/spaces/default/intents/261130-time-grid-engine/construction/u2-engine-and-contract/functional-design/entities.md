# Entities — u2-engine-and-contract

The logical model for Bolt 2, the complete engine and the complete public contract. It extends the model U1 used (`../../u1-walking-skeleton/functional-design/entities.md`) and does not replace it: the same result model, the same positions and the same exact fractions, now for every valid request. It names the things the engine works with and how they relate, without choosing programming-language types. The one entity U1 had that U2 removes is `SupportedCase` (the recognition of two requests): every valid request is supported (rule BR6.1).

## Sources

- **UW** `../../../inception/units-generation/unit-of-work.md` (U2 and its responsibilities) and the story map; **CMP** `../../../inception/domain-design/components.md` (the entity table); **CS** `../../../inception/contract-design/contract-summary.md` (the messages, the limits and the vocabulary); **REQ** `../../../inception/requirements-analysis/requirements.md`.
- **FDQ** `functional-design-questions.md` (Q1 to Q6, confirmed); **U1** `../../u1-walking-skeleton/functional-design/entities.md`.

```yaml
# source-of-truth: the entity model for u2-engine-and-contract
entities:
  - name: ExactFraction
    description: A rational number kept exactly as a numerator over a positive denominator in lowest terms. Every musical length, position and elapsed time is one of these; nothing is a floating-point number.
    owner: ExactArithmetic
    attributes:
      - { name: numerator, type: whole number, required: true, constraints: "reduced magnitude at most 2^127 - 1" }
      - { name: denominator, type: whole number, required: true, constraints: "greater than 0; lowest terms; zero is 0/1; at most 2^127 - 1" }
    constraints:
      - "Equal fractions have equal reduced pairs."
      - "The bound applies to the reduced result only. An intermediate product or sum may be larger and is computed in a wider internal form (rules BR5.1 to BR5.3); the wider form is never visible outside the exact-arithmetic module."
      - "A reduced result above the bound is refused as unrepresentable-value and is never rounded."
    relationships: []

  - name: FramePosition
    description: A point on the timeline in sample frames, a whole-frame address (the floor) plus an exact remainder of one frame.
    owner: ExactArithmetic (meaning); GridContract (public expression)
    attributes:
      - { name: frame, type: whole number, required: true, constraints: "0 or more" }
      - { name: remainder, type: ExactFraction, required: true, constraints: "at least 0 and less than 1" }
    constraints:
      - "frame + remainder is the exact position in frames; a position on a frame has remainder 0/1."
      - "frames lists the one frame when the remainder is 0, otherwise the frame before and the frame after."
      - "nearestFrame is floor(x + 1/2), an exact half going to the later frame, and exists only on request."
    relationships:
      - { to: ExactFraction, kind: has, cardinality: "1" }

  - name: CountedNote
    description: The note value a tempo counts, with an optional single dot.
    owner: TimelineDefinition
    attributes:
      - { name: note, type: text, required: true, allowed: [whole, half, quarter, eighth, sixteenth, thirty-second] }
      - { name: dotted, type: true or false, required: false, defaults: "false" }
    constraints:
      - "Value as a fraction of a whole note: 1, 1/2, 1/4, 1/8, 1/16, 1/32; times 3/2 when dotted (rule BR2.1)."
    relationships: []

  - name: Timeline
    description: The musical definition of time for one request: one tempo, one meter with its beat grouping, one sample rate, for the whole timeline. Bar 1, beat 1 is the origin (time 0, frame 0).
    owner: TimelineDefinition
    attributes:
      - { name: tempo, type: ExactFraction, required: true, constraints: "counted notes per minute; read exactly from decimal text; greater than 0" }
      - { name: countedNote, type: CountedNote, required: true }
      - { name: numerator, type: whole number, required: true, min: 1, max: 32 }
      - { name: denominator, type: whole number, required: true, allowed: [1, 2, 4, 8, 16, 32] }
      - { name: beatGrouping, type: list of whole numbers, required: true, constraints: "each 1 or more; the sum equals the numerator; not empty" }
      - { name: sampleRate, type: whole number, required: true, min: 1, max: 1000000, notes: "frames per second" }
      - { name: denominatorNoteFrames, type: ExactFraction, required: true, constraints: "derived: u = 60 x sampleRate / (tempo x counted note value x denominator) (rule BR2.2)" }
      - { name: barFrames, type: ExactFraction, required: true, constraints: "derived: numerator x u" }
    constraints:
      - "One tempo, one meter and one sample rate apply to the whole timeline; every bar has the same beat spans."
    relationships:
      - { to: CountedNote, kind: has, cardinality: "1" }
      - { to: BeatGroup, kind: has, cardinality: "1..32, in order" }

  - name: BeatGroup
    description: One group of the beat grouping. It is a beat span for subdivision.
    owner: TimelineDefinition
    attributes:
      - { name: number, type: whole number, required: true, constraints: "1 to the number of groups; counts within a bar" }
      - { name: size, type: whole number, required: true, constraints: "denominator notes in the group" }
      - { name: length, type: ExactFraction, required: true, constraints: "L(g) = size x u frames (rule BR2.3)" }
      - { name: offset, type: ExactFraction, required: true, constraints: "start of the group from the start of the bar" }
    constraints:
      - "Groups of the same size have the same length in every bar."
    relationships:
      - { to: Timeline, kind: belongs-to, cardinality: "1" }

  - name: Bar
    description: One bar of the requested range with its exact start and end and its beat spans.
    owner: RangeResolver
    attributes:
      - { name: bar, type: whole number, required: true, min: 1 }
      - { name: start, type: FramePosition, required: true, constraints: "(bar - 1) x barFrames" }
      - { name: end, type: FramePosition, required: true, constraints: "bar x barFrames; equals the start of the next bar" }
      - { name: beatSpans, type: list of BeatSpan, required: true, constraints: "one per group, in order, at most 32" }
    constraints:
      - "Present in the result for every bar of the range, even when no division is requested."
    relationships:
      - { to: BeatSpan, kind: has, cardinality: "1..32" }

  - name: BeatSpan
    description: One beat group of one bar, with its exact start and end.
    owner: RangeResolver
    attributes:
      - { name: span, type: whole number, required: true, min: 1 }
      - { name: start, type: FramePosition, required: true }
      - { name: end, type: FramePosition, required: true, constraints: "belongs to the next span" }
    constraints:
      - "nearestFrame is present on start and end only when frame rounding was requested."
    relationships:
      - { to: BeatGroup, kind: instance-of, cardinality: "1" }

  - name: BarRange
    description: The requested range of whole bars, half-open in exact frame coordinates.
    owner: RangeResolver
    attributes:
      - { name: startBar, type: whole number, required: true, min: 1, max: 1000000 }
      - { name: barCount, type: whole number, required: true, min: 1, max: 10000 }
      - { name: firstFrame, type: whole number, required: true, constraints: "ceil(start)" }
      - { name: endFrameExclusive, type: whole number, required: true, constraints: "ceil(end)" }
      - { name: frameCount, type: whole number, required: true, constraints: "endFrameExclusive - firstFrame" }
    constraints:
      - "Adjacent ranges meet with no gap and no overlap. Largest inclusive end bar 1,009,999; largest exclusive end bar 1,010,000 (rule BR3.4)."
    relationships:
      - { to: Bar, kind: has, cardinality: "1..10000, in order" }

  - name: Division
    description: A whole number that splits a beat span into that many equal parts. Division 1 is the span itself.
    owner: GridGenerator
    attributes:
      - { name: value, type: whole number, required: true, min: 1, max: 1000000 }
    constraints:
      - "At most 64 are supplied, counted before duplicates are removed; the generator treats the list as a set, ascending (rule BR4.5)."
      - "Available in a span when the span length divided by the division is one frame or more; otherwise unavailable there (rule BR4.1)."
    relationships: []

  - name: PatternEntry
    description: One distinct position inside a beat span of one group size, as a reduced fraction of the span and the divisions that reach it.
    owner: GridGenerator
    attributes:
      - { name: fraction, type: ExactFraction, required: true, constraints: "p/q in lowest terms, at least 0 and less than 1; 0/1 is the span start" }
      - { name: divisions, type: list of Division, required: true, constraints: "every available requested division whose value is a multiple of q, ascending" }
    constraints:
      - "A pattern is built once per distinct group size and reused at every bar's exact offset (rules BR4.2, BR4.10)."
      - "The span start is an entry only when at least one requested division is available in a span of that size (rule BR4.4)."
    relationships:
      - { to: Division, kind: lists, cardinality: "1..64" }

  - name: GridPosition
    description: One tick of the result: an exact coordinate and time, shared by every requested division that reaches it.
    owner: GridGenerator
    attributes:
      - { name: coordinate, type: "bar, span and fraction of the span", required: true }
      - { name: time, type: FramePosition, required: true, constraints: "(bar - 1) x barFrames + span offset + fraction x span length" }
      - { name: elapsedSeconds, type: ExactFraction, required: true, constraints: "exactly time / sampleRate" }
      - { name: frames, type: list of whole numbers, required: true, constraints: "one frame, or the frame before and the frame after" }
      - { name: divisions, type: list of Division, required: true, constraints: "ascending" }
      - { name: nearestFrame, type: whole number, required: false, constraints: "only when frame rounding was requested" }
    constraints:
      - "Positions are listed in strictly ascending exact time, each once (rule BR4.6). At most 200,000 are listed (rule BR4.9)."
      - "Two positions that differ in exact value stay distinct even when they map to the same frame address (rule BR4.3)."
    relationships:
      - { to: PatternEntry, kind: derived-from, cardinality: "1" }
      - { to: Bar, kind: belongs-to, cardinality: "1" }

  - name: UnavailableSpan
    description: A report that a division cannot be placed in a beat span, because its step is under one frame there.
    owner: GridGenerator
    attributes:
      - { name: division, type: whole number, required: true }
      - { name: span, type: whole number, required: true, constraints: "beat group number within a bar" }
      - { name: reason, type: text, required: true, allowed: [step-shorter-than-one-frame] }
      - { name: framesPerStep, type: ExactFraction, required: true, constraints: "span length / division, under 1" }
    constraints:
      - "One entry per requested division and beat group number, applying to that group in every bar of the range; at most 64 x 32 = 2,048 entries; listed by ascending division, then span (rule BR4.7)."
    relationships:
      - { to: Division, kind: about, cardinality: "1" }

  - name: Grid
    description: The result of the engine for one request, before it is translated to the contract.
    owner: GridGenerator
    attributes:
      - { name: range, type: BarRange, required: true }
      - { name: positions, type: list of GridPosition, required: true }
      - { name: unavailableSpans, type: list of UnavailableSpan, required: true }
    constraints:
      - "Identical requests give identical grids, in the same order."
    relationships:
      - { to: BarRange, kind: has, cardinality: "1" }
      - { to: GridPosition, kind: has, cardinality: "0..200000" }
      - { to: UnavailableSpan, kind: has, cardinality: "0..2048" }

  - name: GridRequest
    description: The question a caller asks, either decoded from JSON or built directly in Rust (typed). Both forms mean the same and are validated by the same rules (rule BR1.7).
    owner: GridContract
    attributes:
      - { name: version, type: text, required: true, allowed: ["0.1"] }
      - { name: tempo, type: "exact decimal text and a CountedNote", required: true, constraints: "text: digits with an optional decimal point and digits, at most 6 before and 6 after, greater than 0; the typed form keeps the text" }
      - { name: meter, type: "numerator and denominator", required: true }
      - { name: beatGrouping, type: list of whole numbers, required: true }
      - { name: sampleRate, type: whole number, required: true, max: 1000000 }
      - { name: startBar, type: whole number, required: true, max: 1000000 }
      - { name: barCount, type: whole number, required: true, max: 10000 }
      - { name: divisions, type: list of whole numbers, required: true, constraints: "at most 64 entries as supplied; an empty list is valid" }
      - { name: frameRounding, type: text, required: false, allowed: [nearest] }
    constraints:
      - "Typed form: a separate public type whose whole numbers are bounded unsigned integers and whose counted note and rounding are enumerations; the tempo is its text. EngineApi converts it once into the internal form, which is the exact-integer form the shared decoder produces (rule BR1.7). A decoded integer is held exactly until its limit check."
      - "The request is validated in the contract's fixed order and the first problem is the one error returned (rule BR6.2)."
    relationships:
      - { to: Timeline, kind: defines, cardinality: "1" }
      - { to: BarRange, kind: asks-for, cardinality: "1" }
      - { to: Division, kind: asks-for, cardinality: "0..64" }

  - name: GridResult
    description: The contract's answer to a valid request.
    owner: GridContract
    attributes:
      - { name: kind, type: text, required: true, allowed: [grid-result] }
      - { name: version, type: text, required: true, allowed: ["0.1"] }
      - { name: range, type: BarRange, required: true }
      - { name: bars, type: list of Bar, required: true, constraints: "the ruler; always returned, one entry per bar" }
      - { name: positions, type: list of GridPosition, required: true }
      - { name: unavailableSpans, type: list of UnavailableSpan, required: true }
    constraints:
      - "Open for callers: unknown result fields are ignored."
    relationships:
      - { to: Grid, kind: encodes, cardinality: "1" }

  - name: ContractError
    description: The contract's answer to an invalid request. Exactly one, the first problem found.
    owner: GridContract
    attributes:
      - { name: kind, type: text, required: true, allowed: [error] }
      - { name: version, type: text, required: true, constraints: "the requested version when it is supported, otherwise the highest supported version (0.1)" }
      - { name: requestedVersion, type: text, required: false, constraints: "present whenever the requested version can be read as a string" }
      - { name: code, type: text, required: true, allowed: [malformed-request, invalid-field, unsupported-version, limit-exceeded, unrepresentable-value, not-yet-supported, internal-failure], notes: "not-yet-supported is reserved and never returned by U2" }
      - { name: message, type: text, required: true, constraints: "plain language, shown first" }
      - { name: field, type: text, required: false }
      - { name: rule, type: text, required: false }
      - { name: limit, type: "name and decimal string value", required: false }
      - { name: suggestion, type: text, required: false, constraints: "for the positions limit" }
      - { name: supportedVersions, type: list of text, required: false }
    constraints:
      - "No partial result accompanies an error."
    relationships: []

  - name: Limit
    description: A documented public limit. A value at the limit is accepted and one beyond it is refused.
    owner: GridContract
    attributes:
      - { name: name, type: text, required: true, allowed: [request-bytes, json-nesting-depth, tempo-whole-digits, tempo-decimal-digits, sample-rate, start-bar, bar-count, division, divisions-per-request, positions, exact-integer-magnitude] }
      - { name: value, type: whole number, required: true }
    constraints:
      - "Values: 1,048,576; 64; 6; 6; 1,000,000; 1,000,000; 10,000; 1,000,000; 64; 200,000; 2^127 - 1. exact-integer-magnitude is reported as unrepresentable-value, the others as limit-exceeded."
    relationships: []

  - name: CompatibilityCase
    description: One U1 request group used to prove that U2 answers every request U1 accepted with the same result. It exists in the tests and fixtures, not in the engine.
    owner: EngineApi (verified by U2's tests)
    attributes:
      - { name: group, type: text, required: true, allowed: ["one-bar", "one-bar-nearest", "two-bar", "two-bar-nearest"] }
      - { name: observedU1Result, type: text, required: true, constraints: "recorded from the U1 build at 17bf5b0 before the engine was changed" }
      - { name: variants, type: "generated requests", required: true, constraints: "tempo spellings, dot omitted or false, division order and repeats up to the 64-entry boundary (rule BR6.5)" }
    constraints:
      - "The four success fixtures are frozen; the limit regressions and the nesting-depth fixtures stay as raw-input cases outside the viewer's recorded-response lookup."
    relationships:
      - { to: GridRequest, kind: contains, cardinality: "many" }
```

## Entity summary

The engine entities are the ones U1 built (exact fractions, frame positions, timeline, bars, spans, range, positions) made general, plus three U2 additions: `CountedNote` (every counted note and the dot), `PatternEntry` (one pattern per beat-group size, reused at every bar's offset) and `UnavailableSpan` as a full result entity. The contract entities (`GridRequest`, `GridResult`, `ContractError`, `Limit`) are the ones the contract defines, now complete for the whole validation order. `SupportedCase` is gone. `CompatibilityCase` is a test concept that carries the proof that nothing U1 accepted has changed.
