# Code Generation plan: contract 0.8, pulse trains (A2), operations `pulses` and `pulse-count`

## Summary

- Builds: contract 0.8 with two new operations, `pulses` and `pulse-count`, exactly as the approved design says (A2-D1 to A2-D11), in the contract crate, the engine, the CLI and bridge tests, the fixtures and the documents; no wire change to any earlier version.
- Touches: `crates/timetravel-contract/src` (version gates, `Operation`, requests, results, decoder, encoder, limit), `crates/timetravel-engine/src` (new `pulse.rs`, `api.rs`) and tests, CLI and bridge tests and doc comments, `docs/schema/*-0.8.schema.json`, `fixtures/` (four live fixtures, `contract-0.8/`, generators, manifests), `docs/` and the two READMEs.
- Tests: about 150 new test functions in seven new files (table-driven for the 25 competing-error rows and for the replay), 13 committed success fixtures and 6 error fixtures; the existing suite stays green with the listed retargets.

Base: `origin/main` = `a54f9f4025b7fbfde85875193b988ae94f7bd680`. Branch: `a2-pulse-trains` (already created). Design: `261209-pulse-trains-a2/inception/contract-design/contract-summary.md` (approved 2026-12-10), implementation plan `…/implementation-plan.md` (approved 2026-12-10). This file is the Code Generation form of that plan and adds the two clarifications below.

## Sources

`contract-summary.md` sections 3 to 13 (cases PT1 to PT13, PX1, PX2, CL, CU, PC, PV1 to PV25, PG1 to PG8, GV1 to GV3); `pulse_oracle.py` (the independent values); `docs/wire-reference.md`; `crates/timetravel-contract/src/{version,request,result,decode,messages,limits}.rs`; `crates/timetravel-engine/src/{api,cycle,window,timeline}.rs`; the existing replay machinery `crates/timetravel-engine/tests/{compat_0_2..0_8,replay_0_7}.rs`; `scripts/check.sh` step 3c.

## Approval gates (all of them)

1. **This plan** (Plan Approval). No code, test, fixture or script is edited before it.
2. **Code Generation completion**, after the advisory review and its fixes, the freeze, and one run of each required full check on the frozen SHA.
3. **Build and Test.**
4. **Squash merge** and **push**, each separate; after the merge, the diff check against the tested commits and `verify-clean-checkout.sh` on the exact squash SHA (`Full run: yes`) before the push request.

Out of scope, not started: the Deployment Pipeline, viewer changes, prepared timelines, merging pulses with grid ticks, several trains, per-cycle anchors, a facade crate.

## The two replay clarifications (new in this plan)

### 1. Replay under original versions, then under 0.8, with named exceptions

**As written (original versions), preserving frozen files and hashes.** Every recorded request of the frozen records is sent **unchanged**, naming its own version, and must give its recorded answer. The frozen files are not edited: `fixtures/compat/outcomes-0-1.tsv` to `outcomes-0-7.tsv`, `generated-0-2.jsonl` to `generated-0-7.jsonl`, `groups.json`, `variants.json`, `frozen-fixtures.sha256`, `fixtures/contract-0.6/e3-expected.tsv`, `fixtures/contract-0.7/changes-probes-expected.tsv`. A test (`pulses_compat.rs::frozen_records_are_untouched`) checks the SHA-256 of each against the value recorded at `a54f9f4` (held as literals), and `git diff a54f9f4 --stat -- <those files>` is empty at the freeze. The existing as-written replays (`compat_0_2.rs` to `compat_0_8.rs`) run unmodified except where an exception below says otherwise.

**Rewritten to `"0.8"`.** The eligible cases are every recorded request that names its own version exactly once: the generated requests and examples of 0.1 to 0.3 (16, 414 and 421), the 0.4 record (505), the 0.5 baseline (289), the 0.6 baseline (294) as in `replay_0_7.rs`, **plus the frozen 0.7 baseline** (`generated-0-7.jsonl`, 70 cases, as written by B5 at `1b32b28`; the count eligible is established by the scan and asserted as a literal). Each is sent again naming `"0.8"`; the answer with `"version":"0.8"` written back to the original version must equal the record (an error by exact text, a result by byte length and SHA-256). The 821 matrix requests are replayed at 0.8 by the cross-surface matrix (`crates/timetravel-cli/tests/matrix.rs`).

