# Functional Design Questions — u4-cross-surface-checks

Reference: the unit definition (`../../../inception/units-generation/unit-of-work.md`, U4), the stories US6.2 and US6.3 (AC6.2.2, AC6.2.3; AC6.3.x belong to U7), the contract's section C4 (`../../../inception/contract-design/contract-summary.md`), the component `RecordedResponses` (`../../../inception/domain-design/components.md`), and what U1 to U3 left behind.

Settled already, so not asked again:
- The matrix data exists: `fixtures/matrix/requests.jsonl` holds 821 requests (18 worked examples, 400 of the NFR2 range, 400 seeded, 3 deliberately refused), written by the generator in the engine's reference-model test, with expected outputs **not** stored. The independent reference model already compares the engine with those requests (U2).
- The cross-surface agreement test (`crates/timetravel-cli/tests/agreement.rs`) already runs the four grid fixtures, the 19 raw-input cases and the generated boundary cases through the library, the real program and the compiled bridge in Node, as full documents, with the library as the comparison point (U3). The raw-input cases stay outside the lookup (contract C4).
- The recorded-example format is the contract's `RecordedExample` (name, description, request, expected), one JSON file per example in `fixtures/grid/`; the lookup returns a record or a miss, a miss is a normal answer and not a contract error (C4, H7). The viewer's recorded mode is U7; U4 builds the records and the lookup it will call.
- Committed test data stays under about 2 MB in all (now 548 KB); `bash scripts/check.sh` stays near five minutes; tests come before the behaviour for the engine, the contract and cross-surface checks; the browser items that were never run stay marked unverified.

Six choices are left. They change what is recorded and where, not what the engine computes.

## Q1. [Quality] Who writes the expected results of the new recorded examples?

Context: the recorded results are kept as files and the viewer's recorded mode will show them as if the engine had returned them (AC6.3.1). If the engine's own output were recorded, a mistake in the engine would be recorded with it and the file would agree with it for ever. The reference model (`BigRational`, sharing no code with the engine) already writes its results in the contract's own types and is compared with the engine over the worked examples.

- A. The **reference model writes the expected results**, through a regenerate command like the matrix's (an ignored test, run on purpose); a test then requires the engine's answer to equal each recorded file, and a second small test pins the headline numbers by hand (frames 4,800 and 4,000, bar 5 starting at 384,000, the half-beat at 12,000, one seventh of a beat between frames 3,428 and 3,429). The files stay independent of the engine. Recommended
- B. The engine's output is recorded once and checked by hand against the same headline numbers. Simpler, but the records are only as right as the engine and the hand checks
- C. Every record is written by hand. Most independent, but a full result is hundreds of lines of exact fractions
- X. Other (please specify)

[Answer]: A. Generate the new expected results with the independent reference model. Compare TimeTravel's output with those records and hand-check the anchor values, including frames 4,000, 4,800 and 12,000 and the exact 24,000/7 frame coordinate. Preserve the existing U1 fixtures. (2026-12-01T17:09:39Z, **Mode:** chat)

## Q2. [Product] Which examples become recorded grid fixtures?

Context: AC6.2.2 names the worked examples; the unit adds "representative recorded results". Four fixtures exist (one bar and two bars, each with and without `frameRounding: "nearest"`). A result costs about 270 to 300 bytes per position, so an example with a few hundred positions is tens of kilobytes and the whole set must stay well inside the 2 MB test-data cap.

- A. Every example AC6.2.2 and the unit name, each small enough to read: bars 5 to 8; the half-beat at frame 12,000 (already in the viewer request); one seventh of a beat; the 1/5 and 1/6 ticks (exist); the 128 BPM bar boundary with and without `nearest`; divisions 24,000 and 24,001; and the four agreed meters 4/4, 3/4, 6/8 grouped 3+3 with a dotted-quarter tempo, and 7/8 grouped 2+2+3; plus one fractional tempo and one example with the empty division list. About 16 to 20 files, none over about 60 KB. Recommended
- B. The same, and also a recorded result for each of the 18 worked examples of the matrix (including the largest range). More complete, but the largest range alone is a multi-megabyte result and would break the data cap
- C. Only the examples AC6.2.2 lists by name, without the meters and the extras
- X. Other (please specify)

[Answer]: X. Use A's coverage, with full records for the small examples. Test divisions 24,000 and 24,001 against the reference model at run time: the eligible 24,000-division result is too large for a 60 KB fixture. Keep committed test data within the agreed 2 MB aim. (2026-12-01T17:09:39Z, **Mode:** chat)

## Q3. [Architect] Where does the lookup live, and how do the files reach it?

Context: `RecordedResponses` depends only on `GridContract`, and the viewer (U7) must be able to use it in the browser, where there is no file system; the records can be embedded in the viewer build. The contract crate already parses fixtures (`parse_grid_fixture`, `parse_raw_input_case`) and is part of the 80% coverage scope.

