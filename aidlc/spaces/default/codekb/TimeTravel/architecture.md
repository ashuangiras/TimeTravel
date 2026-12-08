# Architecture

Snapshot `90030ec8aa1c6f6f6b8aa9334354d4a313bad62c` (docs-only on top of the shipped contract 0.4 at `448c679fcade267248aaba2f42d920321aed285f`). Facts and line numbers are in `inception/reverse-engineering/developer-scan.md` of the intent record; this file keeps the shape.

## Architecture Analysis

### System Overview

A seven-crate Rust workspace. One pure engine answers every request; three adapters (library, command line program, WebAssembly bridge) call the same entry, so they cannot drift. A browser viewer sits on the bridge and does no musical arithmetic of its own, except a small second fraction type for pixel work.

### Architectural Style

Layered library with thin adapters and a shared contract crate (hexagonal in spirit): the contract crate owns the wire vocabulary and the one decoder; the engine owns meaning (ADR-002 as quoted in `engine/src/lib.rs:170-189`: the engine's blocks "know nothing of the wire contract; `api` is the one place that maps"). No services, no persistence, no network, no floating point in the engine (`#![deny(clippy::float_arithmetic)]`).

### Component Relationships

```mermaid
flowchart TD
  subgraph Surfaces
    CLI[timetravel CLI<br/>runner.rs]
    BR[timetravel-bridge<br/>handleRequest text]
    LIB[Rust callers<br/>answer_typed / answer_any]
  end
  VW[timetravel-viewer + viewer-core<br/>Leptos page, 0.1 grid only]
  CT[timetravel-contract<br/>types, limits, decoder, encoder,<br/>messages, recorded lookup]
  subgraph Engine[timetravel-engine]
    API[api.rs<br/>validate, map, translate]
    TL[timeline.rs<br/>one Timeline per request]
    EX[exact.rs + exact_wide.rs<br/>ExactFraction, Num, BarLayout]
    RG[range.rs / generator.rs<br/>grid]
    OP[operations.rs / timing.rs / window.rs<br/>count.rs / cycle.rs / coincidence.rs]
  end
  CLI --> CT
  CLI --> API
  BR --> CT
  BR --> API
  LIB --> API
  VW -->|text| BR
  VW --> CT
  API --> CT
  API --> TL
  TL --> EX
  RG --> EX
  OP --> EX
  API --> RG
  API --> OP
  EX -.num-bigint 0.5.1 only in exact_wide.rs.-> BIG[(num-bigint)]
```

Text fallback: the CLI, the bridge and Rust callers all call `timetravel_engine::api` (the CLI and bridge through `answer_any_encoded`), which depends on `timetravel-contract`. The viewer talks to the bridge as text and reads contract result types. Inside the engine, `api` builds a `Timeline`, then calls the grid pieces (`range`, `generator`) or an operation module (`operations`, `timing`, `window`, `count`, `cycle`, `coincidence`). All of them use `exact`; `exact_wide.rs` is the only file that names `num-bigint`.

### Data Flow

Encoded request bytes → shared decoder (`contract/src/decode.rs`: size, UTF-8, JSON, nesting, repeated keys, version, operation, unknown fields, shapes) → typed request → `api.rs` validation in a fixed order (version, tempo text, note, meter, grouping, sample rate, the operation's own fields, divisions, rounding) → one `Timeline` → operation → typed result → `contract` encoder → one text line. The first problem ends the request with one structured error; nothing partial is returned.

### Key Design Decisions

| Decision | Evidence | Consequence for Tier 2 |
|---|---|---|
| One tempo, meter, grouping and sample rate per request, built once into `Timeline` | `timeline.rs:1-5`, `:104-109`; ten `validate_timeline` call sites in `api.rs` | a tempo or meter map changes `Timeline`, `BarLayout`, the pattern budget and every operation |
| Exactness by checked 128-bit arithmetic, then a big-integer fallback; the bound 2^127 − 1 applies to reduced required outputs only | `exact.rs:5-12`, `exact_wide.rs:116-122` | joins of segments add denominators; the magnitude analysis must be redone (`contract-summary.md:34`) |
| A position is a whole frame plus a remainder in [0, 1) | `exact.rs:354-357` | already holds a negative position in floor form, but every constructor refuses negatives (`exact.rs:365`, `:460`) |
| Operations are version-gated, fields are not | `version.rs:96-117`, `decode.rs:716-726` | a new optional field needs a version-aware field list |
| Frozen records captured before source edits, guarded by git tree hashes | `compat_0_4.rs:105-124`, `:640-666` | a 0.4 baseline must be captured before the first Tier 2 source edit; none exists yet |
| Viewer sends 0.1 grid requests and extrapolates one bar length | `settings.rs:316`, `tiles.rs:632-640` | unchanged by Tier 1; a map breaks its bar arithmetic |
| One shared decoding path, `serde` confined to the contract crate | `check.sh:600-617` | the decoder is the single place a request field can enter |

Trade-off visible in the code and docs: the size guard counts positions before building any (`generator.rs:355-379`), and from 0.4 a Möbius count answers `count` and sizes `window` without enumeration (`count.rs:1-18`). The alternative, expanding first and counting afterwards, would hold a result that reaches about 51 MB of text at the 200,000-position limit (`docs/proposals/substrate-review.md`, Tier 1 closeout benchmarks); the repository does not record that as the stated reason, so treat it as an inference.

### Where the one-timeline assumption lives

Four independent implementations compute a bar start `(b − 1) × B`: `range.rs:185-197` (on `ExactFraction`), `exact.rs:1251` (`BarLayout::time_of`, on `Num`), `operations.rs:292-310` (`Placer`, on `SplitTime`) and `count.rs:70-90` (`clip_span`), plus the viewer's `tiles.rs:632-640` (on `Ratio`). Availability of a division is decided per span number once and reused in every bar (`generator.rs:455-456`), and `unavailableSpans` has no bar field (`result.rs:164-172`). These are the places a map or a negative origin must change together.

### Improvement Opportunities

- One bar-position function would remove four copies before any map work.
- `exact.rs` mixes pure number types with timeline logic (`BarLayout`, `Location`, `coprime_count`); a crate extraction has to split them first.
- `api.rs` (3,181 lines) holds typed wrappers, validation, mapping and translation for ten operations in one file.
- Field lists are per operation, not per version (`decode.rs:716-726`).

## Interaction Diagrams

### A request on any surface (all operations)

```mermaid
sequenceDiagram
  participant C as Caller (CLI stdin / bridge text / library)
  participant D as contract::decode_any_request
  participant A as engine::api::answer_any
  participant T as Timeline + BarLayout
  participant O as Operation module
  participant E as contract encoder
  C->>D: bytes
  D-->>C: error (steps 1-5) as one line
  D->>A: typed request (version identified)
  A->>A: version, timeline fields, operation fields, divisions, rounding
  A-->>C: error (step 6) with the request's version
  A->>T: Timeline::new, layout()
  A->>O: resolve / locate / window / phase ...
  O-->>A: result or fault (before-origin, bar-number, overflow)
  A->>E: typed result or ContractError
  E-->>C: one text line
```

Text fallback: the decoder refuses malformed input before the engine runs; the engine validates values in the contract's fixed order, builds one timeline, runs the operation, maps a fault to a contract error (`before-origin`, `bar-number`, `unrepresentable-value`, or `internal-failure` for faults no valid request can cause), and the encoder writes one line.

### Compatibility check at release time

```mermaid
flowchart LR
  P[previous release build<br/>unchanged crates/*/src] -->|capture_outcomes_0_n<br/>ignored test, release mode| R[(outcomes-0-n.tsv<br/>generated-0-n.jsonl)]
  R --> F[frozen by SHA-256 in compat_0_4.rs]
  N[new build] -->|replay every case| T{same text or digest?}
  F --> T
  T -->|yes, only version field may change| OK[pass]
  T -->|no| X[fail names the case]
```

Text fallback: before any source edit, an ignored test records the previous build's answers (text for errors, length and SHA-256 for results). The new build must reproduce them; the replay under the new version may differ only in the `version` field.
