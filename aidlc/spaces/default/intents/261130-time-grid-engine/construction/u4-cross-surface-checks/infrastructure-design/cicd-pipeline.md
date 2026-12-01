# Local Delivery Pipeline — u4-cross-surface-checks

The pipeline stays local: one check script run on the owner's Mac before each squash merge. U4 adds **one step**, 4c, to `scripts/check.sh` (the registered verification command, `bash scripts/check.sh`); the rest of its new tests run inside the existing steps. No hosted CI, deployment, promotion, feature flags or secrets are added.

## Sources

- **NDS** `../nfr-design/` (PD3 to PD9, SE5 to SE8, RD2 to RD10, OD1 to OD8, LC18 to LC28).
- **NR** `../nfr-requirements/performance-requirements.md` (NFR3.4 to NFR3.7), `tech-stack-decisions.md` (NFR8.2, NFR9.3).
- **U3** `../../u3-surfaces/infrastructure-design/cicd-pipeline.md` and `scripts/check.sh` on `main` (`95d3aed`).
- **TP** `aidlc/spaces/default/memory/team.md` and `project.md`.

## The check script after U4

| # | Step | What U4 adds to it | Gate |
|---|------|--------------------|------|
| 1, 2 | Format, lint | New code and tests are formatted and pass Clippy with warnings as errors over every target; the shared test module carries `#![allow(dead_code)]` (security design SE6) | Fails the check |
| 3, 3b | Build, dependency confinement | Unchanged; no dependency is added, so the contract still depends only on `serde` and `serde_json` and the `num-*` rules hold | Fails |
| 3c | Test-data size and presence | Counts the new fixtures; the 2,000,000-byte limit stays | Fails over the limit |
| 4 | Tests | `cargo test --workspace --locked` now also runs: the lookup tests and the no-panic test, the completeness test of the error matrix, the recorded-example checks (regeneration equality, engine versus record, model versus the four U1 records, hand-worked values), the error-matrix cases on the three surfaces in `agreement.rs`, the shared helper's tests. Ignored tests (the matrix, the 24,000/24,001 halves, the writers) are **not** run | Fails |
| 4b | Forced-wide engine run | Unchanged; it also runs the recorded-example checks of the engine crate | Fails |
| **4c** | **Cross-surface matrix (new)** | Two cargo commands, each run in a step function that captures and prints its output and checks the `test result:` line against a declared count: **(1)** `cargo test -p timetravel-cli --test matrix --locked -- --ignored` (the 821-request matrix on the library, the real program and the compiled bridge, and the CLI half of the 24,000/24,001 check); **(2)** `cargo test -p timetravel-engine --test reference_model --locked -- --ignored --exact <full name of the model half>` (the library equals the independent model). Own timer; expected 90 seconds or less; never `--ignored` workspace-wide | Fails, including when a command ran no test |
| 5 | Coverage | `cargo llvm-cov test` over the same packages; ignored tests are not run, so the matrix is not run a second time. The 80% floor and its scope are unchanged | Fails below 80% |

Steps 0 (environment) and 2b are unchanged and not listed above. Step 4c is inside the `ENABLE_TESTS` block, after 4b and before 5.

## Requirement notes (where each pipeline property is met)

