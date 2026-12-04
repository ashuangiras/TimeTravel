# CI Pipeline Questions — TimeTravel

Reference: Build and Test (`../build-and-test/build-and-test-summary.md`, `test-results.md`, `cross-unit-traceability.md`; closed 2026-12-04 on main `3ead3d0`, verified code commit `e9f690c`), every unit's `infrastructure-design/cicd-pipeline.md` (U1 to U8: a local pipeline, "if the CI Pipeline stage runs it documents this local check; a hosted pipeline remains optional"), `aidlc/spaces/default/memory/team.md` (short-lived branches, squash merge, local checks before each merge, clippy warnings fail, 80 % engine coverage, hosted remote optional) and `project.md` (nothing paid or closed-source in the required toolchain; `bash scripts/check.sh` stays the registered verification command; the performance targets are measured, not gates).

Where things stand today: the repository has **no remote and no hosted CI file**. The pipeline in use is local: `scripts/check.sh` before each squash merge, `scripts/check-recorded.sh` for recorded-mode work, and `scripts/verify-clean-checkout.sh <commit>` (a full run, no omitted step) on the exact merged commit. The Build and Test matrix gave the CI obligation of every Testing Contract ("run the selected tests in CI before merge") to this stage.

Settled already, so not asked again (each becomes a decision in the artifacts):
- **The verification command stays `bash scripts/check.sh`, unchanged** (owner, 2026-12-04). This stage documents and gates it; it does not edit it.
- **The accepted limitations travel with the pipeline:** the five-minute `check.sh` aim and frame-rate workload 3 are measured aims, not gates; Safari, Firefox after B2, screen readers, normal windows, a real trap outside headless Chrome and Node, the 164-frame walkthrough and other platforms stay unverified.
- **No secrets, no deployment, no environment promotion, no artifact publishing** exist in this project; a quality gate never calls a paid or closed-source service.
- **The Construction to Operation check** (Step 5) is written from the Build and Test traceability: all eight units built and tested, no uncovered requirement.

Four choices are left, in the order the stage asks them.

## Q1. [Pipeline] Which CI tool?

Context: there is no remote, so no hosted CI can run today. The CI obligation can be met by documenting the pipeline that is already used, or by also adding a hosted-CI file for the day a remote exists. A hosted-CI file that has never run is unverified configuration; the artifacts would say so.

- A. **The local pipeline is the CI.** `ci-config.md` documents the three commands, when each runs and what a pass means, plus the merge procedure; no hosted-CI file is added. Nothing unverified is committed. When a remote is added later, a hosted workflow is a new, small piece of work.
- B. **The local pipeline plus a ready-to-use GitHub Actions workflow** (`.github/workflows/ci.yml`) that runs the same `scripts/setup-tools.sh` and `bash scripts/check.sh` on a macOS runner when a remote exists. It is marked unverified in the artifacts until it has run once. GitHub Actions is optional (the required toolchain stays free and open source).
- C. **A different hosted tool** (Jenkins, CodePipeline, CodeBuild, another): say which, and why a remote is needed now.
- X. Other (please specify)

Recommendation: **A**. It meets the obligation without committing something that has never run, and it keeps the local-first decision the owner made in the team practices.

[Answer]: A. Document the local pipeline as the CI; add no hosted workflow. (2026-12-04, **Mode:** chat)

## Q2. [Pipeline] Which branch strategy does the pipeline enforce?

Context: `team.md` says short-lived branches, one unit of work each, squash-merged into `main` after the local checks pass; B1 to B8 followed this.

- A. **Keep it as practised.** One short-lived branch per Bolt (or per change), the checks pass, the owner approves at the checkpoint, squash-merge into `main`, delete the branch, then verify the exact merged commit.
- B. **Pull requests when a remote exists.** The same, but the merge happens through a reviewed pull request on the hosted remote; until then, A.
- X. Other (please specify)

Recommendation: **A**, written so that B can be added with the remote.

[Answer]: A. Keep short-lived branches and squash merges. The exact squash commit is verified, including the full delivery check, before the branch is deleted. (2026-12-04, **Mode:** chat)

## Q3. [Pipeline] Which quality gates are required before merge?

Context: the Build and Test run showed what each command covers. `check.sh` does not compile the `recorded` feature, so a green `check.sh` says nothing about recorded mode. The delivery check verifies a fresh clone of a committed commit, so it can only run after the commit exists.

- A. **`check.sh` only.** One gate before every merge: `bash scripts/check.sh` exits 0 (format, clippy `-D warnings`, builds, all tests, the 80 % engine coverage floor, the marker checks). Everything else is run when someone remembers.
- B. **Path-scoped gates, as practised in B7 and B8.** Before every merge: `bash scripts/check.sh`. Also before the merge, when a change touches the viewer crates' `recorded` code, `fixtures/viewer/`, `index-recorded.html`, `style-recorded.css`, `measure/recorded-checks.mjs` or `scripts/check-recorded.sh`: `bash scripts/check-recorded.sh` (exit 0; exit 3, "browser steps not run", is a failure for the gate). After the merge, on the exact merged commit: `check.sh`, `check-recorded.sh` when its paths changed, and `scripts/verify-clean-checkout.sh <commit>` with no omit option (`Full run: yes`). The 96 shipped-viewer Chrome checks run at a Bolt checkpoint whenever the viewer's code changed. Measured targets (frame rate, latency, the five-minute aim) are reported, never gates.
- C. **Everything on every merge:** B plus `check-recorded.sh`, the Chrome checks and the delivery check for every change, whatever it touched. Slowest (about 25 minutes).
- X. Other (please specify)

Recommendation: **B**. It is what the last two Bolts did, it gates recorded-mode work with the only command that covers it, and it leaves `check.sh` unchanged.

[Answer]: B. Path-scoped gates. For future changes `bash scripts/check.sh` stays unchanged. The recorded-mode gate (`check-recorded.sh`) also covers the shared inputs that can affect recorded mode, including `fixtures/grid/` and the contract lookup code. The viewer's Chrome checks run when viewer behaviour changes. Performance targets remain measurements, not gates. (2026-12-04, **Mode:** chat)

## Q4. [Pipeline] Which artifact repository, if any?

Context: nothing is published today. The build output (`target/`, `dist/`) is ignored by git and rebuilt from a clean checkout in 4 to 5 minutes.

- A. **None.** The pipeline produces no stored artifact; the evidence is the command output, the report files under `target/` and the unit records and `docs/checkpoints/` summaries that each Bolt commits. `target/` and `dist/` stay git-ignored.
- B. **Keep the check reports** (`target/check-recorded/report-<commit>-<time>.txt`, `target/verify-clean-checkout/*.txt`) in a hosted CI's artifact storage when a hosted CI exists; none before that.
- C. **A package or container registry** (CodeArtifact, ECR, S3, crates.io): say which and for what.
- X. Other (please specify)

Recommendation: **A**.

[Answer]: A. No artifact repository and no hosted workflow. (2026-12-04, **Mode:** chat)

## Consolidated Summary Confirmation

Does this all look correct before I generate the artifacts?

- Looks correct
- Request changes

[Answer]: Looks correct

Confirmation notes (2026-12-04, **Mode:** chat): for future merges, run `check.sh` on every exact squash commit, run `check-recorded.sh` when the change can affect recorded mode, and require `Full run: yes` from the delivery check before deleting the branch. Generate the artifacts and the Construction phase check from the accepted evidence; no tests, benchmarks or delivery checks are rerun for this closeout.