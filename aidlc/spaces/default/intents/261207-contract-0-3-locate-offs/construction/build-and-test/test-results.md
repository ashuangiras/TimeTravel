# Test results: TimeTravel contract 0.3

Measured at commit `6830163009a8eec80ddc9e54832f1ba1a5665521` on 2026-12-07 (UTC 22:45 to 23:10), macOS arm64 (Apple M1 Pro), Rust 1.93.1, Node v26.3.0. Tracked files were clean at the start of the run (the only untracked non-record file is `docs/time-travel-capabilities.md`, kept uncommitted on purpose). Node results are Node results; nothing here was run in a browser except the recorded-response browser checks named below.

## Build status

`cargo build --workspace --locked`, the release CLI and the release Wasm bridge build (step 3 of `check.sh`). Success.

## Commands and results

| Command | Exit | Result |
|---|---|---|
| `cargo llvm-cov clean --workspace`, then `bash scripts/check.sh` | 0 | PASS, script-reported total 14 min 10 s; 2,736 test results passed, 0 failed (repeated runs across steps counted) |
| `bash scripts/check-recorded.sh` | 0 | PASS, 5 min 05 s; browser checks 13 passed, 0 failed, 0 not run (they replay recorded responses in headless Chrome; they do not exercise the rebuilt bridge) |
| `cargo test -p timetravel-cli --locked --test matrix -- --ignored --list` | 0 | lists exactly 12 tests, equal to `MATRIX_TEST_COUNT` (step 4c ran 12 passed, plus the reference model 1 passed) |
| Frozen records, `shasum -a 256` | 0 | unchanged, see below |

`scripts/check.sh` has exactly the two approved one-line edits (`git diff --stat 048b583 HEAD -- scripts/check.sh`: 2 insertions, 2 deletions).

### check.sh steps

| Step | Result | Duration |
|---|---|---|
| 0 environment | PASS | 1 s |
| 1 format | PASS | 1 s |
| 2 lint | PASS | 1 min 38 s |
| 2b lint, force-wide (engine) | PASS | 12 s |
| 3 build and shipped-build marker checks | PASS | 1 min 16 s |
| 3b dependency confinement | PASS | 2 s |
| 3c test-data size and presence | PASS | 0 s (1,047,878 of 2,000,000 bytes) |
| 4 tests | PASS | 5 min 11 s (1,190 passed, 20 ignored) |
| 4b tests, force-wide (engine) | PASS | 1 min 46 s (403 passed, 7 ignored) |
| 4c cross-surface matrix | PASS | 1 min 41 s (matrix 12 passed in 79.6 s; reference model 1 passed in 7.3 s) |
| 5 coverage | PASS | 2 min 22 s (1,130 passed, 20 ignored) |

The new targets ran: engine `timing`, `timing_typed`, `exact`, `inverse`, `reference_model`, `compat_0_3` (13 passed, 1 ignored capture test, which must never be run again) in steps 4, 4b and 5; contract `timing`, CLI `agreement` and `process` in steps 4 and 5 (4b is engine only, by design); the 12 matrix tests in step 4c.

### Runtime impact

Whole `check.sh`: **14 min 10 s at this commit**, against 8 min 55 s at `ccafcd2` and 9 min 03 s at the 0.2 close-out. The five-minute aim is missed, as in every earlier run; it is a measured target, not a gate, and no check was dropped. The increase over the earlier 0.3 run is mostly in step 2 lint (1 min 38 s against 9 s to 17 s earlier), step 3 (1 min 16 s against 17 s) and step 4 (5 min 11 s against 2 min 32 s), the steps that compile; the matrix step itself was unchanged at 1 min 41 s (0.2: 1 min 32 s). The likely cause is a cold build cache after `cargo llvm-cov clean --workspace` and a rebuild after the last commits; this was not isolated with a second run, so it is a hypothesis, not a finding. The matrix has three new replay tests (`operation` omitted and `grid` under 0.3, plus the 0.1 baseline under the new dispatcher); coverage of the matrix was not reduced.

## Coverage

Full-suite run in step 5 (`cargo llvm-cov`, engine, EngineApi, contract, decoder scope): 94.52% regions, 95.86% functions, **97.56% lines** (4,830 lines, 118 missed). The 80% line floor is met and was not lowered. New and changed modules: `timetravel-engine/src/timing.rs` 97.51%, `exact.rs` 96.73%, `api.rs` 95.28%; `timetravel-contract/src/decode.rs` 98.88%, `messages.rs` 99.02%, `request.rs` 96.55%.

## Compatibility evidence (frozen records and specified replays)

This is evidence about the frozen records and the specified replays, not a proof for every possible request.

| Frozen record | SHA-256 | Cases |
|---|---|---|
| `fixtures/compat/outcomes-0-1.tsv` | `603067c635e1d3881d8d74e793528001cc1e20bf17d9ab67a0be7cd838231f7d` | 869 |
| `fixtures/compat/outcomes-0-2.tsv` | `444803b0dfaee1eb824681fad642d96c08451869354e040fc0a954662d403236` | 457 |
| `fixtures/compat/generated-0-2.jsonl` | `0dd68cc508b1e4351d7d65aad12b01165b3ff7d1f429dfeda9d31d2bc365da62` | 400 requests |

