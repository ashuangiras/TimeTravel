# Infrastructure Design Questions — u1-walking-skeleton

Reference: the NFR design (`../nfr-design/`, especially `logical-components.md`, LC8 and LC9), the NFR requirements (`../nfr-requirements/tech-stack-decisions.md`: NFR7.1, NFR7.3, NFR8.1 to NFR8.3, NFR9.1, NFR9.2), the team practices (`aidlc/spaces/default/memory/team.md`) and the delivery plan's tool list (`../../../inception/delivery-planning/external-dependency-map.md`, E1 to E9).

"Infrastructure" for TimeTravel means the developer's machine, not servers: there is no cloud, container, database, queue, cache or hosted pipeline (delivery is local only, requirements NFR7 and NFR9). This stage therefore designs the local environment: how the toolchain is fixed, how the one pre-merge command is packaged, what the repository tracks, and where checkpoint evidence lives. Monitoring is replaced by the checkpoint report already designed in NFR Design. A hosted CI pipeline is a later, separate stage, so the pipeline file here describes the local pre-merge flow only.

Settled already, so not asked again:

- **Environments:** one, the owner's Apple-silicon Mac. Other systems are documented as unverified. No staging or production.
- **Serving:** the viewer is built and served by Trunk on `127.0.0.1` only, and the command line tool runs as a normal program.
- **Quality gates:** formatting, clippy (warnings fail), build, tests and coverage with an 80% floor on the engine, `EngineApi`, the shared contract and the decoder, in one local command. No network step inside it.
- **Git practice:** short-lived branch per Bolt, one squash merge into `main`, local checks before each merge, no hosted remote required.
- **Secrets, scaling, deployment strategy, rollback of a deployment:** none apply.

## Q1. [DevOps] How is the one pre-merge command packaged?

Context: the requirements need "one documented local command" that runs format, lint, build, tests and coverage. It must work from a clean checkout and print the coverage percentage and its scope. The owner approves the exact command at the U1 checkpoint.

- A. A plain shell script (`scripts/check.sh`) that runs each step in order and stops at the first failure. No extra tool is needed, and it is easy to read and approve. It is macOS and Linux only, which matches the verified platform.
- B. A `Makefile` target (`make check`). Familiar, and `make` ships with macOS developer tools, but it adds a second language to read.
- C. A Rust helper command (`cargo xtask check`) written in the project. It needs nothing outside Rust, but it is more code to maintain and to cover.
- D. `just`, a third-party command runner. Tidy, but it is a new tool to install.
- X. Other (please specify)

[Answer]: A. Use `scripts/check.sh`. Run formatting, lint, build, tests, and engine coverage. Stop at the first failure and name the failed step. Register the command after B1 demonstrates it at the checkpoint. (2026-11-30T21:48:26Z, **Mode:** chat)

## Q2. [DevOps] How is the toolchain fixed so a clean checkout builds the same way?

Context: the build needs Rust 1.93.1, the formatter and linter, the `wasm32-unknown-unknown` target and the `llvm-tools-preview` component, and then `cargo-llvm-cov`, Trunk and `wasm-bindgen` installed with Cargo. NFR5.3 records the versions actually used.

- A. A `rust-toolchain.toml` file pins the Rust version, components and WebAssembly target, so `rustup` installs them on first use. The Cargo-installed tools (`cargo-llvm-cov`, Trunk, `wasm-bindgen`) are installed with exact versions by one documented setup command, and the pre-merge command checks that each is present at the recorded version and tells you what is missing.
- B. Pin only the Rust toolchain in `rust-toolchain.toml`. Install the Cargo tools by hand from the README and record their versions at the checkpoint.
- C. Pin nothing; record the versions at the checkpoint and document the prerequisites.
- X. Other (please specify)

[Answer]: A. Pin Rust, the required components, and the WebAssembly target in `rust-toolchain.toml`. Provide one documented setup command for the required Cargo tools at verified, compatible versions. The check script reports missing tools or version mismatches. Commit `Cargo.lock` once the workspace exists. (2026-11-30T21:48:26Z, **Mode:** chat)

## Q3. [DevOps] What does the repository track, and when is `main` first committed?

