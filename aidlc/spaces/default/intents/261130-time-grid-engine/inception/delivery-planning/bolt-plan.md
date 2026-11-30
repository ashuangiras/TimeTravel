# Bolt Plan — TimeTravel (MVP)

A **Bolt** is one build pass over a piece of the work, ending in something that runs and a short list of things it must show. In this plan one Bolt builds exactly one unit of work, on one short-lived branch, and ends in one squash merge into `main` (a squash merge folds all of the branch's commits into one). The **walking skeleton** is the thin first slice that runs the whole way through, built first to prove the pieces connect before the real features go in. Bolt 1 is the walking skeleton. A **Definition of Done** is the short checklist that says a Bolt is finished. A **confidence hypothesis** is the observable thing that shipping the Bolt proves or disproves.

## Sources

- **UW** the units and what each owns: `../units-generation/unit-of-work.md` (the `unit-of-work` artifact).
- **UD** the dependency map: `../units-generation/unit-of-work-dependency.md` (the `unit-of-work-dependency` artifact) and **SM** the story map: `../units-generation/unit-of-work-story-map.md`.
- **CMP** the component catalogue: `../domain-design/components.md` (the `components` artifact).
- **CS** the contract: `../contract-design/contract-summary.md`.
- **REQ** the requirements: `../requirements-analysis/requirements.md`; **US** the stories: `../user-stories/stories.md`; **MCK** the refined mockups: `../refined-mockups/mockups.md`.
- **TP** the team practices: `../practices-discovery/team-practices.md`.
- **DQ** the answered delivery questions: `delivery-planning-questions.md` (Q1 to Q8, confirmed in the consolidated summary).

## The plan at a glance

| Bolt | Unit | Size | Needs first | Marker | What shipping it proves |
|------|------|------|-------------|--------|-------------------------|
| B1 | U1 walking skeleton | XL | nothing | **Walking skeleton** | The whole path works end to end, exactly, in the two agreed cases |
| B2 | U2 engine and contract | XL | B1 | | Exactness holds across the full engine and the full validation |
| B3 | U3 surfaces | M | B2 | | The command line tool and the bridge are thin, complete and fast |
| B4 | U4 cross-surface checks | M | B3 | | The three surfaces cannot drift apart unnoticed |
| B5 | U5 viewer session and timeline | XL | B3 | | The viewer shows and zooms the grid smoothly and validates its input |
| B6 | U6 viewer navigation and inspector | L | B5 | | Everything works by keyboard; focus and selection are separate and exact |
| B7 | U8 local delivery | S | B3, B6 | | A clean checkout builds, runs and serves as documented |
| B8 | U7 viewer recorded mode | S | B4, B6 | **Should have** | The viewer can be checked against recorded responses, with the source always clear |

Bolt numbers follow the build order, so B7 is unit U8 and B8 is unit U7. U8 is built before the optional U7. [DQ Q1, Q3]

## How the plan is run

- **One Bolt at a time**, each starting from the approved `main`. Construction runs unit by unit and serially. The dependency map still shows which units could run independently (U4 beside U5, U7 beside U8); this plan does not use that. [DQ Q4, Q8]
- **The first Bolt finishes alone.** B1 (the walking skeleton) runs through every applicable design step and its code, is demonstrated end to end, and is approved by the project owner at a checkpoint before any later Bolt starts. The first design-stage review does not count as a shipped skeleton. [TP]
- **A checkpoint closes every Bolt.** The project owner approves it before the squash merge. The AI developer agent builds every Bolt. [DQ Q7]
- **Internal checkpoints** are points inside one Bolt where the checks run and the work is committed on the same branch. They are not separate merges and need no separate approval. Only the XL Bolts (B1, B2, B5) have them. [DQ Q3]
- **The verification command stays unset** until B1 has created and demonstrated the real local command. B1's checkpoint proposes it for the owner's approval; it is then reused at every later checkpoint. [DQ Q8]
- **The engine walks units in dependency order.** Where the dependency map allows several units next (after B6: U7 and U8), this plan's order, U8 before U7, is the one followed. The owner can steer it at any checkpoint.

## The Definition of Done every Bolt shares

A Bolt is done when all of these hold. [DQ Q7] [TP]

1. The acceptance criteria listed for that Bolt pass.
2. The one documented local command passes: formatting, lint (clippy warnings fail it), build, tests, and coverage. Engine line coverage stays at or above **80%**. The approved acceptance checks are required whether or not the percentage is met.
3. For a Bolt that changes the viewer (B1, B5, B6, B8), the relevant manual browser checks are run and recorded with the browser versions actually tested. A browser that is not available is recorded as **unverified**; the checks continue in the browsers that are available.
4. The project owner approves the checkpoint before the merge.

The Bolt entries below list only what is specific to each Bolt, on top of these four.

## Bolt entries

### B1 — U1 walking skeleton (XL)

- **Marker:** walking skeleton. It is the first resolved unit in the dependency map and has no prerequisite.
- **Builds:** the project and the one local pre-merge command; the contract's decoder and the minimal engine; the command line tool and the bridge for the two agreed cases; the three-surface agreement check; the basic viewer with a working zoom control. It runs at 120 quarter-note BPM, 4/4 grouped 1+1+1+1 and 48 kHz, for the one-bar case (divisions 5 and 6) and the two-bar viewer case (divisions 2 to 6). [UW U1] [CS]
- **Internal checkpoints (one branch, one squash merge):**
  1. The project and the local pre-merge command: formatting, lint, build, tests and coverage run, with clippy warnings failing it.
  2. The contract decoder and the minimal engine through the Rust library: the first exact positions, shared membership at frame 12,000, and the two narrow limits.
  3. The command line tool and the bridge, with the automated three-surface agreement check on the one-bar request.
  4. The basic viewer with the zoom control, and the final demonstration.
- **Definition of Done (in addition to the shared four):**
  - The eleven first-slice criteria pass: AC1.1.1, AC2.1.1, AC3.1.1, AC4.1.1, AC5.1.1, AC6.1.1, AC6.2.1, AC7.1.1, AC7.2.1, AC7.3.1 and AC7.4.1.
  - The Rust-to-WebAssembly build works and the viewer runs in a browser.
  - The two U1 limit regressions (tempo `0000000120` and 65 division entries that reduce to {5, 6}) both return `limit-exceeded`, and `frameRounding: "nearest"` is accepted on both supported requests.
  - The local command exists, passes, and is proposed for the owner's approval as the verification command.
- **Confidence hypothesis:** the library, the command line tool and the browser bridge give identical, exact answers for the one-bar request, and the Rust, WebAssembly and viewer path works end to end, so the later Bolts only widen a path that is known to work.
- **Expected demo:** the one-bar request through the library, the command line tool and the bridge agrees automatically. The two-bar viewer zooms from the overview to the first beat, where the 1/6 and 1/5 ticks are selected independently and the inspector reports frames **4,000** and **4,800**, exactly 800 apart. The local command passes with engine coverage at or above 80%.
- **Real project check that proves it:** the local pre-merge command B1 creates (to be named and approved at its checkpoint). It must run every test level the testing practice requires, and the coverage check.
- **Builder and approver:** AI developer agent; the owner approves the checkpoint.

### B2 — U2 engine and contract (XL)

- **Needs first:** B1. **Builds:** the complete contract and engine: exact arithmetic, the full timeline definition (every counted note, meter, grouping, sample rate), the half-open range rule for any bars, all divisions with shared memberships, unavailable spans and the result-size guard, full field validation, and the derived-value checks. [UW U2]
- **Internal checkpoints (one branch, one squash merge):**
  1. Exact arithmetic, the timeline definition and the range rule.
  2. Grid generation with shared memberships, unavailable spans and the position budget.
  3. The contract's full validation and the engine entry point.
- **Definition of Done (in addition to the shared four):** AC1.1.2 to AC1.1.5, AC1.2.1 to AC1.2.5, AC2.1.2 to AC2.1.6, AC3.1.2 to AC3.1.4, AC4.1.2 to AC4.1.6, AC4.2.1, AC4.2.2 and AC5.1.2 to AC5.1.5 pass. U2 returns the same results as U1 for every request U1 accepts (the U1 success fixtures) and the same `limit-exceeded` errors for U1's two regressions. The `2^127 − 1` boundary is tested directly in the exact-value layer. Every reachable limit and the first value beyond it is tested. The 50 ms engine target is measured natively and recorded. [CS]
- **Confidence hypothesis:** exactness holds across the whole tested range (sample rates 44.1 to 192 kHz, tempos 20 to 400 BPM including fractional ones, positions near the origin and hundreds of bars in, the four agreed meters, the 128 BPM bar boundary, divisions 24,000 and 24,001), the range rule leaves no gap or overlap, and a typical request completes under **50 ms at the 95th percentile**.
- **Expected demo:** the worked examples reproduce exactly, including 24,000/7 frames between two frames, and the bar boundary at 82,687.5 frames with bar 1 as frames 0 to 82,687. Every error case in the contract returns its code, rule and field.
- **Builder and approver:** AI developer agent; the owner approves.

### B3 — U3 surfaces (M)

- **Needs first:** B2. **Builds:** the complete command line tool and bridge as thin adapters over the shared decoder and the engine entry point. [UW U3]
- **Definition of Done (in addition to the shared four):** AC6.1.2, AC6.1.3 and AC6.1.4 pass: errors on standard error with empty standard output, exit codes 0, 1 and 2, malformed and empty input as request errors, and equivalence with the library. The bridge reports start-up failure in the shared error shape. The 50 ms target is measured through the bridge (a typical two-bar request, warm, result conversion included) and recorded.
- **Confidence hypothesis:** both adapters stay thin, with no musical logic of their own, and the bridge meets **50 ms at the 95th percentile** with its result conversion included.
- **Expected demo:** the same request run through the library, the command line tool and the bridge gives identical results; each error case shows the agreed code on the agreed stream and exit code.
- **Builder and approver:** AI developer agent; the owner approves.

### B4 — U4 cross-surface checks (M)

- **Needs first:** B3. **Builds:** the recorded grid fixtures (the worked examples) and their lookup, the raw-input error fixtures, and the full automated cross-surface checks over the tested range. [UW U4] [CS]
- **Definition of Done (in addition to the shared four):** AC6.2.2 and AC6.2.3 pass. Every grid fixture runs through the library, the command line tool and the bridge and the three agree. The raw-input cases run through the command line tool and the shared byte decoder (and through the bridge when it can accept the input). The two U1 limit regressions are kept as raw-input fixtures, outside the viewer's lookup, so the 65-entry request never matches the {5, 6} success fixture. The U1-to-U2 compatibility check is kept: every request U1 accepts, U2 accepts with the same result.
- **Confidence hypothesis:** any drift between the three surfaces is caught automatically, across sample rates, tempos, positions and the four meters.
- **Expected demo:** the automated checks pass over the whole recorded set; a deliberately broken surface is caught.
- **Builder and approver:** AI developer agent; the owner approves.

### B5 — U5 viewer session and timeline (XL)

- **Needs first:** B3. **Builds:** the settings form and its checks, the session (latest submission wins, the previous result kept visible), the messages including the input for the selection-cleared notice, and the timeline (ruler, rows, pointer pan and zoom, the zoom controls, single-frame zoom, density bands, unavailable spans, Add and Remove row), including drawing the focus bracket, selection marker and guide line from supplied state. It is buildable and testable without B6. [UW U5] [CS]
- **Internal checkpoints (one branch, one squash merge):**
  1. The settings form and the session.
  2. The timeline, viewport and rows.
  3. Density bands, unavailable spans and the messages.
- **Definition of Done (in addition to the shared four):** AC7.1.2, AC7.1.3, AC7.2.2, AC7.3.2, AC7.3.6, AC7.5.2, AC7.5.4, AC7.5.5, AC7.5.6 and AC7.5.8 pass, with U5's tests using supplied state and supplied notices. The bar-count limit N has been decided in browser design before the Bars to show check is built. The manual browser checks and versions are recorded. The 60 FPS pan and zoom target is measured and recorded.
- **Confidence hypothesis:** the viewer draws every row aligned on one ruler, validates input and keeps the previous result readable, and pan and zoom stay near **60 frames per second** from the bar overview to single-frame detail.
- **Expected demo:** change settings, see invalid-field messages and focus, update the grid, add and remove rows, pan and zoom with the pointer down to single frames, and see a density band where ticks are too close.
- **Builder and approver:** AI developer agent; the owner approves.

### B6 — U6 viewer navigation and inspector (L)

- **Needs first:** B5. **Builds:** keyboard and pointer navigation, selection and the inspector; it supplies the focus and selection state and the selection-cleared notice to B5's components. It is the final owner of AC7.2.3 and AC7.5.1. [UW U6]
- **Definition of Done (in addition to the shared four):** AC7.3.3, AC7.3.4, AC7.3.5, AC7.3.7, AC7.4.2 to AC7.4.5, AC7.5.3, AC7.5.7, AC7.2.3 and AC7.5.1 pass. Range selection, panning, zooming and tick inspection work by keyboard alone, focus and selection are separate, and a position between two frames shows the two frames and no rounded frame. The manual browser checks and versions are recorded. The 60 FPS target is measured again.
- **Confidence hypothesis:** a keyboard-only user can do everything a pointer user can, and the inspector always reports exact values.
- **Expected demo:** the keyboard path from the walkthrough (Up from the 1/6 tick lands on frame 0 of the 1/5 row, Right to 4,800, Enter selects it), panning to a range edge, and the selection kept or cleared after a row is removed.
- **Builder and approver:** AI developer agent; the owner approves.

### B7 — U8 local delivery (S)

- **Needs first:** B3 and B6. **Builds:** the documented prerequisites and one command each to build the engine, run the command line tool and serve the viewer, verified from a clean checkout on Apple-silicon macOS, and the record of tested browser versions. [UW U8]
- **Definition of Done (in addition to the shared four):** AC6.1.5 passes. A clean checkout with no prior data, cache or configuration produces the result AC6.1.1 describes, and the viewer opens to its empty state. The record names which of Chrome, Firefox and Safari were actually tested, with versions, and marks each other **unverified**. Other systems are documented as unverified. The 60 FPS target is measured once more on the finished viewer.
- **Confidence hypothesis:** someone other than the author can build, run and serve the project from a clean checkout using only the documents.
- **Expected demo:** a clean checkout, the three documented commands, and the viewer in the available browsers.
- **Builder and approver:** AI developer agent; the owner approves.

### B8 — U7 viewer recorded mode (S, Should have)

- **Needs first:** B4 and B6. **Builds:** the developer setting that chooses live or recorded mode, the lookup of the matching recorded response, the mismatch message, and the banner and inspector source line. Optional: the viewer works without it. [UW U7] [CS]
- **Definition of Done (in addition to the shared four):** AC6.3.1 and AC6.3.2 pass. The viewer in recorded mode shows the recorded response and identifies it above the timeline and in the inspector; a request with no matching record keeps the current grid, says so, and stays in recorded mode. The manual browser checks and versions are recorded.
- **Confidence hypothesis:** the viewer's layout, zoom and navigation can be developed and checked against recorded responses without the engine, and the origin of a displayed grid is always clear.
- **Expected demo:** switch to recorded mode, load a recorded example, see the banner and the source line, then change a setting with no matching record and see the mismatch message.
- **Builder and approver:** AI developer agent; the owner approves. It is built last and only if the owner wants it.

## Check against the dependency map

The order B1 to B8 is a valid order for the dependency map (every unit comes after all the units it depends on). [UD]

| Bolt (unit) | Depends on (units) | Built after those Bolts? |
|-------------|--------------------|--------------------------|
| B1 (U1) | none | Yes (first) |
| B2 (U2) | U1 | Yes: B1 |
| B3 (U3) | U2 | Yes: B2 |
| B4 (U4) | U3 | Yes: B3 |
| B5 (U5) | U3 | Yes: B3 |
| B6 (U6) | U5 | Yes: B5 |
| B7 (U8) | U3, U6 | Yes: B3, B6 |
| B8 (U7) | U4, U6 | Yes: B4, B6 |

No Bolt is built before a unit it depends on, so no deviation from topological order needs justifying.

## Assumptions & Open Questions

- The bar-count limit N is decided in browser design within Functional Design, before B5 builds the Bars to show check; the chosen value must not exceed 10,001. [REQ] [CS]
- The name of the one local pre-merge command and the coverage and test tools are chosen in B1's design steps. [REQ] [TP]
- The developer agent runs and records the manual browser checks it can; the project owner covers the checks that need their MacBook when the agent cannot access it (Safari runs only on macOS). The browser versions actually tested are recorded and the rest are marked unverified. If the 50 ms p95 or 60 FPS target is missed, the measurement is recorded and the developer agent proposes a fix; neither is a merge gate. [owner's decision at approval]
