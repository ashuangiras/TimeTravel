# Code Generation plan: TimeTravel contract 0.4 (window, count, phase, unphase, coincidence)

## Summary

- Builds: contract 0.4 (`window`, `count`, `phase`, `unphase`, `coincidence`, the terminal-window rule, the version gate) with its 0.1, 0.2 and 0.3 compatibility checks, three-surface agreement, API docs and two measurement reports
- Touches: the contract, engine, CLI and bridge crates, `fixtures/` (111 new files, two changed, the independent derivation scripts under `fixtures/derivation/`), the contract summary, `docs/`, `scripts/check.sh` (two one-line edits), one native measurement program and one Node/Wasm measurement script; the viewer is untouched
- Tests: about 170 new Rust tests plus 111 new fixture files and a new frozen 0.3 record, run on native Rust, the real CLI and the compiled Wasm bridge; every existing test stays green
- Not built: MIDI ticks, per-cycle anchors, pulse trains, cursors, a caller-defined minimum step, per-division counts, tempo and meter maps, the viewer, audio playback, GPU work, GitHub Actions

## Sources

- The approved 0.4 contract, revision 3: [docs/proposals/contract-0.4.md](../../../../../../../docs/proposals/contract-0.4.md). The owner approved revision 3 and its section 10 (the implementation and verification plan) on 2026-12-08, accepted R-1 and R-2, and approved the tailored scope `contract-0-4-ops`. It is the requirements input and this plan follows its section 10 step for step.
- The shipped 0.3 contract and code at `main` (`dc25b11`), the 20 shared inverse fixtures in `fixtures/inverse/`, the wire reference and the integration guide, and the Code Generation plans of the closed intents `261204-contract-0-2-operations` and `261207-contract-0-3-locate-offs`, whose structure this plan reuses.
- No requirements or unit-of-work artifact exists: Requirements Analysis and Units Generation are skipped by the approved plan, and the owner accepted the two advisories. This is one stage-level piece of work with no Units.
- The independent derivation model (Python, exact fractions), written for the contract draft, lives in the session folder; Step 2 copies it, cleaned, into `fixtures/derivation/`.

## Testing Contract (resolved)

Custom posture, `bugfix` scope floor, Standard strategy. For the engine and the contract, the exact-value, range-boundary and cross-surface tests are written before the behaviour they check (Steps 3 and 5 are red before Steps 4 and 6). Wiring, scripts and documents follow their implementation. The existing runner and commands are verified in Step 1; the exact commands are in `unit-test-instructions.md`. The 80% line-coverage floor (engine, EngineApi, contract, decoder) is checked by Build and Test on the full suite and is never lowered.

## Decisions this plan relies on (all approved; contract section 7)

| ID | Decision | Where it lands |
|----|----------|----------------|
| D-1 | Window membership by exact time in a half-open interval restricted to [0, L); `time` and `nearest-frame` assignment; `nearestFrame` automatic under `nearest-frame`; the terminal endpoints ⌈L⌉ and ⌈L + 1/2⌉ with `bar-number` beyond; 200,000-position cap on materialized windows; WI3, WI5, WI5c | Steps 3 to 6 |
| D-2 | `count` is the number of distinct exact ticks, shared membership merged, distinct ticks in one sample counted separately, available above the cap, equal to the window's position count | Steps 5 to 7 |
| D-3 | `phase` and `unphase` exact inverses; phase in [0, 1); negative cycle indices within the timeline; span progress apart from elapsed time; cycles from the exact anchor | Steps 5 to 7 |
| D-4 | `coincidence` with a shared anchor; `count` 0 returns the period alone; anchor first for a positive count; `unit-mix` as a 0.4 scope choice | Steps 3 to 7 |
| D-5 | Version gating; 0.1 to 0.3 answers byte-identical; `version-99-0` and `unsupported-version-0-9` the only changed fixtures; frozen 0.3 record captured from `dc25b11` first | Steps 1, 3, 4, 9 |
| D-6 | Shared anchor only | out of scope beyond D-4 |
| D-7 | New names, rule `unit-mix`, limits `cycles-per-request` 16 and `coincidence-count` 1,000 | Steps 3, 4 |
| D-8 | `unavailableSpans` of `window` and `count` list only the touched spans (R-1) | Steps 5, 6 |
| D-9 | Instants may be a coordinate, a frame or seconds; the name `unphase` (R-2) | Steps 3 to 6 |
| D-10 | Whole-frame windows and exact sections (covering window filtered on exact time, no new request field); the metadata conditions as the supported cases; `loopFrames` as a sample-aligned timing length | Steps 5 to 8, 11 |
| M-1 | Native scheduling-preparation measurement: T1 and T2 apart; first-window misses at B1 = 1, 2 and 5 ms (informational thresholds, confirmed by the owner); the 64-value high-divisor `count` workload; hang guards applied | Step 12 |
| M-2 | Node/Wasm bulk measurements, apart from the native results | Step 12 |

