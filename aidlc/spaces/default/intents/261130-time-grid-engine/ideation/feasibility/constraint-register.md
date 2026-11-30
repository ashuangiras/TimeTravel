# Constraint Register — TimeTravel

Sources: the approved intent statement (`../intent-capture/intent-statement.md`, cited as **IS**) and the answered feasibility questions (`feasibility-questions.md`, cited as **FQ1–FQ8**). Technical and delivery constraints come first, then organizational and regulatory ones.

## Technical constraints

| ID | Constraint | Source | Effect on the work |
|----|------------|--------|--------------------|
| C-01 | One tempo, one repeating meter and one sample rate per timeline, with a shared origin for musical time and sample time. | [IS] | Keeps the model simple; tempo, meter or sample-rate changes are out of the first version. |
| C-02 | The Rust library, the CLI and the WebAssembly interface must return the same musical and sample positions for the same request, under one versioned public contract. | [IS] | One shared engine; the contract is the only place meaning is defined. |
| C-03 | Musical positions are exact; the complete sample-frame range is always represented, but not by listing every frame. | [IS] [FQ6] | Engine must work with exact values and describe a range compactly; subdivisions are generated on demand. |
| C-04 | Supported test range: sample rates 44.1, 48, 88.2, 96 and 192 kHz; tempos 20 to 400 BPM including fractional; queries near the origin and hundreds of bars in. A bar must give identical positions alone and inside a larger range. | [FQ6] | Sets the coverage of the feasibility and acceptance tests; not a statement of hard product limits. |
| C-05 | Browser viewer built with Leptos and Canvas 2D. | [IS] | Fixes the browser stack; the browser owns navigation, rendering, visible rows and detail per zoom level. |
| C-06 | Target current Chrome, Firefox and Safari, with about 60 FPS pan and zoom on the owner's M1 Pro MacBook (a performance target). | [FQ7] | Drives how much detail is drawn at each zoom level. |
| C-07 | The Q9 acceptance check: at 120 quarter-note BPM, 4/4 and 48 kHz, the first nonzero 1/5-beat and 1/6-beat ticks of the first beat can each be selected at some zoom level, and the inspector reports frame 4,800 and frame 4,000. | [IS] [FQ7] | Fixed, observable acceptance case for the viewer. |
| C-08 | Usability targets for the viewer: keyboard-operable controls, visible focus, and a text readout of the selected position. No formal accessibility conformance target. | [FQ2] | Viewer needs a text readout alongside the canvas. |
| C-09 | No external system integrations in the first version; other tools use the contract later. | [FQ1] | No integration work; contract quality matters more than adapters. |

## Delivery and organizational constraints

| ID | Constraint | Source | Effect on the work |
|----|------------|--------|--------------------|
| C-10 | Local delivery only: a library, a CLI that runs locally, and a locally served viewer. Static hosting and package-registry publication are decided later. | [FQ8] | No hosting, release or operations work in the first version. |
| C-11 | Open-source tooling only, no required paid services; no fixed deadline or budget. | [FQ3] | Tooling choices stay free; no schedule pressure but also no external commitment. |
| C-12 | Installing the WebAssembly build target, Trunk and `wasm-bindgen` is authorized. Rust 1.93.1 and Cargo are already installed. | [FQ5] | Removes a blocker; the build path must still be verified with a minimal app. |
| C-13 | The project owner makes decisions on scope, priority and the public contract and approves each stage; no organizational blockers are known. | [IS] [FQ4] | Single decision-maker keeps decisions fast. |

## Regulatory and compliance constraints

| ID | Constraint | Source | Effect on the work |
|----|------------|--------|--------------------|
| C-14 | No regulatory, licensing or compliance requirements have been identified; no dependency-licence policy has been set. | [FQ2] | None now; revisit if the library or CLI is published. |

## Deferred decisions (constraints not yet fixed)

| ID | Open decision | Decider | Source |
|----|---------------|---------|--------|
| D-01 | The exclusive upper bound N on how many bars a view can show (browser design). | Project owner | [IS] [FQ6] |
| D-02 | The rule, including rounding, for converting a between-frame position to an integer frame address (contract design). | Project owner | [IS] |
| D-03 | The exact wire representation of grid requests and results (contract design). | Project owner | [IS] |
