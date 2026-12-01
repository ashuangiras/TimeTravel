# Functional Spec — u4-cross-surface-checks

The behaviour of Bolt 4: the recorded examples and the lookup the viewer will call, and the automated checks that prove the library, the command line tool and the browser bridge agree over the worked examples, the tested range and every documented error. This file is the source of truth for the workflows (the numbered step sequences) and the scenarios. Its entity diagram and rules summary are derived from `entities.md` and `rules.md`, which hold the source of truth for the data shape and the decisions.

## Sources

- **UW** `../../../inception/units-generation/unit-of-work.md` and `unit-of-work-story-map.md` (U4: `RecordedResponses` and the cross-surface checks; AC6.2.2 and AC6.2.3, with AC6.2.1 first built in U1); **US** `../../../inception/user-stories/stories.md` (US6.2; US6.3 is U7's and uses what U4 records); **REQ** `../../../inception/requirements-analysis/requirements.md`; **CS** `../../../inception/contract-design/contract-summary.md` (C4, H7); **CMP** `../../../inception/domain-design/components.md`.
- **FDQ** `functional-design-questions.md` (Q1 to Q6, answered); **U2** and **U3** functional specs.

## What this unit delivers

The surfaces and the engine are complete (U1 to U3) and already agree on the 4 grid fixtures, the 19 raw cases and the generated boundary cases. U4 adds what is still missing to AC6.2.2 and AC6.2.3 and to the viewer's recorded mode:

- **Recorded examples:** twelve new small grid fixtures (bars 5 to 8, bar 5 alone, the 128 BPM bar boundary with and without `nearest` as four files, one seventh of a beat with `nearest`, 6/8 grouped 3+3, a 3/4 and a 7/8 example, a fractional tempo, an empty division list; BR1.2), with results written by the independent reference model and anchored by hand-worked numbers. The four U1 examples are kept as they are.
- **The lookup:** a `RecordedSet` in the contract crate that the viewer (U7) will call. It is built from fixture texts, refuses a set that could give two answers, and returns a record or a plain miss.
- **The success matrix:** all 821 requests of `fixtures/matrix/` and every recorded example through all three surfaces, as a separately timed step 4c of `bash scripts/check.sh`, with divisions 24,000 and 24,001 checked against the reference model at run time.
- **The error matrix:** a case for every documented rule and limit a request can trigger, each checked for the failure it was written for and compared as a full document across the surfaces that can take it.

U4 changes no engine code, no decoder, no bridge and no viewer code. Its product code is the lookup; everything else is data and checks.

## Workflows

### W1. Write the recorded results (a developer command, run on purpose)

1. A developer runs the regenerate command (an ignored test of the engine crate, like the matrix's).
2. For each recorded example the reference model computes the result for its request in the contract's own types and the command writes the example file (name, description, request, expected) (BR1.3).
3. The four U1 examples are not written; the command checks that the model's answer equals what each records instead.
4. The checks of W3 then require every committed file to equal what the model writes.

### W2. Look up a recorded response

1. A caller supplies the texts of the grid fixtures to `RecordedSet` (the tests read `fixtures/grid/`; the viewer embeds the files) (BR2.1).
2. Building the set reads every text, decodes every request and derives every key; it fails with the `RecordedSetError` naming the example when a text is not a fixture, a request does not decode, two names match or two keys match (BR2.2).
3. `lookup(request)` derives the request's key. A request of more than 64 supplied division entries has no key and is a miss. Otherwise the key is the tempo text as supplied, the defaults applied, the other whole fields by value, the divisions sorted and deduplicated, and the rounding as supplied (BR2.3).
4. It returns the record with that key, or a miss. The caller uses the record's `expected` as if the bridge had returned it (BR2.4).

### W3. Prove the surfaces agree on the success matrix (step 4c)

1. Step 4c starts after the ordinary tests, with its own timer (BR3.3).
2. The test reads `fixtures/matrix/requests.jsonl` and checks that the file still covers the tested range (BR3.2).
3. For every line it runs the library's byte entry, a fresh `timetravel` process (BR3.5) and the compiled bridge (one batch in Node), and compares the three texts; the three refused lines must be `limit-exceeded` on `positions` everywhere (BR3.1).
4. The recorded examples are not repeated here: the agreement test of steps 4 and 5 already reads `fixtures/grid/` and requires, for each, the library's answer to equal the record and the other surfaces to equal the library's (BR3.1, BR1.3).
5. It runs the 24,000 and 24,001 divisions request and compares each surface with the reference model's answer computed at run time (BR3.4).
6. The step prints its time; a difference names the line, its section and the surface.

### W4. Prove the surfaces agree on every error

1. A test reads the contract summary's rule table and limits table and requires a case for each reachable entry (BR4.1).
2. For each case (the raw cases of `fixtures/raw/`, including those U4 adds, and the generated oversized request) it requires the library's answer to be the committed expected error with the intended code and rule or limit name (BR4.2).
3. It then compares the real program (standard error, exit 2, standard output empty) and the compiled bridge with that document; the invalid-UTF-8 case runs through the byte decoder and the real program only.
4. The argument refusal and the I/O failures are not part of this check (BR4.3).

### W5. Pin the headline numbers by hand

1. A test reads the committed records and asserts the hand-worked values: frames 4,800 and 4,000, the shared half-beat at frame 12,000, bar 5 from frame 384,000 and bar 8 to frame 767,999, one seventh of a beat as frame 3,428 with remainder 4/7 (`nearestFrame` 3,429), and the 128 BPM bars meeting at frame 82,688 (`range.firstFrame` and `endFrameExclusive`; bar 2's first point is frame 82,687 with remainder 1/2) (BR1.4).

## Scenarios (worked examples the tests must reproduce)

| # | Situation | Expected |
|---|-----------|----------|
| S1 | The one-bar request, divisions 5 and 6 | The first nonzero ticks are at frames 4,800 (1/5 beat) and 4,000 (1/6 beat): in the U1 record and the hand-worked check |
| S2 | The viewer's two-bar request | The half-beat at frame 12,000 appears once, reached by divisions 2, 4 and 6 |
| S3 | Bars 5 to 8 at 120 BPM, 4/4, 48 kHz | The range is frames 384,000 to 767,999 |
| S4 | One seventh of a beat at 120 BPM, 48 kHz | The exact position is 24,000/7 frames: frame 3,428, remainder 4/7; `nearestFrame` 3,429 when asked |
| S5 | 128 BPM, 4/4, 44.1 kHz, bars 1 and 2 | Without `nearest`: bar 1's `endFrameExclusive` and bar 2's `firstFrame` are both 82,688, and bar 2's first point is frame 82,687 with remainder 1/2 (the boundary is the half frame 82,687.5); with `nearest`: its `nearestFrame` is 82,688 |
| S6 | 7/8 grouped 2+2+3, 6/8 grouped 3+3 with a dotted-quarter tempo, 3/4 | Each has its recorded result and agrees on every surface |
| S7 | Divisions 24,000 and 24,001, one bar at 120 BPM, 48 kHz | Compared with the reference model at run time on all surfaces; 24,001 is unavailable with `framesPerStep` 24,000/24,001; nothing committed |
| S8 | `lookup` of the one-bar request with divisions `[6, 5, 5]` | The one-bar example (sorted, deduplicated) |
| S9 | `lookup` of the same request with tempo `120.0` | A miss (tempo text is exact) |
| S10 | `lookup` of the same request with `dotted` omitted and with `dotted: false` | The same record (the default applies) |
| S11 | `lookup` with `frameRounding: "nearest"` and without it | Two different records (the `nearest` and the plain example) |
| S12 | `lookup` of 65 division entries that reduce to {5, 6} | A miss, although the {5, 6} example is in the set |
| S13 | A set holding two examples with one key, one fixture text that is not a fixture, or an example whose request lists more than 64 division entries | The set is not built; the error names the example |
| S14 | A raw input for each reachable rule and limit | The library gives the committed error with the intended rule or limit; the program and the bridge give the same document |
| S15 | The matrix's three deliberately refused lines | `limit-exceeded` on `positions` on every surface |
| S16 | A matrix line on which one surface differs | The check fails naming the line, its section and the surface |

## Entity relationships (derived from `entities.md`)

```mermaid
erDiagram
    RecordedSet ||--o{ RecordedExample : holds
    RecordedExample ||--|| GridRequest : holds
    RecordedExample ||--o| GridResult : expects
    RecordedSet ||--o{ LookupKey : "indexes by"
    LookupAnswer ||--o| RecordedExample : returns
    SurfaceAgreementRun ||--o| MatrixRequest : runs
    SurfaceAgreementRun ||--o| RecordedExample : runs
    SurfaceAgreementRun ||--o| ErrorCase : runs
    ErrorCase ||--|| ContractError : expects
```

## Rules summary (derived from `rules.md`)

BR1 keeps the C4 grid fixtures, defines the set of small recorded examples, and has the independent reference model write their results, with hand-worked anchors. BR2 defines the lookup: a `RecordedSet` in the contract crate, duplicate keys refused, tempo text exact, defaults applied, 64-entry limit before deduplication, rounding omitted or `nearest` kept apart, a miss as a plain value. BR3 runs every matrix request and recorded example on all three surfaces as a timed step 4c, proves the tested range, and checks divisions 24,000 and 24,001 against the model at run time. BR4 gives every reachable rule and limit an error case, checks its intended failure and compares the full documents.

## Order of the work inside the unit

1. Tests first (cross-surface and contract, as the team practice says): the lookup tests (S8 to S13) against a stub `RecordedSet`; the error-matrix completeness test and the added error cases (S14); the matrix test (S15, S16) and the recorded-example checks (S1 to S6, hand-worked anchors) written against the current surfaces, so they show what already holds.
2. Write the recorded results with the reference model; add the example files.
3. Implement `RecordedSet` and its lookup; the lookup tests go green.
4. Add step 4c to `bash scripts/check.sh` and the documents (README, contract summary C4: the lookup key rule and the amended 24,000/24,001 sentence).

## Existing U1 to U3 tests that change

Three existing tests assume `fixtures/grid/` holds exactly the four U1 files, and U4 adds files there, so each changes to pin the four U1 files by name and digest while allowing the recorded set beside them (BR1.1):

- `crates/timetravel-engine/tests/compat.rs`: the check "nothing else sits in the success folder" compares the folder with the four listed files; it now requires the four to be present and unchanged, and every other file to be a recorded example of the set (BR1.1).
- `crates/timetravel-engine/tests/fixtures.rs`: `fixtures_grid_the_four_success_fixtures_are_recorded` compares the name set with four names; it now checks that the four names are present, and the recorded examples have their own checks (BR1.1, BR1.3).
- `crates/timetravel-cli/tests/agreement.rs`: `agreement_two_bar_and_nearest_fixtures_are_identical_on_every_surface` asserts `cases.len() == 4`; it now covers the four U1 files by name, and a second test runs every recorded example (BR3.1). The same file also gains the error matrix (BR4) and the bounded process wait (BR3.5, shared from `process.rs`).
- The engine's `reference_model.rs` keeps its cases and gains the recorded-example writer (the regenerate command).
- `crates/timetravel-cli/tests/process.rs` keeps its tests, but its bounded-wait helper (`wait_bounded`, private to that test target today) moves into a new shared test-support module (`crates/timetravel-cli/tests/support/mod.rs`) that `process.rs` and `agreement.rs` both include with `mod support;` (the measurement helper `shared.rs` belongs to the measure crate and is not used here); its behaviour does not change (BR3.5).
- `scripts/check.sh` gains step 4c, which runs only the matrix test file and the 24,000/24,001 test with `--ignored`, never workspace-wide (BR3.3). The recorded examples, the error matrix (BR4.1 completeness test) and the lookup tests run in the ordinary steps 4 and 5.
- The contract summary's C4 gains the lookup key rule (tempo text, defaults, the 64-entry limit) and its sentence naming divisions 24,000 and 24,001 among the recorded examples is amended (see the departure below); nothing in the engine, the decoder, the bridge or the viewer changes.

## Departure from the approved inception documents (owner decision Q2)

AC6.2.2, the U4 unit definition, the component description and contract C4 list divisions 24,000 and 24,001 among the recorded examples. The eligible 24,000-division result is about 25 MB, far over the 60 KB per file the team agreed, so the owner decided to check both divisions against the reference model at run time instead (BR3.4). The approved inception documents are not rewritten, with one exception: the contract summary is the live contract, so its C4 sentence (the lookup key rule and the 24,000/24,001 sentence) is amended in Code Generation. `components.md`, `unit-of-work.md`, `stories.md` (AC6.2.2) and the other approved inception documents keep their original wording; this departure, shown at the Bolt checkpoint and recorded in the traceability file, is the record of the difference.

## Assumptions & Open Questions

- How the reference model is shared with the cross-surface test (BR3.4), and what that does to the test-only dependencies, is decided in NFR Requirements. [assumption]
- The names of the recorded files and of the added error cases are chosen in Code Generation. [assumption]
- The lookup key rules are added to the contract summary (C4) as written in BR2.3; the contract version stays `0.1` because no field, code or rule name changes. [assumption]
- The pre-merge time of step 4c is measured in Code Generation and reported at the checkpoint; the aim of about five minutes stays. [FDQ Q5]
