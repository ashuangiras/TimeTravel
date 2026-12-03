# Security Design — u8-local-delivery

How the delivery check is built so that it cannot report success it did not earn, cannot change the machine beyond the documented setup, and keeps the README and itself equal. U8 is a `packaging` unit: it adds a shell script, a small Node smoke file, a marked set of command blocks in the README and a browser record, and **no product behaviour**. Only this document and `traceability.json` are produced; performance, scalability, reliability, observability and logical-components designs do not apply to a `packaging` unit.

## Sources

- **NR** `../nfr-requirements/security-requirements.md` (NFR9.1, NFR9.2, NFR10.1 to NFR10.3) and `tech-stack-decisions.md` (NFR5.1, NFR5.2, NFR6.1, NFR7.1 to NFR7.4, NFR8.1, NFR8.2).
- **NQ** `nfr-design-questions.md`: Q1 option 2 (an explicit command list in the script, checked verbatim against the README's marked blocks), Q2 option 1 (the documented `trunk serve --offline` on `127.0.0.1:8080`, fail clearly if the port is occupied, clean up only the process this run started), Q3 option 1 (request and storage checks kept, observed surfaces reported, a same-origin dev-server connection listed separately), Q4 option 1 (a plain-text report under `target/verify-clean-checkout/` keyed by commit, no tracked file edited, setup and downloads recorded), and the owner's confirmation details: README parity is checked against the **exact commit being verified**; **downloads allowed** is recorded separately from **downloads that occurred**; a run with an omitted step may report success for the steps it ran; the B7 candidate and merged `main` evidence must both come from **full runs**.
- **FS** The upstream `functional-spec` artifact does not exist for this unit (Functional Design was skipped: no business logic); the design reads back only the AC6.1.1 result that U1 and U2 fixed (`../../../inception/user-stories/stories.md`).
- **EX** `README.md`, `scripts/setup-tools.sh`, `scripts/tool-versions.env`, `Trunk.toml`, `measure/cdp.mjs`, `measure/serve.mjs` and `measure/browser-checks.mjs` (check X1 is the model for the request and storage inspection).

## Design

### Where each part lives

| Part | Where | Notes |
|------|-------|-------|
| The delivery check | `scripts/verify-clean-checkout.sh` in the repository; **the copy that runs the steps is the one in the working tree that was asked to verify the commit** | It reads the commit's own README and scripts from the clone, so what is verified is the commit, not the working tree. |
| The browser smoke | `measure/delivery-smoke.mjs`, run **from the clone** with the clone's `measure/cdp.mjs` | Uses the same Chrome driver the other `measure/` scripts use. No new dependency. |
| The command list and the marked blocks | The script holds one explicit list of the delivery commands; the README's path marks each delivery command block with a line `<!-- delivery-step: <name> -->` immediately before its fenced `bash` block | The README stays readable Markdown; the markers are invisible when rendered. |
| The record | `docs/browser-support.md` (hand-written from the report) and the report `target/verify-clean-checkout/<commit>.txt` (untracked) | The script edits **no tracked file**. |

### The steps and their order

The order puts the clone before the parity check, so parity is judged against **the exact commit being verified** and not the working tree.

| # | Step | What it does | Fails when | Requirements |
|---|------|--------------|------------|--------------|
| 1 | Environment | Prints the macOS version, the machine, each installed tool version (`rustc`, `cargo`, `trunk`, `wasm-bindgen`, `cargo-llvm-cov`, `node`, and Chrome when the smoke will run); checks that no `.cargo/config.toml` exists in the working tree or any parent, and that `CARGO_TARGET_DIR`, `RUSTFLAGS` and `CARGO_BUILD_*` are unset; prints `git status --short` of the working tree | A Cargo configuration or variable applies; a required tool is missing | NFR7.1, NFR10.1 |
| 2 | Clone | `git clone` of the named commit (default `HEAD`) into `target/verify-clean-checkout/<commit>/work` and `git checkout` of exactly that commit; prints `git rev-parse HEAD` of the clone; the clone has its own empty `target/` | The commit does not exist or the clone differs from it | NFR7.2, NFR10.1 |
| 3 | README parity | For each command in the script's list, finds the matching `<!-- delivery-step: ... -->` block **in the clone's README** and requires the command text to appear there **verbatim**; also requires every marked block to be in the script's list | A command is missing from the README, is different, or a marked block is not in the script's list: the step is named | NFR7.4 |
| 4 | Setup | Runs the clone's `scripts/setup-tools.sh` as documented, unless `--skip-setup`; records the tool versions before and after | The command fails (for example no network); versions changed | NFR10.3, NFR9.2 |
| 5 | Build | Runs the documented build command in the clone with its own empty `target/` and the shared Cargo cache; keeps the build log | The command fails | NFR10.1, NFR8.2 |
| 6 | Command line run | Runs the README's AC6.1.1 command in the clone and parses the single output line with `node` | Exit status is not 0, standard error is not empty, there is not exactly one parseable result line, the range does not start at frame 0 with 96,000 frames (end 96,000 exclusive), or the first nonzero ticks are not at frames 4,800 and 4,000 | NFR10.1 |
| 7 | Viewer build | Runs the documented viewer build command in the clone | The command fails | NFR7.1 |
| 8 | Serve | Requires nothing to listen on `127.0.0.1:8080`, starts the documented `trunk serve --offline` in the clone in the background, records its process id, and waits for `http://127.0.0.1:8080/` to answer | The port is in use (checked before anything starts); the server does not answer within the **hang guard** (not a performance gate, see below) | NFR9.2, NFR10.3 |
| 9 | Browser smoke | Runs `measure/delivery-smoke.mjs` against `http://127.0.0.1:8080/` unless `--skip-browser` (see "The browser smoke"); **not run** (not a failure) when no Chrome is found | The viewer does not open empty, Update grid does not render the default grid, the console is not empty, or a request or storage check fails | NFR5.2, NFR9.1, NFR9.2 |
| 10 | Cleanup | Stops **only the server process this run started** (by the recorded process id and its process group), confirms the port is free, removes the clone on success and keeps it, printing its path, on a failure; prints `git status --short` again and requires it to equal the first | A process this run started is still running, or the working tree changed | NFR10.3 |

**Time.** Every step prints its time and the total. Step times are **recorded, not gated** (NFR8.2). The only time limits are **hang guards** (the wait for the server to answer, 900 seconds by default, overridable by an environment variable) that stop a stuck step with a clear message; they are not performance targets and a slow correct machine passes by raising the limit.

### Pass, omitted step, not run, failed

A step ends in one of four ways, and the summary prints one of three results; nothing can print a plain pass unless every step ran and passed.

| Step result | Meaning | Effect on the run |
|-------------|---------|-------------------|
| passed | the step ran and its check held | none |
| failed | the step ran and a check did not hold, or its command failed | the run stops, the summary says **FAILED at step <n> <name>**, exit status 1 |
| not run | the step could not run (the smoke without a Chrome) | the summary says **NOT A PASS: step <name> not run: <reason>**, exit status 3 |
| omitted | the person passed `--skip-setup` or `--skip-browser` | the summary says **passed with omitted step: <name>** (listing every omitted step) and then the steps that ran, exit status 0 |

The summary also prints **Full run: yes** only when no step was omitted and none was not run, and **Full run: no (omitted: ...)** otherwise. **The evidence of the B7 candidate and of the merged `main` commit must both show Full run: yes**; a report that shows anything else is not accepted as AC6.1.5 evidence and is re-run.

### README parity (Q1)

- The script holds an **explicit list** of its delivery commands, each with a step name (for example `setup`, `build`, `cli-run`, `viewer-build`, `serve`).
- The README path marks each of these commands in a block `<!-- delivery-step: <name> -->` followed by a fenced `bash` block. The check extracts the block text **from the clone's README** and requires the script's command to be present in it **as a whole line, verbatim**; it never runs text taken from the README.
- Both directions are checked: a command in the list that is not in the README fails, and a marked block that is not in the list fails, so adding a delivery command to only one of them is caught.
- The check is **inside the delivery check only**; `check.sh` is unchanged.

### The browser smoke (Q3)

`measure/delivery-smoke.mjs` (Node 22 or later) starts headless Chrome through `cdp.mjs`, with a fresh profile under `target/`, and:

1. opens `http://127.0.0.1:8080/` and requires the empty state (the timeline empty, nothing selected, no "Previous result" label);
2. presses **Update grid** and requires the default grid (two bars, rows 1/2 to 1/6, a drawn timeline, "Grid updated." or the loaded state), which also proves the worker and WebAssembly assets load;
3. requires an **empty console** for the page and the worker;
4. lists every request of the page and of the worker. Each must be to `127.0.0.1` and for one of the viewer's own files; a **same-origin dev-server connection** (Trunk's live-reload channel under `/.well-known/trunk/`) is listed **separately**, as "dev-server connection", and is not counted as a viewer asset request;
5. checks that no storage area is used (no local storage, session storage, cookie, IndexedDB database, cache or service worker);
6. **reports which requests and storage surfaces the harness actually observed** (the request count by kind, and for each storage surface whether it was inspectable), so a surface the harness could not look at is stated as not observed and never as clean.

