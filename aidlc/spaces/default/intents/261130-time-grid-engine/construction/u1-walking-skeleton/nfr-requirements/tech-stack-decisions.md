# Tech Stack Decisions — u1-walking-skeleton

The tools and libraries U1 uses, and why. Exact versions are recorded when each is installed and verified, not guessed in advance. Every choice is open source and free, and nothing needs a paid service.

## Sources

- **REQ** `../../../inception/requirements-analysis/requirements.md`: NFR7 (platform and build), NFR8 (quality gates), NFR9 (cost).
- **EDM** `../../../inception/delivery-planning/external-dependency-map.md`: E1 to E9 (Rust, the WebAssembly target, Trunk, `wasm-bindgen`, Leptos, the coverage tool, the local server, browsers).
- **NQ** `nfr-requirements-questions.md`: Q2 (coverage tool), Q3 (JSON reading) and Q4 (local safety).
- **TP** `aidlc/spaces/default/memory/team.md`: the testing posture and code style the team affirmed.
- **ADR** `../../../inception/domain-design/decisions.md`: the contract and the engine stay separate, with `EngineApi` as the only mapping point.

## Decisions

| ID | Decision | Why | Version rule | Source |
|----|----------|-----|--------------|--------|
| NFR7.1 | Rust (current stable) with Cargo. The verified platform is Apple-silicon macOS; other systems are documented as unverified. | Fixed by the requirements and already installed (Rust 1.93.1). | Record the installed versions at the checkpoint. | REQ NFR7, EDM E1 |
| NFR7.3 | The browser build uses the Rust WebAssembly target (`wasm32-unknown-unknown`) with `wasm-bindgen`. One documented command each builds the engine, runs the command line tool and serves the viewer; U1 delivers the command line tool and viewer commands it needs, and U8 completes the documented clean-checkout set. | The viewer calls the same engine through WebAssembly. | Installed with the method authorized in constraint C-12 when first needed (B1 checkpoint 3); record the versions. | EDM E2, E4 |
| NFR7.4 | The viewer is built with Leptos (a Rust web framework) drawing on a Canvas 2D surface, built and served locally by Trunk, which binds to `127.0.0.1`. | Decided earlier in the project; Trunk provides the local server. | Installed at B1 checkpoint 4; record the versions. | EDM E3, E5, E7 |
| NFR10.16 | `serde` and `serde_json` read and write the JSON messages, behind one shared decoding path that rejects repeated keys, checks integer token spelling before conversion and keeps large integers until the applicable limit check. | Standard, widely used, correct by construction for ordinary JSON; the strict steps the contract needs are small. The engine core uses no other third-party library. | Record the resolved versions from the lock file. | NQ Q3 |
| NFR1.5 | Exact arithmetic uses Rust's checked 128-bit integers and a small fraction type of our own. No big-number library is added. | The contract's bound is `2^127 − 1`. U1's two cases fit; U2 tests intermediates before broadening. | None needed. | NQ Q3 |
| NFR8.1 | `cargo-llvm-cov` with the `llvm-tools-preview` Rust component measures engine line coverage, and the local pre-merge command fails below 80%. | Open source, uses the compiler's own coverage support, works on Apple silicon. The owner's answer to Q2 is the basis for installing both; constraint C-12 covers only the WebAssembly target, Trunk and `wasm-bindgen`. | Install with `cargo install` and `rustup component add`; record the versions actually used. | NQ Q2, EDM E6 |
| NFR8.2 | `rustfmt` and `clippy` run in the pre-merge command; clippy warnings fail it. | The team's code style and the requirement that lint warnings fail the check. | Installed with Rust. | REQ NFR8, TP |
| NFR8.3 | One documented local command runs formatting, lint, build, tests and coverage. It is proposed at the U1 checkpoint for approval and stays unset until then. | The verification command is left unset until Bolt 1 demonstrates it. | Not applicable. | REQ NFR8, DP |
| NFR9.1 | Only open-source tools are required for the build and verification toolchain. Chrome and Safari are compatibility test targets only. | The project's rule against paid or closed-source tools. | Not applicable. | REQ NFR9 |
| NFR9.2 | The first build may need the network once to fetch Rust libraries; nothing needs the network at run time. | Local delivery only. | Not applicable. | REQ NFR9, EDM |
## Not chosen

- A big-number library: not needed for U1's two cases; revisited only if a U2 test shows it is. [NQ Q3]
- A hand-written JSON reader and `cargo-tarpaulin`: rejected in Q3 and Q2. [NQ]
- A dependency-audit tool in the pre-merge command: the owner kept the check local. [NQ Q4]

## Assumptions & Open Questions

- The crate layout (how many crates, and where the contract, engine, command line tool, bridge and viewer live) is decided in Code Generation, within the rule that the contract and the engine stay distinct and that the engine and contract crates forbid unsafe code. [ADR] [NQ Q4]
- Where the checkpoint's measurement and version record is stored is decided in Code Generation. [NQ Q1]
