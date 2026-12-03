# Monitoring Design — u7-viewer-recorded-mode

How the work of Bolt 8 is observed: what each check and run reports, what fails, and where the evidence is kept. Nothing runs as a service, so "monitoring" is the output of the commands, their exit status and the reports they leave. Every target below is a measured aim unless it says **fails**.

## Sources

- **NFR design** `../nfr-design/performance-design.md` (P1 to P5) and `security-design.md` (S1 to S11); **NFR requirements** `../nfr-requirements/`; **FS** `../functional-design/functional-spec.md` (D3, X, V, P).
- **B7 baselines** `docs/checkpoints/b7-u8-local-delivery.md` and the B7 checkpoint evidence; **U8's monitoring design** `../../u8-local-delivery/infrastructure-design/monitoring-design.md` (the report pattern).

## Metrics and KPIs

| Metric | Source | Threshold | Why it matters |
|--------|--------|-----------|----------------|
| `check.sh` result and time | `bash scripts/check.sh` | PASSED; aim about 5 min (B7: 6 min 34 s on the branch, 7 min 16 s on `main`); not a gate | The registered verification command; the aim is kept and reported |
| Shipped-viewer Chrome checks | `node measure/browser-checks.mjs` | 96 of 96 pass, unchanged | Shows live behaviour did not move (NFR8.6) |
| Frame rate, five workloads | `node measure/frame-rate.mjs` | 60.0 FPS target; B7: 60.0 on all five, p95 16.7 to 16.8 ms; a measured target, not a gate | The shipped viewer's smoothness beside B7 (NFR4.1) |
| Shipped wasm size | `ls -l dist/viewer/*_bg.wasm` | Reported beside 1,267,498 bytes; growth explained; not a gate | The shipped additions are small (NFR4.2) |
| Marker check | `scripts/check-shipped-markers.sh dist/viewer` | **Fails** on any hit; **fails** on an empty list, an unreadable fixture directory or fewer than 18 names | Nothing of U7 in the shipped viewer (NFR10.4) |
| `check-recorded.sh` steps and total | The script's printed times | Aim about 10 min for the steps before coverage; coverage time on its own line; the full elapsed time; not a gate | NFR8.5 |
| Native tests with the feature on | The script's native step | All pass, including the existing suites; the count is reported | Proves live is unchanged and U7's logic works (NFR8.1) |
| Coverage of the viewer crates with the feature on | The script's last step | Reported; the engine floor of 80% stays on the engine | NFR8.3 |
| Recorded Chrome checks | `measure/recorded-checks.mjs` | Every check PASS; the count and the list are reported | FS V1, V2, V4; banner and accessibility checks (P4) |
| Requests seen in recorded mode | The recorded checks' observation | Zero workers and nothing under `bridge/` at `?recorded` | AC6.3.1, NFR10.8 |
| Banner contrast ratio | `measure/contrast.mjs` through the recorded checks | Reported; 4.5:1 is the design aim, not a gate | NFR6.2 |
| Delivery check | `scripts/verify-clean-checkout.sh <commit>` | **Full run: yes**; about 4 to 4.5 min at B7; step times recorded, never gated | The README gained a section; the delivery path must still hold |
| Unverified items | The browser-support record | Listed, not shrunk without evidence | NFR5.1 |

## Alerts (what stops or flags the work)

| Alert | Condition | Severity | Routes to |
|-------|-----------|----------|-----------|
| Marker hit | The shipped viewer contains a U7 marker or a fixture name | Fails `check.sh` | The developer, with the string and the file named |
| Bad fixture name | `build.rs` or `make-fixture.mjs` rejects a name | Fails the build or writes no file | The developer, with the file named |
| Not a valid result | `make-fixture.mjs` gets a nonzero exit, stderr output or an error result | No file is written | The developer, with the reason |
| Stale or missing `dist/viewer` | `check-recorded.sh`'s first step | Fails | The developer: run `bash scripts/check.sh` |
| Hang guard | A browser step exceeds its limit (900 s default) | Fails the step, naming it | The developer; the process group the step started is stopped |
| Port in use | A server cannot bind | Fails the step | The developer |
| Chrome missing | No Chrome found | Browser steps **not run**, exit 3, never a pass | The developer |
| A recorded check fails | Any FAIL in the recorded checks | Fails the script, naming the check | The developer |
| Shipped-viewer figure moved | A frame-rate, size or check result differs from B7 | Reported with a proposed fix; not a gate | The owner, at the checkpoint |
| Delivery run not full | `verify-clean-checkout.sh` is not "Full run: yes" | `main` is not accepted | The owner, at the post-merge record |
| Script ran over its aim | `check.sh` over five minutes or `check-recorded.sh` over ten | Reported only | The owner, at the checkpoint |

## SLIs and SLOs

| SLI | SLO target | Measurement window |
|-----|------------|--------------------|
| `check.sh` passes on the candidate commit and on merged `main` | PASSED on both | The B8 checkpoint and the post-merge run |
| Shipped-viewer Chrome checks pass | 96 of 96 | The candidate commit |
| Recorded Chrome checks pass | All of them, with the browser steps run (not "not run") | The candidate commit, on the plain and test variants |
| Delivery check on the candidate and on merged `main` | Full run: yes, passed, both | The candidate commit; the merged commit |
| Marker check on `dist/viewer` | Zero hits | Every `check.sh` run |
| No request to the engine in recorded mode | Zero worker and `bridge/` requests, on hits, misses and the broken set | The recorded checks |
| The aims | `check.sh` about 5 min, `check-recorded.sh` about 10 min; reported, never gated | Each run |

## Logs and tracing

- **In the page.** One `console.info` line per applied miss (`TimeTravel recorded mode: no recorded response matches this request: <request text>`); one `console.error` line when the set cannot be built (the text of the M5 alert). Nothing else is logged by U7, in either mode. The recorded checks expect those lines where a miss or a bad set is deliberate and fail on any other warning or error.
- **In the scripts.** `check-recorded.sh` prints each step, its time, the variable state of `TT_RECORDED_EXTRA_DIR` per build, the tool and Chrome versions, "Browser checks: ran" or "not run", the total against the aim, the coverage time and the full elapsed time. It writes the same text to a plain-text report under `target/check-recorded/`, named by commit and UTC time, and **edits no tracked file**. The Chrome script lists PASS or FAIL for each check with what it saw.
- **Dashboards and tracing.** None. The checkpoint evidence file (`checkpoint-evidence.md` in the unit record) and `docs/checkpoints/b8-u7-viewer-recorded-mode.md` carry the figures, copied by hand from the reports, beside the B7 baselines.
