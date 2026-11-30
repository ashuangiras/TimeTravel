# User Stories — Questions (Story Plan)

Reference: the approved requirements (`../requirements-analysis/requirements.md`, FR1 to FR7 and NFR1 to NFR10), the scope document and intent backlog, and the team practices. The assessment (`user-stories-assessment.md`) decided to write stories. This is the story plan: who the stories are for, how they are grouped, how big they are and how they are prioritised. Each story will carry Given/When/Then acceptance criteria, built from the worked examples already in the requirements. The remaining stages of the plan include NFR Requirements, so a non-functional requirement may be covered by a story or handed to that stage with a named reason.

## Q1. [Product owner] Who are the personas the stories are written for?

Context: the intent names two kinds of customer: people who explore the grid in the browser, and developers whose tools need the grid from the library or command line. Several requirements are about checking and building the product (cross-surface agreement, the local pre-merge check, browser acceptance), which neither customer asks for directly.

- A. Two personas only: the grid explorer (musician, producer or audio developer using the browser) and the tool developer (calls the library or command line); checks and build work are acceptance criteria inside those stories
- B. The same two personas plus the project owner as a third persona, who verifies and maintains the product (runs the acceptance checks, the pre-merge check, and the build); stories for checks and delivery are written for that persona
- C. Not yet defined
- X. Other (please specify)

[Answer]: A. Two personas. Write product stories for the grid explorer using the browser and the tool developer using the library or CLI. Record cross-surface agreement as acceptance criteria. Track the local pre-merge check and reproducible build as engineering work linked to the stories they support. (2026-11-30T17:42:41Z, **Mode:** chat)

## Q2. [Product owner] How should the stories be grouped?

Context: the requirements are grouped by capability (timeline definition, range resolution, exact positions, subdivision grids, the contract, the command line and bridge, and the viewer). The intent backlog orders the work as a thin slice first, then the model and contract, then the bridge, then the viewer.

- A. By capability, following the requirement groups (one group of stories per requirement group, for example US1 for timeline definition and US7 for the viewer), and mark in the stories which ones make up the thin first slice
- B. By workflow slice, following the backlog order (the thin slice first, then the model and contract, then the command line and bridge, then the viewer, then the fixtures), with each slice cutting across requirement groups
- C. By persona, with all of one persona's stories together
- D. Not yet defined
- X. Other (please specify)

[Answer]: A. Group by capability and mark the first slice. Keep the requirement IDs visible in the story map. Tag the specific acceptance criteria needed for the one-bar path through the library, CLI, and browser. That lets the first slice cut across capabilities without pulling in their full scope. (2026-11-30T17:42:41Z, **Mode:** chat)

## Q3. [Product owner] How small should a story be?

Context: the requirements have 67 requirement IDs. Smaller stories are easier to test and build one at a time, but too many make the backlog hard to review.

- A. One story per observable behaviour, about 25 to 35 stories in total, each small enough to build and check in one or two days
- B. About 10 to 15 larger stories, one per capability, with the detail in the acceptance criteria
- C. Almost one story per requirement ID (about 60)
- D. Not yet defined
- X. Other (please specify)

[Answer]: B. Aim for 10-15 outcome-focused stories. Group related cases under one story and put the numeric examples and edge cases in its acceptance criteria. Split stories where the user outcome or verification path differs. Treat the count as a guide. (2026-11-30T17:42:41Z, **Mode:** chat)

## Q4. [Product owner] How should the non-functional requirements (speed, browser support, accessibility, platform, quality gates) be covered?

Context: stories describe behaviour a person can observe, while some non-functional requirements are checks on the whole product. The tracing table must show every requirement covered by a story, handed to a named later stage, or marked not applicable with a reason.

- A. Cover each one by a story or by acceptance criteria inside a feature story where a person can observe it (for example the 50 ms engine target, cross-surface agreement, keyboard operation, browser acceptance); hand the rest to NFR Requirements with a named reason
- B. Hand all non-functional requirements to NFR Requirements; stories carry only functional behaviour
- C. Not yet defined
- X. Other (please specify)

[Answer]: A. Make observable checks part of the stories. Cover keyboard-only range selection and panning, visible focus, independent selection of the ticks at 4,000 and 4,800, and cross-surface agreement. Keep under 50 ms p95 and 60 FPS as separate measurement targets. Hand benchmark setup, platform verification, and other product-wide checks to NFR Requirements with a named reason. Every requirement ID should have a traceable destination. (2026-11-30T17:42:41Z, **Mode:** chat)

## Q5. [Product owner] How should priorities and out-of-scope items appear in the stories?

