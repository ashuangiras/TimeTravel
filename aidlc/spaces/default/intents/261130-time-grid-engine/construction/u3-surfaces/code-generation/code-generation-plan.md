# Code Generation Plan — u3-surfaces (Bolt 3)

## Summary

- Builds: the complete command line tool and the complete browser bridge. Almost all of both already exist (U1 built them, U2 made the engine behind them complete), so U3 is small and specific: the tool refuses any argument before reading anything (`unexpected-argument`), the cross-surface proof gains its argument, boundary and tempo-121 cases, two real-process tests (held-open standard input, closed pipe) prove the process-level behaviour, and a new program measures the real executable end to end.
- Touches: the contract crate (one additive rule name and its message), the CLI crate (`run_with_args`, `main`, new tests), the measurement crate (a third program and one shared helper file), the contract summary, `README.md`, `measure/README.md` and `docs/checkpoints/`. **Nothing in the engine, the decoder or the bridge changes**, `scripts/check.sh` gets no new step and `Cargo.lock` does not change.
- Tests: about 30 new tests as a planning figure (the acceptance criteria and the 80% floor are the gates): argument tests through the runner with injected streams (~8), real-process tests (~4), agreement additions (~5), contract message and vocabulary tests (~3), measurement-helper unit tests (~10).

## Sources

