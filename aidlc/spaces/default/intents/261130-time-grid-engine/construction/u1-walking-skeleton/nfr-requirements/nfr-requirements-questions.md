# NFR Requirements Questions — u1-walking-skeleton

Reference: the requirements NFR1 to NFR10 (`../../../inception/requirements-analysis/requirements.md`), the contract (`../../../inception/contract-design/contract-summary.md`), this unit's functional design (`../functional-design/`), the delivery plan's tool list (`../../../inception/delivery-planning/external-dependency-map.md`, item E6: the coverage tool is chosen here) and the team practices (`aidlc/spaces/default/memory/team.md`).

An NFR (non-functional requirement) is a quality the build must have, such as speed, safety or reliability, as opposed to a feature. This is Bolt 1, the walking skeleton, so only what U1 builds is decided here; later units add their own measurements.

Settled already, so not asked again:

- **Targets from the requirements:** under 50 ms at the 95th percentile for the typical request (NFR3) and about 60 frames per second for pan and zoom (NFR4). Both are measured and recorded, and neither blocks a merge.
- **Scale:** the contract's limits (1 MiB request, 10,000 bars, 200,000 positions) are enforced from U2. U1 answers only two small requests, so U1 has no load or growth targets of its own.
- **Platform and cost:** Apple-silicon macOS is the verified platform, delivery is local only, and every required tool is open source (NFR7, NFR9).
- **Quality gates:** one local command, an 80% engine line-coverage floor, clippy warnings failing the check (NFR8).
- **Accessibility:** the keyboard, visible-focus, text-readout and not-by-colour-alone checks (NFR6) are already in U1's functional design and acceptance checks.
- **Exactness and determinism:** exact arithmetic, identical results on every surface, and every failure reported as a specific error (NFR1, NFR2, NFR10) are already rules in the functional design.
- **Machine today:** Rust 1.93.1 and Cargo are installed with rustfmt and clippy; the WebAssembly target, Trunk, `wasm-bindgen` and a coverage tool are not installed yet. Chrome, Firefox and Safari are all installed.

## Q1. [Architect] What does U1 measure, and when?

Context: U1's default viewer request (two bars, 120 BPM, 4/4, 48 kHz, divisions 2 to 6) is exactly the typical request in NFR3, so U1 can take the real speed measurement. NFR4 is about panning and zooming, and U1 has zoom but not panning.

- A. At the checkpoint, record the engine speed of the typical request, both through the native library and through the initialized WebAssembly interface, as repeated warm requests with the 95th-percentile time, and record the viewer's frame rate while zooming from the overview to the first beat. Report it as measured, not as a pass or fail. If a target is missed, record the number and propose a fix. Panning is measured from the Bolt that adds it.
- B. Record only the engine speed at the checkpoint. Measure the viewer's frame rate from the Bolt that adds panning.
- C. Measure nothing in U1; set up all measurements when the viewer is complete.
- X. Other (please specify)

[Answer]: A. At the U1 checkpoint, measure warm p95 request time for the agreed two-bar request through the native library and the initialized WebAssembly bridge, including bridge result conversion. Record the browser frame rate while zooming from the overview to the first beat. This is an early baseline. Keep the 50 ms p95 and 60 FPS targets separate and record any miss with a proposed fix. Measure panning when it arrives. (2026-11-30T21:14:13Z, **Mode:** chat)

## Q2. [Architect] Which open-source tool measures engine line coverage?

Context: the one local command must report line coverage for the engine and fail below 80%. The tool is open source, free, and installed through Cargo, which the project's earlier approval for tool installation covers.

- A. `cargo-llvm-cov`: uses the compiler's own coverage support, works on Apple silicon, and reports line coverage for chosen crates. It needs the `llvm-tools-preview` Rust component and one `cargo install`.
- B. `cargo-tarpaulin`: also open source, but on macOS it is less dependable and may need extra flags.
- C. Skip a dedicated tool and report coverage from the compiler's raw coverage output with our own script. This adds no install but we would maintain the script.
- X. Other (please specify)

[Answer]: A. Use `cargo-llvm-cov` with the required LLVM tools. Record the versions actually used and enforce 80% engine line coverage through the local pre-merge command from U1. (2026-11-30T21:14:13Z, **Mode:** chat)

## Q3. [Architect] How does the engine read the JSON request?

Context: the contract needs a strict reader: reject repeated keys, check number spelling before converting (`1.0` and `1e0` are not whole numbers), keep very large integers as text until the limit check, and enforce the 1 MiB cap. The rest of the exact arithmetic uses checked 128-bit integers, which matches the contract's 2^127 − 1 bound, so no big-number library is needed.

- A. Use the widely used open-source `serde` and `serde_json` libraries for reading and writing, with small custom steps for repeated keys and for keeping number text. This reads standard JSON correctly by construction. The engine core stays free of other libraries.
- B. Write a small strict JSON reader ourselves in the contract part, with no third-party library in the engine or contract. Full control and the smallest WebAssembly file, but we own every JSON edge case, and the reader must be tested heavily.
- C. Use `serde_json` as it comes and handle repeated keys and number spelling by checking the raw text before parsing.
- X. Other (please specify)

