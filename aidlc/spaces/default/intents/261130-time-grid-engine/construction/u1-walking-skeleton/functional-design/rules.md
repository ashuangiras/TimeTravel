# Business Rules — u1-walking-skeleton

These are the numbered rules that decide what the walking skeleton does. Rules are numbered `BR{group}.{seq}`. Groups: BR1 the request decoder, BR2 recognizing U1's two cases, the timeline and the reusable components, BR3 the range, BR4 positions, subdivisions and the result, BR5 the library, command line tool, bridge and fixtures, BR6 error wording, BR7 the viewer. A rule that comes from the approved contract and not from a user-story criterion is listed as such in `traceability.json`. A rule marked **component-level** cannot be reached through U1's public entry (which answers only two cases) and is verified directly on its component; U2 verifies the public behaviour. The rules are written in plain language and are not code.

## Sources

- **UW** the unit: `../../../inception/units-generation/unit-of-work.md` (the `unit-of-work` artifact).
- **CMP** the component catalogue: `../../../inception/domain-design/components.md` (the `components` artifact).
- **CS** the contract and its check order: `../../../inception/contract-design/contract-summary.md` (the `contract-summary` artifact).
- **REQ** the requirements: `../../../inception/requirements-analysis/requirements.md` (the `requirements` artifact); **US** the stories: `../../../inception/user-stories/stories.md`.
- **FDQ** the answered questions: `functional-design-questions.md` (Q1 to Q5 and the owner's two clarifications).

```yaml
# source-of-truth: business rules for u1-walking-skeleton
rules:
  # ---------- BR1 the request decoder (contract steps 1 to 5, step 5b) ----------
  - id: BR1.1
    statement: An encoded request may not be larger than 1,048,576 bytes of UTF-8.
    category: constraint
    applies_to: [CommandLineTool, BrowserBridge, GridContract]
    trigger: An encoded request is received.
    logic: IF the request is longer than 1,048,576 bytes while it is being read THEN refuse it, without reading the rest; a request of exactly that size is accepted.
    violation: limit-exceeded, limit request-bytes (1048576).
    source: [FR1.8, NFR10]

  - id: BR1.2
    statement: An encoded request must be one non-empty, valid UTF-8 JSON document with no repeated key at any depth, and its root must be an object.
    category: validation
    applies_to: [GridContract]
    trigger: The size check has passed.
    logic: IF the input is empty THEN malformed-request (empty-input); IF it is not valid UTF-8 THEN malformed-request (not-utf-8); IF it is not one valid JSON document THEN malformed-request (not-json); IF it is valid JSON nested more than 64 levels (the root object is level 1, each object or array inside another adds one, scalars add none) THEN limit-exceeded, limit json-nesting-depth (64), never not-json; IF any object repeats a key THEN malformed-request (duplicate-key); IF the root is not an object THEN malformed-request (not-an-object).
    violation: One malformed-request error with the rule named.
    source: [FR6.3, NFR10]

  - id: BR1.3
    statement: A request must name one supported contract version, written as major.minor; the only supported version is 0.1, and a result repeats the version it answers.
    category: validation
    applies_to: [GridContract]
    trigger: The document is one valid JSON object.
    logic: IF the version is missing THEN invalid-field (required); IF it is not a string THEN invalid-field (wrong-type); IF it is not major.minor, such as "99", THEN invalid-field (version-format); IF it is major.minor but not supported, such as "99.0", THEN unsupported-version listing the supported versions; OTHERWISE the answer carries the same version.
    violation: invalid-field or unsupported-version.
    source: [FR5.1, FR5.5]

  - id: BR1.4
    statement: A request field that the version does not define is refused, at any depth; result fields that a caller does not know are ignored.
    category: validation
    applies_to: [GridContract]
    trigger: The version has passed.
    logic: IF the request holds a field not defined by the version THEN invalid-field (unknown-field) with the field's path.
    violation: invalid-field (unknown-field).
    source: [FR5.4, FR5.2]

  - id: BR1.5
    statement: Each field must be present and of the right JSON type, checked in a fixed order, and integer fields are checked for spelling before any number conversion; large integers are kept exactly until their limit is checked.
    category: validation
    applies_to: [GridContract]
    trigger: Unknown fields have been checked.
    logic: IN the fixed order version, tempo.value, tempo.note, tempo.dotted, meter.numerator, meter.denominator, beatGrouping and each entry, sampleRate, startBar, barCount, divisions and each entry, frameRounding; IF a required field is missing THEN invalid-field (required); IF a value has the wrong JSON type, including null, THEN invalid-field (wrong-type); IF an integer field is written with a decimal point or an exponent (1.0, 1e0) THEN invalid-field (whole-number); a whole-number token of any size is kept exactly and is never narrowed before its limit is checked.
    violation: invalid-field naming the field path and the rule.
    source: [FR1.7, FR1.6, NFR1]

  - id: BR1.6
    statement: Two narrow limits protect U1's successes. The tempo text is counted as supplied, before it is normalized, and the divisions list is counted as supplied, before duplicates are removed.
    category: constraint
    applies_to: [EngineApi]
    trigger: The request has passed the shape checks (this is step 5b, on the decoded path and on the typed path alike).
    logic: IF the tempo text has the form digits with an optional decimal point and digits THEN IF it has more than 6 digits before the point THEN limit-exceeded (tempo-whole-digits), ELSE IF it has more than 6 digits after the point THEN limit-exceeded (tempo-decimal-digits); tempo text of any other form is not counted here; THEN IF the divisions list has more than 64 entries THEN limit-exceeded (divisions-per-request). So the tempo 0000000120 and 65 division entries that reduce to {5, 6} are both limit-exceeded.
    violation: limit-exceeded naming the limit and its value.
    source: [FR1.8, FR4.6]

  - id: BR1.7
    statement: Exactly one error is returned for an unanswered request, the first problem found, and no partial result is ever returned.
    category: policy
    applies_to: [GridContract, EngineApi]
    trigger: Any check fails.
    logic: Checks run in this order and stop at the first failure, in the order size, document, version, unknown fields, field shape, step 5b limits, support (BR2.1). The same bad request always gives the same error.
    violation: Not applicable, because this rule defines the violation behaviour of the others.
    source: [FR1.7, NFR10]

  # ---------- BR2 support, the timeline and the reusable components ----------
  - id: BR2.1
    statement: After the decoder and the two narrow limits, U1 recognizes its two supported cases before it does any timeline arithmetic; any other request that has passed those checks is not yet supported.
    category: policy
    applies_to: [EngineApi]
    trigger: The request has passed BR1.1 to BR1.6.
    logic: IF the tempo text has a value of exactly 120 (the decoder has already accepted its spelling, so `120`, `120.0` and `0120` count and `120.` was already rejected), the counted note is quarter and not dotted, the meter is 4/4, the grouping is 1+1+1+1, the sample rate is 48,000, the start bar is 1, and either the bar count is 1 and the set of divisions (duplicates removed) is {5, 6}, or the bar count is 2 and the set is {2, 3, 4, 5, 6}, and frameRounding is absent or "nearest" THEN the request is a SupportedCase; OTHERWISE return not-yet-supported (rule first-slice-subset), even if the request holds invalid values or a frameRounding value other than "nearest". Only a SupportedCase reaches BR2.2.
    violation: not-yet-supported. This answer never means the request is valid.
    source: [FR5.6, FR6.2]

  - id: BR2.2
    statement: For a SupportedCase the timeline is built with one tempo, one meter with its beat grouping and one sample rate for the whole timeline, bar 1 beat 1 is the origin (time 0, frame 0), and every length is computed exactly from the inputs.
    category: calculation
    applies_to: [TimelineDefinition]
    trigger: The request is a SupportedCase.
    logic: A quarter note lasts 60 x sampleRate / tempo frames (24,000 at 120 BPM and 48,000 Hz); each beat group of 1+1+1+1 is one quarter note, so each beat group is 24,000 frames and a bar is 96,000 frames; bar n starts at (n - 1) x 96,000 frames. No length is a stored constant.
    violation: Not applicable.
    source: [FR1.1, FR1.2, FR1.3, FR1.5, NFR1]

  - id: BR2.3
    statement: All timeline and position arithmetic is exact, with fractions in lowest terms, checked operations and no floating point. This is a component-level rule for the 2^127 - 1 bound, which is verified directly on the exact-arithmetic component and not through U1's public entry.
    category: constraint
    applies_to: [ExactArithmetic]
    trigger: Any arithmetic on musical positions or times.
    logic: Add, subtract, multiply, divide, compare, floor and ceiling work on exact fractions; IF a result would exceed the representation bound (2^127 - 1) in a component THEN return unrepresentable-value and never round. An intermediate product that exceeds the bound while the reduced result fits is reduced or computed wider. No request U1 answers can reach the bound.
    violation: unrepresentable-value (rule exact-value-bound).
    source: [NFR1, FR1.7]

  - id: BR2.4
    statement: The range resolver, the grid generator and the exact arithmetic are reusable. They accept any timeline, start bar, bar count and division they are given, and only the support check in the engine entry restricts what U1 answers. This is a component-level rule.
    category: constraint
    applies_to: [RangeResolver, GridGenerator, ExactArithmetic, EngineApi]
    trigger: A component is built or tested.
    logic: The components take their inputs as values and never read the fixed U1 numbers (96,000 frames per bar, 24,000 per beat, divisions 2 to 6). At least one component-level property test goes beyond the two cases, using timelines with fractional beat lengths and bar counts and divisions other than U1's, and checks (a) that two adjacent half-open ranges together hold exactly the frames of the combined range with no gap and no overlap, and (b) that merging the ticks of several divisions yields each distinct position once, in ascending order, naming every division that reaches it. U2's other worked examples stay U2's.
    violation: A failing component test, which blocks the merge.
    source: [FR2.6, FR4.3, FR4.7, NFR1]

  # ---------- BR3 the range ----------
  - id: BR3.1
    statement: A bar range is half-open, so its first frame is the first whole frame at or after the range start and its exclusive end is the first whole frame at or after the range end.
    category: calculation
    applies_to: [RangeResolver]
    trigger: A SupportedCase is resolved.
    logic: firstFrame = ceiling(range start); endFrameExclusive = ceiling(range end); frameCount = endFrameExclusive - firstFrame; every frame from firstFrame up to but not including endFrameExclusive is in the range. For start bar 1 the range begins at frame 0, so one bar is frames 0 to 95,999 (exclusive end 96,000) and two bars are frames 0 to 191,999 (exclusive end 192,000).
    violation: Not applicable.
    source: [FR2.1, FR2.2, FR2.3, FR2.5]

  - id: BR3.2
    statement: The result always carries the ruler, meaning every bar of the range with its start and end and every beat span with its start and end, as exact frame positions, whether or not any division was asked for.
    category: calculation
    applies_to: [RangeResolver]
    trigger: A range has been resolved.
    logic: For each bar in the range list its start and end; for each beat group placed in that bar list its start and end as a BeatSpan; the end of a span is the start of the next span (or of the next bar).
    violation: Not applicable.
    source: [FR2.4, FR4.8, FR7.3]

  # ---------- BR4 positions, subdivisions and the result ----------
  - id: BR4.1
    statement: A position is an exact point, given by its bar, beat span and exact fraction of that span, its frame position (a whole frame plus an exact leftover fraction), and its exact elapsed time from the origin.
    category: calculation
    applies_to: [GridGenerator, ExactArithmetic]
    trigger: A position is produced.
    logic: A position's time = the BeatSpan start + (j / d) x the BeatSpan length; its frame is the floor and its remainder the exact leftover; its elapsed time is (frame + remainder) / sampleRate seconds, exactly; a position on a frame (remainder 0) reports that frame, and one between two frames reports the two frames and no rounded frame. At the U1 settings the first 1/6 tick is frame 4,000 (1/12 s) and the first 1/5 tick is frame 4,800 (1/10 s), exactly 800 frames apart. Positions between two frames cannot occur in U1's two cases, so that part is component-level and verified on the generator directly.
    violation: Not applicable.
    source: [FR3.1, FR3.2, FR3.3, NFR1]

  - id: BR4.2
    statement: A division splits each BeatSpan into that many equal parts, and its ticks are the part boundaries inside the span, counting the span's start and not its end, which belongs to the next span.
    category: calculation
    applies_to: [GridGenerator]
    trigger: A division is requested for a range.
    logic: For division d and a beat group of length L starting at S, the ticks are S + j x L / d for j = 0 up to d - 1. Only the requested divisions are generated. Division 5 in the first beat gives frames 0, 4,800, 9,600, 14,400 and 19,200; division 6 gives 0, 4,000, 8,000, 12,000, 16,000 and 20,000.
    violation: Not applicable.
    source: [FR4.1, FR4.2]

  - id: BR4.3
    statement: Each distinct position is held once, in ascending exact musical order, and names every requested division that reaches it, ascending.
    category: calculation
    applies_to: [GridGenerator]
    trigger: Ticks from several divisions are combined.
    logic: Merge the ticks of all requested divisions by exact position; IF two or more reach the same exact point THEN keep one GridPosition whose divisions list holds each of them in ascending order. At the U1 settings the first-beat position at frame 12,000 is reached by divisions 2, 4 and 6; frames 8,000 and 16,000 by 3 and 6; 6,000 and 18,000 by 4 only; and the start of each beat by every requested division. A beat start is in the positions only when at least one requested division is available there, and it is always in the ruler.
    violation: Not applicable.
    source: [FR4.3, FR4.7]

  - id: BR4.4
    statement: Nearest-frame conversion is opt-in and separate from range membership.
    category: calculation
    applies_to: [GridGenerator]
    trigger: The request carries frameRounding "nearest".
    logic: IF requested THEN every position, and every bar and beat-span boundary point, also carries nearestFrame, the nearest whole frame with an exact half going to the later frame; IF not requested THEN the field is absent everywhere. The exact coordinate, the frames, the divisions and the range do not change. In U1 every tick is on a frame, so nearestFrame equals the tick's frame.
    violation: Not applicable.
    source: [FR3.4, FR2.7]

  - id: BR4.5
    statement: A division whose step inside a BeatSpan is under one frame is reported as an unavailable span and never dropped silently, and the entry applies to that beat group in every bar. This is a component-level rule, verified on the generator directly, because no request U1 answers has such a division.
    category: calculation
    applies_to: [GridGenerator]
    trigger: A division is generated.
    logic: IF the step (length / d) is under one frame THEN list the division and the beat-group number once with the reason and the exact frames per step, and generate no positions for it in that group; OTHERWISE it is available. In U1 every step is at least 4,000 frames, so the result's list is always empty.
    violation: Not applicable.
    source: [FR4.4]

  - id: BR4.6
    statement: The result has the contract's shape, with every exact number written as the contract specifies, and the same request under the same version gives identical data in the same order on every surface.
    category: policy
    applies_to: [GridContract, EngineApi]
    trigger: A SupportedCase is answered.
    logic: The answer is one GridResult as specified in the contract (contract-summary.md, C1 specification). U1 fills kind "grid-result"; the version of the request; the range with startBar, barCount, firstFrame, endFrameExclusive and frameCount (frames as decimal text); bars, each with its start and end and its beat spans with start and end (boundary points carry nearestFrame only when requested); positions, each with coordinate (bar, span, fraction), time (frame and remainder), elapsedSeconds, frames, divisions and, only when requested, nearestFrame; and unavailableSpans, always empty in U1. For one bar at the U1 settings the range starts at frame 0 and holds 96,000 frames, and the first nonzero ticks are at frame 4,800 for 1/5 and frame 4,000 for 1/6.
    violation: Not applicable.
    source: [FR5.1, FR5.2, FR5.3, NFR10]

  # ---------- BR5 library, command line tool, bridge and fixtures ----------
  - id: BR5.1
    statement: The library has one entry point that takes a request, typed or decoded, and returns one result or one error through the same checks.
    category: policy
    applies_to: [EngineApi]
    trigger: A caller sends a request.
    logic: EngineApi validates and answers every request the same way whichever surface sent it; the typed path starts at step 5b and the decoded path arrives there after the decoder.
    violation: As BR1.7.
    source: [FR6.1, FR5.2]

  - id: BR5.2
    statement: The command line tool reads one request from standard input and writes one result or one error, with its exit code and streams as the contract says.
    category: policy
    applies_to: [CommandLineTool]
    trigger: The command line tool `timetravel` runs.
    logic: Read standard input to its end, enforcing the byte limit while reading; pass it to the shared decoder and EngineApi. On success write one newline-terminated result line on standard output, leave standard error empty and exit 0. On failure write one newline-terminated error line on standard error, leave standard output empty, and exit 2 for a request failure (every code except internal-failure) or 1 for an internal failure. IF standard input cannot be read, or the answer cannot be written, THEN the failure is an internal-failure (rule engine-failure) with exit 1, and standard output stays empty, except that if the write of the result fails after part of it was written, that output cannot be taken back, so the tool exits 1 and reports one internal-failure on standard error if it is still writable (owner decision in NFR Design Q1; U3 tests it).
    violation: The error line and the exit code.
    source: [FR6.2, FR6.3]

  - id: BR5.3
    statement: The browser bridge takes one request as text and returns one outcome as text, with the same meaning as the library and the command line tool. In U1 it is text-only.
    category: policy
    applies_to: [BrowserBridge]
    trigger: The viewer calls the bridge.
    logic: Measure the UTF-8 length of the text against the byte limit, then call the shared decoder and EngineApi; return the result document on success or the error document on failure, told apart by kind; exact values stay decimal text so nothing is rounded crossing the boundary. IF the WebAssembly module cannot load or start THEN return internal-failure (rule wasm-start-failure) in the same error shape. U1's bridge has no entry that accepts bytes, so the invalid-UTF-8 case is tested through the command line tool and the shared byte decoder; whether to add a bytes entry is decided in U3's design.
    violation: The error document.
    source: [FR6.4, NFR10]

  - id: BR5.4
    statement: For the one-bar request the library, the command line tool and the bridge must give identical results, and an automated check proves it.
    category: constraint
    applies_to: [EngineApi, CommandLineTool, BrowserBridge]
    trigger: The pre-merge check runs.
    logic: Send the one-bar request (divisions 5 and 6) through all three; IF any musical position or sample position differs THEN the check fails. The same check also runs the two-bar request; both cases again with frameRounding "nearest" (nearestFrame equals the frame, on every position and boundary point); a value such as "floor", which returns not-yet-supported; and the two limit regressions (tempo 0000000120 and 65 division entries reducing to {5, 6}, both limit-exceeded), each through every surface that can take it.
    violation: A failing check, which blocks the merge.
    source: [FR6.5, NFR2, NFR8]

  - id: BR5.5
    statement: U1 records its own fixtures in the contract's formats, and U2 reuses them. The two success cases are grid fixtures, the two limit regressions and U1's first error examples are raw-input cases kept outside the viewer's recorded-response lookup, and the U1-to-U2 compatibility check is kept for the implementation.
    category: policy
    applies_to: [RecordedResponses, EngineApi]
    trigger: U1 is built, and whenever U2 changes the engine.
    logic: Record the one-bar and two-bar requests with their expected results as grid fixtures (a request and its result). Record the two limit regressions as raw-input cases, so the 65-entry request never matches the {5, 6} success fixture after duplicates are removed. Record one raw-input case for each first error U1 can produce, including empty input, malformed JSON, a repeated key, a wrong field type, an unknown field, the version cases "99" and "99.0", an over-long request (generated in the test, not stored) and a request that is not yet supported. U2 must return the same results for the success fixtures and the same limit-exceeded errors for the regressions, and every request U1 accepts must be accepted by U2 with the same result. U4 adds the other worked examples and the tested-range checks.
    violation: A failing check in U1 or U2.
    source: [FR6.5, FR6.6, NFR2]

  # ---------- BR6 error wording ----------
  - id: BR6.1
    statement: Every error carries a plain-language message, shown first, and its stable code, shown second; the wording for the cases U1 can produce is fixed here.
    category: policy
    applies_to: [GridContract, Messages]
    trigger: An error is produced or shown.
    logic: "The messages are: empty-input: 'The request is empty. Send one JSON request.'; not-utf-8: 'The request is not valid UTF-8 text.'; not-json: 'The request is not valid JSON.'; duplicate-key: 'The request repeats the key {key}.'; not-an-object: 'The request must be one JSON object.'; required: 'The request has no {field}.'; wrong-type: '{Field} must be {expected}, not {sent}.' where {expected} is one of a whole number, text, true or false, a list, or an object, and {sent} is the type name of what was sent (a number, text, true or false, a list, an object, or nothing), never the value itself; unknown-field: 'The request has a field this version does not define: {field}.'; version-format: 'The version must be written as major.minor, such as 0.1.'; whole-number: '{Field} must be written as a whole number, such as 48000.'; unsupported-version: 'Contract version {version} is not supported. Supported versions: 0.1.'; request-bytes: 'The request is larger than the limit of 1048576 bytes.'; json-nesting-depth: 'The request is nested more than 64 levels deep.'; tempo-whole-digits: 'Tempo has more than 6 digits before the decimal point.'; tempo-decimal-digits: 'Tempo has more than 6 digits after the decimal point.'; divisions-per-request: 'The request lists more than 64 divisions.'; not-yet-supported: 'This build supports only 120 quarter-note BPM, 4/4 and 48000 Hz from bar 1 with the first-slice division sets.'; engine-failure: 'The engine failed. Try again.'; wasm-start-failure: 'The engine could not start in the browser. Reload the page to try again.'"
    violation: Not applicable.
    source: [FR1.7, FR6.3, FR7.10]

  # ---------- BR7 the viewer ----------
  - id: BR7.1
    statement: The viewer opens with the settings pre-filled and an empty timeline until the first successful Update grid.
    category: policy
    applies_to: [SettingsForm, TimelineView, Inspector]
    trigger: The page opens.
    logic: The settings show 120, quarter note, 4/4, grouping 1+1+1+1, 48000, Start bar 1 and Bars to show 2; the timeline shows "No grid yet"; the inspector says "Nothing selected yet"; no engine call is made.
    violation: Not applicable.
    source: [FR7.1, FR7.11]

  - id: BR7.2
    statement: Update grid turns the settings into one request. Only the whole-number fields are checked in the viewer, by a fixed spelling rule, and everything else is the engine's to judge.
    category: validation
    applies_to: [SettingsForm, GridSession]
    trigger: The person chooses Update grid.
    logic: A whole-number field (Start bar, Bars to show, Sample rate) is accepted when, after leading and trailing spaces are removed, it is one or more ASCII digits and nothing else. Pass examples are 48000, " 48000 " and 01 (sent as 1). Fail examples are the empty text, +2, -1, 1.0, 1e0 and 48,000, each of which gives the settings-problem line. Digits of any length are accepted and sent as an exact whole-number token, never narrowed in the viewer; the engine decides on limits. IF any whole-number field fails THEN show one settings-problem line naming the field, for example "Settings problem. Start bar must be a whole number, written with digits only.", and make no engine call. OTHERWISE build the request with version 0.1, the tempo text exactly as typed (not trimmed), the counted note and dotted choice, the meter, the grouping, the sample rate, the start bar, the bars to show as the bar count, and the fixed row divisions 2 to 6 as the divisions, and never frameRounding. A tempo such as abc is sent and comes back as not-yet-supported in U1.
    violation: A settings-problem line; the displayed grid and selection are unchanged.
    source: [FR7.1, FR7.2, FR7.10]

  - id: BR7.3
    statement: Every Update grid press takes the next sequence number, and only the latest press may change the result or the status. Update grid stays enabled and keeps the browser's keyboard focus while a request is pending.
    category: policy
    applies_to: [GridSession]
    trigger: Update grid is chosen, or an answer arrives.
    logic: Give each press the next sequence number, whether or not its fields are readable. IF the fields are readable THEN send the request and show the status line "Updating grid..." until its answer arrives; IF a field is unreadable THEN show the settings-problem line, make no call, and treat any pending request as superseded, so its answer will be ignored while the displayed grid stays. IF an answer arrives for a sequence number that is not the latest THEN ignore it. The Update grid control is never disabled by a pending request and is never given up as the browser's focus.
    violation: Not applicable.
    source: [FR7.9, NFR6]

  - id: BR7.4
    statement: A successful answer replaces the displayed grid and, if the built request changed, clears the selection, resets the stored tick focus and resets the viewport, without moving the browser's keyboard focus; a failed or stale answer leaves the displayed grid and selection intact.
    category: policy
    applies_to: [GridSession, Navigation, TimelineView]
    trigger: The latest press's answer arrives.
    logic: "Changed means that the built request differs from the previous displayed request in any field, comparing whole numbers by value and the tempo text as typed (so 120 and 120.0 are different). IF the answer is a result THEN replace the displayed grid and show the status 'Grid updated.' in place of any earlier line; IF the request changed THEN clear the selection (the inspector says 'Nothing selected yet'), reset the stored tick focus (BR7.9) and reset the viewport to Fit range; IF the request is identical THEN keep the selection and the stored tick focus, and keep the viewport. The browser's keyboard focus stays where it is, which is on Update grid when it was pressed. IF the answer is an error THEN keep the displayed grid, selection, tick focus and viewport unchanged and show one engine-error line, message first and code second (BR6.1). A stale answer changes nothing."
    violation: Not applicable.
    source: [FR7.9, FR7.10, FR7.11]

  - id: BR7.5
    statement: The timeline shows a pinned ruler of bars and beats and one row for each of the divisions 2 to 6, labelled as fractions of a beat, with a tick at the same horizontal position on every row that reaches it.
    category: policy
    applies_to: [TimelineView]
    trigger: A grid is displayed or the viewport changes.
    logic: Draw the ruler from the result's bars and beat spans; draw one row per fixed division labelled "1/2 beat" to "1/6 beat"; place each tick at the horizontal position of its exact frame position within the viewport, so the 1/2 tick at frame 12,000 sits at one position on the rows 1/2, 1/4 and 1/6. The five rows are 1/2, 1/3, 1/4, 1/5 and 1/6. Positions come from the engine, and the viewer does no musical arithmetic.
    violation: Not applicable.
    source: [FR7.3, NFR6]

  - id: BR7.6
    statement: Zoom halves or doubles the visible span from the left edge, clamped between the first beat and the whole selected range, and Fit range restores the whole range.
    category: calculation
    applies_to: [TimelineView]
    trigger: Zoom in, Zoom out or Fit range is chosen.
    logic: The viewport's origin is always the range's first frame. Zoom in sets visibleSpan to half, Zoom out to double, and the result is clamped between the length of the first beat group (24,000 frames at the U1 settings) and the whole range's length (192,000 for two bars); Fit range sets visibleSpan to the whole range. From the two-bar overview three presses of Zoom in reach the first beat. Zoom in at the smallest span and Zoom out at the whole range change nothing. The selection is preserved. The viewer can only reach the two-bar range, so the one-bar zoom path (two presses) is verified on the viewport component with a one-bar result.
    violation: Not applicable.
    source: [FR7.4, FR7.6]

  - id: BR7.7
    statement: Pixel positions are computed from the exact offset from the viewport origin, never from a rounded absolute position.
    category: calculation
    applies_to: [TimelineView]
    trigger: A tick is drawn or hit-tested.
    logic: Subtract the viewport's exact origin from the tick's exact frame position, then convert that offset to pixels; decimal display and pixel projection are presentation only.
    violation: Not applicable.
    source: [NFR1, FR7.4]

  - id: BR7.8
    statement: A tick can be selected by click or by Enter on the focused tick, selections are independent, and the selection survives zoom.
    category: policy
    applies_to: [Navigation, TimelineView]
    trigger: A click on the timeline, or Enter with tick focus.
    logic: A click selects the nearest tick of the clicked row within 8 CSS pixels of the pointer (if two ticks are equally near, the earlier one) and does nothing if none is that close; the click also moves the tick focus to that tick, and the timeline takes the browser's keyboard focus. Enter selects the focused tick. The new selection replaces the old one. A position shared by several rows is one selected position and the inspector lists every division that reaches it. At the first-beat close-up the 1/6 tick (frame 4,000) and the 1/5 tick (frame 4,800) are selectable independently by click and by keyboard. Focus never changes the selection, but a click that selects also moves the tick focus.
    violation: Not applicable.
    source: [FR7.7, NFR6]

  - id: BR7.9
    statement: Keyboard tick focus has a basic form in U1. The timeline is one Tab stop, Left and Right move along a row, Up and Down move between rows, Enter selects, and focus never changes the selection.
    category: policy
    applies_to: [Navigation]
    trigger: The timeline gains or holds the browser's keyboard focus, or a key is pressed in it.
    logic: "A tick is visible when its position is in the half-open interval from the viewport origin up to but not including the origin plus the visible span, so at the first-beat close-up the tick at frame 24,000 is not visible. When the timeline gains the browser's keyboard focus (by Tab, Shift+Tab or a click) IF a tick focus is stored and its tick is visible THEN keep it; ELSE IF one is stored THEN move it to the first visible tick of the stored row; ELSE put it on the first visible tick of the first row (1/2, frame 0). Left and Right move to the previous or next visible tick of the focused row and stop at the ends. Up and Down move to the adjacent row without wrapping, to the tick at the same exact position if the new row has one, otherwise to that row's first visible tick. After a zoom, focus stays if its tick is still visible, otherwise moves to the first visible tick of the same row. A reset of the stored tick focus (BR7.4) while the timeline holds the browser's keyboard focus immediately puts it on the first visible tick of the first row, and the browser's focus does not move; a reset while the browser focus is elsewhere leaves no tick focus until the timeline next gains the browser's focus. The focused tick is drawn with a bracket, the selected tick with a marker, and a tick that is both is drawn as [X]; the inspector says in text which tick is focused and which is selected. The full rules, shortcut keys and panning belong to U6."
    violation: Not applicable.
    source: [FR7.5, FR7.7, NFR6]

  - id: BR7.10
    statement: The inspector describes the selected tick in text, without hover, giving its bar, beat and fraction of a beat, its exact coordinate, its elapsed time from the origin, its frame, and the divisions that reach it.
    category: policy
    applies_to: [Inspector]
    trigger: The selection changes.
    logic: IF nothing is selected THEN say "Nothing selected yet. Select a tick on the timeline, or move focus to the timeline and press Enter."; OTHERWISE give the bar, the beat and the fraction of the beat, the exact position, the elapsed time as an exact fraction of a second with its decimal in milliseconds, the frame, and the sharing divisions. Selecting the 1/6 tick reports frame 4,000 and then selecting the 1/5 tick reports frame 4,800, exactly 800 frames apart. The two-frame readout for a position between frames cannot occur in U1's cases, so it is component-level and verified on the inspector directly.
    violation: Not applicable.
    source: [FR7.8, NFR6]
```

## Rules at a glance

| Group | Rules | What they decide |
|-------|-------|------------------|
| BR1 | BR1.1 to BR1.7 | How an encoded request is checked, in a fixed order, and that exactly one error comes back |
| BR2 | BR2.1 to BR2.4 | That U1 recognizes its two cases before any timeline arithmetic, how the timeline is built, exactness, and that the components stay reusable |
| BR3 | BR3.1, BR3.2 | The half-open range and the ruler |
| BR4 | BR4.1 to BR4.6 | Exact positions, subdivisions, shared membership, opt-in nearest frame, unavailable spans and the result's shape |
| BR5 | BR5.1 to BR5.5 | The library entry, the command line tool, the bridge, the automated agreement check and the fixtures U1 records |
| BR6 | BR6.1 | Error wording, message first and code second |
| BR7 | BR7.1 to BR7.10 | The viewer: opening, updating, numbering presses, the rows and ruler, zoom, selection, keyboard tick focus and the inspector |
