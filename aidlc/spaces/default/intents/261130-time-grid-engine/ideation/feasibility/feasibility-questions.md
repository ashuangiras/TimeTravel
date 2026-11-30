# Feasibility & Constraints — Questions

Reference: the approved intent statement (`../intent-capture/intent-statement.md`) says TimeTravel is a standalone Rust tool whose library, CLI and WebAssembly interface share one contract, with a Leptos and Canvas 2D browser viewer. It is a new project (no existing code), and the first version leaves out sequencing, playback, phase alignment and editing or saving content.

## Q1. [Product owner] What existing systems must the first version work with?

Context: the intent mentions other tools (a sequencer, a phase-alignment tool) as possible consumers of the contract, but names no specific system.

- A. None; other tools will use the contract later, and nothing needs integrating in the first version
- B. One or more specific tools must consume it in the first version (say which)
- C. Not yet defined
- X. Other (please specify)

[Answer]: A. No external integrations are required for the MVP. The library, CLI, and browser must agree on the meaning of a request and on the musical positions and sample-frame range it returns. Future sequencers, phase-alignment tools, and other consumers can use the public contract. (2026-11-30T16:24:59Z, **Mode:** chat)

## Q2. [Product owner] Are there regulatory, licensing or compliance requirements?

Context: this checks for data-protection rules, licence limits on dependencies, or accessibility requirements for the browser viewer.

- A. None known
- B. Accessibility requirements for the browser viewer (say which standard)
- C. Licence restrictions on dependencies (say which)
- D. Not yet defined
- X. Other (please specify)

[Answer]: A. No specific requirements have been identified. Use keyboard-operable controls, visible focus, and a text readout for the selected position. These are usability targets. No formal accessibility conformance target or dependency-license policy has been set. (2026-11-30T16:24:59Z, **Mode:** chat)

## Q3. [Product owner] What budget and timeline constraints apply to the first version?

Context: this sets how conservative the feasibility assessment should be about effort.

- A. No fixed deadline or budget; the author works at their own pace
- B. A target date or effort limit exists (say what)
- C. Not yet defined
- X. Other (please specify)

[Answer]: A. No fixed deadline or budget has been specified. Plan for local development with open-source tooling and no required paid services. (2026-11-30T16:24:59Z, **Mode:** chat)

## Q4. [Product owner] Are there organizational blockers or competing priorities?

Context: for example other projects competing for the owner's time, or a dependency on someone else's decision.

- A. None known
- B. Yes (say what)
- C. Not yet defined
- X. Other (please specify)

[Answer]: A. None known. The project owner handles stage approvals and decisions on scope, priority, and the public contract. (2026-11-30T16:24:59Z, **Mode:** chat)

## Q5. [Technical lead] What is the owner's experience with the chosen technology, and is the toolchain acceptable to install?

Context: the intent chooses Rust, Leptos and Canvas 2D. On this machine Rust 1.93.1 and Cargo are installed, but the WebAssembly build target, a Leptos build tool (such as Trunk) and `wasm-bindgen` are not yet installed.

- A. Experienced with Rust; new to Leptos and WebAssembly, so allow extra learning time
- B. Experienced with Rust, Leptos and WebAssembly
- C. New to most of it; treat the technology as a feasibility risk
- D. Installing the extra tools (WebAssembly target, Trunk, `wasm-bindgen`) is fine
- E. Not yet defined
- X. Other (please specify)

[Answer]: D. Installation approved. The project owner authorizes installation of the tools needed to build and run the chosen Rust and Leptos browser stack, including the WebAssembly target, Trunk, and `wasm-bindgen` tooling as required by that build. The owner's experience with Rust, Leptos, and WebAssembly is unspecified. Verify the build path with a minimal Leptos/WebAssembly app. (2026-11-30T16:24:59Z, **Mode:** chat)

## Q6. [Technical lead] What range of sample rates, tempos and timeline lengths must the first version support?

Context: the worked example uses 48 kHz and 120 BPM. The limits decide the size of the numbers the engine must hold exactly and how many ticks the browser may need to draw.

- A. Common audio sample rates (such as 44.1, 48, 88.2, 96 and 192 kHz), any practical tempo, and timelines up to a few hundred bars
- B. Only 44.1 kHz and 48 kHz for the first version
- C. Any whole-number sample rate, with no fixed limit on tempo or length
- D. Not yet defined
- X. Other (please specify)

