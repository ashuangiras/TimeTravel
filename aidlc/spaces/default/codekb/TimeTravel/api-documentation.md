# API documentation

Snapshot `90030ec` (shipped contract 0.4 at `448c679`). The authoritative public text is `docs/api.md` (integration guide) and `docs/wire-reference.md` (wire reference); this file is a map with the facts a Tier 2 design needs.

## Surfaces

| Surface | Entry | Notes |
|---|---|---|
| Rust library | `timetravel_engine::api`: `answer_any_encoded(&[u8])` and `answer_any(&AnyRequest)` (`api.rs:1099`, `:1110`); per operation `answer_<op>` and `answer_<op>_typed`; grid-only `answer_encoded`, `answer`, `answer_typed` (`:399-447`) | typed requests have bounded Rust integers; the encoded path adds the 1 MiB and 64-level JSON limits |
| Command line | `timetravel` (no arguments; request on standard input) | result line on standard output, exit 0; error line on standard error, exit 2 (request failure) or 1 (internal failure) (`cli/src/runner.rs:17-21`) |
| Browser / Node | WebAssembly export `handleRequest(text)` (`bridge/src/lib.rs:133-143`) | returns the outcome text; built as its own module so a trap is catchable |

All three give the same text for the same request; `agreement.rs` and `matrix.rs` check that byte for byte.

## The request

One JSON object. Common fields in the fixed checking order: `version`, `operation` (0.2 and later; absent means `grid`), `tempo {value, note, dotted}`, `meter {numerator, denominator}`, `beatGrouping`, `sampleRate`, then the operation's own fields, then `divisions`, then `frameRounding`.

| Operation | From | Own fields |
|---|---|---|
| `grid` | 0.1 | `startBar`, `barCount`, `divisions`, `frameRounding` |
| `resolve` | 0.2 | `points` (coordinates), `divisions`, `frameRounding` |
| `reexpress` | 0.2 | `points` (coordinates or frames), `sampleRates`, `frameRounding` |
| `locate` | 0.3 | `times` (frame plus remainder, or seconds), `divisions`, `frameRounding` |
| `offset` | 0.3 | `items` (`from` coordinate, `by` amount and unit), `divisions`, `frameRounding` |
| `window`, `count` | 0.4 | `window {firstFrame, endFrameExclusive}`, `divisions`, `assign`, (`frameRounding` for `window`) |
| `phase`, `unphase` | 0.4 | `cycleLength`, `anchor`, `points` or `items`, `divisions`, `frameRounding` |
| `coincidence` | 0.4 | `cycleLengths`, `anchor`, `count`, `divisions`, `frameRounding` |

Field tables: `contract/src/decode.rs:82-220`. Tempo text: digits with an optional decimal point and digits, at most 6 before and 6 after, read exactly (`timeline.rs:246-303`, `docs/wire-reference.md:73-75`). Exact integers in 0.2 and later are canonical decimal text (`decimal-text`); a sign appears only in an offset amount's numerator and an `unphase` cycle index.

## Results and errors

Results carry `kind` (`<operation>-result`) and the request's `version`. Frames, counts and fraction parts are canonical decimal strings, unsigned, except a `locate` residual numerator and a `phase` cycle index (`docs/schema/outcome-0.4.schema.json:26-35`). A position is `{frame, remainder}` with the remainder below 1. Every result kind carries `unavailableSpans`: one entry per division and span number, meaning "in every bar of the range" (`result.rs:164-172`). Results do not echo the tempo.

An error is one object: `code`, `field`, `rule`, `message`, plus `limit`, `requestedVersion` or `supportedVersions` for a few. Codes seen: `malformed-request`, `invalid-field`, `limit-exceeded`, `unsupported-version`, `unrepresentable-value`, `internal-failure`, `not-yet-supported` (reserved, never returned).

## Limits (contract/src/limits.rs)

Request bytes 1,048,576; JSON depth 64; tempo digits 6 and 6; sample rate 1,000,000; start bar 1,000,000; bar count 10,000; division 1,000,000; divisions per request 64; positions 200,000; points, times, items 10,000; **bar number 1,010,000**; sample rates per request 8; cycles per request 16; coincidence count 1,000; exact integer magnitude 2^127 − 1.

## Versioning and compatibility

- Versions are `major.minor` strings; a request names one exact version; there is no "latest" (`version.rs:1-60`). Supported: 0.1, 0.2, 0.3, 0.4 (`SUPPORTED_VERSIONS`, `version.rs:54`). Errors found before a version is identified carry `0.1` (`CURRENT_VERSION`).
- Operations are version-gated; a request that names an operation from a later version keeps the error of its own version (0.2: "one of grid, resolve or reexpress"; 0.3: five names; 0.4: ten names, `messages.rs:413-425`). In a 0.1 request `operation` is an unknown field.
- **Unknown-field lists are per operation, not per version** (except 0.1): `decode.rs:716-726`. A field introduced after 0.2 would be accepted by older versions unless the check becomes version-aware; the contract says a field is usable only under the version that defines it (`docs/wire-reference.md:551`).
- Result and error documents are open (a later minor version may add fields); request fields are strict. Until 1.0 a new version may also break compatibility (`docs/wire-reference.md:549-555`).
- **Frozen records** (`fixtures/compat/`): `outcomes-0-1.tsv` (869 cases, captured at `1e5d6a6`), `outcomes-0-2.tsv` (457, `048b583`), `outcomes-0-3.tsv` (945, `dc25b11`), with `generated-0-2.jsonl` and `generated-0-3.jsonl` (400 requests each), `frozen-fixtures.sha256` (four grid fixtures), `groups.json` and `variants.json` (U1 observation). The new dispatcher must answer each case as recorded; replays under the new version may differ only in `version`; the one documented exception is the unsupported-version lines. **No 0.4 record exists yet.**
- Recorded-response lookup (`contract/src/recorded.rs:88-150`): grid requests only, keyed by version, the tempo text as written, note, dotted, meter, grouping, sample rate, start bar, bar count, sorted divisions and `frameRounding`.

## Internal, though `pub`

Per `docs/api.md:1074-1080`: engine modules `exact`, `input`, `operations`, `range`, most of `timeline` and `generator`, `api::ValidatedRequest`, `api::answer_with`, `api::map_exact_error`, the `force-wide` feature; contract `fixtures`, `RecordedSet` and its kin, the `ContractError` constructors; the CLI runner library; the viewer and measure crates. The engine's own crate docs also list `coincidence`, `count`, `cycle`, `timing`, `window` (`lib.rs:158-169`); `docs/api.md` omits them (a documentation drift). The crates are 0.1.0, unpublished (`publish = false`), with no Rust API stability promise.

## Schemas

`docs/schema/`: `grid-request-0.1`, `request-0.2`, `request-0.3`, `request-0.4`, `outcome-0.1` to `outcome-0.4` (JSON Schema). The `Version` enum lists the four supported versions (`outcome-0.4.schema.json:20-25`).
