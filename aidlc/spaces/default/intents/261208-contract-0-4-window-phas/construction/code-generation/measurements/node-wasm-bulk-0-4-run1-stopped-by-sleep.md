batch-wasm-0-4: contract 0.4 bulk measurements through the compiled WebAssembly bridge, in Node v26.3.0.
This is Node evidence, NOT browser evidence: no browser memory, browser timing or viewer behaviour is claimed.
This report holds Node/Wasm figures only; the native scheduling-preparation report is a separate report and none of its figures are here.
Commit (git rev-parse HEAD): aeaf67a26a1a061c594f62c4d07ce1394254e3e5; uncommitted changes in the working tree: YES (the binary may not match the commit)
Tools: wasm-bindgen 0.2.130; rustc 1.93.1 (01f6ddf75 2026-02-11); machine darwin/arm64, Apple M1 Pro, 10 logical cores, 32 GiB
Package: target/batch-wasm-0-4/pkg; timetravel_bridge_bg.wasm is 577,250 bytes, written 2026-12-08T04:30:32.292Z. The .wasm does not record its commit: tie it to the commit above only if the build was made from this tree.
Hang guard: 10 minutes for the whole run (--max-minutes).

==== window at the positions limit, its refusal one window over, and count above the cap ====

CHECKS
  [window of 200,000 positions (TA, divisions [6], [0, 800,000,000))]
    200,000 positions, every one equal to the integer recomputation (tick i at frame 4,000 i, span floor(i / 6), fraction (i mod 6) / 6, divisions [6]), in order
    the first position is at frame 0 and the last at frame 799,996,000; frameCount 800,000,000; unavailableSpans empty
    exactly the positions limit of 200,000
  [window of 200,040 positions (TA, divisions [5, 6], 5,001 bars): refused]
    refused with limit-exceeded, limit positions 200,000, no position built (the window holds 200,040: 5,001 bars x 40 ticks)
  [count of the same 5,001 bars (answers above the cap)]
    count 200,040 = 5,001 bars x 4 spans x 10 distinct ticks a span (5 + 6 - 1, the span start shared)

