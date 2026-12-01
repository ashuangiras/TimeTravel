# Code Generation Plan — u4-cross-surface-checks (Bolt 4)

## Summary

- Builds: the recorded-response lookup (`RecordedSet`, in the contract crate) and the cross-surface proof around it: twelve small recorded examples written by the independent reference model, the full 821-request matrix compared across the library, the real program and the compiled bridge (a new, separately timed step 4c of `bash scripts/check.sh`), the 24,000/24,001 check against the model, and an error matrix with a case for every reachable rule and limit.
- Touches: the contract crate (a new `recorded.rs` module and tests), the engine crate's tests (`reference_model.rs`, `compat.rs`, `fixtures.rs`), the CLI crate's tests (a new `tests/support/mod.rs` and `tests/matrix.rs`, changes to `agreement.rs` and `process.rs`), `scripts/check.sh`, `scripts/wasm-agreement.mjs`, `fixtures/` (twelve recorded files, about ten raw error cases, one small request file), the contract summary's C4, `README.md` and `docs/checkpoints/`. **Nothing in the engine, the decoder, the bridge, the program or the viewer changes**, and `Cargo.lock` does not change.
- Tests: about 55 new tests as a planning figure (the acceptance criteria and the 80% floor are the gates): lookup and build-failure tests (~14), recorded-example checks (~8), error-matrix and completeness tests (~6), helper tests (~6), step 4c matrix and 24,000/24,001 tests (~8, ignored by default), changes to three existing pinning tests, plus the data-driven cases that run inside the existing agreement test (twelve examples and about ten error cases on three surfaces).

## Sources

- Design for this unit in `../functional-design/` (`rules.md` BR1.1 to BR4.3, `entities.md`, `functional-spec.md` S1 to S16), `../nfr-requirements/`, `../nfr-design/` (decisions PD1 to PD9, SE1 to SE8, SC1 to SC5, RD1 to RD10, OD1 to OD8, LC18 to LC28) and `../infrastructure-design/`.
- The contract `../../../inception/contract-design/contract-summary.md` (C2, C4, H7, the rule table and the limits table), the unit `../../../inception/units-generation/unit-of-work.md`, the requirements, and the merged code on `main` at `95d3aed`.
- The Testing Contract (`aidlc engine testing-posture render`): methodology **custom**; for the engine and the contract, exact-value, range-boundary and cross-surface tests come before the corresponding behaviour. Strategy standard plus the 80% line-coverage floor, scoped as the team said (the engine, `EngineApi`, the contract and the decoder; the lookup is in the contract crate, so it counts).
- The project notes carried into this plan (`project.md` Corrections): the owner's U4 decisions (the split 24,000/24,001 check joined by one committed request, step 4c at 90 seconds or less and about five minutes in total, all 821 requests kept), the B3 note (rebuild `timetravel` in release mode and record the commit for any measurement; CLI timings are baselines; unverified browser items stay unverified), and the Bolt rules (stop at the checkpoint; no merge or next Unit before approval).

## How the build is organised

B4 is one Bolt on one short-lived branch, `bolt-4-u4-cross-surface-checks`, from `main` at `95d3aed`, with one squash merge. Nothing merges, and U5 does not start, until the owner approves the Bolt checkpoint.

| Internal checkpoint | Delivers |
|---------------------|----------|
| 1 | The branch and baseline; the tests written first: lookup tests against a stub `RecordedSet` (red), the error-matrix completeness test (red), the shared helper and the Node runner move, the matrix and 24,000/24,001 tests (pass at once or red where files are missing), the recorded-example checks (red until the files exist), and the three folder-pinning tests changed in place |
| 2 | The data and the behaviour: about ten raw error cases, the twelve recorded files written by the model, `RecordedSet` implemented; every ordinary test green |
| 3 | Step 4c in `scripts/check.sh`, the documents, the full run with times, the lookup timing, the evidence |

## Layout decided in this plan