| Requirement | How the pipeline meets it |
|-------------|---------------------------|
| NFR2.1 | The matrix test (step 4c command 1) includes the tested-range check: it fails if a sample rate, tempo band, fractional tempo, meter, near-origin or hundreds-of-bars start position or division group is no longer present among the 821 requests |
| NFR8.5 | A matrix difference names the line number, its section and the surface that differs, with the offset and a short window of the first difference (never the whole text) |
| NFR10.2 | The lookup is deterministic and read-only: a test calls it twice and through a shared reference, and the module reads no file, environment variable or clock |
| NFR10.7 | One outcome only: a lookup returns one record or a plain miss; a failed build returns no set; both are tested in step 4 |
| NFR10.9 | The four U1 examples and the two limit regressions stay pinned by digest (`compat.rs`, `fixtures.rs` and `agreement.rs` change in place so other files may sit beside them) and the model's answer for each U1 example equals the U1 record |
| NFR2.4 | `RecordedSet` has no capacity limit and its cost does not depend on the number of examples; the lookup tests of step 4 build sets of different sizes and check both properties |
| NFR10.3 | Scenario S12 (a request of 65 division entries that reduce to {5, 6} is a miss although the {5, 6} example is in the set) is a named test in step 4 |
| NFR10.4 | The error-matrix proof (the expected document equals the library's answer before the surfaces are compared) runs in step 4 |
| NFR10.5 | Child programs and Node are started with fixed arguments and no shell; request text goes to standard input or to case files under `target/agreement/`, never into an argument |
| NFR10.6 | No `unsafe` is added; Clippy over every target is the lint, and the contract and engine crates keep forbidding it |
| NFR10.11 | Both halves of the 24,000/24,001 check read `fixtures/matrix/divisions-24000-24001.json` and each asserts its content (120 BPM, 4/4, 48 kHz, one bar, divisions 24,000 and 24,001), so one half cannot drift to another request; the engine half runs in step 4c command 2 and the CLI half in command 1 |
| NFR10.12 | The shared helper classifies each process outcome (exit code, which stream holds the output, one line ending in a newline, the other stream empty) and bounds every wait; its own tests include a child that never exits |
| NFR8.2, NFR8.6 | New checks run in steps 4, 4c and 5; Clippy warnings and formatting fail the script; error-case and completeness differences name the case or the (code, rule or limit) pair |
| NFR8.3 | The contract summary's C4 text is prose, so it is checked at review; the lookup key rule is pinned by the lookup tests (S8 to S13) and the version stays `0.1` |
| NFR7.1, NFR7.2 | Apple-silicon macOS only; Node stays the only runner for the bridge; the checkpoint states the machine and tool versions |
| NFR9.2, NFR9.3 | No dependency is added; the model half stays in the engine crate and the CLI half compares with the library |
| NFR5.1 | No browser check is rerun; the unverified items stand (Safari, VoiceOver, the three Firefox checks, a real trap in a non-Node engine, normal windows) |

## Step 4c in detail

| Item | Design |
|------|--------|
| Output capture | A step-4c function runs each command as `out="$(cargo test … 2>&1)"`, keeps the exit status, prints the captured output, and on any failure stops with the step named. (`run_step` does not capture output today; capture is local to this step.) |
| Count check | The expected passed count of each command is a variable declared beside it in the script. The step requires **exactly one** `test result:` line in the captured output, and that line to read `ok. <count> passed; 0 failed`, and refuses a declared count of zero. (Cargo prints one such line per test binary; a no-match filter prints `ok. 0 passed … filtered out` and exits 0, which is why the count is checked.) A renamed test, a wrong filter or an empty run fails the step |
| Builds | Step 4 builds the test binaries, but step 4c does not rely on that being a cache hit: cargo may rebuild what features or flags differ (a few seconds at most), and that time counts in the step's timer. The WebAssembly bridge is built once into `target/agreement/wasm-target` and reused across test binaries (PD5) |
| Time | Printed by the step's own timer and in the final table. Recorded on the first implementation run and again at the checkpoint, against the 90-second expectation and the five-minute total |
| On a missed aim | The slowest steps are named with proposals (for example, running the ordinary tests once instead of in both step 4 and step 5, or a shared debug build); the 821-request matrix is never trimmed to fit and nothing changes without the owner's decision (NFR3.5) |
| Run on demand | The same two commands, documented in the README, run the matrix and the 24,000/24,001 check outside the script |

## Regenerating recorded files

A developer runs one documented command, an ignored test of the engine crate in `reference_model.rs` selected with `--ignored --exact`, which writes the twelve recorded files into `fixtures/grid/` in a fixed layout from the independent model and refuses a file over 60,000 bytes. It is never part of the script; the script's regeneration-equality test (step 4) fails if a committed file differs from what the model would write.

## Procedure for U4 (order matters)

| Step | What happens |
|------|--------------|
| 1 | Start from the verified `main` at `95d3aed` and create one short-lived branch `bolt-4-u4-cross-surface-checks`. |
| 2 | Tests first, as the team practice says for the engine and the contract. **(a)** Commit the failing lookup tests together with a stub `RecordedSet` (so the red commit compiles and fails on behaviour): lookup tests S8 to S13, the four build-failure kinds, the no-panic test, and the completeness test of the error matrix (red until the ten missing raw cases are added). **(b)** Write the recorded-example regeneration-equality, engine-versus-record and hand-worked checks and the matrix and error-matrix checks; the matrix and the error cases that need no new file are green at once against the current surfaces (they show what already holds), while the recorded-example checks stay red until the files are written in step 4. Change `compat.rs`, `fixtures.rs` and `agreement.rs` in place for the folder pins. |
| 3 | Move the bounded wait and Node runner into `tests/support/mod.rs`; extend `scripts/wasm-agreement.mjs` with the answers directory; add the one small request file `fixtures/matrix/divisions-24000-24001.json` (the 821-line matrix file already exists); add the recorded-example writer (the regenerate test) and the model half. The regeneration-equality test of step 2b is written against a stub writer function so it compiles and fails on behaviour until this step; the completeness test's small reader of the contract summary's limits table (the vocabulary test parses only the rule table) is written in step 2a. |
| 4 | Write the recorded files with the model's regenerate command (the four U1 files are not rewritten); add the new raw cases. |
| 5 | Implement `RecordedSet`; the lookup tests go green. |
| 6 | Add step 4c to `scripts/check.sh` and the documents (README, contract summary C4). |
| 7 | Run `bash scripts/check.sh`; record the step 4c time and the total against their aims; run the lookup timing once with `-- --nocapture`. |
| 8 | Write the checkpoint evidence (full file in the unit record, short summary in `docs/checkpoints/b4-u4-cross-surface-checks.md`, README note). |
| 9 | The owner approves at the checkpoint; only then is the branch squash-merged into `main` as one commit, `bash scripts/check.sh` is run on the merged commit, and the branch is deleted. |

## Registering the command

`bash scripts/check.sh` stays registered; U4 adds step 4c to it. The owner's approval of the step is part of approving the Bolt at its checkpoint.

## Rollback, deployment and secrets

| Topic | Design |
|-------|--------|
| Deployment, promotion, feature flags, artifacts, hosted CI | None, as in U1 to U3; the CI Pipeline stage, if it runs, documents this local check |
| Rollback | Revert the Bolt's single squash commit on `main`; delete an unmerged branch |
| Hung test process | Every wait is bounded (60 s per program run, 300 s for the Node batch); the child is killed and reaped, so no process outlives a failing run |
| Secrets | None |

## Stage to gate mapping

| Pipeline step | Requirement it gates | Gate or recorded |
|---------------|----------------------|------------------|
| Format, lint | NFR8.2, NFR10.6 | Gate |
| Tests: lookup, build failures, no-panic | NFR10.1, NFR10.2, NFR10.3, NFR10.7, NFR2.4, NFR8.10 | Gate |
| Tests: recorded examples and hand-worked values | NFR10.8, NFR10.9, NFR1.1, NFR2.3 | Gate |
| Tests: error matrix and completeness | NFR10.4, NFR10.12, NFR10.13, NFR8.6 | Gate |
| 4c: matrix and 24,000/24,001 | NFR2.1, NFR2.2, NFR2.5, NFR10.5, NFR10.10, NFR10.11, NFR8.5 | Gate |
| 4c time and total time | NFR3.4, NFR3.5 | Recorded, not a gate |
| Coverage | NFR8.2 | Gate (80%) |
| Data size | NFR2.3 | Gate |
| Lookup timing | NFR3.3 | Recorded, not a gate |

## Assumptions & Open Questions

- The exact test name of the model half and the declared counts are fixed when the tests exist (Code Generation). [NDS RD4]
- Whether the five-minute total holds with step 4c is known only after the first implementation run. [NRQ Q2]
