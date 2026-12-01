# B1 checkpoint: u1-walking-skeleton

The short summary of Bolt 1 (the walking skeleton), kept in the Bolt's squash commit. The full evidence, with the complete measurement reports and every browser-check line, is in the AI-DLC record of this unit (`checkpoint-evidence.md`). Run on an Apple M1 Pro, macOS 26.7.3, on 2026-12-01.

## Checks run

`scripts/check.sh` from the start, after the checkpoint rework: **PASSED**.

| Step | Result |
|------|--------|
| 0 environment | pass: rust 1.93.1, cargo-llvm-cov 0.9.2, wasm32 target, wasm-bindgen 0.2.130, node v26.3.0, trunk 0.21.14 |
| 1 format | pass |
| 2 lint (clippy warnings denied, native and WebAssembly targets) | pass |
| 3 build (workspace, bridge module, viewer shipped and measurement builds) | pass; also checks that the shipped viewer has no `data-draw-count` and no `guard_check` file, that the viewer crate declares no default feature, and that `cargo build --release -p timetravel-cli` builds only the `timetravel` program (the stderr helper is a test target) |
| 4 tests | pass: 212 tests, 0 failed, including the cross-surface agreement check (library, `timetravel`, bridge text entry, compiled bridge in Node) and the real-trap check (`scripts/wasm-guard-check.sh`, 4 of 4 scenarios, see below) |
| 5 coverage | pass: **96.97 %** line coverage, floor 80 %; scope: engine, `EngineApi`, shared contract, decoder |

## Rework after the first checkpoint review

**JSON nesting depth.** Valid JSON nested deeper than 64 levels used to be reported as `not-json`. It is now `limit-exceeded` with the stable limit name `json-nesting-depth` and limit `64` (message "The request is nested more than 64 levels deep.", no field). Depth is the number of objects and arrays open at the same time: the request's top-level object is level 1, each object or array inside another adds 1, scalars add none; 64 levels are accepted and the 65th is refused. The decoder reads the whole document with a small iterative reader before anything recursive runs, so validity and depth are judged for any input without a stack overflow (`serde_json` alone gives up at 128 levels). Invalid JSON is `not-json` at any depth. The check order is: size, UTF-8, JSON validity, depth, repeated keys, root object, version, unknown fields, field shape. Three raw fixtures (`nesting-depth-at-limit`, `nesting-depth-over-limit`, `nesting-depth-invalid-json`) run on the library, the command line tool (exit 2), the bridge text entry and the compiled bridge in Node.

**Failed-start message.** A bridge that could not start now says "The engine could not start in the browser. Reload the page to try again." A trapped call says "The engine failed. Reload the page to try again." (unchanged). The native command line keeps "The engine failed. Try again." for an engine failure.

**Real trap, real failed start.** `scripts/wasm-guard-check.sh` (run by `scripts/check.sh` step 4) builds the viewer's own bridge guard and `ViewerState` for WebAssembly (the test-only example `crates/timetravel-viewer/src/guard_check.rs`, never built by Trunk and never in `dist/`) and runs them in Node against the loader logic the page uses (`bridge-loader-core.js`). A hand-assembled test module executes a real WebAssembly `unreachable`; the check asserts a real `WebAssembly.RuntimeError` is caught, the shared `internal-failure` error with the reload wording is shown, the previous grid, selection (frame 4,800) and viewport are kept, exactly one console line is written, the bridge latches and the module is not called again. Two real failed starts (bytes that are not a module, and a valid module without `handleRequest`) give the failed-start wording and latch.

## Acceptance

| Check | Result |
|-------|--------|
| One-bar request: range 0 to 96,000, ticks at 4,800 (1/5) and 4,000 (1/6), exact positions (AC1.1.1, AC2.1.1, AC3.1.1, AC4.1.1, AC5.1.1) | PASS |
| The command line tool answers the one-bar request, exit 0; a bad request, exit 2 (AC6.1.1) | PASS |
| Library, command line tool, bridge text entry and compiled bridge agree byte for byte (AC6.2.1) | PASS |
| The viewer opens; Update grid shows two bars (AC7.1.1) | PASS (Chrome, Firefox) |
| Ruler, rows 1/2 to 1/6, the 12,000 tick at one position on the 1/2, 1/4, 1/6 rows (AC7.2.1) | PASS (Chrome, Firefox) |
| Three Zoom in presses reach the first beat (AC7.3.1) | PASS (Chrome, Firefox) |
| Frames 4,000 and 4,800 selected independently **by click** (AC7.4.1) | PASS (Chrome, Firefox) |
| Frames 4,000 and 4,800 selected independently **by keyboard** (AC7.4.1) | PASS (Chrome; Firefox with workarounds, see the evidence) |