| Piece | Choice |
|-------|--------|
| Lookup | `crates/timetravel-contract/src/recorded.rs`, exported from the crate: `RecordedSet::new(examples: &[&str]) -> Result<RecordedSet, RecordedSetError>` over fixture texts (each is read with the existing `parse_grid_fixture` and `decode_request`), `RecordedSet::lookup(&self, request: &GridRequest) -> Option<&RecordedExample>`, `RecordedExample { name, description, request, expected }` and `RecordedSetError { kind, names }` with the four kinds of BR2.2. The key is a private `LookupKey` (tempo text, dotted, meter, grouping, sample rate, start bar, bar count, sorted and deduplicated divisions, rounding as supplied); divisions are compared by the numeric order on `WholeNumber`'s canonical text (PD2). The module obeys the crate's lints (`unwrap_used`, `expect_used`, `panic`, `indexing_slicing`) |
| Recorded files | Twelve files in `fixtures/grid/`, named as the example (`bars-5-to-8`, `bar-5-alone`, `adjacent-128-bpm-bar-1`, `adjacent-128-bpm-bar-1-nearest`, `adjacent-128-bpm-bar-2`, `adjacent-128-bpm-bar-2-nearest`, `one-seventh-of-a-beat-and-nearest`, `six-eight-3-3-dotted-quarter`, `meter-3-4-divisions-2-3`, `meter-7-8-2-2-3-divisions-2-3`, `fractional-tempo-133-3`, `one-bar-no-divisions`), each with a request taken from the same-named `worked_examples()` entry of the model where one exists. A fixed layout (the C4 shape, two-space indent, trailing newline, no timestamp) is written by one regenerate test in `reference_model.rs`, run with `cargo test -p timetravel-engine --test reference_model -- --ignored --exact regenerate_recorded_examples`; it refuses a file over 60,000 bytes |
| Folder pins | `compat.rs`, `fixtures.rs` and `agreement.rs` change in place: the four U1 files stay pinned by digest and name; any other file in `fixtures/grid/` must be a recorded example of the set |
| Test support | `crates/timetravel-cli/tests/support/mod.rs` (with `#![allow(dead_code)]`): the bounded wait from `process.rs` (60 seconds per program run, kill and reap), a stream-summary helper, the Node runner parameterised by the cases and an optional answers directory, and the difference reporter (line, section, surface, offset, 80-byte window). `process.rs` and `agreement.rs` use it |
| Node script | `scripts/wasm-agreement.mjs` gains an optional fourth argument, an answers directory; with it each answer is written to `<dir>/<index>.txt` and only the module line and `<index><TAB><byte length>` lines go to standard output; without it the script is unchanged |
| Step 4c tests | `crates/timetravel-cli/tests/matrix.rs` (every test `#[ignore]`d with a reason): the 821 lines, the tested-range check, the three surfaces, the refused section, and the CLI half of the 24,000/24,001 check; scratch under `target/agreement/matrix/` (cleared at the start and removed at the end). The model half is one `#[ignore]`d test in `reference_model.rs`, `model_agrees_on_divisions_24000_and_24001`, selected with `--exact`. Both read `fixtures/matrix/divisions-24000-24001.json` and assert its content |
| Error matrix | About ten new raw cases in `fixtures/raw/` for `required`, `positive-whole-number`, `greater-than-zero`, `allowed-range`, `grouping-sum`, and the limits `tempo-decimal-digits`, `start-bar`, `bar-count`, `division` and `positions`; the existing `agreement.rs` glob runs them on the three surfaces; the completeness test lives in `crates/timetravel-contract/tests/` beside `vocabulary.rs` and reads the rule table, a small new reader for the limits table, the committed `expected` documents and the generated oversized request |
| Pre-merge command | `scripts/check.sh` gains **step 4c** inside the `ENABLE_TESTS` block after 4b: a function that runs the two cargo commands, captures and prints their output, requires exactly one `test result:` line per command reading `ok. <declared count> passed; 0 failed` and refuses a declared count of zero, with its own timer |

## Review notes built in

