# NFR Requirements Questions — u2-engine-and-contract

Reference: the Functional Design of this unit (`../functional-design/rules.md`, `functional-spec.md`), the requirements' NFR1 to NFR10 (`../../../inception/requirements-analysis/requirements.md`), the contract (`../../../inception/contract-design/contract-summary.md`) and U1's NFR decisions (`../../u1-walking-skeleton/nfr-requirements/`).

Settled already, so not asked again: exact arithmetic with no floating point (NFR1); identical results on every surface (NFR2, NFR10); the typical request under 50 ms at the 95th percentile and the 60 FPS viewer target as separate measured targets, not merge gates (NFR3, NFR4); 80% engine line coverage as a pre-merge requirement, measured on the engine, `EngineApi`, the contract and the decoder; open-source and free tools only (NFR9); local only, no accounts or network at run time; no unsafe Rust in the engine and contract crates; no telemetry; structured errors for every failure; the 200,000-position, 10,000-bar, 64-division, tempo-digit and 1 MiB limits; U1's four success fixtures, both limit regressions and the nesting-depth fixtures as U2 test dependencies; the intermediate-arithmetic test (a wide intermediate that reduces to a valid result is kept, a reduced result beyond `2^127 − 1` is refused); the big-integer crate is confined to the exact-arithmetic module and chosen here.

## Q1. [Architect] Which big-integer crate does the exact-arithmetic module use for intermediates that do not fit 128 bits?

Context: the fallback only runs when the checked 128-bit step overflows (never for ordinary requests). The crate must be open source, maintained, permissively licensed, and build for the WebAssembly target. I looked up the candidates on crates.io today (2026-12-01):

| Crate | Version (released) | Licence | Rust needed | Notes |
|-------|--------------------|---------|-------------|-------|
| `num-bigint` | 0.5.1 (2026-07-05) | MIT or Apache-2.0 | 1.60 | Arbitrary size, so no hidden width limit. About 800 million downloads. Pulls in `num-integer` and `num-traits` (same maintainers), which supply the greatest-common-divisor routine. Uses the heap, but only on the fallback path |
| `bnum` | 0.14.4 (2026-03-24) | MIT or Apache-2.0 | 1.87 | Fixed-width 256-bit integers, no dependencies, no heap. We would write our own greatest-common-divisor. About 26 million downloads |
| `ruint` | 1.21.1 (2026-10-23) | MIT | 1.90 | Fixed-width, one small macro dependency. Aimed at blockchain code; has a greatest-common-divisor routine. About 37 million downloads |
| `crypto-bigint` | 0.7.11 (2026-11-08) | Apache-2.0 or MIT | 1.87 | Built for constant-time cryptography, which this does not need |

The project's Rust is 1.93.1, so all of these build.

- A. `num-bigint` (with `num-integer` and `num-traits`). Simplest, most widely used, no width limit to reason about (the widest intermediate here is under 256 bits, but nothing depends on that). Small cost only when the fallback runs. Recommended
- B. `bnum` (256-bit, no dependencies, no heap). Fastest fallback and fewest dependencies, but we write and test our own greatest-common-divisor, and 256 bits must be shown to be enough for every intermediate
- C. `ruint`. Similar to `bnum` with more dependencies and a newer Rust requirement
- X. Other (please specify)

[Answer]: A. Use `num-bigint` 0.5.1 for wide intermediates. Keep the checked 128-bit fast path and confine the fallback to exact arithmetic. Verify the pinned dependency on both the native and WebAssembly builds, then apply the contract bound to the reduced result. (2026-12-01T11:03:39Z, **Mode:** chat)

## Q2. [Quality] What speed expectations does U2 add for requests larger than the typical one?

Context: NFR3 already sets under 50 ms at the 95th percentile for the typical two-bar request, as a measured target. U2 allows far larger requests (up to 200,000 positions, up to 10,000 bars in the ruler) and adds a refusal path. We have no measurements for them yet; U1's measurements were a baseline for the first request only.

- A. Record baselines at the U2 checkpoint, as in U1, for these cases through the native library and the initialized WebAssembly bridge: the typical request; the same with the wide-arithmetic fallback forced; a request that produces about 200,000 positions; the 10,000-bar ruler with no divisions; and a request that is refused for size (to show the refusal is fast). Keep 50 ms at the 95th percentile for the typical request. Propose numeric targets for the heavier cases from the baselines, for your approval at the checkpoint. Nothing new becomes a merge gate. Recommended
- B. Set numeric targets now (for example refusal under 20 ms and the 200,000-position request under 500 ms at the 95th percentile), as measured targets and not gates, and adjust if the measurements disagree
- C. Only the existing typical-request target; do not measure the heavier cases
- X. Other (please specify)

