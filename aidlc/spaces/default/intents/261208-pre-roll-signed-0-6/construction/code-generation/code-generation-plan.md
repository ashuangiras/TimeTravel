# Code Generation plan: B3, contract 0.6, pre-roll and signed positions (with the frozen 0.5 baseline)

## Summary

- Builds: contract `0.6` as specified in `contract-proposal.md` beside this plan (option B: signed time and bars −999 to 1,010,000, bar 1 at frame 0, `pre-roll-bars` = 1,000, the tie rule `floor(x + 1/2)` pinned for negatives, one version gate `ContractVersion::position_domain()`); the 0.5 baseline frozen in the **first commit** of the branch; the independent model and the 0.6 fixtures in a version-specific directory; the compatibility exceptions checked exactly; replays of every frozen record; cross-surface agreement on the library, the real CLI and the compiled Wasm bridge; documents and two schemas
- Touches (expected; the Step 2 inventory is the gate): contract `version.rs`, `limits.rs`, `messages.rs`, `request.rs`, `result.rs`, `decode.rs`, `encode.rs`; engine `exact.rs`, `exact_wide.rs`, `timing.rs`, `cycle.rs`, `window.rs`, `count.rs`, `coincidence.rs`, `generator.rs`, `range.rs`, `input.rs`, `api.rs`; the bridge test list and doc comments; the tests and docs that list five versions or use `"0.6"` as unsupported; `compat_0_2` to `compat_0_5.rs` (exception assertions only); new test files and models; `fixtures/contract-0.6/`; two new compat files; `scripts/check.sh` (two required files, matrix count, the cap constant); `docs/`
- Tests: red tests first (failing run recorded), then about 100 new Rust tests, about 120 new fixture files, new ignored matrix tests, and agreement on the library, the CLI and the compiled Wasm bridge; every existing test stays green
- Not built: a pickup or origin field, a first bar number other than 1, more than 1,000 pre-roll bars, tempo and meter maps, the public exact-arithmetic crate, viewer adoption, any change to the tempo grammar or the recorded-lookup key

## Sources

- The proposal in this folder (`contract-proposal.md`), which this plan implements; the approved Tier 2 design under `aidlc/spaces/default/intents/261208-tier2-time-structure/` (roadmap section 3 for P1/P2/P3, the contract summary for the bound rules and the exception method, the delivery plan for the evidence rules); the B1 and B2 records (`261208-baseline-0-4-freeze`, `261208-rational-tempo-0-5`) for the capture pattern, the exception method and the review notes carried forward (R-02: commit a corner check; the `tempo_forms()` fall-back arm).
- The code at `main` = `origin/main` = `a040fae7abfaba500bd3802218f559bb4f94ad30`, read for this plan: `exact.rs` (the unsigned `FramePosition`, `SplitTime`, the signed `Num`, `BarLayout::locate`, `time_of`, `nearest` at line 298), `timing.rs` and `cycle.rs` (the `BeforeOrigin` sites), `limits.rs`, `version.rs`, the request and result types and the typed API.
- The owner's standing rules (2026-12-08): frozen records and hashes preserved; exact compatibility checks across Rust, CLI and compiled Wasm; targeted checks during development and the full required checks once on the final candidate; the 2,000,000-byte cap is only changed by an explicit owner decision (this approval decides it, see below); squash merge, the clean-delivery run on the exact squash SHA and the push are separate approvals.
- No requirements or units artifact exists in this intent (the earlier stages are skipped; the approved design record stands in). One stage-level piece of work, no Units.

## Approval gates (all of them, in one list)

1. **Plan Approval (this one).** It is the contract and plan approval you asked for: the proposal and this plan, before any edit.
2. **Code Generation completion approval.** Engine-required; it follows the build. The full checks have run once on the final candidate by then, so it is asked on that evidence.
3. **Build and Test approval.** The verification approval before merge. It reuses the evidence and the tested SHA; nothing is rerun unless the candidate changed beyond documents.
4. Then, each separately: the **squash merge** (then the diff check and the full clean-delivery run on the exact squash SHA) and the **push**.

