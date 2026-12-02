## Review

**Verdict:** READY
**Reviewer:** aidlc-architecture-reviewer-agent
**Date:** 2026-12-01T23:12:56Z
**Iteration:** 2
**Verdict Dictated:** no

All 3 Major and 8 Minor findings from iteration 1 are fixed. I checked each fix against the current files and the repository.

- **Isolation headers and server:** Fixed. The documents now say the scripts call `startServer` with `isolated: false`, as `browser-checks.mjs` (line 156 and 159) and `frame-rate.mjs` (line 105) do. They state the coarser clock as a limit of the figures, and `serve.mjs` confirms the 100 µs against 5 µs difference. The `--root` command line is no longer named as the way the scripts are served.
- **Node guard check:**
  - The `.sh` change is now named: two more paths are passed.
  - The `data:` URL loading and the import-free constraint on the three cores are stated. The existing `wasm-guard-check.mjs` comment confirms the loader core is import-free.
  - The existing scenarios are adapted to a promise-returning bridge.
  - There is one case list with a proving layer per case.
  - The extra-field case is defined as a protocol failure.
  - The cap boundary cases (8,388,608 and 8,388,609) are listed.
  - The alert refers to the same list.
- **NFR10.12:** Fixed. It is re-mapped to the U1 bridge-guard meaning, marked OK, and points to the Node check and the Chrome rows.
- **50 ms target:** Fixed. The target stays on the native-and-bridge path. The worker round trip is reported only, in the Metrics row, the SLO, the alert and the traceability row.
- **Frame-time row:** Fixed. The invented run count is gone. The row uses the `--rounds` value, records the run mode, and states the exclusion rule.
- **`cdp.mjs` extension:** Fixed. The need to extend `cdp.mjs` for worker requests and console output is stated, and so is the gap if no worker session is obtained. This matches `cdp.mjs`, which attaches to a single page session.
- **Worker trap and start failure:** Fixed in intent. Both Chrome rows exist (see the new finding on the override response type).
- **NFR10.7:** Fixed. The worker-core cap cases are named in `cicd-pipeline.md` and in the traceability target.
- **Measurement-build command:** Fixed. The five places are listed, and `measure/README.md` does carry the old command twice (lines 77 and 91). The links in the pages are said to do the copying.
- **Viewer-core coverage command:** A command is named, but it brings the new finding below.
- **Content types:** Fixed. `serve.mjs` is verified (its `TYPES` table), and `trunk serve` is marked as not yet evidenced.
- **N/A treatment:** Fixed for NFR10.2 to NFR10.4 and NFR10.9. The omitted IDs are explained in the Assumptions section, and the 31 IDs match between `upstream_ids` and `coverage`.

I checked the two amended NFR Design sentences. SC4 (a field outside a type's declared fields is a protocol failure) and LC47 (the three cores are import-free, with dependencies as parameters) agree with the extension-table wording, with SC8's step-3 search for `engineMs`, and with LC40, where `bridge-worker.js` holds the imports. I did not run a Trunk build. The new findings are Minor.

### New findings

| Severity | Location | Finding | Required action |
|---|---|---|---|
| Minor | aidlc/spaces/default/intents/261130-time-grid-engine/construction/u5-viewer-session-and-timeline/infrastructure-design/cicd-pipeline.md > "Chrome checks and measurements", row "Worker trap and start failure (Chrome)"; infrastructure-specification.md > Assumptions, second bullet ("needs no change to `measure/serve.mjs`") | The real-trap row serves a replacement `bridge/timetravel_bridge.js` through the `override` hook. In `measure/serve.mjs` a forced response is always sent with `Content-Type: text/plain`. The worker loads the bridge glue by dynamic `import`, and a module script served as `text/plain` is refused. The replacement would therefore fail as a start failure, not as a trap. The assumption that `serve.mjs` needs no change is not true for this row. | Say that `override` must be extended (for example, an optional content type in the returned object, `text/javascript` for this case), and list `measure/serve.mjs` among the files changed. Remove it from the "no change" assumption. |
| Minor | aidlc/spaces/default/intents/261130-time-grid-engine/construction/u5-viewer-session-and-timeline/infrastructure-design/cicd-pipeline.md > step 5 and monitoring-design.md > Metrics, row "`timetravel-viewer-core` line coverage" | The command `cargo llvm-cov test -p timetravel-viewer-core --locked --summary-only` has no ignore pattern. `timetravel-viewer-core` depends on `timetravel-contract`, and its tests depend on `timetravel-bridge` and so on the engine. Their lines will appear in the report, and the TOTAL line would mix them in. The documents do not say which number is the viewer-core figure. | Say that the figure is read from the per-file rows under `crates/timetravel-viewer-core/` (or add an ignore pattern that keeps only that directory), and that the TOTAL line is not the viewer-core figure. |
| Minor | aidlc/spaces/default/intents/261130-time-grid-engine/construction/u5-viewer-session-and-timeline/infrastructure-design/traceability.json > coverage, rows NFR1.1 and NFR2.1 against NFR10.6 | NFR1.1 and NFR2.1 are N/A, with native tests as their evidence. NFR10.6 is OK on the strength of native tests alone. The same kind of evidence is treated two ways, which was the concern of the iteration 1 N/A finding for NFR10.2 to NFR10.4. | Treat the three alike: mark NFR1.1 and NFR2.1 OK with the native tests named as the target, or mark NFR10.6 N/A. |

### Prior findings

None.

### Findings

| ID | Severity | Location | Finding | Required action | Status |
|---|---|---|---|---|---|
| - | - | - | No findings | No action required | Resolved |
