# Performance Requirements — u4-cross-surface-checks

How fast the new checks run and what the lookup costs, for Bolt 4 (unit U4). U4 changes no engine, decoder, bridge or viewer code, so the engine and bridge speed targets are inherited from U2 and the command line baselines from U3. The new things are the running time of the cross-surface checks and the cost of the recorded-response lookup. Every requirement has a detailed ID that extends its inception ID. Nothing here is a merge gate.

## Sources

- **REQ** `../../../inception/requirements-analysis/requirements.md`: NFR2, NFR3, NFR8.
- **NQ** `nfr-requirements-questions.md`: Q2 (running time of step 4c, answered A).
- **FD** `../functional-design/rules.md` (BR2.x lookup; BR3.1, BR3.3, BR3.4 and BR3.5 matrix, step 4c and bounded waits).
- **U2, U3** their performance requirements and the B2 and B3 checkpoint evidence (typical request: native p95 0.101 ms, Chrome bridge p95 0.250 ms; the whole pre-merge command took about 3 minutes at the B3 checkpoint and 4 minutes 53 seconds on merged `main` after B3, the slower of the two runs).

## Inherited (unchanged)

| ID | Requirement | How it is verified | Source |
|----|-------------|--------------------|--------|
| NFR3.1 | The typical request keeps its warm p95 **under 50 ms** through the native library and the initialized bridge. This target stays scoped to the library and the bridge. U4 changes neither path, so the U2 figures stand. | Not re-measured in U4. A later Bolt that changes either path re-measures. | REQ NFR3, U2 |
| NFR3.2 | The heavy-case figures of U2 stay provisional targets (not gates); memory and response size stay measurements; the command line figures of U3 stay baselines with no target and no verdict. | Unchanged. | B2 and B3 decisions |

## The lookup

| ID | Requirement | How it is verified | Source |
|----|-------------|--------------------|--------|
| NFR3.3 | `RecordedSet::lookup` is cheap enough that a viewer row change never waits on it: building the set and a lookup are expected as follows: a **lookup well under 1 ms** and the **one-time build well under 50 ms** for the shipped examples (a lookup derives one key and reads one entry, with no search of the texts; the build parses every example text once). This is an **expectation recorded, not a gate**: a test builds a set from all committed examples and runs lookups, and the elapsed time is printed at the checkpoint. A lookup does not copy the recorded `expected` result (the caller borrows it). | The lookup tests of BR2.x; the figure at the checkpoint. | FD BR2.1, BR2.4, REQ NFR3 |

## The cross-surface checks (running time)

| ID | Requirement | How it is verified | Source |
|----|-------------|--------------------|--------|
| NFR3.4 | **Step 4c** of `bash scripts/check.sh` (the 821-request matrix on the library, the real program and the compiled bridge, plus the 24,000/24,001 request) is **expected to take 90 seconds or less** on the reference MacBook. This is an expectation, **not a gate**. The time is printed by the step's own timer and recorded at the first implementation run and at the checkpoint. | The step timer of `scripts/check.sh`; the checkpoint report. | NQ Q2 |
| NFR3.5 | The **whole** pre-merge command keeps the agreed aim of **about five minutes**. It is measured on the first implementation run and again at the checkpoint, with the time of every step; the baseline is about 3 minutes (checkpoint run) and up to 4 minutes 53 seconds (a busier run), so the aim leaves room for step 4c only if the run is not at the slow end, and the measurement says which. If **either** NFR3.4 or this aim is missed, the slowest steps are named with a proposal for the owner (for example, running the ordinary tests once instead of in step 4 and step 5). **The full 821-request matrix is preserved**: nothing is dropped, sampled or shortened to make the time, and no change to the steps is made without the owner's decision. | The step times printed by the command; the checkpoint report. | NQ Q2, FD BR3.3 |
| NFR3.6 | The recorded examples, the error matrix, the completeness test and the lookup tests stay in the ordinary steps 4 and 5 (they are small). Step 4c runs **only** named test targets with `--ignored`, never workspace-wide and never the engine's `reference_model` file as a whole (it holds the fixture-writing `regenerate_matrix_files`): the engine half of the 24,000/24,001 check goes in its **own** engine test file (`crates/timetravel-engine/tests/` , a file that includes the model with `#[path]` or reaches it by the route Code Generation chooses, with no ignored writer in it), and the CLI crate's matrix and 24,000/24,001 tests sit in their own file. Step 4c runs one cargo command per target and requires **each** command to report at least one test run and the expected number (so a renamed test or a wrong filter cannot pass vacuously). | Inspection of `scripts/check.sh`; the step times and the per-command test counts it prints. | FD BR3.3 |
| NFR3.7 | Every started `timetravel` process is waited for with a **bound of 60 seconds** per request, and the Node run for the matrix batch with a bound of **300 seconds** (sized well above the expected time; the existing Node run in `agreement.rs` has none today and gains one); a hung child is killed, reaped and the check fails. Output is drained concurrently, because a result can be about 25 MB. The matrix batch writes its answers to a file the check reads line by line, so the check never holds the whole 160 MB of answers at once. The helper moves from `process.rs` into the new shared test-support module `crates/timetravel-cli/tests/support/mod.rs` (as the functional spec lists), with its test (a child that never exits). | The shared helper and its test. | FD BR3.5 |

## Handed to later Bolts

| ID | Requirement | How it is verified | Source |
|----|-------------|--------------------|--------|
| NFR3.8 | **Handed to every later Bolt.** The baselines of U2 and U3 and the step times of the pre-merge command are the comparison point; a later Bolt re-measures and reports any change. | Handoff in `traceability.json`. | B2, B3 decisions |
| NFR4.1 | **Not part of U4.** No viewer is built; the 60 FPS target stays with U5, U6 and U8. | Handoff in `traceability.json`. | REQ NFR4 |
| NFR5.1 | **Not part of U4.** No browser check is rerun; Safari, VoiceOver, the three Firefox checks (AX-15, AX-27/28, AX-29), a real trap in a non-Node engine and normal windows stay unverified. | Handoff in `traceability.json`. | REQ NFR5 |
| NFR6.1 | **Not part of U4.** No user interface is built. | Handoff in `traceability.json`. | REQ NFR6 |

## Assumptions & Open Questions

- Times are measured only on the reference MacBook (Apple silicon, macOS). [NFR7]
- Whether step 4c needs more than one Node run (one for the matrix, one for the 24,000/24,001 request) is decided in Code Generation within NFR3.4. [assumption]
