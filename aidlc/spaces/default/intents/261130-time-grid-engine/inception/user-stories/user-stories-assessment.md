# User Stories Assessment — TimeTravel

Sources: the approved requirements (**REQ**, `../requirements-analysis/requirements.md`), the intent statement (**IS**, `../../ideation/intent-capture/intent-statement.md`), the scope document (**SD**, `../../ideation/scope-definition/scope-document.md`), the intent backlog (**IB**, `../../ideation/scope-definition/intent-backlog.md`) and the team practices (**TP**, `../practices-discovery/team-practices.md`).

## Decision

**Execute.** User stories add value for this project. [REQ] [IS]

## Rationale

- There are user-facing features: a browser viewer with range selection, pan and zoom, keyboard navigation, tick inspection and several states (FR7). Stories keep each interaction tied to a person and a purpose. [REQ] [IS]
- There is more than one kind of user: people who explore the grid in a browser, and developers whose tools request the grid through the library or command line. Their needs differ, so stories separate them. [IS] [REQ]
- The business logic is intricate: exact positions, half-open ranges, subdivision membership, validation limits and contract versioning (FR1 to FR5). Given/When/Then criteria turn the worked examples into pass/fail checks. [REQ]
- The team practices test the engine first and the viewer as it is built, so testable acceptance criteria written now feed the first tests directly. [TP]

## Factors Considered

- **Project type:** new (greenfield) product, solo owner, local delivery. [TP] [REQ]
- **User-facing scope:** a Leptos and Canvas 2D browser viewer plus a command line tool and a Rust library. [IS]
- **Complexity signals:** exact arithmetic, three surfaces that must agree, a versioned public contract, and keyboard accessibility. [REQ]
- **Cross-team work:** none; a single owner. This does not argue against stories because the other signals apply. [TP]

## Where Stories Add the Most Value

- Keeping the three surfaces' agreement visible as acceptance checks on the stories that rely on it. [REQ]
- Making the keyboard-only paths and the recovery behaviour in the viewer observable. [REQ]
- Turning the worked examples (bars 5 to 8, the 1/5 and 1/6 ticks, the 128 BPM bar boundary, the 24,000 and 24,001 divisions) into acceptance criteria that QA can run. [REQ] [TP]

## Assumptions & Open Questions

None beyond the open design decisions already listed in the requirements (bar-count limit N, integer-frame rounding, wire format, numeric limits, exit codes). [REQ]