**The version-sensitive exceptions are never skipped.** Each is a named class, counted apart, printed apart (`--nocapture`), with its own explicit expected response and a count asserted as a literal. The five classes of 0.7 carry over with their 0.8 meaning, and one class is added for the new gate:

| Class | What | As written | Rewritten to 0.8 |
|---|---|---|---|
| **L** | a recorded answer that lists the supported versions (an unsupported version in the request: `version-99-0`, `unsupported-version-0-9`, and the matching lines of the 0.1 to 0.6 records) | the answer now lists eight versions: two substring replacements of the recorded text, each once, equal a literal **and** the live answer; the frozen record is not rewritten | not rewritable (the request names no version the rewrite can replace) |
| **A** | **unsupported-version probes that now name a supported version**: the requests that name `"0.8"` (live `tempo-ratio-at-0-6` and `version-0-7-is-unsupported` as they are today, the 0.5 baseline's E2 probe and the 0.6 baseline's two class-A probes) | the original bytes now give the committed model-derived 0.8 result (`fixtures/contract-0.8/grid/`); the live fixtures are retargeted to `"0.9"` and give the unsupported-version error with the eight-name list | n/a (they already name 0.8) |
| **G** | lines that do not name their own version exactly once (the four of the 0.4 record, the five of the 0.5 baseline, the five of the 0.6 baseline): an operation or field their own version did not know, a ratio tempo at 0.1 to 0.4, a version probe | constants by label, asserted equal to the scan; each checked as written against its explicit expectation | each rewritten line equals its explicit 0.8 response (the operation or the ratio tempo is now accepted), asserted per label |
| **P** | the 54 position-domain refusals of 0.6 (the keys of `e3-expected.tsv`) | the recorded 0.1 to 0.5 refusal, unchanged | each equals its 0.6 expected outcome with the version written back (signed positions are accepted at 0.8) |
| **C** | the 30 `c06/changes/*` probes, the only recorded requests that carry `changes` | the exact recorded `unknown-field` error at `changes` (they name 0.6) | each equals its explicit response in `changes-probes-expected.tsv`, version 0.8 written back |
| **N** (new) | requests that name `pulses` or `pulse-count`, which no frozen record holds | not applicable | the legacy rejection of section 2, tested directly, never replayed |

A line is in one class only (priority C, L, A, P, G, N). The scan fails if a recorded request is in no class and is not eligible, or if a class count differs from its literal.

### 2. Legacy rejection for both new operations, 0.1 pinned apart, and the 0.8 capability gates

- **PG1, both names, every version through 0.7.** For each of `pulses` and `pulse-count` and each version 0.2 to 0.7, a decoded request, an encoded request through `answer_any_encoded` and a typed request (`TypedPulsesRequest` / `TypedPulseCountRequest` naming that version) give **byte for byte** the answer to the same request naming `"frobnicate"`: `invalid-field`, rule `allowed-value`, field `operation`, with that version's own message (the message does not echo the name). The expected messages are held as literals taken from the `a54f9f4` build.
- **PG2, 0.1 pinned separately.** In its own test function: at `"0.1"` the member `operation` is an unknown field, even as `"pulses"`, `"pulse-count"` or `"grid"`, with the exact recorded 0.1 text; a 0.1 request is answered exactly as at `a54f9f4` (the frozen 0.1 record, as written).
- **PG3, the 0.8 capability gates.** `ContractVersion::operations()` at `"0.8"` is exactly the twelve names (`ALL_0_8`), in order, and `Operation::ALL` is still the ten; `tempo_forms()`, `position_domain()` and `timeline_changes()` at `"0.8"` equal their `"0.7"` values (`DecimalOrRatio`, `Signed`, `true`), and at 0.1 to 0.7 equal the literals taken from `a54f9f4` (held in the test). `from_name` recognizes both new names and `as_str` round-trips all twelve (PG8).
- **PG6/PG7.** At 0.8 an omitted `operation` is `grid`, and for each of the ten existing operations (looped over `Operation::ALL`) a ratio tempo, a bar before bar 1 and `changes` are accepted with the answer equal to the 0.7 answer with the version written back.