## Verification map

The one place that says what is checked, against what, and which local check runs it. The steps carry the detail.

| Check | Compared against | Surfaces | Test and local check that runs it |
|-------|------------------|----------|-----------------------------------|
| Frozen 0.1 record (`outcomes-0-1.tsv`, 869 cases, SHA-256 `603067c6…231f7d`) and 0.2 record (`outcomes-0-2.tsv`, `generated-0-2.jsonl`, SHA-256 `444803b0…403236`, `0dd68cc5…da62`), never rewritten | their own hashes | library | `compat_0_2.rs`, `compat_0_3.rs`, steps 4 and 4b |
| Frozen 0.3 record (`outcomes-0-3.tsv`, `generated-0-3.jsonl`) captured from the unchanged `dc25b11` before any source edit | its own header (tree hashes) | library | `compat_0_4.rs`, steps 4 and 4b |
| New dispatcher against all three records: results by length and SHA-256, errors by exact text | the records, with `version-99-0` and `unsupported-version-0-9` apart | library, real CLI process, compiled Wasm | `compat_0_4.rs`, `agreement.rs`, steps 4, 4b (engine), 5 |
| 0.4 replay of the 0.1, 0.2 and 0.3 corpora (grid, viewer, 821 matrix, operation requests), `operation` omitted and named | the record's answer with only `version` changed; the excluded set (requests naming an operation 0.4 newly recognizes) asserted exactly and verified unchanged under its own version | library, CLI, Wasm | `compat_0_4.rs`, `agreement.rs`, `matrix.rs` (step 4c) |
| Version gating (0.1, 0.2, 0.3 naming a later operation; unsupported versions) | the exact-error table, contract 5.1 | library, CLI, Wasm | `operations.rs`, `timing.rs` (contract), `agreement.rs` |
| 111 new fixtures | the committed expectation derived independently (Step 2), never by the engine | library (decoded and typed), CLI, Wasm | engine `window.rs`, `cycle.rs`, `fixtures.rs`; `agreement.rs` |
| Window: membership, both assignments, tiling, terminal rule (WT1 to WT3, endpoints, rejection beyond), clipped enumeration, touched spans | brute-force models (Python and Rust `BigRational`) | library, CLI, Wasm | `window.rs`, `reference_model.rs`, `agreement.rs` |
| `count` equals the window's position count; above the cap the window is refused with `positions` and `count` answers; distinct ticks in one sample counted twice; CT3 | the same models | library, CLI, Wasm | `count.rs`, `reference_model.rs`, `agreement.rs`, `matrix.rs` |
| Exact sections by covering window and filter; sample-bin scheduling by `nearest-frame` (BL1 to BL4) | brute-force exact selection | library, CLI, Wasm | `window.rs`, `agreement.rs` |
| Phase and unphase inverse both ways; negative indices; no drift (UP1 to cycle 1,009,999); `unphase` = `offset` of the anchor | models; the shipped `offset` | library, CLI, Wasm | `cycle.rs`, `reference_model.rs`, `agreement.rs` |
| Metadata conditions (`cycleFrames`, `loopCycles`, `loopFrames`, `periodFrames`, `periodSeconds` only in the supported cases, PH4b) | the contract's conditions | library, CLI, Wasm | `cycle.rs`, `coincidence.rs`, `agreement.rs` |
| Coincidence period, `count` 0, anchor first, `unit-mix`, bounds | brute-force period search; `phase` at every point | library, CLI, Wasm | `coincidence.rs`, `reference_model.rs`, `agreement.rs` |
| Seeded 0.4 matrix; the 200,000-position window (WI5b); the 8- and 32-bar windows (WS1) | the independent model at run time | library, CLI, Wasm | `matrix.rs`, step 4c |
| Native scheduling-preparation measurements (T1, T2, B1 misses, the high-divisor `count` workload) | a measurement, not a test | native Rust only | `schedule_measure` by hand in Step 12 |
| Compiled Wasm bulk measurements and response sizes | a measurement, apart from the native report | compiled Wasm in Node only | `measure/batch-wasm-0-4.mjs` by hand in Step 12 |