An advisory architect review runs once on the final candidate (no extra approval). Skipped stages: Reverse Engineering, Requirements Analysis, Deployment Pipeline and Deployment Execution (the approved design record stands in for them).

## Testing Contract (resolved)

Custom posture, `bugfix` scope floor, Minimal strategy, with the project's ordering: for the engine and the contract, exact-value, range-boundary and cross-surface tests are written before the behaviour they check. Step 3 is red before Step 4 is green and the failing output is recorded. Fixtures are derived by the independent Python model before the engine runs against them, never by the engine. Wiring, documents and measurements follow their implementation. The exact commands are in `unit-test-instructions.md`. The 80% line-coverage floor (engine, EngineApi, contract, decoder) is judged by `bash scripts/check.sh` step 5 and no threshold changes.

## Hard rules for this build

- **Branch.** `b3-u2-pre-roll-0-6`, cut from `main` at `a040fae` after confirming `git rev-parse main origin/main` agree. Local commits only; **no squash merge, no push**.
- **Commit 1 is the baseline freeze and changes no `src` file.** Its capture refuses to run unless the four `src` trees equal the pinned hashes (contract `266817839a773ce7b93f40bcccac597da67f6709`, engine `8e2032d3e3365e059e3af6aa5f835a4f5e776f0d`, CLI `c2aea115e452532494ebae9a661520e04566ef24`, bridge `688b065a9cd364003f3900d1b5b81e990d1694c1`) and the working tree is clean for `crates`; it is run once; the capture, generators, seed, constants, header and digests are never edited afterwards.
- **Frozen, untouched.** Every `fixtures/compat/*` file and every hash in `compat_*.rs`; after every step `git diff --stat a040fae -- fixtures/compat` shows only the two new files of Step 1 (and the README text of Step 8). The only edits to `compat_0_2` to `compat_0_5.rs` are the inventoried exception assertions, each compared exactly.
- **Exceptions are exact, never skipped.** The expected updated response is a literal text; the recorded line is also derived by replacing exactly two substrings, each asserted to occur once, and the live answer must equal both.
- **New 0.6 fixtures live only in `fixtures/contract-0.6/`** (`grid/`, `ops/`, `raw/`); no existing folder gains a file, so every existing count stays valid. The one edit to an existing 0.5 fixture is the inventoried **E2** retargeting of `tempo-ratio-at-0-6` to `0.7`, with its manifest line; the **original request bytes are preserved** by the baseline's request digest and a literal in the replay test (Step 1 and Step 5).
- **The gate is one function.** `ContractVersion::position_domain()` is read by the decoder and by the `validate_*` functions for decoded and typed requests; no other place compares a version string. `tempo_forms()` is extended so `0.6` accepts a ratio tempo.
- **Data cap.** Today 1,994,803 bytes (5,197 spare). **Decision: a 2,400,000-byte total test-data cap for this delivery** (proposal section 6; the constant in `scripts/check.sh` changes in the commit that needs it, never silently). Rules: the baseline is measured before it is committed and 193,000 bytes are reserved for the new data; **baseline M** (200 ratio requests, 50 probes; about 159,000 bytes with the request digests) is used if it fits under the reserve, else **S** (100 and 50; about 111,000), else stop and bring the measured totals; the new data is measured after generation (Step 6); 150,000 bytes of new data is a reporting threshold, not a stop; **stop if `check.sh` step 3c would pass 2,400,000**. The estimated total is about 2,347,000 bytes (about 53,000 under).
- **Not staged, ever:** the audit shards, `docs/time-travel-capabilities.md`, `aidlc/spaces/default/intents/intents.json`, `aidlc/spaces/default/memory/project.md`.
- **Machine hazards.** Every long command runs under the wall-clock wrapper (`aidlc/spaces/default/intents/261208-baseline-0-4-freeze/construction/code-generation/run-with-timeout.py SECONDS COMMAND`) and `caffeinate -d -i -m -u`. Files are written with the file tools. Every result is attributed to the commit it ran on.

## Steps

