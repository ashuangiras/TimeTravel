# Personas — TimeTravel

Sources: the approved intent statement (**IS**, `../../ideation/intent-capture/intent-statement.md`), the approved requirements (**REQ**, `../requirements-analysis/requirements.md`), the stakeholder map (**SM**, `../../ideation/intent-capture/stakeholder-map.md`) and the answered story plan (**UQ1–UQ5**, `user-stories-questions.md`). The personas describe roles the intent names; they carry no invented background.

## Persona Summary

| Priority | Persona | Role | Source |
|----------|---------|------|--------|
| 1 | Grid explorer | Musician, producer or audio developer who explores the grid in the browser | [IS] [SM] [UQ1] |
| 2 | Tool developer | Developer whose own tool (for example a sequencer or a phase-alignment tool) needs the grid from the library or the command line | [IS] [SM] [UQ1] |

One person may be both. The project owner decides scope, priority and the public contract and approves each stage; the owner is a stakeholder, not a story persona. Checks and build work that serve the owner are recorded as engineering work linked to the stories they support (see `stories.md`). [SM] [UQ1]

## Persona 1: Grid Explorer

- **Who:** a musician, producer or audio developer who wants to see a musical range on one timeline. [IS] [SM]
- **Goals:**
  - See where different beat subdivisions line up, where they come close, and where a musical position falls relative to the sample clock. [IS]
  - Choose a range of bars, move from a bar overview down to individual sample frames, and inspect a tick for its exact position and elapsed time. [IS]
- **What they care about:** readable comparison of grids and easy navigation. [SM]
- **Context:** a desktop or laptop browser (current Chrome, Firefox or Safari), a mouse or trackpad, or the keyboard alone (keyboard operation is a requirement, NFR6). [REQ]
- **Pain points the product addresses:** a coarse time cutoff that hides how exact subdivisions relate to the sample frames (the earlier 50 ms cutoff). [IS]
- **Success looks like:** selecting a bar range, zooming to individual frames, and inspecting both coinciding and close ticks. [IS]

## Persona 2: Tool Developer

- **Who:** a developer who builds a tool that needs the same time grid without opening the browser, such as a sequencer or a phase-alignment tool. [IS] [SM]
- **Goals:**
  - Resolve a range such as bars 5 to 8 to sample frames and exact musical positions, then do their own work on that range. [IS]
  - Get the same positions through the Rust library and the command line as the browser shows. [IS]
- **What they care about:** exact, deterministic results and clear range and frame semantics. [SM]
- **Context:** calls the Rust library, or runs the command line tool and reads its result; depends on a stable, versioned contract. [IS] [REQ]
- **Pain points the product addresses:** results that differ between tools, unclear range boundaries, and unspecific errors. [IS] [REQ]
- **Success looks like:** requesting the same range as the browser and obtaining the same positions without opening the browser. [IS]

## Relationships and Priority

- The two personas share one contract, so a story written for one often has an acceptance criterion that the other relies on (for example, cross-surface agreement). [IS] [UQ1]
- The Grid explorer is ranked first because the browser is the first way to explore the grid; the Tool developer is ranked second and is served by the same contract. [IS]

## Assumptions & Open Questions

None. [UQ1]
