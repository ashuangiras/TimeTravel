# Code Generation Plan — u8-local-delivery (Bolt 7)

## Summary

- Builds: the local delivery of TimeTravel as documents and one check: the README rewritten as **one top-to-bottom delivery path** with marked command blocks, the delivery check `scripts/verify-clean-checkout.sh` (a fresh clone of an exact commit: tool and Cargo-configuration check, README parity, setup, build, the AC6.1.1 command line run, the viewer build, serve and a browser smoke, with a plain-text report), the browser smoke `measure/delivery-smoke.mjs`, the browser record `docs/browser-support.md`, and the evidence of two full runs (the candidate commit and the merged `main` commit). **No product behaviour changes.**
- Touches: `README.md`; new `scripts/verify-clean-checkout.sh`, `scripts/test-verify-clean-checkout.sh`, `measure/delivery-smoke.mjs` and its Node test; new `docs/browser-support.md` and `docs/checkpoints/b7-u8-local-delivery.md`. **Unchanged:** `scripts/check.sh`, `scripts/tool-versions.env`, `scripts/setup-tools.sh`, `rust-toolchain.toml`, `Trunk.toml`, every crate and every other `measure/` file.
- Tests: about 12 shell tests for the script's own behaviour (run from a scratch repository, not from `check.sh`), about 6 Node tests for the smoke's request and storage classification, the full delivery run on the candidate commit, and a re-run of the 60 FPS measurement. The acceptance criterion (AC6.1.5), the NFR requirements and the owner's details are the gates; test counts are planning figures.

## Sources

- Design for this unit: `../nfr-requirements/` (`security-requirements.md` NFR9.1, NFR9.2, NFR10.1 to NFR10.3; `tech-stack-decisions.md` NFR5.1, NFR5.2, NFR6.1, NFR7.1 to NFR7.4, NFR8.1, NFR8.2), `../nfr-design/` (`security-design.md` with "Details settled after the independent review") and `../infrastructure-design/` (`infrastructure-specification.md`, `monitoring-design.md`, `cicd-pipeline.md` with its "Details settled after the independent review"). Functional Design did not run (no business logic), so there is no `functional-spec` for this unit.
- The unit `../../../inception/units-generation/unit-of-work.md` (U8: kind `packaging`, size S) and AC6.1.1, AC6.1.5 in `../../../inception/user-stories/stories.md`; the Bolt plan `../../../inception/delivery-planning/bolt-plan.md` (B7).
- The Testing Contract (`aidlc engine testing-posture render`, below): methodology **custom**; the engine and contract tests-first rule does not apply (no engine or contract change); the delivery script's own tests are written first because they are testable without a browser; strategy standard plus the 80% line-coverage floor, scoped to the engine (unchanged by this unit).
- The project notes carried into this plan (`project.md` Corrections, notably the B6 approval note): `check.sh` stays the registered command and its five-minute aim is kept; unverified items stay unverified; stop at the Bolt checkpoint and merge nothing until the owner approves.
- The owner's details: README parity is checked against the exact commit being verified; downloads allowed are recorded apart from downloads that occurred; a run with an omitted step reports success only for the steps it ran; the B7 candidate and merged `main` evidence must both be **full runs**; the script edits no tracked file; the same-origin dev-server connection (if any) is listed apart; the harness reports which requests and storage surfaces it actually observed; setup runs as documented (it needs the network).

## How the build is organised

B7 is one Bolt on one short-lived branch, `bolt-7-u8-local-delivery`, from `main` at `030b009`, with one squash merge. Nothing merges until the owner approves the Bolt checkpoint; U7 (deferred) is reopened only after B7 is approved, merged and verified.

| Internal checkpoint | Delivers |
|---------------------|----------|
| 1 | The branch; the script's tests written first against a stub that fails every case |
| 2 | The README delivery path and the marked blocks; the script implemented until its tests pass; the smoke and its Node tests |
| 3 | `check.sh` unchanged and passing; the candidate commit; the full delivery run on it; the 60 FPS re-run |
| 4 | The browser record, the checkpoint evidence and the short summary |

