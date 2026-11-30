# Delivery Planning — Questions

Reference: the approved units and their dependencies (`../units-generation/unit-of-work.md`, `unit-of-work-dependency.md`, `unit-of-work-story-map.md`), the contract (`../contract-design/contract-summary.md`), the component catalogue (`../domain-design/components.md`), the requirements (`../requirements-analysis/requirements.md`), the stories (`../user-stories/stories.md`) and the team practices (`../practices-discovery/team-practices.md`). This stage plans the order in which the eight units are built. A **Bolt** is one build pass over a piece of the work, ending in something that runs and a short list of things it must show. The dependency map already fixes what must come before what; this stage chooses a path through it and records why. It does not decide which AI-DLC stages run. The bar-count limit N (browser design) stays open.

The units and what must come first (from the dependency map): U1 walking skeleton (no prerequisite); U2 engine and contract (after U1); U3 command line tool and bridge (after U2); U4 cross-surface checks (after U3); U5 viewer session and timeline (after U3); U6 viewer navigation and inspector (after U5); U7 viewer recorded mode, *Should have* (after U4 and U6); U8 local delivery (after U3 and U6).

The team's affirmed practice is to build the thin end-to-end slice first. A **walking skeleton** is that slice: the smallest version that runs the whole way through, built first to prove the pieces connect. So U1 is first, and its checkpoint is a real, human-approved demonstration before any later unit starts.

## Q1. [Delivery] After the walking skeleton, what order should the remaining units follow?

Context: any order that respects the dependencies is allowed. U4 and U5 can both start once U3 is done; U7 and U8 can both start once their own prerequisites are done. The order below is a choice about risk and value, not about what is possible.

- A. Engine side first, then the viewer, with the optional unit last: U1, U2, U3, U4, U5, U6, U8, U7. The exact arithmetic and the three-surface agreement (the biggest risks) are settled before the viewer is widened, and local delivery is verified before the *Should have* recorded mode
- B. Viewer sooner, for visible progress: U1, U2, U3, U5, U6, U4, U8, U7. The viewer is usable earlier, and the cross-surface checks are widened later
- C. Riskiest first, then delivery documents as early as the dependencies allow: U1, U2, U3, U4, U5, U6, U8, with U7 only if time allows
- X. Other (please specify)

[Answer]: A. Build U1 → U2 → U3 → U4 → U5 → U6 → U8 → U7. Establish exactness and cross-surface agreement before widening the viewer. Verify local delivery before taking on recorded-response mode, which stays Should have. (2026-11-30T20:34:25Z, **Mode:** chat)

## Q2. [Delivery] Should the order be scored with a formal model?

Context: **WSJF** (Weighted Shortest Job First) scores each piece of work as (value to users and the business + how time-critical it is + how much risk it removes) divided by its size, and does the highest score first. It helps when many independent pieces compete. Here most of the order is already fixed by the dependencies.

- A. No formal scoring. Order by the dependencies, then by risk reduction and the *Must have* versus *Should have* priorities, and record the reasoning in plain words
- B. A light WSJF score for the units that are not forced into a position (U4, U5, U7, U8), on a 1 to 5 scale, recorded in the rationale
- C. A full WSJF score for all eight units
- X. Other (please specify)

[Answer]: A. Use dependencies, risk, and agreed priorities. Record the reasoning in plain language. (2026-11-30T20:34:25Z, **Mode:** chat)

## Q3. [Delivery] How big should one Bolt be?

Context: the team's practice is one short-lived branch per unit of work, squash-merged to `main` after the local pre-merge check passes. U1 is sized XL; U2 is XL; U5 is XL; the rest are smaller.

- A. One unit per Bolt: eight Bolts, B1 to B8, in the order chosen in Q1. Each is one branch and one squash merge
- B. One unit per Bolt, except that small neighbours are bundled (for example U3 with U4, or U7 with U8) when they are built together
- C. Split the XL units into smaller Bolts (for example U1 into engine, surfaces and viewer slices), so each Bolt is smaller than a unit
- X. Other (please specify)

[Answer]: A. One unit per Bolt, on one short-lived branch with one squash merge. Use internal checkpoints for XL units. U1 remains one end-to-end deliverable. (2026-11-30T20:34:25Z, **Mode:** chat)

## Q4. [Delivery] Can several Bolts be built at the same time?

Context: units with no dependency between them (U4 with U5 and U6, U7 with U8) could be built at the same time, each in its own copy of the project. Construction currently runs one unit at a time (unit by unit, serially), and the first unit always finishes alone, with its checkpoint, before any other starts.

