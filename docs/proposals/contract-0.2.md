# Contract 0.2: draft for approval

**Correction, 2026-12-04:** the two "typical" rows of the section 3 table (2,958,479 and 13,001,150 bytes) came from a generator that put a fraction of 1 or more, an invalid input, on 1,666 of its 10,000 points; with every fraction below 1 the computed typical figures are 2,955,143 bytes for `resolve` and 13,002,077 bytes for `reexpress` 10,000 × 8 (requests 685,791 and 835,838 bytes), still computed, not measured. The contract summary carries the corrected rows; this draft's table and the diff are left as approved.

**Status:** a draft for the owner's approval, 2026-12-04. Nothing is applied: the contract summary, the code, the fixtures and the tests are unchanged.

**What to review:**

- [contract-0.2.diff](contract-0.2.diff): the contract text. It is a unified diff against the approved [contract summary](../../aidlc/spaces/default/intents/261130-time-grid-engine/inception/contract-design/contract-summary.md) (+312 −44 lines, 23 hunks), and `git apply --check` passes on the current tree.
- This file, which summarizes the diff and holds the fixture list, the D11 sizes and the remaining decisions.
- [substrate-review.md](substrate-review.md), which holds the reasoning behind each decision.

**Scope.** The operation envelope, `resolve` and `reexpress`, with the shared inverse fixtures. Nothing else from the review enters 0.2.

**When to apply it.** Apply it together with the implementation, in one squash merge, as the contract's breaking-change rule asks. Three tests read the contract summary, so applying the text alone turns them red (section 5).

**Seen and inferred.** Every value in the fixture list was computed with exact rational arithmetic (Python `Fraction`), not by hand, and each document was checked against the drafted schema with `jsonschema`. Those checks ran outside the repository. The memory figures in section 3 are inferred from measured ratios, not measured. No build or test was run.

## 1. The decisions as drafted

| Decision | What the text says | Where in the diff |
|---|---|---|
| D1 | `operation` is optional and defaults to `grid` in 0.2. Step 3b checks `wrong-type`, then `allowed-value` (`grid`, `resolve`, `reexpress`). In a 0.1 request the field is `unknown-field`, even as `"grid"`, so the 0.1 decoder is unchanged. | "Operations (from 0.2)"; check order 3b; `Operation` and `GridRequest.operation` in the YAML; versioning |
| D2 | An error found after step 3 identifies a supported version carries that version. An error found before that, at steps 1 and 2 or by step 3's own `required`, `wrong-type`, `version-format` and `unsupported-version`, carries `"0.1"` in this release. So does every error built outside a decoded request: an argument, a read or write failure, a panic, the WebAssembly start failure and the fallback text. This replaces "highest supported version", and recorded difference X3 becomes the rule. Only `version-99-0.json` changes. | The error-version paragraph; the `ContractError.version` comment; the version-case notes; versioning |
| D4 | Results stay exact. If a point's reduced output needs a component above 2^127 − 1, the request gets `unrepresentable-value`, with `field` naming the point. A wide intermediate alone never refuses a point whose reduced outputs fit. Approximate bounds are not in 0.2. | Magnitude; "Exact results"; step 7; "Where each limit is tested"; the examples |
| D5 | Answers are all or nothing. The error names the first failing item in the documented order. Each step runs over every point before the next step starts, because the decoder (steps 1 to 5) answers before `EngineApi` (steps 6 to 8). Within one step, the lowest index is reported. | The "Exactly one error" paragraph; steps 5 and 6 |
| D10 | Exact integer components must be canonical decimal text, otherwise the new rule `decimal-text` applies. Unreduced fractions are accepted (`2/14` reads as `1/7`), and outputs are always reduced. | Exactness; Exact fractions; Large integers; step 5; the vocabulary |
| D11 | The limits are `points-per-request` 10,000, `bar-number` 1,010,000 and `sample-rates-per-request` 8. | The limits table; a new sizes subsection (section 3 here) |
| D13 | `InverseCase` joins C4, and the coordinate-of-a-time rule joins C1. The resolve direction runs in 0.2. The files stay unchanged when locating ships in 0.3. | "The coordinate of a time"; the C4 YAML and bullets |

## 2. The diff by section