## Layout decided in this plan

| Piece | Choice |
|-------|--------|
| The script | `scripts/verify-clean-checkout.sh [--skip-setup] [--skip-browser] [--repo <path>] [<commit>]`, bash, no new dependency. Ten timed steps in the order of the NFR Design: 1 environment (versions, Cargo configuration, free disk, system tools), 2 clone, 3 README parity (against the clone's README), 4 setup, 5 build, 6 command line run, 7 viewer build, 8 serve, 9 browser smoke, 10 cleanup. Exit 0 (pass, or "passed with omitted step: <name>"), 1 (failed), 2 (usage), 3 (not a pass: a step could not run). A summary with **Full run: yes/no**. |
| The command list | One explicit list in the script (`setup`, `build`, `cli-run`, `viewer-build`, `serve`); each command must appear **as a whole line, verbatim,** in exactly one marked block `<!-- delivery-step: <name> -->` + fenced `bash` block of the clone's README, and every marked block must be in the list; a block holds exactly one command line; a repeated name fails. The script never runs text read from the README. |
| The commands | `setup` = `scripts/setup-tools.sh`; `build` = `cargo build --workspace --locked`; `cli-run` = the README's AC6.1.1 command (`cargo run -q -p timetravel-cli --bin timetravel` with the request on standard input); `viewer-build` = `trunk build --release --offline --locked`; `serve` = `trunk serve --offline` on `127.0.0.1:8080`. |
| Process rules | The server is launched from a job-control subshell so it leads its own process group; the pid and group are recorded and cleanup signals that group only (no kill by name); the port check covers any listener on 8080 (`lsof`); after the answer the listener's pid must belong to the recorded group; the smoke records and kills its own Chrome; `trap` on exit and interrupt. Hang guards (default 900 s each, overridable by environment variable) on setup, build, the serve wait and the smoke. |
| Names | The clone is `target/verify-clean-checkout/<commit>-<UTC timestamp>/work` and the report `target/verify-clean-checkout/<commit>-<UTC timestamp>.txt`; a successful run removes its clone, a failed one keeps it and prints its path; kept clones are removed by hand. Step 1 requires 15 GB free (overridable). |
| The report | Commit, date, machine and macOS version; tool versions before and after setup and Chrome's version; the Cargo-configuration check and the reuse of tools and cache; **setup ran or skipped; downloads allowed and downloads that occurred** for each step (read from the logs of setup, build, the command line run, the viewer build and serve); whether the script and smoke file equal the clone's copies (checksums); which build the smoke ran against; each step's result and time; the AC6.1.1 values; what the smoke observed; Full run; the final result line. |
| The smoke | `measure/delivery-smoke.mjs` (Node 22 or later), run from the clone with the clone's `measure/cdp.mjs`: opens the viewer empty; presses Update grid and requires the default grid; requires an empty console (page and worker); lists the page's and the worker's requests (each to `127.0.0.1` and for a viewer file, a same-origin dev-server connection listed apart); checks no storage area is used; reports which requests and storage surfaces it actually observed (a worker request or storage surface it could not observe is "not observed", and the step is **not run** for that part). Pure classification functions are exported and unit-tested with `node --test`. |
| The script's tests | `scripts/test-verify-clean-checkout.sh`, run by hand and at the checkpoint, **not from `check.sh`**. The script's `--repo <path>` lets a test build a tiny scratch git repository under `target/` (a README with marked blocks, a command list, stub tools) and check: a changed README command fails at step 3 naming it; a marked block not in the list fails; a block name used twice fails; a block with two command lines fails; `--skip-setup` and `--skip-browser` end with "passed with omitted step"; a missing Chrome (an environment variable pointing to nothing) is "not run" with exit 3; an occupied port 8080 fails before anything starts; the server group is gone after a run; the working tree is unchanged; an unknown option is exit 2; the report file name differs between two runs. |
| The README | One top-to-bottom delivery path: prerequisites (including system tools, Node 22 for the smoke, Chrome for the smoke only, network for setup, free disk), set up, build, run the command line tool, build and serve the viewer, verify (`scripts/check.sh` and the delivery check), with the five marked blocks; the long reference material (the checks in detail, the measurements, the keyboard guide) moves below under "Reference" unchanged; the two stale statements are corrected; a link to `docs/browser-support.md`. |
| The browser record | `docs/browser-support.md`: one entry per browser run with the commit, version, run mode, date and the checks actually run (headless Chrome from the delivery run and `measure/browser-checks.mjs` on the candidate; the earlier Firefox 160.0 B1 and B2 runs, 23 of 26 with 3 not run; Safari 27.2 installed and not run); Firefox for the B5 and B6 features, Safari, VoiceOver and other screen readers, normal windows and the 164-frame walkthrough marked **unverified**. Written by hand from the reports. |
| 60 FPS | One re-run of `node measure/frame-rate.mjs` on the candidate build at the checkpoint (a measured target, not a gate; a headless-Chrome measurement the reviewer did not reproduce), reported beside the B6 figures, because the Bolt plan's B7 Definition of Done asks for it. |
| Data | No committed test data is added; the script's tests build their scratch repository at run time. |

## Review notes built in

From the design reviews (all resolved in the design and carried here): clone before README parity so parity is judged on the verified commit; setup runs from the clone and needs the network (rustup contacts the distribution server even when the toolchain is installed); omitted step versus not-run versus failed are distinct results with exit statuses 0, 1 and 3; hang guards stop a stuck step and are not performance gates; the port check covers any listener on 8080; the server that answers must be the one this run started; only the process group this run started is stopped; `Trunk.toml` sets `no_autoreload = true`, so no live-reload connection is expected and none is assumed; the candidate run verifies the final code commit, the squash commit on `main` is a different commit and the merged `main` run is the evidence of what ships; if the post-merge run is not a full pass, `main` is not accepted.

## Decisions for the owner to confirm with this plan

1. **The script's tests** live in `scripts/test-verify-clean-checkout.sh`, run by hand and at the checkpoint and not from `check.sh` (so `check.sh` and its five-minute aim are untouched), using a `--repo <path>` option of the script.
2. **The commands:** `build` is `cargo build --workspace --locked` and `viewer-build` is `trunk build --release --offline --locked`; the smoke runs against Trunk's own debug build served by `trunk serve --offline`, and the report names the build used.
3. **The README restructure:** the delivery path moves to the top as one path with marked blocks and the existing reference material moves below unchanged; no other README text changes except the two stale statements.
4. **A 15 GB free-disk minimum** in step 1 (a fresh clone's build needs about 11 GB), overridable.
5. **The 60 FPS re-run** on the candidate build at the checkpoint, as the Bolt plan's B7 Definition of Done asks; say at the checkpoint if you prefer to waive it.
6. **Test counts are a planning figure;** the gates are AC6.1.5, the NFR requirements and the two full delivery runs.

## Assumptions

- `scripts/setup-tools.sh` exits 0 and installs nothing when the pinned tools are present, but needs the network (confirmed by the independent review); in the delivery run it is run as documented and the report records that it ran. [IDS]
- `lsof`, `curl`, `shasum`, `ps` and `df` are present on macOS; the script's step 1 prints them and fails if one is missing. [IDS]
- The smoke can observe worker requests through `cdp.mjs` (it auto-attaches to workers, as `browser-checks.mjs` X1 uses it); if a surface cannot be observed it is reported as not observed. [NDS]
- The first run of the real delivery check on this machine reveals any difference in the exact output of the AC6.1.1 command (the field names for the 4,800 and 4,000 ticks); the parser is written against the README's recorded result and adjusted in the first run. [IDS]

## Steps

### Internal checkpoint 1: branch and the tests first

- [x] **Step 1. Branch and baseline.** Create `bolt-7-u8-local-delivery` from `main` at `030b009`; record the baseline as the post-merge `bash scripts/check.sh` result on `main` (PASSED, 7 min 20 s, one run with other work on the machine); do not re-run it here (it is run on the candidate in Step 8). (Infrastructure Design procedure step 1; NFR8.1.)
- [x] **Step 2. The script's tests against a stub.** Add `scripts/verify-clean-checkout.sh` as a stub that exits 2 for every case, and write `scripts/test-verify-clean-checkout.sh` with every case of the "script's tests" row above (changed README command, block not in the list, repeated name, two commands in a block, both omit options, missing Chrome, occupied port, server group gone, working tree unchanged, unknown option, distinct report names); run them: they fail on behaviour and run. Commit the red tests. (NFR7.4, NFR10.2, NFR10.3, NFR8.2.)

### Internal checkpoint 2: the README, the script and the smoke

- [x] **Step 3. The README delivery path.** Rewrite `README.md` as the one delivery path with the five marked blocks (`setup`, `build`, `cli-run`, `viewer-build`, `serve`), the prerequisites (system tools, Node 20 and Node 22 for the smoke, Chrome for the smoke only, network for setup, free disk), the verify step naming `scripts/check.sh` and `scripts/verify-clean-checkout.sh`, a link to `docs/browser-support.md`, the reference material moved below unchanged, and the two stale statements corrected. (NFR7.1, NFR7.4, NFR5.2, NFR9.1.)
- [x] **Step 4. The smoke and its tests first.** Write `measure/delivery-smoke.test.mjs` (the classification of requests: a viewer asset, a non-local request, a same-origin dev-server connection; the storage inspection result including "not observed"; the empty-state and default-grid decisions on supplied page facts), then `measure/delivery-smoke.mjs` until they pass; the file runs only when executed directly. (NFR9.2, NFR5.2.)
- [x] **Step 5. Implement the delivery check.** Fill `scripts/verify-clean-checkout.sh` step by step (environment, clone, parity, setup, build, command line run with the `node` parse of the result line, viewer build, serve with the process-group rules, the smoke, cleanup, the report and the summary) until the Step 2 tests pass; the script's own copy and the smoke are compared with the clone's by checksum. (NFR7.1 to NFR7.4, NFR8.2, NFR9.1, NFR9.2, NFR10.1 to NFR10.3.)

### Internal checkpoint 3: checks, the candidate and the full run

- [x] **Step 6. Format, lint, the script's tests and `check.sh`.** Run `bash scripts/test-verify-clean-checkout.sh`, `node --test measure/delivery-smoke.test.mjs` and `bash scripts/check.sh` (it must pass with its steps unchanged; record its times against the aims); confirm `git diff` shows `scripts/check.sh` and `scripts/tool-versions.env` unchanged. Commit the code as the **candidate commit**. (NFR8.1.)
- [x] **Step 7. The full delivery run on the candidate commit.** From a clean working tree at the candidate commit run `scripts/verify-clean-checkout.sh <candidate commit>` with no omit option; the report must say **Full run: yes**; keep the report path. (NFR7.2, NFR10.1 to NFR10.3, AC6.1.5.)
- [x] **Step 8. The 60 FPS re-run.** Run `node measure/frame-rate.mjs` once on the candidate build and `node measure/browser-checks.mjs` for the accessibility list; record the Chrome version and run mode; report beside the B6 figures as a headless-Chrome measurement the reviewer did not reproduce. (NFR5.1, NFR6.1; the Bolt plan's B7 Definition of Done.)

### Internal checkpoint 4: records

- [x] **Step 9. The browser record.** Write `docs/browser-support.md` from the reports and the earlier checkpoint evidence (headless Chrome with its commit, version, mode, date and checks run; Firefox 160.0 B1 and B2; Safari 27.2 not run; the unverified items), and print `git diff --name-only <candidate>..HEAD` showing the later commits touch only documents. (NFR5.1, NFR6.1.)
- [x] **Step 10. Evidence.** Write `checkpoint-evidence.md` in the unit record and the short summary `docs/checkpoints/b7-u8-local-delivery.md` (the candidate run's report excerpts; the script's test results; `check.sh` times; the 60 FPS figures; the files changed; the unverified list; the plan for the post-merge run on `main`, with the rule that a post-merge run that is not a full pass means `main` is not accepted). (NFR8.2.)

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
