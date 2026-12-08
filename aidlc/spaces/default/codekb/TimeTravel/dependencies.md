# Dependencies

Snapshot `90030ec` (shipped contract 0.4 at `448c679`). From the seven crate manifests and `scripts/check.sh` steps 3b and 3.

## Internal (crate to crate)

```mermaid
flowchart LR
  contract[timetravel-contract]
  engine[timetravel-engine]
  cli[timetravel-cli]
  bridge[timetravel-bridge]
  vcore[timetravel-viewer-core]
  viewer[timetravel-viewer]
  measure[timetravel-measure]
  engine --> contract
  cli --> contract
  cli --> engine
  bridge --> contract
  bridge --> engine
  measure --> contract
  measure --> engine
  vcore --> contract
  viewer --> vcore
  viewer -.recorded feature.-> contract
  cli -.dev.-> bridge
  vcore -.dev.-> bridge
```

Text fallback: the contract depends on nothing in the workspace. The engine depends on the contract (never the reverse). The CLI, bridge and measurement crates depend on both. The viewer core depends on the contract only, so it cannot call the engine directly; it reaches it through the bridge as text. The CLI and the viewer core use the bridge as a dev-dependency for tests.

## Internal module dependencies inside the engine

`exact` has no engine dependency. `timeline` uses `exact` and `input`. `range` uses `exact`, `input`, `timeline`. `generator` uses `exact`, `input`, `range`, `timeline`. `operations` uses `exact`, `generator`, `timeline`. `count` uses `exact` and `generator`. `timing` (the shared `Context`) uses `exact`, `generator`, `operations`, `timeline`. `window` uses `count`, `exact`, `generator`, `operations`, `timeline`, `timing`. `cycle` uses `exact`, `generator`, `operations`, `timeline`, `timing`. `coincidence` uses `cycle`, `exact`, `generator`, `operations`, `timeline`, `timing`. `api` uses all of them and the contract. No cycle was found among these imports (first-level `use` lines read).

## External

| Dependency | Version | Used by | Confinement |
|---|---|---|---|
| serde, serde_json | 1.0.229, 1.0.154 | `timetravel-contract` | only crate that reads or writes JSON; `check.sh:600-617` fails if the contract's direct dependencies are anything else or its tree holds a `num-*` crate |
| num-bigint | `=0.5.1` | `timetravel-engine` | named only in `exact_wide.rs` (`check.sh:530-546`); reached only through the engine in the normal tree of the engine, CLI and bridge (`:556-577`) |
| num-rational | 0.4.2 | engine dev-dependency | tests only; the second num-bigint 0.4.8 comes through it (`check.sh:583-595`) |
| num-integer 0.1.47, num-traits 0.2.19 | | transitive | not direct dependencies (`check.sh:548`) |
| wasm-bindgen | `=0.2.130` | bridge, viewer | must equal the installed CLI tool version (`check.sh:216-221`) |
| leptos 0.8, web-sys, js-sys, wasm-bindgen-futures | | viewer only | |

## What an exact crate extraction would have to carry

Facts only (from `developer-scan.md`, A-10): the `num-bigint` dependency and the `force-wide` feature move with `exact_wide.rs`; `timetravel-measure` forwards `timetravel-engine/force-wide`; ten engine source files import `crate::exact`; five engine test files import `timetravel_engine::exact`; `check.sh` names the package `timetravel-engine` and the path `crates/timetravel-engine/src/exact_wide.rs` in steps 2b, 3, 3b, 4b and 4c and the coverage list (`:94`, `:96`); `scripts/measure-bridge-wide.sh` names the feature; `docs/api.md` names `exact` and `force-wide` as internal and the dependency pin. `BarLayout`, `Location` and `coprime_count*` sit in `exact.rs` but are timeline and count logic. The viewer core cannot use the engine's exact types today without adding an engine or exact-crate dependency; its `Ratio` is separate.

## Tooling dependencies

`rustup`, the pinned toolchain and `wasm32-unknown-unknown` target, cargo-llvm-cov 0.9.2, wasm-bindgen CLI 0.2.130, Trunk 0.21.14, Node 20 or later, headless Chrome for browser checks (`scripts/setup-tools.sh`, `scripts/tool-versions.env`).