### Step 1: freeze the 0.5 baseline (commit 1, no `src` change)

1. Verify `main` = `origin/main` = `a040fae`, cut the branch, verify the runner (`cargo test -p timetravel-engine --locked --no-run`).
2. Write `crates/timetravel-engine/tests/compat_0_6.rs` on the pattern of `compat_0_5.rs`: the pinned `SOURCE_TREES`, the ignored capture, the integrity and hash tests, the replay of the record **as written** (naming 0.5) on the unchanged build. Red first: with the record absent the integrity and replay tests fail (recorded).
3. The record: (a) the 93 `contract-0.5` fixtures by label, each line carrying the **SHA-256 of the request bytes** as well as the answer's length, SHA-256 and (for an error) text; (b) seeded ratio-tempo requests, 20 per operation across the ten operations (200), stored in the record's own jsonl; (c) about 50 seeded 0.5 requests that name a zero or negative `bar`, a signed `frame` or `seconds`, **or a nonnegative input whose derived target lies before bar 1** (an `offset` or `unphase`), covering every field of proposal 3.1, whose answers are today's refusals. A result is kept as its length and SHA-256, an error as its text.
4. The replay as written reads each (a) request from the live fixture file and asserts its SHA-256 equals the recorded request digest; the one expected mismatch is `contract-0.5/raw/tempo-ratio-at-0-6` after Step 5 retargets it, for which the test carries the original request as a literal (its SHA-256 equals the recorded digest) and replays that literal, so the record never depends on the edited file. A test asserts that this label is the only one whose live digest differs.
5. Capture once from the unchanged tree (release mode, wall-clock limit). Measure the two files; apply the cap rules above; verify digests and replay; commit the record, the test and the `check.sh` registration of the two files. Report the measured sizes, case counts, digests and the replay result at the checkpoint.

### Step 2: the mechanical inventory

A search that lists every site that holds the five-version list, uses `"0.6"` as an unsupported or `"0.5"` as the latest, constructs a typed request (`u64` bars, `u128` frames) or matches `BeforeOrigin` or `Negative`, **and the replay exception lists E1, E2 and E3 of proposal section 4**: E3 is found mechanically by scanning every recorded answer (the four frozen records and the new baseline) for the position-domain refusals (`before-origin`; `positive-whole-number` on a bar or `startBar`; `decimal-text` on a signed-capable field). Today that finds `raw/offset-before-origin` (0.3 record) and `raw/unphase-before-origin` (0.4 record), both with nonnegative inputs, plus the zero-bar and signed-text raw cases and whatever the baseline's probes and generated requests add. The result is `step2-inventory.md` in this folder, the checklist Step 5 closes. The design's counts are a guide; the checklist is the gate.

### Step 3: red tests, written first, one commit

- Contract: `position_domain`, `pre-roll-bars`, the signed decoding of every field of proposal 3.1 at 0.6 and the unchanged refusals at 0.1 to 0.5 (`crates/timetravel-contract/tests/preroll.rs`).
- Engine (`crates/timetravel-engine/tests/preroll.rs`): the worked example of the proposal (coordinate of −24,000, the 8 ticks of [−48,000, 48,000), the offset of −1 beat, −24,000 at 44.1 kHz); the negative fractional frame (−3,428 4/7 is frame −3,429, remainder 3/7); the tie cases (−1/2 → 0 as a direct test, −3/2 → −1, +1/2 → 1, and `nearest(t + k) = nearest(t) + k`) and the **40 BPM / 1 Hz / division 1 window fixture** (the tick at −1.5 frames, frame −2 remainder 1/2: in [−2, −1) for `time`, in [−1, 0) for `nearest-frame`, and in no neighbouring window); a window crossing zero tiles; each operation negative in and out; the floor (`pre-roll-bars`) at every path; `before-origin` still raised at 0.3 to 0.5 and never at 0.6; the typed path equals the decoded path for every case; the corner test at the pre-roll floor (a committed check of the largest magnitude, closing review note R-02).
- Run on the tree as it is: the recorded failing output is the evidence.

### Step 4: the behaviour (the red tests turn green), by layer

