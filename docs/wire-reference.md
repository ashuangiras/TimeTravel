# TimeTravel wire reference: contract versions 0.1 and 0.2

This is the one reference for the messages of TimeTravel contract versions 0.1 and 0.2: the request, the result and the error that the `timetravel` command line tool and the WebAssembly bridge exchange. Version 0.1 has one operation, the grid. Version 0.2 keeps it unchanged and adds two more, `resolve` (musical coordinates to exact times) and `reexpress` (times at other sample rates), with an `operation` field to name them. The Rust library reads the same requests on its encoded paths (`timetravel_engine::api::answer_encoded` for the grid, `answer_any_encoded` for any operation); its typed path takes the same request as Rust values, described in the [integration guide](api.md).

It describes what this build does. Where the [approved contract](../aidlc/spaces/default/intents/261130-time-grid-engine/inception/contract-design/contract-summary.md) says something else, the difference is recorded in [Where this build differs from the approved contract text](#where-this-build-differs-from-the-approved-contract-text); none of the recorded differences changes behaviour. Sections and rows marked **from 0.2** apply to a request that names version `0.2`; everything else is unchanged from 0.1.

## Contents

- [Encoding rules](#encoding-rules)
- [The request](#the-request)
- [Operations (from 0.2)](#operations-from-02)
- [How a request is checked](#how-a-request-is-checked)
- [Version negotiation](#version-negotiation)
- [The result](#the-result)
- [The results of `resolve` and `reexpress` (from 0.2)](#the-results-of-resolve-and-reexpress-from-02)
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
- **Exact numbers.** No exact value is a JSON decimal. Every frame address, frame count, and fraction numerator and denominator is a **canonical decimal string**: base 10, no sign, no leading zeros, `"0"` for zero. JSON integers are used only for small bounded fields: bar, span and division numbers, sample rates, and the whole-number fields of a request. Read the strings as exact integers (for example with `BigInt` in JavaScript), never as floating-point numbers. **From 0.2** the same spelling is required of the exact integers a request carries (a frame, and each fraction numerator and denominator in `points`): another spelling (`"01"`, `"-1"`, `"+1"`) is `invalid-field` with the rule `decimal-text`, and a value that is not a string is `wrong-type`.
- **Fractions.** A fraction is `{"numerator": "...", "denominator": "..."}` in lowest terms, with a positive denominator, and `0/1` for zero. **From 0.2** a fraction in a request need not be in lowest terms: `2/14` is accepted and read as `1/7`, and every fraction in a result is returned reduced. Its denominator must still be 1 or more.
- **Magnitude.** No normalized exact integer on the wire is above 2^127 − 1 (170141183460469231731687303715884105727). A required exact result above it is `unrepresentable-value`. No grid request within the documented limits reaches it. **From 0.2** a `resolve` or `reexpress` request can: a request component written above the bound is refused at its own field path (even when the fraction would reduce to a value that fits), and a point whose reduced output needs a component above it is refused with `field` naming the point. Results are never rounded to fit, and a wide intermediate alone never refuses a point whose reduced outputs fit.
- **Frames.** A frame is a sample frame: one time step of the audio across all its channels (one sample per channel at the same instant), so a sample rate of 48 kHz is 48,000 frames a second whatever the number of channels.
- **Frame positions.** A point in time is `{"frame": "...", "remainder": <fraction>}`, meaning `frame + remainder` frames from the origin. `frame` is the floor (the last whole frame at or before the point) and `remainder` is at least 0 and less than 1. The origin is bar 1, beat 1: frame 0, time 0.
- **Version.** One string, `major.minor`: `"0.1"` or `"0.2"`.

## The request

One JSON object. An example, the one-bar request of [`fixtures/grid/one-bar-divisions-5-6.json`](../fixtures/grid/one-bar-divisions-5-6.json):

```json
{"version":"0.1","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":1,"divisions":[5,6]}
```

This section is the grid request, the only request of version 0.1. A 0.2 request is the same document with the version `"0.2"` and, optionally, `"operation":"grid"`; its answer is the same document with `"version":"0.2"`. The other two operations are described under [Operations (from 0.2)](#operations-from-02).

### Fields

The fields in their fixed checking order. A failure is `invalid-field` with the rule named, or `limit-exceeded` with the limit named (see [Limits](#limits)).

| Field | JSON type | Required | Meaning and allowed values | Refused with |
|-------|-----------|----------|----------------------------|--------------|
| `version` | string | yes | The contract version, `major.minor`. `"0.1"` and `"0.2"` are the supported versions. | `required`, `wrong-type`, `version-format`; or `unsupported-version` |
| `operation` | string | no, **from 0.2 only**, default `grid` | The operation: `grid`, `resolve` or `reexpress`. Checked straight after the version (step 3b). **In a 0.1 request this field does not exist**: it is an unknown field there, even as `"grid"`. | `wrong-type` (not a string, `null` included), `allowed-value`; in a 0.1 request `unknown-field` |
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

A time *t* from 0 up to, but not including, the start of bar 1,010,001 has exactly one coordinate: its bar is ⌊*t* ÷ B⌋ + 1; its span is the one whose half-open interval [start, end) in that bar holds *t*; its fraction is (*t* − start) ÷ length. A time on a span or bar boundary belongs to the later span, with fraction `0/1`, as a tick does, and `resolve` maps the coordinate back to *t* exactly. **No 0.2 operation returns the coordinate of a time.** The shared inverse fixtures [`fixtures/inverse/`](../fixtures/inverse/) (three files, 20 coordinate-and-time pairs) pin the correspondence in both directions: in 0.2 each coordinate is resolved through the library, the command line tool and the bridge and must give the pair's `time` and `elapsedSeconds` exactly; the operation that locates a time is planned for a later version, which must reproduce the same pairs unchanged.

## How a request is checked

A request is checked in one fixed order, and the first problem ends it with exactly one error, so the same bad request always gets the same error. No partial result is ever returned.

1. **Size.** More than 1,048,576 bytes of UTF-8 is `limit-exceeded`, limit `request-bytes`. Exactly 1,048,576 bytes is accepted.
2. **Document**, in this order: no bytes is `empty-input`; bytes that are not UTF-8 are `not-utf-8`; text that is not one valid JSON document (anything after the document included) is `not-json`; valid JSON nested more than 64 levels deep is `limit-exceeded`, limit `json-nesting-depth`; an object that repeats a key, at any depth, is `duplicate-key`; a root value that is not an object is `not-an-object`. These are all `malformed-request`, except the depth limit. One narrow case: a string holding an unpaired `\u` surrogate escape, such as `"\ud800"`, cannot be text and is `not-json`.
3. **Version:** `required`, `wrong-type`, `version-format`, then `unsupported-version` (see [Version negotiation](#version-negotiation)).
   - **3b. Operation (from 0.2).** In a 0.2 request `operation` is optional and defaults to `grid`. A value that is not a string, `null` included, is `invalid-field` (field `operation`, rule `wrong-type`); a string other than `grid`, `resolve` and `reexpress` is `invalid-field` (rule `allowed-value`). In a 0.1 request this step does not run, and `operation` is an unknown field at step 4, even as `"grid"`, so every answer to a 0.1 request stays what it was.
4. **Unknown fields:** the root first, in document order, then `tempo`, then `meter`. From 0.2 the fields that are defined depend on the operation (see [Operations](#operations-from-02)), and then come the entries of `points` that are objects, in order, each followed by its nested objects (`fraction`; or `coordinate`, its `fraction`, then `remainder`).
5. **Shape of each field**, in the fixed order of the [field table](#fields): `required`, `wrong-type`, and for integer fields `whole-number`. From 0.2 the order continues after `sampleRate` with the operation's own fields: for `resolve`, `points` and each entry (`bar`, `span`, `fraction.numerator`, `fraction.denominator`), then `divisions` and each entry, then `frameRounding`; for `reexpress`, `points` and each entry, then `sampleRates` and each entry, then `frameRounding`. A `reexpress` entry must first have exactly one form (`item-form`); then come the parts of its form in order (`coordinate.bar`, `coordinate.span`, `coordinate.fraction.numerator`, `coordinate.fraction.denominator`; or `frame`, `remainder.numerator`, `remainder.denominator`). An exact integer string that is not canonical decimal text is `decimal-text`.
6. **Field values**, in the same order, with the rules and limits of the field table. Within a field: the tempo text, then its whole digits, its decimal digits, then zero; every beat grouping entry, then the sum; the number of divisions, then each entry. From 0.2, for `points`: more than 10,000 entries is `limit-exceeded` (`points-per-request`), checked before any entry; then each entry in order, and within it its parts in order (bar, span, then the fraction's numerator, denominator, then its range). For `sampleRates`: an empty list is `allowed-range`, more than 8 entries `limit-exceeded` (`sample-rates-per-request`), checked before the entries; then each entry in order.
7. **Derived values and result size.** An exact result above 2^127 − 1 is `unrepresentable-value`; a request that would produce more than 200,000 positions is `limit-exceeded`, limit `positions`, decided before any position is built. From 0.2, in `resolve` and `reexpress`, the points are answered one by one in request order: a point whose reduced output needs a component above 2^127 − 1 is `unrepresentable-value` with `field` naming the point (`points[1]`). The `positions` limit does not apply to them.

**All or nothing.** Each step runs over every point before the next step starts, because the shared decoder (steps 1 to 5) answers before the engine (steps 6 and 7). A shape fault in `points[2]` (for example a fraction written `"01"`) is therefore reported before a value fault in `points[1]` (for example a span out of range); within one step the lowest index is reported ([`resolve-shape-before-value`](../fixtures/raw/resolve-shape-before-value.json) and [`resolve-first-failing-point`](../fixtures/raw/resolve-first-failing-point.json)). A request component above 2^127 − 1 is refused at its own field path as written, even when its fraction would reduce to a value that fits.

Steps 1 to 5 are the shared decoder, which the command line tool, the bridge and the library's encoded paths all use. A typed Rust request has no encoded form: its version is checked first (`version-format`, `unsupported-version`) and then it runs from step 6. The typed and the JSON paths therefore share the semantic validation: the version, each field's value in the fixed order (step 6), and the derived values and the result size (step 7). The decoder's other checks are input checks that a typed request cannot fail: the size, an empty input, UTF-8, JSON syntax and nesting, repeated keys, the root object, unknown and missing fields, JSON types, and integer spelling (steps 1, 2, 4 and 5, and `required` and `wrong-type` for the version).

## Version negotiation

A request names one exact version; there is no "latest". This build supports `"0.1"` and `"0.2"`.

- A missing version is `invalid-field` (`required`), and one that is not a string is `wrong-type`.
- A string that is not `major.minor` (`"99"`, `"v1"`) is `invalid-field` with the rule `version-format` and `requestedVersion`:

  ```json
  {"kind":"error","version":"0.1","requestedVersion":"99","code":"invalid-field","field":"version","rule":"version-format","message":"The version must be written as major.minor, such as 0.1."}
  ```

- A well-formed version that is not supported (`"99.0"`) is `unsupported-version`, which lists the supported versions ([`fixtures/raw/version-99-0.json`](../fixtures/raw/version-99-0.json)):

  ```json
  {"kind":"error","version":"0.1","requestedVersion":"99.0","code":"unsupported-version","message":"Contract version 99.0 is not supported. Supported versions: 0.1, 0.2.","supportedVersions":["0.1","0.2"]}
  ```

A result carries the version of the request it answers. **The version of an error** follows one rule (it replaces the recorded difference X3):

- An error found **after** the decoder has identified the request's version (present, a string, written `major.minor` and supported) carries that version, `"0.1"` or `"0.2"`. That includes every error of a 0.2 request from step 3b on (an unknown `operation`, an unknown field, a bad shape, a limit, a value, a derived value), for the grid too ([`grid-0-2-error-carries-0-2`](../fixtures/raw/grid-0-2-error-carries-0-2.json)).
- An error found **before** that carries `"0.1"`: the size, the document (`empty-input`, `not-utf-8`, `not-json`, `json-nesting-depth`, `duplicate-key`, `not-an-object`) and the version's own faults (`required`, `wrong-type`, `version-format`, `unsupported-version`). So does every error built outside a decoded request: a command line argument, a read or write failure, a caught panic, the WebAssembly start failure and the encoder's fallback text. Each of them uses only 0.1 vocabulary. A release that stops supporting 0.1 must restate this rule.

How versions change, by the contract's rules:

- An additive change, such as a new optional field, raises the minor number. Request fields stay strict: a request may use a new field only under the version that defines it (`operation`, `points` and `sampleRates` exist from 0.2).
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

## The error

An error is a JSON object with `kind` `"error"`:

| Field | Present | Meaning |
|-------|---------|---------|
| `version` | always | The request's version when the decoder had identified it as a supported one (`"0.1"` or `"0.2"`); otherwise `"0.1"` (see [Version negotiation](#version-negotiation)) |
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
| `invalid-field` | `field`, `rule`; `requestedVersion` for `version-format` | `required`, `wrong-type`, `unknown-field`, `whole-number`, `version-format`, `positive-whole-number`, `tempo-text`, `greater-than-zero`, `allowed-value`, `allowed-range`, `grouping-sum`; from 0.2 also `decimal-text`, `item-form` | 2 |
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
| | `allowed-value` | The value is not one of the allowed values (`tempo.note`, `meter.denominator`, `frameRounding`; from 0.2 also `operation`) |
| | `allowed-range` | The meter numerator is outside 1 to 32; from 0.2 also a coordinate's span above the number of beat spans, a fraction or remainder that is not below 1, and an empty `sampleRates` |
| | `grouping-sum` | The beat grouping is empty or does not add up to the numerator |
| | `decimal-text` | From 0.2: an exact integer in a request is not canonical decimal text (digits only, no sign, no leading zeros, `0` for zero) |
| | `item-form` | From 0.2: a `reexpress` point has neither or both of `coordinate` and `frame`, or a `remainder` without `frame` |
| `unrepresentable-value` | `exact-value-bound` | An exact result is beyond 2^127 − 1; from 0.2 also an exact integer component of a request, as written |
| `not-yet-supported` | `first-slice-subset` | Reserved; never returned by this build |
| `internal-failure` | `engine-failure` | The engine, or the command line tool's input or output, failed |
| | `wasm-start-failure` | The WebAssembly module could not load or start |

### Field paths

`version`, `tempo`, `tempo.value`, `tempo.note`, `tempo.dotted`, `meter`, `meter.numerator`, `meter.denominator`, `beatGrouping`, `beatGrouping[0]` (entries count from 0), `sampleRate`, `startBar`, `barCount`, `divisions`, `divisions[0]`, `frameRounding`, and for an unknown field its own path, such as `bogus` or `tempo.bogus`.

From 0.2 also `operation`; `points`, `points[0]` (entries count from 0) and the parts of an entry: in `resolve`, `points[0].bar`, `points[0].span`, `points[0].fraction`, `points[0].fraction.numerator` and `points[0].fraction.denominator`; in `reexpress`, `points[0].coordinate` and the same parts below it (`points[0].coordinate.bar` and so on), `points[0].frame`, `points[0].remainder`, `points[0].remainder.numerator` and `points[0].remainder.denominator`; and `sampleRates`, `sampleRates[0]`. An unknown field inside a point has its own path (`points[0].late`).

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
| `points-per-request` | 10,000 | From 0.2: the entries of `points` in a `resolve` or `reexpress` request, counted as supplied, before any entry is read | Every request, typed or encoded |
| `bar-number` | 1,010,000 | From 0.2: the bar of a coordinate in a request. It is where the largest grid range ends (a start bar of 1,000,000 plus 10,000 bars), so a coordinate can name the end of it | Every request, typed or encoded |
| `sample-rates-per-request` | 8 | From 0.2: the entries of `sampleRates` in a `reexpress` request, counted as supplied, before any entry is read | Every request, typed or encoded |
| `exact-integer-magnitude` | 2^127 − 1 | A normalized exact integer component; beyond it is `unrepresentable-value`, not `limit-exceeded`. From 0.2 also each exact integer component of a request, as written | Every request; no grid request within the other limits reaches it, a `resolve` or `reexpress` request can |

There is no separate limit on `startBar` plus `barCount`: the largest grid request ends before bar 1,010,000. The byte cap does not apply to results; see [Result sizes](#result-sizes). For long points the byte cap binds before `points-per-request`: 10,000 points fit under 1,048,576 bytes only when they average at most 103 bytes, and with every component written at 39 digits at most 7,036 `resolve` coordinates, 6,392 `reexpress` coordinates or 5,956 frame positions fit (computed).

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

The tool answers a request of any operation: it calls `answer_any_encoded`, so a 0.1 request is a grid request and gets exactly the line, the exit status and the empty standard error it always did, and a 0.2 request gets the result of its operation (`grid-result`, `resolve-result` or `reexpress-result`) as one line. The one-bar request writes one line to standard output that begins with the range, frames 0 to 96,000; its first nonzero ticks are frame 4,000 (1/6) and frame 4,800 (1/5). The same request with the tempo `abc` writes the [tempo `abc` error](#error-examples) to standard error and exits 2, and any argument gives the `unexpected-argument` error:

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

## The WebAssembly bridge

The bridge is the crate `timetravel-bridge` compiled to `wasm32-unknown-unknown` as its own WebAssembly module, separate from the viewer's. It has one export:

- `handleRequest(text)`: the request as a string in, the outcome document as a string out. The UTF-8 length of the string is checked against the 1,048,576-byte cap, then the request is answered exactly as the command line tool answers it, whatever its operation (`grid`, `resolve` or `reexpress`). Read the document with `JSON.parse` and tell a result from an error by `kind`: `grid-result`, `resolve-result`, `reexpress-result` or `error`. A refused request is an ordinary return value, not an exception.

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

## The schema files

Four JSON Schema files (draft-07): two for version 0.1, which are not changed, and two for version 0.2.

- [`docs/schema/grid-request-0.1.schema.json`](schema/grid-request-0.1.schema.json): one 0.1 request.
- [`docs/schema/outcome-0.1.schema.json`](schema/outcome-0.1.schema.json): one outcome of a 0.1 request, `oneOf` a result or an error, told apart by `kind`.
- [`docs/schema/request-0.2.schema.json`](schema/request-0.2.schema.json): one 0.2 request, `oneOf` the grid, `resolve` and `reexpress` requests (the grid request has the optional `operation`).
- [`docs/schema/outcome-0.2.schema.json`](schema/outcome-0.2.schema.json): one outcome, `oneOf` a `grid-result`, a `resolve-result`, a `reexpress-result` or an error, told apart by `kind`. It accepts every outcome of a 0.1 request too.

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

## What the schemas cannot express

A schema judges one parsed JSON value and reports every problem it finds. These rules are TimeTravel's alone:

- **Below the document.** A schema sees a document only after it has been read: the byte cap `request-bytes`, `empty-input`, `not-utf-8`, `not-json` and the nesting limit `json-nesting-depth` come first. A repeated key (`duplicate-key`) usually disappears while the JSON is read, because most JSON readers keep one of the values silently; the schema then judges what is left.
- **Integer spelling.** Draft-07 counts `1.0` and `1e0` as integers; TimeTravel refuses them (`whole-number`). Many JSON readers, `JSON.parse` among them, also round integers above 2^53, while TimeTravel reads every integer exactly: `99999999999999999999999` in `sampleRate` is refused with `sample-rate`.
- **The input limits.** They are kept as `x-limit` annotations, because a value beyond one is `limit-exceeded`, not `invalid-field`: `tempo-whole-digits` and `tempo-decimal-digits` (the digits counted as written, so `0000000120` is refused), `sample-rate` (also for each target rate), `start-bar`, `bar-count`, `division`, `divisions-per-request` (the entries counted before duplicates are removed) and, from 0.2, `points-per-request`, `bar-number` and `sample-rates-per-request` (the entries counted as supplied).
- **Rules over several values or exact arithmetic:** `grouping-sum`, `greater-than-zero` (a tempo that reads as zero, such as `0` or `0.000`), the result size `positions`, and `unrepresentable-value` (`exact-value-bound`). From 0.2 also: a coordinate's `span` above the number of `beatGrouping` entries, a fraction or remainder that is not below 1, a denominator of 0 (the schema's pattern accepts `"0"`), a request component above 2^127 − 1 (the pattern accepts any number of digits), and a point whose reduced output is beyond the bound.
- **The supported version.** The schema checks the `major.minor` form only; `"99.0"` passes it and is `unsupported-version`. The 0.2 request schema does not tie `operation` to version 0.2 either: `"version":"0.1"` with `"operation":"grid"` passes it, and is `unknown-field` in TimeTravel. Use the 0.1 request schema for a 0.1 request.
- **The check order.** TimeTravel returns exactly one error, the first in its fixed order; a schema reports all problems at once, in no order. In particular all points are judged shape first, then value ([How a request is checked](#how-a-request-is-checked)).
- **Result invariants:** fractions in lowest terms with a positive denominator; remainders and span fractions below 1; no component above 2^127 − 1; positions unique and in ascending exact order; `frames` is `[frame]` exactly when the remainder is `0/1` and otherwise `[frame, frame + 1]`; `nearestFrame` on every position and boundary point or on none (and, in a `reexpress` result, on every rate entry or on none); `divisions` ascending; unavailable spans ordered by division, then span; `frameCount` equal to `endFrameExclusive` minus `firstFrame`; in a `resolve` or `reexpress` result, entry *i* answering entry *i* of the request, with `atRates[j]` carrying `sampleRates[j]`.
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
- **Contract 0.2 replaces the difference with a rule:** the amended contract says what this build does. An error found after the decoder has identified a supported version carries that version; an error found before that carries `"0.1"`, and so does every error built outside a decoded request (see [Version negotiation](#version-negotiation)). `CURRENT_VERSION` keeps the value `"0.1"` for that role, and a separate constant, `LATEST_VERSION`, names `"0.2"`. The rule is not the old "highest supported version" either: a malformed or unsupported version is still answered with `"0.1"`, not `"0.2"`. A release that stops supporting 0.1 must restate it.
- **Effect:** the only recorded response that changed is [`fixtures/raw/version-99-0.json`](../fixtures/raw/version-99-0.json), whose supported-version list is now `["0.1","0.2"]` and whose message now ends `Supported versions: 0.1, 0.2.`; its envelope `version` stays `"0.1"`. Every other 0.1 answer is byte-identical to the frozen 0.1 record.

### X4: `requestedVersion` is present on two errors only

- **The contract says:** in its YAML error schema, the comment on `requestedVersion` reads "present when the requested version can be read as a string". Read alone, that covers every error of a request whose version is a string. The contract's error table is narrower: `invalid-field` carries `requestedVersion` "when the fault is in the version and it can be read as a string", and `unsupported-version` carries `requestedVersion` and `supportedVersions`.
- **This build does:** what the error table says. Only two errors carry `requestedVersion`: `invalid-field` with the rule `version-format`, and `unsupported-version`. The error constructors in `crates/timetravel-contract/src/messages.rs` set it on those two only. The expected error of [`fixtures/raw/invalid-tempo-text-abc.json`](../fixtures/raw/invalid-tempo-text-abc.json), a request with version `"0.1"`, has none. A missing version (`required`) or a version that is not a string (`wrong-type`) carries none either, which agrees with the table's "can be read as a string".
- **This reference states:** `requestedVersion` is present on the `version-format` and `unsupported-version` errors only. The approved contract and the runtime are unchanged.
