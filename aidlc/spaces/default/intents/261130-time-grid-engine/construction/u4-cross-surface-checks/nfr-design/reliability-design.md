# Reliability Design — u4-cross-surface-checks

How U4's lookup and checks stay correct, fail loudly and cannot pass by accident. Detailed IDs are `RD` (this file).

## Sources

- **NR** `../nfr-requirements/reliability-requirements.md` (NFR10.7 to NFR10.13, NFR1.1), `performance-requirements.md` (NFR3.6, NFR3.7).
- **FD** `../functional-design/rules.md`; **U3** `../../u3-surfaces/nfr-design/reliability-design.md`.

## Design decisions

| ID | Decision | Why | Requirements |
|----|----------|-----|--------------|
| RD1 | **`RecordedSetError` has four kinds** (`unreadable-example`, `unkeyable-request`, `duplicate-name`, `duplicate-key`), each carrying the example name or names, and `new` checks in that order for each text before it checks names and keys across the set. A failed build returns no set. `lookup` returns `Option` and never fails. | One outcome, nothing partial (BR2.2). | NFR10.7 |
| RD2 | **Drift is caught by equality tests, each naming what differs.** (a) The regenerate command writes each recorded file from the independent model; a test requires each committed file to equal what the model would write. (b) A test requires the library's answer to each recorded request, on the decoded and the typed path, to equal its record. (c) The model's answer for each of the four U1 examples must equal U1's record. (d) The U1 files and the two limit regressions are pinned by digest (compat test, changed to allow other files beside them). | The oldest records are frozen and every new one is reproducible. | NFR10.8, NFR10.9 |
| RD3 | **The three existing tests that pin `fixtures/grid` to four files change in place**: `compat.rs` requires the four digests present and unchanged and every other file to parse as a recorded example; `fixtures.rs` checks the four names are present and the rest have their own checks; `agreement.rs` covers the four by name and a second test runs every recorded example. | Adding files must not weaken the pins (BR1.1). | NFR10.9 |
| RD4 | **Step 4c cannot be vacuously green.** The script captures each cargo command's output, requires `test result: ok` with the **expected passed count** (declared once in the script beside the command; a declared count of zero is itself refused) and prints the captured output on any failure. A renamed test, a wrong filter or an empty run fails the step. | NFR10.10. | NFR10.10 |
| RD5 | **A missing tool fails with the fix named, never skips.** The shared Node runner keeps U3's required-tool checks (Node, the pinned `wasm-bindgen`, the wasm32 target) and their messages. | The team requires cross-surface checks automated. | NFR10.10 |
| RD6 | **The split 24,000/24,001 check reads one committed request file** (`fixtures/matrix/divisions-24000-24001.json`, a plain request, a few hundred bytes). Both halves assert the file's content: 120 BPM, 4/4, 48 kHz, one bar, divisions 24,000 and 24,001. If either half's assertion fails, the other cannot keep passing on a different request. The engine half compares the library's result with the model's; the CLI half compares the program and the bridge with the library's. | NFR10.11. | NFR10.11 |
| RD7 | **Process outcomes are classified, not merely compared, against the expectation each section declares.** Each matrix line's expected kind comes from `fixtures/matrix/manifest.json` (its sections give a name, first line, line count and `expect`: `grid-result` for the three working sections, and the refused section's lines must be `limit-exceeded` on `positions`). For each program run the helper returns exit code, both streams' byte counts, line counts and first and last bytes; the check requires the expected code, the stream that holds the output, exactly one line ending in a newline and an empty other stream, and on any miss reports the case, the code and the stream summaries (not the 25 MB text). | NFR10.12. | NFR10.12 |
| RD8 | **The error matrix is proved in two steps.** The committed `expected` document of each case is first required to equal the library's answer, byte for byte; then the program's standard error (exit 2, empty standard output) and the bridge's document are required to equal it. The completeness test builds the set of (code, rule or limit name) pairs from the committed `expected` documents of `fixtures/raw/` plus the generated oversized request and compares it with the entries read from the contract summary's tables, minus the named exclusions, in both directions. The test lives in the **contract crate's tests** (where the vocabulary test already parses the rule table); the limits table needs a **small new reader** beside it (a few lines over the table's rows), and the surface comparison lives in `agreement.rs`. | NFR10.13; no new parser. | NFR10.13 |
| RD9 | **Exactness is asserted by hand, independently.** A small test reads the committed recorded files and asserts the hand-worked values by field (BR1.4), without calling the model or the engine. | NFR1.1. | NFR1.1 |
| RD10 | **Test-first order is part of the design.** For the lookup and the contract-side checks, the failing tests (S8 to S13, the four build-failure kinds, the no-panic test, the completeness test) are written and committed against a stub before `RecordedSet` is implemented; the recorded-example, matrix and error-matrix checks are written first against the current surfaces. Code Generation's plan lists the work in this order and the Bolt branch's history shows it. | The team's Testing Posture for the engine and the contract. | NFR8.10 |

## Failure handling summary

| What fails | What the person sees | Reach |
|------------|----------------------|-------|
| A text is not a fixture / a request cannot be keyed / duplicate name / duplicate key | `RecordedSetError` naming the example | The caller (a test, later the viewer's start-up) |
| A recorded file drifts from the model | Test names the example and the differing field | The merge |
| A surface differs on a matrix line | Test names line, section and surface with a short window | The merge |
| A child hangs | Killed after 60 s (300 s for the Node batch); test names the case | The merge |
| Step 4c runs no test | The step fails with the captured output | The merge |

## Assumptions & Open Questions

- The exact test counts declared in the script (RD4) are set when the tests exist (Code Generation). [assumption]