From the NFR and Infrastructure Design reviews (all resolved in the design and carried here): the engine half sits in `reference_model.rs` selected with `--ignored --exact` (a recorded deviation from NFR3.6's own-file wording, reason in PD3); the shared module carries `#![allow(dead_code)]` as `crates/viewer-core/tests/common/mod.rs` does; the limits-table reader is new (the vocabulary test parses only the rule table); the numeric key sort handles negative numbers (PD2); step 4c never runs `--ignored` workspace-wide; the matrix scratch folder is separate from the `node-cases` folder of `agreement.rs`; cargo may rebuild a little in step 4c, which counts in its timer.

From the owner's decisions and the project notes: divisions 24,000 and 24,001 are **not** recorded (the owner's Q2 answer; a departure from AC6.2.2, C4, `unit-of-work.md` and `components.md`, shown at the checkpoint, with C4 amended in this plan); the two U1 limit regressions and the three superseded U1 raw cases stay raw and outside the lookup; the four U1 examples are never rewritten; the unverified browser items (Safari, VoiceOver, the three Firefox checks, a real trap in a non-Node engine, normal windows) stay unverified.

## Decisions for the owner to confirm with this plan

1. **The twelve recorded examples and their names**, as listed above (BR1.2), each at most about 60 KB, written by the independent model.
2. **Step 4c's form**: two named cargo commands with declared test counts, never workspace-wide `--ignored`; its time and the total are measured on the first run and set against 90 seconds and about five minutes (missed aims are reported with proposals, the 821 requests are never trimmed).
3. **The engine half of the 24,000/24,001 check in `reference_model.rs`** with an exact-name filter, rather than a file of its own.
4. **The departure from the inception documents** for 24,000 and 24,001 and the amended C4 sentence (the other inception documents keep their wording).

## Steps

### Internal checkpoint 1: branch and tests first

