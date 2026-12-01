# Security Design — u2-engine-and-contract

How hostile or broken requests are contained and how the new dependency is fenced in. No accounts, stored data or network exist at run time.

## Sources

- **NR** `../nfr-requirements/security-requirements.md`, `tech-stack-decisions.md`.
- **NDQ** `nfr-design-questions.md`: Q1 (panic handling).
- **FD** `../functional-design/rules.md`: BR4.9, BR5.2, BR6.6.

## Design

| ID | Design | Source |
|----|--------|--------|
| NFR10.7 | Every input-sized quantity is compared with its limit before any allocation or loop uses it (division count, division value, bar count, positions, request bytes, nesting depth). A request over a limit ends with one structured error. | NR NFR10.7 |
| NFR10.8 | `forbid(unsafe_code)` stays in the engine and contract crates. The big-integer crate is used inside the exact-arithmetic module only. | NR NFR10.8 |
| NFR10.9 | **Confinement checks in `scripts/check.sh`** (each fails the command and names itself): (1) a source search over the engine's `src/` that finds `num_bigint`, `num_integer` and `num_traits` only in the exact-arithmetic module's files and in no `pub` item or re-export; `tests/` is not searched (the reference model there builds `BigRational` through `num-rational` and may name the test-only `num_bigint` 0.4 only if it must, never the pinned 0.5.1); (2) `cargo tree -p timetravel-engine -e normal` shows `num-bigint v0.5.1` and no `num-rational`; the same for the CLI and for the bridge with `--target wasm32-unknown-unknown`; (3) `cargo tree -p timetravel-engine -e normal,dev -i num-bigint@0.4` (an inverted query) shows `num-rational` as the only crate that depends on the 0.4 copy, which separates the test-only 0.4 copy from the pinned 0.5.1 (a plain `-e dev` lists only the direct dev edge and would not show it); (4) `cargo tree -p timetravel-contract -e normal` lists only `serde`, `serde_json` and their dependencies; (5) **no shipped trace of `force-wide`**: the engine contains a marker string `TT_FORCE_WIDE_MARKER`, compiled in only under `force-wide`; the shipped CLI binary is built with `cargo build --release -p timetravel-cli` and the shipped bridge module with the existing bridge build script, both without the feature, and the check searches those two outputs for the marker and fails if found; a **control build** of each with `--features timetravel-engine/force-wide` must contain the marker, or the check fails (so the search itself is proven); `cargo tree -e features` for the shipped CLI and bridge must not list `force-wide`. The separate **Clippy run with the feature on** is `cargo clippy -p timetravel-engine --all-targets --features force-wide -- -D warnings`, run next to the ordinary one. | NR NFR10.9, NFR3.5 |
| NFR8.6 | `scripts/check.sh` stays the one pre-merge command and gains these steps, each with its time printed: the compatibility check, the confinement checks above, the forced-wide engine suite (`cargo test -p timetravel-engine --features force-wide`) and its Clippy run, the shipped-build marker checks, the committed-test-data size check (the bytes of all files under `fixtures/` and any test-data folder under `crates/*/tests/`, failing above 2,000,000), and the presence check of `fixtures/matrix/` and its manifest. Any change to its steps is reported at the checkpoint. | NR NFR8.6, NDQ Q2, Q3 |
| NFR7.1 | The pinned crate is built for `wasm32-unknown-unknown` through the engine, the bridge module is built, and the compiled bridge runs the existing Node agreement check; the `cargo tree` check (2) covers the wasm32 target. | NR NFR7.1 |
| NFR7.2 | The platform is unchanged: Apple-silicon macOS, Node v26.3.0 as test runner, Rust 1.93.1. | NR NFR7.2 |
| NFR8.1 | Engine line coverage stays at or above 80% on the engine, `EngineApi`, the contract and the decoder; the default run does not use `force-wide`, so the wide path is covered by its direct tests. | NR NFR8.1 |
| NFR8.4 | The U1 compatibility check is a step of the pre-merge command. | NR NFR8.4 |
| NFR8.5 | The approved acceptance checks remain required independently of the coverage percentage. | NR NFR8.5 |
| NFR9.2 | The first build may use the network once to fetch crates; nothing needs it at run time. | NR NFR9.2 |
| NFR9.4 | `Cargo.lock` stays committed. | NR NFR9.4 |
| NFR10.2 | The no-panic test feeds a seeded set of valid and invalid requests (including every limit and one beyond, malformed, truncated, oversized and deeply nested text) through the decoder as raw text and as typed requests, and requires exactly one result or one structured error. | NR NFR10.2, NDQ Q1 |
| NFR10.3 | Lints: the existing denials plus `arithmetic_side_effects` for non-test engine code, as an inner attribute in `lib.rs`. Existing flagged sites use `checked_*`, or a scoped allow with a one-line reason on one function in the exact-arithmetic, range and timeline modules. `BigInt` operators are also flagged by this lint, so the wide path uses checked operations or scoped allows too, each listed in the code summary. The decoder is outside the new lint in U2. | NR NFR10.3, NFR8.2 |
| NFR9.1 | New crates' version, licence and release date are recorded; `Cargo.lock` is committed; licences are checked by hand; no audit tool. | NR NFR9.1 |
| NFR9.3 | The engine does no input or output of its own. | NR NFR9.3 |
| NFR10.10 | Error text is plain; no markup is produced by the engine. | NR NFR10.10 |

## Assumptions & Open Questions

- None. [NDQ Q1]
