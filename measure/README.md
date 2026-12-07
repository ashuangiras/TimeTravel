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

Both scripts use the **measurement build** of the viewer: built from its own page, `crates/timetravel-viewer/index-measure.html`, which loads the measurement shim and worker (`bridge-loader-measure.js`, `bridge-worker-measure.js`) and the viewer built with `--features measure`. That build writes the ten `tt:` performance marks of Bolt 5 and, from Bolt 6, six more (`tt:key-down`, `tt:move-started`, `tt:move-completed`, `tt:focus-frame`, `tt:inject-held`, `tt:inject-released`), has the hook `window.__ttMeasure` (`setView`, `view`, `memory` and, from Bolt 6, `gate`), the one-shot test injection `window.__ttInject` (section 5a) and the draw count `data-draw-count`; the shipped viewer has none of them (`scripts/check.sh` proves it). `bash scripts/check.sh` builds both; to build only the measurement build:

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
node measure/frame-rate.mjs --max-minutes 10               # the hang guard for the whole run (default 20; exit 3, never a pass)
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

It prints one PASS, FAIL or SKIP line per check with the method and what was seen, and exits 1 if any check fails. `--max-minutes <n>` (default 20) is a hang guard for the whole run: it stops the browser and exits 3, never a pass, and is not a performance gate (`hang-guard.mjs`). `--shots` also saves PNGs of the viewer into `target/measure-scratch/` (git-ignored). A check that could only be done in part (the worker's requests or console could not be observed) is reported as a **GAP**, listed as unverified, never as passed.

The checks of Step 20 (X1 to X6) are the correctness evidence of the monitoring design: network and storage on the page **and** the worker (`cdp.mjs` auto-attaches to the page's dedicated workers), the console on both, announcements and structure, **a real WebAssembly trap inside the real module worker** (X4: the server's `override` hook serves a test-only replacement of `bridge/timetravel_bridge.js`, with a JavaScript content type, whose `handleRequest` runs a hand-assembled `unreachable` module for tempo 77 and the real engine for everything else), a worker **start failure** (X5: the server answers 500 for the `.wasm` file), and the marks and the memory read of the measurement build (X6).

## 5. Keyboard checks and measurements (U6)

Bolt 6 adds the keyboard: the key table, the pending move, the reveal and the focus line. Its browser evidence comes in **two kinds of invocation that are never mixed**, both on the builds `bash scripts/check.sh` leaves in `dist/` (run it first, or build the two variants as in sections 3 and 4). Every script starts its own server on 127.0.0.1 and drives headless Chrome with real key events; none is part of `scripts/check.sh`.

### 5a. Correctness runs (injection allowed): `browser-checks.mjs`

```bash
node measure/browser-checks.mjs                          # every check: keys, the focus line, announcement counts, scenario 36 on shipped controls, hover, the injection scenarios IJ1 to IJ9, network, storage, console
node measure/browser-checks.mjs --only IJ1,IJ2,IJ3       # some checks (see the ids printed in the report)
```

The measurement build's `window.__ttInject` (`delayWindows`, `holdApplied`, `failNextWindow`, `clear`, `count`) is armed **only here**: it holds or fails the next plain window request so the pending move can be seen in its stages, and the checks read the held request **by its id** from the marks (`tt:inject-held`, `tt:response-received`) and `window.__ttMeasure.gate()` (`inFlight`, `waiting`, `receivedUnapplied`). The report ends with the injection scenario report: which stage each delay reached (running, queued, received but not applied) and which scenarios ran only as logic tests (17, 18, 19h and any the injection cannot reach). The Chrome version and run mode are recorded.

The keyboard checks, by id (the full list with the scenario numbers is at the top of `browser-checks.mjs`). Checks marked *shipped* use the shipped build and no hook; the others read the view and marks from the measurement build (read only):

| Ids | What they check |
|-----|-----------------|
| KB1, KB1b, KB2, KB3 | The exact key table with and without Shift, Ctrl, Meta and Alt (the page stops the default action only for a handled key); a held key is a new press each time and a composing key is not handled; keys typed in the Tempo and Add fields change nothing; the skip link and the first landing |
| KB4, KB5, KB6 | The focus line once per landing (scenarios 1 to 4 and the Q9 path); a blocked move says why once (19a, 19f, 19g, 47); the unverified lines and the one announcement (26) |
| SP1 (*shipped*), SP1b, SP2 (*shipped*), SP2b | The two-span walkthrough on shipped controls (four real `+` presses to 164.0625 frames, then Down five times, Right, Right, Left, Left; scenarios 36, 37); the same keys with the views read and compared with the exact arithmetic; a row with no tick in view and its status stop (43, 46) |
| VK1, CL1, CL2 (*shipped*), SE1 (*shipped*), SE3 (*shipped*), SE2, SE2b | `+`, `=`, `-`, `0`, the keypad keys, Shift+arrows, Home and End (scenarios 7 to 12); keyboard entry reveals and pointer entry does not (33, 33b, 33d); a click on a span (40); the three selection outcomes after a removal (23, 24); focus and selection through an update (30 to 32); "Not checked yet" and "The check failed for" with U5's stubs (25, 27) |
| PR1, ZB1 | Repairs after the first Bolt checkpoint: a press that ends without a pointer up (blur) leaves no stale pointer-entry flag, so the next Tab into the canvas reveals an off-screen stored focus (FD F5, F6); the Zoom in and Zoom out buttons keep the focused tick at the same pixel of the track as `+` and `-` do, and with nothing focused keep the left edge (FD Z1, AC7.3.2) |
| HV1 (*shipped*), PM1, PM2, PM3 | The hover preview, hidden from assistive technology and removed by a key, a wheel turn, leave and a press (39); a pending move that waits and completes, and the cancelling actions (13 to 16, 20, 44), and a refused window (19, 19g), with U5's check stubs, the running stage only |
| IJ1 to IJ9 | The injection (`delayWindows`, `holdApplied`, `failNextWindow`) by the held request id: the running, queued and received-but-unapplied stages, the nine cancelling actions at each, the refused window and its single alert, an older failure, plain-window eligibility, a status stop at the window edge and in an unheld bar, the range edge (scenarios 13, 14, 15, 16, 19, 19g, 19h(c), 20, 44, 48 to 52) |

### 5b. Performance runs (a fresh page per run; injection never armed): three scripts

A performance script **never arms an injection**: it reads `window.__ttInject.count()` right after its page is ready and again at the end of the run, and fails (exit code 1, a message on standard error) unless both readings are zero. Every figure is a **headless-Chrome measurement the reviewer did not reproduce**; the native baselines (below) are kept apart and are never subtracted from a browser figure; no target is asserted, the scripts print figures.

```bash
# Keyboard latency (NFR3.2 and NFR3.3). Loaded-data actions: tt:key-down to tt:focus-frame, p50 and p95 with the run counts.
# A key press that waits for a window: five phases A to E from the marks of one run, re-targets and exits listed apart.
node measure/keyboard-latency.mjs                        # the full counts: 40 presses of the rarest action of each class over 2 fresh pages, 50 waiting runs after 5, each on a fresh page
node measure/keyboard-latency.mjs --quick                # a few of each, to prove the script works
node measure/keyboard-latency.mjs --only loaded          # the actions on loaded data only
node measure/keyboard-latency.mjs --only waiting         # the press that waits for a window only
node measure/keyboard-latency.mjs --only lr,cross,rows,enter,zoom,shift,homeend   # some loaded classes
#   options: --samples N --pages N --warmup N --waiting-runs N --waiting-warmup N --exit-wait MS --dist dist/viewer-measure

# Workloads 5 and 6 (NFR4.1 to NFR4.3): active-interaction frame p50 and p95, frames over 16.7 ms, the repeat cadence and the idle window waits apart.
node measure/frame-rate.mjs --workloads 5,6              # three runs of at least 600 frames each, each run on a fresh page
node measure/frame-rate.mjs --workloads 5,6 --rounds 1 --min-frames 120   # a short run, to prove the script works
# U5's four workloads, re-run on the U6 build beside the B5 baseline (the same command as in section 3b; the default is 1, 2, 3, 4a, 4b)
node measure/frame-rate.mjs

# U5's windows (b) and (c), time to first visible ticks and worker startup, re-run on the U6 build; it ends with a table in the rows of
# docs/checkpoints/b5-u5-viewer-session-and-timeline.md with the B5 values beside this run's
node measure/window-latency.mjs                          # the full counts (add --native for the native baseline, kept apart)
node measure/window-latency.mjs --quick                  # a few runs of each, to prove the script works
```

**Keyboard latency, how a figure is read.** A *fresh page* is a new document load of the viewer in the same headless Chrome process (new JavaScript, new viewer state, a new module worker). On loaded data every press waits until the request gate is idle and two animation frames have passed, then a random 0 to 17 ms, so the key reaches the page at a random phase of the display frame. The figure is `tt:focus-frame` minus `tt:key-down` of the same press (the browser's own key dispatch before the page's handler is not in it); frames between them are counted from the page's animation-frame timestamps; a press that changes nothing is listed as a no-op, one that unexpectedly waited as waited. The press that waits sets up a 1,000-bar range with the first window (bars 1 to 119) loaded, the focus on the last 1/2 tick of bar 119 by the keyboard, and presses Right once per fresh page. The phases are A `tt:key-down` to `tt:move-started`, B `tt:move-started` to `tt:request-wanted`, C `tt:request-wanted` to `tt:applied` (with C1 wanted to sent, C2 the worker round trip, C3 parse, C4 apply), D `tt:applied` to `tt:move-completed`, E `tt:move-completed` to `tt:focus-frame`; the key handler's own `pump()` follows `tt:move-started`, so B is close to zero for a waiting arrow and the planner's work shows in A; the script reports A, B and A+B (before the response) and the total including the wait. On this page a window is 119 bars wide, so one Right press needs one window and a re-target is not expected; re-targeted runs and exits, if any, are listed apart.

**Workloads 5 and 6.** Workload 5 holds Right (60 key downs at a 33 ms cadence, the 21st crosses the first window boundary), then Left (60, the return), resetting the cache with Update grid before every repetition; the cadence the page saw is printed. Workload 6 zooms the default two-bar grid by keyboard, anchored on the selected 1/6 tick (frame 4,000), one key press per animation frame, from Fit to the single-frame floor, `0`, back up and `0`. A frame inside a window wait while the key is held counts as active interaction (reported); only frames inside a wait with no key held and nothing to do are *idle window wait*, reported apart.

### 5c. Native timing of the new searches (no browser)

```bash
cargo test -p timetravel-viewer-core --release --test search_timing -- --ignored --nocapture
```

A release-mode, `#[ignore]`d test (so `cargo test` is unchanged) over a full cache of 12 rows (the two lightest and ten of the finest, eight tiles and one pinned tile): `stop_after`, `stop_before` (a stop in the same tile, across a tile boundary, the `Beyond { wanted_bar }` walk), `spans_between`, and over a live session the neighbour search with the plan's decision, `status_text`, `load_outstanding` and `failure_covering`. It prints min, p50, p95 and max in nanoseconds from 1,000 timed runs after 100 warm-ups, and the commit it was built from (read from git at run time; a note says when the crates folder had uncommitted changes). A baseline with no target and no assertion on time; it is never subtracted from a browser figure.

## 6. The recorded-response variant's checks (Bolt 8, U7)

The developer-only recorded build (README, "The recorded-response variant") has its own checks, run by `bash scripts/check-recorded.sh` and, on their own, by:

```bash
node measure/recorded-checks.mjs [--shipped-dir dist/viewer] [--recorded-dir dist/viewer-recorded] [--test-dir dist/viewer-recorded-test] [--max-minutes 20] [--only R1,R2]
```

It lists PASS, FAIL or "not run" for each check and exits 0, 1, 2 (usage) or 3 (not run: no Chrome, never a pass); `--max-minutes` is a hang guard that stops the run with status 3, and every wait inside a check has its own limit. The checks, in headless Chrome only:

| Id | What it checks |
|----|----------------|
| R1, R2 | `/?recorded` opens with the banner "no response shown yet" and no source line, and after Update grid (a hit) shows the first fixture; in both, no worker script, loader, client core or engine module is requested, the console is empty and the seven storage surfaces of a page with no worker are empty |
| R3 | The same actions on the shipped viewer and on the recorded build give the same inspector values for frames 4,000 and 4,800 by click and by keyboard; the recorded inspector adds only the source line; the selection is a hit on the pinned-tile fixture (no alert) |
| R4 to R7 | The misses: Update grid with no fixture and a tempo typed as `120.0`, a first Update that misses, a pinned tile that misses, a row that needs a fetch; each keeps what is shown, raises its one alert and writes the exact request to the console |
| R8 | The banner says "RECORDED RESPONSE" in words in every state, is not a live region and is plain text; its contrast is reported against the 4.5:1 aim (a design aim, never a gate; the method is `contrast.mjs`, shared with `browser-checks.mjs`) |
| R9 to R11 | The plain address of the recorded build is live; with a loader held back for 1.5 s (a loopback server of its own) the first Update grid waits and the grid arrives; with a loader that answers HTTP 500 the existing failed-start message is shown and the page does not hang |
| R12 | A set that cannot be built (a duplicate fixture name, `dist/viewer-recorded-broken`): the alert and one console error line, banner "no response shown yet", every Update a miss, no engine |
| R13 | The multi-fixture walkthrough on the test variant (`dist/viewer-recorded-test`: the committed fixtures plus responses generated at test time, and the measurement hook that sets the exact view): both source labels, the "Also from" line, a window miss and an Update miss that leave the labels and the banner unchanged |

`make-fixture.mjs` (with `make-fixture.test.mjs`) makes a fixture from a request through the command line tool, `hang-guard.mjs` is the `--max-minutes` guard (used by `browser-checks.mjs` and `recorded-checks.mjs`), and `contrast.mjs` is the contrast helper. Their Node tests, and the shell tests of the two scripts, need no browser:

```bash
node --test measure/make-fixture.test.mjs measure/contrast.test.mjs measure/hang-guard.test.mjs measure/delivery-smoke.test.mjs measure/recorded-checks.test.mjs
bash scripts/test-check-shipped-markers.sh
bash scripts/test-check-recorded.sh
```

## 7. The 10,000-point, eight-rate batch through the compiled bridge (contract 0.2)

`batch-wasm.mjs` sends the largest typical 0.2 requests through the compiled WebAssembly bridge in **Node** (not a browser, so it says nothing about browser memory) and checks every answer against its own recomputation. It is not part of `scripts/check.sh`, ships in nothing, and prints no verdict on time or memory. It uses its own report layout (CHECKS, MEASURED, ESTIMATES, COMPARISON), not the fixed layout of sections 1 to 3.

```bash
cargo build -p timetravel-bridge --target wasm32-unknown-unknown --release --locked
wasm-bindgen --target nodejs --no-typescript --out-name timetravel_bridge --out-dir target/batch-wasm/pkg target/wasm32-unknown-unknown/release/timetravel_bridge.wasm
node measure/batch-wasm.mjs target/batch-wasm/pkg [--max-minutes 10]
```

- **The requests** are generated in memory from valid inputs only: 10,000 coordinates (point i: bar 1 + ⌊i/4⌋, span 1 + i mod 4, fraction (1 + i mod 4)/5 for even i and (1 + i mod 6)/7 for odd i, so every fraction is below 1) on a 128 quarter-note BPM, 4/4, 44.1 kHz timeline, with `frameRounding` `nearest`. The first case is `reexpress` with the eight rates 8,000, 11,025, 16,000, 22,050, 32,000, 44,100, 48,000 and 96,000; the second, labelled the extra line, is `resolve` with divisions 5 and 7. Before the call it asserts every fraction is below 1, bars are 1 to 2,500, spans 1 to 4 and the request is under 1,048,576 bytes.
- **The checks** parse the response and compare each point (and each of the 80,000 `reexpress` conversions) with a recomputation in BigInt rationals written in the script, with no engine or contract code: `kind`, `version`, the exact key sets, point order, the eight `sampleRate` values in request order, `time.frame`, `time.remainder`, `frames`, `nearestFrame`, `elapsedSeconds` (and for `resolve` the coordinate echo, `divisions` and an empty `unavailableSpans`). The first miss stops the case with its path and the script exits 1. The five warm calls must return the cold call's text byte for byte.
- **Each case runs in its own child process**, so each has one fresh WebAssembly instance and its own resident memory. The WebAssembly linear memory is read from the instance's exported `memory` (`buffer.byteLength`), before the call, after the cold call and after five warm calls (it never shrinks, so the last is the peak). The glue `wasm-bindgen --target nodejs` writes keeps its instance private, so the script catches the instance as the glue creates it. The Node process's resident set size is a separate line and is never added to the linear memory; its peak (`process.resourceUsage().maxRSS`) includes the script's own parse and recomputation. Times are one cold call and the median and maximum of five warm calls of `handleRequest` alone, with no verdict.
- **Estimates** (the computed valid-input response and request sizes, and the inferred 53 to 70 MiB of linear memory for the `reexpress` response) are a separate table, and the comparison prints one difference line per figure. The computed sizes count the trailing newline of the command line tool, so a measured bridge response is 1 byte shorter.
- **The hang guard** is `hang-guard.mjs` with `--max-minutes` (default 10), held by the parent process, which starts each case as a child and kills it at the limit (exit 3, never a pass): a hung WebAssembly call would block its own process's timers. Exit codes: 0 every check passed, 1 a check missed, 2 usage, 3 stopped by the guard. Record the commit and the state of `crates/` beside any figure; the script prints both, and the `.wasm` does not record its own commit.

## 8. The contract 0.3 batches through the compiled bridge (`locate` and `offset`)

`batch-wasm-0-3.mjs` sends the typical largest 0.3 requests through the compiled WebAssembly bridge in **Node** (not a browser, so it says nothing about browser memory or timing) and checks every answer against its own recomputation. It is not part of `scripts/check.sh`, ships in nothing, and prints no verdict on time or memory. `batch-wasm.mjs` (section 7) is not changed.

```bash
cargo build -p timetravel-bridge --target wasm32-unknown-unknown --release --locked
wasm-bindgen --target nodejs --no-typescript --out-name timetravel_bridge --out-dir target/batch-wasm-0-3/pkg target/wasm32-unknown-unknown/release/timetravel_bridge.wasm
node measure/batch-wasm-0-3.mjs target/batch-wasm-0-3/pkg [--max-minutes 10]
```

- **Four cases, each in its own child process** (one fresh WebAssembly instance and its own resident memory per case): (1) one `locate` request of 10,000 times on a 128 quarter-note BPM, 4/4, 44.1 kHz timeline, divisions 5 and 7, `frameRounding` `nearest`, each time within a third of a frame of a tick, bars 1 to 2,500; (2) the **largest valid `offset` batch** whose encoded request is at most 1,048,576 bytes, found by construction (items are added, from bar 2 upward with amounts of −3/8 to +3/8 whole note drawn from Python's `random.Random(7)` as the draft's model did, until the next item would pass the cap), so the item count is whatever the script finds; (3) that batch plus one more item, which must be refused with `limit-exceeded`, limit `request-bytes` (envelope version `0.1`); (4) a **diagnostic, not a check**: the draft's offset generator exactly as its model wrote it, to show whether the draft's computed figures can be reproduced and what the engine says about them.
- **The checks** parse each response and compare every item with a recomputation in BigInt rationals written in the script from the rules of `docs/proposals/contract-0.3.md` (2.3 to 2.6), with no engine or contract code: `kind`, `version`, the exact key sets, item order, and for `locate` the point, `nearestTick` and `residual` of each time (the nearest tick is the least distance over every tick of the bars around the time, the later tick on a tie; the residual is time − tick in frames), for `offset` the target (from + amount × W frames, re-expressed as a coordinate). Before the call it asserts every input is valid (fractions below 1, bars within 1,010,000, every offset target at or after the origin, request within the byte cap). The first miss stops the case with its path and the script exits 1. The warm call must return the cold call's text byte for byte. The script prints how many times in the `locate` batch are themselves ticks, exact ties and cross-bar neighbours, so what the batch exercises is visible (this batch has no exact ties and no cross-bar neighbour; those rules are covered by the engine's tests and fixtures, not by this batch).
- **Measured** (per case): request and response bytes, the response in UTF-16 code units against the viewer worker's cap of 8,388,608 (a constraint for any future viewer integration of these operations; the viewer is not changed here), WebAssembly linear memory before, after the cold call and after one warm call (it never shrinks, so the last is the peak), the Node resident set size as a separate figure (its peak includes the script's own generation, parse and recomputation), and one cold and one warm call time with no verdict.
- **Computed and inferred figures are separate tables** after the cases: the draft's computed sizes (marked computed; the 10,000-item `offset` output of 11,315,577 bytes is a theoretical bound that no request reaches), the memory inferred from the one measured 0.2 ratio of 6.05 times the response bytes (marked inferred), and a comparison with one line per figure. The computed response sizes count the trailing newline of the command line tool, so a measured bridge response is 1 byte shorter.
- **Finding worth knowing before reading the offset figures.** The draft's model built its `offset` batch with a `from` fraction of `(1 + i mod 6)/5` for even items, which is 1 for one even item in three (1,158 of its 6,951 items), and a fraction of 1 is not a valid coordinate: the engine refuses that batch at `items[4].from.fraction` (`allowed-range`). The draft's computed sizes are reproduced exactly by this script's recomputation for those items, so the figure is right for that batch and the batch is not a valid request. This script's valid batch uses `(1 + i mod 4)/5` there and finds the same item count and request size, with a different response size.
- **The hang guard** is `hang-guard.mjs` with `--max-minutes` (default 10), held by the parent process, which starts each case as a child and kills it at the limit (exit 3, never a pass). Exit codes: 0 every check passed, 1 a check missed, 2 usage, 3 stopped by the guard. The last line is `RESULT-JSON {...}` (a single line). Record the commit and the state of `crates/` beside any figure; the script prints both, and the `.wasm` does not record its own commit.
- **Not covered:** any browser, the viewer worker, the command line tool's timing (a release build is needed for that, with its commit recorded), and exact ties or cross-bar neighbours at batch scale.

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
| `window-latency.mjs` | The window-latency script: workloads a, b, c, worker startup, memory (section 3a); also U6's re-run beside the B5 figures (section 5b) |
| `frame-rate.mjs` | The frame-rate script: the four workloads and U1's baseline (section 3b); workloads 5 and 6 of U6 (section 5b) |
| `keyboard-latency.mjs` | The keyboard-latency script of U6: key to frame on loaded data and the five phases of a press that waits for a window (section 5b) |
| `viewer-driver.mjs` | What the scripts above share: opening the measurement build, rows, marks, memory reads, the injection counter, the skip link |
| `browser-checks.mjs` | The browser checks |
| `batch-wasm.mjs` | The 10,000-point `reexpress` (eight rates) and `resolve` batches through the compiled bridge in Node, checked point by point against a BigInt recomputation (section 7) |
| `batch-wasm-0-3.mjs` | The 10,000-time `locate` batch, the largest valid `offset` batch under the byte cap and the one-item-over refusal through the compiled bridge in Node, checked item by item against a BigInt recomputation (section 8) |
| `cdp.mjs`, `bidi.mjs`, `browsers.mjs` | The Chrome and Firefox drivers and the choice between them; `cdp.mjs` also attaches to the page's dedicated workers so their requests and console output are seen |