1. Contract: `ContractVersion::position_domain()` and the `tempo_forms()` extension; `limits.rs` (`PRE_ROLL_BARS`); `messages.rs` (the `pre-roll-bars` error); signed request types (a signed bar, signed frame and seconds text through the existing `SignedExactText` and signed-fraction types) with the decoder reading the identified version; signed `bar` in the result types and the encoder.
2. Engine foundation (`exact.rs`, `exact_wide.rs`): the signed frame domain (`FramePosition` and `SplitTime` accept negatives as floor plus remainder in [0, 1)), `BarLayout::locate` and `time_of` over signed bars, the tie rule unchanged and now exercised.
3. Operations: `generator` and `range` (a start bar below 1), `timing` (`resolve`, `reexpress`, `locate`, `offset`), `window`, `count`, `cycle` (`phase`, `unphase`), `coincidence`; `ItemFault::BeforeOrigin` stays reachable only for versions 0.3 to 0.5, and `limit-exceeded` `pre-roll-bars` is added at each path.
4. Typed API (`api.rs`): signed typed fields and the one gate; a typed request below 0.6 with a negative value returns the decoded path's error.
5. `bridge` and `cli`: tests and doc comments only. After each sub-step run the targeted tests; clippy and format stay clean.

### Step 5: the compatibility exceptions (driven by the Step 2 inventory)

Every five-version list and `"0.6"` probe is updated (to `0.7` for an unsupported probe) and the three exception kinds are closed **separately**:

