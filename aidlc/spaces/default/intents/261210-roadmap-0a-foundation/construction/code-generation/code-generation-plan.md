# Code Generation plan: roadmap stage 0a, schema validation and conformance foundation

## Summary

- Builds: a test-only crate `timetravel-conformance` that validates every committed JSON Schema against run-time-generated, version-specific positive and negative corpora with a pinned validator; a previous-release differential tool; a conformance support module; and the decision record of the approved feature-complete roadmap.
- Touches: `Cargo.toml` (one workspace member), `Cargo.lock` (about 40 entries), `crates/timetravel-conformance/` (new), `scripts/differential.py` (new), `docs/proposals/substrate-review.md` (an addendum). `scripts/check.sh`, `scripts/setup-tools.sh` and `README.md` are not changed.
- Tests: about 10 test functions in 3 test files (table-driven over 16 schemas and 8 versions), no committed fixture bytes, and one mutation check that proves the tests can fail.

Base: `origin/main` = `9162421`. Branch to create: `roadmap-0a-foundation`. This intent is independent of stage 0b (the ramp spike): neither reads the other's output, and only 0a adds a dependency.

## Sources

- The approved roadmap (revision 1, with the corrections of 2026-12-10), stage 0a items F1 to F5. Item F6 (a one-off comparison of an in-repo validator with a reference) is dropped: the validator itself is the reference.
- `docs/schema/*.schema.json` (16 files: `grid-request-0.1`, `request-0.2` to `request-0.8`, `outcome-0.1` to `outcome-0.8`), `docs/wire-reference.md` ("The schema files" and "What the schemas cannot express").
- The corpus sources that already exist: `fixtures/matrix/requests.jsonl`, `fixtures/compat/generated-0-2.jsonl` to `generated-0-7.jsonl`, `fixtures/contract-0.7/ops/*.json`, `crates/timetravel-cli/tests/agreement.rs` (the A2 pulse cases) and the engine and contract public entries.
- `aidlc/spaces/default/intents/261210-pulse-trains-build/construction/code-generation/differential-a54f9f4.py` (the script this plan generalizes).
- The dependency assessment of 2026-12-10 (see "The dependency" below).

## Approval gates

1. **This plan** (Plan Approval). No code, test, manifest or script is edited before it.
2. **Code Generation completion**, after the advisory review and its fixes, the freeze, and one run of each required full check on the frozen SHA.
3. **Build and Test.**
4. **Squash merge** and **push**, each separate; after the merge, `check.sh` and `verify-clean-checkout.sh` (`Full run: yes`) on the exact squash SHA before the push request.

## The dependency (owner approved, option 2)

- `jsonschema = { version = "=0.64.1", default-features = false }` as a **dev-dependency of `timetravel-conformance`** only (MIT; maintained; Rust 1.85 minimum, the toolchain is 1.93). Default features are off because they add network retrieval of remote schemas, which the checks never use.
- **Actual lockfile additions** (measured in a scratch copy of the workspace on 2026-12-10): 40 new entries and no change to any existing entry. They are the crate `timetravel-conformance` plus 39 third-party packages: ahash 0.8.17, allocator-api2 0.2.22, bit-set 0.8.0, bit-vec 0.8.0, bitflags 2.13.2, borrow-or-share 0.2.4, bytecount 0.6.9, data-encoding 2.11.1, email_address 0.2.10, fancy-regex 0.20.2, fluent-uri 0.4.1, foldhash 0.2.0, getrandom 0.3.4, heck 0.5.0, jsonschema 0.64.1, jsonschema-regex 0.64.1, jsonschema-value 0.64.1, lock_api 0.4.14, micromap 0.3.0, num-cmp 0.1.0, once_cell 1.21.4, outref 0.5.2, parking_lot 0.12.5, parking_lot_core 0.9.12, r-efi 5.3.0, redox_syscall 0.5.18, ref-cast 1.0.27, ref-cast-impl 1.0.27, referencing 0.64.1, scopeguard 1.2.0, strum 0.28.0, strum_macros 0.28.0, unicode-general-category 1.1.0, uuid-simd 0.8.0, vsimd 0.8.0, wasip2 1.0.4+wasi-0.2.12, wit-bindgen 0.57.1, zerocopy 0.8.66 and zerocopy-derive 0.8.66. Licences are permissive (MIT, Apache-2.0, Zlib, Unicode-3.0, Unlicense, MIT-0). The real lock update re-measures the list; any difference is reported.
- **Not in any shipped dependency tree** (measured in the same scratch copy): `cargo tree -p timetravel-cli -e normal` and `-e normal,dev`, `cargo tree -p timetravel-bridge --target wasm32-unknown-unknown -e normal` and the same for `timetravel-viewer` list neither `jsonschema` nor `timetravel-conformance`. The contract's direct dependencies stay `serde` and `serde_json`. The engine's inverted `num-bigint@0.4` query still names only `num-rational`. Step 4 repeats these on the real tree.
- **Cold cache.** With a populated cargo cache `cargo test --offline --locked` works (measured: 4 tests, about 20 s cold build). With an empty cache even `--offline` fails because the registry index is missing, as it already does for today's dependencies. The one-time `cargo fetch --locked` for a cold cache is **documented, not scripted**: in the crate's own documentation and in the decision record. `scripts/setup-tools.sh` and `scripts/check.sh` are unchanged.
- **If this plan is rejected on the dependency**, plan B is a small in-repo validator for the keywords the schemas use; that would be a new plan.

## Placement and the unchanged checks

