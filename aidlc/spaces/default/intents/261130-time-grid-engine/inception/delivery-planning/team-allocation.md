# Team Allocation — TimeTravel (MVP)

A **Bolt** is one build pass over a piece of the work, ending in something that runs and a short list of things it must show; here each Bolt builds one unit of work on one short-lived branch and ends in one squash merge into `main`. A **mob** is the group that builds a Bolt together. In this project the mob is one AI developer agent working with the project owner, who is the single decision-maker. This file says who builds and approves each Bolt. It stands alone; the Bolts themselves are described in `bolt-plan.md`.

## Sources

- **BP** the Bolt plan: `bolt-plan.md` in this folder.
- **UW** the units and what each owns: `../units-generation/unit-of-work.md` (the `unit-of-work` artifact), with the dependency map `../units-generation/unit-of-work-dependency.md` (the `unit-of-work-dependency` artifact).
- **CMP** the component catalogue: `../domain-design/components.md` (the `components` artifact), and **REQ** the requirements: `../requirements-analysis/requirements.md`.
- **TP** the team practices: `../practices-discovery/team-practices.md`, and **DQ** the answered delivery questions: `delivery-planning-questions.md` (Q1 to Q8).

## Why there is one mob

Team formation is not part of this MVP plan, and no separate developers are recorded. So the plan assigns the AI developer agent (`aidlc-developer-agent`) to every Bolt. There is one team, so this is not a Program Board (a shared board that coordinates several teams): there is nothing to coordinate between teams. [DQ Q7] [TP]

## Who does what

| Bolt | Unit | Builds | Approves the checkpoint | Browser checks |
|------|------|--------|-------------------------|----------------|
| B1 | U1 walking skeleton | AI developer agent | Project owner | Recorded with browser versions; unavailable browsers marked unverified |
| B2 | U2 engine and contract | AI developer agent | Project owner | Not applicable (no viewer change) |
| B3 | U3 surfaces | AI developer agent | Project owner | Not applicable |
| B4 | U4 cross-surface checks | AI developer agent | Project owner | Not applicable |
| B5 | U5 viewer session and timeline | AI developer agent | Project owner | Recorded with browser versions |
| B6 | U6 viewer navigation and inspector | AI developer agent | Project owner | Recorded with browser versions |
| B7 | U8 local delivery | AI developer agent | Project owner | The record of tested versions is the Bolt's deliverable |
| B8 | U7 viewer recorded mode (Should have) | AI developer agent | Project owner | Recorded with browser versions |

## What each side is responsible for

- **AI developer agent:** builds the Bolt on one short-lived branch; writes the tests first for the engine and the contract (exact values, range boundaries, cross-surface) and alongside each interaction for the viewer; runs the one local pre-merge command (formatting, lint with warnings failing, build, tests, coverage); keeps the internal checkpoints inside the Bolt; prepares the manual browser checklist and records its results and the browser versions; records the measurements for the 50 ms and 60 FPS targets; and squash-merges only after the owner approves.
- **Project owner:** answers the open design questions (such as the bar-count limit N, settled before B5 needs it), approves every checkpoint before the merge, approves the verification command that B1 proposes, covers the manual browser checks that need their MacBook when the developer agent cannot access it (Safari runs only on macOS), and can steer the order at any checkpoint.

## Working rules for this plan

- One Bolt is built at a time and each starts from the approved `main`. The dependency map still shows which units could run independently (U4 beside U5, U7 beside U8); the plan does not use that. [DQ Q4]
- The first Bolt (the walking skeleton) finishes alone, is demonstrated end to end and is approved before anything else starts. [BP]
- The approved acceptance checks are required whether or not the 80% engine coverage floor is reached. [TP]
- If a needed tool is missing, that Bolt stops and the owner is told; no paid or closed-source tool is substituted. [DQ Q5]

## Assumptions & Open Questions

- The developer agent runs and records the browser checks it can; the owner covers the checks that need their MacBook when the agent cannot access it. The browser versions actually tested are recorded and the rest are marked unverified. [owner's decision at approval]
- If the 50 ms p95 or the 60 FPS target is missed, the measurement is recorded and the developer agent proposes a fix; both are targets and not merge gates. [owner's decision at approval]
- Who builds a Bolt could change if team formation is later added; this plan would then be revised. [assumption]