- [x] **Step 1. Branch and baseline.** Create `bolt-4-u4-cross-surface-checks` from `main` at `95d3aed`; run `bash scripts/check.sh` once and record the result and its per-step times as the baseline. (Infrastructure Design procedure step 1.)
- [x] **Step 2. Lookup tests against a stub.** In the contract crate add `recorded.rs` with a stub `RecordedSet` (`new` returns an empty set, `lookup` returns `None`), export it, and write `crates/timetravel-contract/tests/recorded.rs`: S8 (`[6, 5, 5]` finds the one-bar example), S9 (tempo `120.0` is a miss), S10 (`dotted` omitted equals `false`), S11 (omitted rounding and `"nearest"` are two records), S12 (65 division entries reducing to {5, 6} is a miss although the {5, 6} example is in the set), S13 (two examples with one key, a text that is not a fixture, an example with more than 64 division entries, duplicate names, each a `RecordedSetError` of its kind naming the example; no set is built), numeric ordering of divisions including values above `u64` and negative numbers, determinism and read-only use (two lookups, a shared reference), no panic on a seeded set of generated requests and damaged texts (a small generator in this test file), and the timing test (builds a set from every committed example, prints the build time and a mean lookup time with `Instant`). The tests use the committed files under `fixtures/grid/` for the four U1 examples. Commit the red tests. (BR2.1 to BR2.5; NFR10.1 to NFR10.3, NFR10.7, NFR2.4, NFR3.3, NFR8.10; S8 to S13.)
- [x] **Step 3. The error-matrix completeness test.** In `crates/timetravel-contract/tests/` add the completeness test: build the set of (code, rule or limit name) pairs from the committed `expected` documents of `fixtures/raw/` plus the generated oversized request (`request-bytes`), read the entries of the contract summary's rule table (as `vocabulary.rs` does) and of its limits table (a small new reader), add the code `unsupported-version`, remove the named exclusions (`exact-value-bound`, `exact-integer-magnitude`, `first-slice-subset`, `not-yet-supported`, `engine-failure`, `wasm-start-failure`, `unexpected-argument`) and compare in both directions, naming a missing or unknown pair. Red until Step 8 adds the ten cases. (BR4.1; NFR10.13, NFR8.6.)
- [x] **Step 4. Shared test support and the Node script.** Create `crates/timetravel-cli/tests/support/mod.rs` and move into it, unchanged in behaviour, the bounded wait of `process.rs` (60 seconds per program run) and the Node runner of `agreement.rs` (parameterised by the cases and an optional answers directory); add the stream-summary helper, the difference reporter and a 300-second bound for the Node batch; extend `scripts/wasm-agreement.mjs` with the optional fourth argument. `process.rs` and `agreement.rs` use the module; their tests pass unchanged. Add the helper's own tests: a child that never exits is killed and reaped, a child that fills a pipe is drained, the reporter's message for a deliberately altered answer names the line, section, surface and offset, the three-argument Node mode still prints answers. (BR3.5; NFR3.7, NFR8.5, NFR10.12; SE5, SE6, PD5.)
- [x] **Step 5. The matrix and the 24,000/24,001 request (CLI half).** Add `fixtures/matrix/divisions-24000-24001.json` and `crates/timetravel-cli/tests/matrix.rs` (every test `#[ignore]`d with a reason): (a) the tested-range check over `requests.jsonl` and `manifest.json` (sample rates, the tempo band with fractional tempos, the four meters, near-origin and hundreds-of-bars start positions, the division groups, the section counts 18, 400, 400, 3); (b) every line through the library, a fresh `timetravel` process per request (output drained concurrently, classified: exit code, stream, one line ending in a newline, the other stream empty) and one Node batch (answers read one file at a time from `target/agreement/matrix/`, cleared first and removed after), compared text for text with a difference named by line, section and surface; the three `deliberately-refused` lines must be `limit-exceeded` on `positions` everywhere and every other line a grid result; (c) the CLI half of the 24,000/24,001 check: the file's content is asserted, then the program's and the bridge's answers equal the library's, and division 24,001 is unavailable with `framesPerStep` 24000/24001. These run on the current surfaces, so they pass at once. (BR3.1 to BR3.5; NFR2.1, NFR2.2, NFR3.4, NFR10.5, NFR10.10, NFR10.11; S15, S16, S7.)
- [x] **Step 6. The model half and the recorded-example checks (red).** In `crates/timetravel-engine/tests/reference_model.rs` add: the `#[ignore]`d `model_agrees_on_divisions_24000_and_24001` (asserts the request file's content, then the library's full typed result equals the model's); a stub recorded-example writer; and the ordinary tests that read `fixtures/grid/`: regeneration equality (each committed file equals what the model writes), engine-versus-record on the decoded and the typed path, the model's answer for each of the four U1 examples equals its record, and the 60,000-byte limit per added file. Add the hand-worked values test (reads the committed files only: frames 4,800 and 4,000, the half-beat 12,000 shared by divisions 2, 4 and 6, bars 5 to 8 as `range.firstFrame` 384,000 and `range.endFrameExclusive` 768,000, one seventh as frame 3,428 with remainder 4/7 and `nearestFrame` 3,429, the 128 BPM bars meeting at 82,688). Change `compat.rs`, `fixtures.rs` and `agreement.rs` in place so the four U1 files stay pinned by digest and name and other files in `fixtures/grid/` are allowed if they parse as recorded examples; the second `agreement.rs` test runs every recorded example on the three surfaces and requires the library's answer to equal the record. Commit. The recorded-example checks stay red until Step 9. (BR1.1 to BR1.4; NFR10.8, NFR10.9, NFR1.1, NFR2.3; S1 to S7.)

### Internal checkpoint 2: the data and the behaviour

- [x] **Step 7. The error matrix: the new raw cases and the two-step proof.** Add about ten raw cases to `fixtures/raw/` (the C4 raw-case shape, a name and a description) for `required`, `positive-whole-number`, `greater-than-zero`, `allowed-range`, `grouping-sum` and the limits `tempo-decimal-digits`, `start-bar`, `bar-count`, `division`, `positions`, each with the library's actual error document as `expected` after the intended failure is confirmed by hand against the contract summary's rule and limits tables; extend `agreement.rs` so that for every raw case the library's answer first equals the committed `expected` byte for byte, and then the real program (standard error, exit 2, standard output empty) and the bridge equal it (the invalid UTF-8 case on the byte decoder and the program only). The completeness test of Step 3 goes green. (BR4.1 to BR4.3; NFR10.4, NFR10.13; S14.)
- [x] **Step 8. Write the twelve recorded files.** Implement the writer (BR1.3) in `reference_model.rs` and run it once on purpose; check the four U1 files are untouched (the digests of `compat.rs`); each file is at most about 60,000 bytes; read the hand-worked values off the written files. Commit the files. The regeneration-equality, engine-versus-record, model-versus-U1, size and hand-worked tests go green. (BR1.2 to BR1.4; NFR2.3, NFR10.8; SC4, RD2.)
- [x] **Step 9. Implement `RecordedSet`.** Fill in `recorded.rs` as laid out above: `new` reads each text with `parse_grid_fixture` and `decode_request`, refuses an unreadable text, a request that cannot be keyed (more than 64 supplied division entries) and duplicate names and keys in that order, and builds the map; `lookup` derives the key (64-entry limit before sort and dedupe; tempo text exact; defaults applied; rounding as supplied) and reads once, returning the record by reference. No `unwrap`, `expect`, `panic` or indexing. The Step 2 tests go green. (BR2.1 to BR2.5; NFR10.1 to NFR10.3, NFR10.7; PD1, PD2, SE1 to SE4, RD1.)
- [x] **Step 10. Checkpoint 2 check.** Run `cargo fmt --all --check`, the workspace Clippy with `-D warnings`, `cargo test --workspace --locked` and `bash scripts/check.sh`; commit. (NFR8.2.)

### Internal checkpoint 3: step 4c, documents, evidence

- [x] **Step 11. Step 4c in `scripts/check.sh`.** Add a step function inside the `ENABLE_TESTS` block after 4b: `cargo test -p timetravel-cli --test matrix --locked -- --ignored` and `cargo test -p timetravel-engine --test reference_model --locked -- --ignored --exact model_agrees_on_divisions_24000_and_24001`, each captured and printed, each required to produce exactly one `test result:` line reading `ok. <declared count> passed; 0 failed` with the count declared beside the command (and a count of zero refused), run as `run_step 4c "cross-surface matrix" …` with its own timer; update the script's header comment. Prove it by temporarily filtering to a wrong test name (the step must fail), then restore. (NFR3.4, NFR3.6, NFR10.10; RD4.)
- [x] **Step 12. Documents.** Amend the contract summary's C4: the lookup key rule (tempo text exact, defaults applied, at most 64 supplied division entries before deduplication, divisions sorted and deduplicated, rounding as supplied) and the sentence that named divisions 24,000 and 24,001 among the recorded examples (they are checked against the model at run time); the contract version stays `0.1`. `README.md` gains one line for step 4c with its two on-demand commands and one for the recorded examples and the regenerate command. (NFR8.3; FD BR1.2, BR2.3.)
- [x] **Step 13. Run the checks and record the figures.** Run `bash scripts/check.sh` and record every step time, step 4c and the total against 90 seconds and about five minutes (if either is missed, name the slowest steps and propose changes; the 821 requests stay whole); run the lookup timing test with `-- --nocapture` once; record the machine and tool versions; count the committed test data against the 2 MB aim. (NFR3.3 to NFR3.5, NFR7.1, NFR8.1; OD1, OD6.)
- [x] **Step 14. Evidence.** Write `checkpoint-evidence.md` in the unit record and the short summary `docs/checkpoints/b4-u4-cross-surface-checks.md` in the fixed shape of OD4 (tests and engine-scope coverage; every step time; matrix and error-matrix counts and surfaces; the lookup tests and timing; data size; the departure for 24,000 and 24,001; the unverified browser items). (NFR8.8; OD4.)

## Testing Contract

```json
{
  "version": 1,
  "methodology": "custom",
  "source": "team",
  "ordering": "For the engine and the contract, exact-value, range-boundary and cross-surface tests are written before the corresponding behaviour, and for the browser viewer, tests and checks follow each interaction as it is built, including keyboard navigation and tick inspection.",
  "scope": "mvp",
  "test_strategy": "standard",
  "project_type": "greenfield",
  "applicable_notes": [
    {
      "layer": "org",
      "text": "We treat tests as a first-class deliverable in every Bolt. The specific\nmethodology (TDD, BDD, ATDD, or classic test-after) is affirmed at\npractices-discovery and recorded in `team.md` under this heading with explicit\n`Methodology` and `Ordering` fields; Code Generation resolves those fields\nindependently from coverage, tooling, and scope notes.\n\nWhen no posture has been affirmed, our default per scope is:\n- **Methodology**: test-after\n- **Ordering**: implement each applicable testable layer, then write and run\n  that layer's tests.\n- `mvp`, `enterprise`, `feature`, `infra` add an 80% line-coverage\n  floor and CI execution before merge.\n- `bugfix`, `security-patch` add a targeted regression for the specific\n  bug/vulnerability and require the existing suite to remain green.\n- `express` uses the Minimal strategy: requirement-driven unit tests (one per\n  requirement, with a happy-path floor per component); existing tests remain\n  green.\n- `poc`, `refactor`, `workshop`, `classic` add no extra new-test floor and require the\n  existing suite to remain green.\n\nThe active `Test Strategy` still applies in every scope and determines test\nvolume/types. Scope floors are additive; they never reduce or replace the\nselected strategy.\n\nBuild and Test verifies defined coverage floors and affirmed quality targets;\nthey may not be weakened to make a step pass.\n\nAffirm a stricter posture in `team.md` if the team commits to one."
    },
    {
      "layer": "team",
      "text": "- **Methodology**: custom\n- **Methodology evidence**: the interview answer mixes two cadences. The engine\n  and the contract are test-first, and the browser viewer is test-after, so the\n  answer fits none of tdd, bdd, atdd or test-after alone.\n- **Ordering**: For the engine and the contract, exact-value, range-boundary and cross-surface tests are written before the corresponding behaviour, and for the browser viewer, tests and checks follow each interaction as it is built, including keyboard navigation and tick inspection.\n- Coverage: an 80% line-coverage floor, scoped to the engine. Line coverage is the\n  share of source lines that tests execute.\n- One documented local command runs formatting, lint, build, tests and coverage.\n  We run it before each merge.\n- The approved acceptance checks are required independently of the coverage\n  percentage. Reaching 80% does not replace them.\n- Cross-surface contract checks (library, CLI and WebAssembly bridge) are\n  automated from the first slice.\n- Browser acceptance is a manual checklist run in current Chrome, Firefox and\n  Safari first. We record which browser versions were actually tested and mark\n  the rest as unverified. Browser automation is decided later."
    }
  ],
  "obligations": {
    "strategy": "standard",
    "strategy_volume": [
      "Five to eight tests per component.",
      "Unit tests plus integration tests for key boundaries.",
      "Add E2E, performance, or security tests when requirements demand them."
    ],
    "scope_floor": [
      "Meet an 80% line-coverage floor.",
      "Run the selected tests in CI before merge."
    ],
    "combination_rule": "Apply every selected-strategy obligation and every scope-floor obligation; neither replaces the other, and a targeted scope regression may add the narrowest necessary test type beyond the strategy default."
  },
  "plan_profile": {
    "methodology": "custom",
    "runner_step": "Bootstrap the minimal test runner/configuration and record the exact unit-scoped command.",
    "runner_ready_before_first_test": true,
    "testable_layers": [
      "Data model / database behavior",
      "Repository / data access",
      "Business logic",
      "API / endpoint",
      "Frontend behavior"
    ],
    "steps": [
      "Project structure and production configuration skeleton.",
      "Bootstrap the minimal test runner/configuration and record the exact unit-scoped command.",
      "Custom ordering - For the engine and the contract, exact-value, range-boundary and cross-surface tests are written before the corresponding behaviour, and for the browser viewer, tests and checks follow each interaction as it is built, including keyboard navigation and tick inspection.",
      "Implementation and tests - preserve that exact ordering; do not convert it to layer-local TDD.",
      "Environment/build configuration.",
      "Documentation and traceability."
    ]
  },
  "input_sha256": "sha256:213e0428cb3ca2a9d2e63c2064575bbff8e507231f1d3976b94f604612255d1f",
  "contract_sha256": "sha256:9c0666ead09740adea8264da2b2a27ff96127c0b56050b4b0447f8949ed99eaa"
}
```