- The 0.3 dispatcher answers the 0.1 record and the 0.2 record as recorded (an error by exact text, a result by byte length and SHA-256) on the library, the real CLI process and the compiled Wasm (`compat`, `compat_0_3`, `agreement`, and the matrix for the 821 requests), with one documented exception: `version-99-0`, whose response now lists the supported versions `["0.1","0.2","0.3"]` (envelope version 0.1). It is the only existing fixture file that changed (`git diff --name-status 048b583 HEAD -- fixtures` shows `M fixtures/raw/version-99-0.json` and additions only) and it is checked apart in both baselines. Any still-unsupported version gets the same updated list.
- Replays of the 16 grid, 2 viewer and 821 matrix requests under 0.3, with `operation` omitted and with `"operation":"grid"`, equal the record apart from the `version` field (`0.3` where the version was identified, `0.1` before). The one request excluded from the replay, `raw/operation-not-in-0-2` (it names `locate`), is verified unchanged under 0.2; rewritten to 0.3 it is recognized as `locate` and refused at its first unknown field.
- Version gating: 0.1 naming `locate` or `offset` stays `unknown-field` on `operation`; 0.2 naming either keeps the exact 0.2 `allowed-value` error with the three-name message; 0.3 naming `phase` gets the five-name message. Recognizing the operation is the only 0.3 difference there; a successful 0.3 request still has to pass field validation.
- All 20 inverse pairs located from `time` and from `elapsedSeconds` and resolved back, and both wide-intermediate offset items (span-based and frame-based; both reach bar 1,000,000, span 1, 0/1) agree on Rust, CLI and compiled Wasm. The 41 new fixtures are identical on three surfaces.
- R-02 (item-form message): the new 0.3 `locate` text covers both forms supplied, neither supplied and a remainder without a frame; the 0.1 and 0.2 error texts are unchanged (`compat`, `compat_0_2` and the matrix pass).
- Invalid UTF-8 stays covered on the Rust and CLI byte-input paths; the Wasm text interface cannot receive those raw bytes.

## Wasm batches (Node, not a browser)

Measured by `node measure/batch-wasm-0-3.mjs` against a release bridge built at commit `cabfdad` (two runs by the script author and one by the conductor, identical sizes). The only `crates/` change since is the `locate` item-form message text and its test (`git diff --stat cabfdad HEAD -- crates`: `messages.rs` 1 line, `tests/timing.rs`), which does not touch any success path of these all-success batches, so the figures are not re-measured; this is stated, not assumed away.

| Measured | `locate`, 10,000 times | `offset`, 6,951 items |
|---|---|---|
| Succeeded, results equal to the independent BigInt recomputation | yes | yes |
| Request bytes | 705,674 | 1,048,442 |
| Response bytes (bridge output, no trailing newline) | 6,757,227 | 2,045,064 |
| WebAssembly linear memory before / after | 1.06 / 31.13 MiB | 1.06 / 12.44 MiB |
| Node process RSS peak (separate line, never added to linear memory) | 165.41 MiB | 113.88 MiB |
| One warm call | 85.6 ms | 73.8 ms |

The over-cap `offset` request (6,952 items, 1,048,593 bytes) is refused with `request-bytes`. The `locate` response is 80.6% of the viewer worker's cap of 8,388,608 UTF-16 code units; the `offset` response is 24.4%.

| Estimates and corrections (not measurements) | Original plan or draft | Corrected |
|---|---|---|
| `offset` response, 6,951-item valid batch | 2,045,384 B (from a generator with 1,158 invalid items) | 2,045,065 B with the newline (2,045,064 B from the bridge) |
| Largest encoded `offset` batch under the byte cap | 7,331 items (item of at least 142 B) | 7,435 items accepted, 7,436 refused (shortest item 140 B, unit `bars`); a typical-item batch is 6,951 items |
| Linear memory for the large responses | about 39 MiB and about 12 MiB, inferred from the 0.2 ratio | measured 31.13 MiB and 12.44 MiB (ratios 4.83 and 6.38 times the response) |

A 10,000-item `offset` request can never be encoded under the request byte cap; the 10,000 figure is a theoretical output bound.

## Browser evidence

Not run for 0.3: the Chrome viewer suite (`node measure/browser-checks.mjs`), browser latency, Safari, Firefox, screen readers, normal windows and the 164-frame walkthrough are **unverified**. The viewer source is unchanged; the bridge module it loads changed. The Node byte-equality tests above prove the bytes, not the viewer. `check-recorded.sh` replays recorded responses and does not exercise the rebuilt bridge.

## Schema validation

`docs/schema/request-0.3.schema.json` and `outcome-0.3.schema.json` were checked by a one-off script outside `check.sh`. No validator and no CI step is planned.

## Pending

`bash scripts/verify-clean-checkout.sh <exact squash commit>`, with `Full run: yes`, after the squash merge is approved and made.