Existing coverage kept: invalid UTF-8 on the Rust and CLI byte-input paths stays tested there; the Wasm text interface cannot receive raw bytes.

## Steps

### Step 1: Branch, runner readiness and the frozen 0.3 baseline (no source edits)

- [x] Create the short-lived branch `contract-0-4-window-phase` from `main` at `dc25b11`. The untracked `docs/proposals/contract-0.4.md` and the AI-DLC audit shards travel with the working tree; the proposal is committed with the work as its input, the audit shards and `docs/time-travel-capabilities.md` never.
- [x] Verify the runner (`wasm-bindgen 0.2.130`, Node v26.3.0, the pinned Rust target, `cargo test --workspace --locked --no-run`) and run the existing workspace tests on the unchanged tree: the "existing suite stays green" baseline. Record the exact scoped commands in `unit-test-instructions.md`.
- [x] Add an ignored capture test, `capture_outcomes_0_3`, in `crates/timetravel-engine/tests/compat_0_4.rs`, with the same mechanism as `capture_outcomes_0_2`: it calls only today's `answer_any_encoded` and `encode_answer`, refuses to run unless the git tree hashes of the `src` folders equal those it holds (so never after a source edit), and refuses to overwrite. It writes `fixtures/compat/outcomes-0-3.tsv` and the stored `generated-0-3.jsonl` (the 41 0.3 fixtures, the 20 inverse pairs as `locate` requests, a seeded `locate` and `offset` set, and the earlier corpora). Run once on the unchanged tree and commit alone, as the first commit of the branch; record its SHA-256 values.
- [x] The five frozen files (`outcomes-0-1.tsv`, `outcomes-0-2.tsv`, `generated-0-2.jsonl`, `outcomes-0-3.tsv`, `generated-0-3.jsonl`) never change; a test checks their hashes.

### Step 2: The independent derivation, the fixtures and the contract text (the red inputs)

- [x] **Commit the Python derivation scripts under `fixtures/derivation/`** (the exact-fraction model with a brute-force path for each operation, the fixture generator, a README that says how to rerun them). They are not run by `scripts/check.sh` and add no tool to the build. Write a manifest of the SHA-256 of each script and of every fixture file. **The record states when they were actually committed:** the commit SHA and its time are copied from `git log` into `code-summary.md` and `traceability.json`, not from this plan.
- [x] Derive the 111 new fixture files and the two changed ones (`version-99-0`, `unsupported-version-0-9`) with that model, **before any engine code exists**, into `fixtures/window`, `fixtures/count`, `fixtures/phase`, `fixtures/unphase`, `fixtures/coincidence` and `fixtures/raw`. No expectation comes from the engine or from the Rust reference model.
- [x] Amend `aidlc/spaces/default/intents/261130-time-grid-engine/inception/contract-design/contract-summary.md` from sections 2.1 to 2.8 of the contract (versions, the operation set per version, the five schemas, the endpoints, the check order, the rule `unit-mix`, the limits, the field paths, the sizes). The tests that read the summary go red by design.
- [x] Commit the derivation, the fixtures and the contract text; every test that reads the fixtures now fails (red).

### Step 3: Contract-layer tests, red first

- [x] In `crates/timetravel-contract/tests/`: `operations.rs`, `timing.rs`, `decoder.rs`, `error_matrix.rs`, `vocabulary.rs` and a new `window.rs`: the supported list `0.1` to `0.4`; the per-version operation sets and messages; each new request shape, field order and check order; `InstantInput` (three forms, `item-form`), `CycleLengthInput` (unsigned, `greater-than-zero`, `decimal-text`), `WindowSpec`, `Assign`; the endpoint is not decided here (engine); the rule `unit-mix`; `cycles-per-request`, `coincidence-count`; field paths; every raw-input case decodes to its error. They fail.

### Step 4: Contract-layer implementation (`crates/timetravel-contract`)

