# Unit Dependencies — TimeTravel (MVP)

Sources: `unit-of-work.md` (the eight Units), the approved component catalogue and decisions (**CMP** `../domain-design/components.md`, **ADR** `../domain-design/decisions.md`), the requirements (**REQ** `../requirements-analysis/requirements.md`), the user stories (**US** `../user-stories/stories.md`), the refined mockups (`../refined-mockups/mockups.md`, `interaction-spec.md`) and the answered questions (**UQ1–UQ6**, `units-generation-questions.md`). This document describes topology only: what can depend on what. It does not recommend a build order or identify a critical path; Delivery Planning makes those economic choices using this map. [UQ4]

A Unit depends on every Unit whose code its own code or tests need to build or pass. Units with no edge between them may be built at the same time, each in its own copy of the project that has none of the others' work in it, so each Unit's code and tests must pass with its own code, the Units it depends on, and the project as it stands. Only real build and test dependencies are recorded. [UQ4]

## The Dependency Graph

Each line reads "unit depends on units". Only direct dependencies are listed; a Unit also needs the Units those depend on.

```
U1 u1-walking-skeleton              depends on: (nothing)
U2 u2-engine-and-contract           depends on: U1
U3 u3-surfaces                      depends on: U2
U4 u4-cross-surface-checks          depends on: U3
U5 u5-viewer-session-and-timeline   depends on: U3
U6 u6-viewer-navigation-inspector   depends on: U5
U7 u7-viewer-recorded-mode          depends on: U4, U6
U8 u8-local-delivery                depends on: U3, U6
```

```mermaid
graph TD
    U2[u2-engine-and-contract] --> U1[u1-walking-skeleton]
    U3[u3-surfaces] --> U2
    U4[u4-cross-surface-checks] --> U3
    U5[u5-viewer-session-and-timeline] --> U3
    U6[u6-viewer-navigation-inspector] --> U5
    U7[u7-viewer-recorded-mode] --> U4
    U7 --> U6
    U8[u8-local-delivery] --> U3
    U8 --> U6
```

An arrow points from a Unit to a Unit it depends on. The graph has no cycle.

### Why each edge exists

| Unit | Depends on | Why its code or tests need it |
|------|------------|-------------------------------|
| U2 | U1 | It widens the minimal contract and engine that U1 builds; its tests run against the project and the checks U1 provides. U1's success fixtures and both of its limit regressions (`0000000120` and 65 division entries that reduce to {5, 6}, kept as raw-input fixtures) are explicit U2 test dependencies: U2 must return the same results for the success fixtures and the same `limit-exceeded` errors for both regressions, and every request U1 accepts must be accepted by U2 |
| U3 | U2 | The complete command line tool and bridge call `EngineApi` and use the complete contract |
| U4 | U3 | The cross-surface checks run each recorded request through the library, the command line tool and the WebAssembly interface |
| U5 | U3 | The viewer's session calls the bridge, and its tests need the complete contract and engine behind it (through U3). U5 does **not** need U6: it owns `Messages` and the input through which a selection-cleared notice is shown, and it draws the focus bracket, selection marker and guide line from supplied state, so U5 builds and passes its tests with supplied state and supplied notices |
| U6 | U5 | `Navigation` and `Inspector` read the grid from `GridSession`, send pan and zoom calls to `TimelineView`, supply the focus and selection state that U5 draws, and supply the selection-cleared notice to `Messages`' input when reconciliation clears the selection |
| U7 | U4, U6 | Recorded mode needs the records and the lookup from U4, and the inspector's source line and the session from U5 and U6 |
| U8 | U3, U6 | The documents build and run the command line tool and serve the viewer, and verify both from a clean checkout |

U1 is the first Unit in the graph and has no dependency. Every other Unit depends, directly or through others, on U1, because each widens a slice that U1 built.

## Unit Edge Block

```yaml
units:
  - name: u1-walking-skeleton
    depends_on: []
  - name: u2-engine-and-contract
    depends_on: [u1-walking-skeleton]
  - name: u3-surfaces
    depends_on: [u2-engine-and-contract]
  - name: u4-cross-surface-checks
    depends_on: [u3-surfaces]
  - name: u5-viewer-session-and-timeline
    kind: ui
    depends_on: [u3-surfaces]
  - name: u6-viewer-navigation-inspector
    kind: ui
    depends_on: [u5-viewer-session-and-timeline]
  - name: u7-viewer-recorded-mode
    kind: ui
    depends_on: [u4-cross-surface-checks, u6-viewer-navigation-inspector]
  - name: u8-local-delivery
    kind: packaging
    depends_on: [u3-surfaces, u6-viewer-navigation-inspector]
```