The smoke stops Chrome at its end. Chrome is used **only** here (NFR5.2); the version found is printed.

### Downloads and the network (NFR9.2, Q4)

The report records two separate facts:

- **Allowed:** whether the run permitted network use. Setup is allowed to use the network (it contacts the Rust distribution server even when the toolchain is installed) unless `--skip-setup`; the build runs without `--offline`, so downloading a crate missing from the shared cache is **allowed**. The report states, for each of setup and build, `allowed: yes` or `allowed: no (skipped)`.
- **Occurred:** whether anything was downloaded. Read from the logs: setup's `rustup` and `cargo install` lines (installed, unchanged or already installed) and the build log's `Downloading` and `Downloaded` crate lines. The report states `occurred: none` or the list of crates and tools.

### Cleanup and the process rules (NFR10.3)

- The server is started with its own process group and its process id recorded; the cleanup stops that group and **nothing else**; it does not kill by name and never touches a process it did not start. A `trap` on exit and interrupt runs the cleanup, so an aborted run does not leave the server running.
- Scratch files live only under `target/verify-clean-checkout/`; the report is `target/verify-clean-checkout/<commit>.txt`. The clone is removed on success and kept on a failure with its path printed.
- The script writes no tracked file and installs nothing other than what `scripts/setup-tools.sh` does.

