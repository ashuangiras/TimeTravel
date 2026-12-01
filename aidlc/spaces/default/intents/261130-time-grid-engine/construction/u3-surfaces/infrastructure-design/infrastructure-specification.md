# Infrastructure Specification — u3-surfaces

TimeTravel is a local tool, so "infrastructure" is the developer's Mac, the toolchain, the build output and the committed test data. U3 adds no hosted resource, service, network, storage, secret or environment, no dependency and no new tool. It adds one local build output (the release build of `timetravel` that the measurement needs), one binary to an existing measurement crate and a few real-process tests. No questions were needed: every decision was settled in the earlier stages and by the owner's answers (NFR Requirements Q1; NFR Design Q1 to Q3).

## Sources

- **NDS** `../nfr-design/` (all files), **NR** `../nfr-requirements/tech-stack-decisions.md`, **NDQ** `../nfr-design/nfr-design-questions.md` (Q1 A, Q2 X, Q3 A).
- **FD** `../functional-design/functional-spec.md`; **CMP** `../../../inception/domain-design/components.md`; **CS** `../../../inception/contract-design/contract-summary.md`.
- **U2** `../../u2-engine-and-contract/infrastructure-design/infrastructure-specification.md` and the workspace on `main` at `dd1015f`: `scripts/check.sh`, `Cargo.toml`, `rust-toolchain.toml`, `crates/`, `fixtures/`, `measure/`.

## What exists and what U3 changes

| Resource | State after U3 | Requirement |
|----------|----------------|-------------|
| Developer machine | Apple-silicon macOS with the toolchain of U2 (Rust 1.93.1, `rustfmt`, `clippy`, `llvm-tools-preview`, `wasm32-unknown-unknown`, `cargo-llvm-cov` 0.9.2, `wasm-bindgen` 0.2.130, Trunk 0.21.14, Node v26.3.0); unchanged | NFR7.1, NFR7.2 |
| Crate dependencies | None added anywhere; `Cargo.lock` unchanged. The new code uses the Rust standard library and the workspace's own crates | NFR9.1, NFR9.2 |
| Contract crate | One additive vocabulary entry (`unexpected-argument` and its constructor); contract version stays `0.1` | NFR8.3, NFR10.12 |
| CLI crate | The new entry `run_with_args` and the program's `main`; the new real-process tests and the extended agreement test under `crates/timetravel-cli/tests/` | NFR10.1, NFR10.8, NFR10.9, NFR2.1 |
| Measurement crate | A third binary `cli_measure` (declared like `compat_observe`) and one small shared helper module; the existing timing program, its `default-run` and its report are unchanged | NFR3.3, NFR3.4 |
| Build output | `target/` and `dist/` stay git-ignored. The measurement needs `target/release/timetravel`; the pre-merge command's step 3 (`check_cli_artifacts`) already builds it with `cargo build --release -p timetravel-cli`, and the measurement can also be preceded by that same command run by hand. `cli_measure` refuses to run without it and builds nothing itself | NFR3.3, NFR3.5 |
| System tool used by the measurement | `/usr/bin/time -l`, part of macOS, for the peak-memory pass; it is not part of the required build and verification toolchain, since the measurement is not a gate (so the project rule against closed-source required tools is not engaged) | NFR3.4 |
| Committed test data | `fixtures/raw` and the rest unchanged; U3 adds no fixture file (the exact-cap, multibyte and case-d requests are generated inside the tests) | NFR10.3, NFR10.9 |
| Scratch files | None: no test or measurement writes a file | NFR9.1 |
| Hosted resources, storage, network, secrets, environments | None | NFR9.1 |

## Deployment

None. Nothing is deployed; delivery is a local build from a clean checkout (U8 completes the documented commands). The README gains the "no arguments" line for the tool and the tool's measured figures with their date and method.

## Browsers

U3 changes no viewer code and runs no browser check; the browser record of the B2 checkpoint and its unverified items stand (Safari, VoiceOver, the three Firefox checks, a real trap in a non-Node engine, normal windows). (NFR5.1)

## Assumptions & Open Questions

- `/usr/bin/time -l` reports the resident size in bytes and passes the tool's exit status through here; both were checked during the NFR Design review and are checked again, as the owner asked, before any figure is recorded. [NDS, owner]
- The names of the shared helper module and of the new binary's source file are chosen in Code Generation. [NDS]
