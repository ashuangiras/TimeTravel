# NFR Design Questions — u8-local-delivery

Reference: the NFR Requirements of this unit (`../nfr-requirements/security-requirements.md`: NFR9.1, NFR9.2, NFR10.1 to NFR10.3; `tech-stack-decisions.md`: NFR5.1, NFR5.2, NFR6.1, NFR7.1 to NFR7.4, NFR8.1, NFR8.2), the unit definition (`../../../inception/units-generation/unit-of-work.md`, U8) and the delivery files that exist (`README.md`, `scripts/setup-tools.sh`, `Trunk.toml`, `measure/cdp.mjs`, `measure/serve.mjs`, `measure/browser-checks.mjs`).

Settled already, so not asked again:
- **The script's shape.** `scripts/verify-clean-checkout.sh` is a shell script outside `check.sh`. It takes the commit to verify (default `HEAD`), clones it into a fresh directory under `target/`, and runs these steps in order, each timed: tool versions and Cargo-configuration check, setup (`scripts/setup-tools.sh`, as documented), build, the command line run of the AC6.1.1 request, the viewer build, serve, browser smoke, cleanup. It stops at the first failing step and names it, prints a summary of every step, and uses the omit options `--skip-setup` and `--skip-browser` as NFR10.2 says.
- **The AC6.1.1 step** runs the README's own command (`cargo run -q -p timetravel-cli --bin timetravel` with the request on standard input) in the clone and requires exit 0, one parseable result line, empty standard error, first frame 0, 96,000 frames (end frame 96,000 exclusive) and first nonzero ticks at frames 4,800 and 4,000.
- **The browser smoke** drives headless Chrome through the existing `measure/cdp.mjs` helpers (Node 22 or later): the viewer opens to its empty state; Update grid renders the default grid (two bars, rows 1/2 to 1/6), which proves the worker and WebAssembly assets load; the console stays empty. It is the only step that needs Chrome.
- **Cleanup.** The scratch clone is removed on success and kept, with its path printed, on a failure; the server's port is freed.
- **Evidence.** Every run prints the commit, the machine, the installed tool versions, the Cargo-configuration check, the reuse of the Cargo cache and each step's time and result.

Four choices are left.

## Q1. [Architect] How does the script stay equal to the README (NFR7.4)?

Context: a command that is changed in the README but not in the script (or the other way round) is the main way delivery documentation goes wrong. NFR7.4 requires that a mismatch fails the run with the step named; only the mechanism is open.

- A. **The script reads its commands from the README.** The README's path marks each delivery command in a fenced block with a step name (for example a fenced `bash` block preceded by a comment line `<!-- delivery-step: build -->`), and the script runs exactly the text it finds. The README is the single source: there is nothing to compare, and a command missing from the README stops the run. Recommended
- B. **The script holds its own list and compares.** The script keeps its commands in one list and, before running, checks that each command text appears verbatim in the README's path; a difference fails the run at the comparison.
- C. **A comparison in `check.sh`.** As B, but the comparison runs in the pre-merge command so it is caught at every merge. Adds a step to `check.sh`.
- X. Other (please specify)

[Answer]: Option 2. Keep an explicit command list in the script and verify that each command appears verbatim in the README's marked blocks before running it, which catches drift without executing Markdown as shell input. (2026-12-03T10:34:18Z, **Mode:** chat)

## Q2. [Architect] How does the serve step handle the port?

Context: the documented serve command is `trunk serve --offline`, which listens on `127.0.0.1:8080` (from `Trunk.toml`). The delivery check starts that command in the scratch clone. If something else already uses port 8080 on the machine, the command fails or the smoke reaches the wrong server.

- A. **Run the documented command unchanged and require port 8080 to be free.** Before serving, the script checks that nothing listens on `127.0.0.1:8080` and stops with a clear message if something does. The documented command is exactly what runs. Recommended
- B. **Pick a free port and pass it** (`trunk serve --offline --port <free>`). Never collides, but the command that runs differs from the documented one.
- C. **Not serve with Trunk:** serve the built `dist/viewer` with the existing `measure/serve.mjs` on a free port. Reliable, but it does not run the documented serve command.
- X. Other (please specify)

[Answer]: Option 1. Run the documented `trunk serve --offline` on `127.0.0.1:8080`; if the port is occupied, fail clearly; clean up only the server process this run started. (2026-12-03T10:34:18Z, **Mode:** chat)

## Q3. [Quality] Does the browser smoke also inspect requests and storage (NFR9.2)?

Context: the NFR Requirements recorded the inspection of the page's and worker's network requests and storage areas as an addition beyond your Q2 answer, waiting for your confirmation. It reuses what `measure/browser-checks.mjs` check X1 already does and adds a few seconds.

