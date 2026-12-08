# Contract summary: exact rational tempo (Unit U1, with the U0 baseline)

Design-only. This is the contract of the first Tier 2 increment the owner selected at Gate 4: **U0** (freeze the 0.4 baseline) followed by **U1** (exact rational tempo). It proposes a grammar, limits, error paths, version gating and recorded-lookup behaviour for approval. Nothing here changes production code, tests or fixtures.

Sources: `inception/units-generation/unit-of-work.md` (U0, U1), `unit-of-work-dependency.md`, `tier2-roadmap-and-first-increment.md`, `inception/domain-design/components.md` and `decisions.md` (ADR-001, ADR-005, ADR-006, ADR-007), `inception/requirements-analysis/requirements.md` (FR2.1 to FR2.5, FR6.1 to FR6.6, NFR2 to NFR4), and the code at `448c679`. A reference to code is `path:line` at that commit.

**Left open by this contract, on purpose:** pre-roll and negative positions, the rounding of negative values, tempo and meter maps, the exact crate, and viewer adoption. Nothing below constrains them except where a later section says so explicitly.

## Contracts table

| # | Provider Unit | Consumer | Mechanism | Owner |
|---|---|---|---|---|
| C1 | U1 | every caller of the wire contract: the library, the CLI, the WebAssembly bridge, external callers | shared schema (the request text, the tempo grammar and its limits) | `ContractVocabulary` and `ContractDecoder` (decode), `TempoValue` (parse) |
| C2 | U1 | Rust callers of the typed API (`TypedGridRequest` and the other typed requests) | typed Rust API, no change to any struct | `EngineApi` |
| C3 | U1 | every caller (error vocabulary) | shared schema (new rules, limits, messages) | `ContractVocabulary` |
| C4 | U0 and U1 | the version dispatcher, the frozen records, replays | version list and dispatch | `ContractVocabulary`, `CompatibilityRecords` |
| C5 | U1 | the viewer's recorded mode | the lookup key | `RecordedLookup` |
| C6 | U0 | U1 (and every later code unit) | frozen record and its capture and replay tests | `CompatibilityRecords` |

## 1. The decision in one place

| Decision | Proposal | Reversibility |
|---|---|---|
| Spelling | `p/q` **inside `tempo.value`**, next to the existing decimal text. No new field, no change to `Tempo` or `TypedTempo` | high: a ratio object could still be added later as an additive field |
| Version | the next minor, `0.5`; a text with a slash is a ratio only in a request that names `0.5` | high |
| Grammar | exactly one slash between two digit strings, nothing else; unreduced input accepted; leading zeros accepted and counted as written, as for the decimal tempo | medium |
| Written limits | numerator at most 12 digits, denominator at most 7 digits, counted as written | low to raise later, **hard to lower**: a lowered limit would refuse requests already accepted |
| Texts without a slash | judged by the unchanged decimal code in every version, with the unchanged errors | n/a (no change) |
| Recorded lookup | key unchanged; the tempo text as written; no normalising | n/a (no change) |

## 2. Comparison: `p/q` inside `tempo.value` against the ratio-object alternatives

The owner's lean is `p/q`. Compared against the two credible ratio-object shapes, from the code at `448c679`.