- Design for this unit in `../functional-design/` (`rules.md` BR1.1 to BR4.2, `entities.md`, `functional-spec.md` S1 to S15), `../nfr-requirements/`, `../nfr-design/` (decisions PD1 to PD6, SC1 to SC7, SD1 to SD4, RD1 to RD7, OD1 to OD4) and `../infrastructure-design/`.
- The contract `../../../inception/contract-design/contract-summary.md` (C2, C3, the vocabulary table, the versioning paragraph), the unit `../../../inception/units-generation/unit-of-work.md`, the requirements, and the merged code on `main` at `dd1015f`.
- The Testing Contract (`aidlc engine testing-posture render`): methodology **custom**; for the engine and the contract, exact-value, range-boundary and cross-surface tests come before the corresponding behaviour. Strategy standard (five to eight tests per component, integration tests at key boundaries) plus the 80% line-coverage floor, scoped as the team said (the engine, `EngineApi`, the contract and the decoder; the tool, the bridge and the measurement program are covered by their required tests). The viewer is untouched.
- The project notes carried into this plan (`project.md` Corrections): the U3 NFR Design note (parse `/usr/bin/time -l` by its label, never split at the first newline; check exit code and the tool's stderr apart; verify the pass-through and the byte unit before any figure; the broken-pipe test on case d), the U2 checkpoint decisions (provisional heavy-case targets stay as they are; unverified browser items carried forward), and the Bolt rules (stop at the checkpoint; no merge or next Unit before approval).

## How the build is organised

B3 is one Bolt on one short-lived branch, `bolt-3-u3-surfaces`, from `main` at `dd1015f`, with one squash merge. Nothing merges, and U4 does not start, until the owner approves the Bolt checkpoint.

| Internal checkpoint | Delivers |
|---------------------|----------|
| 1 | The branch and baseline; the tests written first: argument tests (red), per-case and boundary tests across the surfaces and the real-process tests (these pass at once, they show what already holds) |
| 2 | The behaviour: the contract entry, `run_with_args`, `main`, the documents; every test green |
| 3 | The measurement program, `bash scripts/check.sh`, the measurement run, the evidence, the README and checkpoint notes |

## Layout decided in this plan

| Piece | Choice |
|-------|--------|
| Contract entry | `ContractError::unexpected_argument()` in `crates/timetravel-contract/src/messages.rs`, code `malformed-request`, rule `unexpected-argument`, no field, constant message. The vocabulary table of the contract summary gains the row; the vocabulary test (`tests/vocabulary.rs`, which parses that table) gains the constructor |
| Message wording | "The tool takes no arguments. Send the request on standard input: timetravel < request.json" (final wording fixed in Step 6 within BR1.2: shows the invocation, names no argument value) |
| Argument gate | `pub fn run_with_args<A, R, O, E, F>(arguments: A, input: R, stdout: &mut O, stderr: &mut E, engine: F) -> i32` with `A: IntoIterator<Item = OsString>`, beside the unchanged `run`, exported from the crate; it never touches `input` when `arguments` yields anything, uses the existing private `report` helper and `EXIT_REQUEST_FAILURE`, and otherwise calls `run` |
| Program entry | `crates/timetravel-cli/src/main.rs` calls `run_with_args(std::env::args_os().skip(1), …)` |
| Real-process tests | A new test file `crates/timetravel-cli/tests/process.rs` (separate from `agreement.rs`): held-open standard input, the argument cases through the real process, and the broken pipe. A small shared helper in that file waits for a child for at most 10 seconds by polling `try_wait`, then kills and reaps it and fails |
| Agreement additions | In `crates/timetravel-cli/tests/agreement.rs`: tempo 121, the exact-cap request (S7), the multibyte over-cap request (S9), and a test naming which cases are inapplicable to the bridge |
| Measurement | `crates/timetravel-measure/src/cli_measure.rs` (third binary, declared like `compat_observe`) and `crates/timetravel-measure/src/shared.rs` (the case-list reader and nearest-rank percentile moved from `main.rs`, visibility `pub(crate)`, included by both programs with `#[path]`); the timing program's behaviour and report are unchanged |

## Review notes built in

From the NFR Design review (seven, all resolved in the design and carried here): `cli_measure` ignores the run counts of `measure/cases.txt` and runs letters a, c, e, f, g only; moved items are `pub(crate)` with a narrowly scoped `#[allow(dead_code)]` and a reason, because Clippy runs with `-D warnings` over every target; `cli_measure` writes its own report in the U2 row layout with macOS and Rust version rows and no verdict; the first memory pass is case g (exit 2) so the pass-through of the exit status can be told from a wrapper that returns 0; the byte unit is confirmed by the typical request's figure being between 1 MiB and 1 GiB; case g is checked for `limit-exceeded` with limit name `positions` and the same line length as in the timed runs; the broken-pipe test generates case d's request itself rather than reading a measurement file.
From the Infrastructure Design review (five): step 3 of `check.sh` already makes the release build; step 5 (coverage) also runs the new tests instrumented; the red commit compiles (a stub `run_with_args` that ignores its arguments); commands are run from the repository root; `measure/README.md` gains the `cli_measure` command.

## Decisions for the owner to confirm with this plan

1. **Message wording.** The sentence above; it shows `timetravel < request.json` and never echoes an argument. Confirmed or changed at the checkpoint.
2. **Contract version stays `0.1`.** A new rule name under an existing code is added as an additive vocabulary entry; one sentence in the versioning paragraph says a caller treats an unknown rule under a known code as that code. This is the open item the design left for the owner (BR1.2).
3. **Test file split.** The real-process tests go in a new `tests/process.rs`; the cross-surface comparison stays in `agreement.rs`.
4. **Where the helpers live.** `cli_measure` shares two moved helpers with the timing program through a small `shared.rs`; the timing program's behaviour, report and tests do not change.

## Steps

### Internal checkpoint 1: branch and tests first

- [x] **Step 1. Branch and baseline.** Create `bolt-3-u3-surfaces` from `main` at `dd1015f`; run `bash scripts/check.sh` once and record the result and its time as the baseline. (Infrastructure Design procedure step 1.)
- [x] **Step 2. Argument tests through the runner, with a stub.** In `crates/timetravel-cli/src/runner.rs` add a stub `run_with_args` that ignores its arguments and calls `run`, export it, and write the tests in the runner's test module with injected streams: an ordinary argument (`request.json`), `--help`, an empty argument, an argument that is not valid UTF-8 (built from bytes with `OsStringExt::from_vec`), several arguments, and no arguments (delegates to `run`, a normal result). Each refusal asserts: exit 2, standard output empty, standard error exactly one line that decodes as `malformed-request` with rule `unexpected-argument` and no field, the message contains `timetravel < request.json` and none of the argument text, and the reader was **never read** (a counting reader serves zero bytes). Also: a failing standard error writer on a refusal gives exit 1 and nothing else (RD1). Commit the red tests. (BR1.1, BR1.2; NFR10.1, NFR10.7, NFR10.12; S2, S3b.)
- [x] **Step 3. Real-process tests.** In the new `crates/timetravel-cli/tests/process.rs` (the program is `env!("CARGO_BIN_EXE_timetravel")`): (a) `timetravel --help` with standard input held open and silent ends within the 10-second bound with exit 2, empty standard output and one `unexpected-argument` line on standard error, then the test closes the pipe; (b) the same for an ordinary argument and for an argument that is not valid UTF-8; (c) the **broken pipe**: the request for case d (10,000 bars of 4/4, no divisions, generated in the test from the parameters of `measure/case-d-ruler-10000-bars-4-4.json`) is sent; the test first asserts through the library that the whole encoded result is larger than 1 MiB, then reads exactly one byte from the program's standard output, drops that handle, waits with the bound and asserts exit 1 and standard error of exactly one line decoding as `internal-failure`; (d) a helper test proving the bounded wait kills and reaps a child that never ends (a long-lived harmless child). Tests (a) and (b) fail until Step 6; (c) and (d) pass at once. (BR1.1, BR2.4; NFR10.1, NFR10.8, NFR10.9; S3, S14.)
- [x] **Step 4. Cross-surface additions, written first.** In `agreement.rs`: (a) **tempo 121**, built from the one-bar grid request with its tempo changed to 121, added to the set that runs on every surface and required to be a success on all three, compared with the library's result; (b) **S7**, a valid request padded with spaces to exactly 1,048,576 bytes, a success on every surface; (c) **S9**, a request whose multibyte characters make the UTF-8 length 1,048,577 bytes while the character count stays under the cap, `limit-exceeded` / `request-bytes` on every surface (the bridge measures bytes, not characters); (d) a test that names the inapplicable cases: the only cases the bridge cannot take are those whose bytes are not valid UTF-8 (the invalid UTF-8 raw case), checked through the library and the real tool; and the existing check that Node really ran counts the new cases. Existing cases and assertions stay. (BR3.1, BR3.2, BR4.1, BR4.2; NFR2.1, NFR2.2, NFR10.3; S6 to S10.)

### Internal checkpoint 2: the behaviour

- [x] **Step 5. Contract entry, vocabulary row first.** Add the row `| malformed-request | unexpected-argument | The tool was started with an argument |` to the vocabulary table of the contract summary and the matching sentence to the versioning paragraph (a caller treats an unknown rule under a known code as that code); run the vocabulary test (red: a documented rule no constructor produces). Then add `ContractError::unexpected_argument()` (code `malformed-request`, rule `unexpected-argument`, no field, the constant message of Step 6), add it to the test's list, and add a message test (shows the invocation, no argument text). Green. (BR1.2; NFR8.3, NFR10.12.)
- [x] **Step 6. The argument gate and the program.** Implement `run_with_args`: if `arguments.into_iter().next()` is `Some`, return `report(stderr, &ContractError::unexpected_argument())` without touching `input`; otherwise call `run`. Fix the final message wording. `main.rs` passes `std::env::args_os().skip(1)`. No `to_string_lossy`, no `--help` branch, no file open, no environment read. The Step 2 and Step 3 tests go green. (BR1.1, BR1.2; NFR10.1, NFR10.2; SC1, SC2, RD1.)
- [x] **Step 7. Contract summary C2 and the README.** C2 gains the arguments line (no arguments; any argument is `malformed-request` / `unexpected-argument`, exit 2, standard input not read); the README's description of the tool gains the "no arguments" sentence and the refusal's message. (NFR10.12; BR1.2.)
- [x] **Step 8. Checkpoint 2 check.** Run `cargo fmt --all --check`, the workspace Clippy with `-D warnings`, `cargo test --workspace --locked` and `bash scripts/check.sh`; commit. (NFR8.2.)

### Internal checkpoint 3: measurement, evidence

- [x] **Step 9. The measurement program.** Move the case-list reader and the nearest-rank percentile of `crates/timetravel-measure/src/main.rs` into `shared.rs` (visibility `pub(crate)`, otherwise unchanged; U2's tests of them pass unchanged) and include it from both programs with `#[path]`; the case record's unread fields in `cli_measure` carry a narrowly scoped `#[allow(dead_code)]` with a reason. Write `cli_measure.rs` as designed (PD2 to PD6): the release-build check, one fresh process per run with a writer thread and two reader threads draining in 64 KiB chunks into a tally (count, first byte, last byte, newline count), the per-run check (exit code, the stream, one line starting with `{`, the byte count of the first measured run, and for case g `limit-exceeded` with limit name `positions`), constants of 20/200, 3/30, 3/30, 3/30 and 10/100 warm-ups and runs for a, c, e, f, g, nearest-rank p50 and p95 with the run counts, the report in U2's row layout plus the macOS and Rust version rows and **no verdict**, and the separate peak-memory pass per case under `/usr/bin/time -l`, first for case g (the exit status must be 2; otherwise the harness refuses to continue), with stderr split **by line** (a line starting with `{` is the tool's error line, the rest is the `time` report), the `maximum resident set size` label parsed exactly once, and the typical request's figure required to lie between 1 MiB and 1 GiB. Unit tests for the helpers (line classification including the case-g shape and a success shape, report parsing, the tally, the percentile use, a wrong run being refused) run in step 4 of the check. (NFR3.3, NFR3.4; PD2 to PD6.)
- [x] **Step 10. The measurement documents.** Add the `cli_measure` command (from the repository root: `cargo build --release -p timetravel-cli`, then `cargo run --release -p timetravel-measure --bin cli_measure`) and its method beside the timing program's. (NFR3.3.)
- [x] **Step 11. Run the checks and the measurement.** Run `bash scripts/check.sh` (record the per-step times and the total against the five-minute aim); verify first, before recording anything, that `/usr/bin/time -l` passes the tool's exit status through (case g gives 2) and reports bytes; run `cli_measure` and keep its report. A figure that looks unsafe is recorded with a proposed fix, never gated. (NFR3.3 to NFR3.5, NFR8.1.)
- [x] **Step 12. Checkpoint evidence and notes.** Write the unit record's evidence file, the short `docs/checkpoints/b3-u3-surfaces.md` and the README size note with the CLI figures, their date and method; list the files changed, the deviations and the unverified browser items carried forward (Safari, VoiceOver, the three Firefox checks, a real trap in a non-Node engine, normal windows). (NFR10.13; OD3.)
- [ ] **Step 13. Final check and commit.** Run `bash scripts/check.sh` once more on the finished branch; commit the code and the AI-DLC records on the Bolt branch. Stop at the checkpoint for the owner's approval. (Infrastructure Design procedure steps 5 to 7.)

## Assumptions

The plan adds one contract element that nothing upstream names as a code change, the rule name `unexpected-argument` under `malformed-request`: it is asked for by the owner's answer to Functional Design Q1 (rule `unexpected-argument`, message showing `timetravel < request.json`), rules BR1.1 and BR1.2; it adds a vocabulary entry and no field, code or version. It is added by Step 5.

## Requirement and story traceability

| Step | Implements |
|------|------------|
| 2, 6 | FR6.2, FR6.3, AC6.1.2 (BR1.1, BR1.2) |
| 3 | AC6.1.2, AC6.1.3 (BR1.1, BR2.4) |
| 4 | AC6.1.4, AC6.2.1 (BR3.1, BR3.2, BR4.1, BR4.2) |
| 5, 7 | AC6.1.2 (BR1.2), AC5.1.3 policy sentence |
| 9, 10, 11 | NFR3.3, NFR3.4 (queued from the owner's NFR Requirements Q1) |
| 1, 8, 12, 13 | NFR8.1, NFR8.2, NFR10.13 |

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
