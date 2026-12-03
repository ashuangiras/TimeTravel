## Review

**Verdict:** READY
**Reviewer:** aidlc-architecture-reviewer-agent
**Date:** 2026-12-03
**Iteration:** 1
**Verdict Dictated:** no

### Prior findings

| ID | Now | Severity | Note |
| --- | --- | --- | --- |
| none | n/a | n/a | None, first review. |

### New findings

| Severity | Location | Finding | Required action |
| --- | --- | --- | --- |
| Minor | aidlc/spaces/default/intents/261130-time-grid-engine/construction/u7-viewer-recorded-mode/infrastructure-design/traceability.json; nfr-requirements/tech-stack-decisions.md > NFR8.2; nfr-design/performance-design.md > P1 step 5; infrastructure-specification.md; cicd-pipeline.md > Stage 5 | **The mapping is incomplete in four places.** (a) `traceability.json` lists 30 ids; the NFR requirements and the NFR design have 31. NFR8.2 (page behaviour tested as it is built, with the Chrome checks run by `check-recorded.sh`) has no row. (b) The NFR3.1 row says Stage 5 shows "no engine, bridge or worker change". Stage 5 has no such step. Stage 4's `git diff --name-only <candidate>..HEAD` checks only that later commits are documents. P1 step 5 of the NFR design (an empty `git diff --stat main..HEAD` over the engine, bridge and worker/loader files) is missing from the pipeline. (c) The NFR9.2 row cites "no new external package; `Cargo.lock` path edges only" in the infrastructure specification. Neither phrase appears in any of the three documents (S11 of the NFR design has them). (d) The NFR7.3 row cites the script's pins and shell discipline; Bash 3.2 syntax is not stated in the three documents. | Add an NFR8.2 row. Add the empty-diff proof to Stage 5 (or to the candidate stage). Add the `Cargo.lock` and Bash 3.2 sentences to the infrastructure specification, or point the rows to S11 and P3. |
| Minor | infrastructure-specification.md > Deployment (Resource sizing); `dist/viewer`, `dist/viewer/bridge`, `fixtures/grid/`, `target/` | **The size figures are wrong.** The specification says each recorded variant is "about 3 MB (the viewer's wasm about 1.3 MB, the engine module about 1.2 MB … embedded fixtures of about 0.3 MB)". I measured `dist/viewer` at 1.6 MB: the viewer wasm is 1,267,498 bytes and the engine module `timetravel_bridge_bg.wasm` is 311,899 bytes (0.3 MB, not 1.2). The 16 fixtures are 206,285 bytes (plus about 26 KB for the two pin fixtures). A recorded variant is therefore about 1.9 MB, and the fixtures grow the viewer wasm itself. The disk estimate ("some hundreds of megabytes") does not include the instrumented coverage build of the viewer crates with the feature on; `target/` is 11 GB today, of which `llvm-cov-target` is 722 MB for the engine scope alone. | Correct the figures (and say the fixtures are inside the viewer wasm). Include the coverage build in the disk estimate, or say it is measured at the checkpoint with the 54 GiB free. |
| Minor | cicd-pipeline.md > Stage 5, "The live-path wait"; measure/serve.mjs `startServer` `override`; project.md B7 carry-forward ("every measure script run must carry a hang guard") | **Two pipeline points on waiting.** (a) Stage 5 runs `node measure/browser-checks.mjs` and `node measure/frame-rate.mjs` directly. The B7 carry-forward says every measure-script run carries a hang guard; the pipeline says it follows the B7 lessons, but names a guard only for the `check-recorded.sh` browser steps. `frame-rate.mjs` has its own 20-minute stop; `browser-checks.mjs` has no stated outer limit. (b) The live-path wait awaits a promise the loader must settle. The document does not say what settles it when the loader response fails (a 404, a script error), so the "no waiting without a limit" rule would be broken exactly in the failure case; it only tests the delayed loader. The delay itself needs a mechanism: `serve.mjs`'s `override` is a synchronous function that answers at once with a fixed body, so a held response needs a change to it or a small proxy server in `recorded-checks.mjs`, while the infrastructure says the tool is reused unchanged. | Say how the Stage 5 runs of `browser-checks.mjs` and `frame-rate.mjs` are limited (a wrapper with a limit, or the script's own limits, and the exit status when they fire). Say the promise rejects on a failed or timed-out loader and that this is tested (a 404 loader gives the failed-start message, not a hang). Name the delay mechanism and whether `serve.mjs` is changed. |
| Minor | cicd-pipeline.md > Stages, "Proposals for the owner at the code-plan approval"; project.md B7 carry-forward | **The gates and the owner's proposals are not cleanly separated.** B7 had an explicit "Plan approval" gate before anything was built; the U7 stage table has none, yet the last section speaks of "the code-plan approval". The two proposals are flagged, but the second ("run the delivery check on the candidate and on merged `main`, as in B7") is already a required gate in Stages 5 and 9, and the B7 carry-forward makes a full delivery run on the merged commit a rule, not an option. Only the post-merge `check-recorded.sh` is new. | Add a plan-approval row before Stage 2. Keep one proposal (the post-merge `check-recorded.sh`) and state that the delivery runs follow the carried rule. |

