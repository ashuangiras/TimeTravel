# Infrastructure Specification — u1-walking-skeleton

TimeTravel has no servers. Its "infrastructure" is the owner's Apple-silicon Mac, the tools installed on it, the local git repository and a small set of files that make a clean checkout build the same way. This file records that local environment, in tables, and says plainly what is not used.

## Sources

- **NDS** the U1 NFR design in `../nfr-design/`: `logical-components.md` (LC1 to LC9, the failure domains and the technology mapping), `security-design.md` (127.0.0.1, no network at run time, `Cargo.lock`), `performance-design.md`, `reliability-design.md`, `observability-design.md`, `scalability-design.md`.
- **NR** the U1 NFR requirements in `../nfr-requirements/`, especially `tech-stack-decisions.md`.
- **IDQ** `infrastructure-design-questions.md`: Q1 (the check script), Q2 (the toolchain), Q3 (the initial commit), Q4 (checkpoint evidence) and the confirmation notes.
- **EDM** `../../../inception/delivery-planning/external-dependency-map.md` (E1 to E9).
- **FS** `../functional-design/functional-spec.md` (the functional spec: the two supported requests, the viewer's zoom and selection flow and the bridge failure behaviour that the checks and the checklist cover) and **CMP** `../../../inception/domain-design/components.md`, **TP** `aidlc/spaces/default/memory/team.md` and `project.md`.
- **CR** `../../../ideation/feasibility/constraint-register.md` (C-10 local delivery only, C-11 open-source tools only, C-12 tool installation authorized).

## Deployment

| Facet | Choice | Rationale |
|-------|--------|-----------|
| Compute model | None to deploy. The command line tool is a local program, the viewer is static files built and served by Trunk on the same machine, and the engine is a library inside both. | Delivery is local only (NFR7, NFR9, CR C-10). |
| Networking | The viewer's development server binds to `127.0.0.1` only (NFR7.2). No inbound access from other machines, no outbound call at run time. The network is used once to fetch Rust libraries and tools. | Local privacy; NFR9.2 (NDS `security-design.md`). |
| Storage | The working tree only. Build output goes to `target/` and `dist/`, both ignored by git. The engine, tool and viewer keep no data and read no file at run time. | NFR9.3, NFR10.5. |
| Environments | One: the owner's Apple-silicon Mac. Other systems are documented as unverified. No staging, no production. | NFR7.1, EDM. |
| Infrastructure as code | None. The reproducible environment is described by `rust-toolchain.toml`, a setup script and the check script (below), all plain files in the repository. | IDQ Q1, Q2. |
| Sizing | Not applicable. U1 does a few hundred positions of arithmetic in one call. | NDS `scalability-design.md`. |
| Browsers | Chrome, Firefox and Safari are installed on the Mac and used for the manual checklist; their versions are recorded at the checkpoint. A browser not reached is **unverified**. | NFR5.1, NFR5.2. |

## Infrastructure Services

The services a cloud design would list are all absent. The tools the build depends on are listed as local services so each has an owner and a version rule.

| Service | Role | Configuration | Notes |
|---------|------|---------------|-------|
| Database, cache, queue, search, CDN, DNS, load balancer | Not used | None | No stored data, no remote calls, no hosting (NDS `scalability-design.md`, `reliability-design.md`). |
| Rust toolchain through `rustup` | Compiler, Cargo, formatter, linter | `rust-toolchain.toml` pins the Rust version (1.93.1 is installed), the components `rustfmt`, `clippy` and `llvm-tools-preview`, and the target `wasm32-unknown-unknown` | The file only **names** the toolchain: current `rustup` (1.28.2 here) does not install what it names on first use, so the setup command installs the toolchain, components and target explicitly. Today only `rustfmt`, `clippy` and the host target are present. Versions are recorded at the checkpoint (NFR5.3). |
| `cargo-llvm-cov` | Engine line coverage | Installed by the setup script at a recorded version | Scope: the engine, `EngineApi`, the shared contract and the decoder only (NFR8.1). The owner's Q2 answer in NFR Requirements is the basis for installing it. |
| Trunk | Builds and serves the viewer | Installed by the setup script at a recorded version; the serve command passes `127.0.0.1` explicitly | Serves from `dist/`. |
| `wasm-bindgen` command line tool | Generates the glue between WebAssembly and the browser | Installed by the setup script at a version compatible with the library of the same name | The tool and the library version must match; the check script verifies it. |
| Cargo package registry | Source of Rust libraries (Leptos, `serde`, `serde_json` and their dependencies) | Versions fixed by the committed `Cargo.lock` once the workspace exists | Needs the network once for the first fetch; open-source licences confirmed at the checkpoint (NFR9.1, NFR9.4). |
| Local git repository | History, branches and squash merges | Branch `main`; one short-lived branch per Bolt; one squash merge | No hosted remote required (TP). |
| Browsers | Manual acceptance checks | As above | Not part of the build. |

## Shared Infrastructure

Everything U1 creates here is used by the units that follow, so U1 owns it.

| Shared Resource | Owner Unit | Consumer Units | Access Boundary |
|-----------------|------------|----------------|-----------------|
| The Cargo workspace and the committed `Cargo.lock` | U1 | U2 to U8 | Every unit adds crates or code to it; the lock file is changed only by dependency changes and reviewed in the Bolt. |
| `rust-toolchain.toml` | U1 | U2 to U8 | Changed only by a deliberate toolchain change, recorded at a checkpoint. |
| The tool setup command and the recorded tool versions | U1 | U2 to U8 | One place holds the versions; the setup command installs them and the check script reads them. |
| `scripts/check.sh` (the pre-merge command, once approved) | U1 | U2 to U8 | Each unit runs it before its merge; a unit may add steps but not weaken one (NFR8). |
| Fixtures (grid fixtures, raw-input cases, the two limit regressions) | U1 | U2, U4, U7 | Plain files; U2 runs U1's unchanged (NFR10.11). Their folder is chosen in Code Generation. |
| `docs/checkpoints/` | U1 | U2 to U8 | One summary file per Bolt, committed in that Bolt's squash commit. |
| `.gitignore` entries for `target/` and `dist/` | U1 | All | Added in the initial commit. |

## Repository establishment (before any product code)

Team practice says `main` begins with an initial commit and each Bolt is then a short-lived branch squash-merged into it. The repository has no commits yet, so this is the first step of Bolt 1, taken before product code and listed in the Code Generation plan for approval.

| Step | What happens | Why |
|------|--------------|-----|
| 1 | Add `.gitignore` entries for `target/` and `dist/`, **outside** the block that AI-DLC manages in that file (the tool may rewrite that block). | Build output is not source. |
| 2 | Stage the framework files, the AI-DLC records and `.gitignore`. "Approved records" means every non-ignored record of a stage that is complete at the time of the commit (all of Inception and U1's completed design stages); records still in progress, such as Code Generation, travel in the Bolt's own commits instead. | Decisions and code travel together in history (IDQ Q3). |
| 3 | **Review the staged list** and unstage anything local or machine-specific: scratch output, session or engine state, editor settings that hold paths or personal choices, operating-system files, and anything that looks like a credential. | IDQ Q3. |
| 4 | Create the initial commit on `main`. I also propose showing the owner the reviewed list with the commit; the owner asked for the review itself, so this is a proposal. | Bolt 1 starts from it. |
| 5 | Create the Bolt 1 branch from that commit. | One branch per Bolt. |

## Assumptions & Open Questions

- The setup command is named `scripts/setup-tools.sh` and the recorded versions live in one file read by both scripts; the owner asked for one documented setup command and one place for versions, not these names. The setup command also installs the pinned toolchain explicitly, because the toolchain file alone does not install it. [IDQ Q2] [assumption]
- Adding `.DS_Store` to `.gitignore` is a small proposal for the initial-commit review; the owner asked for `target/` and `dist/`. [IDQ Q3] [assumption]
- The location of the fixtures folder is decided in Code Generation. [NDS]
- The four implementation proposals from NFR Design (the bridge as its own WebAssembly module, the latched-failure wording, the draw-count attribute, the test-only helper program that checks the real standard error) stay pending until the B1 checkpoint. The draw-count instrumentation stays confined to test or measurement builds. [IDQ]
