# Contract 0.2 checkpoint: operations (`resolve`, `reexpress`) and the 0.1 compatibility checks

The short summary of the contract 0.2 work, kept in its squash commit. The full evidence is in the AI-DLC record of this intent (`261204-contract-0-2-operations`). Run on an Apple M1 Pro, macOS 26.7.3, Rust 1.93.1, Node v26.3.0, `wasm-bindgen` 0.2.130, on 2026-12-04, on the branch `contract-0-2-operations` (latest commit `7da38d5` before this documentation step; commit `1e5d6a6` of `main` is where the 0.1 baseline was captured). No other platform was run.

## What 0.2 delivers

- **The operation envelope.** A 0.2 request may name its `operation`: `grid` (the default when left out), `resolve` or `reexpress`. A 0.2 grid request is a 0.1 request with the version `"0.2"`, and its answer is the 0.1 document with `"version":"0.2"`. In a 0.1 request `operation` is an unknown field, even as `"grid"` (D1).
- **`resolve`:** musical coordinates (bar, beat span, fraction) to exact times, answered point by point in request order with repeats kept, each as a grid position, with the divisions that reach it and the grid's own unavailable spans.
- **`reexpress`:** coordinates or frame positions to their exact seconds and to frames at up to eight other sample rates, in the order given.
- **Exact and all or nothing.** Results are never rounded to fit; a point whose reduced output is beyond 2^127 − 1 is `unrepresentable-value` naming the point (D4), while a wide intermediate alone never refuses it (the fixture RS5). A request is answered whole or refused with the first failing item in the documented order (D5). Fractions in a request may be unreduced and must be canonical decimal text (D10); a component written above the bound is refused at its own path (R1); an empty `sampleRates` is `allowed-range` (R3).
- **Three new limits:** `points-per-request` 10,000, `bar-number` 1,010,000, `sample-rates-per-request` 8 (D11). New rules `decimal-text` and `item-form`.
- **The error version (D2).** An error found after the version was identified carries that version; an error found before that carries `"0.1"`. The recorded difference X3 is replaced by this rule; X1, X2 and X4 stay.
- **Shared inverse fixtures (D13):** `fixtures/inverse/`, three files and 20 coordinate-and-time pairs. In 0.2 each pair is resolved on the library, the command line tool and the compiled bridge and must give the pair's time and seconds; a later locate operation must reproduce the same pairs.
- **The entries.** `answer_any_encoded` (what the command line tool and the bridge now call), `answer_any`, `answer_resolve`, `answer_reexpress`, the typed `answer_resolve_typed` and `answer_reexpress_typed`, the `Answer` enum with `encode_answer` and `decode_answer`, and `decode_any_request`. `answer_encoded`, `answer_typed`, `decode_request`, `Outcome` and `encode_outcome` are unchanged, so the viewer compiles untouched.
- **Fixtures:** 36 new files (2 `envelope/`, 8 `resolve/`, 4 `reexpress/`, 3 `inverse/`, 19 new cases in `raw/`) and one changed existing file, `fixtures/raw/version-99-0.json`.
- **Documents:** `docs/wire-reference.md` (versions 0.1 and 0.2, the operations, the new rules, limits and field paths, the error-version rule, computed and measured sizes in separate tables), `docs/api.md` (the new entries and a worked `resolve` and `reexpress` example on the library, the command line tool and the bridge), two new JSON Schema files (`docs/schema/request-0.2.schema.json`, `docs/schema/outcome-0.2.schema.json`; the 0.1 files are unchanged), and the README's compatibility section.

## What is out

`locate`, `quantize`, `offset`, `phase`, `coincidence`, `window` and `count`, and the viewer's migration to 0.2, are left for later releases. GitHub Actions stays out: `scripts/check.sh` is the merge check. No dependency was added.

## Compatibility with 0.1, as the tests record it

