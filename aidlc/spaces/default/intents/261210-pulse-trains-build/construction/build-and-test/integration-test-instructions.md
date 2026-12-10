# Integration test instructions: contract 0.8, pulse trains (A2)

Standard strategy: the key boundaries and the cross-unit interaction. There is one stage-level record and no deployed service; the boundaries are the four surfaces that answer a request, the version gates, and the data files the tests read.

## The boundaries and their tests

| Boundary | What is checked | Command |
|---|---|---|
| Library, real command-line program, bridge text entry and compiled WebAssembly bridge (run in Node) | every 0.8 pulse case, the committed 0.8 fixtures and the 0.8 matrix give identical text on all four surfaces, equal to the written expectation; includes PT1, PT2, PT13, PT8b, CL4, GV1, the 10,000-limit refusal, PC3 and the legacy gates | `cargo test -p timetravel-cli --locked --test agreement` (57 tests; needs Node and the built bridge module: `bash scripts/build-bridge-module.sh`, run by `check.sh` step 3) |
| Cross-surface matrix | 821 requests and divisions 24,000 and 24,001 agree between library, program and bridge | `cargo test -p timetravel-cli --locked --test matrix -- --ignored` (`check.sh` step 4c) |
| Versions 0.1 to 0.7 against 0.8 | `pulses` and `pulse-count` at 0.2 to 0.7 answer as an unknown operation, at 0.1 as `unknown-field`; the other three gates inherit 0.7; the ten earlier operations at 0.7 and 0.8 differ only by the version | `cargo test -p timetravel-engine --locked --test pulses_gate --test pulses_compat --test replay_0_8` |
| Frozen records | recorded answers of 0.1 to 0.7 replayed as written and rewritten to 0.8 with the named exception classes | `cargo test -p timetravel-engine --locked --test replay_0_8 -- --nocapture` |
| Fixtures, generators and manifests | each committed fixture gives its recorded outcome; manifests pin every file; a generator rerun changes nothing | `cargo test -p timetravel-engine --locked --test fixtures`; the generators in the order of `build-instructions.md` |
| Contract to engine (typed and decoded entries) | the typed request and the decoded request give the same answer | `cargo test -p timetravel-engine --locked --test pulses_typed` |
| Release binary against the previous release | 20,000 seeded requests: versions 0.1 to 0.7 byte for byte, 0.8 equals 0.7 with the version changed | `python3 aidlc/spaces/default/intents/261210-pulse-trains-build/construction/code-generation/differential-a54f9f4.py 20000 20261210` (needs the `a54f9f4` release build in `target/diff-a54f9f4`, built in a temporary worktree and removed afterwards) |
| Independent oracle | the engine's expected tables equal the exact-Fraction model | `PYTHONDONTWRITEBYTECODE=1 python3 aidlc/spaces/default/intents/261209-pulse-trains-a2/inception/contract-design/pulse_oracle.py` and `.../261210-pulse-trains-build/construction/build-and-test/oracle_compare.py` |
| JSON Schemas | 0.8 request and outcome schemas accept the real documents and refuse the invalid ones | `python3 aidlc/spaces/default/intents/261210-pulse-trains-build/construction/build-and-test/validate_schemas_0_8.py` (needs `jsonschema`, see `build-instructions.md`) |
| Clean delivery | a fresh clone of the exact commit builds, tests and serves | `bash scripts/verify-clean-checkout.sh <commit>`; accepted only with `Full run: yes` |

## Setup and test data

- No external service, container or credential. Node (pinned) runs the compiled bridge; `check.sh` step 0 reports the versions.
- Test data: the committed files under `fixtures/` (2,990,126 bytes with the other test data, cap 3,000,000) and the cases built at run time inside the test sources. The frozen records under `fixtures/compat/` are read and never written.

## Coverage targets

Engine line coverage at or above 80% (exact arithmetic, engine, EngineApi, shared contract, decoder), measured by the full-suite command of `check.sh` step 5; the approved acceptance cases are required independently of the percentage.

## Not covered here

Real-browser behaviour (nothing in the viewer changed), a real WebAssembly trap outside Node, and deployment: none is part of this build.