| | **A. `p/q` in `tempo.value`** | **B. `tempo.ratio` object** (`{"numerator": "400", "denominator": "3"}`, exactly one of `value` and `ratio`) | **C. a sibling request field** (`tempoRatio`) |
|---|---|---|---|
| Example | `"tempo": {"value": "400/3", "note": "quarter"}` | `"tempo": {"ratio": {"numerator": "400", "denominator": "3"}, "note": "quarter"}` | `"tempoRatio": {...}` next to `tempo` |
| `Tempo` (`request.rs:15`) | **unchanged** | gains a field, so every `Tempo { value, note, dotted }` literal stops compiling: `viewer-core/src/settings.rs:317`, `timetravel-contract/src/fixtures.rs:616` and `decode.rs:766`, `engine/src/api.rs:232` | `GridRequest` and every request type gain a field; `Tempo` itself unchanged |
| `TypedTempo` (`api.rs:113`), the public typed API | **unchanged** (`value: String`); only its doc comment changes | gains a field: a **public typed-API break** for every Rust caller that builds a literal (about twenty files in this repository, among them tests, the CLI test support, the measure crate and `examples/rust-quickstart`; neither struct is `#[non_exhaustive]`) | every typed request struct gains a field: the same break, ten times |
| Decoder | **no change** beyond the version list: the decoder never reads the tempo grammar (it carries `tempo.value` as the text as written) | a version-aware field list for `tempo` (today `check_unknown_fields` keys on the operation and on whether the version is 0.1, not on each version), an exactly-one-of rule, a new shape check | a version-aware field list in ten operations, plus an exclusivity rule between `tempo` and `tempoRatio` |
| Recorded-lookup key (`crates/timetravel-contract/src/recorded.rs:88`) | **unchanged** (the text as written is already part of it) | the key gains the ratio | the key gains the ratio |
| Request encoder | unchanged | encodes the new member | encodes the new field |
| Ownership of the grammar | `TempoValue` (`parse_tempo`) alone | the decoder (shape) and `TempoValue` (value) | the decoder and `TempoValue` |
| Reuse of existing rules | its own small grammar (`digits "/" digits`) | reuses `FractionInput`, canonical decimal text (`decimal-text`) and the 2^127 − 1 per-component check | same as B |
| Static discoverability for Rust callers | **none**: the type is still a `String`; the ratio form is a runtime grammar, documented on `TypedTempo.value` | a field the type system shows | a field the type system shows |
| Maps later (item 3) | if a segment carries a `Tempo` (the segment shape is still open), it accepts `p/q` with no further change | each segment would carry the new member | the segment shape would have two tempo fields |
| Cost if the grammar is judged wrong | amend one parse function and its errors under a new version | change a struct, a decoder list and the key | the widest |

**Honest costs of A.** One string field now carries two grammars, so error wording has to describe two forms. The typed API gives a Rust caller no compile-time hint that a ratio exists (a helper such as a typed constructor can be added later without breaking anything). Gating a *value grammar* by version has little precedent in this contract: versions so far gate fields and operations. It does have some: the signed numerator of a duration from 0.3, and the signed cycle index from 0.4, are value grammars that begin in a given version.

**Why A still wins on the evidence.** It is the only option that changes **no struct, no decoder list and no key**, so the compile and compatibility blast radius is one parse function and its errors. The decoder does not read the tempo at all, which is why version gating can sit in one place (§5).

**Recommendation: A.** B is the fallback if the owner later wants the type system to show the ratio; it can be added as an additive field under a later version without removing A.

## 3. The grammar

A tempo text in a request that names `0.5`:

1. If it contains no `/`, it is read by the **unchanged decimal grammar**: digits with an optional decimal point and digits, at most 6 digits before the point and 6 after, counted as written, leading and trailing zeros accepted, zero refused. Every rule, limit and message is the 0.4 one.
2. If it contains a `/`, it is read as a **ratio**:

```
ratio   = numerator "/" denominator
numerator   = digit { digit }
denominator = digit { digit }
digit   = "0" .. "9"
```

   Exactly one slash; both parts non-empty; ASCII digits only. No sign, no space anywhere (before, inside or after), no decimal point, no exponent.

The tempo means *numerator ÷ denominator counted notes a minute*, read exactly with the same counted note and `dotted` flag as today. `400/3` with `"note": "quarter"` is exactly 400/3 quarter notes a minute: a quarter note lasts 60 × 3 / 400 = 0.45 s, which is **exactly 21,600 frames at 48 kHz**, and a 4/4 bar is exactly 86,400 frames.

| Corner | Reading in 0.5 |
|---|---|
| Unreduced, `800/6` | accepted, read as 400/3 (D10: accept unreduced input). Not echoed: results never carry the tempo |
| `120/1` and `120` | the same tempo, two spellings; identical answers |
| Leading zeros, `0400/3`, `00000400/0003` | accepted, **counted as written** against the digit limits, exactly as `0120` is accepted and `0000000120` is refused for the decimal tempo. A non-canonical spelling is **not** refused; see the sub-decision in §10 |
| `400/3` read at `0.4` or lower | the decimal grammar refuses it: `invalid-field`, rule `tempo-text`, the old message, the request's version |

## 4. Written component limits and the error paths

All limits here are **written** (judged on the text as supplied, before any value is read), in the kind scheme of ADR-005: written, reduced-output and computed. The contract summary's limits table gains a `kind` column (a carry-forward from the Gate 3 review).

