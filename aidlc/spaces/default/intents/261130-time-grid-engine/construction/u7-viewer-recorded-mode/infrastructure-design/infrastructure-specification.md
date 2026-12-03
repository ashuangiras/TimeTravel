# Infrastructure Specification — u7-viewer-recorded-mode

What U7 needs to build, serve, check and keep: the build variants, the folders, the commands, the tools and the ports. TimeTravel is delivered and run locally on one Apple-silicon Mac; there is no compute service, network service, database, queue, cache or cloud resource, and none is added. "Infrastructure" here means the developer machine's tools, folders and ports.

## Sources

- **NFR design** `../nfr-design/performance-design.md` (P1 to P5), `security-design.md` (S1 to S11) and `logical-components.md` (components, variants, failure domains, shared resources); **NFR requirements** `../nfr-requirements/`.
- **FS** `../functional-design/functional-spec.md` and `frontend-components.md`; **components** `../../../inception/domain-design/components.md` (`GridSession`, `RecordedResponses`).
- **Existing delivery** `README.md` (the delivery path), `scripts/check.sh`, `scripts/tool-versions.env`, `scripts/verify-clean-checkout.sh` and U8's infrastructure design (`../../u8-local-delivery/infrastructure-design/`).
- **Machine facts at B7:** Apple M1 Pro, macOS 26.7.3, Rust 1.93.1, Trunk 0.21.14, `wasm-bindgen` 0.2.130, Node v26.3.0, Chrome 158.0.8127.108; `target/` about 11 GB, `dist/viewer` 1.6 MB, 54 GiB free on the data volume.

## Deployment

