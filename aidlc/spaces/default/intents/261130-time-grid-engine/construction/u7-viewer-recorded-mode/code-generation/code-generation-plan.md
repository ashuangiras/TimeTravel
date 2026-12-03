# Code Generation Plan — u7-viewer-recorded-mode (Bolt 8)

## Summary

- Builds: the viewer's **recorded-response mode** as a developer-only, separately built variant. A Cargo feature `recorded` builds a second viewer (page `index-recorded.html`) that **opens in live mode** and turns on recorded mode only when the address carries `?recorded`. In recorded mode every request the viewer builds is looked up by U4's exact-key lookup and answered through the same request gate one frame later; hits return the stored result unchanged, misses fail with recorded wording (per request kind), and **no engine, worker or engine module is ever requested**. A banner names the grid's source fixtures, the inspector names the fixture of the selected tick, and a build-time rule restricts fixture names. The shipped viewer carries none of it, proved by a marker check in `check.sh`.
- Also builds the tools and checks around it: `measure/make-fixture.mjs` (a fixture from a request through the built command line tool), `measure/recorded-checks.mjs` (the Chrome checks), `measure/contrast.mjs` (the contrast helper shared with `browser-checks.mjs`), `scripts/check-shipped-markers.sh`, `scripts/check-recorded.sh` (the separate Bolt 8 checkpoint command), two pin fixtures in `fixtures/viewer/`, a README section, and the B8 evidence.
- Touches: `crates/timetravel-viewer-core/` (feature `recorded`; the miss answer and handlers, `used`, tile and selection sources, text builders, the inspector source line; a read-model accessor), `crates/timetravel-viewer/` (feature, `build.rs`, `src/name_rule.rs`, `src/recorded.rs`, `scheduler.rs`, `app.rs`, `index-recorded.html`, `style.css`), `fixtures/viewer/` (new), `measure/` (new and small refactors of `delivery-smoke.mjs`, `browser-checks.mjs`), `scripts/check.sh` (one marker-check call), new `scripts/check-shipped-markers.sh` and `scripts/check-recorded.sh`, `README.md` (a section with no delivery-step marker), `docs/`. **Unchanged:** the engine, the bridge, the worker and the live request path; `crates/timetravel-contract/src/recorded.rs` and `encode.rs`; `Trunk.toml`; `scripts/tool-versions.env`; `scripts/setup-tools.sh`; `scripts/verify-clean-checkout.sh`; U4's tests and `fixtures/grid/`.
- Tests: about 120 new native tests (feature `recorded`), about 40 Node tests, about 40 Chrome checks and about 10 shell cases, plus the unchanged `check.sh`, the 96 shipped-viewer Chrome checks, the five frame-rate workloads and the full delivery runs. The acceptance criteria (AC6.3.1, AC6.3.2), the NFR requirements and the owner's decisions are the gates; counts are planning figures.

## Sources