## Decisions this plan makes

| ID | Decision | Why |
|---|---|---|
| D1 | The red-test commit is committed even though it does not compile | the team practice for the engine and the contract (test first); B5 did the same |
| D2 | `generate_fixtures_0_8.py` is one script (no separate probe script) | the design's fixture budget (section 12 of the design) |
| D3 | The Rust API carries no stability promise; the source break is documented, not softened with `#[non_exhaustive]` | A2-D9 |
| D4 | A change outside this list is named in the checkpoint, never silent | the design inventory is a starting point; the compiler and one workspace run complete it |

## Steps (commits on `a2-pulse-trains`, in order)

- [ ] **Step 1: verify the runner and record the commands.** The runner is `cargo test` (existing); the exact scoped commands are in `unit-test-instructions.md`. Check `git status` (only the known untracked files), `cargo build --workspace` on the unchanged tree and the existing replay tests green as the baseline (targeted, once). Traces to: Testing Contract runner step.
- [ ] **Step 2: red tests (commit C1).** New files, expected values as literals from `pulse_oracle.py` (none computed by the code under test): contract `pulses_decode.rs` (names, `from_name`, gates PG2, PG3, PG8, decode and encode of both operations, step 4/5/6 order); engine `pulses.rs` (PT1 to PT13, PX1, PX2, CL1 to CL5, CU1 to CU6, PC1 to PC3), `pulses_typed.rs` (typed requests, PG5), `pulses_properties.rs` (PT-TILE, 6,000 seeded window triples under both rules, count = length, the clamp, the cycle-index corner computed independently), `pulses_order.rs` (every PV row for both operations, table-driven with the S/D label), `pulses_gate.rs` (PG1, PG2, PG6, PG7), `pulses_compat.rs` and `replay_0_8.rs` (the replay of clarification 1 with its class counts, and the 0.8-against-0.7 differential, no committed bytes). Traces to: design cases; PG1 to PG8. Check: they fail or do not compile, recorded.
- [ ] **Step 3: contract crate (commit C2).** `Operation::{Pulses, PulseCount}`, `ALL_0_8`, `as_str`, `from_name`; the four gates with 0.8 arms; `SUPPORTED_VERSIONS` (8), `LATEST_VERSION`, `latest()`, the docs and the three doctests; the request, result and position types; `AnyRequest` and `Answer` variants; decode and encode in the A2-D11 order; `limits::PULSES` and its constructor; `request-0.8.schema.json` and `outcome-0.8.schema.json`; the contract tests that pin the list, the latest version or an unsupported `"0.8"` (retargeted to `"0.9"`). Traces to: design sections 5, 7, 9, 10, 11. Check: `cargo fmt`, clippy for the contract crate, `cargo test -p timetravel-contract` including doctests. The workspace does not build until Step 4 (documented source break).
- [ ] **Step 4: engine (commit C3).** `pulse.rs`: the count and enumeration over `TimelineMap::measure` and `time_at` with `Num`, the clamp to `[start of bar -999, end of bar 1,010,000)`, the check order 7.1 to 7.6, positions through the existing position code; `TypedPulsesRequest`, `TypedPulseCountRequest`, `answer_pulses`, `answer_pulse_count`, `answer_pulses_typed`, `answer_pulse_count_typed`; `answer_any` dispatch; a doctest of PT1 on the typed entry (the working downstream example); engine tests that pin the list or an unsupported `"0.8"`; doc comments in `lib.rs` and `api.rs`. Traces to: design sections 6 to 9. Check: **the contract gate** (PG2, PG3, PG8 green) first; then the named engine test files, `compat_0_2` to `compat_0_8`, `replay_0_5` to `replay_0_8`, `maps*.rs`, `window.rs`, `cycle.rs`; clippy for the engine with and without `--features force-wide`.
- [ ] **Step 5: CLI and bridge (commit C4).** Doc comments, the bridge unit test that pins the list, `agreement.rs` and the other CLI tests retargeted, cross-surface cases for both operations on the library, the real program and the compiled WebAssembly bridge in Node. Check: `cargo test -p timetravel-cli -p timetravel-bridge`; `bash scripts/build-bridge-module.sh` and the Node agreement step.
- [ ] **Step 6: fixtures and generators (commit C5).** The four live fixtures; `fixtures/contract-0.8/grid/`; the generator edits and the four manifests regenerated in the design's order; `generate_fixtures_0_8.py` and `MANIFEST-0.8.sha256`; the committed 0.8 fixtures (PT1, PT2, PT13, PX2, CL4, CU2, `pulse-count` of PT1, GV1; PV15, PV21, PV23, PV24, PV25, PG1). Check: rerun the generators (`git diff` limited to the intended lines); the step 3c size rule; **the stop rule: 45,000 bytes of additions**, cap 3,000,000.
- [ ] **Step 7: documentation (commit C6).** `docs/wire-reference.md`, `docs/api.md` (entry points, **stability policy: none promised**, migration note for the three enums and `SUPPORTED_VERSIONS`), root `README.md`, `fixtures/compat/README.md`, `fixtures/derivation/{README,MESSAGES}.md`. Check: links by `grep`; doctests ran in Step 4.
- [ ] **Step 8: advisory review and its fixes, before the freeze (commit C7 if needed).** An independent review of the diff C1 to C6; any source fix is its own commit.
- [ ] **Step 9: the freeze and the full run, once each.** `cargo llvm-cov clean --workspace`, then `bash scripts/check.sh`, then `bash scripts/check-recorded.sh`, under `caffeinate -d -i` and the wall-clock wrapper, on the frozen SHA; the one-off binary differential (20,000 seeded requests, release CLI built at `a54f9f4` in a temporary worktree inside `target/`, removed afterwards) on the same SHA. A failing step is fixed by a new commit and only the affected checks are rerun.
- [ ] **Step 10: records (commit C8).** `docs/checkpoints/a2-pulse-trains-0-8.md` and the intent record; documents only, so the full results carry forward with their SHA.
- [ ] **Step 11: Build and Test, then squash merge and push (separate approvals);** `verify-clean-checkout.sh` on the exact squash SHA, `Full run: yes`.

