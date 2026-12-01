# Logical Components — u4-cross-surface-checks

Where the NFR patterns apply in U4: the pieces it adds or changes, what can fail in each and how far a failure reaches. These are logical components; file names are fixed in Code Generation within these rules.

## Sources

- **NR** `../nfr-requirements/`; **ND** the other files in this folder.
- **FD** `../functional-design/rules.md` and `functional-spec.md`; **CS** `../../../inception/contract-design/contract-summary.md`; **U3** `../../u3-surfaces/nfr-design/logical-components.md` (LC10 to LC17, which U4 keeps).

## Component inventory

| # | Logical component | Contains | Kind | Change in U4 | NFR patterns that apply |
|---|-------------------|----------|------|--------------|-------------------------|
| LC18 | Recorded set | `RecordedSet`, `LookupKey`, `RecordedSetError` in a new module of the contract crate (`recorded.rs`), built on `parse_grid_fixture` and `GridRequest` | Library (shipped; embedded by the viewer in U7) | **New** | Hash-map read; numeric key sort without conversion; no panic; no I/O; duplicate refusal (PD1, PD2, SE1 to SE4, RD1) |
| LC19 | Recorded example files | Twelve new JSON files in `fixtures/grid/` beside the four U1 files | Test data | **New** | At most about 60 KB each; written by the model; frozen U1 files (SC4, RD2) |
| LC20 | Recorded-example writer | An ignored regenerate test and the writer module inside `reference_model.rs`, which writes `fixtures/grid/*.json` in a fixed layout and refuses a file over the size limit | Test tool | **New** | Independent model; reproducible bytes; size refusal (RD2, SC4, SE8) |
| LC21 | Recorded-example checks | Regeneration-equality test, engine-versus-record test, model-versus-U1 test (engine crate); hand-worked values test (reads committed files only) | Tests | **New** | Equality with field-level reports; independent hand values (RD2, RD9, OD2) |
| LC22 | Shared test support | `crates/timetravel-cli/tests/support/mod.rs` (with `#![allow(dead_code)]`): bounded child wait, stream-summary helper, the Node runner (parameterised by the cases), difference reporter | Test support | **New** (code moves out of `process.rs` and `agreement.rs`) | 60 s / 300 s bounds; concurrent drains; one build of the bridge (PD4 to PD6, SE5, SE6, RD7, OD2) |
| LC22a | Node batch script | `scripts/wasm-agreement.mjs`: optional fourth argument, an answers directory; the three-argument mode is unchanged | Test tool | **Extended** | Answers never cross standard output in the matrix run (PD4) |
| LC23 | Matrix check | `crates/timetravel-cli/tests/matrix.rs`: all tests `#[ignore]`d; reads `fixtures/matrix/requests.jsonl` and the expected kind per section from `manifest.json`, checks the tested range, compares library, real program and bridge per line; the CLI half of the 24,000/24,001 check | Test | **New** | Step 4c only; one process per request; one Node batch (PD3, PD4, RD6, RD7) |
| LC24 | Model half of the 24,000/24,001 check | One ignored test in `reference_model.rs` run with `--exact`; reads the committed request file | Test | **New** | Library equals the model; no large file in Git (PD3, PD6, RD6) |
| LC25 | Error matrix | About ten new raw cases in `fixtures/raw/`; the two-step proof in `agreement.rs`; the completeness test in the contract crate's tests | Tests and data | **New** | Intended-failure proof; both-direction completeness (RD8) |
| LC26 | Pre-merge command | `scripts/check.sh` with new **step 4c** (two cargo commands, expected counts, own timer) | Developer tool | **Extended** | Named targets only; vacuous-pass guard; times printed (PD3, PD7, RD4, OD1) |
| LC27 | Contract documents | The contract summary's C4 (lookup key rule, amended 24,000/24,001 sentence), the README line on step 4c and the recorded examples | Documents | **Updated** | Version stays `0.1` (NFR8.3) |
| LC28 | Unchanged | Engine, `EngineApi`, decoder, bridge, program entry, argument gate, viewer, `cli_measure` | Existing | Unchanged | — |

## Dependencies between components

```mermaid
flowchart LR
  Files["LC19 example files"] --> Set["LC18 RecordedSet"]
  Writer["LC20 writer (model)"] --> Files
  Checks["LC21 example checks"] --> Files
  Checks --> Api["EngineApi (unchanged)"]
  Support["LC22 test support"] --> Matrix["LC23 matrix check"]
  Support --> Agree["agreement.rs (U3) + LC25"]
  Matrix --> Api
  Matrix --> Prog["program and bridge (unchanged)"]
  Half["LC24 model half"] --> Api
  Step["LC26 step 4c"] --> Matrix
  Step --> Half
```

`RecordedSet` depends only on the contract crate's own types. No shipped crate depends on a test component.

## Failure domains

| Component | A failure shows as | Reach |
|-----------|--------------------|-------|
| LC18 | `RecordedSetError` (build) or a plain miss (lookup) | The caller; in U7, the viewer's recorded mode |
| LC19, LC20, LC21 | A failing test naming the example and field | The merge |
| LC22 | A failing test naming the case; a hung child killed at its bound | The merge |
| LC23, LC24, LC26 | Step 4c fails naming the line, section, surface or the empty run | The merge |
| LC25 | A failing test naming the case or the missing or unknown entry | The merge |

## Assumptions & Open Questions

- File and module names are chosen in Code Generation within these rules. [assumption]