- `crates/timetravel-conformance` is `publish = false`, has an empty library and holds only integration tests, so `cargo build --workspace` does not compile the validator. `cargo test --workspace` (check.sh step 4) and `cargo clippy --workspace --all-targets` (step 2) do.
- Coverage (step 5) names its packages with `-p`, so the new crate is outside the 80% scope. Dependency confinement (step 3b) reads the contract's normal tree, the engine's inverted tree and `crates/*/src` for big-integer names; none changes.
- Test data: no committed fixture; every corpus document is generated at run time. The 3,000,000-byte cap and its 9,874-byte headroom are untouched.

## Decisions this plan makes

| # | Decision | Reason |
|---|---|---|
| D1 | A separate crate rather than a dev-dependency of the contract or engine | keeps the validator out of every crate the existing checks examine |
| D2 | Corpora are generated at run time from existing sources, with expectations computed from the decoder and the version table, not stored | the fixture cap and the runtime-case policy |
| D3 | A negative is used only where the schema can express it; the cases `docs/wire-reference.md` lists under "What the schemas cannot express" are listed as known gaps, not asserted | the schemas are documentation of the wire, not a second decoder |
| D4 | `scripts/differential.py` is committed, standard library only, and not part of `check.sh` | it needs an old build, so it runs at each stage's freeze |
| D5 | The decision record is an addendum in `docs/proposals/substrate-review.md` | that file already holds the Tier 1 and Tier 2 records |

## Steps (commits on `roadmap-0a-foundation`, in order)

- [x] **Step 1: runner and baseline.** Create the branch from `9162421`. Record the baseline: `cargo metadata --locked` package count, `cargo test -p timetravel-contract --locked --test vocabulary` green, and the shipped-tree queries above on the unchanged tree. Traces to: Testing Contract runner step.
- [x] **Step 2: the crate and the dependency (commit C1).** Add `crates/timetravel-conformance/{Cargo.toml,src/lib.rs}` (empty library, crate documentation including the cold-cache `cargo fetch --locked` instruction and how to run the checks) and the workspace member. Update `Cargo.lock` with `cargo fetch` (online, once). Compare the lock before and after: exactly the 40 entries above, no existing entry changed; report any difference. Repeat the tree checks on the real tree. Check: `cargo metadata --locked`, `cargo test -p timetravel-conformance --offline --locked` (zero tests), `cargo clippy -p timetravel-conformance --all-targets --locked -- -D warnings`. Traces to: F2 (dependency).
- [x] **Step 3: schema tests, written first (commit C2).** In `crates/timetravel-conformance/tests/`: `schemas_build.rs` (the 16 schemas are valid Draft-07 documents and compile with no network), `request_corpus.rs` and `outcome_corpus.rs` with a shared `support` module (the seeded generator, the corpus builders, the version table). Request schemas: positives are requests the decoder accepts whose operation and members exist at the schema's version; negatives are (a) an operation or member introduced after the version (`pulses` against `request-0.7`, `changes` against `request-0.6`, `locate` against `request-0.2`) and (b) seeded structural mutations the schema can express (wrong type, missing required member, unknown member, a value beyond a limit the schema states). Outcome schemas: positives are every answer and error produced for requests up to that version; negatives are result kinds introduced later (`pulses-result` against `outcome-0.7`). Invariants: every decoder-accepted request validates; every library answer validates; a schema stricter than the decoder is a defect; a gap listed in "What the schemas cannot express" is recorded, not failed. Traces to: F2.
- [x] **Step 4: mutation check.** Prove the tests can fail: temporarily weaken a copy of a schema in the test (remove a `required`, widen an enum) and see the matching test fail; record both results. Traces to: F2 (sensitivity).
- [x] **Step 5: the differential tool (commit C3).** `scripts/differential.py <old-binary> <new-binary> <requests> <seed>`: the seeded mutated-request comparison of the 2026-12-10 script, covering all twelve operations; the expected change in the supported-version list is derived by asking both binaries about an unsupported version rather than hard-coded; `--self-test` shows identical binaries give 0 differences and the seed is deterministic. Documented procedure for the temporary worktree. Check: identical binaries, 0 differences; `a54f9f4` against `9162421`, differences only in the supported-version list and the 0.8-named operations. Traces to: F4.
- [x] **Step 6: conformance skeleton and documents (commit C4).** The per-feature conformance checklist in the crate documentation (oracle model, literal tables, seeded property, run-time cross-surface cases, differential, schema validation, older-version gate tests); the decision record addendum in `docs/proposals/substrate-review.md` (the approved roadmap, the three tiers, the out-of-scope list, the runtime-case policy, the dependency approval). Traces to: F1, F3, F5.
- [x] **Step 7: targeted checks and offline verification.** `cargo fmt --all --check`; clippy for the new crate; the new tests; after `cargo fetch --locked`, `cargo test -p timetravel-conformance --offline --locked` and `cargo build --workspace --offline --locked`; the shipped-tree queries again. Record the results and the exact SHA in the intent record.
- [ ] **Step 8: advisory review before the freeze,** then the freeze, then one full run of `bash scripts/check.sh` on the frozen SHA (unchanged script, under `caffeinate` and a wall-clock limit). `check-recorded.sh` is not re-run: no viewer, bridge-source or lookup code changes, and the reason is recorded. Squash merge and push are separate approvals, followed by `check.sh` and `verify-clean-checkout.sh` on the exact squash SHA.

## Risks and how they are held

| Risk | Held by |
|---|---|
| A schema is stricter than the decoder | invariant tests; any such case is a finding reported, not hidden |
| A schema cannot express a rule | listed as a known gap (D3), never asserted |
| The new dependency appears in a shipped tree | tree checks before and after, on the real tree |
| A cold cache fails offline | documented `cargo fetch --locked`; verified with a populated cache |
| The validator crate releases often | exact pin; updates are deliberate and need approval |
| `check.sh` takes about 30 minutes | one run on the frozen SHA; the runtime is reported, not gated |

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