[Answer]: A. Measure warm p95 natively and through the initialized bridge, including result conversion. Keep under 50 ms p95 as the target for the typical request. Also measure the fallback using a test-only harness, a 200,000-position result, a 10,000-bar ruler without subdivisions, and a request rejected for size. Set any new targets after reviewing the baseline. (2026-12-01T11:03:39Z, **Mode:** chat)

## Q3. [Quality] How do we treat the size of the largest answers (response bytes and memory)?

Context: the contract limits what a request may ask for, but an accepted request can still produce a large answer. A 200,000-position result or a 10,000-bar ruler is made of a few hundred thousand small objects and can run to tens of megabytes of JSON text; the browser bridge holds the request, the result and the converted copy in WebAssembly memory at once. The contract limits cannot change in this Bolt.

- A. Measure and record, at the checkpoint, the response size and the peak memory of the largest accepted requests (200,000 positions; 10,000 bars with no divisions; both together) natively and through the bridge. Document those figures in the contract notes and the README as expected sizes. Do not add a new limit. If a figure looks unsafe for the browser, propose a fix (for example a smaller viewer bar limit N, which is decided in browser design) for your decision. Recommended
- B. Also add an automated test that fails if the largest accepted request exceeds a stated memory ceiling (for example 1 GiB native). Stronger, but the ceiling is a guess today and a test on memory is machine dependent
- C. Do not measure; the limits are enough
- X. Other (please specify)

[Answer]: A. Record encoded response bytes and peak native process memory. Report WebAssembly linear memory separately from whole-browser memory. Include a combined maximum-size case: 10,000 bars in 4/4 at 120 quarter-note BPM and 48 kHz, with division 5, yields exactly 200,000 positions. The same request with division 6 exercises size rejection. Keep the contract limits unchanged. (2026-12-01T11:03:39Z, **Mode:** chat)

## Q4. [Quality] How do we test the tested range and the general engine (NFR2 and the exact-value rules)?

Context: NFR2 asks for identical results at sample rates 44.1, 48, 88.2, 96 and 192 kHz, tempos from 20 to 400 BPM including fractional ones, near the origin and hundreds of bars in, and for 4/4, 3/4, 6/8 grouped 3+3 with a dotted-quarter tempo, and 7/8 grouped 2+2+3. U1 handed this to U2 and U4. The engine's own results can only be checked against something independent of the engine.

- A. A test-only reference model written separately from the engine, using exact rational arithmetic from a test dependency (`num-rational`, from the same maintainers as `num-bigint`, used only in tests), compared with the engine over the NFR2 matrix plus a seeded, reproducible set of generated requests, together with the worked examples in the Functional Design. The U3 and U4 Units add the cross-surface comparison of the same matrix. Recommended
- B. The worked examples and a hand-checked table for the NFR2 matrix only. No reference model; fewer dependencies, but the table covers far fewer cases and is only as good as the hand calculation
- C. A reference model using the engine's own arithmetic. Not independent, so it could repeat the engine's mistakes
- X. Other (please specify)

[Answer]: A. Use `num-rational` as a test-only dependency. Write the reference model independently of the engine's arithmetic, range, and subdivision code. Compare the worked examples, the full NFR2 matrix, and a reproducible seeded set. Carry the same cases into U3 and U4 for cross-surface checks. (2026-12-01T11:03:39Z, **Mode:** chat)

## Q5. [DevSecOps] How do we check the new dependency, and is the engine proven not to panic?

Context: until now the engine and contract used only `serde` and `serde_json`. Q1 adds a crate (and perhaps its two helpers), and Q4 adds a test-only one. U1 decided that no dependency-audit tool runs in the pre-merge command and that the check stays local. The engine now runs arbitrary valid and invalid requests, including 64 divisions up to 1,000,000 and ranges up to 10,000 bars.

- A. Pin versions in the committed `Cargo.lock`; record each new crate's version, licence and release date in the tech-stack record; check licences by hand at this stage; keep the pre-merge command as it is. For robustness, add a generated test over a seeded, reproducible set of valid and invalid requests (including every limit and one beyond) that asserts the engine always returns exactly one result or one error and never panics, and require the engine code to avoid `unwrap`, `expect`, indexing that can fail, and unchecked arithmetic (enforced by lint). Recommended
- B. As A, and also add an open-source dependency checker (`cargo-deny`) to `scripts/check.sh` for licences and known advisories. It needs the network for the advisory database, which makes the local command depend on it
- C. Only record the versions and licences; no panic test and no extra lint
- X. Other (please specify)

[Answer]: A. Commit `Cargo.lock`, record new dependency versions, licences, and release dates, and keep `scripts/check.sh` local. Use seeded valid and invalid requests and explicit boundary cases to verify one result or one structured error without a panic. Enforce checked arithmetic and safe access to input-derived data in the engine. (2026-12-01T11:03:39Z, **Mode:** chat)
