# Risk and Sequencing Rationale — TimeTravel (MVP)

This file explains why the Bolts are in the order they are. A **Bolt** is one build pass over a piece of the work, ending in something that runs and a short list of things it must show; here each Bolt builds one unit of work. The **walking skeleton** is the thin first slice that runs the whole way through, built first to prove the pieces connect. **WSJF** (Weighted Shortest Job First) is a scoring formula that divides value, urgency and risk reduction by size; it was considered and not used (see below). It stands alone; the Bolts are listed in `bolt-plan.md`.

## Sources

- **BP** the Bolt plan: `bolt-plan.md` in this folder; **TA** `team-allocation.md`; **EDM** `external-dependency-map.md`.
- **UW** the units: `../units-generation/unit-of-work.md` (the `unit-of-work` artifact); **UD** the dependency map: `../units-generation/unit-of-work-dependency.md` (the `unit-of-work-dependency` artifact); **SM** `../units-generation/unit-of-work-story-map.md`.
- **CMP** the component catalogue: `../domain-design/components.md` (the `components` artifact); **CS** the contract: `../contract-design/contract-summary.md`.
- **REQ** the requirements: `../requirements-analysis/requirements.md`; **FD** the feasibility assessment: `../../ideation/feasibility/feasibility-assessment.md`; **TP** `../practices-discovery/team-practices.md`.
- **DQ** the answered delivery questions: `delivery-planning-questions.md` (Q1 to Q8).

## The order

B1 U1 walking skeleton → B2 U2 engine and contract → B3 U3 surfaces → B4 U4 cross-surface checks → B5 U5 viewer session and timeline → B6 U6 viewer navigation and inspector → B7 U8 local delivery → B8 U7 viewer recorded mode (Should have). [DQ Q1]

## How the order was chosen

No scoring model was used. The order follows, in this priority: [DQ Q2]

1. **The dependency map.** A unit is never built before a unit it depends on. This fixes B1 first and leaves only a few real choices: U4 and U5 can both follow U3, and U7 and U8 can both follow U6.
2. **Walking skeleton first.** The team's practice is to prove the whole path before widening it. B1 runs the same one-bar request through the Rust library, the command line tool and the browser bridge, and selects the 1/5 and 1/6 ticks in the viewer. If the Rust, WebAssembly and viewer path did not work, every later Bolt would be built on a guess. [TP] [FD]
3. **Risk first among the free choices.** The biggest risks are keeping every position exact, and the three surfaces drifting apart. So the engine and its checks (B2 to B4) come before the viewer is widened (B5 and B6). A mistake in exact arithmetic is cheap to fix before the viewer depends on it and expensive afterwards.
4. **Must have before Should have.** Local delivery (B7, U8) is required for the first run from a clean checkout. The recorded-response mode (B8, U7) is optional, so it is last, and the viewer works without it.

## The risks and where the plan answers them

| Risk (from the owner's list, Q6) | Where the plan tackles it | What shows it is handled |
|----------------------------------|---------------------------|--------------------------|
| Exactness: every position and elapsed time exact, with no rounding | B1 proves the exact path for two cases; B2 proves it across the whole tested range | B2's worked examples and boundary tests; the exact-value layer is tested at the `2^127 − 1` bound |
| The three surfaces drifting apart | B1 runs an automated agreement check; B3 finishes both adapters; B4 widens the check | The cross-surface checks pass over the whole recorded set |
| The WebAssembly and Leptos toolchain | B1 proves the Rust-to-WebAssembly build and the viewer in a browser | The B1 demonstration, with tool versions recorded |
| Viewer speed at deep zoom (60 FPS) and engine speed (50 ms) | The engine target is measured in B2 (native) and B3 (through the bridge); the frame rate is measured in B5, B6 and B7 as the viewer grows | Measurements recorded at each point, as two separate targets; they are measured and reported, not pass or fail gates |
| The size of U1 | B1 is kept to the two agreed cases and its verification scope, with internal checkpoints inside the one Bolt | The four internal checkpoints in the bolt plan |

[DQ Q3, Q6] [REQ NFR3, NFR4]

## Alternatives considered

- **Viewer sooner (U1, U2, U3, U5, U6, U4, U8, U7).** Visible progress earlier, but the cross-surface checks would come after the viewer already depends on the engine's output. Not chosen. [DQ Q1]
- **A formal WSJF score.** Most of the order is already fixed by the dependencies, so a score would only rank a few units and add effort without changing the order. Not used. [DQ Q2]
- **Smaller Bolts than one unit per Bolt.** More merges and more coordination for a single owner; the XL units get internal checkpoints instead. [DQ Q3]
- **Parallel Bolts.** The dependency map allows U4 beside U5 and U7 beside U8, but one owner reviews each checkpoint and each Bolt starts from the approved `main`, so Bolts run one at a time. [DQ Q4]

## What would change the order

- If the B1 demonstration shows the Rust-to-WebAssembly path is unworkable, the plan stops and goes back to design before B2.
- If measurements in B2 or B3 miss the 50 ms target, the engine or the result conversion is revisited before the viewer is widened.
- If the owner wants the recorded mode earlier (for example, to develop the viewer against recorded responses), B8 can move to just after B6, because its prerequisites are U4 and U6. It cannot move earlier than that.

## Assumptions & Open Questions

- Measurements are taken on the owner's M1 Pro MacBook, the reference machine. [REQ NFR3]
- N is decided in browser design before B5. [REQ]
