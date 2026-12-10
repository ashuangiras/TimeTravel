# Error wording chosen for contract 0.4

The contract says the wording of 0.4 messages is illustrative. This file fixes it once, for the
fixtures under `fixtures/raw/`, so that the contract implementation can adopt it **verbatim**.
`check_model.py` checks that every message and suggestion in a raw fixture appears in this file.

Style (as `crates/timetravel-contract/src/messages.rs` and the 0.2 and 0.3 raw fixtures): plain
sentences; the field's label first and capitalised; a request path is shown as words
(`items[0].phase.numerator` is "Items[0] phase numerator"); the wrong value is never echoed.

## Labels for the new request paths

| Path | Label |
|---|---|
| `window` | Window |
| `window.firstFrame` | Window first frame |
| `window.endFrameExclusive` | Window end frame |
| `assign` | Assign |
| `cycleLength` | Cycle length |
| `cycleLength.amount` | Cycle length amount |
| `cycleLength.amount.numerator` | Cycle length amount numerator |
| `cycleLength.unit` | Cycle length unit |
| `cycleLengths` | Cycle lengths |
| `cycleLengths[1]`, `cycleLengths[1].unit` | Cycle lengths[1], Cycle lengths[1] unit |
| `anchor`, `anchor.frame` | Anchor, Anchor frame |
| `points[0]` | Points[0] (as in 0.2) |
| `items[0]`, `items[0].cycle`, `items[0].phase`, `items[0].phase.numerator` | Items[0], Items[0] cycle, Items[0] phase, Items[0] phase numerator |
| `count` | Count |

## Messages in a fixture

Keyed by (operation, field, rule or limit). `code` is `invalid-field` unless stated.

