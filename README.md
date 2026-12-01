# TimeTravel

TimeTravel is an exact musical time-grid engine written in Rust. Given a tempo, a meter, a sample rate and a range of bars, it answers which sample frames the bars, beats and subdivision ticks fall on, keeping every position as an exact fraction. The same engine is reached three ways: as a Rust library, as the `timetravel` command line tool, and through a WebAssembly bridge that a small browser viewer uses to draw and inspect the grid.

This is the walking skeleton (Bolt 1, unit U1). It supports one timeline: 120 quarter-note BPM, 4/4 grouped 1+1+1+1 at 48 kHz, from bar 1, with divisions 2 to 6. Everything else answers `not-yet-supported`. The later units widen it, and U8 completes this documentation.

## Prerequisites

- macOS on Apple silicon (the platform B1 was built and checked on)
- [rustup](https://rustup.rs) (the pinned Rust toolchain, its components and the WebAssembly target are installed by the setup command)
- Node 20 or later (a local test runner for the WebAssembly check; 22 or later for the `measure/` tools)
- Network access for the one-time setup

All tools are open source. The pinned versions live in `scripts/tool-versions.env`.

## Set up (once per machine)

```bash
scripts/setup-tools.sh
```

Installs the pinned Rust toolchain (1.93.1, with `rustfmt`, `clippy`, `llvm-tools-preview` and the `wasm32-unknown-unknown` target) and the Cargo tools `cargo-llvm-cov`, `wasm-bindgen-cli` and `trunk` at the versions in `scripts/tool-versions.env`.

## Run the checks

```bash
scripts/check.sh
```

Runs, in order, and stops at the first failure naming the step: 0 environment, 1 format, 2 lint (clippy warnings are errors), 3 build (including the viewer; it also checks that the shipped viewer has no draw-count attribute and no test-only module, and that the shipped command line build holds only the `timetravel` program), 4 tests (including the library, command line and WebAssembly agreement check, and `scripts/wasm-guard-check.sh`, which runs the viewer's bridge guard in Node against a real WebAssembly trap and real failed starts) and 5 line coverage (at least 80% on the engine, `EngineApi`, the shared contract and the decoder). It needs no network once the tools and crates are installed.

> `scripts/check.sh` is not yet the registered verification command: that happens only when the project owner approves it at the end of Bolt 1.

## Run the command line tool

The tool reads one request from standard input and writes one result line to standard output (exit 0), or one error line to standard error (exit 2 for a refused request, 1 for an internal failure).

```bash
printf '%s' '{"version":"0.1","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":1,"divisions":[5,6]}' | cargo run -q -p timetravel-cli --bin timetravel
```

With a request in a file, that is `timetravel < request.json` once the binary is built (`cargo build --release -p timetravel-cli` puts it at `target/release/timetravel`). The example is the one-bar request: the result's range is frames 0 to 96,000 and its first nonzero ticks are at frame 4,800 (1/5 beat) and frame 4,000 (1/6 beat). The request and result formats are in `fixtures/grid/` (one request and its expected result per file).

A request may be at most 1,048,576 bytes and may nest JSON objects and arrays at most 64 levels deep. Nesting depth counts the objects and arrays open at the same time: the request's own top-level object is level 1, each object or array inside another adds 1, and strings, numbers, `true`, `false` and `null` add none. A request nested deeper is refused as `limit-exceeded` with the limit name `json-nesting-depth`; text that is not valid JSON is `not-json` however deep it is.

## Serve the viewer

```bash
trunk serve --offline
```

Then open <http://127.0.0.1:8080/>. The server listens on 127.0.0.1 only (set in `Trunk.toml`). Press **Update grid**, then **Zoom in** three times to reach the first beat, and select the 1/6 tick (frame 4,000) and the 1/5 tick (frame 4,800) by click, or with Tab, the arrow keys and Enter. If the engine module cannot start, or a call into it traps, the page shows one `internal-failure` line ("The engine could not start in the browser. Reload the page to try again." or "The engine failed. Reload the page to try again."), keeps the grid and selection already shown, and stays in that state until the page is reloaded.

## Measurements and browser checks

`measure/README.md` gives the commands for the timing programs (native, in a browser, and the zoom frame rate) and for the browser checks. They are not part of `scripts/check.sh`.

## Layout

| Path | Holds |
|------|-------|
| `crates/timetravel-contract` | The shared contract (request, result, error), its limits and the one decoder |
| `crates/timetravel-engine` | Exact arithmetic, timeline, range resolver, grid generator and `EngineApi` |
| `crates/timetravel-cli` | The command line runner and the `timetravel` program |
| `crates/timetravel-bridge` | The WebAssembly text entry (its own module) |
| `crates/timetravel-viewer-core`, `crates/timetravel-viewer` | The viewer's logic (plain Rust, tested natively) and its Leptos interface on Canvas 2D; `bridge-loader.js` and `bridge-loader-core.js` load the bridge module; `src/guard_check.rs` is a test-only example target (never shipped) |
| `crates/timetravel-measure` | The native timing program |
| `fixtures/` | Grid fixtures and raw-input cases, shared by the tests |
| `scripts/` | `setup-tools.sh`, `check.sh`, `tool-versions.env` and the bridge build, agreement and real-trap check scripts |
| `measure/` | The browser measurement page, the frame-rate script and the browser checks |
| `docs/checkpoints/` | The short evidence summary of each Bolt |