### The report (Q4)

A plain-text file `target/verify-clean-checkout/<commit>.txt`, the same text as the printed summary:

- the commit, the date, the machine and macOS version;
- every installed tool version, before and after setup, and Chrome's version when the smoke ran;
- the Cargo-configuration check (no file, no variable) and the reuse of the installed tools and the Cargo download cache;
- **setup: ran / skipped**, and **downloads: allowed / occurred** for setup and build;
- each step's result and time and the total;
- the AC6.1.1 values read (exit status, frames, tick frames);
- what the smoke observed (requests by kind, the dev-server connection, storage surfaces inspected);
- **Full run: yes/no**, the omitted or not-run steps, and the final result line.

The results that matter are copied **by hand** into the checkpoint evidence and into `docs/browser-support.md` with the report's path; the script never edits a tracked file.

## Delivery requirements and where they are designed

| Requirement | Design |
|-------------|--------|
| NFR5.1 (the browser record) | `docs/browser-support.md` is written by hand from the report and the earlier checkpoint evidence, one entry per run with commit, version, run mode, date and the checks actually run, and the earlier Firefox 160.0 (B1 and B2) and Safari 27.2 entries as the NFR Requirements say. The script does not write it. |
| NFR5.2 (Chrome for the smoke only) | Step 9 is the only step that starts Chrome; without one it is **not run** (exit 3), never silently skipped. |
| NFR6.1 (accessibility carried forward) | The accessibility list in the record is produced by `measure/browser-checks.mjs` (its AX checks) and tied to the commit it ran on; the delivery smoke is not an accessibility check and the record says so. |
| NFR7.1 (platform and versions) | Step 1 prints the platform and tool versions read at run time. |
| NFR7.2 (exact commit) | Step 2 clones and checks out the named commit and prints its hash; step 3 reads the clone's README. |
| NFR7.3 (a shell script, no new dependency) | A shell script plus one Node file that reuses `cdp.mjs`; `scripts/check.sh` and `scripts/tool-versions.env` are unchanged. |
| NFR7.4 (README parity) | The two-direction verbatim check of step 3 (Q1 option 2). |
| NFR8.1 (`check.sh` unchanged) | Nothing in this design touches it. |
| NFR8.2 (times recorded, not gated) | Every step and the total are printed and reported; only hang guards stop a stuck step. |

