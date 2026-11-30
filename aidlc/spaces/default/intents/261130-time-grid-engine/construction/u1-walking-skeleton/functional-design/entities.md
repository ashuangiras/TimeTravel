# Entities — u1-walking-skeleton

This is the logical model for the walking skeleton (Bolt 1, unit U1). It names the things the skeleton works with and how they relate, without choosing any programming-language types. The terms follow the approved vocabulary: a **BeatSpan** is the stretch of the bar that one beat group covers, a **Division** is the number of equal parts a BeatSpan is split into, a **Row** is the viewer's display of one division, and a **position** is an exact point on the timeline. U1 handles two requests at 120 quarter-note BPM, 4/4 grouped 1+1+1+1 and 48 kHz (one bar with divisions 5 and 6; two bars with divisions 2 to 6); the model is written so that U2 widens it without changing it.

## Sources

- **UW** the unit: `../../../inception/units-generation/unit-of-work.md` (the `unit-of-work` artifact) and its story map `unit-of-work-story-map.md`.
- **CMP** the component catalogue and its entity table: `../../../inception/domain-design/components.md` (the `components` artifact).
- **CS** the contract: `../../../inception/contract-design/contract-summary.md` (the `contract-summary` artifact); **REQ** the requirements: `../../../inception/requirements-analysis/requirements.md` (the `requirements` artifact); **US** the stories: `../../../inception/user-stories/stories.md`.
- **FDQ** the answered questions: `functional-design-questions.md` (Q1 to Q5 and the confirmed summary).