| Section of the contract summary | Change |
|---|---|
| Opening paragraph and Sources | One sentence on 0.2, and a source tag `SUB` for these decisions |
| Rules for every message | Request components must be canonical text; request fractions may be unreduced; a 0.2 request can reach the bound; supported versions 0.1 and 0.2 |
| The shared decoder | Step 3b. The decoder passes exact strings and the counts of `points` and `sampleRates` on unchanged |
| Specification (YAML) | `operation` on `GridRequest`. New definitions: `Operation`, `FractionInput`, `CoordinateInput`, `ResolveRequest`, `ReexpressRequest`, `ReexpressPoint`, `ResolveResult` and `ReexpressResult`. The `ContractError.version` comment changes. The request inputs are strict; the 0.1 result definitions are unchanged |
| New: "Operations (from 0.2)" | The envelope; results answering lists entry by entry; exact inputs; `resolve`; `reexpress`; the coordinate of a time; exact results; all or nothing |
| Examples | A `resolve` and a `reexpress` request with their results |
| Limits | Three new rows. `sample-rate` now also covers target rates, and `exact-integer-magnitude` request components. Bullets on result bounds and on why `bar-number` is 1,010,000 |
| Sizes | A new subsection, "Computed sizes of the largest 0.2 results" |
| Where each limit is tested | The bound is now reachable on the wire; the three new limits; the generated 10,001-point request |
| Check order | Step 3b; the order of the unknown-field check; the step 5 order with `item-form` and `decimal-text`; step 6 for points and sample rates; step 7; all or nothing |
| Error fields and error version | `field` on `unrepresentable-value`; the D2 rule |
| Vocabulary | `decimal-text` and `item-form`; wider meanings for `unknown-field`, `positive-whole-number`, `allowed-value`, `allowed-range` and `exact-value-bound`; the 0.2 field paths |
| One example for each case | Version notes per D2; the new `version-99-0` answer; nine 0.2 errors |
| Versioning | A 0.2 bullet. The two sentences a test checks are kept word for word |
| C2 and C3 | The input and the success document cover all three result kinds |
| C4 | `RecordedExample` covers the three operations; the new `InverseCase`; bullets for operation and inverse fixtures and the generated request |
| Open questions | The Rust names and message wording for 0.2, deferred to Functional Design, as for 0.1 |

**Left unchanged:**

