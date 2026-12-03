# NFR Requirements Questions — u8-local-delivery

Reference: the unit definition (`../../../inception/units-generation/unit-of-work.md`, U8: kind `packaging`, complexity S, documents and checks only, no product behaviour; acceptance criterion AC6.1.5), the requirements NFR1 to NFR10 (`../../../inception/requirements-analysis/requirements.md`, notably NFR5 browser support, NFR7 platform and build, NFR9 cost and delivery, NFR10 first run), the carried project notes (`aidlc/spaces/default/memory/project.md`) and the delivery files that already exist from earlier Bolts: `README.md` (prerequisites, set up, run the checks, run the command line tool, serve the viewer, measurements), `scripts/setup-tools.sh`, `scripts/tool-versions.env`, `rust-toolchain.toml`, `Trunk.toml` and `scripts/check.sh`.

Functional Design does not run for this unit: it is a documents-and-checks unit with no business logic, so the engine moved on to this stage. The design for U8 is therefore the unit definition above.

Settled already, so not asked again:
- **Platform.** Apple-silicon macOS is the verified platform; other systems are documented as unverified (NFR7).
- **Cost.** Everything in the required build and verification toolchain is open source and free; Chrome and Safari are compatibility test targets, not part of the toolchain (NFR9; the project rule forbidding paid or closed-source tools in the required toolchain).
- **One command each.** The documents give the prerequisites and one command each to build the engine, run the command line tool and serve the viewer (NFR7). The one pre-merge command stays `bash scripts/check.sh` with its five-minute aim; U8 adds no step to it.
- **Browsers.** The versions actually tested are recorded and the rest are marked unverified. Safari, VoiceOver, Firefox, a real trap outside headless Chrome and Node, non-headless windows and the 164-frame manual walkthrough stay **unverified** until run (NFR5).
- **No product change.** U8 touches documents and verification scripts only; the engine, the contract, the command line tool, the bridge and the viewer do not change.
- **Technology.** No new dependency and no new tool.

Four choices are left.

## Q1. [Quality] How is "a clean checkout" proved?

Context: AC6.1.5 and NFR10 say a clean checkout with no prior data, cache or configuration produces the AC6.1.1 result on the first run, and NFR7 says the build, the tool and the viewer's local server are verified from a clean checkout. This machine already holds the Rust toolchain, the Cargo tools, Cargo's download cache and a `target/` folder, so "clean" needs a definition. A fresh clone of the merged `main` into a scratch folder inside the project (under `target/`), built with its own empty `target/`, shows that the checkout alone is enough. Cargo's download cache and the installed tools are machine state, not checkout state.

- A. **Fresh clone, its own empty build folder, machine tools already installed.** Clone the merged `main` into a scratch folder, follow the README from "Set up" (re-running the setup command to show it is repeatable) to the three one-command steps, send the AC6.1.1 request on the first run, serve the viewer and open it in headless Chrome to its empty state. Record each command's time (a cold build is reported, not gated). Recommended
- B. **A, plus an empty Cargo download cache** (a scratch `CARGO_HOME`), so the crates are downloaded again. Slower and needs the network, but proves nothing is hidden in the local cache.
- C. **Document only.** Write and review the commands but do not run them from a fresh clone.
- X. Other (please specify)

[Answer]: A. Clone the exact B7 candidate commit into a fresh directory with an empty build folder. Reuse the installed tools and Cargo download cache and state that in the evidence. Run the delivery check again on the merged `main` commit. (2026-12-03T00:17:21Z, **Mode:** chat)

## Q2. [Quality] Is the first-run verification a script or a written procedure, and does it run inside `check.sh`?

Context: `bash scripts/check.sh` is the one pre-merge command and already runs about six minutes against a five-minute aim. A cold build from a fresh clone adds several more minutes. The verification must be repeatable for a later Bolt, but it should not make the pre-merge command slower.

- A. **A separate script outside `check.sh`** (for example `scripts/verify-clean-checkout.sh`) that clones, builds, runs, serves and checks the empty state, prints each step's time and fails on the first problem; `check.sh` is unchanged. The README names it as the delivery check. Recommended
- B. **A written procedure only** in the README or `docs/`, run by hand at the checkpoint.
- C. **Add it to `check.sh`** as a final step. Not recommended: it breaks the five-minute aim.
- X. Other (please specify)