## How unchanged behaviour is verified

1. Clarification 1: the as-written replays with the frozen files untouched (hashes), the rewritten replay with the six named classes and their literal counts.
2. The runtime differential (`pulses_compat.rs`): the ten existing operations at 0.7 and 0.8, seeded (ratio and decimal tempos, bars before bar 1, `changes` of one to six entries) give the same answer with the version written back.
3. The one-off binary differential against the `a54f9f4` release CLI on 20,000 seeded requests; the count and a digest go in the checkpoint.
4. Tree hashes of `crates/timetravel-viewer-core/src`, `crates/timetravel-viewer/src` and `crates/timetravel-exact/src` equal their `a54f9f4` values; every other changed file is named in the checkpoint diff.
5. Cross-surface agreement on every new fixture and on the 0.8 matrix of the existing operations.

## Fitting the evidence in the existing fixture cap

Test data is 2,945,311 of 3,000,000 bytes (54,689 spare). Estimated additions 42,100 bytes (design section 12): 8 success and 6 error fixtures, the two kept probes, `generate_fixtures_0_8.py`, `MANIFEST-0.8.sha256`, the generator edits and the two derivation texts. **Stop rule: 45,000 bytes of additions**, measured with the step 3c rule after Step 6; if exceeded, cases move to run-time tests in this order until they fit: PT13 and PT2, then GV1, then PX2 and CL4. The cap is not raised.

## Risks and how they are held

