# NFR Requirements Questions — u4-cross-surface-checks

Reference: the unit's functional design (`../functional-design/`, rules BR1.1 to BR4.3), the requirements (NFR1 to NFR10), the contract (C4, H7), and what U2 and U3 measured and decided (`../../u2-engine-and-contract/nfr-requirements/`, `../../u3-surfaces/nfr-requirements/`, and the B2 and B3 checkpoint evidence).

U4 changes no engine code, no decoder, no bridge and no viewer. Its product code is the lookup (`RecordedSet`, in the contract crate); everything else is data and checks. So most non-functional targets are inherited and are not asked again:

- Exactness, the contract limits and the 200,000-position limit stay as U2 left them. The 50 ms p95 target for the typical request stays scoped to the library and the bridge; the heavy-case figures stay provisional targets; memory and response size stay measurements; CLI timings stay baselines.
- The lookup is plain safe Rust in the contract crate on `serde` and `serde_json`, which the crate already uses. It needs no new dependency, no file access, no clock and no thread, so it builds for `wasm32-unknown-unknown` and the viewer (U7) can embed the example files. It never panics on any decoded request, and a miss is a plain value.
- Committed test data stays within the agreed aim of about 2 MB (472 KB today; twelve new files of at most about 60 KB each add well under 1 MB). The size is enforced by a test and by step 3c.
- The 80% engine-scope line-coverage floor (engine, EngineApi, the shared contract and the decoder) covers the lookup, because it lives in the contract crate. The acceptance checks stay required independently of the percentage.
- Nothing is sent over a network and no log is written. The checks start the real program and Node with fixed arguments and no shell; each process wait is bounded (60 s). Text from a fixture is plain text, never run.
- Safari, VoiceOver and the other browser items stay unverified.

Two things are genuinely open.

## Q1. [Architect] How does the run-time check of divisions 24,000 and 24,001 reach the reference model?

Context: functional rule BR3.4 requires that the library, the real program and the compiled bridge each give the answer the independent reference model gives for the one-bar request with divisions 24,000 and 24,001 (96,000 positions, about 25 MB, so it cannot be a committed file). The model lives inside the engine crate's tests (`crates/timetravel-engine/tests/reference_model.rs`) and uses `num-rational`, a test-only dependency of the engine crate. The test that starts the real program and Node lives in the CLI crate, which has no `num-rational` and cannot see the engine's test files. You asked for the model to stay independent of the engine's arithmetic. This was left open in functional design.

- A. Split the check in two, joined by the same request file. In the engine crate, a test computes the model's answer for the request and requires the library's answer to equal it. In the CLI crate, a test requires the real program and the bridge to equal the library's answer for the same request (the library is already the comparison point for the whole matrix). Both read one committed request file (`fixtures/matrix/`), so the three surfaces equal the model through the library. No new dependency, no change to `Cargo.lock`, and the dependency-confinement check (step 3b) is unchanged. The model's 25 MB answer is never written to disk. Each half is one targeted ignored test run by step 4c
- B. Include the model file in the CLI crate's tests with `#[path]` and add `num-rational` as a test-only dependency of the CLI crate, so one test compares all three surfaces with the model directly. This changes `Cargo.lock`, widens the dependency-confinement check to a second crate, and compiles the model twice
- C. Move the model into a new test-only workspace crate that the engine and CLI test targets both use. One model, one comparison, but a larger change: it moves the approved reference model, changes the workspace layout and the coverage scope list, and has to be reviewed again
- X. Other (please specify)

[Answer]: A. Use one committed request for divisions 24,000 and 24,001. The engine test compares the library's full result with the independent reference model. The CLI test compares the real CLI and compiled WebAssembly bridge with the library for that same request. Keep the large expected response out of Git. (2026-12-01T17:30:00Z, **Mode:** chat)

## Q2. [Architect] What should step 4c's running time be held to?

Context: `bash scripts/check.sh` took 4 minutes 53 seconds on `main` after B3, against your aim of about five minutes. Step 4c adds the 821 matrix requests through three surfaces and the 24,000/24,001 request. I measured the real program alone on all 821 requests at about 8 seconds (release build) and 15 seconds (the debug build the tests use), producing about 160 MB of output. The Node bridge runs the whole matrix as one batch, and the 24,000/24,001 request adds one 25 MB answer per surface. The functional design already says that if the command goes over the aim, the slow step is named at the checkpoint with a proposal, and the matrix is not shrunk to make the time.

- A. Expect step 4c to take about 90 seconds or less on the reference MacBook, measured at the first Code Generation run and recorded with the other step times. It is not a gate. If the total passes five minutes, or step 4c is over its expectation, the slowest steps are named at the checkpoint with proposals (for example, running the ordinary tests once instead of in both step 4 and step 5), and nothing is dropped without your decision
- B. Set no expectation for step 4c. Record its time and the total at the checkpoint and propose changes only if the total passes five minutes
- X. Other (please specify)

[Answer]: A. Aim for 90 seconds or less for step 4c and keep about five minutes as the target for the full check. Measure both on the first implementation run. If either target is missed, report the slow steps and propose changes while preserving the full 821-request matrix. (2026-12-01T17:30:00Z, **Mode:** chat)
