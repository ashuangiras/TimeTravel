# NFR Design Questions — u1-walking-skeleton

Reference: the U1 NFR requirements (`../nfr-requirements/`, especially NFR1.1, NFR3.2 to NFR3.5, NFR4.1, NFR8.1, NFR10.3, NFR10.8 and NFR10.12), the functional design (`../functional-design/`), the contract (`../../../inception/contract-design/contract-summary.md`) and the domain decisions (`../../../inception/domain-design/decisions.md`, ADR-001 to ADR-003).

An NFR design says **how** the already-agreed qualities (speed, safety, reliability, measurement) are achieved, as patterns and boundaries, not as finished code. This is a local tool with no servers, queues or caches, so most usual patterns (retries, circuit breakers, scaling, tracing) do not apply and are recorded as not needed. Only the decisions that are genuinely open are asked.

Settled already, so not asked again:

- **Where checks live:** the shared decoder owns the byte cap, UTF-8, JSON, version, unknown-field and field-shape checks; `EngineApi` owns step 5b and the semantic checks on both the decoded and typed paths (ADR-002, contract). The command line tool and the browser bridge are thin adapters that enforce the byte cap and call the same decoder (ADR-003).
- **No cache, pool or background work:** a request is computed in memory, from nothing, each time, in one call. U1's result is a few hundred positions, so no caching, no worker thread and no streaming are designed.
- **Output discipline:** the command line tool builds its whole output before writing and writes either one result to standard output or one error to standard error, never both.
- **Viewer rendering:** the viewer draws from the engine's exact result with a viewport-relative origin (ADR-006); engine and error text is plain text.
- **No telemetry, no verbose mode, no audit tool in the pre-merge command** (Q4 and Q5 of NFR Requirements).

## Q1. [Architect] Where is an internal failure turned into the shared `internal-failure` error on each surface?

Context: the command line tool must turn a caught panic into one `internal-failure` error on standard error with exit code 1 and no second panic message (NFR10.3). In the browser, a Rust panic in WebAssembly cannot be caught by the Rust code; the call throws a JavaScript error (a "trap"), and the viewer must report it in the same error shape and keep the previous grid (NFR10.12).

- A. Command line tool: its `main` installs a silent panic hook (so the default panic text is never printed), runs the whole request inside a catch, and maps both a caught panic and an unexpected input/output failure to the one error; the engine and contract crates stay panic-free by design and tests, and know nothing about panics. Browser: the bridge's one public call is wrapped in the viewer by a small piece of code that catches the thrown error, converts it to the shared error shape with code `internal-failure`, writes the detail to the browser console only, and treats the bridge as failed from then on until the page is reloaded. A failed start is handled by the same wrapper.
- B. As A for the command line tool; in the browser, the bridge itself exposes a "health" call that the viewer checks before each request and restarts the WebAssembly module on failure, so a trap is recovered without reloading.
- C. Command line tool as A; in the browser rely on the browser's own error handling, and show a generic failure message.
- X. Other (please specify)

[Answer]: A. Handle failures at the CLI and browser boundaries. The CLI converts a recoverable internal failure or caught panic into one `internal-failure` error on stderr and exits `1`. Build the result before writing it. If stdout fails after a partial write, exit `1` and report the failure on stderr if it's still writable. In the browser, convert a failed start or trapped call into the shared error, retain the previous grid, and require a reload to retry the bridge. (2026-11-30T21:25:59Z, **Mode:** chat)

## Q2. [Quality] How do the tests force an internal failure without putting a hidden switch in the shipped tool?

Context: NFR10.3 and NFR10.4 need a test that makes the command line tool fail internally and checks exit code 1, one error on standard error, an empty standard output and no extra panic text. A real input never causes a panic, so something has to force one.

- A. The command line behaviour lives in a library function that takes its input reader, its output writers and the engine call as parameters. The shipped `main` passes the real ones; the tests pass a failing reader, a failing writer or an engine call that panics. The shipped tool has no extra flag, environment variable or build option.
- B. A hidden environment variable that makes the tool panic on purpose. Simple to test through the real binary, but it is a switch that ships to users.
- C. A Cargo feature (a build-time option) `fault-injection` that adds a forced failure, compiled only for tests. No switch ships, but the tested binary differs from the shipped one.
- X. Other (please specify)

[Answer]: A. Test the CLI runner with supplied readers, writers, and an engine call. Inject read failures, write failures, and a caught panic there. Keep test switches out of the shipped CLI. (2026-11-30T21:25:59Z, **Mode:** chat)

## Q3. [Quality] How are the speed and frame-rate measurements taken at the U1 checkpoint?

Context: NFR3.2 to NFR3.4, NFR3.8 and NFR4.1 need repeated warm measurements of the typical request natively and through the initialized WebAssembly bridge (including conversion of the result), start-up measured separately, and the frame rate while zooming from the overview to the first beat. The measurement tools must be open source, and they are not merge gates.

