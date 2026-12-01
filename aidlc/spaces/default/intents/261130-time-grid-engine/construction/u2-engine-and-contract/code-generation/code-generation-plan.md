# Code Generation Plan — u2-engine-and-contract (Bolt 2)

## Summary

- Builds: the complete engine and the complete public contract. Every valid timeline (any tempo, counted note with one dot, meter 1/1 to 32/32, beat grouping, sample rate), any range, any divisions: shared positions, unavailable spans, the 200,000-position guard before expansion, exact arithmetic with a wide fallback, full field validation in the contract's fixed order, the complete vocabulary, and proof that everything U1 answered still gets the same answer.
- Touches: the engine crate (`exact`, `timeline`, `range`, `generator`, `api`), the contract crate (`messages`, `limits`, `request`, `error`, `decode` only where the Functional Design requires it), `fixtures/` (new `compat/` and `matrix/`, three superseded raw cases replaced), `scripts/check.sh`, `measure/` and `crates/timetravel-measure` (cases a to g), `README.md`, the contract summary (expected sizes) and `docs/checkpoints/`. The CLI and bridge crates change **expected values in existing tests only**, plus the three superseded raw fixtures; no CLI or bridge feature is added.
- Tests: about 250 new tests as a planning figure (the acceptance criteria, the exact-value entry condition and the 80% floor are the gates): exact-value tests (written first), range-boundary tests, grid tests, the validation-order and limit tests at and beyond each boundary, an independent reference model with the NFR2 matrix and a seeded set, the seeded no-panic test (decoded and typed), the typed-versus-decoded equivalence test and the U1 compatibility test.

## Sources

- Design for this unit in `../functional-design/` (`rules.md` BR1.1 to BR6.6, `entities.md`, `functional-spec.md` S1 to S21), `../nfr-requirements/`, `../nfr-design/` and `../infrastructure-design/`.
- The contract `../../../inception/contract-design/contract-summary.md`, the unit `../../../inception/units-generation/unit-of-work.md`, the Bolt plan, the requirements, and U1's merged code at `17bf5b0`.
- The Testing Contract (`aidlc engine testing-posture render`): methodology **custom**. For the engine and the contract, exact-value, range-boundary and cross-surface tests are written before the corresponding behaviour. Strategy standard (five to eight tests per component, integration tests at key boundaries) plus the 80% line-coverage floor on the engine, `EngineApi`, the contract and the decoder. The viewer is untouched except its browser checks.
- The project notes carried into this plan (`project.md` Corrections): the observation of U1 first, the five Functional Design review notes and the four NFR Requirements review notes (listed under "Review notes built in").

## How the build is organised

B2 is one Bolt on one short-lived branch (`bolt-2-u2-engine-and-contract`, from `main` at `17bf5b0`) with one squash merge, in five internal checkpoints. Each ends with `bash scripts/check.sh` as far as it exists and a commit. Nothing merges, and U3 does not start, until the owner approves the Bolt checkpoint.

| Internal checkpoint | Delivers |
|---------------------|----------|
| 1 | The branch, the clean-build observation of U1's answers (before any engine or contract change) and the new dependency verified on native and WebAssembly |
| 2 | Exact arithmetic (tests first), the timeline and the range |
| 3 | The grid generator, `EngineApi` with the full validation order, the complete contract vocabulary |
| 4 | The reference model, the NFR2 matrix and seeded sets, the compatibility test, the existing-test and browser-check updates |
| 5 | `scripts/check.sh` additions, the measurements, sizes, README and contract notes, the checkpoint evidence |

## Layout decided in this plan