### Validation Tool Results

| Tool | Result | Interpretation |
| --- | --- | --- |
| `traceability.json` against the NFR requirements and the NFR design | Valid JSON; 30 ids, all `OK`; each id present in the requirements; NFR8.2 absent; the named sections exist (Deployment, Infrastructure services, Shared infrastructure, Stages 5, Build and test commands, Evidence packaging, Metrics, Alerts, SLIs and SLOs, Logs and tracing) | Complete apart from the first finding. |
| Trunk precedent: `scripts/check.sh` `build_viewer` (`trunk build --release --offline --locked --features measure --dist "$MEASURE_DIST" --html-output index.html "$MEASURE_PAGE"`), `Trunk.toml` (the `pre_build` hook, `[build] target`), `crates/timetravel-viewer/index.html` and `index-measure.html` (`copy-dir` of `../../target/viewer-bridge`, `copy-file` of the loader files) | The same command shape builds a second page into its own folder with a feature; the hook builds the engine module for every `trunk build`; the `copy-dir` and `copy-file` links are relative to the html file, which sits in the same folder | The recorded build commands work as claimed; `dist/` and `target/` are git-ignored. |
| `scripts/check.sh` structure | `build_viewer` ends with `check_measure_names "$SHIPPED_DIST" absent`; one line for `check-shipped-markers.sh` fits after it with no other step changed | Confirms "one marker-check call". |
| `measure/serve.mjs`, `target/debug/timetravel` | `--root`, `--port` (0 allowed), `127.0.0.1` only, prints the bound URL; the binary `target/debug/timetravel` exists and is what `cargo build --workspace --locked` builds | Ports 8081 and free ports, and `make-fixture.mjs`'s default binary, are right. |
| README delivery parity | The delivery check compares only blocks marked `<!-- delivery-step: … -->` (five today); an extra section without markers is not compared | The README section for the recorded variant does not affect the delivery check. |
| Sizes: `du`, `ls -l` on `dist/viewer`, `dist/viewer/bridge`, `fixtures/grid`, `target`, `df` | 1.6 MB, 311,899 bytes engine module, 206,285 bytes fixtures, 11 GB, 54 GiB free | Basis of the sizing finding. |

**Evidence checked (not findings).**

- Everything the NFR design requires of the infrastructure is present: the four variants and folders, the build commands with `env -u` for the plain build, ports 8080 and 8081, `target/check-recorded/` reports, the prerequisites and the order `check.sh` then `check-recorded.sh`, the stale `dist/viewer` check, the marker script (which fails on an empty list, an unreadable directory or fewer than 18 names), the fixture tool with its default binary, the exports of `delivery-smoke.mjs` and the contrast helper, and the owner's live-wait decision (S6) with its delayed-loader test and the unrequested loader, worker and engine at `/?recorded`.
- Pipeline: the candidate is the final code commit and later commits change documents only; evidence runs in a fixed order; independent review; Bolt checkpoint verify and ask; squash merge; post-merge `check.sh`, `check-recorded.sh` and a full delivery run; branch deletion and learnings. The two owner proposals are marked as proposals.
- Monitoring: aims are reported and not gates (five and ten minutes, frame rate, size); the marker check and the delivery run (**Full run: yes**) are the failing conditions; the logs match the functional design and the NFR design (`console.info` per applied miss, `console.error` for the broken set, nothing else logged).
- Honesty and leftovers: no claim that `check.sh` covers the feature-gated tests (S4 says it does not and the pipeline reports the two commands separately); headless Chrome only with the unverified items carried; counts 16 plus 2 equal 18 and ports 8080/8081 are consistent; `recorded-loader.js` appears in no infrastructure document (the functional design records the refinement as A18 and C5).
- No Major or Critical finding is open. I changed no artifact; this review is the only file written.

### Findings

| ID | Severity | Location | Finding | Required action | Status |
|---|---|---|---|---|---|
| - | - | - | No findings | No action required | Resolved |