- A. A new module `recorded` in the **contract crate**: a `RecordedSet` built from fixture texts (no file access in the library), `lookup(&request)` returning the matching record or nothing, plus the miss as a plain value. The tests read the files from `fixtures/grid/`; U7 embeds them with `include_str!` in the viewer. No new crate, nothing new to build for WebAssembly, and it is covered by the 80% floor. Recommended
- B. A new small crate `timetravel-recorded` that depends on the contract. Keeps fixtures out of the contract crate, but adds a crate, a manifest and a build step for one lookup
- C. Inside the viewer's core crate. Closest to its one user, but the cross-surface tests would then depend on the viewer
- X. Other (please specify)

[Answer]: A. Put `RecordedSet` in the contract crate. Supply fixture text from callers so the lookup stays independent of the filesystem and viewer. Reject duplicate lookup keys so a request cannot resolve to conflicting records. (2026-12-01T17:09:39Z, **Mode:** chat)

## Q4. [Quality] What counts as "the same request" for the lookup?

Context: C4 says the matching record is the one whose request is identical after parsing, with divisions compared as a sorted list without duplicates and `frameRounding` included. Two gaps: a tempo can be written several ways that mean the same value (`120`, `120.0`, `0120`), and a request with more than 64 division entries (the contract's limit as supplied) that reduces to a recorded set, such as 65 entries reducing to {5, 6}, would match the {5, 6} record although the live engine refuses it (the very case C4 keeps out of the lookup by storing it as raw input).

- A. **Tempo is compared as written** (the exact text, so `120.0` does not match a record of `120`), the four other whole fields by value, divisions sorted and deduplicated, `frameRounding` omitted and `"nearest"` kept as different requests, and a request with **more than 64 division entries as supplied never matches** (it is a miss, so recorded mode cannot show a result that live mode refuses). Small, exact, and it needs none of the engine's number parsing. Recommended
- B. Tempo is compared by **numeric value** (`120`, `120.0` and `0120` match one record). Friendlier, but the lookup would have to parse decimals exactly, a second copy of what the engine owns
- C. As C4 says and nothing more: the 65-entry request matches {5, 6}; the viewer is trusted never to send it
- X. Other (please specify)

[Answer]: A. Compare tempo text exactly as supplied. Apply documented defaults before matching, so omitted `dotted` and explicit `false` agree. Check the 64-entry division limit before deduplication, then sort and deduplicate. Keep omitted rounding distinct from `"nearest"`. (2026-12-01T17:09:39Z, **Mode:** chat)

## Q5. [Quality] How much of the matrix runs on every surface in the pre-merge command?

Context: the matrix is 821 requests. Through the library and the compiled bridge in Node (one batch) it is cheap. Through the real program it is one fresh process per request, which costs roughly 10 to 20 ms each (so about 10 to 20 seconds for all). The pre-merge command takes about 3 minutes now (4 min 53 s on the merged `main`, the busiest run); the aim is about five.

- A. **Every request on all three surfaces** in the normal test step, compared as full documents (the library is the comparison point), plus every recorded example compared with its record. If the added time turns out to be large, the slow part is named at the checkpoint with a proposal, never a quiet cut. Recommended
- B. Every request through the library and the bridge, and the real program for the worked examples, the 400 range requests and a fixed sample of the seeded set (for example every fifth line); the rest on request
- C. Everything on all three surfaces, but as its own step 4c of the script so its time is printed apart
- X. Other (please specify)

[Answer]: C. Run all 821 requests through the library, the real CLI and the compiled WebAssembly bridge as a separately timed step 4c in `scripts/check.sh`. Compare full results and keep the recorded-example checks. If the run exceeds the five-minute aim, report the slow step and propose a fix. (2026-12-01T17:09:39Z, **Mode:** chat)

## Q6. [Quality] Do the error cases get a cross-surface matrix too?

Context: the contract documents a rule or limit for every error (the vocabulary table lists about 40). Today the surfaces are compared on the 19 raw-input cases and the boundary cases, which reach only some of them; the other rules are tested through the library and the decoder, not through the program and the bridge. AC6.2.3 is about results, not errors, so this is an addition beyond the acceptance criteria.

- A. Add an **error matrix**: one request or raw input for each documented rule and limit that a request can trigger (not the three internal ones the tool alone returns), generated by a documented command into `fixtures/errors/` or built in the test, each through the three surfaces and compared as full documents, with a check that it really produces the rule it was written for (so a request cannot drift into another error unnoticed). Recommended
- B. Keep the 19 raw cases and the boundary cases only
- C. Add one wrong-type case per request field only
- X. Other (please specify)

[Answer]: A. Reuse the U3 cases and fill gaps for each rule and limit reachable through a request. Assert the intended code and rule or limit name, then compare the full error documents across applicable surfaces. Test invalid UTF-8 through the byte decoder and the CLI. Keep CLI argument and I/O failures in the CLI-specific tests. (2026-12-01T17:09:39Z, **Mode:** chat)