- A. **Keep it.** During the smoke the script lists every request of the page and its worker (each must be to `127.0.0.1` and for one of the viewer's own files) and checks that no storage area is used. It shows the delivered viewer is local and keeps nothing. Recommended
- B. **Drop it.** The smoke only checks the empty state, the default grid and the empty console; U5's check X1 remains the evidence for requests and storage.
- X. Other (please specify)

[Answer]: Option 1. Keep the page and worker request checks and the storage check. Report which requests and storage surfaces the harness actually observed. If Trunk opens a same-origin dev-server connection, identify it separately from viewer asset requests. (2026-12-03T10:34:18Z, **Mode:** chat)

## Q4. [Quality] Where is the run's evidence kept?

Context: the script prints everything to the terminal. The evidence has to reach the checkpoint evidence and `docs/browser-support.md`, and the later run on the merged `main` commit has to be comparable with the candidate run.

- A. **The script also writes a plain-text report** to `target/verify-clean-checkout/<commit>.txt` (not committed), with the same content as the printed summary. I copy what matters into the checkpoint evidence and into `docs/browser-support.md` by hand, naming the report. Recommended
- B. **The script updates `docs/browser-support.md` itself** with the run's entry. Fewer manual steps, but a script that edits a committed document is harder to trust and review.
- C. **Terminal output only,** pasted into the evidence.
- X. Other (please specify)

[Answer]: Option 1. Write the plain-text report under `target/verify-clean-checkout/`, keyed by commit. Copy the relevant results into the checkpoint evidence and browser record without the script editing tracked files. Record whether setup ran or was skipped and whether build downloads were allowed. (2026-12-03T10:34:18Z, **Mode:** chat)

## Consolidated Summary Confirmation

Summary of what the NFR Design will say (Q1 option 2, Q2 option 1, Q3 option 1, Q4 option 1, with your clarifications). Only `security-design.md` and `traceability.json` are produced: the performance, scalability, reliability, observability and logical-components designs do not apply to a `packaging` unit.

| Area | Design |
|------|--------|
| The steps (NFR7.2, NFR7.3, NFR8.2, NFR10.2) | `scripts/verify-clean-checkout.sh [--skip-setup] [--skip-browser] [<commit>]` runs, each timed and named: 1 tool versions and Cargo-configuration check, 2 README parity, 3 clone of the exact commit, 4 setup, 5 build, 6 the AC6.1.1 command line run, 7 viewer build, 8 serve, 9 browser smoke, 10 cleanup. It stops at the first failing step and names it. Exit 0 only when every step passed; with an omit option the summary says "passed with omitted step: <name>". The two recorded runs (candidate and merged `main`) use no omit option. |
| README parity (Q1, NFR7.4) | The script keeps one explicit list of its commands. Before it runs anything, it checks that **each command appears verbatim** inside the README's **marked delivery blocks** and stops, naming the step, if one does not. Markdown is never executed as shell input. |
| Setup (NFR10.3) | `scripts/setup-tools.sh` is run as documented (it contacts the Rust distribution server even when tools are present, so it needs the network); `--skip-setup` leaves it out. The report records whether setup ran or was skipped and the tool versions before and after (the same). |
| Build and downloads (NFR9.2) | The clone builds with an empty build folder and the shared Cargo cache; the report records whether any crate was downloaded and which, i.e. whether build downloads were allowed. |
| Command line step (NFR10.1) | The README's own command runs in the clone; the script requires exit 0, one parseable result line, empty standard error, first frame 0, 96,000 frames (end 96,000 exclusive) and first nonzero ticks at frames 4,800 and 4,000. |
| Serve (Q2) | The documented `trunk serve --offline` runs in the clone on `127.0.0.1:8080`. If the port is already used the run **fails clearly** before starting anything. At the end the script stops **only the server process this run started** (it records its process id). |
| Browser smoke (Q3, NFR5.2, NFR9.2) | Headless Chrome through `measure/cdp.mjs` (Node 22 or later): the viewer opens empty; Update grid renders the default grid (which proves the worker and WebAssembly assets load); the console is empty. The smoke also lists the page's and the worker's requests (each to `127.0.0.1` and for one of the viewer's files) and checks that no storage area is used, and **reports which requests and storage surfaces the harness actually observed**. If Trunk opens a **same-origin dev-server connection** (its live-reload channel) it is listed **separately** from the viewer asset requests. |
| Evidence (Q4) | A plain-text report is written to `target/verify-clean-checkout/<commit>.txt` (untracked), with the printed summary: commit, machine, tool versions, Cargo-configuration check, reuse of tools and cache, setup ran or skipped, downloads, every step's time and result, and what the smoke observed. The script **edits no tracked file**; the results are copied by hand into the checkpoint evidence and `docs/browser-support.md`, naming the report. |
| Cleanup (NFR10.3) | The scratch clone is removed on success and kept, with its path printed, on failure; `git status` of the working tree is the same before and after. |

Does this all look correct before I generate the artifacts?

- Looks correct
- Request changes

[Answer]: Looks correct
