# Infrastructure Specification — u4-cross-surface-checks

TimeTravel is a local tool, so "infrastructure" is the developer's Mac, the toolchain, the build output and the committed test data. U4 adds no hosted resource, service, network, storage, secret or environment, no dependency and no new tool. It adds one library module to the contract crate, test code and test data, one scratch folder under the already git-ignored `target/`, and one step to the local pre-merge script. No questions were needed: every decision was settled in the earlier stages and by the owner's answers (Functional Design Q1 to Q6; NFR Requirements Q1 A and Q2 A).

## Sources

- **NDS** `../nfr-design/` (all files), **NR** `../nfr-requirements/` (all files), **NRQ** `../nfr-requirements/nfr-requirements-questions.md` (Q1 A, Q2 A).
- **FD** `../functional-design/functional-spec.md` and `rules.md`; **CMP** `../../../inception/domain-design/components.md`; **CS** `../../../inception/contract-design/contract-summary.md`.
- **U3** `../../u3-surfaces/infrastructure-design/infrastructure-specification.md` and the workspace on `main` at `95d3aed`: `scripts/check.sh`, `Cargo.toml`, `rust-toolchain.toml`, `crates/`, `fixtures/`, `scripts/wasm-agreement.mjs`.

## What exists and what U4 changes

| Resource | State after U4 | Requirement |
|----------|----------------|-------------|
| Developer machine | Apple-silicon macOS with the toolchain of U2 and U3 (Rust 1.93.1, `rustfmt`, `clippy`, `llvm-tools-preview`, `wasm32-unknown-unknown`, `cargo-llvm-cov` 0.9.2, `wasm-bindgen` 0.2.130, Trunk 0.21.14, Node v26.3.0); unchanged | NFR7.1, NFR7.2 |
| Crate dependencies | None added anywhere; `Cargo.lock` unchanged. `RecordedSet` uses `serde`, `serde_json` and the standard library; the reference model keeps `num-rational` as a test-only dependency of the engine crate only | NFR9.1, NFR9.2, NFR9.3 |
| Contract crate | A new module `recorded.rs` (`RecordedSet`, `LookupKey`, `RecordedSetError`) and its tests; the contract summary's C4 gains the lookup key rule and the amended 24,000/24,001 sentence; the version stays `0.1` | NFR3.3, NFR10.1, NFR8.3 |
| Engine crate (tests only) | The recorded-example writer and its checks, the model half of the 24,000/24,001 check (one exact-named ignored test) inside `tests/reference_model.rs`; `compat.rs` and `fixtures.rs` changed in place so the four U1 files stay pinned while the recorded set sits beside them | NFR10.8, NFR10.9, NFR10.11 |
| CLI crate (tests only) | `tests/support/mod.rs` (bounded wait, stream summaries, Node runner, difference reporter), `tests/matrix.rs` (ignored; step 4c), the recorded-example and error-matrix additions to `tests/agreement.rs`, and `process.rs` using the shared helper | NFR3.4, NFR3.6, NFR3.7, NFR10.12, NFR10.13 |
| Node script | `scripts/wasm-agreement.mjs` gains an optional fourth argument (an answers directory); the three-argument mode is unchanged | NFR3.7 |
| Pre-merge script | `scripts/check.sh` gains **step 4c** (two cargo commands with expected counts and its own timer); steps 0 to 5 are otherwise unchanged and its coverage step does not run ignored tests | NFR3.4, NFR3.5, NFR3.6, NFR10.10 |
| Committed test data | Twelve new recorded files in `fixtures/grid/` (at most about 60 KB each), about ten new raw cases in `fixtures/raw/`, one small request file `fixtures/matrix/divisions-24000-24001.json`; total stays under the 2,000,000-byte limit of step 3c (472,139 bytes today) | NFR2.3, NFR9.3 |
| Build output and scratch | `target/` and `dist/` stay git-ignored. The checks write case files and, for the matrix run, the bridge's answers (about 185 MB for the matrix and the 24,000/24,001 request together) under a **separate** folder `target/agreement/matrix/` (this is the scratch folder the NFR Design security design SE7 calls `answers/`; it is not the `node-cases` folder `agreement.rs` uses, so stale files cannot mix). The matrix test **clears that folder at its start** as well as removing the answers when it finishes, so a failed run cannot leave stale files to be read by the next; the folder is git-ignored and can be deleted by hand. Nothing is written outside `target/` except by the on-purpose regenerate command, which writes `fixtures/grid/` | NFR2.5, NFR9.1 |
| Hosted resources, storage, network, secrets, environments | None | NFR9.1 |

## Deployment

None. Nothing is deployed; delivery is a local build from a clean checkout (U8 completes the documented commands). The README gains one line for step 4c and one for the recorded examples and how to regenerate them.

## Browsers

U4 changes no viewer code and runs no browser check; the browser record of the B2 checkpoint and its unverified items stand (Safari, VoiceOver, the three Firefox checks, a real trap in a non-Node engine, normal windows). (NFR5.1)

## Assumptions & Open Questions

- The names of the recorded files and the added error cases are chosen in Code Generation within the functional design (BR1.2, BR4.1). [FD]
- The time of step 4c and of the whole script is known only after the first implementation run; it is reported at the checkpoint with proposals if either aim is missed (NFR3.4, NFR3.5). [NRQ Q2]
