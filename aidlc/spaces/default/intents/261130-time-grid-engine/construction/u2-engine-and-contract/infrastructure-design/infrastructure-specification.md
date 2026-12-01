# Infrastructure Specification — u2-engine-and-contract

TimeTravel is a local tool, so "infrastructure" is the developer's Mac, the toolchain, the build output and the committed test data. U2 adds no hosted resource, service, network, storage, secret or environment. It adds one dependency family, a few measurement build outputs and two folders of shared test data. No questions were needed: every decision was settled in the earlier stages and by the owner's answers.

## Sources

- **NDS** `../nfr-design/` (all files), **NR** `../nfr-requirements/tech-stack-decisions.md`, **NDQ** `../nfr-design/nfr-design-questions.md` (Q2 five minutes, Q3 under 2 MB).
- **FD** `../functional-design/functional-spec.md` (the compatibility procedure and the superseded fixtures); **CMP** `../../../inception/domain-design/components.md`; **CS** `../../../inception/contract-design/contract-summary.md`.
- **U1** the B1 workspace on `main` at `17bf5b0`: `scripts/`, `Cargo.toml`, `rust-toolchain.toml`, `fixtures/`, `measure/`.

## What exists and what U2 changes

| Resource | State after U2 | Requirement |
|----------|----------------|-------------|
| Developer machine | Apple-silicon macOS, Rust 1.93.1 with `rustfmt`, `clippy`, `llvm-tools-preview` and the `wasm32-unknown-unknown` target, `cargo-llvm-cov` 0.9.2, `wasm-bindgen` 0.2.130, Trunk 0.21.14, Node v26.3.0; unchanged | NFR7.1, NFR7.2 |
| Engine crate dependencies | Adds `num-bigint =0.5.1` (normal), with `num-integer` and `num-traits` pulled in by it; adds `num-rational` 0.4.2 (development only), which brings a second `num-bigint` 0.4.x into the test build only. `Cargo.lock` stays committed with the resolved versions | NFR9.1, NFR9.4, NFR10.9 |
| Engine feature | `force-wide`, off by default, the only feature U2 adds; forwarded by the measurement crate's own optional feature of the same name | NFR3.5 |
| Contract crate dependencies | Unchanged: `serde`, `serde_json` | NFR10.9 |
| First build | May use the network once to fetch the new crates; nothing needs it at run time or after the crates are cached | NFR9.2, NFR9.3 |
| Build output | `target/` and `dist/` stay git-ignored. New local outputs: `target/bridge-measure/` (the forced-wide bridge measurement build, never copied into `dist/viewer`) | NFR3.5 |
| Committed test data | `fixtures/grid`, `fixtures/raw` (U1, with three superseded raw cases replaced), `fixtures/compat` (the observed U1 answers and a digest list), `fixtures/matrix` (JSON Lines requests and a manifest); total under about 2,000,000 bytes, checked in bytes by the pre-merge command | NFR2.5 |
| Reference model | Under `crates/timetravel-engine/tests/`, test-only | NFR2.2, NFR2.6 |
| Measurement tools | The native timing program and the browser measurement page gain the cases a to g; local, not part of the pre-merge command | NFR3.1 to NFR3.4 |
| Hosted resources, storage, network, secrets, environments | None | NFR9.3 |

## Deployment

None. Nothing is deployed; delivery is a local build from a clean checkout (U8 completes the documented commands).

## Browsers

Chrome and Firefox are driven by the developer agent's existing scripts for the updated browser checks at the checkpoint; the versions actually tested are recorded and Safari and any check not run stay unverified. (NFR5.1)

## Assumptions & Open Questions

- Whether `num-rational` 0.4.2 resolves its `num-bigint` to 0.4.8 is verified at first install and recorded. [NR]
- The exact build commands for the measurement outputs are fixed in Code Generation within the forms stated in `../nfr-design/performance-design.md`. [NDS]
