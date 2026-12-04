# Quality Gates — TimeTravel

The quality gates of the local pipeline in `ci-config.md`. A gate passes only on the exact condition given; a missing tool, an omitted step or "not run" is a failure of the gate, never a pass. Nothing here lowers, removes or relaxes a target recorded by Build and Test (`../build-and-test/build-and-test-summary.md`). Owner decisions: Q3 B and the confirmation of 2026-12-04; `check.sh` stays unchanged.

## Gates

| Gate | When it applies | Command | Passes only when | Evidence kept |
|------|-----------------|---------|------------------|---------------|
| **G1 Pre-merge check** | every change, on the branch before the merge, and again on the exact squash commit | `bash scripts/check.sh` | exit 0 and last line `check: PASSED`; every step 0 to 5 ran (including 2b, 3b, 3c, 4b, 4c); format and clippy `-D warnings` clean; every test passes; engine, EngineApi, contract and decoder line coverage at or above **80 %** | the command output; step times in the checkpoint evidence |
| **G2 Recorded-mode check** | when the change can affect recorded mode (path set below), on the branch and again on the exact squash commit | `caffeinate -d -i bash scripts/check-recorded.sh` | exit 0 and last line `check-recorded: PASSED` with `Browser checks: ran`; exit 3 ("browser steps not run") is a failure; every step ran | `target/check-recorded/report-<commit>-<time>.txt` |
| **G3 Viewer Chrome checks** | when viewer behaviour changes (path set below), before the merge | `caffeinate -d -i node measure/browser-checks.mjs --max-minutes 20` | exit 0, every check PASS and none FAIL (96 of 96 today; the script's own total, which grows when checks are added), Chrome version and run mode printed | the command output and the `docs/browser-support.md` row |
| **G4 Delivery check** | every merge, on the exact squash commit, before the branch is deleted | `caffeinate -d -i scripts/verify-clean-checkout.sh <squash commit>` | `Result: passed` and **`Full run: yes`** (no omit option, no step left out; the script and smoke equal the clone's copies) | `target/verify-clean-checkout/<commit>-<time>.txt` |

Order on the exact squash commit: G1, then G2 when it applied, then G4. If any of them fails, `main` is not accepted and the branch is kept.

## Path sets

**G2, recorded-mode inputs** (any change to one of these, or any change whose effect is not clearly outside them, runs G2; when in doubt, run it):

- `crates/timetravel-viewer-core/` and `crates/timetravel-viewer/`: the recorded code, `build.rs`, `index-recorded.html`, `style-recorded.css`, the bridge loader and client files, the scheduler.
- `crates/timetravel-contract/` (including the lookup in `src/recorded.rs`, `src/fixtures.rs` and the encoding and decoding it uses), `crates/timetravel-engine/` and `crates/timetravel-bridge/`: the fixtures' expected outcomes are the engine's answers.
- `fixtures/grid/` and `fixtures/viewer/`.
- `measure/recorded-checks.mjs`, `make-fixture.mjs`, `delivery-smoke.mjs`, `contrast.mjs`, `hang-guard.mjs`, `cdp.mjs`, `serve.mjs`.
- `scripts/check-recorded.sh`, `scripts/check-shipped-markers.sh`, `scripts/setup-tools.sh`, `scripts/tool-versions.env`, `Trunk.toml`, `rust-toolchain.toml`, `Cargo.toml` and `Cargo.lock`.

A change that touches only documents or the AI-DLC records does not run G2.

**G3, viewer behaviour:** any change to `crates/timetravel-viewer/`, `crates/timetravel-viewer-core/`, the shipped `index.html` or `style.css`, the bridge loader, worker or client files, or `measure/browser-checks.mjs`, `cdp.mjs` and `delivery-smoke.mjs`. A change to the engine or contract that changes a result the viewer shows also runs G3.

## Targets that are measurements, not gates

Performance and timing targets are reported and never block a merge: the 50 ms typical-request target, the provisional 100 ms, 25 ms, 150 ms, 34 ms and 100 ms viewer targets, the 60 FPS frame-rate targets, the five-minute `check.sh` aim, the 90-second step 4c expectation and the ten-minute `check-recorded.sh` aim. When a change can affect them, the relevant measurement is re-run at the Bolt checkpoint (`measure/frame-rate.mjs`, `window-latency.mjs`, `keyboard-latency.mjs`), with a time limit and under `caffeinate -d -i`, and a miss is recorded with a proposed fix, never by lowering the target.

## Mapping to the Build and Test commands

The gates enforce the build and test commands that Build and Test recorded and ran:

| Build and Test command | Enforced by |
|------------------------|-------------|
| `cargo build --workspace --locked`, format, lint, unit and integration tests, cross-surface matrix, coverage (commands 1 to 7 and 2) | G1 (`check.sh` runs them; the scoped runs of commands 3 to 6 are subsets of its test step) |
| `cargo test ... --features recorded` and the recorded Chrome checks (commands 7, 12, 15) | G2 |
| `node measure/browser-checks.mjs` (command 14) | G3 |
| `scripts/verify-clean-checkout.sh <commit>` and its tests (commands 13, 32) | G4 |
| frame-rate, latency and native measurements (commands 17 to 31) | not gates; re-run at a checkpoint when the affected path changes |

## Coverage and test-posture obligations

- **Coverage floor:** G1 enforces at least 80 % line coverage of the engine, EngineApi, the shared contract and the decoder (97.69 % at Build and Test). It is never lowered; the approved acceptance checks are required independently of the percentage.
- **Test-first:** for the engine and the contract, the failing test is committed before the behaviour; the viewer's tests follow each interaction. Estimated test counts are planning figures, not gates.
- **Browser acceptance:** the manual checklist in current Chrome, Firefox and Safari stays outstanding; the versions actually tested are recorded in `docs/browser-support.md` and the rest are marked unverified.
- **Clippy warnings fail** the pre-merge check from the start (team practice).

## What the gates do not guarantee

The gates run in headless Chrome 158 on Apple-silicon macOS only. Passing them does not verify Safari, Firefox after B2, screen readers including VoiceOver, normal non-headless windows, a real WebAssembly trap outside headless Chrome and Node, the 164-frame manual walkthrough or any other platform. Those eight Build and Test targets stay `Unverified` in the record, together with the two accepted missed measured aims (the five-minute `check.sh` aim and frame-rate workload 3).
