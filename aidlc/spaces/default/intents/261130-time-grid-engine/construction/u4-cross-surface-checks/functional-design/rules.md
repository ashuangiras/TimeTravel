# Rules — u4-cross-surface-checks

The business rules of Bolt 4: the recorded examples and how their results are written, the lookup that finds the record matching a request, the full success matrix on all three surfaces, and the error matrix. The contract (`../../../inception/contract-design/contract-summary.md`, C4 and H7) already fixes the two fixture formats and the lookup call; the surfaces and the engine are complete (U1 to U3). These rules record what U4 keeps, how its results are produced, and what must be proved. They include the six decisions of this stage.

## Sources

- **UW** the unit: `../../../inception/units-generation/unit-of-work.md` (U4) and `unit-of-work-story-map.md`; **US** `../../../inception/user-stories/stories.md` (AC6.2.2, AC6.2.3; AC6.3.1 and AC6.3.2 are U7's, built on the records and the lookup of this unit); **REQ** `../../../inception/requirements-analysis/requirements.md` (FR6.4 to FR6.6, NFR2); **CS** C4, H7, the limits table and the rule vocabulary.
- **FDQ** `functional-design-questions.md` (Q1 to Q6, answered); **U2** and **U3** rules (`../../u2-engine-and-contract/functional-design/rules.md`, `../../u3-surfaces/functional-design/rules.md`).

```yaml
# source-of-truth: business rules for u4-cross-surface-checks
rules:
  # ---------- BR1 the recorded examples (decisions Q1, Q2) ----------
  - id: BR1.1
    statement: Recorded examples are the contract's C4 grid fixtures: one JSON file per example under `fixtures/grid/`, with a unique stable name, a description, the request exactly as it would be sent and one expected outcome.
    category: constraint
    applies_to: [RecordedResponses]
    trigger: An example is added or read.
    logic: "THEN the file has exactly the four properties name, description, request and expected (nothing else), the name is unique across the set, and the request decodes as a contract request. The four examples U1 recorded (`one-bar-divisions-5-6`, `one-bar-divisions-5-6-nearest`, `two-bar-divisions-2-6`, `two-bar-divisions-2-6-nearest`) are preserved byte for byte: they are never regenerated or edited, and they stay frozen by the digests recorded in the U1 compatibility baseline. The folder `fixtures/grid/` therefore holds two kinds of file: the four frozen U1 files (pinned by digest, and by name in the tests that pin them today) and the recorded set U4 adds (pinned by the model regeneration check of BR1.3)."
    violation: A file with another property, a duplicate name, a request that does not decode, or a changed U1 example.
    source: [FR6.5, AC6.2.2, CS C4, FDQ Q1]

  - id: BR1.2
    statement: The recorded set holds the examples AC6.2.2 and the unit name, each small enough to read, and nothing larger than about 60 KB.
    category: policy
    applies_to: [RecordedResponses]
    trigger: The set of examples is defined.
    logic: "THEN the examples U4 adds are twelve small ones, each using the request of the same-named worked example of the matrix's `worked-examples` section where that example is small (so the matrix and the records name the same requests), or a small new request where it is not: (1) `bars-5-to-8` (frames 384,000 to 767,999); (2) `bar-5-alone`; (3) to (6) the 128 BPM bar boundary at 44.1 kHz, divisions 5 and 7, as `adjacent-128-bpm-bar-1` and `adjacent-128-bpm-bar-2`, **each with `frameRounding: \"nearest\"` (the matrix's requests) and each without** (four files; the half frame at 82,687.5 is the boundary); (7) `one-seventh-of-a-beat-and-nearest` (division 7, with `nearest`, so the one record shows both the exact coordinate and the rounded frame); (8) `six-eight-3-3-dotted-quarter`; (9) a 3/4 example and (10) a 7/8 grouped 2+2+3 example, each a small request with divisions 2 and 3 (the matrix's 7/8 worked example uses division 30,000 and is too large to record); (11) `fractional-tempo-133-3`; (12) one with the empty division list. The 4/4 meter is covered by the viewer request. The half-beat at frame 12,000 and the 1/5 and 1/6 ticks (frames 4,800 and 4,000) are already inside the U1 examples and are not repeated. Divisions 24,000 and 24,001 are **not** recorded (rule BR3.4): the eligible result is about 25 MB, far larger than 60 KB. This is the owner's decision (Q2) and a deliberate departure from the wording of AC6.2.2, the unit definition, the component description and contract C4, which name them among the recorded examples: the run-time check of BR3.4 takes its place, the contract summary's C4 sentence is amended in Code Generation (Step: documents), `components.md`, `unit-of-work.md` and `stories.md` keep their wording with this departure as the record, and the departure is listed at the Bolt checkpoint. Each added file is checked by a test to be at most about 60 KB (the size is enforced, not only intended), and the committed test data as a whole stays within the agreed aim of about 2 MB (the existing step of `bash scripts/check.sh` that counts the bytes under `fixtures/` keeps checking it). The recorded files are written by one regenerate command into `fixtures/grid/`, one file per example named after it."
    violation: An added example larger than about 60 KB, the 24,000-division result recorded as a file, or the total test data above the aim.
    source: [AC6.2.2, UW U4, FDQ Q2]

  - id: BR1.3
    statement: The expected result of every example U4 adds is written by the independent reference model, never by the engine under test.
    category: policy
    applies_to: [RecordedResponses, CrossSurfaceVerification]
    trigger: A recorded example is created or the checks run.
    logic: "THEN the reference model (the `BigRational` model of `crates/timetravel-engine/tests/reference_model.rs`, which shares no code with the engine's `src/`) writes the `expected` result of each added example in the contract's own types, through a regenerate command of the same kind as the matrix's (an ignored test run on purpose). A test then requires (a) that each committed file equals what the model writes, so a file cannot drift, and (b) that the engine's answer to each recorded request, on the decoded and the typed path, equals the recorded `expected`. The four U1 examples are not rewritten, but the model's answer for each must equal what U1 recorded, so the model and the oldest records agree. The viewer's recorded mode (U7) and the cross-surface checks use the same files."
    violation: A recorded result produced by the engine, a committed file that differs from the model's, or an engine answer that differs from its record.
    source: [FR6.5, NFR2, FDQ Q1]

  - id: BR1.4
    statement: The headline numbers of the worked examples are asserted by hand, independently of both the model and the engine.
    category: policy
    applies_to: [RecordedResponses]
    trigger: The checks run.
    logic: "THEN a separate test pins, for the recorded examples, the values worked out by hand, each read out of the committed record by the named field: the 1/5-beat and 1/6-beat ticks at frames 4,800 and 4,000 in the one-bar example (`positions[].frame`); the half-beat at frame 12,000 reached by divisions 2, 4 and 6 in the viewer's two-bar example (one position holding all three divisions); `range.firstFrame` 384,000 and `range.endFrameExclusive` 768,000 (the last whole frame 767,999) in `bars-5-to-8`; in `one-seventh-of-a-beat-and-nearest` the position 24,000/7 frames as `frame` 3,428 with the exact remainder 4/7 and `nearestFrame` 3,429; and in the 128 BPM pair, without `nearest`, bar 1's `range.endFrameExclusive` and bar 2's `range.firstFrame` both 82,688 (bar 2's first boundary point has `frame` 82,687 with the exact remainder 1/2, because the bar boundary is the half frame 82,687.5), and with `nearest` the boundary's `nearestFrame` 82,688, so the two bars meet with no gap and no overlap."
    violation: A recorded example whose headline value differs from the hand-worked number.
    source: [AC6.2.2, UW U4, FDQ Q1]

  # ---------- BR2 the lookup (decisions Q3, Q4) ----------
  - id: BR2.1
    statement: The lookup is a `RecordedSet` in the contract crate, built from fixture texts the caller supplies, with no file access and no dependency on the viewer.
    category: constraint
    applies_to: [RecordedResponses]
    trigger: A caller builds a set.
    logic: "THEN `RecordedSet` is built from a list of fixture texts (each in the C4 grid-fixture shape, read by the existing fixture reader) and offers `lookup(request)`. It reads no file; the tests read `fixtures/grid/` and pass the texts, and the viewer (U7) embeds the same files in its build. It depends only on the contract's own types. Live grid generation never calls it."
    violation: A lookup that opens a file, depends on the viewer or on the engine, or is called by the engine.
    source: [CS C4, H7, CMP RecordedResponses, FDQ Q3]

  - id: BR2.2
    statement: A set that could answer a request with more than one record, or that holds an unreadable or unkeyable example, cannot be built.
    category: validation
    applies_to: [RecordedResponses]
    trigger: A set is built.
    logic: "THEN building fails with a `RecordedSetError` naming the example or examples when (a) a text is not a C4 grid fixture (`unreadable-example`), (b) an example's request does not decode as a contract request, or decodes but lists more than 64 division entries as supplied (`unkeyable-request`: a request that cannot be keyed could never be found, and raw inputs belong in the raw cases, never in the set), (c) two examples share a name (`duplicate-name`), or (d) two examples have the same lookup key (`duplicate-key`, rule BR2.3). A set is never partly built."
    violation: A set built with a duplicate key or name, or with an example it cannot key.
    source: [CS C4 (names unique), FDQ Q3]

  - id: BR2.3
    statement: Two requests are the same for the lookup when their keys are equal: tempo text exactly as supplied, documented defaults applied, the division limit checked as supplied, divisions sorted and deduplicated, and `frameRounding` omitted and `"nearest"` kept apart.
    category: policy
    applies_to: [RecordedResponses]
    trigger: A request is looked up, or an example's key is derived.
    logic: "THEN the key is built from the request in this order: (1) if the divisions **as supplied** number more than 64 (the contract's `divisions-per-request` limit, counted before duplicates are removed), the request has no key and never matches; (2) the version, the tempo text **exactly as supplied** (`120.0`, `120` and `0120` are three different keys, so the lookup needs none of the engine's decimal reading), the note, `dotted` with its documented default `false` applied (omitted and explicit `false` give one key), the meter numerator and denominator, the beat grouping in the order supplied, the sample rate, the start bar and the bar count as exact whole numbers; (3) the divisions sorted ascending with duplicates removed; (4) `frameRounding` as supplied: omitted and `\"nearest\"` are different keys (omitted is not a spelling of nearest: nearest adds `nearestFrame`). Two keys are equal when every part is equal."
    violation: A match across different tempo spellings, a match for a request of more than 64 supplied division entries, an omitted `dotted` that differs from an explicit `false`, or omitted rounding matching a record of `nearest`.
    source: [CS C4, H7, FDQ Q4]

  - id: BR2.4
    statement: `lookup(request)` returns the matching record or a miss; a miss is a normal answer and not a contract error.
    category: policy
    applies_to: [RecordedResponses]
    trigger: `lookup` is called.
    logic: "THEN it returns the record whose key equals the request's key (at most one, by rule BR2.2) or a miss; a request with no key (rule BR2.3 (1)) is a miss. The record's `expected` is the outcome the caller uses exactly as if the bridge had returned it (H7). The lookup is deterministic, reads only grid examples, never reads a raw-input case, and never changes the set."
    violation: A contract error for a miss, a record chosen between two matches, or a raw case found by the lookup.
    source: [CS C4, H7, FDQ Q3, Q4]

  - id: BR2.5
    statement: The two U1 limit regressions stay outside the lookup.
    category: constraint
    applies_to: [RecordedResponses]
    trigger: The raw cases are read or the lookup is tested.
    logic: "THEN `limit-regression-tempo-0000000120` and `limit-regression-65-divisions` stay raw-input cases in `fixtures/raw/`, outside the set. The lookup is also tested with the 65-entry request that reduces to {5, 6}: it is a miss, although the {5, 6} one-bar example is in the set (rule BR2.3 (1))."
    violation: A regression moved into the set, or the 65-entry request matching the {5, 6} example.
    source: [CS C4, FDQ Q4]

  # ---------- BR3 the success matrix on every surface (decision Q5) ----------
  - id: BR3.1
    statement: All 821 requests of `fixtures/matrix/requests.jsonl` run through the library, the real command line program and the compiled bridge, and the three outputs agree as full documents.
    category: policy
    applies_to: [CrossSurfaceVerification]
    trigger: The pre-merge check runs.
    logic: "THEN the check has two parts. **Matrix (step 4c):** for every line (the library's text is the comparison point): the library's answer to the request text, the output of a fresh `timetravel` process fed that request (the line on standard output with exit 0 for a result, on standard error with exit 2 for an error, the other stream empty), and the compiled bridge's document in Node (one batch for all lines) are the same text. A difference names the line number, its section and the surface that differs. The three lines of the section `deliberately-refused` must be `limit-exceeded` on `positions` on every surface; every other line must be a grid result. **Recorded examples and error cases (the existing agreement test, steps 4 and 5):** the agreement test of U3 already reads `fixtures/grid/` and `fixtures/raw/` by listing the folders, so every recorded example and every error case U4 adds is run there through the three surfaces with no further code; for each recorded example the library's answer must also equal the example's recorded `expected`. They are small, so they are not repeated in step 4c. Expected outputs of the matrix are not stored."
    violation: Any line on which a surface differs, a refused line that is not refused, or a recorded example that differs from its record.
    source: [AC6.2.2, AC6.2.3, FR6.4, FR6.5, NFR2, FDQ Q5]

  - id: BR3.2
    statement: The matrix covers the tested range of AC6.2.3, and the check proves the file still does.
    category: policy
    applies_to: [CrossSurfaceVerification]
    trigger: The pre-merge check runs.
    logic: "THEN a test reads the matrix file itself and requires that it contains requests at each sample rate 44.1, 48, 88.2, 96 and 192 kHz, tempos from 20 to 400 BPM including fractional ones, positions near the origin and hundreds of bars in, and each of the four agreed meters (4/4, 3/4, 6/8 grouped 3+3 with a dotted-quarter tempo, 7/8 grouped 2+2+3), so that a regenerated file that lost part of the range fails here and not silently. This range is test coverage, not a limit on accepted values."
    violation: A matrix file that no longer covers one of the named ranges.
    source: [AC6.2.3, FDQ Q5]

  - id: BR3.3
    statement: The 821-request matrix and the 24,000/24,001 check are their own step of `bash scripts/check.sh`, timed apart, and run once.
    category: policy
    applies_to: [CrossSurfaceVerification]
    trigger: The pre-merge command runs.
    logic: "THEN the matrix check (BR3.1) and the 24,000/24,001 check (BR3.4) run as a new step 4c with its own printed time, after the ordinary tests. They are marked so that `cargo test --workspace` (step 4) and the coverage run (step 5) do not run them (for example tests ignored by default in their own test file, run by step 4c with `--ignored` **on that test file only**, never workspace-wide: a workspace-wide `--ignored` would also run the fixture-writing `regenerate_matrix_files` and the regenerate command of BR1.3). A developer can run them on request with one documented command. The recorded examples and the error cases are small and stay in the agreement test of steps 4 and 5. If the pre-merge command exceeds the five-minute aim, the slow step is named at the checkpoint with a proposal to the owner, never cut quietly; the matrix itself is not shrunk to make the time."
    violation: The matrix run twice in one command, run without its own timing, or shrunk without the owner's decision.
    source: [NFR8, FDQ Q5]

  - id: BR3.4
    statement: Divisions 24,000 and 24,001 are checked against the reference model at run time, on every surface.
    category: policy
    applies_to: [CrossSurfaceVerification]
    trigger: The success matrix runs.
    logic: "THEN a request at 120 quarter-note BPM, 4/4, 48 kHz, one bar, with the divisions 24,000 and 24,001 (division 24,000 is eligible: a step of exactly one frame; division 24,001 is a step shorter than one frame and is reported as unavailable with `framesPerStep` 24,000/24,001) is answered by the reference model **at run time**, and the library, the real program and the compiled bridge must each equal the model's answer. Its result is too large to be a recorded file (rule BR1.2); no result of it is committed. If the matrix already holds such a request it is not duplicated."
    violation: A result for 24,000 and 24,001 that was not compared with the model at run time, or committed as a file.
    source: [AC6.2.2, UW U4, FDQ Q2]

  - id: BR3.5
    statement: The real program is run as a fresh process for every request, with its output drained.
    category: constraint
    applies_to: [CrossSurfaceVerification]
    trigger: A request is run through the command line surface.
    logic: "THEN one new `timetravel` process is started per request (the program Cargo builds for the test), the request is written to its standard input from a separate thread, both output streams are read to the end while the process runs (a result can be tens of megabytes), and the process is waited for with a **bound of 60 seconds per request** (far above the largest result's time, and short enough that a hung child cannot hang the pre-merge command): on a miss the child is killed, reaped and the check fails, as in U3. The bounded wait is the helper of `crates/timetravel-cli/tests/process.rs`, shared with the other test files rather than copied; the agreement test of U3, which waits without a bound today, uses it too, because it now runs more cases."
    violation: A shared long-running process, an unbounded wait, or output read only after a possible pipe stall.
    source: [NFR10, U3 rules BR1.1, FDQ Q5]

  # ---------- BR4 the error matrix (decision Q6) ----------
  - id: BR4.1
    statement: Every documented rule and limit that a request can trigger has an error case, and the check proves the list is complete.
    category: policy
    applies_to: [CrossSurfaceVerification]
    trigger: The pre-merge check runs.
    logic: "THEN the set of error cases is the 19 raw cases and the generated boundary cases of U3, plus the cases U4 adds to `fixtures/raw/` for the rules and limits no case yet reaches (about ten: `required`, `positive-whole-number`, `greater-than-zero`, `allowed-range`, `grouping-sum`, `tempo-decimal-digits`, and the limits `start-bar`, `bar-count`, `division` and `positions`). The reachable entries are the rules `empty-input`, `not-utf-8`, `not-json`, `duplicate-key`, `not-an-object`, `required`, `wrong-type`, `unknown-field`, `version-format`, `whole-number`, `positive-whole-number`, `tempo-text`, `greater-than-zero`, `allowed-value`, `allowed-range`, `grouping-sum`, the code `unsupported-version` (which has no rule name and is checked by its code), and the limits `request-bytes`, `json-nesting-depth`, `tempo-whole-digits`, `tempo-decimal-digits`, `sample-rate`, `start-bar`, `bar-count`, `division`, `divisions-per-request` and `positions`. A test builds the set of (code, rule or limit name) pairs from the **committed `expected` documents** of the raw cases, plus the generated oversized request (`request-bytes`, generated in the test and not a file), and compares it with the entries read from the contract summary's rule table and limits table (as the vocabulary test does), plus the code `unsupported-version`, **except** the ones named as not reachable by a request: `exact-value-bound` and the limit `exact-integer-magnitude` (no wire request reaches `2^127 − 1`; tested in the exact-value layer), `first-slice-subset` and `not-yet-supported` (reserved; no request returns them), `engine-failure` and `wasm-start-failure` (internal), and `unexpected-argument` (the program alone; kept in the command line tests). A documented entry with no case, and a case for an entry that does not exist, both fail."
    violation: A reachable rule or limit without a case, or a case that names a rule the contract does not document.
    source: [AC6.2.2, NFR2, NFR10, CS limits table, FDQ Q6]

  - id: BR4.2
    statement: Each error case's committed expected error is its intended failure, the check proves the library still gives exactly it, and then compares the full error document across the surfaces that can take it.
    category: policy
    applies_to: [CrossSurfaceVerification]
    trigger: An error case runs.
    logic: "THEN the committed `expected` of each case is the full error document and is the case's intent (its code and its rule or limit name are what the completeness check of BR4.1 counts); the check first requires that the library's answer equals it byte for byte, so a case cannot drift into another error unnoticed, and then that the real program (the line on standard error, exit 2, standard output empty) and the compiled bridge (the same document) agree with it. Oversized input is generated in the test and not stored. The `not-utf-8` case runs through the library's byte decoder and the real program and is inapplicable to the text-only bridge (U3 BR3.1)."
    violation: A case whose library answer is not its committed expected error, a case whose rule differs from the one it was written for, or a surface that differs.
    source: [FR6.4, NFR2, U3 BR3.1, FDQ Q6]

  - id: BR4.3
    statement: The command line tool's argument refusal and its read and write failures stay in the command line tests.
    category: constraint
    applies_to: [CrossSurfaceVerification]
    trigger: The error matrix is defined.
    logic: "THEN `unexpected-argument` and the failures of reading standard input or writing standard output and standard error are not error-matrix cases (no request reaches them and the bridge cannot return them); they stay in `runner.rs` and `tests/process.rs` (U3)."
    violation: An argument or I/O failure listed as a cross-surface case.
    source: [U3 BR1.1, BR2.4, FDQ Q6]
```

## Rules summary

| Group | Rules | What it fixes |
|-------|-------|---------------|
| BR1 Recorded examples | BR1.1 to BR1.4 | C4 files, the proposed set (small ones only, 24,000/24,001 not recorded), results written by the independent model, hand-worked headline numbers (Q1, Q2) |
| BR2 Lookup | BR2.1 to BR2.5 | `RecordedSet` in the contract crate from caller text, duplicate keys refused, tempo text exact, 64-entry limit before deduplication, omitted rounding distinct, a miss is a plain value, regressions stay raw (Q3, Q4) |
| BR3 Success matrix | BR3.1 to BR3.5 | All 821 requests and every recorded example on three surfaces as step 4c, the range proven, 24,000/24,001 against the model at run time, a fresh bounded process per request (Q5, Q2) |
| BR4 Error matrix | BR4.1 to BR4.3 | A case for every request-reachable rule and limit, intended failure checked, full documents compared, argument and I/O failures stay in command line tests (Q6) |

## Assumptions & Open Questions

- The reference model must be usable by the cross-surface test that runs the real program and the bridge (BR3.4) while it lives today in the engine crate's test file. How it is shared (for example one file included by path from both test crates, which makes `num-rational` a test-only dependency of the command line crate, and so changes the lock file and the dependency-confinement check) is decided in NFR Requirements; it is not decided here. [assumption]
- The final file names of the recorded examples and of the added error cases, and the form of the "do not run twice" marker for step 4c, are chosen in Code Generation and Infrastructure Design within these rules. [assumption]
- The record of the 128 BPM bar boundary without rounding keeps `nearestFrame` absent, as in the contract; the half frame at 82,687.5 is the exact remainder, and with `nearest` it rounds to 82,688 (the contract's rule for an exact half). [CS]
- The records are regenerated, in the same squash merge as the checks they affect, if the contract changes in a breaking version. [CS Unit edges]
