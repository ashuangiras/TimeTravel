# Logical Components — u3-surfaces

Where the NFR patterns apply in U3: the pieces it adds or changes, what can fail in each and how far a failure reaches. These are logical components, not a file layout beyond the rules below.

## Sources

- **NR** `../nfr-requirements/`; **ND** the other files in this folder; **NDQ** `nfr-design-questions.md`.
- **FD** `../functional-design/rules.md`; **CS** `../../../inception/contract-design/contract-summary.md`; **U2** `../../u2-engine-and-contract/nfr-design/logical-components.md` (LC1 to LC9, which U3 keeps).

## Component inventory

| # | Logical component | Contains | Kind | Change in U3 | NFR patterns that apply |
|---|-------------------|----------|------|--------------|-------------------------|
| LC10 | Argument gate | `run_with_args` in the CLI runner; the `main` entry that passes `args_os` | Library function and program entry | **New** | Reader untouched; `OsString` never decoded; same error writer and exit constants as `run`; no new dependency (SC1, SC2, RD1) |
| LC11 | Contract vocabulary entry | Rule `unexpected-argument`, its constructor and constant message; contract summary, C2 and README lines | Contract crate and documents | **New (additive)** | Errors as values; version stays `0.1`; vocabulary test parses the rule table (SC3) |
| LC12 | CLI runner and program | `run`, `read_capped`, panic catch, silent hook | Existing | Unchanged | U1 failure design; exit codes in one place (RD1, RD3) |
| LC13 | Bridge | `handleRequest(text)` in its own WebAssembly module | Existing | Unchanged | Text-only, byte cap, no logic (SC4, SC7) |
| LC14 | Cross-surface agreement test | `agreement.rs`: library, real program, compiled bridge in Node | Test | **Extended** | Full-document comparison; argument cases; boundary and tempo-121 cases (RD4, RD5) |
| LC15 | Real-process tests | Held-open-stdin argument test; broken-pipe test on case d | Tests | **New** | 10 s bound, kill and reap; precondition that the result exceeds 1 MiB (SC6, RD3) |
| LC16 | CLI measurement | `cli_measure` binary and the shared helper module in `timetravel-measure` | Test tool, not shipped | **New** | Tally-only drains; per-run check; separate memory pass; baseline report, no verdict (PD2 to PD6) |
| LC17 | Pre-merge command | `scripts/check.sh` | Developer tool | Unchanged in steps; runs the new tests in step 4 | About five minutes; per-step times (OD4) |

## Dependencies between components

```mermaid
flowchart LR
  Main["program entry"] --> Gate["LC10 argument gate"]
  Gate --> Runner["LC12 runner (run)"]
  Gate --> Vocab["LC11 vocabulary entry"]
  Runner --> Api["EngineApi (U2)"]
  Bridge["LC13 bridge"] --> Api
  Agree["LC14 agreement test"] --> Runner
  Agree --> Bridge
  Proc["LC15 real-process tests"] --> Main
  Meas["LC16 cli_measure"] --> Main
```

The gate depends on the runner and the contract; nothing in the engine, the decoder or the bridge depends on the gate.

## Failure domains

| Component | A failure shows as | Reach |
|-----------|--------------------|-------|
| LC10 | One structured error, exit 2 (exit 1 if standard error cannot be written) | One run |
| LC11 | Vocabulary test fails, the merge is stopped | The merge |
| LC14, LC15 | A failing test names the case and surface; a hung child is killed after 10 seconds | The merge |
| LC16 | The measurement stops naming the case and run, or refuses without the release build | The measurement only; nothing shipped |

## Assumptions & Open Questions

- File and module names are chosen in Code Generation within these rules. [assumption]