- Design for this unit: `../functional-design/functional-spec.md` (the source of truth: rules M, L, D, X, S, B, I, V, P, scenarios 1 to 16 and 10b, assumptions A1 to A18) and `frontend-components.md`; `../nfr-requirements/` (`performance-requirements.md`, `security-requirements.md`, `tech-stack-decisions.md`); `../nfr-design/` (`performance-design.md` P1 to P5, `security-design.md` S1 to S11, `logical-components.md`); `../infrastructure-design/` (`infrastructure-specification.md`, `monitoring-design.md`, `cicd-pipeline.md`). U7 is a `ui` unit, so Functional Design wrote no `rules.md`; the functional spec carries its rules.
- The unit `../../../inception/units-generation/unit-of-work.md` (U7: kind `ui`, size S, a should-have), AC6.3.1 and AC6.3.2 in `../../../inception/user-stories/stories.md`, and the Bolt plan `../../../inception/delivery-planning/bolt-plan.md` (B8).
- The Testing Contract (`aidlc engine testing-posture render`, below): methodology **custom**; the viewer's tests and checks follow each interaction as it is built, and the pure logic of this unit is written test-first because it is testable natively; strategy standard plus the 80% line-coverage floor, scoped to the engine (unchanged).
- The project notes carried into this plan (`project.md` Corrections, B6 and B7): `check.sh` stays the registered command and its five-minute aim is kept (and is not claimed to cover U7's feature-gated tests); the 34 ms, 100 ms and 60 FPS targets are measured, not gates; every browser step and every measurement run has a limit; evidence runs are full runs; unverified items stay unverified; stop at the Bolt checkpoint and merge nothing until the owner approves.
- The owner's decisions (2026-12-03): exact-key lookup for every request, planner and stored response unchanged; per-kind misses with recorded wording and the exact unmatched request logged once (`console.info`); pin and membership misses preserve existing evidence and are tested apart; multi-fixture provenance (banner: initial fixture and "Also from"; inspector: the fixture the selected tick was chosen from, kept after eviction and after a missed Update; "Also from" are the fixtures used since the grid's last successful update); a separate `recorded` build that opens live and turns recorded mode on with `?recorded`; hits and misses through the same gate one frame later with no engine started; `scripts/check-recorded.sh` as a separate checkpoint command with a ten-minute aim (coverage time apart and full elapsed time reported); the 96 shipped-viewer Chrome checks stay separate; fixture names 1 to 80 characters of `a` to `z`, `0` to `9`, `-` (a leading hyphen allowed); `measure/make-fixture.mjs`; the README section serving the build at `127.0.0.1:8081` with `/` live and `/?recorded` recorded; **the first live request on the plain address waits for the bridge loader, with a delayed-loader and a failed-loader test**; the post-merge verification runs `check.sh`, `check-recorded.sh` and the full no-omit delivery check on the exact merged `main` commit.

## How the build is organised

B8 is one Bolt on one short-lived branch, `bolt-8-u7-viewer-recorded-mode`, from `main` at the tip after the U7 design records, with one squash merge. Nothing merges until the owner approves the Bolt checkpoint. The developer agent builds Steps 2 to 15 and commits at each internal checkpoint; the conductor runs the evidence of Steps 16 to 20 (so every long run has a limit) and writes the records.

| Internal checkpoint | Delivers |
|---------------------|----------|
| 1 | The branch; the feature skeleton and every new test written first (native, Node, shell), failing on behaviour |
| 2 | The name rule, `build.rs`, the core logic (miss answer, handlers, `used`, sources, texts), the page side's logic, `make-fixture.mjs` and the two pin fixtures; the native and Node tests pass |
| 3 | The page (`index-recorded.html`, the live-path wait, the banner, the console lines), the refactors, `recorded-checks.mjs`, the marker script, `check-recorded.sh`, the README section |
| 4 | Format, lint and every suite with the feature on and off; the **candidate commit** |
| 5 | The evidence runs on the candidate, the independent code review, the records and the checkpoint |

## Layout decided in this plan

