# Performance Design — u7-viewer-recorded-mode

How the performance and browser requirements of Bolt 8 are met: what is re-measured on the shipped viewer, why nothing is measured in recorded mode, how `scripts/check-recorded.sh` reports its time, and how the accessibility and browser checks are built. Nothing here is a merge gate; every figure is a measured target reported with a proposed fix if it looks unsafe.

## Sources

- **NFR** `../nfr-requirements/performance-requirements.md` (NFR3.1, NFR4.1 to NFR4.3, NFR5.1, NFR5.2, NFR6.1 to NFR6.3), `tech-stack-decisions.md` (NFR8.4 to NFR8.6) and `security-requirements.md`.
- **FS** `../functional-design/functional-spec.md` (rules D, B, I, V, P) and `frontend-components.md`; **RUL**: U7 is a `ui` unit, so Functional Design wrote no `rules.md`.
- **NQ** `nfr-design-questions.md` (the settled items at its head, Q1 A, Q2 A and the confirmation notes of 2026-12-03).
- **Baselines (B7)**: 60.0 FPS on all five workloads (p95 16.7 to 16.8 ms, 0 frames over 20 ms), 96 of 96 Chrome checks, the shipped wasm file of 1,267,498 bytes, `check.sh` at 6 min 34 s on the branch and 7 min 16 s on `main`.
- **Tools** `measure/frame-rate.mjs`, `measure/browser-checks.mjs`, `measure/cdp.mjs`, `measure/delivery-smoke.mjs`, `measure/serve.mjs`.

## Design decisions

### P1. The shipped-viewer evidence, in a fixed order (NFR4.1, NFR4.2, NFR3.1, NFR8.6)

The checkpoint runs these, each alone, in this order, and reports them in one table of the form *figure | B7 | B8 | difference*:

1. `bash scripts/check.sh`. Builds `dist/viewer` and `dist/viewer-measure`; must pass with its steps unchanged (the marker check of the security design is the one addition). Its time is reported against its five-minute aim.
2. `node measure/browser-checks.mjs`. The existing checks against the shipped build, 96 today; must pass unchanged. Run separately from `check-recorded.sh` and outside its aim.
3. `node measure/frame-rate.mjs`. All five workloads once, with its 10 s frame wait and 20-minute stop; reported beside 60.0 FPS and p95 16.7 to 16.8 ms. A measured target, not a gate.
4. The size of the viewer's wasm file in `dist/viewer` (one `ls -l` of `*_bg.wasm`), beside 1,267,498 bytes with the difference and an explanation of any growth. The only shipped additions are the optional `source` on a tile and the selection's copy and one read-model accessor.
5. A no-engine-change proof: `git diff --stat main..HEAD` over `crates/timetravel-engine`, `crates/timetravel-bridge` and the worker and loader files (`bridge-*.js`) is empty.

Chrome version, commit, date and run mode are recorded with the figures; the reviewer does not reproduce them.

### P2. Nothing is measured in recorded mode (NFR4.3)

No latency, frame-rate or size figure is taken in recorded mode, and no `measure`-feature mark or counter is added for it. The cost facts are design facts only: the `RecordedSet` is built once at start-up from the embedded files (about 270 KB of JSON for 18 fixtures); a lookup is one hash probe on the request's key; an answer is delivered one animation frame after its request. The recorded checks assert behaviour (hit, miss, source labels, no engine), never speed.

### P3. `scripts/check-recorded.sh` reports time as a measurement (NFR8.5)

