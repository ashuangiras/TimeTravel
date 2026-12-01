# Tech Stack Decisions — u3-surfaces

The technology choices and quality gates for Bolt 3 (unit U3). There is no new technology: U3 uses what U1 and U2 chose.

## Sources

- **REQ** NFR7 (platform and build), NFR8 (quality gates), NFR9 (cost and delivery); **NQ** `nfr-requirements-questions.md` (Q1); **U1** and **U2** tech stack decisions.

## Decisions

| ID | Decision | Rationale | Source |
|----|----------|-----------|--------|
| NFR9.2 | **No new dependency.** The argument check uses only the Rust standard library (`std::env::args_os`, `std::ffi::OsString`); the real-process tests use `std::process` with the program that Cargo builds for the test; the measurement of the tool extends the existing timing program (which uses the workspace's own crates and the standard library) or sits beside it, and reads peak memory the same way as U2 (`/usr/bin/time -l` on macOS). | Nothing to add to the lock file, the licence record or the confinement checks; keeps the toolchain open source and local. | REQ NFR9, U2 NFR9.1 |
| NFR7.1 | Apple-silicon macOS is the verified platform. The new behaviour (the argument refusal and its real-process test) is verified there; no other platform is verified. | Delivery is local. | REQ NFR7 |
| NFR7.2 | Node stays the local test runner for the compiled bridge (U1); no other test runner is added. The real-process test with an open standard input is written in Rust with a bounded wait, so it needs nothing outside the Cargo test harness. | One fewer moving part in the pre-merge command. | U1 NFR7.2, FD BR4.2 |
| NFR8.2 | **Quality gates stay.** The new tests run in `bash scripts/check.sh` step 4 (tests; step 4b is only the engine's forced-wide run and does not run U3's tests); the 80% line-coverage floor stays scoped to the engine, `EngineApi`, the contract and the decoder, so the tool and the bridge are covered by their required tests, not by the percentage; Clippy warnings fail the command; formatting is checked; the contract's vocabulary test and the documentation tests cover the new rule name. The pre-merge run stays about five minutes. | One documented local command; per-step times are printed. | REQ NFR8, U2 infrastructure design |
| NFR8.3 | The one contract change (the rule name `unexpected-argument` under `malformed-request`, the additive-change sentence and the arguments line in C2) is covered by the vocabulary test, which parses the contract summary's rule table. | Keeps the contract summary and the code in step. | FD BR1.2 |

## Not chosen

- **A command line argument parser crate.** The tool has no options; a parser would add a dependency and a second behaviour for `--help`, which the decision for Q1 of Functional Design rejects.
- **A process-testing helper crate.** Cargo already provides the path to the built program to the tests, and the helper needed (keep standard input open and poll with a bound) is a few lines of standard library.

## Assumptions & Open Questions

- Which tests go into which file is decided in Code Generation. [assumption]
