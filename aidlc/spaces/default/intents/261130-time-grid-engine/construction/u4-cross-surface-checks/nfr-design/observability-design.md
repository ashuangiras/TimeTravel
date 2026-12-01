# Observability Design — u4-cross-surface-checks

What the checks print so a failure or a slow step can be understood. The product keeps no log and no metric. Detailed IDs are `OD` (this file).

## Sources

- **NR** `../nfr-requirements/observability-requirements.md` (NFR8.4 to NFR8.8, NFR10.14).
- **FD** `../functional-design/rules.md` (BR3.1, BR3.3, BR4.2); **U3** `../../u3-surfaces/nfr-design/observability-design.md`.

## Design decisions

| ID | Decision | Why | Requirements |
|----|----------|-----|--------------|
| OD1 | **Step 4c has its own `run_step` timer and a line per command** with its test count and its time; the final "Step times" table lists it. The first implementation run records the step 4c time and the total. | NFR8.4. | NFR8.4 |
| OD2 | **Difference reports are short and exact.** A matrix difference prints: line number, section name (`worked-examples`, `nfr2-matrix`, `seeded`, `deliberately-refused`), the surface that differs, both lengths and the offset and an 80-byte window of the first difference. An error-case difference prints the case name and the expected and actual code and rule or limit name. A recorded-example difference prints the example name and the field path that differs. A completeness failure prints the missing or unknown (code, name) pair. | NFR8.5 to NFR8.7. | NFR8.5, NFR8.6, NFR8.7 |
| OD3 | **The test that checks the reports exists.** One test feeds the comparison helper a deliberately altered surface answer and requires the message to contain the line, section, surface and offset. | Reports are part of the behaviour. | NFR8.5 |
| OD4 | **The checkpoint report has a fixed shape** (as for B3): tests and engine-scope coverage; every step time with step 4c and the total against 90 s and about five minutes; matrix and error-matrix agreement (counts and surfaces); the lookup tests with the set build time and mean lookup time (PD9); committed data against the 2 MB aim; the departure of divisions 24,000 and 24,001 (functional design Q2); the unverified browser items. It is written in `checkpoint-evidence.md` with a short summary in `docs/checkpoints/`. | NFR8.8. | NFR8.8 |
| OD5 | **Nothing is logged by the product.** The lookup prints nothing; test output comes only from the test harness and the step timers; the regenerate commands print one line per file written. | NFR10.14. | NFR10.14 |
| OD6 | **Platform is stated, not assumed.** The checkpoint report names the machine (Apple-silicon MacBook), the macOS, Rust, Node and wasm-bindgen versions and says that no other platform was run. | NFR7.1. | NFR7.1 |
| OD7 | **Design-level quality gates are named once.** The new checks run in `bash scripts/check.sh` (steps 4, 4c and 5); the 80% line-coverage floor stays scoped to the engine, `EngineApi`, the contract and the decoder; Clippy warnings and formatting fail the command; the contract summary's C4 text is prose, checked at review, with the key rule pinned by the lookup tests (S8 to S13); no new dependency, so the licence record is unchanged. | NFR8.2, NFR8.3, NFR9.2, NFR9.3. | NFR8.2, NFR8.3, NFR9.2, NFR9.3 |
| OD8 | **File formats are fixed.** Each recorded example is one JSON file in the C4 shape written by one regenerate command in a fixed layout (reproducible bytes, no timestamp); the matrix stays JSON Lines. | NFR8.9. | NFR8.9 |

## Not designed

- Metrics, tracing, dashboards, alerts.

## Assumptions & Open Questions

- None.