| Piece | Choice |
|-------|--------|
| The feature | `recorded` in `timetravel-viewer-core` and in `timetravel-viewer` (the page crate's feature enables the core's). Off by default and never built by `check.sh`. Everything with recorded wording, fixtures or the start-up reading is behind it; the optional `source` on a tile is plain data. |
| The name rule | `crates/timetravel-viewer/src/name_rule.rs` (std only): `check_name(&str) -> Result<(), NameError>`; included by `build.rs` with `#[path]` and by the crate under `#[cfg(test)]`. Shared cases in `crates/timetravel-viewer/tests/name-cases.txt` (`valid <name>` / `invalid <name>` lines), read by the Rust tests and by `make-fixture.mjs`'s Node tests. |
| `build.rs` | Always runs; with the feature off it does nothing. With it on: checks every `*.json` stem in `fixtures/grid/`, `fixtures/viewer/` and `TT_RECORDED_EXTRA_DIR` (read only with the feature on, through `extra_dir(feature_on, value)`), embeds them (`include_str!` through a generated list in `OUT_DIR`), and declares `rerun-if-env-changed` and `rerun-if-changed`. A rejected name stops the build naming the file. |
| The answer path | `BridgeAnswer::NoRecording(String)`; `call_recorded(outgoing)` in `recorded.rs` waits one animation frame, decodes the request with the contract's decoder, looks it up in the `RecordedSet`, and answers `Document(encode_outcome(...))` or `NoRecording`; the fixture name travels with the answer in a small struct. |
| Miss handlers | In `session.rs`, beside the live failure handlers: Update (X1), window (X2), row (X3), pin and membership (X4), with the recorded texts of FS X5, no latch, no engine-failure marks, superseded answers dropped (X7). Pin and membership hits are not "used" fixtures. |
| Sources | `Tile.source: Option<String>` (plain); `used: Vec<String>` in `GridSession`; the `Selection` carries its own `source` copy outside its equality; one read-model accessor for the source of the tile holding a tick, implemented by `GridSession`, `StubModel` and `TileModel`. `TickRef` unchanged. |
| Texts | Builders in `message.rs` take `&str` and return `String` unchanged; the banner builder gives B1 to B3 (three names after the initial, then "and {n} more"); the source line is `Source: recorded response <name>` as the first body line under the unchanged "Selected tick" heading. |
| The page | `index-recorded.html` (modelled on `index-measure.html`): an inline classic script sets `globalThis.timetravelRecorded` from `?recorded` (any value) and, in live mode only, inserts the module script for `./bridge-loader.js` and exports `globalThis.timetravelBridgeReady`, a promise that settles when the loader has created the bridge client (a failure settles it as a failure). In the recorded build the live path **awaits that promise before its first bridge call**; a failed loader takes the existing failed-start path. The shipped build is unchanged. The banner is a bordered plain-text element above the "Timeline" heading using the existing design tokens, not a live region. A miss writes one `console.info` line; a set that cannot be built writes one `console.error` and shows the M5 alert. |
| The tools | `measure/make-fixture.mjs <name> <description> [--request-file f] [--out dir] [--cli path]` (name rule, exact request on stdin to `target/debug/timetravel`, a file only after a valid success result, no overwrite, default out `fixtures/viewer/`); `measure/contrast.mjs` (the contrast helper moved out of `browser-checks.mjs`); `delivery-smoke.mjs` exports `launchChrome`, the storage readers and the console decision with the options `expectWorker` and `allowInfo`; `browser-checks.mjs` gains `--max-minutes` (default 20, exit 3). |
| The checks | `measure/recorded-checks.mjs` runs every check and lists PASS or FAIL (V1, V2, V4, the banner and accessibility checks of P4, the broken-set check, the plain-address delayed-loader and failed-loader checks served by its own loopback server, the request and storage observation with zero workers expected at `?recorded`); exit 3 without Chrome. |
| The scripts | `scripts/check-shipped-markers.sh <dir>` (a fixed case-insensitive list plus every fixture name from both directories; fails on a hit, an empty list, an unreadable directory or fewer than 18 names) called by `check.sh` after its measurement-name check; `scripts/check-recorded.sh` (stale-build check, tool check, build the CLI, plain recorded build, native suites with the feature and clippy, marker proof, test variant, Chrome checks, coverage last; times, the ten-minute aim, coverage time apart, full elapsed time, a report under `target/check-recorded/`, hang guards `TT_RECORDED_TIMEOUT` and `TT_RECORDED_TIMEOUT_<STEP>`, exit 0, 1, 2, 3). |
| Fixtures | `fixtures/viewer/pin-bar-1-divisions-2-6.json` and `pin-bar-2-divisions-2-6.json`, made with `make-fixture.mjs` from the exact requests the planner builds. Generated test fixtures go under `target/recorded-test/`, never into a tracked directory. |
| The README | A recorded-variant section with **no delivery-step marker**: prerequisites (Node 22 or later, Chrome), the build command, `node measure/serve.mjs --root dist/viewer-recorded --port 8081`, both URLs (`/` live, `/?recorded` recorded), `make-fixture.mjs`, `check-recorded.sh`, and that the shipped viewer has no recorded mode. |

## Review notes built in

From the design reviews (all resolved in the design and carried here): selecting a tick makes the planner ask for the pinned tile of its bar, so a pin hit needs a fixture for that exact request and a pin miss changes nothing but the alert and the console line; pin and membership misses are tested apart (a membership query is asked only once the pinned tile is held); a pin fixture is never a label and never an "Also from" name; the source label is where the tick was chosen; the shipped loader creates the worker at load, so the recorded page inserts it only in live mode; the smoke reports "not run" without a worker, so the recorded checks use its helpers with `expectWorker` false; `check.sh` does not compile the feature code, so its pass says nothing about U7's tests and `check-recorded.sh` is reported separately; every wait and every run has a limit; `fixtures/grid/` and U4's exact lists stay untouched.

