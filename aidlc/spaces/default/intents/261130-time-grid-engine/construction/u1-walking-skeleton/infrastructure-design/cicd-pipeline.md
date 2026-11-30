# Local Delivery Pipeline — u1-walking-skeleton

TimeTravel's delivery pipeline is local: one check script run on the owner's Mac before each squash merge. There is no hosted CI, no deployment, no environment promotion, no feature flags and no secrets. If the later CI Pipeline stage runs, it documents this local check; a hosted pipeline remains optional (owner decision). This file designs the check script's flow, the branch and merge procedure and the registration of the command.

## Sources

- **IDQ** `infrastructure-design-questions.md`: Q1 (`scripts/check.sh`), Q2 (toolchain pin and tool versions), Q3 (the initial commit) and Q4 (checkpoint evidence), with the confirmation notes.
- **NDS** `../nfr-design/logical-components.md` (LC8, the coverage scope, the technology mapping), `security-design.md` and `reliability-design.md`.
- **NR** `../nfr-requirements/tech-stack-decisions.md` (NFR8.1 to NFR8.3).
- **TP** `aidlc/spaces/default/memory/team.md` (short-lived branches, squash merge, local checks before each merge, clippy warnings fail, 80% engine coverage, hosted remote optional).
- **DP** `../../../inception/delivery-planning/bolt-plan.md` (B1's internal checkpoints and the verification command left unset until B1).

## The check script (`scripts/check.sh`)

The script stops at the first failure and prints the name of the failed step. **The script itself makes no network call** (tool installation is a separate setup command), uses no audit tool, and exits non-zero on any failure. Whether Trunk fetches helper tools of its own on a build is not yet verified; it is checked when Trunk first runs (B1 checkpoint 4), and the setup command is arranged so that the check runs offline (see the assumptions).

| # | Step | What it does | Gate |
|---|------|--------------|------|
| 0 | Environment | Checks that each tool needed **at the current internal checkpoint of B1** is present and at the version recorded in the one versions file, and names each missing tool or mismatch with the command that fixes it. From checkpoint 1: the pinned Rust toolchain with `rustfmt`, `clippy` and `llvm-tools-preview`, and `cargo-llvm-cov`. From checkpoint 3: the `wasm32-unknown-unknown` target and the `wasm-bindgen` tool (matching the library of the same name). From checkpoint 4: Trunk. From checkpoint 3 the step also requires Node (the dependency map's E10) for the WebAssembly agreement check. This mirrors when the dependency map first needs each tool. | Fails the check |
| 1 | Format | `rustfmt` in check mode over every crate. | Any unformatted file fails |
| 2 | Lint | `clippy` over every crate and target with warnings treated as errors. | Any warning fails |
| 3 | Build | Builds every crate natively, the bridge for the WebAssembly target and, once it exists, the viewer with Trunk. Steps are added as each internal checkpoint of B1 delivers its part. Once the viewer exists it also checks that the **shipped** build output does not contain the test-and-measurement draw-count attribute. | Any build error fails |
| 4 | Tests | Runs every test in the workspace: engine and contract tests, the CLI runner's injected-failure tests, the cross-surface agreement check (library, command line tool, the bridge's text entry and the compiled WebAssembly bridge loaded in Node) and the native tests of the viewer's logic (settings parsing, session numbering, the guard and latch against a replaceable bridge, keyboard navigation, viewport arithmetic). Checks that need a real browser page (literal display of markup, console writes only from the guard, the draw count) are covered by the manual checklist unless a headless browser test is chosen in Code Generation (see the assumptions). | Any failure fails |
| 5 | Coverage | Runs the whole test suite once more under `cargo-llvm-cov`, so tests in every crate execute the engine lines, and restricts the **reported figure** by source path to the engine, `EngineApi`, the shared contract and the decoder. It prints the line-coverage percentage with the scope named and fails below 80%. Tests of the adapters and viewer therefore help execute engine code, but adapter and viewer code does not count in the percentage (owner decision, NFR Design Q4). The suite runs twice (plain, then instrumented), which is acceptable at U1's size. | Below 80% fails |

The steps for the bridge as its own WebAssembly module and for the test-only helper program in step 4 follow the NFR Design proposals, which stay **pending until the B1 checkpoint**; if the owner or a build result changes a proposal, the steps change with it.

An illustration of the coverage step's shape, not the final script:

```text
run the whole test suite under cargo-llvm-cov
report only files of the engine and contract packages (path filter)
print "engine line coverage: NN.N% (engine, EngineApi, contract, decoder)"
if NN.N < 80 then fail step "coverage"
```

The measurement tools (the native timing program, the browser measurement page, the frame-rate script) are **not** part of the script: the targets are not merge gates (NFR3.5, NFR4.2).

## Tool setup (separate from the check)

One documented setup command does two things, in this order, and needs the network once per machine:

1. **Installs the pinned Rust toolchain explicitly.** Current `rustup` (1.28 and later, as installed here) no longer installs the toolchain, components and target named in `rust-toolchain.toml` on first use, so the setup command runs the `rustup` installation for the file's toolchain, its components (`rustfmt`, `clippy`, `llvm-tools-preview`) and its target (`wasm32-unknown-unknown`).
2. **Installs the Cargo tools** (`cargo-llvm-cov`, Trunk, `wasm-bindgen`) at the verified, compatible versions recorded in the one versions file.

The check script's environment step names the missing piece and this setup command when something is absent. Exact versions are recorded when each is verified, not guessed in advance. The machine today has `rustfmt`, `clippy` and the host target only, so the WebAssembly target, `llvm-tools-preview`, `cargo-llvm-cov`, Trunk and `wasm-bindgen` are all installed by this command, each at the checkpoint that first needs it (see step 0). Installing these tools is covered by the owner's authorization for the WebAssembly target, Trunk and `wasm-bindgen` (C-12) and by the owner's Q2 answer for `cargo-llvm-cov`.

## Branch and merge procedure (per Bolt)

| Step | What happens |
|------|--------------|
| 1 | Start from the approved `main`. For Bolt 1 this is the initial commit described in `infrastructure-specification.md`. |
| 2 | Create one short-lived branch for the Bolt; commit freely on it, including at the internal checkpoints. |
| 3 | Run the checks before the checkpoint: while the command is unregistered, the developer agent runs the same steps by the documented command line, and once B1 has demonstrated `scripts/check.sh` it is the command. |
| 4 | Write the checkpoint evidence: the full report in the AI-DLC unit record and the short summary in `docs/checkpoints/`. |
| 5 | The owner reviews the checkpoint and approves or asks for changes. Nothing merges and no later Bolt starts without that approval. |
| 6 | Squash-merge the branch into `main` as one commit named by the Bolt, then delete the branch. |

## Registering the command

`scripts/check.sh` is **not** registered as the project's verification command until B1 has demonstrated it end to end and the owner has approved it at the B1 checkpoint. Until then the verification command stays unset. Once it is approved, later Bolts run it before each merge.

## Rollback, deployment and secrets

| Topic | Design |
|-------|--------|
| Deployment strategy | None; there is nothing to deploy. |
| Rollback | A bad merge is undone by reverting its single squash commit on `main` (one commit per Bolt makes this one step); work on a branch is undone by deleting the branch. |
| Environment promotion and feature flags | None. |
| Artifacts | `target/` and `dist/` are local build output, ignored by git, and rebuilt on demand. No artifact registry. |
| Secrets in the pipeline | None exist. Nothing reads a credential, and the initial-commit review looks for anything that resembles one. |
| Hosted CI | Optional and later. If the CI Pipeline stage runs, its pipeline file documents this local check (the same six steps); it does not replace the local command. |

## Stage to gate mapping

| Pipeline stage | Requirement it gates | Gate or recorded |
|----------------|----------------------|------------------|
| Environment, format, lint | NFR8.2 | Gate |
| Open-source tools only; resolved dependency list and licences | NFR9.1, NFR9.4 | Read and recorded at the checkpoint; not a script step |
| Build (native, WebAssembly, viewer) | NFR7.1, NFR7.3, NFR7.4 | Gate |
| Tests | NFR8.4, NFR8.5, NFR10.3, NFR10.8 | Gate |
| Coverage | NFR8.1, NFR8.6 | Gate (80%) |
| Measurements | NFR3.2 to NFR3.5, NFR4.1, NFR4.2 | Recorded, not a gate |
| Checkpoint evidence | NFR3.8, NFR5.1 to NFR5.3 | Recorded for the owner's approval |

## Assumptions & Open Questions

- The step order and the split of the build step across B1's internal checkpoints are my design; the owner decided what the command runs and that it stops at the first failure and names the failed step. [IDQ Q1] [assumption]
- The environment step (step 0) reads the tool versions from one versions file, so the setup command and the check cannot disagree; the file's name and format are chosen in Code Generation. [IDQ Q2] [assumption]
- The viewer's DOM-level checks (literal display of markup, console writes only from the guard, the draw count, the guard against a stubbed bridge failing in a real page) need a page or a browser driver. The owner deferred browser automation, so until a headless browser test is chosen in Code Generation (the open-source `wasm-bindgen-test` in a headless browser is the likely candidate, and it would add a browser driver to the setup), these checks run in the manual checklist and in the developer agent's browser session at the checkpoint, and the native tests of the viewer's logic carry the rest. Whether to add that automation is for the owner to decide with Code Generation's plan. [TP] [assumption]
- Trunk may download helper tools (for example its own `wasm-bindgen` or an optimizer) on a first build. This is not verified on the installed version. The intent is that the setup command installs or configures the helpers so that the check script runs offline, confirmed at B1 checkpoint 4; if it cannot, the claim "no network at check time" is corrected at the checkpoint. [assumption]
- The test-and-measurement build (the draw-count attribute) is produced by a build option that is off by default, with the measurement page built and served by a separate documented command that is not part of the check script. The script's build step checks that the shipped output lacks the attribute. The exact option and commands are chosen in Code Generation. [IDQ] [assumption]
- Showing the owner the staged-file review with the initial commit goes beyond what the owner decided (the owner asked for the review itself); it is my proposal. [IDQ Q3] [assumption]