- **Steps, in order, with rough expectations (estimates to be replaced by the first measured run):** a stale-build check and tool check (a second); building the command line tool (`cargo build --workspace --locked`, seconds when warm); the plain recorded build (about a minute); the native suites of the two viewer crates with the feature on, with the existing tests that prove live is unchanged (a few minutes) and clippy with the feature (under a minute); the marker proof; the test variant: the walkthrough's request texts, the fixtures made by `measure/make-fixture.mjs`, and its build (about a minute and a half); the Chrome checks (a few minutes); then, last, the coverage of the viewer crates with the feature on.
- **Tool pins, offline, shell:** the script checks the pinned tool versions as `check.sh` does by reading `scripts/tool-versions.env` (unchanged), runs every cargo and trunk command with `--offline` and `--locked`, uses no network, and keeps to the Bash 3.2 syntax the other scripts use.
- **What it prints:** each step's time as it ends; after the Chrome checks, the total of the steps so far against the ten-minute aim; then the coverage step's time on its own line; then the **full elapsed time of the whole script**. A run over the aim says so and drops nothing; it never fails for time.
- **Hang guards:** every browser step has a guard of 900 s by default. The variable names are `TT_RECORDED_TIMEOUT` for the default and `TT_RECORDED_TIMEOUT_<STEP>` for one step (the step name in capitals); an unset variable means 900. The guard follows the pattern of `scripts/verify-clean-checkout.sh`: the step runs in a job-control subshell with its process group recorded and a timer that stops only that group; a guard that fires fails the step naming it. The Chrome script's own page waits keep the limits of `cdp.mjs`.
- **Order and prerequisites:** it needs the shipped build that `check.sh` leaves in `dist/viewer`; it fails at its first step, naming `bash scripts/check.sh`, if `dist/viewer` is missing **or older than the sources** (any file under `crates/` newer than `dist/viewer/index.html`). It needs Node 22 or later and Chrome for its browser steps (P5).
- **Exit status:** 0 when every step ran and passed; 1 for a failed step (naming it); 2 for a usage error; 3 when the browser steps were not run (no Chrome), which is never a pass. A summary line says "Browser checks: ran" or "Browser checks: not run (no Chrome found ...)".

### P4. Accessibility checks of the banner (NFR6.1 to NFR6.3)

`measure/recorded-checks.mjs` runs every check and lists PASS or FAIL for each, as `browser-checks.mjs` does. For the banner:

| Check | What it asserts | Variant |
|-------|-----------------|---------|
| Banner in words, every state | The banner's text **contains the words** "RECORDED RESPONSE": `RECORDED RESPONSE MODE: no response shown yet ...` when empty (B1), `RECORDED RESPONSE: <name> ...` after a hit (B2) and with the extra `Also from:` line when other fixtures were used (B3); the same text while an update is pending (read in the same task as the click, before the next frame), after a **failed update** (the Chrome check produces it with a miss that leaves the previous grid, X1; a fixture holding an error outcome cannot be made by `make-fixture.mjs`, so the error-outcome answer is tested natively, FS L3) and after a miss with no grid. | plain; test for B3 |
| Not by colour or position alone | The words are in the DOM text (not an image, not a pseudo-element), so the meaning does not depend on colour. | plain |
| Contrast | The contrast ratio of the banner's text colour against its effective background (from computed styles) is computed and reported. A ratio below 4.5:1 is reported as below the aim; as with the existing contrast check it is a design aim, not a pass or fail check (REQ NFR6). **The existing contrast method is reused, not rewritten:** its helper moves from `measure/browser-checks.mjs` into a small module, `measure/contrast.mjs`, which `browser-checks.mjs` imports (its output unchanged; the 96 checks still pass) and `measure/recorded-checks.mjs` uses for the banner. | plain |
| Miss announced | An unmatched Update raises the alert of FS X1 in the alert region, announced as text ("No recorded response matches these settings."), with focus left on Update grid (AX-39). | plain |
| Banner not announced | The banner element has no `role` of alert or status and no `aria-live`, and no ancestor live region; after a new "Also from" name the live regions' text has not gained the banner text (FS B4). | test |

### P5. Prerequisites and the browser record (NFR5.1, NFR5.2)

- **Prerequisites:** the README lists Node 22 or later and Google Chrome beside the command. The Chrome path is found as `measure/delivery-smoke.mjs` finds it (`TT_VERIFY_CHROME`, else the usual macOS place). With no Chrome the Chrome script prints `not run: no Chrome found at ...` and exits 3; `check-recorded.sh` records its browser steps as **not run**; the native steps still run.
- **Browser record:** `docs/browser-support.md` gains a row for the checkpoint's runs (the recorded checks and the shipped-viewer re-run) with the commit, Chrome version, headless run mode, date and the checks actually run, and keeps every item listed as unverified there: Safari, VoiceOver and other screen readers, Firefox after B2, normal windows, a real trap outside headless Chrome and Node, the 164-frame walkthrough.
