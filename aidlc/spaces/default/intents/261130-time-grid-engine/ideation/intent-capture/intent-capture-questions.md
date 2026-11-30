# Intent Capture & Framing — Questions

## Sources

- [desc] Initial description: "TimeTravel · Product intent\n\nPurpose\nTimeTravel generates the complete event space for a selected musical range at a given sample rate. It maps bars, beats, subdivisions, and sample frames onto one timeline. The browser lets us explore that timeline and see where different grids line up, where they come close, and where a musical position falls relative to the sample clock.\n\nTimeTravel is a standalone Rust tool. Its public input and output contract makes the same timeline available to the browser and to other tools. The project scope is generation, representation, and visualization of the time grid. A sequencer or phase-alignment tool could use TimeTravel to resolve a range such as bars 5–8 to sample frames, then perform its own work on that range.\n\nWhat the engine takes in\n- Tempo: BPM together with the note value it counts. This makes quarter-note BPM and dotted-quarter BPM unambiguous.\n- Time signature: The bar structure. Beat grouping specifies how the bar is felt and divided, such as two groups of three eighth notes in 6/8.\n- Sample rate: The number of sample frames per second. It sets the spacing of the sample event grid.\n- Requested range: The portion of the timeline the caller wants, such as four bars beginning at bar 5. A subdivision query can focus on a particular division within that range.\n\nThe initial model uses one tempo, one repeating meter, and one sample rate per timeline, with a shared origin for musical time and sample time. Sample rate replaces the earlier 50 ms resolution cutoff.\n\nWhat the engine produces\nThe timeline has two complementary kinds of positions.\n- Sample frame: A discrete event address. Every frame in the requested range is part of the event space. Frame spacing follows the sample clock.\n- Musical position: An exact point on the timeline, such as a bar line, a beat, or one seventh of a beat. A position can fall exactly on a sample frame or between two frames.\n\nMusical division grids coexist. Halves, thirds, quarters, fifths, and finer divisions all share the same timeline. When two divisions reach the same exact point, TimeTravel represents one musical position and identifies both divisions. Two distinct musical positions remain distinct even when a frame conversion maps them to the same address.\n\nThe sample event space is complete at the supplied sample rate. Its regular spacing lets the engine represent a range compactly, for example as a first frame and a frame count. Musical subdivisions can be generated on demand down to one-frame spacing. The engine can return exact positions for a requested division without expanding every finer grid in the range.\n\nA position keeps the same musical coordinate and elapsed time from the origin whether the caller asks for a single bar or a longer range. Where an integer frame address is needed for a between-frame position, the public contract defines the conversion and its rounding behavior.\n\nBrowser experience\nThe browser is TimeTravel's interactive grid viewer. A shared ruler shows bars and beats. Aligned rows show the different beat subdivisions, labeled explicitly as fractions of a beat. Together they let us compare grids horizontally and see how their ticks line up across rows.\n- Choose a range. Set the starting bar and the number of bars to show. The selected range contains exactly n bars, where n is an integer and 1 <= n < N. Here N is the exclusive upper bound for the view setting.\n- Explore the range. Pan along the timeline and zoom into the selected bars. An overview keeps bar and beat structure legible. Closer zoom levels reveal finer subdivisions and eventually individual frames.\n- Inspect the grid. Point at or select a tick to see its exact musical position and elapsed time, which rows share it, and how it sits relative to the sample grid.\nLeptos is the chosen browser framework, with Canvas 2D for the timeline. The browser owns navigation, rendering, visible rows, and how much detail is drawn at each zoom level.\n\nStandalone contract\nThe engine exposes a stable, versioned contract for grid requests and results. The Rust library, the CLI for other tools, and the WebAssembly interface for the browser share those semantics. A given request produces the same musical and sample positions through each one.\n\nThe contract defines musical coordinates, sample addresses, range boundaries, and how results express subdivision membership. The browser can iterate using recorded grid responses. Changes to layout, zoom, or navigation can therefore be developed against the same engine contract.\n\nWorked example\nAt 120 quarter-note BPM in 4/4 and 48 kHz, a beat lasts 500 ms and spans 24,000 sample frames.\n- The half-beat tick lands at 250 ms, exactly on frame 12,000. The half-beat and quarter-beat grids share that position.\n- One seventh of the first beat is exactly 24,000/7 frames from the origin. It lies between frames 3,428 and 3,429. The musical position remains exact.\n- A four-bar selection starting at bar 5 covers bars 5–8. It spans 8 to 16 seconds from the origin, or frames 384,000 through 767,999 with an exclusive end at frame 768,000. Bar 5 resolves to the same positions when selected on its own.\n\nWhat success looks like\nA user can enter a tempo, meter, and sample rate, select a range of bars, and move from a musical overview to individual sample frames. They can see subdivision ticks that coincide and inspect ticks that sit close together. A separate tool can request the same range and obtain the same positions without opening the browser.\n\nThe numeric value of N, the integer-frame conversion rule for between-frame positions, and the exact wire representation are open contract and UI design decisions."
- [scope] Workflow-selected scope: `mvp`.

