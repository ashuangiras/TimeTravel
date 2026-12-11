# Code Generation plan: roadmap stage 0b, exact stepped-ramp feasibility spike

## Summary

- Builds: a standalone experiment `experiments/ramp-spike/` (own workspace, no new third-party dependency) that generates stepped tempo ramps on a bar-aligned lattice, sends them to shipped contract 0.8, and compares every output field with an independent exact-fraction oracle; plus the written spike report and a two-part go decision.
- Touches: `experiments/ramp-spike/` (new: a small Rust crate, Python generator, oracle and driver, README) and, at the end, an addendum in `docs/proposals/substrate-review.md` that records the decision. No shipped crate, schema, fixture, `scripts/check.sh`, `scripts/setup-tools.sh` or `README.md` changes. No committed fixture bytes (every request is generated at run time).
- Tests: known-answer self-tests of the generator, the tempo-string rule and the oracle (about 12 Rust and Python cases), a mutation check that proves the comparison can fail, then the spike runs themselves, which are the deliverable.

Base: `origin/main` = `9162421`. Branch to create: `roadmap-0b-ramp-spike`. Independent of stage 0a (nothing here reads 0a's output, and 0b adds no dependency).

## Sources

- The approved roadmap (revision 1 with the 2026-12-10 corrections) and the approved 0b protocol: reduce each generated tempo ratio before checking the numerator and denominator limits, on the strings actually sent to contract 0.8; four 64-step cases; ordered scans; exact oracle comparison; direct 2^127 − 1 check; two-part go decision; a passing 0.8 result is provisional evidence for bar-aligned ramps only.
- `docs/wire-reference.md` ("Limits", "An accumulated remainder can be unrepresentable", tempo input rules, "Pulse trains (from 0.8)").
- `crates/timetravel-exact/src/lib.rs` (`MAX_MAGNITUDE`, `Num` and its wide path) and `experiments/scheduling/` (precedent for a standalone experiment, informational timings and an oracle that shares no code with the engine).
- `aidlc/spaces/default/intents/261209-pulse-trains-a2/inception/contract-design/pulse_oracle.py` (the Fraction model to reuse or follow) and `aidlc/spaces/default/intents/261210-pulse-trains-build/construction/build-and-test/oracle_compare.py` (field-by-field comparison precedent).

## Approval gates

1. **This plan** (Plan Approval). Nothing is created or run before it.
2. **Code Generation completion**: advisory review, fixes, freeze, one run of each required full check on the frozen SHA.
3. **Build and Test**, where the spike report is presented and the go decision is approved or revised by the owner.
4. **Squash merge** and **push**, each separate; after the merge, `check.sh` and `verify-clean-checkout.sh` (`Full run: yes`) on the exact squash SHA before the push request. The experiment is outside the workspace, so `check.sh` neither builds nor tests it; the full check proves that nothing shipped changed.

## What the spike must show

Stepped ramps are exact steps of constant tempo, one per bar, expressed today as `changes` entries at bar starts. The question is whether such a map stays inside what the wire can represent and what the engine can compute, across mixed meters and every representative operation, or whether the ramp stage needs a wider wire bound.

## Design

**Lattice.** The whole-note length in frames is a rational `a/q` with a fixed integer `q` (the primary lattice is q = 8; q in {1, 2, 4, 16, 32, 64} are reported separately). The tempo in quarter-note BPM is exactly `240·sr·q / a`. For step `i` of an `N`-step ramp (N = 64) the target tempo is linear, `T_i = T_start + (T_end − T_start)·i/(N − 1)`, and `a_i = round(240·sr·q / T_i)`; the tempo actually used is the exact ratio of that lattice value, so a ramp is a list of exact tempos, one per bar, that approximates the line and is the same on every surface.

**Tempo string rule** (the approved 0b correction). Each tempo is reduced first. If its denominator is 1 and the value is below 10^6, send the integer; otherwise send the reduced ratio `n/d`. The limits (a ratio tempo allows at most 12 digits over 7, a decimal tempo at most 6 whole digits) are then checked on **the string actually sent**, never on a pre-reduction form. A self-test parses each string back with a Fraction and requires exact equality with the intended tempo; a request is counted as out of the written limits, not as a wire refusal, when its string fails the limit check, and the case is reported as such.

**The four 64-step cases** (quarter-note BPM, each step one bar, then 8 more bars at the final tempo, 72 bars):

| Case | Direction | Start | End |
|---|---|---|---|
| R1 | ascending | 90 | 150 |
| R2 | descending | 150 | 90 |
| R3 | ascending | 60 | 180 |
| R4 | descending | 180 | 60 |

Meters cycle by step over 4/4, 7/8 [2,2,3], 3/4, 5/8 [3,2], 6/8 [3,3] and 12/8; sample rates 44,100, 48,000 and 96,000. Each (case, rate, q) is one map. The first entry is at bar 1; later changes at bars 2 to 72 as the contract allows, with the meter changes at bar starts only (as today).

**Controls**: distinct integer tempos (31-tempo reach reproduction), distinct one-decimal tempos (19-tempo reach), and a repeated-tempos baseline of the same length, so the refusal reach is reported against distinct values and not against map length.

**Representative operations** on every map: `grid`, `resolve`, `locate`, `offset`, `window`, `count`, `phase`, `unphase`, `coincidence`, `pulses`, `pulse-count`, and `reexpress` to 22,050, 44,100 and 96,000. Requests are generated with fixed seeds at run time and sent to the shipped 0.8 release CLI and, for timings, through the in-process engine entry.

## Checks

1. **Bound, direct.** Every reduced numerator and denominator in every output is compared with 2^127 − 1 = 170141183460469231731687303715884105727 and the smallest margin is reported (as a count of bits and as a ratio), per operation. A value above the bound must correspond to an `unrepresentable-value` or limit refusal; an accepted output above the bound is a failure of the check.
2. **Oracle equality.** For every request the actual output fields are compared with a Python `Fraction` oracle that shares no code with the engine, field by field and exactly (`==` on Fractions and integers, text equality for strings). A refusal is accepted only when the oracle shows the exact reduced value really exceeds the bound or the written limit; otherwise it is a mismatch.
3. **Ordered scan.** For every case, rate and operation that depends on a bar, requests are issued one per bar, bar 1 through the last bar in order. The first refusal and any later success are recorded, with the bar number and the oracle's magnitude at that bar. A batched `resolve` of the same indices is cross-checked against the one-per-bar results.
4. **Internal arithmetic, separately.** Using `Num` (stable and hidden tiers) the same map is accumulated with no wire bound up to 1,024 steps, to show what fits internally and where the wide path is taken. This is reported apart from check 1 and never mixed with wire results.
5. **Timings (informational, not gates).** In-process p50 and p95 for 3,000 calls after 300 warm-ups, three runs, on a release build; the commit the binary was built from is recorded beside the figures. The same hang guard is applied to every run (a wall-clock limit on each command via `run-with-timeout.py`, run under `caffeinate -d -i`, no here-document of 512 bytes or more).

## Go decision (two parts)

- **Part 1, shipped 0.8 on the wire (decided by this spike).** Go requires, for every case, rate and operation at the primary lattice: no refusal on the map, outputs equal to the oracle, every tempo string within the written input limits, and a positive margin to 2^127 − 1. Any failure is a no-go for bar-aligned stepped ramps on the 0.8 wire and the report names the first refusal and the cause. A pass is **provisional** evidence for bar-aligned ramps only.
- **Part 2, confirmation (separate gate, not decided here).** Span-boundary changes, more than 256 steps, `unavailableSpans` limits and the `bars` measure inside a bar cannot be exercised on shipped 0.8. They need a re-run after the map-semantics stage (0.11) exists, and that confirmation is required before the ramp stage. The report lists these items and what each re-run will check.

## Placement

`experiments/ramp-spike/`: `Cargo.toml` with its own `[workspace]`, `publish = false`, path dependencies on `timetravel-exact`, `timetravel-contract` and `timetravel-engine` only (the in-process timing uses the shipped entry points as `experiments/scheduling` does; no third-party crate is added, and `Cargo.lock` of the experiment resolves only packages already in the repository's lock); `src/main.rs` (the `Num` layer, in-process timings, a `--check-only` mode); `tools/gen.py` (lattice, tempo strings, requests), `tools/oracle.py` (Fraction model), `tools/run.py` (driver, comparison, scans, report tables) and `README.md` (commands and what is a result and what is a target). The experiment is not a workspace member, so `scripts/check.sh` neither builds nor tests it.

## Decisions this plan makes

- **D1.** The ramp is a list of exact bar-aligned steps on a lattice, chosen to approximate a line; no new wire concept is tested (ramp syntax is a later design).
- **D2.** The primary lattice is q = 8; other q values are reported to show the sensitivity, not to choose the go.
- **D3.** The oracle is a Python Fraction model written separately from the engine, and shares no code with it.
- **D4.** Nothing from the spike is committed as a fixture; the largest outputs stay under `target/` and in the record.
- **D5.** The spike result is a report plus a recommendation; the owner approves the go decision at Build and Test, and the span-boundary confirmation remains a separate gate.

## Steps

Ordering follows the team's Testing Posture for the engine side: expected values come before the behaviour that produces them.

1. **Baseline.** Create the branch from `9162421`; confirm a clean product tree and record the release CLI commit. Build `timetravel` in release mode and record `git rev-parse HEAD` beside it.
2. **Known-answer tests first.** Write `tools/test_gen.py` and `tools/test_oracle.py` (Python `unittest`, no new package) with hand-derived expected values: lattice rounding for one step; the reduction and string rule (`n/d` reduced, integer below 10^6, parse-back equality, digit limits checked on the sent string); the oracle's bar start for a two-entry map against the scheduling experiment's literals (Scenario A and B); and a comparison self-test that mutates one output digit and must report a mismatch. Run them: they fail, because the tools do not exist yet.
3. **Generator and oracle.** `gen.py`, `oracle.py` until step 2 passes.
4. **Driver, bound check and scans.** `run.py`: send requests to the release CLI, compare field by field, run the ordered scans, compute the bound margins, write tables as JSON and Markdown under the record.
5. **Rust layer.** `src/main.rs`: the `Num` accumulation to 1,024 steps and in-process timings, with a `--check-only` self-test (clippy and fmt clean as in the scheduling README).
6. **Mutation check.** Alter one oracle fraction and one tempo string in a throwaway copy under `target/` to show the comparison and the limit check fail, then discard it.
7. **Run the spike.** Controls first, then R1 to R4 for every rate and operation, then the q sensitivity runs, then timings (three runs). Targeted checks only.
8. **Report.** Write `construction/code-generation/spike-report.md` in the record: method, results tables, first-refusal findings, margins, internal-versus-wire comparison, timings with the build commit, the Part 1 decision and the Part 2 confirmation list. Then the `docs/proposals/substrate-review.md` addendum with the decision (the owner approves the wording at Build and Test).
9. **Review, freeze and one full check.** Advisory review, fixes, freeze, one `check.sh` on the frozen SHA (to prove the shipped tree is unchanged); `check-recorded.sh` is not re-run, because no viewer, bridge-source or lookup file changes, and the reason is recorded.

## Risks

- **A refusal under the primary lattice** is a valid result (no-go for 0.8) and is reported with its cause, not hidden by changing q.
- **Tempo strings outside the written limits at q = 64** (a 10-digit numerator over an 8-digit denominator) are expected for large `q` and high rates; they are reported as input-limit findings, not as engine refusals.
- **Long runs.** The scans issue about 72 requests per operation per map, so the total is large; the driver batches through one CLI process per map where the contract allows, runs under a wall-clock limit, and reports partial results with the limit noted rather than waiting.
- **Machine specifics.** Timings are headless, single-machine measurements and are labelled so; none is a gate.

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