- A. One at a time, in order, throughout. A single owner reviews each checkpoint, and each Bolt starts from a `main` that already holds the previous one
- B. One at a time until the skeleton is approved, then allow independent Bolts in parallel where the dependency map permits (U4 beside U5, U7 beside U8)
- C. Parallel wherever the dependency map allows, from the second Bolt on
- X. Other (please specify)

[Answer]: A. Build one Bolt at a time for this MVP. Each starts from the approved `main`. Keep the dependency map accurate so it still shows which units could run independently. (2026-11-30T20:34:25Z, **Mode:** chat)

## Q5. [Delivery] Is anything outside this team going to hold the build up?

Context: nothing is hosted or published (delivery is local), no other team supplies data or approvals, and no paid or closed-source tool may be required. The things the build does depend on are tools that must be present on the machine: the Rust toolchain with a WebAssembly target and its packaging tool, the Leptos web framework, a local web server, and the three browsers for the manual acceptance checklist (Safari only runs on macOS).

- A. List those tools as the only external dependencies, each tied to the Bolt that first needs it (U1 needs the Rust and WebAssembly tools and one browser; U8 and the acceptance checklist need all three browsers). Nothing external blocks a Bolt, and if a tool is missing, that Bolt stops and the owner is told, without substituting a paid or closed-source tool
- B. As A, and also record the exact tool versions in the plan
- C. Record none: treat the build as fully self-contained
- X. Other (please specify)

[Answer]: B. Tie toolchain and browser prerequisites to the first Bolt that needs them. Record exact versions when verified. Use the already-authorized toolchain installation where needed. If a browser is unavailable, record that browser as unverified and continue checks in the available browsers. (2026-11-30T20:34:25Z, **Mode:** chat)

## Q6. [Delivery] What worries you most about this build, so we tackle it early?

Context: pick the ones that matter; each one shapes the confidence hypothesis of an early Bolt (the thing that shipping the Bolt proves or disproves).

- A. Exactness: keeping every musical position and elapsed time exact, with no rounding, across the engine and the three surfaces
- B. The three surfaces drifting apart: the library, the command line tool and the browser bridge giving different answers
- C. The WebAssembly and Leptos toolchain working end to end in the skeleton
- D. Viewer speed and smoothness at deep zoom (the 60 frames per second target and the 50 ms engine target)
- E. The size of U1, the largest first step
- X. Other (please specify)

[Answer]: A, B, C, D, E. In U1, prove the Rust-to-WebAssembly build and exact agreement across the library, CLI, and bridge. Keep U1 bounded to the two agreed cases and its verification scope. Measure browser responsiveness as the viewer grows. Keep under 50 ms p95 for grid requests and 60 FPS for pan and zoom as separate targets. (2026-11-30T20:34:25Z, **Mode:** chat)

## Q7. [Delivery] What does "done" mean for a Bolt, and who builds it?

Context: each Bolt needs a Definition of Done (a short checklist that says it is finished). The team's practices already include one documented local command that runs formatting, lint, build, tests and coverage (80% line coverage on the engine, clippy warnings failing), the approved acceptance checks (required whether or not coverage is met), and a manual browser checklist. No project exists yet, so there is no such command to run today; U1 creates it. Because the team has no separate developers recorded, the plan assigns the AI developer agent to every Bolt, with you approving at each checkpoint.

- A. A Bolt is done when its acceptance criteria pass, the one local command passes (so engine coverage stays at or above 80%), and, for viewer Bolts, the manual browser checklist items for the stories it covers are recorded. The AI developer agent builds every Bolt, and you approve each checkpoint
- B. As A, but the manual browser checklist is run once, at the end (U8), not per viewer Bolt
- X. Other (please specify)

[Answer]: A. The AI developer implements each Bolt. Its acceptance criteria and local pre-merge command must pass, including the 80% engine line-coverage floor. Record the relevant manual browser checks and versions for each viewer Bolt. The project owner approves each checkpoint before merge. (2026-11-30T20:34:25Z, **Mode:** chat)

## Q8. [Delivery] How should Construction run, and when is the verification command chosen?

