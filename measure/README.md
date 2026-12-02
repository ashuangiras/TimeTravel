# Measurement tools and browser checks

These tools take the B1 baseline measurements (extended in U2 with the cases a to g and in U5 with the window cases h and i, the window latency and the four frame-rate workloads) and run the browser checks. None of them is part of `scripts/check.sh`, none ships inside the viewer build, and none returns a failure for a missed target (the 50 ms and 60 FPS targets are measured, not gates). Run every command from the repository root. Node 22 or later is the only extra requirement; no package is installed.

All three measurement tools print the **same fixed report layout** (NFR3.8): what was measured, the request, the machine, the browser and version, the build, the clock, the run counts, start-up, p50, p95, the frame rate rows, then **separate** rows for the 50 ms engine target and the 60 FPS target. Rows a tool does not measure say "not measured by this tool". The command line tool's measurement (section 1b) uses the same rows, adds the macOS and Rust versions, and is a baseline with no 50 ms row.

## 1. Native timing (the engine's text path, no browser)

```bash
cargo run --release -p timetravel-measure                    # case a, the typical request
cargo run --release -p timetravel-measure -- --case c        # one case by its letter (a to i)
cargo run --release -p timetravel-measure -- --all           # every case this build can measure (all but b)
cargo run --release -p timetravel-measure -- --case c --once # one request in a fresh process, for peak memory
cargo run --release -p timetravel-measure --features force-wide --target-dir target/measure-native-wide -- --case b
```