- **E1, list changes.** The recorded unsupported-version lines are compared exactly (two substring replacements, each once, equal a literal text, and the live answer equals both), the 0.5 baseline's `raw/version-99-0` line included; the two live raw fixtures are regenerated.
- **E2, the `tempo-ratio-at-0-6` probe.** The live fixture is retargeted to `0.7` (asserted to differ from the original only in that version string; its expected answer is the six-version unsupported error; its manifest line changes). Separately, the replay asserts that the **original bytes** (the literal, digest equal to the baseline's recorded request digest, which the unchanged 0.5 build answered with the unsupported error) now give the committed model-derived result `fixtures/contract-0.6/grid/tempo-ratio-original-probe-at-0-6.json`, compared exactly. The two assertions never share an expected value.
- **E3, position-domain refusals under the version rewrite.** Each line the Step 2 scan lists (`raw/offset-before-origin`, `raw/unphase-before-origin`, the zero-bar and signed-text raw cases, and the baseline's equivalents, **including nonnegative inputs whose derived target was `before-origin`**) is replayed as written at its own version (the same refusal) and excluded from the rewrite replay, with an explicit expected 0.6 outcome from the model committed under `fixtures/contract-0.6/`. The replay asserts the excluded set equals the listed set.

The count of each is reported against the inventory.

### Step 6: the independent model and the 0.6 fixtures

`fixtures/derivation/model_0_6.py` and `generate_fixtures_0_6.py` derive about 120 files into `fixtures/contract-0.6/` (`grid/`, `ops/`, `raw/`) and `MANIFEST-0.6.sha256`, before the engine runs against them: the proposal's worked example, every field of 3.1 in and out, a window across zero for both assignments (including the 40 BPM / 1 Hz / division 1 tie fixture: windows [−2, −1) and [−1, 0) for `time` and for `nearest-frame`, and the direct −0.5 → 0 `reexpress` case), the floor and the first refused value for each path, the signed bound pairs, a negative written magnitude at the bound, a ratio tempo at 0.6, the E2 original-probe result, the E3 expected outcomes, and the 0.5-named probes of the baseline answering 0.6 with their new results. The fixture bytes are measured after generation.

### Step 7: tests over the fixtures, replays, agreement

The 0.6 fixtures on the library (decoded and typed); `replay_0_6.rs`: every frozen record (0.1 to 0.4 and the 0.5 baseline) replayed **as written** (E1 only) and **rewritten to 0.6** (every line equal to its record with the version changed, except the E2 and E3 lists, which have explicit expected outcomes and are asserted equal to the Step 2 lists); a typed-versus-decoded gate test for all ten operations at 0.5 and 0.6; the 821-request matrix at 0.6 (operation omitted and `grid`); a seeded signed set against the CLI model; `agreement.rs` over `fixtures/contract-0.6` on the library, the real CLI, the bridge text entry and **the compiled bridge in Node**; `MATRIX_TEST_COUNT` raised to the `--list` count.

### Step 8: documents and schemas

`docs/wire-reference.md` (the 0.6 model, the signed fields table, the tie rule, the windows, `pre-roll-bars`, the version negotiation), `docs/api.md` (the typed breaking change), `README.md`, `fixtures/compat/README.md` and `fixtures/derivation/README.md`, new `docs/schema/request-0.6.schema.json` and `outcome-0.6.schema.json`, and `docs/checkpoints/b3-u2-pre-roll-0-6.md` (short: what changed, the exception inventory result, the baseline and fixture sizes and the data-cap total, the red-then-green record, the results, the measurements apart, the unverified list).

### Step 9: the final candidate, verified once

Commit; then, once, under the wrapper and `caffeinate`: `bash scripts/check.sh` and `bash scripts/check-recorded.sh`, attributed to the commit; the advisory review. Measurements, reported and never gates: native p95 for the same decimal request on `main` and on the candidate (the 0.4 and 0.5 method), a signed-versus-unsigned micro-measurement, Node and compiled-Wasm timing. If the candidate changes by more than documents after these runs, the affected checks are rerun and the new evidence replaces the old.

### Step 10: commits and records

Local commits in this order: (1) baseline freeze, (2) red tests, (3) behaviour, (4) exceptions, (5) models and fixtures, (6) replays, agreement and matrix, (7) documents and schemas, (8) the checkpoint. `code-summary.md` and `traceability.json` are written in this folder. **No squash merge and no push.**

## Open points the plan states rather than decides

- **Which operations get a signed field in the first release.** All ten (proposal 3.1); none is deferred.
- **The exact count of exceptions and probes.** Fixed by the Step 2 inventory, reported at the checkpoint.
- **Browser evidence.** The viewer is unchanged (decimal 0.1 requests); no browser claim beyond the existing recorded-mode check.

## Assumptions

- Python 3 with the standard library is available for the derivation scripts, which are not run by any check.
- `Num` is already signed, so the signed domain is a change of the frame types, `BarLayout` and the readers, not of the arithmetic.
- The decoder can receive the identified version without a change to the error order.
- `check.sh` keeps its run time near the last two runs (about 14 to 19 minutes against the 5-minute aim, missed and not examined); B3's own cost is stated apart.

## Risks and how they are held

| Risk | Hold |
|---|---|
| A signed type changes an existing answer | the `0.1` to `0.5` replays as written; the five frozen records rewritten to 0.6; the 0.5 baseline replayed as written; the decimal and ratio paths are not edited |
| A frozen file or hash changes | the hash tests; `git diff --stat a040fae -- fixtures/compat` after every step |
| The typed and decoded paths diverge | one gate; a test of all ten operations at 0.5 and 0.6 on both paths |
| An exception is skipped instead of compared | the literal text, the two-replacement check, the Step 2 checklist |
| The cap is exceeded | measured in Steps 1 and 6; the stop rule above |
| A signed rounding bug at the tie | the pinned rule, the 40 BPM / 1 Hz / division 1 fixture on both assignments, the direct −0.5 → 0 test, the translation property `nearest(t + k) = nearest(t) + k` as a test |
| The rewrite replay hides a changed answer | the E1, E2 and E3 lists come from a mechanical scan of every recorded answer and are asserted equal to the lists in the test; each exception has an explicit expected outcome from the model |
| The retargeted 0.5 probe loses its original request | the baseline's request digest, the literal in the test, and the single-label digest-mismatch assertion |
| A missed site (a five-version list, a `u64` bar) | the Step 2 search, repeated after Step 5 |
| The long run hangs or the Mac sleeps | the wrapper and `caffeinate`; results attributed to commits |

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