MEASURED (this run; Node, not a browser)
  succeeded: yes
  [window of 200,000 positions (TA, divisions [6], [0, 800,000,000))]
    request:  239 bytes (0.00 MiB) in UTF-8 (the byte cap is 1,048,576)
    response: 51,381,004 bytes (49.00 MiB) in UTF-8; 51,381,004 UTF-16 code units (612.5% of the viewer worker's cap of 8,388,608; OVER the cap)
    handleRequest call time: first call 356.6 ms; second call (same request) 228.7 ms; no verdict
    WebAssembly linear memory after the first call 233,111,552 bytes (222.31 MiB); after the second 233,111,552 bytes (222.31 MiB)
  [window of 200,040 positions (TA, divisions [5, 6], 5,001 bars): refused]
    request:  241 bytes (0.00 MiB) in UTF-8 (the byte cap is 1,048,576)
    response: 266 bytes (0.00 MiB) in UTF-8; 266 UTF-16 code units (0.0% of the viewer worker's cap of 8,388,608; within the cap)
    handleRequest call time: first call 0.4 ms; second call (same request) 0.1 ms; no verdict
    WebAssembly linear memory after the first call 233,111,552 bytes (222.31 MiB); after the second 233,111,552 bytes (222.31 MiB)
  [count of the same 5,001 bars (answers above the cap)]
    request:  240 bytes (0.00 MiB) in UTF-8 (the byte cap is 1,048,576)
    response: 163 bytes (0.00 MiB) in UTF-8; 163 UTF-16 code units (0.0% of the viewer worker's cap of 8,388,608; within the cap)
    handleRequest call time: first call 0.2 ms; second call (same request) 0.0 ms; no verdict
    WebAssembly linear memory after the first call 233,111,552 bytes (222.31 MiB); after the second 233,111,552 bytes (222.31 MiB)
  WebAssembly linear memory of the module instance (the instance's exported memory, buffer.byteLength; it never shrinks, so the last figure is the case's peak):
    before the first call:     1,114,112 bytes (1.06 MiB)
    after the last call:       233,111,552 bytes (222.31 MiB)
  Node process resident set size (the whole process, a separate figure; never added to the linear memory):
    at process start:          56,082,432 bytes (53.48 MiB)
    before the first call:     65,339,392 bytes (62.31 MiB)
    after the last call:       571,342,848 bytes (544.88 MiB)
    peak of the process:       571,342,848 bytes (544.88 MiB)  (process.resourceUsage().maxRSS, 557,952 KiB; over the whole case, so it includes this script's own generation, parse and recomputation)

==== count over a million bars and the 64-value high-divisor workload ====

CHECKS
  [count of a million bars, CT3 (TW, divisions [1,000,000, 250,000, 3])]
    count 4,000,008,000,000 = 1,000,002 ticks a span (the sum of phi over 50 reduced denominators) x 4 spans x 1,000,000 bars
    equals the figure the contract computes (4000008000000)
  [count of a million bars (TA, divisions [5, 6])]
    count 40,000,000 = 10 ticks a span (the sum of phi over 5 reduced denominators) x 4 spans x 1,000,000 bars
    equals the figure the contract computes (40000000)
  [count of one bar, the 64 high divisors (TW)]
    count 113,712,960 = 28,428,240 ticks a span (the sum of phi over 2,039 reduced denominators) x 4 spans x 1 bars
    equals the figure the contract computes (113712960)
  [count of a million bars, the 64 high divisors (TW)]
    count 113,712,960,000,000 = 28,428,240 ticks a span (the sum of phi over 2,039 reduced denominators) x 4 spans x 1,000,000 bars
    equals the figure the contract computes (113712960000000)

MEASURED (this run; Node, not a browser)
  succeeded: yes
  [count of a million bars, CT3 (TW, divisions [1,000,000, 250,000, 3])]
    request:  258 bytes (0.00 MiB) in UTF-8 (the byte cap is 1,048,576)
    response: 178 bytes (0.00 MiB) in UTF-8; 178 UTF-16 code units (0.0% of the viewer worker's cap of 8,388,608; within the cap)
    handleRequest call time: first call 3.9 ms; second call (same request) 0.2 ms; no verdict
    WebAssembly linear memory after the first call 1,179,648 bytes (1.13 MiB); after the second 1,179,648 bytes (1.13 MiB)
  [count of a million bars (TA, divisions [5, 6])]
    request:  242 bytes (0.00 MiB) in UTF-8 (the byte cap is 1,048,576)
    response: 169 bytes (0.00 MiB) in UTF-8; 169 UTF-16 code units (0.0% of the viewer worker's cap of 8,388,608; within the cap)
    handleRequest call time: first call 0.1 ms; second call (same request) 0.1 ms; no verdict
    WebAssembly linear memory after the first call 1,179,648 bytes (1.13 MiB); after the second 1,179,648 bytes (1.13 MiB)
  [count of one bar, the 64 high divisors (TW)]
    request:  683 bytes (0.00 MiB) in UTF-8 (the byte cap is 1,048,576)
    response: 162 bytes (0.00 MiB) in UTF-8; 162 UTF-16 code units (0.0% of the viewer worker's cap of 8,388,608; within the cap)
    handleRequest call time: first call 9.2 ms; second call (same request) 7.5 ms; no verdict
    WebAssembly linear memory after the first call 1,310,720 bytes (1.25 MiB); after the second 1,310,720 bytes (1.25 MiB)
  [count of a million bars, the 64 high divisors (TW)]
    request:  689 bytes (0.00 MiB) in UTF-8 (the byte cap is 1,048,576)
    response: 180 bytes (0.00 MiB) in UTF-8; 180 UTF-16 code units (0.0% of the viewer worker's cap of 8,388,608; within the cap)
    handleRequest call time: first call 7.7 ms; second call (same request) 7.6 ms; no verdict
    WebAssembly linear memory after the first call 1,310,720 bytes (1.25 MiB); after the second 1,310,720 bytes (1.25 MiB)
  WebAssembly linear memory of the module instance (the instance's exported memory, buffer.byteLength; it never shrinks, so the last figure is the case's peak):
    before the first call:     1,114,112 bytes (1.06 MiB)
    after the last call:       1,310,720 bytes (1.25 MiB)
  Node process resident set size (the whole process, a separate figure; never added to the linear memory):
    at process start:          56,066,048 bytes (53.47 MiB)
    before the first call:     75,235,328 bytes (71.75 MiB)
    after the last call:       86,573,056 bytes (82.56 MiB)
    peak of the process:       86,556,672 bytes (82.55 MiB)  (process.resourceUsage().maxRSS, 84,528 KiB; over the whole case, so it includes this script's own generation, parse and recomputation)

==== phase, 10,000 instants ====

CHECKS
  [phase, 10,000 instants in three forms (TB, a cycle of 3/4 bar from the anchor bar 2 span 3 fraction 1/3)]
    10,000 of 10,000 points equal to the BigInt recomputation (cycle = floor((t - anchor) / cycle), phase = the exact remainder, coordinate of t), in request order
    cycle summary: cycleFrames 496125/8, loopCycles 8, loopFrames 496125
    coverage inside this batch: 6 negative cycle indices, 45 instants at phase exactly 0

MEASURED (this run; Node, not a browser)