The cases are the seven of NFR3.4 and the two window cases of NFR3.2 (U5), listed with their request files and run counts in `cases.txt` (the browser page reads the same list): **a** the typical request (`fixtures/grid/two-bar-divisions-2-6.json`'s request), **b** case a with the engine's wide-arithmetic path forced, **c** 200,000 positions in one bar (192 kHz, division 50,000), **d** a 10,000-bar ruler of 4/4 without divisions, **e** the largest ruler (10,000 bars of 32/4 as 32 single beats, 320,000 entries), **f** the combined maximum (10,000 bars, 48 kHz, division 5, 200,000 positions), **g** the same request with division 6, refused for size, **h** the full-budget window (rows 2 to 6, 4/4, 48 kHz, bars 442 to 560: 119 bars, 9,996 estimated positions) and **i** the first window of the 1,000-bar view (the same request for bars 1 to 119). Cases h and i are the **native baseline** for the window-latency script (section 3a): its browser figures are reported beside them and never reduced by them. Each case decodes the request text, runs `EngineApi` and serializes the result text; warm-up calls are discarded (100 then 500 measured for a and b, 10 then 50 for c to f, h and i, 20 then 100 for g) and each measured call is timed with the standard library's monotonic clock; p50 and p95 by nearest rank. The report adds the case, whether the wide path is forced, and the encoded response size. Use `--release`: a debug build says so in the `Build:` row (and rebuild in release mode first, recording the commit, before taking figures). The 50 ms verdict is printed for the typical request only; every other case is a recorded baseline.

Case b needs the `force-wide` build, which is a test-only feature of the engine: the program refuses to measure any other case in that build (and case b in an ordinary build), so a forced figure can never be mistaken for an ordinary one. Peak process memory is not readable without unsafe code, so it is read from outside, one process per case:

```bash
/usr/bin/time -l target/release/timetravel-measure --case f          # "maximum resident set size", bytes on macOS
/usr/bin/time -l target/release/timetravel-measure --case f --once   # the same for a single request
```

Many heavy requests in a row keep several gigabytes resident on macOS (the allocator does not return freed pages at once), so the single-request figure (`--once`) is the cost of one request.

## 1b. The command line tool, end to end (`cli_measure`)

The real `timetravel` executable, measured as a person runs it: a fresh process per run. Not part of `scripts/check.sh` (NFR3.5), and it builds nothing itself: build the release tool first, then run the measurement, both from the repository root.

```bash
cargo build --release -p timetravel-cli
cargo run --release -p timetravel-measure --bin cli_measure               # cases a, c, e, f, g
cargo run --release -p timetravel-measure --bin cli_measure -- --case g   # one case by its letter (a, c, e, f or g)
```

Without the release build the program refuses to run and names the build command. Cases b (the forced wide path) and d are measured by the other programs; this one measures **a** (the typical request), **c**, **e**, **f** and **g** (refused for size), reading only each case's letter and request file from `cases.txt`.

Method (NFR3.3, NFR3.4):

- **One run** starts a fresh process with standard input, output and error piped. A writer thread writes the request and closes standard input; two reader threads drain standard output and standard error in 64 KiB chunks and keep only a tally per stream (bytes, first byte, last byte, newline count; a short head of standard error is kept only to decode case g's one error line). The clock starts just before the spawn and stops when both streams reached end of file, the process exited and its status was collected, so process start-up is part of every figure.
- **Every run is checked** before it counts, warm-ups included. A success (a, c, e, f) is exit 0, exactly one line on standard output that starts with `{`, and an empty standard error. Case g is exit 2, exactly one line on standard error that decodes as `limit-exceeded` with limit name `positions`, and an empty standard output. The byte count must equal the first measured run's. A run that differs stops the measurement and names the case and the run.
- **Run counts** are constants of the program, not the counts in `cases.txt`: warm-up and measured runs are 20 and 200 for the typical request, 3 and 30 for c, e and f, and 10 and 100 for g. p50 and p95 are nearest-rank, with the number of measured runs beside each.
- **Peak memory** is a separate single-run pass per case under `/usr/bin/time -l target/release/timetravel`, never inside the timed runs. Its standard error is split by line: a line starting with `{` is the tool's own error line, every other line is the `time` report. The figure is the integer on the report's one `maximum resident set size` line (bytes on macOS). The first pass is case g, and the program refuses to continue unless the wrapper returns the tool's exit status 2; the typical request's figure must lie between 1 MiB and 1 GiB, which confirms the unit.
- **The report** uses the layout of the other programs, adds the macOS and Rust versions, is labelled **baseline**, and prints no met-or-missed verdict and no 50 ms line: the 50 ms target belongs to the library and the bridge, and no target or gate exists for the tool.

## 2. Bridge timing in a browser (the compiled WebAssembly bridge)

The page `measure/index.html` loads the bridge's module from `target/viewer-bridge/` and initializes it **once** per page load, recording the download and initialization time as its own number. It then runs the same warm-up and measured loop as the native program around the bridge's text entry for the chosen case (`?case=a` to `?case=g`, default `a`), including the conversion of the returned text (`JSON.parse`), timed with `performance.now()`. One page load is one WebAssembly instance, so the module's linear memory (read from the instance's `memory`) belongs to that case alone; it is reported apart from the whole browser's memory.

```bash
bash scripts/build-bridge-module.sh        # once; writes target/viewer-bridge/
bash scripts/measure-bridge-wide.sh        # once, for case b; writes target/bridge-measure/pkg/
node measure/serve.mjs                     # serves http://127.0.0.1:8090/ (127.0.0.1 only; stop with Ctrl-C)
```

`scripts/measure-bridge-wide.sh` builds the bridge with `--target-dir target/bridge-measure --features timetravel-engine/force-wide` (no feature is added to the bridge's manifest), runs wasm-bindgen into `target/bridge-measure/pkg/` and checks that the output holds the `TT_FORCE_WIDE_MARKER` string. It is never copied into `dist/viewer`; the page loads it with `?case=b&bridge=wide`.

Then open <http://127.0.0.1:8090/> in any browser, choose a case in the address (for example `?case=f`) and press **Run measurement** (or add `&autorun=1`). The page prints the report and the browser's name and version. `serve.mjs` sends cross-origin isolation headers so Chrome's clock steps in 5 microseconds rather than 100.

To run the cases without clicking, in headless Chrome or Firefox (a fresh browser and page for each case):

```bash
node measure/page-report.mjs                                  # Chrome, case a
node measure/page-report.mjs --cases a,b,c,d,e,f,g            # Chrome, every case, with a summary
node measure/page-report.mjs --browser firefox --cases a,c    # Firefox
```

Next to each report it prints the whole-browser memory: the resident set size of the browser's process tree before the page and its peak while the case ran (sampled every 150 ms by `ps`; shared pages are counted once per process, so the sum overstates a little).

## 3. Window latency and the frame rate (the viewer's measurement build)

Both scripts use the **measurement build** of the viewer: built from its own page, `crates/timetravel-viewer/index-measure.html`, which loads the measurement shim and worker (`bridge-loader-measure.js`, `bridge-worker-measure.js`) and the viewer built with `--features measure`. That build writes the ten `tt:` performance marks, has the hook `window.__ttMeasure` (`setView`, `view`, `memory`) and the draw count `data-draw-count`; the shipped viewer has none of them (`scripts/check.sh` proves it). `bash scripts/check.sh` builds both; to build only the measurement build:

```bash
trunk build --release --offline --locked --features measure --dist dist/viewer-measure --html-output index.html crates/timetravel-viewer/index-measure.html
```

The scripts start their own server on 127.0.0.1 (`isolated: false`, so Chrome's coarser clock, which they print). Chrome only, headless; the Chrome version, run mode, window, device pixel ratio and track width are printed with every figure.

### 3a. Window latency (`window-latency.mjs`)

```bash
node measure/window-latency.mjs                       # the full counts of NFR3.2: (a) 200 runs after 20, (b) and (c) 50 after 5
node measure/window-latency.mjs --quick               # a few runs of each, to prove the script works
node measure/window-latency.mjs --only b,startup      # some of: a, b, c, startup, memory
node measure/window-latency.mjs --only memory         # the memory reads of NFR3.7 (full-budget window, full cache)
node measure/window-latency.mjs --native              # also print the native baseline (kept apart)
```

Workload (a) is the click on Update grid for the typical request; (b) a full-budget window (rows 2 to 6, 1,000 bars, the request for bars 442 to 560), triggered by setting the view to bars 500 and 501 with the hook after the first window has loaded (before every run the view goes back to the whole range and Update grid drops every tile); (c) the first window of the 1,000-bar view, the click on Update grid. Per workload it prints the warm p50 and p95 of the bridge call as one whole (`tt:request-sent` to `tt:response-received`, the worker round trip), the worker's own `engineMs`, the parse, apply and draw tasks, the time to first visible ticks, the idle window wait and the response bytes and positions, and, **apart from them**, the worker startup (`tt:worker-created` to `tt:worker-ready`, cold page loads). The native engine time is a separate baseline (cases **a**, **h** and **i** below) and is **never subtracted** from a browser figure.

### 3b. Frame rate (`frame-rate.mjs`)

```bash
node measure/frame-rate.mjs                        # the four workloads of NFR4.1, three runs of at least 600 frames each
node measure/frame-rate.mjs --workloads 1,4b       # some of: 1, 2, 3, 4a, 4b
node measure/frame-rate.mjs --rounds 1 --min-frames 120    # a short run, to prove the script works
node measure/frame-rate.mjs --baseline [--rounds N]        # U1's three Zoom in presses, for comparison (NFR4.3)
```

Real pointer and wheel events over the DevTools protocol, one event per animation frame, 20 idle frames after each wheel notch. For each workload it prints, per run, the **active-interaction** p50 and p95 (idle window wait excluded; frames in which a response is received, parsed, applied or drawn **are counted** and marked when slow), the frames over 16.7 ms and over 20 ms, the frames measured, and, **labelled separately**, the full gesture including idle wait, the frames in which an event was dispatched, the draw time and the idle window wait itself. The track width the script found, and from it the rows of workload 3 and the notch counts of workload 4, are printed.

## 4. Browser checks (Step 20)

DOM-level checks and the manual checklist, driven with real mouse and key events:

```bash
trunk build --release --offline --locked           # dist/viewer
trunk build --release --offline --locked --features measure --dist dist/viewer-measure --html-output index.html crates/timetravel-viewer/index-measure.html
node measure/browser-checks.mjs [--shots]          # Chrome
node measure/browser-checks.mjs --browser firefox
node measure/browser-checks.mjs --url http://127.0.0.1:8080/ --only V1,A1,A3   # against `trunk serve`
```

It prints one PASS, FAIL or SKIP line per check with the method and what was seen, and exits 1 if any check fails. `--shots` also saves PNGs of the viewer into `target/measure-scratch/` (git-ignored). A check that could only be done in part (the worker's requests or console could not be observed) is reported as a **GAP**, listed as unverified, never as passed.

The checks of Step 20 (X1 to X6) are the correctness evidence of the monitoring design: network and storage on the page **and** the worker (`cdp.mjs` auto-attaches to the page's dedicated workers), the console on both, announcements and structure, **a real WebAssembly trap inside the real module worker** (X4: the server's `override` hook serves a test-only replacement of `bridge/timetravel_bridge.js`, with a JavaScript content type, whose `handleRequest` runs a hand-assembled `unreachable` module for tempo 77 and the real engine for everything else), a worker **start failure** (X5: the server answers 500 for the `.wasm` file), and the marks and the memory read of the measurement build (X6).

## Serving the viewer

```bash
trunk serve --offline          # http://127.0.0.1:8080/ (127.0.0.1 only, set in Trunk.toml)
```

`trunk serve` builds a debug build into `dist/viewer`; `scripts/check.sh` rebuilds the release build there.

## Browsers

| Browser | How it is driven | Limits |
|---------|------------------|--------|
| Chrome | Chrome DevTools Protocol over a WebSocket (`cdp.mjs`), headless | none that matter here |
| Firefox | WebDriver BiDi over a WebSocket (`bidi.mjs`), headless | the headless window is never the active window: no `focus` events and no keyboard activation of a focused button (also true of a plain HTML page), no colour-scheme or window-size emulation, `:focus-visible` outlines not observable; the checks work around the first two and say so, and skip the rest |
| Safari | not driven | `safaridriver` needs `safaridriver --enable`, which asks for an administrator's password and changes a system setting; so Safari is **unverified** by these tools and is covered by hand (`measure/index.html` and the checklist) |

## Files

| File | Purpose |
|------|---------|
| `report.js` | The fixed report layout and the nearest-rank percentile, shared by the page and the scripts |
| `serve.mjs` | A static server on 127.0.0.1 for the measurement page and for the check scripts; its `override` hook can fail a file or serve a test-only replacement (with an optional content type) |
| `index.html`, `bridge-timing.js` | The browser measurement page (the bridge alone) |
| `cases.txt`, `case-*.json` | The measurement cases a to i and their requests (read by the native programs and the page) |
| `crates/timetravel-measure/src/cli_measure.rs` | The end-to-end measurement of the `timetravel` executable (section 1b) |
| `page-report.mjs` | Runs the page headless and prints its report |
| `window-latency.mjs` | The window-latency script: workloads a, b, c, worker startup, memory (section 3a) |
| `frame-rate.mjs` | The frame-rate script: the four workloads and U1's baseline (section 3b) |
| `viewer-driver.mjs` | What the two scripts above share: opening the measurement build, rows, marks, memory reads |
| `browser-checks.mjs` | The browser checks |
| `cdp.mjs`, `bidi.mjs`, `browsers.mjs` | The Chrome and Firefox drivers and the choice between them; `cdp.mjs` also attaches to the page's dedicated workers so their requests and console output are seen |
