# B3 checkpoint: u3-surfaces

The short summary of Bolt 3 (the complete command line tool and the complete browser bridge), kept in the Bolt's squash commit. The full evidence (every report, test names, deviations, decisions for the owner) is in the AI-DLC record of this unit. Run on an Apple M1 Pro (10 logical processors, 32 GiB), macOS 26.7.3, Rust 1.93.1, on 2026-12-01.

## What U3 delivers

- **The tool takes no arguments.** Any argument (an ordinary one, `--help`, an empty one, one that is not valid UTF-8, or several) is refused before standard input is read: exit 2, nothing on standard output, one `malformed-request` line with the rule `unexpected-argument` on standard error. The message is "The tool takes no arguments. Send the request on standard input: timetravel < request.json" and never repeats the argument.
- **One additive contract entry:** the rule `unexpected-argument` under `malformed-request`; the contract version stays `0.1`, and the versioning paragraph says a caller treats an unknown rule under a known code as that code.
- **Cross-surface agreement extended:** tempo 121 (a result on all three surfaces), a request of exactly 1,048,576 bytes (a result), one of 1,048,577 bytes made of multibyte characters (`limit-exceeded` / `request-bytes`: bytes, not characters), and a named list of the cases the bridge cannot take (only the invalid UTF-8 input).
- **Two real-process tests:** the tool ends within 10 seconds while standard input stays open (ordinary, `--help` and non-UTF-8 arguments), and a closed standard output on case d (a result over 1 MiB, one byte read) gives exit 1 and one `internal-failure`.
- **`cli_measure`,** a third measurement program that times the real executable end to end and its peak memory. No verdict.
- Nothing in the engine, the decoder, the bridge or the viewer changed; `scripts/check.sh` has no new step; `Cargo.lock` is unchanged.

## Checks run

`bash scripts/check.sh`: **PASSED, 3 min 00 s** (aim about 5 minutes).

| Step | Time | Result |
|------|------|--------|
| 0 environment | 1 s | pass |
| 1 format | 0 s | pass |
| 2 lint, 2b lint (engine, `force-wide`) | 5 s, 0 s | pass |
| 3 build and shipped-build marker checks | 15 s | pass |
| 3b dependency confinement | 2 s | pass |
| 3c test-data size and presence | 0 s | pass |
| 4 tests | 36 s | pass |
| 4b tests (engine, `force-wide`) | 49 s | pass |
| 5 coverage | 1 min 11 s | pass: **97.39 %** lines; floor 80 % |

`cargo test --workspace --locked`: **444 passed, 0 failed, 1 ignored** (the on-purpose `regenerate_matrix_files`); 37 are new (8 argument tests through the runner, 6 real-process tests, 4 agreement tests, 1 contract test, 18 measurement-helper tests).

Before any figure was recorded, `/usr/bin/time -l` was verified to pass the tool's exit status through (case g gives 2) and to report bytes (typical request 2,129,920).

## The command line tool, measured (a baseline; no target, no verdict)

`cargo build --release -p timetravel-cli`, then `cargo run --release -p timetravel-measure --bin cli_measure`. One fresh process per run, so start-up (about 5 ms) is in every figure. Warm-up 20 and 200 measured runs for a, 3 and 30 for c, e and f, 10 and 100 for g; nearest-rank p50 and p95; peak memory from a separate run under `/usr/bin/time -l`.

| Case | Response | p50 / p95 | Peak memory |
|------|----------|-----------|-------------|
| a typical request | 25,306 B | 5.151 / 13.074 ms | 2.0 MiB |
| c 200,000 positions, 1 bar, 192 kHz | 54,458,096 B | 241.447 / 257.567 ms | 255.0 MiB |
| e largest ruler, 10,000 bars of 32/4 | 55,403,599 B | 217.585 / 225.833 ms | 280.8 MiB |
| f 10,000 bars, division 5 | 59,819,085 B | 233.665 / 240.006 ms | 271.8 MiB |
| g refused for size, division 6 | 253 B (standard error) | 8.747 / 17.919 ms | 10.5 MiB |

The 50 ms target applies to the library and the bridge (U2: native 0.101 ms, Chrome bridge 0.250 ms for the typical request); the tool has no target. Beside the U2 provisional heavy-case figures the tool's p95 for c, e and f is inside 500 ms; case g's 17.9 ms is above the in-process 10 ms, which excludes the process start-up the tool's figure includes. Nothing looked unsafe.

## Unverified

U3 changes no viewer code. Still unverified: Safari; VoiceOver; the three outstanding Firefox checks (AX-15, AX-27/28, AX-29); a real WebAssembly trap in a browser engine other than Node's; Chrome and Firefox in normal windows. The compiled bridge was exercised in Node only.

## Deviations

- `cli_measure` always runs the memory passes for cases g and a first (they prove the exit-status pass-through and the byte unit), checks every run including warm-ups, carries its own case descriptions and a `Status` row instead of a verdict, and measures the fixed path `<repo>/target/release/timetravel`.
- 18 measurement-helper tests instead of about 10, and one extra process test (6 instead of 4).
- The echo check uses distinctive arguments, because the message itself shows `timetravel < request.json`.

## Versions

Rust and Cargo 1.93.1; `wasm32-unknown-unknown`; cargo-llvm-cov 0.9.2; wasm-bindgen 0.2.130; Node v26.3.0; Trunk 0.21.14.
