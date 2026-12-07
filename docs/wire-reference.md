# TimeTravel wire reference: contract versions 0.1, 0.2 and 0.3

This is the one reference for the messages of TimeTravel contract versions 0.1, 0.2 and 0.3: the request, the result and the error that the `timetravel` command line tool and the WebAssembly bridge exchange. Version 0.1 has one operation, the grid. Version 0.2 keeps it unchanged and adds two more, `resolve` (musical coordinates to exact times) and `reexpress` (times at other sample rates), with an `operation` field to name them. Version 0.3 keeps those three and adds two more, `locate` (times to musical coordinates, with optional quantization to the nearest tick) and `offset` (a coordinate moved by a signed duration). The Rust library reads the same requests on its encoded paths (`timetravel_engine::api::answer_encoded` for the grid, `answer_any_encoded` for any operation); its typed path takes the same request as Rust values, described in the [integration guide](api.md).

It describes what this build does. Where the [approved contract](../aidlc/spaces/default/intents/261130-time-grid-engine/inception/contract-design/contract-summary.md) says something else, the difference is recorded in [Where this build differs from the approved contract text](#where-this-build-differs-from-the-approved-contract-text); none of the recorded differences changes behaviour. Sections and rows marked **from 0.2** apply to a request that names version `0.2` or later, and those marked **from 0.3** to a request that names version `0.3`; everything else is unchanged from 0.1. The design record of 0.3 is the accepted [contract 0.3 proposal](proposals/contract-0.3.md).

## Contents

- [Encoding rules](#encoding-rules)
- [The request](#the-request)
- [Operations (from 0.2)](#operations-from-02)
- [Operations (from 0.3)](#operations-from-03)
- [How a request is checked](#how-a-request-is-checked)
- [Version negotiation](#version-negotiation)
- [The result](#the-result)
- [The results of `resolve` and `reexpress` (from 0.2)](#the-results-of-resolve-and-reexpress-from-02)
- [The results of `locate` and `offset` (from 0.3)](#the-results-of-locate-and-offset-from-03)
- [The error](#the-error)
- [Limits](#limits)
- [The command line tool](#the-command-line-tool)
- [The WebAssembly bridge](#the-webassembly-bridge)
- [The schema files](#the-schema-files)
- [What the schemas cannot express](#what-the-schemas-cannot-express)
- [Where this build differs from the approved contract text](#where-this-build-differs-from-the-approved-contract-text)

## Encoding rules

- **Format.** Every message is one UTF-8 JSON document: one request in, one outcome (a result or an error) out. A request may contain JSON whitespace anywhere JSON allows it, including after the document.
- **Output text.** Results and errors are written compactly, with no whitespace between tokens and their fields in a fixed order, so the same request gives byte-identical documents through the library, the command line tool and the bridge. The command line tool ends its line with a newline; the bridge returns the document without one.
- **Exact numbers.** No exact value is a JSON decimal. Every frame address, frame count, and fraction numerator and denominator is a **canonical decimal string**: base 10, no sign, no leading zeros, `"0"` for zero. JSON integers are used only for small bounded fields: bar, span and division numbers, sample rates, and the whole-number fields of a request. Read the strings as exact integers (for example with `BigInt` in JavaScript), never as floating-point numbers. **From 0.2** the same spelling is required of the exact integers a request carries (a frame, and each fraction numerator and denominator in `points`): another spelling (`"01"`, `"-1"`, `"+1"`) is `invalid-field` with the rule `decimal-text`, and a value that is not a string is `wrong-type`. **From 0.3** one numerator may carry a sign: the numerator of an `offset` amount and of a `locate` residual is the same decimal text with an optional leading `-` (see [Signed fractions](#signed-fractions-from-03)).
- **Fractions.** A fraction is `{"numerator": "...", "denominator": "..."}` in lowest terms, with a positive denominator, and `0/1` for zero. **From 0.2** a fraction in a request need not be in lowest terms: `2/14` is accepted and read as `1/7`, and every fraction in a result is returned reduced. Its denominator must still be 1 or more.
- **Magnitude.** No normalized exact integer on the wire is above 2^127 − 1 (170141183460469231731687303715884105727). A required exact result above it is `unrepresentable-value`. No grid request within the documented limits reaches it. **From 0.2** a `resolve` or `reexpress` request can: a request component written above the bound is refused at its own field path (even when the fraction would reduce to a value that fits), and a point whose reduced output needs a component above it is refused with `field` naming the point. Results are never rounded to fit, and a wide intermediate alone never refuses a point whose reduced outputs fit.
- **Frames.** A frame is a sample frame: one time step of the audio across all its channels (one sample per channel at the same instant), so a sample rate of 48 kHz is 48,000 frames a second whatever the number of channels.
- **Frame positions.** A point in time is `{"frame": "...", "remainder": <fraction>}`, meaning `frame + remainder` frames from the origin. `frame` is the floor (the last whole frame at or before the point) and `remainder` is at least 0 and less than 1. The origin is bar 1, beat 1: frame 0, time 0.
- **Version.** One string, `major.minor`: `"0.1"`, `"0.2"` or `"0.3"`.

## The request

One JSON object. An example, the one-bar request of [`fixtures/grid/one-bar-divisions-5-6.json`](../fixtures/grid/one-bar-divisions-5-6.json):

```json
{"version":"0.1","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":1,"divisions":[5,6]}
```

This section is the grid request, the only request of version 0.1. A 0.2 request is the same document with the version `"0.2"` and, optionally, `"operation":"grid"`; its answer is the same document with `"version":"0.2"`. The same holds for `"0.3"`: a 0.3 grid request is the 0.1 document with the version `"0.3"`, and its answer is the 0.1 document with `"version":"0.3"` and nothing else changed. The other operations are described under [Operations (from 0.2)](#operations-from-02) and [Operations (from 0.3)](#operations-from-03).

### Fields

The fields in their fixed checking order. A failure is `invalid-field` with the rule named, or `limit-exceeded` with the limit named (see [Limits](#limits)).

| Field | JSON type | Required | Meaning and allowed values | Refused with |
|-------|-----------|----------|----------------------------|--------------|
| `version` | string | yes | The contract version, `major.minor`. `"0.1"`, `"0.2"` and `"0.3"` are the supported versions. | `required`, `wrong-type`, `version-format`; or `unsupported-version` |
| `operation` | string | no, **from 0.2 only**, default `grid` | The operation: `grid`, `resolve` or `reexpress`; **from 0.3** also `locate` or `offset` (the allowed set is the identified version's own, see [Operations (from 0.3)](#operations-from-03)). Checked straight after the version (step 3b). **In a 0.1 request this field does not exist**: it is an unknown field there, even as `"grid"`. | `wrong-type` (not a string, `null` included), `allowed-value`; in a 0.1 request `unknown-field` |
| `tempo.value` | string | yes | Counted notes a minute, as exact decimal text (see [Tempo text](#tempo-text)). | `tempo-text`; `tempo-whole-digits`, `tempo-decimal-digits`; `greater-than-zero` |
| `tempo.note` | string | yes | The counted note: `whole`, `half`, `quarter`, `eighth`, `sixteenth` or `thirty-second`. | `allowed-value` |
| `tempo.dotted` | boolean | no, default `false` | Whether the counted note has one dot: a dotted quarter is worth three eighths. | `wrong-type` |
| `meter.numerator` | integer | yes | Beats in a bar, in notes of the denominator: 1 to 32. | `allowed-range` |
| `meter.denominator` | integer | yes | The note value of a beat: 1, 2, 4, 8, 16 or 32. | `allowed-value` |
| `beatGrouping` | array of integers | yes | The beat spans (beat groups) of every bar, in notes of the denominator: each entry 1 or more, adding up to the numerator. `[1, 1, 1, 1]` is 4/4 as four beats; `[3, 3]` is 6/8 as two dotted-quarter beats; `[2, 2, 3]` is 7/8 grouped 2+2+3. | `positive-whole-number` at `beatGrouping[i]`, then `grouping-sum` (also for an empty list) |
| `sampleRate` | integer | yes | Frames a second (Hz): 1 to 1,000,000. | `positive-whole-number`; `sample-rate` |
| `startBar` | integer | yes | The first bar of the range, counting from 1: 1 to 1,000,000. | `positive-whole-number`; `start-bar` |
| `barCount` | integer | yes | The number of bars: 1 to 10,000. | `positive-whole-number`; `bar-count` |
| `divisions` | array of integers | yes, may be empty | Each division splits every beat span into that many equal parts (1 is the span itself). At most 64 entries, counted as supplied; each 1 to 1,000,000. A repeated division is returned once. | `divisions-per-request`; then at `divisions[i]` `positive-whole-number` or `division` |
| `frameRounding` | string | no, default off | `"nearest"` adds the nearest whole frame to every position and ruler boundary (see [Nearest frame](#nearest-frame)). | `allowed-value` |

Any other field, at any depth, is `invalid-field` with the rule `unknown-field` and its own path (`bogus`, `tempo.bogus`). A missing required field is `required`; a value of the wrong JSON type, `null` included, is `wrong-type`.

How long things are: the counted note, dotted or not, lasts `60 × sampleRate / tempo` frames, and the other note values follow from it (a quarter note is a quarter of a whole note, a dotted quarter three eighths). A beat span lasts its `beatGrouping` entry in notes of the meter's denominator, and a bar is the sum of its spans. At 120 quarter-note BPM and 48 kHz a quarter note is 24,000 frames, so a bar of 4/4 is 96,000 frames; at 120 dotted-quarter BPM a dotted quarter is 24,000 frames, so a bar of 6/8 grouped `[3, 3]` is 48,000 frames ([`fixtures/grid/six-eight-3-3-dotted-quarter.json`](../fixtures/grid/six-eight-3-3-dotted-quarter.json)).

### Tempo text

The tempo is base-10 digits with an optional decimal point followed by digits, read exactly: `133.3` is exactly 1333/10 and is never converted to a floating-point number. Whitespace, signs, exponents, `.5` and `5.` are refused (`tempo-text`). Leading and trailing zeros are accepted within the digit limits (`0120` is 120 and `120.0` is 120), and the digits are counted as written, before any normalizing: `0000000120` has ten whole digits and is refused (`tempo-whole-digits`). A tempo that reads as zero is refused (`greater-than-zero`); the digit limits are checked first, so `0.0000000` is `tempo-decimal-digits`.

### Whole numbers

An integer field is spelled as an optional minus sign and digits. A token written with a decimal point or an exponent (`1.0`, `1e0`, `4.8e4`) is `whole-number`, whatever its value. A correctly spelled integer of any size is read exactly and reaches its limit check: `99999999999999999999999` in `sampleRate` is `limit-exceeded` with the limit `sample-rate`, never a wrapped or rounded value. A value below 1 where 1 or more is required is `positive-whole-number`.

## Operations (from 0.2)

A 0.2 request may name its operation in `operation`: `grid` (the default when the field is left out), `resolve` or `reexpress`. The timeline fields `tempo`, `meter`, `beatGrouping` and `sampleRate` keep their 0.1 meaning, rules, checking order and errors in every operation. `startBar` and `barCount` belong to `grid` only, and `divisions` to `grid` and `resolve`; a field the operation does not define is `invalid-field` with the rule `unknown-field`, and for `resolve` and `reexpress` the message names the operation (`The request has a field the resolve operation does not define: startBar.`).

Every list in a `resolve` or `reexpress` result answers the request's list entry by entry: entry *i* answers entry *i*, in request order, with repeats kept (a grid's `positions`, by contrast, are shared and sorted). A request is all or nothing: it returns a result for every point, or one error that names the first failing item in the [check order](#how-a-request-is-checked), never a partial result.

### The inputs shared by both operations

**A coordinate** names a musical position and is written as results write it:

| Field | JSON type | Allowed | Refused with |
|-------|-----------|---------|--------------|
| `bar` | integer | 1 to 1,010,000 (the largest grid range ends at the start of bar 1,010,000) | `positive-whole-number` below 1; `limit-exceeded`, limit `bar-number`, above |
| `span` | integer | 1 to the number of `beatGrouping` entries | `positive-whole-number` below 1; `allowed-range` above |
| `fraction` | `{"numerator": "…", "denominator": "…"}` | At least 0 and below 1, in any terms (`2/14` reads as `1/7`). Both parts are canonical decimal text. | `decimal-text`, `wrong-type`; `unrepresentable-value` for a part above 2^127 − 1; `positive-whole-number` for a denominator of 0; `allowed-range` for a value of 1 or more |

A coordinate or fraction with another field is `unknown-field` at that field's own path.

**A frame position** (in `reexpress`) is `{"frame": "…", "remainder": {"numerator": "…", "denominator": "…"}}` at the request's `sampleRate`: `frame` is canonical decimal text, and `remainder` is optional (default `0/1`) and below 1 (`allowed-range`). No bar is named, so none is checked: a frame position is accepted whatever bar it falls in.

### `resolve`: coordinates to times

`resolve` takes coordinates and answers where each one falls. The fields, in their checking order:

| Field | JSON type | Required | Meaning and allowed values |
|-------|-----------|----------|----------------------------|
| `version` | string | yes | `"0.2"` |
| `operation` | string | yes (left out, the request is a grid request) | `"resolve"` |
| `tempo`, `meter`, `beatGrouping`, `sampleRate` | as for the grid | yes | Exactly the grid's fields, rules and errors |
| `points` | array of coordinates | yes, may be empty | At most 10,000 entries, counted as supplied before the entries are read (`limit-exceeded`, limit `points-per-request`) |
| `divisions` | array of integers | no, default `[]` | As for the grid: at most 64 entries, each 1 to 1,000,000. They decide each point's `divisions` list and the `unavailableSpans`; they add no points |
| `frameRounding` | string | no | `"nearest"` adds `nearestFrame` to every point |

A coordinate's time is (bar − 1) × B + start + fraction × length frames, where B is the length of a bar and start and length are those of its beat span: the formula the grid uses for its positions. Resolving the coordinate of a grid position, with the same divisions and rounding, gives that position exactly. An example, one seventh of the first beat at 120 quarter-note BPM and 48 kHz, with division 7 and nearest rounding ([`fixtures/resolve/resolve-one-seventh-matches-grid.json`](../fixtures/resolve/resolve-one-seventh-matches-grid.json)):

```json
{"version":"0.2","operation":"resolve","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"points":[{"bar":1,"span":1,"fraction":{"numerator":"1","denominator":"7"}}],"divisions":[7],"frameRounding":"nearest"}
```

```json
{"kind":"resolve-result","version":"0.2","points":[{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"1","denominator":"7"}},"time":{"frame":"3428","remainder":{"numerator":"4","denominator":"7"}},"elapsedSeconds":{"numerator":"1","denominator":"14"},"frames":["3428","3429"],"nearestFrame":"3429","divisions":[7]}],"unavailableSpans":[]}
```

The point is the grid's own position for the same request ([`positions[1]` of the nearest-frame example](#positions)).

### `reexpress`: times at other sample rates

`reexpress` takes points, each a coordinate or a frame position, and answers the same instants as frames at other sample rates.

| Field | JSON type | Required | Meaning and allowed values |
|-------|-----------|----------|----------------------------|
| `version` | string | yes | `"0.2"` |
| `operation` | string | yes (left out, the request is a grid request) | `"reexpress"` |
| `tempo`, `meter`, `beatGrouping`, `sampleRate` | as for the grid | yes | Exactly the grid's fields, rules and errors. `sampleRate` is also the rate of every frame-position point |
| `points` | array of points | yes, may be empty | At most 10,000 entries (`points-per-request`). A point is `{"coordinate": {…}}` or `{"frame": "…", "remainder": {…}}`: exactly one form, otherwise `invalid-field` with the rule `item-form` at `points[i]` (neither or both of `coordinate` and `frame`, or a `remainder` without `frame`) |
| `sampleRates` | array of integers | yes, at least 1 entry | The target rates, answered in this order, a repeated rate answered again. At most 8 entries (`limit-exceeded`, limit `sample-rates-per-request`), each 1 to 1,000,000 (`positive-whole-number`; `limit-exceeded`, limit `sample-rate`). An empty list is `invalid-field`, rule `allowed-range` |
| `frameRounding` | string | no | `"nearest"` adds `nearestFrame` to every entry of every point |

A point's `elapsedSeconds` is its time divided by `sampleRate`, exactly. At each target rate *r* its time is `elapsedSeconds` × *r*, split into `frame` and `remainder` as everywhere else, with `frames` and, on request, `nearestFrame` as for a grid position. No coordinate is returned. At the request's own `sampleRate` a point's time comes back exactly. An example, one seventh of the first beat at 120 quarter-note BPM and 48 kHz, at 44.1, 48 and 96 kHz ([`fixtures/reexpress/reexpress-one-seventh-at-three-rates.json`](../fixtures/reexpress/reexpress-one-seventh-at-three-rates.json)):

```json
{"version":"0.2","operation":"reexpress","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"points":[{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"1","denominator":"7"}}}],"sampleRates":[44100,48000,96000]}
```

```json
{"kind":"reexpress-result","version":"0.2","points":[{"elapsedSeconds":{"numerator":"1","denominator":"14"},"atRates":[{"sampleRate":44100,"time":{"frame":"3150","remainder":{"numerator":"0","denominator":"1"}},"frames":["3150"]},{"sampleRate":48000,"time":{"frame":"3428","remainder":{"numerator":"4","denominator":"7"}},"frames":["3428","3429"]},{"sampleRate":96000,"time":{"frame":"6857","remainder":{"numerator":"1","denominator":"7"}},"frames":["6857","6858"]}]}]}
```

### The coordinate of a time

A time *t* from 0 up to, but not including, the start of bar 1,010,001 has exactly one coordinate: its bar is ⌊*t* ÷ B⌋ + 1; its span is the one whose half-open interval [start, end) in that bar holds *t*; its fraction is (*t* − start) ÷ length. A time on a span or bar boundary belongs to the later span, with fraction `0/1`, as a tick does, and `resolve` maps the coordinate back to *t* exactly. **No 0.2 operation returns the coordinate of a time; from 0.3 `locate` does** (see [`locate`](#locate-times-to-coordinates-with-optional-quantization)). The shared inverse fixtures [`fixtures/inverse/`](../fixtures/inverse/) (three files, 20 coordinate-and-time pairs) pin the correspondence in both directions: in 0.2 each coordinate is resolved through the library, the command line tool and the bridge and must give the pair's `time` and `elapsedSeconds` exactly; in 0.3 each pair's `time` (a frame and remainder) and `elapsedSeconds` (as `seconds`) is located on the library, the command line tool and the bridge and must give the pair's coordinate, and resolving that coordinate gives the time back, the 20 pairs unchanged.

## Operations (from 0.3)

A 0.3 request may name any of five operations in `operation`: `grid` (the default when the field is left out), `resolve`, `reexpress`, `locate` or `offset`. A 0.3 `grid`, `resolve` or `reexpress` request is the 0.2 request with the version `"0.3"`, and its answer is the 0.2 document with `"version":"0.3"` and nothing else changed. `locate` and `offset` exist from 0.3 only. The timeline fields `tempo`, `meter`, `beatGrouping` and `sampleRate` keep their 0.1 meaning, rules, checking order and errors in every operation; `startBar` and `barCount` belong to `grid` only. A field an operation does not define is `invalid-field` with the rule `unknown-field`, and the message names the operation (`The request has a field the locate operation does not define: points.`, [`fixtures/raw/locate-field-from-resolve.json`](../fixtures/raw/locate-field-from-resolve.json)).

Both new operations answer their list entry by entry: entry *i* answers entry *i*, in request order, with repeats kept. A request is all or nothing: it returns a result for every entry, or one error that names the first failing item in the [check order](#how-a-request-is-checked), never a partial result.

### Which version defines which operation

The allowed values of `operation` depend on the version the request names, and the message names that version's own set. Every row is checked byte for byte on the library, the real command line program and the compiled bridge.

| Request | Answer |
|---------|--------|
| 0.1, any `operation` (`grid`, `resolve`, `locate`, `offset`, a number) | `version` `0.1`, `invalid-field`, rule `unknown-field`, field `operation`: "The request has a field this version does not define: operation." ([`operation-in-0-1-request`](../fixtures/raw/operation-in-0-1-request.json), [`operation-locate-in-0-1-request`](../fixtures/raw/operation-locate-in-0-1-request.json)) |
| 0.2, a string other than `grid`, `resolve`, `reexpress` (`locate`, `offset`, `phase`), with or without that operation's own fields | `version` `0.2`, `invalid-field`, rule `allowed-value`, field `operation`: "Operation must be one of grid, resolve or reexpress." It is judged at step 3b, before any unknown field ([`operation-not-in-0-2`](../fixtures/raw/operation-not-in-0-2.json), [`operation-offset-in-0-2-request`](../fixtures/raw/operation-offset-in-0-2-request.json)) |
| 0.2, not a string (`null` included) | `version` `0.2`, `invalid-field`, rule `wrong-type`, field `operation` ([`operation-wrong-type`](../fixtures/raw/operation-wrong-type.json)) |
| 0.3, a string other than the five (`phase`) | `version` `0.3`, `invalid-field`, rule `allowed-value`, field `operation`: "Operation must be one of grid, resolve, reexpress, locate or offset." ([`operation-not-in-0-3`](../fixtures/raw/operation-not-in-0-3.json)) |

The new messages exist only for requests that identify as 0.3, so no identified 0.1 or 0.2 request can reach them. A 0.3 request is new support: the 0.2 build refused every request that named version 0.3 as `unsupported-version`, so it is not a compatibility exception.

### Signed fractions (from 0.3)

A **signed fraction** is `{"numerator": "…", "denominator": "…"}`. The denominator is canonical decimal text of 1 or more, as everywhere. The numerator is canonical decimal text with an optional leading `-`: digits with no leading zeros, and `"0"` for zero. `"-0"`, `"+1"` and `"-01"` are `invalid-field` with the rule `decimal-text`. The terms need not be lowest (`-6/16` reads as `-3/8`). A component above 2^127 − 1 in magnitude is `unrepresentable-value` at its own path, as for the other 0.2 request components. Results use the same spelling, reduced, for the residual of a quantized time (`"-400"`, `"0"`, `"399"`), and never write `-0`.

### Times and durations

**A time** (in `locate`) is exactly one of:

| Form | Fields | Meaning |
|------|--------|---------|
| frame | `frame` (canonical decimal text, 0 or more) and optional `remainder` (a fraction, default `0/1`, at least 0 and below 1) | `frame + remainder` frames from the origin, at the request's `sampleRate` |
| seconds | `seconds` (a fraction, at least 0, in any terms) | `seconds × sampleRate` frames, exactly |

Neither form, both forms, or a `remainder` without `frame` is `invalid-field` with the rule `item-form` at `times[i]`. There is no signed time: a time before the origin cannot be written, and a sign is `decimal-text` (`"-1"` in `frame` is `times[0].frame`, [`locate-negative-frame`](../fixtures/raw/locate-negative-frame.json)). A `remainder` of 1 or more is `allowed-range` at `times[i].remainder`; a zero denominator is `positive-whole-number`.

**A coordinate** (in `offset`, field `from`) is the 0.2 coordinate, unchanged: `bar` 1 to 1,010,000, `span` 1 to the number of `beatGrouping` entries, `fraction` at least 0 and below 1, in any terms.

**A duration** (in `offset`, field `by`) is `{"amount": <signed fraction>, "unit": "<unit>"}`; both fields are required.

| `unit` | One unit is | In frames |
|--------|-------------|-----------|
| `frames` | one sample frame | 1 |
| `seconds` | one second | the sample rate |
| `whole-notes` | one whole note | W |
| `bars` | one bar | B |
| `spans` | one beat span, whatever its length | not constant: see [`offset`](#offset-a-coordinate-moved-by-a-duration) |

The unit is spelled **`whole-notes`**, with a hyphen and a plural; another string, `beats` for example, is `invalid-field` with the rule `allowed-value` at `items[i].by.unit` ([`offset-unit-not-allowed`](../fixtures/raw/offset-unit-not-allowed.json)); a value that is not a string is `wrong-type`. There is no unit named `beats`, because in 7/8 grouped 2+2+3 a beat would be either a span or an eighth note. W and B are the lengths of 0.1: with the counted note's value *v* (whole 1, half 1/2, quarter 1/4, eighth 1/8, sixteenth 1/16, thirty-second 1/32, times 3/2 when dotted) and the tempo *T*, **W = 60 × sampleRate ÷ (*T* × *v*) frames**; a span lasts W × its `beatGrouping` entry ÷ the meter's denominator, and **B = W × numerator ÷ denominator**. At 120 quarter-note BPM, 4/4 and 48 kHz, W = B = 96,000 frames and a span is 24,000; a dotted eighth is 3/16 of a whole note, 18,000 frames.

### `locate`: times to coordinates, with optional quantization

| Field | JSON type | Required | Meaning and allowed values | Refused with |
|-------|-----------|----------|----------------------------|--------------|
| `version` | string | yes | `"0.3"` | as in 0.2 |
| `operation` | string | yes | `"locate"` | step 3b |
| `tempo`, `meter`, `beatGrouping`, `sampleRate` | as for the grid | yes | Exactly the grid's fields, rules and errors | as for the grid |
| `times` | array of times | yes, may be empty | At most 10,000 entries, counted as supplied before the entries are read; each entry is a [time](#times-and-durations) | `limit-exceeded`, limit `points-per-request`, field `times`; each entry as above |
| `divisions` | array of integers | no, default `[]` | As for the grid. When not empty, every time is also quantized to the nearest tick of these divisions | as for the grid |
| `frameRounding` | string | no | `"nearest"` adds `nearestFrame` to every position in the result | `allowed-value` |

`startBar`, `barCount`, `points`, `items`, `sampleRates` and any other field are `unknown-field`.

A time, its coordinate and a quantization, [`fixtures/locate/quantize-tie-across-a-beat.json`](../fixtures/locate/quantize-tie-across-a-beat.json): at 120 quarter-note BPM and 48 kHz, frame 20,000 is 4,000 frames from the 2/3 tick at frame 16,000 and 4,000 frames from the next beat at frame 24,000 (the division is 3):

```json
{"version":"0.3","operation":"locate","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"times":[{"frame":"20000"}],"divisions":[3]}
```

```json
{"kind":"locate-result","version":"0.3","located":[{"point":{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"5","denominator":"6"}},"time":{"frame":"20000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"5","denominator":"12"},"frames":["20000"],"divisions":[]},"nearestTick":{"coordinate":{"bar":1,"span":2,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"24000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"1","denominator":"2"},"frames":["24000"],"divisions":[3]},"residual":{"numerator":"-4000","denominator":"1"}}],"unavailableSpans":[]}
```

The point is bar 1, span 1, 5/6 (the point's `divisions` is `[]`: the time is not itself a tick). A tie goes to the later tick, the start of span 2, and the residual is negative.

Without `divisions`, a time is only located. [`fixtures/locate/locate-last-representable-bar.json`](../fixtures/locate/locate-last-representable-bar.json): at 128 quarter-note BPM, 7/8 grouped 2+2+3 and 44.1 kHz, the last whole frame before bar 1,010,001 is in bar 1,010,000:

```json
{"version":"0.3","operation":"locate","tempo":{"value":"128","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3],"sampleRate":44100,"times":[{"frame":"73075078124"}]}
```

```json
{"kind":"locate-result","version":"0.3","located":[{"point":{"coordinate":{"bar":1010000,"span":3,"fraction":{"numerator":"496109","denominator":"496125"}},"time":{"frame":"73075078124","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"18268769531","denominator":"11025"},"frames":["73075078124"],"divisions":[]}}],"unavailableSpans":[]}
```

The coordinate rule is [the coordinate of a time](#the-coordinate-of-a-time). A located bar above 1,010,000 is `limit-exceeded`, limit `bar-number`, field `times[i]` ([`locate-bar-beyond-the-limit`](../fixtures/raw/locate-bar-beyond-the-limit.json): the first frame of bar 1,010,001).

#### Quantization: the `divisions` of `locate`

**The ticks.** The candidates are the ticks of the requested divisions, exactly the positions a grid request with the same divisions would return, taken over every bar from 1 up. In each span where at least one requested division is available (its step is one frame or more), each available division *d* contributes the points *j*/*d* of the span for *j* = 0 to *d* − 1, so a span's start is a tick when any requested division is available in that span. A span where no requested division is available has no tick. There is no tick before the origin.

**The nearest tick** is the tick with the smallest exact distance to the time, in any span and any bar, across span lines and bar lines, skipping spans that have no tick.

- **A tie goes to the later tick**, the rule `nearestFrame` already uses for an exact half.
- If the time is itself a tick, that tick is chosen and the residual is 0.
- If no tick exists before the time (it lies before the first tick, for instance in a span with no tick at the start of the timeline), the nearest tick is the first one after it.

**The residual** is the time minus the tick's time, **in frames**, exact: positive when the time is after the tick, negative when it is before it. A tie therefore always has a negative residual, half the gap. To get seconds, divide by the sample rate; the result does not carry it. The reduced denominator of the residual divides the least common multiple of the denominators of the time and of the tick's time; it need not equal it.

**What is returned.** Each `located[i]` carries `nearestTick` and `residual` together or not at all: they are present exactly when `divisions` is not empty and at least one requested division is available in some span. With `"divisions":[]` they are absent for every entry; when no requested division is available anywhere they are absent for every entry too, and `unavailableSpans` says why ([`quantize-no-division-available`](../fixtures/locate/quantize-no-division-available.json), division 24,001 at 48 kHz).

**The last bar.** The tick chosen is the true nearest tick, whatever bar it is in. If it is in a bar above 1,010,000 the item is `limit-exceeded`, limit `bar-number`, field `times[i]`: the contract never returns a tick other than the nearest, and never names a bar it cannot carry ([`quantize-tick-beyond-the-bar-limit`](../fixtures/raw/quantize-tick-beyond-the-bar-limit.json): one frame before the end of bar 1,010,000, whose nearest tick is the start of bar 1,010,001).

**Cost.** Per time, the work depends on the number of divisions and spans, never on a division's value: a pattern of up to 1,000,000 ticks is never built. The `positions` limit does not apply to `locate`.

A time inside a span that has no available division is snapped across it, even into the previous bar ([`fixtures/locate/quantize-skips-spans-with-no-available-division.json`](../fixtures/locate/quantize-skips-spans-with-no-available-division.json): 120 quarter-note BPM, 7/8 grouped 2+2+3, 48 kHz, division 30,000, which is available only in the 36,000-frame span 3):

```json
{"version":"0.3","operation":"locate","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3],"sampleRate":48000,"times":[{"frame":"24000"},{"frame":"96000"}],"divisions":[30000]}
```

```json
{"kind":"locate-result","version":"0.3","located":[{"point":{"coordinate":{"bar":1,"span":2,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"24000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"1","denominator":"2"},"frames":["24000"],"divisions":[]},"nearestTick":{"coordinate":{"bar":1,"span":3,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"48000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"1","denominator":"1"},"frames":["48000"],"divisions":[30000]},"residual":{"numerator":"-24000","denominator":"1"}},{"point":{"coordinate":{"bar":2,"span":1,"fraction":{"numerator":"1","denominator":"2"}},"time":{"frame":"96000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"2","denominator":"1"},"frames":["96000"],"divisions":[]},"nearestTick":{"coordinate":{"bar":1,"span":3,"fraction":{"numerator":"29999","denominator":"30000"}},"time":{"frame":"83998","remainder":{"numerator":"4","denominator":"5"}},"elapsedSeconds":{"numerator":"69999","denominator":"40000"},"frames":["83998","83999"],"divisions":[30000]},"residual":{"numerator":"60006","denominator":"5"}}],"unavailableSpans":[{"division":30000,"span":1,"reason":"step-shorter-than-one-frame","framesPerStep":{"numerator":"4","denominator":"5"}},{"division":30000,"span":2,"reason":"step-shorter-than-one-frame","framesPerStep":{"numerator":"4","denominator":"5"}}]}
```

Frame 24,000 is in span 2, which has no tick, and nothing earlier exists: the nearest tick is the start of span 3, 24,000 frames later (residual −24,000). Frame 96,000 is bar 2, span 1, 1/2: the earlier tick in bar 1 is 60,006/5 frames behind it and the later one is farther, so the earlier tick wins and the residual is positive.

### `offset`: a coordinate moved by a duration

| Field | JSON type | Required | Meaning and allowed values | Refused with |
|-------|-----------|----------|----------------------------|--------------|
| `version`, `operation` | | yes | `"0.3"`, `"offset"` | |
| `tempo`, `meter`, `beatGrouping`, `sampleRate` | as for the grid | yes | Exactly the grid's fields, rules and errors | as for the grid |
| `items` | array | yes, may be empty | At most 10,000 entries, counted as supplied. Each is `{"from": <coordinate>, "by": <duration>}`; `by` is required | `points-per-request`, field `items`; `required` at `items[i].by`; each part as in [Times and durations](#times-and-durations) |
| `divisions` | array of integers | no, default `[]` | As for the grid. They decide each target's `divisions` and the `unavailableSpans`; they add no points | as for the grid |
| `frameRounding` | string | no | `"nearest"` adds `nearestFrame` to every target | `allowed-value` |

`times`, `points`, `startBar`, `barCount`, `sampleRates` and any other field are `unknown-field`. Inside an item, only `from` and `by` exist; inside `by`, only `amount` and `unit`; any other field is `unknown-field` at its own path (`items[0].by.x`).

**Meaning.**

- For `frames`, `seconds`, `whole-notes` and `bars`: the target time is the time of `from` (as `resolve` computes it) plus `amount` × the unit's length in frames. The target coordinate is the coordinate of that time.
- For `spans`: the span count of a coordinate is *c* = (bar − 1) × *n* + (span − 1) + fraction, for *n* spans in a bar. The target count is *c* + `amount`, and the target coordinate is bar = ⌊*c* ÷ *n*⌋ + 1, span = ⌊*c*⌋ mod *n* + 1, fraction = *c* − ⌊*c*⌋. **A span is one unit whatever its length**: in 7/8 grouped 2+2+3 one span is 24,000, 24,000 or 36,000 frames at 48 kHz, and half a span is half of the span the count lands in. The fraction of `from` is kept ([`offset-spans-in-7-8`](../fixtures/offset/offset-spans-in-7-8.json): from bar 1, span 3, 1/2, one span later is bar 2, span 1, 1/2, which is 30,000 frames away: half of a 36,000-frame span and half of a 24,000-frame span).
- An exact landing on a span boundary is the later span with fraction `0/1`, and on a bar line the later bar.

A dotted eighth over a beat, [`fixtures/offset/offset-dotted-eighth-over-a-beat.json`](../fixtures/offset/offset-dotted-eighth-over-a-beat.json): from bar 1, span 1, 3/4, by 3/16 of a whole note (18,000 frames at 120 quarter-note BPM and 48 kHz, where the point is at frame 18,000) lands in span 2, halfway in, at frame 36,000:

```json
{"version":"0.3","operation":"offset","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"items":[{"from":{"bar":1,"span":1,"fraction":{"numerator":"3","denominator":"4"}},"by":{"amount":{"numerator":"3","denominator":"16"},"unit":"whole-notes"}}]}
```

```json
{"kind":"offset-result","version":"0.3","points":[{"coordinate":{"bar":1,"span":2,"fraction":{"numerator":"1","denominator":"2"}},"time":{"frame":"36000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"3","denominator":"4"},"frames":["36000"],"divisions":[]}],"unavailableSpans":[]}
```

**Errors of an item** (derived values, step 7, item by item in this order): a target before the start of bar 1, beat 1 is `invalid-field` with the rule **`before-origin`** at `items[i].by` (there is no clamping, [`offset-before-origin`](../fixtures/raw/offset-before-origin.json)); a target bar above 1,010,000 is `limit-exceeded`, limit `bar-number`, at `items[i].by` ([`offset-bar-beyond-the-limit`](../fixtures/raw/offset-bar-beyond-the-limit.json)); a target output above 2^127 − 1 after reduction is `unrepresentable-value` at `items[i]` ([`offset-target-beyond-bound`](../fixtures/raw/offset-target-beyond-bound.json)). A target at exactly the origin is valid ([`offset-to-and-from-the-origin`](../fixtures/offset/offset-to-and-from-the-origin.json)).

### Exactness in `locate` and `offset`

- **The bound applies to required reduced outputs only.** A request component above 2^127 − 1 is refused as written, at its own path. Every intermediate (a sum, a product, a quotient before reduction) may be wider than the bound and never refuses. Only a required output, after reduction, whose numerator or denominator is above 2^127 − 1 is `unrepresentable-value`, at the item (`times[i]`, `items[i]`). The required outputs are, for `locate`, the point (coordinate fraction, time frame and remainder, elapsed seconds, frames) and, with divisions, the nearest tick's position and the residual; for `offset`, the target position.
- **The source of an offset is not an output.** A `from` coordinate is a request component: it must be valid (its written components at most 2^127 − 1) but need not be a coordinate `resolve` could answer. [`offset-source-beyond-bound-target-fits`](../fixtures/offset/offset-source-beyond-bound-target-fits.json) starts from the coordinate of the 0.2 case [`resolve-output-beyond-bound`](../fixtures/raw/resolve-output-beyond-bound.json), whose seconds `resolve` cannot represent, with two items that reach the same target, a span-based one (−1/(2^127 − 1) spans) and a frame-based one (−60,000,000,000,000/(2^127 − 1) frames; one span of that timeline is 60,000,000,000,000 frames), and both give the target bar 1,000,000, span 1, fraction 0, at frame 239,999,760,000,000,000,000.
- **The converse holds too.** A target or a located time whose reduced output does not fit is refused: [`offset-target-beyond-bound`](../fixtures/raw/offset-target-beyond-bound.json) and [`locate-output-beyond-bound`](../fixtures/raw/locate-output-beyond-bound.json) (the input and the time fit, but the coordinate's fraction has a denominator beyond the bound). [`locate-wide-intermediate-fits`](../fixtures/locate/locate-wide-intermediate-fits.json) is the opposite case: a time whose single-fraction form is wider than 2^127 − 1, located because every reduced output fits.
- **Rounding.** None, except the existing `nearestFrame` (⌊*x* + 1/2⌋, an exact half going to the later frame) and the choice of a tick (exact distance, the later tick on a tie). A musical position is never rounded to a frame in any result.
- **No floating point** anywhere: times, `seconds` inputs and durations are exact rationals.

Properties the tests assert, **only for requests that are valid and whose required reduced outputs fit the documented limits** (where an output does not fit the operation refuses, and no property is claimed): locating the time of a resolved coordinate gives the coordinate back, and resolving a located time gives the time back; `time` of `nearestTick` plus `residual` equals the time given; an offset of 0 returns the coordinate of `from`; offsets in one unit compose when the first target is a valid output; the units agree (one bar in `bars` is B frames, *n* spans from a coordinate is one bar later, one whole note is W frames, one second is the sample rate in frames).

## How a request is checked

A request is checked in one fixed order, and the first problem ends it with exactly one error, so the same bad request always gets the same error. No partial result is ever returned.

1. **Size.** More than 1,048,576 bytes of UTF-8 is `limit-exceeded`, limit `request-bytes`. Exactly 1,048,576 bytes is accepted.
2. **Document**, in this order: no bytes is `empty-input`; bytes that are not UTF-8 are `not-utf-8`; text that is not one valid JSON document (anything after the document included) is `not-json`; valid JSON nested more than 64 levels deep is `limit-exceeded`, limit `json-nesting-depth`; an object that repeats a key, at any depth, is `duplicate-key`; a root value that is not an object is `not-an-object`. These are all `malformed-request`, except the depth limit. One narrow case: a string holding an unpaired `\u` surrogate escape, such as `"\ud800"`, cannot be text and is `not-json`.
3. **Version:** `required`, `wrong-type`, `version-format`, then `unsupported-version` (see [Version negotiation](#version-negotiation)).
   - **3b. Operation (from 0.2).** In a 0.2 or 0.3 request `operation` is optional and defaults to `grid`. A value that is not a string, `null` included, is `invalid-field` (field `operation`, rule `wrong-type`); a string outside the identified version's own set is `invalid-field` (rule `allowed-value`): `grid`, `resolve` and `reexpress` in 0.2, those three plus `locate` and `offset` in 0.3, and the message names that set ([Which version defines which operation](#which-version-defines-which-operation)). In a 0.1 request this step does not run, and `operation` is an unknown field at step 4, even as `"grid"`, so every answer to a 0.1 request stays what it was.
4. **Unknown fields:** the root first, in document order, then `tempo`, then `meter`. From 0.2 the fields that are defined depend on the operation (see [Operations](#operations-from-02)), and then come the entries of `points` that are objects, in order, each followed by its nested objects (`fraction`; or `coordinate`, its `fraction`, then `remainder`). **From 0.3**, for `locate`, the entries of `times` that are objects, each followed by its `remainder` or `seconds`; for `offset`, the entries of `items`, each followed by `from`, its `fraction`, then `by` and its `amount`.
5. **Shape of each field**, in the fixed order of the [field table](#fields): `required`, `wrong-type`, and for integer fields `whole-number`. From 0.2 the order continues after `sampleRate` with the operation's own fields: for `resolve`, `points` and each entry (`bar`, `span`, `fraction.numerator`, `fraction.denominator`), then `divisions` and each entry, then `frameRounding`; for `reexpress`, `points` and each entry, then `sampleRates` and each entry, then `frameRounding`. A `reexpress` entry must first have exactly one form (`item-form`); then come the parts of its form in order (`coordinate.bar`, `coordinate.span`, `coordinate.fraction.numerator`, `coordinate.fraction.denominator`; or `frame`, `remainder.numerator`, `remainder.denominator`). An exact integer string that is not canonical decimal text is `decimal-text`. **From 0.3**: for `locate`, `times` and each entry (`item-form` first, then `frame`, `remainder.numerator`, `remainder.denominator`, or `seconds.numerator`, `seconds.denominator`), then `divisions`, then `frameRounding`; for `offset`, `items` and each entry (`from.bar`, `from.span`, `from.fraction.numerator`, `from.fraction.denominator`, then `by`, `by.amount.numerator`, `by.amount.denominator`, `by.unit`), then `divisions`, then `frameRounding`. A signed numerator that is not canonical signed decimal text (`"-0"`, `"+1"`, `"-01"`) is `decimal-text`.
6. **Field values**, in the same order, with the rules and limits of the field table. Within a field: the tempo text, then its whole digits, its decimal digits, then zero; every beat grouping entry, then the sum; the number of divisions, then each entry. From 0.2, for `points`: more than 10,000 entries is `limit-exceeded` (`points-per-request`), checked before any entry; then each entry in order, and within it its parts in order (bar, span, then the fraction's numerator, denominator, then its range). For `sampleRates`: an empty list is `allowed-range`, more than 8 entries `limit-exceeded` (`sample-rates-per-request`), checked before the entries; then each entry in order. **From 0.3**, `times` and `items` are counted against 10,000 first, as `points` is, then each entry in order: a remainder or a `from` fraction below 1, a denominator of 1 or more, an exact component above 2^127 − 1, the unit's value.
7. **Derived values and result size.** An exact result above 2^127 − 1 is `unrepresentable-value`; a request that would produce more than 200,000 positions is `limit-exceeded`, limit `positions`, decided before any position is built. From 0.2, in `resolve` and `reexpress`, the points are answered one by one in request order: a point whose reduced output needs a component above 2^127 − 1 is `unrepresentable-value` with `field` naming the point (`points[1]`). The `positions` limit does not apply to them. **From 0.3**, in `locate` and `offset`, each item in request order: a located bar against `bar-number` (`times[i]`); the nearest tick's bar (`times[i]`); for `offset` a target before the origin (`before-origin`, `items[i].by`) or above bar 1,010,000 (`bar-number`, `items[i].by`); then a reduced output above 2^127 − 1 (`unrepresentable-value`, `times[i]` or `items[i]`).

**All or nothing.** Each step runs over every point before the next step starts, because the shared decoder (steps 1 to 5) answers before the engine (steps 6 and 7). A shape fault in `points[2]` (for example a fraction written `"01"`) is therefore reported before a value fault in `points[1]` (for example a span out of range); within one step the lowest index is reported ([`resolve-shape-before-value`](../fixtures/raw/resolve-shape-before-value.json) and [`resolve-first-failing-point`](../fixtures/raw/resolve-first-failing-point.json)). The same holds for `times` and `items` from 0.3. A request component above 2^127 − 1 is refused at its own field path as written, even when its fraction would reduce to a value that fits.

Steps 1 to 5 are the shared decoder, which the command line tool, the bridge and the library's encoded paths all use. A typed Rust request has no encoded form: its version is checked first (`version-format`, `unsupported-version`) and then it runs from step 6. The typed and the JSON paths therefore share the semantic validation: the version, each field's value in the fixed order (step 6), and the derived values and the result size (step 7). The decoder's other checks are input checks that a typed request cannot fail: the size, an empty input, UTF-8, JSON syntax and nesting, repeated keys, the root object, unknown and missing fields, JSON types, and integer spelling (steps 1, 2, 4 and 5, and `required` and `wrong-type` for the version).

## Version negotiation

A request names one exact version; there is no "latest". This build supports `"0.1"`, `"0.2"` and `"0.3"`.

- A missing version is `invalid-field` (`required`), and one that is not a string is `wrong-type`.
- A string that is not `major.minor` (`"99"`, `"v1"`) is `invalid-field` with the rule `version-format` and `requestedVersion`:

  ```json
  {"kind":"error","version":"0.1","requestedVersion":"99","code":"invalid-field","field":"version","rule":"version-format","message":"The version must be written as major.minor, such as 0.1."}
  ```

- A well-formed version that is not supported (`"99.0"`) is `unsupported-version`, which lists the supported versions ([`fixtures/raw/version-99-0.json`](../fixtures/raw/version-99-0.json)):

  ```json
  {"kind":"error","version":"0.1","requestedVersion":"99.0","code":"unsupported-version","message":"Contract version 99.0 is not supported. Supported versions: 0.1, 0.2, 0.3.","supportedVersions":["0.1","0.2","0.3"]}
  ```

  **Every** well-formed version this build does not support gets the same list, a message that ends "Supported versions: 0.1, 0.2, 0.3.", the envelope `version` `"0.1"` (found before a version is identified) and `requestedVersion` set to what the request named: `"99.0"`, `"0.4"` and `"0.9"` alike ([`fixtures/raw/unsupported-version-0-9.json`](../fixtures/raw/unsupported-version-0-9.json)). `"0.9"` is the version of the pinning fixture because it stays unsupported when a later version ships; what changes with every release that adds a version is the `supportedVersions` list and the message sentence of these errors. **Planned, not released: a version 0.4 has no release date (TBD).** When it ships, `"0.4"` stops being unsupported, and `"0.9"` and `"99.0"` are still refused with a list that names it.

A result carries the version of the request it answers. **The version of an error** follows one rule (it replaces the recorded difference X3):

- An error found **after** the decoder has identified the request's version (present, a string, written `major.minor` and supported) carries that version, `"0.1"`, `"0.2"` or `"0.3"`. That includes every error of a 0.2 or 0.3 request from step 3b on (an unknown `operation`, an unknown field, a bad shape, a limit, a value, a derived value), for the grid too ([`grid-0-2-error-carries-0-2`](../fixtures/raw/grid-0-2-error-carries-0-2.json), [`grid-0-3-error-carries-0-3`](../fixtures/raw/grid-0-3-error-carries-0-3.json)).
- An error found **before** that carries `"0.1"`: the size, the document (`empty-input`, `not-utf-8`, `not-json`, `json-nesting-depth`, `duplicate-key`, `not-an-object`) and the version's own faults (`required`, `wrong-type`, `version-format`, `unsupported-version`). So does every error built outside a decoded request: a command line argument, a read or write failure, a caught panic, the WebAssembly start failure and the encoder's fallback text. Each of them uses only 0.1 vocabulary. A release that stops supporting 0.1 must restate this rule.

How versions change, by the contract's rules:

- An additive change, such as a new optional field, raises the minor number. Request fields stay strict: a request may use a new field only under the version that defines it (`operation`, `points` and `sampleRates` exist from 0.2; `times`, `items` and the operations `locate` and `offset` from 0.3).
- Result and error documents are open: a later minor version may add fields, and a caller ignores fields it does not know.
- A new `rule` name under an existing `code` is an additive vocabulary entry and leaves the version unchanged. A caller that meets a rule it does not know under a code it knows treats it as that code.
- Until the project owner declares 1.0, a new version may break compatibility. From 1.0, a breaking change needs a new major version.

## The result

A result is a JSON object with `kind` `"grid-result"`, `version`, `range`, `bars`, `positions` and `unavailableSpans`. The complete result for one bar of 4/4 at 120 quarter-note BPM and 48 kHz with no divisions ([`fixtures/grid/one-bar-no-divisions.json`](../fixtures/grid/one-bar-no-divisions.json)), spread over lines here for reading:

```json
{
  "kind": "grid-result",
  "version": "0.1",
  "range": {"startBar": 1, "barCount": 1, "firstFrame": "0", "endFrameExclusive": "96000", "frameCount": "96000"},
  "bars": [
    {"bar": 1,
     "start": {"frame": "0", "remainder": {"numerator": "0", "denominator": "1"}},
     "end": {"frame": "96000", "remainder": {"numerator": "0", "denominator": "1"}},
     "beatSpans": [
       {"span": 1, "start": {"frame": "0", "remainder": {"numerator": "0", "denominator": "1"}}, "end": {"frame": "24000", "remainder": {"numerator": "0", "denominator": "1"}}},
       {"span": 2, "start": {"frame": "24000", "remainder": {"numerator": "0", "denominator": "1"}}, "end": {"frame": "48000", "remainder": {"numerator": "0", "denominator": "1"}}},
       {"span": 3, "start": {"frame": "48000", "remainder": {"numerator": "0", "denominator": "1"}}, "end": {"frame": "72000", "remainder": {"numerator": "0", "denominator": "1"}}},
       {"span": 4, "start": {"frame": "72000", "remainder": {"numerator": "0", "denominator": "1"}}, "end": {"frame": "96000", "remainder": {"numerator": "0", "denominator": "1"}}}
     ]}
  ],
  "positions": [],
  "unavailableSpans": []
}
```

### Range

The range is half-open, `[firstFrame, endFrameExclusive)`: `firstFrame` is the first whole frame at or after the start of `startBar` (the ceiling) and `endFrameExclusive` the first whole frame at or after the end of the last bar; `frameCount` is their difference. Every frame from `firstFrame` up to, but not including, `endFrameExclusive` is in the range, so adjacent ranges meet with no gap and no overlap. At 128 quarter-note BPM, 4/4 and 44.1 kHz a bar is 82,687.5 frames: bar 1 alone is `"firstFrame": "0"`, `"endFrameExclusive": "82688"` (frames 0 to 82,687), and bar 2 alone is `"firstFrame": "82688"`, `"endFrameExclusive": "165375"` (82,687 frames) ([`fixtures/grid/adjacent-128-bpm-bar-1.json`](../fixtures/grid/adjacent-128-bpm-bar-1.json), [`fixtures/grid/adjacent-128-bpm-bar-2.json`](../fixtures/grid/adjacent-128-bpm-bar-2.json)). This rule is separate from rounding a single position.

### Ruler

`bars` holds every bar of the range, always, even when `divisions` is empty: its number, its `start` and `end`, and its `beatSpans`, one per `beatGrouping` entry in order, each with its `span` number (from 1), `start` and `end`. A boundary point is a frame position, plus `nearestFrame` when it was requested. The end of a span is the start of the next, and the end of a bar is the start of the next bar. A bar boundary can fall between frames: at 128 BPM, 44.1 kHz, bar 2 starts at frame 82,687 plus 1/2.

### Positions

`positions` holds every distinct tick once, in ascending exact musical order (bar, then span, then fraction). Each has:

- `coordinate`: the `bar`, the `span` within the bar (from 1), and the `fraction` of that span (at least 0, below 1, in lowest terms);
- `time`: the frame position;
- `elapsedSeconds`: the exact time from the origin, `(frame + remainder) / sampleRate`;
- `frames`: one frame when the position lies on a frame (remainder `0/1`), otherwise the frame before and the frame after. A position between frames is never replaced by a rounded frame;
- `nearestFrame`: only when requested;
- `divisions`: every requested division that reaches the position, ascending.

A division's ticks split each beat span into equal parts, counting the span's start and not its end, which belongs to the next span. Ticks of several divisions at the same exact point are one position: the half-beat at frame 12,000 is reached by divisions 2, 4 and 6 in [`fixtures/grid/two-bar-divisions-2-6.json`](../fixtures/grid/two-bar-divisions-2-6.json). A span's start is a position only when at least one requested division is available in that span, and then every available requested division reaches it. `divisions: []` is valid and gives empty `positions` and `unavailableSpans`. There are at most 200,000 positions, counted after deduplication with span starts included.

The first three positions of the one-bar request above: the shared tick at frame 0, then the first 1/6 tick at frame 4,000 and the first 1/5 tick at frame 4,800, 800 frames apart:

```json
[
  {"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"0","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"0","denominator":"1"},"frames":["0"],"divisions":[5,6]},
  {"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"1","denominator":"6"}},"time":{"frame":"4000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"1","denominator":"12"},"frames":["4000"],"divisions":[6]},
  {"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"1","denominator":"5"}},"time":{"frame":"4800","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"1","denominator":"10"},"frames":["4800"],"divisions":[5]}
]
```

A position between two frames, with `"frameRounding": "nearest"` ([`fixtures/grid/one-seventh-of-a-beat-and-nearest.json`](../fixtures/grid/one-seventh-of-a-beat-and-nearest.json)): one seventh of a beat at 120 quarter-note BPM and 48 kHz is 24,000/7 frames, frame 3,428 plus 4/7:

```json
{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"1","denominator":"7"}},"time":{"frame":"3428","remainder":{"numerator":"4","denominator":"7"}},"elapsedSeconds":{"numerator":"1","denominator":"14"},"frames":["3428","3429"],"nearestFrame":"3429","divisions":[7]}
```

### Nearest frame

Only when the request has `"frameRounding": "nearest"`, every position and every bar and beat-span boundary of the ruler carries `nearestFrame`: the nearest whole frame, an exact half going to the later frame. It changes nothing else: the range, `time`, `frames` and `divisions` are the same with or without it. Without the option the field is absent everywhere.

Nearest is not "the first frame at or after". At 128 quarter-note BPM, 4/4 and 44.1 kHz the first 1/5 tick is frame 4,134 plus 3/8: its `frames` are `["4134","4135"]` and its `nearestFrame` is `"4134"`, while bar 2's start, frame 82,687 plus exactly 1/2, has the `nearestFrame` `"82688"` ([`fixtures/grid/adjacent-128-bpm-bar-1-nearest.json`](../fixtures/grid/adjacent-128-bpm-bar-1-nearest.json), [`fixtures/grid/adjacent-128-bpm-bar-2-nearest.json`](../fixtures/grid/adjacent-128-bpm-bar-2-nearest.json)).

### Unavailable spans

A division whose step inside a beat span is shorter than one frame is never dropped silently: it is reported in `unavailableSpans` and adds no positions in that span. A beat span has the same length in every bar, so one entry per division and span number applies to that span in every bar of the range. Entries are listed by division, then by span; there are at most 2,048 of them (64 divisions by 32 spans). `reason` is always `step-shorter-than-one-frame`, and `framesPerStep` is the exact length of one step. A step of exactly one frame or more is available.

At 120 quarter-note BPM, 4/4 and 48 kHz, division 24,001 has a step of 24,000/24,001 frames in each one-beat span, which is unavailable, while division 24,000 has a step of exactly one frame and is available. The first entry for division 24,001:

```json
{"division":24001,"span":1,"reason":"step-shorter-than-one-frame","framesPerStep":{"numerator":"24000","denominator":"24001"}}
```

That result is about 25 MB, so it is not a recorded fixture; `scripts/check.sh` checks it at run time against an independent reference model, from the request [`fixtures/matrix/divisions-24000-24001.json`](../fixtures/matrix/divisions-24000-24001.json).

## The results of `resolve` and `reexpress` (from 0.2)

The `kind` of a result names its operation: `grid-result`, `resolve-result` or `reexpress-result`. A 0.2 grid result is the 0.1 document with `"version":"0.2"`, byte for byte otherwise. Every result carries the version of the request it answers.

**`resolve-result`:** `kind`, `version`, `points` and `unavailableSpans`.

- `points[i]` answers the request's `points[i]`, in request order with repeats kept, and has the shape and the meaning of a grid [position](#positions): `coordinate` (the request's, reduced), `time`, `elapsedSeconds` (exact, `(frame + remainder) / sampleRate`), `frames`, `nearestFrame` (only with `"frameRounding":"nearest"`) and `divisions`. `divisions` is always present: it lists, ascending, each requested division that is available in that span and reaches the point (the fraction times the division is a whole number), and it is `[]` when the request names none.
- `unavailableSpans` is exactly the list a grid request with the same timeline and divisions returns ([Unavailable spans](#unavailable-spans)). A division that is unavailable in a span is never a member of a point of that span ([`resolve-unavailable-division`](../fixtures/resolve/resolve-unavailable-division.json)).
- `points: []` is valid and gives `{"kind":"resolve-result","version":"0.2","points":[],"unavailableSpans":[]}` ([`resolve-no-points`](../fixtures/resolve/resolve-no-points.json)).
- A fraction sent as `2/14` is returned as `1/7`, and `0/5` as `0/1` ([`resolve-unreduced-input`](../fixtures/resolve/resolve-unreduced-input.json)).

**`reexpress-result`:** `kind`, `version` and `points`. `points[i]` answers the request's `points[i]` and holds `elapsedSeconds` (the point's time divided by the request's `sampleRate`, exact) and `atRates`. `atRates[j]` answers the request's `sampleRates[j]`, in order with repeats kept, and holds `sampleRate`, `time` (a frame position: `elapsedSeconds` times the rate), `frames` (one frame, or the frame before and after) and, only with `"frameRounding":"nearest"`, `nearestFrame`. A point at its own `sampleRate` comes back exactly ([`reexpress-bar-line-at-its-own-rate`](../fixtures/reexpress/reexpress-bar-line-at-its-own-rate.json)); a frame position needs no bar ([`reexpress-frame-input`](../fixtures/reexpress/reexpress-frame-input.json)).

**Exact results.** Results stay exact. The engine builds each output without forcing the whole time into one bounded fraction, so a wide intermediate never refuses a point whose reduced outputs fit: in [`resolve-wide-intermediate-fits`](../fixtures/resolve/resolve-wide-intermediate-fits.json) (0.000001 quarter-note BPM, 1,000,000 Hz, the fraction 1/(10^19 + 51) of the first beat of bar 1,000,000) the time as one fraction has a 40-digit numerator, beyond 2^127 − 1, yet every reduced output fits: the point is at frame 239,999,760,000,000,000,000 plus 60,000,000,000,000 / 10,000,000,000,000,000,051. A point whose reduced output does not fit is `unrepresentable-value` with `field` naming the point, and nothing is returned for any point ([`resolve-output-beyond-bound`](../fixtures/raw/resolve-output-beyond-bound.json), at `points[1]`; point 0 of that request is valid).

## The results of `locate` and `offset` (from 0.3)

The `kind` of the two new results is `locate-result` and `offset-result`; every result carries the version of its request (`"0.3"`). A 0.3 `grid`, `resolve` or `reexpress` result is the 0.2 document with `"version":"0.3"` and nothing else changed.

**`locate-result`:** `kind`, `version`, `located` and `unavailableSpans`.

- `located[i]` answers the request's `times[i]`, in request order, repeats kept, at most 10,000. It holds `point` and, only when the request quantizes (see [Quantization](#quantization-the-divisions-of-locate)), `nearestTick` and `residual`.
- `point` has the shape and the meaning of a `resolve` point (a grid [position](#positions)): `coordinate` (the coordinate of the time, reduced), `time` (the time as `frame` and `remainder`, exact), `elapsedSeconds` (exact, `(frame + remainder) / sampleRate`; for a time given as seconds, those seconds reduced), `frames`, `nearestFrame` (only with `"frameRounding":"nearest"`) and `divisions` (always present: the requested divisions that are available in the point's span and reach it, `[]` when none are named).
- `nearestTick` is a position of the same shape. `residual` is a [signed fraction](#signed-fractions-from-03): the time minus the tick's time, in frames. They are present together or not at all.
- `unavailableSpans` is always present and is exactly what a grid request with the same timeline and divisions returns; it is `[]` when `divisions` is empty.
- `times: []` is valid and gives `{"kind":"locate-result","version":"0.3","located":[],"unavailableSpans":[]}`.

**`offset-result`:** `kind`, `version`, `points` and `unavailableSpans`, the shape of a `resolve-result`: `points[i]` answers `items[i]` and is a grid position (the target), in request order, repeats kept, at most 10,000. `divisions` is always present on a target, and the request's `divisions` add no points.

## The error

An error is a JSON object with `kind` `"error"`:

| Field | Present | Meaning |
|-------|---------|---------|
| `version` | always | The request's version when the decoder had identified it as a supported one (`"0.1"`, `"0.2"` or `"0.3"`); otherwise `"0.1"` (see [Version negotiation](#version-negotiation)) |
| `requestedVersion` | on `version-format` and `unsupported-version` only ([X4](#x4-requestedversion-is-present-on-two-errors-only)) | The version the request named |
| `code` | always | The stable error code |
| `field` | when one field is at fault | The request path at fault (see [Field paths](#field-paths)). From 0.2 also on `unrepresentable-value`, naming the request component or the point |
| `rule` | with most codes | The public rule name |
| `limit` | on `limit-exceeded` and `unrepresentable-value` | `{"name": "...", "value": "..."}`, the value a canonical decimal string |
| `message` | always | Plain language for a person: show it first and the code second. Match on `code` and `rule`, never on the message. |
| `suggestion` | on the `positions` limit | What to try instead |
| `supportedVersions` | on `unsupported-version` | The versions this build supports |

### Codes

| Code | Fields beyond `kind`, `version`, `code` and `message` | Rules or limits | Command line exit status |
|------|-------------------------------------------------------|-----------------|--------------------------|
| `malformed-request` | `rule` | `empty-input`, `not-utf-8`, `not-json`, `duplicate-key`, `not-an-object`, `unexpected-argument` | 2 |
| `invalid-field` | `field`, `rule`; `requestedVersion` for `version-format` | `required`, `wrong-type`, `unknown-field`, `whole-number`, `version-format`, `positive-whole-number`, `tempo-text`, `greater-than-zero`, `allowed-value`, `allowed-range`, `grouping-sum`; from 0.2 also `decimal-text`, `item-form`; from 0.3 also `before-origin` | 2 |
| `unsupported-version` | `requestedVersion`, `supportedVersions` | none | 2 |
| `limit-exceeded` | `limit`; `field` for a field limit; `suggestion` for `positions` | every limit name in [Limits](#limits) except `exact-integer-magnitude` | 2 |
| `unrepresentable-value` | `rule`, `limit`; from 0.2 `field` where it can be named | rule `exact-value-bound`, limit `exact-integer-magnitude` | 2 |
| `not-yet-supported` | `rule` | `first-slice-subset`. Reserved: the first slice returned it for requests outside its two cases; this build never returns it. | 2 |
| `internal-failure` | `rule` | `engine-failure`; `wasm-start-failure`, which a host builds ([X2](#x2-a-webassembly-start-failure-is-reported-by-the-host)) | 1 |

### Rules

| Code | Rule | Meaning |
|------|------|---------|
| `malformed-request` | `empty-input` | No bytes were supplied |
| | `not-utf-8` | The bytes are not valid UTF-8 |
| | `not-json` | The text is not one valid JSON document |
| | `duplicate-key` | An object in the document repeats a key |
| | `not-an-object` | The root value is not an object |
| | `unexpected-argument` | The command line tool was started with an argument (only the tool returns it) |
| `invalid-field` | `required` | A required field is missing |
| | `wrong-type` | The value has the wrong JSON type, `null` included |
| | `unknown-field` | The field is not defined by the requested version (from 0.2, for the requested operation) |
| | `version-format` | The version is not a `major.minor` string |
| | `whole-number` | An integer field is spelled with a decimal point or an exponent |
| | `positive-whole-number` | A whole number below 1 where 1 or more is required (from 0.2 also a coordinate's bar or span, a fraction's denominator and a target sample rate) |
| | `tempo-text` | The tempo is not digits with an optional decimal point and digits |
| | `greater-than-zero` | The tempo reads as zero |
| | `allowed-value` | The value is not one of the allowed values (`tempo.note`, `meter.denominator`, `frameRounding`; from 0.2 also `operation`; from 0.3 also an offset `by.unit`) |
| | `allowed-range` | The meter numerator is outside 1 to 32; from 0.2 also a coordinate's span above the number of beat spans, a fraction or remainder that is not below 1, and an empty `sampleRates`; from 0.3 also a `locate` remainder that is not below 1 |
| | `grouping-sum` | The beat grouping is empty or does not add up to the numerator |
| | `decimal-text` | From 0.2: an exact integer in a request is not canonical decimal text (digits only, no sign, no leading zeros, `0` for zero). From 0.3 also the signed numerator of an offset amount that is not canonical signed decimal text (`-0`, `+1`, `-01`), and a signed or non-canonical `locate` frame |
| | `item-form` | From 0.2: a `reexpress` point has neither or both of `coordinate` and `frame`, or a `remainder` without `frame`. From 0.3 also a `locate` time that has neither or both of `frame` and `seconds`, or a `remainder` without `frame` (at `times[i]`) |
| | `before-origin` | From 0.3: an `offset` target lies before the start of bar 1, beat 1 (at `items[i].by`); it is never clamped |
| `unrepresentable-value` | `exact-value-bound` | An exact result is beyond 2^127 − 1; from 0.2 also an exact integer component of a request, as written |
| `not-yet-supported` | `first-slice-subset` | Reserved; never returned by this build |
| `internal-failure` | `engine-failure` | The engine, or the command line tool's input or output, failed |
| | `wasm-start-failure` | The WebAssembly module could not load or start |

### Field paths

`version`, `tempo`, `tempo.value`, `tempo.note`, `tempo.dotted`, `meter`, `meter.numerator`, `meter.denominator`, `beatGrouping`, `beatGrouping[0]` (entries count from 0), `sampleRate`, `startBar`, `barCount`, `divisions`, `divisions[0]`, `frameRounding`, and for an unknown field its own path, such as `bogus` or `tempo.bogus`.

From 0.2 also `operation`; `points`, `points[0]` (entries count from 0) and the parts of an entry: in `resolve`, `points[0].bar`, `points[0].span`, `points[0].fraction`, `points[0].fraction.numerator` and `points[0].fraction.denominator`; in `reexpress`, `points[0].coordinate` and the same parts below it (`points[0].coordinate.bar` and so on), `points[0].frame`, `points[0].remainder`, `points[0].remainder.numerator` and `points[0].remainder.denominator`; and `sampleRates`, `sampleRates[0]`. An unknown field inside a point has its own path (`points[0].late`).

From 0.3 also, in `locate`, `times`, `times[0]`, `times[0].frame`, `times[0].remainder`, `times[0].remainder.numerator`, `times[0].remainder.denominator`, `times[0].seconds`, `times[0].seconds.numerator` and `times[0].seconds.denominator`; and, in `offset`, `items`, `items[0]`, `items[0].from.bar`, `items[0].from.span`, `items[0].from.fraction.numerator`, `items[0].from.fraction.denominator`, `items[0].by`, `items[0].by.amount.numerator`, `items[0].by.amount.denominator` and `items[0].by.unit`. Where an offset item is refused for its value, `before-origin` and the bar limit name `items[0].by` (the amount is what moved the target), while `unrepresentable-value` names `items[0]` (the target is what is too large); a located time or a quantized tick above the bar limit, and an unrepresentable located time, name `times[0]`. An unknown field has its own path (`items[0].by.x`).

### Error examples

The documents below are exactly what the command line tool writes on standard error (plus a newline) and what the bridge returns. A tempo of `abc` ([`fixtures/raw/invalid-tempo-text-abc.json`](../fixtures/raw/invalid-tempo-text-abc.json)):

```json
{"kind":"error","version":"0.1","code":"invalid-field","field":"tempo.value","rule":"tempo-text","message":"Tempo must be written as digits with an optional decimal point and digits, such as 120 or 133.3."}
```

An empty request ([`fixtures/raw/empty-input.json`](../fixtures/raw/empty-input.json)):

```json
{"kind":"error","version":"0.1","code":"malformed-request","rule":"empty-input","message":"The request is empty. Send one JSON request."}
```

A sample rate above its limit, here `99999999999999999999999` ([`fixtures/raw/large-integer-sample-rate.json`](../fixtures/raw/large-integer-sample-rate.json)):

```json
{"kind":"error","version":"0.1","code":"limit-exceeded","field":"sampleRate","limit":{"name":"sample-rate","value":"1000000"},"message":"Sample rate is above the limit of 1000000."}
```

A request that would produce more than 200,000 positions, 10,000 bars of 4/4 at 48 kHz with division 6 ([`fixtures/raw/positions-over-limit.json`](../fixtures/raw/positions-over-limit.json)):

```json
{"kind":"error","version":"0.1","code":"limit-exceeded","limit":{"name":"positions","value":"200000"},"message":"This request would produce more than 200000 positions.","suggestion":"Use a narrower range, fewer subdivision rows or a coarser division."}
```

Contract 0.2 errors. A 0.1 request that names an operation, even `grid`: `operation` does not exist in 0.1 ([`fixtures/raw/operation-in-0-1-request.json`](../fixtures/raw/operation-in-0-1-request.json)):

```json
{"kind":"error","version":"0.1","code":"invalid-field","field":"operation","rule":"unknown-field","message":"The request has a field this version does not define: operation."}
```

A 0.2 request with an operation that does not exist, `"locate"` ([`fixtures/raw/operation-not-in-0-2.json`](../fixtures/raw/operation-not-in-0-2.json)); it carries `0.2`, because the version was identified:

```json
{"kind":"error","version":"0.2","code":"invalid-field","field":"operation","rule":"allowed-value","message":"Operation must be one of grid, resolve or reexpress."}
```

A fraction written with a leading zero, `"01"` ([`fixtures/raw/resolve-numerator-leading-zero.json`](../fixtures/raw/resolve-numerator-leading-zero.json)):

```json
{"kind":"error","version":"0.2","code":"invalid-field","field":"points[0].fraction.numerator","rule":"decimal-text","message":"Points[0] fraction numerator must be written as digits with no sign and no leading zeros, such as 3 or 0."}
```

A point whose reduced output is beyond the exact bound, at `points[1]`; nothing is returned for the valid point 0 ([`fixtures/raw/resolve-output-beyond-bound.json`](../fixtures/raw/resolve-output-beyond-bound.json)):

```json
{"kind":"error","version":"0.2","code":"unrepresentable-value","field":"points[1]","rule":"exact-value-bound","limit":{"name":"exact-integer-magnitude","value":"170141183460469231731687303715884105727"},"message":"A required exact value is too large to represent."}
```

More than eight target sample rates ([`fixtures/raw/reexpress-too-many-rates.json`](../fixtures/raw/reexpress-too-many-rates.json)):

```json
{"kind":"error","version":"0.2","code":"limit-exceeded","field":"sampleRates","limit":{"name":"sample-rates-per-request","value":"8"},"message":"The request lists more than 8 sample rates."}
```

More than 10,000 points: the request is generated by the tests and never stored, because it is 660,241 bytes. The answer is

```json
{"kind":"error","version":"0.2","code":"limit-exceeded","field":"points","limit":{"name":"points-per-request","value":"10000"},"message":"The request lists more than 10000 points."}
```

Contract 0.3 errors. An error found after the version was identified carries `"0.3"`. An offset whose target lands before the start of bar 1, half a second before a point a quarter of the way into the first beat ([`fixtures/raw/offset-before-origin.json`](../fixtures/raw/offset-before-origin.json)); it is at `items[0].by`, never clamped:

```json
{"kind":"error","version":"0.3","code":"invalid-field","field":"items[0].by","rule":"before-origin","message":"Items[0] offset lands before the start of bar 1."}
```

A quantization whose true nearest tick is the start of bar 1,010,001, one frame before the end of bar 1,010,000 ([`fixtures/raw/quantize-tick-beyond-the-bar-limit.json`](../fixtures/raw/quantize-tick-beyond-the-bar-limit.json)); the tick returned is never anything but the nearest:

```json
{"kind":"error","version":"0.3","code":"limit-exceeded","field":"times[0]","limit":{"name":"bar-number","value":"1010000"},"message":"The nearest tick of times[0] is in a bar above 1010000."}
```

An offset unit that is not defined, `beats` ([`fixtures/raw/offset-unit-not-allowed.json`](../fixtures/raw/offset-unit-not-allowed.json)), and an amount written with a plus sign ([`fixtures/raw/offset-amount-plus-sign.json`](../fixtures/raw/offset-amount-plus-sign.json)):

```json
{"kind":"error","version":"0.3","code":"invalid-field","field":"items[0].by.unit","rule":"allowed-value","message":"Items[0] unit must be one of frames, seconds, whole-notes, bars or spans."}
{"kind":"error","version":"0.3","code":"invalid-field","field":"items[0].by.amount.numerator","rule":"decimal-text","message":"Items[0] amount numerator must be written as digits with an optional minus sign, no leading zeros, such as 3, 0 or -3."}
```

A target whose reduced output does not fit, although every written component does ([`fixtures/raw/offset-target-beyond-bound.json`](../fixtures/raw/offset-target-beyond-bound.json)); it is reported at the item:

```json
{"kind":"error","version":"0.3","code":"unrepresentable-value","field":"items[0]","rule":"exact-value-bound","limit":{"name":"exact-integer-magnitude","value":"170141183460469231731687303715884105727"},"message":"A required exact value is too large to represent."}
```

More than 10,000 `times` (or `items`): the request is generated by the tests and never stored. The answer, at `times` (or `items`), is the `points-per-request` limit with the word "entries":

```json
{"kind":"error","version":"0.3","code":"limit-exceeded","field":"times","limit":{"name":"points-per-request","value":"10000"},"message":"The request lists more than 10000 entries."}
```

The 20 raw-input cases that 0.3 adds, each a file in `fixtures/raw/` with its expected error:

| Case (`fixtures/raw/`) | Error |
|------------------------|-------|
| `locate-item-form` | `invalid-field`, `item-form`, `times[0]` |
| `locate-negative-frame` | `invalid-field`, `decimal-text`, `times[0].frame` |
| `locate-remainder-not-below-one` | `invalid-field`, `allowed-range`, `times[0].remainder` |
| `locate-seconds-denominator-zero` | `invalid-field`, `positive-whole-number`, `times[0].seconds.denominator` |
| `locate-bar-beyond-the-limit` | `limit-exceeded`, `bar-number`, `times[0]` |
| `quantize-tick-beyond-the-bar-limit` | `limit-exceeded`, `bar-number`, `times[0]` |
| `locate-output-beyond-bound` | `unrepresentable-value`, `exact-value-bound`, `times[0]` |
| `locate-field-from-resolve` | `invalid-field`, `unknown-field`, `points` |
| `offset-before-origin` | `invalid-field`, `before-origin`, `items[0].by` |
| `offset-bar-beyond-the-limit` | `limit-exceeded`, `bar-number`, `items[0].by` |
| `offset-unit-not-allowed` | `invalid-field`, `allowed-value`, `items[0].by.unit` |
| `offset-amount-plus-sign`, `offset-amount-negative-zero` | `invalid-field`, `decimal-text`, `items[0].by.amount.numerator` |
| `offset-missing-by` | `invalid-field`, `required`, `items[0].by` |
| `offset-target-beyond-bound` | `unrepresentable-value`, `exact-value-bound`, `items[0]` |
| `operation-not-in-0-3` | `invalid-field`, `allowed-value`, `operation` (version `0.3`, five-name message) |
| `operation-offset-in-0-2-request` | `invalid-field`, `allowed-value`, `operation` (version `0.2`, the 0.2 message) |
| `operation-locate-in-0-1-request` | `invalid-field`, `unknown-field`, `operation` (version `0.1`) |
| `grid-0-3-error-carries-0-3` | `invalid-field`, `positive-whole-number`, `startBar` (version `0.3`) |
| `unsupported-version-0-9` | `unsupported-version`, `supportedVersions` `["0.1","0.2","0.3"]` (version `0.1`) |

All three faults of a `locate` time (both forms supplied, neither supplied, and a `remainder` without a `frame`) use the same `item-form` rule and one message, which names the permitted forms (see [`locate-item-form`](../fixtures/raw/locate-item-form.json)): "Times[0] must use one form: a frame with an optional remainder, or seconds." The `resolve` and `reexpress` point messages of 0.2 are unchanged.

## Limits

A value at a limit is accepted and the first value beyond it is refused, with `limit.name` and `limit.value`.

| `limit.name` | Value | What it bounds | Where it applies |
|--------------|-------|----------------|------------------|
| `request-bytes` | 1,048,576 | The encoded request, in UTF-8 bytes | Every encoded (JSON) request: the command line tool, the bridge and the library's encoded path. Never a typed Rust request. ([X1](#x1-the-encoded-request-limits-apply-to-the-librarys-encoded-path-too)) |
| `json-nesting-depth` | 64 | How deeply objects and arrays nest in the encoded request: the root object is level 1, each object or array inside another adds 1, and strings, numbers, `true`, `false` and `null` add none | As `request-bytes` |
| `tempo-whole-digits` | 6 | Digits before the decimal point of the tempo, counted as written | Every request |
| `tempo-decimal-digits` | 6 | Digits after the decimal point of the tempo, counted as written | Every request |
| `sample-rate` | 1,000,000 | The sample rate in Hz; from 0.2 also each target rate in `sampleRates` (at its own path, `sampleRates[0]`) | Every request |
| `start-bar` | 1,000,000 | The start bar (grid requests) | Every request |
| `bar-count` | 10,000 | The number of bars (grid requests) | Every request |
| `division` | 1,000,000 | One division number (grid and `resolve` requests) | Every request |
| `divisions-per-request` | 64 | Divisions supplied, before duplicates are removed (grid and `resolve` requests) | Every request |
| `positions` | 200,000 | The length of `positions` after deduplication, span starts included; decided before any position is built, with a `suggestion` (grid requests) | Every request |
| `points-per-request` | 10,000 | From 0.2: the entries of `points` in a `resolve` or `reexpress` request, counted as supplied, before any entry is read. From 0.3 also the entries of `times` (`locate`) and `items` (`offset`), with `field` `times` or `items` | Every request, typed or encoded |
| `bar-number` | 1,010,000 | From 0.2: the bar of a coordinate in a request. It is where the largest grid range ends (a start bar of 1,000,000 plus 10,000 bars), so a coordinate can name the end of it. From 0.3 also a located time's bar, a quantized tick's bar (`times[i]`) and an offset target's bar (`items[i].by`) | Every request, typed or encoded |
| `sample-rates-per-request` | 8 | From 0.2: the entries of `sampleRates` in a `reexpress` request, counted as supplied, before any entry is read | Every request, typed or encoded |
| `exact-integer-magnitude` | 2^127 − 1 | A normalized exact integer component; beyond it is `unrepresentable-value`, not `limit-exceeded`. From 0.2 also each exact integer component of a request, as written | Every request; no grid request within the other limits reaches it, a `resolve` or `reexpress` request can |

There is no separate limit on `startBar` plus `barCount`: the largest grid request ends before bar 1,010,000. The byte cap does not apply to results; see [Result sizes](#result-sizes). For long points the byte cap binds before `points-per-request`: 10,000 points fit under 1,048,576 bytes only when they average at most 103 bytes, and with every component written at 39 digits at most 7,036 `resolve` coordinates, 6,392 `reexpress` coordinates or 5,956 frame positions fit (computed).

**Two caps, kept apart (from 0.3).** The **item cap** is `points-per-request`: at most 10,000 entries in `points`, `times` or `items`, counted as supplied before any entry is read (step 6), and the error is `limit-exceeded` with `limit.name` `points-per-request`. The **encoded byte cap** is `request-bytes`: at most 1,048,576 bytes of UTF-8 in the whole encoded request, checked first (step 1) on every encoded request alike, and the error is `limit-exceeded` with `limit.name` `request-bytes` and no `field`. A request must satisfy both, and which one binds depends on the size of an entry. A `locate` time is 13 bytes at its smallest (`{"frame":"0"}`) and 175 at its largest, so the item cap binds for small times and the byte cap for the largest ones (at most 5,956 times). An `offset` item carries its own `by`, so it is at least 140 bytes (unit `bars`) and at most 7,435 items fit under the byte cap (7,436 is refused, with the shortest timeline; with a 4/4 timeline at 120 and the unit `frames` an item is 142 bytes and 7,331 fit; found by running the engine at implementation, the proposal's first computation took the longer item): an encoded `offset` request cannot reach 10,000 items, and one with 10,001 is refused by `request-bytes` before any item is read. Only a typed Rust request, which has no encoded form and no byte cap, can reach the item cap for `offset`. The 10,000-item `offset` output size in the [sizes](#result-sizes-of-locate-and-offset-contract-03) is a theoretical bound that no encoded request reaches.

## The command line tool

The program is `timetravel` (crate `timetravel-cli`). `cargo build --release -p timetravel-cli` puts it at `target/release/timetravel`; from a checkout it can also be run through Cargo, as the README's delivery step does. It is run as `timetravel < request.json`.

| Aspect | Behaviour |
|--------|-----------|
| Arguments | None, and no flags or environment variables. Any argument at all, `--help`, an empty argument and one that is not UTF-8 included, is refused before standard input is read: `malformed-request` with the rule `unexpected-argument`, one error line on standard error, nothing on standard output, exit status 2. The message never repeats the argument. |
| Input | One UTF-8 JSON request on standard input, read to its end. The 1,048,576-byte cap is enforced while reading: the tool stops one byte past it and refuses the request. Trailing JSON whitespace is allowed. |
| Success | One result line on standard output, ended by a newline. Standard error is empty, so any text on standard error means a failure. Exit status 0. |
| Refused request | One error line on standard error, ended by a newline. Standard output is empty. Exit status 2, for every `malformed-request`, `invalid-field`, `unsupported-version`, `limit-exceeded` (an oversized request included) and `unrepresentable-value`. |
| Internal failure | Standard input could not be read, the engine call panicked (the tool catches it), or the answer could not be written: one `internal-failure` line (rule `engine-failure`) on standard error, exit status 1. |
| Partial write | The whole result is built before anything is written. If writing to standard output fails after part of the result went out, that part cannot be taken back: the tool exits 1 and writes one `internal-failure` line to standard error if it still can. This is the one case in which standard output is not empty on a failure. |

If standard error itself cannot be written, the exit status is 1, whatever the failure, and nothing else is reported. The exit statuses are the constants `EXIT_OK` (0), `EXIT_INTERNAL_FAILURE` (1) and `EXIT_REQUEST_FAILURE` (2) of `crates/timetravel-cli/src/runner.rs`.

The tool answers a request of any operation: it calls `answer_any_encoded`, so a 0.1 request is a grid request and gets exactly the line, the exit status and the empty standard error it always did, a 0.2 request gets the result of its operation (`grid-result`, `resolve-result` or `reexpress-result`) as one line, and a 0.3 request also may get a `locate-result` or an `offset-result`. A 0.1 or 0.2 request that names `locate` or `offset` gets the exact error of its version ([Which version defines which operation](#which-version-defines-which-operation)). The one-bar request writes one line to standard output that begins with the range, frames 0 to 96,000; its first nonzero ticks are frame 4,000 (1/6) and frame 4,800 (1/5). The same request with the tempo `abc` writes the [tempo `abc` error](#error-examples) to standard error and exits 2, and any argument gives the `unexpected-argument` error:

```bash
cargo build --release -p timetravel-cli
printf '%s' '{"version":"0.1","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":1,"divisions":[5,6]}' | target/release/timetravel
# standard output, exit status 0:
# {"kind":"grid-result","version":"0.1","range":{"startBar":1,"barCount":1,"firstFrame":"0","endFrameExclusive":"96000","frameCount":"96000"},"bars":[...
target/release/timetravel --help
# standard error, exit status 2:
# {"kind":"error","version":"0.1","code":"malformed-request","rule":"unexpected-argument","message":"The tool takes no arguments. Send the request on standard input: timetravel < request.json"}
```

A 0.2 `resolve` request, the one of [`fixtures/resolve/resolve-one-seventh-matches-grid.json`](../fixtures/resolve/resolve-one-seventh-matches-grid.json), and a 0.1 request that names an operation:

```bash
printf '%s' '{"version":"0.2","operation":"resolve","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"points":[{"bar":1,"span":1,"fraction":{"numerator":"1","denominator":"7"}}],"divisions":[7],"frameRounding":"nearest"}' | target/release/timetravel
# standard output, exit status 0:
# {"kind":"resolve-result","version":"0.2","points":[{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"1","denominator":"7"}},"time":{"frame":"3428","remainder":{"numerator":"4","denominator":"7"}},"elapsedSeconds":{"numerator":"1","denominator":"14"},"frames":["3428","3429"],"nearestFrame":"3429","divisions":[7]}],"unavailableSpans":[]}
printf '%s' '{"version":"0.1","operation":"grid","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":1,"divisions":[5,6]}' | target/release/timetravel
# standard error, exit status 2:
# {"kind":"error","version":"0.1","code":"invalid-field","field":"operation","rule":"unknown-field","message":"The request has a field this version does not define: operation."}
```

These commands mirror the README's delivery step (which runs the same request through `cargo run -q -p timetravel-cli --bin timetravel`) and the tool's tests; the accepted Build and Test evidence ran the one-bar request through the real program. The one-bar and `--help` commands were not run again for this reference. The `resolve` request, a `reexpress` request and the 0.1 request that names an operation were run once through the debug build of the tool (`target/debug/timetravel`, commit 7da38d5) while this reference was written, and their lines and exit statuses are the ones shown and the fixtures' recorded documents; the repository's agreement test, `crates/timetravel-cli/tests/agreement.rs`, runs every operation fixture through the real program.

A 0.3 `locate` request, the one of [`fixtures/locate/quantize-tie-across-a-beat.json`](../fixtures/locate/quantize-tie-across-a-beat.json), and a 0.2 request that names `locate`:

```bash
printf '%s' '{"version":"0.3","operation":"locate","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"times":[{"frame":"20000"}],"divisions":[3]}' | target/release/timetravel
# standard output, exit status 0:
# {"kind":"locate-result","version":"0.3","located":[{"point":{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"5","denominator":"6"}},"time":{"frame":"20000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"5","denominator":"12"},"frames":["20000"],"divisions":[]},"nearestTick":{"coordinate":{"bar":1,"span":2,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"24000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"1","denominator":"2"},"frames":["24000"],"divisions":[3]},"residual":{"numerator":"-4000","denominator":"1"}}],"unavailableSpans":[]}
printf '%s' '{"version":"0.2","operation":"locate","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"times":[{"frame":"20000"}],"divisions":[3]}' | target/release/timetravel
# standard error, exit status 2:
# {"kind":"error","version":"0.2","code":"invalid-field","field":"operation","rule":"allowed-value","message":"Operation must be one of grid, resolve or reexpress."}
```

The 0.3 commands above use `target/release/timetravel` as the others do; both were run through the debug build of the tool at commit 65ffa00 while this section was written (their lines and exit statuses are the ones shown, and the first is the fixture's recorded document), and the repository's agreement test runs every `locate` and `offset` fixture through the real program, the library and the compiled bridge.

## The WebAssembly bridge

The bridge is the crate `timetravel-bridge` compiled to `wasm32-unknown-unknown` as its own WebAssembly module, separate from the viewer's. It has one export:

- `handleRequest(text)`: the request as a string in, the outcome document as a string out. The UTF-8 length of the string is checked against the 1,048,576-byte cap, then the request is answered exactly as the command line tool answers it, whatever its operation (`grid`, `resolve`, `reexpress`, and from 0.3 `locate` or `offset`). Read the document with `JSON.parse` and tell a result from an error by `kind`: `grid-result`, `resolve-result`, `reexpress-result`, `locate-result`, `offset-result` or `error`. A refused request is an ordinary return value, not an exception.

The bridge takes text only; there is no entry that takes bytes, so invalid UTF-8 can reach TimeTravel only through the command line tool or the library. The Rust function behind the export is `timetravel_bridge::handle_request`.

### Building the module

You need the pinned toolchain's `wasm32-unknown-unknown` target and the `wasm-bindgen` command line tool at exactly 0.2.130, the version of the `wasm-bindgen` library the bridge crate pins. `scripts/setup-tools.sh` installs both, from the versions in `scripts/tool-versions.env`.

For browsers, `scripts/build-bridge-module.sh` makes a release build and writes the module and its loader to `target/viewer-bridge/`:

```bash
bash scripts/build-bridge-module.sh
# runs: cargo build -p timetravel-bridge --target wasm32-unknown-unknown --release --locked
#       wasm-bindgen --target web --no-typescript --out-name timetravel_bridge --out-dir target/viewer-bridge target/wasm32-unknown-unknown/release/timetravel_bridge.wasm
```

### In a browser

The `--target web` loader is an ES module whose default export starts the module. TimeTravel's viewer starts it in a module worker, `crates/timetravel-viewer/bridge-worker.js`, with the two files copied to a `bridge/` folder beside the worker:

```js
const bridge = await import("./bridge/timetravel_bridge.js");
await bridge.default({ module_or_path: new URL("./bridge/timetravel_bridge_bg.wasm", import.meta.url) });
const outcome = JSON.parse(bridge.handleRequest(requestText));
if (outcome.kind === "error") {
  // show outcome.message, then outcome.code
}
```

The loader uses `import.meta.url`, so a worker that loads it must be a module worker. Adjust the paths to where you serve the two files.

### In Node

The cross-surface agreement test builds a Node package with `--target nodejs` (`crates/timetravel-cli/tests/support/mod.rs`) and calls it from `scripts/wasm-agreement.mjs`:

```bash
cargo build -p timetravel-bridge --target wasm32-unknown-unknown --locked
wasm-bindgen --target nodejs --out-name timetravel_bridge --out-dir <package-dir> target/wasm32-unknown-unknown/debug/timetravel_bridge.wasm
```

```js
// CommonJS: the module starts when the file is loaded.
const bridge = require("<package-dir>/timetravel_bridge.js");
const outcome = JSON.parse(bridge.handleRequest(requestText));
```

From an ES module, load it through `createRequire(import.meta.url)`, as `scripts/wasm-agreement.mjs` does. These JavaScript snippets mirror those shipped files and tests; they were not run again for this reference.

### Failures

- **A trap.** The entry never panics on any input, but if the module ever traps (a Rust panic becomes a trap on `wasm32-unknown-unknown`), the call throws in JavaScript instead of returning a document. TimeTravel's viewer catches it, shows an `internal-failure` line and stops using the module until the page is reloaded. A real trap is verified to throw in Node and headless Chrome only.
- **A failed start.** A module that could not load or start cannot answer, so `handleRequest` never returns the `wasm-start-failure` error: starting the module rejects or throws in the host. Your host has no outcome document then unless it builds one. TimeTravel's viewer shows this document, the text of `timetravel_bridge::start_failure_document()` ([X2](#x2-a-webassembly-start-failure-is-reported-by-the-host)):

  ```json
  {"kind":"error","version":"0.1","code":"internal-failure","rule":"wasm-start-failure","message":"The engine could not start in the browser. Reload the page to try again."}
  ```

### Result sizes

Results are not capped by the byte limit. These are measured baselines, not limits: recorded on 2026-12-01 on an Apple M1 Pro (macOS 26.7.3) with Rust 1.93.1 release builds and headless Chrome 158, warm 95th percentiles over 50 runs (500 for the typical request), from the cases in `measure/cases.txt`. Native time is decoding, answering and encoding; bridge time adds the copy across the WebAssembly boundary and `JSON.parse` of the result.

| Case | Request | Encoded result | Native p95 | Bridge p95 (Chrome) | WebAssembly memory |
|------|---------|----------------|------------|---------------------|--------------------|
| a | Typical: 2 bars, 120 BPM, 4/4, 48 kHz, divisions 2 to 6 | 25,305 bytes | 0.101 ms | 0.250 ms | 1.2 MiB |
| c | 200,000 positions: 1 bar of 4/4 at 192 kHz, division 50,000 | 54,458,095 bytes | 225.6 ms | 579.4 ms | 234.6 MiB |
| d | Ruler only: 10,000 bars of 4/4, no divisions | 8,397,510 bytes | 28.5 ms | 66.6 ms | 45.0 MiB |
| e | Largest ruler: 10,000 bars of 32/4 as 32 single beats | 55,403,598 bytes | 183.7 ms | 389.3 ms | 245.6 MiB |
| f | 200,000 positions: 10,000 bars of 4/4 at 48 kHz, division 5 | 59,819,084 bytes | 204.8 ms | 493.6 ms | 243.9 MiB |
| g | Refused for size: case f with division 6 | 252 bytes | 2.9 ms | 7.5 ms | 9.3 MiB |

A result at the `positions` limit is therefore about 54 to 60 MB of text, and the bridge needs about 250 MiB of WebAssembly memory for it. Ask for far fewer positions than the limit allows when you show a grid. The command line tool's own timings are in the README.

#### Result sizes of `resolve` and `reexpress` (contract 0.2)

The 0.2 operations answer a list of points, so their results grow with `points-per-request` (10,000) and, for `reexpress`, with `sample-rates-per-request` (8). The figures are in three separate tables because they are three different kinds of evidence: **computed** (from the result schema, no program run), **measured** (one program run, reported as it came out) and **inferred** (an estimate from earlier measurements). Nothing from one table is mixed into another.

**Table 1: computed, not measured.** Compact JSON including the trailing newline the command line tool adds. The **bound** puts every exact integer at 39 digits, every optional part present, 64 divisions of up to 7 digits on every resolved point and 2,048 unavailable spans; no single request reaches it. The **typical** case was generated exactly from valid inputs only: 10,000 coordinates over bars 1 to 2,500 at 128 quarter-note BPM, 4/4, 44.1 kHz, every fraction below 1 (fifths and sevenths), divisions 5 and 7 and `"frameRounding":"nearest"`, and for `reexpress` the rates 8,000, 11,025, 16,000, 22,050, 32,000, 44,100, 48,000 and 96,000. (An earlier generator put a fraction of 1 or more, which is invalid, on 1,666 of its 10,000 points; its figures, 2,958,479 and 13,001,150 bytes, are replaced.)

| Case | Response | Request | Against the measured grid case f (59,819,084 bytes) |
|------|----------|---------|------------------------------------------------------|
| `resolve`, 10,000 points, bound | 11,315,578 bytes | | 0.19 |
| `reexpress`, 10,000 points × 8 rates, bound | 30,070,055 bytes | | 0.50 |
| `resolve`, 10,000 points, typical | 2,955,143 bytes | 685,791 bytes | 0.05 |
| `reexpress`, 10,000 points × 8 rates, typical | 13,002,077 bytes | 835,838 bytes | 0.22 |

**Table 2: measured.** The two typical requests of table 1, sent to the compiled bridge in **Node v26.3.0** (not a browser: no browser memory or browser timing is claimed) by `measure/batch-wasm.mjs`, on an Apple M1 Pro, macOS 26.7.3, with the bridge built as a release module from commit e45b6aa and `wasm-bindgen --target nodejs` 0.2.130. Each case ran in its own process, with a fresh WebAssembly instance. The run was repeated, and the sizes and the linear memory were identical; times are from the recorded run, and none of them is a target or a verdict.

| | `reexpress`, 10,000 points × 8 rates | `resolve`, 10,000 points (extra line) |
|---|---|---|
| Succeeded | yes | yes |
| Request | 835,838 bytes | 685,791 bytes |
| Response, UTF-8 bytes of what `handleRequest` returns | 13,002,076 bytes | 2,955,142 bytes |
| WebAssembly linear memory before the call | 1,114,112 bytes (1.06 MiB) | 1,114,112 bytes (1.06 MiB) |
| WebAssembly linear memory after the call (the peak: it never shrinks) | 78,708,736 bytes (75.06 MiB) | 20,054,016 bytes (19.13 MiB) |
| Cold call, `handleRequest` alone | 129.5 ms | 62.9 ms |
| Warm calls, `handleRequest` alone, median of five (maximum) | 83.8 ms (90.5 ms) | 40.8 ms (maximum not recorded here) |

What the run checked about the answer, and failed on the first miss: the `kind` and version; all 10,000 points answer the inputs in order; in the `reexpress` case every point has exactly eight conversions whose `sampleRate` values are the request's, in order (80,000 conversions in all); and every point, and every conversion, equals an independent recomputation in BigInt rationals written in the script, which uses none of TimeTravel's code. The response is one byte shorter than the computed figure because the bridge returns the text without the command line tool's newline.

The Node process's resident memory is a separate figure and is never added to the linear memory: for the `reexpress` case 152.83 MiB after the cold call and a process peak of 272.03 MiB, which includes the script's own parse and recomputation of the answer, so it is not the cost of the call.

**Table 3: inferred, not measured.**

| Quantity | Kind | Value |
|----------|------|-------|
| WebAssembly linear memory for the typical `reexpress` response (13 MB) | inferred before the run, 4.3 to 5.6 times the encoded size that U2 measured on its grid cases c to f | about 53 to 70 MiB (53.3 to 69.4 MiB) |
| WebAssembly linear memory for the 30 MB `reexpress` bound | inferred from the same ratios | about 123 to 161 MiB |

The run in table 2 did not confirm the first inference: the measured 75.06 MiB is 6.05 times the 13 MB response, **above the inferred range**. The inferred ratios were taken from grid results and understate the memory of a `reexpress` answer, so the 123 to 161 MiB for the bound is probably low too (scaling the measured 6.05 times instead of 4.3 to 5.6 would give about 174 MiB, itself an extrapolation). Both inferences stay as the labelled estimates they were and are not adjusted to the measurement. Both bounds are below the measured grid results at the `positions` limit (54 to 60 MB, about 250 MiB in the bridge), which 0.1 already handles. The 1 MiB request cap, not `points-per-request`, limits requests with long points (see [Limits](#limits)).

**A constraint for the viewer, not a measurement.** The viewer worker rejects an answer larger than 8,388,608 UTF-16 code units (16 MiB of UTF-16): `MAX_ANSWER_CODE_UNITS` in `crates/timetravel-viewer/bridge-worker-core.js`, checked on the answer's string length before it is posted, and the `TooLarge` failure in `crates/timetravel-viewer-core/src/session.rs`. That cap is below the 13,002,076-character answer to the 10,000-point, eight-rate `reexpress` request of table 2, so a future viewer integration of `reexpress` must take it into account. The approved 0.2 limits are unchanged.

#### Result sizes of `locate` and `offset` (contract 0.3)

The two 0.3 operations answer a list too, so their results grow with `points-per-request` (10,000). As for 0.2, the figures are kept in three separate tables, because they are three kinds of evidence: **computed**, **inferred** and **measured**. Nothing from one table is mixed into another. The first two tables come from the [contract 0.3 proposal](proposals/contract-0.3.md#210-sizes-and-limits-computed-inferred), computed there with an independent exact-arithmetic model outside the repository, except the 6,951-item `offset` response, which was recomputed independently after the proposal's figure turned out to come from an invalid batch (see under table 1); this document did not recompute them.

**Table 1: computed, not measured.** Compact JSON including the trailing newline the command line tool adds (the bridge's text is one byte shorter). Timeline 128 quarter-note BPM, 4/4, 44.1 kHz, divisions 5 and 7, `"frameRounding":"nearest"`, **valid encoded requests whose items all succeed**.

| Case | Items | Request | Response | Cap that binds |
|------|-------|---------|----------|----------------|
| `locate`, 10,000 times near ticks, bars 1 to 2,500 | 10,000, all located | 705,674 bytes | **6,757,228 bytes** | the item cap (the request has 342,902 bytes to spare) |
| `offset`, the largest valid batch under the byte cap: from bar 2 upward, amounts of −3/8 to +3/8 whole note, every target at or after the origin | **6,951**, all succeed | **1,048,442 bytes** (average item 150.8 bytes; the next item would make it 1,048,593) | **2,045,065 bytes** | the encoded byte cap: a 6,952nd item is refused by `request-bytes` before any item is read |

The contract 0.3 proposal's earlier offset response figure, 2,045,384 bytes, came from an invalid generator (it wrote the `from` fraction 5/5, which is 1, on 1,158 items, and the engine correctly refuses that as `allowed-range`); the figure above is the independent recomputation for the valid 6,951-item batch of the same request size (2,045,064 bytes as the bridge returns it, without the newline). The `locate` figures are unchanged.

**Table 1b: computed theoretical output bounds, not reachable batches.** The size of a response whose every number has 39 digits, every optional part is present, every point lists 64 divisions of 7 digits, and 2,048 unavailable spans follow. They bound the *shape* of the output and say nothing about a request that could produce them.

| Case | At 10,000 items (the item cap) | Notes |
|------|--------------------------------|-------|
| `locate`, point and nearest tick and residual per time | 23,705,578 bytes | Reachable only if 10,000 times fit under the byte cap, which holds for small times (13 bytes each) but not for times that make large outputs |
| `offset` | **11,315,577 bytes, a theoretical bound that no request reaches** | No request holds 10,000 offset items: an item is at least 140 bytes (unit `bars`), so **at most 7,435 items fit** under the byte cap (7,331 with the 142-byte item of a 4/4 timeline at 120 and the unit `frames`), and 3,403 at the largest item (307 bytes). With 7,331 items the same shape gives at most 8,403,698 bytes (a loose bound; computed in the proposal's generator, not rechecked after the correction above) |

**Table 2: measured.** Node run of the compiled bridge on commit `cabfdad9c1be7117c93ae809da49a6a35e95ee28` (`node measure/batch-wasm-0-3.mjs`, Node v26.3.0, wasm-bindgen 0.2.130, rustc 1.93.1, macOS arm64, Apple M1 Pro). It is Node evidence, not browser evidence.

| | `locate`, 10,000 times | `offset`, largest valid batch under the byte cap (6,951 items) |
|---|---|---|
| Succeeded, every item equal to an independent BigInt recomputation | yes, 10,000 of 10,000 | yes, 6,951 of 6,951 |
| Request, response (UTF-8 bytes of what `handleRequest` returns) | 705,674 B; 6,757,227 B (80.6% of the viewer worker's 8,388,608 UTF-16 code unit cap) | 1,048,442 B; 2,045,064 B (24.4% of the cap) |
| WebAssembly linear memory before and after the call (the peak: it never shrinks) | 1.06 MiB; 31.13 MiB | 1.06 MiB; 12.44 MiB |
| Node resident memory (peak of the whole process, apart from linear memory), one warm call time (no verdict) | 165.41 MiB; 85.6 ms (cold 110.4 ms) | 113.88 MiB; 73.8 ms (cold 95.9 ms) |

A request one item over the byte cap (6,952 items, 1,048,593 bytes) is refused with `limit-exceeded`, `request-bytes`, in 174 bytes. The sizes were identical in two runs by the script's author and in a third run by the conductor; call times varied by a few milliseconds. The batch contains 3,333 times that are themselves ticks and no exact ties, so tie and cross-bar behaviour is covered by the fixtures and the engine tests, not by this batch.

**Table 3: inferred, not measured.** A memory estimate scaled from the one measured 0.2 ratio (WebAssembly linear memory against response size for a `reexpress` answer, table 3 of the 0.2 sizes). That ratio was not reliable for 0.3, because it was measured on a different result shape, so **no figure is quoted here as an expectation**; the measured figures of table 2 replace it, and the Node measurement differs from the inference (see the Build and Test record).

| Quantity | Kind | Value |
|----------|------|-------|
| WebAssembly linear memory, typical `locate` response | inferred from the 0.2 ratio; the Node measurement (table 2) differs, see the Build and Test record | no figure quoted |
| the same, at the theoretical `locate` bound | inferred from the 0.2 ratio; the Node measurement (table 2) differs, see the Build and Test record | no figure quoted |
| the same, 6,951-item `offset` response | inferred from the 0.2 ratio; the Node measurement (table 2) differs, see the Build and Test record | no figure quoted |
| the same, at the loose bound for 7,331 items and at the theoretical 10,000-item `offset` figure | inferred from the 0.2 ratio; the Node measurement (table 2) differs, see the Build and Test record | no figure quoted |

**A constraint for any future viewer integration, not a measurement.** The viewer worker's cap of 8,388,608 UTF-16 code units (above) applies to these answers too. The text is ASCII, so a character is a byte: the computed typical `locate` response (6,757,228 bytes) is under the cap, the theoretical `locate` bound (23,705,578 bytes) is over it, and the computed 6,951-item `offset` response (2,045,065 bytes) is under it. The viewer is not changed by 0.3 and does not call these operations.

## The schema files

Six JSON Schema files (draft-07): two for version 0.1 and two for version 0.2, which are not changed, and two for version 0.3.

- [`docs/schema/grid-request-0.1.schema.json`](schema/grid-request-0.1.schema.json): one 0.1 request.
- [`docs/schema/outcome-0.1.schema.json`](schema/outcome-0.1.schema.json): one outcome of a 0.1 request, `oneOf` a result or an error, told apart by `kind`.
- [`docs/schema/request-0.2.schema.json`](schema/request-0.2.schema.json): one 0.2 request, `oneOf` the grid, `resolve` and `reexpress` requests (the grid request has the optional `operation`).
- [`docs/schema/outcome-0.2.schema.json`](schema/outcome-0.2.schema.json): one outcome, `oneOf` a `grid-result`, a `resolve-result`, a `reexpress-result` or an error, told apart by `kind`. It accepts every outcome of a 0.1 request too.
- [`docs/schema/request-0.3.schema.json`](schema/request-0.3.schema.json): one 0.3 request, `oneOf` the grid, `resolve`, `reexpress`, `locate` and `offset` requests, written from the accepted YAML of the [contract 0.3 proposal](proposals/contract-0.3.md#28-the-schema-additions-yaml-as-in-the-contract-summary). It adds `SignedDecimalString`, `SignedFractionInput`, `TimeInput` (exactly one of `{frame, remainder?}` and `{seconds}`), `DurationInput` (the five units) and the two new requests.
- [`docs/schema/outcome-0.3.schema.json`](schema/outcome-0.3.schema.json): one outcome, `oneOf` the three earlier results, a `locate-result`, an `offset-result` or an error. It adds `SignedFraction` (the residual) and accepts every outcome of a 0.1 or 0.2 request too.

`x-rule` and `x-limit` are annotations that name the rule or the limit of a field; a validator ignores them, and one in a strict mode that rejects unknown keywords must be told they are annotations. The comments of the approved YAML are kept as `$comment`, with these exceptions. The error's `version` in the 0.2 outcome file states the rule of [Version negotiation](#version-negotiation) (the 0.1 file still says that every error carries `"0.1"`, which is true of every error of a 0.1 request; it refers to the recorded difference [X3](#x3-replaced-in-02-every-error-carries-version-01), now replaced by that rule). `requestedVersion` takes the narrower wording of the contract's error table, which this build follows (present on the `version-format` and `unsupported-version` errors only; [X4](#x4-requestedversion-is-present-on-two-errors-only)). The 0.2 request file lists the properties of each operation in the fixed checking order, and defines the timeline fields once.

Use them to catch shape errors early in your own code and tests. They never replace TimeTravel's checks: a request the schema accepts can still be refused, and TimeTravel's answer is the one that counts.

**The 0.1 files** were checked against the fixtures when they were written, with a one-off check that is not part of `scripts/check.sh`: the requests and expected outcomes of all 16 grid fixtures and both viewer fixtures, and the expected errors of all 29 raw-input cases, validate. Of the 29 raw inputs, the request schema refuses 10 for the same reason TimeTravel does, refuses 2 for a different reason, accepts 13 that TimeTravel refuses, and never sees the 4 that are not a JSON document (three texts and one byte sequence).

| Raw input (`fixtures/raw/`) | TimeTravel's answer | Request schema |
|-----------------------------|---------------------|----------------|
| `frame-rounding-floor`, `invalid-tempo-text-abc`, `meter-numerator-33`, `missing-bar-count`, `nesting-depth-at-limit`, `not-an-object`, `start-bar-zero`, `unknown-field`, `version-99`, `wrong-type-sample-rate` | `invalid-field` with the field's rule (`allowed-value`, `tempo-text`, `allowed-range`, `required`, `unknown-field`, `positive-whole-number`, `version-format`, `wrong-type`), or `malformed-request` with `not-an-object` | Refused, for the same reason |
| `nesting-depth-over-limit` | `limit-exceeded`, `json-nesting-depth` | Refused for its missing fields and unknown field `x` |
| `repeated-key` | `malformed-request`, `duplicate-key` | Refused for its missing fields |
| `bar-count-over-limit`, `division-over-limit`, `large-integer-sample-rate`, `limit-regression-65-divisions`, `limit-regression-tempo-0000000120`, `positions-over-limit`, `start-bar-over-limit`, `tempo-7-decimal-digits` | `limit-exceeded`, the limit named | Accepted |
| `grouping-sum-3-in-4-4`, `tempo-zero`, `whole-number-1-0`, `whole-number-1e0` | `invalid-field`: `grouping-sum`, `greater-than-zero`, `whole-number` | Accepted |
| `version-99-0` | `unsupported-version` | Accepted |
| `empty-input`, `invalid-json`, `nesting-depth-invalid-json`, `invalid-utf-8` | `malformed-request`: `empty-input`, `not-json`, `not-utf-8` | Not a JSON document |

**The 0.2 files** were checked once, by a one-off script under `target/` (git-ignored, so it is neither part of the repository nor of `scripts/check.sh`, and nothing re-runs it). The 0.2 schemas were validated once by a one-off script outside `scripts/check.sh` and outside the repository; no validator or CI step is added. No JSON Schema library is installed on the build machine and none was added, so the script is a small validator for exactly the draft-07 keywords the files use (`$ref`, `type`, `required`, `properties`, `additionalProperties`, `items`, `minItems`, `maxItems`, `minimum`, `maximum`, `pattern`, `enum`, `const`, `oneOf`, `allOf`, `anyOf`, `not`); it is not a full implementation, and a different validator has not been tried. It confirmed that:

- all 14 operation examples (2 `envelope/`, 8 `resolve/`, 4 `reexpress/`) have a request the request schema accepts and an expected document the outcome schema accepts;
- the 16 grid and 2 viewer requests are accepted by the unchanged 0.1 request schema, and replayed with the version `"0.2"`, once with `operation` left out and once with `"operation":"grid"`, by the 0.2 request schema; their 0.1 outcomes are accepted by both outcome schemas, and by the 0.2 one with the version `"0.2"`; the 821 matrix requests are accepted by the 0.1 schema and, replayed both ways under 0.2, by the 0.2 one;
- the expected error of every one of the 48 raw cases (the 29 of 0.1 and the 19 of 0.2) is accepted by the 0.2 outcome schema;
- all 20 pairs of the three `inverse/` files have a coordinate that is a valid coordinate input, and a `time` and an `elapsedSeconds` that are a valid frame position and a valid fraction;
- 24 deliberately wrong requests (among them both forms, neither form, a remainder with a coordinate, `"01"`, `"-1"`, an extra coordinate or fraction field, an empty `sampleRates`, `startBar` in `resolve`, `divisions` in `reexpress`, `"operation":"locate"`) are refused by the request schema, and 8 wrong outcomes (a resolved point with no `divisions`, three frames, a ninth rate) by the outcome schema.

Of the 19 new raw-input cases, the request schema refuses 8 for the same reason TimeTravel does, refuses 1 for a different reason, and accepts 10 that TimeTravel refuses:

| Raw input (`fixtures/raw/`) | TimeTravel's answer | Request schema |
|-----------------------------|---------------------|----------------|
| `grid-0-2-error-carries-0-2`, `operation-not-in-0-2`, `operation-wrong-type`, `reexpress-both-forms`, `reexpress-no-rates`, `resolve-numerator-leading-zero`, `resolve-shape-before-value`, `resolve-unknown-field-start-bar` | `invalid-field`: `positive-whole-number`, `allowed-value`, `wrong-type`, `item-form`, `allowed-range`, `decimal-text` (twice), `unknown-field` | Refused, for the same reason |
| `duplicate-key-before-version` | `malformed-request`, `duplicate-key` | Refused for its missing fields (a JSON reader keeps one of the repeated keys) |
| `operation-in-0-1-request` | `invalid-field`, `unknown-field` | Accepted: the schema checks the `major.minor` form only and does not tie `operation` to version 0.2 |
| `reexpress-rate-over-limit`, `reexpress-too-many-rates`, `resolve-bar-over-limit` | `limit-exceeded`: `sample-rate`, `sample-rates-per-request`, `bar-number` | Accepted |
| `resolve-denominator-zero`, `resolve-first-failing-point`, `resolve-fraction-not-below-one`, `resolve-span-out-of-range` | `invalid-field`: `positive-whole-number`, `allowed-range` (three times) | Accepted |
| `resolve-input-component-above-bound`, `resolve-output-beyond-bound` | `unrepresentable-value`, `exact-value-bound` | Accepted |

**The 0.3 files** were checked once, on 2026-12-07, by a one-off script under `target/` (git-ignored: neither part of the repository nor of `scripts/check.sh`, and nothing re-runs it; no validator or CI step is planned for it). No JSON Schema library is installed on the build machine and none was added, so the script is the same small validator for the draft-07 keywords the files use as the 0.2 check (`$ref`, `type`, `required`, `properties`, `additionalProperties`, `items`, `minItems`, `maxItems`, `minimum`, `maximum`, `pattern`, `enum`, `const`, `oneOf`, `allOf`, `anyOf`, `not`); it is not a full implementation, it does not check the files against the draft-07 meta-schema (it checks that each is JSON, uses only those keywords and that every `$ref` resolves), and a different validator has not been tried. It confirmed that:

- all 12 `locate` and 9 `offset` examples have a request the 0.3 request schema accepts and an expected document the 0.3 outcome schema accepts, and the 0.2 schemas refuse both (they are not 0.2 documents);
- the 14 operation examples of 0.2 (as written, and replayed with the version `"0.3"`) are accepted by the 0.3 request schema and their results by the 0.3 outcome schema; the 16 grid and 2 viewer requests are accepted by the unchanged 0.1 request schema, and replayed with the version `"0.3"`, once with `operation` left out and once with `"operation":"grid"`, by the 0.3 request schema; the 821 matrix requests are accepted replayed both ways; every 0.1 outcome, with its version or with `"0.3"`, is accepted by the 0.3 outcome schema;
- the expected error of every one of the 68 raw cases is accepted by the 0.3 outcome schema, and `version-99-0` and `unsupported-version-0-9` list exactly `["0.1","0.2","0.3"]`;
- all 20 pairs of the `inverse/` files are valid in the locate direction: the pair's `time` as a `{frame, remainder}` time and its `elapsedSeconds` as a `{seconds}` time are accepted by the request schema, and its coordinate as an offset `from`;
- 28 deliberately wrong requests (a time with both forms, neither form, a remainder without a frame, a signed frame, an amount `"-0"`, `"+1"` or `"-01"`, the unit `beats`, a missing `by`, `startBar` in `locate`, `times` in `offset`, `"operation":"phase"`) are refused by the 0.3 request schema, and 13 wrong outcomes (a `locate-result` with no `unavailableSpans`, a residual `"-0"`, a point with no `divisions`, three frames) by the 0.3 outcome schema.

Of the 20 new raw-input cases, the 0.3 request schema refuses 9 for the same reason TimeTravel does, and accepts 11 that TimeTravel refuses:

| Raw input (`fixtures/raw/`) | TimeTravel's answer | Request schema |
|-----------------------------|---------------------|----------------|
| `grid-0-3-error-carries-0-3`, `locate-field-from-resolve`, `locate-item-form`, `locate-negative-frame`, `offset-amount-negative-zero`, `offset-amount-plus-sign`, `offset-missing-by`, `offset-unit-not-allowed`, `operation-not-in-0-3` | `invalid-field`: `positive-whole-number`, `unknown-field`, `item-form`, `decimal-text` (three times), `required`, `allowed-value` (twice) | Refused, for the same reason |
| `locate-bar-beyond-the-limit`, `offset-bar-beyond-the-limit`, `quantize-tick-beyond-the-bar-limit` | `limit-exceeded`, `bar-number` | Accepted |
| `locate-output-beyond-bound`, `offset-target-beyond-bound` | `unrepresentable-value`, `exact-value-bound` | Accepted |
| `locate-remainder-not-below-one`, `locate-seconds-denominator-zero`, `offset-before-origin` | `invalid-field`: `allowed-range`, `positive-whole-number`, `before-origin` | Accepted |
| `operation-locate-in-0-1-request`, `operation-offset-in-0-2-request` | `invalid-field`: `unknown-field` (version 0.1), `allowed-value` (version 0.2) | Accepted: the schema does not tie an operation to a version |
| `unsupported-version-0-9` | `unsupported-version` | Accepted |

## What the schemas cannot express

A schema judges one parsed JSON value and reports every problem it finds. These rules are TimeTravel's alone:

- **Below the document.** A schema sees a document only after it has been read: the byte cap `request-bytes`, `empty-input`, `not-utf-8`, `not-json` and the nesting limit `json-nesting-depth` come first. A repeated key (`duplicate-key`) usually disappears while the JSON is read, because most JSON readers keep one of the values silently; the schema then judges what is left.
- **Integer spelling.** Draft-07 counts `1.0` and `1e0` as integers; TimeTravel refuses them (`whole-number`). Many JSON readers, `JSON.parse` among them, also round integers above 2^53, while TimeTravel reads every integer exactly: `99999999999999999999999` in `sampleRate` is refused with `sample-rate`.
- **The input limits.** They are kept as `x-limit` annotations, because a value beyond one is `limit-exceeded`, not `invalid-field`: `tempo-whole-digits` and `tempo-decimal-digits` (the digits counted as written, so `0000000120` is refused), `sample-rate` (also for each target rate), `start-bar`, `bar-count`, `division`, `divisions-per-request` (the entries counted before duplicates are removed) and, from 0.2, `points-per-request`, `bar-number` and `sample-rates-per-request` (the entries counted as supplied).
- **Rules over several values or exact arithmetic:** `grouping-sum`, `greater-than-zero` (a tempo that reads as zero, such as `0` or `0.000`), the result size `positions`, and `unrepresentable-value` (`exact-value-bound`). From 0.2 also: a coordinate's `span` above the number of `beatGrouping` entries, a fraction or remainder that is not below 1, a denominator of 0 (the schema's pattern accepts `"0"`), a request component above 2^127 − 1 (the pattern accepts any number of digits), and a point whose reduced output is beyond the bound.
- **The supported version.** The schema checks the `major.minor` form only; `"99.0"` passes it and is `unsupported-version`. The 0.2 request schema does not tie `operation` to version 0.2 either: `"version":"0.1"` with `"operation":"grid"` passes it, and is `unknown-field` in TimeTravel. Use the 0.1 request schema for a 0.1 request.
- **The check order.** TimeTravel returns exactly one error, the first in its fixed order; a schema reports all problems at once, in no order. In particular all points are judged shape first, then value ([How a request is checked](#how-a-request-is-checked)).
- **Result invariants:** fractions in lowest terms with a positive denominator; remainders and span fractions below 1; no component above 2^127 − 1; positions unique and in ascending exact order; `frames` is `[frame]` exactly when the remainder is `0/1` and otherwise `[frame, frame + 1]`; `nearestFrame` on every position and boundary point or on none (and, in a `reexpress` result, on every rate entry or on none); `divisions` ascending; unavailable spans ordered by division, then span; `frameCount` equal to `endFrameExclusive` minus `firstFrame`; in a `resolve` or `reexpress` result, entry *i* answering entry *i* of the request, with `atRates[j]` carrying `sampleRates[j]`.
- **From 0.3:** the version gate (the 0.3 request schema accepts `"version":"0.2"` with `"operation":"locate"`, which TimeTravel refuses with the 0.2 `allowed-value` error, and `"0.1"` with it, which is `unknown-field`); `points-per-request` also on `times` and `items`, and the encoded byte cap, under which an encoded `offset` request cannot reach 10,000 items; the schema's `pattern` accepts any number of digits in a time, a coordinate fraction or an amount, while a component above 2^127 − 1 is `unrepresentable-value`; a `locate` remainder or seconds and an offset `from` fraction in range (`allowed-range`), a denominator of 0 and a `span` above the number of beat spans; an offset target before the origin (`before-origin`), a bar above 1,010,000 in a located time, a quantized tick or a target (`bar-number`), and a target or located output beyond the bound; and the result invariants of `locate` and `offset`: `nearestTick` and `residual` together or not at all, present exactly when `divisions` is not empty and one is available somewhere, a residual equal to the time minus the tick's time with a tie going to the later tick, and entry *i* answering entry *i*.
- **The error vocabulary:** which fields go with which code, and the closed lists of `rule`, `limit.name` and `field` values, which the schema types only as strings.

## Where this build differs from the approved contract text

The project owner reviewed the first four differences on 2026-12-04 and decided to document what the code does, record the difference here, and keep both the product behaviour and the approved contract unchanged. None changes behaviour. With contract 0.2, difference X3 is replaced by a rule of the contract itself (see below), and X1, X2 and X4 stay. The contract text quoted is from the [approved contract](../aidlc/spaces/default/intents/261130-time-grid-engine/inception/contract-design/contract-summary.md), as amended for 0.2.

### X1: the encoded-request limits apply to the library's encoded path too

- **The contract says:** its limits table gives `request-bytes` and `json-nesting-depth` as applying to the "command line and bridge only", and "The 1 MiB byte cap applies to **encoded** command line and WebAssembly requests only."
- **This build does:** the shared decoder (`timetravel_contract::decode_request` and `decode_any_request`, in `crates/timetravel-contract/src/decode.rs`) enforces both limits on every encoded request. So the library's `timetravel_engine::api::answer_encoded` and `answer_any_encoded` also refuse a request over 1,048,576 bytes or nested deeper than 64 levels. A typed Rust request is subject to neither, as the contract says.
- **This reference states:** both limits apply to every encoded (JSON) request, through the command line tool, the bridge and the library's encoded paths (`answer_encoded`, `answer_any_encoded`, `decode_request`, `decode_any_request`), and never to a typed request.

### X2: a WebAssembly start failure is reported by the host

- **The contract says (C3):** "If the WebAssembly module cannot load or start, the bridge reports `internal-failure` (rule `wasm-start-failure`) in the same error shape."
- **This build does:** a module that did not start cannot answer, so `handleRequest` never returns that document; starting the module rejects or throws in the host. TimeTravel's viewer builds the document itself, and its agreed text is `timetravel_bridge::start_failure_document()`.
- **This reference states:** starting the module can fail, and your host then has no outcome document unless it builds one. The exact document the viewer shows is printed under [Failures](#failures), so a host can show the same.

### X3 (replaced in 0.2): every error carries version 0.1

- **The 0.1 contract said:** an error's `version` is "the requested version when it is supported; otherwise (missing, malformed or unsupported) it is the **highest supported version**". A 0.1 build wrote `"0.1"` on every error (the error constructors wrote `CURRENT_VERSION`), which agreed with the text while `"0.1"` was the only supported version.
- **Contract 0.2 replaces the difference with a rule:** the amended contract says what this build does. An error found after the decoder has identified a supported version carries that version; an error found before that carries `"0.1"`, and so does every error built outside a decoded request (see [Version negotiation](#version-negotiation)). `CURRENT_VERSION` keeps the value `"0.1"` for that role, and a separate constant, `LATEST_VERSION`, names the latest version (`"0.2"` in the 0.2 build, `"0.3"` since contract 0.3). The rule is not the old "highest supported version" either: a malformed or unsupported version is still answered with `"0.1"`, not the latest. A release that stops supporting 0.1 must restate it.
- **Effect:** the only recorded response that changed in 0.2 is [`fixtures/raw/version-99-0.json`](../fixtures/raw/version-99-0.json), whose supported-version list was then `["0.1","0.2"]` and whose message ended `Supported versions: 0.1, 0.2.`; its envelope `version` stays `"0.1"`. **Contract 0.3 changes the same file again, and it is still the only existing fixture that changes:** the list is now `["0.1","0.2","0.3"]` and the message ends `Supported versions: 0.1, 0.2, 0.3.` Every other 0.1 and 0.2 answer is byte-identical to the frozen records (`fixtures/compat/outcomes-0-1.tsv` and `outcomes-0-2.tsv`).

### X4: `requestedVersion` is present on two errors only

- **The contract says:** in its YAML error schema, the comment on `requestedVersion` reads "present when the requested version can be read as a string". Read alone, that covers every error of a request whose version is a string. The contract's error table is narrower: `invalid-field` carries `requestedVersion` "when the fault is in the version and it can be read as a string", and `unsupported-version` carries `requestedVersion` and `supportedVersions`.
- **This build does:** what the error table says. Only two errors carry `requestedVersion`: `invalid-field` with the rule `version-format`, and `unsupported-version`. The error constructors in `crates/timetravel-contract/src/messages.rs` set it on those two only. The expected error of [`fixtures/raw/invalid-tempo-text-abc.json`](../fixtures/raw/invalid-tempo-text-abc.json), a request with version `"0.1"`, has none. A missing version (`required`) or a version that is not a string (`wrong-type`) carries none either, which agrees with the table's "can be read as a string".
- **This reference states:** `requestedVersion` is present on the `version-format` and `unsupported-version` errors only. The approved contract and the runtime are unchanged.