[Answer]: A. Use `serde` and `serde_json` with a shared decoding path that rejects duplicate keys, checks integer token spelling, and preserves large integer values until the applicable limit check. Checked 128-bit arithmetic is suitable for the two U1 cases. Before broadening support in U2, test that intermediate calculations preserve exact results whose normalized components fit the contract bound. (2026-11-30T21:14:13Z, **Mode:** chat)

## Q4. [DevSecOps] What safety rules does U1 set for handling untrusted input and for the local server?

Context: the request is untrusted text, but everything runs locally with no accounts, no data stored and no network at run time. The risks are crashes or overflow on hostile input, the viewer showing engine text as markup, and the local server being reachable from other machines.

- A. Forbid unsafe Rust in the engine and contract parts. Show engine and error text in the viewer only as plain text, never as HTML. Serve the viewer on the local address only (127.0.0.1). Do not read or write files, make network calls or keep data at run time. Do not add a dependency-audit tool to the pre-merge command.
- B. As A, and also run the open-source `cargo audit` once at each checkpoint and record any advisory found (it needs the network to fetch its advisory list, so it stays outside the pre-merge command).
- C. As A, and add `cargo audit` to the pre-merge command so the check fails on any advisory (the command would then need the network).
- X. Other (please specify)

[Answer]: A. Forbid unsafe Rust in the engine and contract crates. Render engine messages as plain text and bind the local viewer server to `127.0.0.1`. Grid processing stays in memory with no persistence or outbound calls. Keep the pre-merge check local. (2026-11-30T21:14:13Z, **Mode:** chat)

## Q5. [Architect] How are failures and internal problems made visible, and is anything logged?

Context: the contract says exit code 1 is an internal failure, and WebAssembly start-up failure is reported as `internal-failure` in the shared error shape. A Rust program that panics would normally exit with code 101 and plain text, which is not in the contract. The requirements say success leaves standard error empty and nothing is silent.

- A. No logging and no telemetry anywhere. The command line tool turns any unexpected internal problem (including a panic) into one structured `internal-failure` error on standard error with exit code 1. The engine is tested so that arbitrary, truncated or oversized input never causes a panic. In the viewer, a panic or failed WebAssembly start shows the `internal-failure` message in the status line and writes the detail to the browser console only.
- B. As A, and add an optional `--verbose` flag to the command line tool that prints timing and request-size details to standard error.
- C. Leave panics to the defaults and report them as ordinary crashes.
- X. Other (please specify)

[Answer]: A. Use the agreed structured errors with no telemetry or verbose CLI mode. Map recoverable internal failures and caught panics to one `internal-failure` error on stderr with exit code `1`. Keep stdout empty and prevent the default panic text from adding a second message. Test malformed, truncated, and oversized input. In the viewer, report a failed WebAssembly start or trapped call through the same error shape and retain the previous grid when one exists. (2026-11-30T21:14:13Z, **Mode:** chat)

## Consolidated Summary Confirmation

- Measurements (Q1): at the U1 checkpoint, measure warm p95 request time for the agreed two-bar request through the native library and the initialized WebAssembly bridge, including the bridge's result conversion, and record the browser frame rate while zooming from the overview to the first beat. This is an early baseline. The 50 ms p95 and 60 FPS targets stay separate and are measured and reported, not merge gates; any miss is recorded with a proposed fix. Panning is measured when it arrives.
- Coverage (Q2): `cargo-llvm-cov` with the required LLVM tools measures engine line coverage. The versions actually used are recorded, and the 80% floor is enforced through the local pre-merge command from U1.
- JSON and exact arithmetic (Q3): `serde` and `serde_json` behind one shared decoding path that rejects duplicate keys, checks integer token spelling, and keeps large integer values until the applicable limit check. Checked 128-bit arithmetic is enough for U1's two cases; before U2 broadens support, a test shows that intermediate calculations keep every exact result whose normalized components fit the 2^127 − 1 bound.
- Local safety (Q4): unsafe Rust is forbidden in the engine and contract crates. Engine messages are shown in the viewer as plain text only, and the local viewer server binds to `127.0.0.1`. Grid processing stays in memory with no persistence or outbound calls. The pre-merge check stays local, with no dependency-audit tool in it.
- Failure handling (Q5): the agreed structured errors, with no telemetry and no verbose CLI mode. Recoverable internal failures and caught panics become one `internal-failure` error on stderr with exit code 1, stdout stays empty, and the default panic text must not add a second message. Malformed, truncated and oversized input are tested. In the viewer, a failed WebAssembly start or trapped call is reported in the same error shape, and the previous grid is kept when one exists.
- Carried from earlier decisions, not asked again: scale targets begin in U2; the platform, cost, accessibility and exactness requirements are met by the settled rules; the dependency map's E6 (the coverage tool) is resolved by Q2.
- Your confirmation notes: the 80% engine line coverage stays a pre-merge requirement; 50 ms p95 and 60 FPS are recorded as separate performance targets; the intermediate-arithmetic tests are carried into U2 and run before the supported range is expanded.

Does this all look correct before I generate the artifacts?

- Looks correct
- Request changes

[Answer]: Looks correct