Context: the repository has no commits yet. Today its top level holds the AI-DLC framework (`.aidlc/`, `.github/`, `.vscode/`, `AGENTS.md`) and the project's records (`aidlc/`, which holds the intent, requirements, designs and decisions). AI-DLC already ignores its own scratch files (sessions, engine state, sensors) through `.gitignore`. Team practice says `main` is created with an initial commit and each Bolt is then a short-lived branch squash-merged into it, so Bolt 1 needs that first commit to start from.

- A. Make the first commit now, before any code, containing the AI-DLC framework files and the project records (everything not already ignored), plus a `.gitignore` entry for Rust and Trunk build output (`target/`, `dist/`). Bolt 1 then branches from that commit. Decisions and code travel together in history.
- B. Make the first commit of the framework and the records as in A, but keep them out of every Bolt's squash commit by committing only product files on the Bolt branches; the records are committed separately by hand. Cleaner product history, more manual steps.
- C. Track only product code. Ignore `aidlc/` and the framework files. The records live only on this machine and are not versioned.
- X. Other (please specify)

[Answer]: A. Establish `main` before writing product code. Commit the framework files, approved AI-DLC records, and `.gitignore` entries for `target/` and `dist/`. Review the staged files so local scratch output and machine-specific state stay out. Start B1 from that commit. (2026-11-30T21:48:26Z, **Mode:** chat)

## Q4. [DevOps] Where is checkpoint evidence kept (timings, versions, browser checks)?

Context: the U1 checkpoint report holds the speed and frame-rate figures (NFR3.8), the versions used (NFR5.3), the browser checklist (NFR5.1, NFR5.2), the coverage figure and the demonstration results. Later Bolts add their own.

- A. In the repository under a `docs/checkpoints/` folder, one Markdown file per Bolt, committed in that Bolt's squash commit, so the evidence is versioned with the code it describes. AI-DLC's own record links to it.
- B. Only in the AI-DLC record for the unit (under the construction folder). Nothing extra in the product tree.
- C. In both: the full report in the AI-DLC record and a one-page summary in `docs/checkpoints/`.
- X. Other (please specify)

[Answer]: C. Keep the full evidence in the AI-DLC unit record and a short summary in `docs/checkpoints/`, included in the Bolt's squash commit. Record the checks run, measured timings, tool and browser versions, and anything unverified. (2026-11-30T21:48:26Z, **Mode:** chat)

## Consolidated Summary Confirmation

- Pre-merge command (Q1): `scripts/check.sh` runs formatting, lint, build, tests and engine coverage, stops at the first failure and names the failed step. The command is registered as the project's verification command only after B1 demonstrates it at the checkpoint, and you approve it there.
- Reproducible toolchain (Q2): `rust-toolchain.toml` pins Rust, the required components and the WebAssembly target. One documented setup command installs the required Cargo tools at verified, compatible versions. The check script reports a missing tool or a version mismatch. `Cargo.lock` is committed once the workspace exists.
- Initial commit (Q3): `main` is established before any product code. The first commit holds the framework files, the approved AI-DLC records and `.gitignore` entries for `target/` and `dist/`. The staged files are reviewed first so that local scratch output and machine-specific state stay out. B1 starts from that commit.
- Checkpoint evidence (Q4): the full evidence stays in the AI-DLC unit record, and a short summary goes in `docs/checkpoints/` inside the Bolt's squash commit. Both record the checks run, the measured timings, the tool and browser versions and anything unverified.
- Design stance, not asked: one environment (your Mac), no cloud, container, database, queue, cache, hosted pipeline, secrets or scaling. Monitoring is the checkpoint report from NFR Design. The pipeline file describes the local pre-merge flow only; a hosted pipeline belongs to the later CI Pipeline stage.
- Your confirmation notes: the partial-stdout exception and the bridge recovery behaviour stay as designed. `scripts/check.sh` stays local and is registered only after B1 demonstrates it and you approve it at the checkpoint; if the later CI Pipeline stage runs, it documents this local check, and hosted CI remains optional. The four implementation proposals stay pending until B1's checkpoint, and the draw-count instrumentation stays confined to test or measurement builds.

Does this all look correct before I generate the artifacts?

- Looks correct
- Request changes

[Answer]: Looks correct
