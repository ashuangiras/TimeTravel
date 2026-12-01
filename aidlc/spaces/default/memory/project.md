# Project-Level Rules

> Project-specific specialisation and corrections. Loaded after `org.md` and
> `team.md` as strict-additive guidance.
> Populated by practices-discovery and the self-learning loop.
>
> Use sparingly: most teams don't need a project layer. Reach for it
> only when this specific project needs stable, durable guidance beyond the
> team practice (for example, package-specific release checks or an additional
> regression suite for a legacy component).

## Way of Working

<!-- Project-specific specialisation. Example: -->
<!-- This monorepo requires package-scoped branch names and a package owner -->
<!-- review in addition to the team's normal merge policy. -->
<!-- A project that merges into another branch than team.md names says so on its own line, read before team.md's: -->
<!-- - **Integration branch**: develop -->

## Walking Skeleton

<!-- Project-specific specialisation. Example: -->
<!-- The walking skeleton must exercise the legacy service adapter as well -->
<!-- as the new service boundary. -->

## Testing Posture

<!-- Project-specific specialisation. -->

## Guard Policy

<!-- Project-specific. Mode: strict, relaxed, or off. Strict here holds for every intent, whatever one person asks in chat; relaxed or off here applies to every intent whose policy came from its scope, unless the person sets another; changing this line changes it. A section under the retired Change Control heading, written by an earlier release, is still read. -->

## Deployment

<!-- Project-specific specialisation. -->

## Code Style

<!-- Project-specific specialisation. -->

## Tech Stack

<!-- Technology choices locked for this project. -->

## Decided

<!-- Decisions made in earlier stages that should not be re-asked. -->
<!-- Format: DECIDED: [decision] (Stage [slug], [date]) -->

## Scope Overrides

<!-- Custom scope rules for this project. -->

## Forbidden

<!-- Populated by practices-discovery affirmation gate. -->
<!-- Format: - NEVER [behavior] (affirmed [date]) -->
<!-- Example: - NEVER throw exceptions across service layer boundaries (affirmed 2026-05-17) -->

- NEVER depend on paid services or closed-source tools for the required build and verification toolchain; Chrome and Safari are compatibility test targets. (affirmed 2026-11-30)

## Mandated

<!-- Populated by practices-discovery affirmation gate. -->
<!-- Format: - ALWAYS [behavior] (affirmed [date]) -->
<!-- Example: - ALWAYS use Result<T,E> for fallible operations in service layer (affirmed 2026-05-17) -->

- ALWAYS preserve exact musical positions and elapsed times in the engine and across its public interfaces; the viewer may approximate pixel positions and display decimals, and integer-frame conversion follows the explicit contract rule once decided. (affirmed 2026-11-30)

## Corrections

