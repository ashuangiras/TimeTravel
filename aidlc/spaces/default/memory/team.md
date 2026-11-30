# Team-Level Rules

> This team's affirmed practices and corrections. Loaded after `org.md` as
> strict-additive guidance.
> Populated by the practices-discovery affirmation gate. Edit at the gate,
> not directly.

## Way of Working

- **Integration branch**: main
- We work on short-lived branches. A short-lived branch holds one unit of work
  and is merged and removed soon after, so no long-lived branch exists.
- `main` is established with an initial commit. The repository is new and has no
  commits yet.
- After that first commit, each completed unit is squash-merged into `main` as
  one commit. A squash merge folds all of a branch's commits into a single commit
  on `main`, which keeps the history linear.
- We run the local checks before each squash merge, and a unit merges only after
  they pass.
- A hosted remote repository and pull requests (a reviewed request to merge a
  branch) are optional and may be added later.

## Walking Skeleton

- We build the thin end-to-end slice first. A walking skeleton is a minimal
  version that runs the whole way through, built first to prove the pieces
  connect before the real features go in.
- At 120 quarter-note BPM (beats per minute), 4/4 time and a 48 kHz sample rate,
  the same one-bar request runs through the Rust library, the command-line tool
  (CLI) and the browser bridge (the WebAssembly interface that lets the viewer
  call the Rust engine).
- In the viewer, we select the 1/5 and 1/6 ticks independently and verify that
  they report frames 4,800 and 4,000.

## Testing Posture

- **Methodology**: custom
- **Methodology evidence**: the interview answer mixes two cadences. The engine
  and the contract are test-first, and the browser viewer is test-after, so the
  answer fits none of tdd, bdd, atdd or test-after alone.
- **Ordering**: For the engine and the contract, exact-value, range-boundary and cross-surface tests are written before the corresponding behaviour, and for the browser viewer, tests and checks follow each interaction as it is built, including keyboard navigation and tick inspection.
- Coverage: an 80% line-coverage floor, scoped to the engine. Line coverage is the
  share of source lines that tests execute.
- One documented local command runs formatting, lint, build, tests and coverage.
  We run it before each merge.
- The approved acceptance checks are required independently of the coverage
  percentage. Reaching 80% does not replace them.
- Cross-surface contract checks (library, CLI and WebAssembly bridge) are
  automated from the first slice.
- Browser acceptance is a manual checklist run in current Chrome, Firefox and
  Safari first. We record which browser versions were actually tested and mark
  the rest as unverified. Browser automation is decided later.

## Guard Policy

<!-- Affirmed by the team. Mode: strict, relaxed, or off. Strict here holds for every intent, whatever one person asks in chat; relaxed or off here applies to every intent whose policy came from its scope, unless project.md or the person sets another; changing this line changes it. A section under the retired Change Control heading, written by an earlier release, is still read. -->

## Deployment

- Delivery is reproducible and local. From a clean checkout we document the
  prerequisites and one command each to build the engine, run the CLI and serve
  the viewer.
- Hosting and registry publishing are later decisions.

## Code Style

- We use `rustfmt` (the standard Rust formatter), `clippy` (the standard Rust
  linter) and idiomatic Rust naming.
- Clippy warnings fail the local pre-merge check from the start.
## Forbidden

<!-- Team-specific forbidden patterns -->

## Mandated

<!-- Team-specific mandates -->

## Corrections

<!-- Self-learning loop appends here. -->