```yaml
# source-of-truth: the entity model for u1-walking-skeleton
entities:
  - name: ExactFraction
    description: A rational number kept exactly as a numerator over a positive denominator in lowest terms. Every musical position and elapsed time is built from these; nothing is held as a floating-point number.
    owner: ExactArithmetic
    attributes:
      - { name: numerator, type: whole number (exact, unbounded in the model), required: true, constraints: "magnitude at most 2^127 - 1 where it crosses the public contract" }
      - { name: denominator, type: whole number, required: true, constraints: "greater than 0; the pair is in lowest terms; zero is 0/1" }
    constraints:
      - "Two fractions are equal exactly when their reduced pairs are equal."
      - "Any operation that would exceed the representation bound is refused as unrepresentable-value and is never rounded."
    relationships: []

  - name: FramePosition
    description: A point on the timeline in sample frames, written as a whole-frame address (the floor) plus a leftover exact fraction of one frame.
    owner: ExactArithmetic (meaning); GridContract (public expression)
    attributes:
      - { name: frame, type: whole number, required: true, constraints: "0 or more" }
      - { name: remainder, type: ExactFraction, required: true, constraints: "at least 0 and less than 1" }
    constraints:
      - "The position in frames is frame + remainder; a position on a frame has remainder 0/1."
    relationships:
      - { to: ExactFraction, kind: has, cardinality: "1" }

  - name: SupportedCase
    description: One of the two requests U1 answers. It exists only in the first slice and U2 removes it. It is a logical concept that EngineApi holds through its recognition rule (BR2.1) and is not an entity of the component catalogue, because it disappears with U2.
    owner: EngineApi
    attributes:
      - { name: name, type: text, required: true, allowed: [one-bar-5-6, two-bar-2-6] }
      - { name: barCount, type: whole number, required: true, allowed: [1, 2] }
      - { name: divisions, type: set of Division, required: true, allowed: ["{5, 6} for one bar", "{2, 3, 4, 5, 6} for two bars"] }
    constraints:
      - "Both cases fix the tempo at exactly 120 quarter-note BPM (not dotted), the meter at 4/4, the grouping at 1+1+1+1, the sample rate at 48,000 Hz and the start bar at 1."
      - "The optional frameRounding value 'nearest' may accompany either case; it does not change which case a request is."
      - "Divisions are compared as a set after duplicates are removed, but only after the 64-entry limit has been applied to the supplied list. This comparison only recognizes the case; it does not change the request. GridGenerator alone deduplicates divisions when it builds a result."
    relationships:
      - { to: GridRequest, kind: recognizes, cardinality: "0..1 per request" }

  - name: Timeline
    description: The musical definition of time for one request, with one tempo, one meter with its beat grouping and one sample rate, applying to the whole timeline. Bar 1, beat 1 is the origin (time 0, frame 0).
    owner: TimelineDefinition
    attributes:
      - { name: tempo, type: ExactFraction, required: true, constraints: "quarter notes per minute; for U1 exactly 120" }
      - { name: countedNote, type: text, required: true, allowed: [quarter] , notes: "U2 adds whole, half, eighth, sixteenth, thirty-second and one dot" }
      - { name: meter, type: pair of whole numbers, required: true, allowed: ["4/4 in U1"] }
      - { name: beatGrouping, type: list of whole numbers, required: true, allowed: ["[1, 1, 1, 1] in U1"] }
      - { name: sampleRate, type: whole number, required: true, allowed: [48000], notes: "frames per second" }
    constraints:
      - "A Timeline is built only after the request has been recognized as a SupportedCase."
      - "Beat lengths in frames are computed exactly from these inputs (a quarter note is 60 x sampleRate / tempo frames, which is 24,000 at the U1 settings); no length is a stored constant."
    relationships:
      - { to: BeatGroup, kind: defines, cardinality: "1..many" }

  - name: BeatGroup
    description: One beat group of the meter, with its length in frames. It is the definition of a stretch of a bar and has no position of its own.
    owner: TimelineDefinition
    attributes:
      - { name: span, type: whole number, required: true, constraints: "1 or more; the beat-group number within a bar" }
      - { name: lengthFrames, type: ExactFraction, required: true }
    constraints:
      - "The group lengths of a bar add up to the bar's length, and every bar has the same groups."
      - "In U1 there are four groups of one beat each, 24,000 frames long."
    relationships: []

  - name: BeatSpan
    description: A beat group placed in one bar, with its start and end. It is what a division splits into equal parts. The range resolver produces it when it lists a bar, from the beat groups of the timeline.
    owner: RangeResolver
    attributes:
      - { name: bar, type: whole number, required: true, constraints: "1 or more" }
      - { name: span, type: whole number, required: true, constraints: "1 or more; the beat-group number within the bar" }
      - { name: start, type: FramePosition, required: true }
      - { name: end, type: FramePosition, required: true, constraints: "the start of the next BeatSpan (or of the next bar); the end belongs to the next span" }
      - { name: lengthFrames, type: ExactFraction, required: true }
    constraints:
      - "In U1 every BeatSpan is one beat of 24,000 frames."
    relationships:
      - { to: Bar, kind: belongs-to, cardinality: "many to 1" }
      - { to: BeatGroup, kind: places, cardinality: "1" }

  - name: Bar
    description: One bar of the timeline, numbered from 1.
    owner: RangeResolver
    attributes:
      - { name: bar, type: whole number, required: true, unique: true }
      - { name: start, type: FramePosition, required: true }
      - { name: end, type: FramePosition, required: true }
    constraints:
      - "Bar n+1 starts exactly where bar n ends."
    relationships:
      - { to: BarRange, kind: belongs-to, cardinality: "many to 1" }

  - name: BarRange
    description: A start bar and a bar count resolved to the whole sample frames it holds, using the half-open rule.
    owner: RangeResolver
    attributes:
      - { name: startBar, type: whole number, required: true, allowed: [1], notes: "U1" }
      - { name: barCount, type: whole number, required: true, allowed: [1, 2], notes: "U1" }
      - { name: firstFrame, type: whole number, required: true, constraints: "the first whole frame at or after the range start" }
      - { name: endFrameExclusive, type: whole number, required: true, constraints: "the first whole frame at or after the range end" }
      - { name: frameCount, type: whole number, required: true, constraints: "endFrameExclusive - firstFrame" }
    constraints:
      - "Every frame from firstFrame up to but not including endFrameExclusive is in the range."
      - "For start bar 1 the range begins at frame 0. At the U1 settings one bar is 96,000 frames and two bars are 192,000."
    relationships:
      - { to: Bar, kind: contains, cardinality: "1..many" }

  - name: Division
    description: A whole number of equal parts a BeatSpan is split into; division 1 is the beat group itself.
    owner: GridGenerator
    attributes:
      - { name: number, type: whole number, required: true, constraints: "1 or more; in U1 only 2 to 6 occur" }
    constraints:
      - "A repeated division is the same division."
    relationships: []

  - name: GridPosition
    description: One tick of the grid, held once however many requested divisions reach it, with its exact coordinates.
    owner: GridGenerator
    attributes:
      - { name: bar, type: whole number, required: true }
      - { name: span, type: whole number, required: true }
      - { name: fraction, type: ExactFraction, required: true, constraints: "of its BeatSpan; at least 0 and less than 1" }
      - { name: time, type: FramePosition, required: true }
      - { name: elapsedSeconds, type: ExactFraction, required: true, constraints: "exactly (frame + remainder) / sampleRate" }
      - { name: frames, type: list of whole numbers, required: true, constraints: "one frame when the position is on a frame, otherwise the frame before and the frame after" }
      - { name: divisions, type: list of Division numbers, required: true, constraints: "every requested division that reaches the position, ascending, never empty" }
      - { name: nearestFrame, type: whole number, required: false, constraints: "present only when frameRounding was requested; the nearest frame, an exact half going to the later frame" }
    constraints:
      - "Positions are ordered by exact musical coordinate, ascending, and no two positions are equal."
      - "A position's key is (bar, span, fraction); two requested divisions that reach the same key share one GridPosition."
    relationships:
      - { to: BeatSpan, kind: lies-in, cardinality: "many to 1" }
      - { to: Division, kind: reached-by, cardinality: "1..many" }

  - name: UnavailableSpan
    description: A division that is too fine for a BeatSpan (its step is under one frame). One entry applies to that beat group in every bar of the range.
    owner: GridGenerator
    attributes:
      - { name: division, type: whole number, required: true }
      - { name: span, type: whole number, required: true }
      - { name: reason, type: text, required: true, allowed: [step-shorter-than-one-frame] }
      - { name: framesPerStep, type: ExactFraction, required: true }
    constraints:
      - "In U1 no unavailable span ever occurs, because every step is at least 4,000 frames; the result's list is empty. The entity stays in the model so U2 does not change the result shape."
    relationships:
      - { to: Division, kind: about, cardinality: "1" }

  - name: ContractVersion
    description: The version of the public contract that a request names and a result repeats.
    owner: GridContract
    attributes:
      - { name: text, type: text, required: true, constraints: "major.minor; the only supported version is 0.1" }
    constraints:
      - "A request names exactly one version; there is no 'latest'."
    relationships: []

  - name: GridRequest
    description: One request to the engine in the contract's vocabulary, after it has passed the decoder.
    owner: GridContract
    attributes:
      - { name: version, type: ContractVersion, required: true }
      - { name: tempoText, type: text, required: true, constraints: "kept exactly as supplied until the digit limits have been checked" }
      - { name: countedNote, type: text, required: true }
      - { name: dotted, type: true or false, required: false, defaults: "false" }
      - { name: meter, type: pair of whole numbers, required: true }
      - { name: beatGrouping, type: list of whole numbers, required: true }
      - { name: sampleRate, type: whole number, required: true }
      - { name: startBar, type: whole number, required: true }
      - { name: barCount, type: whole number, required: true }
      - { name: divisions, type: list of whole numbers, required: true, constraints: "the supplied entry count is kept until the 64-entry limit has been checked" }
      - { name: frameRounding, type: text, required: false, allowed: [nearest] }
    constraints:
      - "Unknown fields are never part of a request."
    relationships:
      - { to: ContractVersion, kind: names, cardinality: "1" }

  - name: GridResult
    description: The answer to a supported request, holding the range, the ruler, the positions and the unavailable spans.
    owner: GridContract (public expression)
    attributes:
      - { name: kind, type: text, required: true, allowed: [grid-result] }
      - { name: version, type: ContractVersion, required: true }
      - { name: range, type: BarRange, required: true }
      - { name: bars, type: list of Bar with their BeatSpans, required: true, constraints: "one entry per bar of the range; always present, even when the division list is empty" }
      - { name: positions, type: list of GridPosition, required: true }
      - { name: unavailableSpans, type: list of UnavailableSpan, required: true }
    constraints:
      - "The same request under the same version gives the same data in the same order on every surface."
    relationships:
      - { to: GridPosition, kind: holds, cardinality: "0..many" }
      - { to: BarRange, kind: holds, cardinality: "1" }

  - name: ContractError
    description: The one error returned for a request that is not answered.
    owner: GridContract
    attributes:
      - { name: kind, type: text, required: true, allowed: [error] }
      - { name: version, type: ContractVersion, required: true, constraints: "the requested version when it is supported, otherwise the highest supported version" }
      - { name: requestedVersion, type: text, required: false }
      - { name: code, type: text, required: true, allowed: [malformed-request, invalid-field, unsupported-version, limit-exceeded, unrepresentable-value, not-yet-supported, internal-failure] }
      - { name: message, type: text, required: true, notes: "plain language, shown first" }
      - { name: field, type: text, required: false }
      - { name: rule, type: text, required: false }
      - { name: limit, type: "name and value", required: false }
      - { name: suggestion, type: text, required: false }
      - { name: supportedVersions, type: list of ContractVersion, required: false }
    constraints:
      - "Exactly one error is returned: the first problem found, so the same bad request always gives the same error."
    relationships: []

  - name: SettingsDraft
    description: What is currently typed into the viewer's settings bar, before it is turned into a request.
    owner: SettingsForm
    attributes:
      - { name: tempo, type: text, required: true, defaults: "120" }
      - { name: counts, type: choice, required: true, defaults: "quarter" }
      - { name: meter, type: choice, required: true, defaults: "4/4" }
      - { name: grouping, type: choice, required: true, defaults: "1+1+1+1" }
      - { name: sampleRate, type: text, required: true, defaults: "48000" }
      - { name: startBar, type: text, required: true, defaults: "1" }
      - { name: barsToShow, type: text, required: true, defaults: "2" }
    constraints:
      - "Start bar, Bars to show and Sample rate must be one or more ASCII digits after leading and trailing spaces are removed (BR7.2); the other fields are the engine's to judge. Digits of any length are sent as an exact whole-number token."
    relationships:
      - { to: Submission, kind: becomes, cardinality: "1 per Update grid" }

  - name: Submission
    description: One Update grid press, numbered so that only the latest press can change the result or the status. A press whose fields cannot be read is numbered too and sends no request.
    owner: GridSession
    attributes:
      - { name: sequenceNumber, type: whole number, required: true, unique: true, constraints: "increases by 1 for each press" }
      - { name: request, type: GridRequest, required: false, constraints: "absent when a field could not be read" }
      - { name: outcome, type: text, required: true, allowed: [pending, succeeded, failed, superseded, ignored-as-stale] }
    constraints:
      - "Only the press with the highest sequence number may change the displayed grid or the status."
      - "A press whose fields cannot be read supersedes any pending request, and the pending answer will be ignored."
    relationships:
      - { to: GridRequest, kind: carries, cardinality: "0..1" }

  - name: DisplayedGrid
    description: The last successful result the viewer is showing, with the request that produced it.
    owner: GridSession
    attributes:
      - { name: result, type: GridResult, required: true }
      - { name: request, type: GridRequest, required: true }
      - { name: source, type: text, required: true, allowed: [live], notes: "U7 adds recorded" }
    constraints:
      - "A failed or stale submission never replaces it."
    relationships:
      - { to: GridResult, kind: holds, cardinality: "1" }

  - name: Row
    description: The viewer's display of one division as a row of ticks labelled as a fraction of a beat.
    owner: GridSession (the row set); TimelineView (the drawing)
    attributes:
      - { name: division, type: Division, required: true }
      - { name: label, type: text, required: true, notes: "for example '1/5 beat'" }
    constraints:
      - "In U1 the row set is fixed at divisions 2, 3, 4, 5 and 6, in that order, and has no Add or Remove (that is U5)."
    relationships:
      - { to: Division, kind: shows, cardinality: "1" }

  - name: Viewport
    description: The part of the range that is visible, in exact frame coordinates relative to the range start.
    owner: TimelineView
    attributes:
      - { name: originFrame, type: ExactFraction, required: true, constraints: "always the range's first frame in U1, since there is no panning" }
      - { name: visibleSpan, type: ExactFraction, required: true, constraints: "frames; between the first beat's length and the whole range's length" }
    constraints:
      - "Each Zoom in step halves visibleSpan and each Zoom out step doubles it, then both are clamped to the allowed bounds."
      - "A tick is visible when its position is in the half-open interval from originFrame up to but not including originFrame + visibleSpan."
      - "A successful answer to a changed request resets it to Fit range (the whole range); an identical request keeps it."
      - "Pixel positions are computed from the exact offset (position minus originFrame), never from a rounded absolute position."
    relationships:
      - { to: DisplayedGrid, kind: shows, cardinality: "1" }

  - name: TickFocus
    description: The tick that keyboard focus rests on inside the timeline. It is separate from the browser's own keyboard focus and from the selection.
    owner: Navigation
    attributes:
      - { name: row, type: Division, required: false }
      - { name: position, type: GridPosition key, required: false }
    constraints:
      - "Moving the tick focus never changes the selection; a click that selects a tick also moves the tick focus to it."
      - "When the timeline gains the browser's keyboard focus, a stored tick focus is kept if its tick is visible, otherwise it moves to the first visible tick of its row; with none stored, the first visible tick of the first row is used."
      - "A successful changed request resets it, and that reset never moves the browser's keyboard focus. If the timeline holds the browser's keyboard focus at that moment, the tick focus is immediately set to the first visible tick of the first row; otherwise there is none until the timeline next gains the focus."
    relationships:
      - { to: GridPosition, kind: rests-on, cardinality: "0..1" }

  - name: Selection
    description: The one selected position, or nothing.
    owner: Navigation
    attributes:
      - { name: position, type: GridPosition key, required: false }
      - { name: reachingDivisions, type: list of Division numbers, required: false }
    constraints:
      - "A position shared by several rows is one selected position."
      - "A successful changed request clears it; a failed, stale or identical request leaves it."
    relationships:
      - { to: GridPosition, kind: names, cardinality: "0..1" }

  - name: Message
    description: One line of text the viewer shows in the status area, such as an engine error, a settings problem or a short status.
    owner: Messages
    attributes:
      - { name: kind, type: text, required: true, allowed: [engine-error, settings-problem, status] }
      - { name: text, type: text, required: true, notes: "message first; the pending status reads 'Updating grid...'" }
      - { name: code, type: text, required: false, notes: "an engine error's stable code, shown after the message" }
    constraints:
      - "Loading and error messages are announced as text and never shown by colour alone."
      - "A successful update replaces the line with 'Grid updated.'; the next message replaces the current one."
    relationships: []

  - name: RecordedExample
    description: A grid fixture, meaning one request with the result expected for it, in the contract's format. U1 records its two success cases; U4 adds the rest; U7 uses them for the recorded mode.
    owner: RecordedResponses
    attributes:
      - { name: name, type: text, required: true, unique: true }
      - { name: description, type: text, required: true }
      - { name: request, type: GridRequest, required: true }
      - { name: expected, type: "GridResult or ContractError", required: true }
    constraints:
      - "The viewer's lookup reads only these. A request matches when it is identical after parsing, including frameRounding (present or absent), with its divisions compared as a sorted list without duplicates."
      - "A request with 65 division entries that reduce to {5, 6} is never stored here, because it would match the {5, 6} success fixture."
    relationships:
      - { to: GridRequest, kind: holds, cardinality: "1" }

  - name: RawInputCase
    description: A boundary test input that arrives exactly as text or bytes, with the error it must produce. U1 records the two limit regressions and its first error examples; oversized input is generated in the test and not stored.
    owner: RecordedResponses
    attributes:
      - { name: name, type: text, required: true, unique: true }
      - { name: description, type: text, required: true }
      - { name: input, type: "raw text, or raw bytes written as hexadecimal", required: true }
      - { name: expected, type: ContractError, required: true }
    constraints:
      - "Used only through the command line tool and the shared byte decoder, and through the bridge when it can accept the input (text always; bytes only if it has a bytes entry)."
      - "Never consulted by the viewer's lookup."
    relationships:
      - { to: ContractError, kind: expects, cardinality: "1" }
```

