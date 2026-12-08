# Technology stack

Snapshot `90030ec` (shipped contract 0.4 at `448c679`).

| Area | Technology | Version | Where | Purpose |
|---|---|---|---|---|
| Language | Rust | 1.93.1 pinned; `rust-version = "1.93"`; edition 2024 | `rust-toolchain.toml`, `Cargo.toml:15-16` | all crates |
| Build | Cargo workspace | resolver 3, 7 members | `Cargo.toml:2-11` | build, test, lint |
| Lockfile | `Cargo.lock` | committed | repo root | fixed dependency set (offline, `--locked`) |
| Serialization | serde, serde_json (`raw_value`) | 1.0.229, 1.0.154 | `timetravel-contract` only | the one decoder and encoder |
| Exact arithmetic | num-bigint | `=0.5.1` | `timetravel-engine` normal dependency, `exact_wide.rs` only | wide fallback |
| Test oracle | num-rational | 0.4.2 (brings num-bigint 0.4.8) | `timetravel-engine` dev-dependency | `BigRational` reference models |
| WebAssembly | wasm-bindgen | `=0.2.130` (library and CLI tool must match) | `timetravel-bridge` (wasm32 only), `timetravel-viewer` | browser and Node entry |
| UI | Leptos | 0.8 (csr), web-sys, js-sys, wasm-bindgen-futures | `timetravel-viewer` | Canvas 2D viewer |
| Viewer build | Trunk | 0.21.14 | `Trunk.toml`, `scripts/tool-versions.env` | build and serve on 127.0.0.1 |
| Coverage | cargo-llvm-cov with llvm-tools-preview | 0.9.2 | `scripts/check.sh:94-96`, `:751-752` | 80% line floor |
| Node | Node.js | 20 or later | `scripts/wasm-agreement.mjs`, `wasm-guard-check.mjs`, `measure/*.mjs` | WebAssembly agreement runner, trap check, browser checks |
| Browser testing | headless Chrome 158 (recorded evidence) | | `measure/`, `scripts/check-recorded.sh` | recorded-mode and smoke checks |
| Reference data | Python derivations | | `fixtures/derivation/` | third source for the 0.4 fixtures |

Lint policy: workspace `unsafe_code = deny`, clippy `all = deny` (`Cargo.toml:26-34`); engine and contract also `forbid(unsafe_code)` and deny `unwrap`, `expect`, `panic`, indexing, float arithmetic (`engine/src/lib.rs:193-205`). Format: rustfmt. Target platforms: Apple-silicon macOS verified only; wasm32-unknown-unknown for the browser.

Not used: any hosted CI, any registry (`publish = false`), any paid or closed-source tool in the required build (project rule). Source: versions are from `Cargo.toml`, `Cargo.lock` (targeted entries), `scripts/tool-versions.env`.
