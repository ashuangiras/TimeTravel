# Tech Stack Decisions — u4-cross-surface-checks

The technology choices and quality gates for Bolt 4 (unit U4). There is no new technology: U4 uses what U1 to U3 chose.

## Sources

- **REQ** NFR7 (platform and build), NFR8 (quality gates), NFR9 (cost and delivery); **NQ** `nfr-requirements-questions.md` (Q1, Q2); **U1, U2, U3** tech stack decisions.

## Decisions

| ID | Decision | Rationale | Source |
|----|----------|-----------|--------|
| NFR9.2 | **No new dependency.** `RecordedSet` uses `serde`, `serde_json` and the standard library (a `HashMap` keyed by the lookup key) in the contract crate, which already depends on them. The real-process and Node checks use `std::process` and the existing Node runner. The reference model keeps its test-only `num-rational` in the **engine** crate. `Cargo.lock` and the licence record do not change. | Nothing to add to the lock file or the confinement checks (step 3b); the contract crate stays buildable for WebAssembly. | REQ NFR9, NQ Q1 |
| NFR9.3 | **The model is not shared with the CLI crate** (owner decision, Q1 of NFR Requirements). The check of divisions 24,000 and 24,001 is split: the **engine crate's** test requires the library's full result for the committed request to equal the independent reference model's; the **CLI crate's** test requires the real program and the compiled bridge to equal the library's result for the same request. The same committed request file is read by both and each test asserts its content. The large expected result is never committed to Git and is never written by the library or the model (the bridge's answer passes through a scratch file under `target/`, removed after the comparison). | Keeps the model independent of the engine's arithmetic and the dependency confinement unchanged; the library is already the comparison point for the whole matrix. | NQ Q1, FD BR3.4 |
| NFR7.1 | Apple-silicon macOS is the verified platform. The new checks are verified there; no other platform is verified. | Delivery is local. | REQ NFR7 |
| NFR7.2 | Node stays the local test runner for the compiled bridge; no other runner is added. Process checks are written in Rust with a bounded wait. One shared test-support module (`crates/timetravel-cli/tests/support/mod.rs`) holds the bounded-wait helper for `process.rs` and `agreement.rs`. | One fewer moving part in the pre-merge command. | U1 NFR7.2, FD BR3.5 |
| NFR8.2 | **Quality gates stay.** The new checks run in `bash scripts/check.sh`: the lookup, the recorded examples, the error matrix and its completeness test in steps 4 and 5; the matrix and the 24,000/24,001 tests in a new **step 4c** that runs only the named test files with `--ignored` (never workspace-wide) and fails if it ran no test. The 80% line-coverage floor stays scoped to the engine, `EngineApi`, the contract and the decoder, so the lookup counts toward it. Clippy warnings fail the command; formatting is checked. | One documented local command; per-step times are printed. | REQ NFR8, NQ Q2 |
| NFR8.3 | **Contract documents:** the lookup key rule and the amended 24,000/24,001 sentence in the contract summary's C4 are prose, so no test reads them; the lookup tests pin the key rule's behaviour (S8 to S13), the vocabulary test keeps the rule and limits tables in step, and the amended text is checked at review. The contract version stays `0.1` because no field, code or rule name changes. | Keeps the contract summary and the code in step as far as a test can. | FD BR2.3 |
| NFR8.10 | **Test-first ordering (team practice).** For `RecordedSet` and its lookup, the failing tests (S8 to S13, the build-failure kinds, the no-panic test) are written and committed before the behaviour, against a stub; the recorded-example, matrix and error-matrix checks are written first against the current surfaces. Code Generation's plan orders the work that way. | The plan's order and the commit history of the Bolt branch. | team Testing Posture, FD "Order of the work" |
| NFR8.9 | **File formats:** recorded examples are one JSON file each (the C4 shape) written by one regenerate command from the reference model in a fixed layout, so regenerating reproduces the committed bytes; the matrix stays plain-text JSON Lines. | Committed data stays small, reviewable and reproducible. | FD BR1.3, owner decision (U2 Q3) |

## Not chosen

- **Sharing the reference model with the CLI crate** by including the file with `#[path]` and adding `num-rational` there (changes `Cargo.lock` and the confinement check, compiles the model twice).
- **A new test-only workspace crate** for the model (moves the approved model and changes the workspace layout and coverage scope).
- **A property-testing or snapshot crate** for the lookup. Plain tests are enough; random requests for the no-panic check come from a small generator written in the contract crate's own tests (the engine's seeded generator is not reachable from there).

## Assumptions & Open Questions

- The names of the recorded files and of the added error cases are chosen in Code Generation. [assumption]
- The exact layout of the regenerate command's files is fixed in Code Generation within NFR8.9. [assumption]
