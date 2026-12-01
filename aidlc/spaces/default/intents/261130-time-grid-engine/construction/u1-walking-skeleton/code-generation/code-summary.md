# Code Summary — u1-walking-skeleton (Bolt 1)

What Code Generation built for the walking skeleton, as of internal checkpoint 4 (plan Steps 1 to 21; Step 22, the owner's approval, is not done). The full evidence is in `checkpoint-evidence.md` in this folder.

## Files created or modified

Everything is under the repository root. Trailing `/` marks a whole tree.

| Path | What it is |
|------|-----------|
| `.gitignore` | Two entries, `target/` and `dist/`, added after the AI-DLC-managed block with a `# Build output` comment; the managed block is byte-identical to the framework template. Git holds no copy of the file from before the framework install, so what the file held before then cannot be shown; the earliest copy found (an agent-host snapshot taken after the install) is the managed block alone |
| `Cargo.toml`, `Cargo.lock` | The workspace (seven crates), workspace lints (clippy warnings denied; `unsafe_code` denied), the committed lock file |
| `rust-toolchain.toml` | Rust 1.93.1, `rustfmt`, `clippy`, `llvm-tools-preview`, the `wasm32-unknown-unknown` target |
| `Trunk.toml` | Trunk build and serve settings: serve address `127.0.0.1`, the pre-build hook that builds the bridge module, no integrity hashes and no live-reload script so the console holds only what the guard writes |
| `README.md` | Prerequisites and one command each to set up, check, run the tool and serve the viewer |
| `crates/timetravel-contract/` | `ContractVersion`, `GridRequest`, `GridResult`, `ContractError`, the limits, the error wording (BR6.1), the one shared decoder, encoders, and the fixture formats; the only crate with `serde` and `serde_json`; `#![forbid(unsafe_code)]` and denied `unwrap`, `expect`, `panic`, indexing and float arithmetic |
| `crates/timetravel-engine/` | `ExactFraction` and `FramePosition` (checked 128-bit arithmetic), `Timeline`, the range resolver, the grid generator, `EngineApi` (typed and decoded entries through one path); `#![forbid(unsafe_code)]` |
| `crates/timetravel-cli/` | The CLI runner (a library function with injected reader, writers and engine call; it owns the panic catch and the silent hook), the `timetravel` program, the cross-surface agreement test, and the test-only `panic_text` helper |
| `crates/timetravel-bridge/` | The WebAssembly text entry `handleRequest`, its own module |
| `crates/timetravel-viewer-core/` | The viewer's logic in plain Rust: settings, session and numbering, the displayed grid, viewport, navigation, layout, inspector readout, messages, the latched failure |
| `crates/timetravel-viewer/` | The Leptos interface on Canvas 2D, the bridge guard, `bridge-loader.js`, `index.html`, `style.css`, and the `measure` feature that adds `data-draw-count` |
| `crates/timetravel-measure/` | The native timing program (this stage), with three unit tests |
| `fixtures/` | `fixtures/grid/` (four request and result pairs) and `fixtures/raw/` (sixteen raw-input cases, including the two limit regressions) |
| `scripts/` | `setup-tools.sh`, `check.sh`, `tool-versions.env`, `build-bridge-module.sh`, `wasm-agreement.mjs` |
| `measure/` | The browser measurement page, the frame-rate script, the browser checks, the report layout and the Chrome and Firefox drivers (this stage) |
| `docs/checkpoints/` | `b1-u1-walking-skeleton.md`, the short evidence summary |

Not touched: `AGENTS.md` and `.vscode/settings.json` (the person's files). Written in the AI-DLC record only: the plan's checkboxes, this file, `checkpoint-evidence.md` and `source-manifest.json`.

## Key implementation decisions

- **One path, three surfaces.** The library, the command line tool and the bridge all call the one shared decoder and `EngineApi`; the agreement test compares their output text byte for byte and runs the compiled bridge in Node.
- **Errors are values.** The contract and engine crates never panic on input; the CLI runner catches a panic anyway, with a silent hook held under a lock, and reports one `internal-failure` line.
- **The bridge is its own WebAssembly module** (`wasm-bindgen --target web`, built by `scripts/build-bridge-module.sh` from a Trunk pre-build hook), loaded by a small hand-written loader. A trap or a failed start becomes a value in the viewer's guard, which keeps the grid and selection and latches until reload.
- **The viewer does no musical arithmetic.** It positions ticks from exact offsets from the viewport origin and converts to pixels once at the edge; its logic is plain Rust in `timetravel-viewer-core` and is tested natively, and the Leptos crate only forwards events and draws.
- **The draw count** (`data-draw-count`) exists only behind the `measure` feature; `scripts/check.sh` builds both variants and fails if the shipped output contains the name.
- **This stage's measurement tools** use only the standard library and the workspace's own crates (native program) or Node's standard library (everything in `measure/`). The three tools share one report layout (NFR3.8). The browser tools talk to Chrome over the DevTools Protocol and to Firefox over WebDriver BiDi with Node's built-in WebSocket; nothing was installed.
- **Frame rate as designed, plus context.** The per-press figure is frames divided by milliseconds from the press to the first animation frame after the draw count rises (NFR4.1). Because that is bounded by the display cadence, the report also gives the longest and median animation-frame gap around each press, and an end-to-end Update grid time.

## Test coverage summary

199 native tests at the first checkpoint presentation (contract 21, engine 52, CLI 22, bridge 8, viewer logic 93, measure 3); 212 after the rework, with the nesting-depth tests (`crates/timetravel-contract/tests/nesting.rs`, 11 tests) and the bridge depth test added. All run and pass in `scripts/check.sh`, together with the real-trap check. Line coverage on the engine, `EngineApi`, the shared contract and the decoder is 96.97 % against the 80 % floor. The browser checks (`measure/browser-checks.mjs`): Chrome 158.0.8127.89, 26 of 26 (re-run after the rework); Firefox 160.0, 23 of 26 with 3 not run (run before the rework, not re-run). Details by check are in `checkpoint-evidence.md`.

## Tests written but not executed in this stage

None of the native tests was skipped. The browser checks that were not run are: AX-15 (focus outline), AX-27/28 (contrast) and AX-29 (1024 px) in Firefox, because headless Firefox cannot observe `:focus-visible` consistently and has no colour-scheme or window-size emulation; and every check in Safari, which cannot be driven without an administrator's password (`safaridriver --enable`). The VoiceOver pass (AX-31) needs a person.

## Deviations from the plan

1. Node scripts that drive the browsers over their own protocols were added (`measure/browser-checks.mjs`, `cdp.mjs`, `bidi.mjs`, `browsers.mjs`), although plan decision 1 said no browser-automation tool is added. No package or tool was installed and none runs in `scripts/check.sh`.
2. `timetravel-measure` has three unit tests; the unit-test instructions said it has none.
3. The browser page converts the result with `JSON.parse` (the viewer's own conversion is inside its WebAssembly module); an end-to-end Update grid figure is reported beside it.
4. The measurement tools also run in Firefox (`--browser firefox`), which the plan did not require.
5. The other findings for the owner (the latched failed-start wording, `trunk serve` writing a debug build into `dist/viewer`, and the rest) are in section 7 of `checkpoint-evidence.md`.
6. **Test counts differ from the instructions.** `unit-test-instructions.md` planned about 125 tests as a planning figure and says the measurement program has no tests; the build has 212 after the rework (199 at the first checkpoint presentation; the planning figure was not a gate). The instructions file is the approved one and was not rewritten.
7. **Nesting depth cap (found in review, resolved after the checkpoint review).** The decoder first reported valid JSON nested more than 64 levels as `not-json`. The owner decided to keep the 64-level cap and resolve it in B1. Depth is the number of objects and arrays open at the same time: the root object is level 1, each object or array inside another adds one, scalars add none; 64 levels are accepted and level 65 is `limit-exceeded`, limit `json-nesting-depth` (64), "The request is nested more than 64 levels deep." Valid JSON is never `not-json` because of depth; invalid JSON stays `not-json` at any depth. A small iterative scanner (`crates/timetravel-contract/src/scan.rs`) validates and measures the whole document before the repeated-key and root checks, so 100,000 levels cannot overflow the stack. The contract summary and BR1.2 now name the limit. The change touched the contract's limits table, which the owner has now approved at the checkpoint review.
8. **The commits do not show the test-first order.** Each internal checkpoint is one commit that holds the tests and the behaviour together, so the git history cannot show Red before Green. The order is recorded in the next section from the developers' build reports.
9. **Rework after the first checkpoint review (owner's Request Changes).** (a) The depth cap above. (b) The failed-start message now ends "Reload the page to try again." (the trapped-call message already did); the CLI's "The engine failed. Try again." is unchanged. (c) A real WebAssembly trap and a real failed start are verified through the same loader code the viewer uses, with a hand-assembled test-only module (`scripts/wasm-guard-check.mjs`, `scripts/wasm-guard-check.sh`, the example target `crates/timetravel-viewer/src/guard_check.rs`), run by `scripts/check.sh` and not shipped. The loader logic moved to `crates/timetravel-viewer/bridge-loader-core.js`. (d) `scripts/check.sh` now also checks that the viewer crate has no default feature, that `dist/viewer` holds no test-only harness, and that `cargo build --release -p timetravel-cli` builds only the `timetravel` executable. (e) The test count is now 212, with engine-scope line coverage 96.97%.

## Test-first record (Red then Green)

Recorded from the build reports of each internal checkpoint. "Red" means the new tests were run and failed for the stated reason before the behaviour existed.

| Component | Red (before the behaviour) | Green |
|-----------|----------------------------|-------|
| Exact arithmetic | 9 tests failed with `not implemented` against a stub | 9 passed, including the `2^127 − 1` bound, 82,687.5 → 82,688, 24,000/7 → 3,429 and a lowest-terms property test |
| Timeline | 6 failed | 6 passed |
| Range resolver | 8 failed | 8 passed, including the 128 BPM, 44.1 kHz adjacent-range example |
| Grid generator | 11 failed | 11 passed, including shared membership and a brute-force property test |
| Contract and decoder | 15 decoder tests and 3 fixture-format tests failed against stubbed behaviour (three tests on the already-final types were never red) | 21 passed |
| `EngineApi` | 10 failed | 10 passed |
| Fixtures library test | Not red: the engine already satisfied the fixtures; as a check, one frame in a grid fixture was broken and 3 tests failed, then it was reverted | 8 passed |
| CLI runner | 14 failed against a stub returning -1 | 14 passed |
| Panic text | With the silent hook disabled the helper's real standard error showed the default panic text and the test failed | 2 passed |
| Bridge text entry | 8 failed against a stub returning an empty string | 8 passed |
| Agreement check | 6 failed (the Node script did not exist yet) | 6 passed |
| Viewer logic | Red was a compile failure for each module, except the session logic where 2 of 12 tests failed on a real assertion (a stale answer consumed the pending request) | 93 passed in total |

The tests that were never red are named above (the final-type tests and the fixtures library test); the rest were written first.
