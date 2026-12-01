# NFR Requirements Questions — u3-surfaces

Reference: the unit's functional design (`../functional-design/`), the requirements (NFR1 to NFR10), the contract (C2, C3), and what U2 measured and decided (`../../u2-engine-and-contract/nfr-requirements/`, the B2 checkpoint evidence).

U3 changes no engine code and no bridge code, so most non-functional targets are inherited and are not asked again: exactness and the contract limits stay as U2 left them; the tool and the bridge never panic on any input (the runner catches a panic anyway); the 50 ms p95 target for the typical request is met (0.10 ms native, 0.25 ms in Chrome); the heavy-case latency figures are provisional targets for the engine and the bridge, memory and response size stay measurements; no unsafe code; text is plain text; the tool and the bridge send nothing over a network, store nothing and write no log; the 200,000-position limit stays; Safari, VoiceOver and the other browser items stay unverified.

One thing is genuinely open.

## Q1. [Architect] Should U3 measure the command line tool itself on the large results?

Context: U2 measured the engine natively and through the bridge (cases a to g). The tool adds the cost of reading standard input, building the whole result text before writing it (settled: nothing is written until the result is complete), and writing it to a pipe. For the largest results (54 to 60 MB of text) that writing and the memory held for the text are real, and the tool is the one surface nobody has timed end to end. You made the heavy-case latency figures provisional targets for the named benchmarks, and kept memory and response size as measurements.

- A. Yes, measure only. Add the tool to the existing timing program's cases: start the real program for the typical request and for the heavy cases (c, e, f and g), read its output through a pipe, and record warm p50 and p95 and peak memory, as measurements with no target and no gate. Reported at the checkpoint beside the native and bridge figures
- B. Yes, with provisional targets: as A, and apply the same provisional latency targets as for native (500 ms p95 for c, e and f, 10 ms for g) plus the process start-up cost for the typical request (a target of 50 ms p95 end to end for the typical request, the project's existing target). Still not a gate
- C. No. The tool adds only reading and writing text around the same engine call; the native figures already describe the work, and a new measurement adds a process start to a case that is only I/O
- X. Other (please specify)

[Answer]: A. Measure the CLI end to end. Use the real `timetravel` executable for the typical request and cases c, e, f, and g. Run repeated invocations with warm system caches and a fresh process each time. Include process startup, stdin, computation, JSON serialization, and writing the full result to a drained pipe. Record p50, p95, peak CLI process memory, and response bytes on the reference MacBook. Keep these as baselines, with no new CLI latency target or merge gate. The existing 50 ms p95 target remains scoped to the typical library and WebAssembly requests. (2026-12-01T15:28:25Z, **Mode:** chat)