## Details settled after the independent review

The review returned READY with ten minor findings; they are settled here so Code Generation builds the checked design.

1. **Process and port handling.** macOS has no `setsid`, so the server is launched from a subshell with job control (`set -m`) so that it leads its own process group; its pid and group are recorded and cleanup signals that group only. The port check covers **any listener on port 8080** (`lsof -nP -iTCP:8080 -sTCP:LISTEN`, any address), not only `127.0.0.1`. After the server answers, the script confirms that the listener's pid belongs to the recorded group, so the server that answers is the one this run started. The `trap` also stops the Chrome process the smoke started (the smoke records and kills its own Chrome on exit).
2. **Build commands and downloads.** The README gets marked blocks for every delivery command the script runs (build, `cli-run`, `viewer-build`, `serve`); the build step and the command line step use the commands as the README states them. The viewer build of step 7 is the documented release build; the smoke runs against what `trunk serve` serves, which is Trunk's own debug build, and the report **says which build the smoke ran against**. "Downloads occurred" is read from the logs of **setup, build, the command line step and the viewer build and serve steps** (all of them), not the build log alone.
3. **Which copy of the script runs.** The report prints whether the script and `measure/delivery-smoke.mjs` of the working tree are **identical to the clone's copies** (a checksum of each); a difference is printed as a warning and the **clone's** smoke file is the one that runs. A recorded AC6.1.5 run requires them identical.
4. **Parity.** Besides the two-direction check, the script requires each marked block to contain **exactly one command line** (an extra line fails), and a **step name used twice** in the README fails.
5. **Tools.** Step 1 only prints versions and fails on a missing `git`, `node` or `cargo`/`rustup`; tools that setup installs are not required before setup. Step 4 fails on a **version different from `scripts/tool-versions.env`** after setup, not on "versions changed" (a run that installs a missing tool is legitimate and the report says setup installed something).
6. **Outcomes.** Exit status 2 is a usage error (an unknown option or a missing commit). Precedence: a **failed** step wins over everything (status 1), then **not run** (3), then an omitted step (0). If the smoke cannot observe the **worker's requests or a storage surface**, that is stated as "not observed" and the smoke is **not run** for that part (exit 3), as `browser-checks.mjs` X1 treats it, never reported as clean.
7. **Hang guards.** Every step that can wait on something outside the script has a hang guard (setup, build, serve wait, smoke), default 900 seconds each, overridable by an environment variable; a guard firing is a **failed** step with the guard named. They are stuck-step limits, not performance targets.
8. **Live-reload connection.** `Trunk.toml` sets `no_autoreload = true`, so **no dev-server connection is expected**. The smoke still classifies any same-origin connection that is not a viewer asset (for example a path under `/.well-known/trunk/`) as "dev-server connection" and lists it separately; its absence is reported as "none observed". The path is not assumed.
9. **Names.** The clone is `target/verify-clean-checkout/<commit>-<UTC timestamp>/work` and the report `target/verify-clean-checkout/<commit>-<UTC timestamp>.txt`, so a later run never overwrites an earlier report or a kept failed clone. The checkpoint evidence names the report file.
10. **Traceability.** The delivery requirements named in the table above (NFR5.1, NFR5.2, NFR6.1, NFR7.1, NFR7.2, NFR7.4, NFR8.1) are designed in this document; `traceability.json` carries them as additional coverage rows.

## Assumptions & Open Questions

- Trunk's live-reload channel is a same-origin connection under `/.well-known/trunk/`; its exact path and whether it is a WebSocket is read from the first run and the smoke is adjusted to list it separately. [assumption]
- `lsof` is present on macOS and is used to test that port 8080 is free; if it is not, the check uses a connection attempt. [assumption]
- The command line step prints the result on one line whose fields (`firstFrame`, `endFrameExclusive`, `frameCount` and the ticks of each row) are parsed with `node`; the exact fields for the 4,800 and 4,000 ticks are read from the first run and are confirmed in Code Generation. [assumption]
- The 900-second hang guard is a stuck-step limit, not a target; whether it is long enough for a cold debug build of the viewer is confirmed at the first run. [assumption]
