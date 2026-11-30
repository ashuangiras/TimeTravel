# Performance Design — u1-walking-skeleton

How U1 keeps the typical request fast and how the baseline measurements are taken. U1 answers two small, fixed requests, so the design is deliberately plain: compute once, in memory, from nothing, and measure. Design IDs reuse the requirement IDs they satisfy.

## Sources

- **NR** the U1 NFR requirements in `../nfr-requirements/`: `performance-requirements.md`, `scalability-requirements.md`, `observability-requirements.md`, `tech-stack-decisions.md`.
- **NDQ** `nfr-design-questions.md`: Q3 (measurements, answered A) and the confirmation notes.
- **FD** `../functional-design/functional-spec.md`: the two-bar request, the zoom path and the redraw rules.
- **CS** `../../../inception/contract-design/contract-summary.md`: the result shape and the 2^127 − 1 exact bound.
- **ADR** `../../../inception/domain-design/decisions.md`: ADR-001 (one engine, one entry point), ADR-003 (thin adapters), ADR-006 (the viewer does no musical arithmetic).

## Performance patterns

| Pattern | Decision | Why |
|---------|----------|-----|
| Caching | None. Every request is computed from nothing. | The typical result is a few hundred positions; a cache would add state and a way to be wrong for no measurable gain. Identical requests must give identical results (NFR10.1). |
| Pooling, queues, background work | None. One call computes and returns. | There is no I/O inside the engine and no waiting to hide. |
| Allocation | The engine builds each result once, with the position list sized from the count it already knows. No copying of the result between engine and surface beyond the one conversion each surface needs. | Keeps the 50 ms budget dominated by the arithmetic, which is small. |
| Arithmetic | Exact integer fractions kept in lowest terms; each result is reduced once. | Exactness is a requirement; small reduced values keep the cost low. |
| Viewer redraw | The viewer redraws the canvas only when the displayed grid, the viewport, the selection or the focus changes; it does no musical arithmetic and works in viewport-relative coordinates. | Zoom and selection stay cheap and the engine is not called again for zoom (ADR-006, FD). |
| WebAssembly boundary | One call per submitted request, passing the request text in and the result text out; the viewer parses the result once. | The measured time includes this conversion (NFR3.3), so it is kept to one pass each way. |

## Budget

| ID | Design | Source |
|----|--------|--------|
| NFR3.1 | The typical request is the fixed two-bar fixture (the same recorded request used by the cross-surface check), so every measurement uses one identical input. | NR NFR3.1 |
| NFR3.2 | A small native timing program in the repository (no extra library) times the whole text-in, text-out path of the public engine entry point for that request: decode the request text, run `EngineApi`, and serialize the result text. It runs a fixed number of warm-up calls that are discarded, then a fixed number of measured calls, each timed with the standard library's monotonic clock, and prints the run counts, p50 and p95 (nearest-rank on the sorted samples). | NDQ Q3, NR NFR3.2 |
| NFR3.3 | A separate browser measurement page, opened from its own address and not part of the viewer's screen, loads the bridge's WebAssembly module (a separate module from the viewer, see `reliability-design.md`), initializes it once, and runs the same warm-up and measured loop around the bridge call. It times the same path as the native program plus what only the browser adds: copying the text across the boundary and converting the returned text into the viewer's result form. It uses the browser's high-resolution clock and prints the same figures with the browser name and version. The two figures therefore differ by design: the native one has no boundary or conversion, the browser one has both, and the report says so. | NDQ Q3, NR NFR3.3 |
| NFR3.4 | The page records module download and initialization time once, as its own number, before the loop starts. | NR NFR3.4 |
| NFR3.5 | The harness prints the numbers and a met or missed note against 50 ms; it never returns a failure code and is not part of the pre-merge command. | NR NFR3.5, DP |
| NFR3.6 | The support check in `EngineApi` runs before any timeline arithmetic, so only the two supported cases do any work; every other request returns `not-yet-supported` at once. | NR NFR3.6, FD |
| NFR3.7 | The tempo digit limit is checked first and the 64-entry divisions limit second (the contract's step 5b order), both on the supplied text and list before any normalizing. The work is linear in the size-capped input and trivial at U1's sizes. | NR NFR3.7, CS |
| NFR3.8 | Each measurement is written to the checkpoint report with the fields the requirement lists; the harness and the page print them in one fixed layout so they can be pasted unchanged. | NR NFR3.8 |

## Frame-rate measurement

| ID | Design | Source |
|----|--------|--------|
| NFR4.1 | A script run in the browser by the developer agent applies the three Zoom in presses one at a time. The timeline element exposes a read-only count of completed grid draws (a plain attribute present only in the test and measurement build, which the viewer tests also use). For each press the script notes the time of the press, waits until the draw count increases, and counts the animation frames from the press to the first frame after that increase. It takes the elapsed time over those frames only; idle time between presses is excluded. Because a single press yields only a frame or two, the report gives, per press, the frames and the milliseconds from press to redraw, and the frame rate computed from them, rather than the frame rate alone, with the browser version. | NDQ Q3, NR NFR4.1 |
| NFR4.2 | The frame-rate figure and the engine p95 are separate rows in the report and are not derived from each other. | NR NFR4.2 |
| NFR4.3 | Because each of the three redraws is a single discrete step, the figure is only an early baseline; continuous pan and zoom is measured when it exists (U5, U6). | NDQ Q3, NR NFR4.3 |

## Browser support and accessibility of the viewer

| ID | Design | Source |
|----|--------|--------|
| NFR5.1 | The manual checklist is a short list in the checkpoint report, run in each reachable browser (Chrome, Firefox and Safari are installed), with each browser's version recorded as seen. | NR NFR5.1 |
| NFR5.2 | A browser that is not reached is written as **unverified** in the same list. | NR NFR5.2 |
| NFR5.4 | Handed to U5, U6 and U8; U1's checklist format is reused. | NR NFR5.4 |
| NFR6.1 | The timeline is one Tab stop; keyboard selection, visible focus, the text readout and non-colour status are implemented as designed in the functional design and checked by viewer tests and the checklist. The canvas is not the only carrier of information: the inspector and status line are real text. | NR NFR6.1, FD |
| NFR6.2 | Contrast is an aim in the style choices and is noted in the checklist; nothing gates on it. | NR NFR6.2 |
| NFR6.3 | Handed to U5 and U6. | NR NFR6.3 |

## Not designed (with the reason)

- Caching, pooling, queues, background workers, lazy loading, pagination and content delivery networks: no load or waiting exists in a local, in-memory, single-call tool. [NDQ]

## Assumptions & Open Questions

- The number of warm-up and measured runs is chosen in Code Generation (a few hundred measured runs is the intent); the design fixes only that warm-up runs are discarded and the counts are printed. [NR] [assumption]
- The draw-count instrumentation lets the frame-rate script and the viewer tests tell when a redraw has finished. It lives in the test and measurement build only, as the owner decided at Infrastructure Design, so the shipped viewer carries no measurement code (consistent with NFR Design Q3). [NDQ Q3] [IDQ]
- Whether the WebAssembly build meets 50 ms is unknown until measured; a miss is recorded with a proposed fix. [NR NFR3.5]