| Piece | Choice |
|-------|--------|
| Engine modules | `exact` (checked path and the wide path in one submodule file, the only place that names `num_bigint`), `timeline`, `range`, `generator` (patterns, availability, expansion), `api`. File names inside the crate follow the existing ones. |
| Typed request | A new public type `TypedGridRequest` in the engine crate (fields as in the Functional Design BR1.7: tempo text, `u64` whole numbers, `CountedNote` and `FrameRounding` enumerations); `EngineApi` converts it once into the decoder's existing exact-integer `GridRequest`. |
| Variant generator | A stand-alone program in `crates/timetravel-measure` (`compat_observe`), not in the engine or contract crates; run once on the clean U1 build and kept so the check can regenerate the variants. |
| Compatibility data | `fixtures/compat/` holds `groups.json` (the four groups: one bar and two bars, each with rounding omitted and with `nearest`; for each the observed U1 answer text and its digest), `variants.json` (the generator's identity, seed and counts, and the observed outcome class of every variant kind, including the refused ones) and `frozen-fixtures.sha256` (digests of the four success fixtures). |
| Shared cases | `fixtures/matrix/requests.jsonl` (one contract request per line: worked examples, the NFR2 matrix, the seeded set materialised) and `fixtures/matrix/manifest.json` (generation command, seed, counts). Expected outputs are not stored. |
| Reference model | `crates/timetravel-engine/tests/reference/` (shares no code with `src/`; uses `num-rational` `BigRational`). |
| Harness | `force-wide` Cargo feature of the engine; the measurement crate forwards it through an optional feature of the same name; marker string `TT_FORCE_WIDE_MARKER` compiled in only under it. |
| Scripts | `scripts/check.sh` gains the steps of `../infrastructure-design/cicd-pipeline.md` and per-step times; `scripts/measure-bridge-wide.sh` builds the forced-wide bridge into `target/bridge-measure/`. |

## Review notes built in

From the Functional Design review (five): (1) the third superseded raw fixture `large-integer-sample-rate` now returns `limit-exceeded`; (2) the browser checks E1, T1 and the error-line role check in `measure/browser-checks.mjs` and README line 5 stop using tempo 121 as an error case and use an input that stays invalid in U2 (frame rounding `floor` is also now invalid-field, so the replacement is a tempo such as `abc`, `tempo-text`); (3) `EngineApi` turns the wire text of the counted note and `frameRounding` into enumerations at their own place in the fixed field order (not before earlier fields are checked), tested with a bad note beside a bad tempo; (4) a malformed version such as `"99"` is `invalid-field` with rule `version-format` on both the decoded and the typed paths; (5) the first refused total in the four-equal-span fixture is 200,004.
From the NFR Requirements review (four): (1) the `arithmetic_side_effects` lint also flags `BigInt` operators, so the wide path uses checked operations or scoped allows, listed in the code summary; (2) the confinement check must not trip on the reference model under `tests/` and must tell `num_bigint` 0.5.1 from the test-only 0.4; (3) the forced-wide bridge measurement build adds no manifest feature and has its own output path; (4) a separate Clippy run with `force-wide` on.

## Decisions for the owner to confirm with this plan

1. **Typed request type.** `TypedGridRequest` is new and public in the engine crate (Q3 answer A); the existing decoder `GridRequest` stays the internal form.
2. **Where the variant generator lives.** In `timetravel-measure`, so the engine and contract crates stay untouched until the observation is recorded.
3. **Browser checks.** The updated checks are rerun in Chrome and Firefox (the browsers the agent can drive); Safari and anything not run stay unverified.
4. **Whether to keep the observation generator after the Bolt.** Kept, because the compatibility check runs in every later pre-merge command.

## Steps

### Internal checkpoint 1: branch, observation, dependency

- [x] **Step 1. Branch and baseline.** Create `bolt-2-u2-engine-and-contract` from `main` at `17bf5b0`; run `bash scripts/check.sh` once and record the result and its time as the baseline. (Infrastructure Design procedure step 1.)
- [x] **Step 2. Observe U1 before any change.** In `timetravel-measure`, write `compat_observe`: a seeded generator of variants of the two U1 cases (tempo spellings that read as 120 within the 6+6 digit limits, `dotted` omitted and `false`, `frameRounding` omitted and `nearest` as separate groups, division order and repeats up to the 64-entry boundary with 64 accepted and 65 refused, every other field written explicitly). Run each variant through the **unchanged** U1 `answer_encoded` and record: the four group answers (text and digest), the outcome class of every variant kind, the generator's seed and counts, and the digests of the four success fixtures. Write `fixtures/compat/` and a short note explaining why every accepted variant reduces to one of the two cases (BR6.4). Commit **before** any edit to the engine or contract crates. (BR6.4, BR6.5, NFR10.5; Q5.)
- [x] **Step 3. The new dependency on both targets.** Add `num-bigint =0.5.1` (normal) and `num-rational` 0.4.2 (development) to the engine manifest; build and test natively and build the bridge for `wasm32-unknown-unknown`; run the existing Node agreement check; record the resolved versions of `num-bigint`, `num-integer`, `num-traits`, `num-rational` and the second `num-bigint` 0.4.x, with licence and release date. Commit `Cargo.lock`. (NFR1.7, NFR2.6, NFR7.1, NFR9.1, NFR9.4.)

### Internal checkpoint 2: exact arithmetic, timeline, range (tests first)

- [x] **Step 4. Exact-value tests, written first and seen failing.** In `tests/exact.rs`: (a) a wide intermediate that reduces to a valid result is kept; (b) a reduced result beyond `2^127 − 1` is refused; (c) results exactly at the bound are kept and one beyond refused; (d) `EngineApi` maps a supplied boundary error to `unrepresentable-value`; plus reduce-first products and sums, nearest frame (82,687.5 to 82,688; 24,000/7 to 3,429; an exact half to the later frame), and the wide path's zero-divisor safety. Record the red result. (BR5.1 to BR5.4, NFR1.2 to NFR1.5, U1 NFR1.4 entry condition.)
- [x] **Step 5. `ExactFraction` and `FramePosition`.** Reduce-first operations on the checked 128-bit path; the wide path in the exact-arithmetic module only (the sole file naming `num_bigint`), repeating an overflowing step and reducing; the `force-wide` feature and the marker; scoped `arithmetic_side_effects` allows with a one-line reason each, and `checked_*` elsewhere, listed for the code summary. Green. (BR5.1 to BR5.5, NFR1.1 to NFR1.3, NFR8.2, NFR10.3.)
- [x] **Step 6. Timeline tests first, then `TimelineDefinition` and `CountedNote`.** Every counted note with one dot, meters 1/1 to 32/32, groupings, sample rate; `u`, `L(g)`, bar length; typed failures naming the field and rule for tempo text (digits as supplied), note, meter, grouping (entries first, then the sum with the method that cannot overflow: compare each entry with the numerator before adding), sample rate. Worked examples S4 to S8, 6/8 3+3 with dotted-quarter, 7/8 2+2+3. (BR1.2 to BR1.5, BR2.1 to BR2.4.)
- [x] **Step 7. Range tests first, then `RangeResolver`.** Half-open `ceil` rule for any start bar and bar count, adjacent ranges (128 BPM 44.1 kHz example), bar 5 alone versus in bars 5 to 8, start-bar and bar-count limits at and beyond, the maximum request (start bar 1,000,000, 10,000 bars, no divisions; inclusive end 1,009,999). (BR1.5, BR3.1 to BR3.4; S1 to S3, S14.)

### Internal checkpoint 3: grid, `EngineApi`, vocabulary

- [x] **Step 8. Grid tests first, then `GridGenerator`.** `Division` checks (64 as supplied, each 1 to 1,000,000), availability, one pattern per group size by a k-way merge with the weighted early stop, shared positions with ascending divisions, span start only when a division is available, the empty list, unavailable spans ordered by division then span with `framesPerStep`, expansion at each bar's offset, the fields of a position and nearest frame. The 200,000 guard: 200,000 accepted and the next possible total refused (200,001 for a single-span case and 200,004 for four equal spans), a refusal allocates no position list, the combined pair 10,000 bars 4/4 division 5 (accepted) and division 6 (refused). S9 to S13, S19. (BR4.1 to BR4.12.)
- [x] **Step 9. `TypedGridRequest` and `EngineApi`.** One internal form for both paths; version check first on the typed path (a malformed `"99"` is `invalid-field` `version-format`, `"99.0"` is `unsupported-version`); the owners called in the fixed field order with the limits supplied; the counted-note and `frameRounding` enumeration conversions at their own place in the order; derived values then size; failures mapped to `ContractError`; the support check and `not-yet-supported` returns removed. Typed-versus-decoded equivalence test. S15 to S17, S20. (BR1.1, BR1.7, BR1.8, BR6.1, BR6.2, BR6.6.)
- [x] **Step 10. Contract vocabulary and messages.** Constructors and messages for every error added in U2 (BR6.3), using U1's label function and the contract's wording; every limit name in the limits table returned by at least one test; `not-yet-supported` and `first-slice-subset` kept, reserved. A documentation test that the contract summary names the sections and the policy sentence for AC5.1.3 and AC5.1.4. (BR6.3, BR1.8; AC5.1.3, AC5.1.4.)

### Internal checkpoint 4: reference model, matrix, compatibility, updates

- [x] **Step 11. Independent reference model.** Under `tests/reference/`, with `BigRational`, sharing no code with `src/`; compared with the engine over the worked examples, the full NFR2 matrix (44.1, 48, 88.2, 96, 192 kHz; 20 to 400 BPM including fractional; near the origin and hundreds of bars in; 4/4, 3/4, 6/8 3+3 dotted-quarter, 7/8 2+2+3) and a seeded set (seed printed on failure). (NFR2.2 to NFR2.4.)
- [x] **Step 12. Shared matrix data.** Materialise the worked examples, the matrix and the seeded set in `fixtures/matrix/requests.jsonl` with `manifest.json` (command, seed, counts); keep committed test data under about 2,000,000 bytes. (NFR2.5, NFR3.7 handoff to U3 and U4.)
- [x] **Step 13. Seeded no-panic and boundary tests.** Seeded valid and invalid requests, every limit at and one beyond, malformed, truncated, oversized and deeply nested text, on the decoded and typed paths; exactly one result or one structured error. (NFR10.1, NFR10.2.)
- [x] **Step 14. U1 compatibility test.** Regenerate the variants and compare U2's answer for each with the observed U1 answer (rounding omitted and `nearest` separate); the four success fixtures frozen by their digests and unchanged; both limit regressions and the three nesting-depth fixtures unchanged. Names the first differing request. (BR6.4, BR6.5, NFR10.5.)
- [x] **Step 15. Supersede three U1 raw cases and update existing tests (expected values only).** `not-yet-supported-tempo-121` now returns a grid result, `not-yet-supported-frame-rounding-floor` returns `invalid-field` rule `allowed-value` on `frameRounding`, `large-integer-sample-rate` returns `limit-exceeded` `sample-rate`; rename or replace the three fixtures with the new expected outcomes and update the CLI agreement and runner tests, the bridge test, and the engine api and fixtures tests that asserted the old outcome. No CLI or bridge feature is added. (BR6.1, BR6.5.)
- [x] **Step 16. Browser checks and README.** In `measure/browser-checks.mjs` replace the tempo-121 error cases (E1, T1 and the error-line role check) with an input that stays invalid in U2 (tempo `abc`); fix README line 5; rerun the updated checks in Chrome and Firefox and record the versions (Safari and anything not run stay unverified). (NFR5.1.)

### Internal checkpoint 5: command, measurements, evidence

- [x] **Step 17. `scripts/check.sh` additions.** Per-step times and total; the forced-wide Clippy run and forced-wide engine suite as separate invocations; marker and control-build checks with their own target directories; dependency confinement (source search, `cargo tree -e normal` for the engine, CLI and bridge wasm32, the inverted `cargo tree -p timetravel-engine -e normal,dev -i num-bigint@0.4`, the contract's tree); test-data size and presence. Report the changed steps to the owner. (NFR8.3, NFR8.6, NFR10.9, NFR2.5.)
- [x] **Step 18. Measurement cases a to g.** Extend the native timing program and the browser page; `scripts/measure-bridge-wide.sh` builds the forced-wide bridge into `target/bridge-measure/`. Record warm p50 and p95, response bytes and memory (native peak; bridge WebAssembly linear memory reported apart from browser memory) for the cases of NFR3.4, propose numeric targets for the heavy cases. (NFR3.1 to NFR3.6, NFR3.13, NFR3.16.)
- [x] **Step 19. Publish expected sizes.** Write the measured figures into the contract summary (a note under the limits) and the README with date, machine and method. (NFR3.15.)
- [x] **Step 20. Documentation and records.** Update `README.md`, `docs/checkpoints/b2-u2-engine-and-contract.md` (short summary for the squash commit); full evidence in this unit's record (checks run with times, acceptance, measurements, versions and licences, compatibility evidence, browsers and what stays unverified, findings and deviations); code summary with the scoped lint allows and their reasons.
- [x] **Step 21. Run everything.** `bash scripts/check.sh` passes with 80% or more engine line coverage and the run time recorded against the five-minute aim.
- [ ] **Step 22. Owner checkpoint.** Stop. Show the U1 success fixtures returning identical results and the limit regressions passing, the check results and measurements, the browsers run and unverified, and the findings. Do not merge or start U3 before the owner's approval. (Left unticked for the owner.)

## Assumptions

- `TypedGridRequest` is new (the Functional Design describes the typed form but names no type); it is the developer's naming and is listed for the owner above. [FD BR1.7]
- `fixtures/compat/` and `fixtures/matrix/` and the marker name `TT_FORCE_WIDE_MARKER` are the developer's names, chosen within the design. [NDS, IDS]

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
