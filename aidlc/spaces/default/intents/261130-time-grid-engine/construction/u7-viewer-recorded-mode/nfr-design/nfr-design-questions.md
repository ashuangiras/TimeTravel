# NFR Design Questions — u7-viewer-recorded-mode

Reference: the NFR requirements (`../nfr-requirements/`: NFR1.1 to NFR10.8 across `performance-requirements.md`, `security-requirements.md` and `tech-stack-decisions.md`, with the owner's answers and the confirmation notes of 2026-12-03), the functional design (`../functional-design/functional-spec.md`, rules M, L, D, X, S, B, I, V, P, and `frontend-components.md`), U6's and U8's NFR designs (`../../u6-viewer-navigation-inspector/nfr-design/`, `../../u8-local-delivery/nfr-design/`), and the carry-forward notes of `aidlc/spaces/default/memory/project.md`.

Settled already, so not asked again (each becomes a design decision in the artifacts):
- **The two variants and their folders.** The plain recorded build goes to `dist/viewer-recorded` and the test variant (with `TT_RECORDED_EXTRA_DIR`) to `dist/viewer-recorded-test`, both built offline and locked, from `index-recorded.html` with the feature `recorded` and `--html-output index.html`, as the measurement build is. Both carry the engine module files, because the plain address of a recorded build is live mode.
- **The shipped-viewer proof.** `check.sh` gains one step-3-style marker check: a short fixed list of strings (the banner, message and start-up texts, the `recorded` parameter handling, the recorded loader's name) plus **every fixture name read from `fixtures/grid/` and `fixtures/viewer/` at check time**; any hit in the shipped files fails the step and names the string and the file. A planted marker in a scratch copy proves it can fail.
- **The name rule** is one small Rust file included by both `build.rs` and the tests, so it is written and tested once.
- **Plain text everywhere.** The banner, the source line and the messages are made with Leptos text nodes, never raw markup.
- **The console line is `console.info`.** It is neither a warning nor an error, so the Chrome checks that fail on warnings and errors do not flag an expected miss, and Chrome shows it by default.
- **The Chrome checks** live in one new script, `measure/recorded-checks.mjs`, that reuses `measure/cdp.mjs` and the request and storage observation of `measure/delivery-smoke.mjs`; it runs every check and lists PASS or FAIL for each, as `browser-checks.mjs` does, and exits 3 ("not run") when Chrome is missing.
- **The walkthrough's requests** come from a native helper (an ignored test that uses the planner rig the tests already have) which writes the exact request texts under `target/recorded-test/`; no browser run is needed first.
- **Both variants are checked.** The plain variant for scenarios 1 to 7 and 14 and the live-versus-recorded comparison, the test variant for the multi-fixture, pin and bad-set checks (`check-recorded.sh` builds both; about a minute each).
- **The hang guards** are per browser step, 900 s by default, with an environment variable per step.
- **Not asked:** anything the owner has already decided (exact matching, the wording, the banner, the pin fixtures in `fixtures/viewer/`, no recorded-mode benchmark, the ten-minute aim).

Two choices are left.

## Q1. [Architect] Is there a small tool that turns a request into a fixture file?

Context: three things need a fixture file made from a request text: the two committed pin fixtures, the generated responses of the multi-fixture check (made at test time), and a developer who sees the console line of a miss and wants to keep that request (FD X6). A fixture file is the request as sent, a name, a description and the expected outcome, in U4's format.

- A. **One small Node tool, `measure/make-fixture.mjs`.** It takes a name, a description and the request text (from a file or standard input), checks the name against the rule (NFR10.2), runs the built command line tool to get the outcome, and writes the fixture file where asked (by default under `fixtures/viewer/`). `check-recorded.sh` uses it for the generated responses, the two committed pin fixtures are made with it, and the README documents it as the way to keep a missed request. It is one file with its own Node tests. Recommended.
- B. **No tool.** `check-recorded.sh` makes its test files with its own inline commands, and the README describes a manual recipe (run the command line tool, wrap the result in the format by hand). Fewer files, but the wrapping is written twice and a developer does it by hand.
- X. Other (please specify)

[Answer]: A. Add `measure/make-fixture.mjs` and reuse it for the two pin fixtures and the generated test fixtures. It validates the name, passes the exact request text to the built command line tool on standard input, and writes a fixture only after the tool returns a valid success result. Generated test fixtures stay out of tracked directories. (2026-12-03, **Mode:** chat)

## Q2. [Design] Which command does the README give for opening the recorded variant?

Context: the delivery path uses `trunk serve --offline` on `127.0.0.1:8080`, and the delivery check needs that port free. The measurement build is built with `trunk build` into its own folder and served by a small static server (`measure/serve.mjs`). `check-recorded.sh` serves its variants the second way on free ports.

- A. **Build, then serve statically.** The README gives the build command (`trunk build --release --offline --locked --features recorded --dist dist/viewer-recorded --html-output index.html crates/timetravel-viewer/index-recorded.html`) and `node measure/serve.mjs --root dist/viewer-recorded --port 8081`, and the address `http://127.0.0.1:8081/?recorded`. The same as the check script uses and as the measurement build; no dev server and no socket back to the build tool; port 8081 never clashes with the delivery check; a change needs a rebuild. Recommended.
- B. **`trunk serve`.** A `trunk serve` command for the recorded page on `127.0.0.1:8081`, which rebuilds as files change and so suits editing, but it is a debug build, runs a second long-lived server, and the page opens a dev-server connection that the request observation has to set apart.
- C. **Both documented**, A as the one the checks use and B as an editing aid.
- X. Other (please specify)

[Answer]: A. Document the separate `recorded` build and serve it with `measure/serve.mjs` on `127.0.0.1:8081`. Show both URLs, live mode at `/` and recorded mode at `/?recorded`, so developers can compare them from the same build. (2026-12-03, **Mode:** chat)

## Consolidated Summary Confirmation

Does this all look correct before I generate the artifacts?

- Looks correct
- Request changes

[Answer]: Looks correct

Confirmation notes (2026-12-03, **Mode:** chat): keep the name-validation and rendering tests distinct. A fixture name containing markup characters must fail validation. Plain-text rendering is tested separately by passing a markup-like string directly to the rendering boundary. For accessibility, check contrast and verify that the banner identifies recorded mode in words.