- A. Native: a small timing program in the repository that runs a fixed number of warm-up and measured calls with the standard library's clock and prints p50 and p95. Browser engine speed: the same loop run inside the page through a separate measurement page (opened by a distinct address, not in the shipped viewer screen) using the browser's high-resolution clock, so the viewer itself carries no measurement code. Frame rate: a script run in the browser by the developer agent that counts animation frames while the three Zoom in presses are applied, recorded with the browser version. All results are written to the checkpoint report by hand or by the script's printed output.
- B. As A, but use the open-source `criterion` benchmarking library for the native measurement. It gives statistics and plots, but adds a dependency and its own run time.
- C. Put a measurement mode in the shipped viewer (a visible "measure" control) so anyone can repeat the numbers. Easier to repeat, but the shipped viewer carries test code.
- X. Other (please specify)

[Answer]: A. Use a small native timing harness and a separate browser measurement page. Record warm p50 and p95 for the same two-bar request, including WebAssembly result conversion. For the three zoom steps, measure the frames around each actual grid redraw and exclude idle time between presses. Treat this as a baseline for continuous pan and zoom once those interactions arrive. (2026-11-30T21:25:59Z, **Mode:** chat)

## Q4. [Quality] Which code counts toward the 80% engine line-coverage floor?

Context: the floor is "engine line coverage" (NFR8). The code splits into the contract and decoder, the engine parts (exact arithmetic, timeline, range resolver, grid generator, `EngineApi`), the two thin adapters (command line tool and browser bridge) and the viewer. The coverage tool can include or exclude parts, and the pre-merge command must apply the same rule every time.

- A. Count the contract, decoder and all engine parts, including `EngineApi` and the command line library function from Q2. Leave out the program entry point `main`, the bridge's WebAssembly glue and the viewer; those have their own required tests (cross-surface check, viewer tests, manual browser checklist) but no percentage.
- B. Count everything that can run natively: A plus the bridge's non-WebAssembly code. Leave out only the viewer and WebAssembly-only glue.
- C. Count the engine parts only (arithmetic, timeline, range resolver, grid generator, `EngineApi`) and leave out the contract and decoder, which are tested by their own fixtures.
- X. Other (please specify)

[Answer]: X. Apply the 80% line-coverage floor to the engine, `EngineApi`, shared contract, and decoder. Verify the CLI runner, WebAssembly bridge, and viewer through their required tests and acceptance checks. Keep adapter coverage out of the engine percentage. (2026-11-30T21:25:59Z, **Mode:** chat)

## Consolidated Summary Confirmation

- Failure handling (Q1): failures are handled at the CLI and browser boundaries. The CLI turns a recoverable internal failure or caught panic into one `internal-failure` error on stderr and exits 1. The result is built before anything is written. If stdout fails after a partial write, the CLI exits 1 and reports the failure on stderr if that is still writable; this is the one case where stdout can hold partial output, and it is stated as an exception to the "stdout stays empty" rule. In the browser, a failed start or trapped call becomes the shared error, the previous grid is kept, and a reload is required to retry the bridge. The engine and contract stay panic-free and know nothing about panics.
- Failure tests (Q2): the CLI runner is a library function taking its reader, writers and engine call as parameters. Tests inject read failures, write failures and a caught panic there. The shipped CLI has no test switch (no flag, environment variable or build option).
- Measurements (Q3): a small native timing harness and a separate browser measurement page, so the shipped viewer carries no measurement code. Warm p50 and p95 are recorded for the same two-bar request, including WebAssembly result conversion. For the three zoom steps, frames are measured around each actual grid redraw, excluding idle time between presses. The result is a baseline for continuous pan and zoom once those arrive; the 50 ms and 60 FPS targets stay separate and are not merge gates.
- Coverage scope (Q4): the 80% line-coverage floor applies to the engine, `EngineApi`, the shared contract and the decoder. The CLI runner, the WebAssembly bridge and the viewer are verified through their required tests and acceptance checks, and their coverage stays out of the engine percentage. This differs from the option I offered, which would have counted the CLI runner; I follow your answer.
- Design stance for the rest, not asked: no cache, pool, background work, retry, circuit breaker, scaling or tracing is designed, because U1 is a local, in-memory, single-call tool; each is recorded as not needed with the reason.
- Your confirmation notes: the partial-stdout write failure stays explicit as an I/O exception; the failure paths are tested through the CLI runner; the 80% floor applies only to the engine, `EngineApi`, the shared contract and the decoder; the performance measurements remain baselines for later work.

Does this all look correct before I generate the artifacts?

- Looks correct
- Request changes

[Answer]: Looks correct
