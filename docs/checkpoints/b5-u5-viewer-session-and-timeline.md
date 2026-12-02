# B5 checkpoint: u5-viewer-session-and-timeline

The short summary of Bolt 5 (the viewer's session and timeline), kept in the Bolt's squash commit. The full evidence (every figure, the design findings, the unverified list) is in the AI-DLC record of this unit (`checkpoint-evidence.md`). Run on an Apple M1 Pro (10 logical processors), macOS 26.7.3, Rust 1.93.1, Chrome 158.0.8127.89 **headless**, on 2026-12-02. No other platform or browser was run.

## What U5 delivers

- **Viewer logic** (`crates/timetravel-viewer-core`): checked settings (1 to 1,000 bars), numbered updates, up to 12 rows with Add and Remove, a planner that keeps every request within 10,000 estimated positions, eight reusable tiles plus one pinned tile, pointer-anchored zoom, drag pan with clamps, a scrollbar, a zoom floor of 24 px between adjacent frames, and distinct density, unavailable, waiting, over-budget and load-failed rows. U1's keyboard and click behaviour is ported with its tests intact.
- **Engine in a module Web Worker** behind the existing bridge interface, contract `0.1` unchanged: one live request plus one waiting slot, superseded results discarded, the session as the single latch owner (a trap in a superseded call still latches), no watchdog, answers over 8,388,608 UTF-16 code units failing only that request.
- **Row removal and selection** (FR7.9, AC7.2.2 amended): the selection is cleared only when the engine says no remaining row reaches it; when some rows could not be checked it is retained as unverified.
- **Measurement build and Chrome scripts** outside `scripts/check.sh`: `measure/browser-checks.mjs`, `window-latency.mjs`, `frame-rate.mjs`, with a marker check proving the shipped build has none of the measurement names.

## Checks run

`bash scripts/check.sh`: **PASSED** three times on the branch: 5 min 25 s before the independent review, then 6 min 47 s and 6 min 05 s (warm) after its fixes (aim about 5 minutes; baseline on `main` 5 min 19 s). Step 4c: **56 s to 1 min 01 s** (aim 90 s: met). The total aim is missed in the later runs; untouched steps were 5 to 10 % slower too, so part of the gap is machine load.

| Step | First run | Warm run after the review fixes |
|------|------|------|
| 0 environment, 1 format | 1 s, 1 s | 1 s, 0 s |
| 2 lint, 2b lint (engine, `force-wide`) | 4 s, 1 s | 6 s, 1 s |
| 3 build and shipped-build marker checks | 16 s | 20 s |
| 3b dependency confinement, 3c test-data size | 1 s, 1 s | 3 s, 1 s |
| 4 tests | 1 min 24 s | 1 min 35 s |
| 4b tests (engine, `force-wide`) | 50 s | 59 s |
| **4c cross-surface matrix** | **56 s** | **1 min 01 s** |
| 5 coverage | 1 min 50 s | 1 min 58 s |

- `cargo test --workspace --locked`: **711 passed, 0 failed, 10 ignored** (B4: 489 passed); viewer-core 315. Node guard check: **61 of 61 cases**.
- Coverage gate (engine, `EngineApi`, contract, decoder): **97.69 %**, floor 80 %. Viewer-core, reported only: **94.05 %** lines (from the per-file rows).
- **Chrome: 60 of 60 checks passed**, before and after the review fixes. The real WebAssembly trap in the module worker (X4) and a worker start failure (X5) both ran and passed in headless Chrome. Under `trunk serve --offline` the content types are correct and the worker starts.
- **Independent review, iteration 1: NOT-READY** with one major finding: a replaced or cleared waiting Update left its number pending, so pressing Update grid twice or more while the worker was busy could leave the viewer stuck on "Updating ..." with Add, Remove and loading blocked. It is fixed with tests written first. One minor finding (the selection verdict read one tile only) is also fixed.

## Measured (targets, not gates; pre-fix headless Chrome figures the reviewer did not reproduce; native figures kept apart)

These timings were taken at commit `b195010`, before the review fixes, in headless Chrome. The independent reviewer did not reproduce them. They are the builder's measurements.

| Figure | Result |
|--------|--------|
| Typical request, worker round trip p50 / p95 (native engine 0.098 / 0.104 ms) | 15.8 / 16.4 ms |
| Full-budget window (119 bars, 1,554,942 bytes), round trip p50 / p95 (native 5.223 / 5.317 ms) | 9.8 / 10.4 ms |
| First window of the 1,000-bar view (1,531,700 bytes), round trip p50 / p95 (native 5.276 / 6.013 ms) | 18.2 / 19.1 ms |
| Trigger to first visible ticks p95: typical, full-budget, 1,000-bar | 33.1, 50.4, 34.6 ms |
| Worker startup (10 cold loads) p50 / p95 | 54.4 / 81.6 ms |
| Frame rate, four workloads, active interaction | p50 16.7 ms, p95 16.7 to 16.8 ms, 0 frames over 20 ms, 60.0 FPS pooled for all four |
| Memory, full cache (9 tiles) | viewer 32.0 to 32.6 MiB, bridge 7.9 MiB, whole browser peak 884 to 915 MiB (side by side) |

The owner **accepted** these provisional p95 targets at the B5 approval: first visible ticks 100 ms, warm full-budget worker round trip 25 ms, cold worker startup 150 ms, with the existing 50 ms p95 typical-request and 60 FPS targets kept. They are measured targets, not gates, and are based on pre-fix headless Chrome figures that the reviewer did not reproduce.

## Unverified

Safari and VoiceOver; Firefox (module-worker support, AX-15, AX-27/28, AX-29, pointer and wheel); a real trap in a non-Node, non-Chrome engine; Chrome in a normal (non-headless) window; keyboard beyond arrows and Enter and the AC7.2.3 keyboard explanation (U6); the manual walkthrough at about 164 frames.

## Versions

Rust and Cargo 1.93.1; `wasm32-unknown-unknown`; cargo-llvm-cov 0.9.2; wasm-bindgen 0.2.130; Node v26.3.0; Trunk 0.21.14; Chrome 158.0.8127.89; macOS 26.7.3 on Apple M1 Pro.
