# Contract Summary — TimeTravel

This document pins the written agreements across TimeTravel's boundaries before any code is built. Nothing here travels over a network. The agreements are the shared messages (request, result, error), the command line process, the browser bridge and the recorded-response files, plus the handoffs inside the viewer that the unit edges rely on. The first-slice encoding (what the walking skeleton U1 speaks) is the initial subset of these contracts; later units extend it under the versioning rules below. Contract version `0.2` adds an `operation` field and two operations beside the grid, `resolve` and `reexpress` (see "Operations (from 0.2)"); every answer to a request identified as `0.1` is unchanged. Contract version `0.3` adds two more operations, `locate` (times to coordinates, with optional quantization to the nearest tick) and `offset` (a coordinate plus a signed duration) (see "Operations (from 0.3)"); every answer to a request identified as `0.1` or `0.2` is unchanged, with one exception: the unsupported-version error, whose supported list has grown. [CQ1] [CQ7] [SUB]

## Sources

- **UW** the units and what each owns: `../units-generation/unit-of-work.md` (the `unit-of-work` artifact).
- **UD** the unit dependency map: `../units-generation/unit-of-work-dependency.md` (the `unit-of-work-dependency` artifact). Every edge in it is accounted for in "Unit edges and handoffs" below, each labelled a data interface, a test dependency or a build dependency (some are more than one).
- **CMP** the component catalogue and decisions: `../domain-design/components.md` and `decisions.md` (`GridContract`, `EngineApi`, `CommandLineTool`, `BrowserBridge`, `RecordedResponses`, and the six viewer blocks).
- **REQ** the requirements: `../requirements-analysis/requirements.md` (FR1 to FR7, NFR1 to NFR10).
- **CQ** the answered contract questions: `contract-design-questions.md` (Q1 to Q19, confirmed in the consolidated summary; Q17, Q18 and Q19 hold the owner's review changes).
- **SUB** the owner's decisions for version `0.2` (D1, D2, D4, D5, D10, D11 and D13, 2026-12-04), with their working and fixtures: `docs/proposals/substrate-review.md` and `docs/proposals/contract-0.2.md` at the repository root.
- **LOC** the owner's decisions for version `0.3` (D-1 to D-6 and the clarifications, 2026-12-07), with their working and fixtures: `docs/proposals/contract-0.3.md` at the repository root.

## Contracts

| # | Provider Unit | Consumer | Mechanism | Owner |
|---|---------------|----------|-----------|-------|
| C1 Shared messages (request, result, error) and the shared decoder | U1 (first subset), U2 (complete contract and engine) | U3 (command line tool, browser bridge), U4 (recorded responses and cross-surface checks), U5 to U7 (the viewer, through the bridge); External: Rust callers of the library | Shared schema: UTF-8 JSON documents; the library's typed equivalents carry the same meaning | `GridContract` (first subset in U1, completed in U2) |
| C2 Command line process | U1 (minimal), U3 (complete) | External: scripts and people running the tool; U4 (cross-surface checks); U8 (documents) | Process: standard input, standard output, standard error, exit code | `CommandLineTool` (U3) |
| C3 Browser bridge | U1 (minimal), U3 (complete) | U5 (`GridSession`), reaching U6 and U7 through it | WebAssembly call: one JSON document in, one JSON document out | `BrowserBridge` (U3) |
| C4 Recorded-response files (grid fixtures and raw-input cases) | U4 (U1 records its four cases) | U4 (automated checks); U7 (the viewer's recorded mode uses the grid fixtures and the two pin fixtures of `fixtures/viewer/`, U7's own folder in the same format; U4's checks do not read it) | Shared files: grid fixtures embed one request and its expected outcome in the C1 messages; raw-input cases hold raw text or bytes and the expected error | `RecordedResponses` (U4) |

The Rust library entry point (`EngineApi`) has no contract of its own. It speaks the C1 meaning through typed equivalents of the messages and accepts a typed request directly. The viewer-internal handoffs (H1 to H7) are logical interfaces between building blocks; they are listed after C4. Both adapters are thin: they enforce their byte cap, call the shared decoder and `EngineApi`, and report through their own medium. The engine alone decides musical validity. [CMP] [CQ1] [CQ2] [CQ17]

## C1. Shared messages

### Rules that apply to every message

- **Format.** UTF-8 JSON, one document per request, result or error. [CQ2]
- **Exactness.** No exact value is a JSON decimal. JSON integers are used only for the small bounded fields listed in the schema. Every frame address, frame count, tempo and exact-fraction numerator and denominator is a **canonical decimal string**: base 10, no sign for non-negative values, no leading zeros, and `"0"` for zero. From `0.2`, a request's exact integer components (a frame, and each numerator and denominator in `points`) must be canonical decimal strings too; any other spelling is `invalid-field` with the rule `decimal-text`. From `0.3` a signed numerator (a duration's `amount`) is canonical decimal text with an optional leading `-`. The tempo keeps its own spelling rules (see "Tempo text"). [CQ3] [CQ14] [SUB D10]
- **Exact fractions.** A fraction is `{ "numerator": "…", "denominator": "…" }` in lowest terms, with a positive denominator, and `0/1` for zero. A fraction in a `0.2` request need not be in lowest terms (`2/14` is accepted and read as `1/7`), but its denominator must be 1 or more; results always give fractions reduced. [CQ3] [SUB D10]
- **Magnitude.** The maximum magnitude of a normalized exact integer component on the wire is `2^127 − 1` (170141183460469231731687303715884105727). A required exact result above it returns `unrepresentable-value`. An intermediate product may exceed the bound even when the reduced result fits, so the engine uses checked arithmetic with reduction or wider intermediates and never gives up exactness to accept a value. For a grid request the bound is a defensive guard that no legal wire request can reach: within the field limits below, the largest frame address is about 6.2 × 10^22 (tempo 0.000001 counting a thirty-second note, meter 32/1, start bar 1,000,000 plus 10,000 bars, sample rate 1,000,000) and fraction components stay far below the bound. It is therefore tested directly in the exact-value layer; see "Where each limit is tested". From `0.2`, `resolve` and `reexpress` requests carry exact fractions and frames of their own, so a legal request can reach the bound: a request component above it, or a point whose reduced output needs a component above it, returns `unrepresentable-value` naming that component or point. Results are never rounded to fit, and a wide intermediate alone never refuses a point whose reduced outputs fit. From `0.3` the bound applies to the required reduced outputs of `locate` and `offset` only, never to a wide intermediate and never to an offset's source coordinate. [CQ8] [CQ17] [CQ18] [SUB D4] [LOC]
- **Frame positions.** A position in time is `{ "frame": "<whole-frame address, the floor>", "remainder": <fraction in [0, 1)> }`, meaning `frame + remainder` frames from the origin. The viewer subtracts the exact viewport origin from such a position before converting the offset to pixels. [CQ3] [CMP]
- **Version.** One string, `"major.minor"`, such as `"0.1"`. The supported versions are `0.1`, `0.2` and `0.3`. [CQ6] [CQ14] [SUB D1] [LOC D-5]

### The shared decoder and who owns what

`GridContract` owns one **shared decoder** for encoded requests. It owns the byte-limit policy, document parsing (including duplicate keys), the version check, the unknown-field check, and the shape checks of every field, and it owns the error rules for them. The decoder takes the bytes of one document and returns a typed request or one `ContractError`.

| Who | Responsibility |
|-----|----------------|
| `GridContract` (shared decoder) | Steps 1 to 5 of the check order below (with step 3b from `0.2`), and encoding results and errors |
| `CommandLineTool` | Enforces the byte cap while reading standard input, then calls the shared decoder |
| `BrowserBridge` | Enforces the same cap on the UTF-8 byte length of the string it receives, then calls the shared decoder |
| `EngineApi` | Semantic validation (steps 6 to 8) for **every** request, whether it was decoded or is a typed Rust request; for a typed request it also checks the version against the supported set that `GridContract` owns |

The byte cap is 1,048,576 bytes of UTF-8 (1 MiB); a document of exactly that size is accepted and one byte more is `limit-exceeded`. A typed Rust call has no encoded document, so it starts at step 6 (in U1, at the two narrow limit checks of step 5b) and is not subject to the byte cap; it still follows every field, arithmetic and result-size limit. The CLI and the bridge never implement steps 1 to 5 themselves, so they cannot diverge. [CQ17] [CMP]

**Large integers.** The encoded-request decoder preserves the original integer token (or an exact representation of it) until its field-limit check has classified it, so a correctly spelled positive integer above a documented maximum returns `limit-exceeded` for that field even when it is too large for the native request type, and one below the minimum returns `positive-whole-number`. The typed Rust API applies the same semantic limits to the values its types can represent; it may use bounded integer types and does not need to carry raw JSON tokens or arbitrary-size integers. The Rust types are a Functional Design choice. From `0.2` the same holds for a request's exact integer strings: the decoder checks their spelling at step 5 (`decimal-text`) and passes them on exactly, whatever their length, so a component above `2^127 − 1` is classified at step 6; it also passes on the entry counts of `points` and `sampleRates` as supplied. [CQ19] [SUB D10]

### What U1 and U2 each validate

U1 speaks this contract (version `0.1`) from the start, but it does not deliver every check. The decoder is complete in U1; semantic validation is U2's, except two narrow limit checks that U1 runs so that every request it accepts stays accepted in U2.

| Step | What it checks | U1 | U2 |
|------|----------------|----|----|
| 1 to 2 | Size, UTF-8, JSON (including duplicate keys), root object | Yes | Same |
| 3 | Version | Yes | Same |
| 4 | Unknown fields | Yes | Same |
| 5 | Basic field shape: missing, wrong type, integer spelling | Yes | Same |
| 5b (U1 only) | Two narrow limits: the tempo digit limits on the tempo text as supplied (before normalizing), then the 64-entry divisions limit (before removing duplicates), in the fixed field order | Yes | Part of step 6 |
| 6 | Field values: rules and input limits | No (apart from 5b) | Yes |
| 7 | Derived values and result size | No | Yes |
| 8 | Support | Two cases only; anything else is `not-yet-supported` | General: every valid request is supported |

Consequences, all deliberate:

- **U1 has not established full semantic validity.** After steps 1 to 5b, a request that is not one of the two supported cases returns `not-yet-supported`, even when its values are invalid. A tempo of `abc` returns `not-yet-supported` in U1 and `invalid-field` (rule `tempo-text`) from U2. A `not-yet-supported` answer therefore never means the request is valid.
- **Every request U1 accepts, U2 accepts.** U1 answers a request with a result only when it is one of the two cases and has passed the decoder and the two narrow limits. Those are the only limits a request in the two cases could break, so U2 returns the same result for every such request, not just for the recorded fixtures. The success fixtures recorded in U1 must still pass in U2, and `not-yet-supported` fixtures recorded in U1 may be superseded in U2, when the same request gets a validation error or a result.
- **Two regression cases guard this.** The tempo `0000000120` reads as exactly 120 but has 7 whole digits, so U1 and U2 both return `limit-exceeded` (`tempo-whole-digits`). A request with 65 division entries that reduce to {5, 6} has more than 64 entries before duplicates are removed, so U1 and U2 both return `limit-exceeded` (`divisions-per-request`). Neither is answered with a result in U1.
- **U1 counts the tempo digits only when the tempo text has the form** digits with an optional decimal point and digits. Any other tempo text passes steps 1 to 5 and returns `not-yet-supported` in U1, and `invalid-field` (`tempo-text`) from U2.
- **A very large integer in a field whose limit U1 does not enforce** (`99999999999999999999999` in `sampleRate`) reaches the end of step 5 as an exact value and returns `not-yet-supported` in U1; from U2 it returns `limit-exceeded` for `sampleRate` (`sample-rate`).
- **U1 accepts the optional `frameRounding: "nearest"` on both supported requests.** Any other value is a string that passes step 5 and falls outside the two cases, so it is `not-yet-supported` in U1 and `invalid-field` (rule `allowed-value`) from U2. [CQ18]

### Specification

```yaml
# shared-schema: TimeTravel messages, contract versions 0.1, 0.2 and 0.3 (JSON Schema vocabulary written as YAML)
# Annotations: x-rule names the invalid-field rule; x-limit names a documented input limit.
# A breach of `minimum` or `pattern` is invalid-field (the x-rule); a value above an x-limit maximum is limit-exceeded.
# Request schemas are strict (additionalProperties: false). Response schemas are open: callers ignore unknown fields.
# A field or definition marked 0.2 exists only in a 0.2 or later request or result; a 0.1 request that uses one gets unknown-field.
# A definition marked 0.3 exists only in a 0.3 request or result; a 0.2 request that names one of its operations gets allowed-value on `operation`.
definitions:
  Version:            # one string; supported versions at 0.3: ["0.1", "0.2", "0.3"]
    type: string
    pattern: '^[0-9]+\.[0-9]+$'
  DecimalString:      # frame addresses, frame counts, fraction components; in a 0.2 request another spelling is invalid-field, rule decimal-text
    type: string
    pattern: '^(0|[1-9][0-9]*)$'          # magnitude at most 2^127 - 1; above it: unrepresentable-value
  Fraction:
    type: object
    required: [numerator, denominator]
    properties:
      numerator:   { $ref: '#/definitions/DecimalString' }
      denominator: { $ref: '#/definitions/DecimalString' }   # greater than 0; lowest terms; 0 is written 0/1
  FramePosition:      # frame + remainder frames from the origin
    type: object
    required: [frame, remainder]
    properties:
      frame:     { $ref: '#/definitions/DecimalString' }
      remainder: { $ref: '#/definitions/Fraction' }          # at least 0 and less than 1
  BoundaryPoint:      # a bar or beat-span boundary in the ruler
    allOf:
      - $ref: '#/definitions/FramePosition'
      - type: object
        properties:
          nearestFrame: { $ref: '#/definitions/DecimalString' }   # present only when frameRounding was requested
  MusicalCoordinate:
    type: object
    required: [bar, span, fraction]
    properties:
      bar:      { type: integer, minimum: 1 }
      span:     { type: integer, minimum: 1 }                # beat span (meter group) number within the bar
      fraction: { $ref: '#/definitions/Fraction' }           # of that span, at least 0 and less than 1

  GridRequest:
    type: object
    additionalProperties: false        # an unknown field: invalid-field, rule unknown-field
    required: [version, tempo, meter, beatGrouping, sampleRate, startBar, barCount, divisions]   # missing: invalid-field, rule required
    properties:                        # listed in the fixed checking order; frameRounding is optional and last
      version:
        type: string                   # missing: required; not a string: wrong-type; not major.minor: version-format
        pattern: '^[0-9]+\.[0-9]+$'    # well formed but not supported: unsupported-version
      operation: { const: grid }       # 0.2 only, optional, default grid; checked at step 3b (see Operation). In a 0.1 request: unknown-field
      tempo:
        type: object
        additionalProperties: false
        required: [value, note]
        properties:
          value:
            type: string               # wrong type: wrong-type
            pattern: '^[0-9]+(\.[0-9]+)?$'   # otherwise invalid-field, rule tempo-text
            x-limit: { whole-digits: { name: tempo-whole-digits, maximum: 6 },
                       decimal-digits: { name: tempo-decimal-digits, maximum: 6 } }   # digits counted as supplied
            x-rule: greater-than-zero  # a value that reads as zero
          note:
            type: string
            enum: [whole, half, quarter, eighth, sixteenth, thirty-second]   # otherwise invalid-field, rule allowed-value
          dotted: { type: boolean, default: false }                          # wrong type: wrong-type
      meter:
        type: object
        additionalProperties: false
        required: [numerator, denominator]
        properties:
          numerator:   { type: integer, minimum: 1, maximum: 32 }            # outside 1 to 32: invalid-field, rule allowed-range (a rule, not an input limit)
          denominator: { type: integer, enum: [1, 2, 4, 8, 16, 32] }         # otherwise invalid-field, rule allowed-value
      beatGrouping:                    # entries add up to the numerator, in notes of the denominator
        type: array
        items: { type: integer, minimum: 1 }     # below 1: positive-whole-number
        x-rule: grouping-sum           # a sum that differs from the numerator, or an empty list
      sampleRate:
        type: integer
        minimum: 1                     # below 1: positive-whole-number
        x-limit: { name: sample-rate, maximum: 1000000 }
      startBar:
        type: integer
        minimum: 1
        x-limit: { name: start-bar, maximum: 1000000 }
      barCount:
        type: integer
        minimum: 1
        x-limit: { name: bar-count, maximum: 10000 }
      divisions:                       # whole-number divisions of a beat span; a repeated division is returned once; an empty list is valid
        type: array
        x-limit: { name: divisions-per-request, maximum: 64 }               # counted before duplicates are removed
        items:
          type: integer
          minimum: 1
          x-limit: { name: division, maximum: 1000000 }
      frameRounding: { type: string, enum: [nearest] }   # optional; otherwise invalid-field, rule allowed-value; adds nearestFrame
  # Integer fields (type: integer) are spelled as an optional minus sign and digits only. A token written with a
  # decimal point or an exponent (1.0, 1e0) is invalid-field, rule whole-number, whatever its value.

  GridResult:
    type: object                       # open: callers ignore unknown result fields
    required: [kind, version, range, bars, positions, unavailableSpans]
    properties:
      kind:    { const: grid-result }
      version: { $ref: '#/definitions/Version' }
      range:                           # half-open: first frame is ceil(start), exclusive end is ceil(end)
        type: object
        required: [startBar, barCount, firstFrame, endFrameExclusive, frameCount]
        properties:
          startBar:          { type: integer }
          barCount:          { type: integer }
          firstFrame:        { $ref: '#/definitions/DecimalString' }
          endFrameExclusive: { $ref: '#/definitions/DecimalString' }
          frameCount:        { $ref: '#/definitions/DecimalString' }
      bars:                            # the ruler: one entry per bar in the range (at most 10,000), always present
        type: array
        items:
          type: object
          required: [bar, start, end, beatSpans]
          properties:
            bar:   { type: integer }
            start: { $ref: '#/definitions/BoundaryPoint' }
            end:   { $ref: '#/definitions/BoundaryPoint' }
            beatSpans:                 # at most 32 per bar (the meter numerator)
              type: array
              maxItems: 32
              items:
                type: object
                required: [span, start, end]
                properties:
                  span:  { type: integer }
                  start: { $ref: '#/definitions/BoundaryPoint' }
                  end:   { $ref: '#/definitions/BoundaryPoint' }
      positions:                       # each position once, in ascending exact musical order; at most 200,000
        type: array
        maxItems: 200000
        items:
          type: object
          required: [coordinate, time, elapsedSeconds, frames, divisions]
          properties:
            coordinate:     { $ref: '#/definitions/MusicalCoordinate' }
            time:           { $ref: '#/definitions/FramePosition' }
            elapsedSeconds: { $ref: '#/definitions/Fraction' }     # exact: (frame + remainder) / sampleRate
            frames:                    # one frame string when the position lies on a frame, otherwise the frame before and the frame after
              type: array
              minItems: 1
              maxItems: 2
              items: { $ref: '#/definitions/DecimalString' }
            divisions:                 # every requested division that reaches this position, ascending
              type: array
              items: { type: integer }
            nearestFrame: { $ref: '#/definitions/DecimalString' }  # present only when frameRounding was requested
      unavailableSpans:                # at most 64 divisions x 32 beat groups = 2,048 entries
        type: array
        maxItems: 2048
        items:                         # one entry per division and beat-group number; it applies to that group in EVERY bar of the range
          type: object
          required: [division, span, reason, framesPerStep]
          properties:
            division:      { type: integer }
            span:          { type: integer }                       # beat-group number within a bar
            reason:        { const: step-shorter-than-one-frame }
            framesPerStep: { $ref: '#/definitions/Fraction' }

  # ---- 0.2: the operation envelope, resolve and reexpress ----
  Operation:          # from 0.2; optional, default grid. Step 3b: not a string (null included): wrong-type; then another string: allowed-value.
    type: string      # The allowed set depends on the request's version: 0.2 grid, resolve, reexpress; 0.3 also locate and offset
    enum: [grid, resolve, reexpress, locate, offset]
  FractionInput:      # 0.2: a fraction in a request; any terms (2/14 reads as 1/7)
    type: object
    additionalProperties: false        # another field: unknown-field
    required: [numerator, denominator]
    properties:
      numerator:   { $ref: '#/definitions/DecimalString' }
      denominator: { $ref: '#/definitions/DecimalString' }   # 0: positive-whole-number
  CoordinateInput:    # 0.2: a coordinate in a request, written as results write it
    type: object
    additionalProperties: false        # another field: unknown-field
    required: [bar, span, fraction]
    properties:
      bar:      { type: integer, minimum: 1, x-limit: { name: bar-number, maximum: 1010000 } }   # below 1: positive-whole-number
      span:     { type: integer, minimum: 1 }                # below 1: positive-whole-number; above the number of beatGrouping entries: allowed-range
      fraction: { $ref: '#/definitions/FractionInput' }      # at least 0; 1 or more: allowed-range
  ResolveRequest:     # 0.2: coordinates to times
    type: object
    additionalProperties: false        # startBar, barCount, sampleRates or any other field: unknown-field
    required: [version, operation, tempo, meter, beatGrouping, sampleRate, points]
    properties:                        # listed in the fixed checking order; divisions and frameRounding are optional
      version:      { $ref: '#/definitions/GridRequest/properties/version' }        # a version that defines resolve: 0.2
      operation:    { const: resolve }
      tempo:        { $ref: '#/definitions/GridRequest/properties/tempo' }
      meter:        { $ref: '#/definitions/GridRequest/properties/meter' }
      beatGrouping: { $ref: '#/definitions/GridRequest/properties/beatGrouping' }
      sampleRate:   { $ref: '#/definitions/GridRequest/properties/sampleRate' }
      points:                          # may be empty
        type: array
        x-limit: { name: points-per-request, maximum: 10000 }   # counted as supplied, before the entries
        items: { $ref: '#/definitions/CoordinateInput' }
      divisions:    { $ref: '#/definitions/GridRequest/properties/divisions' }      # optional here, default []; used for membership and unavailableSpans
      frameRounding: { type: string, enum: [nearest] }          # optional; adds nearestFrame to every point
  ReexpressRequest:   # 0.2: times at other sample rates
    type: object
    additionalProperties: false        # startBar, barCount, divisions or any other field: unknown-field
    required: [version, operation, tempo, meter, beatGrouping, sampleRate, points, sampleRates]
    properties:                        # listed in the fixed checking order; frameRounding is optional
      version:      { $ref: '#/definitions/GridRequest/properties/version' }        # a version that defines reexpress: 0.2
      operation:    { const: reexpress }
      tempo:        { $ref: '#/definitions/GridRequest/properties/tempo' }
      meter:        { $ref: '#/definitions/GridRequest/properties/meter' }
      beatGrouping: { $ref: '#/definitions/GridRequest/properties/beatGrouping' }
      sampleRate:   { $ref: '#/definitions/GridRequest/properties/sampleRate' }    # the rate of every frame-position point
      points:                          # may be empty
        type: array
        x-limit: { name: points-per-request, maximum: 10000 }   # counted as supplied, before the entries
        items: { $ref: '#/definitions/ReexpressPoint' }
      sampleRates:                     # the target rates, answered in this order; a repeated rate is answered again
        type: array
        minItems: 1                    # an empty list: allowed-range
        x-limit: { name: sample-rates-per-request, maximum: 8 } # counted as supplied, before the entries
        items: { type: integer, minimum: 1, x-limit: { name: sample-rate, maximum: 1000000 } }
      frameRounding: { type: string, enum: [nearest] }          # optional; adds nearestFrame to every rate entry
  ReexpressPoint:     # 0.2: exactly one form, {coordinate} or {frame, remainder}; otherwise invalid-field, rule item-form, at points[i]
    type: object
    additionalProperties: false
    properties:
      coordinate: { $ref: '#/definitions/CoordinateInput' }
      frame:      { $ref: '#/definitions/DecimalString' }       # a whole frame at sampleRate
      remainder:  { $ref: '#/definitions/FractionInput' }       # with frame only; optional, default 0/1; 1 or more: allowed-range
    oneOf:
      - { required: [coordinate], not: { anyOf: [ { required: [frame] }, { required: [remainder] } ] } }
      - { required: [frame], not: { required: [coordinate] } }
  ResolveResult:      # 0.2
    type: object                       # open: callers ignore unknown result fields
    required: [kind, version, points, unavailableSpans]
    properties:
      kind:    { const: resolve-result }
      version: { $ref: '#/definitions/Version' }                # the request's version
      points:                          # entry i answers points[i]: request order, repeats kept; at most 10,000
        type: array
        maxItems: 10000
        items: { $ref: '#/definitions/GridResult/properties/positions/items' }   # a grid position; its coordinate is the request's, reduced
      unavailableSpans: { $ref: '#/definitions/GridResult/properties/unavailableSpans' }   # what a grid request with the same timeline and divisions returns
  ReexpressResult:    # 0.2
    type: object                       # open: callers ignore unknown result fields
    required: [kind, version, points]
    properties:
      kind:    { const: reexpress-result }
      version: { $ref: '#/definitions/Version' }                # the request's version
      points:                          # entry i answers points[i]: request order, repeats kept; at most 10,000
        type: array
        maxItems: 10000
        items:
          type: object
          required: [elapsedSeconds, atRates]
          properties:
            elapsedSeconds: { $ref: '#/definitions/Fraction' }  # exact: the point's time / sampleRate
            atRates:                   # entry j answers sampleRates[j]; at most 8
              type: array
              maxItems: 8
              items:
                type: object
                required: [sampleRate, time, frames]
                properties:
                  sampleRate:   { type: integer }
                  time:         { $ref: '#/definitions/FramePosition' }   # elapsedSeconds x sampleRate, exact
                  frames:       { $ref: '#/definitions/GridResult/properties/positions/items/properties/frames' }
                  nearestFrame: { $ref: '#/definitions/DecimalString' }  # present only when frameRounding was requested

  # ---- 0.3: locate and offset ----
  SignedDecimalString: { type: string, pattern: '^(0|-?[1-9][0-9]*)$' }   # "-0", "+1", "01": decimal-text; above 2^127-1 in magnitude: unrepresentable-value
  SignedFractionInput:
    type: object
    additionalProperties: false
    required: [numerator, denominator]
    properties:
      numerator:   { $ref: '#/definitions/SignedDecimalString' }
      denominator: { $ref: '#/definitions/DecimalString' }       # 0: positive-whole-number
  TimeInput:          # exactly one form: {frame, remainder?} or {seconds}; otherwise item-form at times[i]
    type: object
    additionalProperties: false
    properties:
      frame:     { $ref: '#/definitions/DecimalString' }
      remainder: { $ref: '#/definitions/FractionInput' }          # with frame only; at least 0 and below 1
      seconds:   { $ref: '#/definitions/FractionInput' }          # at least 0
    oneOf:
      - { required: [frame], not: { required: [seconds] } }
      - { required: [seconds], not: { anyOf: [ { required: [frame] }, { required: [remainder] } ] } }
  DurationInput:
    type: object
    additionalProperties: false
    required: [amount, unit]
    properties:
      amount: { $ref: '#/definitions/SignedFractionInput' }
      unit:   { type: string, enum: [frames, seconds, whole-notes, bars, spans] }   # another string: allowed-value; not a string: wrong-type
  LocateRequest:      # 0.3: times to coordinates, with optional quantization
    type: object
    additionalProperties: false        # startBar, barCount, points, items, sampleRates or any other field: unknown-field
    required: [version, operation, tempo, meter, beatGrouping, sampleRate, times]
    properties:                        # listed in the fixed checking order; divisions and frameRounding are optional
      version: { $ref: '#/definitions/GridRequest/properties/version' }   # a version that defines locate: 0.3
      operation: { const: locate }
      tempo: { $ref: '#/definitions/GridRequest/properties/tempo' }
      meter: { $ref: '#/definitions/GridRequest/properties/meter' }
      beatGrouping: { $ref: '#/definitions/GridRequest/properties/beatGrouping' }
      sampleRate: { $ref: '#/definitions/GridRequest/properties/sampleRate' }
      times: { type: array, x-limit: { name: points-per-request, maximum: 10000 }, items: { $ref: '#/definitions/TimeInput' } }   # may be empty; counted as supplied, before the entries
      divisions: { $ref: '#/definitions/GridRequest/properties/divisions' }   # optional, default []; when not empty every time is also quantized to the nearest tick
      frameRounding: { type: string, enum: [nearest] }                        # optional; adds nearestFrame to every position
  OffsetRequest:      # 0.3: a coordinate plus a signed duration
    type: object
    additionalProperties: false        # startBar, barCount, points, times, sampleRates or any other field: unknown-field
    required: [version, operation, tempo, meter, beatGrouping, sampleRate, items]
    properties:
      version: { $ref: '#/definitions/GridRequest/properties/version' }   # a version that defines offset: 0.3
      operation: { const: offset }
      tempo: { $ref: '#/definitions/GridRequest/properties/tempo' }
      meter: { $ref: '#/definitions/GridRequest/properties/meter' }
      beatGrouping: { $ref: '#/definitions/GridRequest/properties/beatGrouping' }
      sampleRate: { $ref: '#/definitions/GridRequest/properties/sampleRate' }
      items:                           # may be empty; counted as supplied, before the entries
        type: array
        x-limit: { name: points-per-request, maximum: 10000 }
        items:
          type: object
          additionalProperties: false
          required: [from, by]         # a missing by: required, at items[i].by
          properties:
            from: { $ref: '#/definitions/CoordinateInput' }
            by:   { $ref: '#/definitions/DurationInput' }
      divisions: { $ref: '#/definitions/GridRequest/properties/divisions' }   # optional, default []; they decide each target's divisions and the unavailableSpans, and add no points
      frameRounding: { type: string, enum: [nearest] }                        # optional; adds nearestFrame to every target
  LocateResult:       # 0.3
    type: object                       # open
    required: [kind, version, located, unavailableSpans]
    properties:
      kind: { const: locate-result }
      version: { $ref: '#/definitions/Version' }                # the request's version
      located:                         # entry i answers times[i]: request order, repeats kept; at most 10,000
        type: array
        maxItems: 10000
        items:
          type: object
          required: [point]
          properties:
            point:       { $ref: '#/definitions/GridResult/properties/positions/items' }   # the coordinate of the time, reduced; divisions always present
            nearestTick: { $ref: '#/definitions/GridResult/properties/positions/items' }   # with residual; only when divisions is not empty and one is available somewhere
            residual:    { $ref: '#/definitions/SignedFraction' }                         # in frames: the time minus the tick's time; positive when the time is after the tick
      unavailableSpans: { $ref: '#/definitions/GridResult/properties/unavailableSpans' }   # what a grid request with the same timeline and divisions returns; [] when divisions is empty
  OffsetResult:       # 0.3: the shape of ResolveResult
    type: object                       # open
    required: [kind, version, points, unavailableSpans]
    properties:
      kind: { const: offset-result }
      version: { $ref: '#/definitions/Version' }                # the request's version
      points: { type: array, maxItems: 10000, items: { $ref: '#/definitions/GridResult/properties/positions/items' } }   # entry i answers items[i]: request order, repeats kept
      unavailableSpans: { $ref: '#/definitions/GridResult/properties/unavailableSpans' }
  SignedFraction:     # 0.3: a result fraction that may be negative: reduced, positive denominator
    type: object
    required: [numerator, denominator]
    properties:
      numerator:   { $ref: '#/definitions/SignedDecimalString' }
      denominator: { $ref: '#/definitions/DecimalString' }

  ContractError:
    type: object                       # open: callers ignore unknown fields
    required: [kind, version, code, message]
    properties:
      kind:             { const: error }
      version:          { $ref: '#/definitions/Version' }   # the request's version once step 3 has identified it as supported; before that, 0.1 in this release
      requestedVersion: { type: string }                    # present when the requested version can be read as a string
      code:
        enum: [malformed-request, invalid-field, unsupported-version, limit-exceeded,
               unrepresentable-value, not-yet-supported, internal-failure]
      message:          { type: string }                    # plain language, shown first
      field:            { type: string }                    # the request path at fault; see the vocabulary below
      rule:             { type: string }                    # a public rule name; see the vocabulary below
      limit:
        type: object
        required: [name, value]
        properties:
          name:  { type: string }                           # a public limit name; see the vocabulary below
          value: { $ref: '#/definitions/DecimalString' }
      suggestion:       { type: string }                    # for example a narrower range, fewer rows or a coarser division
      supportedVersions:
        type: array
        items: { $ref: '#/definitions/Version' }
```

### What each position and field means

- **Positions are shared.** A position appears once, however many requested divisions reach it. `divisions` lists every requested division that reaches it, ascending. The start of a beat span (fraction `0/1`) is in `positions` only when at least one requested division is available in that span, and then every available requested division reaches it; when no eligible requested division reaches a span start, that boundary stays in the ruler (`bars` and `beatSpans`, which are always returned) and is not added to `positions`. The end of a span belongs to the next span. [REQ FR4.3, FR4.7] [CQ18]
- **Range.** For a start bar and a bar count, `firstFrame` is the first whole frame at or after the range start and `endFrameExclusive` is the first whole frame at or after the range end; every frame in `[firstFrame, endFrameExclusive)` is in the range. Adjacent ranges meet with no gap and no overlap. This half-open rule is settled and is unrelated to rounding a single position. [REQ FR2.2, FR2.6, FR2.7]
- **Frames of a position.** `frames` holds one frame when `remainder` is `0/1`, and otherwise the frame before and the frame after. A position between two frames is never replaced by a rounded frame. [REQ FR3.2, FR3.3]
- **Opt-in nearest frame.** Only when the request has `frameRounding: "nearest"`, every position carries `nearestFrame`, and so does every bar and beat-span boundary point in the ruler. It is the nearest whole frame, with an exact half going to the later frame. It is separate from range membership and leaves the exact coordinate, `time`, `frames`, `divisions` and the `range` unchanged. Without the option the field is omitted everywhere. [CQ5] [CQ15] [CQ17]
- **Order.** Positions are in ascending exact musical order, so the same request always gives the same list; identical requests under the same version give identical data on every surface. [REQ FR4.7, FR5.2, NFR10]
- **Empty divisions.** `divisions: []` is valid and returns `range` and `bars` with empty `positions` and `unavailableSpans`. [REQ FR4.8]
- **Unavailable spans.** A division whose step inside a beat group is under one frame is never dropped silently. With one tempo and one meter for the whole timeline, a beat group has the same length in every bar, so a division is available or unavailable for a group in all bars alike. An entry is therefore written once per division and beat-group number and applies to that group in **every bar of the range**, listed by ascending division and then by beat-group number (fixed in U2's Functional Design so that results are deterministic). There are at most 64 divisions and 32 beat groups, so at most 2,048 entries, however large the range or however empty `positions` is. A division whose step is exactly one frame or more is available. [REQ FR4.4] [CQ17]

### Operations (from 0.2)

- **Naming the operation.** A `0.2` request may name its operation in `operation`: `grid` (the default when the field is omitted), `resolve` or `reexpress`. The timeline fields `tempo`, `meter`, `beatGrouping` and `sampleRate` keep their `0.1` meaning, rules, order and errors in every operation; `startBar` and `barCount` belong to `grid` only, and `divisions` to `grid` and `resolve`. A `0.2` grid request is a `0.1` request with the version `"0.2"`, and its answer is the same document with `"version": "0.2"`. In a `0.1` request `operation` is an unknown field, so every answer to a `0.1` request stays what it was. [SUB D1]
- **Results.** A result is `{ "kind": "<operation>-result", "version": "<the request's version>", … }`; the grid's stays `grid-result`. A list in a result answers the request's list entry by entry: entry i answers entry i, in request order, with repeats kept. Grid positions, by contrast, are shared and sorted.
- **Exact values in a request.** A frame, and a fraction's numerator and denominator, are canonical decimal strings (otherwise `decimal-text`); a component above `2^127 − 1` is `unrepresentable-value` at its own path, such as `points[0].fraction.denominator`. A coordinate is written as results write it: `bar` from 1 to 1,010,000 (`positive-whole-number`; limit `bar-number`), `span` from 1 to the number of `beatGrouping` entries (`positive-whole-number`; `allowed-range`) and `fraction` at least 0 and below 1 (`allowed-range`), in any terms. A frame position is `{ "frame": "…", "remainder": {…} }` at the request's `sampleRate`; `remainder` is optional (default `0/1`) and below 1 (`allowed-range`). [SUB D10]
- **`resolve`.** A coordinate's time is (bar − 1) × B + start + fraction × length frames, where B is the length of a bar and start and length are the span's: the formula the grid uses for its positions. Each entry of the result's `points` has the shape of a grid position, with the same meanings: the coordinate (reduced), `time`, `elapsedSeconds`, `frames`, `divisions` and, with `frameRounding: "nearest"`, `nearestFrame`. `divisions` lists, ascending, each requested division that is available in that span and reaches the point (fraction × division is a whole number); it is `[]` when the request has none. `unavailableSpans` is the list a grid request with the same timeline and divisions returns. Resolving the coordinate of a grid position, with the same divisions and rounding, gives that position exactly.
- **`reexpress`.** Each entry of `points` is either a coordinate, `{ "coordinate": {…} }`, resolved as above, or a frame position at `sampleRate`. Its `elapsedSeconds` s is its time ÷ `sampleRate`, exactly. At each target rate r in `sampleRates`, in the order given, its time is s × r, split into `frame` and `remainder` as everywhere else, with `frames` and, on request, `nearestFrame` as for a position. No coordinate is returned, so a frame position is accepted whatever bar it falls in. At the request's own `sampleRate` a point's time comes back exactly.
- **The coordinate of a time.** A time t from 0 up to, but not including, the start of bar 1,010,001 has exactly one coordinate: its bar is floor(t ÷ B) + 1; its span is the one whose half-open interval [start, end) in that bar holds t; its fraction is (t − start) ÷ length. A time on a span or bar boundary belongs to the later span, with fraction `0/1`, as a tick does, and resolve maps the coordinate back to t exactly. No `0.2` operation returns the coordinate of a time; `locate` does from `0.3`. The shared inverse fixtures (C4, `InverseCase`) pin this correspondence in both directions: resolve is checked against them from `0.2`, and `locate` (from `0.3`) reproduces them unchanged. [SUB D13] [LOC]
- **Exact results.** Results stay exact. A point whose reduced output needs a component above `2^127 − 1` is refused with `unrepresentable-value`, its `field` naming the point (`points[1]`). A wide intermediate alone never refuses a point whose reduced outputs fit, and nothing is rounded to fit. [SUB D4]
- **All or nothing.** A request with `points` returns a result for every point, or one error that names the first failing item in the check order below. [SUB D5]

### Operations (from 0.3)

- **The operation set depends on the request's version.** `operation` allows `grid`, `resolve` and `reexpress` in a `0.2` request and those three plus `locate` and `offset` in a `0.3` request; any other string is `allowed-value`, and the message names the set of the request's own version ("Operation must be one of grid, resolve or reexpress." in `0.2`; "Operation must be one of grid, resolve, reexpress, locate or offset." in `0.3`). A `0.2` request that names `locate` or `offset`, with or without its fields, is refused exactly as before, and a `0.1` request that names any operation is still `unknown-field` on `operation`. A `0.3` `grid`, `resolve` or `reexpress` request is the `0.2` request with the version `"0.3"`, and its result is the `0.2` document with `"version": "0.3"`. Every result carries the version of its request. Result kinds: `locate-result` and `offset-result`. [LOC D-5]
- **A time (in `locate`)** is exactly one of `{ "frame": "…", "remainder": {…} }` (`frame + remainder` frames; `remainder` optional, default `0/1`, at least 0 and below 1) or `{ "seconds": {…} }` (`seconds × sampleRate` frames, exactly; any terms, at least 0). Neither form, both, or a `remainder` with `seconds` or without `frame` is `invalid-field`, rule `item-form`, at `times[i]`. A time before the origin cannot be written: a sign is `decimal-text`.
- **A signed fraction** is `{ "numerator": "…", "denominator": "…" }`; the numerator is canonical decimal text with an optional leading `-` (`"-0"`, `"+1"` and `"01"` are `decimal-text`), the denominator canonical decimal text of 1 or more; terms need not be lowest. A component above `2^127 − 1` in magnitude is `unrepresentable-value` at its own path.
- **`locate`.** `times` (may be empty, at most 10,000, counted as supplied before the entries), then optional `divisions` and `frameRounding`, as in `resolve`. `located[i]` answers `times[i]`, in request order with repeats kept: `point` is a grid position holding the coordinate of the time (reduced), its `time` (as given), `elapsedSeconds`, `frames`, `nearestFrame` (with `frameRounding`) and `divisions` (always present; the requested divisions available in the point's span that reach it). When `divisions` is not empty **and** at least one requested division is available in some span, `located[i]` also has `nearestTick`, a position of the same shape, and `residual`, the signed fraction time − the tick's time, in frames (positive when the time is after the tick, negative when before). They are absent when `divisions` is `[]` and when no requested division is available anywhere. `unavailableSpans` is what a grid request with the same timeline and divisions returns (`[]` when `divisions` is empty). Nothing is rounded: the only roundings are `nearestFrame` and the choice of a tick. [LOC D-1, D-2]
- **Quantization.** The candidates are the ticks of the requested divisions, exactly the positions a grid request with the same divisions would return, over every bar from 1 up: in each span where at least one requested division is available (a step of one frame or more), each available division `d` contributes the points `j/d` of the span, so a span's start is a tick when any requested division is available there. A span where none is available has no tick, and there is no tick before the origin. The nearest tick is the one with the smallest exact distance, in any span and any bar; **a tie goes to the later tick** (the rule `nearestFrame` uses for an exact half), a time that is a tick chooses it with residual 0, and when no tick exists before the time the nearest is the first after it. The tick chosen is the true nearest, whatever bar it is in; in a bar above 1,010,000 it is `limit-exceeded` (`bar-number`) at `times[i]`. The work per time depends on the number of divisions and spans, never on a division's value, and `positions` does not apply. [LOC D-2, D-4]
- **`offset`.** `items` (may be empty, at most 10,000, counted as supplied), each `{ "from": <coordinate>, "by": { "amount": <signed fraction>, "unit": "<unit>" } }` with both `by` fields required; then optional `divisions` and `frameRounding`. The units are `frames` (1 frame), `seconds` (the sample rate in frames), `whole-notes` (W frames), `bars` (B frames) and `spans` (one beat span, whatever its length), where W = 60 × sampleRate ÷ (T × v) for the tempo T and the counted note's value v (times 3/2 when dotted) and B = W × numerator ÷ denominator. For the first four units the target time is the time of `from` plus `amount` × the unit's length; for `spans` the span count c = (bar − 1) × n + (span − 1) + fraction moves by `amount` and the target is the coordinate of the new count (the fraction of `from` is kept; a span is one unit, so in 7/8 grouped 2+2+3 it moves 24,000, 24,000 or 36,000 frames). A landing on a span boundary is the later span with fraction `0/1`, on a bar line the later bar. The result `points[i]` answers `items[i]` and is a grid position of the target (the shape of a `resolve` point); `divisions` decide each target's `divisions` and the `unavailableSpans`, and add no points. [LOC D-3]
- **What is bounded.** The bound `2^127 − 1` applies to the **required reduced outputs** only: for `locate` the point (coordinate fraction, time frame and remainder, elapsed seconds, frames) and, with divisions, the nearest tick's position and the residual; for `offset` the target position. A source `from` coordinate is a request component, not an output, so an offset may start from a coordinate `resolve` would refuse and land on a target that fits. Every intermediate may be wider than the bound and never refuses. The reduced denominator of a residual divides the least common multiple of the denominators of the time and of the tick's time. [LOC]
- **Edges.** A target before the start of bar 1, beat 1 is `invalid-field`, rule `before-origin`, at `items[i].by` (never clamped); a target exactly at the origin is valid. A located or computed bar above 1,010,000 is `limit-exceeded` (`bar-number`) at `times[i]` (a located time or a quantized tick) or `items[i].by` (an offset target). A target output above the bound after reduction is `unrepresentable-value` at `items[i]`. [LOC D-4]
- **All or nothing.** As for `0.2`: every item is answered or the request gets one error naming the first failing item in the check order below. [LOC]

### Examples

Each JSON example below is validated against the schema above (requests against `GridRequest`, `ResolveRequest` or `ReexpressRequest`, results and their parts against the matching result, errors against `ContractError`), in addition to being parsed.

The two requests U1 supports (120 quarter-note BPM, 4/4 grouped 1+1+1+1, 48 kHz, from bar 1):

```json
{ "version": "0.1", "tempo": { "value": "120", "note": "quarter" },
  "meter": { "numerator": 4, "denominator": 4 }, "beatGrouping": [1, 1, 1, 1],
  "sampleRate": 48000, "startBar": 1, "barCount": 1, "divisions": [5, 6] }
```

```json
{ "version": "0.1", "tempo": { "value": "120", "note": "quarter" },
  "meter": { "numerator": 4, "denominator": 4 }, "beatGrouping": [1, 1, 1, 1],
  "sampleRate": 48000, "startBar": 1, "barCount": 2, "divisions": [2, 3, 4, 5, 6], "frameRounding": "nearest" }
```

A complete result with an empty division list (one bar, the same settings): the range and ruler only.

```json
{ "kind": "grid-result", "version": "0.1",
  "range": { "startBar": 1, "barCount": 1, "firstFrame": "0", "endFrameExclusive": "96000", "frameCount": "96000" },
  "bars": [ { "bar": 1,
    "start": { "frame": "0", "remainder": { "numerator": "0", "denominator": "1" } },
    "end": { "frame": "96000", "remainder": { "numerator": "0", "denominator": "1" } },
    "beatSpans": [
      { "span": 1, "start": { "frame": "0", "remainder": { "numerator": "0", "denominator": "1" } }, "end": { "frame": "24000", "remainder": { "numerator": "0", "denominator": "1" } } },
      { "span": 2, "start": { "frame": "24000", "remainder": { "numerator": "0", "denominator": "1" } }, "end": { "frame": "48000", "remainder": { "numerator": "0", "denominator": "1" } } },
      { "span": 3, "start": { "frame": "48000", "remainder": { "numerator": "0", "denominator": "1" } }, "end": { "frame": "72000", "remainder": { "numerator": "0", "denominator": "1" } } },
      { "span": 4, "start": { "frame": "72000", "remainder": { "numerator": "0", "denominator": "1" } }, "end": { "frame": "96000", "remainder": { "numerator": "0", "denominator": "1" } } } ] } ],
  "positions": [], "unavailableSpans": [] }
```

A position on a frame (the first half-beat, reached by divisions 2, 4 and 6 in the two-bar viewer request):

```json
{ "coordinate": { "bar": 1, "span": 1, "fraction": { "numerator": "1", "denominator": "2" } },
  "time": { "frame": "12000", "remainder": { "numerator": "0", "denominator": "1" } },
  "elapsedSeconds": { "numerator": "1", "denominator": "4" },
  "frames": ["12000"],
  "divisions": [2, 4, 6] }
```

The first 1/5 and 1/6 ticks of the one-bar request (divisions 5 and 6) are at frames 4,800 and 4,000, 800 frames apart:

```json
[ { "coordinate": { "bar": 1, "span": 1, "fraction": { "numerator": "1", "denominator": "6" } },
    "time": { "frame": "4000", "remainder": { "numerator": "0", "denominator": "1" } },
    "elapsedSeconds": { "numerator": "1", "denominator": "12" }, "frames": ["4000"], "divisions": [6] },
  { "coordinate": { "bar": 1, "span": 1, "fraction": { "numerator": "1", "denominator": "5" } },
    "time": { "frame": "4800", "remainder": { "numerator": "0", "denominator": "1" } },
    "elapsedSeconds": { "numerator": "1", "denominator": "10" }, "frames": ["4800"], "divisions": [5] } ]
```

The same 1/5 tick when `frameRounding: "nearest"` is requested (U1 accepts the option on both of its supported requests; an on-frame position returns its own frame):

```json
{ "coordinate": { "bar": 1, "span": 1, "fraction": { "numerator": "1", "denominator": "5" } },
  "time": { "frame": "4800", "remainder": { "numerator": "0", "denominator": "1" } },
  "elapsedSeconds": { "numerator": "1", "denominator": "10" },
  "frames": ["4800"], "nearestFrame": "4800", "divisions": [5] }
```

A position between two frames (not in U1; one seventh of a beat at 120 quarter-note BPM, 4/4 and 48 kHz is 24,000/7 frames, which is 3,428 and 4/7; nearest is 3,429):

```json
{ "coordinate": { "bar": 1, "span": 1, "fraction": { "numerator": "1", "denominator": "7" } },
  "time": { "frame": "3428", "remainder": { "numerator": "4", "denominator": "7" } },
  "elapsedSeconds": { "numerator": "1", "denominator": "14" },
  "frames": ["3428", "3429"], "nearestFrame": "3429", "divisions": [7] }
```

Nearest differs from "the first frame at or after" (128 quarter-note BPM, 4/4, 44.1 kHz): a beat is 20,671.875 frames, so the first 1/5 tick is 4,134 and 3/8 frames, and the nearest frame is 4,134 where the first frame at or after would be 4,135:

```json
{ "coordinate": { "bar": 1, "span": 1, "fraction": { "numerator": "1", "denominator": "5" } },
  "time": { "frame": "4134", "remainder": { "numerator": "3", "denominator": "8" } },
  "elapsedSeconds": { "numerator": "3", "denominator": "32" },
  "frames": ["4134", "4135"], "nearestFrame": "4134", "divisions": [5] }
```

A bar boundary between frames (128 quarter-note BPM, 4/4, 44.1 kHz, `frameRounding: "nearest"`): bar 2 begins at 82,687.5 frames, so its start point rounds to 82,688 (an exact half goes to the later frame). The range rule is separate: bar 1 is frames 0 to 82,687 and bar 2 is frames 82,688 to 165,374.

```json
{ "frame": "82687", "remainder": { "numerator": "1", "denominator": "2" }, "nearestFrame": "82688" }
```

An unavailable span (120 quarter-note BPM, 4/4, 48 kHz): division 24,001 has a step of 24,000/24,001 frames in each one-beat group, which is under one frame. One entry per group, each applying to every bar in the range (division 24,000 has a step of exactly one frame and is available):

```json
{ "division": 24001, "span": 1, "reason": "step-shorter-than-one-frame",
  "framesPerStep": { "numerator": "24000", "denominator": "24001" } }
```

From `0.2`, a `resolve` request and its result (one seventh of a beat, the position shown above):

```json
{ "version": "0.2", "operation": "resolve", "tempo": { "value": "120", "note": "quarter" },
  "meter": { "numerator": 4, "denominator": 4 }, "beatGrouping": [1, 1, 1, 1], "sampleRate": 48000,
  "points": [ { "bar": 1, "span": 1, "fraction": { "numerator": "1", "denominator": "7" } } ],
  "divisions": [7], "frameRounding": "nearest" }
```

```json
{ "kind": "resolve-result", "version": "0.2",
  "points": [ { "coordinate": { "bar": 1, "span": 1, "fraction": { "numerator": "1", "denominator": "7" } },
    "time": { "frame": "3428", "remainder": { "numerator": "4", "denominator": "7" } },
    "elapsedSeconds": { "numerator": "1", "denominator": "14" },
    "frames": ["3428", "3429"], "nearestFrame": "3429", "divisions": [7] } ],
  "unavailableSpans": [] }
```

A `reexpress` request and its result (the same point at 44.1, 48 and 96 kHz; at 44.1 kHz it lands on a whole frame):

```json
{ "version": "0.2", "operation": "reexpress", "tempo": { "value": "120", "note": "quarter" },
  "meter": { "numerator": 4, "denominator": 4 }, "beatGrouping": [1, 1, 1, 1], "sampleRate": 48000,
  "points": [ { "coordinate": { "bar": 1, "span": 1, "fraction": { "numerator": "1", "denominator": "7" } } } ],
  "sampleRates": [44100, 48000, 96000] }
```

```json
{ "kind": "reexpress-result", "version": "0.2",
  "points": [ { "elapsedSeconds": { "numerator": "1", "denominator": "14" },
    "atRates": [
      { "sampleRate": 44100, "time": { "frame": "3150", "remainder": { "numerator": "0", "denominator": "1" } }, "frames": ["3150"] },
      { "sampleRate": 48000, "time": { "frame": "3428", "remainder": { "numerator": "4", "denominator": "7" } }, "frames": ["3428", "3429"] },
      { "sampleRate": 96000, "time": { "frame": "6857", "remainder": { "numerator": "1", "denominator": "7" } }, "frames": ["6857", "6858"] } ] } ] }
```

### Limits, in one place

| Limit identifier (`limit.name`) | Value | What it bounds |
|---------------------------------|-------|----------------|
| `request-bytes` | 1,048,576 | The encoded request, in UTF-8 bytes (command line and bridge only) |
| `json-nesting-depth` | 64 | How deeply objects and arrays are nested in the encoded request (command line and bridge only). Depth is the number of objects and arrays open at the same time: the root object is level 1, each object or array inside another adds one, and strings, numbers, `true`, `false` and `null` add none. 64 levels are accepted and level 65 is refused. |
| `tempo-whole-digits` | 6 | Digits before the decimal point in the tempo text, counted as supplied |
| `tempo-decimal-digits` | 6 | Digits after the decimal point in the tempo text, counted as supplied |
| `sample-rate` | 1,000,000 | The sample rate in Hz, and from 0.2 each target rate in `sampleRates` |
| `start-bar` | 1,000,000 | The start bar |
| `bar-count` | 10,000 | The number of bars |
| `division` | 1,000,000 | One division number |
| `divisions-per-request` | 64 | Divisions supplied, before duplicates are removed |
| `positions` | 200,000 | The length of `positions` after exact deduplication, span starts included |
| `points-per-request` | 10,000 | From 0.2: the entries of `points` in a `resolve` or `reexpress` request, counted as supplied; from 0.3 also the entries of `times` in a `locate` request and of `items` in an `offset` request |
| `bar-number` | 1,010,000 | From 0.2: the bar of a coordinate in a request; from 0.3 also the bar of a located time, of a quantized tick and of an offset target |
| `sample-rates-per-request` | 8 | From 0.2: the entries of `sampleRates` in a `reexpress` request, counted as supplied |
| `exact-integer-magnitude` | 2^127 − 1 | The magnitude of a normalized exact integer component (`unrepresentable-value`, not `limit-exceeded`); from 0.2 also of each exact integer component of a request, as written; from 0.3 of each required reduced output of `locate` and `offset` (never of an intermediate or of an offset's source coordinate) |

- A value at a limit is accepted and the first value beyond it is refused. A well-formed value above a documented input limit is `limit-exceeded`, with `limit.name` and `limit.value` (a decimal string) and, for `positions`, a `suggestion`. A value below a field's minimum is `invalid-field` (rule `positive-whole-number`). The meter numerator range 1 to 32 and the allowed denominators are rules, not input limits, so they are `invalid-field`. [REQ FR1.7, FR1.8]
- **What the budget counts.** The `positions` limit is the maximum length of the `positions` list after exact deduplication; a position shared by several divisions counts once and a span start that is in `positions` counts as a position. The engine counts before it allocates that list: it merges the ordered subdivision streams by exact position, counts a shared tick once and rejects as soon as the count reaches 200,001. The counting pass may use bounded working state for the merge but stores no positions and builds no result. A division reported as unavailable in a group contributes no positions. One-frame eligibility and this budget are separate checks. [CQ8] [CQ16] [CQ17] [REQ FR4.4, FR4.6]
- **What bounds the rest of the result.** The ruler is bounded by the bar count (at most 10,000 bars) and the beat groups per bar (at most 32, the meter numerator), so at most 320,000 beat-span entries; `bars` is returned even when `divisions` is empty. The unavailable spans are bounded at 2,048 entries (see "What each position and field means"). Nothing else in a result grows with the range. From `0.2`, a `resolve` result has one entry per point (at most 10,000) and the same at most 2,048 unavailable spans, and a `reexpress` result has one entry per point with one entry per target rate (at most 80,000 rate entries); `positions` does not apply to either. From `0.3`, a `locate` result has one entry per time (at most 10,000, each with at most a point, a nearest tick and a residual) and an `offset` result one point per item (at most 10,000), each with the same at most 2,048 unavailable spans; `positions` does not apply to them either.
- There is no separate limit on the sum of the start bar and the bar count: each has its own limit, so the largest request has an inclusive end bar of 1,009,999 and an exclusive end bar of 1,010,000, far inside the exact bound. (Recorded in U2's Functional Design, rule BR3.4; the sentence of AC1.2.5 about a sum above the limit does not apply.) That exclusive end is why `bar-number` is 1,010,000: a coordinate in a `0.2` request can name the first point of bar 1,010,000, where the largest grid range ends. [CQ17] [SUB D11]
- The 1 MiB byte cap applies to **encoded** command line and WebAssembly requests only. The viewer's own bar bound `N` stays open (browser design, within Functional Design); the bars it shows must fit within both `N` and the request limit of 10,000 bars. [CQ17]

#### Expected sizes and timings of the largest results (measured in U2)

Recorded on 2026-12-01 on an Apple M1 Pro (10 logical processors, 32 GiB), macOS 26.7.3, Rust 1.93.1 release builds, headless Chrome 158.0.8127.89. Native time is decode, `EngineApi` and serialize; bridge time adds the copy across the WebAssembly boundary and `JSON.parse` of the result. Warm 95th percentile after warm-up, over 50 measured runs (500 for the typical request). These are baselines for planning, not limits and not merge gates; the cases are `measure/cases.txt` (NFR3.4).

| Case | Request | Encoded response | Native p95 | Bridge p95 (Chrome) | WebAssembly linear memory | Native peak memory, one request |
|------|---------|------------------|------------|---------------------|---------------------------|---------------------------------|
| a | typical: 2 bars, 120 BPM, 4/4, 48 kHz, divisions 2 to 6 | 25,305 bytes | 0.101 ms | 0.250 ms | 1.2 MiB | 2 MiB |
| c | 200,000 positions: 1 bar of 4/4 at 192 kHz, division 50,000 | 54,458,095 bytes | 225.6 ms | 579.4 ms | 234.6 MiB | 251 MiB |
| d | ruler only: 10,000 bars of 4/4, no divisions | 8,397,510 bytes | 28.5 ms | 66.6 ms | 45.0 MiB | 47 MiB |
| e | largest ruler: 10,000 bars of 32/4 as 32 single beats, no divisions (320,000 entries) | 55,403,598 bytes | 183.7 ms | 389.3 ms | 245.6 MiB | 281 MiB |
| f | 200,000 positions: 10,000 bars of 4/4 at 48 kHz, division 5 | 59,819,084 bytes | 204.8 ms | 493.6 ms | 243.9 MiB | 273 MiB |
| g | refused for size: case f with division 6 (240,000 positions) | 252 bytes | 2.9 ms | 7.5 ms | 9.3 MiB | 10 MiB |

A result at the `positions` limit is therefore about 54 to 60 MB of text (roughly 270 to 300 bytes per position), and the largest ruler is about 55 MB; the bridge needs about 250 MiB of WebAssembly memory for either, and a refusal for size costs a few milliseconds and no expansion. The 1 MiB byte cap does not apply to results. A caller that shows a grid (the viewer, in later units) should ask for far fewer positions than the limit allows.

#### Computed sizes of the largest 0.2 results (computed, not measured)

Computed from the result schema on 2026-12-04, as compact JSON with the trailing newline; no build was run. The **bound** puts every exact integer at 39 digits (every component is at most `2^127 − 1`), every optional part present, 64 divisions of up to 7 digits on every resolved point and 2,048 unavailable spans; no single request reaches it. The **typical** case was generated exactly from valid inputs only: 10,000 coordinates over bars 1 to 2,500 at 128 quarter-note BPM, 4/4, 44.1 kHz, with every fraction below 1 (fifths and sevenths), divisions 5 and 7 and `frameRounding: "nearest"`, and for `reexpress` the rates 8, 11.025, 16, 22.05, 32, 44.1, 48 and 96 kHz (that request is 835,838 bytes; the `resolve` request is 685,791 bytes). An earlier generator put a fraction of 1 or more, which is invalid, on 1,666 of its 10,000 points; the typical figures below replace its figures (2,958,479 and 13,001,150 bytes). They stay computed, not measured; the measured figures come from the 10,000-point Wasm run of the 0.2 work.

| Case | Encoded response | Compared with the measured grid case f (59,819,084 bytes) |
|------|------------------|-----------------------------------------------------------|
| `resolve`, 10,000 points, bound | 11,315,578 bytes (1,090 per point) | 0.19 |
| `reexpress`, 10,000 points × 8 rates, bound | 30,070,055 bytes (3,006 per point) | 0.50 |
| `resolve`, 10,000 points, typical | 2,955,143 bytes | 0.05 |
| `reexpress`, 10,000 points × 8 rates, typical | 13,002,077 bytes | 0.22 |

Both bounds are below the measured grid results at the `positions` limit. The measured cases used 4.3 to 5.6 times their encoded size in WebAssembly memory, so the `reexpress` bound would need roughly 123 to 161 MiB (inferred, not measured). The 1 MiB request cap, not `points-per-request`, limits requests with long points: 10,000 points fit only when they average at most 103 bytes. The shortest coordinate is 65 bytes and the shortest frame position (`{"frame":"0"}`) 13 bytes, while at most 7,036 `resolve` coordinates, 6,392 `reexpress` coordinates or 5,956 frame positions fit when written with 39-digit components.

#### Computed sizes of the 0.3 requests and results (computed, not measured)

Computed with an exact-arithmetic model on 2026-12-07 (compact JSON with the trailing newline; no build was run), on **valid encoded requests whose items all succeed** (128 quarter-note BPM, 4/4, 44.1 kHz, divisions 5 and 7, `frameRounding: "nearest"`). **Two caps, kept apart.** The item cap is `points-per-request` (at most 10,000 entries in `times` or `items`, counted as supplied before any entry is read, step 6); the encoded byte cap is `request-bytes` (at most 1,048,576 bytes of UTF-8 in the whole encoded request, checked first, step 1, on every encoded request alike). A request must satisfy both, and which one binds depends on the size of an entry.

| Case | Items | Request | Response | Cap that binds |
|------|-------|---------|----------|----------------|
| `locate`: 10,000 times near ticks, bars 1 to 2,500 | 10,000, all located | 705,674 bytes | 6,757,228 bytes | the item cap (the request has 342,902 bytes to spare) |
| `offset`: the largest valid batch under the byte cap, from bar 2 upward, amounts of −3/8 to +3/8 whole note, every target at or after the origin | 6,951, all succeed | 1,048,442 bytes (average item 150.8 bytes; the next item would make it 1,048,593) | 2,045,065 bytes (294.2 bytes a point; the 2,045,384 first computed came from a generator that put the invalid fraction 1 on 1,158 items) | the encoded byte cap: a 6,952nd item is refused by `request-bytes` before any item is read |

A 10,000-item `offset` request is not valid under the byte cap: an item is at least 140 bytes (unit `bars`; 142 with `frames`), so at most 7,435 fit (7,436 is refused with the shortest timeline; 3,403 at the largest item, 307 bytes). The figure of 11,315,577 bytes for a 10,000-item `offset` response, every number 39 digits, every optional part present and every point listing 64 divisions of 7 digits and 2,048 unavailable spans, is a **theoretical bound on the shape of the output only**, not the size of any request. For `locate` a time is 13 bytes at its smallest and 175 at its largest, so the item cap binds for small times and the byte cap (at most 5,956 times) for the largest. The memory a 0.3 response needs in WebAssembly is **inferred** from the one measured 0.2 ratio (6.05 times the response, for a `reexpress` result) at about 39 MiB for the typical `locate` response and about 12 MiB for the 6,951-item `offset` response, to be replaced by measurement.

### Where each limit is tested

Each reachable limit and the first value beyond it is tested at the public interfaces so the surfaces agree: every `limit.name` above except `exact-integer-magnitude`. U2 tests all of them through the library (the engine's `EngineApi`, on both the decoded and the typed paths); the command line tool and the bridge are exercised in U2 only with the U1 regressions, the large-integer sample rate and the oversized input, and U3 and U4 repeat the full limit set through those two surfaces with the shared cases in `fixtures/matrix/`. The byte cap is tested through the two encoded surfaces only, with the oversized input generated in the test. A typed Rust request starts at semantic validation. Because no legal grid request can reach `2^127 − 1`, that boundary is tested directly in the exact-value layer (`ExactArithmetic`), at the bound and one beyond it. `EngineApi`'s mapping to `unrepresentable-value` is tested directly by supplying a boundary error to it (a failure value from `ExactArithmetic` passed in as a test seam), so no wire request is needed. From `0.2` a `resolve` or `reexpress` request reaches the bound on the wire, so it is also tested through the three surfaces with raw-input cases (a request component one beyond the bound, and a point whose seconds need a 53-digit numerator) and with a success fixture whose time, as one fraction, exceeds the bound while every reduced output fits. The `0.2` limits `points-per-request`, `bar-number` and `sample-rates-per-request` are tested like the others, at the limit and one beyond it; the 10,001-point request is generated in the test, like the oversized input. These semantic limits are tested from U2; U1 tests the decoder checks, its two narrow limit checks (tempo digits and the divisions count) and the two supported cases, with the two regression cases `0000000120` (`tempo-whole-digits`) and 65 division entries that reduce to {5, 6} (`divisions-per-request`), which both return `limit-exceeded` in U1 and U2. U2 also tests `99999999999999999999999` in `sampleRate` (`limit-exceeded`, `sample-rate`, for an integer too large for the native request type), `0.0000000` (`tempo-decimal-digits`) and `[0, 3]` in 4/4 (`positive-whole-number` at `beatGrouping[0]`); in U1 the `sampleRate` case returns `not-yet-supported`. A regression check also runs every request that U1 accepts through U2 and expects the same result. The typed Rust API is tested for the same limits on the values its types can represent. From `0.3`, `points-per-request` is tested for `times` and `items` as well, and `bar-number` on its three new paths (a located time, a quantized tick, an offset target); the bound is tested on required reduced outputs, with the four fixtures `locate-wide-intermediate-fits`, `locate-output-beyond-bound`, `offset-source-beyond-bound-target-fits` and `offset-target-beyond-bound` pinning both sides of the line. [CQ17] [CQ18] [CQ19] [REQ FR1.8, NFR2] [LOC]

### Errors and the order in which a request is checked

**Decoder (owned by `GridContract`; used by the command line tool and the bridge; delivered in U1)**

1. **Size.** The encoded input is limited to 1,048,576 UTF-8 bytes while it is read; more is `limit-exceeded`, limit `request-bytes`.
2. **Document.** The input must be non-empty, valid UTF-8 and one valid JSON document, whatever its nesting. Valid JSON is never reported as `not-json` because of how deep it is. (One other narrow case: a string holding an unpaired `\u` surrogate escape, such as `"\ud800"`, is not representable as text, so the decoder treats it as `not-json`.) A valid document nested more than 64 levels (counted as in the limits table) is `limit-exceeded`, limit `json-nesting-depth`, with no field and no rule; the depth check is made on the whole valid document before the repeated-key and root checks, so a document that is both too deep and repeats a key reports the depth limit. Then there must be no duplicate key in any object (at any depth) and the root value must be an object. Otherwise `malformed-request` with the rule `empty-input`, `not-utf-8`, `not-json`, `duplicate-key` or `not-an-object`.
3. **Version.** A missing version is `invalid-field` (field `version`, rule `required`); a version that is not a string is `invalid-field` (rule `wrong-type`); a string that is not `major.minor` (`"99"`, `"v1"`) is `invalid-field` (rule `version-format`). A well-formed version that is not supported (`"99.0"`) is `unsupported-version`, which lists the supported versions.
   - **3b. Operation (from 0.2).** In a `0.2` or `0.3` request `operation` is optional and defaults to `grid`. A value that is not a string, including `null`, is `invalid-field` (field `operation`, rule `wrong-type`); a string outside the request's own version's set is `invalid-field` (rule `allowed-value`): `grid`, `resolve` and `reexpress` in `0.2`, those three plus `locate` and `offset` in `0.3`, and the message names that set. So a `0.2` request that names `locate` or `offset` keeps its `0.2` error and message. In a `0.1` request this step does not run, and `operation` is an unknown field at step 4. [SUB D1] [LOC D-5]
4. **Unknown fields.** A request field the version does not define, at any depth, is `invalid-field`, rule `unknown-field`, with the field path. From `0.2` the defined fields also depend on the operation (see the request schemas). The root is checked first, in document order, then `tempo` and `meter`, as in `0.1`; from `0.2` then each entry of `points` that is an object, in order, followed by its nested objects (`fraction`; or `coordinate`, its `fraction`, then `remainder`). From `0.3`, for `locate`, each entry of `times` that is an object, in order, each followed by its `remainder` or `seconds`; for `offset`, each entry of `items`, in order, each followed by `from`, its `fraction`, then `by` and its `amount`. The message names the operation (`The request has a field the locate operation does not define: points.`).
5. **Shape of each field, in the fixed order** (version, `tempo.value`, `tempo.note`, `tempo.dotted`, `meter.numerator`, `meter.denominator`, `beatGrouping` and each entry, `sampleRate`, `startBar`, `barCount`, `divisions` and each entry, `frameRounding`): a missing required field is `invalid-field` (rule `required`); a value of the wrong JSON type, including `null`, is `invalid-field` (rule `wrong-type`). **Integer tokens are checked for spelling before any numeric conversion**: in an integer field a token spelled with a decimal point or an exponent (`1.0`, `1e0`, `1E0`) is `invalid-field` with the rule `whole-number`, whatever its value. A token spelled as whole-number digits is read exactly at any length and kept as an exact value (or its original token) until its field-limit check, so a very large integer reaches the limit checks instead of overflowing or being narrowed first.
   From `0.2` the order continues after `sampleRate` with the operation's own fields: for `resolve`, `points` and each entry (`bar`, `span`, `fraction.numerator`, `fraction.denominator`), then `divisions` and each entry, then `frameRounding`; for `reexpress`, `points` and each entry, then `sampleRates` and each entry, then `frameRounding`. A `reexpress` entry must first have exactly one form, or it is `invalid-field` at `points[0]` and so on with the rule `item-form` (neither or both of `coordinate` and `frame`, or a `remainder` without `frame`); then come the parts of its form in order (`coordinate.bar`, `coordinate.span`, `coordinate.fraction.numerator`, `coordinate.fraction.denominator`; or `frame`, `remainder.numerator`, `remainder.denominator`). An exact integer string that is not canonical decimal text is `invalid-field` with the rule `decimal-text`. [SUB D10]
   From `0.3` the order after `sampleRate` continues with the operation's own fields: for `locate`, `times` and each entry (the form first, `item-form`; then `frame`, `remainder.numerator`, `remainder.denominator`, or `seconds.numerator`, `seconds.denominator`), then `divisions` and each entry, then `frameRounding`; for `offset`, `items` and each entry (`from.bar`, `from.span`, `from.fraction.numerator`, `from.fraction.denominator`, then `by`, `by.amount.numerator`, `by.amount.denominator`, `by.unit`; a missing `by` is `required` at `items[i].by`), then `divisions` and each entry, then `frameRounding`. The numerator of a signed fraction is canonical decimal text with an optional leading `-`; a sign where none is allowed, `"+1"`, `"-0"` and a leading zero are `decimal-text`. The decoder keeps the unit as written: whether it is one of the five is a step 6 value check. [LOC]

**Support in U1 (after step 5, with two narrow limit checks)**

U1 runs two narrow limit checks, in the fixed field order, then recognises its two cases and answers them; any other request that passed steps 1 to 5 returns `not-yet-supported`.
- **Tempo digit limits.** When `tempo.value` has the form digits with an optional decimal point and digits, its digits are counted as supplied, before normalizing: more than 6 whole digits is `limit-exceeded` (`tempo-whole-digits`), then more than 6 decimal digits is `limit-exceeded` (`tempo-decimal-digits`). So `0000000120` is `limit-exceeded` in U1. Any other tempo text is not counted and falls outside the two cases.
- **Divisions limit.** More than 64 `divisions` entries, counted before duplicates are removed, is `limit-exceeded` (`divisions-per-request`). So 65 entries that reduce to {5, 6} are `limit-exceeded` in U1.
- U1 runs no other value rules, limits or derived-value checks (see "What U1 and U2 each validate").

**Semantic validation (owned by `EngineApi`; the path for decoded and typed requests alike; delivered in U2)**

6. **Field values, in the same fixed order, and within a field in the order given here.**
   - **Tempo.** In this order: the text must match digits with an optional decimal point and digits (`tempo-text`: whitespace, signs, exponents, `.5` and `5.` are refused); then more than 6 whole digits is `limit-exceeded` (`tempo-whole-digits`); then more than 6 decimal digits is `limit-exceeded` (`tempo-decimal-digits`); then a tempo that reads as zero is `invalid-field` (`greater-than-zero`). So `0.0000000` (7 decimal digits, and zero) returns `limit-exceeded` with `tempo-decimal-digits`.
   - **Other fields.** `tempo.note`, `meter.denominator` and `frameRounding` must be an allowed value (`allowed-value`). The meter numerator must be 1 to 32 (`allowed-range`).
   - **Beat grouping.** Every entry is validated in order first: an entry below 1 is `invalid-field` (`positive-whole-number`) at its own path, such as `beatGrouping[0]`; only then must the sum equal the numerator (`grouping-sum`, which also covers an empty list). So `[0, 3]` in 4/4 fails at `beatGrouping[0]` with `positive-whole-number`, not with `grouping-sum`.
   - **Whole numbers.** An integer below 1 in `sampleRate`, `startBar`, `barCount` or a division is `positive-whole-number`; a correctly spelled integer above its maximum, of any size, is `limit-exceeded` with the limit name.
   - **Divisions.** More than 64 divisions is `limit-exceeded` (`divisions-per-request`), checked before the entries; then each entry in order.
   - **Points (from 0.2).** More than 10,000 entries is `limit-exceeded` (`points-per-request`), checked before the entries; then each entry in order, and within an entry its parts in order. A bar below 1 is `positive-whole-number` and above 1,010,000 `limit-exceeded` (`bar-number`). A span below 1 is `positive-whole-number` and above the number of `beatGrouping` entries `allowed-range`. A frame above `2^127 − 1` is `unrepresentable-value` at its path. In each fraction (a coordinate's `fraction`, a frame position's `remainder`) the numerator and then the denominator are checked: a component above `2^127 − 1` is `unrepresentable-value` at its own path, and a denominator of 0 is `positive-whole-number`; then a fraction that is not below 1 is `allowed-range` at the fraction's path.
   - **Times and items (from 0.3).** More than 10,000 entries in `times` (`locate`) or `items` (`offset`) is `limit-exceeded` (`points-per-request`, field `times` or `items`), checked before the entries; then each entry in order, and within an entry its parts in order, as for a point: a `frame` above `2^127 − 1` is `unrepresentable-value` at its path; in `remainder`, `seconds` and each fraction the numerator then the denominator (above the bound: `unrepresentable-value`; a denominator of 0: `positive-whole-number`), then a `remainder` that is not below 1 is `allowed-range`. In an offset item the coordinate's parts come as for a point (at `items[i].from…`), then `by`: the amount's numerator and denominator (magnitude above `2^127 − 1`: `unrepresentable-value`; a denominator of 0: `positive-whole-number`), then the unit, which must be one of the five, otherwise `allowed-value` at `items[i].by.unit`.
   - **Sample rates (from 0.2).** An empty list is `allowed-range` (field `sampleRates`); more than 8 entries is `limit-exceeded` (`sample-rates-per-request`), checked before the entries; then each entry in order: below 1 is `positive-whole-number` and above 1,000,000 `limit-exceeded` (`sample-rate`), at `sampleRates[0]` and so on.
7. **Derived values and result size.** An exact result above `2^127 − 1` is `unrepresentable-value`; a request whose distinct positions would exceed 200,000 is `limit-exceeded` (`positions`). From `0.2`, in `resolve` and `reexpress`, point by point in request order: a point whose reduced output needs a component above `2^127 − 1` is `unrepresentable-value`, with `field` naming the point (`points[1]`); a wide intermediate alone never refuses a point whose reduced outputs fit. [SUB D4] From `0.3`, in `locate` and `offset`, item by item in request order, the checks run in this order: a located time's bar against `bar-number` (field `times[i]`); in `locate` with divisions, the bar of the nearest tick against `bar-number` (field `times[i]`); in `offset`, a target before the origin is `invalid-field` with the rule `before-origin` (field `items[i].by`), then a target bar above 1,010,000 is `limit-exceeded` (`bar-number`, field `items[i].by`); then a required reduced output above `2^127 − 1` is `unrepresentable-value` (field `times[i]` or `items[i]`). A source coordinate of an `offset` is not tested as an output, and no wide intermediate refuses an item. [LOC]
8. **Support.** In U2 and later every valid request is supported, and `not-yet-supported` is no longer returned for it.

Exactly one error is returned: the first problem found, so the same bad request always gives the same error. No partial result is ever returned. A request with `points` is all or nothing: every point is answered, or the request gets one error naming the first failing item. Each step runs over every point before the next step starts, because the decoder (steps 1 to 5) answers before `EngineApi` (steps 6 to 8), so a shape fault in `points[2]` is reported before a value fault in `points[1]`; within one step the lowest index is reported. [CQ9] [CQ17] [CQ18] [SUB D5] [REQ FR1.7, NFR10]

| Code | Fields beyond `kind`, `version`, `code` and `message` |
|------|-------------------------------------------------------|
| `malformed-request` | `rule` |
| `invalid-field` | `field`, `rule`; and `requestedVersion` when the fault is in the version and it can be read as a string |
| `unsupported-version` | `requestedVersion`, `supportedVersions` |
| `limit-exceeded` | `limit` (`name`, `value`); `field` for a field limit; `suggestion` for `positions` |
| `unrepresentable-value` | `rule`, `limit` (`exact-integer-magnitude`); `field` where it can be named (from `0.2`, the request component, such as `points[0].fraction.denominator`, or the point whose output needs the value, such as `points[1]`) |
| `not-yet-supported` | `rule` |
| `internal-failure` | `rule` |

The `version` of an error is the request's version once the decoder has identified it at step 3: present, a string, written `major.minor` and supported. An error found before that, at steps 1 and 2 or by step 3's own `required`, `wrong-type`, `version-format` and `unsupported-version`, carries `"0.1"` in this release, and so does every error built outside a decoded request: a command line argument, a read or write failure, a caught panic, the WebAssembly start failure and the encoder's fallback text. Every such error uses only `0.1` vocabulary, so `"0.1"` describes it exactly; a release that stops supporting `0.1` must restate this rule. `requestedVersion` carries what was asked when it can be read as a string. The stable `code` and the plain-language `message` are what the viewer shows, message first and code second. [CQ9] [SUB D2] [REQ FR5.5, FR6.3]

### Public vocabulary

**`rule` names**

| Code | Rule | Meaning |
|------|------|---------|
| `malformed-request` | `empty-input` | No bytes were supplied |
| | `not-utf-8` | The bytes are not valid UTF-8 |
| | `not-json` | The text is not one valid JSON document |
| | `duplicate-key` | An object in the document repeats a key |
| | `not-an-object` | The root value is not an object |
| | `unexpected-argument` | The tool was started with an argument |
| `invalid-field` | `required` | A required field is missing |
| | `wrong-type` | The value has the wrong JSON type (including `null`) |
| | `unknown-field` | The field is not defined by the requested version (from 0.2, for the requested operation) |
| | `version-format` | The version is not a `major.minor` string |
| | `whole-number` | An integer field is spelled with a decimal point or an exponent |
| | `positive-whole-number` | A whole number below 1 where 1 or more is required (from 0.2 also a coordinate's bar or span, a fraction's denominator and a target sample rate; from 0.3 also the denominator of a `seconds`, `remainder` or `amount`) |
| | `tempo-text` | The tempo is not digits with an optional decimal point and digits |
| | `greater-than-zero` | The tempo reads as zero |
| | `allowed-value` | The value is not one of the allowed values (from 0.2 also `operation`, whose allowed set depends on the request's version; from 0.3 also a duration `unit`) |
| | `allowed-range` | The meter numerator is outside 1 to 32; from 0.2 also a coordinate's span above the number of beat groups, a fraction or remainder that is not below 1, and an empty `sampleRates` |
| | `grouping-sum` | The beat grouping is empty or does not add up to the numerator |
| | `decimal-text` | From 0.2: an exact integer in a request is not canonical decimal text (digits only, no sign, no leading zeros, `0` for zero); from 0.3 a signed numerator is canonical with an optional leading `-` and `-0` and `+1` are refused |
| | `item-form` | From 0.2: a `reexpress` point has neither or both of `coordinate` and `frame`, or a `remainder` without `frame`; from 0.3 the same for an entry of `times` in `locate` (neither or both of `frame` and `seconds`, or a `remainder` without `frame`) |
| | `before-origin` | From 0.3: an `offset` target lies before the start of bar 1, beat 1 (never clamped) |
| `unrepresentable-value` | `exact-value-bound` | An exact result exceeds `2^127 − 1`; from 0.2 also an exact integer component of a request; from 0.3 also a required reduced output of `locate` or `offset` (at `times[i]` or `items[i]`) |
| `not-yet-supported` | `first-slice-subset` | A request that passed the decoder checks but is outside U1's two supported cases |
| `internal-failure` | `engine-failure` | The engine failed |
| | `wasm-start-failure` | The WebAssembly module could not load or start |

**`limit.name` values:** the identifiers in the limits table. **`field` paths:** `version`, `tempo`, `tempo.value`, `tempo.note`, `tempo.dotted`, `meter`, `meter.numerator`, `meter.denominator`, `beatGrouping`, `beatGrouping[0]` (entries count from 0), `sampleRate`, `startBar`, `barCount`, `divisions`, `divisions[0]`, `frameRounding`, and for an unknown field its own path (`bogus`, `tempo.bogus`). From `0.2` also `operation`; `points`, `points[0]` (entries count from 0) and the parts of an entry: `points[0].bar`, `points[0].span`, `points[0].fraction`, `points[0].fraction.numerator` and `points[0].fraction.denominator` in `resolve`; `points[0].coordinate` and the same parts below it (`points[0].coordinate.bar` and so on), `points[0].frame`, `points[0].remainder`, `points[0].remainder.numerator` and `points[0].remainder.denominator` in `reexpress`; and `sampleRates`, `sampleRates[0]`. From `0.3` also `times`, `times[0]` and the parts of an entry in `locate`: `times[0].frame`, `times[0].remainder`, `times[0].remainder.numerator`, `times[0].remainder.denominator`, `times[0].seconds`, `times[0].seconds.numerator` and `times[0].seconds.denominator`; and `items`, `items[0]` and the parts of an entry in `offset`: `items[0].from`, `items[0].from.bar`, `items[0].from.span`, `items[0].from.fraction`, `items[0].from.fraction.numerator`, `items[0].from.fraction.denominator`, `items[0].by`, `items[0].by.amount`, `items[0].by.amount.numerator`, `items[0].by.amount.denominator` and `items[0].by.unit`. A `before-origin` or `bar-number` fault of an offset target is reported at `items[0].by`; a required output beyond the bound at `items[0]`; a located bar or tick bar or a located output beyond the bound at `times[0]`.

### One example for each case

```json
{ "kind": "error", "version": "0.1", "code": "malformed-request", "rule": "empty-input",
  "message": "The request is empty. Send one JSON request." }
```
(empty input. Invalid JSON such as `{"version":` gives rule `not-json`, invalid UTF-8 bytes give `not-utf-8`, a repeated key gives `duplicate-key`, and a root value of `[]` gives `not-an-object`, each with its own message.)

```json
{ "kind": "error", "version": "0.1", "code": "malformed-request", "rule": "duplicate-key",
  "message": "The request repeats the key version." }
```
(`{"version":"0.1","version":"0.1"}`.)

```json
{ "kind": "error", "version": "0.1", "code": "invalid-field", "field": "tempo", "rule": "required",
  "message": "The request has no tempo." }
```
(the request `{"version":"0.1"}`: the first missing field in the fixed order.)

```json
{ "kind": "error", "version": "0.1", "code": "invalid-field", "field": "sampleRate", "rule": "wrong-type",
  "message": "Sample rate must be a whole number, not text." }
```
(`"sampleRate": "48000"`.)

```json
{ "kind": "error", "version": "0.1", "code": "invalid-field", "field": "bogus", "rule": "unknown-field",
  "message": "The request has a field this version does not define: bogus." }
```

```json
{ "kind": "error", "version": "0.1", "code": "invalid-field", "field": "barCount", "rule": "positive-whole-number",
  "message": "Bar count must be a whole number of 1 or more." }
```
(`"barCount": 0`; from U2, because it is a value rule.)

```json
{ "kind": "error", "version": "0.1", "code": "invalid-field", "field": "sampleRate", "rule": "whole-number",
  "message": "Sample rate must be written as a whole number, such as 48000." }
```
(`"sampleRate": 48000.0` or `4.8e4`; in an integer field `1.0` and `1e0` fail the same way. This is a decoder check, so U1 has it.)

```json
{ "kind": "error", "version": "0.1", "code": "limit-exceeded", "field": "sampleRate",
  "limit": { "name": "sample-rate", "value": "1000000" },
  "message": "Sample rate is above the limit of 1000000." }
```
(`"sampleRate": 1000001`, from U2; a correctly spelled whole number of any size, such as `99999999999999999999999`, gives the same error, because the decoder keeps the integer exact until this check. In U1, which does not enforce this limit, that request returns `not-yet-supported`.)

```json
{ "kind": "error", "version": "0.1", "code": "limit-exceeded", "field": "tempo.value",
  "limit": { "name": "tempo-whole-digits", "value": "6" },
  "message": "Tempo has more than 6 digits before the decimal point." }
```
(`"value": "0000000120"`: it reads as exactly 120, but the digits are counted as supplied. U1 and U2 both return this; it is a regression case.)

```json
{ "kind": "error", "version": "0.1", "code": "limit-exceeded", "field": "tempo.value",
  "limit": { "name": "tempo-decimal-digits", "value": "6" },
  "message": "Tempo has more than 6 digits after the decimal point." }
```
(`"value": "0.0000000"`: 7 decimal digits and also zero; the limit is checked before positivity, so this is the answer from U2.)

```json
{ "kind": "error", "version": "0.1", "code": "limit-exceeded", "field": "divisions",
  "limit": { "name": "divisions-per-request", "value": "64" },
  "message": "The request lists more than 64 divisions." }
```
(65 `divisions` entries that reduce to {5, 6}: the entries are counted before duplicates are removed. U1 and U2 both return this; it is a regression case.)

```json
{ "kind": "error", "version": "0.1", "code": "invalid-field", "field": "beatGrouping[0]", "rule": "positive-whole-number",
  "message": "Each beat grouping entry must be a whole number of 1 or more." }
```
(`"beatGrouping": [0, 3]` in 4/4: the entries are checked in order before the sum, so this is the answer, not `grouping-sum`; from U2.)

```json
{ "kind": "error", "version": "0.1", "code": "limit-exceeded",
  "limit": { "name": "request-bytes", "value": "1048576" },
  "message": "The request is larger than the limit of 1048576 bytes." }
```

```json
{ "kind": "error", "version": "0.1", "code": "limit-exceeded",
  "limit": { "name": "positions", "value": "200000" },
  "message": "This request would produce more than 200000 positions.",
  "suggestion": "Use a narrower range, fewer subdivision rows or a coarser division." }
```

```json
{ "kind": "error", "version": "0.1", "code": "unrepresentable-value", "rule": "exact-value-bound",
  "limit": { "name": "exact-integer-magnitude", "value": "170141183460469231731687303715884105727" },
  "message": "A required exact value is too large to represent." }
```
(for a grid request the shape is shown for completeness: no legal grid request reaches it, so it is produced and tested in the exact-value layer and in `EngineApi` with a supplied boundary error. From `0.2` a `resolve` or `reexpress` request can reach it, and then `field` names the point or the request component; see the `0.2` cases below.)

The version cases, with the versions `"0.1"` and `"0.2"` supported:

```json
{ "kind": "error", "version": "0.1", "requestedVersion": "99", "code": "invalid-field", "field": "version",
  "rule": "version-format", "message": "The version must be written as major.minor, such as 0.1." }
```
(`"version": "99"`: not well formed. A missing version gives rule `required` and a number such as `0.1` gives `wrong-type`; in both the envelope `version` is `"0.1"` in this release, because no supported version was identified, and a missing version has no `requestedVersion`.)

```json
{ "kind": "error", "version": "0.1", "requestedVersion": "99.0", "code": "unsupported-version",
  "message": "Contract version 99.0 is not supported. Supported versions: 0.1, 0.2.", "supportedVersions": ["0.1", "0.2"] }
```
(`"version": "99.0"`: well formed but unsupported. The envelope `version` is `"0.1"` in this release. This is the one recorded `0.1` case whose expected error changes in `0.2`: `fixtures/raw/version-99-0.json` gains the second supported version.)

```json
{ "kind": "error", "version": "0.1", "code": "not-yet-supported", "rule": "first-slice-subset",
  "message": "This build supports only 120 quarter-note BPM, 4/4 and 48000 Hz from bar 1 with the first-slice division sets." }
```
(U1 only: a request that passed the decoder checks but is outside the two cases, such as a tempo of `121` or even `abc`. It never means the request is valid.)

```json
{ "kind": "error", "version": "0.1", "code": "internal-failure", "rule": "wasm-start-failure",
  "message": "The engine could not start in the browser. Reload the page to try again." }
```

The `0.2` cases. Each is found after a supported version is identified and carries that version, except the first, which is a `0.1` request, and the third, which is refused before any version is identified:

```json
{ "kind": "error", "version": "0.1", "code": "invalid-field", "field": "operation", "rule": "unknown-field",
  "message": "The request has a field this version does not define: operation." }
```
(a `0.1` request with `"operation": "grid"`: the field does not exist in `0.1`, whatever its value.)

```json
{ "kind": "error", "version": "0.2", "code": "invalid-field", "field": "operation", "rule": "allowed-value",
  "message": "Operation must be one of grid, resolve or reexpress." }
```
(`"operation": "locate"` in a `0.2` request; step 3b.)

```json
{ "kind": "error", "version": "0.1", "code": "malformed-request", "rule": "duplicate-key",
  "message": "The request repeats the key operation." }
```
(`{"version":"0.2","operation":"resolve","operation":"resolve"}`: refused at step 2, before any version is identified.)

```json
{ "kind": "error", "version": "0.2", "code": "invalid-field", "field": "points[0].fraction.numerator", "rule": "decimal-text",
  "message": "Points[0] fraction numerator must be written as digits with no sign and no leading zeros, such as 3 or 0." }
```
(`"numerator": "01"` in a `resolve` point.)

```json
{ "kind": "error", "version": "0.2", "code": "invalid-field", "field": "points[0]", "rule": "item-form",
  "message": "Points[0] must have exactly one of coordinate and frame." }
```
(a `reexpress` point with both `coordinate` and `frame`.)

```json
{ "kind": "error", "version": "0.2", "code": "limit-exceeded", "field": "points[0].bar",
  "limit": { "name": "bar-number", "value": "1010000" },
  "message": "Points[0] bar is above the limit of 1010000." }
```

```json
{ "kind": "error", "version": "0.2", "code": "limit-exceeded", "field": "points",
  "limit": { "name": "points-per-request", "value": "10000" },
  "message": "The request lists more than 10000 points." }
```
(10,001 entries; the test generates this request.)

```json
{ "kind": "error", "version": "0.2", "code": "limit-exceeded", "field": "sampleRates",
  "limit": { "name": "sample-rates-per-request", "value": "8" },
  "message": "The request lists more than 8 sample rates." }
```

```json
{ "kind": "error", "version": "0.2", "code": "unrepresentable-value", "field": "points[1]", "rule": "exact-value-bound",
  "limit": { "name": "exact-integer-magnitude", "value": "170141183460469231731687303715884105727" },
  "message": "A required exact value is too large to represent." }
```
(at 0.000001 quarter-note BPM, 4/4 and 1,000,000 Hz, `points[1]` is bar 1,000,000, span 1, fraction 1/(2^127 − 1): its time fits, but its seconds need a 53-digit numerator. `points[0]` was valid, and nothing is returned for it.)

### Tempo text

The tempo `value` is base-10 digits with an optional decimal point followed by digits, read exactly (`133.3` is exactly 1333/10) and never converted to a floating-point number. Whitespace inside the string, signs, exponents, `.5` and `5.` are refused with `invalid-field` and the rule `tempo-text` (from U2). Leading and trailing zeros are accepted within the digit limits (`0120` is 120 and `120.0` is 120), and the digits are counted as supplied, before normalization. A value of zero is refused with `greater-than-zero`. [CQ12] [REQ FR1.6]

### The first slice (contract version 0.1, U1)

U1 speaks the complete request shape above, the decoder checks of steps 1 to 5, and the two narrow limit checks of step 5b (the tempo digit limits on the supplied text and the 64-entry divisions limit, both before normalizing or removing duplicates). Its engine supports exactly these two cases, both at 120 quarter-note BPM (`tempo.value` reading as exactly 120, with at most 6 whole and 6 decimal digits as supplied, note `quarter`, not dotted), 4/4 grouped 1+1+1+1 and 48,000 Hz, starting at bar 1:

| Case | Bars | Divisions (at most 64 entries, compared after duplicates are removed) |
|------|------|--------------------------------------------------|
| One-bar command line and cross-surface case | 1 | {5, 6} |
| Two-bar default viewer case | 2 | {2, 3, 4, 5, 6} |

Any other request that passes the decoder and the two narrow limits returns `not-yet-supported` (exit code 2). U1 accepts the optional `frameRounding: "nearest"` on **both** supported requests; it does not change whether a request is in the supported subset, and every U1 tick lies exactly on a frame, so `nearestFrame` equals that tick's frame. U2 completes field validation, general grid generation and the derived-value and result-size checks without changing the shape, and **every request that U1 accepts, U2 accepts** with the same result, so the version stays `0.1`. [CQ7] [CQ17] [CQ18] [CQ19] [UW U1, U2]

### Versioning and breaking changes

- The contract starts at `0.1`. A request names one exact version, and the engine supports a listed set; there is no "latest". An unsupported version is refused with the supported set. [REQ FR5.1, FR5.5]
- `0.2` adds the optional `operation` field and the `resolve` and `reexpress` operations, and the supported set becomes `0.1` and `0.2`. A `0.1` request is answered exactly as before: `operation` and the other `0.2` fields are unknown in it, and its results and errors are unchanged. A `0.2` grid request gets the `0.1` answer with `"version": "0.2"`. The only recorded `0.1` case that changes is the unsupported-version one, because the supported set it lists has grown. [SUB D1] [SUB D2]
- `0.3` adds the `locate` and `offset` operations (with the optional quantization of `locate`, the `before-origin` rule and the signed fraction), and the supported set becomes `0.1`, `0.2` and `0.3`. The operations are gated by version: `locate` and `offset` exist from `0.3` only, a `0.2` request that names one keeps its `0.2` error and message, and a `0.1` request that names any operation is still `unknown-field`. A `0.3` `grid`, `resolve` or `reexpress` request is the `0.2` request with the version `"0.3"`. Every answer to a request identified as `0.1` or `0.2` is unchanged; the only recorded case that changes is the unsupported-version one (`version-99-0`), because the supported set it lists has grown, and every well-formed version this build does not support lists the three versions. [LOC D-5]
- Until the owner declares `1.0`, a new version may break compatibility. From `1.0` a change that breaks callers needs a new major version. The owner declares `1.0` explicitly. [REQ FR5.4]
- An additive change (a new optional field) raises the minor number. Because unknown request fields are refused, a request may use a new field only under the version that defines it. Callers **ignore unknown fields in results**, so a result can gain fields in a later minor version. Request schemas stay strict and response schemas stay open.
- A new `rule` name under an existing `code` is an additive vocabulary entry and leaves the version at `0.1`: a caller that meets a rule name it does not know under a code it knows treats it as that code. `unexpected-argument` (added in U3) is returned only by the command line tool, before any request exists, so it never appears in an answer to a request.
- The same request under the same version gives identical data through the library, the command line tool and the bridge. [REQ FR5.2]

## C2. Command line process

| Aspect | Agreement |
|--------|-----------|
| Arguments | None. The tool takes no arguments and no flags: it is run as `timetravel < request.json`. Any argument at all, including `--help`, an empty argument or one that is not valid UTF-8, is refused with `malformed-request` and the rule `unexpected-argument` (exit `2`): one error line on standard error, nothing on standard output, and standard input is not read. The message shows the invocation and never repeats the argument. |
| Input | One UTF-8 JSON request (a `GridRequest`, or from `0.2` a `ResolveRequest` or `ReexpressRequest`, and from `0.3` a `LocateRequest` or `OffsetRequest`) read from standard input through end of input. Trailing JSON whitespace is allowed. The 1,048,576-byte limit is enforced while reading, and the input then goes to the shared decoder. |
| Success | One result document (`GridResult`, or from `0.2` `ResolveResult` or `ReexpressResult`, and from `0.3` `LocateResult` or `OffsetResult`) written as one newline-terminated line on standard output. **Standard error is empty.** Exit code `0`. |
| Failure | One `ContractError` written as one newline-terminated line on standard error. **Standard output is empty.** Any text on standard error therefore means a failure. The one exception is an input or output failure while writing a result: the result is built before anything is written, but if the write to standard output fails after part of it was written, that output cannot be taken back; the tool then exits `1` and writes one `internal-failure` to standard error if it is still writable. (NFR Design decision, U1.) |
| Exit codes | `0` success. `1` internal failure. `2` request failures: every `malformed-request`, `invalid-field`, `unsupported-version`, `limit-exceeded` (including an oversized request), `unrepresentable-value` and `not-yet-supported`. |
| Logic | None of its own. It reads, calls the shared decoder and `EngineApi`, and reports; the engine decides validity. |

[CQ10] [CQ11] [REQ FR6.2, FR6.3]

## C3. Browser bridge

| Aspect | Agreement |
|--------|-----------|
| Call | One call takes one request document (a UTF-8 JSON **string**) and returns one outcome document: a result document (`GridResult`, or from `0.2` `ResolveResult` or `ReexpressResult`, and from `0.3` `LocateResult` or `OffsetResult`) on success or a `ContractError` on failure. They are told apart by their `kind` field. The bridge measures the UTF-8 byte length of the string against the 1,048,576-byte cap, then calls the shared decoder. |
| Text or bytes | The call takes text. Invalid UTF-8 cannot be written as a text string, so the invalid-UTF-8 raw-input case is tested through the command line tool and the shared byte decoder. It runs through the public bridge only if the bridge also accepts bytes (an optional entry decided in Functional Design); a text-only bridge still runs the malformed-JSON, duplicate-key, wrong-type, unknown-field and other invalid-field cases. |
| Same meaning | The same requests give the same results and errors as the library and the command line tool. Exact values are the decimal strings of C1, so no value is rounded crossing the boundary. |
| Result conversion | Part of the typical-request time target (two bars, 120 quarter-note BPM, 4/4, 48 kHz, five rows, under 50 ms at the 95th percentile). |
| Start-up failure | If the WebAssembly module cannot load or start, the bridge reports `internal-failure` (rule `wasm-start-failure`) in the same error shape. The viewer shows it as an engine error and applies its agreed recovery behaviour. |
| Logic | None of its own. |

[CQ2] [CQ13] [CQ18] [REQ FR6.4, NFR3]

## C4. Recorded-response files

`RecordedResponses` owns two separate fixture formats and the lookup. Grid fixtures hold typed request and result pairs. Raw-input cases hold raw text or bytes so boundary tests can reach errors that no typed request can express. From `0.2` the `RecordedExample` shape also holds the operation fixtures (from `0.3` those of `locate` and `offset`, in `fixtures/locate/` and `fixtures/offset/`), and a third format, `InverseCase`, pins coordinates and times that are exact inverses.

```yaml
# shared-schema: fixtures owned by RecordedResponses (one JSON file per example), contract versions 0.1, 0.2 and 0.3
RecordedExample:           # a grid fixture (cross-surface grid checks and the viewer's recorded mode) or, from 0.2, an operation fixture (cross-surface checks only)
  type: object
  additionalProperties: false
  required: [name, description, request, expected]
  properties:
    name:        { type: string }                    # the example name, stable and unique
    description: { type: string }
    request:                                         # a C1 request, written exactly as it would be sent
      oneOf: [ { $ref: '#/definitions/GridRequest' }, { $ref: '#/definitions/ResolveRequest' }, { $ref: '#/definitions/ReexpressRequest' },
               { $ref: '#/definitions/LocateRequest' }, { $ref: '#/definitions/OffsetRequest' } ]
    expected:                                        # one C1 outcome: the result of the request's operation or a ContractError
      oneOf: [ { $ref: '#/definitions/GridResult' }, { $ref: '#/definitions/ResolveResult' }, { $ref: '#/definitions/ReexpressResult' },
               { $ref: '#/definitions/LocateResult' }, { $ref: '#/definitions/OffsetResult' }, { $ref: '#/definitions/ContractError' } ]

RawInputCase:              # a boundary test: input exactly as it arrives at the command line or the bridge
  type: object
  additionalProperties: false
  required: [name, description, input, expected]
  properties:
    name:        { type: string }                    # stable and unique
    description: { type: string }
    input:
      oneOf:
        - type: object                               # raw JSON text, kept as a string
          additionalProperties: false
          required: [text]
          properties:
            text: { type: string }
        - type: object                               # raw bytes as lowercase hex, for input that is not valid UTF-8
          additionalProperties: false
          required: [bytesHex]
          properties:
            bytesHex: { type: string, pattern: '^([0-9a-f]{2})*$' }
    expected:    { $ref: '#/definitions/ContractError' }

InverseCase:               # from 0.2: coordinates and times that are exact inverses (fixtures/inverse/)
  type: object
  additionalProperties: false
  required: [name, description, timeline, pairs]
  properties:
    name:        { type: string }                    # stable and unique
    description: { type: string }
    timeline:                                        # exactly the four timeline fields, written as a request writes them; no version
      type: object
      additionalProperties: false
      required: [tempo, meter, beatGrouping, sampleRate]
      properties:
        tempo:        { $ref: '#/definitions/GridRequest/properties/tempo' }
        meter:        { $ref: '#/definitions/GridRequest/properties/meter' }
        beatGrouping: { $ref: '#/definitions/GridRequest/properties/beatGrouping' }
        sampleRate:   { $ref: '#/definitions/GridRequest/properties/sampleRate' }
    pairs:                                           # each coordinate is the one coordinate of its time; all canonical, every fraction reduced
      type: array
      minItems: 1
      items:
        type: object
        additionalProperties: false
        required: [coordinate, time, elapsedSeconds]
        properties:
          coordinate:     { $ref: '#/definitions/MusicalCoordinate' }
          time:           { $ref: '#/definitions/FramePosition' }
          elapsedSeconds: { $ref: '#/definitions/Fraction' }
```

- **Grid fixtures** serve the cross-surface grid checks (library, command line tool, bridge) and the viewer's recorded mode. **Lookup call:** `lookup(request) → record | miss`. The record that matches is the one whose `request` is identical after parsing, with its divisions compared as a sorted list without duplicates and `frameRounding` included. A miss is a normal answer, not a contract error. The lookup reads grid fixtures only. **Lookup key rule (U4):** two requests have the same key when (1) the tempo text is identical exactly as supplied (`120` and `120.0` are different keys: the text is never normalised), the version, the note, the meter, the beat grouping, the sample rate, the start bar and the bar count are equal, and `dotted` is compared after its default is applied (an omitted `dotted` equals `false`); (2) the divisions are compared as a list sorted ascending by numeric value and without duplicates (so `[6, 5, 5]` and `[5, 6]` are one key), the count limit of 64 division entries being checked on the list **as supplied, before sorting and removing duplicates**, so a request with more than 64 entries has no key and is always a miss, even when it would reduce to a key that is in the set; and (3) `frameRounding` is compared as supplied (an omitted value and `"nearest"` are different keys, because the result differs). When a set is built, two examples with the same key, two with the same name, a text that is not a grid fixture (named by its place in the list) and an example that cannot be keyed are refused, naming the examples, and no partly built set is returned. The key rule is pinned by the lookup tests (scenarios S8 to S13 of U4); the contract version stays `0.1`.
- **Raw-input cases** are used by boundary tests through the command line tool and the shared byte decoder (and through the bridge when it can accept the input: text always, bytes only if it has a bytes entry). They cover malformed JSON, invalid UTF-8, a repeated key, wrong field types and unknown fields. **Oversized input is generated in the test** (for example a document of 1,048,577 bytes) and is not stored. From `0.2` the 10,001-point request is generated in the same way. Typed Rust calls do not use raw-input cases, because they have no encoded input.
- **Operation fixtures (from 0.2)** use the `RecordedExample` shape in `fixtures/envelope/` (a `0.2` grid request with `operation` omitted and named), `fixtures/resolve/` and `fixtures/reexpress/`. The cross-surface checks run each through the library, the command line tool and the bridge, as for grid fixtures. They are outside the lookup, which reads grid fixtures only, so no `0.2` request can match a recorded `0.1` example. A further check runs every grid fixture under `0.2`, with `operation` omitted and named, and expects its `0.1` outcome with only the version changed.
- **Inverse fixtures (from 0.2)** are `InverseCase` files in `fixtures/inverse/`: three timelines and 20 pairs, covering a 4/4 bar line between frames, an uneven 7/8 grouping on whole frames, a 7/8 grouping whose span boundaries and bar line fall between frames, and the first point of bar 1,010,000. In `0.2` each pair's coordinate is resolved through the three surfaces and must give the pair's `time` and `elapsedSeconds` exactly, and the reference model that writes the files also checks the coordinate rule from each time. The files do not change when locating ships in `0.3`: it must give each pair's coordinate from its `time` and from its `elapsedSeconds`. [SUB D13]
- **Worked grid fixtures recorded from the start:** bars 5 to 8 (frames 384,000 to 767,999), the half-beat at frame 12,000, one seventh of a beat, the 1/5 and 1/6 ticks, the 128 BPM bar boundary (with and without `frameRounding`), the four agreed meters (4/4, 3/4, 6/8 grouped 3+3 with a dotted-quarter tempo, 7/8 grouped 2+2+3), and representative results. **Divisions 24,000 and 24,001 are not recorded** (U4 departure, the owner's decision at U4 Functional Design Q2): the eligible result is about 25 MB, far over the 60 KB per file the team agreed. They are checked at run time against the independent reference model through one committed request file, `fixtures/matrix/divisions-24000-24001.json` (120 quarter-note BPM, 4/4, 48 kHz, one bar, divisions 24,000 and 24,001): the library's result must equal the model's (the engine crate's `model_agrees_on_divisions_24000_and_24001`), and the real program and the compiled bridge must equal the library's (the CLI crate's matrix tests), both in step 4c of `scripts/check.sh`; division 24,000 is available (a step of exactly one frame) and division 24,001 is unavailable with `framesPerStep` 24,000/24,001. This departs on purpose from AC6.2.2, the unit definition and `components.md`, which keep their wording. U1 records its two cases as grid fixtures and the two limit regressions (`0000000120` and 65 division entries that reduce to {5, 6}, both `limit-exceeded`) as **raw-input fixtures**, outside the viewer's recorded-response lookup, so the 65-entry request never matches the {5, 6} success fixture after duplicates are removed; U4 adds the rest and the tested-range checks. U1's success fixtures must still pass in U2, as must every other request that U1 accepts; `not-yet-supported` fixtures recorded in U1 may be superseded.
- Live grid generation never depends on the fixtures. The cross-surface checks in the test suite run each grid fixture through the library, the command line tool and the bridge and compare. [REQ FR6.5, FR6.6]

Two raw-input cases as examples:

```json
{ "name": "invalid-utf-8", "description": "A request whose bytes are not valid UTF-8, run through the command line tool and the shared byte decoder.",
  "input": { "bytesHex": "7b2276657273696f6e223a22302e31222c2278223a22ff227d" },
  "expected": { "kind": "error", "version": "0.1", "code": "malformed-request", "rule": "not-utf-8",
                "message": "The request is not valid UTF-8 text." } }
```

```json
{ "name": "wrong-type-sample-rate", "description": "Sample rate written as text.",
  "input": { "text": "{\"version\":\"0.1\",\"tempo\":{\"value\":\"120\",\"note\":\"quarter\"},\"meter\":{\"numerator\":4,\"denominator\":4},\"beatGrouping\":[1,1,1,1],\"sampleRate\":\"48000\",\"startBar\":1,\"barCount\":1,\"divisions\":[5,6]}" },
  "expected": { "kind": "error", "version": "0.1", "code": "invalid-field", "field": "sampleRate", "rule": "wrong-type",
                "message": "Sample rate must be a whole number, not text." } }
```

[CQ1] [CQ18] [CMP RecordedResponses]

## Unit edges and handoffs

Every edge in the unit dependency map is listed with its kind: a **data interface** (something is passed across it), a **test dependency** (one unit's tests need the other) or a **build dependency** (one unit's code or documents need the other built first). An edge can be more than one kind. [UD]

| Edge | Kind | What it carries | Documented in |
|------|------|-----------------|---------------|
| U2 → U1 | Build dependency and test dependency | U2 widens the minimal contract, engine, project and checks that U1 builds; U2's tests run against U1's project and checks, and every request that U1 accepts, U2 accepts with the same result (U1's success fixtures and its two limit regressions, kept as raw-input fixtures, are explicit U2 test dependencies: same results for the success fixtures, same `limit-exceeded` errors for both regressions) | C1, "What U1 and U2 each validate" |
| U3 → U2 | Data interface and build dependency | `EngineApi` and the C1 messages, typed and encoded | C1, C2, C3 |
| U4 → U3 | Test dependency | Each grid fixture runs through the library, the command line tool and the bridge; raw-input cases run through the command line tool, the shared byte decoder and the bridge | C2, C3, C4 |
| U5 → U3 | Data interface and build dependency | The bridge call: one request document in, one outcome document out | C3, H1 |
| U6 → U5 | Data interface and build dependency (viewer-internal, one way from U6 to U5; U5 builds and passes its tests without U6) | State read, hit events, pan and zoom actions, focus and selection state, the selection-cleared notice, row actions; U6 builds on U5's components | H1 to H6 |
| U7 → U4 | Data interface and test dependency | The record lookup and the grid fixtures | C4, H7 |
| U7 → U6 | Data interface | The source of the displayed grid, read by the inspector and the recorded-mode banner | H7 |
| U8 → U3 | Build dependency | The documents build the engine and run the command line tool | C2 |
| U8 → U6 | Build dependency | The documents serve and verify the viewer | Not a contract; verified from a clean checkout |

### Viewer-internal handoffs

These are logical interfaces between building blocks. Their content and direction are fixed here; the Rust types are Functional Design choices. [CMP] [UD]

| # | Handoff | Direction | Content |
|---|---------|-----------|---------|
| H1 | State reads | `GridSession` → `TimelineView`, `Navigation`, `Inspector`, `Messages` (read only) | The committed `GridResult` with its source, the row set, and the status (idle, pending, failed) |
| H2 | Hit events | `TimelineView` → `Navigation` (subscription) | One of: a tick (row and position), an unavailable span (row, division and beat group), a row label (row), or no hit. `TimelineView` never calls `Navigation` |
| H3 | Pan and zoom actions | `Navigation` → `TimelineView` | Pan by a fraction of the visible width, pan to a range edge, zoom in or out about a position, fit range; and the query for which ticks are visible |
| H4 | Focus and selection state | `Navigation` → `TimelineView` | The focused stop and the selected position; `TimelineView` draws the focus bracket, selection marker and guide line from what it is given (U5 tests use stand-ins) |
| H5 | Selection-cleared notice | `Navigation` (U6) → the input owned by `Messages` (U5) | One `reason`: `update-changed-grid` (a successful update with changed settings or range) or `row-removed`. `Navigation` supplies it when reconciliation clears the selection; `Messages` owns the input and the wording ("Nothing selected yet" with the reason). `Messages` reads the input and does not depend on `Navigation`, so U5 builds and passes its tests with supplied notices |
| H6 | Row actions | `TimelineView` → `GridSession` | Add row and Remove row requests, applied to the displayed grid with its last applied settings |
| H7 | Recorded results | `GridSession` ↔ `RecordedResponses`; `GridSession` → `Inspector` and the recorded-mode banner | See below |

**H7. How the viewer consumes a recorded result, reports its source and handles a miss.** In recorded mode (a developer setting, Should have) `GridSession` calls `lookup(request)` on `RecordedResponses` instead of calling the bridge. When a record is found, its `expected` outcome is used exactly as if the bridge had returned it: a `GridResult` becomes the displayed grid and a `ContractError` is shown as an engine error. Every displayed grid carries its source, either `live` or `recorded` with the example name; the recorded-mode banner above the timeline and the inspector read that source, so the origin is always clear. When the lookup misses, it is not a contract error: `GridSession` keeps the current grid and its selection, stays in recorded mode, and `Messages` reports "No recorded response matches these settings". A row change in recorded mode needs a matching record in the same way; with none, the current grid is kept and the mismatch is reported. [CMP] [CQ17] [Carried to Functional Design: row changes while an update is pending]

## Contract ownership rules

- **Owners.** `GridContract` owns the C1 messages, their meaning and the shared decoder; `CommandLineTool` owns C2; `BrowserBridge` owns C3; `RecordedResponses` owns C4. C2, C3 and C4 refer to C1 and add only their own medium's rules. The engine's blocks never depend on `GridContract`; `EngineApi` is the only component that maps between the contract and the engine's internal model and supplies the documented limits to the checks that enforce them. [CMP] [CQ1] [CQ17]
- **Who checks what.** The shared decoder checks encoded requests (steps 1 to 5); `EngineApi` independently validates every request, decoded or typed, whichever surface sent it (step 5b in U1, steps 6 to 8 from U2). `EngineApi` owns step 5b on both call paths. The decoder preserves the original tempo text, the supplied division count and large integer values until the relevant checks run, and the public typed Rust API may use bounded types. A U1 request counts as accepted only after step 5b, and the compatibility check that every request U1 accepts, U2 accepts is kept for the implementation. The viewer's own input checks (parse checks, the Bars to show bound, Add row checks) are a convenience and never replace the engine's. A repeated division in the viewer's Add action can be refused; in an engine request it is deduplicated. [CMP]
- **Breaking changes.** A breaking change is agreed by the project owner before it is built, is released as a new version, and is merged in the same squash merge as the recorded examples and checks it affects, so the automated agreement checks stay green. Before `1.0` the owner may allow a break in a new minor version; from `1.0` a break needs a new major version.
- **Additive changes stay safe.** A new optional field raises the minor version; callers ignore unknown result fields; unknown request fields are refused under a version that does not define them.
- **Each unit builds against the contract.** U1 builds the first subset and the decoder. U2 completes it. U3 and U4 extend and exercise it. U5 to U7 consume it only through the bridge. U5 builds and passes its tests without U6. [UW] [UD]

## Open questions

| Contract | Question | Owning stage | Needed before |
|----------|----------|--------------|---------------|
| Viewer input (not a wire contract) | The bar-count limit N for the viewer's Bars to show; the chosen value must not exceed 10,001, so that N − 1 stays within the request limit of 10,000 bars | Functional Design (browser design) | U5 builds the Bars to show check |
| C1 | The Rust representation of the typed equivalents of the messages, and the crate, function and type names; the logical model and the wire format above are fixed | Functional Design and Code Generation | U1 |
| C1 | The plain-language `message` wording of each error (the codes, rules, limit names and field paths are fixed here) | Functional Design | U1 records its first error examples; U4 records the rest |
| C1 (0.2) | The Rust names of the `0.2` entry points and types, and the final `message` wording of the `0.2` errors (the codes, rules, limit names and field paths are fixed here) | Functional Design for `0.2` | Before `0.2` is built |
| C2 | The command line tool's name and any option names (none is needed by the contract) | Functional Design | U1 |
| C3 | The exact WebAssembly binding shape for the one call, and whether the bridge also offers an entry that accepts bytes (which decides whether the invalid-UTF-8 case also runs through the bridge) | Functional Design | U1 |

## Assumptions & Open Questions

- Results and errors carry a `kind` field (`grid-result`, `error`) so a single outcome document can be told apart, which the bridge needs because it returns both through one call. [assumption] The consolidated answers do not name the field.
- The request wire names (`tempo.value`, `tempo.note`, `dotted`, `meter`, `beatGrouping`, `sampleRate`, `startBar`, `barCount`, `divisions`, `frameRounding`) and the result field names are proposed here from the confirmed model; the encoding rules (strings versus integers, fractions, versions) are the confirmed ones. [assumption]
- A recorded example's and a raw-input case's `name` is unique across its set. [assumption]
- The `message` texts shown in the examples are illustrative; their final wording is a Functional Design item. [assumption]
- The viewer-internal handoffs H1 to H4 and H6 name content and direction only; the owner's decisions cover H5 and H7. [assumption]
- The half-open range-membership rule is settled and not reopened. N stays open for browser design within Functional Design. [REQ]
