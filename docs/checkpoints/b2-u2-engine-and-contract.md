# B2 checkpoint: u2-engine-and-contract

The short summary of Bolt 2 (the complete engine and the complete public contract), kept in the Bolt's squash commit. The full evidence (every report, the compatibility procedure, versions and licences, findings) is in the AI-DLC record of this unit. Run on an Apple M1 Pro (10 logical processors, 32 GiB), macOS 26.7.3, on 2026-12-01.

## What U2 delivers

- The engine answers every valid timeline: any tempo, any counted note with one dot, meters 1/1 to 32/32, beat groupings, sample rates, start bars, bar counts and divisions, with exact positions, shared positions, unavailable spans, the 200,000-position guard (checked before any position is built) and exact arithmetic with a wide fallback (`num-bigint` 0.5.1, named in one engine file). A reduced result beyond 2^127 - 1 is refused as `unrepresentable-value`.
- The contract has its full vocabulary and the fixed field order; `TypedGridRequest` is the typed Rust entry. The first-slice support check and its `not-yet-supported` answers are gone (the codes stay reserved).
- Every request U1 answered gets the same answer (see Compatibility).
- The command line tool and the bridge gain no feature; three superseded U1 raw cases changed their expected outcome (see below).

## Checks run

`bash scripts/check.sh`: **PASSED, 3 min 03 s** (aim about 5 minutes).

| Step | Time | Result |
|------|------|--------|
| 0 environment | 0 s | rust 1.93.1, cargo-llvm-cov 0.9.2, wasm-bindgen 0.2.130, node v26.3.0, trunk 0.21.14 |
| 1 format | 0 s | pass |
| 2 lint, 2b lint (engine, `force-wide`) | 8 s, 0 s | pass |
| 3 build and shipped-build marker checks | 13 s | pass: the shipped command line tool and bridge hold no `TT_FORCE_WIDE_MARKER`; control builds in `target/marker-cli` and `target/marker-bridge` do |
| 3b dependency confinement | 1 s | pass |
| 3c test-data size and presence | 0 s | pass |
| 4 tests | 42 s | pass |
| 4b tests (engine, `force-wide`) | 57 s | pass, same results as step 4 |
| 5 coverage | 61 s | pass: **97.38 %** lines (regions 95.15 %, functions 96.73 %); floor 80 % |

`cargo test --workspace --locked`: **407 passed, 0 failed, 1 ignored** (the ignored test regenerates `fixtures/matrix/` on purpose). `cargo fmt --all --check`: clean.

## Compatibility with U1

U1's answers were recorded once, before any engine or contract change, on `17bf5b0` (`cargo run -p timetravel-measure --bin compat_observe`, results in `fixtures/compat/`). The compatibility test regenerates the variants (6,648) and compares U2's answer with the observed one, keeping `frameRounding` omitted and `nearest` as separate groups; the four success fixtures are frozen by digest and unchanged; both limit regressions (tempo `0000000120`, 65 division entries reducing to {5, 6}) and the three nesting-depth fixtures are unchanged. Three U1 raw cases were superseded on purpose: `not-yet-supported-tempo-121` is now a grid result (the raw case became `invalid-tempo-text-abc`, still invalid), `not-yet-supported-frame-rounding-floor` is now `invalid-field` (rule `allowed-value`, `frameRounding`) and `large-integer-sample-rate` is now `limit-exceeded` (`sample-rate`).

## Measurements (a target, never a gate)

Release builds, Rust 1.93.1, headless Chrome 158.0.8127.89 (Firefox 160.0 beside it). Warm p50 and p95; 100 warm-up and 500 measured runs for cases a and b, 10 and 50 for c to f, 20 and 100 for g. The 50 ms target applies to the typical request (case a): **met**, native p95 0.101 ms, Chrome p95 0.250 ms, Firefox p95 0.300 ms. Every other case is a recorded baseline.

