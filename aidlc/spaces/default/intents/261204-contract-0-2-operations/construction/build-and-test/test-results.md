# Test results: TimeTravel contract 0.2

Measured at commit `1311a65` on 2026-12-05 (UTC 07:23 to 07:38), macOS arm64, Rust 1.93.1, Node v26.3.0. Working tree under `crates/`, `scripts/`, `fixtures/`, `docs/`, `measure/` and `README.md` was clean at the start of the run. Node results are Node results; nothing here was run in a browser except the recorded-response browser checks named below.

## Build status

`cargo build --workspace --locked`, the release CLI and the release Wasm bridge build (steps 2 and 3 of `check.sh`). Success.

## Commands and results

| Command | Exit | Result |
|---|---|---|
| `bash scripts/check.sh` | 0 | PASS, script-reported total 9 min 03 s; 2,323 tests passed, 0 failed (repeated runs across steps counted) |
| `bash scripts/check-recorded.sh` | 0 | PASS, 4 min 15 s; browser checks 13 passed, 0 failed, 0 not run (they replay recorded responses in headless Chrome; they do not exercise the rebuilt bridge) |
| `cargo test -p timetravel-engine --locked --test compat` (after the R-02 narrowing, run by the closeout step) | 0 | 19 passed |
| Frozen baseline check: `git diff 6219684 HEAD --stat -- fixtures/compat/outcomes-0-1.tsv` | 0 | empty; SHA-256 `603067c635e1d3881d8d74e793528001cc1e20bf17d9ab67a0be7cd838231f7d` |

`scripts/check.sh` has exactly the two approved one-line edits (`git diff --stat 1e5d6a6 HEAD -- scripts/check.sh`: 2 insertions, 2 deletions).

### check.sh steps

| Step | Result | Duration |
|---|---|---|
| 0 environment | PASS | 0 s |
| 1 format | PASS | 1 s |
| 2 lint | PASS | 9 s |
| 2b lint, force-wide | PASS | 1 s |
| 3 build and shipped-build marker checks | PASS | 17 s |
| 3b dependency confinement | PASS | 2 s |
| 3c test-data size and presence | PASS | 0 s (775,951 of 2,000,000 bytes) |
| 4 tests | PASS | 3 min 25 s |
| 4b tests, force-wide (engine) | PASS | 1 min 12 s |
| 4c cross-surface matrix | PASS | 1 min 32 s (matrix: 10 passed; reference-model half: 1 passed) |
| 5 coverage | PASS | 2 min 23 s |

The new targets ran: engine `operations`, `inverse`, `compat_0_2` and `compat` in steps 4, 4b and 5; contract `operations`, CLI `agreement` and `process` in steps 4 and 5 (4b is engine only, by design).

### Runtime impact

Step 4c: 1 min 28 s and 1 min 32 s in the two full runs at this work's commits, against about 38 s for the seven earlier tests (the three new matrix tests take about 62 to 64 s each when run alone; matrix coverage was not reduced). Whole `check.sh`: 8 min 58 s and 9 min 03 s, against the earlier 6 min 24 s to 8 min 33 s. The five-minute aim is missed, as in every earlier run; it is a measured target, not a gate.

## Coverage

Full-suite run in step 5 (`cargo llvm-cov`, engine, EngineApi, contract, decoder scope): 95.22% regions, 96.06% functions, 97.58% lines. The 80% line floor is met.

## Compatibility with 0.1 (evidence from the tests above)

- The new dispatcher's serialized responses equal the frozen baseline for the 29 raw inputs, the 16 grid and 2 viewer requests and the oversized request on the library, the real CLI process and the compiled Wasm (`compat_0_2`, `agreement`), and for all 821 matrix requests on all three surfaces (`matrix`, step 4c).
- `version-99-0` is checked apart; the unsupported-version baseline set is exactly `{raw/version-99-0}`. It is the only existing fixture file that changed.
- The 0.2 replay, with `operation` omitted and with `"operation":"grid"`, matches the baseline apart from the version, for the 18 light requests and the 821 matrix requests, on all three surfaces.
- A 0.1 request that carries `operation` is refused with `unknown-field` on all three surfaces.
- After the R-02 narrowing, only the single request that names version `"0.2"` may change outcome (refused before, a grid result now); any other case that becomes answered fails the test, and a throwaway mutation that widened the allowance made two tests fail.
- RS5 passes (frame 239,999,760,000,000,000,000, remainder 60,000,000,000,000 / 10,000,000,000,000,000,051); its beyond-bound twin fails at `points[1]` with nothing returned for point 0. All 20 inverse pairs resolve exactly on all three surfaces.

## Wasm batch, 10,000 points by eight rates (Node, not a browser)

Measured by `node measure/batch-wasm.mjs` against a release bridge built from commit `e45b6aa` (no `crates/` change since; the only later `crates/` change is the test file `compat.rs`), run twice with identical sizes. Binary: 375,438 bytes after wasm-bindgen.

| Measured | `reexpress` 10,000 x 8 | `resolve` 10,000 (extra line) |
|---|---|---|
| Succeeded | yes | yes |
| Request bytes | 835,838 | 685,791 |
| Response bytes (UTF-8, no trailing newline) | 13,002,076 | 2,955,142 |
| Results checked | 10,000 points and 80,000 conversions equal to an independent BigInt recomputation | 10,000 points equal |
| WebAssembly linear memory before / after | 1,114,112 B (1.06 MiB) / 78,708,736 B (75.06 MiB) | 1,114,112 B / 20,054,016 B (19.13 MiB) |
| Node process RSS (separate line, never added to linear memory) | 152.83 MiB after the cold call; peak 272.03 MiB (includes the script's own parse) | 89.44 MiB after the cold call; peak 124.94 MiB |
| Cold call / 5 warm calls median, max | 129.5 ms / 83.8 ms, 90.5 ms (no verdict) | 62.9 ms / 40.8 ms, 43.7 ms |

| Computed or inferred (estimates, not measurements) | Value |
|---|---|
| `reexpress` response, valid inputs, counting the CLI's trailing newline | 13,002,077 B |
| `resolve` response, counting the trailing newline | 2,955,143 B |
| Requests | 835,838 B and 685,791 B (match the measurement exactly) |
| Inferred linear memory for the `reexpress` response, before the run | 53.3 to 69.4 MiB (4.3 to 5.6 times the response) |

The measured 75.06 MiB is 6.05 times the response and is above the inferred range; the inference is kept as written and labelled an estimate. The 1-byte size difference is the CLI's trailing newline.

## Target Verification Matrix (final)

See `build-and-test-summary.md`.

## Browser evidence

Not run for 0.2: the Chrome viewer suite (`node measure/browser-checks.mjs`), browser latency, Safari, Firefox, screen readers, normal windows and the 164-frame walkthrough are unverified. The viewer source is unchanged, but the bridge module it loads changed; the Node byte-equality tests above prove the bytes, not the viewer. `check-recorded.sh` replays recorded responses and does not exercise the rebuilt bridge.

## Pending

`bash scripts/verify-clean-checkout.sh <exact squash commit>`, with `Full run: yes`, after the squash merge is approved and made.