| Limit | Value | Kind | Judged on | Error |
|---|---|---|---|---|
| `tempo-whole-digits` | 6 | written | digits before the decimal point, as written | existing, unchanged |
| `tempo-decimal-digits` | 6 | written | digits after the decimal point, as written | existing, unchanged |
| `tempo-numerator-digits` (**new**) | **12** | written | digits before the slash, leading zeros included | `limit-exceeded` at `tempo.value` |
| `tempo-denominator-digits` (**new**) | **7** | written | digits after the slash, leading zeros included | `limit-exceeded` at `tempo.value` |

Why 12 and 7. They are the smallest digit limits that make **every tempo the decimal grammar accepts expressible as a ratio**: the largest decimal tempo is `999999.999999` = 999999999999/1000000 (12-digit numerator, a 7-digit denominator `1000000`), and the smallest is `0.000001` = 1/1000000. A ratio can therefore reproduce any decimal tempo exactly, which gives the equivalence check in §7. The limits cannot be lowered later without refusing requests already accepted, so they start at the smallest set that does the job. The symmetric alternative, 12 digits each, is shown in §6 with its measured headroom.

The check order for a tempo is the contract's fixed order, **first among the timeline fields** (BR1.1: the tempo text, then the counted note, the meter, the beat grouping, the sample rate), and the first problem ends the request. For a ratio, within `tempo.value`:

| Step | Check | Error (code, field, rule or limit) | Message (proposed, 0.5 only) |
|---|---|---|---|
| 1 | shape: exactly `digits "/" digits` | `invalid-field`, `tempo.value`, rule `tempo-ratio-text` (**new**) | `A ratio tempo must be written as two whole numbers separated by one slash, such as 400/3: digits only, with no sign, space or decimal point.` |
| 2 | numerator digits at most 12 | `limit-exceeded`, `tempo.value`, limit `tempo-numerator-digits` = `12` | `Tempo ratio has more than 12 digits before the slash.` |
| 3 | denominator digits at most 7 | `limit-exceeded`, `tempo.value`, limit `tempo-denominator-digits` = `7` | `Tempo ratio has more than 7 digits after the slash.` |
| 4 | denominator is zero | `invalid-field`, `tempo.value`, rule `tempo-ratio-denominator` (**new**) | `Tempo ratio denominator must be greater than zero.` |
| 5 | numerator is zero | `invalid-field`, `tempo.value`, rule `greater-than-zero` (existing) | `Tempo must be greater than zero.` (existing) |

As for the decimal tempo, the limit checks come before the value checks: `0/0` is refused at step 4, and a 13-digit numerator over zero is refused at step 2. The value checks run on the digits read exactly; nothing is converted to a floating-point number.

| Input | Version | Result |
|---|---|---|
| `"400/3"` | 0.5 | accepted; exactly 400/3 |
| `"800/6"`, `"120/1"`, `"0400/3"` | 0.5 | accepted |
| `"400/3"` | 0.1, 0.2, 0.3, 0.4 | `invalid-field`, `tempo.value`, `tempo-text`, **the old message**, the request's version |
| `"400/0"`, `"0/0"` | 0.5 | `tempo-ratio-denominator` |
| `"0/3"` | 0.5 | `greater-than-zero` |
| `"-400/3"`, `"+400/3"`, `"400/-3"`, `"1.5/3"`, `"400/3/2"`, `"/3"`, `"400/"`, `"4 00/3"`, `" 400/3"`, `"400/3 "`, `"1e3/3"` | 0.5 | `tempo-ratio-text` |
| 13 digits before the slash, `"1234567890123/7"` | 0.5 | `tempo-numerator-digits` |
| 8 digits after the slash, `"400/12345678"` | 0.5 | `tempo-denominator-digits` |
| `"120"`, `"133.3"`, `"0120"`, `"0.0000000"` | 0.5 | exactly as 0.4 (including `0.0000000` → `tempo-decimal-digits`) |
| `"abc"`, `"120."`, `".5"` | 0.5 | exactly as 0.4: `tempo-text`, **the old message** (these texts have no slash) |

Because a text without a slash never reaches the ratio code, **no existing rule, limit or message changes** in 0.5, and the new rules can only be raised by a text that contains a slash.

## 5. Version gating

Gating sits in **one function**, for decoded and typed requests alike.