| Case | Encoded response | Native p50 / p95 | Chrome bridge p50 / p95 | Firefox bridge p50 / p95 | Wasm linear memory | Native peak, one request |
|------|------------------|------------------|-------------------------|--------------------------|--------------------|--------------------------|
| a typical request | 25,305 B | 0.098 / 0.101 ms | 0.225 / 0.250 ms | 0.220 / 0.300 ms | 1.2 MiB | 2 MiB |
| b typical, wide path forced | 25,305 B | 0.147 / 0.160 ms | 0.290 / 0.310 ms | 0.280 / 0.360 ms | 1.2 MiB | 2 MiB |
| c 200,000 positions, 1 bar, 192 kHz | 54,458,095 B | 222.8 / 225.6 ms | 573.5 / 579.4 ms | 479.3 / 526.9 ms | 234.6 MiB | 251 MiB |
| d ruler, 10,000 bars of 4/4 | 8,397,510 B | 28.0 / 28.5 ms | 64.6 / 66.6 ms | 71.2 / 77.8 ms | 45.0 MiB | 47 MiB |
| e largest ruler, 10,000 bars of 32/4 | 55,403,598 B | 181.8 / 183.7 ms | 383.2 / 389.3 ms | 416.9 / 494.7 ms | 245.6 MiB | 281 MiB |
| f 10,000 bars, division 5 (200,000 positions) | 59,819,084 B | 200.3 / 204.8 ms | 484.6 / 493.6 ms | 466.2 / 536.7 ms | 243.9 MiB | 273 MiB |
| g refused for size, division 6 | 252 B | 2.77 / 2.92 ms | 7.29 / 7.47 ms | 6.86 / 7.58 ms | 9.3 MiB | 10 MiB |

Whole-browser memory (resident set size of the browser's process tree, peak while the case ran, apart from the Wasm memory above): Chrome 0.96 GiB for case a and 1.8 to 1.9 GiB for c, e and f (0.6 to 0.7 GiB idle); Firefox 2.0 GiB for case a and 3.2 to 3.4 GiB for c, e and f (about 1.2 GiB idle). A native timing process that repeats a heavy case 60 times keeps 3.4 to 3.9 GiB resident (the macOS allocator does not return freed pages at once); a single request needs the "native peak" figure above. Start-up of the Wasm module: 6.5 to 12.9 ms in Chrome, 11.9 to 15.8 ms in Firefox, reported apart from every request figure.

The size follows from the contract's own limits: about 270 to 300 bytes of text per position, so a result at the 200,000-position limit is 54 to 60 MB, and the largest ruler is 55 MB. These figures are written into the contract summary and the README as expected sizes.

## Browsers

`node measure/browser-checks.mjs`, rerun with the updated checks (error cases now use tempo `abc`): **Chrome 158.0.8127.89, 26 of 26 pass; Firefox 160.0, 23 of 26 pass, 3 not run** (AX-15 focus outline, AX-27/28 contrast, AX-29 1024 px width: headless Firefox lacks the features). The measurement runs above also used these two browsers.

## Unverified

Safari (cannot be driven without `safaridriver --enable`, which needs an administrator's password); VoiceOver; the three Firefox checks above; Chrome and Firefox in normal windows; the viewer's own result conversion (the page measures `JSON.parse` in JavaScript, not the viewer's WebAssembly conversion); the viewer with results of the size above (the viewer is unchanged in U2, and its bar bound N belongs to later units).

## Deviations

- The measurement case files sit directly in `measure/` (`cases.txt`, `case-*.json`), not in a `measure/cases/` folder: the file tools could not create the folder and a shell `mkdir` was not permitted.
- Case e uses 32/4 grouped as 32 single beats, as NFR3.4 states (the same 320,000 entries as 32/32).
- `timetravel-measure` gained a test-only `force-wide` feature (forwarded to the engine); it measures only case b when on, and case b only when on. No manifest feature was added to the bridge: `scripts/measure-bridge-wide.sh` uses `--features timetravel-engine/force-wide` with its own target directory `target/bridge-measure/`.

## Versions

Rust and Cargo 1.93.1; `wasm32-unknown-unknown`; cargo-llvm-cov 0.9.2; wasm-bindgen 0.2.130; Trunk 0.21.14; Node v26.3.0; Leptos 0.8.23; serde 1.0.229; serde_json 1.0.154; `num-bigint` 0.5.1 (engine, normal dependency; its `num-integer` 0.1.47 and `num-traits` 0.2.19); `num-rational` 0.4.2 with a second `num-bigint` 0.4.8 (engine dev dependency, reference model only); Chrome 158.0.8127.89; Firefox 160.0.
