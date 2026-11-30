# Logical Components — u1-walking-skeleton

A component-level view of where the NFR patterns apply: the pieces U1 builds, the boundary between them, what can fail in each and how far a failure reaches. These are logical components, not a fixed crate layout; how they are packaged is decided in Code Generation, within the rules below.

## Sources

- **NR** the U1 NFR requirements in `../nfr-requirements/`.
- **ND** the other files in this folder: `performance-design.md`, `security-design.md`, `scalability-design.md`, `reliability-design.md`, `observability-design.md`.
- **NDQ** `nfr-design-questions.md`.
- **CMP** `../../../inception/domain-design/components.md`; **ADR** `../../../inception/domain-design/decisions.md` (ADR-001 to ADR-003, ADR-005, ADR-006).
- **FD** `../functional-design/frontend-components.md` and `functional-spec.md`.
- **EDM** `../../../inception/delivery-planning/external-dependency-map.md`.

## Component inventory

| # | Logical component | Contains | Kind | NFR patterns that apply |
|---|-------------------|----------|------|-------------------------|
| LC1 | Contract and decoder | `GridContract`: the request, result and error vocabulary, the version policy, the limits, and the shared decoder | Library, pure | `forbid(unsafe_code)`; errors as values; ordered checks; coverage counted (80% floor) |
| LC2 | Engine | `ExactArithmetic`, `TimelineDefinition`, `RangeResolver`, `GridGenerator`, `EngineApi` | Library, pure | `forbid(unsafe_code)`; checked arithmetic; stateless; deterministic order; coverage counted (80% floor) |
| LC3 | CLI runner | The command line behaviour as a library function over a reader, two writers and an engine call; it owns the panic catch (around decode and engine call) and the silent hook for the call | Library, I/O through parameters | Bounded read; build-then-write; failure mapping to exit 1; tested by injected failures; not in the engine percentage |
| LC4 | CLI program | The few-line `main`: real standard streams, a call to the runner, the exit code it returns | Process | No logging; no test switch; verified through the runner's tests, the test-only helper program and one real run |
| LC5 | Browser bridge | `BrowserBridge`: the WebAssembly text entry that measures the byte cap and calls the decoder and `EngineApi` | WebAssembly library, its own module separate from the viewer's | Byte cap at its boundary; text only in U1; no console output; a trap is catchable by the viewer because the module is separate; not in the engine percentage |
| LC6 | Viewer | `SettingsForm`, `GridSession` (with the bridge-call guard and the latched-failure state), `Messages`, `TimelineView`, `Navigation`, `Inspector` | Browser UI | Plain-text display; single-latest submission; guard for failed start or trap; previous grid kept; a read-only draw count on the timeline element in the test and measurement build only; verified by viewer tests and the checklist |
| LC7 | Measurement tools | The native timing program, the browser measurement page, the frame-rate script | Test tools, not shipped in the viewer | Baselines only; never a merge gate; open source |
| LC8 | Local pre-merge command | One command running format, lint, build, tests and coverage | Developer tool | Clippy warnings fail it; 80% floor on the scope above; prints the percentage; no network step |
| LC9 | Fixtures | Grid fixtures (request and result), raw-input cases, the two limit regressions | Shared test data | One source for the cross-surface check, the viewer's later recorded mode and U2's compatibility run |

## Dependencies between components

```mermaid
flowchart LR
  Viewer["LC6 Viewer"] --> Bridge["LC5 Browser bridge"]
  Viewer --> Contract
  CliMain["LC4 CLI program"] --> Runner["LC3 CLI runner"]
  Runner --> Engine["LC2 Engine"]
  Runner --> Contract["LC1 Contract and decoder"]
  Bridge --> Engine
  Bridge --> Contract
  Engine --> Contract
  Measure["LC7 Measurement tools"] --> Engine
  Measure --> Bridge
  Fixtures["LC9 Fixtures"] -.-> Runner
  Fixtures -.-> Bridge
  Fixtures -.-> Engine
```

