# Build and Test Summary — TimeTravel (all eight units)

Stage 3.6 Build and Test, finalized after Step 9. Code under test: main tip `3ead3d0` (a documents-only commit on `e9f690c`, the verified code commit of B8; the code equals the approved candidate `c0aeeb2`). Record: `aidlc/spaces/default/intents/261130-time-grid-engine/` (`<record>`). Conversation language: English. Test strategy: Standard. Scope: mvp. Companion files in this folder: `build-instructions.md`, `integration-test-instructions.md`, `test-results.md` (every command, count, time and figure), `target-inventory.md` (the Step 8 inventory with the full expected text of every target and the numbered `## Step 9 commands`), `test-targets-index.md` (id to source-file index). "cmd N" below is a command of `target-inventory.md` `## Step 9 commands`, with its result in `test-results.md`.

## Overall status

- **Build:** success. **Tests:** no command failed (workspace 906 passed with the feature off; 620 in the two viewer crates with `recorded` on; Node 83 of 83; shell 18, 35 and 28; Chrome 96 of 96 on the shipped viewer and 13 of 13 on the recorded build).
- **Matrix:** 150 targets. **Met 139, Not Met 2, Unverified 8, N/A 1**; no unfinished row remains.
- **The run is not clean under the stage's failure predicate**: two measured aims are Not Met (the five-minute `check.sh` aim; workload 3 of the frame-rate script, which reads the same on the pre-B8 build) and eight targets need a real Safari, Firefox, screen reader, normal window, trap outside headless Chrome and Node, a person's walkthrough or another platform. Nothing was weakened or relaxed. The owner decides what to do with them before the approval gate (see `test-results.md`, "Failure analysis").
- Where a row is Met by a named suite passing, the evidence is the suite's exit status and count, not a re-reading of each assertion in this stage.

## Test type inventory

| Test type | Command | Result |
|-----------|---------|--------|
| Unit, exact-value, range, reference-model, no-panic, compatibility (Rust) | cmds 2 to 7 | pass |
| Cross-surface agreement (library, real program, compiled bridge in Node) and the 821-request matrix | cmd 2 steps 4 and 4c, cmds 3 to 5 | pass |
| Contract and fixture tests | cmds 3, 5, 8 | pass |
| Coverage (the gate) | cmd 2 step 5 | 97.69 % |
| Static: format, clippy `-D warnings`, dependency confinement, test-data size, shipped-build marker checks | cmd 2 steps 1 to 3c | pass |
| Node tests and shell tests of the scripts | cmds 10 to 13 | 83, 18, 35, 28 of the same |
| Feature-gated native tests (`recorded`) | cmd 7, cmd 15 | pass |
| Browser checks in a real engine (headless Chrome 158 only) | cmds 14, 15 | 96 of 96, 13 of 13 |
| Integration: viewer through the real bridge and worker in Chrome | cmd 14 | pass |
| Delivery check from a fresh clone | cmd 32 | Full run: yes |
| Performance measurements (measured targets) | cmds 17 to 31 | figures in `test-results.md` |
| Accessibility: scripted structure, focus, announcement counts (Chrome) | cmd 14 | pass; screen readers not run |
| Manual: Safari, Firefox, VoiceOver, normal windows, the 164-frame walkthrough | by a person | Unverified |

## Coverage

- **Project floor:** engine, EngineApi, shared contract and decoder at least 80 % lines: **97.69 %** (`check.sh` step 5), never lowered.
- **Viewer-core:** 91.29 % lines, reported, not a gate (94.05 % at B5). The two viewer crates with the feature on are reported by `check-recorded.sh`.
- The estimated test counts in each unit's instructions are planning figures; the acceptance criteria and the floor are the gates.

## Target Verification Matrix

