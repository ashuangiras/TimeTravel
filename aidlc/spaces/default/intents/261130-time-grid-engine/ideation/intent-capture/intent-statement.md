# Intent Statement — TimeTravel

## Problem Statement

- TimeTravel generates a complete, reusable event grid for a requested musical range: it includes every sample frame in the range and preserves exact musical positions, including positions that fall between two frames, all on one timeline. [Q1] [desc]
- The browser is the first way to explore that grid, and it uses the same public contract that other consumers use. [Q1]
- The timeline maps bars, beats, subdivisions and sample frames together, so people can see where different grids line up, where they come close, and where a musical position falls relative to the sample clock. [desc]

## Terms Used in This Document

- Sample frame: one addressable instant on the audio sample clock; the sample rate sets how many occur per second. [desc]
- Exclusive end: the first frame just outside the selected range, so a range "ends at frame 768,000" means its last frame is 767,999. [desc]
- Public contract: the agreed definition of what callers send to TimeTravel, what they receive back, and how to interpret the results, so the library, the command line and the browser behave identically. [desc]
- Event grid: the complete set of musical positions and sample frames in the requested range. [desc]
- Rust library: code that another Rust program can call to request a grid. [desc]
- CLI (command-line interface): lets other tools request a grid from the terminal. [desc]
- WebAssembly interface: lets the browser call the engine directly. [desc]
- Quarter-note BPM: tempo counted as quarter notes per minute. [desc]

## Target Customer

- Musicians, producers and audio developers who want to explore the grid visually. [Q2]
- Developers who need the grid in their own tools, for example a sequencer or phase-alignment tool that resolves a bar range to sample frames. [Q2]
- One person may be both kinds of customer. [Q2]

## Success Metrics

- A user can select a bar range, zoom from the overview down to individual sample frames, and inspect coincident and nearly coincident ticks. [Q3]
- Concrete acceptance case: at 120 quarter-note BPM and 48 kHz, the browser lets a user inspect the one-fifth-of-a-beat and one-sixth-of-a-beat ticks independently when zoomed in. Taking the first nonzero tick of each subdivision in the first beat, they sit at frames 4,800 and 4,000, which is 800 frames (about 16.67 ms) apart. [Q9]
- TimeTravel needs no general threshold for "nearly coincident" ticks; its job is to preserve and display distinct positions, and the acceptance case above is the measurable check. [Q9]
- Technical acceptance: the Rust library, the CLI and the WebAssembly interface return the same musical and sample positions for the same request. [Q3]
- At 120 quarter-note BPM in 4/4 and 48 kHz, the half-beat is at frame 12,000. [Q3] [desc]
- At the same settings, one seventh of the first beat is at exactly 24,000/7 frames from the origin, whatever integer-frame rounding rule is later chosen. [Q3] [desc]
- At the same settings, bars 5–8 cover frames 384,000 through 767,999, with an exclusive end at frame 768,000. [Q3] [desc]
- Bar 5 returns the same positions when selected on its own and when selected within bars 5–8. [Q3]
- Converting a between-frame position to an integer frame address is tested separately, once its rule is defined. [desc]

## Initiative Trigger

- Moving from the proposed 50 ms cutoff to a sample-rate-based grid clarified the product: the timeline can represent every addressable sample frame and show how exact musical subdivisions relate to those frames. [Q4]

## Initial Scope Signal

- Workflow-selected scope: `mvp` (workflow-selected). [scope]
- Product boundary: the first version generates, represents and visualizes the grid, with one tempo, one repeating meter and one sample rate per timeline. [Q5]
- Product boundary: sequencing, audio playback, phase alignment, and editing or saving musical content are out of the first version. [Q5]

## Assumptions & Open Questions

- Open decision, belonging to browser design: the exclusive upper bound N on how many bars a view can show (the view shows exactly n bars; choose a whole number of bars from 1 through N − 1). [assumption]
- Open decision, belonging to contract design: the rule, including rounding, for converting a between-frame musical position to an integer frame address. [assumption]
- Open decision, belonging to contract design: the exact wire representation of grid requests and results. [assumption]

## Decision Rights for the Open Decisions

- The project owner is the decision-maker for all three open decisions above: the bar-count limit N stays open for browser design, and integer-frame rounding and the wire format stay open for contract design. [Q7] [Q9]