- [x] Version 0.4; the operation sets; `WindowRequest`, `CountRequest`, `PhaseRequest`, `UnphaseRequest`, `CoincidenceRequest`, the shared input types; the results `WindowResult`, `CountResult`, `PhaseResult`, `UnphaseResult`, `CoincidenceResult` and their encoding (compact, key order as the fixtures); `Answer` gains five variants; messages; limits; fixture parsers. Step 3 goes green.

### Step 5: Engine-layer tests, red first

- [x] In `crates/timetravel-engine/tests/`: `window.rs`, `count.rs`, `cycle.rs`, `coincidence.rs`, `exact.rs` (gcd and lcm of fractions, floor and ceiling, the coprime count, the wide path), extended `fixtures.rs`: every new fixture; WI1 to WI5 and WI5c; WT1 to WT3 and the endpoints; BL1 to BL4; two ticks in one sample; touched spans; the cap and `count` above it; PH1 to PH7 and PH4b; UP1 to UP4; CO1 to CO6 and the beyond-the-timeline files; every raw case. They fail.

### Step 6: Engine-layer implementation (`crates/timetravel-engine`)

- [x] `exact` additions (with the wide fallback only in `exact_wide.rs`); new modules `window.rs` (clipped enumeration, both assignments, the cut to [0, L), the endpoints, touched spans, the count-before-build cap check), `count.rs` (reduced denominators and the Möbius count; whole bars once), `cycle.rs` (`phase`, `unphase`, the cycle summary in the supported cases), `coincidence.rs`; the entries `answer_window`, `answer_count`, `answer_phase`, `answer_unphase`, `answer_coincidence` and their typed forms. Step 5 goes green.

### Step 7: The Rust reference model

- [x] Extend `reference_model.rs` (`BigRational`): window by brute force (every tick of every overlapping bar, filtered by exact time, no clipping), count by enumeration and by inclusion–exclusion for large windows, phase, unphase, coincidence by brute-force period search. **It must reproduce every committed fixture file and never writes one**; a disagreement with the Python derivation is a finding, reported and not edited away. Seeded properties: count equals the window length, tiling under both rules including at the endpoint, exact sections by covering window and filter, phase and unphase round trips, `unphase` = `offset`, coincidence points at phase 0.

### Step 8: CLI, bridge and the three-surface agreement

- [x] The CLI runner and the bridge dispatch the new operations (no new argument). Extend `agreement.rs` and `process.rs`: every new fixture is answered identically by native Rust (decoded and typed), the real `timetravel` process and the compiled Wasm in Node, and equals its committed file.

### Step 9: Compatibility checks

- [x] `compat_0_4.rs`: the 0.4 dispatcher against the three frozen records on all three surfaces (only `version-99-0` and `unsupported-version-0-9` differ, checked apart); the replays under 0.4; the excluded set asserted exactly; prior-version gating; any other unsupported version lists `["0.1","0.2","0.3","0.4"]`. The 16 places in 9 test files that name `"0.4"` as unsupported move to `"0.5"`. Existing compat tests stay green.

### Step 10: Matrix, run-time checks and `scripts/check.sh`

- [x] A seeded 0.4 matrix in the ignored matrix tests; the 200,000-position window (WI5b) and the 8- and 32-bar windows (WS1) checked at run time against the model. Edit `scripts/check.sh` in two places only: `MATRIX_TEST_COUNT` and the required test-data list (the two new frozen files of Step 1, `fixtures/compat/outcomes-0-3.tsv` and `fixtures/compat/generated-0-3.jsonl`; the plan and the script both name exactly the files the capture writes). **The count is confirmed against `matrix --ignored --list` before the full run.**

### Step 11: Documentation

- [x] `docs/wire-reference.md` (operations, endpoints, `unavailableSpans`, limits, rules, version negotiation), `docs/api.md` (typed entries, section sizes and the execution model of contract 3.1, **the fractional bar-line example of contract 3.2 carried in full: the bar-2 line at 82,687.5 frames in TB, sample-bin scheduling by `nearest-frame` against `time`, and exact section selection by a covering window filtered on exact time, with the bar 1 and bar 2 figures**, the supported-case metadata, `loopFrames` as a timing length), `README.md`, `docs/schema/request-0.4.schema.json` and `outcome-0.4.schema.json` (checked once by a script outside `check.sh`, no new validator or CI step), `docs/checkpoints/0-4-window-phase.md`, and the contract-summary amendments of Step 2.

