# Scope Document — TimeTravel (MVP)

Sources: the approved intent statement (**IS**, `../intent-capture/intent-statement.md`), the feasibility assessment (**FA**, `../feasibility/feasibility-assessment.md`), the constraint register (**CR**, `../feasibility/constraint-register.md`) and this stage's answered questions (**SQ1–SQ7**, `scope-definition-questions.md`). Capability names (CAP-1 to CAP-12) are defined in the questions file and repeated below.

## Scope Statement

The first version generates, represents and visualizes the time grid for a requested musical range, with one tempo, one repeating meter and one sample rate per timeline and a shared origin for musical time and sample time. The grid includes every sample frame in the range and preserves exact musical positions, including positions between frames. A Rust library, a command line and a WebAssembly interface share one versioned public contract, and a browser viewer explores the grid. [IS] [CR C-01, C-02]

## First Slice

The first working slice is a thin end-to-end one, using 120 quarter-note BPM, 4/4 and 48 kHz: resolve one bar, generate its one-fifth-of-a-beat and one-sixth-of-a-beat grids, show them in a basic browser viewer, and run the same request through the command line to show the engine works on its own. [SQ1]

## In Scope

| Capability | Priority | Source |
|------------|----------|--------|
| CAP-1 Timeline model: tempo with the note value it counts, time signature with beat grouping, sample rate, shared origin | Must have | [SQ2] [IS] |
| CAP-2 Range resolution: a requested range resolves to a first frame, a frame count and exact musical positions | Must have | [SQ2] [IS] |
| CAP-3 Subdivision grids generated on demand, with one position identifying every requested grid that reaches it | Must have | [SQ2] [SQ7] [IS] |
| CAP-4 Versioned public contract: musical coordinates, sample addresses, range boundaries, division membership | Must have | [SQ2] [IS] |
| CAP-5 Command line for other tools | Must have | [SQ2] [IS] |
| CAP-6 WebAssembly interface for the browser | Must have | [SQ2] [IS] |
| CAP-7 Range selection in the browser: starting bar and number of bars | Must have | [SQ2] [IS] |
| CAP-8 Pan and zoom from bar overview to individual sample frames | Must have | [SQ2] [IS] |
| CAP-9 Tick inspection: exact musical position, elapsed time, which rows share it, place relative to the sample grid | Must have | [SQ2] [IS] |
| CAP-11 Viewer usability: keyboard-operable controls, visible focus, text readout of the selected position | Must have | [SQ2] [CR C-08] |
| CAP-12 Cross-surface checks: library, command line and WebAssembly interface agree; includes the worked example, the 1/5-beat and 1/6-beat acceptance case and representative recorded responses | Must have | [SQ2] [IS] |
| CAP-10 Dedicated fixture mode in the viewer, so it can iterate against recorded grid responses | Should have | [SQ2] [IS] |

## Meter and Subdivision Coverage

- One explicit beat-grouping model covers simple, compound and irregular meters; each group defines a beat span for subdivision. [SQ6]
- Verified meters: 4/4, 3/4, 6/8 grouped 3+3 with dotted-quarter BPM, and 7/8 grouped 2+2+3. [SQ6]
- Any requested whole-number division of a beat span is generated on demand, down to one-frame spacing. The response says which requested grids share an exact position; between-frame positions keep their exact coordinates; the complete frame range stays available independently of the requested subdivisions. [SQ7] [IS]

## Out of Scope (Won't Have This Time)

- Sequencing, audio playback, phase alignment, and editing or saving musical content. [SQ2] [IS]
- Tempo, meter or sample-rate changes within one timeline. [SQ2] [IS]

## Sequencing and Dependencies

- Order of work is risk-first: prove the Leptos and WebAssembly build early, verify that a request with fractional BPM far from the origin keeps exact positions across the browser boundary, then measure pan and zoom at bar overview and single-frame detail on the reference laptop, keeping 60 FPS as a target. [SQ4] [FA]
- The contract is defined alongside the timeline model: its public meaning (exact positions, frame addresses, ranges, subdivision membership) is agreed before the command line and browser depend on it, and the command line and WebAssembly interface are built against it. [SQ3]
- There are no hard deadlines tied to any capability. [SQ5] [CR C-11]

## Open Decisions Carried Forward

The project owner decides all three. They stay deferred to their design stages: the exclusive upper bound N on how many bars a view can show (browser design), the rule and rounding for converting a between-frame position to an integer frame address (contract design), and the exact wire format (contract design). [IS] [SQ3] [CR D-01, D-02, D-03]

## Value Stream

```mermaid
flowchart LR
    A[Caller enters tempo, meter, sample rate and a bar range] --> B[Engine resolves the range to frames and exact musical positions]
    B --> C[Engine generates requested subdivision grids on demand]
    C --> D[Versioned public contract carries the result]
    D --> E1[Library and command line serve other tools]
    D --> E2[WebAssembly interface serves the browser]
    E2 --> F[Viewer shows ruler and aligned rows]
    F --> G[User pans, zooms and inspects a tick]
```

Each step turns the caller's request into something a person or another tool can use; the grid is complete at the sample rate and exact at the musical level. [IS] [SQ7]

## Assumptions & Open Questions

None beyond the three open decisions above; the feasibility assumptions about browser number limits, browser availability and tool downloads still stand in `../feasibility/raid-log.md`. [FA]
