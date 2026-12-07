# Contract 0.3: draft for approval (locate, quantize, offset)

**Status:** a draft, 2026-12-07. **Decisions D-1 to D-6 were approved as drafted the same day, and this revision folds in three clarifications** (the representation bound on required reduced outputs, the version rules, and a valid encoded offset batch). Contract design only. Nothing is applied: no contract text, code, fixture, test, commit or push was changed. This file is the only addition.

**Accepted 2026-12-07, including the offset error paths.** Two clarifications were added after acceptance: `offset-source-beyond-bound-target-fits` gains a frame-based item (−60,000,000,000,000/(2^127 − 1) frames) that must reach the same target as its span-based item, and the `"0.9"` fixture is stated to stay unsupported when 0.4 ships while its supported-version list and message change then.

**What changed in this revision:** 2.4, 2.6 and section 4 apply the bound to required reduced outputs only and qualify the round-trip and composition properties; the residual's denominator is stated to divide the least common multiple; section 5.1 lists the exact operation errors kept for identified 0.1 and 0.2 requests; 5.2 states that every still-unsupported version gets the updated list and that `version-99-0` is the only existing fixture that changes; 2.10 replaces the invalid 10,000-item offset example with a valid encoded batch and separates the item cap from the byte cap; section 6 adds 7 fixtures (41 in all).

**Based on:** the shipped 0.2 contract at commit `048b5834828a081b2b179e69664e000bd3e0eb48` ([wire reference](../wire-reference.md), [contract summary](../../aidlc/spaces/default/intents/261130-time-grid-engine/inception/contract-design/contract-summary.md)), the [substrate proposal](substrate-review.md) (sections 5.0 to 5.3, 7 and D3, D6 to D8), the 20 shared inverse fixtures in [`fixtures/inverse/`](../../fixtures/inverse/), and the approved [0.2 draft](contract-0.2.md).

**What was checked.** Every fixture value below was computed with exact rational arithmetic (Python `Fraction`) in a model written for this draft, outside the repository, and not with the engine. The model implements quantization twice, as the neighbour search the contract specifies and as a brute-force scan of every tick in the nearby bars, and the two agreed on every case. It also checked:

- the 20 inverse pairs in both directions, from frames and from seconds;
- 720 locate-and-resolve round trips and 720 quantizations against the brute-force scan;
- 300 midpoint ties between neighbouring ticks of random timelines (all go to the later tick);
- 2,387 offset checks (composition, unit agreement and zero identity) on random timelines;
- in this revision: the reduced residual denominator divides the least common multiple in 400 random quantizations (strictly smaller in 5); `resolve` of the offset fixture's source coordinate fails the bound while its target fits; the two refused cases (an offset target and a located coordinate) each have exactly one output beyond the bound; a valid offset batch of 6,951 items fits the byte cap and the 6,952nd does not.

No test, check or build of the repository was run. The model and its 41 generated fixture files are kept in the session scratch folder, outside the repository; every fixture is also written out in section 6.

**Seen, inferred, proposed.** *Seen* is read in the repository or computed by the model. *Proposed* is this draft's text. *Inferred* is an estimate and is labelled. Names of Rust items and message wording are proposals, fixed in Functional Design as for 0.1 and 0.2.

---

## 1. Summary of the draft

