# Code Generation plan: B1 (U0), freeze the 0.4 baseline

## Summary

- Builds: the frozen 0.4 record for the five operations 0.4 added (`window`, `count`, `phase`, `unphase`, `coincidence`): `fixtures/compat/outcomes-0-4.tsv` and `generated-0-4.jsonl`, captured once from the unchanged `448c679` source tree, with the capture test, the integrity checks and the replay of the 0.1, 0.2, 0.3 and 0.4 records against the unchanged 0.4 build
- Touches: one new test file `crates/timetravel-engine/tests/compat_0_5.rs`, two new data files in `fixtures/compat/`, two names added to `TEST_DATA_REQUIRED` in `scripts/check.sh`, a short section in `fixtures/compat/README.md` if the README describes the records, and a checkpoint summary in `docs/checkpoints/`; no source file of the contract, engine, CLI or bridge crate changes, and no frozen file or fixture is edited
- Tests: the ignored capture, the record integrity and hash checks, and the 0.4 dispatcher replay of the 0.4 record (all lines equal the record on the unchanged build); the existing replays of the 0.1, 0.2 and 0.3 records are run again; no new behaviour exists, so there is no red-before-green behaviour step
- Not built: any 0.5 behaviour (B2/U1), the exceptions inventory of §7 of the delivery plan, re-answering the 0.3 list, any change of the 2,000,000-byte test-data cap

## Sources

- The approved delivery plan, §3 (B1 steps 0.1 to 0.7 and the fit rule at 0.5), §7 (the exceptions, for B2 only) and §8 (the data budget): `aidlc/spaces/default/intents/261208-tier2-time-structure/inception/delivery-planning/implementation-and-verification-plan.md`; the Bolt definition of done is in `bolt-plan.md` beside it.
- The owner's approval of Gate 6 and of this implementation intent (2026-12-08): the 2,000,000-byte cap stays; 400 generated requests first; the 200-case fallback (40 per operation, all five operations) if the 400-case record does not fit with the 105,000-byte reserve for B2; bring the measured totals to the owner before touching the cap if 200 does not fit; stop at the B1 checkpoint.
- The precedent: `crates/timetravel-engine/tests/compat_0_4.rs` (the 0.3 capture at 0.4, its guard at `require_unchanged_sources`, the record format, the replays). The 0.4 build's own fixtures: `fixtures/{window,count,phase,unphase,coincidence}/` and the 38 raw cases of 0.4.
- No requirements or units artifact exists (Requirements Analysis is skipped by the tailored plan). This is one stage-level piece of work with no Units.

## Testing Contract (resolved)

Custom posture, `bugfix` scope floor, Minimal strategy. B1 changes no behaviour, so the engine-and-contract rule "tests before behaviour" has no behaviour to precede; the order here is: the capture, integrity and replay tests are written first and fail while the record does not exist (that failing run is recorded), then the one capture creates the record, then the same tests pass. The existing suite stays green. The 80% coverage floor (engine, EngineApi, contract, decoder) is judged by Build and Test (skipped for this intent by design; it runs at B2) and no threshold changes. The exact commands are in `unit-test-instructions.md`.

## Hard rules for this build