<!-- Project-specific corrections from human feedback. -->
<!-- Format: NEVER/ALWAYS [behavior] (learned [date]) -->
- Q9 acceptance case for TimeTravel must be observable by QA: at 120 quarter-note BPM and 48 kHz, zoom until the first nonzero 1/5-beat and 1/6-beat ticks of the first beat are both visible, select each separately, and verify the inspector reports frame 4,800 for the 1/5-beat tick and frame 4,000 for the 1/6-beat tick; any zoom level that makes both selectable is acceptable. (learned 2026-11-30) <!-- cid:261130-time-grid-engine:intent-capture:7e2941ca8109643e29a2e04f7668b1ed73b8d2f48027c162ecac3b3e1df1f241 -->
- Carry forward as refinements in later stages: define tick, subdivision, origin and wire representation in plain language for non-technical readers; the project owner decides the bar-count limit N (browser design), integer-frame rounding and wire format (contract design), all still open. (learned 2026-11-30) <!-- cid:261130-time-grid-engine:intent-capture:64e6516fa589267d837f2d5406fc7afde3a3b9c35df3ce5ed78b7834817023fa -->
- Carry into the refined mockups: when the frame 4,000 tick is both focused and selected, draw it as [X]; the skip link is the first stop when the user presses Tab; document how keyboard panning works; pointer zoom anchors on the pointer while keyboard zoom keeps the focused tick in view; also settle the remaining minor review notes (focus behaviours in the accessibility notes, the Screen 4 row label and group 3 midpoint, and undefined jargon such as landmark, heading level, WCAG AA and BPM). (learned 2026-11-30) <!-- cid:261130-time-grid-engine:rough-mockups:a1ff9c1b901aaa170491bc1547cec947192392cc04e19f3a3ae8a9a32b234646 -->
- Carry into User Stories and QA: add observable keyboard-only checks for changing the bar range and for panning, and keep the half-open range example (128 quarter-note BPM, 4/4, 44.1 kHz: bar 1 is frames 0-82,687, bar 2 is frames 82,688-165,374) as a pass/fail check for adjacent queries. (learned 2026-11-30) <!-- cid:261130-time-grid-engine:requirements-analysis:9c562bfdd8980efa658940d3b88a0ebec2bbdef5e4f77455833e7e82ff9ee869 -->
- Carry into contract design: define how tempo input handles whitespace and leading zeros, document the limits for division, start bar and bar count, and settle whether successful CLI calls may emit diagnostics on standard error; keep exact decimal tempo semantics independent of the wire encoding. (learned 2026-11-30) <!-- cid:261130-time-grid-engine:requirements-analysis:00c5cce56a2213d3116c1fce2a1a68ece65a0ea17f12bab8294b499228e8c1ac -->
- Carry into browser design and verification: define when density bands appear and specify the performance measurement setup; keep under 50 ms at the 95th percentile for the typical grid request and 60 FPS for pan and zoom as separate targets. (learned 2026-11-30) <!-- cid:261130-time-grid-engine:requirements-analysis:161efa20493ac3952c880355ee5359dfa3700cee0fb5b53fb8a834fb1b72e564 -->
- Keyboard-panning check wording for QA and browser design: start zoomed into the first beat with a tick selected, pan toward later time so the ruler visibly moves, then approach each range edge and verify further panning stops at the boundary, with the inspector keeping the selected tick throughout; keep the density-band acceptance criterion only in AC7.3.6 and have AC7.5.8 refer to it. (learned 2026-11-30) <!-- cid:261130-time-grid-engine:user-stories:98121942727dce62222b20945a53fc41f57b92b93cf3a1ca2bd9133d561a99bf -->
- Carry into Functional Design (viewer): keep Update grid enabled and focused while a request is pending and let only the latest submission update the result or status; process one row change at a time and pause row changes while a grid update is pending; in recorded mode a row change needs a matching recorded response, and if none matches keep the current grid and report the mismatch; clarify FR7.9 and AC7.2.2 together so that removing a row clears the selection only if no remaining row reaches the selected position. (learned 2026-11-30) <!-- cid:261130-time-grid-engine:refined-mockups:8a3c202d883eb3ca9d278c2e48a8cc298e3e6027d711576380db13739932609d -->
- Carry into the next mockup pass: make the scrollbar drawing consistent between the Markdown sketches and the HTML (including the close-up sketches), make the HTML dense-view pixel gaps match its own ruler spacing, state how focus moves from the overview to the close-up's opening focus on frame 4,000, and settle the small wording gaps (a design-token glossary entry, 1/30,000 versus 1/30,000 beat, and one wording of the unavailable-span message). (learned 2026-11-30) <!-- cid:261130-time-grid-engine:refined-mockups:bf2dcf7dfcd041c38402f18036b0b84d92a2a13e0650de9df944ac916be2455b -->
- Carry into Functional Design and contract design (domain boundaries): GridContract defines the public limit fields and EngineApi maps them to the checks owned by TimelineDefinition, ExactArithmetic and GridGenerator, with the result-size guard owned by GridGenerator; TimelineView reports a tick, unavailable span, row label or no hit, and the viewer's setup connects those events to Navigation; SettingsForm checks that Start bar is a positive whole number, GridSession parses and validates Add row input, and GridGenerator alone deduplicates divisions in an engine request; keep the deferred browser design (N) and contract design (integer-frame rounding, wire format, numeric limits, numeric CLI exit codes) decisions open. (learned 2026-11-30) <!-- cid:261130-time-grid-engine:domain-design:ee3e765aed38bf3274f8a3f356423cc8a0bc116d0d0917b12067dce7d6ea6eac -->
- Carry into Contract Design and Functional Design (units): U6's Navigation supplies a selection-cleared notice through an input that U5's Messages owns, and Messages reads that input and does not depend on Navigation (components.md updated), so U5 builds and tests without U6; U1 returns shared membership for the first half-beat at frame 12,000, reached by divisions 2, 4 and 6, Contract Design defines how that membership is encoded, and U2 extends the same result model under the contract's versioning rules; Contract Design defines the first-slice encoding as the initial subset of the shared wire contract; keep N, integer-frame rounding, wire format, numeric limits and numeric CLI exit codes open for their stages. (learned 2026-11-30) <!-- cid:261130-time-grid-engine:units-generation:9f257118934e3d4fd516e27065eec2546b33d2ff29cb333cdedb8eb970af9840 -->
- Carry into Delivery Planning, Functional Design and Code Generation (contract): keep the U1-to-U2 compatibility check for the implementation (every request U1 accepts, U2 accepts with the same result; the reference model over 21,475 generated U1-accepted requests found no U2 rejection); keep the two U1 limit regressions (tempo 0000000120 and 65 division entries reducing to {5, 6}, both limit-exceeded) as raw-input fixtures outside the viewer's recorded-response lookup, so the 65-entry request never matches the {5, 6} success fixture after deduplication; EngineApi owns the U1 narrow limit checks (step 5b) on both the decoded and the typed call paths, the decoder preserves the original tempo text, the supplied division count and large integer values until those checks run, and the typed Rust API may use bounded types; U1's success fixtures and both limit regressions are explicit U2 test dependencies, and U2 must return the same results for the success fixtures and the same limit-exceeded errors for both regressions; keep N open for browser design within Functional Design. (learned 2026-11-30) <!-- cid:261130-time-grid-engine:contract-design:73a9cb2d956a303354e384739788eeca3d21128a6d80d272c0e52b1a79edf447 -->
- Carry into Construction (Bolt plan): the Bolt order is B1 U1, B2 U2, B3 U3, B4 U4, B5 U5, B6 U6, B7 U8, B8 U7 (optional, Should have), with B1 finishing alone as the end-to-end checkpoint and required local delivery (U8) before optional recorded mode (U7); for browser checks the developer agent runs and records what it can, the project owner covers checks that need their MacBook when the agent cannot access it, the browser versions actually tested are recorded and the rest are marked unverified; keep under 50 ms p95 (engine) and 60 FPS (pan and zoom) as separate measured targets and not merge gates, and if either is missed record the measurement and propose a fix; leave the verification command unset until B1 demonstrates the real local command and propose it at B1's checkpoint; settle the bar-count limit N in browser design (Functional Design) before B5 needs it. (learned 2026-11-30) <!-- cid:261130-time-grid-engine:delivery-planning:f0194f0dc479c283aa1d203d8b84e1288f452ffa9a5f5879264c48327a15bdb6 -->
- Carry into U2 and later Construction (U1 NFR Requirements): before U2 expands the supported range, a test at the exact-value layer must show that intermediate calculations keep every exact result whose normalized components fit 2^127 - 1 (U1 does not test this); keep 80% engine line coverage as a pre-merge requirement and 50 ms p95 and 60 FPS as separate performance targets, not merge gates; U1 uses serde and serde_json behind one shared decoding path, cargo-llvm-cov with llvm-tools-preview for coverage (the owner's Q2 answer is the basis for installing them), forbids unsafe Rust in the engine and contract crates, shows engine text as plain text and binds the local viewer server to 127.0.0.1; U1 handoffs are recorded in nfr-requirements/traceability.json. (learned 2026-11-30) <!-- cid:261130-time-grid-engine:functional-design:b2113e505efb297cf9185adc1df30c53082b04d16dc7cb08205576447cb27990 -->
- Carry into Code Generation and U3 (U1 NFR Design): the partial-stdout write failure stays an explicit I/O exception (the tool exits 1 and reports one internal-failure on stderr if still writable; U3 tests it); test CLI failure paths through the CLI runner with injected readers, writers and engine call, with no test switch in the shipped CLI (the runner owns the panic catch and the silent hook; a test-only helper program checks the real stderr); apply the 80% line-coverage floor only to the engine, EngineApi, the shared contract and the decoder, verifying the CLI runner, bridge and viewer through their required tests; keep the speed and frame-rate measurements as baselines for later work; the bridge is built as its own WebAssembly module so a trap is catchable (first tried at B1 checkpoint 3, confirmed at checkpoint 4); confirm with the owner at the U1 checkpoint the latched-failure wording, the draw-count attribute and the NFR Design additions to the contract (C2 failure row), BR5.2 and GridSession. (learned 2026-11-30) <!-- cid:261130-time-grid-engine:functional-design:3537247a10e0530112fa78914bba586acc6e31d95ff8022fe3002f7fe7ec6668 -->
- Carry into Code Generation and B1 (U1 Infrastructure Design): scripts/check.sh (format, lint, build, tests, engine coverage; stops at the first failure and names the failed step) stays local and is registered as the verification command only after B1 demonstrates it and the owner approves it at the checkpoint; if the later CI Pipeline stage runs it documents the local check and hosted CI stays optional; rust-toolchain.toml pins Rust, components and the wasm32-unknown-unknown target, and one setup command installs the pinned toolchain explicitly (current rustup does not install it on first use) and the Cargo tools (cargo-llvm-cov, Trunk, wasm-bindgen) at verified compatible versions, with the check script reporting missing tools or mismatches per B1 checkpoint; commit Cargo.lock once the workspace exists; establish main before any product code with the framework files, the records of completed stages and .gitignore entries for target/ and dist/ outside the AI-DLC managed block, after reviewing the staged files for local or machine-specific state; full checkpoint evidence stays in the AI-DLC unit record with a short summary in docs/checkpoints/ in each Bolt's squash commit; the four NFR Design implementation proposals (bridge as its own WebAssembly module, latched-failure wording, draw-count attribute, test-only stderr helper program) stay pending until the B1 checkpoint and draw-count instrumentation stays confined to test or measurement builds; the viewer DOM-level test runner is chosen in Code Generation (browser automation was deferred by the owner). (learned 2026-11-30) <!-- cid:261130-time-grid-engine:functional-design:9bb2cc1080bdbf80f3ae262a9a86e6e0f0faa4130b1522d09ba2b9dd81e3132d -->
- Carry into later Bolts (U1 Code Generation approval): Node is a local test runner (dependency map E10) for automated WebAssembly parity, and scripts/check.sh runs the library, CLI and compiled WebAssembly agreement check; the manual browser walkthrough separately verifies zoom and selection; an estimated test count is a planning figure, the acceptance criteria and the 80% engine line-coverage floor are the gates; stop at each Bolt checkpoint and do not merge or start the next Unit before the owner approves; found in U1 review: valid JSON nested deeper than 64 levels is reported as not-json although the contract names no depth cap (decide in U2: name the limit and its error or reword the message). (learned 2026-12-01) <!-- cid:261130-time-grid-engine:code-generation:cd7a4aa33511f7c01fb1ec7185a4c1bf618bd09ea07768afba07295e77a537b3 -->
