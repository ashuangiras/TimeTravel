# Measurement tools and browser checks

These tools take the B1 baseline measurements (extended in U2 with the cases a to g) and run the browser checks. None of them is part of `scripts/check.sh`, none ships inside the viewer build, and none returns a failure for a missed target (the 50 ms and 60 FPS targets are measured, not gates). Run every command from the repository root. Node 22 or later is the only extra requirement; no package is installed.

All three measurement tools print the **same fixed report layout** (NFR3.8): what was measured, the request, the machine, the browser and version, the build, the clock, the run counts, start-up, p50, p95, the frame rate rows, then **separate** rows for the 50 ms engine target and the 60 FPS target. Rows a tool does not measure say "not measured by this tool".

## 1. Native timing (the engine's text path, no browser)

```bash
cargo run --release -p timetravel-measure                    # case a, the typical request
cargo run --release -p timetravel-measure -- --case c        # one case by its letter (a to g)
cargo run --release -p timetravel-measure -- --all           # every case this build can measure (all but b)
cargo run --release -p timetravel-measure -- --case c --once # one request in a fresh process, for peak memory
cargo run --release -p timetravel-measure --features force-wide --target-dir target/measure-native-wide -- --case b
```

The cases are the seven of NFR3.4, listed with their request files and run counts in `cases.txt` (the browser page reads the same list): **a** the typical request (`fixtures/grid/two-bar-divisions-2-6.json`'s request), **b** case a with the engine's wide-arithmetic path forced, **c** 200,000 positions in one bar (192 kHz, division 50,000), **d** a 10,000-bar ruler of 4/4 without divisions, **e** the largest ruler (10,000 bars of 32/4 as 32 single beats, 320,000 entries), **f** the combined maximum (10,000 bars, 48 kHz, division 5, 200,000 positions) and **g** the same request with division 6, refused for size. Each case decodes the request text, runs `EngineApi` and serializes the result text; warm-up calls are discarded (100 then 500 measured for a and b, 10 then 50 for c to f, 20 then 100 for g) and each measured call is timed with the standard library's monotonic clock; p50 and p95 by nearest rank. The report adds the case, whether the wide path is forced, and the encoded response size. Use `--release`: a debug build says so in the `Build:` row. The 50 ms verdict is printed for the typical request only; every other case is a recorded baseline.

Case b needs the `force-wide` build, which is a test-only feature of the engine: the program refuses to measure any other case in that build (and case b in an ordinary build), so a forced figure can never be mistaken for an ordinary one. Peak process memory is not readable without unsafe code, so it is read from outside, one process per case:

```bash
/usr/bin/time -l target/release/timetravel-measure --case f          # "maximum resident set size", bytes on macOS
/usr/bin/time -l target/release/timetravel-measure --case f --once   # the same for a single request
```

Many heavy requests in a row keep several gigabytes resident on macOS (the allocator does not return freed pages at once), so the single-request figure (`--once`) is the cost of one request.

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

## 3. Frame rate for the three Zoom in presses

Uses the **measurement build** of the viewer, whose timeline element carries the read-only `data-draw-count` attribute (the shipped viewer does not).

```bash
trunk build --release --offline --features measure --dist dist/viewer-measure
node measure/frame-rate.mjs                        # Chrome, one round of three presses
node measure/frame-rate.mjs --rounds 5             # repeat Fit range and the three presses five times
node measure/frame-rate.mjs --browser firefox
```

It serves `dist/viewer-measure` on 127.0.0.1, opens it headless, presses Update grid, then applies the three Zoom in presses one at a time with real mouse events. For each press it notes the time of the press, waits until the draw count increases, and counts the animation frames from the press to the first frame after that increase. Per press it reports the frames, the milliseconds from press to redraw and the frame rate computed from them, plus the longest and median gap between animation frames around the press (to show whether a frame was dropped), then the same overall. Idle time between presses is excluded.

## 4. Browser checks (Step 20)

DOM-level checks and the manual checklist, driven with real mouse and key events:

```bash
trunk build --release --offline                    # dist/viewer
trunk build --release --offline --features measure --dist dist/viewer-measure
node measure/browser-checks.mjs [--shots]          # Chrome
node measure/browser-checks.mjs --browser firefox
node measure/browser-checks.mjs --url http://127.0.0.1:8080/ --only V1,A1,A3   # against `trunk serve`
```

It prints one PASS, FAIL or SKIP line per check with the method and what was seen, and exits 1 if any check fails. `--shots` also saves PNGs of the viewer into `target/measure-scratch/` (git-ignored).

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
| `report.js` | The fixed report layout and the nearest-rank percentile, shared by the page and the frame-rate script |
| `serve.mjs` | A static server on 127.0.0.1 for the measurement page and for the check scripts |
| `index.html`, `bridge-timing.js` | The browser measurement page |
| `cases.txt`, `case-*.json` | The measurement cases a to g and their requests (read by the native program and the page) |
| `page-report.mjs` | Runs the page headless and prints its report |
| `frame-rate.mjs` | The frame-rate script |
| `browser-checks.mjs` | The browser checks |
| `cdp.mjs`, `bidi.mjs`, `browsers.mjs` | The Chrome and Firefox drivers and the choice between them |