## Q1. [Product owner] What problem does TimeTravel solve first?

Context: the description says TimeTravel maps bars, beats, subdivisions and sample frames onto one timeline and lets people see where grids line up. This question picks the primary problem the first version must solve, which shapes every later requirement.

- A. Showing, in a browser, where different beat subdivisions line up or come close, and where a musical position falls on the sample clock
- B. Giving other tools (such as a sequencer or phase-alignment tool) exact musical-to-sample positions for a range, through a stable contract
- C. Both A and B equally
- D. Not yet defined
- X. Other (please specify)

[Answer]: B. Generate a complete, reusable event grid for a requested range, with exact musical positions and sample-frame addresses. The browser is the first way to explore that grid and uses the same contract as other consumers. (2026-11-30T16:05:08Z, **Mode:** chat)

## Q2. [Product owner] Who is the customer?

Context: the description names a browser user exploring the grid and "a separate tool" requesting the same range. This question confirms who benefits and what pain they have today.

- A. The person using the browser viewer to explore and compare grids (a musician, producer or audio developer)
- B. Developers of other tools (sequencer, phase-alignment, and similar) that call the engine through the CLI or library
- C. Both A and B; the same people may play either role
- D. Not yet defined
- X. Other (please specify)

[Answer]: C. Musicians, producers, and audio developers who want to explore the grid visually, plus developers who need the grid in their own tools. One person may do both. (2026-11-30T16:05:08Z, **Mode:** chat)

## Q3. [Product owner] What does success look like, and how will it be measured?

Context: the description lists a success picture (enter tempo, meter and sample rate; select bars; zoom from overview to single frames; a separate tool gets the same positions without the browser). This question picks which of those are the measurable success checks (select all that apply).

- A. A user can enter tempo, meter and sample rate, select a bar range, and move from overview to individual frames in the browser
- B. Coinciding and nearly coinciding subdivision ticks can be seen and inspected
- C. The library, the CLI and the WebAssembly interface return the same musical and sample positions for the same request
- D. The worked example in the description (120 BPM, 4/4, 48 kHz) reproduces exactly: half-beat at frame 12,000, one seventh of a beat at 24,000/7 frames, bars 5–8 as frames 384,000 to 767,999
- E. Not yet defined
- X. Other (please specify)

[Answer]: A, B, C, D. A user can select a bar range, zoom to individual frames, and inspect coincident and nearly coincident ticks. Rust, CLI, and WebAssembly agree for the same request. At 120 quarter-note BPM in 4/4 and 48 kHz, the half-beat is at frame 12,000, one seventh of a beat is at exactly 24,000/7 frames, and bars 5–8 cover frames 384,000–767,999. Also verify that bar 5 returns the same positions on its own and within bars 5–8. (2026-11-30T16:05:08Z, **Mode:** chat)

## Q4. [Product owner] What triggered this initiative now?

Context: the description says the sample rate replaces "the earlier 50 ms resolution cutoff". This question confirms why the work starts now.

- A. Replacing the earlier 50 ms resolution cutoff with a sample-rate-based event grid
- B. A downstream tool (such as a sequencer or phase-alignment tool) needs these positions
- C. Both A and B
- D. Not identified
- X. Other (please specify)

[Answer]: A. Moving from the proposed 50 ms cutoff to a sample-rate-based grid clarified the product. The timeline can represent every addressable sample frame and show how exact musical subdivisions relate to those frames. (2026-11-30T16:05:08Z, **Mode:** chat)

## Q5. [Product owner] What should the first version leave out?

Context: the workflow scope (`mvp`) is already chosen. This asks only what the product should not do in this first version. The description already says the initial model has one tempo, one repeating meter and one sample rate per timeline (select all that apply).

- A. Tempo changes, meter changes or sample-rate changes within one timeline
- B. Sequencing, playback or phase-alignment work itself (TimeTravel only generates, represents and visualizes the grid)
- C. Editing or saving musical content in the browser
- D. None; nothing beyond the description's own limits
- E. Not yet defined
- X. Other (please specify)

[Answer]: A, B, C. The MVP scope is generating, representing, and visualizing the grid, with one tempo, one repeating meter, and one sample rate per timeline. Sequencing, audio playback, phase alignment, and editing or saving musical content are out of scope. (2026-11-30T16:05:08Z, **Mode:** chat)

## Q6. [Stakeholder lead] Who are the key stakeholders and what does each care about?

Context: the description does not name people or teams. This question records who is involved without inventing roles (select all that apply).

- A. The project owner / author, who owns the product intent and the contract decisions
- B. Browser users exploring the grid
- C. Developers of other tools that consume the CLI or library
- D. None beyond the person answering; stakeholders not yet identified
- X. Other (please specify)

