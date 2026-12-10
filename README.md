# TimeTravel

TimeTravel is an exact musical time-grid engine written in Rust. Given a tempo, a meter, a sample rate and a range of bars, it answers which sample frames the bars, beats and subdivision ticks fall on, keeping every position as an exact fraction. The same engine is reached three ways: as a Rust library, as the `timetravel` command line tool, and through a WebAssembly bridge that a small browser viewer uses to draw and inspect the grid.

**Using TimeTravel from your own code:** start with the [integration guide](docs/api.md), which opens with a Rust quickstart, and see the [wire reference](docs/wire-reference.md) for the exact request, result and error of contract versions 0.1 to 0.8, shared by the command line tool and the WebAssembly bridge. Contract 0.2 adds two operations beside the grid: `resolve` (musical coordinates to exact times) and `reexpress` (the same instants at other sample rates). Contract 0.3 adds two more: `locate` (times to musical coordinates, with optional quantization to the nearest tick and its exact residual in frames) and `offset` (a coordinate moved by a signed duration in frames, seconds, whole notes, bars or beat spans). Contract 0.4 adds five: `window` (the grid's ticks inside a half-open range of whole frames, assigned by exact time or by nearest frame), `count` (how many ticks such a range holds, without building them, so it answers above the 200,000-position cap), `phase` (the cycle index and exact phase of an instant against a repeating cycle), `unphase` (its exact inverse) and `coincidence` (where cycles that start at one anchor meet, and their period). Contract 0.5 lets a tempo be an exact ratio such as `400/3`. **Contract 0.6 adds pre-roll: positions before the start of the music.** A *bar* is one measure, a *frame* is one sample of the audio (48,000 a second at 48 kHz) and a *tick* is a point inside a bar that a division names. Until 0.5 time began at bar 1, beat 1, which is frame 0, and nothing could come before it. From 0.6 bar 0 is the bar before bar 1, bar −1 the one before that, down to bar −999 (at most 1,000 bars of pre-roll), and frames and times may be negative: at 120 BPM in 4/4 and 48 kHz bar 0, beat 4 is frame −24,000, half a second before bar 1. Nothing at or after bar 1 changes, a request that names 0.1 to 0.5 behaves exactly as before, and the browser viewer is unchanged and still asks 0.1 questions. For Rust callers of the typed entries this is a source-breaking change (bars are `i64`, frames `i128`), with a migration note in the [integration guide](docs/api.md#contract-06-positions-before-bar-1); the rules, the 1,000-bar limit and the rounding of a half frame are in the [wire reference](docs/wire-reference.md#positions-before-bar-1-from-06). **Contract 0.7 adds tempo and meter maps:** every request may carry `changes`, a list of tempo, meter and beat-grouping definitions that each take effect at the start of a bar of 2 or more, so the tempo or the meter can change part-way through the music (140 BPM in 4/4 for two bars, then 90 BPM in 7/8, for example). Bar 1 is still frame 0, a join between two definitions is the exact start of a bar (it can fall between frames), and a duration in bars, whole notes or beat spans is measured through the map. A request without `changes` behaves exactly as before, a request that names 0.1 to 0.6 refuses `changes` as an unknown field, and the browser viewer is unchanged. For Rust callers every typed request gains a `changes` field (add `changes: Vec::new()`), with a migration note in the [integration guide](docs/api.md#contract-07-tempo-and-meter-maps); the rules are in the [wire reference](docs/wire-reference.md#tempo-and-meter-maps-from-07). **Contract 0.8 adds pulse trains:** `pulses` lists the instants of a regular train, one every cycle length (a number of frames, seconds, whole notes, bars or beat spans) counted forward and backward from an anchor, inside a half-open range of whole frames, each with its exact time, its musical coordinate and its cycle index (negative before the anchor), and `pulse-count` says how many there are without building them, so it answers above the 10,000-pulse limit of `pulses`. Pulses are assigned to a window by exact time or by nearest frame, adjacent windows tile, the train follows tempo and meter changes in the unit of its cycle length, and it exists only on the timeline (bar −999 to the end of bar 1,010,000). A request that names 0.1 to 0.7 behaves exactly as before (and refuses `pulses` as an unknown operation), a 0.8 request of any earlier operation is answered as at 0.7 with the version `"0.8"`, and the browser viewer is unchanged. For Rust callers `Operation`, `AnyRequest` and `Answer` gain variants (an exhaustive `match` needs two arms), with a migration note in the [integration guide](docs/api.md#contract-08-pulse-trains); the rules are in the [wire reference](docs/wire-reference.md#pulse-trains-from-08). The twelve operations are `grid`, `resolve`, `reexpress`, `locate`, `offset`, `window`, `count`, `phase`, `unphase`, `coincidence`, `pulses` and `pulse-count`; each exists from the version that adds it and is refused with the exact error of an earlier version below that.

The walking skeleton (Bolt 1, unit U1) answered one timeline only: 120 quarter-note BPM, 4/4 grouped 1+1+1+1 at 48 kHz, from bar 1, with divisions 2 to 6. Since Bolt 2 (unit U2) the engine and the contract answer every valid request within the contract's limits: any tempo, any counted note with one dot, meters 1/1 to 32/32, beat groupings, sample rates, start bars, bar counts and divisions, with exact positions and the shared-position and unavailable-span rules. A request outside the rules is refused with a structured error (for example `invalid-field` with the rule `tempo-text` for a tempo such as `abc`, or `limit-exceeded` naming the limit); every request U1 answered gets the same answer. The command line tool and the bridge forward whatever the engine accepts; the viewer is unchanged in U2 and the later units widen it. Since Bolt 5 (unit U5) the viewer is a real session and timeline (see "Serve the viewer" under Reference). Since Bolt 6 (unit U6) the whole timeline works from the keyboard, and the inspector says what is focused and what is selected (see "Keyboard on the timeline" under Reference). Since Bolt 7 (unit U8) this README is the one guide from a clean checkout to a built, run and served TimeTravel: the delivery path below, a delivery check that proves it from a fresh clone, and the reference material of the earlier Bolts under Reference.

## Delivery path

This is the one path from a clean checkout to a built, run and served TimeTravel, from top to bottom. The five command blocks marked as delivery steps (set up, build, run the command line tool, build the viewer, serve the viewer) are the commands that `scripts/verify-clean-checkout.sh` runs from a fresh clone, and that check fails, naming the step, if a command here differs from the one it runs. The path is verified on Apple-silicon macOS only; every other system is unverified. The browsers it was checked in, and what was not checked, are recorded in [`docs/browser-support.md`](docs/browser-support.md).

### 1. Prerequisites

- macOS on Apple silicon (the platform B1 was built and checked on, and the only one the delivery path is verified on)
- [rustup](https://rustup.rs) (the pinned Rust toolchain, its components and the WebAssembly target are installed by the setup command)
- The system tools `git`, `lsof`, `curl`, `node`, `shasum`, `ps` and `df` (all ship with macOS or the developer tools, except `node`; `git` makes the clone, and the delivery check uses the others)
- Node 20 or later (a local test runner for the WebAssembly check; 22 or later for the `measure/` tools and for the browser smoke of the delivery check)
- Chrome (current), **for the browser smoke of the delivery check and the `measure/` browser scripts only**: the build, the command line tool and the server need no browser
- Network access for the one-time setup (`rustup` contacts the Rust distribution server even when the pinned toolchain is already installed) and for any crate that Cargo's download cache does not hold yet
- About 11 GB of free disk for a build (the delivery check asks for 15 GB free)

All tools are open source; Chrome is a compatibility test target and test runner, not part of the required toolchain. The pinned versions live in `scripts/tool-versions.env`.

### 2. Set up (once per machine)

<!-- delivery-step: setup -->
```bash
scripts/setup-tools.sh
```

Installs the pinned Rust toolchain (1.93.1, with `rustfmt`, `clippy`, `llvm-tools-preview` and the `wasm32-unknown-unknown` target) and the Cargo tools `cargo-llvm-cov`, `wasm-bindgen-cli` and `trunk` at the versions in `scripts/tool-versions.env`.

### 3. Build

<!-- delivery-step: build -->
```bash
cargo build --workspace --locked
```

Builds every crate of the workspace (the debug build, with the committed `Cargo.lock`) into `target/`. It fetches any crate that Cargo's download cache does not hold yet, so the first build needs the network.

### 4. Run the command line tool

The tool reads one request from standard input and writes one result line to standard output (exit 0), or one error line to standard error (exit 2 for a refused request, 1 for an internal failure). The tool takes no arguments and no flags: any argument at all, including `--help`, is refused before standard input is read, with exit 2, nothing on standard output and one `malformed-request` line (rule `unexpected-argument`) on standard error whose message is "The tool takes no arguments. Send the request on standard input: timetravel < request.json". The message never repeats the argument.

<!-- delivery-step: cli-run -->
```bash
printf '%s' '{"version":"0.1","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":1,"divisions":[5,6]}' | cargo run -q -p timetravel-cli --bin timetravel
```

With a request in a file, that is `timetravel < request.json` once the binary is built (`cargo build --release -p timetravel-cli` puts it at `target/release/timetravel`). The example is the one-bar request: the result's range is frames 0 to 96,000 and its first nonzero ticks are at frame 4,800 (1/5 beat) and frame 4,000 (1/6 beat). The request and result formats are in `fixtures/grid/` (one request and its expected result per file). The request limits are under Reference.

Every request field, result field, error and exit status of the tool is specified in the [wire reference](docs/wire-reference.md#the-command-line-tool).

### 5. Build and serve the viewer

The release build of the viewer, into `dist/viewer`, is the build that `scripts/check.sh` checks:

<!-- delivery-step: viewer-build -->
```bash
trunk build --release --offline --locked
```

Serve the viewer on this machine:

<!-- delivery-step: serve -->
```bash
trunk serve --offline
```

Then open <http://127.0.0.1:8080/>. The server listens on 127.0.0.1 only (set in `Trunk.toml`). `trunk serve` builds a debug build into `dist/viewer`; `trunk build --release --offline --locked` builds the release build that `scripts/check.sh` checks. Press **Update grid**, then **Zoom in** three times to reach the first beat, and select the 1/6 tick (frame 4,000) and the 1/5 tick (frame 4,800) by click, or with Tab, the arrow keys and Enter. If the engine module cannot start, or a call into it traps, the page shows one `internal-failure` line ("The engine could not start in the browser. Reload the page to try again." or "The engine failed. Reload the page to try again."), keeps the grid and selection already shown, and stays in that state until the page is reloaded.

What the viewer does, and how to use it from the keyboard, is under Reference.

### 6. Verify

**Before every merge**, the registered verification command (format, lint, build, tests, the cross-surface checks and engine coverage; the full list is under Reference):

```bash
bash scripts/check.sh
```

It stops at the first failure and names the step. Its aim is about five minutes; recent full runs took 6 to 7 minutes, and it prints each step's time so the slow ones are named.

**The delivery check** proves this path from a fresh clone of one exact commit:

```bash
scripts/verify-clean-checkout.sh [--skip-setup] [--skip-browser] [--repo <path>] [<commit>]
```

The commit defaults to `HEAD`; `--repo` names another repository (default: the one the script is in). Its ten steps are timed, and none of the times is a gate: 1 the environment (versions, no Cargo configuration from a parent folder or the environment, free disk, system tools), 2 a clone of the commit into `target/verify-clean-checkout/<commit>-<UTC timestamp>/work` with its own empty `target/`, 3 README parity (every command above is found word for word in one marked block of the clone's README, and every marked block is a command the check runs), 4 set up, 5 build, 6 the command line run (exit 0, nothing on standard error, one result line, frames 0 to 96,000, first nonzero ticks at frames 4,800 and 4,000), 7 the viewer build, 8 serve (on the address and port `Trunk.toml` names, 127.0.0.1:8080, after checking that nothing listens there), 9 the browser smoke (headless Chrome opens the viewer empty, **Update grid** draws the default grid, the console of the page and the worker stays empty, every request goes to 127.0.0.1 for a viewer file, and no storage is used) and 10 cleanup (stops only the server this run started, removes the clone, and checks that the working tree is unchanged). It writes no tracked file. A stuck step is stopped by a hang guard (900 seconds each by default; `TT_VERIFY_SETUP_TIMEOUT`, `TT_VERIFY_BUILD_TIMEOUT`, `TT_VERIFY_CLI_RUN_TIMEOUT`, `TT_VERIFY_VIEWER_BUILD_TIMEOUT`, `TT_VERIFY_SERVE_TIMEOUT` and `TT_VERIFY_SMOKE_TIMEOUT` set another limit in seconds).

What it needs beyond the prerequisites: the network for step 4 (set up runs as documented), 15 GB of free disk (`TT_VERIFY_MIN_FREE_GB` changes the minimum) and, for step 9 only, Chrome and Node 22 or later (`TT_VERIFY_CHROME` names a Chrome that is not in the usual place). The report says, for each step, whether downloads were **allowed** and, apart from that, which downloads **occurred**.

How it ends (exit status in brackets):

| Last line | Meaning |
|-----------|---------|
| `Result: passed` (0) | every step ran and passed |
| `Result: passed with omitted step: <name>` (0) | `--skip-setup` or `--skip-browser` left that step out; only the steps that ran are reported as passed |
| `Result: FAILED at step <n> <name>` (1) | a step failed; the check stopped there, still cleaned up, and kept its clone and printed where it is (remove it by hand: `rm -r <path>`) |
| `Result: NOT A PASS: step <name> not run: <reason>` (3) | a step could not run, for example no Chrome was found; this is never a pass |
| a usage message (2) | an unknown option or a commit that does not exist |

The summary also prints **Full run: yes** only when no step was omitted or not run. The evidence of a release (the candidate commit of a Bolt, and then the merged `main` commit) must come from a full run, started from a clean working tree at the commit it verifies, so that the script and the smoke file the run used are identical to the clone's copies. The report is the plain-text file `target/verify-clean-checkout/<commit>-<UTC timestamp>.txt`; its logs sit beside it.

The delivery check's own tests (they build a scratch repository and need no network, no Chrome and no real build) are run by hand and are not part of `scripts/check.sh`:

```bash
bash scripts/test-verify-clean-checkout.sh
node --test measure/delivery-smoke.test.mjs
```

## Reference

What follows is the reference material of the earlier Bolts: the checks in detail, the request limits of the command line tool, what the viewer does and its keyboard guide, the measurements, and the layout of the repository.

### Run the checks

```bash
scripts/check.sh
```

Runs, in order, and stops at the first failure naming the step: 0 environment, 1 format, 2 lint (clippy warnings are errors), 2b the same lint for the engine and the exact crate with their `force-wide` test feature, 3 build (including the viewer and the measurement variant of it; it also checks that the shipped viewer has none of the measurement-only names (`__ttMeasure`, `__ttBridgeMemoryBytes`, `bridge-loader-measure`, `bridge-worker-measure`, `data-draw-count`, `engineMs` and the `tt:` marks, and from Bolt 6 also `__ttInject`, `delayWindows`, `failNextWindow`, `holdApplied` and the marks `tt:key-down`, `tt:move-started`, `tt:move-completed`, `tt:focus-frame`, `tt:inject-held` and `tt:inject-released`) and no test-only module while `dist/viewer-measure` has every one, that the shipped command line build holds only the `timetravel` program, and that no shipped build contains the `force-wide` marker while a control build does), 3b dependency confinement (the big-integer crate is named only in the exact crate's wide-arithmetic file, `crates/timetravel-exact/src/wide.rs`), 3c committed test-data size (at most 3,000,000 bytes) and presence, 3d the downstream example (`scripts/verify-exact-example.sh`: a standalone package that depends on `timetravel-exact` alone builds and runs the crate's example offline, then the package is removed), 4 tests (including the library, command line and WebAssembly agreement check, and `scripts/wasm-guard-check.sh`, which runs the viewer's bridge guard in Node against a real WebAssembly trap and real failed starts, and the two JavaScript cores of the worker arrangement (`bridge-client-core.js` and `bridge-worker-core.js`) through the case list of the infrastructure design), 4b the engine and exact-crate tests with `force-wide`, 4c the cross-surface matrix (17 tests: the 821-request matrix on the library, the real `timetravel` program and the compiled bridge, each answer also compared with the frozen 0.1 baseline `fixtures/compat/outcomes-0-1.tsv`, as written and replayed under version 0.2, 0.3 and 0.4, each with `operation` omitted and set to `grid`; the seeded 0.4 operation matrix, the 200,000-position window and the 8- and 32-bar windows against the independent reference model; and the 24,000/24,001 check against the same model; its time is printed separately), and 5 line coverage (at least 80% on the engine, `EngineApi`, the shared contract, the decoder and the exact crate). It prints each step's time and the total. It needs no network once the tools and crates are installed.

Step 4c runs two on-demand commands, which can also be run on their own (they are `#[ignore]`d, so `cargo test --workspace` does not run them; never add `--ignored` for the whole workspace, which would also run the fixture-writing tests):

```bash
cargo test -p timetravel-cli --test matrix --locked -- --ignored
cargo test -p timetravel-engine --test reference_model --locked -- --ignored --exact model_agrees_on_divisions_24000_and_24001
```

The recorded examples in `fixtures/grid/` (the four from U1 and twelve added in U4, each at most 60,000 bytes, with the request and its expected result) are written by the independent reference model, and an ordinary test fails if a committed file differs from what the model writes. To regenerate the added files on purpose (the four U1 files are never rewritten):

```bash
cargo test -p timetravel-engine --test reference_model -- --ignored --exact regenerate_recorded_examples
```

> `scripts/check.sh` is the registered verification command: run it before each squash merge, and on `main` after one (`bash scripts/check.sh`). The delivery check of "Verify" above is run and recorded as evidence beside it and is not part of it.

### The command line tool: request limits

A request may be at most 1,048,576 bytes and may nest JSON objects and arrays at most 64 levels deep. Nesting depth counts the objects and arrays open at the same time: the request's own top-level object is level 1, each object or array inside another adds 1, and strings, numbers, `true`, `false` and `null` add none. A request nested deeper is refused as `limit-exceeded` with the limit name `json-nesting-depth`; text that is not valid JSON is `not-json` however deep it is.

### Serve the viewer

What the viewer does since Bolt 5 (unit U5):

- **Checked settings.** Start bar 1 to 1,000,000 and Bars to show 1 to 1,000 (the last bar of the range may not pass bar 1,000,000); the first invalid field gets focus and a message that names the rule, and nothing is sent. Update grid stays enabled while an update is pending, and only the latest update changes the result.
- **Rows.** The default rows are 1/2 to 1/6 of a beat; **Add** and **Remove** change them (up to 12 rows, whole numbers of 1 to 1,000,000, no duplicates). A selection survives a row removal while the engine says a remaining row reaches it; if no remaining row is known to reach it but some could not be checked, it is kept and marked unverified.
- **Pan and zoom.** Drag to pan, scroll the wheel to zoom around the pointer, use Zoom in, Zoom out, Fit range or the scrollbar, from the whole range down to single frames. The Zoom in and Zoom out buttons anchor on the focus like the `+` and `-` keys (a focused tick keeps its place on the track, a span its midpoint, a row's status the view centre); with nothing focused they keep the left edge of the view in place, so Update grid followed by three Zoom in presses still reaches the first beat.
- **Windows.** The viewer asks the engine for whole bars within a budget of 10,000 estimated positions per request, loads more as you pan, and draws a density band, an unavailable span or an explained "not loaded", "over budget" or "load failed" state where ticks are not shown.
- **A Web Worker.** The engine runs in a module Web Worker (`bridge-worker.js`) behind the same bridge, so a long call does not freeze the page. Current Chrome is verified; module workers in Firefox and Safari are unverified.

**Keyboard on the timeline (Bolt 6, unit U6).** Tab to the timeline (the "Skip to timeline" link is the first stop; Enter on it moves focus to the timeline). The timeline is one tab stop and Tab leaves it. These keys work only while the timeline has focus, so typing in a settings field or the Add field is never affected; a key with Ctrl, Meta (Command) or Alt held is left to the browser.

| Key | What it does |
|-----|--------------|
| Left, Right | Move focus to the previous or next **stop** along the row: a tick, or an unavailable span (a beat group where one step is shorter than one frame). If the next stop is in a part of the timeline not loaded yet, focus stays, the view moves to show that part, and the move completes by itself when it arrives (any newer key, click, wheel turn, drag, zoom or Fit press, Tab away, or a changed update cancels it) |
| Up, Down | Move to the neighbouring row: the tick at the same exact position if it has one in view, otherwise its first visible tick, then its first visible span, then the row's status (the row's own words, such as "zoom in to see ticks"); never moves the view |
| Enter | Select the focused tick (Enter on a span or a status does nothing) |
| `+` (also `=` and keypad `+`), `-` (also keypad `-`) | Zoom in or out, anchored on the focus (a tick's time, a span's midpoint, or the view centre) |
| `0` (also keypad `0`) | Fit the whole range; focus and selection are kept |
| Shift+Left, Shift+Right | Pan a quarter of the visible width |
| Home, End | Go to the start or the end of the range |

The inspector under the timeline (a fixed 132-pixel region, so selecting never resizes the page) describes the selected tick, and its last line, the **focus line**, says where focus is ("Keyboard focus: 1/5 beat tick, frame 4,800 (press Enter to select it)", the explanation of a span, or the words of a row's status). It is read once when focus lands on a different stop and is not rewritten by loading, panning or zooming. If a row removal leaves no shown row known to reach the selected tick but some rows could not be checked, the selection is kept as **unverified**: the inspector says so and names the rows and why ("Not checked yet", "Cannot be checked here", "The check failed"), and one polite message is announced. A move that cannot happen (a density band, a row over the budget, bars that failed to load) says why once. Hover over a tick or a span shows a small text preview that is hidden from assistive technology and is never announced; nothing depends on it.

**Unverified until a person runs them:** how any screen reader (VoiceOver included) reads these lines, Safari, Firefox, normal non-headless windows, the 164-frame two-span walkthrough by hand and a real WebAssembly trap outside headless Chrome and Node. The keyboard checks described below run in headless Chrome only.

The **measurement variant** of the viewer (the draw count, the performance marks, the `__ttMeasure` hook and, from Bolt 6, the one-shot test injection `__ttInject`, used only by the `measure/` scripts and never shipped) is built from its own page:

```bash
trunk build --release --offline --locked --features measure --dist dist/viewer-measure --html-output index.html crates/timetravel-viewer/index-measure.html
```

### The recorded-response variant (developer only)

A separately built variant of the viewer answers every request from recorded grid responses instead of the engine (U7, Bolt 8). It is for working on layout, zoom and navigation against the same contract without the engine; it is never shipped, and **the shipped viewer has no recorded mode** (`bash scripts/check.sh` proves the shipped files hold none of its texts or fixture names).

**Prerequisites:** the ones of "Prerequisites" above, Node 22 or later (the browser checks use its built-in WebSocket client) and Google Chrome for the browser checks, which run headless (`TT_VERIFY_CHROME` names another Chrome executable).

Build it from its own page with the Cargo feature `recorded` (into its own folder, so `dist/viewer` is untouched), then serve it on the loopback address only, on a port that never clashes with the delivery check's 8080:

```bash
trunk build --release --offline --locked --features recorded --dist dist/viewer-recorded --html-output index.html crates/timetravel-viewer/index-recorded.html
node measure/serve.mjs --root dist/viewer-recorded --port 8081
```

Then open one of two addresses of the same build:

| Address | Mode |
|---------|------|
| `http://127.0.0.1:8081/` | **live**: the engine runs in its worker, exactly as in the shipped viewer, with no banner |
| `http://127.0.0.1:8081/?recorded` | **recorded**: a banner above the timeline says `RECORDED RESPONSE: <fixture> ...`, the inspector names the fixture of the selected tick, and no worker, loader or engine module is ever requested |

Recorded mode turns on only when the address carries `recorded` (any value) and cannot be changed without loading another address. Each request the viewer builds is looked up by its exact settings in the recorded files (`fixtures/grid/`, U4's sixteen, and `fixtures/viewer/`, the two pinned-tile fixtures that make a selection in bar 1 or bar 2 of the default grid a hit) and answered one animation frame later. A request with no recorded file is a **miss**: the viewer keeps what it shows, says "No recorded response ..." and writes the exact request text once to the browser console (`console.info`); that text can be given to the command line tool to make a new fixture. Fixture names are 1 to 80 characters from `a` to `z`, `0` to `9` and `-`, checked at build time.

To make a fixture from a request through the built command line tool (`cargo build --workspace --locked` builds `target/debug/timetravel`; the request is read from `--request-file` or standard input and passed to the tool exactly as given; nothing is written unless the tool exits 0, prints no error and prints one success result; a file is never overwritten without `--force`):

```bash
node measure/make-fixture.mjs <name> "<description>" --request-file request.json
```

The file goes to `fixtures/viewer/` unless `--out <folder>` says otherwise. A test build can embed more fixtures from one folder with the build-time variable `TT_RECORDED_EXTRA_DIR` (read only with the feature on).

The checks are one separate command, `bash scripts/check-recorded.sh`, run after `bash scripts/check.sh` (it needs the shipped build that script leaves in `dist/viewer` and stops, naming `bash scripts/check.sh`, when that build is missing or older than the sources). It builds the recorded variants, runs the whole native suites of the two viewer crates with the feature on and clippy, proves the marker check can fail, runs the Chrome checks (`node measure/recorded-checks.mjs`: no engine requested at `?recorded`, recorded and live inspector values equal, every kind of miss, the banner and source line, a late and a failed loader at the plain address) and, last, the coverage of the two crates. It prints each step's time against a ten-minute aim (a measured target, not a gate), the coverage time apart and the full elapsed time, writes a report under `target/check-recorded/`, and exits 0 (passed), 1 (a step failed, named), 2 (usage) or 3 (the browser steps were not run: no Chrome, never a pass). Every step has a hang guard (`TT_RECORDED_TIMEOUT`, default 900 seconds, or `TT_RECORDED_TIMEOUT_<STEP>`). The Chrome checks run in headless Chrome only: Safari, VoiceOver and other screen readers, Firefox and normal windows stay unverified.

### Measurements, expected sizes and browser checks

`measure/README.md` gives the commands for the timing programs (native, in a browser, and the zoom frame rate) and for the browser checks. They are not part of `scripts/check.sh`, and none of their targets is a merge gate. U2 measures seven cases, a to g, listed in `measure/cases.txt`: the typical request, the typical request with the wide-arithmetic path forced (a test-only build), 200,000 positions in one bar, the 10,000-bar ruler, the largest ruler (10,000 bars of 32/4 as 32 single beats), the combined maximum (10,000 bars, division 5) and the same request refused for size (division 6).

```bash
cargo run --release -p timetravel-measure -- --all                      # native, every case but b
cargo run --release -p timetravel-measure --features force-wide --target-dir target/measure-native-wide -- --case b
bash scripts/build-bridge-module.sh && bash scripts/measure-bridge-wide.sh   # the two bridge builds
node measure/page-report.mjs --cases a,b,c,d,e,f,g                      # through the bridge in headless Chrome
```

**The viewer's Chrome checks and measurements (Bolt 5).** These drive the real viewer in headless Chrome and use the measurement build (`dist/viewer-measure`, built by `bash scripts/check.sh` or by the `trunk build ... --features measure` command above). They run at the Bolt checkpoint, **outside `bash scripts/check.sh`**, and start their own servers on 127.0.0.1. Their exact arguments are in `measure/README.md` (sections 3 and 4):

```bash
node measure/browser-checks.mjs      # correctness: scenarios, worker round trip, network, console, announcements, the real worker trap
node measure/window-latency.mjs      # window latency, worker start-up, time to first visible ticks, memory
node measure/frame-rate.mjs          # the four pan and zoom workloads (active-interaction and full-gesture figures)
```

Each prints the Chrome version and run mode, and every check as passed, failed or not run. The 50 ms and 60 FPS figures are measured targets, not gates. **Unverified until run by hand:** Firefox (including module-worker support and the three outstanding Firefox checks AX-15, AX-27/28 and AX-29), Safari and VoiceOver, pointer and wheel behaviour in Safari and Firefox, a real WebAssembly trap in a non-Node engine, and normal (non-headless) browser windows.

**The keyboard checks and measurements (Bolt 6).** Also run at the checkpoint, outside `bash scripts/check.sh`, in headless Chrome with real key events, as **two kinds of invocation that are never mixed**. `browser-checks.mjs` above is the correctness run: besides the earlier checks it runs the key table, the focus line, the announcement counts, the two-span walkthrough on the shipped controls (real `+` presses to about 164 frames, then Down, Right, Right, Left, Left), hover, and the pending-move scenarios with the measurement build's one-shot injection (`delayWindows`, `holdApplied`, `failNextWindow`), each reporting which stage of the load it reached; the injection is armed only there. The performance runs start from a fresh page and fail unless `__ttInject.count()` reads zero at the start and the end:

```bash
node measure/keyboard-latency.mjs                  # key to frame on loaded data, and the five phases of a press that waits for a window
node measure/frame-rate.mjs --workloads 5,6        # held Right across a window boundary and held Left; keyboard zoom anchored on the focus
node measure/window-latency.mjs                    # U5's windows (b) and (c) and time to first visible ticks, re-run on this build beside the B5 baseline
cargo test -p timetravel-viewer-core --release --test search_timing -- --ignored --nocapture   # native timing of the new read-model searches (a baseline, no target)
```

The arguments, how a figure is read and the file list are in `measure/README.md` (section 5). These are headless-Chrome measurements the reviewer did not reproduce; none is a gate.

**Expected sizes** (measured 2026-12-01 on an Apple M1 Pro, macOS 26.7.3, Rust 1.93.1 release builds, headless Chrome 158.0.8127.89; warm p95 after warm-up, 500 measured runs for case a and 50 for the others; baselines, not limits). The typical request answers in 0.10 ms natively and 0.25 ms through the bridge (target 50 ms: met). Results grow large near the limits: a result at the 200,000-position limit is about 54 to 60 MB of text, the largest ruler is about 55 MB, and the bridge then needs about 250 MiB of WebAssembly memory.

| Case | Encoded response | Native p95 | Bridge p95 (Chrome) |
|------|------------------|------------|---------------------|
| a typical request | 25,305 bytes | 0.101 ms | 0.250 ms |
| b typical, wide path forced | 25,305 bytes | 0.160 ms | 0.310 ms |
| c 200,000 positions, one bar at 192 kHz | 54,458,095 bytes | 225.6 ms | 579.4 ms |
| d ruler only, 10,000 bars of 4/4 | 8,397,510 bytes | 28.5 ms | 66.6 ms |
| e largest ruler, 10,000 bars of 32/4 | 55,403,598 bytes | 183.7 ms | 389.3 ms |
| f combined maximum, 10,000 bars, division 5 | 59,819,084 bytes | 204.8 ms | 493.6 ms |
| g refused for size, division 6 | 252 bytes | 2.9 ms | 7.5 ms |

The same figures with memory and Firefox are in `docs/checkpoints/b2-u2-engine-and-contract.md` and in the contract summary.

**The command line tool as a person runs it** (measured 2026-12-01 on the same Apple M1 Pro, macOS 26.7.3, Rust 1.93.1 release build, by `cli_measure`: `cargo build --release -p timetravel-cli`, then `cargo run --release -p timetravel-measure --bin cli_measure`; a fresh process per run, so about 5 ms of process start-up is inside every figure; baselines, not limits, and with no target or verdict because the 50 ms target belongs to the library and the bridge). The typical request takes 5.2 ms at p50 and 13.1 ms at p95 (200 runs, response 25,306 bytes, peak memory 2.0 MiB). The heavy cases at p50 and p95 (30 runs each) are 241.4 and 257.6 ms for case c (54,458,096 bytes, peak 255 MiB), 217.6 and 225.8 ms for case e (55,403,599 bytes, peak 281 MiB) and 233.7 and 240.0 ms for case f (59,819,085 bytes, peak 272 MiB); the refused request of case g takes 8.7 and 17.9 ms (100 runs, a 253-byte error, peak 10.5 MiB). The tool builds the whole result before it writes, so a result near the limits needs about 255 to 281 MiB of memory.

### Compatibility with U1

Every request that U1 answered gets the same answer from U2. `fixtures/compat/` holds what the unchanged U1 build answered (recorded once on `17bf5b0` by `cargo run -p timetravel-measure --bin compat_observe`) and the digests of the four success fixtures; the test `crates/timetravel-engine/tests/compat.rs`, part of `scripts/check.sh`, regenerates the variants and compares. The three U1 raw cases whose answer U2 changed (`not-yet-supported-tempo-121`, `not-yet-supported-frame-rounding-floor` and `large-integer-sample-rate`) were replaced on purpose: tempo 121 is now an ordinary grid result (the raw case became `invalid-tempo-text-abc`, which stays invalid), `frame-rounding-floor` returns `invalid-field` (rule `allowed-value`) and `large-integer-sample-rate` returns `limit-exceeded` (`sample-rate`); the two limit regressions and the nesting-depth fixtures are unchanged.

### Compatibility with 0.1 (contract 0.2)

Every request that the build before contract 0.2 answered gets the same answer from this build, byte for byte, on the library, the real `timetravel` program and the compiled WebAssembly bridge, with one deliberate exception: a request with a well-formed but unsupported version (`"99.0"`) now lists `["0.1","0.2"]` as the supported versions, and its message ends `Supported versions: 0.1, 0.2.`. That is the one changed file among the existing fixtures, `fixtures/raw/version-99-0.json`. Requests that name version `"0.2"` are the other difference, by definition: the earlier build refused them as an unsupported version, and this build answers them.

- **The record.** `fixtures/compat/outcomes-0-1.tsv` holds what the unchanged 0.1 build answered to 869 requests (the 821 matrix requests, the 29 raw inputs, the 16 grid and 2 viewer requests and the oversized request): for each, the kind, the byte length and SHA-256 of the exact answer text, and for an error the whole text. It was captured once on commit `1e5d6a6`, on the unchanged tree, by the ignored test `capture_outcomes_0_1` in `crates/timetravel-engine/tests/compat_0_2.rs`, which refuses to run after any source edit and refuses to overwrite the file; it is committed by itself and never rewritten.
- **What is compared.** The engine test `compat_0_2.rs` (library), the cross-surface `crates/timetravel-cli/tests/agreement.rs` (library, real program and compiled bridge) and the ignored matrix tests of `crates/timetravel-cli/tests/matrix.rs` (step 4c of `scripts/check.sh`) answer those requests through the entry the program and the bridge now call (`answer_any_encoded`) and compare each answer with the record. The `version-99-0` line is checked on its own, against its new committed answer and against the record with only the supported list and message sentence changed.
- **Under 0.2.** The 16 grid, 2 viewer and 821 matrix requests are replayed with the version `"0.2"`, once with `operation` left out and once with `"operation":"grid"`, and must give the 0.1 answer with only its `version` changed: `"0.2"` where the version was identified, `"0.1"` for an error found before it was (an empty or malformed document, the version's own faults).
- **`operation` is a 0.2 field.** A 0.1 request that carries it, even as `"grid"`, is refused with `unknown-field`, on all three surfaces.
- **What stays as it was.** `fixtures/compat/` (the U1 observation and the digests of the four success fixtures), the nesting-depth cases and the two limit regressions are unchanged and still checked. The grid entries of the Rust API (`answer_encoded`, `answer_typed`, `decode_request`) still answer the grid only; the entries for the other operations are `answer_any_encoded` and the typed `answer_resolve_typed` and `answer_reexpress_typed` (see `docs/api.md`).
- **The viewer source is unchanged, but the WebAssembly bridge module it loads changed** (it now runs the new dispatcher). It still sends 0.1 grid requests and reads grid results. The full Chrome viewer suite (`node measure/browser-checks.mjs`) and browser latency were not run for 0.2 and are **unverified for 0.2**; the Node cross-surface byte-equality tests are Node evidence, not browser evidence. The existing clean-delivery smoke (`scripts/verify-clean-checkout.sh`) is to be run on the exact squash commit at merge time (pending). The earlier browser evidence is headless Chrome 158 only; Safari, Firefox after B2, screen readers, normal windows, a real trap outside headless Chrome and Node and the 164-frame walkthrough stay unverified.

### Compatibility with 0.1 and 0.2 (contract 0.3)

*This section describes the 0.3 release as it was; the supported versions, the unsupported-version list and the operation sets it names are superseded by contract 0.4, in the next section.*

Every request in the frozen 0.1 record (`fixtures/compat/outcomes-0-1.tsv`, 869 cases) and the frozen 0.2 record (`fixtures/compat/outcomes-0-2.tsv`, 457 cases, captured from the 0.2 build before any 0.3 source change) gets from this build the answer the record holds, on the library, the real `timetravel` program and the compiled WebAssembly bridge: an error by its exact text, a result by its byte length and SHA-256. The specified replays rewrite the request's version to `"0.3"` (the 16 grid, 2 viewer and 821 matrix requests, with `operation` omitted and with `"grid"`, and the 0.2 operation requests); their expected answer is the recorded one with only the `version` field changed, to `"0.3"` where the request's version was identified and to `"0.1"` for an error found before it was. This is evidence about those records and replays, not a proof for every possible request. There is one documented exception: a request with a well-formed but unsupported version (`"99.0"`, `"0.4"`, `"0.9"`) now lists `["0.1","0.2","0.3"]` as the supported versions, and its message ends `Supported versions: 0.1, 0.2, 0.3.`. That is the one changed file among the existing fixtures, `fixtures/raw/version-99-0.json` (it changed in 0.2 too). One request is excluded from the replay, because 0.3 recognizes the operation it names (`locate`): it is verified unchanged under 0.2 instead. Requests that name version `"0.3"` are the other difference, by definition: the 0.2 build refused them as an unsupported version. Supported versions are `0.1`, `0.2` and `0.3`, and the operations are `grid`, `resolve`, `reexpress`, `locate` and `offset`; `locate` and `offset` exist from 0.3 only.

- **The 0.2 record.** `fixtures/compat/outcomes-0-2.tsv` holds what the unchanged 0.2 build answered to 457 requests (the 14 operation fixtures, the raw cases 0.2 added, the 20 inverse coordinates as `resolve` requests and a seeded generated set of 400 `resolve` and `reexpress` requests, kept in `fixtures/compat/generated-0-2.jsonl`): the kind, the byte length and SHA-256 of the exact answer text, and for an error the whole text. It was captured once on commit `048b583`, on the unchanged tree, by the ignored test `capture_outcomes_0_2` in `crates/timetravel-engine/tests/compat_0_3.rs`, which refuses to run after any source edit and refuses to overwrite the file; it is committed by itself and never rewritten. The 0.1 record `outcomes-0-1.tsv` is not rewritten either.
- **Through the new dispatcher.** Both records are compared with the answers of the dispatcher (`answer_any_encoded` followed by `encode_answer`, the entry the program and the bridge call), errors by exact text and results by length and SHA-256, on all three surfaces. The unsupported-version line is checked apart, in each record, and the set of differing lines must be exactly that one.
- **Under 0.3.** The 16 grid, 2 viewer and 821 matrix requests and every 0.2 operation request are replayed with the version `"0.3"` (the grid with `operation` left out and with `"operation":"grid"`) and must give the baseline answer with only its `version` changed: `"0.3"` where the version was identified, `"0.1"` for an error found before it was. The requests that name `locate` or `offset` are left out of that replay, because 0.3 recognizes those operations and such a request must pass their field validation; each is checked unchanged under 0.2 instead.
- **Version gating.** `operation` is an unknown field in a 0.1 request (even `"grid"`, `"locate"` or `"offset"`); a 0.2 request that names `locate` or `offset` gets the exact 0.2 `allowed-value` error; a 0.3 request that names `phase` gets `allowed-value` with the five-name message. All on three surfaces.
- **The Rust API.** The grid entries (`answer_encoded`, `answer_typed`, `decode_request`) still answer the grid only. `answer_any_encoded` also answers `locate` and `offset` for 0.3, and the typed `answer_locate_typed` and `answer_offset_typed` are new (see `docs/api.md`). `Answer` gained two variants, which breaks an exhaustive `match` on it in a consumer; the Rust API carries no stability promise. `Outcome`, `encode_outcome` and `decode_outcome` are unchanged, so the viewer compiles untouched.
- **The viewer source is unchanged by 0.3, but the WebAssembly bridge module it loads changed again.** The full Chrome viewer suite (`node measure/browser-checks.mjs`) and browser latency were not run for 0.3 and are **unverified for 0.3**; the Node cross-surface byte-equality tests are Node evidence, not browser evidence. The clean-delivery smoke is to be run on the exact squash commit at merge time (pending). The viewer worker rejects an answer larger than 8,388,608 UTF-16 code units, a constraint for any future viewer use of `locate` or `offset`. Safari, Firefox after B2, screen readers, normal windows, a real trap outside headless Chrome and Node and the 164-frame walkthrough stay unverified.
- **Planned, not in 0.3.** `phase`, `coincidence`, `window` and `count` are planned for a version 0.4 with no release date (TBD); MIDI ticks as an offset unit are a roadmap candidate with timing TBD.

### Compatibility with 0.1, 0.2 and 0.3 (contract 0.4)

*This section describes the 0.4 release as it was; the supported versions and the unsupported-version list it names are superseded by contract 0.5, in the next section.*

Contract 0.4 adds `window`, `count`, `phase`, `unphase` and `coincidence`, and makes the supported versions `0.1`, `0.2`, `0.3` and `0.4`. The design is that every request in the three frozen records gets from this build the answer the record holds, on the library, the real `timetravel` program and the compiled WebAssembly bridge (an error by its exact text, a result by its byte length and SHA-256), with one documented exception: a request with a well-formed but unsupported version (`"99.0"`, `"0.5"`, `"0.9"`) now lists `["0.1","0.2","0.3","0.4"]` and its message ends `Supported versions: 0.1, 0.2, 0.3, 0.4.`. That changes two existing fixtures and no other: `fixtures/raw/version-99-0.json` and `fixtures/raw/unsupported-version-0-9.json`. **The results of the compatibility, agreement and matrix tests for this release are in the Build and Test record, not here; at this writing they are pending**, and this is evidence about records and replays, not a proof for every possible request.

- **The three frozen records**, never rewritten: `fixtures/compat/outcomes-0-1.tsv` (869 cases, SHA-256 `603067c6…231f7d`), `outcomes-0-2.tsv` (457 cases) with `generated-0-2.jsonl`, and the new `outcomes-0-3.tsv` (945 cases) with `generated-0-3.jsonl` (400 seeded `locate` and `offset` requests). The 0.3 record was captured once, on the unchanged `dc25b11` build and before any 0.4 source change, by the ignored test `capture_outcomes_0_3` in `crates/timetravel-engine/tests/compat_0_4.rs`, which refuses to run after any source edit and refuses to overwrite the files; it is the first commit of the branch (`ea1b71a`). It holds the 41 0.3 fixtures, the 20 shared inverse pairs as `locate` requests, the seeded `locate` and `offset` set and the earlier corpora.
- **Through the new dispatcher.** The three records are compared with the answers of `answer_any_encoded` followed by `encode_answer` (the entry the program and the bridge call). The unsupported-version lines are checked apart (`version-99-0` in every record, `unsupported-version-0-9` in the 0.3 record), and the set of differing lines must be exactly those.
- **Under 0.4.** The 16 grid, 2 viewer and 821 matrix requests and the 0.2 and 0.3 operation requests are replayed with the version `"0.4"` (the grid with `operation` omitted and with `"grid"`) and must give the record's answer with only the `version` field changed: `"0.4"` where the request's version was identified, `"0.1"` for an error found before it was. The requests that name an operation 0.4 newly recognizes (`operation-not-in-0-3`, which names `phase`, and the ones that name `locate` or `offset`) are excluded from the replay, listed, and checked unchanged under their own version.
- **Version gating.** `operation` is an unknown field in a 0.1 request; a 0.2 request that names one of the 0.3 or 0.4 operations gets the exact 0.2 `allowed-value` error; a 0.3 request that names one of the five 0.4 operations gets the 0.3 `allowed-value` error with its five-name message; a 0.4 request that names an operation outside the ten gets `allowed-value` with the ten-name message. All on three surfaces.
- **The Rust API.** The grid entries (`answer_encoded`, `answer_typed`, `decode_request`) still answer the grid only. `answer_any_encoded` also answers the five 0.4 operations for 0.4, and the typed `answer_window_typed`, `answer_count_typed`, `answer_phase_typed`, `answer_unphase_typed` and `answer_coincidence_typed` are new (see `docs/api.md`). `Answer` gained five variants, which breaks an exhaustive `match` on it in a consumer; the Rust API carries no stability promise. `Outcome`, `encode_outcome` and `decode_outcome` are unchanged, so the viewer compiles untouched.
- **The viewer source is unchanged by 0.4, but the WebAssembly bridge module it loads changed again.** The full Chrome viewer suite (`node measure/browser-checks.mjs`) and browser latency were not run for 0.4 and are **unverified for 0.4**; the Node cross-surface byte-equality tests are Node evidence, not browser evidence. The clean-delivery smoke is to be run on the exact squash commit at merge time (pending). The viewer worker rejects an answer larger than 8,388,608 UTF-16 code units, so a `window` of more than about 29,000 to 32,600 positions does not fit it (computed), a constraint for any future viewer use. Safari, Firefox after B2, screen readers, normal windows, a real trap outside headless Chrome and Node and the 164-frame walkthrough stay unverified.
- **Not in 0.4.** MIDI ticks, a caller-chosen minimum step, pulse trains, per-cycle anchors, window paging by a cursor, `count` per division, tempo and meter maps and the viewer's migration are kept for later decisions, with no release dates.

### Compatibility with 0.1 to 0.4 (contract 0.5)

Contract 0.5 changes one field: `tempo.value` may be an exact ratio such as `400/3` besides decimal text, and the supported versions are `0.1` to `0.5`. Every request that writes no ratio gets the answer it got before, on the library, the real `timetravel` program and the compiled WebAssembly bridge.

- **The frozen 0.4 record**, never rewritten: `fixtures/compat/outcomes-0-4.tsv` (521 cases) with `generated-0-4.jsonl` (400 generated requests), captured once from the unchanged 0.4 source tree (commit `448c679`) before any 0.5 edit, with its digests pinned in `crates/timetravel-engine/tests/compat_0_5.rs`. The older records and `fixtures/compat/frozen-fixtures.sha256` are untouched too.
- **Replays.** `crates/timetravel-engine/tests/replay_0_5.rs` sends every request of the 0.4 record again naming `"0.5"` and requires the recorded answer with only the version changed (four requests are listed as not replayed: the three that name an operation their own version did not recognise, and `raw/version-99-0`); `agreement.rs` and `matrix.rs` replay the older records and the 821 matrix requests under 0.5 the same way.
- **Six exceptions, each compared exactly.** The unsupported-version answers of the records (`outcomes-0-1` line 855, `outcomes-0-2` line 43, three lines of `outcomes-0-3` and one of `outcomes-0-4`) gain `0.5` in the supported list and the message. Each test builds the expected updated text from the recorded one with two replacements and compares it with the live answer. The old probes that used `"0.5"` as an unsupported version now use `"0.6"`.
- **New fixtures.** `fixtures/contract-0.5/` holds 13 grid fixtures, 41 operation examples (the ratio in all nine other operations at three timelines, and seven largest-success and smallest-refused bound pairs) and 39 raw cases (the ratio shape, digit limits, zero parts, the version gate and the error order). They were derived by the independent Python model in `fixtures/derivation/` before the engine accepted a ratio. The whole `fixtures/` tree and the non-Rust test data stay under the 2,000,000-byte cap that `scripts/check.sh` enforces.
- **Large ratio check.** An ignored matrix test sends a ratio tempo with division 199,999 (all 199,999 positions, about 64.7 MB) through the library and the real program and compares every position with the independent model; the compiled bridge is not asked.
- **The viewer is unchanged by 0.5.** It still sends decimal 0.1 grid requests, and its recorded mode keys on the tempo text as written. Browser evidence for the viewer is not part of this change.

### Compatibility with 0.1 to 0.5 (contract 0.6)

Contract 0.6 adds pre-roll and signed positions (bar 0 and below, down to bar −999; negative frames, seconds and window bounds) and makes the supported versions `0.1` to `0.6`. A request that names 0.1 to 0.5 is answered exactly as before, including every refusal of a zero or negative bar, a signed frame and a time before bar 1, with its own version in the error. The Rust typed entries change type (see the [migration note](docs/api.md#contract-06-positions-before-bar-1)); the crates make no stability promise.

- **The frozen 0.5 baseline**, never rewritten: `fixtures/compat/outcomes-0-5.tsv` (339 cases) with `generated-0-5.jsonl`, captured once from the unchanged 0.5 source tree (commit `a040fae`) before any 0.6 edit.
- **Replays.** The 0.4 record and the 0.5 baseline are replayed naming `"0.6"` and give the recorded answer with only the version changed, except three kinds of exception that are listed and compared exactly: the supported-version list (E1), the one probe that named 0.6 (E2) and the recorded refusals that depended on the position domain (E3). They are described in `fixtures/compat/README.md`.
- **New fixtures.** `fixtures/contract-0.6/` holds 7 grid fixtures, 56 operation examples and 32 raw cases, derived by the independent Python model `fixtures/derivation/model_0_6.py` before the engine accepted a negative position.
- **The viewer is unchanged by 0.6.** It still sends decimal 0.1 grid requests. Browser evidence for the viewer is not part of this change.

### Compatibility with 0.1 to 0.6 (contract 0.7)

Contract 0.7 adds tempo and meter maps (the optional `changes` member) and makes the supported versions `0.1` to `0.7`. A request that names 0.1 to 0.6 is answered exactly as before, and `changes` is an unknown field there; a 0.7 request without `changes` (or with `changes: []`) gets its 0.6 answer with the version changed. The Rust typed entries gain a field (see the [migration note](docs/api.md#contract-07-tempo-and-meter-maps)); the crates make no stability promise.

- **The frozen 0.6 baseline**, never rewritten: `fixtures/compat/outcomes-0-6.tsv` (329 cases) with `generated-0-6.jsonl`, captured once from the unchanged 0.6 source tree (commit `bc36cfe`) before any 0.7 edit.
- **Replays.** Every recorded request is sent as written and must give its recorded answer, and again naming `"0.7"` with only the version written back; the lines that cannot equal their record are five classes, each compared exactly: the supported-version lists (L), the probes that named 0.7 (A), the inherited operation-gating lines (G), the 54 position-domain refusals of 0.6 (P) and the 30 probes that carry `changes` (C). They are described in `fixtures/compat/README.md`.
- **New fixtures.** `fixtures/contract-0.7/` holds 8 grid fixtures, 59 operation examples and 41 raw cases, derived by the independent Python model `fixtures/derivation/model_0_7.py` before the engine read a `changes` list.
- **The viewer is unchanged by 0.7.** It still sends decimal 0.1 grid requests. Browser evidence for the viewer is not part of this change.

### Compatibility with 0.1 to 0.7 (contract 0.8)

Contract 0.8 adds the operations `pulses` and `pulse-count` and makes the supported versions `0.1` to `0.8`. A request that names 0.1 to 0.7 is answered exactly as before, with one exception: a well-formed but unsupported version (`"99.0"`, `"0.9"`) now lists eight versions, and a request that names `"0.8"` is answered. `pulses` and `pulse-count` at 0.1 is an unknown field at `operation`, and at 0.2 to 0.7 they get that version's own `allowed-value` error, byte for byte the answer to any other unknown name; a 0.8 request of any earlier operation is its 0.7 answer with the version `"0.8"`. The Rust crates gain variants on `Operation`, `AnyRequest` and `Answer` and `SUPPORTED_VERSIONS` becomes an eight-element array (see the [migration note](docs/api.md#contract-08-pulse-trains)); the crates make no stability promise.

- **The frozen records**, never rewritten: `fixtures/compat/outcomes-0-1.tsv` to `outcomes-0-7.tsv`, including the 0.7 baseline (70 cases, `generated-0-7.jsonl`, captured at commit `1b32b28`); their SHA-256 digests are checked.
- **Replays.** Every recorded request is sent as written and must give its recorded answer, and again naming `"0.8"` with only the version written back; the lines that cannot equal their record are classes L, A, G, P and C of 0.7 with their 0.8 meaning, plus two new ones: N (requests that name `pulses` or `pulse-count`, none in any record) and O (the one recorded `operation` refusal that names a version's operation set, which now names twelve). Each is compared exactly and described in `fixtures/compat/README.md`. A runtime differential compares each of the ten earlier operations at 0.8 with the same request at 0.7, with no committed bytes.
- **New fixtures.** `fixtures/contract-0.8/` holds 1 grid fixture, 5 operation examples and 6 raw cases, derived by the independent Python model in `fixtures/derivation/generate_fixtures_0_8.py` before the engine answered a pulse. Four live fixtures are retargeted: `version-99-0` and `unsupported-version-0-9` list eight versions, and the two probes that named 0.8 name `"0.9"`.
- **The viewer is unchanged by 0.8.** It still sends decimal 0.1 grid requests. Browser evidence for the viewer is not part of this change.

### Layout

| Path | Holds |
|------|-------|
| `crates/timetravel-contract` | The shared contract (request, result, error), its limits and the one decoder |
| `crates/timetravel-exact` | Exact rational arithmetic (checked 128-bit fractions with a wide fallback), a crate of its own with a documented stable tier; see [the exact-arithmetic crate](docs/api.md#the-exact-arithmetic-crate) |
| `crates/timetravel-engine` | Timeline, range resolver, grid generator and `EngineApi` (it uses `timetravel-exact` for all arithmetic) |
| `crates/timetravel-cli` | The command line runner and the `timetravel` program |
| `crates/timetravel-bridge` | The WebAssembly text entry (its own module) |
| `crates/timetravel-viewer-core`, `crates/timetravel-viewer` | The viewer's logic (plain Rust, tested natively: settings, rows, windows and the planner, tiles, the viewport and its reveal, the drawing plan, `Navigation` for keys, focus, the pending move and the selection, and the inspector) and its Leptos interface on Canvas 2D; `bridge-loader.js` and `bridge-loader-core.js` load the bridge module, `bridge-client-core.js` and `bridge-worker.js` with `bridge-worker-core.js` run the engine call in a module Web Worker, and the `*-measure.js` files, `index-measure.html` and the injection module belong to the measurement build only; `src/guard_check.rs` is a test-only example target (never shipped) |
| `crates/timetravel-measure` | The native timing program (cases a to g), `cli_measure` (the real `timetravel` executable, end to end), `compat_observe`, the program that recorded U1's answers, and `schedule_measure`, the native scheduling-preparation program of contract 0.4 (typed entries in-process; its report is a separate measurement, **not yet recorded in these documents**) |
| `examples/rust-quickstart/` | The Rust quickstart of `docs/api.md` as a project of its own, outside the workspace, with path dependencies on the engine and contract crates: `cargo run --manifest-path examples/rust-quickstart/Cargo.toml --locked --offline` |
| `fixtures/` | Grid fixtures (the recorded examples) and raw-input cases (106 files in `raw/`: the 29 of contract 0.1, the 19 that 0.2 adds, the 20 that 0.3 adds and the 38 that 0.4 adds), shared by the tests; the 0.2 operation examples (`envelope/`, `resolve/`, `reexpress/`), the 0.3 operation examples (`locate/`, 12 files, and `offset/`, 9 files), the 0.4 operation examples (`window/`, 31 files, `count/`, 13, `phase/`, 12, `unphase/`, 6, and `coincidence/`, 11) and the shared `inverse/` cases; `derivation/` (the independent exact-fraction Python model and generator that derived the 0.4 expectations before any engine code, its README, the manifest of hashes and the wording of the 0.4 messages; not run by any check); `compat/` (what U1 answered, `outcomes-0-1.tsv`, `outcomes-0-2.tsv`, `outcomes-0-3.tsv`, `outcomes-0-4.tsv`, `outcomes-0-5.tsv` and `outcomes-0-6.tsv`, the frozen records of what the unchanged 0.1, 0.2, 0.3, 0.4, 0.5 and 0.6 builds answered, with the generated requests of the last five in `generated-0-2.jsonl`, `generated-0-3.jsonl`, `generated-0-4.jsonl`, `generated-0-5.jsonl` and `generated-0-6.jsonl`, never rewritten); `contract-0.5/` (the 0.5 fixtures: `grid/`, `ops/` and `raw/`, derived by the model in `derivation/` with its `MANIFEST-0.5.sha256`); `contract-0.6/` (the 0.6 fixtures for positions before bar 1: `grid/`, `ops/` and `raw/`, with `e3-expected.tsv`, derived by `model_0_6.py` and `generate_fixtures_0_6.py` in `derivation/` with `MANIFEST-0.6.sha256`); `contract-0.7/` (the 0.7 fixtures for tempo and meter maps: `grid/`, `ops/` and `raw/`, with `changes-probes-expected.tsv`, derived by `model_0_7.py` and `generate_fixtures_0_7.py` in `derivation/` with `MANIFEST-0.7.sha256`); `contract-0.8/` (the 0.8 fixtures for pulse trains: `grid/`, `ops/` and `raw/`, derived by `generate_fixtures_0_8.py` in `derivation/` with `MANIFEST-0.8.sha256`); and `matrix/` (the shared requests of the reference-model matrix, and the request of the 24,000/24,001 check); `viewer/` (the two pinned-tile fixtures of the developer-only recorded variant, made with `measure/make-fixture.mjs`) |
| `scripts/` | `setup-tools.sh`, `check.sh`, `tool-versions.env`, the bridge build, the forced-wide bridge measurement build (`measure-bridge-wide.sh`), agreement and real-trap check scripts, and the delivery check (`verify-clean-checkout.sh`) with its own tests (`test-verify-clean-checkout.sh`, not run by `check.sh`); `check-shipped-markers.sh` (called by `check.sh`) and `check-recorded.sh` (the recorded variant's own command), with their tests `test-check-shipped-markers.sh` and `test-check-recorded.sh` |
| `measure/` | The browser measurement page, the case list and request files (`cases.txt`, `case-*.json`), the window-latency, frame-rate and keyboard-latency scripts, the browser checks, and the delivery check's browser smoke (`delivery-smoke.mjs`, with its Node tests in `delivery-smoke.test.mjs`); the recorded variant's tools and checks (`make-fixture.mjs`, `recorded-checks.mjs`, `contrast.mjs`, `hang-guard.mjs` and their `*.test.mjs`) |
| `docs/` | `api.md`, the integration guide (Rust quickstart first, then the 0.2, 0.3 and 0.4 operations, including the section sizes, the execution model and the whole-frame window examples of 0.4, the 0.5 rational tempo, and the 0.6 positions before bar 1 with the Rust migration note, and the 0.7 tempo and meter maps with the Rust migration note, and the 0.8 pulse trains with the Rust migration note); `wire-reference.md`, the request, result and error of contract versions 0.1 to 0.8 for the command line tool and the bridge, with their JSON Schema files in `schema/` (two each for 0.1 to 0.8, 0.8 being `request-0.8.schema.json` and `outcome-0.8.schema.json`); `proposals/`, the design records, including the approved `contract-0.4.md` and the accepted `contract-0.3.md`; and `browser-support.md`, the record of which browsers and versions were actually tested and which are unverified |
| `docs/checkpoints/` | The short evidence summary of each Bolt, and of the 0.2 operations, 0.3 `locate` and `offset` and 0.4 `window`, `count`, `phase`, `unphase` and `coincidence` work |
