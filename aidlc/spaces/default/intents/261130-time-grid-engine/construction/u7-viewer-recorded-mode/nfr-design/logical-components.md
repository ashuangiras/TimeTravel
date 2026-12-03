# Logical Components — u7-viewer-recorded-mode

The component-level view of Bolt 8: which pieces exist, what each owns, where each runs, what can fail in each, and how far a failure reaches. It bridges the NFR design with Infrastructure Design (the build variants, the folders, the commands and the checks). U7 is local only: nothing is deployed, hosted or published.

## Sources

- **NFR design** `performance-design.md` (P1 to P5) and `security-design.md` (S1 to S10); **NFR requirements** `../nfr-requirements/` (NFR1.1 to NFR10.8).
- **FS** `../functional-design/functional-spec.md` (the modules table, rules M to P) and `frontend-components.md`; **RUL**: U7 is a `ui` unit, so Functional Design wrote no `rules.md`.
- **NQ** `nfr-design-questions.md` (Q1 A the fixture tool, Q2 A the README commands, the confirmation notes of 2026-12-03).

## Component inventory

| Component | What it owns | Where it runs | Behind the feature? |
|-----------|--------------|---------------|---------------------|
| **Core logic** (`timetravel-viewer-core`: `session.rs`, `tiles.rs`, `navigation.rs`, `message.rs`, `inspector.rs`, the read model) | The miss answer and its four handlers, `used`, the tile and selection sources, the text builders (banner, source line, messages), the name rule's use in tests | Native tests and the viewer's WebAssembly | Wording, `used`, the miss answer and the builders: yes. The optional `source` on a tile and the selection's copy: no (plain data, always `None` in the shipped viewer) |
| **Name rule** (`crates/timetravel-viewer/src/name_rule.rs`) | `check_name` only; standard library only | `build.rs` and the tests | Included by `build.rs` only when the feature is on |
| **Page side** (`crates/timetravel-viewer`: `recorded.rs`, `scheduler.rs`, `app.rs`) | The reading of the flag, the embedded fixtures and the `RecordedSet`, `call_recorded`, the banner element, the console lines | The browser | Yes, except the one-line choice in `scheduler.rs` |
| **Build script** (`crates/timetravel-viewer/build.rs`) | The embedding of `fixtures/grid/`, `fixtures/viewer/` and the optional extra directory; the name check by stem; the rerun declarations | The build | Always runs; does nothing unless the feature is on |
| **Recorded page** (`index-recorded.html`) | The inline start-up script (reads `?recorded`, loads the live loader only in live mode); copies the live loader and the engine module files so the plain address is live | The browser | Used only by the recorded builds |
| **Fixtures** (`fixtures/grid/`: 16, U4's; `fixtures/viewer/`: the two pin fixtures, U7's) | The recorded requests and their outcomes | Embedded at build time | Embedded only in the recorded builds |
| **Fixture tool** (`measure/make-fixture.mjs`) | Making a fixture file from a request through the built command line tool (S10) | The developer's machine, `check-recorded.sh` | Not shipped |
| **Marker check** (`scripts/check-shipped-markers.sh`) | The shipped-viewer proof (S4) | `check.sh` step 3, `check-recorded.sh` | Not shipped |
| **Chrome checks** (`measure/recorded-checks.mjs`) | The recorded behaviour checks (FS V1, V2, V4), the banner and accessibility checks, the request and storage observation (P4, S7) | Headless Chrome through `measure/cdp.mjs` | Not shipped |
| **Check command** (`scripts/check-recorded.sh`) | The ordered steps, their times, the hang guards, the servers, the exit status (P3, S9) | The developer's machine | Not shipped |
| **README and browser record** | The recorded-variant section (build, serve at 8081, both URLs, prerequisites) and the browser-support row | Documents | Not shipped |

## Variants and folders

| Variant | Built by | Folder | Fixtures | Opens in |
|---------|----------|--------|----------|----------|
| Shipped viewer | `check.sh` (as today) | `dist/viewer` | none | live only |
| Measurement build | `check.sh` (as today) | `dist/viewer-measure` | none | live only |
| Plain recorded | `check-recorded.sh` or the README command | `dist/viewer-recorded` | the 18 committed (`env -u TT_RECORDED_EXTRA_DIR`) | live at `/`, recorded at `/?recorded` |
| Test recorded | `check-recorded.sh` only | `dist/viewer-recorded-test` | the 18 committed and the generated ones from `target/recorded-test/` | the same |

Build command of the recorded variants (offline and locked, as the measurement build): `trunk build --release --offline --locked --features recorded --dist <folder> --html-output index.html crates/timetravel-viewer/index-recorded.html`. Served by `node measure/serve.mjs --root <folder> --port <free port>` (8081 in the README).

## Failure domains and blast radius

| Failure | Where it stops | Reaches |
|---------|----------------|---------|
| A fixture name outside the rule | The recorded build | Nothing else: the build fails naming the file; shipped and measurement builds are unaffected |
| A set that cannot be built at start-up | The recorded page | The page shows the alert and B1; every Update misses; nothing is computed live |
| A request with no fixture (a miss) | The one request | That request's kind only (X1 to X4); other requests, tiles, the selection and evidence are untouched |
| A hit whose fixture is wrong | The recorded page | A developer, through the equality checks (the viewer fixtures are compared with the engine; the live-versus-recorded comparison) |
| A recorded marker in the shipped viewer | `check.sh` step 3 | The merge: `check.sh` fails naming the string and the file |
| Chrome missing | The browser steps of `check-recorded.sh` | They are recorded as not run (exit 3); the native steps still run |
| A hung browser step | The step | The step fails at its guard naming it; the script stops, and only the process group it started |
| `dist/viewer` missing | The first step of `check-recorded.sh` | The script stops and names `bash scripts/check.sh` |
| The fixture tool gets an error result or any output but one success line | `make-fixture.mjs` | No file is written |
| `TT_RECORDED_EXTRA_DIR` set in the developer's shell | Nothing: the plain build runs under `env -u` | No build other than the test variant reads it |

## Shared resources

- **The command line tool** (`target/debug/timetravel`): used by `make-fixture.mjs` for every fixture it makes; built by the existing steps.
- **`dist/viewer` and `dist/viewer-measure`:** left by `check.sh`; read by `check-recorded.sh` (comparison, marker proof) and by the evidence of P1.
- **Ports:** 8080 stays the delivery check's and the README delivery path's; 8081 is the README's recorded variant; `check-recorded.sh` takes free ports.
- **`measure/cdp.mjs`, `measure/delivery-smoke.mjs`, `measure/serve.mjs`, `scripts/tool-versions.env`:** reused unchanged.
- **Unchanged:** the engine, the bridge, the worker, the contract crate's lookup, `scripts/setup-tools.sh`, `Trunk.toml`, `scripts/verify-clean-checkout.sh` and the delivery path's five marked README commands.
