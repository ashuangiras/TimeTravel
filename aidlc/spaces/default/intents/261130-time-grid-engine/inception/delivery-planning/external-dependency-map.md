# External Dependency Map — TimeTravel (MVP)

An **external dependency** is something outside the code itself that a build step needs: a tool on the machine, a browser, a data source or an approval. A **Bolt** is one build pass over a piece of the work, ending in something that runs; here each Bolt builds one unit of work. Nothing in this project depends on another team, a hosted service, data, or an approval: delivery is local only. The only external dependencies are tools and browsers on the owner's machine, listed here against the first Bolt that needs each one. It stands alone; the Bolts are listed in `bolt-plan.md`.

## Sources

- **BP** the Bolt plan: `bolt-plan.md` in this folder.
- **UW** the units: `../units-generation/unit-of-work.md` (the `unit-of-work` artifact); **UD** the dependency map: `../units-generation/unit-of-work-dependency.md` (the `unit-of-work-dependency` artifact).
- **CMP** the component catalogue: `../domain-design/components.md` (the `components` artifact); **REQ** the requirements: `../requirements-analysis/requirements.md`.
- **CR** the constraint register: `../../ideation/feasibility/constraint-register.md` (C-10 local delivery only, C-11 open-source tools only, C-12 tool installation authorized); **TP** `../practices-discovery/team-practices.md`.
- **DQ** the answered delivery questions: `delivery-planning-questions.md` (Q5 and Q8).

## The dependencies, each tied to the first Bolt that needs it

| # | Dependency | What it is | Owner | State today | First needed by | If it is missing or slips |
|---|------------|------------|-------|-------------|-----------------|---------------------------|
| E1 | Rust 1.93.1 and Cargo | The Rust compiler and package manager | Project owner's machine | Installed | B1 | Not expected to slip. Record the version when verified |
| E2 | The WebAssembly build target for Rust | Lets Rust compile to run in a browser | Project owner's machine | Not installed; installation is authorized (C-12) | B1 (internal checkpoint 3, the bridge) | Install it with the authorized method and record the version. If it cannot be installed, B1 stops and the owner is told |
| E3 | Trunk | The tool that builds and serves the viewer | Project owner's machine | Not installed; installation is authorized (C-12) | B1 (internal checkpoint 4, the viewer) | As E2 |
| E4 | `wasm-bindgen` | Connects Rust and the browser's JavaScript | Project owner's machine | Not installed; installation is authorized (C-12) | B1 (internal checkpoint 3) | As E2 |
| E5 | The Leptos web framework (a Rust library) | The viewer's framework, fetched by Cargo from the public package registry | Open-source project | Not yet fetched | B1 (internal checkpoint 4) | Needs network once for the first fetch. If it cannot be fetched, B1 stops and the owner is told |
| E6 | Coverage and test tools for the one local command | The tools chosen in B1's design steps to measure the 80% engine coverage and to run the tests | Chosen in B1; must be open source | Not chosen yet | B1 (internal checkpoint 1) | A choice for B1's design; no paid or closed-source tool may be used |
| E7 | A local web server | Serves the viewer on the machine; Trunk provides one | Included with E3 | With E3 | B1 | As E3 |
| E8 | One current browser | To see and select the two ticks in the viewer | Project owner's machine | Not yet checked which versions are installed | B1 (final demonstration) | Use whichever target browser is available and record its version |
| E9 | Chrome, Firefox and Safari | The three target browsers for the manual acceptance checklist; Safari runs only on macOS | Project owner's machine | Not yet checked | B5, B6, B8 (checks as the viewer grows) and B7 (the record of tested versions) | A browser that is not available is recorded as **unverified**, and the checks continue in the browsers that are available |
| E10 | Node.js | A local test runner that loads the compiled WebAssembly bridge for the automated parity check against the library and the command line tool; not used by the product at run time. Open source (added by the owner at U1 Code Generation approval) | Project owner's machine | Installed (version recorded when verified) | B1 (internal checkpoint 3, the agreement check); run by `scripts/check.sh` | If it is missing the check script's environment step names it and the check fails; the WebAssembly side is then checked in the browser by hand and recorded, and the owner is told |

[CR] [DQ Q5] [TP]

## What is not a dependency

- **No hosting, registry publishing or hosted repository.** Delivery is reproducible and local; those are later decisions. [CR C-10] [TP]
- **No paid or closed-source tool** may be required for the build and verification toolchain; Chrome and Safari are compatibility test targets only. [CR C-11]
- **No other team, data window or approval.** The project owner is the single decision-maker and approves each checkpoint. [CR]
- **No network service at run time.** The engine, the command line tool and the viewer run on the machine; the first build may need the network once to fetch Rust libraries. [REQ NFR7, NFR9]

## Rules for this map

- Exact versions are recorded when each tool is verified, not guessed in advance. [DQ Q5]
- A Bolt that finds a needed tool missing stops and tells the owner, and does not substitute a paid or closed-source tool. [DQ Q5]
- This map is revised if a new dependency appears during construction.

## Assumptions & Open Questions

- Which browser versions are installed on the owner's machine has not been checked; the record in B7 states the versions actually tested. [assumption]
- The coverage and test tools (E6) are chosen in B1's design steps. [REQ]
