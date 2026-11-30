# RAID Log — TimeTravel

Risks, Assumptions, Issues and Dependencies. Sources: the approved intent statement (**IS**, `../intent-capture/intent-statement.md`), the answered feasibility questions (**FQ1–FQ8**) and the feasibility assessment (**FA**, `feasibility-assessment.md`). Likelihood and impact are the architect's judgement (L, M, H), to be revisited when the checks in FA are done.

## Risks

| ID | Risk | Likelihood | Impact | Mitigation | Source |
|----|------|-----------|--------|------------|--------|
| RK-01 | The browser cannot hold 60 FPS at deep zoom because too many ticks are drawn or pixel positions lose precision far from the origin. | M | M | Draw only visible ticks; use positions relative to the view; measure early on the reference laptop. | [FA] [FQ7] |
| RK-02 | Exact values are too large to pass to the browser unchanged (browser scripts hold whole numbers exactly only up to about 9 × 10^15). | M | M | Settle the wire format in contract design with this limit in mind; test the largest values in the stated range. | [FA] [FQ6] |
| RK-03 | The owner's limited or unspecified experience with Leptos and WebAssembly slows the viewer work. | M | L | Prove the build path with a minimal app first; keep the viewer scope narrow. | [FQ5] |
| RK-04 | Behaviour differs between Chrome, Firefox and Safari (canvas performance, WebAssembly handling). | L | M | Test all three from the first working viewer, not at the end. | [FQ7] |
| RK-05 | The deferred decisions (N, integer-frame rounding, wire format) are settled late and force rework in the viewer or the contract. | M | M | Decide them in the stages built for them; keep the contract the single source of meaning. | [IS] |
| RK-06 | Hidden gaps in exactness for fractional BPM at the edges of the test range (20 and 400 BPM, 44.1 kHz). | L | H | Include these cases in the feasibility checks and acceptance tests. | [FA] [FQ6] |

## Assumptions

Every assumption below is the architect's inference, not a fact the person confirmed. It is listed here so a later stage can ask about it.

| ID | Assumption | If wrong | Source |
|----|------------|----------|--------|
| AS-01 | Frame counts and fraction parts in the stated test range stay below the largest whole number a browser script holds exactly. | The wire format needs a different encoding for large values. | [assumption] |
| AS-02 | Chrome, Firefox and Safari are all available on the reference laptop for testing. | Some browser support cannot be verified in the first version. | [assumption] |
| AS-03 | The tools to install (WebAssembly target, Trunk, `wasm-bindgen`) can be downloaded without access restrictions on the owner's network. | Toolchain setup is delayed. | [assumption] |
| AS-04 | A decimal tempo such as 133.3 BPM can be converted to an exact fraction without ambiguity. | Tempo input needs a stricter definition in the contract. | [assumption] |

## Issues

| ID | Issue | Owner | Next step | Source |
|----|-------|-------|-----------|--------|
| IS-01 | The WebAssembly build target, Trunk and `wasm-bindgen` are not installed on this machine (Rust 1.93.1 and Cargo are). | Project owner | Install them when the first build needs them; installation is authorized. | [FQ5] |

## Dependencies

| ID | Dependency | Type | Source |
|----|------------|------|--------|
| DP-01 | Rust toolchain, the WebAssembly target, Trunk and `wasm-bindgen` | Tooling | [FQ5] |
| DP-02 | Leptos and Canvas 2D in current Chrome, Firefox and Safari | Technology | [IS] [FQ7] |
| DP-03 | Decisions by the project owner on N, integer-frame rounding and wire format | Decision | [IS] [FQ4] |
| DP-04 | Future consumers (sequencer, phase-alignment tools) depend on the public contract; none is needed for the first version. | Downstream | [IS] [FQ1] |