## The entity set in brief

- **Refinement of the component catalogue:** the catalogue (CMP) gives `BeatSpan` to `TimelineDefinition` and no entity to `ExactArithmetic`. This design refines that: `BeatGroup` (a group of beats in the meter) is owned by `TimelineDefinition`, `BeatSpan` (where a group lies in a given bar) by `RangeResolver`, and `FramePosition` by `ExactArithmetic`, because each is created and kept valid by that component. The catalogue should be updated to match when the design is next revised.
- **Engine and contract:** an `ExactFraction` is the basis of everything exact. A `Timeline` (built only for a recognized `SupportedCase`) defines `BeatGroup`s; a `BarRange` holds `Bar`s, and the range resolver places the groups in each bar as `BeatSpan`s; a `Division` splits each `BeatSpan`; each tick is one `GridPosition` that names every division reaching it. A `GridRequest` goes in and a `GridResult` or one `ContractError` comes out.
- **Viewer:** the `SettingsDraft` becomes a `Submission` (numbered, so only the latest press counts), which yields a `DisplayedGrid`. The fixed `Row`s are drawn inside a `Viewport`; `TickFocus` and `Selection` are kept apart, a click that selects also moves the tick focus, and focus never changes the selection.
- **Fixtures:** `RecordedExample` and `RawInputCase` are the two fixture formats. U1 records its two success cases and its limit regressions and first error examples; U4 adds the rest.
- **Not in U1:** the viewer's use of recorded examples (U7), added and removed rows and the labelled previous result (U5), and the focus rules beyond the basics (U6).