```
decoded:   bytes ──decode_request──► request type { version, tempo { value: String }, … }
typed:     TypedGridRequest { version: String, tempo: TypedTempo { value: String }, … }
                 └──to_request (typed_version: malformed → version-format, unsupported → unsupported-version)──┐
                                                                                                              ▼
                              answer / answer_any / answer_*_typed ──► validate_timeline(tempo, meter, …, version)
                                                                                   │
                                          version.tempo_forms() == DecimalOnly ─────┴──► the unchanged decimal grammar
                                          version.tempo_forms() == DecimalOrRatio ───────► slash? ratio grammar : decimal grammar
```

- **The decoder reads no tempo grammar.** It keeps `tempo.value` as the text as written, so it needs no change except that `0.5` is a supported version.
- **Both call paths converge on `validate_timeline`** (`api.rs:669`), which every one of the ten operations calls (`api.rs:733`, `:1261`, `:1289`, `:1856`, `:1887`, `:2973`, `:3014`, `:3046`, `:3079`, `:3133`). Today it receives no version. The proposal adds the request's `ContractVersion` as an input, supplied from `request.version`, which every request already holds. The version is identified by then, so the gate is never reached before a supported version is known (the D2 rule: once a supported version is identified, errors carry it; errors before identification carry `0.1`).
- **The gate is a small method on `ContractVersion`** (`tempo_forms`, answering decimal-only for 0.1 to 0.4 and decimal-or-ratio for 0.5), next to `operations()` (`version.rs:96`), which already gates the operation sets by version. `parse_tempo` (`timeline.rs:272`) keeps its decimal path byte for byte and gains a ratio branch reached only when the method allows it and the text contains a slash.
- **The typed API is gated by the same field.** A typed request carries its version as text (`TypedGridRequest.version`, `api.rs:162`). A typed caller who names `"0.4"` and writes `"400/3"` gets `tempo-text`; one who names `"0.5"` gets the ratio. `TypedTempo.value` is a `String` already, so **no existing public struct, field or function signature changes**; only the doc comment on `TypedTempo.value` (`api.rs:113`) is amended to describe both forms. The additions are additive or internal: public `ContractVersion::tempo_forms` and its small enum, and the public constant `SUPPORTED_VERSIONS` changing from an array of four to five. `parse_tempo` and `Limits` (both `pub` in the engine's internal `timeline.rs`) gain a version or two limit fields, which also changes their existing direct callers, among them `crates/timetravel-engine/tests/timeline.rs`.
- **Surfaces agree by construction**, because the CLI, the bridge and the library all end in the same function; the Rust, real-CLI and compiled-WebAssembly agreement check proves it for the new cases.

## 6. The exact-output bounds, re-derived for the proposed limits

**Distinguish the two kinds of bound** (verified against the contract and the code at Gate 1).

| Kind | Existing bound | Where judged | Effect of this contract |
|---|---|---|---|
| Written | request 1,048,576 bytes; JSON nesting 64; tempo 6 + 6 digits as written; lists 10,000, 8, 16; sample rate, division, start bar at most 1,000,000; bar count at most 10,000; a coordinate's `bar` at most 1,010,000; each exact integer component at most 2^127 − 1 as supplied | on the text or number as supplied | **adds** `tempo-numerator-digits` (12) and `tempo-denominator-digits` (7) |
| Reduced-output | every required exact result at most 2^127 − 1 after reduction; a wide intermediate never refuses | on the reduced result | **unchanged rule**; this section re-derives whether a legal ratio tempo can reach it |
| Computed | 200,000 positions (decided before any is built), 2,048 unavailable-span entries, a derived bar at most 1,010,000 | on a value the engine derives | **unchanged** |

**The guarantee to re-derive.** For a grid request the 2^127 − 1 bound is a defensive guard that no legal wire request reaches; the contract states the largest frame address is about 6.2 × 10^22, reached at tempo 0.000001, a counted thirty-second note, meter 32/1, start bar 1,000,000 plus 10,000 bars and a sample rate of 1,000,000. The slowest legal tempo is what makes frame addresses large, and the ratio form changes how slow a legal tempo can be: it is `1/q`, where `q` is at most 10^D − 1 for D denominator digits.

**Derivation.** A counted note lasts `60·q/p` seconds. The longest bar is meter 32/1 with a counted thirty-second note: 32 × 32 counted notes, `61,440 · q · sampleRate / p` frames. Times 1,010,000 bars and a 1,000,000 Hz sample rate, with `p` at least 1, the largest frame address is about `6.2054 × 10^16 · q`. It grows **linearly in the denominator**. It stays below 2^127 − 1 (1.7014 × 10^38) while `q` is below about 2.74 × 10^21, so for the frame address alone the guarantee would hold up to 21 denominator digits.

**Measured, not just derived.** An exact-fraction search (`ratio_bounds.py`, kept in the session files, outside the repository) evaluated the **largest reduced component of every grid output** (bar and span boundary frames and remainders, a position's frame and remainder, `elapsedSeconds`, `framesPerStep` of an unavailable span, the coordinate fraction) over corner requests: extreme tempos (`p = 1` and `q` large, `p` large and `q = 1`, both large and coprime), every counted note undotted and dotted, seven meters, three groupings each, divisions 1,000,000, 999,983 and 524,288, four sample rates, and bars 1 and 1,010,000.

| Written limits (digits of p, digits of q) | Largest reduced component | Against 2^127 − 1 | Headroom | Where |
|---|---|---|---|---|
| 12, 6 (the decimal baseline's extreme; reproduces the contract's 6.2 × 10^22) | 6.2053 × 10^22 | under | × 2.74 × 10^15 | last bar's end frame |
| **12, 7 (proposed)** | **6.2054 × 10^23** (measured directly, and re-run by the reviewer) | **under** | **× 2.74 × 10^14** | last bar's end frame |
| 12, 12 (the symmetric alternative) | 6.2054 × 10^28 | under | × 2.74 × 10^9 | last bar's end frame |
| 15, 15 | 6.2054 × 10^31 | under | × 2.74 × 10^6 | last bar's end frame |
| 18, 18 | 6.2054 × 10^34 | under | × 2.74 × 10^3 | last bar's end frame |

In every row the largest component is the **frame address at the end of the last bar**; all denominators and the other numerators are smaller (for example a position's remainder denominator is at most `p × 9.6 × 10^7`, about 10^20 at 12 numerator digits). The search covered corners and the linear dependence, not every value, so it is evidence and not a proof; the independent reference model confirms the same figures for the real fixtures. The larger limits in the table are shown only to measure the margin: **12 and 7 leave about 14 orders of magnitude**, and even the symmetric 12 and 12 leaves about 9.

The corollary for the two kinds of bound: the digit limits are **written** bounds, and the evidence above (a corner search plus a derivation that is linear in the denominator) says the **reduced-output** guarantee for grid requests holds with a wide margin, so **no new reduced-output refusal is expected for a grid request**. This is evidence, not a proof; the independent reference model and the bound fixtures of §8 are what confirm it. For `resolve`, `reexpress`, `locate`, `offset`, `window`, `count`, `phase`, `unphase` and `coincidence`, whose requests carry their own exact components that can already reach 2^127 − 1 as supplied, the rule is unchanged: a required reduced output above the bound is `unrepresentable-value` at its own path, and a wide intermediate alone never refuses (`exact.rs` falls back to wide arithmetic when a step overflows). The ratio tempo only changes which requests reach it, and each gets the deterministic existing answer; fixtures for a ratio tempo on one such operation are in §8.

**The tempo range the limits allow.** With a 12-digit numerator and a 7-digit denominator the legal ratio range is from **1/9,999,999** (about 1.0000001 × 10^-7) to **999,999,999,999** counted notes a minute. That is about ten times slower at the slow end and about 10^6 times faster at the fast end than the decimal range (0.000001 to 999999.999999). Every decimal tempo is still expressible (the decimal extremes are 1/1000000 and 999999999999/1000000), but the ratio form legalises tempos the decimal form cannot spell. The slow end is covered by the measured row above. At the fast end a counted note is far shorter than a frame; the existing rule applies: a division whose step is under one frame in a span is unavailable and reported, within the existing 2,048-entry bound, so no new computed limit is needed. If the owner prefers the ratio range to equal the decimal range, the only way is a value check on the reduced tempo (a computed bound), which this contract does not propose because it adds a refusal that digit limits do not need.

## 7. The recorded-lookup behaviour (C5)

The lookup key (`crates/timetravel-contract/src/recorded.rs:88`, built by `LookupKey::of` at `:124`; the viewer crate has a separate `recorded.rs`) is: the version, the **tempo text as written**, the note, the dotted flag, the meter, the beat grouping, the sample rate, the start bar, the bar count, the divisions sorted and deduplicated, and `frameRounding`; no key for more than 64 division entries.

- **Unchanged and unaffected.** The key is already the text as written, so a ratio text needs no change to the key, the example format, the set builder or any viewer code.
- **No normalising.** `400/3`, `800/6` and `0400/3` are three different keys, exactly as `120`, `120.0` and `0120` already are. Normalising by value would change the key for existing requests, which the domain design forbids ("the key must not change for existing requests"), and would require the lookup to parse the tempo, which it does not do today.
- **The viewer cannot reach a ratio.** It builds requests that name `0.1` (`ContractVersion::current()`, `crates/timetravel-viewer-core/src/settings.rs:316`) and does not validate the tempo text (the engine does), so `400/3` from the viewer is `tempo-text` at 0.1, and in recorded mode a missing match keeps the current grid and reports the mismatch, as it does now. A recorded example may still carry a `0.5` request with a ratio text; it is keyed and found by exact text.
- **A second spelling of one tempo is a different key.** That is a recorded fact (ADR-007), not a regression.

## 8. Proposed checks and fixtures for U1 (named here, sized at Gate 6)

Correctness gates only; performance stays a separate measurement. Every check below runs on the Rust library, the real CLI and the compiled WebAssembly bridge.

| Check | What it proves |
|---|---|
| Decimal-equivalence property | for every tempo text the decimal grammar accepts, its exact ratio (numerator the digits read as an integer, denominator a power of ten) at `0.5` gives **byte-identical results** to the decimal text at `0.5`, over the generated set of the existing reference model |
| Ratio success set | `400/3` quarter at 4/4, 48 kHz for `grid`, `resolve`, `reexpress`, `locate`, `offset`, `window`, `count`, `phase`, `unphase` and `coincidence`; the dotted and every counted note; `800/6` and `120/1` equal `400/3` and `120`; the decimal extremes as ratios (`1/1000000` and `999999999999/1000000`) and the **ratio extremes** `1/9999999` and `999999999999/1` |
| Contrast with the nearest decimal | `133.333333` against `400/3` (§9) |
| Ratio error set | every row of the §4 table, at 0.5, plus `400/3` at 0.1 to 0.4 returning the **old** `tempo-text` answer |
| Decimal errors in 0.5 | the decimal error rows of §4 at 0.5 are byte-identical to the 0.4 ones except the version field |
| Error order | a request that has both a bad ratio and a bad note or meter reports the tempo first |
| Bound fixtures | the largest legal ratio extremes (`1/9999999` and `999999999999/1`) for a grid and for one non-grid operation: the answer is exact, or `unrepresentable-value` where the reduced output exceeds the bound, never a rounded value |
| Typed API | the same cases through the typed entry points; a typed `"0.4"` with `400/3` returns `tempo-text`; a typed `"0.5"` returns the ratio result |
| Replays | **every frozen 0.1 to 0.4 request replayed at 0.5** (the version field rewritten) returns the 0.4 result; every frozen 0.1 to 0.4 answer replayed at its own version is byte-identical, except the `unsupported-version` lines listed in §10 |
| Independent model | the reference model (`reference_model.rs` and `crates/timetravel-cli/tests/support/model_0_4.rs`) gains the ratio grammar, independently of the engine's parser |
| Lookup | a ratio text is keyed and found by exact text; `400/3`, `800/6` and `0400/3` are distinct keys; the viewer's recorded fixtures are untouched |

## 9. Worked example, exact values

Request at 0.5: 400/3 quarter notes a minute, 4/4, 48 kHz, two bars, division 7.

```json
{"version":"0.5","tempo":{"value":"400/3","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":2,"divisions":[7]}
```

| Quantity | Exact value (ratio) | Nearest decimal, `133.333333` |
|---|---|---|
| A quarter note | **21,600** frames, 0.45 s | 21,600.000054 frames (exactly 2,880,000,000,000/133,333,333) |
| A 4/4 bar | **86,400** frames | 86,400 and 28,800/133,333,333 frames |
| Bar 2 starts at | frame **86,400**, remainder 0 | frame 86,400, remainder 28,800/133,333,333 |
| One seventh of the first quarter note (division 7) | 21,600/7 frames: frame **3,085**, remainder **5/7**; `elapsedSeconds` 9/140 | a slightly different remainder |
| First bar whose start frame differs from the exact one | n/a | bar 4,631 starts at frame 400,032,001; the exact one is 400,032,000 |
| Drift by bar 1,010,000 in 4/4 | 0 | about 218 frames |

The same request naming `0.4` returns `{"kind":"error","version":"0.4","code":"invalid-field","field":"tempo.value","rule":"tempo-text","message":"Tempo must be written as digits with an optional decimal point and digits, such as 120 or 133.3."}`.

## 10. Version list, message updates and the changed fixtures

**Version updates** (the supported-version list and everything derived from it). Proposed: version `0.5`; `SUPPORTED_VERSIONS` and `LATEST_VERSION` gain it (`version.rs:14`, `:54`); `ContractVersion::operations()` maps `0.5` to all ten operations (`version.rs:107`); **`CURRENT_VERSION` stays `0.1`**, the version of every error with no identified version (D2).

| Update | Where |
|---|---|
| The supported-version list and `LATEST_VERSION` | `crates/timetravel-contract/src/version.rs` (and its doctest), `lib.rs` docs; the array `SUPPORTED_VERSIONS: [&str; 4]` becomes length 5 |
| The `unsupported-version` message, which lists the supported versions (`messages.rs:507`) | derived from the constant; its text gains `, 0.5` |
| **`0.5` stops being an unsupported version.** About 25 test sites in about 15 files use `"0.5"` as the example of a well-formed unsupported version (`version.rs`'s doctest, `compat_0_2.rs`, `compat_0_3.rs`, `compat_0_4.rs`, `api.rs`, `decoder.rs` and other contract and engine tests, the CLI `agreement.rs`, the measure variants, `check.sh`'s fixtures and the browser checks; the count is the reviewer's and U1's first task is to enumerate it mechanically). The replacement example is **`0.6`**, the next well-formed unsupported version; `0.9` and `99.0` in the raw fixtures are unaffected | those files |
| `fixtures/derivation/MANIFEST.sha256`, which hashes the derivation files that change | `fixtures/derivation/` |
| The operation set of 0.5 | `ContractVersion::operations()` |
| The new rules and limits | `ContractError` constructors in `messages.rs`; `Rule`, `LimitName` and `TimelineError` in `timeline.rs`; limit constants in `limits.rs` |
| The version method | `ContractVersion::tempo_forms` |
| Tests that assert the list | about two dozen files: `compat_0_2.rs`, `compat_0_3.rs`, `compat_0_4.rs`, `api.rs`, `fixtures.rs`, the CLI `agreement.rs` and `matrix.rs`, five contract test files |
| Documents and schemas | `README.md`, `docs/api.md`, `docs/wire-reference.md` (Tempo text, the limits table, the error table), a new `docs/schema/request-0.5.schema.json` and `outcome-0.5.schema.json`, `fixtures/derivation/` (`MESSAGES.md`, `README.md`, `generate_fixtures.py`) |
| The viewer | none (it names `0.1`) |

**Fixtures that change, and the rule for them.** Following the earlier precedent (the 0.4 release's change to `version-99-0`, with the other legacy fixtures preserved), the **only** expected answers that change are the ones that list the supported versions, because the list gains `0.5`:

- the live raw fixtures `fixtures/raw/version-99-0.json` and `fixtures/raw/unsupported-version-0-9.json`;
- the matching lines in the frozen records: `raw/version-99-0` in the 0.1 record (`outcomes-0-1.tsv:855`) and the 0.2 record (`outcomes-0-2.tsv:43`), and `raw/unsupported-version-0-9`, `raw/version-99-0` and `0-2/raw/version-99-0` in the 0.3 record (`outcomes-0-3.tsv:51`, `:52`, `:532`), plus the same lines in the new 0.4 record U0 will capture. These are **checked apart** (the documented exception): the frozen line keeps its old text, and the replay is compared with the supported list rewritten to the new set.

Every other frozen line, and every other fixture, is **preserved byte for byte**. The rule: **a frozen answer changes only if it lists the supported versions; its other bytes are unchanged.**

**Sub-decision on leading zeros (§3).** Recommended: accept and count them (consistent with the decimal tempo, and with the carry-forward note to define how tempo input treats whitespace and leading zeros). Alternative: require canonical components (no leading zeros) as the wire does for exact integers elsewhere since 0.2, with `tempo-ratio-text` for a non-canonical spelling. It affects `0400/3` and nothing else.

## 11. U0: the frozen 0.4 baseline (C6)

- **What.** Capture the answers of the shipped 0.4 contract, for every operation and every error path, as a frozen record with a capture test and a replay test, in the form of the 0.1 to 0.3 records.
- **From the unchanged `448c679` source tree before edits**; the pinned commit stays available if a clean checkout is needed. The capture test is itself a new file under `crates/timetravel-engine/tests/`; the guard (`git diff --quiet HEAD -- crates` at `compat_0_4.rs:641`, plus the four recorded `src` tree hashes) tolerates it because it lies outside the four `src` trees and is untracked or already committed; it is not edited afterwards.
- **First in the plan** even though U1 changes only the wire (FR6.1), and it is the freeze U1's replays are compared with.
- **Cost.** The 0.4 record's size, the new 0.5 fixtures, and the options for fitting both into the 2,000,000-byte test-data cap (374,371 bytes of headroom today) are shown at **Gate 6**.

## 12. Contract ownership rules

- `ContractVocabulary` owns the version list, the limits and every error and its wording; `ContractDecoder` owns decoding and stays tempo-grammar-agnostic; `TempoValue` owns the tempo grammar and its corner cases; `EngineApi` owns the validation order and passes the version to it; `CompatibilityRecords` owns the frozen records.
- **Breaking changes** are agreed in a new minor version; until 1.0 a minor version may break, but this one does not: it adds a spelling and changes no existing answer except the listed `unsupported-version` text.
- **Additive changes stay safe**: consumers ignore unknown fields; this change adds no field at all.
- **Errors carry the request's version** once a supported version is identified (D2); before that they carry `0.1`.

## 13. Domain-design addenda carried to this gate

These close the minor Gate 3 review notes, recorded here so the approved ADRs are not edited.

- **ADR-001 (tempo spelling gets its own block): security.** The ratio parser reads untrusted text; its digit limits are judged on the text before any value is read or any big arithmetic runs, so a hostile spelling cannot reach arithmetic.
- **ADR-003 (maps behind a lookup): security.** A change list is an untrusted list; its length is a written bound counted as supplied (FR4.6) when maps are designed.
- **ADR-004 (exact crate): security.** Any extracted crate keeps `#![forbid(unsafe_code)]`, the open-source-only dependency rule, and the big-integer crate confined to one file.
- **ADR-005 (written versus reduced-output bounds): second alternative.** A single boolean "written or derived" instead of three kinds: rejected, because the 200,000-position and 2,048-entry limits are derived values that are neither written nor reduced-output.
- **ADR-007 (viewer out of scope): second alternative.** Adopt the ratio in the viewer's settings now: rejected, because the viewer names `0.1` and does not parse the tempo, so adoption would be a new feature with its own browser evidence.
- **Map segment start** (for item 3, still open): word it neutrally, as a start position and not `startBar`, and exclude the sample rate from what a segment varies.
- **Domain-design traceability (NFR2, NFR3, NFR4).** The carry-forward note asked to add NFR2, NFR3 and NFR4 to the Gate 3 traceability upstream IDs. That file belongs to an approved stage and is not edited. The three requirements are traced here instead: NFR2 (bound discipline) by §4 and §6, NFR3 (compatibility) by §5, §8, §10 and §11, NFR4 (contract wording unchanged) by §4 (no existing message changes) and §10.

## Open questions

| Contract | Question | Blocks |
|---|---|---|
| C1 | Approve `p/q` inside `tempo.value`, in version `0.5`? (recommended) | U1 |
| C1 | Leading zeros in a ratio: accept and count (recommended) or require canonical text? | U1 |
| C1, C3 | Written limits 12 and 7 digits (recommended), or 12 and 12? | U1 |
| C3 | Names and order of the new rules and limits and the proposed message text (§4) | U1 |
| C2 | Gating by one method on `ContractVersion` read in `validate_timeline`, for decoded and typed requests alike (§5) | U1 |
| C5 | Lookup key unchanged, text as written, no normalising (§7) | U1 |
| C4 | The fixtures that change are exactly the `unsupported-version` lines listed in §10 | U0, U1 |
| C6 | The projected fixture-data size and the options for fitting within, or changing, the test-data cap | Gate 6 |
| (open) | Pre-roll and negative positions, rounding of negative values, maps, the exact crate, viewer adoption | later increments; unchanged by this contract |
