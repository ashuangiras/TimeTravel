# Code Generation Plan — u1-walking-skeleton (Bolt 1)

## Summary

- Builds: the walking skeleton. A Rust workspace with the shared contract and decoder, the exact engine, the `timetravel` command line tool, the WebAssembly bridge, a basic Leptos viewer with zoom and tick selection, the local `scripts/check.sh`, and the first checkpoint evidence.
- Touches: a new Cargo workspace (`crates/`, `fixtures/`, `scripts/`, `measure/`, `docs/checkpoints/`), `rust-toolchain.toml`, `Cargo.toml`, `Cargo.lock`, `README.md` and two lines added to the existing `.gitignore`. Everything else that exists today is left as it is.
- Tests: about 120 tests as a planning figure (the acceptance criteria and the 80% floor are the gates), written before the behaviour for the engine and the contract and alongside each interaction for the viewer. They are unit and property tests, fixture-driven checks, the CLI runner's injected-failure tests, a cross-surface agreement check (library, command line, bridge and the compiled WebAssembly bridge in Node, run by `scripts/check.sh`) and the native tests of the viewer's logic. Checks that need a real browser page run in the manual checklist and the developer agent's browser session.

## Sources

- Design for this unit, in `../functional-design/` (`rules.md` BR1.1 to BR7.10, `entities.md`, `functional-spec.md`, `frontend-components.md`), `../nfr-requirements/`, `../nfr-design/` and `../infrastructure-design/`.
- The contract `../../../inception/contract-design/contract-summary.md`, the unit `../../../inception/units-generation/unit-of-work.md`, the Bolt plan `../../../inception/delivery-planning/bolt-plan.md` and the requirements.
- The Testing Contract (`aidlc engine testing-posture render`): methodology **custom**. For the engine and the contract, exact-value, range-boundary and cross-surface tests are written before the corresponding behaviour. For the browser viewer, tests and checks follow each interaction as it is built, including keyboard navigation and tick inspection. Strategy standard (five to eight tests per component and integration tests at key boundaries), plus the 80% line-coverage floor on the engine, `EngineApi`, the shared contract and the decoder.

## How the build is organised

B1 is one Bolt, one branch (`bolt-1-u1-walking-skeleton`) and one squash merge, with four internal checkpoints. Each checkpoint ends with `scripts/check.sh` as far as it exists and a commit on the branch. Nothing merges, and U2 does not start, until the owner approves the checkpoint at the end of the Bolt.

| Internal checkpoint | Delivers |
|---------------------|----------|
| 1 | The repository, the pinned toolchain, the workspace skeleton, the first `scripts/check.sh` |
| 2 | The contract, the decoder, the exact engine and the fixtures |
| 3 | The command line tool, the bridge and the cross-surface agreement check |
| 4 | The viewer, the measurement tools, the browser checks, the evidence and the demonstration |

## Layout decided in this plan

These choices were left to Code Generation by the NFR Design and Infrastructure Design. They are in the plan so the owner can change them before anything is built.

