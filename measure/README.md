# Measurement tools and browser checks

These tools take the B1 baseline measurements and run the browser checks. None of them is part of `scripts/check.sh`, none ships inside the viewer build, and none returns a failure for a missed target (the 50 ms and 60 FPS targets are measured, not gates). Run every command from the repository root. Node 22 or later is the only extra requirement; no package is installed.

All three measurement tools print the **same fixed report layout** (NFR3.8): what was measured, the request, the machine, the browser and version, the build, the clock, the run counts, start-up, p50, p95, the frame rate rows, then **separate** rows for the 50 ms engine target and the 60 FPS target. Rows a tool does not measure say "not measured by this tool".

## 1. Native timing (the engine's text path, no browser)

```bash
cargo run --release -p timetravel-measure
```

Times decode, `EngineApi` and result serialization for `fixtures/grid/two-bar-divisions-2-6.json`: 100 warm-up calls (discarded), then 500 measured calls, each timed with the standard library's monotonic clock; p50 and p95 by nearest rank. Use `--release`: a debug build says so in the `Build:` row.

## 2. Bridge timing in a browser (the compiled WebAssembly bridge)

The page `measure/index.html` loads the bridge's module from `target/viewer-bridge/` and initializes it **once**, recording the download and initialization time as its own number. It then runs the same warm-up and measured loop around the bridge's text entry, including the conversion of the returned text (`JSON.parse`), timed with `performance.now()`.

```bash
bash scripts/build-bridge-module.sh        # once; writes target/viewer-bridge/
node measure/serve.mjs                     # serves http://127.0.0.1:8090/ (127.0.0.1 only; stop with Ctrl-C)
```

Then open <http://127.0.0.1:8090/> in any browser and press **Run measurement** (or open <http://127.0.0.1:8090/?autorun=1>). The page prints the report and the browser's name and version. `serve.mjs` sends cross-origin isolation headers so Chrome's clock steps in 5 microseconds rather than 100.

To run the page without clicking, in headless Chrome or Firefox:

```bash
node measure/page-report.mjs                       # Chrome
node measure/page-report.mjs --browser firefox
```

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
| `page-report.mjs` | Runs the page headless and prints its report |
| `frame-rate.mjs` | The frame-rate script |
| `browser-checks.mjs` | The browser checks |
| `cdp.mjs`, `bidi.mjs`, `browsers.mjs` | The Chrome and Firefox drivers and the choice between them |