| Operation | Field | Rule / limit | Message (verbatim) |
|---|---|---|---|
| window, count | `window.endFrameExclusive` | `allowed-range` | Window end frame must be at or after the first frame. |
| window, count | `window.endFrameExclusive` | `limit-exceeded`, `bar-number` 1010000 | Window end frame is past the end of bar 1010000. |
| window, count | `window.firstFrame` | `decimal-text` | Window first frame must be written as digits with no sign and no leading zeros, such as 3 or 0. |
| window, count | `assign` | `allowed-value` | Assign must be one of time or nearest-frame. |
| window | none | `limit-exceeded`, `positions` 200000 | This window would produce more than 200000 positions. |
| window | none | suggestion of the line above | Use a shorter window, fewer divisions or a coarser division, or ask for the count. |
| window | `startBar` | `unknown-field` | The request has a field the window operation does not define: startBar. |
| count | `frameRounding` | `unknown-field` | The request has a field the count operation does not define: frameRounding. |
| grid (0.4) | none | `limit-exceeded`, `positions` 200000 | This request would produce more than 200000 positions. (the grid's own message, unchanged) |
| grid (0.4) | none | suggestion of the line above | Use a narrower range, fewer subdivision rows or a coarser division. (unchanged) |
| grid (0.4) | `startBar` | `positive-whole-number` | Start bar must be a whole number of 1 or more. (unchanged) |
| phase | `cycleLength.amount` | `greater-than-zero` | Cycle length amount must be greater than zero. |
| phase | `cycleLength.amount.numerator` | `decimal-text` | Cycle length amount numerator must be written as digits with no sign and no leading zeros, such as 3 or 0. |
| phase | `cycleLength.unit` | `allowed-value` | Cycle length unit must be one of frames, seconds, whole-notes, bars or spans. |
| phase | `points[0]` | `item-form` | Points[0] must use one form: a coordinate, a frame with an optional remainder, or seconds. |
| phase | `points[0]` | `limit-exceeded`, `bar-number` | Points[0] is in a bar above 1010000. |
| phase, unphase, coincidence | the field named | `unrepresentable-value`, `exact-value-bound` | A required exact value is too large to represent. (unchanged) |
| unphase | `items[0].phase` | `allowed-range` | Items[0] phase must be at least 0 and less than 1. |
| unphase | `items[0].phase.numerator` | `decimal-text` | Items[0] phase numerator must be written as digits with no sign and no leading zeros, such as 3 or 0. |
| unphase | `items[0].cycle` | `decimal-text` | Items[0] cycle must be written as digits with an optional minus sign, no leading zeros, such as 3, 0 or -3. |
| unphase | `items[0].phase` | `required` | Items[0] is missing phase. |
| unphase | `items[0].cycle` | `before-origin` | Items[0] cycle lands before the start of bar 1. |
| unphase | `items[0].cycle` | `limit-exceeded`, `bar-number` | Items[0] cycle lands in a bar above 1010000. |
| coincidence | `cycleLengths` | `allowed-range` | Cycle lengths must list at least one length. |
| coincidence | `cycleLengths` | `limit-exceeded`, `cycles-per-request` 16 | The request lists more than 16 cycle lengths. |
| coincidence | `count` | `limit-exceeded`, `coincidence-count` 1000 | Count is above the limit of 1000. |
| coincidence | `count` | `allowed-range` | Count must be from 0 to 1000. |
| coincidence | `cycleLengths[0].amount` | `greater-than-zero` | Cycle lengths[0] amount must be greater than zero. |
| coincidence | `cycleLengths[1].unit` | `unit-mix` | Cycle lengths[1] unit cannot mix spans with another unit when the beat spans are not all equal. |
| coincidence | `count` | `limit-exceeded`, `bar-number` | Count reaches a point in a bar above 1010000. |
| any 0.4 | `operation` | `allowed-value` | Operation must be one of grid, resolve, reexpress, locate, offset, phase, unphase, coincidence, window or count. |
| any 0.3 | `operation` | `allowed-value` | Operation must be one of grid, resolve, reexpress, locate or offset. (unchanged) |
| any 0.2 | `operation` | `allowed-value` | Operation must be one of grid, resolve or reexpress. (unchanged) |
| any 0.1 | `operation` | `unknown-field` | The request has a field this version does not define: operation. (unchanged) |

### The version error (the two changed fixtures)

`Contract version {requested} is not supported. Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5.`
with `"supportedVersions":["0.1","0.2","0.3","0.4","0.5"]`. Envelope `version` stays `"0.1"` and
`requestedVersion` is unchanged. (`fixtures/raw/version-99-0.json` and
`fixtures/raw/unsupported-version-0-9.json`.)

## Messages with no fixture (proposed, so the implementation has one wording for every rule)

| Operation | Field | Rule | Message |
|---|---|---|---|
| any new operation | a field the operation does not define | `unknown-field` | The request has a field the {operation} operation does not define: {path}. |
| count (coincidence) | `count` | `whole-number` | Count must be written as a whole number, such as 3. |
| window, count | `window` | `required` | The request has no window. (the generic `required` wording) |
| unphase | `items[0].cycle` | `required` | Items[0] is missing cycle. |
| phase, unphase, coincidence | `cycleLength` | `required` | The request has no cycleLength. (generic) |
| coincidence | `cycleLengths` | `required` | The request has no cycleLengths. (generic) |
| phase, unphase, coincidence | `anchor` | `item-form` | Anchor must use one form: a coordinate, a frame with an optional remainder, or seconds. |
| phase, unphase | `cycleLength` | `unrepresentable-value` | A required exact value is too large to represent. |
| phase | `points` | `limit-exceeded`, `points-per-request` | The request lists more than 10000 points. (unchanged) |
| unphase | `items` | `limit-exceeded`, `points-per-request` | The request lists more than 10000 entries. (as `offset`'s `items`) |

## Decisions recorded here (accepted by the conductor, 2026-12-08)

- The end-of-timeline message is "Window end frame is past the end of bar 1010000.", following the
  pattern of the located-bar message ("Times[0] is in a bar above 1010000.") rather than the
  "above the limit of N" pattern, which would misstate a bar number as a frame limit.
- `unphase-missing-phase` uses "Items[0] is missing phase." (the pattern of the 0.3 "Items[0] is
  missing by.").
- The window refusal and the grid refusal are two different messages: the window one says "This
  window", the grid one keeps its 0.1 wording (WI5c is a grid request).
- The description of `unsupported-version-0-9.json` changes from "now including 0.3" to "now
  including 0.4" (a description, not part of the expected answer).

## Contract 0.5: the ratio tempo messages (field `tempo.value`)

| Rule or limit | Message |
|---|---|
| `tempo-ratio-text` | A ratio tempo must be written as two whole numbers separated by one slash, such as 400/3: digits only, with no sign, space or decimal point. |
| `tempo-numerator-digits` (12) | Tempo ratio has more than 12 digits before the slash. |
| `tempo-denominator-digits` (7) | Tempo ratio has more than 7 digits after the slash. |
| `tempo-ratio-denominator` | Tempo ratio denominator must be greater than zero. |
| `greater-than-zero` (numerator) | the existing tempo message |

A slash at 0.1 to 0.4 keeps the existing `tempo-text` message, carrying the request's version.

## Contract 0.6: the pre-roll and signed-text messages

Two wordings are new in use at 0.6; both are written by `crates/timetravel-contract/src/messages.rs` (`pre_roll_limit`
and `signed_decimal_text`) and appear verbatim in `fixtures/contract-0.6/raw/`. The style is the one above: the
field's label first and capitalised, the path shown as words, the wrong value never echoed.

**`pre-roll-bars`** (`limit-exceeded`, `limit` `{"name":"pre-roll-bars","value":"1000"}`): "{Label} is more than 1000
bars before bar 1." The number is written without a thousands separator, as in "Sample rate is above the limit of
1000000." The wording is the same at every path:

| `field` | Message |
|---|---|
| `startBar` | Start bar is more than 1000 bars before bar 1. |
| `points[0].bar` (`resolve`) | Points[0] bar is more than 1000 bars before bar 1. |
| `points[1].coordinate.bar` (`reexpress`, `phase`) | Points[1] coordinate bar is more than 1000 bars before bar 1. |
| `items[0].from.bar` (`offset`) | Items[0] from bar is more than 1000 bars before bar 1. |
| `anchor.coordinate.bar` | Anchor coordinate bar is more than 1000 bars before bar 1. |
| `anchor` (a frame or seconds) | Anchor is more than 1000 bars before bar 1. |
| `points[1]` (a `phase` instant) | Points[1] is more than 1000 bars before bar 1. |
| `times[0]` (`locate`) | Times[0] is more than 1000 bars before bar 1. |
| `items[0].by` (`offset`) | Items[0] by is more than 1000 bars before bar 1. |
| `items[0].cycle` (`unphase`) | Items[0] cycle is more than 1000 bars before bar 1. |
| `window.firstFrame` (`window`, `count`) | Window first frame is more than 1000 bars before bar 1. |

**Signed `decimal-text`** (`invalid-field`, rule `decimal-text`): "{Label} must be written as digits with an
optional minus sign, no leading zeros, such as 3, 0 or -3." This is the 0.3 wording of a signed amount and of an
`unphase` cycle; at 0.6 it also covers `times[0].frame`, `times[0].seconds.numerator`, `points[0].frame`
(`reexpress`), `anchor.frame` and `points[0].frame` of a `phase` request, `window.firstFrame` ("Window first frame
…") and `window.endFrameExclusive` ("Window end frame …"). An unsigned value keeps the unsigned wording ("… with no
sign and no leading zeros, such as 3 or 0."): a `remainder` numerator, a fraction's denominator and a cycle
length's amount, at every version. At 0.1 to 0.5 the fields above keep the unsigned wording too.

**The version error** at 0.6: `Contract version {requested} is not supported. Supported versions: 0.1, 0.2, 0.3,
0.4, 0.5, 0.6.` with `"supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6"]`; the envelope `version` stays
`"0.1"`.

`unrepresentable-value` for a written magnitude above 2^127 − 1 keeps its wording ("A required exact value is too
large to represent.", rule `exact-value-bound`, limit `exact-integer-magnitude`), at the value's own path.
`before-origin` keeps its wording ("… lands before the start of bar 1.") at 0.3 to 0.5 and is not used at 0.6.

## Contract 0.8

`pulses` limit (`limit-exceeded`, `pulses`, `10000`, no field): "This request would list {n} pulses; at most 10000 are listed." Suggestion: "Use a shorter window or a longer cycle length, or ask pulse-count, which answers {n}." The 0.8 `operation` message names twelve operations, ending "…, count, pulses or pulse-count."; the version error lists 0.1 to 0.8.