[Answer]: A, B, C. The project owner cares about scope and contract stability. Browser users care about readable comparison and navigation. Developers consuming the grid care about exact, deterministic results and clear range and frame semantics. (2026-11-30T16:05:08Z, **Mode:** chat)

## Q7. [Stakeholder lead] Who decides scope and priority, and who only influences them?

Context: the description leaves open the numeric value of N, the integer-frame conversion rule and the wire representation. Someone must own those decisions.

- A. The project owner alone decides; others give input
- B. The project owner decides, with the consumers of the contract (other-tool developers) as key influencers
- C. A group decides jointly
- D. Not yet defined
- X. Other (please specify)

[Answer]: A. The project owner makes scope, priority, and contract decisions. Browser users and downstream developers can inform those decisions through feedback. (2026-11-30T16:05:08Z, **Mode:** chat)

## Q8. [Stakeholder lead] Are there communication or reporting requirements?

Context: this sets whether stakeholders need regular updates or review points beyond each stage's approval.

- A. No special cadence; approval at each workflow stage is enough
- B. Regular progress updates to named stakeholders (say who and how often)
- C. Not applicable
- D. Not yet defined
- X. Other (please specify)

[Answer]: A. Use the AI-DLC stage approvals as review points. No separate reporting cadence is needed for the MVP. (2026-11-30T16:05:08Z, **Mode:** chat)

## Consolidated Summary Confirmation

- Problem: a complete, reusable event grid for a requested range, with exact musical positions and sample-frame addresses; the browser is the first way to explore it and uses the same contract as other consumers (Q1)
- Customer: musicians, producers and audio developers exploring the grid visually, plus developers who need the grid in their own tools; one person may do both (Q2)
- Success: select a bar range, zoom to single frames, inspect coincident and near-coincident ticks; Rust, CLI and WebAssembly agree; the 120 BPM / 4/4 / 48 kHz worked example holds (frame 12,000, 24,000/7 frames, bars 5–8 = frames 384,000–767,999); bar 5 is identical alone or within bars 5–8 (Q3); at 120 quarter-note BPM and 48 kHz, the 1/5-beat and 1/6-beat ticks can be inspected independently when zoomed in, with the first nonzero tick of each subdivision in the first beat (frames 4,800 and 4,000) 800 frames (about 16.67 ms) apart (Q9)
- Trigger: moving from the proposed 50 ms cutoff to a sample-rate-based grid (Q4)
- Left out of v1: tempo, meter or sample-rate changes within a timeline; sequencing, playback, phase alignment; editing or saving musical content (Q5)
- Stakeholders: project owner (scope and contract stability), browser users (readable comparison and navigation), consuming developers (exact, deterministic results and clear range and frame semantics) (Q6)
- Decisions: the project owner decides scope, priority and contract; users and downstream developers give feedback (Q7); the project owner also decides the three deferred items: bar-count limit N (browser design), frame rounding and wire format (contract design) (Q9 feedback)
- Reporting: stage approvals are the review points; no separate cadence (Q8)

Does this all look correct before I generate the artifact?

- Looks correct
- Request changes

[Answer]: Looks correct

## Q9. [Product owner] Must the browser let you inspect the 1/5-beat and 1/6-beat ticks independently?

Context: the intent statement needed a concrete check for "nearly coincident" ticks. At 120 quarter-note BPM a beat is 24,000 frames at 48 kHz, so the first 1/5-beat tick is at frame 4,800 and the first 1/6-beat tick is at frame 4,000, 800 frames (about 16.67 ms) apart.

- A. Yes, make this the acceptance case: when zoomed in, I can inspect both ticks independently
- B. No, use a different check
- C. Not yet defined
- X. Other (please specify)

[Answer]: A. Yes. At 120 quarter-note BPM and 48 kHz, the browser must let me inspect the `1/5`-beat and `1/6`-beat ticks independently when zoomed in. The ticks are exactly 800 frames apart, or about 16.67 ms. (2026-11-30T16:15:58Z, **Mode:** chat) The person said TimeTravel has no need for a general "nearly coincident" threshold: its job is to preserve and display distinct positions. The person also recorded the project owner as the decision-maker for all three deferred items: the bar-count limit N stays open for browser design, and integer-frame rounding and wire format stay open for contract design.

## Assumption Confirmation

The revised intent statement now lists three open decisions the description defers (they are open questions, not agreed answers):

- Open decision, belonging to browser design: the exclusive upper bound N on how many bars a view can show (the view shows exactly n bars; choose a whole number of bars from 1 through N − 1). [assumption]
- Open decision, belonging to contract design: the rule, including rounding, for converting a between-frame musical position to an integer frame address. [assumption]
- Open decision, belonging to contract design: the exact wire representation of grid requests and results. [assumption]
- The three open decisions (bar-count limit N, integer-frame rounding, wire format) are listed in intent-statement.md; the project owner is the decision-maker for all three. [assumption]

- A. Accept assumptions
- B. Convert to follow-up questions

[Answer]: A. Accept assumptions
