# Checkpoint Evidence — u2-engine-and-contract (Bolt 2)

The full evidence for the B2 checkpoint, as of internal checkpoint 5 (plan Steps 1 to 21). Machine: Apple M1 Pro (10 logical processors, 32 GiB), macOS 26.7.3 (25G342), 2026-12-01. Branch `bolt-2-u2-engine-and-contract` from `main` at `17bf5b0`, head `5cecbd5`. The short summary kept in the squash commit is `docs/checkpoints/b2-u2-engine-and-contract.md`.

## 1. The check command

`bash scripts/check.sh` (the verification command the owner approved at B1): **PASSED**. The conductor re-ran it independently after the developers' reports: total 2 min 52 s.

| Step | Name | Time (conductor run) | Result |
|------|------|----------------------|--------|
| 0 | environment | 0 s | rust 1.93.1, cargo-llvm-cov 0.9.2, wasm-bindgen 0.2.130, node v26.3.0, trunk 0.21.14 |
| 1 | format | 0 s | pass |
| 2 | lint | 3 s | pass |
| 2b | lint (engine, `force-wide`) | 0 s | pass (new) |
| 3 | build and shipped-build marker checks | 10 s | pass |
| 3b | dependency confinement | 2 s | pass (new) |
| 3c | test-data size and presence | 0 s | pass (new) |
| 4 | tests | 38 s | pass |
| 4b | tests (engine, `force-wide`) | 57 s | pass, same results as step 4 (new) |
| 5 | coverage | 1 min 02 s | pass: 97.38 % lines |
|   | total | 2 min 52 s | aim: about 5 min |

The developer's own full runs took 3 min 29 s (cold control builds), 3 min 05 s and 3 min 03 s. Per-step times are printed by the script and a table is printed at the end and also when a step fails.

