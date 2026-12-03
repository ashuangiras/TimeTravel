# Unit Test Instructions — u7-viewer-recorded-mode

The exact commands that verify U7, in the order they matter. All run from the repository root on the verified platform (Apple-silicon macOS, Rust 1.93.1, Node 22 or later, current headless Chrome for the browser checks only). U7 adds a separately built, developer-only variant, so the new tests run under the Cargo feature `recorded`, which `scripts/check.sh` does not compile; **a `check.sh` pass says nothing about U7's feature-gated tests**, so `check.sh` and `check-recorded.sh` are reported separately.

## Commands

| Purpose | Command | Expect |
|---------|---------|--------|
| **The unit-scoped test command** (the new native tests and the existing suites of the two viewer crates, feature on) | `cargo test --locked -p timetravel-viewer-core -p timetravel-viewer --features recorded` | All pass: the name rule and its shared cases, the rendering boundary, the four miss handlers, `used`, the selection's source, the banner and message texts, the encoded answers for every fixture, the broken-set state, the embedded list; the existing tests unchanged |
| The existing suites with the feature off | `cargo test --workspace --locked` | All pass (906 passed, 11 ignored on `main`); unchanged by this unit (the one edit is the two read-model test implementors) |
| Format and lint, feature off and on | `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo clippy -p timetravel-viewer-core -p timetravel-viewer --all-targets --locked --features recorded -- -D warnings` | No change and no warnings |
| Node tests | `node --test measure/make-fixture.test.mjs measure/delivery-smoke.test.mjs measure/contrast.test.mjs` (and the test files of `browser-checks.mjs`'s guard and `recorded-checks.mjs`'s pure logic) | All pass, including the 14 existing smoke tests |
| Shell tests | `bash scripts/test-check-shipped-markers.sh` and the pure cases of `check-recorded.sh` | A planted marker or fixture name fails naming both; an empty list, an unreadable directory or fewer than 18 names fail; a clean copy passes; usage error exit 2; stale `dist/viewer` and missing Chrome handled |
| **The one pre-merge command** | `bash scripts/check.sh` | `check: PASSED`; its steps unchanged apart from the marker-check call; `scripts/tool-versions.env` unchanged; aim about five minutes (B7: 6 min 34 s and 7 min 16 s); run with a stated limit |
| The shipped-viewer Chrome checks | `node measure/browser-checks.mjs` | 96 of 96, unchanged; limit 20 minutes (`--max-minutes`) |
| Frame rate (measured, not a gate) | `node measure/frame-rate.mjs` | Five workloads once, beside B7 (60.0 FPS, p95 16.7 to 16.8 ms); labelled a headless-Chrome measurement the reviewer did not reproduce |
| Shipped wasm size | `ls -l dist/viewer/*_bg.wasm` | Beside 1,267,498 bytes with the difference explained; not a gate |
| No engine change | `git diff --stat main..HEAD` over `crates/timetravel-engine`, `crates/timetravel-bridge` and the `bridge-*.js` files | Empty |
| **The recorded checkpoint command** | `bash scripts/check-recorded.sh` | Every step passes with the browser steps run; steps against the ten-minute aim, coverage time on its own line, the full elapsed time; a report under `target/check-recorded/`; exit 0 (3 if Chrome is missing: browser steps not run) |
| **The delivery check on the candidate** | `scripts/verify-clean-checkout.sh <candidate commit>`, no omit option | **Full run: yes**; the report path recorded |
| **Post-merge, on the exact merged `main` commit** (after the owner's approval) | `bash scripts/check.sh`; `bash scripts/check-recorded.sh`; `scripts/verify-clean-checkout.sh <merged commit>` with no omit option | All three pass; a delivery run that is not a full pass means `main` is not accepted |

## Expected tests (standard strategy)

A planning figure, not a gate: AC6.3.1, AC6.3.2, the NFR requirements and the owner's decisions are the gates.

| Area | Where | Estimated | What it proves |
|------|-------|-----------|----------------|
| The name rule and the rendering boundary (kept apart) | `crates/timetravel-viewer/` (`name_rule`, `tests/`), `timetravel-viewer-core` | 25 | Valid and invalid names (markup characters fail validation); markup-like strings pass unchanged through every builder; no `inner_html` |
| The miss answer, handlers, `used`, sources, banner, inspector line | `timetravel-viewer-core` tests | 55 | X1 to X4, X7, pin versus membership misses (apart), S2, S3, B1 to B3, I1, I2, texts character by character |
| Fixtures and the answer | `timetravel-viewer` tests | 20 | The encoded answer for every fixture, the viewer fixtures against the engine, the embedded list, the broken set, `extra_dir`, determinism |
| Node tests | `measure/*.test.mjs` | 40 | `make-fixture.mjs`, the smoke's options, the contrast helper, the guard, the checks' pure logic |
| Chrome checks | `measure/recorded-checks.mjs` | 40 | No engine on hits and misses, live-versus-recorded equality, misses, banner words and contrast, labels and retention, multi-fixture, broken set, delayed and failed loader on the plain address, requests and storage |
| Shell cases | `scripts/test-check-shipped-markers.sh` and the script's pure cases | 10 | The marker proof and the command's early failures |
| Earlier checks | `check.sh`, the 96 Chrome checks, the delivery check | unchanged | U7 changes no live behaviour |

## Test configuration

No new test crate, runner or dependency. The new native tests run under the feature `recorded`; the multi-fixture responses are generated at test time (an ignored helper writes the exact request texts under `target/recorded-test/`, `measure/make-fixture.mjs` makes the files, the test variant is built with `TT_RECORDED_EXTRA_DIR`) and never committed. The shared name cases are in `crates/timetravel-viewer/tests/name-cases.txt`, read by the Rust and Node tests. The 80% line-coverage floor is scoped as the team said (the engine, `EngineApi`, the contract and the decoder) and is unchanged; the coverage of the viewer crates with the feature on is reported last by `check-recorded.sh`, not gated.

## Not run by the commands

Safari, VoiceOver and every other screen reader, Firefox after B2 (including AX-15, AX-27/28 and AX-29, module-worker support, keyboard, pointer and wheel), a real trap outside headless Chrome and Node, normal non-headless windows, the 164-frame manual walkthrough, and any system other than Apple-silicon macOS stay **unverified** until run. The recorded checks run in headless Chrome only.
