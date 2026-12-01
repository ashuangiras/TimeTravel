# Logical Components — u2-engine-and-contract

Where the NFR patterns apply in U2: the pieces it changes, what can fail in each and how far a failure reaches. These are logical components, not a crate layout beyond the rules below.

## Sources

- **NR** `../nfr-requirements/`; **ND** the other files in this folder; **NDQ** `nfr-design-questions.md`.
- **CMP** `../../../inception/domain-design/components.md`; **FD** `../functional-design/rules.md`; **CS** `../../../inception/contract-design/contract-summary.md`.

## Component inventory

| # | Logical component | Contains | Kind | NFR patterns that apply |
|---|-------------------|----------|------|-------------------------|
| LC1 | Contract and decoder | `GridContract`: vocabulary, limits, version policy, messages, the shared decoder with the iterative JSON scanner | Library, pure | `forbid(unsafe_code)`; errors as values; ordered checks; decoder outside the new arithmetic lint; counted in coverage |
| LC2 | Exact arithmetic | `ExactArithmetic` with its checked 128-bit path and the wide path | Library module | Only place that names the big-integer crates; reduce-first; bound on the reduced result; scoped allows with reasons; `force-wide` feature; counted in coverage |
| LC3 | Timeline, range, grid | `TimelineDefinition`, `RangeResolver`, `GridGenerator` | Library modules | Each owns its validation (BR1.1); patterns per group size with the weighted early stop; no float; `arithmetic_side_effects` lint |
| LC4 | Entry point | `EngineApi`: call order, limits, typed-to-internal conversion, error mapping | Library module | No musical rules; one outcome per request; counted in coverage |
| LC5 | Reference model and generated tests | Independent exact model, NFR2 matrix, seeded no-panic and compatibility tests | Tests under `tests/`, test-only dependency `num-rational` | Not shipped; exempt from the engine lint by location; outside the coverage scope |
| LC6 | Shared test data | `fixtures/grid`, `fixtures/raw` (U1, preserved), `fixtures/compat` (observed U1 answers and digests), `fixtures/matrix` (JSON Lines and manifest) | Plain-text data | Under about 2 MB; generation command, seed and counts in manifests |
| LC7 | Measurement tools | Native timing program and browser page with cases a to g; the separate forced-wide bridge build under `target/bridge-measure/` | Test tools, not shipped | Baselines only; `force-wide` only here |
| LC8 | Pre-merge command | `scripts/check.sh` with the compatibility check, confinement checks, forced-wide suite and Clippy run, step timings | Developer tool | About five minutes; fails on any shipped trace of `force-wide`; no network step |
| LC9 | CLI runner, CLI program, bridge, viewer | Unchanged from U1 except expected values in existing tests and the browser checks | Existing | U1's panic catch and trap guard stay; edits only as listed in the Functional Design |

## Dependencies between components

```mermaid
flowchart LR
  Api["LC4 EngineApi"] --> Grid["LC3 Timeline, range, grid"]
  Grid --> Exact["LC2 Exact arithmetic"]
  Api --> Contract["LC1 Contract and decoder"]
  Ref["LC5 Reference model"] --> Api
  Meas["LC7 Measurement tools"] --> Api
  Adapters["LC9 CLI and bridge"] --> Api
  Adapters --> Contract
```

The engine's blocks (LC2, LC3) never depend on the contract; `EngineApi` is the only mapping point.

## Failure domains

| Component | A failure shows as | Reach |
|-----------|--------------------|-------|
| LC1, LC4 | One structured error | One request |
| LC2 | Overflow error mapped to unrepresentable-value | One request |
| LC3 | Refusal before expansion (positions limit) | One request |
| LC8 | The command stops at the first failing step and names it | The merge |

## Assumptions & Open Questions

- Module file names inside the engine crate are chosen in Code Generation within these rules.