Context: Construction currently runs one unit at a time (**unit by unit**: each unit's design stages and then its code, in order). The first unit, the skeleton, must finish and be approved by you before anything else. After each unit there is a checkpoint where a single recorded command checks the work. That command has to be one that runs the real project check, so it can only be chosen once U1 has created it.

- A. Keep Construction as unit by unit and serial. Leave the verification command unset for now, and have U1's own checkpoint propose it (the single local pre-merge command that U1 creates) for your approval
- B. Keep unit by unit and serial, and propose a placeholder verification command now
- C. Switch to stage by stage (all units' design first, then all units' code)
- X. Other (please specify)

[Answer]: A. Keep Construction serial and unit by unit. Leave the verification command unset until U1 creates and demonstrates the real local command. Propose that command at U1's checkpoint for approval. (2026-11-30T20:34:25Z, **Mode:** chat)

`N` stays open for browser design.

## Consolidated Summary Confirmation

- Build order (Q1): U1 → U2 → U3 → U4 → U5 → U6 → U8 → U7. Exactness and cross-surface agreement are established before the viewer is widened, and local delivery is verified before the recorded-response mode, which stays Should have. The order respects the dependency map (U7 needs U4 and U6, U8 needs U3 and U6, so both can follow U6).
- Prioritization (Q2): dependencies, risk and the agreed priorities decide the order, with the reasoning recorded in plain language and no scoring model.
- Bolt size (Q3): one unit per Bolt, eight Bolts, each on one short-lived branch and one squash merge. XL units (U1, U2, U5) use internal checkpoints. U1 remains one end-to-end deliverable.
- Parallel work (Q4): one Bolt at a time for this MVP, each starting from the approved `main`. The dependency map stays accurate and still shows which units could run independently (U4 beside U5, U7 beside U8).
- External dependencies (Q5): toolchain and browser prerequisites are tied to the first Bolt that needs them, with exact versions recorded when verified. The already-authorized installation (the WebAssembly build target, Trunk and `wasm-bindgen`; Rust 1.93.1 and Cargo are already installed) is used where needed. A browser that is unavailable is recorded as unverified, and the checks continue in the available browsers.
- Risks (Q6): all five. In U1, prove the Rust-to-WebAssembly build and the exact agreement across the library, the command line tool and the bridge. Keep U1 bounded to the two agreed cases and its verification scope. Measure browser responsiveness as the viewer grows. Keep under 50 ms at the 95th percentile for grid requests and 60 FPS for pan and zoom as two separate targets.
- Definition of done (Q7): the AI developer agent implements each Bolt. Its acceptance criteria and the local pre-merge command must pass, including the 80% engine line-coverage floor. The relevant manual browser checks and the browser versions are recorded for each viewer Bolt. The project owner approves each checkpoint before merge.
- Construction (Q8): serial and unit by unit. The verification command stays unset until U1 creates and demonstrates the real local command, and it is proposed at U1's checkpoint for approval.
- Still open: N, which browser design decides.
- Details I propose to complete these decisions (confirm or correct):
  - Bolt names follow the build order: B1 = U1, B2 = U2, B3 = U3, B4 = U4, B5 = U5, B6 = U6, B7 = U8 (local delivery), B8 = U7 (recorded mode).
  - Internal checkpoints are points inside one Bolt where the checks run and the work is committed on the same branch; they are not separate merges or approvals. B1 (U1): (1) the project and the local pre-merge command, (2) the contract decoder and the minimal engine through the library, (3) the command line tool and the bridge with the three-surface agreement check, (4) the basic viewer with the zoom control and the final demonstration. B2 (U2): (1) exact arithmetic, timeline and range, (2) grid generation and the result-size guard, (3) the contract's full validation and the engine entry point. B5 (U5): (1) the settings form and the session, (2) the timeline, viewport and rows, (3) density bands, unavailable spans and the messages.
  - Measurement: the 50 ms p95 engine target is measured in B2 for the native library and in B3 through the bridge (a typical two-bar request, warm, result conversion included); the 60 FPS pan and zoom target is measured in B5, again in B6, and again in B7 as the viewer grows. Both are recorded as measurements and not as pass or fail gates, as the requirements say.
  - The skeleton's expected demonstration (B1): the one-bar request through the library, the command line tool and the bridge agrees automatically; the two-bar viewer zooms from the overview to the first beat, where the 1/6 and 1/5 ticks are selected independently and report frames 4,000 and 4,800; and the one local command passes with engine coverage at or above 80%.
  - The engine walks units in dependency order from the dependency map. Where the map allows several units next (after U6: U7 and U8), the plan's order (U8 before U7) is what I will follow, and you can steer it at any checkpoint.
  - The external-dependency plan: U1 needs Rust 1.93.1 and Cargo, the WebAssembly target, Trunk, `wasm-bindgen`, Leptos and one browser; B7 (U8) and the manual acceptance checklist need Chrome, Firefox and Safari. Nothing outside this machine is needed.
  - The team plan assigns the AI developer agent to every Bolt with you as the single approver, because the scope skips team formation.
  - The documents also record the phase-boundary check: traceability from user stories, domain design and units generation shows no unresolved findings.

Does this all look correct before I generate the artifacts?

- Looks correct
- Request changes

[Answer]: Looks correct