### Step 12: Measurements (reported apart, never gates)

- [x] **A. Native scheduling-preparation program**: a new binary in `crates/timetravel-measure` (`schedule_measure`), release profile, the typed entries in-process, the fixed report layout, outside `scripts/check.sh`, under the existing hang guard (a wall-clock limit and the guard script) and never waited on without a limit. Workloads as contract 5.4: short lookahead windows (480, 4,800, 48,000 frames; sparse, medium and dense divisions), section queries (8 and 32 bars, `count` only and tiled), repeated edits with **T1 (time from the simulated edit through preparation of the first replacement window) and T2 (rebuild of the remaining lookahead) reported separately**, with the number of first-window misses at **B1 = 1, 2 and 5 ms (informational thresholds)**, terminal and cap cases, and `count` over the listed 64-value high-divisor workload. Each case records workload, machine, build profile, event counts, sample count, p50, p95, p99 and the worst observed time.
- [x] **B. Node/Wasm bulk script** `measure/batch-wasm-0-4.mjs` (hang guard and a 10-minute limit): the 200,000-position window, `count` over a million bars, `phase` and `unphase` with 10,000 items, `coincidence` with 16 cycles and 1,000 points, and a long timeline read as windows sized by `count`; response sizes and memory apart. **The two reports are separate files and tables**, with the commit each was built from.

### Step 13: Local merge checks

- [x] `cargo llvm-cov clean --workspace` first (stale instrumented binaries once inflated the 0.3 denominator), then `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `bash scripts/check.sh` (about 14 minutes at 0.3, a measured miss against the five-minute aim, never a gate) and `bash scripts/check-recorded.sh`; the coverage floor of 80% is not lowered. Record the tested SHA, the coverage, the step times and any failure or gap.

### Step 14: Stage artifacts

- [x] `code-summary.md` (what was built, the evidence across Rust, CLI and Wasm, both measurement reports with their commits and apart, the real commit of the derivation scripts, the process notes), `traceability.json` (decision IDs D-1 to M-2 to steps, files and tests), and the ticked plan. `source-manifest.json` is not written: this is zero-Unit work.

## Choices in this plan you may overrule at approval

1. The Rust names in Steps 4 and 6 (`answer_window`, `answer_count`, `answer_phase`, `answer_unphase`, `answer_coincidence`, the typed forms, the `Answer` variants, the request types, `Assign`); the contract fixes the wire format and leaves the Rust names to this plan.
2. The frozen 0.3 record (Step 1), a permanent regression guard, and the two one-line edits to `scripts/check.sh` it needs (Step 10).
3. The 0.4 schema files in `docs/schema/` (Step 11).
4. Working on the branch `contract-0-4-window-phase` (Step 1).
5. New modules `window.rs`, `count.rs`, `cycle.rs`, `coincidence.rs` in the engine, a new `schedule_measure` binary and a new `measure/batch-wasm-0-4.mjs` (Steps 6 and 12).
6. Excluding from the 0.4 replay the requests that name an operation 0.4 newly recognizes (Step 9); they are verified unchanged under their own version.

## Human stops

1. This plan (the approval that follows).
2. The Code Generation completion gate, after the review and the files of Step 14. It is separate from this plan approval.
3. The Build and Test completion gate.
4. Your squash-merge approval, outside the workflow.
5. Your push approval, outside the workflow.

## Rollback

All work is on the branch. Nothing is merged or pushed without your approval, and `main` stays at `dc25b11` until then.

## Testing Contract

```json
{
  "version": 1,
  "methodology": "custom",
  "source": "team",
  "ordering": "For the engine and the contract, exact-value, range-boundary and cross-surface tests are written before the corresponding behaviour, and for the browser viewer, tests and checks follow each interaction as it is built, including keyboard navigation and tick inspection.",
  "scope": "bugfix",
  "test_strategy": "standard",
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
    "strategy": "standard",
    "strategy_volume": [
      "Five to eight tests per component.",
      "Unit tests plus integration tests for key boundaries.",
      "Add E2E, performance, or security tests when requirements demand them."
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
  "input_sha256": "sha256:d4bd7968d2178af029d49fc32301c94808e1866af7480d7f0469d934b4a45628",
  "contract_sha256": "sha256:b6bf71141050f5379cfd16e06a83d7ccee3be4350e738092897046f04665ac1b"
}
```
