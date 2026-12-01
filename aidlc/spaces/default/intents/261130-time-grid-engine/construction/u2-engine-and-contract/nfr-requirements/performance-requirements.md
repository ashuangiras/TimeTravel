# Performance Requirements — u2-engine-and-contract

How fast the complete engine answers, for Bolt 2 (unit U2). The typical-request target carries over from the project requirements and U1; U2 adds measured baselines for the heavy cases the contract now allows. Every requirement has a detailed ID that extends its inception ID (NFR3.1 extends NFR3). Nothing here is a merge gate. IDs of U1 are written "U1 NFRx.y" wherever they are mentioned; every U2 ID is defined once, in one file.

## Sources

- **REQ** `../../../inception/requirements-analysis/requirements.md`: NFR3 (engine speed), NFR4 (viewer smoothness), NFR5 (browser support), NFR6 (accessibility).
- **NQ** `nfr-requirements-questions.md`: Q2 (speed, answered A), Q3 (response size and memory, answered A).
- **FD** `../functional-design/rules.md` and `functional-spec.md`: the pattern-per-group-size method (BR4.2), the 200,000-position guard (BR4.9), the wide-arithmetic fallback (BR5.2) and the superseded browser checks (BR6.5).
- **U1** `../../u1-walking-skeleton/nfr-requirements/performance-requirements.md` and the B1 measurements (native p95 0.110 ms; bridge p95 0.275 ms in Chrome and 0.340 ms in Firefox).

## Engine speed

| ID | Requirement | How it is verified | Source |
|----|-------------|--------------------|--------|
| NFR3.1 | The typical request is the default two-bar request: start bar 1, two bars, 120 quarter-note BPM, 4/4 grouped 1+1+1+1, 48 kHz, divisions 2 to 6. Its warm 95th-percentile (p95) time stays **under 50 ms** through the native library and through the initialized WebAssembly bridge, including conversion of the result. | The measurement tools from U1, run at the U2 checkpoint on the owner's M1 Pro MacBook; runs, p50, p95, machine and browser version recorded. | REQ NFR3, NQ Q2 |
| NFR3.2 | Warm p50 and p95 are measured through the native library and through the initialized bridge, after warm-up, over repeated requests, with the result conversion included on the bridge path. Start-up of the WebAssembly module is measured separately and is not part of any request figure. | Same tools and report layout as U1; the report states the number of runs. | REQ NFR3, NQ Q2 |
| NFR3.3 | Baselines are recorded for the heavy cases (NFR3.4) natively and through the bridge. U2 sets no new numeric target before the baseline has been reviewed; new targets are proposed from the baseline for the owner's approval at the U2 checkpoint. | The checkpoint report lists each case with its p50 and p95 and the proposed targets. | NQ Q2 |
| NFR3.4 | The measured cases are exactly these, each named by its letter in every report: **(a)** the typical request (NFR3.1); **(b)** the typical request with the wide-arithmetic fallback forced (NFR3.5); **(c)** 200,000 positions alone: one bar in 4/4 grouped 1+1+1+1 at 120 quarter-note BPM and **192 kHz** with division 50,000 (a 96,000-frame beat, 50,000 positions in each of four spans); **(d)** the 10,000-bar ruler with no divisions in 4/4; **(e)** the **largest ruler**: 10,000 bars of 32/4 grouped as 32 single beats with no divisions (320,000 beat-span entries, the contract's bound); **(f)** the combined maximum case: **10,000 bars in 4/4 at 120 quarter-note BPM and 48 kHz with division 5**, exactly 200,000 positions (20 per bar); **(g)** a request **rejected for size**: the same as (f) with division 6 (24 per bar, 240,000 positions), measured for speed only, to show that refusal is fast and that nothing was expanded. | One named benchmark case per letter in the measurement tool. | NQ Q2, Q3 |
| NFR3.5 | **The test-only harness that forces the wide path** is an engine Cargo feature named `force-wide`, **off by default**. It changes only which path the exact-arithmetic module tries first; the wide path itself is always compiled and always used when a checked 128-bit step overflows. Only measurement and test builds enable it: the native measurement program through its own optional feature of the same name, and a separate measurement build of the bridge module (a second WebAssembly output, never copied into the shipped viewer, in the way U1's measurement viewer build is kept apart). Shipped library, command line tool and bridge builds never enable it: the pre-merge command builds them without it, lists their feature sets with `cargo tree -e features` and fails if `force-wide` appears, and fails if a marker string that the feature alone compiles into the engine is found in the shipped command line tool or the shipped bridge module, with a control build showing that the marker is found when the feature is on. | The checks in `scripts/check.sh` (NFR8.3). | NQ Q2 |
| NFR3.6 | Neither the 50 ms target nor any baseline is a merge gate. A miss is recorded with the measurement and a proposed fix. | Checkpoint report. | REQ NFR3 |
| NFR3.7 | **Handed to every later Bolt.** The baselines of NFR3.4 are the comparison point: a later Bolt that changes the engine's behaviour or the bridge re-measures the same cases (a to g) and reports any change. | Recorded as a handoff in `traceability.json`. | NQ Q2 |

## Viewer smoothness, browser checks and accessibility

| ID | Requirement | How it is verified | Source |
|----|-------------|--------------------|--------|
| NFR4.1 | **Not part of U2.** U2 builds no viewer, so no frame rate is measured here. The 60 FPS target stays a separate measured target for U5, U6 and U8. | Handoff in `traceability.json`. | REQ NFR4 |
| NFR5.1 | U2 changes what the viewer shows for some requests (tempo 121 is now a valid request, not a not-yet-supported error) and edits `measure/browser-checks.mjs` and the README accordingly (the Functional Design's notes: the checks E1, T1 and the error-line role check, and README line 5). At the U2 checkpoint the updated browser checks are **rerun in the browsers the developer agent can drive** (Chrome, and Firefox as in U1), the versions actually tested are recorded, and every browser not run (Safari, any Firefox check not run) stays marked **unverified**. | The checkpoint evidence lists each browser, its version and the result. | REQ NFR5, FD BR6.5 |
| NFR5.2 | **Handed to U5, U6 and U8.** Further browser-version records and manual checks belong to the Bolts that change the viewer. | Handoff in `traceability.json`. | REQ NFR5 |
| NFR6.1 | **Not part of U2.** No user interface is built in U2. | Handoff in `traceability.json`. | REQ NFR6 |

## Assumptions & Open Questions

- The numeric targets for the heavy cases are open until the baseline is reviewed at the U2 checkpoint (NFR3.3). [NQ Q2]
- The measurement tools (U1's native timing program and browser measurement page) are extended with the cases a to g; where the code lives is decided in Code Generation, within the harness rules of NFR3.5. [assumption]
- If Cargo were found to enable `force-wide` for a shipped build despite the optional feature, the harness becomes a `cfg` flag set only on the measurement invocations; the checks of NFR3.5 stay the same. [assumption]
