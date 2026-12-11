# Performance test instructions: roadmap stage 0a

Not applicable. This stage adds a test-only crate and a standalone script and changes no code path of the engine, contract, command-line tool, bridge or viewer. No performance target is affected. The measured aims (the five-minute `check.sh` aim, 50 ms p95, 60 FPS) stay measurements and not gates; the full check took 21 min 30 s on `3c69d4e`, a measured miss of the aim, and no cause was investigated here (the new crate's tests add about 75 s of debug-build test time).
