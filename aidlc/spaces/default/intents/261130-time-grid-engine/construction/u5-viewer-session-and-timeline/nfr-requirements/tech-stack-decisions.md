# Tech Stack Decisions — u5-viewer-session-and-timeline

The tools and libraries U5 uses, and why. U5 adds no third-party crate or package: it extends the code and scripts U1 to U4 already use. Every choice is open source and free, and nothing needs a paid service.

## Sources

- **REQ** `../../../inception/requirements-analysis/requirements.md`: NFR1 (exactness), NFR2 (consistency), NFR7 (platform and build), NFR8 (quality gates), NFR9 (cost and delivery).
- **NQ** `nfr-requirements-questions.md`: Q3 (where the browser checks run, answered A) and the settled items at its head.
- **TP** `aidlc/spaces/default/memory/team.md` and `project.md`: the testing posture, the code style, the open-source rule and the exactness rule.
- **U1 to U4** `../../u1-walking-skeleton/nfr-requirements/tech-stack-decisions.md` (Rust, Leptos, Canvas 2D, Trunk, `wasm-bindgen`, `cargo-llvm-cov`) and the tool versions recorded at B4: Rust 1.93.1, `cargo-llvm-cov` 0.9.2, `wasm-bindgen` 0.2.130, Trunk 0.21.14, Node v26.3.0.
- **FD** `../functional-design/functional-spec.md` and `frontend-components.md` (where the code lives: `timetravel-viewer-core` for decisions, `timetravel-viewer` for the page).

## Decisions

| ID | Decision | Why | Version rule | Source |
|----|----------|-----|--------------|--------|
| NFR1.1 | **The viewport and every time are exact.** The origin, the visible span, the range extent `B × L` and the frame times are held as exact `Ratio` values (the existing fraction type in `viewer-core`) taken from the engine's own `time` values; pixels are computed after the exact subtraction of the origin, and floating point is used only for pixels. No numeric library is added. | The project rule that positions stay exact in the viewer's own arithmetic; pixel positions may be approximate. The existing `Ratio` already carries the checked 128-bit arithmetic with an `Option` for overflow, which T5 and NFR10.4 use. | None needed. | REQ NFR1, TP |
| NFR2.1 | **The viewer reads the engine and does not recompute it.** Ticks, memberships, unavailable spans, frames and elapsed times come only from engine answers. The two layout figures the viewer derives (the bar length `L` and the range extent `B × L`, and the estimate `E` of positions) are tested against the engine for the 821-request matrix: the extent must equal the engine's own range, and `E` must never be below the engine's position count. | ADR-006 and the consistency rule; a layout figure that could drift from the engine is pinned by a test. | None needed. | REQ NFR2, ADR-006 |
| NFR7.1 | The verified platform is Apple-silicon macOS (Rust 1.93.1, Trunk 0.21.14, `wasm-bindgen` 0.2.130, Node v26.3.0, current Chrome). Other systems and browsers are documented as unverified. | Fixed by the requirements; versions recorded at the checkpoint. | Record the installed versions and the Chrome version at the checkpoint. | REQ NFR7 |
| NFR7.2 | The viewer is built with Leptos on a Canvas 2D surface, built and served locally by Trunk on `127.0.0.1`; the measurement build uses the existing `measure` feature. No new framework. | Decided at U1; the pure logic stays in `timetravel-viewer-core` so it is tested natively without a browser. | As recorded at B1 and B4. | U1 NFR7.4 |
| NFR8.1 | **Tests for the pure logic come first.** The estimate, the planner, the tiles, the viewport, the rows, the settings checks, the hit test and the membership rules are specified by tests in `timetravel-viewer-core` before the behaviour is written, run natively in `bash scripts/check.sh`. This is stricter than the team's test-after posture for the viewer, and is adopted for logic that has no page; the page itself follows the posture (NFR8.2). **Evidence:** on the Bolt branch the commit that adds a module's failing tests precedes the commit that adds its behaviour, and the checkpoint evidence lists, per logic module, the two commits and the failing run. A module for which this was not done is listed with the reason. | The logic is the part with the numbers and the loops, and it can be tested without a browser. | None needed. | TP, FD "Order of the work" |
| NFR8.2 | **Page interactions are tested as they are built**, with checks that run in Chrome: the existing script `measure/browser-checks.mjs`, extended for drag and wheel anchoring, click versus drag, the density, unavailable, waiting and over-budget states (including the exact 225-frame view of AC7.2.3, set through the measurement build's `setView` hook (`__ttMeasure`, performance NFR4.4); without the hook the manual walkthrough uses the reachable zoom of about 164 frames), focus order and the scriptable accessibility checks (NFR6.1 to NFR6.4). They run **on request and at the checkpoint, not in `check.sh`**, so the pre-merge command needs no browser. The manual checklist is kept for what scripting cannot do. | The owner's answer to Q3; Chrome is a compatibility target and not part of the required toolchain. | Chrome version recorded with each run. | NQ Q3, TP |
| NFR8.3 | The 80% line-coverage floor applies to the engine scope only, as affirmed. The coverage of `timetravel-viewer-core` is **reported** at the checkpoint and is not a gate. | The team's posture scopes the floor to the engine. | `cargo-llvm-cov` 0.9.2. | TP |
| NFR8.4 | `bash scripts/check.sh` stays the registered local verification command. U5 adds its new native tests to the existing steps and adds no step; the one change to the script is that **step 3's shipped-build marker check is extended to the new measurement-only names** (performance NFR4.4), made when the marks and the hook are added in Code Generation; the time of each step and of the whole command is measured on the first full run and reported (the aim stays about five minutes; the cold rebuild on `main` was 6 m 21 s, the warm run 4 m 50 s at B4). | The U4 decision; a slow step is reported with a proposed change. | Not applicable. | REQ NFR8, B4 decision |
| NFR9.1 | **No new dependency.** U5 adds no crate, no npm package and no external service; the measurement and browser scripts reuse `measure/cdp.mjs` and Node. If Code Generation finds a crate is needed, it is open source, listed in the lock file at the checkpoint and approved with the plan. | The open-source, no-paid-service rule and the local-only delivery. | Not applicable. | REQ NFR9 |
| NFR9.2 | The required build and verification toolchain stays open source. Chrome and Safari are compatibility test targets only. | The project's rule against paid or closed-source tools. | Not applicable. | REQ NFR9, TP |

## Not chosen

- A browser-automation framework in the pre-merge command (Playwright, Selenium or similar): rejected in Q3; the scripted checks stay a separate, on-request tool over the DevTools protocol. [NQ Q3]
- A numeric or big-number library for the viewport: not needed; the existing exact `Ratio` is enough. [NFR1.1]
- A virtual list or hidden DOM mirror of the ticks for screen readers: rejected at Functional Design (Q6); the canvas keeps one Tab stop. [FD]

## Assumptions & Open Questions

- The extension of `measure/` (the window-latency script and the extra frame-rate workloads) is written in Code Generation; it adds no package. [NFR9.1]
- The 80% engine floor is unaffected by U5, since U5 changes no engine code. [assumption]