## Decisions for the owner to confirm with this plan

1. **The step order and checkpoints** above, with the developer agent building Steps 2 to 15 and the conductor running the evidence (Steps 16 to 20) so every run has a limit.
2. **The candidate commit** is the final code commit; later commits are documents only; the evidence and the delivery check run on it.
3. **Post-merge** (decided by the owner): `bash scripts/check.sh`, `bash scripts/check-recorded.sh` and `scripts/verify-clean-checkout.sh <merged commit>` with no omitted step, all on the exact merged `main` commit; a delivery run that is not a full pass means `main` is not accepted. The ten-minute aim is a measured target.
4. **Test counts are a planning figure;** the gates are AC6.3.1, AC6.3.2, the NFR requirements and the owner's decisions.
5. **Names of new things** (`timetravelRecorded`, `timetravelBridgeReady`, `TT_RECORDED_EXTRA_DIR`, `TT_RECORDED_TIMEOUT`, the check names) are my choices; say if you want others.

## Assumptions

- `trunk build --features recorded` passes the feature through to cargo for the page crate, as the measurement build's `--features measure` does (checked in the infrastructure review). [IDS]
- The viewer crates can depend on the contract crate's `RecordedSet`, decoder and encoder (the core already depends on the contract); `Cargo.lock` gains workspace path edges only, if any, and no external package. [IDS]
- The planner rig of the core's tests can emit the exact request texts for the walkthrough's views (the multi-fixture check generates its responses at test time from them). [NDS]
- The first run of `check-recorded.sh` on this machine measures the real step times; the estimates in the design are replaced by them in the evidence. [IDS]
- Existing suites stay green with the feature on and off; any existing test that breaks is reported, not silently edited (the only planned edits are the two read-model test implementors). [IDS]

## Steps

### Internal checkpoint 1: branch, skeleton and the tests first