- **The record.** `fixtures/compat/outcomes-0-1.tsv` (869 cases: the 821 matrix requests, the 29 raw inputs, the 16 grid and 2 viewer requests and the oversized request) was captured once on the unchanged tree (commit `1e5d6a6`, with the git tree hashes of the four crates' sources in its header), committed by itself as the first commit of the branch (`6219684`) and never rewritten: `git diff 6219684 HEAD -- fixtures/compat/outcomes-0-1.tsv` is empty. Its SHA-256 is `603067c635e1d3881d8d74e793528001cc1e20bf17d9ab67a0be7cd838231f7d`.
- **Legacy requests through the new dispatcher** equal that record, errors by exact text and results by length and SHA-256: the 29 raw inputs, the 16 grid and 2 viewer requests, the oversized, exact-cap and multibyte over-cap requests, on the library (`compat_0_2.rs`), the real command line program and the compiled Wasm bridge (`agreement.rs`), and the 821 matrix requests on all three (the ignored matrix tests of step 4c).
- **The one exception, checked apart:** `version-99-0`, whose supported-version list is now `["0.1","0.2"]` and whose message ends `Supported versions: 0.1, 0.2.` It is the only baseline line whose answer changed (a request that names version `"0.2"` is also answered now where the earlier build refused it, by definition; no baseline line names it), and `git diff --stat` over `fixtures/grid`, `fixtures/viewer`, `fixtures/matrix`, `fixtures/compat/frozen-fixtures.sha256` and `fixtures/raw` shows only that file changed among existing files (plus the 19 added).
- **Replay under 0.2.** The 16 grid, 2 viewer and 821 matrix requests with the version `"0.2"`, with `operation` left out and with `"operation":"grid"`, give the 0.1 answer with only its `version` changed (`"0.2"` where the version was identified, `"0.1"` for an error found before it).
- **`operation` in a 0.1 request** is `unknown-field` on all three surfaces, for the raw case and for each grid request with the field added.
- **Run again while this document was written (this is not the Build and Test run):** `cargo test -p timetravel-engine --locked --test compat_0_2 --test compat`: 7 passed, 1 ignored (the capture) and 19 passed. `cargo test -p timetravel-cli --locked --test agreement`: 23 passed. `cargo test -p timetravel-cli --locked --test matrix -- --ignored`: 10 passed in 71.7 s (step 4c's declared count of 10).
- **Existing suite on the unchanged tree, before any edit:** 915 passed, 0 failed, 11 ignored (7 matrix, 3 reference-model writers and model half, 1 viewer-core timing), summed from the per-target lines.

## The 10,000-point, eight-rate run through the compiled bridge

`measure/batch-wasm.mjs`, in **Node** (not a browser: no browser memory or timing is claimed), the release bridge built from commit `e45b6aa`, run twice with identical sizes. Request generated from valid inputs only (every fraction below 1). The three tables are kept apart on purpose.

**Computed** (from the result schema, with the trailing newline the command line tool adds; the earlier typical figures, 2,958,479 and 13,001,150 bytes, came from a generator that put a fraction of 1 or more on 1,666 of its 10,000 points and are replaced):

| Case | Response | Request |
|------|----------|---------|
| `reexpress`, 10,000 × 8 rates, typical | 13,002,077 bytes | 835,838 bytes |
| `resolve`, 10,000 points, typical | 2,955,143 bytes | 685,791 bytes |

**Measured** (the bridge returns the text without the newline, hence one byte less):

| | `reexpress`, 10,000 × 8 | `resolve`, 10,000 (extra line) |
|---|---|---|
| Succeeded, every point and all 80,000 conversions equal to an independent BigInt recomputation | yes | yes (10,000 points) |
| Request | 835,838 bytes | 685,791 bytes |
| Response | 13,002,076 bytes | 2,955,142 bytes |
| WebAssembly linear memory before, after (the peak) | 1,114,112 B (1.06 MiB), 78,708,736 B (75.06 MiB) | 1,114,112 B, 20,054,016 B (19.13 MiB) |
| Cold call, warm median of five | 129.5 ms, 83.8 ms (maximum 90.5 ms) | 62.9 ms, 40.8 ms |

The Node process's resident memory is a separate figure (152.83 MiB after the cold call, peak 272.03 MiB, which includes the script's own parse and recomputation). No time or memory figure is a gate.

**Inferred, not measured:** about 53 to 70 MiB of WebAssembly memory for the 13 MB `reexpress` response (4.3 to 5.6 times the encoded size measured on the U2 grid cases). **The measurement is above it:** 75.06 MiB is 6.05 times the response. The inference is kept as a labelled estimate, not adjusted, and the 123 to 161 MiB inferred for the 30 MB bound is probably low too.

## Local checks

| Check | Result |
|-------|--------|
| `cargo fmt --all --check`, `clippy` with warnings as errors | Passed (steps 1 and 2 of `check.sh`), measured at commit 1311a65 on 2026-12-05 |
| `cargo test --workspace --locked` | Passed (step 4 of `check.sh`, 3 min 25 s); 2,323 passed in all, 0 failed |
| `bash scripts/check.sh` (format, lint, build, markers, confinement, test-data size, tests, force-wide, matrix, 80% coverage) | Passed at 1311a65: **9 min 03 s** as reported by the script (8 min 58 s at dcaa8ca; the five-minute aim is missed, as in every earlier run, 6 min 24 s to 8 min 33 s). Step 4c (matrix) 1 min 32 s, 10 tests passed; step 4b (force-wide) 1 min 12 s; step 5 coverage 2 min 23 s, 97.58% lines, the 80% floor held. Measured; the run on the exact squash commit is repeated by the clean-checkout check below |
| `bash scripts/check-recorded.sh` (the contract crate changed) | Passed at 1311a65: 4 min 15 s in all; browser checks 13 passed, 0 failed (they replay recorded responses; they are not a run of the rebuilt bridge in the viewer) |
| `bash scripts/verify-clean-checkout.sh <exact squash commit>` | Pending: run on the exact squash commit at merge time; `Full run: yes` is the only accepted result |

Two one-line edits to `scripts/check.sh` came with this work: the declared count of the step 4c tests (7 to 10) and `fixtures/compat/outcomes-0-1.tsv` in the required test data. Test data in use: 775,951 of 2,000,000 bytes (the step 3c formula). The documents' links, anchors and JSON blocks, the Rust examples of `docs/api.md` and the 0.2 schema files were checked once, by one-off scripts under `target/` that are not part of the repository and not run by `check.sh`. The 0.2 schemas were validated once by a one-off script outside `scripts/check.sh` and outside the repository; no validator or CI step is added.

## Not verified

**Browser evidence (not run, unverified for 0.2).** The viewer source is unchanged, but the WebAssembly bridge module it loads changed: it now runs the new dispatcher. The full Chrome viewer suite (`node measure/browser-checks.mjs`) and browser latency were not run for 0.2 and are **UNVERIFIED for 0.2**. The existing clean-delivery smoke (`bash scripts/verify-clean-checkout.sh`) is to be run on the exact squash commit at merge time (pending, see Local checks). Safari, Firefox after B2, screen readers (VoiceOver included), normal non-headless windows, a real trap outside headless Chrome and Node, the 164-frame manual walkthrough and other platforms stay unverified; all earlier browser evidence is headless Chrome 158 only. No browser memory or browser timing is claimed for the 10,000-point run.

**Node evidence (kept apart from the browser evidence).** The cross-surface byte-equality tests (`agreement.rs`, the matrix) and the 10,000-point measurements above ran in Node. They show that the library, the command line tool and the compiled bridge give the same bytes; they are Node evidence, not browser evidence, and do not show that the viewer works with the rebuilt module in Chrome.

GitHub Actions is out of scope.

## Constraints for later releases

This is a constraint, not a measurement. The viewer worker rejects an answer larger than 8,388,608 UTF-16 code units (16 MiB of UTF-16): `MAX_ANSWER_CODE_UNITS` in `crates/timetravel-viewer/bridge-worker-core.js`, checked on the answer's JavaScript string length before it is posted, and the matching `TooLarge` failure documented in `crates/timetravel-viewer-core/src/session.rs`. That cap is below the 13,002,076-character answer to the 10,000-point, eight-rate `reexpress` request measured above, so a future viewer integration of `reexpress` must take the cap into account (for example by requesting fewer points or rates per call). The approved 0.2 limits are unchanged.