- **Unchanged source.** The capture runs only when `git diff --quiet HEAD -- crates` is clean, no untracked file is in a `src` folder, and the four `src` tree hashes are the recorded ones: contract `fb0b750d2ca06b35d3100134935852b22f5cfea5`, engine `76779853e4f3e418f641bdf013d4a798b26dce0b`, CLI `6ef5222ee09d57f139503eb310378f8758b3e953`, bridge `575154530edd8956600a57ee3e50284e16b06803`. The new test file is outside those folders, so the guard tolerates it. Source commit: `448c679fcade267248aaba2f42d920321aed285f` (the docs-only commits `90030ec` and `2fa5f82` are not source). The capture records the commit and the four hashes in its header.
- **One capture, never overwritten.** The capture creates both files with `create_new`, refuses if either exists, calls only `answer_any_encoded` and `encode_answer_outcome`, and re-checks the sources after the run.
- **Frozen after capture.** Once the record is committed, the capture function, the generator, the seed, the case list constants and the header are not edited. The replay tests may be extended in B2 to carry the `0.5` exceptions; the data files are never edited.
- **Nothing is committed, hashed or registered until a record fits** with the reserve (Step 5).
- **Frozen files untouched.** `outcomes-0-1/2/3.tsv`, `generated-0-2/3.jsonl`, `groups.json`, `variants.json` and `frozen-fixtures.sha256` are not edited.
- **Not staged:** the audit shards, `docs/time-travel-capabilities.md`, `aidlc/spaces/default/intents/intents.json` and `aidlc/spaces/default/memory/project.md` stay out of every commit.
- **Machine hazards.** Every long run is under a time limit, with the Mac awake (`caffeinate -d -i -m -u -t <seconds>`) and plugged in. A here-document of 512 bytes or more is never used. Every result is attributed to the commit it ran on.

## What the 0.4 record holds

| Part | Count | Label form | Source |
|------|-------|-----------|--------|
| Operation fixtures | 73 (31 `window`, 13 `count`, 12 `phase`, 6 `unphase`, 11 `coincidence`) | `op/<folder>/<name>` | `fixtures/<folder>/*.json`, each file's `request` |
| Raw cases | 39 (the 38 raw cases 0.4 added and `raw/version-99-0` in its 0.4 form) | `raw/<name>` | `fixtures/raw/*.json` |
| Generated requests | 400 (80 per operation), 200 in the fallback (40 per operation), in the order window, count, phase, unphase, coincidence | `gen/<operation>/<n>` | SplitMix64 from a fixed seed, texts in `generated-0-4.jsonl` |
| **Total** | **512** (**312** in the fallback) | | |

The 0.3 list is **not** re-answered: the 0.4 build already matched every line of the 0.1, 0.2 and 0.3 records (`compat_0_4.rs`), so by transitivity a later build that matches those records and this one matches the 0.4 build on every request the project knows.

The record format is the existing one: header lines starting with `#` (what it is, the commit, the four tree hashes, the case count, the generated file, seed and digest, the columns), then one tab-separated line per case: `label`, `kind`, byte length, SHA-256, and for an error its full text. Result kinds: `window-result`, `count-result`, `phase-result`, `unphase-result` and `coincidence-result`, and `error`. The five new kinds are checked against the line prefix of the encoded answer; an answer that is neither is a capture failure.

## Steps

### Step 1: confirm the starting point and the runner (delivery plan 0.1)

1. Confirm `git branch --show-current` is `main` at `2fa5f82`, the four tree hashes above with `git rev-parse HEAD:<folder>`, and that `git diff --quiet HEAD -- crates` is clean.
2. Cut the short-lived branch `b1-u0-baseline-0-4` from `main`.
3. Verify the runner: `cargo test -p timetravel-engine --locked --test compat_0_4 --no-run` and the commands of `unit-test-instructions.md` build.

### Step 2: write the capture, integrity and replay tests (delivery plan 0.2)