Browser checks (`node measure/browser-checks.mjs`): **Chrome 158.0.8127.89, 26 of 26 pass, re-run after the rework** (the failed-start and trap lines show the new reload wording; G3 is a real failed start, the server answering 500 for the bridge's `.wasm`). Firefox 160.0 was run before the rework (23 of 26 pass, 3 not run) and **was not re-run**; the three not run are **UNVERIFIED**: AX-15 (focus outline), AX-27/28 (contrast) and AX-29 (1024 px width), which need features headless Firefox lacks. The checks include markup shown literally, the console written only by the bridge guard, a failed start (real and simulated) and a trapped call (simulated in the page) giving `internal-failure` with the grid and selection kept and a latch until reload, the draw count absent from the shipped output, Update grid keeping focus, and a stale answer ignored. The real trap runs in Node, not in a browser page. The viewer is served on `127.0.0.1` only (`lsof`: `127.0.0.1:8080`).

## Measurements

Targets are not gates. Both met.

| Measurement | Target | Result |
|-------------|--------|--------|
| Engine, native, warm p50 / p95 (100 warm-up, 500 measured) | p95 under 50 ms | 0.093 ms / 0.110 ms: met |
| Engine through the bridge, Chrome 158.0.8127.89, p50 / p95 | p95 under 50 ms | 0.215 ms / 0.275 ms: met |
| Engine through the bridge, Firefox 160.0, p50 / p95 | p95 under 50 ms | 0.220 ms / 0.340 ms: met |
| WebAssembly download and initialization (Chrome / Firefox), separate | recorded | 29.350 ms / 17.680 ms |
| Zoom frame rate, three Zoom in presses, Chrome (headless) | about 60 FPS | 77.1 FPS overall (14.3, 14.8, 9.8 ms from press to redraw, one frame each; no dropped frame); 71.5 FPS over 15 presses: met |

## Versions

Rust and Cargo 1.93.1; target `wasm32-unknown-unknown`; llvm-tools for 1.93.1 (LLVM 21.1.8); cargo-llvm-cov 0.9.2; wasm-bindgen 0.2.130 (tool and library); Trunk 0.21.14; Leptos 0.8.23; serde 1.0.229; serde_json 1.0.154; Node v26.3.0; Chrome 158.0.8127.89; Firefox 160.0; Safari 27.2 (installed, not run).

## Unverified

Safari (cannot be driven without `safaridriver --enable`, which needs an administrator's password); the VoiceOver pass; the three Firefox checks AX-15, AX-27/28 and AX-29 (not run, and Firefox was not re-run after the rework); Firefox and Chrome in normal windows (real focus events, keyboard button activation, the display's own refresh rate); a real WebAssembly trap inside a browser page (the trap is real in Node and simulated by a stub in the Chrome page check G2); the viewer's own result conversion in isolation (bounded by an end-to-end Update grid time of 12.8 ms in Chrome).

## Proposals

1. The bridge as its own WebAssembly module, loaded by a small hand-written loader (`bridge-loader.js`, with its logic in `bridge-loader-core.js`). Re-verified: unchanged, Trunk builds the viewer only and copies the separately built bridge module.
2. The latched-failure wording. Changed by the owner's decision: a failed start now also says to reload ("The engine could not start in the browser. Reload the page to try again."); a trap keeps "The engine failed. Reload the page to try again."
3. The `data-draw-count` attribute, in the test and measurement build only. Re-verified by inspection and by `scripts/check.sh` (the shipped output has none, the measurement build does, and the viewer crate has no default feature).
4. The test-only helper program that checks the real standard error (`crates/timetravel-cli/tests/panic_text.rs`). Re-verified: it is a test target and `scripts/check.sh` checks that `cargo build --release -p timetravel-cli` builds only `timetravel`.

`scripts/check.sh` is proposed as the verification command; it is not registered until the owner approves it at this checkpoint.