- [x] **Step 1. Branch and baseline.** Create `bolt-8-u7-viewer-recorded-mode` from `main` at the tip; record the B7 baselines (post-merge `check.sh` 7 min 16 s PASSED; delivery check Full run: yes in 4 min 28 s; frame rate 60.0 FPS on all five workloads; shipped wasm 1,267,498 bytes; 96 Chrome checks); do not re-run anything here. (NFR8.6.)
- [x] **Step 2. The feature skeleton and the shared test data.** Add the `recorded` feature to both viewer crates (off by default); the empty `src/name_rule.rs`, `src/recorded.rs` and `build.rs` skeletons (a `build.rs` that does nothing); `crates/timetravel-viewer/tests/name-cases.txt` with the valid and invalid names (the 16 committed names, `a`, an 80-character name, a leading hyphen; empty, 81 characters, a capital, a space, a dot, an underscore, a slash, and names with `<`, `>`, `&`, `"` and `'`); confirm the workspace still builds with the feature off and on. (NFR10.2, NFR9.2.)
- [x] **Step 3. Native tests first, in this order**, under the feature, failing on behaviour: the name rule and its cases and the `name` field equals stem check (S2); the rendering boundary with markup-like strings passed directly to every builder (S1), kept apart from the name tests; the miss answer and each handler (X1 to X4) including that a pin miss asks no membership query and changes no evidence and a membership miss is tested only with the pinned tile made complete first (scenarios 10 and 10b), the superseded answer dropped (X7), no latch, no engine-failure mark; `used` order, reset, cap and that pin and membership hits add nothing (S2); the selection's source across eviction, a missed Update and a kept-selection Update and that a pinned tile's source is never a label (S3, I2); the banner builder B1 to B3 and the texts character by character (X5, M5); `extra_dir(feature_on, value)` (S5); the encoded answer parses back to the fixture's outcome for every fixture of both directories and each `fixtures/viewer/` file equals the engine library's answer (L3, NFR2.1; the viewer-fixture test is marked ignored until Step 8); an error outcome built in the test for every request kind (L3); the broken-set state for each of the four failure kinds (S3); the embedded list equals both directories; determinism and bounds (S8); a source guard that the banner, source line and message code never use `inner_html`. Also an ignored helper that writes the exact request texts of the walkthrough's views under `target/recorded-test/` (V4). Run them: they fail on behaviour and run. (NFR8.1, NFR10.1 to NFR10.3, NFR10.6, NFR10.7, NFR1.1, NFR2.1.)
- [x] **Step 4. Node tests first**, failing: `measure/make-fixture.test.mjs` (the name rule against the shared cases, bad name before any run, the exact request passed on stdin, tool failure, stderr output, an error result and extra output write no file, no overwrite, `--out`); the new cases of `delivery-smoke.test.mjs` for `expectWorker` and `allowInfo` and the seven-surface report at `?recorded`; `measure/contrast.test.mjs`; the `--max-minutes` guard of `browser-checks.mjs`; the pure logic of `recorded-checks.mjs` (the request classification at `?recorded`, the banner state decisions, the delay and 500 server's behaviour). (NFR9.1, NFR6.2, NFR2.1.)
- [x] **Step 5. Shell tests first**, failing: `scripts/test-check-shipped-markers.sh` (a planted fixed-list string and a planted fixture name fail naming both; an empty list, an unreadable fixture directory and fewer than 18 names fail; a clean copy passes; matching is case-insensitive); the pure parts of `check-recorded.sh` (usage error exit 2; a missing or stale `dist/viewer` fails naming `bash scripts/check.sh`; missing Chrome gives "not run" and exit 3 for the browser steps). Commit the red tests. (NFR10.4, NFR8.5.)

### Internal checkpoint 2: the logic, the tools and the pin fixtures

- [x] **Step 6. The name rule and `build.rs`.** Implement `check_name`, the stem check, the embedding of both fixture directories and the extra directory (feature on only), the rerun declarations and the failure message naming the file; the plain build ignores `TT_RECORDED_EXTRA_DIR` when the feature is off. (NFR10.2, NFR10.5.)
- [x] **Step 7. The core logic.** `Tile.source`, `Selection.source` (outside its equality), the read-model accessor and its implementations (`GridSession`, `StubModel`, `TileModel`); `BridgeAnswer::NoRecording`; the four miss handlers and X7; `used` and its reset; the text builders and the recorded texts; the banner builder; the inspector's source line; the `recorded` mode flag that only selects wording. All behind the feature except the plain data. The Step 3 tests pass and **every existing test of the two viewer crates still passes with the feature on and off**. (NFR10.1, NFR10.6, NFR10.7, NFR8.1.)
- [x] **Step 8. `make-fixture.mjs` and the two pin fixtures.** Implement the tool until its tests pass; build the command line tool and make `fixtures/viewer/pin-bar-1-divisions-2-6.json` and `pin-bar-2-divisions-2-6.json` from the exact pin requests the planner builds for the default grid; un-ignore the viewer-fixture comparison test; note the new directory in the contract summary's C4. (NFR2.1, NFR10.2, FS L5.)
- [x] **Step 9. The page side's logic.** `recorded.rs`: reading the flag, building the `RecordedSet` once from the embedded texts (the broken-set state with the M5 alert and `console.error`), `call_recorded`, the console line, the answer's fixture name; unit-testable parts native. (NFR10.3, NFR10.8.)

### Internal checkpoint 3: the page, the refactors, the checks and the scripts

- [x] **Step 10. The page.** `index-recorded.html` with the inline script, the promise `timetravelBridgeReady`, the copy of the live loader and engine files; the scheduler's one choice of `call_recorded`; the live path's **wait for the promise** in the recorded build (a failed loader takes the existing failed-start path); the banner element and its style from the existing tokens; the source line in the inspector; the console lines. Build the plain recorded variant and open it by hand for a first look. (NFR10.8, NFR6.1 to NFR6.3, FS M, D, B, I.)
- [x] **Step 11. The refactors.** Move the contrast helper into `measure/contrast.mjs` (imported by `browser-checks.mjs`, output unchanged); export the helpers and add the options to `delivery-smoke.mjs`; add `--max-minutes` to `browser-checks.mjs`; the Step 4 tests pass and the existing 14 smoke tests still pass. (NFR6.2, NFR9.1.)
- [x] **Step 12. `recorded-checks.mjs`.** Write the checks as each behaviour is built: no engine (zero worker scripts and nothing under `bridge/`, on load, after a hit, after a miss, in the broken state, at `/?recorded`), hits and the live-versus-recorded comparison (the default grid, three Zoom in presses, the Q9 case 4,800 and 4,000 by click and by keyboard, with the pin hit and no alert), misses of each kind and the pinned messages, the banner in words in every state and its contrast, not a live region, the source lines and their retention, the multi-fixture walkthrough on the test variant with generated responses, the broken set, the **plain address with a deliberately delayed loader** (its own loopback server holds `bridge-loader.js`; Update grid pressed at once; the grid must arrive) and **with a failed loader** (500; the existing failed-start message, no hang), and the request and storage observation. (NFR6.1 to NFR6.3, NFR9.1, NFR10.3, NFR10.8, FS V1, V2, V4.)
- [x] **Step 13. The marker script and `check-recorded.sh`.** Implement `scripts/check-shipped-markers.sh` and its one-line call in `check.sh`'s step 3; implement `scripts/check-recorded.sh` with the steps, times, hang guards, the report, the exit statuses and the marker proof; the Step 5 tests pass; `check.sh`'s other steps and `scripts/tool-versions.env` are unchanged. (NFR10.4, NFR8.4, NFR8.5, NFR7.3.)
- [x] **Step 14. The README section and `measure/README.md`.** The recorded-variant section (no delivery-step marker), the new scripts and checks, the prerequisites, both URLs. Confirm the delivery check's parity test is unaffected. (NFR5.2, NFR7.2, NFR9.3.)

### Internal checkpoint 4: the candidate

- [x] **Step 15. Format, lint and every suite; the candidate commit.** `cargo fmt --all --check`; clippy with the feature off and on (`-D warnings`); `cargo test --workspace --locked` and the viewer crates' suites with `--features recorded`; every `node --test` file; the shell tests; confirm `git diff` shows `scripts/tool-versions.env`, `scripts/setup-tools.sh`, `Trunk.toml`, the engine, the bridge, the worker files and `fixtures/grid/` unchanged; commit the code as the **candidate commit**. (NFR8.1, NFR3.1.)

### Internal checkpoint 5: evidence and records (run by the conductor)

- [x] **Step 16. `check.sh` on the candidate** (limit 30 minutes; it must pass with its steps unchanged apart from the marker call; record the times against the five-minute aim).
- [x] **Step 17. The shipped-viewer evidence.** `node measure/browser-checks.mjs` (96 and unchanged, limit 20 minutes); `node measure/frame-rate.mjs` once (all five workloads, beside B7); the shipped wasm size beside 1,267,498 bytes; the empty `git diff --stat main..HEAD` over the engine, bridge and worker files. (NFR4.1, NFR4.2, NFR3.1, NFR8.6.)
- [x] **Step 18. `bash scripts/check-recorded.sh` on the candidate** (browser steps run; steps against the ten-minute aim, coverage time apart, full elapsed time). (NFR8.5, FS V.)
- [x] **Step 19. The full delivery run on the candidate.** `scripts/verify-clean-checkout.sh <candidate>` with no omit option (limit 15 minutes); it must say **Full run: yes**. (The README gained a section and `check.sh` a call.)
- [x] **Step 20. Records.** `docs/browser-support.md` row (commit, Chrome version, headless, date, the checks actually run; every unverified item kept); `checkpoint-evidence.md` in the unit record; the short summary `docs/checkpoints/b8-u7-viewer-recorded-mode.md`; `code-summary.md`, `source-manifest.json`, `traceability.json`; print `git diff --name-only <candidate>..HEAD` showing the later commits touch only documents. (NFR5.1.)

After the owner's approval of the Bolt checkpoint (not part of the build): squash-merge to `main`; on the exact merged commit run `bash scripts/check.sh`, `bash scripts/check-recorded.sh` and `scripts/verify-clean-checkout.sh <merged commit>` with no omitted step and record the results; if the delivery run is not a full pass, `main` is not accepted; delete the branch; carry the B8 notes into `project.md`.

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