`EngineApi` is the only place that knows both the contract's vocabulary and the engine's (ADR-002); the adapters hold no musical logic (ADR-003); the viewer does no musical arithmetic (ADR-006). The arrow from the engine to the contract is that single translation, not a dependency of the other engine parts.

## Failure domains and blast radius

| Component | What can go wrong | How far it reaches | Containment |
|-----------|-------------------|--------------------|-------------|
| LC1, LC2 | A defect in the decoder or arithmetic | Every surface gives the same wrong answer | Test-first; the cross-surface check; the 80% floor; panic-free by lint and tests |
| LC3, LC4 | A read, write or panic failure | One command line invocation | One `internal-failure` error and exit 1; the partial-stdout exception is explicit |
| LC5 | A trapped call or failed start | The browser page until reload | The guard in LC6 shows the shared error; the previous grid is kept |
| LC6 | A stale or failed request; a bad setting | The displayed status only | Numbered submissions; failed and stale answers change nothing |
| LC7 | A wrong measurement | The checkpoint report only | The method and counts are printed; baselines, not gates |
| LC8 | A tool missing or a threshold missed | A merge is blocked | The command names the failing step; versions are recorded |

Shared resources: none at run time. There is no database, cache, queue, network or file shared between components.

## Technology and quality-gate design

How the technology decisions in `../nfr-requirements/tech-stack-decisions.md` map onto the components, so each has a design home.

| ID | Design | Applies to |
|----|--------|------------|
| NFR7.1 | Rust and Cargo build LC1 to LC5 and LC7 to LC9 natively on Apple-silicon macOS; other systems are documented as unverified. | All |
| NFR7.3 | The bridge (LC5) is built for the WebAssembly target with `wasm-bindgen` as its own module; one documented command each builds the engine, runs the command line tool and serves the viewer (U8 completes the clean-checkout set). | LC4, LC5, LC6 |
| NFR7.4 | The viewer (LC6) is a Leptos application drawing on a Canvas 2D surface, built and served by Trunk on `127.0.0.1` (see `security-design.md`). The bridge is loaded through the loader glue the build tool generates. | LC6 |
| NFR10.16 | `serde` and `serde_json` live only in LC1's shared decoder and encoder. Repeated keys, integer token spelling and large-integer preservation are handled by small steps in that one path; no other component parses JSON. The engine parts (LC2) use no JSON library. | LC1 |
| NFR1.5 | Exact arithmetic is Rust's checked 128-bit integers and a small fraction type of our own, inside `ExactArithmetic` (LC2); no big-number library. | LC2 |
| NFR8.2 | `rustfmt` and `clippy` run over every crate in the pre-merge command, with clippy warnings failing it. | LC8 |
| NFR8.3 | The one documented pre-merge command is proposed at the U1 checkpoint and stays unset until then; it runs format, lint, build, tests and coverage, with the coverage scope set to LC1 and LC2 only (see `reliability-design.md`, NFR8.1). | LC8 |
| NFR9.1 | Every tool and library is open source; the resolved list is read at the checkpoint (see `security-design.md`, NFR9.4). | All |
| NFR9.2 | The first build may need the network once to fetch Rust libraries; nothing needs it at run time. | All |

## Where the NFR patterns are not applied

No component needs a cache, a pool, a queue, a retry policy, a circuit breaker, a load balancer, a tracing system or a dashboard. U1 is a local, in-memory, single-call tool. [NDQ]

## Assumptions & Open Questions

- The packaging of LC1 to LC8 into crates and programs is decided in Code Generation, provided that LC1 and LC2 stay distinct responsibilities with `EngineApi` as the only mapping point and that the coverage scope above can be selected exactly by the coverage tool. [ADR-001] [NDQ Q4]
- Whether LC3 lives in its own crate or with LC4 is a Code Generation detail; the runner must stay callable from tests with injected parameters. [NDQ Q2]
