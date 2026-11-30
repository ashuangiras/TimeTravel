# Practices Discovery — Questions

Reference: this is a new project with no code and no earlier practices on record, so the starting answers are suggestions from the framework's defaults (`aidlc/spaces/default/memory/org.md`) fitted to what you have told us: a solo owner, local delivery only, open-source tooling, a Rust engine with a Leptos browser viewer, and an 80% line-coverage and CI-before-merge default for an MVP. The draft is in `team-practices.md`. Your answers decide what is recorded as this project's practices and promoted to `aidlc/spaces/default/memory/team.md`.

## Q1. [Release engineer] How should work flow into the main branch?

Context: the project folder is a new git repository on the branch `main` with no commits and no remote. This sets how changes are grouped and merged. The suggested default is one trunk (`main`), with each unit of work squash-merged into it as a single commit.

- A. Work on short-lived branches and squash-merge each unit of work into `main` as one commit; `main` is the one branch work merges into
- B. Commit directly to `main` with no branches
- C. Use pull requests on a hosted remote, with `main` as the branch they merge into (a remote still to be set up)
- D. Not yet defined
- X. Other (please specify)

[Answer]: A. Short-lived branches into `main`. Establish `main` with an initial commit. After that, squash-merge each completed unit as one commit after local checks pass. A hosted remote and pull requests are optional later. Remove the draft guidance that says to branch only when the owner asks. (2026-11-30T17:15:36Z, **Mode:** chat)

## Q2. [Release engineer] Build a thin end-to-end slice first? A walking skeleton is a minimal version that runs the whole way through, built first to prove the pieces connect before the real features go in.

Context: the scope you approved already starts with a thin slice (one bar at 120 quarter-note BPM, 4/4, 48 kHz, its 1/5 and 1/6 grids, a basic viewer, and the same request through the command line).

- A. Yes, build the thin end-to-end slice first
- B. No, build the pieces in dependency order instead
- C. Not yet defined
- X. Other (please specify)

[Answer]: A. Build the thin end-to-end slice first. At 120 quarter-note BPM, 4/4, and 48 kHz, run the same one-bar request through the Rust library, CLI, and browser bridge. In the viewer, select the `1/5` and `1/6` ticks independently and verify frames 4,800 and 4,000. (2026-11-30T17:15:36Z, **Mode:** chat)

## Q3. [Quality engineer] Which way of writing tests should the project use?

Context: the framework's `mvp` default is test-after: build each layer, then write and run its tests. The engine's numbers are fully specified (for example frames 12,000, 4,800 and 4,000 at 120 BPM and 48 kHz), which also suits writing tests first.

- A. Test-after: build each layer, then write and run its tests
- B. Test-first (TDD): write a failing test for each behaviour, then the code that passes it
- C. Test-first for the engine and test-after for the browser viewer (a mixed approach)
- D. Not yet defined
- X. Other (please specify)

[Answer]: C. Test-first for the engine and contract, test-after for the viewer. Write exact-value, range-boundary, and cross-surface tests before implementing the corresponding engine behavior. Verify viewer interactions as each is built, including keyboard navigation and tick inspection. (2026-11-30T17:15:36Z, **Mode:** chat)

## Q4. [Quality engineer] How much of the code must tests cover, and how is it checked before work is merged?

Context: the framework's `mvp` default is an 80% line-coverage floor with checks run before merge. There is no CI service or remote repository yet, so a check could be a single local command.

- A. 80% line coverage on the engine code, checked by one local command that runs formatting, lint, tests and coverage before each merge; no CI service for now
- B. 80% line coverage on everything, including the browser viewer code, checked by a CI service once a remote exists
- C. No fixed coverage floor; every behaviour in the approved acceptance checks must have a test
- D. Not yet defined
- X. Other (please specify)

[Answer]: A. One local pre-merge check with an 80% engine line-coverage floor. Run formatting, lint, build, tests, and coverage through one documented command. Keep the floor scoped to the engine. The approved acceptance checks are required independently of the coverage percentage. (2026-11-30T17:15:36Z, **Mode:** chat)

## Q5. [Quality engineer] How should the browser viewer be tested?

Context: the viewer targets current Chrome, Firefox and Safari. The recorded acceptance walk-through (select the 1/6 tick, see frame 4,000; select the 1/5 tick, see frame 4,800) must be observable by QA. It is not known whether all three browsers are installed on your machine.

- A. Manual checks against the acceptance walk-through in each browser available on the owner's machine for the first version; automated browser tests are decided later
- B. Automated browser tests for the acceptance walk-through from the start (tool to be chosen later), plus manual checks
- C. Not yet defined
- X. Other (please specify)