Context: the scope document ranks the capabilities (must have for the timeline model, range resolution, subdivisions, contract, command line, bridge, range selection, pan and zoom, inspection, viewer usability and cross-surface checks; should have for the viewer's fixture mode; and a list of things out of the first version). The final first-version boundary is set later in Delivery Planning.

- A. Give every story a priority (must have, should have, could have, won't have) taken from the scope document, and write the out-of-scope items (saving settings, shareable links, theme switch, tablet layouts, other operating systems, sequencing and playback) as won't-have stories so they stay visible
- B. Give every story a priority taken from the scope document, and leave the out-of-scope items out of the stories (they stay in the requirements)
- C. Not yet defined
- X. Other (please specify)

[Answer]: B. Prioritize in-scope stories from the approved scope. Keep exclusions in the requirements and link to them from the story map. Fixture mode remains Should have. Cross-surface checks and the fixtures needed to run them remain Must have. (2026-11-30T17:42:41Z, **Mode:** chat)

## Q6. [Product owner] The product lead reviewed the stories. Which findings should be fixed, and how?

Context: the review found two major and twelve minor findings (R-01 to R-14) in the first draft. The owner asked for the two major findings and the traceability gap to be fixed, for the stories to keep their 15-story structure, and for the acceptance criteria to be more concrete.

- A. Fix all findings as the review suggested
- B. Fix only the two major findings and the traceability gap
- X. Other (please specify)

[Answer]: X. Fix R-01 to R-14 with the owner's own wording. Keyboard panning (R-01): start from a zoomed-in timeline with a selected tick, pan using only the keyboard, and verify that the visible ruler positions change, focus stays in the timeline and the inspector still shows the selected tick; at either edge, further panning leaves the view at the selected range boundary; the exact keys stay open for browser design. First-slice command line check (R-02): send one request on standard input for bar 1 at 120 quarter-note BPM, 4/4 and 48 kHz with divisions 1/5 and 1/6, and verify exit code zero, one parseable result on standard output, a range starting at frame 0 with 96,000 frames, and first nonzero ticks at frames 4,800 and 4,000; whether a successful call may write to standard error stays open for contract design. Concrete checks (R-03 to R-09): using only the keyboard, set Start bar 2 and Bars to show 1, choose Update grid and verify the ruler shows bar 2; use zero for invalid bar inputs so the check does not depend on N; use -1 and 1.5 as invalid division examples; check the agreed state changes (first open shows pre-filled settings and an empty timeline; a pending or failed update keeps and labels the previous grid when one exists; a successful changed request clears the selection; pan and zoom keep it); independent tick selection verifies frames 4,000 and 4,800, exactly 800 frames apart. Traceability and wording (R-10 to R-14): map FR1 to FR7 as parent entries that roll up to their child stories and account for all 67 IDs while keeping the six named NFR hand-offs; keep 60 FPS a measured and reported target; link each exclusion to the requirement IDs it bounds where they exist; align US6.3's benefit with its existing persona; make the non-colour selection cue observable through a marker or text. Keep the 15-story structure. (2026-11-30T17:53:37Z, **Mode:** chat)

## Consolidated Summary Confirmation

- Personas: two, the grid explorer (browser) and the tool developer (library or command line); cross-surface agreement is recorded as acceptance criteria; the local pre-merge check and reproducible build are engineering work linked to the stories they support (Q1)
- Grouping: by capability, with the requirement IDs visible in the story map; the specific acceptance criteria needed for the one-bar path through the library, command line tool and browser are tagged as the first slice, so the slice cuts across capabilities without pulling in their full scope (Q2)
- Size: about 10 to 15 outcome-focused stories as a guide; related cases are grouped under one story, with numeric examples and edge cases in its acceptance criteria; stories are split where the user outcome or verification path differs (Q3)
- Non-functional coverage: observable checks are part of the stories (keyboard-only range selection and panning, visible focus, independent selection of the ticks at frames 4,000 and 4,800, cross-surface agreement); under 50 ms at the 95th percentile and 60 FPS stay separate measurement targets; benchmark setup, platform verification and other product-wide checks go to NFR Requirements with a named reason; every requirement ID has a traceable destination (Q4)
- Priorities: in-scope stories take their priority from the approved scope; exclusions stay in the requirements and are linked from the story map; fixture mode stays should have; cross-surface checks and the fixtures needed to run them stay must have (Q5)
- Review changes: keep the 15-story structure and make the criteria more concrete. Keyboard panning is checked from a zoomed-in view with a selected tick: the visible ruler positions change, focus stays in the timeline, the inspector still shows the selected tick, and at either edge further panning stays at the range boundary, with the keys left to browser design. The first-slice command line check sends one bar at 120 quarter-note BPM, 4/4 and 48 kHz with divisions 1/5 and 1/6 on standard input and verifies exit code zero, one parseable result, a range from frame 0 of 96,000 frames and first ticks at frames 4,800 and 4,000, with successful standard-error output left open for contract design. Concrete checks cover Start bar 2 with Bars to show 1 by keyboard, zero as the invalid bar value, -1 and 1.5 as invalid divisions, the agreed state changes (empty first open, labelled previous grid, selection cleared by a successful changed request and kept through pan and zoom) and ticks 800 frames apart. FR1 to FR7 are mapped as parent entries so all 67 IDs are accounted for, the six NFR hand-offs stay, 60 FPS stays measured and reported, exclusions link to requirement IDs, US6.3's benefit fits its persona and the non-colour selection cue is a marker or text (Q6)

Does this all look correct before I generate the artifact?

- Looks correct
- Request changes

[Answer]: Looks correct