[Answer]: A. Keep `scripts/verify-clean-checkout.sh` outside `check.sh`. Follow the README's setup, build, run and serve commands. Verify the AC6.1.1 CLI result, then check that the viewer opens empty and that Update grid renders the default grid, which also proves the local worker and WebAssembly assets load. Record step times without making cold build time a gate. (2026-12-03T00:17:21Z, **Mode:** chat)

## Q3. [Quality] How is the record of tested browsers kept?

Context: NFR5 says the viewer targets current Chrome, Firefox and Safari, that the versions actually tested are recorded and that the rest are marked unverified. So far only headless Chrome has run (the latest is 158.0.8127.108). Firefox and Safari need your MacBook, and the project notes say the owner covers checks that need it when the agent cannot.

- A. **A browser record file** (for example `docs/browser-support.md`) listing each browser, its version, the run mode, the date and what ran, with Firefox, Safari, VoiceOver and the other carried items marked **unverified**. I record headless Chrome now; you add Firefox and Safari entries when you run the manual checklist. Recommended
- B. **You run the manual checklist in Chrome, Firefox and Safari now,** during this Bolt, and I record the versions you report.
- C. **Chrome only; the others are described as unverified in the README,** with no separate record.
- X. Other (please specify)

[Answer]: A. Create `docs/browser-support.md` with the commit, browser version, run mode, date and checks actually run. Record headless Chrome and keep Firefox, Safari, VoiceOver and normal-window checks unverified wherever evidence is missing. (2026-12-03T00:17:21Z, **Mode:** chat)

## Q4. [Architect] Where do the delivery documents live and how are they kept true?

Context: the README already carries prerequisites, setup, the checks, the tool, the viewer and measurements, written across Bolts 1 to 6. A documentation drift (a command that no longer works) is the main risk for a delivery unit. The README's commands could be checked mechanically against the scripts that exist.

- A. **Keep the README as the single delivery document,** tidy it into one top-to-bottom "from a clean checkout" path (prerequisites, set up, build, run, serve, verify), and have the Q2 script run the very commands the README lists, so the README and the check cannot drift apart. Recommended
- B. **Split into `docs/` files** (prerequisites, build and run, browser support) with a short README that links to them.
- C. **Leave the README as it is** and add only the browser record.
- X. Other (please specify)

[Answer]: A. Keep the README as the single setup and delivery guide, link it to the browser evidence and keep the script's commands aligned with the documented path. (2026-12-03T00:17:21Z, **Mode:** chat)

## Consolidated Summary Confirmation

Summary of the answers and what the NFR Requirements will say (Q1 A, Q2 A, Q3 A, Q4 A, with your clarifications):

| Area | What will be required |
|------|----------------------|
| Clean checkout (Q1, NFR7, NFR10, AC6.1.5) | The delivery check clones the **exact B7 candidate commit** into a fresh directory under `target/` with an empty build folder. It reuses the installed tools and Cargo's download cache, and the evidence says so. It is run again on the merged `main` commit. |
| The script (Q2) | `scripts/verify-clean-checkout.sh`, outside `check.sh` (which is unchanged and keeps its five-minute aim). It follows the README's set up, build, run and serve commands, checks the AC6.1.1 command line result on the first run, opens the viewer headless to its empty state, and presses Update grid to show the default grid renders (which proves the local worker and WebAssembly assets load). It prints every step's time and stops on the first problem. Cold build time is reported, not gated. |
| Browser record (Q3, NFR5) | `docs/browser-support.md` lists each browser with the commit, version, run mode, date and the checks actually run. Headless Chrome is recorded; Firefox, Safari, VoiceOver and normal-window checks stay **unverified** wherever there is no evidence. |
| Documents (Q4, NFR7) | The README stays the single setup and delivery guide in one top-to-bottom path (prerequisites, set up, build, run, serve, verify), links to the browser record, and the script's commands match the documented path. |
| Platform and cost (NFR7, NFR9) | Apple-silicon macOS is the verified platform; other systems are documented as unverified. The required toolchain is open source and free; Chrome is a compatibility target, not part of it. |
| Not applicable here | Performance (NFR3, NFR4), scalability, reliability, observability and accessibility (NFR6) have no new requirement: U8 changes no product behaviour. Exactness, consistency and quality gates (NFR1, NFR2, NFR8) are inherited unchanged. |
| Artifacts | `security-requirements.md`, `tech-stack-decisions.md` and `traceability.json`; the performance, scalability, reliability and observability documents do not apply to a `packaging` unit. |

Does this all look correct before I generate the artifacts?

- Looks correct
- Request changes

[Answer]: Looks correct