| | |
|---|---|
| **Operations added** | `locate` (times to coordinates, with optional quantization to the nearest tick and its exact residual) and `offset` (a coordinate plus a signed duration). Quantization is part of `locate`: it is requested by giving `divisions` ([D-1](#d-1-quantize-is-part-of-locate)) |
| **Versions** | `locate` and `offset` exist from version `"0.3"` only. 0.1 and 0.2 behaviour is byte-for-byte unchanged, with one documented change ([section 5](#5-how-01-and-02-are-preserved-and-tested)) |
| **Exactness** | Everything is an exact fraction. No operation rounds a musical position. The only roundings are the existing `nearestFrame` option (floor of x + 1/2, a half going to the later frame) and the choice of a tick, which uses exact distances and breaks a tie toward the later tick |
| **Limits** | No new limit names. `points-per-request` (10,000) counts `times` and `items`; `bar-number` (1,010,000) bounds every computed bar |
| **New rule** | `before-origin` (one new `rule` name under `invalid-field`) |
| **New fixtures** | 12 locate and quantize, 9 offset, 20 raw-input cases (41 files), plus a frozen record of what the unchanged 0.2 build answers. `version-99-0` is the only existing fixture that changes |
| **Decisions** | Six, all approved as drafted on 2026-12-07 ([section 7](#7-decisions)); the clarifications of the same day expose none that needs approval |

---

## 2. The draft contract text

The text below is written to be applied to the contract summary the way the 0.2 diff was, after approval. Section numbers refer to the wire reference.

### 2.1 The envelope and the version rule

- `operation` keeps its 0.2 meaning: optional, default `grid`, checked at step 3b. **Its allowed values depend on the request's version:** `grid`, `resolve`, `reexpress` in 0.2; those three plus `locate` and `offset` in 0.3. Any other string is `invalid-field`, rule `allowed-value`, field `operation`. The message names the set of the request's own version, so a 0.2 request keeps its 0.2 message ("Operation must be one of grid, resolve or reexpress.") and a 0.3 request gets "Operation must be one of grid, resolve, reexpress, locate or offset."
- A 0.2 request that names `locate` or `offset` is therefore refused exactly as today ([`operation-not-in-0-2`](../../fixtures/raw/operation-not-in-0-2.json), unchanged). A 0.1 request that names any operation is still `unknown-field`.
- A 0.3 `grid`, `resolve` or `reexpress` request is the 0.2 request with the version `"0.3"`, and its result is the 0.2 document with `"version":"0.3"` and nothing else changed.
- Every result carries the version of its request. An error found after the decoder identified a supported version carries that version, so a 0.3 error says `"0.3"`; an error found before carries `"0.1"` (the D2 rule, unchanged).
- **The supported versions become `0.1`, `0.2` and `0.3`.** Consequence: `version-99-0` lists three versions ([5.2](#52-the-one-existing-fixture-that-changes-again)).
- Result kinds: `locate-result`, `offset-result`. In Rust, `Answer` gains `Locate(LocateResult)` and `Offset(OffsetResult)`.

### 2.2 Shared input forms

**A time** (in `locate`) is exactly one of:

| Form | Fields | Meaning |
|---|---|---|
| frame | `frame` (canonical decimal text, 0 or more) and optional `remainder` (a fraction, default `0/1`, at least 0 and below 1) | `frame + remainder` frames from the origin, at the request's `sampleRate` |
| seconds | `seconds` (a fraction, at least 0, any terms) | `seconds × sampleRate` frames, exactly |

Neither or both forms, or a `remainder` without `frame`, is `invalid-field`, rule `item-form`, at `times[i]`, as in `reexpress`. There is no signed time: a time before the origin cannot be written, and a sign is `decimal-text`.

**A coordinate** (in `offset`, field `from`) is the 0.2 `CoordinateInput`, unchanged: `bar` 1 to 1,010,000, `span` 1 to the number of `beatGrouping` entries, `fraction` at least 0 and below 1, in any terms.

**A signed fraction** is `{"numerator": "…", "denominator": "…"}`. The denominator is canonical decimal text of 1 or more, as everywhere. The numerator is canonical decimal text with an optional leading `-`: digits with no leading zeros, `"0"` for zero, and `"-0"`, `"+1"`, `"-01"` are `invalid-field`, rule `decimal-text`. Terms need not be lowest. A component above 2^127 − 1 in magnitude is `unrepresentable-value` at its own path, as in 0.2 (R1).

**A duration** (in `offset`, field `by`) is `{"amount": <signed fraction>, "unit": "<unit>"}`; both fields are required.

| `unit` | One unit is | In frames |
|---|---|---|
| `frames` | one sample frame | 1 |
| `seconds` | one second | the sample rate |
| `whole-notes` | one whole note | W |
| `bars` | one bar | B |
| `spans` | one beat span, whatever its length | not constant; see 2.5 |

Any other string is `invalid-field`, rule `allowed-value`, at `items[i].by.unit`; a value that is not a string is `wrong-type`. W and B are the lengths of 0.1: with the counted note's value v (whole 1, half 1/2, quarter 1/4, eighth 1/8, sixteenth 1/16, thirty-second 1/32, times 3/2 when dotted) and the tempo T, **W = 60 × sampleRate ÷ (T × v) frames**, a span lasts W × its `beatGrouping` entry ÷ the denominator, and **B = W × numerator ÷ denominator**. A dotted eighth is 3/16 whole notes and a triplet eighth is 1/12. (Seen: [`timeline.rs`](../../crates/timetravel-engine/src/timeline.rs) and 5.0 of the proposal; TA has W = 96,000, B = 96,000, spans of 24,000.)

### 2.3 The coordinate of a time (C1, unchanged from 0.2)

A time *t* from 0 up to, but not including, the start of bar 1,010,001 has exactly one coordinate: bar = ⌊*t* ÷ B⌋ + 1; span = the one whose half-open interval [start, end) in that bar holds *t*; fraction = (*t* − start) ÷ length. A time on a span boundary belongs to the later span with fraction `0/1`, and a time on a bar line to the later bar. `locate` implements this rule; `resolve` maps the coordinate back. The 20 inverse pairs pin it ([5.4](#54-the-20-inverse-pairs-in-the-locate-direction)).

### 2.4 `locate`

| Field | JSON type | Required | Meaning and allowed values | Refused with |
|---|---|---|---|---|
| `version` | string | yes | `"0.3"` | as in 0.2 |
| `operation` | string | yes | `"locate"` | step 3b |
| `tempo`, `meter`, `beatGrouping`, `sampleRate` | as for the grid | yes | Exactly the grid's fields, rules and errors | as for the grid |
| `times` | array of times | yes, may be empty | At most 10,000 entries, counted as supplied before the entries are read | `limit-exceeded`, limit `points-per-request`; each entry as in 2.2 |
| `divisions` | array of integers | no, default `[]` | As for the grid. When not empty, every time is also quantized to the nearest tick of these divisions | as for the grid |
| `frameRounding` | string | no | `"nearest"` adds `nearestFrame` to every position in the result | `allowed-value` |

`startBar`, `barCount`, `points`, `items`, `sampleRates` and any other field are `unknown-field`, and the message names the operation (`The request has a field the locate operation does not define: points.`).

**Result.** `{"kind":"locate-result","version":"0.3","located":[…],"unavailableSpans":[…]}`.

- `located[i]` answers `times[i]`, in request order, repeats kept, at most 10,000.
- `located[i].point` is a grid position: `coordinate` (the coordinate of the time, reduced), `time` (the time as `frame` and `remainder`, exact), `elapsedSeconds` (exact, `(frame + remainder) ÷ sampleRate`; for a time given as seconds, those seconds reduced), `frames`, `nearestFrame` (only with `frameRounding`) and `divisions` (always present; the requested divisions that are available in the point's span and reach it, `[]` when none are named). The shape is the shape of a `resolve` point.
- `located[i].nearestTick` and `located[i].residual` are present exactly when `divisions` is not empty **and** at least one requested division is available in some span. `nearestTick` is a position of the same shape. `residual` is the signed fraction *t* − the tick's time, **in frames**. They are absent for every entry when `divisions` is `[]`, and for every entry when no requested division is available anywhere (then `unavailableSpans` says why).
- `unavailableSpans` is exactly what a grid request with the same timeline and divisions returns, and is `[]` when `divisions` is empty.
- A located bar above 1,010,000 is `limit-exceeded`, limit `bar-number`, field `times[i]`. A component of the result above 2^127 − 1 after reduction is `unrepresentable-value` at `times[i]`. Nothing is returned for any time (all or nothing, D5).

**Properties** (tested). They hold **when the request is valid and every required reduced output of the cases involved fits the documented limits** (a component of 2^127 − 1 or less, a bar of 1,010,000 or less, a time at or after the origin); where an output does not fit, the operation refuses with `unrepresentable-value` or `bar-number`, and a property is not claimed for that case.

- Locating the time of a resolved coordinate gives the coordinate back, and resolving a located time gives the time back, when the coordinate and the time are representable outputs of the operation that produced them.
- `time` of `point` equals the time given, and `time` of `nearestTick` plus `residual` equals the time given.
- The reduced denominator of `residual` **divides** the least common multiple of the denominators of the time and of the tick's time; it need not equal it. Over 400 random quantizations it was strictly smaller in 5. A concrete case: TA, division 7, time 3,429 + 1/14 frames (denominator 14) and the tick (1,1,1/7) at 3,428 + 4/7 (denominator 7): the least common multiple is 14 and the residual is exactly 1/2.

### 2.5 Quantization (the `divisions` of `locate`)

**The ticks.** The candidates are the ticks of the requested divisions, exactly the positions a grid request with the same divisions would return, taken over every bar from 1 up: in each span where at least one requested division is **available** (its step is one frame or more; a span's availability is the same in every bar), each available division *d* contributes the points *j*/*d* of the span for *j* = 0 to *d* − 1, so a span's start is a tick when any requested division is available there, and a tick lists every available requested division that reaches it. A span where no requested division is available has no tick. There is no tick before the origin.

**The nearest tick.** The tick with the smallest exact distance |*t* − tick time|, in any span and any bar, across span and bar lines, **skipping spans that have no tick**.

- **A tie goes to the later tick.** This is the rule `nearestFrame` already uses for an exact half.
- If *t* is itself a tick, that tick is chosen and the residual is 0.
- If no tick exists before *t* (it lies before the first tick, for instance in a span with no tick at the start of the timeline), the nearest tick is the first one after it. A tick never exists before the origin, so there is no tick "below" bar 1.

**The residual** is *t* − the tick's time: **positive when the time is after the tick, negative when it is before it**, in frames, exact. A tie always gives a negative residual of half the gap. To convert to seconds, divide by the sample rate; the result does not carry it, because it is derivable.

**The last bar.** The tick chosen is the true nearest tick, whatever bar it is in. If it is in a bar above 1,010,000, the item is `limit-exceeded`, limit `bar-number`, field `times[i]`: the contract never returns a tick other than the nearest, and never names a bar it cannot carry ([D-4](#d-4-behaviour-at-the-edges-of-the-timeline)). Example: [`quantize-tick-beyond-the-bar-limit`](#63-raw-input-cases-for-the-new-rules).

**Cost.** Per time, the work depends on the number of divisions and spans, never on a division's value: the neighbouring ticks of each available division are *j*/*d* with *j* = ⌊*x*·*d*⌋ and *j* + 1, and the search steps over at most the spans of one bar. A pattern of up to 1,000,000 ticks is never built (risk R5 of the proposal). The `positions` limit does not apply.

**The search, as specified** (the contract's behaviour; the implementation may differ if it gives the same answers): locate *t* as (bar, span *s*, fraction *x*). If span *s* has available divisions: *lower* = the greatest ⌊*x*·*d*⌋/*d* over its available *d*; if *lower* = *x*, the tick is *t* itself. Otherwise *upper* = the least (⌊*x*·*d*⌋ + 1)/*d*; the later neighbour is (bar, *s*, *upper*) when *upper* is below 1, else the start of the next span, in this or the next bar, that has available divisions; the earlier neighbour is (bar, *s*, *lower*). If span *s* has none: the earlier neighbour is the last tick, the greatest (*d* − 1)/*d*, of the nearest earlier span that has available divisions, if any exists in bar 1 or later, and the later neighbour is the start of the next such span. Compare the two by exact distance, the later one winning a tie.

### 2.6 `offset`

| Field | JSON type | Required | Meaning and allowed values | Refused with |
|---|---|---|---|---|
| `version`, `operation` | | yes | `"0.3"`, `"offset"` | |
| `tempo`, `meter`, `beatGrouping`, `sampleRate` | as for the grid | yes | Exactly the grid's | as for the grid |
| `items` | array | yes, may be empty | At most 10,000 entries, counted as supplied. Each is `{"from": <coordinate>, "by": <duration>}`; `by` is required | `points-per-request`; `required` at `items[i].by`; each part as in 2.2 |
| `divisions` | array of integers | no, default `[]` | As for the grid. They decide each target's `divisions` and the `unavailableSpans`; they add no points | as for the grid |
| `frameRounding` | string | no | `"nearest"` adds `nearestFrame` to every target | `allowed-value` |

**Result.** `{"kind":"offset-result","version":"0.3","points":[…],"unavailableSpans":[…]}`: the shape of a `resolve-result`. `points[i]` answers `items[i]` and is a grid position (2.4), in request order, repeats kept.

**Meaning.**

- For `frames`, `seconds`, `whole-notes` and `bars`: the target time = the time of `from` (as `resolve` computes it) + `amount` × the unit's length in frames. The target coordinate is the coordinate of that time (2.3).
- For `spans`: the span count of a coordinate is c = (bar − 1) × n + (span − 1) + fraction, for n spans in a bar. The target count is c + `amount`, and the target coordinate is bar = ⌊c ÷ n⌋ + 1, span = ⌊c⌋ mod n + 1, fraction = c − ⌊c⌋. **A span is one unit whatever its length**: in 7/8 grouped 2+2+3, one span is 24,000, 24,000 or 36,000 frames, and half a span is half of the span the count lands in. The fraction of `from` is kept ([`offset-spans-in-7-8`](#62-offset)). This is decision D6 of the proposal ([D-3](#d-3-offset-units)).
- An exact landing on a span boundary is the later span with fraction `0/1`, and on a bar line the later bar.

**What is bounded.** The bound of 2^127 − 1 applies to what the operation must return: **the target position** (its coordinate's fraction, its `time` frame and remainder, its `elapsedSeconds`), not to the source. The `from` coordinate is only a request component, which must be valid (its written components are at most 2^127 − 1, R1) but **need not be a representable output of `resolve`**: an offset may start from a coordinate that `resolve` would refuse with `unrepresentable-value` and land on a target that fits ([`offset-source-beyond-bound-target-fits`](#62-offset)). The intermediate time is exact and may be wider than the bound. The converse holds too: a target whose reduced output does not fit is refused ([`offset-target-beyond-bound`](#63-raw-input-cases-for-the-new-rules)).

**Errors** (derived values, step 7, item by item in this order): a target before the start of bar 1, beat 1 is `invalid-field`, rule `before-origin`, field `items[i].by` (there is no clamping, [D-4](#d-4-behaviour-at-the-edges-of-the-timeline)); a target bar above 1,010,000 is `limit-exceeded`, limit `bar-number`, field `items[i].by`; a target output above 2^127 − 1 after reduction is `unrepresentable-value` at `items[i]`. A target at exactly the origin is valid.

**Properties** (tested), **qualified as for `locate`: they hold when each request is valid and every required reduced output involved fits the documented limits** (every target at or after the origin, in a bar of 1,010,000 or less, with reduced outputs of 2^127 − 1 or less).

- An offset of 0 returns the coordinate of `from`, reduced, when `from` is itself a representable output.
- Offsets in one unit **compose**: offsetting by *a* then by *b* equals offsetting by *a* + *b*, when the first target is a valid output (it is a required output of the first request) and both sides are defined. The combined offset can succeed where the two steps do not, because the intermediate is an output of the first step only: starting at the coordinate of `offset-source-beyond-bound-target-fits`, an offset of +1/(2^127 − 1) span and then −1/(2^127 − 1) span fails at the first step, while the single offset of 0 succeeds.
- The units agree: one bar in `bars` is B frames, `n` spans from a coordinate is one bar later, one whole note is W frames, one second is the sample rate in frames.
- `from + by` then `− by` returns `from` when both steps stay at or after the origin and both targets fit.

### 2.7 The check order, field paths, rules and limits

**Check order** ([How a request is checked](../wire-reference.md#how-a-request-is-checked)): the numbered steps keep their numbers.

- **3b** uses the version's own operation set (2.1).
- **4, unknown fields:** the fields defined are those of the operation; then the entries of `times` that are objects (each followed by its `remainder` or `seconds`), or the entries of `items` (each followed by `from`, its `fraction`, then `by` and its `amount`).
- **5, shapes, in the field table's order:** for `locate`: `times` and each entry (`item-form` first, then `frame`, `remainder.numerator`, `remainder.denominator` or `seconds.numerator`, `seconds.denominator`), then `divisions`, then `frameRounding`. For `offset`: `items` and each entry (`from.bar`, `from.span`, `from.fraction.numerator`, `from.fraction.denominator`, then `by`, `by.amount.numerator`, `by.amount.denominator`, `by.unit`), then `divisions`, then `frameRounding`. An exact integer that is not canonical (or has a sign where unsigned) is `decimal-text`.
- **6, values:** as for `points` in 0.2: the count of `times` or `items` against 10,000 first, then each entry in order; a remainder or a `from` fraction below 1; a denominator of 1 or more; an exact component above 2^127 − 1; the unit's value.
- **7, derived values:** each item in order: a located bar against `bar-number`; the nearest tick's bar; `before-origin`; `unrepresentable-value`.
- **All or nothing (D5):** each step runs over every item before the next step starts; within a step the lowest index is reported.

**Field paths:** `times[i]`, `times[i].frame`, `times[i].remainder`, `times[i].remainder.numerator`, `times[i].seconds`, `times[i].seconds.denominator`; `items[i]`, `items[i].from.bar`, `items[i].from.span`, `items[i].from.fraction.numerator`, `items[i].by`, `items[i].by.amount.numerator`, `items[i].by.amount.denominator`, `items[i].by.unit`.

**Vocabulary.** One new rule: `before-origin` (`invalid-field`). `decimal-text` also covers a bad sign on a signed numerator. `item-form` also covers `times[i]`. `unknown-field`, `required`, `wrong-type`, `positive-whole-number`, `allowed-range`, `allowed-value`, `whole-number` and `exact-value-bound` are reused. **No new `limit.name`:** `points-per-request` counts `times` and `items`, and `bar-number` bounds a located or computed bar. Additive under the versioning rules.

**Error examples** (each a raw-input case, [6.3](#63-raw-input-cases-for-the-new-rules)):

| Case | `version` | `code` / `rule` | `field` |
|---|---|---|---|
| Frame and seconds both given | `0.3` | `invalid-field` / `item-form` | `times[0]` |
| A signed frame | `0.3` | `invalid-field` / `decimal-text` | `times[0].frame` |
| A remainder of 1 | `0.3` | `invalid-field` / `allowed-range` | `times[0].remainder` |
| First frame of bar 1,010,001 | `0.3` | `limit-exceeded`, limit `bar-number` 1010000 | `times[0]` |
| Nearest tick in bar 1,010,001 | `0.3` | `limit-exceeded`, limit `bar-number` | `times[0]` |
| Offset before the origin | `0.3` | `invalid-field` / `before-origin` | `items[0].by` |
| Offset beyond bar 1,010,000 | `0.3` | `limit-exceeded`, limit `bar-number` | `items[0].by` |
| Unit `beats` | `0.3` | `invalid-field` / `allowed-value` | `items[0].by.unit` |
| Amount `+1` or `-0` | `0.3` | `invalid-field` / `decimal-text` | `items[0].by.amount.numerator` |
| `by` missing | `0.3` | `invalid-field` / `required` | `items[0].by` |
| `points` in a locate request | `0.3` | `invalid-field` / `unknown-field` | `points` |
| `phase` in a 0.3 request | `0.3` | `invalid-field` / `allowed-value` | `operation` |

### 2.8 The schema additions (YAML, as in the contract summary)

```yaml
  # ---- 0.3: locate and offset ----
  Operation:          # the allowed set depends on the request's version: 0.2 grid, resolve, reexpress; 0.3 also locate and offset
    type: string
    enum: [grid, resolve, reexpress, locate, offset]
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
      unit:   { type: string, enum: [frames, seconds, whole-notes, bars, spans] }   # another string: allowed-value
  LocateRequest:
    type: object
    additionalProperties: false
    required: [version, operation, tempo, meter, beatGrouping, sampleRate, times]
    properties:        # fixed checking order; divisions and frameRounding optional
      version: { $ref: '#/definitions/GridRequest/properties/version' }   # a version that defines locate: 0.3
      operation: { const: locate }
      tempo: { $ref: '#/definitions/GridRequest/properties/tempo' }
      meter: { $ref: '#/definitions/GridRequest/properties/meter' }
      beatGrouping: { $ref: '#/definitions/GridRequest/properties/beatGrouping' }
      sampleRate: { $ref: '#/definitions/GridRequest/properties/sampleRate' }
      times: { type: array, x-limit: { name: points-per-request, maximum: 10000 }, items: { $ref: '#/definitions/TimeInput' } }
      divisions: { $ref: '#/definitions/GridRequest/properties/divisions' }
      frameRounding: { type: string, enum: [nearest] }
  OffsetRequest:
    type: object
    additionalProperties: false
    required: [version, operation, tempo, meter, beatGrouping, sampleRate, items]
    properties:
      version: { $ref: '#/definitions/GridRequest/properties/version' }   # a version that defines offset: 0.3
      operation: { const: offset }
      tempo: { $ref: '#/definitions/GridRequest/properties/tempo' }
      meter: { $ref: '#/definitions/GridRequest/properties/meter' }
      beatGrouping: { $ref: '#/definitions/GridRequest/properties/beatGrouping' }
      sampleRate: { $ref: '#/definitions/GridRequest/properties/sampleRate' }
      items:
        type: array
        x-limit: { name: points-per-request, maximum: 10000 }
        items:
          type: object
          additionalProperties: false
          required: [from, by]
          properties:
            from: { $ref: '#/definitions/CoordinateInput' }
            by:   { $ref: '#/definitions/DurationInput' }
      divisions: { $ref: '#/definitions/GridRequest/properties/divisions' }
      frameRounding: { type: string, enum: [nearest] }
  LocateResult:
    type: object                       # open
    required: [kind, version, located, unavailableSpans]
    properties:
      kind: { const: locate-result }
      version: { $ref: '#/definitions/Version' }
      located:                         # entry i answers times[i]; at most 10,000
        type: array
        maxItems: 10000
        items:
          type: object
          required: [point]
          properties:
            point:       { $ref: '#/definitions/GridResult/properties/positions/items' }
            nearestTick: { $ref: '#/definitions/GridResult/properties/positions/items' }   # with residual; only when divisions is not empty and one is available somewhere
            residual:    { $ref: '#/definitions/SignedFraction' }                         # frames: time minus the tick's time; positive when the time is after the tick
      unavailableSpans: { $ref: '#/definitions/GridResult/properties/unavailableSpans' }
  OffsetResult:                        # the shape of ResolveResult
    type: object
    required: [kind, version, points, unavailableSpans]
    properties:
      kind: { const: offset-result }
      version: { $ref: '#/definitions/Version' }
      points: { type: array, maxItems: 10000, items: { $ref: '#/definitions/GridResult/properties/positions/items' } }
      unavailableSpans: { $ref: '#/definitions/GridResult/properties/unavailableSpans' }
  SignedFraction:     # a result fraction that may be negative: reduced, positive denominator
    type: object
    required: [numerator, denominator]
    properties:
      numerator:   { $ref: '#/definitions/SignedDecimalString' }
      denominator: { $ref: '#/definitions/DecimalString' }
```

### 2.9 Rust names (proposed)

New entries in `timetravel_engine::api`, beside the 0.2 ones: `answer_locate_typed(&TypedLocateRequest) -> Result<LocateResult, ContractError>`, `answer_offset_typed(&TypedOffsetRequest)`, `answer_locate(&LocateRequest)`, `answer_offset(&OffsetRequest)`. `TypedLocateRequest` carries the timeline fields, `times: Vec<TypedTime>` (`TypedTime::Frame { frame: u128, remainder: Option<TypedFraction> }` or `TypedTime::Seconds(TypedFraction)`), `divisions` and `frame_rounding`. `TypedOffsetRequest` carries `items: Vec<TypedOffsetItem { from: TypedCoordinate, by: TypedDuration }>`; `TypedDuration { amount: TypedSignedFraction { numerator: i128, denominator: u128 }, unit: DurationUnit }` with `DurationUnit` an enum of the five units. `Answer` gains `Locate` and `Offset`, **which breaks an exhaustive `match` on `Answer` in a consumer**; the Rust API carries no stability promise ([api.md](../api.md#compatibility-and-toolchain)), and the grid entries (`answer_encoded`, `answer_typed`, `answer`) stay grid-only and unchanged.

### 2.10 Sizes and limits (computed, inferred)

**Two caps, kept apart.** The **item cap** is `points-per-request`: at most 10,000 entries in `times` or `items`, counted as supplied before any entry is read (step 6). The **encoded byte cap** is `request-bytes`: at most 1,048,576 bytes of UTF-8 in the whole encoded request, checked first (step 1), on every encoded request alike (X1). A request must satisfy both. Which one binds depends on the size of an entry.

Computed with the model, compact JSON with the trailing newline, on **valid encoded requests whose items all succeed** (timeline TB, divisions 5 and 7, `nearest`):

| Case | Items | Request | Response | Cap that binds |
|---|---|---|---|---|
| `locate`: 10,000 times near ticks, bars 1 to 2,500 | 10,000, all located | 705,674 bytes | **6,757,228 bytes** | the item cap (the request has 342,902 bytes to spare) |
| `offset`: the largest valid batch under the byte cap, from bar 2 upward, amounts of −3/8 to +3/8 whole note, every target at or after the origin | **6,951**, all succeed | **1,048,442 bytes** (average item 150.8 bytes; the next item would make it 1,048,593) | **2,045,065 bytes** (294.2 bytes a point; corrected at implementation, see the note below) | the encoded byte cap: a 6,952nd item is refused by `request-bytes` before any item is read |

The earlier draft's 10,000-item offset request (1,510,192 bytes) was invalid for exactly that reason, and its figures are replaced by the row above.

**Correction found at implementation (2026-12-07).** The response figure first computed for the 6,951-item batch, 2,045,384 bytes, came from a generator that put the fraction 5/5 = 1 on 1,158 of its items; a fraction of 1 is not a valid coordinate, so that batch was not valid and the engine refuses it (`allowed-range` at `items[4].from.fraction`). With every fraction below 1 the same 6,951 items and the same 1,048,442-byte request give a response of **2,045,065 bytes** with the trailing newline (2,045,064 as the bridge returns it), by an independent exact recomputation, and the Node measurement of the compiled bridge returns 2,045,064. The request size, the item count and every other figure are unchanged.

**Theoretical output bounds, not reachable batches.** The figures below are the size of a response whose every number has 39 digits, every optional part is present, every point lists 64 divisions of 7 digits, and 2,048 unavailable spans follow. They bound the *shape* of the output and say nothing about a request that could produce them:

| Case | At 10,000 items (the item cap) | Notes |
|---|---|---|
| `locate`, point and nearest tick and residual per time | 23,705,578 bytes | reachable only if 10,000 times fit under the byte cap, which holds for small times (13 bytes each) but not for times that make large outputs |
| `offset` | **11,315,577 bytes, theoretical only** | no request holds 10,000 offset items: an item is at least 140 bytes (unit `bars`; 142 with `frames` on a 4/4 timeline at 120), so at most **7,435** fit under the byte cap (7,436 is refused with the shortest timeline; corrected at implementation from a first computation of 7,331 that took the 142-byte item), and 3,403 at the largest item (307 bytes). With 7,331 items the same shape gives at most 8,403,698 bytes (computed, loose) |

For `locate` a time is 13 bytes at its smallest (`{"frame":"0"}`) and 175 at its largest, so the item cap binds for small times and the byte cap (at most 5,956 times) for the largest ones, as for 0.2 frame points.

**Inferred, not measured:** scaling the one measured 0.2 ratio (75.06 MiB of Wasm linear memory for a 13 MB `reexpress` response, 6.05 times) gives about 39 MiB for the typical `locate` response, about 137 MiB at its theoretical bound, about 12 MiB for the 6,951-item `offset` response, and about 49 MiB for its loose bound (65 MiB at the theoretical 10,000-item figure). The ratio was measured on a different result shape, so these are estimates, to be replaced by the measurements of the Wasm batch in [5.3](#53-the-tests), item 11. See also [D-6](#d-6-a-request-wide-duration-for-offset).

---

## 3. Behaviour at span boundaries, bar boundaries and the origin

| Situation | Rule | Fixture |
|---|---|---|
| A time on a span boundary | Later span, fraction `0/1` | [`locate-span-and-bar-boundaries`](#61-locate-and-quantize) |
| A time on a bar line, including one between two frames | Later bar, span 1, fraction `0/1` | [`locate-bar-line-between-frames`](#61-locate-and-quantize) |
| The frame before and the frame after a bar line | Last span of the earlier bar with a fraction just below 1; then span 1 with a small fraction | same |
| The origin | `locate` of 0 is (1, 1, 0). A tick at the origin exists when any division is available in span 1 | [`locate-origin-and-first-frames`](#61-locate-and-quantize) |
| Quantizing near the origin | There is no tick before the origin; the nearest tick is the first one after it when nothing lies before | [`quantize-skips-spans-with-no-available-division`](#61-locate-and-quantize) (first time) |
| An exact tie between two ticks in one span | The later tick; the residual is negative | [`quantize-5-6-ties-and-residuals`](#61-locate-and-quantize) |
| A tie across a span boundary or a bar line | The later tick, which is in the next span or bar | [`quantize-tie-across-a-beat`](#61-locate-and-quantize), [`quantize-tie-across-a-bar-line`](#61-locate-and-quantize) |
| A time inside a span with no available division | Snapped across it to the nearest tick in another span, possibly in the previous bar | [`quantize-skips-spans-with-no-available-division`](#61-locate-and-quantize) |
| No division available in any span | No `nearestTick`, no `residual`; `unavailableSpans` explains | [`quantize-no-division-available`](#61-locate-and-quantize) |
| An offset landing exactly on the origin | Valid: (1, 1, 0) | [`offset-to-and-from-the-origin`](#62-offset) |
| An offset landing before the origin | `before-origin` at `items[i].by`, never a clamp | [`offset-before-origin`](#63-raw-input-cases-for-the-new-rules) |
| An offset landing exactly on a span boundary or a bar line | Later span or bar, fraction `0/1` | [`offset-lands-on-span-and-bar-boundaries`](#62-offset) |
| An offset by an amount of spans in an uneven meter | The span count moves; the fraction is kept; the frame distance varies | [`offset-spans-in-7-8`](#62-offset) |
| The last nameable bar | Bar 1,010,000 can be located and resolved; the first frame of bar 1,010,001 is `bar-number` | [`locate-last-representable-bar`](#61-locate-and-quantize), [`offset-last-nameable-bar`](#62-offset) |
| A tick that would be in bar 1,010,001 | `bar-number` at `times[i]` | [`quantize-tick-beyond-the-bar-limit`](#63-raw-input-cases-for-the-new-rules) |
| Seconds against frames | The same time gives the same result either way; `elapsedSeconds` of a located point reproduces the seconds given, reduced | [`locate-seconds-and-frames-agree`](#61-locate-and-quantize) |

---

## 4. Exactness, rounding and arithmetic, in one place

1. **No floating point anywhere.** Times are exact rationals; `seconds` inputs are exact fractions; durations are exact fractions.
2. **The bound applies to required reduced outputs; wide intermediates never refuse.** As in 0.2 (D4, R1): a request component above 2^127 − 1 is refused as written, at its own path. Every intermediate (a sum, a product, a quotient before reduction) may be wider than the bound. Only a **required output, after reduction,** whose numerator or denominator is above 2^127 − 1 is `unrepresentable-value`, at the item (`times[i]`, `items[i]`). The required outputs are: for `locate`, the point (coordinate fraction, time frame and remainder, elapsed seconds, frames), and with divisions the nearest tick's position and the residual; for `offset`, the target position. A source `from` coordinate is a request component, not an output, so it is not tested as one. The reduced denominator of a residual divides the least common multiple of the denominators of the time and of the tick's time, and need not equal it; whether any request makes the residual the first output to exceed the bound is not claimed (the coordinate's fraction and the seconds are tested first in the fixtures below).
3. **Rounding.** None, except: `nearestFrame` = ⌊x + 1/2⌋ (an exact half goes to the later frame), and the choice of a tick (exact distance, the later tick on a tie). A musical position is never rounded to a frame in any result.
4. **Seconds.** `seconds × sampleRate` frames, exactly. A result's `elapsedSeconds` is always `(frame + remainder) ÷ sampleRate` reduced.
5. **Order of evaluation** is the fixed check order of 2.7, so the same bad request always gets the same error.

---

## 5. How 0.1 and 0.2 are preserved and tested

### 5.1 What is preserved

- **0.1:** every answer to a request identified as 0.1 stays byte-for-byte what it is, with `version-99-0` the one documented changed response in the frozen corpus (below). `operation` in a 0.1 request is still `unknown-field`. The grid entries of the Rust API stay grid-only.
- **0.2:** every answer to a request identified as 0.2 stays byte-for-byte what the shipped 0.2 build returns. That includes a 0.2 request naming `locate`, `offset` or any other operation, which keeps its 0.2 error and 0.2 message.
- **Explicitly versioned 0.3 requests are new support.** They were refused by the 0.2 build as an unsupported version, so they are not a compatibility exception.

**Operation errors that stay exact** (identified 0.1 and 0.2 requests; each is checked byte for byte, on the three surfaces):

| Request | Answer, unchanged | Fixture |
|---|---|---|
| 0.1, any `operation` (`grid`, `resolve`, `locate`, `offset`, or a number) | `version` `0.1`, `invalid-field`, rule `unknown-field`, field `operation`, message "The request has a field this version does not define: operation." (the first unknown field in document order, so with `operation` after `version` it is the one named) | [`operation-in-0-1-request`](../../fixtures/raw/operation-in-0-1-request.json) (existing); new, only to pin `locate` with its fields: `operation-locate-in-0-1-request` |
| 0.2, `operation` a string other than `grid`, `resolve`, `reexpress` (`locate`, `offset`, `phase`, …), with or without that operation's own fields | `version` `0.2`, `invalid-field`, rule `allowed-value`, field `operation`, message "Operation must be one of grid, resolve or reexpress." The operation is judged at step 3b, before any unknown field | [`operation-not-in-0-2`](../../fixtures/raw/operation-not-in-0-2.json) (existing); new: `operation-offset-in-0-2-request` |
| 0.2, `operation` not a string (`null` included) | `version` `0.2`, `invalid-field`, rule `wrong-type`, field `operation` | [`operation-wrong-type`](../../fixtures/raw/operation-wrong-type.json) (existing) |
| 0.2 `resolve` or `reexpress` with a field it does not define | the 0.2 `unknown-field` message that names the operation | the 0.2 corpus (5.3, item 2) |

The new messages exist only for requests that identify as 0.3, so no identified 0.1 or 0.2 request can reach them.

### 5.2 The one existing fixture that changes again

**`version-99-0.json` is the only existing fixture that changes.** It lists the supported versions. It changed in 0.2 (`["0.1","0.2"]`) and changes again in 0.3: `"supportedVersions":["0.1","0.2","0.3"]` and the message "Contract version 99.0 is not supported. Supported versions: 0.1, 0.2, 0.3." Its envelope `version` stays `"0.1"`.

**Any still-unsupported version gets the updated list.** The rule is general, not a property of that one file: every `unsupported-version` error, for any well-formed version this build does not support (`"99.0"`, `"0.4"`, `"1.0"`), carries `"supportedVersions":["0.1","0.2","0.3"]`, a message that ends "Supported versions: 0.1, 0.2, 0.3.", the envelope `version` `"0.1"` (found before a version is identified) and `requestedVersion` set to what the request named. Version 0.4 is such a version today, and so is any other version above the latest. **The new raw case uses `"0.9"` so that it stays unsupported when 0.4 ships.** What changes with every release that adds a version is its `supportedVersions` list and the message sentence, exactly as for `version-99-0`: when 0.4 ships, both fixtures' expected answers list `0.4` as well, and `"0.9"` is still refused as `unsupported-version`. (A fixture using `"0.4"` would stop being an unsupported-version case at that release, which is the reason for the choice.) `unsupported-version-0-9` pins the rule today and is a new fixture, not a change to an existing one. A version that is not `major.minor` (`"99"`, `"v1"`) is still `version-format`, and no existing fixture holds a supported list other than `version-99-0`'s.

The same list is asserted in the vocabulary, decoder, API and bridge tests and in the wire reference's example, which change with it. No other existing fixture changes ([D-5](#d-5-version-gating-and-the-second-change-to-version-99-0)).

### 5.3 The tests

1. **The frozen 0.1 corpus.** [`outcomes-0-1.tsv`](../../fixtures/compat/outcomes-0-1.tsv) (869 cases) is never rewritten. `compat_0_2.rs`, `agreement.rs` and the matrix tests keep comparing the dispatcher with it on the library, the real CLI and the compiled Wasm. The `version-99-0` line keeps its separate check: equal to the baseline except for the supported list and the message sentence, and equal to its new committed answer.
2. **A frozen 0.2 corpus, new.** Before any code changes, an ignored capture test (the same mechanism as `capture_outcomes_0_1`: it refuses to run after a source edit and refuses to overwrite) records what the unchanged 0.2 build answers, from commit `048b583`, into `fixtures/compat/outcomes-0-2.tsv`, committed alone and never rewritten. Contents (counts fixed at capture): the 14 operation fixtures, the 19 raw cases 0.2 added, `version-99-0` in its 0.2 form, the 20 inverse coordinates as single and as batch `resolve` requests, and a seeded generated set of about 200 `resolve` and 200 `reexpress` requests from the reference model (requests stored, answers recorded as length and SHA-256, errors in full, as in the 0.1 record). The 0.3 dispatcher is compared with it on all three surfaces. The only line that differs is `version-99-0` (supported list and message).
3. **Replays under 0.3.** The 16 grid, 2 viewer and 821 matrix requests and every 0.2 operation request are replayed with the version `"0.3"` (grid with `operation` omitted and with `"grid"`), and must give the 0.1 or 0.2 answer with only `version` changed: `"0.3"` where the version was identified, `"0.1"` for an error found before it was.
4. **Version gating.** The exact-error table of 5.1, parameterized over every operation name and over the request's own fields and their order: a 0.1 request naming `locate` or `offset` is `unknown-field`; a 0.2 request naming either, with or without its fields, is `allowed-value` with the 0.2 message; a 0.3 request naming `phase` is `allowed-value` with the five-name message; any still-unsupported version (`"99.0"`, `"0.4"`) lists `["0.1","0.2","0.3"]`.
5. **The new operations.** Every proposed fixture on the library, the real CLI and the compiled Wasm bridge, identical documents (`agreement.rs`); a seeded generated 0.3 matrix of `locate` and `offset` requests (requests stored, expected output computed by the independent `BigRational` reference model, not stored), as the grid matrix does.
6. **Properties** (seeded, in the reference-model test), **each asserted only for requests that are valid and whose required reduced outputs fit the documented limits, with the cases outside that set tested as refusals**: locate then resolve and resolve then locate; quantize equals the brute-force scan of the nearby ticks; a tick quantizes to itself with residual 0; the residual identity, and its reduced denominator divides the least common multiple of the time's and the tick's; a tie goes to the later tick; offset of 0 is the identity, offsets compose when both steps' targets are valid outputs, the units agree. A property is never asserted for a case where an output or an intermediate target does not fit; `offset-source-beyond-bound-target-fits`, `offset-target-beyond-bound`, `locate-wide-intermediate-fits` and `locate-output-beyond-bound` pin both sides of that line. These are the round-trip properties of A3 in the proposal.
7. **The inverse fixtures in the locate direction.** The 20 pairs, from each `time` and from each `elapsedSeconds`, must locate to the pair's coordinate on all three surfaces, and resolve back to the time; the files are unchanged ([5.4](#54-the-20-inverse-pairs-in-the-locate-direction)).
8. **Error matrix and vocabulary.** The three tests that read the contract summary gain `before-origin` and the new field paths; every new rule and limit has a raw case (`bar-number` is reachable on three new paths: a located time, a quantized tick and an offset target).
9. **Cost.** A test that a request with 64 divisions of 1,000,000 and many times is answered without building a pattern (bounded time and memory).
10. **Local checks.** `scripts/check.sh` keeps its steps; only the declared matrix test count and the required test-data list may need the same one-line edits as in 0.2. `check-recorded.sh` runs because the contract crate changes. The exact squash commit gets `verify-clean-checkout.sh` with `Full run: yes`.
11. **Wasm batch (Node, not a browser).** Two valid requests through the compiled bridge, each with every item succeeding: a 10,000-time `locate` request with divisions [5, 7] and `nearest` (the item cap), and the largest valid `offset` batch under the encoded byte cap (6,951 items in the computed example). Success, all results present and equal to an independent BigInt recomputation, response bytes and Wasm linear memory measured, reported apart from the computed and inferred figures of 2.10. A request one item over the byte cap is also sent, to show `request-bytes`.
12. **Docs and schemas.** The wire reference and integration guide, `request-0.3` and `outcome-0.3` schema files (validated with a one-off script, as in 0.2), the amended contract summary in the same squash merge.

### 5.4 The 20 inverse pairs in the locate direction

[IV1](../../fixtures/inverse/inverse-4-4-fractional-bar-boundary.json) (6 pairs), [IV2](../../fixtures/inverse/inverse-7-8-uneven-whole-frames.json) (6) and [IV3](../../fixtures/inverse/inverse-7-8-fractional-boundaries.json) (8), written in 0.2, are used unchanged. The model located every pair, from `time` and from `elapsedSeconds`, and resolved it back: all 20 agree (seen). In 0.3 the engine's `locate` must pass them on three surfaces:

- each `time` (`frame` and `remainder`) located to the pair's `coordinate`;
- each `elapsedSeconds` given as `seconds` located to the same `coordinate`;
- the pair's last case, `(1,010,000, 1, 0)` at frame 73,075,005,773 + 7/16, located without error, which is the largest bar a pair names.

---

## 6. Proposed boundary fixtures

Files in the C4 `RecordedExample` shape (`name`, `description`, `request`, `expected`) under `fixtures/locate/` and `fixtures/offset/`; each error is a raw-input case in `fixtures/raw/`. Timelines: TA 120 quarter-note BPM, 4/4 as 1+1+1+1, 48 kHz (W = B = 96,000, spans 24,000); TB 128 BPM, 4/4, 44.1 kHz (B = 82,687.5, spans 20,671.875); TC 120 BPM, 7/8 as 2+2+3, 48 kHz (spans 24,000, 24,000, 36,000, B = 84,000); TE 128 BPM, 7/8 as 2+2+3, 44.1 kHz (B = 1,157,625/16 = 72,351.5625). "f + r" is a frame and its remainder; (b, s, p/q) is a coordinate. Messages are illustrative.

### 6.1 locate and quantize

| Fixture | Input | Expected |
|---|---|---|
| `locate-origin-and-first-frames` | TA; frames 0, 1, 95,999; seconds 1/48,000 | (1,1,0) at 0, seconds 0; (1,1,1/24,000) at frame 1, seconds 1/48,000, for the frame input and for the seconds input; (1,4,23,999/24,000) at 95,999 |
| `locate-span-and-bar-boundaries` | TC; frames 23,999, 24,000, 47,999, 48,000, 83,999, 84,000; seconds 7/4 | (1,1,23,999/24,000); (1,2,0); (1,2,23,999/24,000); (1,3,0); (1,3,35,999/36,000); (2,1,0); (2,1,0) from the seconds. Every boundary is the later span or bar |
| `locate-bar-line-between-frames` | TB, nearest; frame 82,687; frame 82,687 + 1/2; frame 82,688 | (1,4,165,371/165,375), nearest 82,687; (2,1,0) at 82,687 + 1/2, seconds 15/8, frames 82,687 and 82,688, nearest 82,688 (the half goes later); (2,1,4/165,375), seconds 20,672/11,025 |
| `locate-seconds-and-frames-agree` | TA, nearest; seconds 1/10; frame 4,800; seconds 1/7 | (1,1,1/5) at 4,800, seconds 1/10, nearest 4,800, for both the seconds input and the frame input; (1,1,2/7) at frame 6,857 + 1/7 (48,000/7 frames), seconds 1/7, frames 6,857 and 6,858, nearest 6,857 |
| `locate-last-representable-bar` | TE; frame 73,075,078,124 | (1,010,000, 3, 496,109/496,125) at frame 73,075,078,124 + 0, seconds 18,268,769,531/11,025 |
| `quantize-5-6-ties-and-residuals` | TA, divisions [5, 6]; frames 0, 4,800, 4,400, 4,399, 4,401 | tick (1,1,0) [5,6], residual 0; tick (1,1,1/5) [5], residual 0; **4,400 is the midpoint of 4,000 and 4,800: tick (1,1,1/5), residual −400**; 4,399: tick (1,1,1/6) [6] at 4,000, residual **+399**; 4,401: tick (1,1,1/5), residual −399 |
| `quantize-tie-across-a-beat` | TA, divisions [3]; frame 20,000 | point (1,1,5/6); the ticks (1,1,2/3) at 16,000 and (1,2,0) at 24,000 are both 4,000 away: tick (1,2,0) [3], residual −4,000 |
| `quantize-tie-across-a-bar-line` | TA, divisions [1]; frames 12,000 and 84,000 | 12,000: tick (1,2,0), residual −12,000; **84,000 is the midpoint of 72,000 and the bar line at 96,000: tick (2,1,0) [1], residual −12,000** |
| `quantize-skips-spans-with-no-available-division` | TC, division 30,000 (step 4/5 frame in spans 1 and 2, 1.2 frames in span 3); frames 24,000 and 96,000 | `unavailableSpans`: division 30,000, spans 1 and 2, framesPerStep 4/5. **Frame 24,000** is in span 2 (no tick) and nothing earlier exists: tick (1,3,0) at 48,000 [30,000], residual −24,000. **Frame 96,000** is (2,1,1/2): the earlier tick is (1,3,29,999/30,000) at 83,998 + 4/5 (residual **+60,006/5**), the later is (2,3,0) at 132,000: the earlier wins |
| `quantize-no-division-available` | TA, division 24,001, frame 4,800 | point (1,1,1/5) with `divisions` []; **no `nearestTick`, no `residual`**; four unavailable spans (framesPerStep 24,000/24,001) |
| `quantize-with-nearest-frame-and-seconds` | TB, divisions [4], nearest; seconds 1/2 | point (1,2,1/15) at 22,050 + 0; tick (1,2,0) at 20,671 + 7/8, frames 20,671 and 20,672, nearest 20,672, seconds 15/32, [4]; residual 11,025/8 |
| `locate-wide-intermediate-fits` | TX (0.000001 quarter-note BPM, 1 MHz); the time of the 0.2 fixture RS5: frame 239,999,760,000,000,000,000 + 60,000,000,000,000/10,000,000,000,000,000,051 | (1,000,000, 1, 1/10,000,000,000,000,000,051) (q = 10^19 + 51), time as given, seconds 2,399,997,600,000,000,012,239,987,820,000,000/10,000,000,000,000,000,051, frames ending …000 and …001. As one fraction the intermediate is wider than 2^127 − 1, yet every reduced output fits, so the time is located. This is `resolve-wide-intermediate-fits` in the locate direction |

`quantize-skips-spans-with-no-available-division`, in full (request, then result):

```json
{"version":"0.3","operation":"locate","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3],"sampleRate":48000,"times":[{"frame":"24000"},{"frame":"96000"}],"divisions":[30000]}
```

```json
{"kind":"locate-result","version":"0.3","located":[{"point":{"coordinate":{"bar":1,"span":2,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"24000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"1","denominator":"2"},"frames":["24000"],"divisions":[]},"nearestTick":{"coordinate":{"bar":1,"span":3,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"48000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"1","denominator":"1"},"frames":["48000"],"divisions":[30000]},"residual":{"numerator":"-24000","denominator":"1"}},{"point":{"coordinate":{"bar":2,"span":1,"fraction":{"numerator":"1","denominator":"2"}},"time":{"frame":"96000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"2","denominator":"1"},"frames":["96000"],"divisions":[]},"nearestTick":{"coordinate":{"bar":1,"span":3,"fraction":{"numerator":"29999","denominator":"30000"}},"time":{"frame":"83998","remainder":{"numerator":"4","denominator":"5"}},"elapsedSeconds":{"numerator":"69999","denominator":"40000"},"frames":["83998","83999"],"divisions":[30000]},"residual":{"numerator":"60006","denominator":"5"}}],"unavailableSpans":[{"division":30000,"span":1,"reason":"step-shorter-than-one-frame","framesPerStep":{"numerator":"4","denominator":"5"}},{"division":30000,"span":2,"reason":"step-shorter-than-one-frame","framesPerStep":{"numerator":"4","denominator":"5"}}]}
```

The model wrote these files; the expected values in the tables are its output, and the fixture files will be generated by the reference-model test, which fails if a committed file differs.

### 6.2 offset

| Fixture | Input | Expected |
|---|---|---|
| `offset-dotted-eighth-over-a-beat` | TA; from (1,1,3/4) by 3/16 whole-notes | 18,000 + 18,000 = 36,000: (1,2,1/2), seconds 3/4 |
| `offset-push-over-a-bar-line` | TB, nearest; from (2,1,0) by −10 frames | (1,4,33,059/33,075) at 82,677 + 1/2, frames 82,677 and 82,678, nearest 82,678, seconds 33,071/17,640 |
| `offset-spans-in-7-8` | TC; from (1,3,1/2) by 1 span; from (1,1,0) by 3/2 spans; from (1,1,0) by 7/2 spans | (2,1,1/2) at 96,000; (1,2,1/2) at 36,000; (2,1,1/2) at 96,000. The first moves 30,000 frames (half of a 36,000-frame span and half of a 24,000-frame span) |
| `offset-bars-seconds-frames-agree` | TA; from (1,4,1/2) by 1/2 bar; from (1,1,0) by 1/3 second; from (1,1,0) by 16,000 frames | (2,2,1/2) at 132,000; (1,1,2/3) at 16,000; (1,1,2/3) at 16,000 |
| `offset-to-and-from-the-origin` | TA; from (1,2,0) by −24,000 frames; from (1,1,1/4) by −1/8 second; from (1,1,0) by 0 frames | (1,1,0) at 0 in all three: landing exactly on the origin is valid, and an offset of 0 is the identity |
| `offset-lands-on-span-and-bar-boundaries` | TC; from (1,1,0) by 1 span, by 3 spans, by 84,000 frames, by 1 bar; from (1,3,35,999/36,000) by 1 frame; from (2,1,0) by −1 frame | (1,2,0) at 24,000; (2,1,0) at 84,000 ×4 (3 spans, 84,000 frames, 1 bar and one frame after the last frame of bar 1); (1,3,35,999/36,000) at 83,999 |
| `offset-last-nameable-bar` | TA; from (1,1,0) by 1,009,999 bars; from (1,1,1/2) by 1,009,999 bars | (1,010,000,1,0) at 96,959,904,000, seconds 2,019,998; (1,010,000,1,1/2) at 96,959,916,000, seconds 8,079,993/4 |
| `offset-with-divisions-and-nearest` | TA, divisions [3, 4], nearest; from (1,1,0) by 1/3, 1/4 and 1/5 span | (1,1,1/3) at 8,000, [3]; (1,1,1/4) at 6,000, [4]; (1,1,1/5) at 4,800, [] (5 is not a requested division) |
| `offset-source-beyond-bound-target-fits` | TX (0.000001 quarter-note BPM, 1 MHz); two items from (1,000,000, 1, 1/D), D = 2^127 − 1 = 170,141,183,460,469,231,731,687,303,715,884,105,727: **item 0 by −1/D span** and **item 1 by −60,000,000,000,000/D frames** (one span of TX is 6 × 10^13 frames, so the two amounts are the same distance) | The source is the coordinate of the 0.2 raw case [`resolve-output-beyond-bound`](../../fixtures/raw/resolve-output-beyond-bound.json) (`points[1]`): resolved on its own its seconds need a numerator of about 4 × 10^58, so `resolve` returns `unrepresentable-value`. **Both items reach the same target:** (1,000,000, 1, 0) at frame 239,999,760,000,000,000,000 + 0, seconds 239,999,760,000,000 (the model asserts the two result positions are identical). Every written component is within the bound (the denominators equal it), the intermediate time is wide, and every reduced output of the target fits, so the offset succeeds |

`offset-dotted-eighth-over-a-beat`, in full:

```json
{"version":"0.3","operation":"offset","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"items":[{"from":{"bar":1,"span":1,"fraction":{"numerator":"3","denominator":"4"}},"by":{"amount":{"numerator":"3","denominator":"16"},"unit":"whole-notes"}}]}
```

```json
{"kind":"offset-result","version":"0.3","points":[{"coordinate":{"bar":1,"span":2,"fraction":{"numerator":"1","denominator":"2"}},"time":{"frame":"36000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"3","denominator":"4"},"frames":["36000"],"divisions":[]}],"unavailableSpans":[]}
```

### 6.3 raw-input cases for the new rules

| Fixture | Input | Expected error |
|---|---|---|
| `locate-item-form` | TA; `{"frame":"4800","seconds":1/10}` | 0.3, `invalid-field`, `times[0]`, `item-form` |
| `locate-negative-frame` | TA; frame `"-1"` | 0.3, `invalid-field`, `times[0].frame`, `decimal-text` |
| `locate-remainder-not-below-one` | TA; frame 5, remainder 1/1 | 0.3, `invalid-field`, `times[0].remainder`, `allowed-range` |
| `locate-seconds-denominator-zero` | TA; seconds 1/0 | 0.3, `invalid-field`, `times[0].seconds.denominator`, `positive-whole-number` |
| `locate-bar-beyond-the-limit` | TE; frame 73,075,078,125 (the first frame of bar 1,010,001) | 0.3, `limit-exceeded`, limit `bar-number` 1010000, `times[0]` |
| `quantize-tick-beyond-the-bar-limit` | TE, divisions [1]; frame 73,075,078,124, one frame before the end, whose nearest tick is the start of bar 1,010,001 | 0.3, `limit-exceeded`, limit `bar-number`, `times[0]` |
| `offset-before-origin` | TA; from (1,1,1/4) by −1/2 second | 0.3, `invalid-field`, `items[0].by`, `before-origin` |
| `offset-bar-beyond-the-limit` | TA; from (1,1,0) by 1,010,000 bars | 0.3, `limit-exceeded`, `bar-number`, `items[0].by` |
| `offset-unit-not-allowed` | unit `beats` | 0.3, `invalid-field`, `items[0].by.unit`, `allowed-value` |
| `offset-amount-plus-sign` | amount numerator `"+1"` | 0.3, `invalid-field`, `items[0].by.amount.numerator`, `decimal-text` |
| `offset-amount-negative-zero` | amount numerator `"-0"` | the same |
| `offset-missing-by` | an item with only `from` | 0.3, `invalid-field`, `items[0].by`, `required` |
| `locate-field-from-resolve` | a locate request carrying `points` | 0.3, `invalid-field`, `points`, `unknown-field` |
| `operation-not-in-0-3` | a 0.3 request naming `phase` | 0.3, `invalid-field`, `operation`, `allowed-value`, message "Operation must be one of grid, resolve, reexpress, locate or offset." |
| `locate-output-beyond-bound` | TD (133.3 BPM, 48 kHz); seconds 1/D, D = 2^127 − 1 | 0.3, `unrepresentable-value`, rule `exact-value-bound`, limit `exact-integer-magnitude` 170141183460469231731687303715884105727, `times[0]`. The input is within the bound and the time (48,000/D frames) and the seconds (1/D) fit; the coordinate's fraction is 1,333/(600 D), whose denominator does not |
| `offset-target-beyond-bound` | TX; from (1,000,000, 1, 0) by 1/D frame | 0.3, `unrepresentable-value`, `exact-value-bound`, `items[0]`: the target's seconds have the denominator 10^6 × D, beyond the bound, although every written component fits |
| `unsupported-version-0-9` | a grid request with version `"0.9"` | `version` `0.1`, `requestedVersion` `0.9`, `unsupported-version`, message "Contract version 0.9 is not supported. Supported versions: 0.1, 0.2, 0.3.", `supportedVersions` `["0.1","0.2","0.3"]` |
| `operation-offset-in-0-2-request` | a 0.2 request naming `offset`, with an `items` list | 0.2, `invalid-field`, `operation`, `allowed-value`, "Operation must be one of grid, resolve or reexpress." (judged at step 3b, before any unknown field) |
| `operation-locate-in-0-1-request` | a 0.1 request naming `locate`, with a `times` list | 0.1, `invalid-field`, `operation`, `unknown-field`, "The request has a field this version does not define: operation." |
| `grid-0-3-error-carries-0-3` | a 0.3 grid request with start bar 0 | 0.3, `invalid-field`, `startBar`, `positive-whole-number` |

Also **kept unchanged** and rerun: [`operation-not-in-0-2`](../../fixtures/raw/operation-not-in-0-2.json) (a 0.2 request naming `locate` still gets the 0.2 error), [`operation-in-0-1-request`](../../fixtures/raw/operation-in-0-1-request.json), [`operation-wrong-type`](../../fixtures/raw/operation-wrong-type.json) and every other existing fixture. The only existing fixture that changes is [`version-99-0`](../../fixtures/raw/version-99-0.json) (5.2). Counts: 12 locate and quantize files, 9 offset files and 20 raw files, so **41 new files** and one changed.

---

## 7. Decisions

**D-1 to D-6 were approved as drafted on 2026-12-07.** They are kept below as the record, with the clarifications of the same day folded in. **The three clarifications expose no decision that needs approval**; the choices they touch are listed in section 8, and one item (the field path of an unrepresentable offset target) is for the owner to overrule if wanted.

Approved: quantization stays inside `locate`; ties go to the later tick; the residual is input time minus tick time, in frames; the five offset units and a per-item `by`; MIDI ticks and a request-wide `by` are deferred; the origin and upper-bar errors are as drafted; `locate` and `offset` are gated to 0.3.

Anything else in the draft follows the approved 0.2 decisions (D1 envelope, D2 error version, D4 exactness, D5 all-or-nothing, D10 canonical text, D11 limits, R1 to R3) or is a drafting choice listed in section 8.

### D-1: quantize is part of `locate`

- **Options:** (a) one operation `locate` that also quantizes when `divisions` is given (proposed here and in the proposal, D3); (b) two operations, `locate` (a coordinate only) and `quantize` (a tick and a residual).
- **Recommendation: (a).** One input shape, one result shape, two operation names added instead of three, and quantizing after an offset or a resolve is "pass the result's `time` as a frame and remainder". (b) is cleaner if the owner wants `quantize` always to return a tick, at the cost of a third name and duplicated tests. The choice fixes the operation names and the result shape. **Approved: (a).**

### D-2: the quantization rules

- **(a) Ties go to the later tick** (as `nearestFrame`), not the earlier one and not an option.
- **(b) The residual is the time minus the tick**, in frames: positive when the input is late (after the tick), negative when early; a tie is always negative. The alternative, tick minus time ("how far to move"), flips every sign.
- **(c) The candidates are all ticks of all requested divisions**, including span starts when any division is available in the span, across span and bar lines, skipping spans with no available division.
- **Recommendation: all three as drafted.** (b) matches the usual grid-offset convention (a hit that is late has a positive offset). A direction option (earlier or later only, "floor" and "ceiling" quantization) can be added later as an additive field and is not in 0.3. **Approved as drafted.**

### D-3: offset units

- **Proposed:** `frames`, `seconds`, `whole-notes`, `bars`, `spans`. A `span` is one beat span whatever its length (the proposal's D6). No unit named `beats`, because in 7/8 grouped 2+2+3 a "beat" would be either a span or an eighth, and a quarter note is `1/4` of a whole note.
- **Open: MIDI ticks.** The proposal lists MIDI ticks (A4) under 0.3 contents, and this draft leaves them out. Options: (a) leave out of 0.3 (recommended): a `ticks` unit needs its own field (`ppq`) and its own quantize target (snapping to whole ticks), which is a feature in itself; (b) add it now as a sixth unit, `{"amount": …, "unit": "ticks", "ppq": 480}`, with ticks = whole notes × 4 × ppq exactly. Either way MIDI tick timing stays unconfirmed until approved.
- **Recommendation:** the five units; MIDI ticks as a separate later approval. **Approved: the five units; MIDI ticks deferred, with no release assigned.**

### D-4: behaviour at the edges of the timeline

- **Before the origin:** an offset that lands before bar 1, beat 1 is an error, `before-origin`, never clamped to the origin, and `locate` takes no negative time. Pre-roll and negative positions remain out of scope (they need the scope decision of the proposal's step 6).
- **Past the last nameable bar:** a located or computed bar above 1,010,000 is `bar-number`; **a quantization whose true nearest tick is in bar 1,010,001 is also `bar-number`**, rather than silently returning a farther tick. The alternative returns the nearest tick that can be named, which differs from the true nearest only in the last few frames of bar 1,010,000.
- **Recommendation:** as drafted. The alternative can never produce a wrong answer silently, but it does produce a different one at the extreme edge, so it needs a decision. **Approved as drafted.**

### D-5: version gating, and the second change to `version-99-0`

- **Proposed:** `locate` and `offset` exist only in version 0.3. A 0.2 request naming them keeps its 0.2 error and message, byte for byte. A 0.3 grid, resolve or reexpress request is the 0.2 request with the new version string.
- **Consequence approved:** adding 0.3 to the supported list changes [`version-99-0.json`](../../fixtures/raw/version-99-0.json) a second time (`["0.1","0.2","0.3"]`), and the tests and documents that assert the list. **It is the only existing fixture that changes**, and every still-unsupported version gets the updated list ([5.2](#52-the-one-existing-fixture-that-changes-again)). Identified 0.1 and 0.2 requests keep their exact operation errors ([5.1](#51-what-is-preserved)). Under D2 (b) this is the same kind of change as in 0.2, and the 0.2 frozen record (5.3) makes it explicit.
- **Recommendation:** approve. **Approved.**

### D-6: a request-wide duration for `offset`

- **Finding (computed):** every `offset` item carries its own `by`, so an item is at least 140 bytes and the **encoded byte cap** (1,048,576 bytes, `request-bytes`) allows at most 7,435 items (7,331 with the 142-byte item; corrected at implementation), below the 10,000 **item cap** (`points-per-request`); the largest valid batch in the model, with typical items, is 6,951 items. `locate` can reach the item cap with small times. A request that moves many points by the same amount (a nudge, a swing) repeats the duration in every item. The 10,000-item offset output figure of 11,315,577 bytes is a theoretical bound, not a reachable batch ([2.10](#210-sizes-and-limits-computed-inferred)).
- **Options:** (a) keep a per-item `by` only (proposed): one shape, a smaller batch; (b) add an optional request-level `by` used by every item that has none: a larger batch and a second way to write a request, with its own rules for errors and paths.
- **Recommendation: (a)** for 0.3. A request-level `by` is an additive field, so (b) can follow in a later minor version if a consumer needs it. **Approved: (a); request-wide `by` deferred.**

---

## 8. Drafting choices made within the approved decisions (overrule any)

- `divisions` is always present on a located or offset position, `[]` when none are named, as in the shipped `resolve` (R3).
- `unavailableSpans` is always present in `locate-result` and `offset-result`.
- `nearestTick` and `residual` are present together or absent together.
- The residual is in frames only; it is not repeated in seconds.
- `locate` accepts only non-negative times; a signed `frame` is `decimal-text`.
- A result's `coordinate` for a located time is the coordinate of that time; for `offset`, of the target.
- `points-per-request` is reused for `times` and `items` instead of new limit names; the message says "entries" where it says "points" today, and its wording is fixed in Functional Design.
- Request, result and error documents follow the 0.2 field names and shapes wherever one exists.
- Rust names are proposals (2.9).
- **Field paths of refused offset items.** A target before the origin or in a bar above 1,010,000 is reported at `items[i].by` (the amount is what moved it); a target whose reduced output does not fit is reported at `items[i]` (the target is what is too large). The alternative is `items[i]` for all three.
- **Fixture stability.** The raw case for an unsupported version uses `"0.9"`, not `"0.4"`, so that it stays an unsupported-version case when 0.4 ships. Its supported-version list and message will still change at that release, as `version-99-0`'s do.

## 9. Not in 0.3

`phase`, `coincidence`, `window` and `count` (planned for 0.4 in the proposal), pulse trains, per-cycle anchors, a quantize direction option, a request-wide `by`, MIDI ticks (D-3), tempo and meter maps, rational tempo, pre-roll and negative positions, timecode labels, batching with per-item outcomes, the exact crate and the viewer's migration. The viewer is not changed by 0.3.