U1, U2, U3 and U4 carry no `kind` on purpose (UQ6, UQ7): each mixes responsibilities of different kinds (U4 holds automated checks, shared fixtures and the recorded-response lookup that U7 uses), and a single kind would hide relevant design work.

## The Walking Skeleton in the Graph

U1 is the first resolved Unit and the integrated slice. It can run before every later Unit because it contains the minimum of each component the slice touches, at the fixed 120 quarter-note BPM, 4/4 and 48 kHz configuration: a first contract (the initial subset of the shared wire contract, defined in Contract Design, which precedes implementation, with the shared decoder checks for the encoded request: size, UTF-8, JSON, version, unknown fields and basic field shape, plus the tempo digit limits and the 64-entry divisions limit), just enough engine for the one-bar cross-surface case and the two-bar default viewer with rows 1/2 through 1/6 (any other request that passes the decoder checks returns `not-yet-supported`, because U1 does not establish full semantic validity; U2 adds that, and U1's success fixtures must still pass in U2), the command line tool and the bridge, a basic viewer with a working zoom control from the overview to a close-up where the 1/6 and 1/5 ticks are selected independently at frames 4,000 and 4,800, the automated check of agreement across the three surfaces, and the local pre-merge command with the 80% engine line-coverage floor. Later Units extend that contract under its versioning rules. A marker in a later plan cannot change this order; the order is in the graph. [UQ2] [TP]

## Integration Points

| Between | Integration point | Contract |
|---------|-------------------|----------|
| U2 and the surfaces | `EngineApi`, the library's one entry point | `GridContract`: version, request, result and error vocabulary |
| U3 (command line tool) and its callers | Standard input, standard output, standard error and the exit code | The contract's request and result, and the error catalogue; the encoding and exit codes are decided in contract design |
| U3 (bridge) and U5 | The WebAssembly interface that `GridSession` calls | The same contract; the wire format must preserve enough information for the viewer's exact viewport subtraction |
| U4 and U7 | The recorded requests and expected results, and the lookup by request | The contract's vocabulary |
| U5 and U6 | `GridSession`'s committed grid, row set and status; `TimelineView`'s pan and zoom actions, visible ticks and published hit positions; the focus and selection state that `TimelineView` draws; the selection-cleared notice that `Messages` shows | One way, from U6 to U5: U6 supplies state and the notice, and U5 draws and shows what it is given. Subscription from `TimelineView` to `Navigation` for hit positions; no call from U5 code into U6 code |
| U6 and U7 | `GridSession`'s source for the displayed grid, read by the inspector | The grid's source (live, or recorded with the example name) |

The contract is the only interface shared between Units, and no Unit shares mutable data with another. [UQ4]

## Parallel Development Opportunities

These sets of Units have no dependency between them, so several valid topological orderings exist. This section lists what is possible, not what is recommended.

- U4 and U5 depend only on U3 and not on each other.
- U4 and U6 have no edge between them (U6 depends on U5; U4 on U3), so they can be built at the same time once their own dependencies exist.
- U4 and U8 have no edge between them, so U8 does not wait for U4.
- U7 and U8 have no edge between them. Once its own prerequisites are met (U4 and U6 for U7; U3 and U6 for U8), each can proceed independently of the other.
- U8 depends on U3 and U6 only, so it does not wait for U4 or U7.
- U7 waits for both U4 and U6.

## Decisions Needed Before a Unit Builds

None of these is made here; each is listed with the stage that owns it so nothing built has to be reversed.

| Open decision | Owning stage | Units that need it |
|---------------|--------------|--------------------|
| The first-slice encoding (request, result, error and the exit codes for the one-bar and two-bar requests), defined as the initial subset of the shared wire contract that later Units extend under its versioning rules | Contract design (precedes implementation) | U1 |
| The numeric exact input, arithmetic and size limits; the integer-frame rule and rounding; the complete wire format; all numeric exit codes | Contract design | U2, U3, U4 |
| The bar-count limit N | Browser design, within Functional Design | U5 |
| The details of row changes in flight, in recorded mode and of keeping Update grid enabled and focused while pending | Functional Design | U5, U7 |

## Assumptions & Open Questions

- The half-open range-membership rule is settled; the other decisions above are open for their stages. [REQ]
- A story reaches several Units; the story map names every Unit that builds part of a story. [US]
- Whether any pair of Units that can be built at the same time actually are is Delivery Planning's decision. [UQ4]