Create `crates/timetravel-engine/tests/compat_0_5.rs` by the pattern of `compat_0_4.rs`, copying only the helpers it needs (a test target cannot import another's items), with:

- the constants: `COMMIT`, `SOURCE_TREES`, `BASELINE_PATH` (`fixtures/compat/outcomes-0-4.tsv`), `GENERATED_PATH` (`fixtures/compat/generated-0-4.jsonl`), `SEED` (a fixed, documented value), `GENERATED_PER_OPERATION` (80 first, 40 in the fallback), `OPERATION_FOLDERS` (the five folders and their file counts), `RAW_ADDED_FOR_0_4` (the 38 names, the same list `compat_0_4.rs` holds), `VERSION_99_0`;
- the generator: a SplitMix64 `Generator`, the six `TIMELINES` and the `UNITS` of the 0.3 generator (4/4 at 48 kHz and 44.1 kHz, 7/8 grouped 2+2+3 at two rates, 3/4 at 133.3, 6/8 at 96 kHz), and one generating function per operation, each emitting a `"version":"0.4"` request in the shape of the committed fixtures:
  - `window` and `count`: `window.firstFrame` and `endFrameExclusive` as decimal strings (a start below about 3,000,000 frames and a length of at most a few tens of thousands of frames for `window`, wider for `count`), zero to three `divisions` of 2 to 11, `assign` omitted, `time` or `nearest-frame` (never `frameRounding` on `count`, which is an error case the raw fixtures already cover);
  - `phase`: a `cycleLength` (a fraction and a unit among `frames`, `seconds`, `whole-notes`, `bars`, `spans`), one to five `points` (a `coordinate`, or `seconds` instants), an optional `anchor`;
  - `unphase`: a `cycleLength`, an optional `anchor`, one to four `items` of a signed `cycle` and a `phase` below one;
  - `coincidence`: one to four `cycleLengths`, an optional `count` and `anchor`, an optional `frameRounding`;
- `capture_outcomes_0_4` (ignored), `require_unchanged_sources`, `capture_line`, `expected_header`, `parse_baseline`;
- the integrity tests: the header equals the recorded constants and the generated file's digest; the generated file equals what the seed regenerates; the case list and labels are unique, in order and complete; every line has the right shape; the SHA-256 of both files equals constants (filled in at Step 5); every one of the 73 fixture lines and 39 raw lines present;
- a generator-quality check: for each operation, the share of generated requests that give a result (not an error) must be at least 90 percent, so the record does not hide behind errors; the figure is reported at the checkpoint;
- the replay: `answer_any_encoded` followed by `encode_answer_outcome` on every case gives the record's answer (the exact text for an error, the byte length and SHA-256 for a result), with **no exception** on the unchanged 0.4 build, `raw/version-99-0` included.

Run the new targets before the capture: the integrity and replay tests must fail because the record does not exist. That failing output is recorded in `code-summary.md`.

### Step 3: capture once (delivery plan 0.3)

Run `capture_outcomes_0_4` once, in release mode, under `caffeinate` and a time limit, on the unchanged tree. Confirm both files exist, that the sources are still unchanged (`git diff --quiet HEAD -- crates`, the four hashes) and that a second run would refuse.

### Step 4: measure, uncommitted (delivery plan 0.5)

Measure the byte size of `outcomes-0-4.tsv` and `generated-0-4.jsonl` and the case count. The fit rule: the cap stays 2,000,000; 1,625,629 bytes are used today; B2 keeps a reserve of 105,000; so the two files together must be **at most 269,371 bytes**.

- **Fits:** go to Step 5.
- **Does not fit with 400:** delete both uncommitted files, change `GENERATED_PER_OPERATION` from 80 to 40 in the still uncommitted test, run the capture again on the same unchanged tree, measure again. The 200-case record must still cover all five operations.
- **Does not fit with 200:** stop and bring the measured totals to the owner. The cap is not changed.

### Step 5: record the digests and register the files (delivery plan 0.4), only when a record fits

Put the SHA-256 of both files in the test's constants, add `fixtures/compat/outcomes-0-4.tsv` and `fixtures/compat/generated-0-4.jsonl` to `TEST_DATA_REQUIRED` in `scripts/check.sh`, and add the short 0.4 record section to `fixtures/compat/README.md` if (and only if) it describes the records and is not in `frozen-fixtures.sha256`. Confirm with `frozen-fixtures.sha256` first that no frozen file's hash changes.

### Step 6: replay against the unchanged 0.4 build (delivery plan 0.6)

Run the new target (all tests, the replay included) and the existing `compat_0_4`, `compat_0_3` and `compat_0_2` targets, so the 0.1, 0.2, 0.3 and new 0.4 records are each answered by the unchanged build as recorded. Run `bash scripts/check.sh` (about 7 to 8 minutes, under a limit and `caffeinate`) and attribute its result to the commit it ran on; step 3c must stay under 2,000,000 bytes with the measured total.

### Step 7: commit (delivery plan 0.7)

Commit the record and the test as the first commit, then the checkpoint summary `docs/checkpoints/b1-u0-baseline-0-4.md` in a second commit (short: the measured sizes, case counts, digests, replay results, the fit-rule outcome and the check result with its commit). The commits stay on the branch. **No squash merge and no push without the owner's separate approval.** The B1 checkpoint report goes to the owner and stops there.

## Step 8: code-summary and traceability (AI-DLC records)

Write `code-summary.md` and `traceability.json` under the code-generation record, listing each file created or modified and each step's evidence (the red run, the capture, the measured sizes, the digests, the replay and check results).

## Assumptions

- No `p/q` tempo exists in the 0.4 build, so none appears in the record; B2 adds 0.5 behaviour and its own fixtures.
- The 0.4 record's raw list is exactly the 38 names of `compat_0_4.rs` (`RAW_ADDED_FOR_0_4`) plus `version-99-0`; the test asserts the folder holds them.
- The generated shapes are valid 0.4 requests in the main; errors from them are recorded as answered, and the 90-percent result-share check guards the coverage.
- A decimal CLI spot check made during design is not part of this record.

## Risks and how they are held

| Risk | Hold |
|------|------|
| The record is captured from an edited tree | the guard refuses; the header records the commit and four hashes; the test file is outside the four `src` folders |
| The record does not fit the data budget | measured before commit; 200-case fallback; owner decides before the cap moves |
| A hang during the capture | release mode, `caffeinate` with a limit, one request answered and dropped at a time |
| The replay of the 0.4 record fails on an unchanged build | the capture and the replay run the same function; a failure means non-determinism, which stops the work |
| B2 must edit the replay for the exceptions | allowed; the capture, generator, constants and data stay frozen |

## Testing Contract

```json
{
  "version": 1,
  "methodology": "custom",
  "source": "team",
  "ordering": "For the engine and the contract, exact-value, range-boundary and cross-surface tests are written before the corresponding behaviour, and for the browser viewer, tests and checks follow each interaction as it is built, including keyboard navigation and tick inspection.",
  "scope": "bugfix",
  "test_strategy": "minimal",
  "project_type": "brownfield",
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
    "strategy": "minimal",
    "strategy_volume": [
      "One verifiable test per requirement at the narrowest effective level.",
      "At least one happy-path unit test per component.",
      "Unit tests are the default; a bugfix/security scope floor may require an integration or E2E regression when that is the narrowest level that reproduces the defect."
    ],
    "scope_floor": [
      "Include a targeted regression for the bug or vulnerability.",
      "Keep the existing test suite green."
    ],
    "combination_rule": "Apply every selected-strategy obligation and every scope-floor obligation; neither replaces the other, and a targeted scope regression may add the narrowest necessary test type beyond the strategy default."
  },
  "plan_profile": {
    "methodology": "custom",
    "runner_step": "Verify the existing test runner/configuration and record the exact unit-scoped command.",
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
      "Verify the existing test runner/configuration and record the exact unit-scoped command.",
      "Custom ordering - For the engine and the contract, exact-value, range-boundary and cross-surface tests are written before the corresponding behaviour, and for the browser viewer, tests and checks follow each interaction as it is built, including keyboard navigation and tick inspection.",
      "Implementation and tests - preserve that exact ordering; do not convert it to layer-local TDD.",
      "Environment/build configuration.",
      "Documentation and traceability."
    ]
  },
  "input_sha256": "sha256:9f709a573d82d2917bc40b8709fde2c4c254a46aaacc0cf2893cd231d7b46def",
  "contract_sha256": "sha256:f919b068e92e2095ce8ec4f5818fc718b7b029f621bfa96c48cb19aef74a0aef"
}
```