- the unit tables and the U1/U2 validation table;
- the handoffs H1 to H7 and the ownership rules;
- the lookup key rule, because the lookup still reads grid fixtures only;
- recorded differences X1, X2 and X4 in the [wire reference](../wire-reference.md#where-this-build-differs-from-the-approved-contract-text).

The checks on the edited text:

- All 44 JSON blocks parse.
- The three parsers the tests use still find their tables, rows and needles.
- The drafted schema accepts every fixture below and every example in the text.
- The schema refuses 14 documents it must refuse, among them both forms, neither form, a remainder with a coordinate, `"01"`, `"-1"`, an extra coordinate or fraction field, an empty `sampleRates`, `startBar` in `resolve` and `"operation":"locate"`.

## 3. D11: limits and response sizes

Every response is counted as compact JSON with the trailing newline.

- **Bound:** every exact integer has 39 digits, every optional part is present, every resolved point lists 64 divisions, and the `resolve` result has 2,048 unavailable spans. No single request reaches this.
- **Typical:** computed exactly for 10,000 coordinates in bars 1 to 2,500 at 128 quarter-note BPM, 4/4, 44.1 kHz, with fractions in fifths and sevenths, divisions 5 and 7, and `nearest`. The `reexpress` case adds the rates 8, 11.025, 16, 22.05, 32, 44.1, 48 and 96 kHz.

| Case | Response | Against the grid's measured 59,819,084 bytes | Memory in the bridge (inferred) |
|---|---|---|---|
| `resolve`, 10,000 points, bound | 11,315,578 bytes | 0.19 | about 46 to 61 MiB |
| `reexpress`, 10,000 × 8, bound | 30,070,055 bytes | 0.50 | about 123 to 161 MiB |
| `resolve`, 10,000 points, typical | 2,958,479 bytes | 0.05 | |
| `reexpress`, 10,000 × 8, typical | 13,001,150 bytes | 0.22 | |

**The 10,000-by-eight request fits within the request cap.** The typical one is 835,838 bytes. A 10,000-point request fits under 1,048,576 bytes only when its points average at most 103 bytes. The shortest coordinate takes 65 bytes and the shortest frame position (`{"frame":"0"}`) 13. With every component at 39 digits, at most 7,036 `resolve` coordinates, 6,392 `reexpress` coordinates or 5,956 frame positions fit.

The memory column scales by the measured 4.3 to 5.6 times encoded size of the U2 cases c to f.

**Flags: I would revise none of the three limits.**

- Both bounds are below the measured grid results at the `positions` limit (54 to 60 MB, about 250 MiB in the bridge), which 0.1 already handles.
- `bar-number` cannot be lower, because a coordinate must be able to name the end of the largest grid range. A higher value has no use until locating exists.
- For long points the byte cap binds before `points-per-request`. I would keep the cap, because X1 applies it to every encoded request alike.
- Watch item, not a revision: a caller that sends 10,000 × 8 near the bound through the bridge needs roughly 123 to 161 MiB. The viewer makes no such call.

## 4. Fixture list

Messages are the proposed wording. As in 0.1, they are fixed when the files are recorded in Functional Design. Callers match on the code, the rule and the field.

### 4.1 Recorded results (`RecordedExample` shape, run through the library, the CLI and the bridge)

The timelines are those of the review's [5.0](substrate-review.md#timelines-used-by-the-fixtures), plus TX: 0.000001 quarter-note BPM, 4/4, 1,000,000 Hz. In TX a beat is 6 × 10^13 frames and a bar 2.4 × 10^14.

| ID | File | Input | Expected |
|---|---|---|---|
| EN1 | `envelope/grid-0-2-default-operation` | The one-bar {5, 6} request at 0.2, without `operation` | The result of `grid/one-bar-divisions-5-6.json` with `"version":"0.2"` |
| EN2 | `envelope/grid-0-2-explicit-operation` | The same with `"operation":"grid"` | The same as EN1 |
| RS1 | `resolve/resolve-one-seventh-matches-grid` | TA, `nearest`, [7]; (1, 1, 1/7) | 3,428 + 4/7; frames 3428 and 3429; nearest 3429; seconds 1/14; [7]. This is the grid's own position |
| RS2 | `resolve/resolve-128-bpm-between-frames` | TB, `nearest`, [5]; (1, 1, 1/5), (2, 1, 0), (1, 3, 2/3) | 4,134 + 3/8, nearest 4134, seconds 3/32, [5]; 82,687 + 1/2, nearest 82688, seconds 15/8, [5]; 55,125, seconds 5/4, [] |
| RS3 | `resolve/resolve-7-8-keeps-order-and-duplicates` | TC, [3]; (1, 3, 1/3), (1, 1, 1/2), (1, 3, 1/3) | 60,000 (seconds 5/4, [3]); 12,000 (seconds 1/4, []); 60,000 again |
| RS4 | `resolve/resolve-fractional-tempo-far-bar` | TD, `nearest`; (1, 2, 1/2), (1,010,000, 1, 0) | 32,408 + 136/1,333, nearest 32408, seconds 900/1,333; 87,285,735,033 + 1,011/1,333, nearest 87285735034, seconds 2,423,997,600/1,333 |
| RS5 | `resolve/resolve-wide-intermediate-fits` | TX; (1,000,000, 1, 1/q) with q = 10^19 + 51, a prime | Succeeds (D4), full text below |
| RS6 | `resolve/resolve-unreduced-input` | TA; fractions sent as 2/14 and 0/5 | Coordinates returned as 1/7 and 0/1; 3,428 + 4/7 (seconds 1/14); 24,000 (seconds 1/2) (D10) |
| RS7 | `resolve/resolve-unavailable-division` | TA, [6, 24001]; (1, 2, 0), (1, 1, 1/6) | 24,000, [6]; 4,000, [6]; four unavailable spans for 24,001, framesPerStep 24,000/24,001. 24,001 is never a member |
| RS8 | `resolve/resolve-no-points` | TA; `points: []` | `{"kind":"resolve-result","version":"0.2","points":[],"unavailableSpans":[]}` |
| RE1 | `reexpress/reexpress-one-seventh-at-three-rates` | TA; (1, 1, 1/7); 44,100, 48,000 and 96,000 | Seconds 1/14; 3,150; 3,428 + 4/7; 6,857 + 1/7 |
| RE2 | `reexpress/reexpress-sixteenth-at-128-bpm` | TB; (1, 1, 1/4); the same rates | Seconds 15/128; 5,167 + 31/32; 5,625; 11,250 |
| RE3 | `reexpress/reexpress-frame-input` | TA; frame 1; 44,100 and 96,000 | Seconds 1/48,000; 0 + 147/160 (frames 0 and 1); 2 |
| RE4 | `reexpress/reexpress-bar-line-at-its-own-rate` | TB; frame 82,687 + 1/2; 44,100, 48,000 and 96,000; `nearest` | Seconds 15/8. At 44,100 the input comes back exactly (nearest 82688); 90,000 at 48,000 and 180,000 at 96,000 |

RS5 in full. As one fraction, the time has a 40-digit numerator, beyond 2^127 − 1, yet every reduced output fits, so the request must succeed. The current engine builds the time as one bounded fraction ([`generator.rs:434`](../../crates/timetravel-engine/src/generator.rs#L434)), so this fixture fails until resolve computes each output without bounding the whole time.

```json
{"version":"0.2","operation":"resolve","tempo":{"value":"0.000001","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":1000000,"points":[{"bar":1000000,"span":1,"fraction":{"numerator":"1","denominator":"10000000000000000051"}}]}
```

```json
{"kind":"resolve-result","version":"0.2","points":[{"coordinate":{"bar":1000000,"span":1,"fraction":{"numerator":"1","denominator":"10000000000000000051"}},"time":{"frame":"239999760000000000000","remainder":{"numerator":"60000000000000","denominator":"10000000000000000051"}},"elapsedSeconds":{"numerator":"2399997600000000012239987820000000","denominator":"10000000000000000051"},"frames":["239999760000000000000","239999760000000000001"],"divisions":[]}],"unavailableSpans":[]}
```

### 4.2 Inverse fixtures (`InverseCase`, `fixtures/inverse/`)

IV1 `inverse-4-4-fractional-bar-boundary` (TB, 6 pairs), IV2 `inverse-7-8-uneven-whole-frames` (TC, 6 pairs) and IV3 `inverse-7-8-fractional-boundaries` (TE, 8 pairs). Their values are unchanged from the review's [shared inverse fixtures](substrate-review.md#shared-inverse-fixtures-part-of-the-02-contract).

- **In 0.2:** each coordinate is resolved through the three surfaces and must give the pair's `time` and `elapsedSeconds` exactly. The reference model that writes the files also derives each coordinate from its time, when the files are generated.
- **In 0.3:** locating reuses the same files, from the time and from the seconds.

### 4.3 Raw-input cases (`fixtures/raw/`): 19 new, 1 changed

| Case | Version | Code | Field | Rule or limit | Message |
|---|---|---|---|---|---|
| `operation-in-0-1-request` (D1) | 0.1 | `invalid-field` | `operation` | `unknown-field` | The request has a field this version does not define: operation. |
| `operation-not-in-0-2` (`"locate"`) | 0.2 | `invalid-field` | `operation` | `allowed-value` | Operation must be one of grid, resolve or reexpress. |
| `operation-wrong-type` (`1`) | 0.2 | `invalid-field` | `operation` | `wrong-type` | Operation must be text, not a number. |
| `grid-0-2-error-carries-0-2` (D2; `startBar` 0) | 0.2 | `invalid-field` | `startBar` | `positive-whole-number` | Start bar must be a whole number of 1 or more. |
| `duplicate-key-before-version` (D2) | 0.1 | `malformed-request` | | `duplicate-key` | The request repeats the key operation. |
| `resolve-fraction-not-below-one` (1/1) | 0.2 | `invalid-field` | `points[0].fraction` | `allowed-range` | Points[0] fraction must be at least 0 and less than 1. |
| `resolve-output-beyond-bound` (D4, D5) | 0.2 | `unrepresentable-value` | `points[1]` | `exact-value-bound`, `exact-integer-magnitude` | A required exact value is too large to represent. |
| `resolve-input-component-above-bound` (R1; denominator 2^127) | 0.2 | `unrepresentable-value` | `points[0].fraction.denominator` | `exact-value-bound`, `exact-integer-magnitude` | A required exact value is too large to represent. |
| `resolve-denominator-zero` | 0.2 | `invalid-field` | `points[0].fraction.denominator` | `positive-whole-number` | Points[0] fraction denominator must be a whole number of 1 or more. |
| `resolve-numerator-leading-zero` (D10; `"01"`) | 0.2 | `invalid-field` | `points[0].fraction.numerator` | `decimal-text` | Points[0] fraction numerator must be written as digits with no sign and no leading zeros, such as 3 or 0. |
| `resolve-span-out-of-range` (span 5) | 0.2 | `invalid-field` | `points[0].span` | `allowed-range` | Points[0] span must be from 1 to 4. |
| `resolve-bar-over-limit` (1,010,001) | 0.2 | `limit-exceeded` | `points[0].bar` | `bar-number` 1010000 | Points[0] bar is above the limit of 1010000. |
| `resolve-shape-before-value` (D5) | 0.2 | `invalid-field` | `points[2].fraction.numerator` | `decimal-text` | Points[2] fraction numerator must be written as digits … |
| `resolve-first-failing-point` (D5) | 0.2 | `invalid-field` | `points[1].span` | `allowed-range` | Points[1] span must be from 1 to 4. |
| `resolve-unknown-field-start-bar` | 0.2 | `invalid-field` | `startBar` | `unknown-field` | The request has a field the resolve operation does not define: startBar. |
| `reexpress-too-many-rates` (9) | 0.2 | `limit-exceeded` | `sampleRates` | `sample-rates-per-request` 8 | The request lists more than 8 sample rates. |
| `reexpress-no-rates` (R3) | 0.2 | `invalid-field` | `sampleRates` | `allowed-range` | Sample rates must list at least one rate. |
| `reexpress-rate-over-limit` (1,000,001) | 0.2 | `limit-exceeded` | `sampleRates[0]` | `sample-rate` 1000000 | Sample rates[0] is above the limit of 1000000. |
| `reexpress-both-forms` | 0.2 | `invalid-field` | `points[0]` | `item-form` | Points[0] must have exactly one of coordinate and frame. |
| `version-99-0` (changed, D2) | 0.1 | `unsupported-version` | | | Contract version 99.0 is not supported. Supported versions: 0.1, 0.2. |

The two D5 cases, both on TA:

- `resolve-shape-before-value` sends (1, 1, 0), then (1, 9, 0), which has a value fault, then a fraction written `"01"/"2"`, which has a shape fault. The later point's shape fault is reported.
- `resolve-first-failing-point` sends (1, 1, 0), then (1, 9, 0), then a fraction 1/0. Points 1 and 2 both have value faults, and the lower index is reported.

`resolve-output-beyond-bound` runs at TX. It sends (1, 1, 0) and then (1,000,000, 1, 1/(2^127 − 1)). The time of point 1 fits, including a remainder denominator of exactly 2^127 − 1, but its seconds need a 53-digit numerator. Nothing is returned for point 0.

```json
{"version":"0.2","operation":"resolve","tempo":{"value":"0.000001","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":1000000,"points":[{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}},{"bar":1000000,"span":1,"fraction":{"numerator":"1","denominator":"170141183460469231731687303715884105727"}}]}
```

```json
{"kind":"error","version":"0.2","code":"unrepresentable-value","field":"points[1]","rule":"exact-value-bound","limit":{"name":"exact-integer-magnitude","value":"170141183460469231731687303715884105727"},"message":"A required exact value is too large to represent."}
```

`version-99-0` changes only in `supportedVersions` (`["0.1"]` becomes `["0.1","0.2"]`) and in the message's last sentence. Its envelope `version` stays `"0.1"`.

### 4.4 Generated in the test, never stored

- **A 10,001-point `resolve` request:** `limit-exceeded`, field `points`, limit `points-per-request` 10000, "The request lists more than 10000 points." It is 660,241 bytes, over the 60,000-byte file limit, so it is added to the error matrix's generated cases beside the oversized input.
- **Every grid fixture, viewer fixture and matrix request under 0.2:** each is run with `operation` omitted and with it named, and gives its 0.1 outcome with only `version` changed. This pins D1's "a 0.2 grid request is a 0.1 request with the new version string".

### 4.5 Legacy fixtures

- Unchanged: the 16 grid fixtures (including the 4 in [`frozen-fixtures.sha256`](../../fixtures/compat/frozen-fixtures.sha256)), the 2 viewer fixtures, the compatibility variants and the 821 matrix requests.
- Unchanged: 28 of the 29 raw cases, including the five whose errors [`compat.rs`](../../crates/timetravel-engine/tests/compat.rs#L621) freezes.
- Changed: [`version-99-0.json`](../../fixtures/raw/version-99-0.json), as above.

**Storage.** There are 36 new files and 1 changed file, about 95 KB written with two-space indentation; each is at most 24 KB. Today 633,220 of the 2,000,000 test-data bytes are used.

The envelope fixtures live outside `fixtures/grid/`. EN1 and EN2 would share one lookup key, and the lookup refuses to build a set with two examples under one key.

### 4.6 Kept for the future window operation (not part of 0.2)

[WI3, WI5 and WI5c](substrate-review.md#56-window) stay acceptance cases for `window`, unchanged:

- **WI3:** assignment by time against assignment by nearest frame at the 128 BPM bar line.
- **WI5:** five positions inside a 20-frame window, where one bar holds 1,000,000 positions.
- **WI5c:** the control, in which the grid request for that bar is refused with `positions`.

## 5. Tests that read the contract (red until the implementation)

- [`error_matrix.rs`](../../crates/timetravel-contract/tests/error_matrix.rs#L35):
  - The documented side gains `decimal-text`, `item-form`, `points-per-request`, `bar-number` and `sample-rates-per-request`; the cases in 4.3 and 4.4 cover them.
  - `exact-value-bound` leaves `NOT_REACHABLE_BY_A_REQUEST`, because `resolve-output-beyond-bound` reaches it.
  - `exact-integer-magnitude` stays in the list, with a new reason: it is reported under `unrepresentable-value`, never `limit-exceeded`.
- [`vocabulary.rs:197`](../../crates/timetravel-contract/tests/vocabulary.rs#L197) expects the supported versions `["0.1", "0.2"]`, and [`vocabulary.rs:248`](../../crates/timetravel-contract/tests/vocabulary.rs#L248) needs constructors for `decimal-text` and `item-form`.
- [`api.rs:1846`](../../crates/timetravel-engine/tests/api.rs#L1846), in the engine tests, must observe the three new limits.
- Outside those three tests, the supported-version list asserted elsewhere and the wire reference (its example at line 100 and the X3 section) are updated with the implementation, as listed in the review's ["Compatibility with 0.1"](substrate-review.md#compatibility-with-01).

## 6. Remaining decisions

**R1. A request component above 2^127 − 1.** D4 covers outputs, and D10 accepts unreduced inputs, but neither says what happens to an input whose written components exceed the bound while its reduced form fits, such as 2/(2 × (2^127 − 1)).

- Option (a), drafted: refuse it as written, with `unrepresentable-value` at the component's path. The check is a text comparison, because canonical text has no leading zeros, so 40 digits or more is always beyond the bound. Every accepted input then fits the engine's exact type before reduction, and no request can make the engine parse or reduce numbers of unbounded length. A caller that sends reduced fractions is never affected.
- Option (b): reduce first, then apply the bound. Each component could then be as long as the 1 MiB cap allows, so parsing and reduction would cost time that grows faster than the input's length, and bounding that cost would need a new digit limit.
- Recommendation: (a).

**R2. Where the 0.2 text lives.**

- Drafted: amend the contract summary in place. Three tests parse it, and the 0.1 text stays readable through the "from 0.2" markers.
- Alternative: a separate 0.2 document. The tests would then have to read two files, and the shared tables (rules, limits) would exist twice.
- Recommendation: in place.

**R3. An empty `sampleRates`.**

- Drafted: refuse it with `allowed-range`, because re-expressing at no rate is almost certainly a mistake.
- Alternative: accept it and return only the seconds.
- Recommendation: refuse. Accepting it later is an additive change, but refusing it later would break callers.

**Drafting choices made within the approved decisions; overrule any you disagree with:**

- `divisions` is always present on a resolved point, `[]` when there are none, so a resolved point has exactly a grid position's shape. The review said "only when the request has divisions".
- `sampleRates` are answered in request order with repeats kept, like `points`.
- For `resolve` and `reexpress`, the unknown-field message names the operation. A 0.1 request and a 0.2 grid request keep the 0.1 wording.
- The model that writes the inverse files checks both directions when it generates them. The engine runs only resolve in 0.2.
- X1, X2 and X4 stay recorded differences. Only X3 is replaced, by the D2 rule.

**Not needed for 0.2:**

- D3, D6 to D9 and D12 of the review;
- the error version once 0.1 is no longer supported (the text says that release must restate it);
- approximate bounds (deferred by D4).