| Piece | Choice |
|-------|--------|
| Crates (Cargo packages) | `timetravel-contract` (the contract, limits and shared decoder), `timetravel-engine` (exact arithmetic, timeline, range resolver, grid generator and `EngineApi`; depends on the contract crate, never the reverse), `timetravel-cli` (the CLI runner library, the `timetravel` program and a test-only helper), `timetravel-bridge` (the WebAssembly text entry, its own module), `timetravel-viewer-core` (the viewer's logic in plain Rust, tested natively), `timetravel-viewer` (the Leptos user interface on Canvas 2D) and `timetravel-measure` (the native timing program). |
| Unsafe code | The contract and engine crates carry `#![forbid(unsafe_code)]`. The other crates avoid `unsafe`. |
| Coverage scope | The report filter keeps the contract and engine crates only. |
| Fixtures | `fixtures/grid/` (request and result pairs, one file each) and `fixtures/raw/` (raw text or byte inputs with the expected error, including the two limit regressions). |
| Scripts | `scripts/check.sh`, `scripts/setup-tools.sh` and `scripts/tool-versions.env` (the one place that records the tool versions; both scripts read it). |
| Measurement | The native timing program lives in `timetravel-measure`; the browser measurement page and the frame-rate script live in `measure/`. |
| Evidence | `docs/checkpoints/b1-u1-walking-skeleton.md` (the short summary, in the squash commit) and the full report in this unit's record folder. |
| README | A short `README.md` with the prerequisites and one command each to set up, run the checks, run the tool and serve the viewer. U8 completes the documentation. |

## Decisions for the owner to confirm with this plan

1. **Viewer DOM-level checks.** No browser-automation tool is added. Native tests cover the viewer's logic. The checks that need a real page (markup shown literally, console written only by the guard, the draw count, the guard against a failed bridge) are run by the developer agent in its browser session at the checkpoint and recorded, as the manual checklist already requires.
2. **Node as a test runner (decided by the owner).** Node, already installed on this Mac, is recorded in the dependency map as a local test runner for automated WebAssembly parity. The agreement check loads the compiled bridge module, built for Node, and compares its output with the library's and the command line tool's, and `scripts/check.sh` runs it. The manual browser walkthrough separately verifies zoom and selection at frames 4,000 and 4,800.
3. **Initial commit.** Step 1 makes the first commit on `main` as you decided (framework files, the records of completed stages, ignore entries) and shows you the reviewed list of staged files. `.vscode/settings.json` is reviewed for machine-specific content before it is staged.
4. **The four NFR Design proposals stay pending** until the B1 checkpoint: the bridge as its own WebAssembly module, the latched-failure wording (proposed: "The engine failed. Reload the page to try again."), the draw-count attribute (test and measurement build only) and the test-only helper program that checks the real standard error. The steps below build them as proposed and are adjusted if you decide otherwise at the checkpoint.

## Steps

### Internal checkpoint 1: repository, toolchain, workspace, check script

- [x] **Step 1. Establish `main`.** Add `target/` and `dist/` to `.gitignore` outside the block AI-DLC manages. Stage the framework files, the records of completed stages and `.gitignore`. Review the staged list and unstage anything local or machine-specific, such as scratch output, session or engine state, editor settings holding personal choices, operating-system files and anything that looks like a credential. Show the reviewed list. Create the initial commit on `main`, then create the branch `bolt-1-u1-walking-skeleton`. (Infrastructure Design Q3; NFR9.3.)
- [x] **Step 2. Pin the toolchain and write the setup command.** Create `rust-toolchain.toml` (Rust 1.93.1, the components `rustfmt`, `clippy` and `llvm-tools-preview`, the target `wasm32-unknown-unknown`), `scripts/tool-versions.env` and `scripts/setup-tools.sh`. The setup command installs the pinned toolchain explicitly and the Cargo tools at verified, compatible versions. Install `llvm-tools-preview` and `cargo-llvm-cov` now (Q2 of NFR Requirements); the WebAssembly target and `wasm-bindgen` at checkpoint 3 and Trunk at checkpoint 4. Record each version actually installed. (NFR7.1, NFR7.3, NFR8.1, NFR9.1, NFR9.2.)
- [x] **Step 3. Create the workspace skeleton.** Root `Cargo.toml` with workspace lints (clippy warnings denied), the crates listed above as empty libraries or programs, the `forbid(unsafe_code)` attribute in the contract and engine crates, and the committed `Cargo.lock` once the first dependency exists. (NFR10.6, NFR8.2.)
- [x] **Step 4. Make the test runner ready.** Confirm that the exact unit-scoped commands recorded in `unit-test-instructions.md` run on the empty workspace (zero tests, success). (Testing Contract: runner ready before the first test.)
- [x] **Step 5. Write `scripts/check.sh`, staged.** Steps 0 (environment for this checkpoint), 1 (format) and 2 (lint) and 3 (build) now; steps 4 (tests) and 5 (coverage, 80% on the contract and engine scope) are switched on when the first engine tests exist. It stops at the first failure and names the failed step. Demonstrate it passing on the skeleton and failing, with the step named, on a deliberate formatting error that is then reverted. (NFR8.2, NFR8.3, NFR8.6.)

### Internal checkpoint 2: the contract, the decoder and the exact engine (tests first)

- [x] **Step 6. Exact arithmetic.** Tests first, then `ExactFraction` (checked 128-bit numerator and denominator in lowest terms, positive denominator, add, subtract, multiply, divide, compare, floor, ceiling) and `FramePosition` (a whole frame plus a remainder fraction), including the `2^127 − 1` bound tested directly at this layer and the "nearest frame, halves to the later frame" rule for `nearestFrame`, with the examples 82,687.5 → 82,688 and 24,000/7 → 3,429. Overflow is an error value, never a wrap or a panic. (BR2.3, BR4.1, NFR1.1, NFR1.2, NFR1.5.)
- [x] **Step 7. Timeline.** Tests first, then `Timeline` and `BeatGroup` for the one supported meter (4/4, grouping 1+1+1+1) with the beat length computed exactly from tempo, counted note and sample rate, so that 120 quarter-note BPM at 48 kHz gives 24,000 frames per beat and 96,000 per bar. (BR2.2.)
- [x] **Step 8. Range resolver.** Tests first, then `Bar`, `BarRange` and `BeatSpan`: ceiling of the start and the end gives the half-open frame range; the 128 BPM, 44.1 kHz boundary 82,687.5 is the adjacent-range example (bar 1 is frames 0 to 82,687, bar 2 starts at 82,688). (BR3.1, BR3.2.)
- [x] **Step 9. Grid generator.** Tests first, then `Division` and `GridPosition`: ticks are part boundaries inside a beat span, counting its start and not its end, merged by exact position so that shared positions list every reaching division in ascending order (12,000 → 2, 4, 6; 8,000 and 16,000 → 3, 6; 6,000 and 18,000 → 4; beat starts → all), and `UnavailableSpan` for a division finer than one frame (component-level, verified on the generator). (BR4.1 to BR4.5, BR2.4.)
- [x] **Step 10. Contract and shared decoder.** Tests first, with raw-input cases, then `ContractVersion` (`"0.1"`), `GridRequest`, `GridResult`, `ContractError`, the limits and the decoder in the contract's order: size, UTF-8, JSON including repeated keys, version (`"99"` is `invalid-field`, `"99.0"` is `unsupported-version`), unknown fields, field shape, integer token spelling (`1.0` and `1e0` fail with `whole-number`) and large integers kept as text until the limit check (`99999999999999999999999` in `sampleRate` gives `limit-exceeded`). `serde` and `serde_json` sit only here. (BR1.1 to BR1.5, BR6.1, NFR10.7, NFR10.8, NFR10.16.)
- [x] **Step 11. `EngineApi`.** Tests first, then the typed entry and the decoded entry through one path: the step 5b limits on the supplied text (tempo digits, then the 64-entry divisions count), recognition of the two supported cases before any timeline arithmetic, `not-yet-supported` for everything else, translation in both directions, the optional `frameRounding: "nearest"`, and the mapping of a supplied boundary error to `unrepresentable-value`. (BR1.6, BR1.7, BR2.1, BR4.6, BR5.1.)
- [x] **Step 12. Fixtures.** Write the success fixtures (the one-bar request with divisions 5 and 6, and the two-bar request with divisions 2 to 6, each also with `frameRounding`) and the raw-input cases (empty input, invalid UTF-8, invalid JSON, a repeated key, a wrong type, an unknown field, `"99"` and `"99.0"`, `1.0` and `1e0`, the large integer, the oversized input generated by the test, and the two limit regressions `0000000120` and 65 division entries reducing to {5, 6}). The regressions are raw-input cases, never grid fixtures. A library test runs them all. Switch on `scripts/check.sh` steps 4 and 5 and confirm coverage of at least 80% on the scope. (BR5.5, NFR10.11, NFR8.1.)

### Internal checkpoint 3: command line tool, bridge and agreement

- [x] **Step 13. CLI runner.** Tests first. The runner is a library function taking its reader, its two writers and the engine call; it owns the panic catch and the silent hook for the call, builds the whole result before writing, enforces the byte cap while reading, and returns 0, 1 or 2. Tests inject a failing reader, a panicking engine call, a failing standard-output writer (before and after a partial write) and a failing standard-error writer, and check one error line, the exit code and the stated partial-write exception. A test-only helper program, built only for the test target, checks that the real standard error holds only the structured error and no default panic text. Then the `timetravel` program, a few lines that build the real streams and call the runner. (BR5.2, NFR10.3, NFR10.4, NFR10.7.)
- [x] **Step 14. WebAssembly target and bridge.** Install the `wasm32-unknown-unknown` target and the `wasm-bindgen` tool at the verified versions and record them. The bridge is its own module with one text entry that measures the UTF-8 byte length, calls the decoder and `EngineApi`, and returns the result or error text, and reports a failed start. Native tests cover malformed JSON, the invalid-field cases and the byte cap through the bridge's text entry; invalid UTF-8 is tested at the decoder and the command line tool because the U1 bridge takes text only. (BR5.3, NFR10.7, NFR10.8.)
- [x] **Step 15. Cross-surface agreement.** An automated check feeds the one-bar request and each error case to the library, the `timetravel` program and the bridge's text entry and compares the output text byte for byte. The same check also builds the bridge for Node and runs the compiled WebAssembly module, comparing its output with the library's and the command line tool's (Node is recorded in the dependency map as a local test runner). `scripts/check.sh` runs this agreement check from checkpoint 3: the environment step also requires Node from then on. Switch the new tests into `scripts/check.sh`. (BR5.4, NFR2.1, NFR10.1.)

### Internal checkpoint 4: viewer, measurements, evidence

- [x] **Step 16. Viewer logic, tested as it is built.** In `timetravel-viewer-core`, each interaction gets its tests first or with it, then its behaviour: `SettingsDraft` and the request it builds (the digits-only rule for Start bar, Bars to show and Sample rate, everything else left to the engine), `Submission` numbering with the newest-only rule and the settings-problem supersede rule, `DisplayedGrid` and the fixed `Row` set (divisions 2 to 6), the changed-request rule (selection cleared, tick focus reset, viewport back to Fit range, browser focus unmoved), `Message` text (message first, code second, plain text), the latched bridge-failure state, `Viewport` zoom in, zoom out and fit with exact offsets from the origin and the clamps (three Zoom in presses reach the first beat), `TickFocus` and `Selection` with Left, Right, Up, Down and Enter (including selecting frames 4,000 and 4,800 independently) and click hit testing (nearest within 8 px, earlier tick on a tie), and the inspector readout of frame, exact position and elapsed time. (BR6.1, BR7.1 to BR7.10, NFR1.3, NFR6.1, NFR10.10, NFR10.12, NFR10.13.)
- [x] **Step 17. Viewer interface.** Install Trunk at the verified version and record it. In `timetravel-viewer`, the Leptos application: the settings bar with the pre-filled values and Update grid, the status line, the Canvas 2D timeline with the pinned ruler, rows 1/2 to 1/6, ticks at one horizontal position on every row that reaches them, the focus bracket and the `[X]` marker, the Zoom in, Zoom out and Fit range controls, one Tab stop on the timeline with the keyboard model, click selection, and the inspector as real text. Engine and error text is only ever text content or drawn text. The bridge is called through the guard (a replaceable seam; a failed start or trapped call becomes an `internal-failure` error, keeps the grid and selection, and latches until reload). Interactive elements carry `data-testid` attributes. The draw-count attribute exists only in the test and measurement build, behind a build option that is off by default. `Trunk.toml` sets the serve address to `127.0.0.1`. (US7.1 to US7.4, NFR10.9, NFR10.12, NFR7.2, NFR7.4, NFR6.1.)
- [x] **Step 18. Check script, build and shipped-output check.** Add the viewer build to `scripts/check.sh` step 3 and a check that the shipped output does not contain the draw-count attribute. Run the whole script. (NFR8.3, NFR8.1.)
- [x] **Step 19. Measurement tools.** The native timing program in `timetravel-measure` (warm-up discarded, measured runs, p50 and p95, the text-in and text-out path), the browser measurement page in `measure/` (initializes the bridge module once, records start-up separately, runs the same loop, converts the result), and the frame-rate script for the three Zoom in presses using the draw count of the measurement build. All three print the fixed report layout. They are not part of `scripts/check.sh`. (NFR3.1 to NFR3.5, NFR3.8, NFR4.1, NFR4.2.)
- [x] **Step 20. Browser checks and measurements.** The developer agent serves the viewer, runs the manual checklist and the DOM-level checks in the browsers it can reach (Chrome, Firefox and Safari are installed), records each version, marks any it cannot reach as **unverified**, takes the measurements, and notes any missed target with a proposed fix. The owner covers any check that needs their MacBook. (NFR5.1, NFR5.2, NFR5.3, NFR6.1.)
- [x] **Step 21. Documentation, evidence and summary.** `README.md`, the short summary in `docs/checkpoints/b1-u1-walking-skeleton.md`, the full evidence in this unit's record (checks run, acceptance pass or fail lines, measurements, versions, unverified items, the four pending proposals), `code-summary.md`, `source-manifest.json` and the traceability file. (NFR3.8, NFR5.3, NFR8.5.)
- [ ] **Step 22. End-to-end demonstration.** Run `scripts/check.sh` from the start and show the one-bar request agreeing across the library, the command line tool and the bridge, the viewer zooming to the first beat, and frames 4,000 and 4,800 selected independently by click and by keyboard, with the coverage figure and its scope. Then stop: the owner approves the checkpoint and the verification command before the merge or U2.

## Traceability: first-slice acceptance criteria

| Acceptance criterion | Steps |
|----------------------|-------|
| AC1.1.1, AC2.1.1, AC3.1.1, AC4.1.1 (one-bar request: range, ticks and exact positions) | 6, 7, 8, 9, 11, 12 |
| AC5.1.1 (the library answers the one-bar request) | 10, 11, 12 |
| AC6.1.1 (the command line tool) | 13, 15 |
| AC6.2.1 (the three surfaces agree) | 14, 15 |
| AC7.1.1 (viewer opens, Update grid shows two bars) | 16, 17 |
| AC7.2.1 (ruler, rows 1/2 to 1/6, shared tick at 12,000) | 9, 16, 17 |
| AC7.3.1 (zoom to the first beat; both ticks selectable) | 16, 17 |
| AC7.4.1 (the 1/6 tick then the 1/5 tick report frames 4,000 and 4,800) | 16, 17, 20 |

## Not in this plan

The full validation of values, the full CLI and bridge error paths, the complete fixtures and tested ranges, pointer pan and zoom, density bands, Add and Remove row, the full keyboard set, the documented clean-checkout run and recorded-response mode belong to U2 to U8. No hosted pipeline is built. Nothing is deployed.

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