[Answer]: X. Use a concrete feasibility test range. Verify sample rates of 44.1, 48, 88.2, 96, and 192 kHz and tempos from 20 to 400 BPM, including fractional BPM. Exercise queries near the origin and hundreds of bars into the timeline. Check that a bar yields identical positions when queried alone and as part of a larger range. Use these values as feasibility test coverage. Keep the complete sample-frame range representable without enumerating every frame, and generate requested musical subdivisions on demand. The exclusive upper bound `N` on the number of bars visible in the browser remains a browser design decision. (2026-11-30T16:24:59Z, **Mode:** chat)

## Q7. [Technical lead] Which browsers must the viewer support, and how smooth must panning and zooming be?

Context: Canvas 2D drawing at the closest zoom levels can mean many ticks on screen, so a smoothness target shapes how much detail is drawn.

- A. Current versions of Chrome, Firefox and Safari; panning and zooming should feel smooth (about 60 frames per second) on an ordinary laptop
- B. Current Chrome only for the first version; smoothness is best effort
- C. Not yet defined
- X. Other (please specify)

[Answer]: A. Target current Chrome, Firefox, and Safari. Use the owner's M1 Pro MacBook as the reference machine and aim for about 60 FPS during pan and zoom. Treat this as a performance target. Verify the workflow from a bar overview to individual sample frames. For the approved Q9 check, use 120 quarter-note BPM, 4/4, and 48 kHz. Zoom until the first nonzero tick of each of the `1/5`-beat and `1/6`-beat subdivisions in the first beat can be selected separately. Select each and verify that the inspector reports frame 4,800 for `1/5` and frame 4,000 for `1/6`. Any zoom level at which both ticks can be selected independently satisfies the check. (2026-11-30T16:24:59Z, **Mode:** chat)

## Q8. [Technical lead] How will the first version be delivered?

Context: the intent leaves out operations, so this only asks where the engine and viewer are expected to run.

- A. Run locally only: the library, the CLI and the viewer served from the owner's machine
- B. Also publish the viewer as a static website (say where)
- C. Also publish the library and CLI to a package registry such as crates.io
- D. Not yet defined
- X. Other (please specify)

[Answer]: A. Local delivery. Provide a Rust library, a CLI that runs locally, and a browser viewer served locally. Static hosting and package registry publication can be decided later. (2026-11-30T16:24:59Z, **Mode:** chat)

## Consolidated Summary Confirmation

- Integrations: none for the MVP; the library, CLI and browser agree on request meaning and returned positions, and future consumers use the public contract (Q1)
- Regulatory and compliance: none identified; usability targets are keyboard-operable controls, visible focus and a text readout of the selected position; no formal accessibility or licence policy (Q2)
- Budget and timeline: no fixed deadline or budget; local development with open-source tooling and no required paid services (Q3)
- Blockers: none known; the project owner handles approvals and decisions on scope, priority and the public contract (Q4)
- Technology: installing the WebAssembly target, Trunk and `wasm-bindgen` is authorized; the owner's experience is unspecified; verify the build path with a minimal Leptos/WebAssembly app (Q5)
- Test range: sample rates 44.1, 48, 88.2, 96 and 192 kHz; tempos 20 to 400 BPM including fractional; queries near the origin and hundreds of bars in; a bar gives identical positions alone or inside a larger range; the full frame range stays representable without enumerating every frame and subdivisions are generated on demand; N stays a browser design decision (Q6)
- Browsers and performance: current Chrome, Firefox and Safari; M1 Pro MacBook as reference; about 60 FPS pan and zoom as a performance target; overview-to-single-frame workflow verified; Q9 check (frames 4,800 and 4,000 at 120 BPM, 4/4, 48 kHz) satisfied at any zoom level where both ticks are selectable (Q7)
- Delivery: local only (library, CLI and locally served viewer); static hosting and registry publication decided later (Q8)
- Deferred decisions stay with the project owner: N (browser design), integer-frame rounding and wire format (contract design)

Does this all look correct before I generate the artifact?

- Looks correct
- Request changes

[Answer]: Looks correct
