batch-wasm-0-4: contract 0.4 bulk measurements through the compiled WebAssembly bridge, in Node v26.3.0.
This is Node evidence, NOT browser evidence: no browser memory, browser timing or viewer behaviour is claimed.
This report holds Node/Wasm figures only; the native scheduling-preparation report is a separate report and none of its figures are here.
Commit (git rev-parse HEAD): aeaf67a26a1a061c594f62c4d07ce1394254e3e5; uncommitted changes in the working tree: YES (the binary may not match the commit)
Tools: wasm-bindgen 0.2.130; rustc 1.93.1 (01f6ddf75 2026-02-11); machine darwin/arm64, Apple M1 Pro, 10 logical cores, 32 GiB
Package: target/batch-wasm-0-4/pkg; timetravel_bridge_bg.wasm is 577,250 bytes, written 2026-12-08T04:30:32.292Z. The .wasm does not record its commit: tie it to the commit above only if the build was made from this tree.
Hang guard: 10 minutes for the whole run (--max-minutes), counted by the wall clock. A machine that goes to sleep during the run (a laptop on battery does) loses that time: keep it awake (on mains power, `caffeinate -s`), or the guard may stop a healthy run. A call that took far longer by the wall clock than by CPU time is flagged STALLED and is not taken for a timing.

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
    handleRequest call time: first call 368.4 ms; second call (same request) 226.0 ms; no verdict
    WebAssembly linear memory after the first call 233,111,552 bytes (222.31 MiB); after the second 233,111,552 bytes (222.31 MiB)
  [window of 200,040 positions (TA, divisions [5, 6], 5,001 bars): refused]
    request:  241 bytes (0.00 MiB) in UTF-8 (the byte cap is 1,048,576)
    response: 266 bytes (0.00 MiB) in UTF-8; 266 UTF-16 code units (0.0% of the viewer worker's cap of 8,388,608; within the cap)
    handleRequest call time: first call 0.4 ms; second call (same request) 0.1 ms; no verdict
    WebAssembly linear memory after the first call 233,111,552 bytes (222.31 MiB); after the second 233,111,552 bytes (222.31 MiB)
  [count of the same 5,001 bars (answers above the cap)]
    request:  240 bytes (0.00 MiB) in UTF-8 (the byte cap is 1,048,576)
    response: 163 bytes (0.00 MiB) in UTF-8; 163 UTF-16 code units (0.0% of the viewer worker's cap of 8,388,608; within the cap)
    handleRequest call time: first call 0.3 ms; second call (same request) 0.1 ms; no verdict
    WebAssembly linear memory after the first call 233,111,552 bytes (222.31 MiB); after the second 233,111,552 bytes (222.31 MiB)
  WebAssembly linear memory of the module instance (the instance's exported memory, buffer.byteLength; it never shrinks, so the last figure is the case's peak):
    before the first call:     1,114,112 bytes (1.06 MiB)
    after the last call:       233,111,552 bytes (222.31 MiB)
  Node process resident set size (the whole process, a separate figure; never added to the linear memory):
    at process start:          55,820,288 bytes (53.23 MiB)
    before the first call:     65,601,536 bytes (62.56 MiB)
    after the last call:       571,064,320 bytes (544.61 MiB)
    peak of the process:       571,064,320 bytes (544.61 MiB)  (process.resourceUsage().maxRSS, 557,680 KiB; over the whole case, so it includes this script's own generation, parse and recomputation)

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
    handleRequest call time: first call 5.8 ms; second call (same request) 0.3 ms; no verdict
    WebAssembly linear memory after the first call 1,179,648 bytes (1.13 MiB); after the second 1,179,648 bytes (1.13 MiB)
  [count of a million bars (TA, divisions [5, 6])]
    request:  242 bytes (0.00 MiB) in UTF-8 (the byte cap is 1,048,576)
    response: 169 bytes (0.00 MiB) in UTF-8; 169 UTF-16 code units (0.0% of the viewer worker's cap of 8,388,608; within the cap)
    handleRequest call time: first call 0.1 ms; second call (same request) 0.0 ms; no verdict
    WebAssembly linear memory after the first call 1,179,648 bytes (1.13 MiB); after the second 1,179,648 bytes (1.13 MiB)
  [count of one bar, the 64 high divisors (TW)]
    request:  683 bytes (0.00 MiB) in UTF-8 (the byte cap is 1,048,576)
    response: 162 bytes (0.00 MiB) in UTF-8; 162 UTF-16 code units (0.0% of the viewer worker's cap of 8,388,608; within the cap)
    handleRequest call time: first call 9.5 ms; second call (same request) 8.0 ms; no verdict
    WebAssembly linear memory after the first call 1,310,720 bytes (1.25 MiB); after the second 1,310,720 bytes (1.25 MiB)
  [count of a million bars, the 64 high divisors (TW)]
    request:  689 bytes (0.00 MiB) in UTF-8 (the byte cap is 1,048,576)
    response: 180 bytes (0.00 MiB) in UTF-8; 180 UTF-16 code units (0.0% of the viewer worker's cap of 8,388,608; within the cap)
    handleRequest call time: first call 7.9 ms; second call (same request) 7.7 ms; no verdict
    WebAssembly linear memory after the first call 1,310,720 bytes (1.25 MiB); after the second 1,310,720 bytes (1.25 MiB)
  WebAssembly linear memory of the module instance (the instance's exported memory, buffer.byteLength; it never shrinks, so the last figure is the case's peak):
    before the first call:     1,114,112 bytes (1.06 MiB)
    after the last call:       1,310,720 bytes (1.25 MiB)
  Node process resident set size (the whole process, a separate figure; never added to the linear memory):
    at process start:          55,951,360 bytes (53.36 MiB)
    before the first call:     75,005,952 bytes (71.53 MiB)
    after the last call:       85,901,312 bytes (81.92 MiB)
    peak of the process:       85,884,928 bytes (81.91 MiB)  (process.resourceUsage().maxRSS, 83,872 KiB; over the whole case, so it includes this script's own generation, parse and recomputation)

==== phase, 10,000 instants ====

CHECKS
  [phase, 10,000 instants in three forms (TB, a cycle of 3/4 bar from the anchor bar 2 span 3 fraction 1/3)]
    10,000 of 10,000 points equal to the BigInt recomputation (cycle = floor((t - anchor) / cycle), phase = the exact remainder, coordinate of t), in request order
    cycle summary: cycleFrames 496125/8, loopCycles 8, loopFrames 496125
    coverage inside this batch: 6 negative cycle indices, 45 instants at phase exactly 0

MEASURED (this run; Node, not a browser)
  succeeded: yes
  [phase, 10,000 instants in three forms (TB, a cycle of 3/4 bar from the anchor bar 2 span 3 fraction 1/3)]
    request:  660,407 bytes (0.63 MiB) in UTF-8 (the byte cap is 1,048,576)
    response: 1,526,059 bytes (1.46 MiB) in UTF-8; 1,526,059 UTF-16 code units (18.2% of the viewer worker's cap of 8,388,608; within the cap)
    handleRequest call time: first call 66.6 ms; second call (same request) 45.1 ms; no verdict
    WebAssembly linear memory after the first call 8,847,360 bytes (8.44 MiB); after the second 8,847,360 bytes (8.44 MiB)
  WebAssembly linear memory of the module instance (the instance's exported memory, buffer.byteLength; it never shrinks, so the last figure is the case's peak):
    before the first call:     1,114,112 bytes (1.06 MiB)
    after the last call:       8,847,360 bytes (8.44 MiB)
  Node process resident set size (the whole process, a separate figure; never added to the linear memory):
    at process start:          56,033,280 bytes (53.44 MiB)
    before the first call:     80,379,904 bytes (76.66 MiB)
    after the last call:       108,511,232 bytes (103.48 MiB)
    peak of the process:       108,494,848 bytes (103.47 MiB)  (process.resourceUsage().maxRSS, 105,952 KiB; over the whole case, so it includes this script's own generation, parse and recomputation)

==== unphase, 10,000 items ====

CHECKS
  [unphase, 10,000 items (TB, a cycle of 3/4 bar from the anchor bar 2 span 3 fraction 1/3, divisions [5, 7], nearest)]
    10,000 of 10,000 points equal to the BigInt recomputation (anchor + (cycle + phase) x cycle, as a position with nearestFrame and divisions), in request order
    cycle summary: cycleFrames 496125/8, loopCycles 8, loopFrames 496125; unavailableSpans empty
    coverage inside this batch: 1 negative cycle indices (down to -2); cycles up to 1,299,997

MEASURED (this run; Node, not a browser)
  succeeded: yes
  [unphase, 10,000 items (TB, a cycle of 3/4 bar from the anchor bar 2 span 3 fraction 1/3, divisions [5, 7], nearest)]
    request:  634,167 bytes (0.60 MiB) in UTF-8 (the byte cap is 1,048,576)
    response: 3,104,556 bytes (2.96 MiB) in UTF-8; 3,104,556 UTF-16 code units (37.0% of the viewer worker's cap of 8,388,608; within the cap)
    handleRequest call time: first call 66.3 ms; second call (same request) 46.8 ms; no verdict
    WebAssembly linear memory after the first call 17,039,360 bytes (16.25 MiB); after the second 17,039,360 bytes (16.25 MiB)
  WebAssembly linear memory of the module instance (the instance's exported memory, buffer.byteLength; it never shrinks, so the last figure is the case's peak):
    before the first call:     1,114,112 bytes (1.06 MiB)
    after the last call:       17,039,360 bytes (16.25 MiB)
  Node process resident set size (the whole process, a separate figure; never added to the linear memory):
    at process start:          56,098,816 bytes (53.50 MiB)
    before the first call:     80,478,208 bytes (76.75 MiB)
    after the last call:       123,273,216 bytes (117.56 MiB)
    peak of the process:       123,273,216 bytes (117.56 MiB)  (process.resourceUsage().maxRSS, 120,384 KiB; over the whole case, so it includes this script's own generation, parse and recomputation)

==== coincidence, 16 cycles, 1,000 points ====

CHECKS
  [coincidence, 16 cycles in five units, 1,000 points (TA, anchor bar 2 span 2, divisions [5, 6], nearest)]
    period 80640000 frames = 840 bars: the BigInt lcm of the 16 lengths (lcm(a/b, c/d) = lcm(a, c) / gcd(b, d), folded); minimal, because the gcd of period / length over the 16 cycles is 1
    1,000 of 1,000 points equal to anchor + k x period (k = 0 first, the anchor), each a whole number of every one of the 16 cycles from the anchor; the last is in bar 839162
    periodSeconds equals the period over the sample rate; no periodSpans (not every cycle is in spans); unavailableSpans empty

MEASURED (this run; Node, not a browser)
  succeeded: yes
  [coincidence, 16 cycles in five units, 1,000 points (TA, anchor bar 2 span 2, divisions [5, 6], nearest)]
    request:  1,338 bytes (0.00 MiB) in UTF-8 (the byte cap is 1,048,576)
    response: 295,295 bytes (0.28 MiB) in UTF-8; 295,295 UTF-16 code units (3.5% of the viewer worker's cap of 8,388,608; within the cap)
    handleRequest call time: first call 8.1 ms; second call (same request) 2.6 ms; no verdict
    WebAssembly linear memory after the first call 2,949,120 bytes (2.81 MiB); after the second 2,949,120 bytes (2.81 MiB)
  WebAssembly linear memory of the module instance (the instance's exported memory, buffer.byteLength; it never shrinks, so the last figure is the case's peak):
    before the first call:     1,114,112 bytes (1.06 MiB)
    after the last call:       2,949,120 bytes (2.81 MiB)
  Node process resident set size (the whole process, a separate figure; never added to the linear memory):
    at process start:          56,262,656 bytes (53.66 MiB)
    before the first call:     65,077,248 bytes (62.06 MiB)
    after the last call:       82,116,608 bytes (78.31 MiB)
    peak of the process:       82,100,224 bytes (78.30 MiB)  (process.resourceUsage().maxRSS, 80,176 KiB; over the whole case, so it includes this script's own generation, parse and recomputation)

==== a 1,010,000-bar timeline read as windows sized by count ====

CHECKS
  [read 1,431 windows from the origin to the endpoint of the 1,010,000-bar timeline]
    probe: a 100-bar window at the end of the timeline took 1,069,371 UTF-16 code units, 267.3 per position, so a window of at most 28,239 positions (90% of the cap at that size) is sized with count
    every window: 53,072 count requests in all sized the windows (a binary search for the largest end with at most 28,239 positions) and the last count of each equals the integer model's count; the response text holds exactly that many positions; its length is within the cap
    30 windows (every 50th, the first and the last) compared in full with the integer recomputation, position by position
    the windows are consecutive and half-open (each starts at the previous end) and the last ends at the endpoint 96,960,000,000; the counts add up to 40,400,000 = 40,400,000 (40 ticks x 1,010,000 bars)

MEASURED (this run; Node, not a browser)
  succeeded: yes
  time per window (the `window` handleRequest call alone; the verification and the count requests are outside it), no verdict:
    windows read: 1,431; timed: 1,431; p50 31.719 ms, p95 33.153 ms, p99 34.389 ms, worst 40.499 ms
    positions a window: 18,230 to 28,239; response size a window: 4,873,051 to 7,548,458 UTF-16 code units (largest 90.0% of the viewer worker's cap of 8,388,608)
    the count requests that sized the windows: 53,072 in all, 1480.1 ms in all (0.028 ms each)
    the whole read, wall time including the verification: 52271.9 ms
  WebAssembly linear memory of the module instance (the instance's exported memory, buffer.byteLength):
    before the first call:     1,114,112 bytes (1.06 MiB)
    after the last call:       40,894,464 bytes (39.00 MiB)  (it never shrinks, so this is the peak)
  Node process resident set size (a separate figure; never added to the linear memory):
    at process start:          56,197,120 bytes (53.59 MiB)
    before the first call:     58,425,344 bytes (55.72 MiB)
    after the last call:       382,156,800 bytes (364.45 MiB)
    peak of the process:       493,649,920 bytes (470.78 MiB)  (process.resourceUsage().maxRSS, 482,080 KiB; includes this script's own parsing and recomputation)

SUMMARY of the measured figures (Node and the compiled WebAssembly bridge only; sizes in bytes, times in ms, no verdict)
  | case / step | request bytes | response bytes | response UTF-16 | first call | second call | linear memory after |
  |-------------|---------------|----------------|-----------------|------------|-------------|---------------------|
  | window of 200,000 positions (TA, divisions [6], [0, 800,000,000)) | 239 | 51,381,004 | 51,381,004 | 368.4 | 226 | 222.31 MiB |
  | window of 200,040 positions (TA, divisions [5, 6], 5,001 bars): refused | 241 | 266 | 266 | 0.4 | 0.1 | 222.31 MiB |
  | count of the same 5,001 bars (answers above the cap) | 240 | 163 | 163 | 0.3 | 0.1 | 222.31 MiB |
  | count of a million bars, CT3 (TW, divisions [1,000,000, 250,000, 3]) | 258 | 178 | 178 | 5.8 | 0.3 | 1.13 MiB |
  | count of a million bars (TA, divisions [5, 6]) | 242 | 169 | 169 | 0.1 | 0 | 1.13 MiB |
  | count of one bar, the 64 high divisors (TW) | 683 | 162 | 162 | 9.5 | 8 | 1.25 MiB |
  | count of a million bars, the 64 high divisors (TW) | 689 | 180 | 180 | 7.9 | 7.7 | 1.25 MiB |
  | phase, 10,000 instants in three forms (TB, a cycle of 3/4 bar from the anchor bar 2 span 3 fraction 1/3) | 660,407 | 1,526,059 | 1,526,059 | 66.6 | 45.1 | 8.44 MiB |
  | unphase, 10,000 items (TB, a cycle of 3/4 bar from the anchor bar 2 span 3 fraction 1/3, divisions [5, 7], nearest) | 634,167 | 3,104,556 | 3,104,556 | 66.3 | 46.8 | 16.25 MiB |
  | coincidence, 16 cycles in five units, 1,000 points (TA, anchor bar 2 span 2, divisions [5, 6], nearest) | 1,338 | 295,295 | 295,295 | 8.1 | 2.6 | 2.81 MiB |
  | long-read: 1,431 windows, p50 / p95 / p99 / worst 31.719 / 33.153 / 34.389 / 40.499 ms | (see the case) | 7,548,458 (largest) | 7,548,458 (largest) | per window | - | 39.00 MiB |

  | case | linear memory before | linear memory after (peak) | Node resident, peak of the process |
  |------|----------------------|----------------------------|------------------------------------|
  | window-cap | 1.06 MiB | 222.31 MiB | 544.61 MiB |
  | count-bars | 1.06 MiB | 1.25 MiB | 81.91 MiB |
  | phase | 1.06 MiB | 8.44 MiB | 103.47 MiB |
  | unphase | 1.06 MiB | 16.25 MiB | 117.56 MiB |
  | coincidence | 1.06 MiB | 2.81 MiB | 78.30 MiB |
  | long-read | 1.06 MiB | 39.00 MiB | 470.78 MiB |

CONTRACT FIGURES (computed by the contract, NOT measured; shown apart from the measured ones)
  | quantity | kind | value |
  |----------|------|-------|
  | WI5b: the 200,000-position window, response bytes | computed | 51,381,005 |
  | the 64-value high-divisor workload: distinct reduced denominators | computed | 2,039 |
  | the 64-value high-divisor workload: ticks a span, a bar, a million bars | computed | 28428240, 113712960, 113712960000000 |
  comparison: the measured window response is 51,381,004 bytes, the contract's computed figure 51,381,005, difference -1 bytes (a computed figure that counts a trailing newline is 1 byte longer than the bridge's text)

NOT MEASURED HERE: browser memory, browser timing, the viewer worker's behaviour with these operations, CLI timing, native timing. The viewer worker's response cap (8,388,608 UTF-16 code units) is a constraint for any viewer integration of these operations; the figures above say how each measured response compares with it.

batch-wasm-0-4: every check passed.
RESULT-JSON {"script":"batch-wasm-0-4","quick":false,"passed":true,"environment":{"commit":"aeaf67a26a1a061c594f62c4d07ce1394254e3e5","uncommittedChanges":"YES","node":"v26.3.0","wasmBindgen":"wasm-bindgen 0.2.130","rustc":"rustc 1.93.1 (01f6ddf75 2026-02-11)","machine":"darwin/arm64, Apple M1 Pro, 10 logical cores, 32 GiB","wasmBytes":577250,"wasmWritten":"2026-12-08T04:30:32.292Z"},"cases":{"window-cap":{"case":"window-cap","succeeded":true,"failure":null,"steps":[{"label":"window of 200,000 positions (TA, divisions [6], [0, 800,000,000))","requestBytes":239,"responseBytes":51381004,"responseUtf16":51381004,"firstMs":368.4,"secondMs":226,"stalled":false,"linearAfterFirst":233111552,"linearAfterSecond":233111552},{"label":"window of 200,040 positions (TA, divisions [5, 6], 5,001 bars): refused","requestBytes":241,"responseBytes":266,"responseUtf16":266,"firstMs":0.4,"secondMs":0.1,"stalled":false,"linearAfterFirst":233111552,"linearAfterSecond":233111552},{"label":"count of the same 5,001 bars (answers above the cap)","requestBytes":240,"responseBytes":163,"responseUtf16":163,"firstMs":0.3,"secondMs":0.1,"stalled":false,"linearAfterFirst":233111552,"linearAfterSecond":233111552}],"linearMemoryBefore":1114112,"linearMemoryAfter":233111552,"rssAtStart":55820288,"rssAfter":571064320,"maxRssBytes":571064320},"count-bars":{"case":"count-bars","succeeded":true,"failure":null,"steps":[{"label":"count of a million bars, CT3 (TW, divisions [1,000,000, 250,000, 3])","requestBytes":258,"responseBytes":178,"responseUtf16":178,"firstMs":5.8,"secondMs":0.3,"stalled":false,"linearAfterFirst":1179648,"linearAfterSecond":1179648},{"label":"count of a million bars (TA, divisions [5, 6])","requestBytes":242,"responseBytes":169,"responseUtf16":169,"firstMs":0.1,"secondMs":0,"stalled":false,"linearAfterFirst":1179648,"linearAfterSecond":1179648},{"label":"count of one bar, the 64 high divisors (TW)","requestBytes":683,"responseBytes":162,"responseUtf16":162,"firstMs":9.5,"secondMs":8,"stalled":false,"linearAfterFirst":1310720,"linearAfterSecond":1310720},{"label":"count of a million bars, the 64 high divisors (TW)","requestBytes":689,"responseBytes":180,"responseUtf16":180,"firstMs":7.9,"secondMs":7.7,"stalled":false,"linearAfterFirst":1310720,"linearAfterSecond":1310720}],"linearMemoryBefore":1114112,"linearMemoryAfter":1310720,"rssAtStart":55951360,"rssAfter":85901312,"maxRssBytes":85884928},"phase":{"case":"phase","succeeded":true,"failure":null,"steps":[{"label":"phase, 10,000 instants in three forms (TB, a cycle of 3/4 bar from the anchor bar 2 span 3 fraction 1/3)","requestBytes":660407,"responseBytes":1526059,"responseUtf16":1526059,"firstMs":66.6,"secondMs":45.1,"stalled":false,"linearAfterFirst":8847360,"linearAfterSecond":8847360}],"linearMemoryBefore":1114112,"linearMemoryAfter":8847360,"rssAtStart":56033280,"rssAfter":108511232,"maxRssBytes":108494848},"unphase":{"case":"unphase","succeeded":true,"failure":null,"steps":[{"label":"unphase, 10,000 items (TB, a cycle of 3/4 bar from the anchor bar 2 span 3 fraction 1/3, divisions [5, 7], nearest)","requestBytes":634167,"responseBytes":3104556,"responseUtf16":3104556,"firstMs":66.3,"secondMs":46.8,"stalled":false,"linearAfterFirst":17039360,"linearAfterSecond":17039360}],"linearMemoryBefore":1114112,"linearMemoryAfter":17039360,"rssAtStart":56098816,"rssAfter":123273216,"maxRssBytes":123273216},"coincidence":{"case":"coincidence","succeeded":true,"failure":null,"steps":[{"label":"coincidence, 16 cycles in five units, 1,000 points (TA, anchor bar 2 span 2, divisions [5, 6], nearest)","requestBytes":1338,"responseBytes":295295,"responseUtf16":295295,"firstMs":8.1,"secondMs":2.6,"stalled":false,"linearAfterFirst":2949120,"linearAfterSecond":2949120}],"linearMemoryBefore":1114112,"linearMemoryAfter":2949120,"rssAtStart":56262656,"rssAfter":82116608,"maxRssBytes":82100224},"long-read":{"case":"long-read","succeeded":true,"failure":null,"summary":{"windows":1431,"target":28239,"totalPositions":40400000,"fullyCompared":30,"p50":31.71912500000326,"p95":33.15337500000169,"p99":34.38916700000118,"worst":40.499041999999996,"minUnits":4873051,"maxUnits":7548458,"minPositions":18230,"maxPositions":28239,"countCalls":53072,"countMs":1480.0657369990822,"timedWindows":1431,"stalls":[],"wallMs":52271.9},"linearMemoryBefore":1114112,"linearMemoryAfter":40894464,"rssAtStart":56197120,"rssAfter":382156800,"maxRssBytes":493649920}}}