| Target ID | Source | Expected | Actual | Evidence | Owning Stage | Verdict |
|-----------|--------|----------|--------|----------|--------------|---------|
| TC-COV | u1..u8 Testing Contract; team.md | at least 80 % line coverage on engine, EngineApi, contract, decoder | 97.69 % | cmd 2 step 5 | build-and-test | Met |
| TC-CI | u1..u8 Testing Contract (CI before merge); org.md | selected tests run in CI before merge; CI Pipeline, later in this plan, sets up CI to run these tests before merge | N/A | CI Pipeline, later in this plan, sets up CI to run these tests before merge | ci-pipeline | N/A |
| PRJ-CHECK | team.md; u1 NFR8.2, 8.3, 8.6 | `check.sh` exits 0, last line `check: PASSED`, steps 0 to 5 all run | PASSED, 7 min 45 s | cmd 2 | build-and-test | Met |
| PRJ-Q9 | project.md Q9; u1 NFR8.5 | 120 BPM, 4/4, 48 kHz: 1/5 tick frame 4,800 and 1/6 tick frame 4,000, by click and keyboard | frames 4,800 and 4,000 in native tests, Chrome checks and the delivery check's first nonzero ticks | cmds 6, 14, 32 | build-and-test | Met |
| PRJ-HALF | project.md half-open example | 128 BPM, 4/4, 44.1 kHz: bar 1 frames 0 to 82,687, bar 2 82,688 to 165,374 | engine range tests pass | cmds 2, 3 | build-and-test | Met |
| PRJ-BROWSER | u7 UTI; u8 NFR6.1 | browser-checks exit 0, every check pass | 96 of 96, headless Chrome 158 | cmd 14 | build-and-test | Met |
| U1-NFR3.2 | u1 NFR3.2 (and u2 to u5 aliases) | typical request native p95 under 50 ms | 0.107 ms | cmd 23 | build-and-test | Met |
| U1-NFR3.3 | u1 NFR3.3 | typical request through the bridge in Chrome p95 under 50 ms | 0.290 ms | cmd 27 | build-and-test | Met |
| U1-NFR3.4 | u1 NFR3.4; u2 NFR3.2 | WebAssembly start-up reported as its own number | bridge init 14.6 ms; worker cold start p95 120.9 ms | cmds 27, 20 | build-and-test | Met |
| U1-NFR3.8 | u1 NFR3.8; u2 NFR3.18 | each report states what, runs, p50, p95, machine, browser, cases; 50 ms and 60 FPS separate | reports carry all of these | cmds 23, 27, 17 | build-and-test | Met |
| U1-NFR4.1 | u1 NFR4.1, 4.2; u5 NFR4.3 | three Zoom in presses frame rate recorded with Chrome version | 63.9, 64.3, 87.3 FPS; overall 70.3 FPS | cmd 19 | build-and-test | Met |
| U1-NFR5.1 | u1 NFR5.1 (and u5 to u8 aliases) | browser-support lists browser, version, mode, date, commit, checks | present for the Chrome 158 runs | cmd 36 | build-and-test | Met |
| U1-NFR5.2 | u1 NFR5.2 (and u5, u6 aliases) | every check not run is marked unverified | marked | cmd 36; rows UNV-* | build-and-test | Met |
| U1-NFR6.1 | u1 NFR6.1 | one Tab stop, keyboard selection, visible focus, text readout, not by colour alone | pass | cmds 6, 14 | build-and-test | Met |
| U1-NFR1.1 | u1 NFR1.1; u2 NFR1.2 | exact 128-bit fractions; boundary 2^127 - 1 tested | boundary tests pass | cmds 2, 3 | build-and-test | Met |
| U1-NFR1.2 | u1 NFR1.2; u2 NFR1.1 | no floating point for positions, times, frames | float lints clean | cmd 2 step 2 | build-and-test | Met |
| U1-NFR1.3 | u1 NFR1.3; u5 NFR1.1 | viewer subtracts the origin exactly before projecting | viewer-core tests pass | cmd 6 | build-and-test | Met |
| U1-NFR2.1 | u1 NFR2.1, 10.1; u3 NFR2.1 | library, real program and bridge give identical documents and errors | agreement tests pass | cmds 2, 3, 4, 5 | build-and-test | Met |
| U1-NFR10.2 | u1 NFR10.2; u2 NFR10.6 | one structured error with stable code, plain message; a fixture per code | contract and error-matrix tests pass | cmds 3, 5 | build-and-test | Met |
| U1-NFR10.3 | u1 NFR10.3; u3 NFR10.4 | internal failure: exit 1, one error on standard error, no panic text | runner and panic_text tests pass | cmds 3, 4 | build-and-test | Met |
| U1-NFR10.4 | u1 NFR10.4; u3 NFR10.7 | exit 0 success, 1 internal, 2 request failure | runner tests pass | cmds 3, 4 | build-and-test | Met |
| U1-NFR10.5 | u1 NFR10.5; u8 NFR10.1 | runs with no prior data or configuration (fresh clone) | Full run: yes | cmd 32 | build-and-test | Met |
| U1-NFR10.12 | u1 NFR10.12, 10.13; u5 NFR10.5 | failed start or trap shows one internal-failure line, grid and selection kept, latched | tests and Chrome checks pass | cmds 6, 2 step 4, 14 | build-and-test | Met |
| U1-NFR3.7 | u1 NFR3.7; u2 NFR10.5; u4 NFR10.9 | U1 limit regressions give limit-exceeded; every U1-accepted request gives the same result in U2 | compat tests pass | cmds 2, 3, 5 | build-and-test | Met |
| U1-NFR10.6 | u1 NFR10.6 (and u2, u4 to u6 aliases) | `#![forbid(unsafe_code)]` in engine, contract, viewer-core | 3 matches; build ok | cmds 37, 1 | build-and-test | Met |
| U1-NFR10.7 | u1 NFR10.7; u3 NFR10.3 | 1,048,576-byte cap before parsing; one more byte is limit-exceeded on both | cap tests and agreement pass | cmds 3, 5 | build-and-test | Met |
| U1-NFR10.8 | u1 NFR10.8; u2 NFR10.1, 10.2; u4 NFR10.1 | malformed or hostile input gives one result or one error, never a panic | no_panic, decoder, nesting tests pass | cmds 3, 5 | build-and-test | Met |
| U1-NFR10.9 | u1 NFR10.9; u5, u6 NFR10.1 | engine, error and viewer text with markup shown as plain text | tests and Chrome check pass | cmds 6, 14 | build-and-test | Met |
| U1-NFR7.2 | u1 NFR7.2 (and u5 to u8 aliases) | the viewer server binds 127.0.0.1 only | serve step listened on 127.0.0.1:8080; Chrome script servers on 127.0.0.1 | cmds 32, 14 | build-and-test | Met |
| U1-NFR9.3 | u1 NFR9.3 (and u5 to u8 aliases) | nothing stored or sent at run time; storage surfaces empty | 7 of 7 surfaces (checks), 10 of 10 (delivery smoke) | cmds 14, 15, 32 | build-and-test | Met |
| U1-NFR9.4 | u1 NFR9.4 (and u2 to u7 aliases) | every dependency open source, none proprietary, no logging or telemetry crate | 245 lines read: MIT, Apache-2.0, Unicode-3.0, Zlib, Unlicense; none proprietary; none of the named crates | cmd 9 (read and judged) | build-and-test | Met |
| U1-NFR10.14 | u1 NFR10.14, 10.15; u4 NFR10.14 | no logging, telemetry or verbose mode; console empty in checks | no logging crate; console empty in the Chrome checks and the smoke | cmds 9, 14, 32 | build-and-test | Met |
| U1-NFR7.1 | u1 NFR7.1; u8 NFR7.1 | tool versions equal the pinned ones | rustc 1.93.1, wasm-bindgen 0.2.130, Trunk 0.21.14, cargo-llvm-cov 0.9.2, Node 26 | cmds 2 step 0, 32 | build-and-test | Met |
| U1-NFR8.2 | u1 NFR8.2 | fmt clean; clippy `-D warnings` clean (native, wasm, force-wide) | clean | cmd 2 steps 1, 2, 2b | build-and-test | Met |
| U1-NFR10.16 | u1 NFR10.16 | one shared decoding path rejects repeated keys, checks integer spelling | decoder tests pass | cmds 3, 5 | build-and-test | Met |
| U2-NFR3.3-Nef | u2 NFR3.3 (B2 decision) | native p95 at most 500 ms for cases c, e, f | 242.4, 197.6, 211.9 ms | cmd 23 | build-and-test | Met |
| U2-NFR3.3-Nd | u2 NFR3.3 | native p95 at most 60 ms, case d | 30.8 ms | cmd 23 | build-and-test | Met |
| U2-NFR3.3-Ng | u2 NFR3.3 | native p95 at most 10 ms, case g | 2.9 ms | cmd 23 | build-and-test | Met |
| U2-NFR3.3-Nb | u2 NFR3.3 | native p95 at most 1 ms, case b (force-wide) | 0.199 ms | cmd 24 | build-and-test | Met |
| U2-NFR3.3-Bef | u2 NFR3.3 | Chrome bridge p95 at most 1,000 ms for c, e, f | 592.4, 404.7, 511.6 ms | cmd 27 | build-and-test | Met |
| U2-NFR3.3-Bd | u2 NFR3.3 | Chrome bridge p95 at most 150 ms, case d | 67.2 ms | cmd 27 | build-and-test | Met |
| U2-NFR3.3-Bg | u2 NFR3.3 | Chrome bridge p95 at most 20 ms, case g | 7.6 ms | cmd 27 | build-and-test | Met |
| U2-NFR3.3-Bb | u2 NFR3.3 | Chrome bridge p95 at most 2 ms, case b (forced wide) | 0.340 ms | cmds 26, 27 | build-and-test | Met |
| U2-NFR3.13 | u2 NFR3.13 | response bytes and peak memory recorded for c, d, e, f; wasm memory apart from browser memory | recorded (c 54,458,095 bytes, RSS 261 MB; wasm 246 MB; browser peak 1.8 GB) | cmds 25, 27 | build-and-test | Met |
| U2-NFR3.14 | u2 NFR3.14 | 200,000 positions accepted, 240,000 refused | tests pass; case f accepted, case g refused (limit-exceeded) | cmds 3, 5, 23 | build-and-test | Met |
| U2-NFR3.5 | u2 NFR3.5 | force-wide off by default; shipped outputs lack the marker; control build has it | shipped-build checks pass; wide bridge contains the marker | cmds 2 step 3, 26 | build-and-test | Met |
| U2-NFR1.2 | u2 NFR1.2 | wide intermediate kept if the reduced result fits; beyond 2^127 - 1 refused | tests pass | cmds 2, 3 | build-and-test | Met |
| U2-NFR1.5 | u2 NFR1.5 | nearest frame is floor(x + 1/2), half to the later frame | tests pass | cmd 3 | build-and-test | Met |
| U2-NFR1.6 | u2 NFR1.6 | same exact coordinate in a one-bar and a longer request; distinct positions stay distinct | tests pass | cmds 3, 5 | build-and-test | Met |
| U2-NFR2.1 | u2 NFR2.1 | typed and decoded requests give identical results and errors | tests pass | cmd 3 | build-and-test | Met |
| U2-NFR2.2 | u2 NFR2.2 | engine equals the independent reference model on examples and the matrix | tests and step 4c pass | cmds 2, 3 | build-and-test | Met |
| U2-NFR2.5 | u2 NFR2.5 | matrix, compat and frozen-digest test data exist, non-empty, within size | step 3c passed | cmd 2 | build-and-test | Met |
| U2-NFR10.3 | u2 NFR10.3 | panic, unwrap, indexing, float and arithmetic lints denied in non-test engine code | clippy clean | cmd 2 step 2 | build-and-test | Met |
| U2-NFR10.4 | u2 NFR10.4 | first problem found is the one error returned, in the fixed order | validation-order tests pass | cmds 3, 5 | build-and-test | Met |
| U2-NFR3.10 | u2 NFR3.10 | work proportional to the answer; over 200,000 positions refused before expansion | tests pass | cmds 3, 5 | build-and-test | Met |
| U2-NFR3.12 | u2 NFR3.12 | every contract limit tested at and one beyond | tests pass | cmds 3, 5 | build-and-test | Met |
| U2-NFR3.15 | u2 NFR3.15 | measured expected sizes written in README and contract summary | a match in each | cmd 35 | build-and-test | Met |
| U2-NFR5.1 | u2 NFR5.1 | browser checks that used tempo 121 as an error use an input that stays invalid and pass in Chrome 158 | pass | cmd 14 | build-and-test | Met |
| U2-NFR10.9 | u2 NFR10.9; NFR2.6 | `num-bigint` named only in the exact-wide module, not exposed | dependency confinement step passed | cmd 2 step 3b | build-and-test | Met |
| U2-NFR1.7 | u2 NFR1.7, 7.1 | engine and bridge build native and wasm32; compiled bridge passes agreement in Node | pass | cmds 1, 2 | build-and-test | Met |
| U2-NFR8.6 | u2 NFR8.1, 8.4, 8.6 | `check.sh` runs compat, confinement, marker and matrix-presence steps | steps 3b, 3c, 4, 4b ran and passed | cmd 2 | build-and-test | Met |
| U2-NFR9.1 | u2 NFR9.1; NFR9.4 | dependency versions and licences recorded; `Cargo.lock` committed | licences read; `Cargo.lock` tracked and used by `--locked` builds | cmds 9, 1 | build-and-test | Met |
| U3-NFR10.1 | u3 NFR10.1, 10.2; NFR10.8 | any argument gives exit 2, empty stdout, one malformed-request line, ends within 10 s with stdin held open | tests pass | cmds 4, 5, 2 step 4 | build-and-test | Met |
| U3-NFR10.9 | u3 NFR10.9 | broken pipe on a result over 1 MiB gives exit 1 and one internal-failure | tests pass | cmd 4 | build-and-test | Met |
| U3-NFR2.2 | u3 NFR2.2, 2.1 | the three U1 cases changed by U2 stay asserted on all three surfaces | tests pass | cmds 4, 5 | build-and-test | Met |
| U3-NFR10.12 | u3 NFR10.12; NFR8.3 | refusal message shows the usage and no argument value; vocabulary test finds the documented rule | tests pass | cmds 4, 5 | build-and-test | Met |
| U3-NFR3.3 | u3 NFR3.3 to 3.5 | release CLI measured end to end after a release build, commit recorded; a baseline with no target | built at `3ead3d0`; case a p95 15.457 ms, c 831.2, e 801.3, f 858.4, g 17.5; peak memory recorded | cmds 28, 29 | build-and-test | Met |
| U4-NFR3.3-B | u4 NFR3.3 | recorded set build well under 50 ms | 11.25 ms (16 examples) | cmd 8 | build-and-test | Met |
| U4-NFR3.3-L | u4 NFR3.3; NFR2.4 | mean lookup well under 1 ms | 3.54 µs | cmd 8 | build-and-test | Met |
| U4-NFR3.4 | u4 NFR3.4 | `check.sh` step 4c takes 90 s or less (expectation) | **not captured** for the final run (the step passed; its line was dropped by my output filter); earlier runs on the same code: 1 min 05 s (post-merge), 1 min 00 s, 1 min 04 s | cmd 2; `test-results.md` | build-and-test | Met |
| U4-NFR3.5 | u4 NFR3.5; project.md five-minute aim | the whole `check.sh` takes about five minutes (300 s) | **7 min 45 s**; recent runs 6 min 24 s to 8 min 33 s; slowest steps tests 2 min 37 s and coverage 2 min 37 s; a measured aim, not a gate | cmd 2 | build-and-test | Not Met |
| U4-NFR3.7 | u4 NFR3.7; NFR10.5 | each child waited for with a 60 s bound, the Node matrix 300 s; a hung child is killed | helper tests pass | cmds 4, 5 | build-and-test | Met |
| U4-NFR10.7 | u4 NFR10.7 | one record or a plain miss; four build-failure kinds name the example; over 64 divisions is a miss | recorded tests pass | cmds 5, 8 | build-and-test | Met |
| U4-NFR10.8 | u4 NFR10.8 | a differing record, answer or matrix line fails and names it | tests pass | cmds 5, 2 step 4c | build-and-test | Met |
| U4-NFR10.9 | u4 NFR10.9 | U1 recorded examples stay byte for byte | digest tests pass | cmd 5 | build-and-test | Met |
| U4-NFR10.10 | u4 NFR10.10 | step 4c prints exactly one result line per command (7 passed, 1 passed) | step 4c passed (`check.sh` fails otherwise) | cmd 2 | build-and-test | Met |
| U4-NFR10.11 | u4 NFR10.11 | both halves read the same committed request; engine equals the independent model | step 4c passed | cmd 2 | build-and-test | Met |
| U4-NFR10.12 | u4 NFR10.12 | wrong exit code, stream, extra line, hang or start failure fails its check | helper tests pass | cmd 5 | build-and-test | Met |
| U4-NFR10.13 | u4 NFR10.13 | every reachable (code, rule, limit) pair has a case and every case a documented pair | error_matrix passes | cmd 5 | build-and-test | Met |
| U4-NFR2.1 | u4 NFR2.1, 2.2 | success matrix of 821 requests agrees on all three surfaces | step 4c passed | cmd 2 | build-and-test | Met |
| U4-NFR2.3 | u4 NFR2.3, 2.5 | twelve added examples each at most 60,000 bytes; the 24,000/24,001 result never committed | size test and step 3c passed | cmds 5, 2 | build-and-test | Met |
| U5-NFR3.2-TFV | u5 NFR3.2; B5 approval | time to first visible ticks p95 100 ms (provisional) | typical 32.7, full-budget 51.2, 1,000-bar 35.3 ms | cmd 20 | build-and-test | Met |
| U5-NFR3.2-RT | u5 NFR3.2; B5 approval | warm full-budget worker round trip p95 25 ms (provisional) | 12.5 ms | cmd 20 | build-and-test | Met |
| U5-NFR3.2-WS | u5 NFR3.2; B5 approval | cold worker start-up p95 150 ms (provisional) | 120.9 ms | cmd 20 | build-and-test | Met |
| U5-NFR3.1 | u5 NFR3.1 | typical request through the viewer worker p95 under 50 ms | 16.0 ms | cmd 20 | build-and-test | Met |
| U5-NFR3.3 | u5 NFR3.3; NFR2.1 | estimated positions never below the actual count; range extent equals the engine's | estimate and planner tests pass; report lists estimates | cmds 6, 20 | build-and-test | Met |
| U5-NFR3.7 | u5 NFR3.7 | memory recorded, not limited, for the full-budget window and a full cache | five runs recorded (9 tiles, pinned) | cmd 21 | build-and-test | Met |
| U5-NFR4.1-W1 | u5 NFR4.1; u6 NFR3.1; u7 NFR4.1 | workload 1 about 60 FPS | 60.0 FPS "met", p95 16.7 ms, 3,259 frames | cmd 17 | build-and-test | Met |
| U5-NFR4.1-W2 | u5 NFR4.1; u7 NFR4.1 | workload 2 about 60 FPS | 60.0 FPS "met", p95 16.7 ms | cmd 17 | build-and-test | Met |
| U5-NFR4.1-W3 | u5 NFR4.1; u7 NFR4.1; project.md B8 note | workload 3 (heaviest Fit view) about 60 FPS | 60.0 FPS rounded, p95 16.7 ms, the tool read "missed" in this run; the same reading on the pre-B8 build in 2 of 4 runs and on the current code in 2 of 4 (investigation in `test-results.md`) | cmd 17 | build-and-test | Not Met |
| U5-NFR4.1-W4a | u5 NFR4.1; u7 NFR4.1 | workload 4a about 60 FPS | 60.0 FPS "met", p95 16.8 ms | cmd 17 | build-and-test | Met |
| U5-NFR4.1-W4b | u5 NFR4.1; u7 NFR4.1 | workload 4b about 60 FPS | 60.0 FPS "met", p95 16.7 ms | cmd 17 | build-and-test | Met |
| U5-NFR4.4 | u5 NFR4.4; NFR8.x; u6 NFR4.4 | shipped viewer holds none of the measurement-only names; the measurement viewer holds all | shipped-build marker checks passed | cmd 2 step 3 | build-and-test | Met |
| U5-NFR6.1 | u5 NFR6.1 | every control in Tab order, operable, visible focus, timeline one Tab stop, no trap | pass | cmd 14 | build-and-test | Met |
| U5-NFR6.2 | u5 NFR6.2; u6 NFR6.2 | every row state, status and error carries text | pass | cmds 14, 6 | build-and-test | Met |
| U5-NFR6.3 | u5 NFR6.3 | canvas named "Timeline", one Tab stop, not a live region | pass | cmd 14 | build-and-test | Met |
| U5-NFR6.4 | u5 NFR6.4; u6 NFR6.3; u7 NFR6.3 | announcements said once; banner not a live region | pass | cmds 14, 15 | build-and-test | Met |
| U5-NFR10.3 | u5 NFR10.3, 10.4; u6 NFR10.4 | typed text and pointer events handled safely; NaN, infinite, out-of-box change nothing | viewer-core tests pass | cmd 6 | build-and-test | Met |
| U5-NFR10.7 | u5 NFR10.7, 10.5 | at most 10,000 positions a request, 9 tiles, 12 rows, one fetch plus one waiting | tests pass | cmd 6 | build-and-test | Met |
| U5-NFR10.6 | u5 NFR10.6; u6, u7 NFR10.6 | planner, row states, drawing plan and recorded lookups are deterministic | tests pass | cmds 6, 7 | build-and-test | Met |
| U5-SC5 | u5 ND-sec SC5 | an answer over 8,388,608 UTF-16 code units is refused in the worker; only that request fails | guard-check Node cases and session tests pass | cmds 2, 6 | build-and-test | Met |
| U5-X4 | u5 NFR5.2; ND-sec SC9 | a real WebAssembly trap in the module worker in headless Chrome gives one latched internal-failure; worker start failure shows the failed-start message | checks X4 and X5 pass | cmd 14 | build-and-test | Met |
| U5-NFR8.3 | u5 NFR8.3 (and u6, u7 aliases) | viewer-core line coverage reported (94.05 % at B5), not a gate | 91.29 % | cmd 31 | build-and-test | Met |
| U6-NFR3.1 | u6 NFR3.1, 3.7 | U5 windows b, c, time to first ticks and the frame-rate workloads re-run beside the B5 baseline | re-run and reported beside B5 | cmds 20, 17 | build-and-test | Met |
| U6-NFR3.2 | u6 NFR3.2; B6 approval | key to focus frame on loaded data p95 34 ms (provisional) | worst class 18.6 ms (Down) | cmd 22 | build-and-test | Met |
| U6-NFR3.3 | u6 NFR3.3; B6 approval | key that waits for a window, end to end p95 100 ms (provisional) | 40.9 ms (p50 34.8) | cmd 22 | build-and-test | Met |
| U6-NFR3.3-PH | u6 NFR3.3; ND-perf | five phases A to E reported from the marks of one run | reported (medians do not add by construction) | cmd 22 | build-and-test | Met |
| U6-NFR3.4 | u6 NFR3.4, 3.6 | native baseline of the new searches, commit printed, no target | printed at `3ead3d0` | cmd 30 | build-and-test | Met |
| U6-NFR4.1 | u6 NFR4.1, 4.3 | workload 5 about 60 FPS | 60.0 FPS "met", p95 16.8 ms | cmd 18 | build-and-test | Met |
| U6-NFR4.2 | u6 NFR4.2, 4.3 | workload 6 about 60 FPS | 60.0 FPS "met", p95 16.7 ms | cmd 18 | build-and-test | Met |
| U6-NFR4.4-INJ | u6 NFR4.4; NFR10.8 | `__ttInject.count()` zero at the start and end of every performance run | zero in every run | cmds 17, 18, 20, 22 | build-and-test | Met |
| U6-NFR6.1 | u6 NFR6.1; NFR10.3 | key table exact; keys in a field change nothing; skip link first Tab stop | pass | cmds 14, 6 | build-and-test | Met |
| U6-NFR6.3 | u6 NFR6.3 | focus line announced once per landing; blocked-move line once per cause | pass | cmds 14, 6 | build-and-test | Met |
| U6-NFR6.4 | u6 NFR6.4 | hover preview hidden from assistive technology and gone on key, wheel, pointer leave | check HV1 passes | cmd 14 | build-and-test | Met |
| U6-NFR6.6 | u6 NFR6.6 | two-span walkthrough: native logic test at the 225-frame view and a scripted Chrome check at about 164 frames | pass (the manual walkthrough is UNV-WALK) | cmds 6, 14 | build-and-test | Met |
| U6-NFR6.7 | u6 NFR6.7 | pending-move scenarios run on the real page with injection and report the stage reached | pass | cmd 14 | build-and-test | Met |
| U6-NFR10.5 | u6 NFR10.5 | a failed, superseded, cancelled or latched load never moves focus, view or selection | tests pass | cmd 6 | build-and-test | Met |
| U7-NFR3.1 | u7 NFR3.1 | no engine, bridge or worker code changed; no loader, worker or engine Wasm at `/?recorded` | diff empty; Chrome checks pass | cmds 33, 15 | build-and-test | Met |
| U7-NFR4.2 | u7 NFR4.2 | shipped Wasm size reported beside 1,267,498 bytes with the difference explained | 1,268,050 bytes (+552: optional source field on tile and selection and a read-model accessor) | cmd 16 | build-and-test | Met |
| U7-NFR5.2 | u7 NFR5.2 | README documents Node and Chrome; without Chrome the script says "not run" and exits 3 | script cases pass; browser steps ran | cmds 12, 15 | build-and-test | Met |
| U7-NFR6.1 | u7 NFR6.1 | recorded banner present and correct in every state; an unmatched Update raises the alert | checks R1 to R13 pass | cmd 15 | build-and-test | Met |
| U7-NFR6.2 | u7 NFR6.2 | banner contrast reported against the 4.5:1 aim | 13.69:1 (check R8; figure from the run on `88f43d4`) | cmd 15 | build-and-test | Met |
| U7-NFR10.1 | u7 NFR10.1 | recorded texts are plain text; markup characters shown literally | rendering-boundary tests and Chrome checks pass | cmds 7, 15 | build-and-test | Met |
| U7-NFR10.2 | u7 NFR10.2 | fixture name 1 to 80 characters from a-z, 0-9, `-`; the build fails naming the file | shared cases pass in Rust and Node; test variant built | cmds 7, 10, 15 | build-and-test | Met |
| U7-NFR10.3 | u7 NFR10.3 | a set that cannot be built never falls back to the engine; alert and one console error | check R12 passes | cmd 15 | build-and-test | Met |
| U7-NFR10.4 | u7 NFR10.4 | shipped files hold no recorded fixture name, text or handling | marker check and its tests pass | cmds 2 step 3, 11, 15 | build-and-test | Met |
| U7-NFR10.5 | u7 NFR10.5 | `TT_RECORDED_EXTRA_DIR` read only with the feature on and unset for the plain recorded build | tests pass | cmds 7, 12, 15 | build-and-test | Met |
| U7-NFR10.7 | u7 NFR10.7 | `used` holds each name once; one console line per miss; at most three "Also from" names | tests and check R13 pass | cmds 7, 15 | build-and-test | Met |
| U7-NFR10.8 | u7 NFR10.8; FS V1, V2 | the engine is never started in recorded mode; live and recorded inspector values equal | checks R1 to R9 pass | cmd 15 | build-and-test | Met |
| U7-NFR9.1 | u7 NFR9.1 | recorded variants loopback only, no request except viewer files, no storage | 7 of 7 surfaces inspected | cmd 15 | build-and-test | Met |
| U7-NFR2.1 | u7 NFR2.1 | a recorded answer equals the engine's for the same request; the two pin fixtures equal the library | tests pass | cmds 7, 2 | build-and-test | Met |
| U7-NFR8.5 | u7 NFR8.5 | `check-recorded.sh` ten-minute aim for steps before coverage, coverage apart, hang guards | 1 min 56 s; coverage 1 min 31 s apart; whole script 3 min 28 s | cmd 15 | build-and-test | Met |
| U8-NFR10.1 | u8 NFR10.1 | clones the exact commit into a fresh folder with an empty build folder; no outer Cargo configuration | Full run: yes | cmd 32 | build-and-test | Met |
| U8-NFR10.2 | u8 NFR10.2 | stops at the first failing step; a step that cannot run is "not run"; omitted steps never print Full run | script cases pass; no step omitted | cmds 13, 32 | build-and-test | Met |
| U8-NFR10.3 | u8 NFR10.3 | writes only under `target/`; working tree unchanged; stops only its own server | working tree unchanged; cleanup passed | cmds 13, 32 | build-and-test | Met |
| U8-NFR9.1 | u8 NFR9.1 | uses only the pinned tools; downloads allowed and occurred stated apart | stated apart; none occurred where observable | cmd 32 | build-and-test | Met |
| U8-NFR7.4 | u8 NFR7.4 | README parity: every marked README command found word for word | step 3 passed | cmds 13, 32 | build-and-test | Met |
| U8-DELIVERY | u8 TC; AC6.1.5; README | from a fresh clone: setup, build, CLI run, viewer build, serve and browser smoke all pass | all ten steps passed; first ticks at frames 4,800 and 4,000 | cmd 32 | build-and-test | Met |
| U8-FULLRUN | u8 UTI; project.md B7 note | `Result: passed` and `Full run: yes` on the exact commit, no omit option | Full run: yes on `3ead3d0` (4 min 28 s) | cmd 32 | build-and-test | Met |
| U8-GUARD | u8 NFR8.2; README | each delivery step has a 900 s guard; times printed; at least 15 GB free checked | step times printed; no step failed on time | cmds 13, 32 | build-and-test | Met |
| U8-NFR8.1 | u8 NFR8.1; UTI | U8 changed neither `check.sh` nor `tool-versions.env` | no file listed for `bc3b4a8` | cmd 34 | build-and-test | Met |
| U8-NFR6.1 | u8 NFR6.1 | the accessibility list in browser-support comes from browser-checks, tied to commit and Chrome version | present | cmds 14, 36 | build-and-test | Met |
| UNV-SAFARI | u1 NFR5.1; u5, u6 NFR5.2 | every viewer check in Safari | not run: needs a real Safari that no script here can drive | none possible here | build-and-test | Unverified |
| UNV-FF-AX | u1 UTI; u2 NFR5.1 | the Firefox checks AX-15, AX-27/28, AX-29 | not run since B2 | none possible here | build-and-test | Unverified |
| UNV-FF-WORKER | u5, u6 NFR5.2 | Firefox module-worker support, pointer, wheel and the later keyboard features | not run | none possible here | build-and-test | Unverified |
| UNV-SR | u5, u6 NFR5.2 | VoiceOver and other screen readers read the focus line, unverified-selection text and blocked-move line once | not run (scripts count live-region text changes only) | none possible here | build-and-test | Unverified |
| UNV-WINDOW | u5, u6 NFR5.2 | normal (non-headless) browser windows | not run: every record is headless Chrome 158 | none possible here | build-and-test | Unverified |
| UNV-TRAP | u1 UTI; u5 NFR5.2 | a real WebAssembly trap in an engine other than headless Chrome and Node | not run | none possible here | build-and-test | Unverified |
| UNV-WALK | u6 NFR6.6; u5 NFR8.2 | the manual two-span walkthrough at about 164 frames by a person | not run (the scripted check is row U6-NFR6.6) | none possible here | build-and-test | Unverified |
| UNV-PLATFORM | u1, u8 NFR7.1; README | any system other than Apple-silicon macOS | not run | none possible here | build-and-test | Unverified |

