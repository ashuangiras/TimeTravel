# Evidence — Practices Discovery

Project type: greenfield. The repository is new, on branch `main`, with no
commits, so there is no history, CI or deployment configuration to inspect.
Collaborators are off for this run: the lead worked alone and no support review
was done. The interview with the project owner has since settled the practices.

## What was inspected

| Path | What it gave |
|------|--------------|
| `.aidlc/aidlc-common/stages/inception/practices-discovery.md` | The stage's artifact shapes and required lines (integration branch, methodology, ordering). |
| `aidlc/spaces/default/memory/org.md` (Way of Working, Walking Skeleton, Testing Posture, Deployment, Code Style) | Framework defaults used only as starting suggestions for the interview: trunk-based, squash-merge per Bolt, integration branch `main`; test-after with an 80% line-coverage floor and CI before merge for `mvp`; deploy on merge to staging with manual production approval; formatter and linter per language. |
| `aidlc/spaces/default/memory/project.md` (`## Corrections`) | Three recorded project rules: the observable Q9 acceptance case (frames 4,800 and 4,000), carry-forward of plain-language definitions and open decisions, and refined-mockup notes. No hard Mandated or Forbidden rule existed there before this interview. |
| `aidlc/spaces/default/memory/team.md` | Empty template: nothing affirmed before, so this is not a re-run. |
| `aidlc/spaces/default/memory/phases/inception.md` | Inception guardrails (testable requirements, traceability). Nothing that changes the five practice areas. |
| `.../ideation/intent-capture/intent-statement.md` | Product purpose, the worked examples and acceptance numbers that become fixed tests, and the three open decisions (bar-count limit N, integer-frame rounding, wire format). |
| `.../ideation/feasibility/feasibility-assessment.md` | Moderate risks (browser smoothness, exact numbers across the browser boundary, the missing WebAssembly toolchain) and the early checks to run. |
| `.../ideation/feasibility/constraint-register.md` | Constraints: local delivery only (C-10), open-source tooling only (C-11), Rust 1.93.1 and Cargo installed with the WebAssembly target, Trunk and `wasm-bindgen` authorized to install (C-12), single decision-maker (C-13), browsers and keyboard targets (C-06, C-08), test range (C-04). |
| `.../ideation/scope-definition/scope-document.md` | The first slice (thin end-to-end, one bar at 120 BPM, 4/4, 48 kHz, 1/5 and 1/6 grids, basic viewer, CLI) and risk-first ordering. |
| `.../ideation/scope-definition/intent-backlog.md` | Proto-unit order; proto-unit 1 is the thin slice and risk proof. |
| `.../aidlc-state.md` | Project type greenfield; scope `mvp`; Guard Policy off; Sensors, Learnings, Summary Confirmation and Plan Approval on; Collaborators off; the plan includes a CI pipeline stage (3.7) and skips deployment-phase stages 4.1 to 4.7. |
| `.aidlc/scopes/aidlc-mvp.md` | The `mvp` scope has `skeleton: on`. |
| `.aidlc/knowledge/aidlc-pipeline-deploy-agent/*.md`, `.aidlc/knowledge/aidlc-shared/*.md` | Background on branching strategies, CI quality gates and fallback rules for reading practices. |
| Workspace root | Only AI-DLC tooling files exist (`.github/agents`, `.github/hooks`, `.github/skills`, `.vscode/settings.json`, `.gitignore`, `AGENTS.md`). No `.github/workflows`, no Cargo files, no source code, so no CI is configured. `git rev-parse` confirms there are still no commits. |
| `.../practices-discovery/practices-discovery-questions.md` | The completed interview (Q1 to Q8) and the confirmed Consolidated Summary Confirmation ("Looks correct"). This is the authoritative source for the recorded practices. |

Facts relied on from the brief (given by the project owner through the
conductor, not independently verified here): solo owner; local delivery only;
open-source tooling, no paid services; browser targets current Chrome, Firefox
and Safari; Leptos and Canvas 2D; keyboard-operable UI; not hosted; no CI.

## What was inferred

- Before the interview, every practice was inferred from framework defaults and
  product context. The interview replaced those inferences with the owner's
  answers, so the recorded practices no longer rest on inference.
- Still inferred, not stated by the owner: `rustfmt` and `clippy` are the
  standard Rust tools (this is general knowledge about the language, and the
  owner then confirmed using them in Q7).

## Interview decisions

All eight answers were given on 2026-11-30 and confirmed in the Consolidated
Summary Confirmation.

- **Q1 Way of working (option A)**: short-lived branches; `main` is the one
  integration branch, established with an initial commit; after that each
  completed unit is squash-merged into `main` as one commit after local checks
  pass; a hosted remote and pull requests are optional later. The draft line
  about branching only when the owner asks is removed.
- **Q2 Walking skeleton (option A)**: build the thin end-to-end slice first. At
  120 quarter-note BPM, 4/4 and 48 kHz, run the same one-bar request through the
  Rust library, the CLI and the browser bridge; in the viewer select the 1/5 and
  1/6 ticks independently and verify frames 4,800 and 4,000.
- **Q3 Testing method (option C)**: test-first for the engine and contract
  (exact-value, range-boundary and cross-surface tests before the matching
  behaviour), test-after for the viewer (interactions verified as each is built,
  including keyboard navigation and tick inspection). Recorded as methodology
  `custom` because it mixes two cadences.
- **Q4 Coverage and checks (option A)**: one documented local pre-merge command
  runs formatting, lint, build, tests and coverage; 80% line-coverage floor
  scoped to the engine; the approved acceptance checks are required independently
  of the percentage; no CI service for now.
- **Q5 Browser testing (option A)**: manual acceptance checklist in current
  Chrome, Firefox and Safari first; record which versions were actually tested
  and mark the rest unverified; browser automation decided later; cross-surface
  contract checks automated from the first slice.
- **Q6 Delivery (option A)**: reproducible local build and run, with
  prerequisites and one command each to build the engine, run the CLI and serve
  the viewer from a clean checkout; hosting and registry publishing are later
  decisions.
- **Q7 Code style (option A)**: `rustfmt`, `clippy` and idiomatic Rust naming;
  clippy warnings fail the local pre-merge check from the start.
- **Q8 Hard rules (options A and B)**: two rules recorded in
  `discovered-rules.md`. ALWAYS preserve exact musical positions and elapsed
  times in the engine and across its public interfaces (the viewer may
  approximate pixel positions and display decimals; integer-frame conversion
  follows the contract rule once decided). NEVER depend on paid services or
  closed-source tools for the required build and verification toolchain; Chrome
  and Safari are compatibility test targets.

## Unresolved uncertainty

- Which browsers and versions (Chrome, Firefox, Safari) are installed on the
  reference laptop. Until checked, any browser not tested is recorded as
  unverified.
- Which coverage tool will measure the engine's line coverage, and which test
  tools will be used (including any browser automation). None is chosen yet.
- Whether a remote repository or CI service will ever exist. Q1 and Q4 treat
  both as optional and later.
- The owner's experience with Rust, Leptos and WebAssembly. It is unknown and was
  not asked.
- The exact command that verifies the walking skeleton end to end. The slice's
  result is settled (frames 4,800 and 4,000), but the command is not yet chosen.
- The three product decisions still open (bar-count limit N, integer-frame
  rounding, wire format) do not change these practices but may add tests later.
  The Q8 rule defers integer-frame conversion to the contract rule once decided.
- The viewer-build toolchain (WebAssembly target, Trunk, `wasm-bindgen`) is not
  installed, so the viewer build path is unproven.