Changed steps to report to the owner (the design says any change to the command's steps is reported at the checkpoint): 2b, 3b, 3c and 4b are new; step 3 now also runs the marker checks and builds two control binaries in their own target directories; every step prints its time.

| What each new check does | How it was seen to fail |
|--------------------------|-------------------------|
| 2b, 4b: the Clippy run and the engine suite with `--features force-wide` | Run as separate invocations; the same suite passes on both paths |
| 3, marker: `TT_FORCE_WIDE_MARKER` must be absent from the shipped command line tool, the release bridge `.wasm` and `dist/viewer`'s bridge, and present in two control builds (`target/marker-cli`, `target/marker-bridge`) built with `--features timetravel-engine/force-wide`; the shipped builds must also list the engine with no features | The marker is found in both control binaries and not in the three shipped outputs; the script fails if a control lacks the marker |
| 3b, confinement: `num_bigint`, `num_integer`, `num_traits` and `num_rational` appear only in `crates/timetravel-engine/src/exact_wide.rs` (and in no `pub` item); `cargo tree -e normal` for the engine, the command line tool and the bridge on wasm32 shows `num-bigint` 0.5.1 only through the engine and no `num-rational`; the inverted `cargo tree -p timetravel-engine -e normal,dev -i num-bigint@0.4` shows 0.4.8 only beneath `num-rational`; the contract's tree has only `serde` and `serde_json` | Widening the source search to `tests/` finds two more files; `-e normal,dev` shows `num-rational` and 0.4.8 beside 0.5.1; a bare `-i num-bigint` is ambiguous, so the script pins `@0.5.1` and `@0.4` |
| 3c, data: the five required data files exist and are non-empty; `fixtures/` plus non-`.rs` files under `crates/*/tests/` is at most 2,000,000 bytes | The measured 472,139 bytes would fail a 100,000-byte limit by the same comparison |

The gates were exercised through their command logic on real wrong inputs; the step-naming failure path of `run_step` was not triggered with a real failure.

## 2. Tests and coverage

`cargo test --workspace --locked`: 407 passed, 0 failed, 1 ignored (`regenerate_matrix_files`, on purpose). `cargo test -p timetravel-engine --features force-wide --locked`: all pass. Both Clippy commands pass with `-D warnings`; `cargo fmt --all --check` is clean. Line coverage on the engine, `EngineApi`, the shared contract and the decoder: **97.38 %** (decoder 97.81 %, `api.rs` 92.97 %, `exact.rs` 98.12 %, `exact_wide.rs` 100 %, `generator.rs` 97.52 %, `range.rs` 99.16 %, `timeline.rs` 96.69 %, `messages.rs` 99.35 %); floor 80 %. The counts per file are in `code-summary.md`.

The exact-value entry condition carried from U1 is met: the tests in `crates/timetravel-engine/tests/exact.rs` show that a wide intermediate which reduces to a result within `2^127 − 1` is kept, a reduced result beyond the bound is refused as `unrepresentable-value`, results exactly at the bound are kept and one beyond refused, and a 6,000-pair property test agrees with an independent `BigRational` model; the same file passes with the wide path forced.

## 3. Compatibility with U1 (the owner's request)

Procedure (the owner's answer to Q5 and the learnings): the U1 answers were observed on the clean `17bf5b0` build **before** any engine or contract change (`cargo run -p timetravel-measure --bin compat_observe`, commit `c88f138`; the program refuses to run unless the engine and contract crates match `17bf5b0`); the results are in `fixtures/compat/`. The test `crates/timetravel-engine/tests/compat.rs` regenerates the variants (6,648) and compares U2's answer with the observed answer for the variant's group.

| Group | Answer digest (SHA-256) | Variants that reduce to it |
|-------|-------------------------|----------------------------|
| one bar, rounding omitted | `e2d29f0002710c678fa438f68aa5c020d0c4daead143d1468cbfe38ebbd075a4` | 1,668 variants in the group |
| one bar, `nearest` | `452a8384083ef2191c6e13cfceb1a3ee4a69ae9ee5d7395dcce74c052790e691` | 1,668 |
| two bars, rounding omitted | `98073ad74899541b1476f601ff0dda49a9d25e9b0128e3c92a6a254bf1f66df7` | 1,656 |
| two bars, `nearest` | `4c04d4f327506a70f3094a1608edf62afe62a46ce725c690eda6c448c733754f` | 1,656 |

- **U1's success fixtures return identical results.** All four group answers match the observed U1 digests byte for byte, and the four success fixtures in `fixtures/grid/` are frozen by `fixtures/compat/frozen-fixtures.sha256` and verified unchanged.
- **Every accepted variant reduces to its group.** 5,956 of the 6,648 variants are grid results, and each gets exactly its group's answer (28 tempo spellings of 120 within the 6+6 digit limits, exhaustively; `dotted` omitted and `false`; division order and repeats; 64 division entries accepted).
- **The limit regressions pass.** Tempo `0000000120` and the 65-entry division list (reducing to {5, 6}) are still `limit-exceeded` (`tempo-whole-digits` and `divisions-per-request`), and the three nesting-depth fixtures are byte-identical and give the same errors.
- **Only intended differences.** 356 variants that U1 refused as `not-yet-supported` differ, because U2 never returns that code: a different tempo, sample rate or bar count now gives a grid result; `frameRounding` other than `nearest` gives `invalid-field` (`allowed-value`); malformed tempo text gives `tempo-text`. All other refusals keep their observed outcome class. The three U1 raw cases that recorded a superseded outcome were replaced on purpose: `not-yet-supported-tempo-121` (now a grid result; the raw case became `invalid-tempo-text-abc`), `not-yet-supported-frame-rounding-floor` (renamed `frame-rounding-floor`, now `invalid-field` `allowed-value` on `frameRounding`) and `large-integer-sample-rate` (now `limit-exceeded` `sample-rate`).
- The independent reference model (`BigRational`, sharing no code with the engine) agrees with the engine over 18 worked examples, the 400-case NFR2 matrix (five sample rates, ten tempos, two places in the timeline, four meters) and 400 seeded requests (seed `0x475249444d415452`). No engine bug was found by any of the reference-model, matrix, no-panic or compatibility tests.

## 4. Shared cases for U3 and U4

`fixtures/matrix/requests.jsonl` holds 821 requests (178,342 bytes): 18 worked examples, 400 NFR2 matrix cases, 400 seeded requests and 3 deliberately refused ones; `manifest.json` (2,511 bytes) records the generation command and seed. Expected outputs are not stored (U3 and U4 compare the three surfaces byte for byte; the reference model generates expected values in U2's tests). A test fails if the committed file differs from the regenerated one. Committed test data: `fixtures/compat` plus `fixtures/matrix` is 380 KB and all of `fixtures/` is 472 KB (limit about 2,000,000 bytes).

## 5. New dependencies

Recorded from crates.io on 2026-12-01 and `Cargo.lock` (committed). Licences checked by hand; no audit tool added.

| Crate | Version | Licence | Released | Where |
|-------|---------|---------|----------|-------|
| `num-bigint` | 0.5.1 | MIT OR Apache-2.0 | 2026-07-05 | engine, normal; used only in `exact_wide.rs` |
| `num-integer` | 0.1.47 | MIT OR Apache-2.0 | 2026-08-12 | engine, normal (through `num-bigint`) |
| `num-traits` | 0.2.19 | MIT OR Apache-2.0 | 2024-05-03 | engine, normal (through `num-bigint`) |
| `autocfg` | 1.5.1 | Apache-2.0 OR MIT | 2026-05-22 | build dependency of `num-traits` and `num-integer` |
| `num-rational` | 0.4.2 | MIT OR Apache-2.0 | 2024-05-08 | engine, development only (reference model) |
| `num-bigint` (second) | 0.4.8 | MIT OR Apache-2.0 | 2026-07-05 | development only, beneath `num-rational` |

`num-bigint` 0.5.1 builds for `wasm32-unknown-unknown` (the bridge builds and the Node agreement check passes). The shipped command line tool and the bridge contain no forced-wide marker.

## 6. Measurements (a target, never a gate)

Apple M1 Pro, macOS 26.7.3, Rust 1.93.1 release builds. Native: `cargo build --release -p timetravel-measure`, then `/usr/bin/time -l target/release/timetravel-measure --case <a,c,d,e,f,g>` and again with `--once` for the single-request peak; case b with `--features force-wide --target-dir target/measure-native-wide`. Bridge: `bash scripts/build-bridge-module.sh` and `bash scripts/measure-bridge-wide.sh` (the forced-wide bridge, built into `target/bridge-measure/` with `--features timetravel-engine/force-wide` and no manifest feature), then `node measure/page-report.mjs --cases a,b,c,d,e,f,g` for headless Chrome 158.0.8127.89 and the same with `--browser firefox` for Firefox 160.0. Warm p50 and p95: 100 warm-up and 500 measured runs for cases a and b, 10 and 50 for c to f, 20 and 100 for g. Native time is decode, `EngineApi` and serialise; bridge time adds the copy across the WebAssembly boundary and `JSON.parse` in the page.

| Case | Response | Native p50 / p95 | Chrome bridge p50 / p95 | Firefox bridge p50 / p95 | Wasm linear memory | Native peak, one request |
|------|----------|------------------|-------------------------|--------------------------|--------------------|--------------------------|
| a typical (two bars) | 25,305 B | 0.098 / 0.101 ms | 0.225 / 0.250 ms | 0.220 / 0.300 ms | 1.2 MiB | 2 MiB |
| b typical, wide path forced | 25,305 B | 0.147 / 0.160 ms | 0.290 / 0.310 ms | 0.280 / 0.360 ms | 1.2 MiB | 2 MiB |
| c 200,000 positions, 1 bar, 192 kHz | 54,458,095 B | 222.8 / 225.6 ms | 573.5 / 579.4 ms | 479.3 / 526.9 ms | 234.6 MiB | 251 MiB |
| d ruler, 10,000 bars of 4/4 | 8,397,510 B | 28.0 / 28.5 ms | 64.6 / 66.6 ms | 71.2 / 77.8 ms | 45.0 MiB | 47 MiB |
| e largest ruler, 10,000 bars of 32/4 (320,000 entries) | 55,403,598 B | 181.8 / 183.7 ms | 383.2 / 389.3 ms | 416.9 / 494.7 ms | 245.6 MiB | 281 MiB |
| f 10,000 bars, division 5 (exactly 200,000 positions) | 59,819,084 B | 200.3 / 204.8 ms | 484.6 / 493.6 ms | 466.2 / 536.7 ms | 243.9 MiB | 273 MiB |
| g refused for size, division 6 (240,000) | 252 B | 2.77 / 2.92 ms | 7.29 / 7.47 ms | 6.86 / 7.58 ms | 9.3 MiB | 10 MiB |

- **The 50 ms p95 target for the typical request is met:** 0.101 ms native, 0.250 ms in Chrome, 0.300 ms in Firefox.
- **Wasm linear memory** is the instance's memory after the runs (one fresh page and instance per case). **Whole-browser memory** (process-tree resident set, peak while the case ran) is reported apart: Chrome 0.96 GiB for case a and 1.8 to 1.9 GiB for c, e and f (0.6 to 0.7 GiB idle); Firefox 2.0 GiB for case a and 3.2 to 3.4 GiB for c, e and f (about 1.2 GiB idle). A native timing process that repeats a heavy case 60 times keeps 3.4 to 3.9 GiB resident because the macOS allocator keeps freed pages; one request needs the figure in the last column.
- **Wasm start-up:** 6.5 to 12.9 ms in Chrome and 11.9 to 15.8 ms in Firefox, reported apart from request figures.
- **The wide path costs about 1.5× on the typical request** (0.098 to 0.147 ms native) and keeps the same bytes.
- **Proposed numeric targets for the heavy cases (for the owner; roughly twice today's baseline; not gates).** Native p95: c, e, f at most 500 ms; d at most 60 ms; g at most 10 ms; b at most 1 ms. Chrome bridge p95: c, e, f at most 1,000 ms; d at most 150 ms; g at most 20 ms; b at most 2 ms. Wasm memory at most 400 MiB, native single-request peak at most 400 MiB, response at most 64 MB.
- **Size finding (NFR3.16).** The contract's own limits allow results of 54 to 60 MB of text (about 270 to 300 bytes per position) and a 55 MB ruler. U2 adds no limit; it records the figures, publishes them as expected sizes (contract summary and README) and proposes the fix for the owner's decision: the viewer's bar-count limit N, decided in browser design before B5, and a viewer request that asks for far fewer positions than the limit allows.

Not measured: the viewer's own result conversion (the page times `JSON.parse` in JavaScript, not the viewer's WebAssembly conversion); normal (non-headless) browser windows; Safari.

## 7. Browsers

`node measure/browser-checks.mjs`, rerun on the final tree with the updated checks (E1, C1, the error-line role checks AX-20/21/22/25, AX-27/28 and the E3 and T1 stubs now use tempo `abc`, whose real answer is `invalid-field` with "Tempo must be written as digits with an optional decimal point and digits, such as 120 or 133.3. (invalid-field)"):

| Browser | Version | Result | Not run |
|---------|---------|--------|---------|
| Chrome (headless, DevTools Protocol) | 158.0.8127.89 | 26 of 26 pass | none |
| Firefox (headless, WebDriver BiDi) | 160.0 | 23 of 26 pass, 0 failed | AX-15 (focus outline), AX-27/28 (contrast), AX-29 (1024 px width): headless Firefox cannot show a focus outline and has no colour-scheme or window-size emulation |

Firefox A3 passes, but the keyboard activation of buttons and the timeline focus event are dispatched by hand (as in U1; the check's output says so). **Unverified:** Safari (cannot be driven without `safaridriver --enable`, which needs an administrator's password); VoiceOver (AX-31); the three Firefox checks above; a real WebAssembly trap in a browser engine other than Node's (the trap scenario runs only in Node); normal windows. Firefox on the revised build, listed as unverified at B1, now has a result (23 of 26).

## 8. Files the person owns

`AGENTS.md`, `.vscode/settings.json` and `.gitignore` are unchanged.

## 9. Findings and decisions for the owner

1. **Frame-rounding message.** The wording "Frame rounding must be nearest." replaces the literal BR6.3 template ("must be one of nearest"), which reads badly for a single allowed value. Please confirm.
2. **Numeric targets for the heavy cases** (section 6): approve or adjust.
3. **The 200,000-position limit and the response size.** Results at the limit are 54 to 60 MB and need about 250 MiB of WebAssembly memory. Keep the limit and have the viewer ask for far fewer positions (the bar-count limit N is decided in browser design before B5), or lower the limit now (a contract change)?
4. **Layout deviations** (flat `exact_wide.rs`, an inline reference model, flat `measure/` case files, the new `input.rs` module, free-function validators): accepted by the conductor under the autonomy setting, listed here for the owner. The file tools could not create folders; if the planned folders are wanted, they would need to exist first.
5. **Changed steps of `scripts/check.sh`** (section 1).
6. **Edits to the contract summary** outside the new size subsection were already in the working tree before the developers started (the `unavailableSpans` order sentence and the "no sum limit" note from Functional Design); the size subsection is the only addition made in Code Generation, apart from the reworded "Where each limit is tested" paragraph (review note R-01).

## 10. The owner's decisions at the B2 checkpoint (2026-12-01)

The owner approved B2 (squash-merge into `main`, run `bash scripts/check.sh` on the merged commit, then proceed to U3) and decided the five items above:

1. **Wording:** keep "Frame rounding must be nearest."
2. **Performance:** the proposed heavy-case latency figures are **provisional targets** for the named benchmarks (cases b, c, d, e, f and g of section 6) on the reference MacBook (Apple M1 Pro); they are not merge gates. Memory and response size stay **measurements** for now. Native peak memory, WebAssembly linear memory and whole-browser memory are reported separately.
3. **Contract limits:** keep the 200,000-position limit. A 54 to 60 MB response is too large for routine viewer interaction; in B5 the viewer is designed to request bounded windows and fetch finer detail on demand, and N and the viewer's request budget are set there.
4. **Verification:** the `scripts/check.sh` changes (steps 2b, 3b, 3c, 4b, step 3's marker checks, per-step times) are accepted; it stays the registered local verification command.
5. **Layout:** the layout deviations are accepted and recorded here: the wide path is the flat file `src/exact_wide.rs` (a `#[path]` child of `exact`) instead of `src/exact/wide.rs`; the reference model is inline modules of `tests/reference_model.rs` instead of `tests/reference/`; the measurement case files sit directly in `measure/` instead of `measure/cases/`; the engine gained the module `input.rs`; the timeline and range checks are free functions instead of a constructor that returns the failure.

Carried forward (still unverified): Safari, VoiceOver, the three outstanding Firefox checks (AX-15, AX-27/28, AX-29), a real trap in a browser engine other than Node's, and normal (non-headless) browser windows. Also carried: later Bolts should commit the failing test before the behaviour for the engine and contract layers so the order shows in the history (review note R-03).