## Readiness assessment

- **Build-ready: yes.** Build and every pinned tool version are documented from the real files and re-verified from a fresh clone (cmd 32).
- **Test-ready: yes.** Every command passed; the performance targets that are measured passed except the two named above.
- **Deployment-ready: not applicable in the usual sense.** Delivery is local (no hosting, no registry); the delivery check is Full run: yes. CI is `ci-pipeline`, the next stage, and owns `TC-CI`.
- **Overall: not clean.** Two Not Met aims and eight Unverified targets (listed above and in `test-results.md`) are put to the owner at the approval gate; no target was weakened.

## Known limitations

- **Unverified:** Safari, Firefox after B2 (AX-15, AX-27/28, AX-29, module-worker support, pointer and wheel), screen readers including VoiceOver, normal non-headless windows, a real trap outside headless Chrome and Node, the 164-frame manual walkthrough, and any platform other than Apple-silicon macOS. All browser evidence is headless Chrome 158 (96 shipped-viewer checks and 13 recorded checks); Node-only checks (the compiled bridge, the guard check, `*.test.mjs`) are integration evidence, not browser evidence.
- **Workload 3** reads "missed" at a rounded 60.0 FPS in about half the runs on both the pre-B8 and the current code; cause not found; a measured target, not a gate.
- **`check.sh` five-minute aim** missed (6 min 24 s to 8 min 33 s; 7 min 45 s here); reported with the slowest steps; nothing dropped to save time.
- Frame-rate and latency figures are headless-Chrome measurements the reviewer did not reproduce; the provisional targets are the owner's measured targets, not gates.
- Dependency advisories are not checked (owner's choice); licences are read by hand.
- The delivery check's Trunk hook can download even with `--offline` (recorded apart); its hook detection reads `Trunk.toml` line by line; the cli-run download reading is not observable; Bash 3.2 coverage of the delivery script is a five-case subset.
- `check.sh` does not compile the `recorded` feature, so `check.sh` and `check-recorded.sh` are reported separately.
- In this run my output filter dropped the step 3c and 4c lines of `check.sh`; they passed (the script exits non-zero otherwise). The step 4c duration is recorded as **not captured** for the final run; earlier runs on the same code printed 1 min 00 s to 1 min 05 s.