| Risk | Held by |
|---|---|
| The workspace does not build between Step 3 and Step 4 | stated; Step 3 is checked on the contract crate alone; nothing merges until Step 4 is green |
| A missed pin of the supported list or `"0.8"` | the design inventory is a starting point; the full workspace run completes it, and each extra file is named in the checkpoint |
| A 0.8 request loses a 0.7 capability (a missed gate arm) | PG3 and PG7 pin all four gates; the rewritten replay classes G, P and C exercise ratio tempo, signed positions and `changes` at 0.8 |
| `from_name` recognizes names a version does not define | PG1 and PG8, on the decoded, encoded and typed paths |
| `check.sh` takes about half an hour | once, on the frozen SHA, with a wall-clock limit and `caffeinate`; the runtime miss is a measured target, not a gate |
| The fixture additions pass 45,000 bytes | the stated order of moving cases to run time |
| The advisory review finds something after the freeze | not possible by construction: Step 8 is before the freeze |

## Assumptions

- `origin/main` equals `a54f9f4` (verified at the push); the working tree holds only the known untracked files and the corrected `docs/wire-reference.md`, which is committed in Step 7.
- Browser behaviour is unaffected (no viewer, bridge-source logic or `viewer-core` change); the browser step of `check-recorded.sh` still runs, in headless Chrome only, and the unverified browser items stay unverified.

## Revision 1 (Request Changes at the Code Generation gate, 2026-12-10)

Steps 1 to 10 are done as written (code frozen at `6e84039`; the checkpoint document is `d7b1bfa`). The owner asked for the following; nothing above is rewritten.

- [ ] **Step 12: cross-surface cases for PT2, PT13 and GV1 (commit C9, tests only).** Add them to `crates/timetravel-cli/tests/agreement.rs` as run-time cases (requests and expected text written in the test source, no committed fixture bytes, no production code change). Each runs on the library, the real command line and the compiled WebAssembly bridge (the existing `agreed_text` helper, which also covers the bridge text entry), and asserts both that the surfaces agree and that the answer equals the independently calculated expectation: PT2 and PT13 as pulse tables and counts from `pulse_oracle.py`, GV1 as the five-point `resolve` at 0.8 (frames -86,400; -10,800; 172,800; 232,125 75/89; 248,305 55/89 from the design). The literals are the ones already pinned in `crates/timetravel-engine/tests/pulses.rs`, re-checked against `pulse_oracle.py`. Traces to: A2-D1, A2-D3, A2-D4 (design cases PT2, PT13, GV1) and the team practice of cross-surface checks.
- [ ] **Step 13: records (same commit C9 or a documents-only commit C10).** Correct the four traceability rows (A2-D4, A2-D6, A2-D9, A2-D10) to name the test or document that really holds the decision; reconcile the reported file count (82 changed files at `6e84039`, 83 with the checkpoint document; recount at the final SHA); state in `docs/api.md` (and the migration table of the checkpoint) that `Operation::ALL` intentionally keeps the ten legacy operations (0.4 to 0.7) and that callers enumerating 0.8 operations use `Operation::ALL_0_8` or the version-specific accessor; carry forward the measured `check.sh` runtime miss (23 min 18 s against the five-minute aim, step times in `verification-evidence.md`) and the fixture headroom (9,874 bytes under the 3,000,000 cap after this build, no automated check of the 45,000-byte rule) in the code summary and the checkpoint. No production source file is edited, so the doc comment on `Operation::ALL` stays as it is.
- [ ] **Step 14: targeted checks and durable evidence.** On the new commit: `cargo fmt --all --check`, `cargo clippy -p timetravel-cli --all-targets --locked -- -D warnings`, the agreement tests (`cargo test -p timetravel-cli --locked --test agreement`), plus `cargo test -p timetravel-engine --locked --test pulses` as the source of the literals; record the exact SHA and the results in `verification-evidence.md`. The full-check evidence stays attributed to `6e84039`; the diff `6e84039..HEAD` is verified to touch only `crates/timetravel-cli/tests/agreement.rs`, documents and intent records before the evidence is reused. Rule (from `unit-test-instructions.md`): after the freeze, a later commit that changes code, fixtures or verification scripts reruns only the checks the diff affects; the Code Generation workflow requires no fresh full run for a test-only change. The pipeline rule that `check.sh` runs on the exact squash commit still applies at merge.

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
