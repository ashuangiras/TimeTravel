# Infrastructure Specification — u8-local-delivery

What the local delivery is made of, what U8 adds, and where each piece runs. TimeTravel is one local project: nothing is deployed on its own and there are no cloud resources, accounts or servers other than the viewer's own local server on `127.0.0.1`. U8 adds documents and one verification script and **no product behaviour**.

## Sources

- **NDS** `../nfr-design/security-design.md` (the steps, README parity, serve, the browser smoke, downloads, cleanup, the report, and "Details settled after the independent review") and `traceability.json`.
- **NR** `../nfr-requirements/security-requirements.md` and `tech-stack-decisions.md` (NFR5.1, NFR5.2, NFR6.1, NFR7.1 to NFR7.4, NFR8.1, NFR8.2, NFR9.1, NFR9.2, NFR10.1 to NFR10.3).
- **UW** `../../../inception/units-generation/unit-of-work.md`, U8 (kind `packaging`, size S, documents and checks only; AC6.1.5).
- **EX** `README.md`, `scripts/setup-tools.sh`, `scripts/tool-versions.env`, `scripts/check.sh`, `rust-toolchain.toml`, `Trunk.toml` (address `127.0.0.1`, port 8080, `no_autoreload = true`), `measure/` (`cdp.mjs`, `serve.mjs`, `browser-checks.mjs`).
- **FS** The upstream `functional-spec` artifact does not exist for this unit (Functional Design was skipped: no business logic).

## What exists and what U8 changes

| Item | State before U8 | What U8 does |
|------|-----------------|--------------|
| `README.md` | Prerequisites, set up, the checks, the tool, the viewer and measurements, written across Bolts 1 to 6; two stale statements ("`scripts/check.sh` is not yet the registered verification command", "U8 completes this documentation") | Rewritten as **one top-to-bottom delivery path** (prerequisites, set up, build, run the tool, serve the viewer, verify) with each delivery command in a block marked `<!-- delivery-step: <name> -->`; the stale statements are corrected; links to the browser record |
| `scripts/verify-clean-checkout.sh` | none | **New.** The delivery check (see `../nfr-design/security-design.md`) |
| `measure/delivery-smoke.mjs` | none | **New.** The browser smoke, reusing `measure/cdp.mjs` |
| `docs/browser-support.md` | none | **New.** The browser record, written by hand from the reports and the earlier checkpoint evidence |
| `scripts/check.sh`, `scripts/tool-versions.env`, `scripts/setup-tools.sh`, `rust-toolchain.toml`, `Trunk.toml` | Exist | **Unchanged** (NFR8.1, NFR7.3) |
| The engine, the contract, the tool, the bridge, the viewer | Exist | **Unchanged** |

## Environments

| Environment | What it is | What runs there |
|-------------|------------|-----------------|
| The reference machine | Apple-silicon macOS, the project owner's laptop and the machine the developer agent works on | Everything. This is the **only verified platform** (NFR7.1). |
| The working tree | The checkout being worked on | `scripts/check.sh` (the pre-merge command) and the Chrome scripts of `measure/` |
| The scratch clone | `target/verify-clean-checkout/<commit>-<UTC timestamp>/work`, a fresh clone of the exact commit with its own empty `target/` | The delivery check: setup, build, the command line run, the viewer build, serve and the browser smoke |
| Other systems and browsers | Linux, Windows, Intel Macs, Firefox, Safari | **Unverified**; documented as such in the README and the browser record |

There is no staging or production environment: delivery is local only (NFR9).

## What the delivery needs (prerequisites)

| Tool | Version | Needed for | Source of the version |
|------|---------|-----------|------------------------|
| macOS on Apple silicon | current | everything | NFR7.1 |
| `git` | any current | the clone | system |
| `rustup` and the Rust toolchain | 1.93.1 with `rustfmt`, `clippy`, `llvm-tools-preview` and the `wasm32-unknown-unknown` target | build | `scripts/tool-versions.env`, `rust-toolchain.toml` |
| `cargo-llvm-cov`, `wasm-bindgen-cli`, `trunk` | 0.9.2, 0.2.130, 0.21.14 | coverage, the bridge, the viewer build and serve | `scripts/tool-versions.env` |
| Node | 20 or later (the Node cases); **22 or later** for the browser smoke | the WebAssembly agreement check; the smoke | README, NFR7.3 |
| Chrome (current) | the version found at run time | **the browser smoke only** (NFR5.2) | — |
| Network access | — | the one-time setup, and any crate missing from the Cargo cache during the build | NFR9.2, NFR10.3 |

All of it is open source and free except that Chrome is a compatibility target and test runner, not part of the required toolchain (NFR9.1).

## The delivery path (what the README documents and the script runs)

| Step name | Command (as it appears in the README) | Result |
|-----------|----------------------------------------|--------|
| `setup` | `scripts/setup-tools.sh` | the pinned toolchain, components, target and Cargo tools are installed or confirmed |
| `build` | the documented build command | the workspace builds |
| `cli-run` | the AC6.1.1 command (`printf ... \| cargo run -q -p timetravel-cli --bin timetravel`) | one result line: frames 0 to 96,000 (exclusive), first nonzero ticks at frames 4,800 and 4,000 |
| `viewer-build` | `trunk build --release --offline --locked` | `dist/viewer` |
| `serve` | `trunk serve --offline` | the viewer at `http://127.0.0.1:8080/` (listens on `127.0.0.1` only) |

The exact text of `build` and any other command is fixed in Code Generation by reading the README and is then the same text in the script's list and in the marked blocks (NFR7.4).

## Page delivery (what the browser fetches)

The served viewer is the output of the build; U8 changes none of it. The browser fetches only its own files from `127.0.0.1:8080` (the page, its script and style, the viewer module, the bridge loader, worker and WebAssembly files), makes no other request and stores nothing (NFR9.2, inherited from U5). The browser smoke lists the requests it observes and the storage surfaces it could inspect.

## Browsers and unverified checks

Headless Chrome is the browser the checks run in. Firefox 160.0 (23 of 26 checks, in the B1 and B2 evidence) and Safari 27.2 (installed, not run) are recorded with their own evidence; Safari, VoiceOver and every other screen reader, Firefox for the B5 and B6 features, a real trap outside headless Chrome and Node, normal non-headless windows and the 164-frame manual walkthrough stay **unverified** until a person runs them (NFR5.1, NFR6.1).

## Assumptions & Open Questions

- The README's current build command is not marked and may be `cargo build --workspace --locked` or only implied by `check.sh`; Code Generation chooses the documented build command from what builds the artifacts the later steps use, and writes it in the README and the script's list alike. [assumption]
- `trunk serve --offline` in a fresh clone builds the viewer itself (a debug build) before serving, so the smoke may run against that build and not against step 7's release build; the report names the build used. [assumption]
- The owner may run the same delivery check on a second machine or add Firefox and Safari entries to the browser record; this is outside the verified platform and is not required. [open question for the owner, optional]