[Answer]: A. Manual browser acceptance first. Run the same checklist in current Chrome, Firefox, and Safari. Browser availability on the reference laptop is unconfirmed, so record which versions were actually tested and mark the rest as unverified. Decide on browser automation later. Keep the cross-surface contract checks automated from the first slice. (2026-11-30T17:15:36Z, **Mode:** chat)

## Q6. [Release engineer] How is the first version built, run and "shipped"?

Context: delivery is local only (a library, a command line tool and a locally served viewer), so the framework's default of deploying to staging on merge has nothing to deploy to.

- A. "Shipped" means a documented, reproducible local build and run: one command each to build the engine, run the command line tool and serve the viewer; no hosting and no publishing for the first version
- B. Same as A, and also publish the library and command line tool to the Rust package registry (crates.io) when the first version is done
- C. Not yet defined
- X. Other (please specify)

[Answer]: A. Reproducible local delivery. Document the prerequisites and one command each to build the engine, run the CLI, and serve the viewer from a clean checkout. Hosting and registry publishing remain later decisions. (2026-11-30T17:15:36Z, **Mode:** chat)

## Q7. [Developer] What code style should the Rust code follow?

Context: Rust projects usually follow the standard formatter (`rustfmt`) and the standard linter (`clippy`) with idiomatic Rust naming. The framework defers to the project's own configuration.

- A. `rustfmt` and `clippy` with idiomatic Rust naming; lint warnings fail the pre-merge check
- B. `rustfmt` and `clippy` with idiomatic Rust naming; lint warnings are reported but do not fail the check
- C. Not yet defined
- X. Other (please specify)

[Answer]: A. Use `rustfmt`, `clippy`, and idiomatic Rust naming. Clippy warnings fail the local pre-merge check from the start. (2026-11-30T17:15:36Z, **Mode:** chat)

## Q8. [Product owner] Are there hard rules the project must ALWAYS or NEVER break? (select all that apply)

Context: anything you pick here is recorded as a hard rule that later stages must follow. Nothing is a hard rule unless you pick it.

- A. ALWAYS keep musical positions and elapsed times exact (whole numbers and fractions) inside the engine, with no floating-point rounding, so the same request gives the same positions in the library, the command line tool and the browser
- B. NEVER add a paid service or closed-source tool to the build
- C. None; no hard rules beyond what the approved intent and constraints already say
- D. Not yet defined
- X. Other (please specify)

[Answer]: A, B. Record two hard rules for TimeTravel. Preserve exact musical positions and elapsed times in the engine and across its public interfaces. The viewer can approximate pixel positions and display decimals. Integer-frame conversion follows the explicit contract rule once decided. Keep the required build and verification toolchain open-source and free of paid services. Chrome and Safari are compatibility test targets. (2026-11-30T17:15:36Z, **Mode:** chat)

## Consolidated Summary Confirmation

- Way of working: short-lived branches; `main` is established with an initial commit; after that each completed unit is squash-merged into `main` as one commit after local checks pass; a hosted remote and pull requests are optional later; the draft guidance to branch only when the owner asks is removed; the integration branch is `main` (Q1)
- Walking skeleton: build the thin end-to-end slice first; at 120 quarter-note BPM, 4/4 and 48 kHz run the same one-bar request through the Rust library, the command line tool and the browser bridge; in the viewer select the 1/5 and 1/6 ticks independently and verify frames 4,800 and 4,000 (Q2)
- Testing approach: test-first for the engine and contract (exact-value, range-boundary and cross-surface tests written before the matching behaviour), test-after for the viewer (interactions verified as each is built, including keyboard navigation and tick inspection) — recorded as a custom methodology (Q3)
- Coverage and checks: one documented local pre-merge command runs formatting, lint, build, tests and coverage; 80% line-coverage floor scoped to the engine; the approved acceptance checks are required independently of the percentage (Q4)
- Browser testing: manual acceptance checklist in current Chrome, Firefox and Safari first; record which versions were actually tested and mark the rest unverified; automation decided later; cross-surface contract checks automated from the first slice (Q5)
- Delivery: reproducible local delivery with prerequisites and one command each to build the engine, run the command line tool and serve the viewer from a clean checkout; hosting and registry publishing later (Q6)
- Code style: `rustfmt`, `clippy` and idiomatic Rust naming; clippy warnings fail the local pre-merge check from the start (Q7)
- Hard rules: ALWAYS preserve exact musical positions and elapsed times in the engine and across its public interfaces (the viewer may approximate pixel positions and show decimals; integer-frame conversion follows the contract rule once decided); NEVER depend on paid services or closed-source tools for the required build and verification toolchain, with Chrome and Safari as compatibility test targets (Q8)

Does this all look correct before I generate the artifact?

- Looks correct
- Request changes

[Answer]: Looks correct