| Facet | Choice | Rationale |
|-------|--------|-----------|
| Compute model | None. The recorded variants are static files served on the developer's machine; builds and checks run as local processes. | Local delivery only (inception NFR9); the recorded mode is a developer aid and is never deployed. |
| Networking | Loopback only: `127.0.0.1`. The README's recorded section uses port **8081**; `check-recorded.sh` takes free ports; the delivery path keeps **8080**. | NFR7.1; 8081 never clashes with the delivery check, which needs 8080 free. |
| Storage | Files under the repository: `dist/viewer-recorded` and `dist/viewer-recorded-test` (build output), `target/recorded-test/` (generated requests and fixtures), `target/check-recorded/` (the script's reports). `dist/` and `target/` are not tracked. The fixtures `fixtures/grid/` (U4) and `fixtures/viewer/` (U7) are tracked. | The generated test fixtures never enter a tracked directory (owner, 2026-12-03). |
| Environments | One: the developer's Mac. No staging or production. | Local delivery only. |
| Infrastructure as code | None. The commands are documented in the README and made by `scripts/check-recorded.sh`; the build is `trunk build` with the feature `recorded`. | Nothing to provision. |
| Resource sizing | Each recorded variant is about 2 MB of files (the viewer's wasm about 1.27 MB, the engine module about 0.3 MB (311,899 bytes measured), the page and scripts, and the embedded fixtures of about 0.3 MB). The two extra feature builds and the instrumented coverage build of the viewer crates add their own artifacts under `target/`, estimated at hundreds of megabytes to a few gigabytes, to be measured at the checkpoint, of the 54 GiB free; the delivery check's 15 GiB minimum is unaffected. | Measured at the checkpoint and reported. |
| Build variants | Four, kept apart: the shipped viewer (`dist/viewer`) and the measurement build (`dist/viewer-measure`) made by `check.sh` as today; the plain recorded build (`dist/viewer-recorded`); the test recorded build (`dist/viewer-recorded-test`, with the extra fixtures). | Logical components, "Variants and folders". |
| Build commands | `trunk build --release --offline --locked --features recorded --dist <folder> --html-output index.html crates/timetravel-viewer/index-recorded.html`; the plain build under `env -u TT_RECORDED_EXTRA_DIR`; the test variant with `TT_RECORDED_EXTRA_DIR=<absolute directory under target/>`. Trunk's pre-build hook builds the engine module as for the other variants. | The measurement build's pattern; offline and locked (NFR9.2). |
| Serving | `node measure/serve.mjs --root <folder> --port <port>`; the README: `--root dist/viewer-recorded --port 8081`, with `http://127.0.0.1:8081/` for live mode and `http://127.0.0.1:8081/?recorded` for recorded mode from the same build. | The owner's answer to Q2; no dev server, no second long-lived server. |

## Infrastructure services (tools the work depends on)

| Service | Role | Configuration | Notes |
|---------|------|---------------|-------|
| Rust toolchain, `cargo`, `clippy` | Builds the crates, runs the native suites and clippy with the feature | Pinned by `rust-toolchain.toml` and `scripts/tool-versions.env` (unchanged) | `--offline --locked` |
| Trunk 0.21.14 and `wasm-bindgen` 0.2.130 | Builds the viewer variants | Pinned (unchanged) | The feature `recorded` and `index-recorded.html` |
| `cargo-llvm-cov` 0.9.2 | Coverage of the viewer crates with the feature on | Pinned (unchanged) | Reported last, not a gate |
| Node 22 or later (v26.3.0 at B7) | Runs `measure/serve.mjs`, `recorded-checks.mjs`, `make-fixture.mjs` and their tests | None | A prerequisite of the recorded-mode checks (documented in the README) |
| Google Chrome (158.0.8127.108 at B7), headless | Runs the browser checks over the DevTools protocol | `TT_VERIFY_CHROME` or the usual macOS path, as `delivery-smoke.mjs` | A prerequisite; without it the browser steps are "not run" (exit 3) |
| The command line tool `timetravel` | Makes fixture files through `measure/make-fixture.mjs` | `target/debug/timetravel` (built by `cargo build --workspace --locked`), or `--cli <path>` | `check-recorded.sh` builds it first |
| `scripts/check.sh` | Builds `dist/viewer` and `dist/viewer-measure`; gains one marker-check call | Unchanged apart from that call | Must run before `check-recorded.sh` |
| `scripts/check-recorded.sh` (new) | The ordered recorded-mode steps, times, hang guards, exit status | Variables: `TT_RECORDED_TIMEOUT`, `TT_RECORDED_TIMEOUT_<STEP>`; reads `scripts/tool-versions.env` and checks the pinned tools as `check.sh` does; every cargo and trunk command runs `--offline --locked`; Bash 3.2 syntax as the other scripts | A separate checkpoint command, outside `check.sh` |
| `Cargo.lock` | The locked dependency set | Committed with the Bolt; it gains only workspace path edges (the viewer's dependency on the contract crate and the engine as a development dependency of the core tests, if needed) and **no external package** | NFR9.2; the builds keep `--locked` |
| `scripts/check-shipped-markers.sh` (new) | The shipped-viewer proof | A fixed list plus every fixture name | Called by `check.sh` and by `check-recorded.sh` |
| `measure/recorded-checks.mjs`, `measure/make-fixture.mjs`, `measure/contrast.mjs` (new) | The Chrome checks, the fixture tool, the shared contrast helper | Reuse `cdp.mjs`, `delivery-smoke.mjs` (exported helpers) and `serve.mjs`. For the loader-wait tests `recorded-checks.mjs` runs its own small `node:http` file server (loopback, free port) that **holds the `bridge-loader.js` response for a fixed time** or answers it with a **500**, because `serve.mjs`'s override answers synchronously | `delivery-smoke.mjs` gains exports and two options; its 14 tests keep passing |
| `measure/browser-checks.mjs` (existing) | The 96 shipped-viewer checks | Gains the same `--max-minutes` hang guard as `frame-rate.mjs` (default 20 minutes; exit 3, never a pass) and the contrast helper moved to `contrast.mjs`; its checks and output are otherwise unchanged | A small behaviour-neutral change in this Bolt, with a test of the guard |

## Shared infrastructure

| Shared Resource | Owner Unit | Consumer Units | Access Boundary |
|-----------------|------------|----------------|-----------------|
| `dist/viewer`, `dist/viewer-measure` | U1 and U5 (built by `check.sh`) | U7 (comparison, marker proof, frame-rate and size evidence) | Read only for U7; `check-recorded.sh` fails if `dist/viewer` is missing or older than the sources |
| `fixtures/grid/` | U4 | U7 (embedded in the recorded builds) | Read only for U7; U4's tests and counts untouched |
| `fixtures/viewer/` | U7 | The recorded builds | U7 owns it; U4's checks do not read it, so a U7 native test compares each file with the engine |
| `measure/delivery-smoke.mjs`, `measure/browser-checks.mjs` | U8 and U1 to U6 | U7 | Refactored behaviour-neutrally (exports; the contrast helper moved), with their tests and the 96 checks unchanged |
| `scripts/verify-clean-checkout.sh` and the README's five marked commands | U8 | U7 adds a README section | The new section carries no delivery-step marker, so the delivery check's parity test is unaffected |
| Ports 8080, 8081 | U8 (8080), U7 (8081) | The delivery check, the README, the checks | 8081 is documented; the checks use free ports; only a process a run started is stopped |
| `target/` build cache | All | All | Two extra feature builds; no cleaning step is added |

## Prerequisites to document in the README

Node 22 or later and Google Chrome for the recorded-mode checks (NFR5.2, NFR7.2); the pinned tools as for the delivery path; the order `check.sh` then `check-recorded.sh`; the separate `recorded` build and the two URLs; that the shipped viewer has no recorded mode; and that the verified platform is Apple-silicon macOS only.
