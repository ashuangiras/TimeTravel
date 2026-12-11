# TimeTravel wire reference: contract versions 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7 and 0.8

This is the one reference for the messages of TimeTravel contract versions 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7 and 0.8: the request, the result and the error that the `timetravel` command line tool and the WebAssembly bridge exchange. Version 0.1 has one operation, the grid. Version 0.2 keeps it unchanged and adds two more, `resolve` (musical coordinates to exact times) and `reexpress` (times at other sample rates), with an `operation` field to name them. Version 0.3 keeps those three and adds two more, `locate` (times to musical coordinates, with optional quantization to the nearest tick) and `offset` (a coordinate moved by a signed duration). Version 0.4 keeps those five and adds five more: `window` (the grid's ticks inside a half-open range of whole frames), `count` (how many ticks that range holds, without building them), `phase` (the cycle index and exact phase of an instant), `unphase` (its exact inverse) and `coincidence` (where cycles that share an anchor meet, and their period). Version 0.5 keeps all ten operations and changes one thing: `tempo.value` may also be an exact ratio `p/q` such as `400/3` (see [Tempo text](#tempo-text)). Version 0.6 keeps all ten operations and both tempo forms and lets positions lie before bar 1, beat 1: bars 0 and below exist down to bar −999, and frames, seconds and bar numbers may be negative (see [Positions before bar 1](#positions-before-bar-1-from-06)). Version 0.7 keeps all ten operations and adds one optional request member, `changes`: a list of tempo, meter and beat-grouping definitions that each take effect at the start of a bar, so the tempo or the meter can change part-way through the timeline (see [Tempo and meter maps](#tempo-and-meter-maps-from-07)). Version 0.8 keeps all of that and adds two operations, `pulses` (the instants of a regular train of pulses inside a half-open range of whole frames) and `pulse-count` (how many there are, without building them); it has twelve operations in all (see [Pulse trains](#pulse-trains-from-08)). The Rust library reads the same requests on its encoded paths (`timetravel_engine::api::answer_encoded` for the grid, `answer_any_encoded` for any operation); its typed path takes the same request as Rust values, described in the [integration guide](api.md).

It describes what this build does. Where the [approved contract](../aidlc/spaces/default/intents/261130-time-grid-engine/inception/contract-design/contract-summary.md) says something else, the difference is recorded in [Where this build differs from the approved contract text](#where-this-build-differs-from-the-approved-contract-text); none of the recorded differences changes behaviour. Sections and rows marked **from 0.2** apply to a request that names version `0.2` or later, those marked **from 0.3** to a request that names version `0.3` or later, those marked **from 0.4** to a request that names version `0.4` or later, those marked **from 0.5** to a request that names version `0.5` or later, those marked **from 0.6** to a request that names version `0.6` or later, those marked **from 0.7** to a request that names version `0.7` or later, and those marked **from 0.8** to a request that names version `0.8`; everything else is unchanged from 0.1. A statement about a bar below 1, a sign or a time before the origin that carries no mark is the rule of 0.1 to 0.5 and is amended for 0.6 by [Positions before bar 1](#positions-before-bar-1-from-06). A statement about "the" tempo, meter, beat grouping or bar length of a request is the rule of a request with no `changes`, and is generalised for 0.7 by [Tempo and meter maps](#tempo-and-meter-maps-from-07). The design record of 0.4 is the approved [contract 0.4 proposal](proposals/contract-0.4.md) (revision 3), and that of 0.3 the accepted [contract 0.3 proposal](proposals/contract-0.3.md); the design record of 0.5 is the approved contract design of the Tier 2 intent (`aidlc/spaces/default/intents/261208-tier2-time-structure/inception/contract-design/contract-summary.md`), and that of 0.6 is its [contract 0.6 proposal](../aidlc/spaces/default/intents/261208-pre-roll-signed-0-6/construction/code-generation/contract-proposal.md); the design record of 0.7 is its [contract 0.7 proposal](../aidlc/spaces/default/intents/261209-tempo-meter-maps/construction/code-generation/contract-proposal.md); the design record of 0.8 is the approved [contract 0.8 design](../aidlc/spaces/default/intents/261209-pulse-trains-a2/inception/contract-design/contract-summary.md). The wording of the 0.4 error messages that the contract does not spell out is the wording of the committed raw-input fixtures, recorded in [`fixtures/derivation/MESSAGES.md`](../fixtures/derivation/MESSAGES.md).

## Contents

- [Encoding rules](#encoding-rules)
- [The request](#the-request)
- [Operations (from 0.2)](#operations-from-02)
- [Operations (from 0.3)](#operations-from-03)
- [Operations (from 0.4)](#operations-from-04)
- [Positions before bar 1 (from 0.6)](#positions-before-bar-1-from-06)
- [Tempo and meter maps (from 0.7)](#tempo-and-meter-maps-from-07)
- [Pulse trains (from 0.8)](#pulse-trains-from-08)
- [How a request is checked](#how-a-request-is-checked)
- [Version negotiation](#version-negotiation)
- [The result](#the-result)
- [The results of `resolve` and `reexpress` (from 0.2)](#the-results-of-resolve-and-reexpress-from-02)
- [The results of `locate` and `offset` (from 0.3)](#the-results-of-locate-and-offset-from-03)
- [The results of the 0.4 operations](#the-results-of-the-04-operations)
- [The results of `pulses` and `pulse-count` (from 0.8)](#the-results-of-pulses-and-pulse-count-from-08)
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
- **Exact numbers.** No exact value is a JSON decimal. Every frame address, frame count, and fraction numerator and denominator is a **canonical decimal string**: base 10, no leading zeros, `"0"` for zero, and no sign except where a signed value is named below. JSON integers are used only for small bounded fields: bar (from 0.6 it may be 0 or negative), span and division numbers, sample rates, and the whole-number fields of a request. Read the strings as exact integers (for example with `BigInt` in JavaScript), never as floating-point numbers. **From 0.2** the same spelling is required of the exact integers a request carries (a frame, and each fraction numerator and denominator in `points`): another spelling (`"01"`, `"-1"`, `"+1"`) is `invalid-field` with the rule `decimal-text`, and a value that is not a string is `wrong-type`. **From 0.3** one numerator may carry a sign: the numerator of an `offset` amount and of a `locate` residual is the same decimal text with an optional leading `-` (see [Signed fractions](#signed-fractions-from-03)). **From 0.4** the cycle index of an `unphase` item and of a `phase` point is the same signed text, a cycle length's amount and an `unphase` phase are unsigned fractions (a sign is `decimal-text`), and the `count` of a `count` result is canonical decimal text. **From 0.6** a time before the origin is written with a sign: a frame, a window bound and the numerator of `seconds` in a request, and the frames, `nearestFrame`, range and window bounds and `elapsedSeconds` numerators of a result, are the same signed text (`"-3"` is valid there; see [Positions before bar 1](#positions-before-bar-1-from-06)), while a `remainder`, a `fraction`, a denominator and a count stay unsigned.
- **Fractions.** A fraction is `{"numerator": "...", "denominator": "..."}` in lowest terms, with a positive denominator, and `0/1` for zero. **From 0.2** a fraction in a request need not be in lowest terms: `2/14` is accepted and read as `1/7`, and every fraction in a result is returned reduced. Its denominator must still be 1 or more.
- **Magnitude.** No normalized exact integer on the wire is above 2^127 − 1 (170141183460469231731687303715884105727) in magnitude; from 0.6 a negative value is bounded the same way (−(2^127 − 1) is the lowest written value). A required exact result above it is `unrepresentable-value`. No grid request within the documented limits reaches it. **From 0.2** a `resolve` or `reexpress` request can: a request component written above the bound is refused at its own field path (even when the fraction would reduce to a value that fits), and a point whose reduced output needs a component above it is refused with `field` naming the point. Results are never rounded to fit, and a wide intermediate alone never refuses a point whose reduced outputs fit.
- **Frames.** A frame is a sample frame: one time step of the audio across all its channels (one sample per channel at the same instant), so a sample rate of 48 kHz is 48,000 frames a second whatever the number of channels.
- **Frame positions.** A point in time is `{"frame": "...", "remainder": <fraction>}`, meaning `frame + remainder` frames from the origin. `frame` is the floor (the last whole frame at or before the point) and `remainder` is at least 0 and less than 1. The origin is bar 1, beat 1: frame 0, time 0. **From 0.6** a point may lie before the origin: `frame` is then negative, still the floor (the last whole frame at or before the point), and `remainder` is still at least 0 and less than 1, so −3,428 4/7 frames is `{"frame": "-3429", "remainder": 3/7}`.
- **Version.** One string, `major.minor`: `"0.1"`, `"0.2"`, `"0.3"`, `"0.4"`, `"0.5"`, `"0.6"`, `"0.7"` or `"0.8"`.

## The request

One JSON object. An example, the one-bar request of [`fixtures/grid/one-bar-divisions-5-6.json`](../fixtures/grid/one-bar-divisions-5-6.json):

```json
{"version":"0.1","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":1,"divisions":[5,6]}
```

This section is the grid request, the only request of version 0.1. A 0.2 request is the same document with the version `"0.2"` and, optionally, `"operation":"grid"`; its answer is the same document with `"version":"0.2"`. The same holds for `"0.3"` and `"0.4"`: a 0.3 or 0.4 grid request is the 0.1 document with that version, and its answer is the 0.1 document with that `"version"` and nothing else changed. A 0.5 grid request is the same too, except that its tempo may be a ratio, and a 0.6 grid request also accepts a `startBar` of −999 to 0 (answers for `startBar` 1 and above are the 0.1 answers with the version swapped), and a 0.7 grid request may also carry `changes` (a request without it, or with `[]`, is answered as at 0.6 with the version swapped). The other operations are described under [Operations (from 0.2)](#operations-from-02), [Operations (from 0.3)](#operations-from-03) and [Operations (from 0.4)](#operations-from-04).

### Fields

The fields in their fixed checking order. A failure is `invalid-field` with the rule named, or `limit-exceeded` with the limit named (see [Limits](#limits)).

| Field | JSON type | Required | Meaning and allowed values | Refused with |
|-------|-----------|----------|----------------------------|--------------|
| `version` | string | yes | The contract version, `major.minor`. `"0.1"`, `"0.2"`, `"0.3"`, `"0.4"`, `"0.5"`, `"0.6"`, `"0.7"` and `"0.8"` are the supported versions. | `required`, `wrong-type`, `version-format`; or `unsupported-version` |
| `operation` | string | no, **from 0.2 only**, default `grid` | The operation: `grid`, `resolve` or `reexpress`; **from 0.3** also `locate` or `offset`; **from 0.4** also `phase`, `unphase`, `coincidence`, `window` or `count`; **from 0.8** also `pulses` or `pulse-count` (the allowed set is the identified version's own, see [Which version defines which operation](#which-version-defines-which-operation)). Checked straight after the version (step 3b). **In a 0.1 request this field does not exist**: it is an unknown field there, even as `"grid"`. | `wrong-type` (not a string, `null` included), `allowed-value`; in a 0.1 request `unknown-field` |
| `tempo.value` | string | yes | Counted notes a minute, as exact decimal text, or **from 0.5** as an exact ratio `p/q` (see [Tempo text](#tempo-text)). | `tempo-text`; **from 0.5** `tempo-ratio-text`, `tempo-ratio-denominator`; `tempo-whole-digits`, `tempo-decimal-digits`; **from 0.5** `tempo-numerator-digits`, `tempo-denominator-digits`; `greater-than-zero` |
| `tempo.note` | string | yes | The counted note: `whole`, `half`, `quarter`, `eighth`, `sixteenth` or `thirty-second`. | `allowed-value` |
| `tempo.dotted` | boolean | no, default `false` | Whether the counted note has one dot: a dotted quarter is worth three eighths. | `wrong-type` |
| `meter.numerator` | integer | yes | Beats in a bar, in notes of the denominator: 1 to 32. | `allowed-range` |
| `meter.denominator` | integer | yes | The note value of a beat: 1, 2, 4, 8, 16 or 32. | `allowed-value` |
| `beatGrouping` | array of integers | yes | The beat spans (beat groups) of every bar, in notes of the denominator: each entry 1 or more, adding up to the numerator. `[1, 1, 1, 1]` is 4/4 as four beats; `[3, 3]` is 6/8 as two dotted-quarter beats; `[2, 2, 3]` is 7/8 grouped 2+2+3. | `positive-whole-number` at `beatGrouping[i]`, then `grouping-sum` (also for an empty list) |
| `sampleRate` | integer | yes | Frames a second (Hz): 1 to 1,000,000. | `positive-whole-number`; `sample-rate` |
| `changes` | array of objects | no, **from 0.7 only**, default none | **From 0.7**, in every operation: at most 256 complete tempo, meter and beat-grouping definitions, each taking effect at the start of a bar of 2 or more (see [Tempo and meter maps](#tempo-and-meter-maps-from-07)). Read straight after `sampleRate`. At 0.1 to 0.6 it is an unknown field. | `wrong-type`, `unknown-field` (0.1 to 0.6); `changes-per-request`; for an entry `required`, `wrong-type`, `whole-number`, `allowed-range`, `bar-number`, `change-order` and the rules of the top-level member of the same name |
| `startBar` | integer | yes | The first bar of the range, counting from 1 (bar 1 starts at frame 0): 1 to 1,000,000. **From 0.6** −999 to 1,000,000: 0 and the negative bars are the bars before bar 1 (see [Positions before bar 1](#positions-before-bar-1-from-06)). | `positive-whole-number` (0.1 to 0.5); `start-bar`; from 0.6 `pre-roll-bars` below −999 |
| `barCount` | integer | yes | The number of bars: 1 to 10,000. | `positive-whole-number`; `bar-count` |
| `divisions` | array of integers | yes, may be empty | Each division splits every beat span into that many equal parts (1 is the span itself). At most 64 entries, counted as supplied; each 1 to 1,000,000. A repeated division is returned once. | `divisions-per-request`; then at `divisions[i]` `positive-whole-number` or `division` |
| `frameRounding` | string | no, default off | `"nearest"` adds the nearest whole frame to every position and ruler boundary (see [Nearest frame](#nearest-frame)). | `allowed-value` |

Any other field, at any depth, is `invalid-field` with the rule `unknown-field` and its own path (`bogus`, `tempo.bogus`). A missing required field is `required`; a value of the wrong JSON type, `null` included, is `wrong-type`.

How long things are: the counted note, dotted or not, lasts `60 × sampleRate / tempo` frames, and the other note values follow from it (a quarter note is a quarter of a whole note, a dotted quarter three eighths). A beat span lasts its `beatGrouping` entry in notes of the meter's denominator, and a bar is the sum of its spans. At 120 quarter-note BPM and 48 kHz a quarter note is 24,000 frames, so a bar of 4/4 is 96,000 frames; at 120 dotted-quarter BPM a dotted quarter is 24,000 frames, so a bar of 6/8 grouped `[3, 3]` is 48,000 frames ([`fixtures/grid/six-eight-3-3-dotted-quarter.json`](../fixtures/grid/six-eight-3-3-dotted-quarter.json)). **From 0.7** these lengths hold within one segment: a request with `changes` has a segment for each definition, and a bar, a note and a beat span are as long as the segment they fall in says (see [Tempo and meter maps](#tempo-and-meter-maps-from-07)).

### Tempo text

The tempo is base-10 digits with an optional decimal point followed by digits, read exactly: `133.3` is exactly 1333/10 and is never converted to a floating-point number. Whitespace, signs, exponents, `.5` and `5.` are refused (`tempo-text`). Leading and trailing zeros are accepted within the digit limits (`0120` is 120 and `120.0` is 120), and the digits are counted as written, before any normalizing: `0000000120` has ten whole digits and is refused (`tempo-whole-digits`). A tempo that reads as zero is refused (`greater-than-zero`); the digit limits are checked first, so `0.0000000` is `tempo-decimal-digits`.

**From 0.5 the value may also be a ratio** `p/q`: two non-empty strings of digits separated by one slash, read exactly (`400/3` is exactly 400/3 counted notes a minute). A text with a slash is a ratio only in a request that names `"0.5"` or later (`"0.5"`, `"0.6"`, `"0.7"` or `"0.8"`); in a request that names 0.1 to 0.4 it is `tempo-text`, as before, with that request's version. A ratio text is checked in this order, and the first failure is the answer: the shape (a sign, a space, a decimal point, an exponent, a second slash or a missing part is `tempo-ratio-text`); more than 12 digits before the slash (`tempo-numerator-digits`) and then more than 7 after it (`tempo-denominator-digits`), counted as written, so `0000000000001/3` has 13 digits and is refused; a denominator that reads as zero (`tempo-ratio-denominator`); a numerator that reads as zero (`greater-than-zero`). The ratio need not be reduced (`800/6` and `0400/3` are `400/3`), and a ratio is not converted to a decimal: `400/3` is not `133.333333`. A decimal text keeps every rule above at 0.5, with the same messages, and the two spellings are different texts: a recorded-response lookup keys on the tempo text as written ([`fixtures/contract-0.5/grid/`](../fixtures/contract-0.5/grid/) holds the spellings of 400/3). The results of a ratio tempo are exact like every other: [`grid-400-3-one-bar-division-7`](../fixtures/contract-0.5/grid/grid-400-3-one-bar-division-7.json) puts the 1/7 tick of the first beat at frame 3,085 with remainder 5/7 (9/140 seconds). `fixtures/contract-0.5/ops/` holds the same ratio in each of the other nine operations, and a pair of bound fixtures for seven of them: for one family of requests at one ratio tempo, the largest that is answered and the next that is refused.

**What the digit limits bound.** The 12 and 7 digit limits bound the *written* tempo. The *reduced* exact outputs keep their own rule: a required exact output above 2^127 − 1 after reduction is `unrepresentable-value`, and a wide intermediate alone never refuses. For a grid request, the largest reduced component over the corner search (extreme tempos, every counted note undotted and dotted, seven meters, four sample rates, bars 1 and 1,010,000) is the frame address at the end of the last bar, about 6.2054 × 10^23 at 12 and 7 digits (the slowest tempo, 1/9,999,999); that is about 2.7 × 10^14 times below 2^127 − 1, so no legal grid request is expected to reach the bound. That is evidence from corner searches and a derivation that is linear in the denominator, not a proof. The other nine operations carry their own exact components, which can already reach the bound as written, so any of them can return `unrepresentable-value` (a required reduced output above the bound, naming the item), at tempos the decimal form could also spell or not. No general factor is claimed for how a ratio moves those thresholds; `fixtures/contract-0.5/ops/bound-*` pins, for seven of them, one family of requests at one ratio tempo (`999999999989/1000003`): the largest that is answered and the next that is refused; it is evidence for that family, not a general threshold. The legal ratio range is from 1/9,999,999 to 999,999,999,999 counted notes a minute; at the fast end a counted note is far shorter than a frame, and a division whose step is under one frame in a span is unavailable and reported as before (`step-shorter-than-one-frame`).

### Whole numbers

An integer field is spelled as an optional minus sign and digits. A token written with a decimal point or an exponent (`1.0`, `1e0`, `4.8e4`) is `whole-number`, whatever its value. A correctly spelled integer of any size is read exactly and reaches its limit check: `99999999999999999999999` in `sampleRate` is `limit-exceeded` with the limit `sample-rate`, never a wrapped or rounded value. A value below 1 where 1 or more is required is `positive-whole-number`.

## Operations (from 0.2)

A 0.2 request may name its operation in `operation`: `grid` (the default when the field is left out), `resolve` or `reexpress`. The timeline fields `tempo`, `meter`, `beatGrouping` and `sampleRate` keep their 0.1 meaning, rules, checking order and errors in every operation. `startBar` and `barCount` belong to `grid` only, and `divisions` to `grid` and `resolve`; a field the operation does not define is `invalid-field` with the rule `unknown-field`, and for `resolve` and `reexpress` the message names the operation (`The request has a field the resolve operation does not define: startBar.`).

Every list in a `resolve` or `reexpress` result answers the request's list entry by entry: entry *i* answers entry *i*, in request order, with repeats kept (a grid's `positions`, by contrast, are shared and sorted). A request is all or nothing: it returns a result for every point, or one error that names the first failing item in the [check order](#how-a-request-is-checked), never a partial result.

### The inputs shared by both operations

**A coordinate** names a musical position and is written as results write it:

| Field | JSON type | Allowed | Refused with |
|-------|-----------|---------|--------------|
| `bar` | integer | 1 to 1,010,000 (the largest grid range ends at the start of bar 1,010,000). **From 0.6** −999 to 1,010,000 (bar 0 and below lie before bar 1) | `positive-whole-number` below 1 (0.2 to 0.5); `limit-exceeded`, limit `pre-roll-bars`, below −999 (0.6); `limit-exceeded`, limit `bar-number`, above |
| `span` | integer | 1 to the number of `beatGrouping` entries | `positive-whole-number` below 1; `allowed-range` above |
| `fraction` | `{"numerator": "…", "denominator": "…"}` | At least 0 and below 1, in any terms (`2/14` reads as `1/7`). Both parts are canonical decimal text. | `decimal-text`, `wrong-type`; `unrepresentable-value` for a part above 2^127 − 1; `positive-whole-number` for a denominator of 0; `allowed-range` for a value of 1 or more |

A coordinate or fraction with another field is `unknown-field` at that field's own path.

**A frame position** (in `reexpress`) is `{"frame": "…", "remainder": {"numerator": "…", "denominator": "…"}}` at the request's `sampleRate`: `frame` is canonical decimal text (signed from 0.6), and `remainder` is optional (default `0/1`) and below 1 (`allowed-range`). No bar is named, so none is checked: a frame position is accepted whatever bar it falls in (from 0.6 that includes a frame before bar 1, and it is not judged against `pre-roll-bars`, only against 2^127 − 1).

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
| 0.3, a string other than the five (`phase`) | `version` `0.3`, `invalid-field`, rule `allowed-value`, field `operation`: "Operation must be one of grid, resolve, reexpress, locate or offset." ([`operation-not-in-0-3`](../fixtures/raw/operation-not-in-0-3.json)). **From 0.4 this row also covers a 0.3 request that names `window`, `count`, `phase`, `unphase` or `coincidence`**, with or without that operation's own fields: the error is unchanged ([`operation-window-in-0-3-request`](../fixtures/raw/operation-window-in-0-3-request.json)) |
| 0.4, a string other than the ten | `version` `0.4`, `invalid-field`, rule `allowed-value`, field `operation`: "Operation must be one of grid, resolve, reexpress, locate, offset, phase, unphase, coincidence, window or count." ([`operation-not-in-0-4`](../fixtures/raw/operation-not-in-0-4.json)). **From 0.8 this row also covers a 0.4, 0.5, 0.6 or 0.7 request that names `pulses` or `pulse-count`**: the message names the request's own set (the same ten names) and does not echo the name, so the answer is byte for byte the answer to any other unknown name ([`pulses-named-at-0-7-is-an-unknown-operation`](../fixtures/contract-0.8/raw/pulses-named-at-0-7-is-an-unknown-operation.json)) |
| 0.8, a string other than the twelve | `version` `0.8`, `invalid-field`, rule `allowed-value`, field `operation`: "Operation must be one of grid, resolve, reexpress, locate, offset, phase, unphase, coincidence, window, count, pulses or pulse-count." |

The 0.4 operations are gated the same way as the earlier ones: a 0.1 request that names one is `unknown-field` ([`operation-count-in-0-1-request`](../fixtures/raw/operation-count-in-0-1-request.json)), a 0.2 request that names one gets the 0.2 message above ([`operation-phase-in-0-2-request`](../fixtures/raw/operation-phase-in-0-2-request.json)), and a 0.3 request gets the five-name message. A 0.4 `grid`, `resolve`, `reexpress`, `locate` or `offset` request is the 0.3 request with the version `"0.4"`, and its answer is the 0.3 document with `"version":"0.4"` and nothing else changed. The new messages exist only for requests that identify as 0.3 or 0.4, so no identified earlier request can reach them. A 0.3 or 0.4 request is new support: the build before it refused every request that named that version as `unsupported-version`, so it is not a compatibility exception.

**The 0.8 operations are gated by the version.** The version decides four things, each by the version the request names: which operations exist, which tempo forms are read (ratio from 0.5), whether positions may lie before bar 1 (from 0.6) and whether `changes` is a member (from 0.7). Version 0.8 has twelve operations and inherits the other three gates from 0.7, so a 0.8 request keeps the ratio tempo, the bars before bar 1 and `changes`; versions 0.1 to 0.7 keep every gate as it was, and their operation sets stay the three, five and ten names above. `pulses` and `pulse-count` exist at `"0.8"` only. A 0.1 request that names one has `operation` as an unknown field (`unknown-field`, as for any operation at 0.1, even as `"grid"`). A 0.2 to 0.7 request that names one is `invalid-field`, rule `allowed-value`, at `operation`, with the message of its own set, **byte for byte the answer to any other unknown name** at that version (the message does not echo the name). A typed Rust request that names an earlier version is refused with the same error as the encoded request. At 0.8 `operation` is still optional, and a request without it is the grid. A 0.8 request of any of the ten earlier operations is the 0.7 request with the version `"0.8"`, and its answer is the 0.7 document with `"version":"0.8"` and nothing else changed. Every request that names 0.1 to 0.7 and not `pulses` or `pulse-count` is answered exactly as before.

### Signed fractions (from 0.3)

A **signed fraction** is `{"numerator": "…", "denominator": "…"}`. The denominator is canonical decimal text of 1 or more, as everywhere. The numerator is canonical decimal text with an optional leading `-`: digits with no leading zeros, and `"0"` for zero. `"-0"`, `"+1"` and `"-01"` are `invalid-field` with the rule `decimal-text`. The terms need not be lowest (`-6/16` reads as `-3/8`). A component above 2^127 − 1 in magnitude is `unrepresentable-value` at its own path, as for the other 0.2 request components. Results use the same spelling, reduced, for the residual of a quantized time (`"-400"`, `"0"`, `"399"`), and never write `-0`.

### Times and durations

**A time** (in `locate`) is exactly one of:

| Form | Fields | Meaning |
|------|--------|---------|
| frame | `frame` (canonical decimal text, 0 or more; from 0.6 signed) and optional `remainder` (a fraction, default `0/1`, at least 0 and below 1) | `frame + remainder` frames from the origin, at the request's `sampleRate` |
| seconds | `seconds` (a fraction, at least 0, in any terms; from 0.6 the numerator may be negative) | `seconds × sampleRate` frames, exactly |

Neither form, both forms, or a `remainder` without `frame` is `invalid-field` with the rule `item-form` at `times[i]`. **At 0.3 to 0.5 there is no signed time**: a time before the origin cannot be written, and a sign is `decimal-text` (`"-1"` in `frame` is `times[0].frame`, [`locate-negative-frame`](../fixtures/raw/locate-negative-frame.json)). **From 0.6** a time before the origin is written with a sign in `frame` or in the numerator of `seconds` (see [Positions before bar 1](#positions-before-bar-1-from-06)). A `remainder` of 1 or more is `allowed-range` at `times[i].remainder`; a zero denominator is `positive-whole-number`.

**A coordinate** (in `offset`, field `from`) is the 0.2 coordinate, unchanged: `bar` 1 to 1,010,000 (from 0.6 −999 to 1,010,000), `span` 1 to the number of `beatGrouping` entries, `fraction` at least 0 and below 1, in any terms.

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

**Errors of an item** (derived values, step 7, item by item in this order): a target before the start of bar 1, beat 1 is, **at 0.3 to 0.5**, `invalid-field` with the rule **`before-origin`** at `items[i].by` (there is no clamping, [`offset-before-origin`](../fixtures/raw/offset-before-origin.json)); **from 0.6** such a target is answered with its coordinate, and one below the start of bar −999 is `limit-exceeded`, limit `pre-roll-bars`, at `items[i].by` (`before-origin` is never raised at 0.6); a target bar above 1,010,000 is `limit-exceeded`, limit `bar-number`, at `items[i].by` ([`offset-bar-beyond-the-limit`](../fixtures/raw/offset-bar-beyond-the-limit.json)); a target output above 2^127 − 1 after reduction is `unrepresentable-value` at `items[i]` ([`offset-target-beyond-bound`](../fixtures/raw/offset-target-beyond-bound.json)). A target at exactly the origin is valid ([`offset-to-and-from-the-origin`](../fixtures/offset/offset-to-and-from-the-origin.json)).

### Exactness in `locate` and `offset`

- **The bound applies to required reduced outputs only.** A request component above 2^127 − 1 is refused as written, at its own path. Every intermediate (a sum, a product, a quotient before reduction) may be wider than the bound and never refuses. Only a required output, after reduction, whose numerator or denominator is above 2^127 − 1 is `unrepresentable-value`, at the item (`times[i]`, `items[i]`). The required outputs are, for `locate`, the point (coordinate fraction, time frame and remainder, elapsed seconds, frames) and, with divisions, the nearest tick's position and the residual; for `offset`, the target position.
- **The source of an offset is not an output.** A `from` coordinate is a request component: it must be valid (its written components at most 2^127 − 1) but need not be a coordinate `resolve` could answer. [`offset-source-beyond-bound-target-fits`](../fixtures/offset/offset-source-beyond-bound-target-fits.json) starts from the coordinate of the 0.2 case [`resolve-output-beyond-bound`](../fixtures/raw/resolve-output-beyond-bound.json), whose seconds `resolve` cannot represent, with two items that reach the same target, a span-based one (−1/(2^127 − 1) spans) and a frame-based one (−60,000,000,000,000/(2^127 − 1) frames; one span of that timeline is 60,000,000,000,000 frames), and both give the target bar 1,000,000, span 1, fraction 0, at frame 239,999,760,000,000,000,000.
- **The converse holds too.** A target or a located time whose reduced output does not fit is refused: [`offset-target-beyond-bound`](../fixtures/raw/offset-target-beyond-bound.json) and [`locate-output-beyond-bound`](../fixtures/raw/locate-output-beyond-bound.json) (the input and the time fit, but the coordinate's fraction has a denominator beyond the bound). [`locate-wide-intermediate-fits`](../fixtures/locate/locate-wide-intermediate-fits.json) is the opposite case: a time whose single-fraction form is wider than 2^127 − 1, located because every reduced output fits.
- **Rounding.** None, except the existing `nearestFrame` (⌊*x* + 1/2⌋, an exact half going to the later frame) and the choice of a tick (exact distance, the later tick on a tie). A musical position is never rounded to a frame in any result.
- **No floating point** anywhere: times, `seconds` inputs and durations are exact rationals.

Properties the tests assert, **only for requests that are valid and whose required reduced outputs fit the documented limits** (where an output does not fit the operation refuses, and no property is claimed): locating the time of a resolved coordinate gives the coordinate back, and resolving a located time gives the time back; `time` of `nearestTick` plus `residual` equals the time given; an offset of 0 returns the coordinate of `from`; offsets in one unit compose when the first target is a valid output; the units agree (one bar in `bars` is B frames, *n* spans from a coordinate is one bar later, one whole note is W frames, one second is the sample rate in frames).

## Operations (from 0.4)

A 0.4 request may name any of ten operations in `operation`: `grid` (the default when the field is left out), `resolve`, `reexpress`, `locate`, `offset`, and the five that exist from 0.4 only: `window`, `count`, `phase`, `unphase` and `coincidence`. A 0.4 `grid`, `resolve`, `reexpress`, `locate` or `offset` request is the 0.3 request with the version `"0.4"`, and its answer is the 0.3 document with `"version":"0.4"` and nothing else changed. The timeline fields `tempo`, `meter`, `beatGrouping` and `sampleRate` keep their 0.1 meaning, rules, checking order and errors in every operation. `startBar`, `barCount`, `points`, `times`, `items` and any other field an operation does not define are `invalid-field` with the rule `unknown-field`, and the message names the operation (`The request has a field the window operation does not define: startBar.`, [`fixtures/raw/window-with-grid-field.json`](../fixtures/raw/window-with-grid-field.json); `The request has a field the count operation does not define: frameRounding.`, [`fixtures/raw/count-with-frame-rounding.json`](../fixtures/raw/count-with-frame-rounding.json)).

`phase`, `unphase` and `coincidence` answer their list entry by entry, in request order with repeats kept; `window` answers the ticks of its range in the grid's order. A request is all or nothing: a result for every entry, or one error that names the first failing item in the [check order](#how-a-request-is-checked), never a partial result. Everything is an exact fraction; no result is rounded to a frame except the existing `nearestFrame`.

### The inputs shared by the 0.4 operations

**An instant** (the `anchor` of `phase`, `unphase` and `coincidence`, and each entry of `points` in `phase`) is an object with exactly one of three forms:

| Form | Fields | Meaning |
|------|--------|---------|
| coordinate | `coordinate`: `{bar, span, fraction}` as in 0.2 (bar 1 to 1,010,000, from 0.6 −999 to 1,010,000; span 1 to the number of beat spans, fraction at least 0 and below 1, any terms) | the time of that coordinate, as `resolve` computes it |
| frame | `frame` (canonical decimal text, 0 or more; from 0.6 signed) and optional `remainder` (a fraction, default `0/1`, below 1) | `frame + remainder` frames from the origin |
| seconds | `seconds` (a fraction, at least 0, any terms; from 0.6 the numerator may be negative) | `seconds × sampleRate` frames, exactly |

Neither form, more than one form, or a `remainder` without `frame` is `invalid-field` with the rule `item-form` at the instant's path ([`phase-instant-item-form`](../fixtures/raw/phase-instant-item-form.json), `points[0]`). **At 0.4 and 0.5 an instant is never negative**: a sign is `decimal-text`; **from 0.6** it may be (see [Positions before bar 1](#positions-before-bar-1-from-06)). The default anchor is the origin, `{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}}}`. An instant whose bar is above 1,010,000 is `limit-exceeded`, limit `bar-number`, at its path ([`phase-instant-beyond-the-last-bar`](../fixtures/raw/phase-instant-beyond-the-last-bar.json)).

**A cycle length** (`cycleLength`, and each entry of `cycleLengths`) is `{"amount": <fraction>, "unit": "<unit>"}`; both fields are required. The amount is an **unsigned** fraction in any terms (a sign is `decimal-text`, [`phase-negative-cycle`](../fixtures/raw/phase-negative-cycle.json)) and must be greater than zero (`greater-than-zero`, at `…amount`, [`phase-zero-cycle`](../fixtures/raw/phase-zero-cycle.json)). The units are those of `offset` (see [Times and durations](#times-and-durations)): `frames`, `seconds`, `whole-notes`, `bars` and `spans`. Any other string is `allowed-value` at `…unit` ([`phase-unit-not-allowed`](../fixtures/raw/phase-unit-not-allowed.json)).

**A cycle** is the stretch of time from the anchor plus *k* lengths to the anchor plus *k* + 1 lengths, for a whole number *k*, the **cycle index** (negative before the anchor). In every unit but `spans` the position of an instant in cycle units is (its time − the anchor's time) ÷ (the length in frames). **In `spans` it is (its span count − the anchor's span count) ÷ the length in spans**, where the span count of a coordinate is (bar − 1) × *n* + (span − 1) + fraction for *n* spans in a bar, as in `offset`. A `spans` cycle therefore counts beat spans, not frames: in an uneven meter it is not proportional to time.

**A window** is `{"firstFrame": "…", "endFrameExclusive": "…"}`, two canonical decimal strings of 0 or more with the end at or after the first (`allowed-range` at `window.endFrameExclusive` otherwise, [`window-end-before-first`](../fixtures/raw/window-end-before-first.json); at 0.4 and 0.5 a sign in either is `decimal-text`, [`window-first-frame-sign`](../fixtures/raw/window-first-frame-sign.json); **from 0.6** either bound may be negative, see [Positions before bar 1](#positions-before-bar-1-from-06)). An empty window is valid. The bounds are whole frames.

**A position** in a result is the grid's position (`coordinate`, `time`, `elapsedSeconds`, `frames`, `nearestFrame` only on request, `divisions`), as in `resolve`, `locate` and `offset`.

### `window`: the ticks inside a range of frames

| Field | JSON type | Required | Meaning and allowed values | Refused with |
|-------|-----------|----------|----------------------------|--------------|
| `version`, `operation` | | yes | `"0.4"`, `"window"` | step 3b |
| `tempo`, `meter`, `beatGrouping`, `sampleRate` | as for the grid | yes | Exactly the grid's fields, rules and errors | as for the grid |
| `window` | object | yes | `{firstFrame, endFrameExclusive}`: two whole numbers, the end at or after the first and at most the endpoint | `required`; `decimal-text`; `allowed-range` at `window.endFrameExclusive`; `limit-exceeded`, limit `bar-number`, above the endpoint |
| `divisions` | array of integers | no, default `[]` | As for the grid | as for the grid |
| `assign` | string | no, default `"time"` | `"time"` or `"nearest-frame"` | `allowed-value` ([`window-assign-not-allowed`](../fixtures/raw/window-assign-not-allowed.json)) |
| `frameRounding` | string | no | `"nearest"` adds `nearestFrame` to every position | `allowed-value` |

**The result** is `{"kind":"window-result","version":"0.4","window":{"firstFrame","endFrameExclusive","frameCount"},"positions":[…],"unavailableSpans":[…]}`. `frameCount` is `endFrameExclusive − firstFrame`. `positions` are the grid's positions that the window selects, **in the grid's order**, each identical to the grid's position at the same coordinate. `nearestFrame` is present when the request has `frameRounding: "nearest"` **or** `assign: "nearest-frame"`.

**Membership: exact time in a half-open interval, restricted to [0, *L*).** *L* is the exact end of the supported timeline, the end of bar 1,010,000: 1,010,000 × B frames (an exact fraction, not always a whole number). A tick is a position at exact time *x* with 0 ≤ *x* < *L*. With *a* the first frame and *b* the exclusive end, a tick is in the window when

- `assign: "time"`: *a* ≤ *x* < *b*. With whole-frame bounds this is the same as the tick's floor frame lying in [*a*, *b*);
- `assign: "nearest-frame"`: *a* − 1/2 ≤ *x* < *b* − 1/2, which is the same as its nearest frame (⌊*x* + 1/2⌋, an exact half going to the later frame) lying in [*a*, *b*).

The interval is cut to [0, *L*) (**from 0.6** to [−1,000 × *B*, *L*): the ticks before bar 1 are in the timeline, see [Positions before bar 1](#positions-before-bar-1-from-06)). Membership is decided on the exact time, never on a rounded frame. A tick whose time is a whole frame is in the same window under both rules. **Adjacent windows tile** under both rules, up to the endpoint: for whole frames *a* ≤ *b* ≤ *c* a tick is in exactly one of [*a*, *b*) and [*b*, *c*), including a tick between frames on the shared bound, and together they hold exactly the ticks of [*a*, *c*). Nothing is lost and nothing is repeated. **Distinct exact ticks are distinct positions even when they round to the same sample** ([`window-two-ticks-in-one-sample`](../fixtures/window/window-two-ticks-in-one-sample.json): divisions 24,000 and 23,999 put two ticks in frame 1). The assigned bin of every legal tick, ⌊*x*⌋ under `time` and ⌊*x* + 1/2⌋ under `nearest-frame`, is retrievable.

**Enumeration is restricted to the window.** Only the ticks of each available requested division that lie inside the (cut) interval are generated, merged by exact value so that a shared tick is one position; no tick outside the window is ever built, and the work follows the window's own size, never the size of the bars it lies in. A span's start is a position only when some requested division is available there, as in the grid.

**The terminal window.** The largest legal exclusive endpoint is **⌈*L*⌉** for `time` and **⌈*L* + 1/2⌉** for `nearest-frame`. A request whose `endFrameExclusive` is above the applicable endpoint is `limit-exceeded`, limit `bar-number` with the value `"1010000"`, at `window.endFrameExclusive`; one that ends at the endpoint is valid. For 120 quarter-note BPM, 4/4 and 48 kHz, *L* is the whole number 96,960,000,000 frames, so the endpoints are 96,960,000,000 (`time`) and 96,960,000,001 (`nearest-frame`): [`window-beyond-the-endpoint-time`](../fixtures/raw/window-beyond-the-endpoint-time.json) ends one frame beyond the first and [`window-beyond-the-endpoint-nearest-frame`](../fixtures/raw/window-beyond-the-endpoint-nearest-frame.json) one frame beyond the second. A timeline whose *L* is not a whole number is covered by [`window-beyond-the-endpoint-fractional-end`](../fixtures/raw/window-beyond-the-endpoint-fractional-end.json). The check depends on the frames and the rule only, never on the divisions. No legal tick's bin is ever beyond the endpoint, so no legal tick is unreachable; and a tick is always at least one frame before *L*, so the last bin or two below the endpoint are legal and hold no tick ([`window-last-tick-at-the-end-of-the-timeline`](../fixtures/window/window-last-tick-at-the-end-of-the-timeline.json), [`window-terminal-nearest-whole`](../fixtures/window/window-terminal-nearest-whole.json)).

**`unavailableSpans` lists only the spans the window touches.** The entries are, in the grid's order (by division, then by span), the requested divisions that are unavailable in the beat-span numbers the window's cut interval overlaps in at least one bar. The entry is the grid's own entry (`division`, `span`, `reason`, `framesPerStep`). A window of a bar or more touches every span number; an empty window touches none and gets `[]`, and so does an empty `divisions`. `locate` and `offset` keep listing every span; the difference is pinned by [`window-skips-an-unavailable-division`](../fixtures/window/window-skips-an-unavailable-division.json): at 7/8 grouped 2+2+3, division 30,000 and frames [47,990, 48,010) the window touches spans 2 and 3, and the entry for span 2 is listed while span 1, which it does not touch, is not.

**The positions limit counts the window's own positions.** `positions` (200,000) bounds the distinct ticks the window selects. It is decided from the count of the `count` operation **before any position is built**, and the ticks of the covering bars outside the window are never built, so a window can succeed where a grid request for its enclosing bar is refused: at 60 quarter-note BPM, 4/4, 1,000,000 Hz and division 250,000 a bar holds a million positions and the grid refuses it ([`window-control-grid-for-the-bar-is-refused`](../fixtures/raw/window-control-grid-for-the-bar-is-refused.json)), while a 20-frame window inside it holds five ([`window-inside-a-bar-too-dense-for-a-grid`](../fixtures/window/window-inside-a-bar-too-dense-for-a-grid.json)). A window of more than 200,000 positions is `limit-exceeded`, limit `positions`, value `"200000"`, with no `field` and a `suggestion` that names a shorter window, fewer divisions or a coarser division, and the count ([`window-one-beyond-the-positions-limit`](../fixtures/raw/window-one-beyond-the-positions-limit.json), [`window-5001-bars-over-the-cap`](../fixtures/raw/window-5001-bars-over-the-cap.json)). The cap bounds what is **materialized**; `count` answers above it.

An example, [`fixtures/window/window-adjacent-blocks-tile-whole.json`](../fixtures/window/window-adjacent-blocks-tile-whole.json): at 120 quarter-note BPM, 4/4 and 48 kHz with divisions 5 and 6, frames [3,600, 6,000) hold the 1/6 tick at frame 4,000 and the 1/5 tick at frame 4,800. The same two blocks, [3,600, 4,800) and [4,800, 6,000), tile it: frame 4,800 is on the shared bound and belongs to the later block only.

```json
{"version":"0.4","operation":"window","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"window":{"firstFrame":"3600","endFrameExclusive":"6000"},"divisions":[5,6]}
```

```json
{"kind":"window-result","version":"0.4","window":{"firstFrame":"3600","endFrameExclusive":"6000","frameCount":"2400"},"positions":[{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"1","denominator":"6"}},"time":{"frame":"4000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"1","denominator":"12"},"frames":["4000"],"divisions":[6]},{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"1","denominator":"5"}},"time":{"frame":"4800","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"1","denominator":"10"},"frames":["4800"],"divisions":[5]}],"unavailableSpans":[]}
```

**Whole-frame bounds and a musical cut between frames.** The bounds are whole frames, so a window is a sample bin or a run of sample bins, and a musical cut can fall between frames (at 128 quarter-note BPM, 4/4 and 44.1 kHz the start of bar 2 is at 82,687.5 frames). There is no field for fractional bounds. Two uses follow from the rules above, with worked figures in the [integration guide](api.md#whole-frame-windows-and-exact-musical-cuts): **sample-bin scheduling** asks each bin's events with `assign: "nearest-frame"`, so every tick is in exactly one bin, the bin of the sample it is rendered on; and **exact section selection** queries the covering window [⌊*a*⌋, ⌈*b*⌉) with `assign: "time"` and keeps the positions whose exact time, `time.frame` plus `time.remainder`, lies in [*a*, *b*).

### `count`: how many ticks a range holds

`count` takes the fields of `window` **except `frameRounding`** (an unknown field there), in the same order: the timeline, `window`, `divisions`, `assign`. The result is `{"kind":"count-result","version":"0.4","window":{…},"count":"<decimal>","unavailableSpans":[…]}`.

`count` is **the number of distinct exact ticks (positions) that `window` selects for the same request**: the same membership, both assignments, the same terminal endpoints and division availability, a tick that several requested divisions share counted once, span starts included when some requested division is available, and distinct ticks in one sample counted separately. It is a canonical decimal string, `"0"` when no tick is selected. `unavailableSpans` follows the window's rule (the touched spans). A request whose `endFrameExclusive` is above the endpoint is `limit-exceeded`, `bar-number`, at `window.endFrameExclusive`, as for `window` ([`count-beyond-the-endpoint-time`](../fixtures/raw/count-beyond-the-endpoint-time.json), [`count-beyond-the-endpoint-nearest-frame`](../fixtures/raw/count-beyond-the-endpoint-nearest-frame.json)).

**Agreement with `window`**, on every surface:

1. If `window` answers, `count` equals the length of its `positions`.
2. An otherwise valid `window` above the cap is refused with `positions` exactly when `count` is above 200,000. `count` itself has **no** `positions` limit: it answers 1,000,000 for the bar that `window` refuses ([`count-a-bar-the-window-refuses`](../fixtures/count/count-a-bar-the-window-refuses.json)) and 200,040 for 5,001 bars of divisions 5 and 6 ([`count-just-above-the-cap`](../fixtures/count/count-just-above-the-cap.json)).
3. For whole frames *a* ≤ *b* ≤ *c* up to the endpoint, count[*a*, *b*) + count[*b*, *c*) = count[*a*, *c*), under either rule.

`count` builds nothing: a tick of a span is a fraction *p*/*q* in lowest terms and belongs to division *d* exactly when *q* divides *d*, so the distinct ticks of a span's available divisions are the lowest-terms fractions whose denominator divides some available division, counted by inclusion and exclusion over the squarefree divisors; bars lying wholly inside the window all have the same count and are counted once. Its cost does not depend on the length of the range. An example, [`fixtures/count/count-8-bars-divisions-5-6.json`](../fixtures/count/count-8-bars-divisions-5-6.json): 8 bars of 4/4 at 120 quarter-note BPM and 48 kHz with divisions 5 and 6 hold 40 distinct ticks a bar, 320 in all:

```json
{"version":"0.4","operation":"count","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"window":{"firstFrame":"0","endFrameExclusive":"768000"},"divisions":[5,6]}
```

```json
{"kind":"count-result","version":"0.4","window":{"firstFrame":"0","endFrameExclusive":"768000","frameCount":"768000"},"count":"320","unavailableSpans":[]}
```

### `phase`: the cycle index and exact phase of instants

| Field | JSON type | Required | Meaning and allowed values | Refused with |
|-------|-----------|----------|----------------------------|--------------|
| `version`, `operation` | | yes | `"0.4"`, `"phase"` | step 3b |
| `tempo`, `meter`, `beatGrouping`, `sampleRate` | as for the grid | yes | Exactly the grid's fields, rules and errors | as for the grid |
| `cycleLength` | cycle length | yes | One length, any unit | `required`; `greater-than-zero`; `decimal-text`; `allowed-value` |
| `anchor` | instant | no, default the origin | Where cycle 0 starts | as an instant |
| `points` | array of instants | yes, may be empty | At most 10,000 entries, counted as supplied before any entry is read | `limit-exceeded`, limit `points-per-request`, field `points`; each entry as an instant |

`divisions` and `frameRounding` are unknown fields in `phase`. **The result** is `{"kind":"phase-result","version":"0.4",[cycle summary],"points":[{"coordinate","cycle","phase"},…]}`; `points[i]` answers `points[i]`, in request order with repeats kept.

- `coordinate` is the instant's coordinate, reduced (for a time given as a frame or as seconds, the 0.3 coordinate of that time).
- `cycle` is the cycle index, a canonical signed decimal string: ⌊*x*⌋ for *x* the instant's position in cycle units. It is negative before the anchor.
- `phase` is *x* − ⌊*x*⌋, a reduced fraction in [0, 1): the exact fraction of a turn. **An instant at exactly the anchor plus *k* whole lengths has cycle *k* and phase exactly 0: a boundary belongs to the later cycle and the phase is never 1.** The phase of a time that lies between frames is exact too.

**The cycle summary: the supported cases.** `cycleFrames` (the length in frames, a reduced fraction), `loopCycles` (the smallest number of cycles that last a whole number of frames, the denominator of `cycleFrames`) and `loopFrames` (that many cycles in frames, its numerator) are present together **in the supported cases and only in them**; otherwise all three are absent:

1. the unit is not `spans` (`frames`, `seconds`, `whole-notes`, `bars`): the length in frames is the amount times the unit's length;
2. the unit is `spans` and all `beatGrouping` entries are equal: one span is one length;
3. the unit is `spans` and the amount is a whole multiple of the number of spans in a bar: the cycle is a whole number of bars.

**These are the supported cases for 0.4, not a statement about every constant cycle.** The absence of the summary does not mean the cycle is irregular. In 10/8 grouped 2+3+2+3 at 120 quarter-note BPM and 48 kHz (spans of 24,000, 36,000, 24,000 and 36,000 frames) every cycle of two spans is exactly 60,000 frames from any anchor, yet it is none of the three cases, so `phase` reports no summary for it ([`phase-two-span-cycle-in-2-3-2-3`](../fixtures/phase/phase-two-span-cycle-in-2-3-2-3.json)); the same cycle asked in `frames` is a supported case and gets the summary ([`phase-two-span-cycle-in-2-3-2-3-as-frames`](../fixtures/phase/phase-two-span-cycle-in-2-3-2-3-as-frames.json)). A later release may widen the cases without changing any answer that 0.4 gives. **`loopFrames` is a sample-aligned timing length:** after `loopCycles` cycles the exact cycle timing falls again on the sample grid, so the same pattern of sample positions repeats every `loopFrames` frames. It says nothing about audio: whether rendered audio loops without an audible seam depends on the rendered signal, which TimeTravel does not see. At 128 quarter-note BPM, 4/4 and 44.1 kHz a bar is 82,687½ frames, so a one-bar cycle has `cycleFrames` 165,375/2, `loopCycles` `"2"` and `loopFrames` `"165375"` ([`phase-loop-of-82687-and-a-half-frames`](../fixtures/phase/phase-loop-of-82687-and-a-half-frames.json)).

**Span progress is not elapsed-time progress.** A `spans` cycle counts spans, so its phase is span progress, which differs from the share of elapsed time whenever the spans differ in length. In 7/8 grouped 2+2+3 the instant (bar 1, span 3, 1/2) is 5/6 of the way through a cycle of three spans, though it is 11/14 of the way through the same cycle measured in time (66,000 of 84,000 frames of a one-bar cycle). Consecutive cycles of two spans there are 48,000, 60,000 and 60,000 frames long, and then the pattern repeats ([`unphase-span-cycle-uneven-meter`](../fixtures/unphase/unphase-span-cycle-uneven-meter.json)). To measure a cycle in time, use `bars`, `whole-notes`, `seconds` or `frames`.

An example, [`fixtures/phase/phase-negative-cycles.json`](../fixtures/phase/phase-negative-cycles.json): a cycle of one bar anchored at bar 2; the instants before the anchor have a negative cycle index:

```json
{"version":"0.4","operation":"phase","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"cycleLength":{"amount":{"numerator":"1","denominator":"1"},"unit":"bars"},"anchor":{"coordinate":{"bar":2,"span":1,"fraction":{"numerator":"0","denominator":"1"}}},"points":[{"frame":"0"},{"frame":"48000"},{"frame":"96000"},{"frame":"192000"}]}
```

```json
{"kind":"phase-result","version":"0.4","cycleFrames":{"numerator":"96000","denominator":"1"},"loopCycles":"1","loopFrames":"96000","points":[{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"cycle":"-1","phase":{"numerator":"0","denominator":"1"}},{"coordinate":{"bar":1,"span":3,"fraction":{"numerator":"0","denominator":"1"}},"cycle":"-1","phase":{"numerator":"1","denominator":"2"}},{"coordinate":{"bar":2,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"cycle":"0","phase":{"numerator":"0","denominator":"1"}},{"coordinate":{"bar":3,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"cycle":"1","phase":{"numerator":"0","denominator":"1"}}]}
```

### `unphase`: the instant of a cycle index and a phase

`unphase` is the exact inverse of `phase`.

| Field | JSON type | Required | Meaning and allowed values | Refused with |
|-------|-----------|----------|----------------------------|--------------|
| `version`, `operation` | | yes | `"0.4"`, `"unphase"` | step 3b |
| `tempo`, `meter`, `beatGrouping`, `sampleRate` | as for the grid | yes | Exactly the grid's fields, rules and errors | as for the grid |
| `cycleLength`, `anchor` | as in `phase` | `cycleLength` yes | | as in `phase` |
| `items` | array | yes, may be empty | At most 10,000, counted as supplied. Each is `{"cycle": "<signed decimal>", "phase": <fraction>}`, both required | `points-per-request`, field `items`; `required` ([`unphase-missing-phase`](../fixtures/raw/unphase-missing-phase.json)); `decimal-text` for a non-canonical `cycle` (`+1`, `-0`, `01`, [`unphase-cycle-plus-sign`](../fixtures/raw/unphase-cycle-plus-sign.json)) or a signed phase numerator ([`unphase-phase-negative`](../fixtures/raw/unphase-phase-negative.json)); `allowed-range` at `items[i].phase` for a phase not in [0, 1) ([`unphase-phase-one`](../fixtures/raw/unphase-phase-one.json)) |
| `divisions` | array of integers | no, default `[]` | As for the grid. They decide each point's `divisions` and the `unavailableSpans`, and add no points | as for the grid |
| `frameRounding` | string | no | `"nearest"` adds `nearestFrame` | `allowed-value` |

**The result** is `{"kind":"unphase-result","version":"0.4",[cycle summary],"points":[…],"unavailableSpans":[…]}`: the shape of an `offset-result` with the cycle summary of `phase` (present in the same supported cases). `points[i]` answers `items[i]` and is a grid position. With *x* = `cycle` + `phase`, for every unit but `spans` the time is the anchor's time + *x* × the length in frames; for `spans` the span count is the anchor's + *x* × the length in spans, and the position is the coordinate of that count. **Equivalently, `unphase` is `offset` of the anchor by (`cycle` + `phase`) × `cycleLength`.** An exact landing on a span boundary is the later span with fraction `0/1`, and on a bar line the later bar.

**A phase of 1 is refused** (`allowed-range`, at `items[i].phase`): it is phase 0 of the next cycle, and accepting it would make the inverse many-to-one. A negative phase cannot be written (`decimal-text`). **A negative cycle index is allowed whenever the resulting position is within the timeline** (at or after the origin and in a bar of 1,010,000 or less; from 0.6 at or after the start of bar −999, see [Positions before bar 1](#positions-before-bar-1-from-06)). `phase` and `unphase` are **exact inverses over the supported inputs**, in both directions.

**The loop does not drift.** Every position is computed from the exact anchor as anchor + *x* × length, never as a sum of rounded loops. At 128 quarter-note BPM, 4/4 and 44.1 kHz, position *k* of a one-bar cycle is *k* × 165,375/2 frames exactly, so its nearest frame is within half a frame of it for every *k* up to bar 1,010,000, whereas repeating a loop rounded to 82,688 frames would be *k*/2 frames late after *k* loops: 504,999½ frames, about 11.45 seconds at 44.1 kHz, at *k* = 1,009,999 ([`unphase-loop-does-not-drift`](../fixtures/unphase/unphase-loop-does-not-drift.json), whose last item is cycle 1,009,999 at frame 83,514,292,312 + 1/2).

An example, [`fixtures/unphase/unphase-negative-cycle.json`](../fixtures/unphase/unphase-negative-cycle.json): a one-bar cycle anchored at bar 2; cycle −1, phase 1/2 is bar 1, span 3, at frame 48,000:

```json
{"version":"0.4","operation":"unphase","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"cycleLength":{"amount":{"numerator":"1","denominator":"1"},"unit":"bars"},"anchor":{"coordinate":{"bar":2,"span":1,"fraction":{"numerator":"0","denominator":"1"}}},"items":[{"cycle":"-1","phase":{"numerator":"1","denominator":"2"}}]}
```

```json
{"kind":"unphase-result","version":"0.4","cycleFrames":{"numerator":"96000","denominator":"1"},"loopCycles":"1","loopFrames":"96000","points":[{"coordinate":{"bar":1,"span":3,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"48000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"1","denominator":"1"},"frames":["48000"],"divisions":[]}],"unavailableSpans":[]}
```

### `coincidence`: where cycles that share an anchor meet

| Field | JSON type | Required | Meaning and allowed values | Refused with |
|-------|-----------|----------|----------------------------|--------------|
| `version`, `operation` | | yes | `"0.4"`, `"coincidence"` | step 3b |
| `tempo`, `meter`, `beatGrouping`, `sampleRate` | as for the grid | yes | Exactly the grid's fields, rules and errors | as for the grid |
| `cycleLengths` | array of cycle lengths | yes | 1 to 16 lengths, **all starting at the one anchor** | `allowed-range` (empty, [`coincidence-no-cycles`](../fixtures/raw/coincidence-no-cycles.json)); `limit-exceeded`, limit `cycles-per-request` (more than 16, counted as supplied before any entry, [`coincidence-too-many-cycles`](../fixtures/raw/coincidence-too-many-cycles.json)); each entry as a cycle length; `unit-mix` |
| `anchor` | instant | no, default the origin | The one shared start | as an instant |
| `count` | integer | no, default 3 | How many coincidence points to list, 0 to 1,000 (0 lists no point and returns the period alone) | `whole-number`; `allowed-range` below 0 ([`coincidence-count-negative`](../fixtures/raw/coincidence-count-negative.json)); `limit-exceeded`, limit `coincidence-count`, above 1,000 ([`coincidence-count-over-limit`](../fixtures/raw/coincidence-count-over-limit.json)) |
| `divisions`, `frameRounding` | | no | As in `unphase` | as for the grid |

**The result** is `{"kind":"coincidence-result","version":"0.4",[period],"points":[…],"unavailableSpans":[…]}`; `points` are positions.

**What a coincidence is.** An instant at which **every** cycle is at phase 0, all cycles starting at the shared anchor. Cycle *i* is at phase 0 exactly at the anchor plus whole multiples of its length, so the coincidences are the anchor plus whole multiples of the **period** *P*, the least positive length that is a whole multiple of every length, and the points are the anchor + *k* × *P* for *k* = 0 to `count` − 1. For lengths in lowest terms, lcm(*a*/*b*, *c*/*d*) = lcm(*a*, *c*) ÷ gcd(*b*, *d*), folded over the list. **`count` 0 returns the period alone, with `points` empty, even when the next occurrence lies beyond the timeline** ([`coincidence-period-beyond-the-timeline-count-0`](../fixtures/coincidence/coincidence-period-beyond-the-timeline-count-0.json)); **for a positive `count` the anchor is the first occurrence**, and every further occurrence must be within the timeline.

**The period fields.** `periodFrames` and `periodSeconds` (`periodFrames` divided by the sample rate) are present **in the supported cases only**: (1) every cycle is in a time unit (`frames`, `seconds`, `whole-notes`, `bars`); (2) the grouping has equal spans, so every cycle, `spans` included, converts to frames; (3) every cycle is in `spans` and *P* is a whole multiple of the number of spans in a bar. A period that is a constant number of frames for another reason (two-span cycles in 2+3+2+3) is not reported in frames, and its absence does not mean the coincidences are irregular. `periodSpans` is present when every cycle is in `spans`; for cycles of 2 and 4 spans in 7/8 grouped 2+2+3 the period is 4 spans, not whole bars, so there is `periodSpans` and no period in frames ([`coincidence-spans-in-7-8-not-whole-bars`](../fixtures/coincidence/coincidence-spans-in-7-8-not-whole-bars.json)).

**Units, and the rule `unit-mix`.** When the spans of the meter are all equal, a `spans` cycle is a constant number of frames and combines with cycles in other units. When they are not all equal, a `spans` cycle is a length in span counts, and a request that mixes `spans` with another unit is `invalid-field`, rule **`unit-mix`**, at the first entry whose kind (`spans` or not) differs from the first entry's: `cycleLengths[1].unit` in [`coincidence-unit-mix`](../fixtures/raw/coincidence-unit-mix.json). **This is a 0.4 scope choice, not a mathematical impossibility**; it can be lifted later without changing any answer that 0.4 gives. A request whose cycles are all in `spans` works in span counts in any meter: its period is *P* spans and its points are the anchor's span count + *k* × *P*.

**Shared-anchor coincidence does not cover differently anchored cycles.** `coincidence` answers one question only: when cycles that all start at the same anchor meet again. The formula anchor + *k* × *P* is wrong for cycles with different anchors, and 0.4 offers no meeting points for them. `phase` still works for each cycle with its own anchor.

**Bounds** (derived values, step 7, in this order): a frame or seconds anchor (a time below bar −999 or above bar 1,010,000, at `anchor`; **the bar of a coordinate anchor is not judged here but in step 6**, at `anchor.coordinate.bar`, after the counts (`cycles-per-request`, `coincidence-count`) and the entries of `cycleLengths` and before `divisions` and `frameRounding`; an invalid anchor is refused before an invalid period); the period, a required output above 2^127 − 1 after reduction (`unrepresentable-value` at `cycleLengths`, [`coincidence-period-beyond-bound`](../fixtures/raw/coincidence-period-beyond-bound.json)); then each point *k* in order: a bar above 1,010,000 (`limit-exceeded`, `bar-number`, at `count`, [`coincidence-point-beyond-the-last-bar`](../fixtures/raw/coincidence-point-beyond-the-last-bar.json)), then a required output above 2^127 − 1 (`unrepresentable-value` at `count`). Nothing is returned for any point.

An example, [`fixtures/coincidence/coincidence-3-against-4.json`](../fixtures/coincidence/coincidence-3-against-4.json): cycles of 1/3 bar and 1/4 bar meet every bar. With `count` 3 the points are bars 1, 2 and 3:

```json
{"version":"0.4","operation":"coincidence","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"cycleLengths":[{"amount":{"numerator":"1","denominator":"3"},"unit":"bars"},{"amount":{"numerator":"1","denominator":"4"},"unit":"bars"}],"count":3}
```

```json
{"kind":"coincidence-result","version":"0.4","periodFrames":{"numerator":"96000","denominator":"1"},"periodSeconds":{"numerator":"2","denominator":"1"},"points":[{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"0","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"0","denominator":"1"},"frames":["0"],"divisions":[]},{"coordinate":{"bar":2,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"96000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"2","denominator":"1"},"frames":["96000"],"divisions":[]},{"coordinate":{"bar":3,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"192000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"4","denominator":"1"},"frames":["192000"],"divisions":[]}],"unavailableSpans":[]}
```

### Section sizes and the intended execution model

What a window holds depends on tick density and on the size of the output, not on the length of the range. At 120 quarter-note BPM, 4/4 and 48 kHz with divisions 5 and 6, each span holds 10 distinct ticks (the span start is shared), so a bar (96,000 frames) holds **40**, 8 bars (768,000 frames) **320** and 32 bars (3,072,000 frames) **1,280** ([`count-8-bars-divisions-5-6`](../fixtures/count/count-8-bars-divisions-5-6.json), [`count-32-bars-divisions-5-6`](../fixtures/count/count-32-bars-divisions-5-6.json)); the 200,000-position cap is 5,000 bars, and 5,001 bars (200,040 ticks) are refused as a window and answered by `count`. A denser division set changes the picture, and the cap is unchanged, so a caller **sizes an unfamiliar range with `count`** (no positions built, available above the cap) and **tiles a dense section into adjacent half-open windows** whose counts are within what it wants to materialize at once. The contract names no consumer. The intended use, stated in the [integration guide](api.md#sections-sizes-and-the-execution-model), is a scheduler that prepares upcoming windows ahead of a deadline with the typed Rust API, rebuilds the affected future schedule after an edit, and feeds a real-time callback that does not call TimeTravel. The contract bounds the work of each query and does not decide the lookahead budget.

### Exactness in the 0.4 operations

- **The bound applies to required reduced outputs only.** The required outputs are, for `window`, the positions; for `count`, the count (never near the bound); for `phase`, the coordinates, cycle indices, phases and the cycle summary; for `unphase`, the positions and the cycle summary; for `coincidence`, the period and the positions. A request component above 2^127 − 1 is refused as written, at its own path; a wide intermediate never refuses.
- **Rounding.** None except `nearestFrame` (⌊*x* + 1/2⌋, an exact half going to the later frame). Window membership is decided on the exact time, and `nearest-frame` is membership of the nearest frame, the same decision shifted by 1/2.
- **Phases and periods are computed from the exact anchor**, never accumulated, so there is no drift.
- **No floating point** anywhere: times, cycle lengths, phases and periods are exact rationals, and a count is an exact integer.

Properties the tests assert, **only for requests that are valid and whose required reduced outputs fit the documented limits**: `count` equals the number of positions of the same `window`; adjacent windows tile under both assignments, including up to the endpoint; the covering window filtered on exact time equals a brute-force selection of the exact section; `phase` and `unphase` are exact inverses in both directions; `unphase` equals `offset` of the anchor by (`cycle` + `phase`) × `cycleLength`; every cycle is at phase 0 at every coincidence point, and the period equals a brute-force search.

## Positions before bar 1 (from 0.6)

A request that names `"0.6"` may place, ask about and return positions before bar 1, beat 1. A request that names 0.1 to 0.5 is answered exactly as before. The sections above describe 0.1 to 0.5 unless they say "from 0.6"; where one of them says a bar below 1, a sign or a time before the origin is refused, that is the rule of 0.1 to 0.5, and this section is its 0.6 replacement. The worked examples are model-derived fixtures under [`fixtures/contract-0.6/`](../fixtures/contract-0.6/).

### The model

Bar *b* (any integer from −999 to 1,010,000) starts at (*b* − 1) × *B* frames, *B* being the length of a bar. Bar 1, beat 1 is still frame 0, so every answer for bar 1 and above is the answer it was. Bar 0 is the bar before bar 1, bar −1 the one before that, and every bar has the layout of the request's one timeline (its tempo, meter, grouping and sample rate; there are no tempo or meter maps at 0.6, and from 0.7 every bar before bar 1 has the layout of segment 1, see [Tempo and meter maps](#tempo-and-meter-maps-from-07)). A time exactly on a bar line belongs to the later bar, as always: frame 0 is bar 1, span 1, and at 120 quarter-note BPM, 4/4 and 48 kHz frame −96,000 is bar 0, span 1. The lowest bar is −999: at most 1,000 bars lie before bar 1 (see [The floor](#the-floor)).

At 120 quarter-note BPM, 4/4 and 48 kHz a beat is 24,000 frames, so bar 0, span 4, fraction 0 is one beat before bar 1: frame −24,000, −1/2 second ([`resolve-bar-0-span-4-worked-example`](../fixtures/contract-0.6/ops/resolve-bar-0-span-4-worked-example.json)):

```json
{"version":"0.6","operation":"resolve","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"points":[{"bar":0,"span":4,"fraction":{"numerator":"0","denominator":"1"}}],"frameRounding":"nearest"}
```

```json
{"kind":"resolve-result","version":"0.6","points":[{"coordinate":{"bar":0,"span":4,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"-24000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"-1","denominator":"2"},"frames":["-24000"],"nearestFrame":"-24000","divisions":[]}],"unavailableSpans":[]}
```

### The gate

One function decides it, `ContractVersion::position_domain()`, which the decoder and the validation of typed requests both read. A request that names 0.1 to 0.5 keeps every refusal it had, with its own version in the error: a bar or `startBar` below 1 is `positive-whole-number`, a signed or `-0` frame, window bound, instant or `seconds` text is `decimal-text`, and from 0.3 a derived target before bar 1 is `before-origin`. A typed Rust request that names 0.1 to 0.5 with a negative value gets exactly the error the JSON request gets. A tempo written as a ratio `p/q` stays valid at 0.6.

### The fields

**Request fields that accept a negative value at 0.6.** Each is refused at 0.1 to 0.5 as above.

| Operation | Field | Allowed at 0.6 |
|-----------|-------|----------------|
| `grid` | `startBar` | −999 to 1,000,000; 0 is allowed. `barCount` is unchanged (1 to 10,000) |
| `resolve` | `points[i].bar` | −999 to 1,010,000 |
| `reexpress` | `points[i].coordinate.bar`; `points[i].frame` | the bar as above; the frame is signed text |
| `locate` | `times[i].frame`; the numerator of `times[i].seconds` | signed text |
| `offset` | `items[i].from.bar`; `items[i].by.amount` | the bar as above; the amount was already signed (0.3), so the target may now be before bar 1 |
| `window`, `count` | `window.firstFrame`, `window.endFrameExclusive` | signed text, the end at or after the first |
| `phase` | `anchor` and `points[i]`: `coordinate.bar`, `frame`, the numerator of `seconds` | as above |
| `unphase` | `anchor`: as `phase`; `items[i].cycle` | the cycle index was already signed (0.4); a position before the origin is now answered |
| `coincidence` | `anchor`: as `phase` | `count` is unchanged (0 to 1,000, forward from the anchor) |

**Result fields that may be negative at 0.6:** every `coordinate.bar` (a JSON number, 0 or negative before bar 1), `range.startBar`, `bars[].bar`, and, as signed text, every `time.frame`, each entry of `frames`, `nearestFrame`, the numerator of `elapsedSeconds`, the frames of a ruler boundary, `range.firstFrame`, `range.endFrameExclusive`, `window.firstFrame` and `window.endFrameExclusive`. The residual of `locate` and the `cycle` of `phase` were already signed. **Stay non-negative in every operation:** `remainder`, a coordinate's `fraction` (at least 0 and below 1), `span`, `divisions`, `sampleRate` and `sampleRates`, `barCount`, `count`, cycle lengths, `frameCount`, `cycleFrames`, the periods and every `unavailableSpans` entry.

**The signed text rule.** A signed integer on the wire is canonical text: an optional leading `-`, then digits with no leading zero; `"0"` for zero. `"-0"`, `"+3"`, `"03"` and `"-03"` are `invalid-field` with the rule `decimal-text`, and the message reads "… must be written as digits with an optional minus sign, no leading zeros, such as 3, 0 or -3." ([`locate-frame-minus-zero`](../fixtures/contract-0.6/raw/locate-frame-minus-zero.json)):

```json
{"kind":"error","version":"0.6","code":"invalid-field","field":"times[0].frame","rule":"decimal-text","message":"Times[0] frame must be written as digits with an optional minus sign, no leading zeros, such as 3, 0 or -3."}
```

A `remainder`, a fraction's denominator and every other unsigned value keep the unsigned rule and message (a negative `remainder` numerator is still `decimal-text`, [`reexpress-remainder-stays-unsigned`](../fixtures/contract-0.6/raw/reexpress-remainder-stays-unsigned.json)). A signed value whose magnitude is above 2^127 − 1 as written is `unrepresentable-value` at its own path, never `pre-roll-bars` ([`locate-frame-above-the-written-bound`](../fixtures/contract-0.6/raw/locate-frame-above-the-written-bound.json)). A signed `seconds` is `{"numerator": "-1", "denominator": "96000"}` with a denominator of 1 or more.

**A negative frame is its floor plus a remainder.** −3,428 4/7 frames is `"frame": "-3429"` with `"remainder": 3/7`, and the two frames around it are `["-3429","-3428"]`. At 120 quarter-note BPM, 4/4 and 48 kHz that time is bar 0, span 4, fraction 6/7 ([`locate-fractional-negative-frame`](../fixtures/contract-0.6/ops/locate-fractional-negative-frame.json)):

```json
{"kind":"locate-result","version":"0.6","located":[{"point":{"coordinate":{"bar":0,"span":4,"fraction":{"numerator":"6","denominator":"7"}},"time":{"frame":"-3429","remainder":{"numerator":"3","denominator":"7"}},"elapsedSeconds":{"numerator":"-1","denominator":"14"},"frames":["-3429","-3428"],"divisions":[]}}],"unavailableSpans":[]}
```

### Half-frame ties

The tie rule is unchanged and now stated for negatives: the nearest frame is ⌊*x* + 1/2⌋, so an exact half goes to the later (greater) frame: −1/2 → 0, −3/2 → −1, 1/2 → 1. It keeps `nearest(t + k) = nearest(t) + k` for every whole *k*, so a window assigned by nearest frame tiles the same way on both sides of zero, and it changes no answer at 0.1 to 0.5 ([`reexpress-half-frame-ties-nearest`](../fixtures/contract-0.6/ops/reexpress-half-frame-ties-nearest.json), [`reexpress-nearest-translates-by-whole-frames`](../fixtures/contract-0.6/ops/reexpress-nearest-translates-by-whole-frames.json)).

A tie in a window: at 40 quarter-note BPM, 4/4 and 1 Hz a quarter note is 1.5 frames and a bar is 6 frames, so bar 0 starts at frame −6 and its beats start at −6, −4.5, −3 and −1.5. The tick at −1.5 (bar 0, span 4, fraction 0) is frame −2 with remainder 1/2, 3/2 seconds before the origin, and its nearest frame is −1. With `"assign":"time"` it is in the window [−2, −1) and not in [−1, 0) ([`window-tie-time-minus-2-minus-1`](../fixtures/contract-0.6/ops/window-tie-time-minus-2-minus-1.json), [`window-tie-time-minus-1-0`](../fixtures/contract-0.6/ops/window-tie-time-minus-1-0.json)); with `"assign":"nearest-frame"` it is in [−1, 0) and not in [−2, −1) ([`window-tie-nearest-minus-1-0`](../fixtures/contract-0.6/ops/window-tie-nearest-minus-1-0.json), [`window-tie-nearest-minus-2-minus-1`](../fixtures/contract-0.6/ops/window-tie-nearest-minus-2-minus-1.json)). The second of those requests and its answer:

```json
{"version":"0.6","operation":"window","tempo":{"value":"40","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":1,"window":{"firstFrame":"-1","endFrameExclusive":"0"},"divisions":[1],"assign":"nearest-frame"}
```

```json
{"kind":"window-result","version":"0.6","window":{"firstFrame":"-1","endFrameExclusive":"0","frameCount":"1"},"positions":[{"coordinate":{"bar":0,"span":4,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"-2","remainder":{"numerator":"1","denominator":"2"}},"elapsedSeconds":{"numerator":"-3","denominator":"2"},"frames":["-2","-1"],"nearestFrame":"-1","divisions":[1]}],"unavailableSpans":[]}
```

### Windows across zero

A `window` or `count` keeps the 0.4 half-open rule with signed bounds: a tick belongs to [*a*, *b*) when its exact time (`assign: "time"`) or its nearest frame (`assign: "nearest-frame"`) is in it. [−96,000, 0) and [0, 96,000) tile at 120 quarter-note BPM, 4/4 and 48 kHz: every tick is in exactly one, and the tick at time 0 is in the second (it is bar 1, span 1). The positions limit and the count are unchanged, and nothing outside the window is built. At 120 quarter-note BPM, 4/4 and 48 kHz with division 2, the window [−48,000, 48,000) holds eight ticks, in musical order ([`window-across-zero-division-2`](../fixtures/contract-0.6/ops/window-across-zero-division-2.json)):

| Coordinate | Frame |
|------------|-------|
| bar 0, span 3, fraction 0 | −48,000 |
| bar 0, span 3, fraction 1/2 | −36,000 |
| bar 0, span 4, fraction 0 | −24,000 |
| bar 0, span 4, fraction 1/2 | −12,000 |
| bar 1, span 1, fraction 0 | 0 |
| bar 1, span 1, fraction 1/2 | 12,000 |
| bar 1, span 2, fraction 0 | 24,000 |
| bar 1, span 2, fraction 1/2 | 36,000 |

### The floor

The new limit `pre-roll-bars` is 1,000: at most 1,000 bars lie before bar 1, bars 0 to −999. The lowest time is the start of bar −999, −1,000 × *B* frames (*B* exact, so it can fall between frames). It is a **written** limit for a bar number (a coordinate's `bar`, `startBar`: a bar below −999 is refused as written) and a **derived** limit for a time (judged after the time has been located or computed). The refusal is `limit-exceeded` with `limit` `{"name":"pre-roll-bars","value":"1000"}`, the `field` below, and the message "{Name of the field} is more than 1000 bars before bar 1." ([`resolve-bar-minus-1000`](../fixtures/contract-0.6/raw/resolve-bar-minus-1000.json)):

```json
{"kind":"error","version":"0.6","code":"limit-exceeded","field":"points[0].bar","limit":{"name":"pre-roll-bars","value":"1000"},"message":"Points[0] bar is more than 1000 bars before bar 1."}
```

| What is below the floor | `field` |
|-------------------------|---------|
| a coordinate's own `bar` | its bar path: `points[i].bar` (`resolve`), `points[i].coordinate.bar` (`reexpress`, `phase`), `items[i].from.bar` (`offset`), `anchor.coordinate.bar` |
| `startBar` | `startBar` |
| a located time (`locate`) | `times[i]` |
| an offset target | `items[i].by` |
| an unphase position | `items[i].cycle` |
| a `phase` instant given as a frame or seconds | `points[i]` |
| an anchor given as a frame or seconds | `anchor` |
| the first frame of a window | `window.firstFrame` |

A `reexpress` frame names no bar, so it is not judged against the floor, only against 2^127 − 1. A bar above 1,010,000 is still `bar-number`, and a `startBar` above 1,000,000 still `start-bar`.

**The lowest window start** mirrors the highest end: `window.firstFrame` may not be below ⌊−1,000 × *B*⌋ for `assign: "time"` nor below ⌊−1,000 × *B* + 1/2⌋ for `assign: "nearest-frame"`; a lower start is `limit-exceeded`, limit `pre-roll-bars`, at `window.firstFrame`. At 11 quarter-note BPM, 4/4 and 1 Hz the lowest first frame by time is −21,819, and −21,820 is refused ([`window-time-below-the-lowest-start`](../fixtures/contract-0.6/raw/window-time-below-the-lowest-start.json)). A window is checked in this order: the end before the first frame (`allowed-range`, [`window-end-before-first-is-judged-before-the-floor`](../fixtures/contract-0.6/raw/window-end-before-first-is-judged-before-the-floor.json)), then the lowest start, then the highest end (`bar-number`), then the positions limit.

**Where it sits in the check order.** A written bar below −999 is refused in the value step (step 6), where `bar-number` is, and the derived refusals in the derived-values step (step 7), where `before-origin` was at 0.3 to 0.5; the rest of [How a request is checked](#how-a-request-is-checked) is unchanged.

### `before-origin` and what 0.6 does not do

`before-origin` exists at 0.3 to 0.5 only (an `offset` target or an `unphase` position before bar 1) and is never raised at 0.6; the rule stays in the vocabulary for the earlier versions. Not in 0.6: a pickup or origin field, a first bar number other than 1, more than 1,000 bars before bar 1, tempo or meter maps (added by 0.7: [Tempo and meter maps](#tempo-and-meter-maps-from-07)), and the public exact-arithmetic crate. The viewer is unchanged and still sends 0.1 decimal requests.

## Tempo and meter maps (from 0.7)

A request that names `"0.7"` may carry `changes`: a list of tempo, meter and beat-grouping definitions that each take effect at the start of a bar, so the tempo or the meter can change part-way through the timeline. A request that names 0.1 to 0.6 is answered exactly as before, and `changes` is an unknown field there. A 0.7 request without `changes`, or with `changes: []`, gets its 0.6 answer with only the version changed. The sections above describe a timeline of one tempo, meter and beat grouping unless they say "from 0.7"; where one of them speaks of the length or layout of "a bar" of the request, that is the one-segment case, and this section is its 0.7 generalisation. The worked examples are model-derived fixtures under [`fixtures/contract-0.7/`](../fixtures/contract-0.7/). The tempo and meter map is **internal** to the engine (`TimelineMap`, like `Timeline` and `BarLayout`): the wire has the `changes` member and nothing else of it.

### One worked example

48,000 Hz. Bars 1 and 2: **140 quarter-note BPM, 4/4, grouped 2+2**. From bar 3: **90 quarter-note BPM, 7/8, grouped 3+2+2** (a tempo change and a grouped meter change at the same bar line). The request below resolves bar 3 span 2 at 1/2, the join (bar 3, span 1, fraction 0) and bar 0 ([`worked-resolve-bar-3-span-2-half-the-join-and-bar-0`](../fixtures/contract-0.7/ops/worked-resolve-bar-3-span-2-half-the-join-and-bar-0.json)):

```json
{"version":"0.7","operation":"resolve","tempo":{"value":"140","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[2,2],"sampleRate":48000,"points":[{"bar":3,"span":2,"fraction":{"numerator":"1","denominator":"2"}},{"bar":3,"span":1,"fraction":{"numerator":"0","denominator":"1"}},{"bar":0,"span":1,"fraction":{"numerator":"0","denominator":"1"}}],"changes":[{"at":{"bar":3},"tempo":{"value":"90","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[3,2,2]}]}
```

```json
{"kind":"resolve-result","version":"0.7","points":[{"coordinate":{"bar":3,"span":2,"fraction":{"numerator":"1","denominator":"2"}},"time":{"frame":"228571","remainder":{"numerator":"3","denominator":"7"}},"elapsedSeconds":{"numerator":"100","denominator":"21"},"frames":["228571","228572"],"divisions":[]},{"coordinate":{"bar":3,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"164571","remainder":{"numerator":"3","denominator":"7"}},"elapsedSeconds":{"numerator":"24","denominator":"7"},"frames":["164571","164572"],"divisions":[]},{"coordinate":{"bar":0,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"-82286","remainder":{"numerator":"2","denominator":"7"}},"elapsedSeconds":{"numerator":"-12","denominator":"7"},"frames":["-82286","-82285"],"divisions":[]}],"unavailableSpans":[]}
```

The other numbers of this example, each a fixture:

| Quantity | Exact value | Fixture |
|----------|-------------|---------|
| A bar of segment 1; a bar of segment 2 | 576,000/7 = 82,285 5/7 frames (a beat group 41,142 6/7); 112,000 frames (groups of 48,000, 32,000 and 32,000) | [`worked-grid-bars-1-to-5-no-divisions`](../fixtures/contract-0.7/grid/worked-grid-bars-1-to-5-no-divisions.json) |
| **The join**: the start of bar 3 | 1,152,000/7 = frame 164,571 with remainder 3/7, not a whole frame | the resolve above; [`grid-across-a-join-the-worked-bars-2-and-3`](../fixtures/contract-0.7/grid/grid-across-a-join-the-worked-bars-2-and-3.json) |
| Bars 4 and 5 start | 1,936,000/7 = 276,571 3/7 and 2,720,000/7 = 388,571 3/7 | [`worked-resolve-bar-starts-4-and-5`](../fixtures/contract-0.7/ops/worked-resolve-bar-starts-4-and-5.json) |
| Bar 0 (before bar 1, laid out with segment 1) starts | −576,000/7 = frame −82,286 with remainder 2/7 | the resolve above |
| `locate` frame 164,571, the frame before the join; frame 164,572, the frame after | bar 2, span 2, fraction 95,999/96,000; bar 3, span 1, fraction 1/84,000 (4/7 of a frame after the join) | [`worked-locate-frame-before-the-join`](../fixtures/contract-0.7/ops/worked-locate-frame-before-the-join.json), [`worked-locate-frame-after-the-join`](../fixtures/contract-0.7/ops/worked-locate-frame-after-the-join.json) |
| `offset` +1 `bars` from bar 2, span 1, fraction 1/2 | bar 3, span 1, fraction 7/12: a quarter of the way into bar 2 is a quarter of the way into bar 3, a distance of 628,000/7 frames, which is neither a bar of segment 1 nor a bar of segment 2 | [`worked-offset-one-bar-from-bar-2-span-1-half`](../fixtures/contract-0.7/ops/worked-offset-one-bar-from-bar-2-span-1-half.json) |
| `offset` +2 `spans` from bar 2, span 2, fraction 1/2 | bar 3, span 2, fraction 1/2 (span count 3.5 to 5.5; bar 3 starts at count 4 and has three spans) | [`worked-offset-two-spans-from-bar-2-span-2-half`](../fixtures/contract-0.7/ops/worked-offset-two-spans-from-bar-2-span-2-half.json) |
| `offset` +1 `whole-notes` from the same point (frame 144,000) | bar 3, span 3, fraction 1/2, at frame 1,824,000/7: a quarter of a whole note is left in segment 1 (144,000/7 frames) and three quarters of the 128,000-frame whole note of segment 2 is 96,000 frames | [`worked-offset-one-whole-note-from-bar-2-span-2-half`](../fixtures/contract-0.7/ops/worked-offset-one-whole-note-from-bar-2-span-2-half.json) |
| `offset` +48,000 `frames`, or +1 `seconds`, from the same point | plain elapsed time: frame 192,000, in bar 3, whatever the map does | [`worked-offset-48000-frames-and-one-second`](../fixtures/contract-0.7/ops/worked-offset-48000-frames-and-one-second.json) |
| `phase`, cycles of 2 `bars`, bar 4 span 1 fraction 0 | cycle 1, phase 1/2 (three bars from bar 1, two bars a cycle). Reading the elapsed time with segment 1's bar length would say 49/72, which is wrong for the music. `unphase` of cycle 1, phase 1/2 returns bar 4 exactly | [`worked-phase-two-bars-at-bar-4`](../fixtures/contract-0.7/ops/worked-phase-two-bars-at-bar-4.json), [`worked-unphase-two-bars-cycle-1-half`](../fixtures/contract-0.7/ops/worked-unphase-two-bars-cycle-1-half.json) |
| `coincidence`, cycles of 3 `bars` and 4 `bars`, count 2 | `periodBars` 12; the points are bar 1 and bar 13 = 8,992,000/7 = frame 1,284,571 with remainder 3/7 | [`worked-coincidence-3-and-4-bars-count-2`](../fixtures/contract-0.7/ops/worked-coincidence-3-and-4-bars-count-2.json) |
| `window` [140,000, 190,000), division 2 | three ticks: bar 2 span 2 fraction 1/2 (frame 144,000), the join (bar 3 span 1 fraction 0, 164,571 3/7) and bar 3 span 1 fraction 1/2 (188,571 3/7). [140,000, 165,000) and [165,000, 190,000) tile it, under both assignments, the join belonging to the left window | [`worked-window-140000-190000-division-2`](../fixtures/contract-0.7/ops/worked-window-140000-190000-division-2.json) and the four `worked-window-tiling-…` files |
| `count` [0, 388,572), division 40,000, `time` | 240,001 (above the 200,000 `positions` limit: `count` has no position cap). The division is available in segment 1 (a span is 41,142 6/7 frames) and unavailable in segment 2's spans 2 and 3 (32,000 frames, a step of 4/5 of a frame), so `unavailableSpans` holds two runs, bars 3 to 4 | [`worked-count-0-388572-division-40000-two-runs`](../fixtures/contract-0.7/ops/worked-count-0-388572-division-40000-two-runs.json) |

### The `changes` member

`changes` is a member of **every** operation's request from 0.7 (optional; absent and `[]` mean one segment). At 0.1 to 0.6 it is an **unknown field**, exactly as `operation` is at 0.1: `invalid-field`, rule `unknown-field`, field `changes`, even when it is an empty list ([`changes-at-0-6-is-an-unknown-field-grid`](../fixtures/contract-0.7/raw/changes-at-0-6-is-an-unknown-field-grid.json), [`-resolve`](../fixtures/contract-0.7/raw/changes-at-0-6-is-an-unknown-field-resolve.json), [`-window`](../fixtures/contract-0.7/raw/changes-at-0-6-is-an-unknown-field-window.json)). Each entry is an object with four required members and no others:

| Member | JSON type | Meaning |
|--------|-----------|---------|
| `at` | object with one member, `bar` | Where the entry starts: the **start of that bar**. It is an object, not a bare `startBar`, so that a later version can add `span` and `fraction` without renaming |
| `at.bar` | integer | 2 to 1,010,000, and greater than the previous entry's `at.bar` (the entries are in strictly ascending bars) |
| `tempo` | object | The same object as the top-level `tempo` (decimal text, or from 0.5 a ratio `p/q`; `note`; `dotted`), from there on |
| `meter` | object | The same object as the top-level `meter`, from there on |
| `beatGrouping` | array of integers | The same list as the top-level one; its entries add up to **this entry's** `meter.numerator` |

**Entries are complete.** All of `tempo`, `meter` and `beatGrouping` are required in every entry; nothing is inherited from the entry before. The `sampleRate` is one per request: an entry that names it has an unknown field at `changes[i].sampleRate`. A zero-length segment cannot occur, because the starts are whole bars in strictly ascending order. **An entry identical to the one before it is accepted** (a no-op, see [When `changes` does nothing](#when-changes-does-nothing)). A change at bar 1,010,000, the last bar a coordinate may name, is accepted and defines that last bar, so it moves the end of the timeline ([The last bar and the terminal window](#the-last-bar-and-the-terminal-window)) ([`change-at-bar-1010000-is-accepted-and-defines-the-last-bar`](../fixtures/contract-0.7/ops/change-at-bar-1010000-is-accepted-and-defines-the-last-bar.json)); 256 entries are accepted ([`changes-256-entries-are-accepted`](../fixtures/contract-0.7/ops/changes-256-entries-are-accepted.json)) and the lowest `at.bar`, 2, is accepted ([`changes-at-bar-2-is-accepted`](../fixtures/contract-0.7/ops/changes-at-bar-2-is-accepted.json)).

### The refusals of `changes` and their order

The first failure ends the request and nothing is partly answered (D5 holds). `changes` is read straight after the timeline fields (`tempo`, `meter`, `beatGrouping`, `sampleRate`) and before the operation's own fields, so a fault in the request's own definition is reported before a fault in `changes` ([`changes-at-bar-1-is-refused`](../fixtures/contract-0.7/raw/changes-at-bar-1-is-refused.json) shows one entry), and a fault in `changes` before a fault in `points`, `window` or the others. In order: the list is an array; its count as supplied; then each entry in turn, and inside an entry: it is an object, then its members in the order `at`, `tempo`, `meter`, `beatGrouping`, each judged with the checks, rules and limits of the top-level member of that name and reported with the entry's path (`changes[1].tempo.value`). An unknown member is reported where its object is read: the entry's own members first, then `at`'s, then `tempo`'s and `meter`'s. The unknown-field check of the **root** is step 4 of [How a request is checked](#how-a-request-is-checked) and comes first.

| Case | Code | Rule or limit | Field |
|------|------|---------------|-------|
| `changes` at 0.1 to 0.6 (any value, `[]` included) | `invalid-field` | `unknown-field` | `changes` |
| `changes` is not an array | `invalid-field` | `wrong-type` | `changes` |
| an entry is not an object; `at` is not an object | `invalid-field` | `wrong-type` | `changes[i]`; `changes[i].at` |
| more than 256 entries, counted as supplied and before any entry is read | `limit-exceeded` | `changes-per-request` (256) | `changes` |
| an unknown member of an entry, of `at`, of `tempo` or of `meter` (`sampleRate` included) | `invalid-field` | `unknown-field` | `changes[i].x`, `changes[i].at.x`, `changes[i].tempo.x`, `changes[i].meter.x` |
| `at`, `at.bar`, `tempo`, `meter` or `beatGrouping` missing | `invalid-field` | `required` | `changes[i].at`, `changes[i].at.bar`, … |
| `at.bar` not a number (text, `null`) | `invalid-field` | `wrong-type` | `changes[i].at.bar` |
| `at.bar` written with a decimal point or an exponent | `invalid-field` | `whole-number` | `changes[i].at.bar` |
| `at.bar` below 2 (bar 1, 0 or negative) | `invalid-field` | `allowed-range` | `changes[i].at.bar` |
| `at.bar` above 1,010,000, as written (a value too large for any integer included) | `limit-exceeded` | `bar-number` (1,010,000) | `changes[i].at.bar` |
| `at.bar` not greater than the previous entry's (equal or lower) | `invalid-field` | **`change-order`** (new) | `changes[i].at.bar` |
| a fault in an entry's `tempo`, `meter` or `beatGrouping` | as the top-level field | as the top-level field | `changes[i].tempo.value`, `changes[i].tempo.note`, `changes[i].meter.numerator`, `changes[i].meter.denominator`, `changes[i].beatGrouping`, `changes[i].beatGrouping[j]` |

The message of the new refusals: "Changes[0] at bar must be 2 or more: the tempo and meter of the request hold up to the first change." (`allowed-range`), "Changes[1] at bar must be greater than the bar of the change before it." (`change-order`), "The request lists more than 256 changes." ([`changes-257-entries-are-refused-before-any-is-read`](../fixtures/contract-0.7/raw/changes-257-entries-are-refused-before-any-is-read.json)); a fault of an entry's tempo, meter or grouping has the wording of the top-level field with the entry's path. The raw cases are under [`fixtures/contract-0.7/raw/`](../fixtures/contract-0.7/raw/): `changes-at-bar-0`, `-1`, `-minus-1`, `-1010001`, `-is-text`, `-written-with-a-decimal-point`, `changes-at-not-an-object`, `changes-bar-repeated`, `changes-bars-in-descending-order`, `changes-entry-not-an-object`, the five `changes-entry-without-…` cases, `changes-grouping-entry-zero`, `changes-grouping-sum-against-the-entrys-own-meter`, `changes-meter-denominator-3`, `changes-not-a-list`, `changes-tempo-ratio-denominator-zero`, `changes-tempo-zero-at-the-second-entry`, `changes-unknown-member-in-at` and `changes-unknown-member-sample-rate`.

**A typed Rust request has the same checks.** Every typed request has `changes: Vec<TypedChange>`; the version gate is the first value check of every typed operation (a typed request below 0.7 with a non-empty `changes` gets the decoder's `unknown-field` error at `changes`; an empty list is the same request at any version), then the timeline fields, then `changes`, then the operation's own fields. `ContractVersion::timeline_changes()` is the one place a version selects the behaviour (see the [integration guide](api.md#contract-07-tempo-and-meter-maps)).

### Segments, bar 1 and the bars before it

The request's top-level `tempo`, `meter` and `beatGrouping` are **segment 1**. It holds from the start of time, **through every bar before bar 1 (bars 0 to −999) and bar 1**, up to the first `at.bar`. Bar 1 still starts at frame 0, so nothing before bar 2 can change, and a bar before bar 1 is laid out with segment 1's bar length: a count-in at another tempo is not expressible in 0.7 ([`pre-roll-with-a-later-change-resolve-bar-0`](../fixtures/contract-0.7/ops/pre-roll-with-a-later-change-resolve-bar-0.json), [`-resolve-bar-minus-1`](../fixtures/contract-0.7/ops/pre-roll-with-a-later-change-resolve-bar-minus-1.json) and [`-window-across-zero`](../fixtures/contract-0.7/ops/pre-roll-with-a-later-change-window-across-zero.json): a change at bar 2 does not touch bar 0, bar −1 or a window across frame 0). Allowing an `at.bar` of 1 or below later is additive: the refusal moves, and the `changes` shape does not change.

Bar *b* starts at *start*(*b*): for *b* of 1 or below, (*b* − 1) × *B*₁ with *B*₁ segment 1's bar length; for a bar in the segment that starts at bar *s* (at the exact time *T*), *T* + (*b* − *s*) × *B* with *B* that segment's bar length. *T* of the next segment is that sum at its own start bar, exact: the start of a bar is the exact sum of the lengths before it, never re-anchored and never rounded.

### The join

1. The join is the **exact** start of the later bar: the sum of the earlier segment's bar lengths (1,152,000/7 frames in the example, a remainder and not a rounded frame). The later segment is laid out from there.
2. An instant exactly at the join is in the **later** bar, in its first span (the rule of 0.3: a time on a bar line belongs to the later bar). Every tick of the earlier segment is strictly before it, and the earlier last bar lists no tick at its end.
3. `locate` is exact on both sides (frames 164,571 and 164,572 above). A quantized `locate` finds its neighbours across the join: the nearest tick may be the last tick of the earlier segment's last bar or the first tick of the next one, and a tie goes to the later tick ([`locate-quantized-just-before-the-join-snaps-to-the-first-tick-of-bar-3`](../fixtures/contract-0.7/ops/locate-quantized-just-before-the-join-snaps-to-the-first-tick-of-bar-3.json), [`-just-after-…`](../fixtures/contract-0.7/ops/locate-quantized-just-after-the-join-snaps-to-the-first-tick-of-bar-3.json), [`locate-quantized-tie-across-the-join-takes-the-later-tick`](../fixtures/contract-0.7/ops/locate-quantized-tie-across-the-join-takes-the-later-tick.json)).
4. `window` and `count` decide membership on the exact time, so adjacent windows tile across a join under both assignments; the half-frame shift of `nearest-frame` applies to the window ends and never to the join. With a join at frame 82,687 1/2, the window [82,687, 82,688) by `time` holds it (it is in the bin of its floor frame), and by `nearest-frame` it belongs to [82,688, 82,689) and not to [82,687, 82,688) ([`window-time-at-the-join-takes-the-floor-frame`](../fixtures/contract-0.7/ops/window-time-at-the-join-takes-the-floor-frame.json), [`window-nearest-frame-at-the-join-before-the-half-frame`](../fixtures/contract-0.7/ops/window-nearest-frame-at-the-join-before-the-half-frame.json), [`window-nearest-frame-at-the-join-after-the-half-frame`](../fixtures/contract-0.7/ops/window-nearest-frame-at-the-join-after-the-half-frame.json)).
5. Every measure (below) is continuous at the join: no jump, no gap, no overlap.
6. The change is instantaneous. There is no ramp.

### Measures: how a duration is counted where bars differ

Every unit has a **measure** *m*(*t*): an exact, strictly increasing, piecewise-linear function of the time *t*, with *m*(0) = 0 at bar 1, beat 1.

| Unit | Measure *m*(*t*) | Linear where |
|------|------------------|--------------|
| `frames`, `seconds` | *t*, or *t* ÷ `sampleRate`: elapsed time | everywhere |
| `whole-notes` | the whole notes elapsed: in each segment the elapsed frames ÷ that segment's whole-note length (set by the tempo and the counted note, not by the meter) | in each segment |
| `bars` | **bar space**: (*bar* − 1) + (*t* − *start*(*bar*)) ÷ the length of that bar. A bar is one unit, whatever its length | in each bar |
| `spans` | the **span count**: every beat span is one unit, whatever its length (the 0.4 definition over the map: the bars before × the spans a bar of their segment has, plus the span, plus its fraction) | in each span |

In one segment the first, second and fourth are exactly the lengths of 0.4 to 0.6 (`bars`: elapsed ÷ *B*). Then:

- **`offset`** by an amount of a unit moves the measure: the target *t*′ solves *m*(*t*′) = *m*(*t*) + amount. It is exact and invertible (+*n* then −*n* returns the coordinate exactly). `frames` and `seconds` are elapsed time. A target below bar −999 is `pre-roll-bars` and above bar 1,010,000 is `bar-number`, as at 0.6; `before-origin` is not raised at 0.7.
- **`phase` and `unphase`** count in the cycle's own unit: position (*m*(*t*) − *m*(*anchor*)) ÷ the cycle length, the cycle index its floor, the phase the rest in [0, 1). A boundary belongs to the later cycle, as at 0.4.
- **`coincidence`** finds the period and the points in one measure ([below](#coincidence-over-a-map)).
- **`grid`**: each bar of the range takes its beat groups, bar length and available divisions from its segment. `startBar` and `barCount` keep their limits, and the 200,000 `positions` check is made before anything is built.
- **`resolve`** (and the coordinates of `reexpress`, `offset`, `phase`, `unphase` and `coincidence`): a coordinate's `span` is judged against the number of beat spans **of its bar's segment** (`allowed-range` at `points[i].span`; the message names that number: "Points[0] span must be from 1 to 2." in a bar of two spans). A bar of three spans accepts span 3, a bar of two refuses it ([`span-count-differs-per-bar-span-3-is-accepted-in-bar-3`](../fixtures/contract-0.7/ops/span-count-differs-per-bar-span-3-is-accepted-in-bar-3.json), [`span-count-differs-per-bar-span-3-is-refused-in-bar-2`](../fixtures/contract-0.7/raw/span-count-differs-per-bar-span-3-is-refused-in-bar-2.json)). A point's `divisions` are those available in its span of its bar.
- **`locate`** finds the segment of the time, then the coordinate as before; a bar above 1,010,000 is `bar-number` and one below the floor `pre-roll-bars`, as at 0.6.
- **`window` and `count`: no walk from bar 1.** The work is one pass over the segments the interval overlaps (each a whole number of bars times the per-bar count, plus at most two cut bars at the ends of the interval, since a join is a bar line), the same method as 0.4 per segment. The positions limit and the lack of one for `count` are unchanged.
- **`cycleFrames`** (and `unphase`'s `loopCycles` and `loopFrames`) is reported only for a cycle in `frames` or `seconds`: a cycle in `bars`, `whole-notes` or `spans` has no constant length in frames over a map, and the absence says nothing else ([`worked-phase-two-bars-at-bar-4`](../fixtures/contract-0.7/ops/worked-phase-two-bars-at-bar-4.json)).

### The last bar and the terminal window

The last bar a position may be in is **bar 1,010,000** at every version (`bar-number`). The end of the timeline *L* is the **end of bar 1,010,000**: with a map, the start of bar 1,010,001 computed through the segments, in place of 1,010,000 × *B*. The lowest time is the start of bar −999, −1,000 × *B*₁ (a bar before bar 1 has segment 1's length). A `window` or `count` may end at most at ⌈*L*⌉ for `time` and ⌈*L* + 1/2⌉ for `nearest-frame`; a larger end is `limit-exceeded`, limit `bar-number`, at `window.endFrameExclusive`. A located time at or after *L*, or an offset target or coordinate in bar 1,010,001, is `bar-number`, with the paths of 0.6. For a map with no effective change *L* and both endpoints equal their no-map values exactly: at 120 quarter-note BPM, 4/4 and 48 kHz *L* = 96,960,000,000, the endpoints are 96,960,000,000 (`time`) and 96,960,000,001 (`nearest-frame`), and one more is refused ([`terminal-no-op-map-time-endpoint-accepted`](../fixtures/contract-0.7/ops/terminal-no-op-map-time-endpoint-accepted.json), [`terminal-no-op-map-time-one-past-refused`](../fixtures/contract-0.7/raw/terminal-no-op-map-time-one-past-refused.json), [`terminal-no-op-map-nearest-frame-endpoint-accepted`](../fixtures/contract-0.7/ops/terminal-no-op-map-nearest-frame-endpoint-accepted.json), [`terminal-no-op-map-nearest-frame-one-past-refused`](../fixtures/contract-0.7/raw/terminal-no-op-map-nearest-frame-one-past-refused.json)). A change at bar 1,010,000 changes *L*, because the last bar takes that segment's length: with 121 quarter-note BPM from bar 1,010,000 (a last bar of 11,520,000/121 frames), *L* = 96,959,999,206 74/121 (not a whole frame), the endpoints are 96,959,999,207 (`time`) and 96,959,999,208 (`nearest-frame`), and the last whole frame before *L*, 96,959,999,206, is in bar 1,010,000 ([`terminal-change-at-bar-1010000-time-endpoint-accepted`](../fixtures/contract-0.7/ops/terminal-change-at-bar-1010000-time-endpoint-accepted.json), [`…-nearest-frame-endpoint-accepted`](../fixtures/contract-0.7/ops/terminal-change-at-bar-1010000-nearest-frame-endpoint-accepted.json), [`terminal-change-at-bar-1010000-time-one-past-refused`](../fixtures/contract-0.7/raw/terminal-change-at-bar-1010000-time-one-past-refused.json), [`terminal-change-locate-the-frame-at-the-end-is-refused`](../fixtures/contract-0.7/raw/terminal-change-locate-the-frame-at-the-end-is-refused.json), [`terminal-change-bar-1010001-is-refused`](../fixtures/contract-0.7/raw/terminal-change-bar-1010001-is-refused.json)).

### `unavailableSpans` over a map

Eight operations emit the list: `grid`, `resolve`, `locate`, `offset`, `unphase`, `coincidence`, `window` and `count` (`reexpress` and `phase` have none and gain none). Whether a division is available in a span depends on the segment of the bar (its tempo and groups), so **when a request has at least one change** each entry is `{division, span, firstBar, lastBar, reason, framesPerStep}`: a **run** of consecutive bar numbers (`firstBar` to `lastBar`, inclusive) in which that division is unavailable in that span with that `framesPerStep`. Adjacent bars with an equal triple merge into one run, across segments, and **a bar that is not a reported bar never belongs to a run**. Entries are ordered by division, then span, then `firstBar`. A request with no `changes`, or with `changes: []`, gets the 0.6 list: no new members, the same entries, the same scope and order ([Unavailable spans](#unavailable-spans)).

| Operation | The bars reported when the request has changes |
|-----------|-----------------------------------------------|
| `grid` | every bar of the range, `startBar` to `startBar` + `barCount` − 1, every span of each ([`unavailable-scope-grid-every-bar-of-the-range`](../fixtures/contract-0.7/grid/unavailable-scope-grid-every-bar-of-the-range.json)) |
| `resolve` | the bar of each answered point, every span of each ([`…-resolve-bars-2-and-3-merge-across-the-join`](../fixtures/contract-0.7/ops/unavailable-scope-resolve-bars-2-and-3-merge-across-the-join.json), [`…-resolve-bars-2-and-100-two-runs`](../fixtures/contract-0.7/ops/unavailable-scope-resolve-bars-2-and-100-two-runs.json)) |
| `offset` | the bar of each answered **target**, every span of each, not the bar an item starts in ([`unavailable-scope-offset-bars-of-the-targets-only`](../fixtures/contract-0.7/ops/unavailable-scope-offset-bars-of-the-targets-only.json)) |
| `unphase` | the bar of each answered point, every span of each ([`unavailable-scope-unphase-bars-of-the-answered-points`](../fixtures/contract-0.7/ops/unavailable-scope-unphase-bars-of-the-answered-points.json)) |
| `locate` | the bar of each located coordinate and of each `nearestTick`, every span of each ([`unavailable-scope-locate-bars-of-the-point-and-of-the-nearest-tick`](../fixtures/contract-0.7/ops/unavailable-scope-locate-bars-of-the-point-and-of-the-nearest-tick.json)) |
| `coincidence` | the bar of the anchor and of every returned point (with `count` 0, the anchor's bar alone), every span of each ([`unavailable-scope-coincidence-bars-of-the-anchor-and-the-points`](../fixtures/contract-0.7/ops/unavailable-scope-coincidence-bars-of-the-anchor-and-the-points.json)) |
| `window`, `count` | the bars the interval touches, **only the spans it touches** (the 0.4 rule, now per bar); an empty window reports none ([`unavailable-scope-window-only-the-spans-it-touches`](../fixtures/contract-0.7/ops/unavailable-scope-window-only-the-spans-it-touches.json), [`…-window-touches-part-of-a-run`](../fixtures/contract-0.7/ops/unavailable-scope-window-touches-part-of-a-run.json), [`…-count-touches-part-of-a-run`](../fixtures/contract-0.7/ops/unavailable-scope-count-touches-part-of-a-run.json)) |

**A query for bars 2 and 100 reports bars 2 and 100 and nothing between them.** A `resolve` of one point in bar 2 and one in bar 100 lists the runs [2, 2] and [100, 100] even when bars 3 to 99 are unavailable in the same way; a caller who wants the stretch asks `grid` or `count` over it.

**The cap.** One list holds at most 10,000 entries, counted after the runs are merged. A longer list is `limit-exceeded` with the limit `unavailable-entries` (10,000), **no `field`** (it is a computed bound on a derived list, as `positions` is: no one request member is at fault), and a `suggestion`, "Use fewer divisions, fewer changes or a narrower range." ([`unavailable-entries-10001-grid-is-refused`](../fixtures/contract-0.7/raw/unavailable-entries-10001-grid-is-refused.json)):

```json
{"kind":"error","version":"0.7","code":"limit-exceeded","limit":{"name":"unavailable-entries","value":"10000"},"message":"This request would list more than 10000 unavailable spans.","suggestion":"Use fewer divisions, fewer changes or a narrower range."}
```

Exactly 10,000 entries are accepted (the boundary is tested at run time; that large success is not a stored fixture). Without `changes` a list has at most 2,048 entries, so only a request with changes can reach the cap. **It is the last refusal decided before the result is returned**, so it never hides an earlier error: for `grid`, all validation (including `changes`), then `positions`, then `unavailable-entries`; for `window`, validation, the lowest start (`pre-roll-bars`), the endpoint (`bar-number`), `positions`, then `unavailable-entries`; for `count`, validation, the endpoint, then `unavailable-entries`; for `resolve`, `offset`, `unphase`, `locate` and `coincidence`, each item (or the anchor, the period and the points) in request order, an item failure first, then `unavailable-entries` once every item is answered. When `positions` and `unavailable-entries` both apply, `positions` wins ([`unavailable-entries-precedence-grid-positions-win`](../fixtures/contract-0.7/raw/unavailable-entries-precedence-grid-positions-win.json), [`…-count-endpoint-wins`](../fixtures/contract-0.7/raw/unavailable-entries-precedence-count-endpoint-wins.json), [`…-resolve-item-failure-wins`](../fixtures/contract-0.7/raw/unavailable-entries-precedence-resolve-item-failure-wins.json)).

### `coincidence` over a map

The cycles still share **one anchor** (as at 0.4): the points are the anchor plus *k* periods in the measure of their unit. With `changes` (any non-empty list, a no-op included), every cycle must belong to one **class**: elapsed time (`frames` and `seconds` together), `whole-notes`, `bars` or `spans`. The first cycle whose class differs from the first cycle's is `invalid-field`, rule `unit-mix`, at `cycleLengths[j].unit`, with the message "Cycle lengths must be in one kind of unit when changes are present: all elapsed (frames and seconds), all whole-notes, all bars or all spans." ([`worked-unit-mix-bars-with-seconds`](../fixtures/contract-0.7/raw/worked-unit-mix-bars-with-seconds.json)); this is decided by the request's shape, whatever the meter (without changes the 0.4 rule and message stand). The period is the least common multiple of the lengths in that measure and is reported in the class's own member:

| Class | Period members |
|-------|----------------|
| elapsed (`frames`, `seconds`) | `periodFrames` and `periodSeconds` (reduced fractions, together) |
| `spans` | `periodSpans` |
| `bars` | **`periodBars`** (new): the period in bars, present only for an all-`bars` request **with changes** |
| `whole-notes` | **`periodWholeNotes`** (new): the period in whole notes, present only for an all-`whole-notes` request **with changes** |

The members are written in the order `periodFrames`, `periodSeconds`, `periodSpans`, `periodBars`, `periodWholeNotes` (at most the members of one class are present). A request without changes is answered as at 0.6. **Differently anchored cycles are not covered** (as at 0.4): over durations that vary, the instants at which two differently anchored cycles meet have no closed form and no bound on the search, so 0.7 neither adds nor implies them.

### When `changes` does nothing

- **Omitted `changes` and `changes: []` are the same request** at 0.7: the same answer, byte for byte, for every operation (the 0.6 answer with the version changed). The decoder treats an empty list as no list, and a typed empty vector is the same request.
- **A non-empty list that repeats the same tempo, meter and grouping** (a no-op map: an entry at bar 2 and another at bar 5 equal to the top level, for example) **keeps the timing exactly**: every frame, remainder, coordinate, tick, count, window membership, offset, phase, cycle index, *L* and both window endpoints equal the answer without a map. It is still a map, so it follows the map rules for what is metadata or a compatibility choice, and only for these three: (1) `unavailableSpans` entries carry `firstBar` and `lastBar` and are scoped to the reported bars (the list can be shorter or longer than the no-map list); (2) `coincidence` accepts one class of cycle only, so a mix that 0.6 accepted (`bars` with `seconds`) is `unit-mix`, and its period is reported in the class's own member (`periodBars` or `periodWholeNotes`, not `periodFrames` and `periodSeconds`, for those classes); (3) `phase` and `unphase` report `cycleFrames` (and `unphase`'s `loopCycles` and `loopFrames`) only for a `frames` or `seconds` cycle. Fixtures place each no-op map beside its no-map twin: [`no-op-window-division-30000-no-op-map`](../fixtures/contract-0.7/ops/no-op-window-division-30000-no-op-map.json) and [`…-no-map-twin`](../fixtures/contract-0.7/ops/no-op-window-division-30000-no-map-twin.json), [`no-op-phase-2-bars-no-op-map`](../fixtures/contract-0.7/ops/no-op-phase-2-bars-no-op-map.json) and its twin, [`no-op-coincidence-2-and-3-bars-no-op-map`](../fixtures/contract-0.7/ops/no-op-coincidence-2-and-3-bars-no-op-map.json) and its twin; the empty-list pairs are `grid-changes-empty-list` / `-omitted`, `resolve-changes-…`, `count-changes-…`.

### An accumulated remainder can be unrepresentable

The largest frame address does not grow: every bar is at most as long as the longest bar of any segment, so the end of the timeline is at most 1,010,000 times that, the corner of 0.5 and 0.6 (about 6.2 × 10²³, far below 2^127 − 1). What changes is the **remainder**. A bar start is a sum of up to 256 exact bar lengths, each a rational whose denominator comes from its tempo, and the denominator of the sum is the least common multiple of those. With ordinary tempos (120, 133.5, 400/3) it stays small. With several different ratio tempos of 12 digits it grows by about 12 digits a segment and passes 2^127 − 1 (about 39 digits) after four: **a request with several different rational tempos can have a required output above the bound**. **The reach is narrower than "ordinary tempos stay small" suggests, and it is a property of the number of DISTINCT tempo values, not of the number of segments** (a repeated tempo adds nothing): the advisory review measured, on `resolve` of the last bar of a map with one 4/4 bar per segment at 48 kHz, a refusal once the bar start sums **30 distinct integer tempos** (100, 101, 102, ...; a 30-segment map answers and a 31-segment map is refused), **18 distinct one-decimal tempos** (100.0, 100.1, ...; an 18-segment map answers and a 19-segment map is refused) or **38 distinct tempos** drawn from the integers 90 to 129 (the review's wording, taken as the same count of tempos summed); a 10,000-point `resolve` on a 256-segment map of one-decimal tempos stopped at `points[82]`, and `grid` is refused the same way. A realistic map that uses about 20 to 30 different BPM values cannot be asked about its later bars; a map that cycles among a handful of tempos (as the 256-change measurement in the checkpoint does) is unaffected. Refusing, never approximating, is the decision recorded in D4 and accepted at the B4 approval; a later increment may change what an output may carry, and nothing in 0.7 does. The cost follows the entropy of the tempos: the review measured about 0.41 s on the release command line tool for a 256-entry map of distinct 12-digit ratio tempos (a one-frame `count`), against 0.05 to 0.15 s for one-decimal tempos. That output is `unrepresentable-value` (rule `exact-value-bound`, limit `exact-integer-magnitude`) naming the point or item (`points[0]`), as everywhere: no approximation, and no refusal of a wide intermediate. The corner is two fixtures: four coprime 12-digit tempos, one a bar, answer bar 4 ([`remainder-four-coprime-12-digit-tempos-answer-bar-4`](../fixtures/contract-0.7/ops/remainder-four-coprime-12-digit-tempos-answer-bar-4.json)) and refuse bar 5 ([`remainder-four-coprime-12-digit-tempos-refuse-bar-5`](../fixtures/contract-0.7/raw/remainder-four-coprime-12-digit-tempos-refuse-bar-5.json), `unrepresentable-value` at `points[0]`); a 16-segment map of small tempos stays representable ([`remainder-a-16-segment-map-of-small-tempos-stays-representable`](../fixtures/contract-0.7/ops/remainder-a-16-segment-map-of-small-tempos-stays-representable.json)). **The limit of 256 changes bounds the input only; where a refusal begins depends on the tempo sequence.** A map of 256 changes that alternates two tempos answers bar 257, while a map of one-decimal tempos that are all different (100.0, 100.1, ...) answers bar 18 and refuses bar 19, at the point that asks for it (`points[18]`). Three tests in `crates/timetravel-engine/tests/maps.rs` pin this with requests built at run time (no fixture file, no committed bytes): `remainder_one_decimal_distinct_tempos_stay_exact_to_bar_18`, `remainder_one_decimal_distinct_tempos_refuse_bar_19_at_its_point` and `remainder_a_256_change_map_of_two_repeating_tempos_stays_exact_at_bar_257`. Their expected values were derived with Python fractions (`remainder-threshold.py` in the intent record), not with the engine. The 30-integer-tempo and 38-tempo figures above remain reviewer evidence from one run; the one-decimal figure is now pinned (a start that sums 17 distinct tempos answers; the start that sums 18 is refused).

### Version negotiation and what 0.7 does not do

`changes` at 0.1 to 0.6 is an unknown field, so a request may use it only under the version that defines it (see [Version negotiation](#version-negotiation)); 0.7 adds no other field and no operation. A ratio tempo is valid in an entry, as at the top level ([`ratio-tempo-in-a-map-resolve`](../fixtures/contract-0.7/ops/ratio-tempo-in-a-map-resolve.json), [`ratio-tempo-in-a-map-offset-whole-note`](../fixtures/contract-0.7/ops/ratio-tempo-in-a-map-offset-whole-note.json)). Not in 0.7: tempo ramps, sample-rate changes, a change before bar 2 (a count-in at another tempo), a change inside a bar, differently anchored cycles in `coincidence`, the public exact-arithmetic crate and a viewer that sends `changes` (the viewer is unchanged and still sends 0.1 decimal requests).

## Pulse trains (from 0.8)

Version 0.8 adds two operations that describe a **pulse train**: a regular series of instants, one every cycle length, counted from an anchor. `pulses` lists the pulses that fall inside a half-open range of whole frames, and `pulse-count` says how many there are without building them. A train is the same kind of thing as the cycles of `phase` and `unphase`, laid out forward and backward from the anchor and asked for by window, as `window` asks for ticks. Everything else is unchanged: 0.8 keeps the ten earlier operations, the ratio tempo, the positions before bar 1, `changes`, every error code and every limit of 0.7, and a request without `operation` is still the grid.

### The pulse and its cycle index

The **measure** of an instant is the one that [`phase`, `unphase` and `coincidence` use](#measures-how-a-duration-is-counted-where-bars-differ) for the cycle length's unit: elapsed frames or seconds; whole notes elapsed; bar space (a bar is one unit whatever its length); or the span count (a span is one unit). For a whole number *k*, **pulse *k* is the instant whose measure is the anchor's measure plus *k* times the cycle length**. *k* is the **cycle index**: the anchor is pulse 0 and a pulse before the anchor has a negative index (`"-1"`, written as canonical signed decimal text). Across a tempo or meter change a `whole-notes`, `bars` or `spans` train follows its unit, so the steps between pulses change length in frames, while a `frames` or `seconds` train keeps its elapsed time. In the bars before bar 1 the measure is the first segment's, as everywhere in 0.7, so a count-in is laid out with the opening tempo and meter even when a `changes` entry follows. There is no minimum cycle length: one shorter than a frame is valid and its pulses stay distinct. Pulses exist only on the timeline, from the start of bar −999 to the end of bar 1,010,000 (that end is not a pulse); a pulse outside it is never listed or counted, whatever its frame.

An example, [`fixtures/contract-0.8/ops/pulses-3-8-whole-notes-from-bar-1-one-tempo.json`](../fixtures/contract-0.8/ops/pulses-3-8-whole-notes-from-bar-1-one-tempo.json): at 120 quarter-note BPM, 4/4 and 48 kHz a whole note is 96,000 frames, so a pulse every 3/8 of a whole note is every 36,000 frames. The window [0, 288,000) holds eight pulses, cycle 0 to 7; the fourth (frame 108,000) lies past the bar line, in bar 2.

```json
{"version":"0.8","operation":"pulses","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"cycleLength":{"amount":{"numerator":"3","denominator":"8"},"unit":"whole-notes"},"anchor":{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}}},"window":{"firstFrame":"0","endFrameExclusive":"288000"}}
```

```json
{"kind":"pulses-result","version":"0.8","window":{"firstFrame":"0","endFrameExclusive":"288000","frameCount":"288000"},"positions":[{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"0","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"0","denominator":"1"},"frames":["0"],"cycle":"0"},{"coordinate":{"bar":1,"span":2,"fraction":{"numerator":"1","denominator":"2"}},"time":{"frame":"36000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"3","denominator":"4"},"frames":["36000"],"cycle":"1"},{"coordinate":{"bar":1,"span":4,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"72000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"3","denominator":"2"},"frames":["72000"],"cycle":"2"},{"coordinate":{"bar":2,"span":1,"fraction":{"numerator":"1","denominator":"2"}},"time":{"frame":"108000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"9","denominator":"4"},"frames":["108000"],"cycle":"3"},{"coordinate":{"bar":2,"span":3,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"144000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"3","denominator":"1"},"frames":["144000"],"cycle":"4"},{"coordinate":{"bar":2,"span":4,"fraction":{"numerator":"1","denominator":"2"}},"time":{"frame":"180000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"15","denominator":"4"},"frames":["180000"],"cycle":"5"},{"coordinate":{"bar":3,"span":2,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"216000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"9","denominator":"2"},"frames":["216000"],"cycle":"6"},{"coordinate":{"bar":3,"span":3,"fraction":{"numerator":"1","denominator":"2"}},"time":{"frame":"252000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"21","denominator":"4"},"frames":["252000"],"cycle":"7"}]}
```

The same request with `"operation":"pulse-count"` ([`pulse-count-3-8-whole-notes-from-bar-1-one-tempo`](../fixtures/contract-0.8/ops/pulse-count-3-8-whole-notes-from-bar-1-one-tempo.json)) answers `{"kind":"pulse-count-result","version":"0.8","window":{"firstFrame":"0","endFrameExclusive":"288000","frameCount":"288000"},"count":"8"}`. The windows [0, 72,000), [72,000, 144,000) and [144,000, 288,000) hold 2, 2 and 4.

### The fields

| Field | JSON type | Required | Meaning and allowed values | Refused with |
|-------|-----------|----------|----------------------------|--------------|
| `version`, `operation` | | yes | `"0.8"`, and `"pulses"` or `"pulse-count"` (elsewhere at 0.8 `operation` stays optional and defaults to `grid`) | step 3b |
| `tempo`, `meter`, `beatGrouping`, `sampleRate` | as for the grid | yes | Exactly the grid's fields, rules and errors | as for the grid |
| `changes` | array of objects | no | As in every 0.7 operation ([Tempo and meter maps](#tempo-and-meter-maps-from-07)); allowed, and the train follows the segments | as at 0.7 |
| `window` | object | yes | `{firstFrame, endFrameExclusive}`: two whole numbers, signed as from 0.6, the end at or after the first; the first frame not below the floor and the end not above the endpoint (below) | `required`; `decimal-text`; `allowed-range` at `window.endFrameExclusive`; `limit-exceeded`, `pre-roll-bars` at `window.firstFrame` or `bar-number` at `window.endFrameExclusive` |
| `cycleLength` | object | yes | `{amount, unit}` exactly as the cycle length of `phase`: an unsigned fraction in any terms, greater than zero, and one of `frames`, `seconds`, `whole-notes`, `bars` or `spans` ([Inputs shared by the 0.4 operations](#the-inputs-shared-by-the-04-operations)) | `required`; `decimal-text`; `positive-whole-number` at `cycleLength.amount.denominator`; `greater-than-zero` at `cycleLength.amount`; `unrepresentable-value`; `allowed-value` at `cycleLength.unit` |
| `anchor` | object | no, default bar 1, span 1, fraction 0 | An instant, as the anchor of `phase`: exactly one of a coordinate, a frame with an optional remainder, or seconds. It is pulse 0 and need not be a grid tick. A request that leaves it out gets the origin, frame 0 | `item-form`; the instant's own rules; `limit-exceeded` |
| `assign` | string | no, default `"time"` | `"time"` or `"nearest-frame"`, as for `window` | `allowed-value` |
| `frameRounding` | string | no, `pulses` only | `"nearest"` adds `nearestFrame` to every pulse. **`frameRounding` is an unknown field in `pulse-count`**, as it is in `count` | `allowed-value` |

`divisions` is an unknown field in both operations: a pulse is a position of the train, not of the grid's ticks, so it has no divisions and the answer lists no `unavailableSpans`. Any other field an operation does not define is `unknown-field`, and the message names the operation (`The request has a field the pulses operation does not define: divisions.`).

**The wire member `cycleLength` is the typed field `cycle_length`.** On the wire the cycle length is the one member `cycleLength`, named as in `phase` and `unphase`, and its errors name its own paths (`cycleLength.amount.numerator`, `cycleLength.unit`). In the Rust library's typed request ([`TypedPulsesRequest`](api.md#contract-08-pulse-trains), `cycle_length: TypedCycleLength`, the existing type) it is one field with the same errors at the same paths. The prose calls it the period. The word "period" in an existing result (`periodFrames`, `periodBars`, `periodWholeNotes`) means the meeting period of several cycles in `coincidence`, which is something else: a pulse answer has no period member. A typed request has no default, so its anchor is always written; the origin as the default applies only to a JSON request that leaves `anchor` out.

### Membership: the window, the two assignments and the clamp

The window is a half-open range of whole frames and the assignment is the one of `window`: with `assign: "time"` (the default) a pulse is in [*a*, *b*) when its exact time is, which is the same as its floor frame lying in [*a*, *b*); with `assign: "nearest-frame"` when its nearest frame (⌊*x* + 1/2⌋, an exact half going to the later frame) lies in [*a*, *b*). `nearest-frame` also adds `nearestFrame` to every pulse, as `frameRounding: "nearest"` does. The answer always carries the exact time; only membership and `nearestFrame` use rounding. At 140 BPM in 4/4 and 48 kHz a whole note is 82,285 5/7 frames, so a 3/8-whole-note train from the origin has pulse 4 at frame 123,428 4/7: under `time` it is in [120,000, 123,429), and under `nearest-frame` (nearest frame 123,429) it is in [123,429, 160,000) with pulse 5 (frame 154,285 5/7), leaving the first window empty.

**Adjacent windows tile.** [*a*, *b*) and [*b*, *c*) share the bound *b* under either rule, so a pulse (including one on or between frames at *b*) is in exactly one of them, and `pulse-count`[*a*, *b*) + `pulse-count`[*b*, *c*) = `pulse-count`[*a*, *c*). `pulse-count` equals the length of the `positions` of the same request, whichever assignment is used.

**Clamped to the timeline.** The train is unbounded in both directions, but the timeline is not: a pulse before the start of bar −999 or at or after the end of bar 1,010,000 does not exist, even when its frame would fall in the window. This matters under `nearest-frame`, where the frame is shifted by half a frame. At 120 BPM, 4/4 and 48 kHz the timeline is [−96,000,000, 96,960,000,000) frames. With a cycle length of 1/2 frame and window [−96,000,000, −95,999,999) under `nearest-frame`, one pulse is listed (cycle −192,000,000, at the start of bar −999, [`pulses-clamp-at-the-start-nearest-frame-keeps-one`](../fixtures/contract-0.8/ops/pulses-clamp-at-the-start-nearest-frame-keeps-one.json)): the pulse half a frame earlier has nearest frame −96,000,000 but is off the timeline. With a cycle length of one bar and the window [96,959,904,000, 96,960,000,001) under `nearest-frame` the one pulse is cycle 1,009,999, at the start of bar 1,010,000; the pulse at the end of the timeline is not a pulse ([`pulses-clamp-at-the-end-nearest-frame-keeps-one`](../fixtures/contract-0.8/ops/pulses-clamp-at-the-end-nearest-frame-keeps-one.json)). The lowest first frame and the highest end are those of `window` (0.6, [The floor](#the-floor), and 0.4, the terminal window): the first frame may not be below ⌊*F*⌋ for `time` or ⌊*F* + 1/2⌋ for `nearest-frame`, and the end not above ⌈*L*⌉ or ⌈*L* + 1/2⌉, with *F* the start of bar −999 and *L* the end of bar 1,010,000.

**Distinct pulses that round to the same frame keep their own cycle indices.** A pulse is identified by its exact time and its `cycle`, never by a frame, so two pulses in one sample are two positions, as two ticks in one sample are in `window`. With a cycle length of 1/2 frame from frame 0 and the window [0, 2) under `nearest-frame`, four pulses are listed: cycle −1 (time −1/2, in bar 0) and cycle 0 share nearest frame 0, and cycles 1 (time 1/2) and 2 (time 1) share nearest frame 1 ([`pulses-two-pulses-in-one-sample-nearest-frame`](../fixtures/contract-0.8/ops/pulses-two-pulses-in-one-sample-nearest-frame.json)). Under `time` the same window holds cycles 0 to 3 instead, and a pulse a quarter frame before the window's first frame can belong to it under `nearest-frame`.

### Bounds

- **`pulses` lists at most 10,000 pulses** (limit `pulses`, the size of `points-per-request`). The count is decided from the window **before any pulse is built**: more than 10,000 is `limit-exceeded`, limit `{"name":"pulses","value":"10000"}`, **with no `field`**, a message that names the count (`This request would list 10001 pulses; at most 10000 are listed.`) and a `suggestion` that names a shorter window, a longer cycle length and `pulse-count` (`Use a shorter window or a longer cycle length, or ask pulse-count, which answers 10001.`), as in [`pulses-over-10000-is-refused-and-names-the-count`](../fixtures/contract-0.8/raw/pulses-over-10000-is-refused-and-names-the-count.json).
- **`pulse-count` has no such limit.** It answers the count of any window up to 2^127 − 1: with a cycle length of one frame at 48 kHz, [0, 10,001) is `limit-exceeded` in `pulses` and `"10001"` in `pulse-count`, and [0, 96,960,000,000) is `"96960000000"`. A count above 2^127 − 1 is `unrepresentable-value`, `field` `window`, in both operations, and it is judged **before** the 10,000 limit because the limit's message needs a writable count ([`pulses-count-above-the-exact-bound-before-the-limit`](../fixtures/contract-0.8/raw/pulses-count-above-the-exact-bound-before-the-limit.json)).
- **A pulse whose own output cannot be written** (a time, remainder, coordinate, `elapsedSeconds`, `frames` or `cycle` with a component above 2^127 − 1) is `unrepresentable-value` at `window`, and no partial list is returned. `pulse-count` is not affected, because it builds nothing: on a map whose bar starts have a huge denominator (see [An accumulated remainder can be unrepresentable](#an-accumulated-remainder-can-be-unrepresentable)) `pulse-count` can answer where `pulses` refuses ([`pulses-unwritable-pulse-is-refused-where-the-count-answers`](../fixtures/contract-0.8/raw/pulses-unwritable-pulse-is-refused-where-the-count-answers.json)). A wide intermediate alone never refuses: only an output does.
- **The cycle index** is an output like any other. A rough bound from the contract's limits (the slowest tempo, 1 MHz, the longest whole note, at most 10,000 pulses in a one-frame window) puts the largest index a `pulses` answer can carry near 10^28, far below 2^127 − 1, so no valid request is known to reach the rule.
- The other limits are the existing ones: 256 `changes`, 1,048,576 request bytes, bar numbers up to 1,010,000 and 1,000 bars before bar 1.

### The checks, in order

`pulses` and `pulse-count` follow the fixed order of [How a request is checked](#how-a-request-is-checked): the first problem ends the request with one error, and each step runs over the whole request before the next starts. Steps 1 and 2 (size, document) and 3 (version) are unchanged. For these operations:

| Step | What is checked | Error and field |
|------|-----------------|-----------------|
| 3b | `operation`, in the set of the request's version | `operation` stays optional and an omitted one is `grid`; a value that is not a string is `wrong-type`. At 0.8 the set has twelve names. At 0.2 to 0.7 `pulses` and `pulse-count` are `invalid-field`, rule `allowed-value`, field `operation`, with the message of that version's own set, byte for byte the answer to any other unknown name; at 0.1 this step does not run and `operation` is `unknown-field` |
| 4 | Unknown fields, names only | the root first, in document order; then `tempo`; then `meter`; then `window`, `cycleLength` and its `amount`, `anchor` and its form. `divisions` (both) and `frameRounding` (`pulse-count`) are unknown fields. The members of the entries of `changes` are found where each entry is read, in step 5 |
| 5 | Shape, in the order of the fields | the timeline fields (`tempo`, `meter`, `beatGrouping`, `sampleRate`); then `changes` (the array, then each entry in order, with its unknown members, types and values in the order of the 0.7 refusals); then `window` (`firstFrame`, `endFrameExclusive`), `cycleLength` (`amount.numerator`, `amount.denominator`, `unit`), `anchor` (`item-form`, then its parts), `assign` and, for `pulses`, `frameRounding`: `required`, `wrong-type`, `decimal-text`, `item-form` |
| 6 | Values, in the same order | the timeline values; then `window`'s order (`allowed-range` at `window.endFrameExclusive`); then `cycleLength` (the denominator of 1 or more, the amount greater than zero, a component above 2^127 − 1, the unit); then `anchor` as an instant, **a coordinate anchor's bar limits first** (a bar above 1,010,000 is `limit-exceeded`, `bar-number`, and a bar below −999 is `pre-roll-bars`, both at `anchor.coordinate.bar`), then its span and its fraction; then `assign` and `frameRounding` |
| 7.1 | A frame or seconds anchor | its limits are derived, because it has no bar until located: below bar −999 `pre-roll-bars`, above bar 1,010,000 `bar-number`, both at `anchor`; a time whose reduced value has a component above 2^127 − 1 is `unrepresentable-value` at `anchor` |
| 7.2 | The window start | below ⌊*F*⌋ (`time`) or ⌊*F* + 1/2⌋ (`nearest-frame`): `limit-exceeded`, `pre-roll-bars`, at `window.firstFrame` |
| 7.3 | The window end | above ⌈*L*⌉ (`time`) or ⌈*L* + 1/2⌉ (`nearest-frame`): `limit-exceeded`, `bar-number`, at `window.endFrameExclusive` |
| 7.4 | The count | above 2^127 − 1: `unrepresentable-value`, `field` `window`. `pulse-count` ends here and returns the count |
| 7.5 | `pulses` only: the limit | above 10,000: `limit-exceeded`, limit `pulses`, no `field`, with the suggestion above |
| 7.6 | `pulses` only: each pulse, in ascending order | an output with a component above 2^127 − 1: `unrepresentable-value`, `field` `window`; no partial result |

What follows from the order:

- **The field order is `window`, `cycleLength`, `anchor`, `assign`, `frameRounding` in steps 4, 5 and 6 alike.** Step 4 takes the nested order the reference gives for 0.4 (`window`, then `cycleLength`, then `anchor`), and steps 5 and 6 follow it, so no field is judged first for one reason and last for another. An unknown name anywhere beats a shape fault anywhere, a shape fault beats a value fault, a value fault beats a derived fault. On the shipped `phase`, `unphase`, `coincidence` and `window` the order of `cycleLength` before `anchor`, a coordinate anchor's bar limits (step 6) beating every later field, and the window end before its first frame, then the floor, then the endpoint, are pinned by behaviour. The order of `window` before `cycleLength` before `anchor` is a decision of this contract, because no earlier operation has both a window and a cycle length: a window whose end is before its first frame beats a cycle-length fault and a coordinate-anchor bar fault ([`pulses-anchor-bar-above-the-limit-is-judged-before-assign`](../fixtures/contract-0.8/raw/pulses-anchor-bar-above-the-limit-is-judged-before-assign.json), [`pulses-first-frame-below-the-floor-before-the-end`](../fixtures/contract-0.8/raw/pulses-first-frame-below-the-floor-before-the-end.json)).
- A frame or seconds anchor out of range is judged only at 7.1. A window whose end is before its first frame is `allowed-range` (step 6), not `pre-roll-bars`. A first frame below the floor is judged before an end above the endpoint.
- **There is no cycle-summary step and no `unavailable-entries` step.** A pulse answer reports no cycle length in frames and lists no unavailable spans, so a cycle length is judged only as an input.
- A request whose count is above both 2^127 − 1 and 10,000 is `unrepresentable-value`, because the limit needs a writable count.
- A typed request has no encoded form: its version is checked first and it then runs from step 6, including the version gate (a non-empty `changes` below 0.7 is `unknown-field` at `changes`).

### Version negotiation and what 0.8 does not do

`pulses` and `pulse-count` may be used only under the version that defines them (see [Which version defines which operation](#which-version-defines-which-operation) and [Version negotiation](#version-negotiation)); 0.8 adds no other field, no result member to an earlier operation and no limit to an earlier operation. Not in 0.8: a train that changes its cycle length, several trains in one request, pulses beyond the ends of the timeline, a `divisions` list on a pulse, and a viewer that sends `pulses` (the viewer is unchanged and still sends 0.1 decimal requests).

## How a request is checked

A request is checked in one fixed order, and the first problem ends it with exactly one error, so the same bad request always gets the same error. No partial result is ever returned.

1. **Size.** More than 1,048,576 bytes of UTF-8 is `limit-exceeded`, limit `request-bytes`. Exactly 1,048,576 bytes is accepted.
2. **Document**, in this order: no bytes is `empty-input`; bytes that are not UTF-8 are `not-utf-8`; text that is not one valid JSON document (anything after the document included) is `not-json`; valid JSON nested more than 64 levels deep is `limit-exceeded`, limit `json-nesting-depth`; an object that repeats a key, at any depth, is `duplicate-key`; a root value that is not an object is `not-an-object`. These are all `malformed-request`, except the depth limit. One narrow case: a string holding an unpaired `\u` surrogate escape, such as `"\ud800"`, cannot be text and is `not-json`.
3. **Version:** `required`, `wrong-type`, `version-format`, then `unsupported-version` (see [Version negotiation](#version-negotiation)).
   - **3b. Operation (from 0.2).** In a 0.2, 0.3 or 0.4 request `operation` is optional and defaults to `grid`. A value that is not a string, `null` included, is `invalid-field` (field `operation`, rule `wrong-type`); a string outside the identified version's own set is `invalid-field` (rule `allowed-value`): `grid`, `resolve` and `reexpress` in 0.2, those three plus `locate` and `offset` in 0.3, and those five plus `phase`, `unphase`, `coincidence`, `window` and `count` in 0.4 (the same ten at 0.5, 0.6 and 0.7, and those ten plus `pulses` and `pulse-count`, twelve names, at 0.8; a recognised name outside the version's set, such as `pulses` at 0.7, gets that set's message, byte for byte as an unrecognised one), and the message names that set ([Which version defines which operation](#which-version-defines-which-operation)). In a 0.1 request this step does not run, and `operation` is an unknown field at step 4, even as `"grid"`, so every answer to a 0.1 request stays what it was.
4. **Unknown fields:** the root first, in document order, then `tempo`, then `meter`. From 0.2 the fields that are defined depend on the operation (see [Operations](#operations-from-02)), and then come the entries of `points` that are objects, in order, each followed by its nested objects (`fraction`; or `coordinate`, its `fraction`, then `remainder`). **From 0.3**, for `locate`, the entries of `times` that are objects, each followed by its `remainder` or `seconds`; for `offset`, the entries of `items`, each followed by `from`, its `fraction`, then `by` and its `amount`. **From 0.4** the nested objects are checked in this order: `window`; `cycleLength` and its `amount`; the entries of `cycleLengths`; `anchor` and its form; the entries of `points` (`phase`) or `items` (`unphase`) and their parts. **From 0.7** `changes` is a defined member of every operation (at 0.1 to 0.6 it is an unknown field here, `unknown-field` at `changes`); the unknown members of its entries are found where each entry is read, in step 5. **From 0.8**, for `pulses` and `pulse-count`: the root, `tempo`, `meter`, then `window`, `cycleLength` and its `amount`, `anchor` and its form (`divisions`, and in `pulse-count` `frameRounding`, are unknown fields).
5. **Shape of each field**, in the fixed order of the [field table](#fields): `required`, `wrong-type`, and for integer fields `whole-number`. From 0.2 the order continues after `sampleRate` with the operation's own fields: for `resolve`, `points` and each entry (`bar`, `span`, `fraction.numerator`, `fraction.denominator`), then `divisions` and each entry, then `frameRounding`; for `reexpress`, `points` and each entry, then `sampleRates` and each entry, then `frameRounding`. A `reexpress` entry must first have exactly one form (`item-form`); then come the parts of its form in order (`coordinate.bar`, `coordinate.span`, `coordinate.fraction.numerator`, `coordinate.fraction.denominator`; or `frame`, `remainder.numerator`, `remainder.denominator`). An exact integer string that is not canonical decimal text is `decimal-text`. **From 0.3**: for `locate`, `times` and each entry (`item-form` first, then `frame`, `remainder.numerator`, `remainder.denominator`, or `seconds.numerator`, `seconds.denominator`), then `divisions`, then `frameRounding`; for `offset`, `items` and each entry (`from.bar`, `from.span`, `from.fraction.numerator`, `from.fraction.denominator`, then `by`, `by.amount.numerator`, `by.amount.denominator`, `by.unit`), then `divisions`, then `frameRounding`. A signed numerator that is not canonical signed decimal text (`"-0"`, `"+1"`, `"-01"`) is `decimal-text`. **From 0.4**: for `window` and `count`, `window` (`firstFrame`, `endFrameExclusive`), then `divisions`, then `assign` (and for `window` `frameRounding`); for `phase`, `cycleLength` (`amount.numerator`, `amount.denominator`, `unit`), `anchor`, then `points` and each instant (`item-form` first, then its parts); for `unphase`, `cycleLength`, `anchor`, `items` and each entry (`cycle`, `phase.numerator`, `phase.denominator`), then `divisions`, then `frameRounding`; for `coincidence`, `cycleLengths` and each entry, `anchor`, `count`, then `divisions`, then `frameRounding`. A non-canonical exact integer (`"-0"`, `"+1"`, `"01"`) is `decimal-text`. **From 0.7**, after `sampleRate` and before the operation's own fields, `changes`: the list is an array (`wrong-type`), then each entry in order, and inside it its members in the order `at`, `tempo`, `meter`, `beatGrouping`. Unlike the other lists, the decoder judges the **values** of `changes` here too (the count, `at.bar`, and each entry's tempo, meter and grouping with the rules of the top-level member of that name), so that its first fault is found in the order of [The refusals of `changes` and their order](#the-refusals-of-changes-and-their-order); a fault in the request's own tempo, meter, beat grouping or sample rate is reported before a fault in `changes`. **From 0.8**, `pulses` and `pulse-count` read, after `changes`, `window` (`firstFrame`, `endFrameExclusive`), `cycleLength` (`amount.numerator`, `amount.denominator`, `unit`), `anchor` (`item-form` first, then its parts), `assign` and, for `pulses`, `frameRounding`.
6. **Field values**, in the same order, with the rules and limits of the field table. Within a field: the tempo text, then its whole digits, its decimal digits, then zero; every beat grouping entry, then the sum; the number of divisions, then each entry. From 0.2, for `points`: more than 10,000 entries is `limit-exceeded` (`points-per-request`), checked before any entry; then each entry in order, and within it its parts in order (bar, span, then the fraction's numerator, denominator, then its range). For `sampleRates`: an empty list is `allowed-range`, more than 8 entries `limit-exceeded` (`sample-rates-per-request`), checked before the entries; then each entry in order. **From 0.3**, `times` and `items` are counted against 10,000 first, as `points` is, then each entry in order: a remainder or a `from` fraction below 1, a denominator of 1 or more, an exact component above 2^127 − 1, the unit's value. **From 0.4** the counts come first (`points-per-request` for the `points` of `phase` and the `items` of `unphase`, the empty list and `cycles-per-request` for `cycleLengths`, then `coincidence-count`), then each entry in order: the denominator of 1 or more, the amount greater than zero, an exact component above 2^127 − 1 (`unrepresentable-value`, at its own path), the unit, a phase below 1, then the window's order. **A coordinate anchor's bar is judged in this step too** (`phase`, `unphase` and `coincidence`): a bar above 1,010,000 is `limit-exceeded`, limit `bar-number`, and from 0.6 a bar below −999 is limit `pre-roll-bars`, both at `anchor.coordinate.bar`, in the anchor's place in the field order: after `cycleLength` (in `coincidence`, after the counts and the entries of `cycleLengths`) and before the entries (`points`, `items`). In `coincidence` the rule `unit-mix` is raised after every entry of `cycleLengths` has passed its own checks (an entry that is itself invalid is reported first, wherever it is) and before `anchor` and the other fields are looked at, at the first entry whose kind (`spans` or not) differs from the first entry's; the contract text does not place it against the other value checks, and this build's position is the last check on `cycleLengths`. **From 0.7**, in a request that has `changes`, the same position holds for the rule's class form: the first entry whose class (elapsed, `whole-notes`, `bars` or `spans`) differs from the first entry's is `unit-mix`, whatever the meter (see [`coincidence` over a map](#coincidence-over-a-map)). **From 0.8**, for `pulses` and `pulse-count`, after the timeline values and `changes`: the window's order (`allowed-range` at `window.endFrameExclusive`), then `cycleLength` (the denominator, the amount greater than zero, an exact component above 2^127 − 1, the unit), then `anchor` as an instant with a coordinate anchor's bar limits first (as just described), then `assign` and `frameRounding`.
7. **Derived values and result size.** An exact result above 2^127 − 1 is `unrepresentable-value`; a request that would produce more than 200,000 positions is `limit-exceeded`, limit `positions`, decided before any position is built. From 0.2, in `resolve` and `reexpress`, the points are answered one by one in request order: a point whose reduced output needs a component above 2^127 − 1 is `unrepresentable-value` with `field` naming the point (`points[1]`). The `positions` limit does not apply to them. **From 0.3**, in `locate` and `offset`, each item in request order: a located bar against `bar-number` (`times[i]`); the nearest tick's bar (`times[i]`); for `offset` a target before the origin (`before-origin` at 0.3 to 0.5, `items[i].by`; from 0.6 a target below the start of bar −999 is `pre-roll-bars` at the same path) or above bar 1,010,000 (`bar-number`, `items[i].by`); then a reduced output above 2^127 − 1 (`unrepresentable-value`, `times[i]` or `items[i]`). **From 0.4**: for `window` and `count`, the window's end against the endpoint (⌈*L*⌉ for `time`, ⌈*L* + 1/2⌉ for `nearest-frame`; `bar-number` at `window.endFrameExclusive`), then for `window` only the window's own position count against `positions`; for `phase`, a frame or seconds anchor (a time below bar −999 or above bar 1,010,000: `pre-roll-bars` or `bar-number` at `anchor`; the bar of a coordinate anchor was judged in step 6), then the cycle summary (`unrepresentable-value` at `cycleLength`), then each point in order: its bar (`bar-number`, `points[i]`), then a reduced output above 2^127 − 1 (`unrepresentable-value`, `points[i]`); for `unphase`, a frame or seconds anchor, then the cycle summary, then each item in order: a position before the origin (`before-origin` at 0.4 and 0.5, `items[i].cycle`; from 0.6 a position below the start of bar −999 is `pre-roll-bars` at the same path), a bar above 1,010,000 (`bar-number`, `items[i].cycle`), then a reduced output above 2^127 − 1 (`unrepresentable-value`, `items[i]`); for `coincidence`, a frame or seconds anchor, then the period (`unrepresentable-value` at `cycleLengths`), then each point *k* in order (`bar-number` at `count`, then `unrepresentable-value` at `count`). **A request whose anchor and cycle summary (or period) are both invalid is refused at the anchor.** Nothing is returned for any point. **From 0.7**, with `changes`: a coordinate's span is judged against the number of beat spans of its own bar's segment (`allowed-range` at its span path), the endpoint and the lowest start are judged through the segments (`bar-number`, `pre-roll-bars`), a required output above 2^127 − 1, an accumulated remainder included, is `unrepresentable-value`, and `unavailable-entries` is the last refusal decided before the result is returned, after every item has been answered (see [`unavailableSpans` over a map](#unavailablespans-over-a-map)). **From 0.8**, `pulses` and `pulse-count` have their own steps, in this order: a frame or seconds anchor (7.1), the window start against the floor (7.2), the window end against the endpoint (7.3), the count above 2^127 − 1 (`unrepresentable-value` at `window`; `pulse-count` answers here), for `pulses` the count above 10,000 (`limit-exceeded`, limit `pulses`, no `field`), then each pulse in ascending order (`unrepresentable-value` at `window`); see [The checks, in order](#the-checks-in-order).

**All or nothing.** Each step runs over every point before the next step starts, because the shared decoder (steps 1 to 5) answers before the engine (steps 6 and 7). A shape fault in `points[2]` (for example a fraction written `"01"`) is therefore reported before a value fault in `points[1]` (for example a span out of range); within one step the lowest index is reported ([`resolve-shape-before-value`](../fixtures/raw/resolve-shape-before-value.json) and [`resolve-first-failing-point`](../fixtures/raw/resolve-first-failing-point.json)). The same holds for `times` and `items` from 0.3, and from 0.4 for the entries of `points` (`phase`), `items` (`unphase`) and `cycleLengths`. A request component above 2^127 − 1 is refused at its own field path as written, even when its fraction would reduce to a value that fits.

Steps 1 to 5 are the shared decoder, which the command line tool, the bridge and the library's encoded paths all use. A typed Rust request has no encoded form: its version is checked first (`version-format`, `unsupported-version`) and then it runs from step 6. The typed and the JSON paths therefore share the semantic validation: the version, each field's value in the fixed order (step 6), and the derived values and the result size (step 7). The decoder's other checks are input checks that a typed request cannot fail: the size, an empty input, UTF-8, JSON syntax and nesting, repeated keys, the root object, unknown and missing fields, JSON types, and integer spelling (steps 1, 2, 4 and 5, and `required` and `wrong-type` for the version). **From 0.7** a typed request carries `changes` too: the version gate (a non-empty `changes` below 0.7 is `unknown-field` at `changes`, as the decoder says) is the first value check of every typed operation, and then `changes` is checked right after the timeline fields with the same rules and order as the decoded list.

## Version negotiation

A request names one exact version; there is no "latest". This build supports `"0.1"`, `"0.2"`, `"0.3"`, `"0.4"`, `"0.5"`, `"0.6"`, `"0.7"` and `"0.8"`.

- A missing version is `invalid-field` (`required`), and one that is not a string is `wrong-type`.
- A string that is not `major.minor` (`"99"`, `"v1"`) is `invalid-field` with the rule `version-format` and `requestedVersion`:

  ```json
  {"kind":"error","version":"0.1","requestedVersion":"99","code":"invalid-field","field":"version","rule":"version-format","message":"The version must be written as major.minor, such as 0.1."}
  ```

- A well-formed version that is not supported (`"99.0"`) is `unsupported-version`, which lists the supported versions ([`fixtures/raw/version-99-0.json`](../fixtures/raw/version-99-0.json)):

  ```json
  {"kind":"error","version":"0.1","requestedVersion":"99.0","code":"unsupported-version","message":"Contract version 99.0 is not supported. Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.","supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]}
  ```

  **Every** well-formed version this build does not support gets the same list, a message that ends "Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.", the envelope `version` `"0.1"` (found before a version is identified) and `requestedVersion` set to what the request named: `"99.0"` and `"0.9"` alike ([`fixtures/raw/unsupported-version-0-9.json`](../fixtures/raw/unsupported-version-0-9.json), [`fixtures/contract-0.5/raw/tempo-ratio-at-0-6.json`](../fixtures/contract-0.5/raw/tempo-ratio-at-0-6.json), which names `"0.9"` since 0.8 and [`fixtures/contract-0.6/raw/version-0-7-is-unsupported.json`](../fixtures/contract-0.6/raw/version-0-7-is-unsupported.json), which names `"0.9"` since 0.8 too). `"0.9"` is the version of the pinning fixtures because it stays unsupported when a later version ships; what changes with every release that adds a version is the `supportedVersions` list and the message sentence of these errors. In 0.5 six recorded unsupported-version answers of the earlier records gained `0.5` in the list and the sentence (the live fixtures `version-99-0` and `unsupported-version-0-9`, and the frozen lines `outcomes-0-1` 855, `outcomes-0-2` 43, `outcomes-0-3` `raw/unsupported-version-0-9`, `raw/version-99-0` and `0-2/raw/version-99-0`, and `outcomes-0-4` `raw/version-99-0`); in 0.6 the same six answers, and the live fixtures, gain `0.6` the same way; in 0.7 those six and the two unsupported-version lines of the 0.6 baseline (`live/raw/version-99-0` and `live/raw/unsupported-version-0-9` of `outcomes-0-6.tsv`, eight lines in five records) and the live fixtures gain `0.7` (the frozen files are untouched, and each is compared with its expected updated answer); in 0.8 the same eight lines and the live fixtures gain `0.8` the same way. `"0.5"` is supported from 0.5, `"0.6"` from 0.6, `"0.7"` from 0.7 and `"0.8"` from 0.8, so a request that names one is answered, not refused: each was an unsupported version before. Two probes change for that reason, and are not list changes: the 0.5 fixture `tempo-ratio-at-0-6` and the 0.6 fixture `version-0-7-is-unsupported` each named an unsupported version (`"0.6"` at first, then `"0.7"`, then `"0.8"`) and expect the unsupported-version error; they now name `"0.9"` (each request differs only in that string), and the original requests that name 0.8 are answered at 0.8 with the 0.7 answer and the version `0.8`: the version probe by [`fixtures/contract-0.8/grid/version-0-7-original-probe-at-0-8.json`](../fixtures/contract-0.8/grid/version-0-7-original-probe-at-0-8.json), and the 400/3 probe by the 0.7 fixture [`tempo-ratio-original-probe-at-0-7.json`](../fixtures/contract-0.7/grid/tempo-ratio-original-probe-at-0-7.json) with its version rewritten to 0.8 when the test runs (no second committed file). The 0.7 answers to the requests that named 0.7 are kept as [`fixtures/contract-0.7/grid/tempo-ratio-original-probe-at-0-7.json`](../fixtures/contract-0.7/grid/tempo-ratio-original-probe-at-0-7.json) and [`fixtures/contract-0.7/grid/version-0-7-original-probe-at-0-7.json`](../fixtures/contract-0.7/grid/version-0-7-original-probe-at-0-7.json) (the request that named 0.6 until 0.6 is answered by [`fixtures/contract-0.6/grid/tempo-ratio-original-probe-at-0-6.json`](../fixtures/contract-0.6/grid/tempo-ratio-original-probe-at-0-6.json)).

A result carries the version of the request it answers. **The version of an error** follows one rule (it replaces the recorded difference X3):

- An error found **after** the decoder has identified the request's version (present, a string, written `major.minor` and supported) carries that version, `"0.1"`, `"0.2"`, `"0.3"`, `"0.4"`, `"0.5"`, `"0.6"`, `"0.7"` or `"0.8"`. That includes every error of a 0.2, 0.3, 0.4, 0.5, 0.6, 0.7 or 0.8 request from step 3b on (an unknown `operation`, an unknown field, a bad shape, a limit, a value, a derived value), for the grid too ([`grid-0-2-error-carries-0-2`](../fixtures/raw/grid-0-2-error-carries-0-2.json), [`grid-0-3-error-carries-0-3`](../fixtures/raw/grid-0-3-error-carries-0-3.json), [`grid-0-4-error-carries-0-4`](../fixtures/raw/grid-0-4-error-carries-0-4.json)).
- An error found **before** that carries `"0.1"`: the size, the document (`empty-input`, `not-utf-8`, `not-json`, `json-nesting-depth`, `duplicate-key`, `not-an-object`) and the version's own faults (`required`, `wrong-type`, `version-format`, `unsupported-version`). So does every error built outside a decoded request: a command line argument, a read or write failure, a caught panic, the WebAssembly start failure and the encoder's fallback text. Each of them uses only 0.1 vocabulary. A release that stops supporting 0.1 must restate this rule.

How versions change, by the contract's rules:

- An additive change, such as a new optional field, raises the minor number. Request fields stay strict: a request may use a new field only under the version that defines it (`operation`, `points` and `sampleRates` exist from 0.2; `times`, `items` and the operations `locate` and `offset` from 0.3; `window`, `assign`, `cycleLength`, `cycleLengths`, `anchor`, `count` and the operations `window`, `count`, `phase`, `unphase` and `coincidence` from 0.4). Version 0.6 adds no field: it widens the values that existing fields accept, under that version only. Version 0.7 adds one field, `changes`, to every operation; at 0.1 to 0.6 it is an unknown field.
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

The range is half-open, `[firstFrame, endFrameExclusive)`: `firstFrame` is the first whole frame at or after the start of `startBar` (the ceiling) and `endFrameExclusive` the first whole frame at or after the end of the last bar; `frameCount` is their difference. Every frame from `firstFrame` up to, but not including, `endFrameExclusive` is in the range, so adjacent ranges meet with no gap and no overlap. At 128 quarter-note BPM, 4/4 and 44.1 kHz a bar is 82,687.5 frames: bar 1 alone is `"firstFrame": "0"`, `"endFrameExclusive": "82688"` (frames 0 to 82,687), and bar 2 alone is `"firstFrame": "82688"`, `"endFrameExclusive": "165375"` (82,687 frames) ([`fixtures/grid/adjacent-128-bpm-bar-1.json`](../fixtures/grid/adjacent-128-bpm-bar-1.json), [`fixtures/grid/adjacent-128-bpm-bar-2.json`](../fixtures/grid/adjacent-128-bpm-bar-2.json)). This rule is separate from rounding a single position. From 0.6 `startBar` may be 0 or negative and the bounds may be negative; the rule is the same (`firstFrame` is still the ceiling of the start, so for bar −1 alone at 120 quarter-note BPM, 4/4 and 48 kHz the range is `"firstFrame": "-192000"`, `"endFrameExclusive": "-96000"`, [`grid-start-bar-minus-1-one-bar`](../fixtures/contract-0.6/grid/grid-start-bar-minus-1-one-bar.json)).

### Ruler

`bars` holds every bar of the range, always, even when `divisions` is empty: its number (from 0.6 it may be 0 or negative), its `start` and `end`, and its `beatSpans`, one per `beatGrouping` entry in order, each with its `span` number (from 1), `start` and `end`. A boundary point is a frame position, plus `nearestFrame` when it was requested. The end of a span is the start of the next, and the end of a bar is the start of the next bar. A bar boundary can fall between frames: at 128 BPM, 44.1 kHz, bar 2 starts at frame 82,687 plus 1/2.

### Positions

`positions` holds every distinct tick once, in ascending exact musical order (bar, then span, then fraction). Each has:

- `coordinate`: the `bar` (from 0.6 it may be 0 or negative), the `span` within the bar (from 1), and the `fraction` of that span (at least 0, below 1, in lowest terms);
- `time`: the frame position;
- `elapsedSeconds`: the exact time from the origin, `(frame + remainder) / sampleRate` (negative before bar 1 from 0.6);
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

Only when the request has `"frameRounding": "nearest"`, every position and every bar and beat-span boundary of the ruler carries `nearestFrame`: the nearest whole frame, an exact half going to the later frame. It changes nothing else: the range, `time`, `frames` and `divisions` are the same with or without it. Without the option the field is absent everywhere. From 0.6 the nearest frame of a position before the origin may be negative, and the rule is the same: ⌊*x* + 1/2⌋, so −1/2 is frame 0 and −3/2 is frame −1 (see [Half-frame ties](#half-frame-ties)).

Nearest is not "the first frame at or after". At 128 quarter-note BPM, 4/4 and 44.1 kHz the first 1/5 tick is frame 4,134 plus 3/8: its `frames` are `["4134","4135"]` and its `nearestFrame` is `"4134"`, while bar 2's start, frame 82,687 plus exactly 1/2, has the `nearestFrame` `"82688"` ([`fixtures/grid/adjacent-128-bpm-bar-1-nearest.json`](../fixtures/grid/adjacent-128-bpm-bar-1-nearest.json), [`fixtures/grid/adjacent-128-bpm-bar-2-nearest.json`](../fixtures/grid/adjacent-128-bpm-bar-2-nearest.json)).

### Unavailable spans

A division whose step inside a beat span is shorter than one frame is never dropped silently: it is reported in `unavailableSpans` and adds no positions in that span. A beat span has the same length in every bar, so one entry per division and span number applies to that span in every bar of the range. Entries are listed by division, then by span; there are at most 2,048 of them (64 divisions by 32 spans). **From 0.7, a request that has `changes`** lists runs of bars instead (`firstBar` and `lastBar` on each entry, up to 10,000 entries), scoped to the bars the operation reports: see [`unavailableSpans` over a map](#unavailablespans-over-a-map). `reason` is always `step-shorter-than-one-frame`, and `framesPerStep` is the exact length of one step. A step of exactly one frame or more is available.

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

## The results of the 0.4 operations

The `kind` of the five new results is `window-result`, `count-result`, `phase-result`, `unphase-result` and `coincidence-result`; every result carries the version of its request (`"0.4"`, `"0.5"` in a 0.5 request, `"0.6"` in a 0.6 request, `"0.7"` in a 0.7 request or `"0.8"` in a 0.8 request). A 0.4 `grid`, `resolve`, `reexpress`, `locate` or `offset` result is the 0.3 document with `"version":"0.4"` and nothing else changed, a 0.5 result of any operation is the 0.4 document with `"version":"0.5"` and nothing else changed (a ratio tempo changes the values, never the shape), and a 0.6 result is the 0.5 document with `"version":"0.6"`: the shapes are unchanged, a request whose positions are all at or after bar 1 gets the same values, and a position before bar 1 carries the negative values described under [Positions before bar 1](#positions-before-bar-1-from-06), and a 0.7 result is the 0.6 document with `"version":"0.7"`: a request without `changes` (or with `[]`) gets exactly that, and a request with `changes` may also get `firstBar` and `lastBar` on the entries of `unavailableSpans` and, in a `coincidence-result`, `periodBars` or `periodWholeNotes` (see [Tempo and meter maps](#tempo-and-meter-maps-from-07)). The fields of every result are written in a fixed order, exactly as the fixtures show them. The operations are described under [Operations (from 0.4)](#operations-from-04); this section is the shape of each result.

**`window-result`:** `kind`, `version`, `window`, `positions` and `unavailableSpans`.

- `window` is `{firstFrame, endFrameExclusive, frameCount}`, the request's range with `frameCount` = `endFrameExclusive − firstFrame`, each a canonical decimal string.
- `positions` are the grid's [positions](#positions) that the window selects, in the grid's order (ascending exact musical position), at most 200,000, each identical to the grid's position at the same coordinate. `nearestFrame` is present on every position when the request has `"frameRounding":"nearest"` or `"assign":"nearest-frame"`. `divisions` is always present.
- `unavailableSpans` lists only the requested divisions that are unavailable in the beat-span numbers the window touches ([Unavailable spans](#unavailable-spans) for the entry shape). It is `[]` for an empty window and for an empty `divisions`.
- An empty window is valid: `positions` and `unavailableSpans` are empty ([`window-empty`](../fixtures/window/window-empty.json)).

**`count-result`:** `kind`, `version`, `window`, `count` and `unavailableSpans`. `count` is a canonical decimal string (`"0"` when no tick is selected), the number of positions the same `window` request selects.

**`phase-result`:** `kind`, `version`, then the cycle summary when it is present, then `points`. `cycleFrames` is a reduced fraction, `loopCycles` and `loopFrames` canonical decimal strings; the three are present together, in the [supported cases](#phase-the-cycle-index-and-exact-phase-of-instants) only (**from 0.7**, in a request with `changes`, only for a cycle in `frames` or `seconds`). `points[i]` answers `points[i]` and holds `coordinate` (reduced), `cycle` (a canonical signed decimal string) and `phase` (a reduced fraction, at least 0 and below 1). There is no `unavailableSpans` and no position.

**`unphase-result`:** `kind`, `version`, the cycle summary when present, `points` and `unavailableSpans`: the shape of an `offset-result` with the cycle summary. `points[i]` answers `items[i]` and is a grid position; `divisions` is always present on it, and the request's `divisions` add no points.

**`coincidence-result`:** `kind`, `version`, then `periodFrames` and `periodSeconds` (reduced fractions, present together in the supported cases) and `periodSpans` (a reduced fraction, present when every cycle is in `spans`), then, **from 0.7 and only in a request with `changes`**, `periodBars` (every cycle in `bars`) or `periodWholeNotes` (every cycle in `whole-notes`), reduced fractions, then `points` and `unavailableSpans`. `points` are grid positions: the anchor plus *k* periods for *k* from 0 to `count` − 1, at most 1,000, empty when `count` is 0.

## The results of `pulses` and `pulse-count` (from 0.8)

The `kind` of the two new results is `pulses-result` and `pulse-count-result`; each carries `"version":"0.8"`. Every earlier result is unchanged, and a 0.8 result of any of the ten earlier operations is the 0.7 document with `"version":"0.8"`.

**`pulses-result`:** `kind`, `version`, `window` and `positions`.

- `window` is `{firstFrame, endFrameExclusive, frameCount}`, the request's range, as in `window-result`.
- `positions` are the pulses the window selects, **in ascending exact time**, at most 10,000. A pulse is the position of `resolve` without `divisions`: `coordinate` (reduced), `time` (`frame` and `remainder`), `elapsedSeconds` (a reduced signed fraction), `frames` (`[frame]` when the remainder is `0/1`, otherwise `[frame, frame + 1]`), `nearestFrame` (present on every pulse when the request has `"frameRounding":"nearest"` or `"assign":"nearest-frame"`, and signed) and **`cycle`**, the pulse's cycle index as canonical signed decimal text (`"0"` at the anchor, negative before it). Distinct pulses keep distinct cycle indices even when they round to one frame. There is no `divisions` and there is no `unavailableSpans`.
- An empty window, or one with no pulse, is valid: `positions` is `[]`.

**`pulse-count-result`:** `kind`, `version`, `window` and `count`. `count` is a canonical decimal string (`"0"` when no pulse is selected), the number of pulses the same `pulses` request selects, and it has no 10,000 limit.

**Agreement.** If `pulses` answers, `pulse-count` of the same request equals the length of its `positions`; an otherwise valid `pulses` request is refused with the limit `pulses` exactly when `pulse-count` answers above 10,000.

## The error

An error is a JSON object with `kind` `"error"`:

| Field | Present | Meaning |
|-------|---------|---------|
| `version` | always | The request's version when the decoder had identified it as a supported one (`"0.1"`, `"0.2"`, `"0.3"`, `"0.4"`, `"0.5"`, `"0.6"`, `"0.7"` or `"0.8"`); otherwise `"0.1"` (see [Version negotiation](#version-negotiation)) |
| `requestedVersion` | on `version-format` and `unsupported-version` only ([X4](#x4-requestedversion-is-present-on-two-errors-only)) | The version the request named |
| `code` | always | The stable error code |
| `field` | when one field is at fault | The request path at fault (see [Field paths](#field-paths)). From 0.2 also on `unrepresentable-value`, naming the request component or the point |
| `rule` | with most codes | The public rule name |
| `limit` | on `limit-exceeded` and `unrepresentable-value` | `{"name": "...", "value": "..."}`, the value a canonical decimal string |
| `message` | always | Plain language for a person: show it first and the code second. Match on `code` and `rule`, never on the message. |
| `suggestion` | on the `positions`, `unavailable-entries` and (from 0.8) `pulses` limits | What to try instead (from 0.4, for a `window`, a shorter window, fewer divisions or a coarser division, or the count; from 0.7, for `unavailable-entries`, fewer divisions, fewer changes or a narrower range; from 0.8, for `pulses`, a shorter window, a longer cycle length or `pulse-count`, which answers the count) |
| `supportedVersions` | on `unsupported-version` | The versions this build supports |

### Codes

| Code | Fields beyond `kind`, `version`, `code` and `message` | Rules or limits | Command line exit status |
|------|-------------------------------------------------------|-----------------|--------------------------|
| `malformed-request` | `rule` | `empty-input`, `not-utf-8`, `not-json`, `duplicate-key`, `not-an-object`, `unexpected-argument` | 2 |
| `invalid-field` | `field`, `rule`; `requestedVersion` for `version-format` | `required`, `wrong-type`, `unknown-field`, `whole-number`, `version-format`, `positive-whole-number`, `tempo-text`, `greater-than-zero`, `allowed-value`, `allowed-range`, `grouping-sum`; from 0.2 also `decimal-text`, `item-form`; from 0.3 also `before-origin` (0.3 to 0.5 only; never raised at 0.6); from 0.4 also `unit-mix`; from 0.5 also `tempo-ratio-text`, `tempo-ratio-denominator`; from 0.7 also `change-order` | 2 |
| `unsupported-version` | `requestedVersion`, `supportedVersions` | none | 2 |
| `limit-exceeded` | `limit`; `field` for a field limit (absent on `positions` and, from 0.7, on `unavailable-entries` and, from 0.8, on `pulses`); `suggestion` for `positions`, `unavailable-entries` and `pulses` | every limit name in [Limits](#limits) except `exact-integer-magnitude` | 2 |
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
| | `unknown-field` | The field is not defined by the requested version (from 0.2, for the requested operation). `changes` is defined from 0.7 and unknown at 0.1 to 0.6; from 0.7 an unknown member of a change is reported at its own path (`changes[0].sampleRate`, `changes[0].at.span`) |
| | `version-format` | The version is not a `major.minor` string |
| | `whole-number` | An integer field is spelled with a decimal point or an exponent |
| | `positive-whole-number` | A whole number below 1 where 1 or more is required (from 0.2 also a coordinate's bar or span, a fraction's denominator and a target sample rate; from 0.4 also a cycle length's or an `unphase` phase's denominator of 0). At 0.6 a bar and a `startBar` may be 0 or negative, so this rule is not raised for them (below −999 they are `pre-roll-bars`) |
| | `tempo-text` | The tempo is not digits with an optional decimal point and digits (from 0.5 a text with a slash is a ratio; at 0.1 to 0.4 a text with a slash is this error) |
| | `tempo-ratio-text` | From 0.5: a ratio tempo is not two non-empty strings of digits separated by one slash |
| | `tempo-ratio-denominator` | From 0.5: the denominator of a ratio tempo reads as zero |
| | `greater-than-zero` | The tempo reads as zero; from 0.4 also a cycle length's amount that reads as zero (at `…amount`) |
| | `allowed-value` | The value is not one of the allowed values (`tempo.note`, `meter.denominator`, `frameRounding`; from 0.2 also `operation`; from 0.3 also an offset `by.unit`; from 0.4 also `assign` and a cycle length's `unit`) |
| | `allowed-range` | The meter numerator is outside 1 to 32; from 0.2 also a coordinate's span above the number of beat spans, a fraction or remainder that is not below 1, and an empty `sampleRates`; from 0.3 also a `locate` remainder that is not below 1; from 0.4 also a window whose end is before its first frame (`window.endFrameExclusive`), an `unphase` phase that is not below 1 (`items[i].phase`), an empty `cycleLengths` and a negative `count`; from 0.7 also the bar of a change below 2 (`changes[i].at.bar`) and a coordinate's span above the number of beat spans of its own bar's segment |
| | `grouping-sum` | The beat grouping is empty or does not add up to the numerator |
| | `decimal-text` | From 0.2: an exact integer in a request is not canonical decimal text (digits only, no sign, no leading zeros, `0` for zero). From 0.3 also the signed numerator of an offset amount that is not canonical signed decimal text (`-0`, `+1`, `-01`), and a signed or non-canonical `locate` frame. From 0.4 also a signed or non-canonical window frame, instant frame or cycle length amount, a signed phase numerator, and an `unphase` `cycle` that is not canonical signed decimal text. **From 0.6** a frame, a window bound and the numerator of `seconds` are canonical *signed* text, so a sign alone is no longer this error there; `-0`, `+3` and a leading zero are, with the message "… must be written as digits with an optional minus sign, no leading zeros, such as 3, 0 or -3." (the amount of a cycle length, a `remainder` and a phase stay unsigned, with the unsigned message) |
| | `item-form` | From 0.2: a `reexpress` point has neither or both of `coordinate` and `frame`, or a `remainder` without `frame`. From 0.3 also a `locate` time that has neither or both of `frame` and `seconds`, or a `remainder` without `frame` (at `times[i]`). From 0.4 also an instant (an `anchor` or a `phase` point) that has none or more than one of `coordinate`, `frame` and `seconds`, or a `remainder` without `frame` (at the instant's path) |
| | `before-origin` | **0.3 to 0.5 only.** From 0.3: an `offset` target lies before the start of bar 1, beat 1 (at `items[i].by`); it is never clamped. From 0.4 also an `unphase` position before the origin (at `items[i].cycle`). It is never raised at 0.6, where such a target is answered or, below the start of bar −999, is `limit-exceeded` with the limit `pre-roll-bars` |
| | `unit-mix` | From 0.4: a `coincidence` request mixes `spans` with another unit when the beat spans are not all equal (at the first entry whose kind differs from the first entry's, `cycleLengths[i].unit`). A 0.4 scope choice, not a mathematical impossibility. **From 0.7, in a request with `changes`:** a `coincidence` request names cycles of more than one class (elapsed, `whole-notes`, `bars`, `spans`), at the first entry whose class differs from the first entry's, with the message "Cycle lengths must be in one kind of unit when changes are present: all elapsed (frames and seconds), all whole-notes, all bars or all spans." |
| | `change-order` | **From 0.7.** The bar of a `changes` entry is not greater than the previous entry's (`changes[i].at.bar`): "Changes[1] at bar must be greater than the bar of the change before it." |
| `unrepresentable-value` | `exact-value-bound` | An exact result is beyond 2^127 − 1; from 0.2 also an exact integer component of a request, as written; from 0.7 also a required output whose remainder or period a map's accumulated sum pushes beyond it ([An accumulated remainder can be unrepresentable](#an-accumulated-remainder-can-be-unrepresentable)) |
| `not-yet-supported` | `first-slice-subset` | Reserved; never returned by this build |
| `internal-failure` | `engine-failure` | The engine, or the command line tool's input or output, failed |
| | `wasm-start-failure` | The WebAssembly module could not load or start |

### Field paths

`version`, `tempo`, `tempo.value`, `tempo.note`, `tempo.dotted`, `meter`, `meter.numerator`, `meter.denominator`, `beatGrouping`, `beatGrouping[0]` (entries count from 0), `sampleRate`, `startBar`, `barCount`, `divisions`, `divisions[0]`, `frameRounding`, and for an unknown field its own path, such as `bogus` or `tempo.bogus`.

From 0.2 also `operation`; `points`, `points[0]` (entries count from 0) and the parts of an entry: in `resolve`, `points[0].bar`, `points[0].span`, `points[0].fraction`, `points[0].fraction.numerator` and `points[0].fraction.denominator`; in `reexpress`, `points[0].coordinate` and the same parts below it (`points[0].coordinate.bar` and so on), `points[0].frame`, `points[0].remainder`, `points[0].remainder.numerator` and `points[0].remainder.denominator`; and `sampleRates`, `sampleRates[0]`. An unknown field inside a point has its own path (`points[0].late`).

From 0.3 also, in `locate`, `times`, `times[0]`, `times[0].frame`, `times[0].remainder`, `times[0].remainder.numerator`, `times[0].remainder.denominator`, `times[0].seconds`, `times[0].seconds.numerator` and `times[0].seconds.denominator`; and, in `offset`, `items`, `items[0]`, `items[0].from.bar`, `items[0].from.span`, `items[0].from.fraction.numerator`, `items[0].from.fraction.denominator`, `items[0].by`, `items[0].by.amount.numerator`, `items[0].by.amount.denominator` and `items[0].by.unit`. Where an offset item is refused for its value, `before-origin` and the bar limit name `items[0].by` (the amount is what moved the target), while `unrepresentable-value` names `items[0]` (the target is what is too large); a located time or a quantized tick above the bar limit, and an unrepresentable located time, name `times[0]`. An unknown field has its own path (`items[0].by.x`).

From 0.4 also `window`, `window.firstFrame`, `window.endFrameExclusive`, `assign`; `cycleLength`, `cycleLength.amount`, `cycleLength.amount.numerator`, `cycleLength.amount.denominator` and `cycleLength.unit`; `cycleLengths`, `cycleLengths[0]` and the same parts below it; `anchor`, `anchor.coordinate.bar` and so on, `anchor.frame`, `anchor.remainder` and `anchor.seconds`; `points[0]` and the instant's parts (in `phase`, `points[0].coordinate.bar`, `points[0].frame`, `points[0].remainder`, `points[0].seconds` and the parts below them); `items[0].cycle`, `items[0].phase`, `items[0].phase.numerator` and `items[0].phase.denominator`; and `count`. Where an `unphase` item is refused for its value, `before-origin` and the bar limit name `items[0].cycle` (the cycle index is what moved the position), while `unrepresentable-value` names `items[0]`; a `phase` point above the bar limit or beyond the exact bound names `points[0]`; a `coincidence` point above the bar limit or beyond the bound names `count`, and an unrepresentable period names `cycleLengths`. A window above its endpoint names `window.endFrameExclusive`; a window above the `positions` limit has no `field`.

From 0.6 no new path exists; the limit `pre-roll-bars` names a path already listed: a coordinate's own `bar` (`points[0].bar`, `points[0].coordinate.bar`, `items[0].from.bar`, `anchor.coordinate.bar`), `startBar`, `times[0]` for a located time, `items[0].by` for an offset target, `items[0].cycle` for an unphase position, `points[0]` for a `phase` instant given as a frame or seconds, `anchor` for an anchor given as a frame or seconds, and `window.firstFrame` ([the floor](#the-floor)).

From 0.7 also `changes`; `changes[0]` (entries count from 0) and the parts of an entry: `changes[0].at`, `changes[0].at.bar`, `changes[0].tempo`, `changes[0].tempo.value`, `changes[0].tempo.note`, `changes[0].tempo.dotted`, `changes[0].meter`, `changes[0].meter.numerator`, `changes[0].meter.denominator`, `changes[0].beatGrouping` and `changes[0].beatGrouping[0]`. An unknown member has its own path (`changes[0].sampleRate`, `changes[0].at.span`). The cap `unavailable-entries` has no `field`. A coordinate's span above the number of beat spans of its bar's segment names the span's own path (`points[0].span`, `points[0].coordinate.span`, `items[0].from.span`, `anchor.coordinate.span`). An accumulated remainder beyond the bound names the point or item (`points[0]`, `items[0]`, `times[0]`, `count`), as at 0.6.

From 0.8 no new path exists: `pulses` and `pulse-count` use `window`, `window.firstFrame`, `window.endFrameExclusive`, `cycleLength` and its parts, `anchor` and its parts and `assign` as listed under 0.4 (and `frameRounding` in `pulses`). A count or a pulse beyond the exact bound names `window`; the cap `pulses` has no `field`.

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

Contract 0.4 errors. An error found after the version was identified carries `"0.4"`. A window whose end is one frame beyond the endpoint of the timeline, here 96,960,000,001 for `assign` `time` on a timeline whose end is a whole number of frames ([`fixtures/raw/window-beyond-the-endpoint-time.json`](../fixtures/raw/window-beyond-the-endpoint-time.json)):

```json
{"kind":"error","version":"0.4","code":"limit-exceeded","field":"window.endFrameExclusive","limit":{"name":"bar-number","value":"1010000"},"message":"Window end frame is past the end of bar 1010000."}
```

A window of 200,001 positions, one beyond the limit ([`fixtures/raw/window-one-beyond-the-positions-limit.json`](../fixtures/raw/window-one-beyond-the-positions-limit.json)); there is no `field`, and the suggestion names the count:

```json
{"kind":"error","version":"0.4","code":"limit-exceeded","limit":{"name":"positions","value":"200000"},"message":"This window would produce more than 200000 positions.","suggestion":"Use a shorter window, fewer divisions or a coarser division, or ask for the count."}
```

A cycle of zero ([`fixtures/raw/phase-zero-cycle.json`](../fixtures/raw/phase-zero-cycle.json)), a phase of 1 ([`fixtures/raw/unphase-phase-one.json`](../fixtures/raw/unphase-phase-one.json)) and `spans` mixed with another unit in an uneven grouping ([`fixtures/raw/coincidence-unit-mix.json`](../fixtures/raw/coincidence-unit-mix.json)):

```json
{"kind":"error","version":"0.4","code":"invalid-field","field":"cycleLength.amount","rule":"greater-than-zero","message":"Cycle length amount must be greater than zero."}
{"kind":"error","version":"0.4","code":"invalid-field","field":"items[0].phase","rule":"allowed-range","message":"Items[0] phase must be at least 0 and less than 1."}
{"kind":"error","version":"0.4","code":"invalid-field","field":"cycleLengths[1].unit","rule":"unit-mix","message":"Cycle lengths[1] unit cannot mix spans with another unit when the beat spans are not all equal."}
```

The 0.4 operation set, named by a request that names an operation outside it ([`fixtures/raw/operation-not-in-0-4.json`](../fixtures/raw/operation-not-in-0-4.json)):

```json
{"kind":"error","version":"0.4","code":"invalid-field","field":"operation","rule":"allowed-value","message":"Operation must be one of grid, resolve, reexpress, locate, offset, phase, unphase, coincidence, window or count."}
```

More than 10,000 `points` (`phase`) or `items` (`unphase`): the request is generated by the tests and never stored. The answer, at `points` (or `items`), is the `points-per-request` limit, with the word "points" for `phase` and "entries" for `unphase`, as for `resolve` and `offset`.

The 38 raw-input cases that 0.4 adds, each a file in `fixtures/raw/` with its expected error (all carry version `0.4` unless a version is stated):

| Case (`fixtures/raw/`) | Error |
|------------------------|-------|
| `window-end-before-first` | `invalid-field`, `allowed-range`, `window.endFrameExclusive` |
| `window-first-frame-sign` | `invalid-field`, `decimal-text`, `window.firstFrame` |
| `window-assign-not-allowed` | `invalid-field`, `allowed-value`, `assign` |
| `window-with-grid-field` | `invalid-field`, `unknown-field`, `startBar` |
| `window-beyond-the-endpoint-time`, `window-beyond-the-endpoint-nearest-frame`, `window-beyond-the-endpoint-fractional-end` | `limit-exceeded`, `bar-number`, `window.endFrameExclusive` |
| `count-beyond-the-endpoint-time`, `count-beyond-the-endpoint-nearest-frame` | `limit-exceeded`, `bar-number`, `window.endFrameExclusive` |
| `count-with-frame-rounding` | `invalid-field`, `unknown-field`, `frameRounding` |
| `window-one-beyond-the-positions-limit`, `window-5001-bars-over-the-cap`, `window-control-grid-for-the-bar-is-refused` | `limit-exceeded`, `positions` (no field; the third is a grid request) |
| `phase-zero-cycle` | `invalid-field`, `greater-than-zero`, `cycleLength.amount` |
| `phase-negative-cycle` | `invalid-field`, `decimal-text`, `cycleLength.amount.numerator` |
| `phase-unit-not-allowed` | `invalid-field`, `allowed-value`, `cycleLength.unit` |
| `phase-instant-item-form` | `invalid-field`, `item-form`, `points[0]` |
| `phase-instant-beyond-the-last-bar` | `limit-exceeded`, `bar-number`, `points[0]` |
| `phase-cycle-index-beyond-bound` | `unrepresentable-value`, `exact-value-bound`, `points[0]` |
| `unphase-phase-one` | `invalid-field`, `allowed-range`, `items[0].phase` |
| `unphase-phase-negative` | `invalid-field`, `decimal-text`, `items[0].phase.numerator` |
| `unphase-cycle-plus-sign` | `invalid-field`, `decimal-text`, `items[0].cycle` |
| `unphase-missing-phase` | `invalid-field`, `required`, `items[0].phase` |
| `unphase-before-origin` | `invalid-field`, `before-origin`, `items[0].cycle` |
| `unphase-bar-beyond-the-limit` | `limit-exceeded`, `bar-number`, `items[0].cycle` |
| `coincidence-no-cycles` | `invalid-field`, `allowed-range`, `cycleLengths` |
| `coincidence-too-many-cycles` | `limit-exceeded`, `cycles-per-request`, `cycleLengths` |
| `coincidence-zero-cycle` | `invalid-field`, `greater-than-zero`, `cycleLengths[0].amount` |
| `coincidence-unit-mix` | `invalid-field`, `unit-mix`, `cycleLengths[1].unit` |
| `coincidence-count-negative` | `invalid-field`, `allowed-range`, `count` |
| `coincidence-count-over-limit` | `limit-exceeded`, `coincidence-count`, `count` |
| `coincidence-period-beyond-bound` | `unrepresentable-value`, `exact-value-bound`, `cycleLengths` |
| `coincidence-point-beyond-the-last-bar` | `limit-exceeded`, `bar-number`, `count` |
| `operation-not-in-0-4` | `invalid-field`, `allowed-value`, `operation` (the ten-name message) |
| `operation-window-in-0-3-request` | `invalid-field`, `allowed-value`, `operation` (version `0.3`, the five-name message) |
| `operation-phase-in-0-2-request` | `invalid-field`, `allowed-value`, `operation` (version `0.2`, the 0.2 message) |
| `operation-count-in-0-1-request` | `invalid-field`, `unknown-field`, `operation` (version `0.1`) |
| `grid-0-4-error-carries-0-4` | `invalid-field`, `positive-whole-number`, `startBar` (version `0.4`) |

Two existing live cases changed in 0.5, and no other: `version-99-0` and `unsupported-version-0-9` then listed `["0.1","0.2","0.3","0.4","0.5"]` and ended their message `Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5.` (version `0.1`, as before). They changed the same way in 0.4 (the list then ended at `0.4`) and change once more in 0.6, below. The frozen record lines that carry the same answer are compared exactly with the expected updated text and never rewritten (see [Version negotiation](#version-negotiation)).

Contract 0.6 errors. An error found after the version was identified carries `"0.6"`. A coordinate more than 1,000 bars before bar 1 (the full message wording is in [The floor](#the-floor)), and a signed frame written with `-0` ([Positions before bar 1](#positions-before-bar-1-from-06)), are the two new kinds:

```json
{"kind":"error","version":"0.6","code":"limit-exceeded","field":"points[0].bar","limit":{"name":"pre-roll-bars","value":"1000"},"message":"Points[0] bar is more than 1000 bars before bar 1."}
```

```json
{"kind":"error","version":"0.6","code":"invalid-field","field":"times[0].frame","rule":"decimal-text","message":"Times[0] frame must be written as digits with an optional minus sign, no leading zeros, such as 3, 0 or -3."}
```

The 0.6 raw cases are under [`fixtures/contract-0.6/raw/`](../fixtures/contract-0.6/raw/): the floor at each path (`resolve-bar-minus-1000`, `grid-start-bar-minus-1000`, `offset-target-below-the-floor`, `unphase-cycle-below-the-floor`, `window-time-below-the-lowest-start`, `phase-anchor-frame-below-the-floor`, and the others of the table in [The floor](#the-floor)), the unchanged refusals (`resolve-bar-above-the-limit-is-unchanged`, `grid-start-bar-above-the-limit-is-unchanged`: `bar-number` and `start-bar`), the signed-text rule (`locate-frame-minus-zero`, `locate-frame-plus-sign`, `locate-frame-leading-zero`, `window-first-frame-leading-zero`, `reexpress-remainder-stays-unsigned`), the written bound (`locate-frame-above-the-written-bound`), the check order of a window (`window-end-before-first-is-judged-before-the-floor`) and the unsupported version `0.7` (`version-0-7-is-unsupported`).

Three existing live cases change in 0.6, and no other: `version-99-0` and `unsupported-version-0-9` now list `["0.1","0.2","0.3","0.4","0.5","0.6"]` and end their message `Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6.` (version `0.1`, as before), and `contract-0.5/raw/tempo-ratio-at-0-6` now names `0.7` (see [Version negotiation](#version-negotiation)). Every request that names 0.1 to 0.5 is otherwise answered exactly as before, including every refusal of a zero or negative bar, a signed frame and a time before bar 1.

Contract 0.7 errors. An error found after the version was identified carries `"0.7"`. A change that starts at bar 1 ([`changes-at-bar-1-is-refused`](../fixtures/contract-0.7/raw/changes-at-bar-1-is-refused.json)), a change whose bar is not after the previous one ([`changes-bars-in-descending-order`](../fixtures/contract-0.7/raw/changes-bars-in-descending-order.json)) and `changes` in a request that names 0.6 ([`changes-at-0-6-is-an-unknown-field-grid`](../fixtures/contract-0.7/raw/changes-at-0-6-is-an-unknown-field-grid.json)) are examples:

```json
{"kind":"error","version":"0.7","code":"invalid-field","field":"changes[0].at.bar","rule":"allowed-range","message":"Changes[0] at bar must be 2 or more: the tempo and meter of the request hold up to the first change."}
```

```json
{"kind":"error","version":"0.7","code":"invalid-field","field":"changes[1].at.bar","rule":"change-order","message":"Changes[1] at bar must be greater than the bar of the change before it."}
```

```json
{"kind":"error","version":"0.6","code":"invalid-field","field":"changes","rule":"unknown-field","message":"The request has a field this version does not define: changes."}
```

The 0.7 raw cases are under [`fixtures/contract-0.7/raw/`](../fixtures/contract-0.7/raw/) (41 files): the `changes-…` cases listed under [The refusals of `changes` and their order](#the-refusals-of-changes-and-their-order), the terminal-window refusals (`terminal-…`, [The last bar and the terminal window](#the-last-bar-and-the-terminal-window)), `span-count-differs-per-bar-span-3-is-refused-in-bar-2`, `remainder-four-coprime-12-digit-tempos-refuse-bar-5`, `worked-unit-mix-bars-with-seconds` and the four `unavailable-entries-…` cases ([`unavailableSpans` over a map](#unavailablespans-over-a-map)).

Four existing live cases change in 0.7, and no other: `version-99-0` and `unsupported-version-0-9` then listed `["0.1","0.2","0.3","0.4","0.5","0.6","0.7"]` and ended their message `Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7.` (version `0.1`, as before), and the two probes `contract-0.5/raw/tempo-ratio-at-0-6` and `contract-0.6/raw/version-0-7-is-unsupported` were retargeted to `0.8` so that they stayed unsupported-version probes (see [Version negotiation](#version-negotiation)). Every request that names 0.1 to 0.6 is otherwise answered exactly as before; a 0.6 request that carries `changes` gets the 0.6 `unknown-field` error above.

The 0.8 cases are under [`fixtures/contract-0.8/`](../fixtures/contract-0.8/): five operation examples in `ops/` (the 3/8-whole-note train and its count, the two clamp cases and the two pulses in one sample), six raw cases in `raw/` (the 10,000 limit, a count above the exact bound, an unwritable pulse that `pulse-count` still counts, the anchor bar limit judged before `assign`, the first frame below the floor judged before the end, and `pulses` named at 0.7) and one probe result in `grid/` (the original request of `version-0-7-is-unsupported` that named 0.8, answered at 0.8). Four existing live cases change in 0.8, and no other: `version-99-0` and `unsupported-version-0-9` now list `["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]` and end their message `Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.` (version `0.1`, as before), and the two probes `contract-0.5/raw/tempo-ratio-at-0-6` and `contract-0.6/raw/version-0-7-is-unsupported` are retargeted to `0.9`. Every request that names 0.1 to 0.7 and does not name `pulses` or `pulse-count` is otherwise answered exactly as before, and a request that names 0.8 with one of the ten earlier operations is answered as at 0.7 with the version `"0.8"`.

## Limits

A value at a limit is accepted and the first value beyond it is refused, with `limit.name` and `limit.value`.

| `limit.name` | Value | What it bounds | Where it applies |
|--------------|-------|----------------|------------------|
| `request-bytes` | 1,048,576 | The encoded request, in UTF-8 bytes | Every encoded (JSON) request: the command line tool, the bridge and the library's encoded path. Never a typed Rust request. ([X1](#x1-the-encoded-request-limits-apply-to-the-librarys-encoded-path-too)) |
| `json-nesting-depth` | 64 | How deeply objects and arrays nest in the encoded request: the root object is level 1, each object or array inside another adds 1, and strings, numbers, `true`, `false` and `null` add none | As `request-bytes` |
| `tempo-whole-digits` | 6 | Digits before the decimal point of the tempo, counted as written | Every request |
| `tempo-decimal-digits` | 6 | Digits after the decimal point of the tempo, counted as written | Every request |
| `tempo-numerator-digits` | 12 | **From 0.5.** Digits before the slash of a ratio tempo, counted as written (leading zeros count) | A request that names 0.5 |
| `tempo-denominator-digits` | 7 | **From 0.5.** Digits after the slash of a ratio tempo, counted as written | A request that names 0.5 |
| `sample-rate` | 1,000,000 | The sample rate in Hz; from 0.2 also each target rate in `sampleRates` (at its own path, `sampleRates[0]`) | Every request |
| `start-bar` | 1,000,000 | The start bar (grid requests); from 0.6 the lowest start bar is −999 (see `pre-roll-bars`) | Every request |
| `bar-count` | 10,000 | The number of bars (grid requests) | Every request |
| `division` | 1,000,000 | One division number (grid and `resolve` requests) | Every request |
| `divisions-per-request` | 64 | Divisions supplied, before duplicates are removed (grid and `resolve` requests) | Every request |
| `positions` | 200,000 | The length of `positions` after deduplication, span starts included; decided before any position is built, with a `suggestion` (grid requests). **From 0.4 also the distinct ticks of a `window`**, decided from the count of the `count` operation, so a window can succeed where a grid request for its bar is refused; no `field`. `count` has no `positions` limit | Every request |
| `points-per-request` | 10,000 | From 0.2: the entries of `points` in a `resolve` or `reexpress` request, counted as supplied, before any entry is read. From 0.3 also the entries of `times` (`locate`) and `items` (`offset`), with `field` `times` or `items`. From 0.4 also the entries of `points` (`phase`) and `items` (`unphase`) | Every request, typed or encoded |
| `bar-number` | 1,010,000 | From 0.2: the bar of a coordinate in a request. It is where the largest grid range ends (a start bar of 1,000,000 plus 10,000 bars), so a coordinate can name the end of it. From 0.3 also a located time's bar, a quantized tick's bar (`times[i]`) and an offset target's bar (`items[i].by`). From 0.4 also the bar of an instant (an `anchor`, a `phase` point), of an `unphase` position (`items[i].cycle`) and of a `coincidence` point (`count`), and the end of a window above its endpoint (⌈*L*⌉ for `time`, ⌈*L* + 1/2⌉ for `nearest-frame`, at `window.endFrameExclusive`). It bounds the high side only; from 0.6 the low side is `pre-roll-bars`. **From 0.7** it also bounds the `at.bar` of a change (`changes[i].at.bar`, as written), and the end of the timeline and the endpoint of a window are those of the map (the end of bar 1,010,000 through the segments) | Every request, typed or encoded |
| `pre-roll-bars` | 1,000 | **From 0.6.** How many bars may lie before bar 1: bars 0 to −999, so the lowest time is the start of bar −999, −1,000 × *B* frames. A written bar or `startBar` below −999 is refused as written; a located time, an offset target, an unphase position, an instant given as a frame or seconds, or a window start (⌊−1,000 × *B*⌋ for `time`, ⌊−1,000 × *B* + 1/2⌋ for `nearest-frame`) below the lowest time is refused after it is computed. The `field` is the path of the value ([the floor](#the-floor)) | A request that names 0.6, typed or encoded. At 0.1 to 0.5 the same values are `positive-whole-number`, `decimal-text` or `before-origin` |
| `sample-rates-per-request` | 8 | From 0.2: the entries of `sampleRates` in a `reexpress` request, counted as supplied, before any entry is read | Every request, typed or encoded |
| `cycles-per-request` | 16 | From 0.4: the entries of `cycleLengths` in a `coincidence` request, counted as supplied, before any entry is read | Every request, typed or encoded |
| `coincidence-count` | 1,000 | From 0.4: the `count` of a `coincidence` request | Every request, typed or encoded |
| `changes-per-request` | 256 | **From 0.7.** The entries of `changes`, counted as supplied, before any entry is read (at `changes`). An empty list is accepted | A request that names 0.7, typed or encoded. At 0.1 to 0.6 `changes` is an unknown field |
| `unavailable-entries` | 10,000 | **From 0.7.** The entries of one `unavailableSpans` list after equal runs of bars are merged. A computed bound on a derived list: no `field`, with a `suggestion`. The last refusal decided before the result is returned. Only a request with `changes` can reach it (without them a list has at most 2,048 entries) | A request that names 0.7 with `changes`, typed or encoded |
| `pulses` | 10,000 | **From 0.8.** The pulses one `pulses` answer lists. Decided from the window's count before any pulse is built: no `field`, with a `suggestion` that names the count, a shorter window, a longer cycle length and `pulse-count`. `pulse-count` has no such limit and answers up to 2^127 − 1 | A `pulses` request that names 0.8, typed or encoded. At 0.1 to 0.7 the operation does not exist |
| `exact-integer-magnitude` | 2^127 − 1 | A normalized exact integer component; beyond it is `unrepresentable-value`, not `limit-exceeded`. From 0.2 also each exact integer component of a request, as written | Every request; no grid request within the other limits reaches it, a `resolve` or `reexpress` request can |

There is no separate limit on `startBar` plus `barCount`: the largest grid request ends before bar 1,010,000.

**Written limits and reduced-output limits (kept apart).** Every limit above is judged on one of three things, and a request is refused for the first kind before the others are looked at:

| Kind | Judged on | Limits |
|------|-----------|--------|
| **Written** | the text or number as supplied, before any value is computed | `request-bytes`, `json-nesting-depth`, `tempo-whole-digits`, `tempo-decimal-digits`, `tempo-numerator-digits`, `tempo-denominator-digits` (the digits counted as written, so leading zeros count), `sample-rate`, `start-bar`, `bar-count`, `division`, `divisions-per-request`, `points-per-request`, `sample-rates-per-request`, `cycles-per-request`, `coincidence-count`; `changes-per-request` (from 0.7); `bar-number` for the bar of a coordinate as written, and (from 0.7) for the `at.bar` of a change as written; `pre-roll-bars` (from 0.6) for a bar or `startBar` as written; `exact-integer-magnitude` for an exact integer component as written (from 0.2), at its own path |
| **Reduced-output** | a required exact result after reduction; a wide intermediate alone never refuses | `exact-integer-magnitude` for a required output (`unrepresentable-value`, `rule` `exact-value-bound`, naming the item) |
| **Computed** | a value the engine derives | `positions` (decided before any position is built), `pulses` (from 0.8, decided from the window's count before any pulse is built), the 2,048 unavailable-span entries (from 0.7, with changes, the 10,000 of `unavailable-entries`, decided last), `bar-number` for a derived bar (a located time's bar, an offset target), `pre-roll-bars` for a derived time (a located time, an offset target, an unphase position, an instant, a window start) |

The ratio digit limits are written limits only. They do not bound a reduced output, and they do not reduce the written text: `0000000000001/3` is 13 digits and is refused, `800/6` is 3 digits over 1 and is accepted. The kind is given in this separate table, not as a column of the table above.

**Evidence for the grid and the reduced-output bound, and where it comes from.** For a grid request the largest reduced component over the corner search is the frame address at the end of the last bar. It was found at design time with an exact-fraction search script that is kept outside the repository (so it cannot be re-run from the repository). The architect reviewer of the 0.5 build (advisory review of the candidate `4c88a67`, finding R-02) re-ran the decisive corner on the candidate command line tool: tempo `1/9999999`, a counted thirty-second note, meter 32/1, sample rate 1,000,000, bars 1,000,000 to 1,009,999. Its `endFrameExclusive` is `620543323545661440000000` (6.2054 × 10^23), the largest digit string in the whole answer, which is 2.74 × 10^14 times below 2^127 − 1. That is **reviewer evidence from one run**; no committed test, fixture or script re-checks it, and the slowest-tempo grid fixture asks only bar 1. It supports the statement that no legal grid request is expected to reach the bound; it is not a proof. From 0.6 the negative side reaches at most 1,000 bars below bar 1, about a thousandth of the 1,010,000 bars on the positive side at the same timeline, so the statement is unchanged; that is a derivation from the same corner, not a new search, and not a proof. **From 0.7 the statement holds for a request with no `changes` only.** With a map the largest frame address is unchanged (every bar is at most as long as the longest bar of any segment, so the end of the timeline is at most 1,010,000 times that, the same corner), but a bar start is a sum of up to 256 exact lengths and its remainder can have a denominator beyond 2^127 − 1 when the tempos are several different 12-digit ratios: such a request can be refused with `unrepresentable-value` ([An accumulated remainder can be unrepresentable](#an-accumulated-remainder-can-be-unrepresentable)). That is a derivation and two committed fixtures, not a search of the whole space.

The byte cap does not apply to results; see [Result sizes](#result-sizes). For long points the byte cap binds before `points-per-request`: 10,000 points fit under 1,048,576 bytes only when they average at most 103 bytes, and with every component written at 39 digits at most 7,036 `resolve` coordinates, 6,392 `reexpress` coordinates or 5,956 frame positions fit (computed).

**Two caps, kept apart (from 0.3).** The **item cap** is `points-per-request`: at most 10,000 entries in `points`, `times` or `items`, counted as supplied before any entry is read (step 6), and the error is `limit-exceeded` with `limit.name` `points-per-request`. The **encoded byte cap** is `request-bytes`: at most 1,048,576 bytes of UTF-8 in the whole encoded request, checked first (step 1) on every encoded request alike, and the error is `limit-exceeded` with `limit.name` `request-bytes` and no `field`. A request must satisfy both, and which one binds depends on the size of an entry. A `locate` time is 13 bytes at its smallest (`{"frame":"0"}`) and 175 at its largest, so the item cap binds for small times and the byte cap for the largest ones (at most 5,956 times). An `offset` item carries its own `by`, so it is at least 140 bytes (unit `bars`) and at most 7,435 items fit under the byte cap (7,436 is refused, with the shortest timeline; with a 4/4 timeline at 120 and the unit `frames` an item is 142 bytes and 7,331 fit; found by running the engine at implementation, the proposal's first computation took the longer item): an encoded `offset` request cannot reach 10,000 items, and one with 10,001 is refused by `request-bytes` before any item is read. Only a typed Rust request, which has no encoded form and no byte cap, can reach the item cap for `offset`. The 10,000-item `offset` output size in the [sizes](#result-sizes-of-locate-and-offset-contract-03) is a theoretical bound that no encoded request reaches. **From 0.4** the item cap also counts the `points` of `phase` and the `items` of `unphase`. The computed 10,000-instant `phase` requests (219,095 bytes of frame instants, 834,692 bytes of coordinate instants) and the 10,000-item `unphase` request (608,075 bytes, divisions 5 and 7 with `nearest`) are under the byte cap, so the item cap binds for them ([sizes](#result-sizes-of-the-04-operations)).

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

The tool answers a request of any operation: it calls `answer_any_encoded`, so a 0.1 request is a grid request and gets exactly the line, the exit status and the empty standard error it always did, a 0.2 request gets the result of its operation (`grid-result`, `resolve-result` or `reexpress-result`) as one line, and a 0.3 request also may get a `locate-result` or an `offset-result`, and a 0.4 request a `window-result`, `count-result`, `phase-result`, `unphase-result` or `coincidence-result`. A request of an earlier version that names an operation its version does not define gets the exact error of its version ([Which version defines which operation](#which-version-defines-which-operation)). The one-bar request writes one line to standard output that begins with the range, frames 0 to 96,000; its first nonzero ticks are frame 4,000 (1/6) and frame 4,800 (1/5). The same request with the tempo `abc` writes the [tempo `abc` error](#error-examples) to standard error and exits 2, and any argument gives the `unexpected-argument` error:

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

A 0.4 `count` request, the one of [`fixtures/count/count-8-bars-divisions-5-6.json`](../fixtures/count/count-8-bars-divisions-5-6.json), and a 0.3 request that names `count`:

```bash
printf '%s' '{"version":"0.4","operation":"count","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"window":{"firstFrame":"0","endFrameExclusive":"768000"},"divisions":[5,6]}' | target/release/timetravel
# standard output, exit status 0:
# {"kind":"count-result","version":"0.4","window":{"firstFrame":"0","endFrameExclusive":"768000","frameCount":"768000"},"count":"320","unavailableSpans":[]}
printf '%s' '{"version":"0.3","operation":"count","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"window":{"firstFrame":"0","endFrameExclusive":"768000"},"divisions":[5,6]}' | target/release/timetravel
# standard error, exit status 2:
# {"kind":"error","version":"0.3","code":"invalid-field","field":"operation","rule":"allowed-value","message":"Operation must be one of grid, resolve, reexpress, locate or offset."}
```

The two 0.4 lines above are the recorded document of the fixture and the version gate ([`operation-window-in-0-3-request`](../fixtures/raw/operation-window-in-0-3-request.json) is the same gate for `window`). Both commands were run through the debug build of the tool that was already in this checkout (`target/debug/timetravel`, modified 2026-12-08 03:17; the commit it was built from was not recorded) while this reference was written, and gave exactly these lines and exit statuses 0 and 2; the repository's agreement test, `crates/timetravel-cli/tests/agreement.rs`, runs every 0.4 fixture through the real program, the library and the compiled bridge.

## The WebAssembly bridge

The bridge is the crate `timetravel-bridge` compiled to `wasm32-unknown-unknown` as its own WebAssembly module, separate from the viewer's. It has one export:

- `handleRequest(text)`: the request as a string in, the outcome document as a string out. The UTF-8 length of the string is checked against the 1,048,576-byte cap, then the request is answered exactly as the command line tool answers it, whatever its operation (`grid`, `resolve`, `reexpress`, from 0.3 `locate` or `offset`, and from 0.4 `window`, `count`, `phase`, `unphase` or `coincidence`). Read the document with `JSON.parse` and tell a result from an error by `kind`: `grid-result`, `resolve-result`, `reexpress-result`, `locate-result`, `offset-result`, `window-result`, `count-result`, `phase-result`, `unphase-result`, `coincidence-result` or `error`. A refused request is an ordinary return value, not an exception.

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

#### Result sizes of the 0.4 operations

The 0.4 results grow with the number of positions, items or points they hold. **This section holds computed figures only; no 0.4 size, memory or timing has been measured yet.** The figures are from the [contract 0.4 proposal](proposals/contract-0.4.md#211-sizes-and-limits-computed-not-measured), computed with an independent exact-arithmetic model outside the repository (compact JSON with the trailing newline, valid requests whose items all succeed); this document did not recompute them. The measured Node/WebAssembly figures and the native scheduling-preparation figures are separate reports, still to come, and will be kept in their own tables and never mixed with these.

| Case | Request | Response | Cap that binds |
|------|---------|----------|----------------|
| `phase`, 10,000 frame instants (128 quarter-note BPM, 4/4, 44.1 kHz, a cycle of 1/7 bar) | 219,095 bytes | 1,583,137 bytes (158.3 bytes a point) | the item cap (`points-per-request`) |
| `phase`, 10,000 coordinate instants | 834,692 bytes | 1,426,689 bytes | the item cap; the byte cap (1,048,576) is not reached |
| `unphase`, 10,000 items (divisions 5 and 7, `nearest`) | 608,075 bytes | 2,874,705 bytes (287.5 bytes an item) | the item cap |
| `coincidence`, 1,000 points (one cycle of 1 bar, `nearest`) | 321 bytes | 283,077 bytes | `coincidence-count` |
| `count` | about 300 bytes | 178 bytes | none |
| `window` at the positions limit (120 quarter-note BPM, 4/4, 48 kHz, division 6, [0, 800,000,000), 200,000 positions) | about 330 bytes | 51,381,004 bytes of response text (256.9 bytes a position), measured through the compiled bridge in Node; the real CLI printed 51,381,005 bytes, the response text plus one trailing newline (checked directly: `timetravel` piped to `wc -c` gave 51,381,005, and the last bytes are `]}` and a newline) | `positions` |
| `window` (128 quarter-note BPM, 4/4, 44.1 kHz, divisions 5 and 7, 11,001 positions) | about 330 bytes | 2,887,723 bytes | |
| `window`, 1 bar, 8 bars, 32 bars (120 quarter-note BPM, 4/4, 48 kHz, divisions 5 and 6) | | 9,988, 78,660 and 317,893 bytes (40, 320 and 1,280 positions) | |

A window at the limit is about 51 MB, as large as the largest grid result (54 to 60 MB). **A constraint for any future viewer integration, not a measurement:** the viewer worker rejects an answer larger than 8,388,608 UTF-16 code units, so, for all-ASCII positions of about 257 to 288 bytes, only windows of about 29,000 to 32,600 positions fit it (computed). A renderer that pages sizes its blocks with `count` first. The viewer is not changed by 0.4 and does not call these operations, and the 0.4 limits are unchanged by this constraint.

**Inferred, not measured:** scaling the measured WebAssembly linear-memory ratios of 0.2 and 0.3 (4.8 to 6.4 times the response) gives about 250 to 330 MiB for a window at the limit. This is an estimate to be replaced by the planned measurement, not an expectation.

#### Result sizes at 0.6

**These figures are computed from the result format, not measured: no program was run for them, and no timing or memory figure is given here.** At 0.6 a number in a result can be negative, and a minus sign is the only thing that makes it longer. A negative `bar` is a JSON number and is never longer than the seven-digit largest positive bar (1,010,000): the lowest, −999, is four characters. Each exact-integer string that can now be negative (`frame`, each `frames` entry, `nearestFrame`, and the numerator of `elapsedSeconds`; the numerators of residuals and distances were already signed) grows by at most one byte, the `-`. Every worst case of the tables above therefore grows by at most the number of such fields it holds.

For a position that is five fields at most: `time.frame`, two `frames` entries, `nearestFrame` and the `elapsedSeconds` numerator, so at most 5 extra bytes per position. For the 200,000-position window or grid that is at most **1,000,000 extra bytes**, under 2% of the 54 to 60 MB cases (54,458,095 and 59,819,084 bytes above). The ruler of a grid result is bounded by the same rule: only the at most 1,000 bars before bar 1 can hold negative values, and a boundary point gains at most one byte in `frame` and one in `nearestFrame`, so at most 1,000 × (2 + 2*n*) × 2 bytes for *n* beat spans a bar (20,000 bytes at 4 spans, 132,000 at 32). A `reexpress` rate entry has `time.frame`, two `frames` entries and `nearestFrame`, so at most 4 extra bytes per entry and one more per point for the `elapsedSeconds` numerator.

A request can carry a sign too: a signed `frame`, window bound or `seconds` numerator adds at most one byte each. The counts of how many entries fit under the 1,048,576-byte request cap (above) were computed with unsigned components and are not recomputed for signed ones; they can fall by a few entries at the longest spelling. The viewer is unchanged and sends no signed value.

#### Result sizes of `pulses` and `pulse-count` (contract 0.8)

**These figures are computed from the result format, not measured: no program was run for them.** A pulse is a position without `divisions` and with a `cycle`: about 239 bytes for a typical one (a small fraction, a 5-digit frame) and at most about 684 in the worst case (every number 39 digits, bar 1,010,000, with `nearestFrame`). The limit of 10,000 pulses therefore bounds a `pulses` result at about 2.4 MB typical and 6.8 MB worst case. The 200,000 positions of a `window` would be 47.8 MB typical and 136.8 MB worst case for the same shape, which is why the limit is 10,000: a limit can be raised later without breaking any caller and cannot be lowered without breaking one. A `pulse-count` result is a few hundred bytes whatever the window.

## The schema files

Sixteen JSON Schema files (draft-07): two for each of the versions 0.2 to 0.8, and the two 0.1 files. The files of 0.1, 0.2 and 0.3 are not changed, and neither are those of 0.4 and 0.5 by 0.6, those of 0.6 by 0.7, nor those of 0.7 by 0.8.

- [`docs/schema/grid-request-0.1.schema.json`](schema/grid-request-0.1.schema.json): one 0.1 request.
- [`docs/schema/outcome-0.1.schema.json`](schema/outcome-0.1.schema.json): one outcome of a 0.1 request, `oneOf` a result or an error, told apart by `kind`.
- [`docs/schema/request-0.2.schema.json`](schema/request-0.2.schema.json): one 0.2 request, `oneOf` the grid, `resolve` and `reexpress` requests (the grid request has the optional `operation`).
- [`docs/schema/outcome-0.2.schema.json`](schema/outcome-0.2.schema.json): one outcome, `oneOf` a `grid-result`, a `resolve-result`, a `reexpress-result` or an error, told apart by `kind`. It accepts every outcome of a 0.1 request too.
- [`docs/schema/request-0.3.schema.json`](schema/request-0.3.schema.json): one 0.3 request, `oneOf` the grid, `resolve`, `reexpress`, `locate` and `offset` requests, written from the accepted YAML of the [contract 0.3 proposal](proposals/contract-0.3.md#28-the-schema-additions-yaml-as-in-the-contract-summary). It adds `SignedDecimalString`, `SignedFractionInput`, `TimeInput` (exactly one of `{frame, remainder?}` and `{seconds}`), `DurationInput` (the five units) and the two new requests.
- [`docs/schema/outcome-0.3.schema.json`](schema/outcome-0.3.schema.json): one outcome, `oneOf` the three earlier results, a `locate-result`, an `offset-result` or an error. It adds `SignedFraction` (the residual) and accepts every outcome of a 0.1 or 0.2 request too.
- [`docs/schema/request-0.4.schema.json`](schema/request-0.4.schema.json): one 0.4 request, `oneOf` the grid, `resolve`, `reexpress`, `locate`, `offset`, `window`, `count`, `phase`, `unphase` and `coincidence` requests, written from the approved YAML of the [contract 0.4 proposal](proposals/contract-0.4.md#29-the-schema-additions-yaml-as-in-the-contract-summary). It adds `InstantInput` (exactly one of `{coordinate}`, `{frame, remainder?}` and `{seconds}`), `CycleLengthInput` (an unsigned amount and one of the five units), `WindowSpec`, `Assign` and the five new requests, with their properties in the fixed checking order.
- [`docs/schema/outcome-0.4.schema.json`](schema/outcome-0.4.schema.json): one outcome, `oneOf` the five earlier results, a `window-result`, a `count-result`, a `phase-result`, an `unphase-result`, a `coincidence-result` or an error. It adds `WindowBounds` and `CycleSummary`, types `version` as one of `"0.1"` to `"0.4"` (a result or an error never carries another), and accepts every outcome of a 0.1, 0.2 or 0.3 request too.
- [`docs/schema/request-0.5.schema.json`](schema/request-0.5.schema.json): one 0.5 request, the 0.4 schema with one change: `tempo.value` also matches the ratio spelling `p/q` (the pattern is `^([0-9]+(\.[0-9]+)?|[0-9]+/[0-9]+)$`, and the 12 and 7 digit limits are `x-limit` entries marked `from 0.5`). The schema does not tie the ratio to a version: a ratio in a request that names 0.1 to 0.4 is `invalid-field`, rule `tempo-text`, whatever the schema says.
- [`docs/schema/outcome-0.5.schema.json`](schema/outcome-0.5.schema.json): the 0.4 outcome schema with `version` one of `"0.1"` to `"0.5"`; the result shapes are unchanged.
- [`docs/schema/request-0.6.schema.json`](schema/request-0.6.schema.json): one 0.6 request, the 0.5 schema with the position changes of [Positions before bar 1](#positions-before-bar-1-from-06): `bar` (a coordinate's) and `startBar` are integers with a minimum of −999 (`startBar` at most 1,000,000, `bar` at most 1,010,000; the `x-limit` entries name `start-bar` or `bar-number` and the new `pre-roll-bars`, `from` 0.6), and `frame`, `firstFrame`, `endFrameExclusive` and the numerator of `seconds` use the signed pattern `^(0|-?[1-9][0-9]*)$` (`SignedDecimalString`, rule `decimal-text` for another spelling) instead of the unsigned `^(0|[1-9][0-9]*)$`, which stays documented for 0.2 to 0.5 in the `$comment`s. `remainder`, `fraction`, denominators and cycle lengths stay unsigned, and the tempo is as in 0.5. Like every schema here it is not tied to a version: a request that names 0.1 to 0.5 with a negative value is refused by TimeTravel (`positive-whole-number`, `decimal-text`) whatever the schema says.
- [`docs/schema/outcome-0.6.schema.json`](schema/outcome-0.6.schema.json): the 0.5 outcome schema with `version` one of `"0.1"` to `"0.6"`; `bar` and `startBar` may be negative (the `minimum` of 1 on a coordinate's `bar` is dropped, with a `$comment`); `frame`, each `frames` entry, `nearestFrame`, the bounds of a range or window and the `elapsedSeconds` numerator use the signed pattern (`frameCount` and the other counts stay unsigned); and the `$comment`s of the error's `rule` and `limit.name` name `pre-roll-bars` (from 0.6) and `before-origin` as 0.3 to 0.5 only. The result shapes are unchanged. Both 0.6 files are written by `aidlc/spaces/default/intents/261208-pre-roll-signed-0-6/construction/code-generation/make-schemas-0-6.py` from the 0.5 files by exact, count-asserted replacements.
- [`docs/schema/request-0.7.schema.json`](schema/request-0.7.schema.json): one 0.7 request, the 0.6 schema with the optional `changes` member added to every operation (after `sampleRate`, the place it is read): `Changes` (an array with `maxItems` 256, the `x-limit` name `changes-per-request`; in TimeTravel a longer list is `limit-exceeded`, not `invalid-field`), `TimelineChange` (an object with the required members `at`, `tempo`, `meter` and `beatGrouping` and no others; `tempo`, `meter` and `beatGrouping` are the same `Tempo`, `Meter` and `BeatGrouping` definitions as the top level) and `ChangeAt` (an object with the one required member `bar`, an integer with a minimum of 2 and the `x-limit` name `bar-number`, 1,010,000). The `$comment`s say that `changes` is an unknown field at 0.1 to 0.6, that a coordinate's `span` is judged against its own bar's segment, and that the entries' bars ascend strictly (`change-order`). Like every schema here it is not tied to a version.
- [`docs/schema/outcome-0.7.schema.json`](schema/outcome-0.7.schema.json): the 0.6 outcome schema with `version` one of `"0.1"` to `"0.7"`; an `unavailableSpans` entry has the optional integers `firstBar` and `lastBar` (the run of bars, present together and only in an answer to a request with changes) and the lists allow up to 10,000 entries (`maxItems` 10,000 on the eight emitting results; 2,048 before); a `coincidence-result` has the optional fractions `periodBars` and `periodWholeNotes`; and the `$comment`s of the error's `rule` and `limit.name` name `change-order`, `changes-per-request` (256, at `changes`) and `unavailable-entries` (10,000, no `field`). The other result shapes are unchanged. Both 0.7 files are written by `aidlc/spaces/default/intents/261209-tempo-meter-maps/construction/code-generation/make-schemas-0-7.py` from the 0.6 files by exact, count-asserted replacements.
- [`docs/schema/request-0.8.schema.json`](schema/request-0.8.schema.json): one 0.8 request, the 0.7 schema with the two new requests, `PulsesRequest` and `PulseCountRequest` (required `window` and `cycleLength`, optional `anchor`, `assign` and `changes`, and `frameRounding` in `pulses` only; no `divisions`), the two new `operation` values and the `pulses` limit in the `x-limit` annotations. The schema does not tie an operation to a version.
- [`docs/schema/outcome-0.8.schema.json`](schema/outcome-0.8.schema.json): the 0.7 outcome schema with `version` one of `"0.1"` to `"0.8"`, a `PulsesResult` (`pulses-result`, `positions` of at most 10,000 `PulsePosition`s, each a position with a `cycle` and no `divisions`) and a `PulseCountResult` (`pulse-count-result`, `count`), and the `$comment`s of the error's `limit.name` naming `pulses` (10,000, no `field`). The other result shapes are unchanged.

`x-rule` and `x-limit` are annotations that name the rule or the limit of a field; a validator ignores them, and one in a strict mode that rejects unknown keywords must be told they are annotations. The comments of the approved YAML are kept as `$comment`, with these exceptions. The error's `version` in the 0.2 outcome file states the rule of [Version negotiation](#version-negotiation) (the 0.1 file still says that every error carries `"0.1"`, which is true of every error of a 0.1 request; it refers to the recorded difference [X3](#x3-replaced-in-02-every-error-carries-version-01), now replaced by that rule). `requestedVersion` takes the narrower wording of the contract's error table, which this build follows (present on the `version-format` and `unsupported-version` errors only; [X4](#x4-requestedversion-is-present-on-two-errors-only)). The 0.2 request file lists the properties of each operation in the fixed checking order, and defines the timeline fields once.

Use them to catch shape errors early in your own code and tests. They never replace TimeTravel's checks: a request the schema accepts can still be refused, and TimeTravel's answer is the one that counts.

Since the schema-validation stage, all sixteen schema files are checked by committed tests, `crates/timetravel-conformance` (a pinned validator against corpora generated at run time); the "checked once" and "checked by no committed test" statements below record how each file was first checked when it was written.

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

**The 0.4 files** were checked once, on 2026-12-08, by seven short `python3 -c` one-liners run from the shell: nothing was written to the repository, nothing is part of `scripts/check.sh`, nothing re-runs them, and no validator or CI step is added. **No JSON Schema validator is installed on the build machine (Python's `jsonschema` is absent; there are no Node modules in the repository) and none was added**, so this was not a validation against the files by a validator. It checks that each file is JSON and that every `$ref` resolves (30 definitions in the request file, 24 in the outcome file); that the request of every one of the 73 new operation fixtures (`window`, `count`, `phase`, `unphase`, `coincidence`) has only properties its request definition lists and all its required ones, with `assign` and `frameRounding` inside their enums; that every instant of those requests has exactly one form and every cycle length one of the five units; that the expected document of each of the 179 error or 0.4 fixtures has the keys its definition requires and no key it does not list, every decimal string (1,656 of them) canonical, and every position the five required keys; and that of the 34 raw inputs that are 0.4 requests of one of the ten operations (the grid included), 32 have the key shape of their definition and 2 do not, the two that TimeTravel refuses for an unknown field (`count-with-frame-rounding`, `window-with-grid-field`). It does not check the patterns, `oneOf` branches, ranges or limits of the schema files, nor the files against the draft-07 meta-schema. The exact commands and their output are recorded in [the 0.4 checkpoint](checkpoints/0-4-window-phase.md#one-off-schema-check-outside-the-repository-checks). The earlier files are unchanged and were checked as written above.

**The 0.6 files** were checked once, on 2026-12-08, with a short hand-written validator for the draft-07 keywords the files use (`$ref`, `type`, `required`, `properties`, `additionalProperties`, `items`, `minimum`, `pattern`, `enum`, `const`, `oneOf`, `anyOf`, `allOf`, `not`), run from standard input: nothing was written to the repository, nothing is part of `scripts/check.sh`, no validator or CI step is added, and no JSON Schema library was installed or tried. It is not a full implementation and does not check the files against the draft-07 meta-schema. It confirmed that both files are JSON; that the request of each of the 63 fixtures under `fixtures/contract-0.6/grid/` and `ops/` is accepted by the 0.6 request schema and its expected document by the 0.6 outcome schema; and that the expected error of each of the 32 raw cases is accepted by the 0.6 outcome schema. Of the 32 raw inputs, the request schema refuses 16 (the seven bars of −1,000 or below, which fall under the minimum of −999 where TimeTravel answers `pre-roll-bars`; the eight signed-text cases, `-0`, `+3` and leading zeros, as TimeTravel does with `decimal-text`; and the negative `remainder` numerator) and accepts 16 that TimeTravel refuses (the derived floors such as a located time or a window start, the limits above the maximum, the written bound, the window order and the position cap, and the unsupported version `0.7`).

**The 0.7 files** were checked once, on 2026-12-09, by a one-off script, `aidlc/spaces/default/intents/261209-tempo-meter-maps/construction/code-generation/check-schemas-0-7.py` (standard library only; it writes nothing), with a short hand-written checker for the draft-07 keywords the two files use (`$ref`, `type`, `required`, `properties`, `additionalProperties`, `items`, `minItems`, `maxItems`, `minimum`, `maximum`, `pattern`, `enum`, `const`, `oneOf`, `allOf`; `anyOf` and `not` are implemented too and unused). **No JSON Schema validator is installed and none was added or tried.** The checker is not a full implementation and does not check the files against the draft-07 meta-schema. **The schemas are checked by no committed test:** the script is kept beside the generator but is not part of `scripts/check.sh`, nothing runs it, and no validator or CI step is added (the limitation of the 0.6 files, carried forward). It confirmed that both files are JSON and every `$ref` resolves (33 definitions in the request file, 24 in the outcome file); that the request of each of the 67 fixtures under `fixtures/contract-0.7/grid/` and `ops/` is accepted by the 0.7 request schema and its expected document by the 0.7 outcome schema; that the expected error of each of the 41 raw cases is accepted by the 0.7 outcome schema; that the 63 fixtures of `fixtures/contract-0.6/grid/` and `ops/` (7 and 56), with their version written as `0.7` in the request and the expected document, are accepted by both; that the 200 seeded requests of the 0.6 baseline rewritten to 0.7 are accepted, and of the 30 `changes` probes rewritten to 0.7 the 10 empty lists and the 10 valid entries are accepted and the 10 malformed entries refused, with each of the 30 expected errors of `changes-probes-expected.tsv` accepted by the outcome schema; that 15 deliberately wrong requests (an `at.bar` of 0 or 1, as text or as `3.0`, an extra `at` member, each missing entry member, `sampleRate` in an entry, a non-array `changes`, an entry that is not an object, 257 entries) are refused by the request schema and 7 wrong outcomes (a `firstBar` or `lastBar` as text, a `periodBars` that is not a fraction, a `periodWholeNotes` as a number, the version `0.8`, 10,001 unavailable entries, a limit value that is a number) by the outcome schema; and that 256 entries, `[]`, an `at.bar` of 2 and of 1,010,000, 10,000 unavailable entries and the cap error are accepted. Of the 41 raw inputs, the request schema refuses 18 and accepts 23 that TimeTravel refuses: the three requests that name 0.6 with `changes` (the schema is not tied to a version), a repeated or descending `at.bar` (`change-order`), a grouping sum against an entry's own meter, a tempo that reads as zero or has a zero denominator, an `at.bar` of 1,010,001 and the other limits above a maximum (`bar-number` at a terminal window or coordinate), the span count per bar, the accumulated remainder, the four `unavailable-entries` cases and the unit mix.

**The 0.8 files** are checked by one committed text test (`crates/timetravel-contract/tests/vocabulary.rs`, `documentation_the_0_8_schemas_name_the_pulse_operations_kinds_and_limit`), which confirms only that both files name the two operations, the two kinds and the `pulses` limit. No validator checks the committed 0.8 fixtures against them in this change, and the 0.6 and 0.7 files have no committed validation either.

## What the schemas cannot express

A schema judges one parsed JSON value and reports every problem it finds. These rules are TimeTravel's alone:

- **Below the document.** A schema sees a document only after it has been read: the byte cap `request-bytes`, `empty-input`, `not-utf-8`, `not-json` and the nesting limit `json-nesting-depth` come first. A repeated key (`duplicate-key`) usually disappears while the JSON is read, because most JSON readers keep one of the values silently; the schema then judges what is left.
- **Integer spelling.** Draft-07 counts `1.0` and `1e0` as integers; TimeTravel refuses them (`whole-number`). Many JSON readers, `JSON.parse` among them, also round integers above 2^53, while TimeTravel reads every integer exactly: `99999999999999999999999` in `sampleRate` is refused with `sample-rate`.
- **The input limits.** They are kept as `x-limit` annotations, because a value beyond one is `limit-exceeded`, not `invalid-field`: `tempo-whole-digits` and `tempo-decimal-digits` (the digits counted as written, so `0000000120` is refused), from 0.5 `tempo-numerator-digits` and `tempo-denominator-digits` (a ratio's digits counted as written), `sample-rate` (also for each target rate), `start-bar` (from 0.6 also `pre-roll-bars`), `bar-count`, `division`, `divisions-per-request` (the entries counted before duplicates are removed) and, from 0.2, `points-per-request`, `bar-number` and `sample-rates-per-request` (the entries counted as supplied); from 0.7 also `changes-per-request` and, for the `at.bar` of a change, `bar-number`.
- **Rules over several values or exact arithmetic:** `grouping-sum`, `greater-than-zero` (a tempo that reads as zero, such as `0` or `0.000`), the result size `positions`, and `unrepresentable-value` (`exact-value-bound`). From 0.2 also: a coordinate's `span` above the number of `beatGrouping` entries, a fraction or remainder that is not below 1, a denominator of 0 (the schema's pattern accepts `"0"`), a request component above 2^127 − 1 (the pattern accepts any number of digits), and a point whose reduced output is beyond the bound.
- **The supported version.** The schema checks the `major.minor` form only; `"99.0"` passes it and is `unsupported-version`. The 0.2 request schema does not tie `operation` to version 0.2 either: `"version":"0.1"` with `"operation":"grid"` passes it, and is `unknown-field` in TimeTravel. Use the 0.1 request schema for a 0.1 request.
- **The check order.** TimeTravel returns exactly one error, the first in its fixed order; a schema reports all problems at once, in no order. In particular all points are judged shape first, then value ([How a request is checked](#how-a-request-is-checked)).
- **Result invariants:** fractions in lowest terms with a positive denominator; remainders and span fractions below 1; no component above 2^127 − 1; positions unique and in ascending exact order; `frames` is `[frame]` exactly when the remainder is `0/1` and otherwise `[frame, frame + 1]`; `nearestFrame` on every position and boundary point or on none (and, in a `reexpress` result, on every rate entry or on none); `divisions` ascending; unavailable spans ordered by division, then span; `frameCount` equal to `endFrameExclusive` minus `firstFrame`; in a `resolve` or `reexpress` result, entry *i* answering entry *i* of the request, with `atRates[j]` carrying `sampleRates[j]`.
- **From 0.3:** the version gate (the 0.3 request schema accepts `"version":"0.2"` with `"operation":"locate"`, which TimeTravel refuses with the 0.2 `allowed-value` error, and `"0.1"` with it, which is `unknown-field`); `points-per-request` also on `times` and `items`, and the encoded byte cap, under which an encoded `offset` request cannot reach 10,000 items; the schema's `pattern` accepts any number of digits in a time, a coordinate fraction or an amount, while a component above 2^127 − 1 is `unrepresentable-value`; a `locate` remainder or seconds and an offset `from` fraction in range (`allowed-range`), a denominator of 0 and a `span` above the number of beat spans; an offset target before the origin (`before-origin`), a bar above 1,010,000 in a located time, a quantized tick or a target (`bar-number`), and a target or located output beyond the bound; and the result invariants of `locate` and `offset`: `nearestTick` and `residual` together or not at all, present exactly when `divisions` is not empty and one is available somewhere, a residual equal to the time minus the tick's time with a tie going to the later tick, and entry *i* answering entry *i*.
- **The error vocabulary:** which fields go with which code, and the closed lists of `rule`, `limit.name` and `field` values, which the schema types only as strings.
- **From 0.4:** the version gate (the 0.4 request schema accepts `"version":"0.3"` with `"operation":"window"`, which TimeTravel refuses with the 0.3 `allowed-value` error, and `"0.1"` with it, which is `unknown-field`); the `unit-mix` rule and its position in the check order; `greater-than-zero` of a cycle length's amount (the schema's pattern accepts `"0"`) and a denominator of 0; an `unphase` phase or an instant's `remainder` or fraction that is not below 1, a window whose end is before its first frame or above the endpoint of the timeline (`bar-number`), and a window of more than 200,000 positions (`positions`), which the schema cannot count; a bar above 1,010,000 in an instant, an `unphase` position or a `coincidence` point, an `unphase` position before the origin (`before-origin`), and a required output above 2^127 − 1; `points-per-request` also on `phase` and `unphase`, `cycles-per-request` and `coincidence-count`; and the result invariants of the new results: the positions of a `window` in the grid's order and exactly `count` of them, a `phase` of at least 0 and below 1 in lowest terms, the cycle summary and the period fields present together and only in the supported cases (the schema marks every part optional), `loopCycles` and `loopFrames` the denominator and numerator of `cycleFrames`, and entry *i* answering entry *i*.
- **From 0.6:** the position domain gate (the 0.6 request schema accepts a bar of 0, a signed frame and a `startBar` of −999 under `"version":"0.5"`, which TimeTravel refuses with `positive-whole-number` or `decimal-text`, and a derived target before bar 1 under 0.3 to 0.5, which is `before-origin`); `pre-roll-bars` for a bar or `startBar` below −999 (the schema's minimum says −999, but a breach of it is `invalid-field` in a schema and `limit-exceeded` in TimeTravel) and for a derived time or window start below the lowest time (a located time, an offset target, an unphase position, an instant given as a frame or seconds, `window.firstFrame`), which depend on the timeline; a written magnitude above 2^127 − 1 in a signed pattern; and, in the outcome, that `-0` never appears, a negative `frame` is a floor with a remainder below 1, a `frames` entry pair is `[frame, frame + 1]`, a `nearestFrame` is ⌊*x* + 1/2⌋ with an exact half going to the later frame, and a `bar` below 1 occurs only in a 0.6 result.
- **From 0.7:** the version gate (the 0.7 request schema accepts `changes` under `"version":"0.6"`, which TimeTravel refuses with `unknown-field` at `changes`, and under 0.1 to 0.5 the same); `changes-per-request` (the schema's `maxItems` says 256, but a breach of it is `limit-exceeded` in TimeTravel, and the count is judged before any entry is read) and the `bar-number` limit of `at.bar` (an `x-limit` annotation only, as for a coordinate's bar: a bar above 1,010,000 passes the schema and is `limit-exceeded` in TimeTravel); the ascending order of the entries' bars (`change-order`), an `at.bar` of 1 or below (the schema's minimum says 2, but a breach of it is `invalid-field`, rule `allowed-range`, in TimeTravel) and the sum of an entry's grouping against its own meter (`grouping-sum` at `changes[i].beatGrouping`); a coordinate's `span` against the number of beat spans of its own bar's segment; the terminal window and the endpoint of the timeline through the segments; an accumulated remainder beyond 2^127 − 1 (`unrepresentable-value`); the cap `unavailable-entries` (the outcome schema's `maxItems` of 10,000 is the same number, but the error has no `field` and names no request member) and its precedence against the other refusals; the one-class rule of `coincidence` over a map (`unit-mix`) and the members `periodBars` and `periodWholeNotes`, which the schema marks optional; and, in the outcome, that `firstBar` and `lastBar` appear together and only in an answer to a request with changes, that the runs are merged and scoped to the bars each operation reports, that the entries are ordered by division, span and `firstBar`, and that `cycleFrames` is absent for a cycle in bars, whole notes or spans over a map.
- **From 0.8:** the version gate (the 0.8 request schema accepts `pulses` and `pulse-count` under `"version":"0.7"`, which TimeTravel refuses with the `allowed-value` error of 0.7, and under `"0.1"`, which is `unknown-field`); the 10,000 `pulses` limit (an `x-limit` annotation and a `maxItems` on the result, while a request that would list more is `limit-exceeded`, decided from the count before any pulse is built); the cycle length's denominator of 0 and amount of 0 (the pattern accepts `"0"`); the window's order, floor and endpoint; the anchor's bar limits; that a count and a pulse above 2^127 − 1 are `unrepresentable-value` at `window`; that `count` equals the length of `positions` and that adjacent windows tile; that `positions` are in ascending exact time with unique `cycle` indices; that `frameRounding` is an unknown field in `pulse-count`; and the order of the checks in [The checks, in order](#the-checks-in-order).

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
- **Contract 0.2 replaces the difference with a rule:** the amended contract says what this build does. An error found after the decoder has identified a supported version carries that version; an error found before that carries `"0.1"`, and so does every error built outside a decoded request (see [Version negotiation](#version-negotiation)). `CURRENT_VERSION` keeps the value `"0.1"` for that role, and a separate constant, `LATEST_VERSION`, names the latest version (`"0.2"` in the 0.2 build, `"0.3"` since contract 0.3, `"0.4"` since contract 0.4, `"0.5"` since contract 0.5, `"0.6"` since contract 0.6, `"0.7"` since contract 0.7, `"0.8"` since contract 0.8). The rule is not the old "highest supported version" either: a malformed or unsupported version is still answered with `"0.1"`, not the latest. A release that stops supporting 0.1 must restate it.
- **Effect:** the only recorded response that changed in 0.2 is [`fixtures/raw/version-99-0.json`](../fixtures/raw/version-99-0.json), whose supported-version list was then `["0.1","0.2"]` and whose message ended `Supported versions: 0.1, 0.2.`; its envelope `version` stays `"0.1"`. **Contract 0.3 changes the same file again, and it is still the only existing fixture that changes:** the list is now `["0.1","0.2","0.3"]` and the message ends `Supported versions: 0.1, 0.2, 0.3.` **Contract 0.4 changes it once more, and with it `unsupported-version-0-9`, which 0.3 added: they are the only two existing fixtures that change:** the list is now `["0.1","0.2","0.3","0.4"]` and the message ends `Supported versions: 0.1, 0.2, 0.3, 0.4.` Every other 0.1, 0.2 and 0.3 answer is byte-identical to the frozen records (`fixtures/compat/outcomes-0-1.tsv`, `outcomes-0-2.tsv` and `outcomes-0-3.tsv`).

### X4: `requestedVersion` is present on two errors only

- **The contract says:** in its YAML error schema, the comment on `requestedVersion` reads "present when the requested version can be read as a string". Read alone, that covers every error of a request whose version is a string. The contract's error table is narrower: `invalid-field` carries `requestedVersion` "when the fault is in the version and it can be read as a string", and `unsupported-version` carries `requestedVersion` and `supportedVersions`.
- **This build does:** what the error table says. Only two errors carry `requestedVersion`: `invalid-field` with the rule `version-format`, and `unsupported-version`. The error constructors in `crates/timetravel-contract/src/messages.rs` set it on those two only. The expected error of [`fixtures/raw/invalid-tempo-text-abc.json`](../fixtures/raw/invalid-tempo-text-abc.json), a request with version `"0.1"`, has none. A missing version (`required`) or a version that is not a string (`wrong-type`) carries none either, which agrees with the table's "can be read as a string".
- **This reference states:** `requestedVersion` is present on the `version-format` and `unsupported-version` errors only. The approved contract and the runtime are unchanged.
