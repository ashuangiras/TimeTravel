// The window-latency script (NFR3.2, NFR3.3, NFR3.4, NFR3.7, PD "How each figure is
// measured"). Run from the repository root after bash scripts/check.sh has built
// dist/viewer-measure:
//
//   node measure/window-latency.mjs                       the full counts of NFR3.2
//   node measure/window-latency.mjs --quick               a few runs of each, to prove the script works
//   node measure/window-latency.mjs --only a,b,c,startup,memory
//   node measure/window-latency.mjs --native              also run the native baseline (kept apart)
//   options: --runs-a N --warmup-a N --runs-bc N --warmup-bc N --startup-runs N --memory-runs N
//            --dist dist/viewer-measure
//
// It serves the MEASUREMENT build of the viewer on 127.0.0.1 (a free port, for the
// length of the run), opens it in headless Chrome and drives it with real mouse
// events and the measurement hook. For each workload it reports the warm p50 and
// p95 and the elapsed time of each stage, from the performance marks the build
// writes (the ten marks of PD "How each figure is measured"):
//
//   (a) the typical request: two bars, rows 2 to 6, 4/4, 48 kHz; the click on
//       Update grid. 200 runs after 20 warm-ups.
//   (b) a full-budget window: rows 2 to 6, a 1,000-bar range, the request for bars
//       442 to 560 (119 bars, 9,996 estimated positions), triggered by setting the
//       view to bars 500 and 501 with the measurement hook once the first window
//       (bars 1 to 119) is loaded. Before every run the cache is reset by choosing
//       Update grid again (a new epoch drops every tile) and waiting for its first
//       window. 50 runs after 5.
//   (c) the first window of the 1,000-bar view: the click on Update grid (bars 1 to
//       119). 50 runs after 5.
//
// Stages (milliseconds, each from the marks):
//   bridge call as one whole   tt:response-received - tt:request-sent (the message
//                              copies in and out and the engine call, one combined
//                              duration: they cannot be separated)
//   inside-worker call         the worker's own `engineMs` around the engine call
//   parse, apply, draw         tt:parsed - tt:response-received, tt:applied - tt:parsed,
//                              tt:first-draw - tt:applied
//   to first visible ticks     from the triggering event to tt:first-draw
//   idle window wait           tt:request-wanted to tt:applied (workload b)
//
// The NATIVE engine time is a separate baseline (the native timing program, cases a,
// h and i of measure/cases.txt) and is NEVER subtracted from a browser figure: a
// transfer time is not derived, and where phases cannot be separated one combined
// duration is reported. A run counts only if its response has the bytes and the
// position count of the first run; runs that differ are listed and not counted.
// Worker startup (tt:worker-created to tt:worker-ready, cold page loads) is reported
// apart from the warm figures. With --only memory, the memory reads of NFR3.7 are
// taken for the full-budget window and a full cache.
//
// The server is the measure server with isolated: false, so Chrome's clock is its
// coarser one; the smallest step seen is printed with the figures. Nothing here is
// a gate and the script always exits 0 for a missed target. It writes nothing but
// what it prints (scratch files of the browser go under target/measure-scratch/).
//
// Bolt 6 (NFR3.1, NFR4.4): this is also the re-run of U5's windows (b) and (c) and its time to
// first visible ticks on the U6 build, with the same method. It reads
// window.__ttInject.count() at the start and the end of every workload (and at the end of the
// script) and stops with an error unless every reading is zero: it never arms an injection.
// At the end it prints the figures in the rows of the B5 evidence
// (docs/checkpoints/b5-u5-viewer-session-and-timeline.md) beside the B5 values.

import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { join, resolve } from "node:path";

import { launchBrowser } from "./browsers.mjs";
import { sleep } from "./cdp.mjs";
import {
  BAR_FRAMES,
  INIT_SCRIPT,
  LABEL,
  clockStep,
  describeRun,
  fixed,
  machineText,
  mebibytes,
  openViewer,
  pageNow,
  percentile,
  q,
  readMarks,
  requireNoInjection,
  setField,
  settle,
  treeRss,
  updateGrid,
} from "./viewer-driver.mjs";
import { renderReport } from "./report.js";
import { repositoryRoot, startServer } from "./serve.mjs";

function parseArguments(argv) {
  const options = {
    dist: join(repositoryRoot, "dist", "viewer-measure"),
    runsA: 200,
    warmupA: 20,
    runsBC: 50,
    warmupBC: 5,
    startupRuns: 10,
    memoryRuns: 5,
    only: null,
    native: false,
  };
  const number = (name, value) => {
    const parsed = Number.parseInt(value, 10);
    if (!Number.isInteger(parsed) || parsed < 1) throw new Error(`${name} must be a positive whole number`);
    return parsed;
  };
  for (let index = 0; index < argv.length; index += 1) {
    const name = argv[index];
    if (name === "--quick") Object.assign(options, { runsA: 12, warmupA: 3, runsBC: 5, warmupBC: 2, startupRuns: 3, memoryRuns: 1 });
    else if (name === "--runs-a") options.runsA = number(name, argv[++index]);
    else if (name === "--warmup-a") options.warmupA = number(name, argv[++index]);
    else if (name === "--runs-bc") options.runsBC = number(name, argv[++index]);
    else if (name === "--warmup-bc") options.warmupBC = number(name, argv[++index]);
    else if (name === "--startup-runs") options.startupRuns = number(name, argv[++index]);
    else if (name === "--memory-runs") options.memoryRuns = number(name, argv[++index]);
    else if (name === "--dist") options.dist = resolve(argv[++index]);
    else if (name === "--only") options.only = argv[++index].split(",");
    else if (name === "--native") options.native = true;
    else if (name === "--browser") {
      if (argv[++index] !== "chrome") throw new Error("the window-latency script measures in Chrome only (the marks and worker sessions need the DevTools protocol)");
    } else throw new Error(`unknown argument ${name}`);
  }
  return options;
}

const options = parseArguments(process.argv.slice(2));
if (!existsSync(join(options.dist, "index.html"))) {
  process.stderr.write(
    `window-latency: ${options.dist} is missing. Run: bash scripts/check.sh, or build the measurement variant:\n  trunk build --release --offline --locked --features measure --dist dist/viewer-measure --html-output index.html crates/timetravel-viewer/index-measure.html\n`,
  );
  process.exit(1);
}
const wants = (name) => options.only === null || options.only.includes(name);

// ---------------------------------------------------------------------------
// One run, read from the marks
// ---------------------------------------------------------------------------

/** Waits until the viewer has drawn after its last response was applied, nothing wanted any more. */
async function waitForRun(page, since, { timeout = 60000 } = {}) {
  const deadline = Date.now() + timeout;
  for (;;) {
    const marks = await readMarks(page, since);
    const applied = marks.filter((mark) => mark.name === "tt:applied");
    const done = applied.findLast((mark) => mark.detail.outstanding === false);
    if (done && marks.some((mark) => mark.name === "tt:first-draw" && mark.at >= done.at)) return marks;
    if (Date.now() > deadline) {
      const status = await page.evaluate(`${q("status-line")}?.textContent ?? null`);
      throw new Error(`timed out waiting for the window to be applied and drawn; status "${status}"; marks since the run began: ${JSON.stringify(marks.map((mark) => `${mark.name}${mark.detail?.kind ? `:${mark.detail.kind}` : ""}${mark.detail?.outstanding === undefined ? "" : `:outstanding=${mark.detail.outstanding}`}`))}`);
    }
    await sleep(20);
  }
}

/** The stages of the first response of `kind` among the marks of one run. */
function analyse(marks, kind, trigger) {
  const received = marks.find((mark) => mark.name === "tt:response-received" && mark.detail.kind === kind);
  if (!received) throw new Error(`no ${kind} response among the marks: ${JSON.stringify(marks.map((mark) => `${mark.name}:${mark.detail?.kind ?? ""}`))}`);
  const id = received.detail.id;
  const sent = marks.filter((mark) => mark.name === "tt:request-sent" && mark.at <= received.at).at(-1);
  const wanted = marks.find((mark) => mark.name === "tt:request-wanted" && mark.at <= received.at);
  const parsed = marks.find((mark) => mark.name === "tt:parsed" && mark.detail.id === id);
  const applied = marks.find((mark) => mark.name === "tt:applied" && mark.detail.id === id);
  const firstDraw = marks.find((mark) => mark.name === "tt:first-draw" && applied && mark.at >= applied.at);
  const drawStart = marks.find((mark) => mark.name === "tt:draw-start" && applied && mark.at >= applied.at);
  const drawEnd = marks.find((mark) => mark.name === "tt:draw-end" && drawStart && mark.at >= drawStart.at);
  if (!sent || !parsed || !applied || !firstDraw) throw new Error(`incomplete marks for request ${id}`);
  return {
    bytes: received.detail.bytes,
    positions: parsed.detail.positions,
    bridgeCall: received.at - sent.at,
    engineMs: typeof received.detail.engineMs === "number" ? received.detail.engineMs : null,
    parse: parsed.at - received.at,
    apply: applied.at - parsed.at,
    draw: firstDraw.at - applied.at,
    drawDuration: drawStart && drawEnd ? drawEnd.at - drawStart.at : null,
    toFirstTicks: firstDraw.at - trigger.at,
    triggerToApplied: applied.at - trigger.at,
    idleWait: wanted ? applied.at - wanted.at : null,
    gridUpdated: trigger.gridUpdatedAt === null ? null : trigger.gridUpdatedAt - trigger.at,
    requests: marks.filter((mark) => mark.name === "tt:request-sent").length,
  };
}

const readTrigger = (page) => page.evaluate("({ at: window.__ttTriggerAt, gridUpdatedAt: window.__ttGridUpdatedAt })");

/** Runs one workload `warmup + runs` times and returns the counted runs and the discarded ones. */
async function workload(page, { warmup, runs, prepare, trigger, kind }) {
  const counted = [];
  const discarded = [];
  let expected = null;
  for (let run = 0; run < warmup + runs; run += 1) {
    await prepare();
    const since = await pageNow(page);
    await trigger();
    const marks = await waitForRun(page, since);
    await sleep(60);
    const stages = analyse(marks, kind, await readTrigger(page));
    if (run < warmup) continue;
    expected ??= { bytes: stages.bytes, positions: stages.positions };
    if (stages.bytes === expected.bytes && stages.positions === expected.positions) counted.push(stages);
    else discarded.push(stages);
  }
  return { counted, discarded, expected };
}

// ---------------------------------------------------------------------------
// The report of a workload
// ---------------------------------------------------------------------------

const STAGES = [
  ["bridge call as one whole (worker round trip)", "bridgeCall"],
  ["inside-worker call (engineMs)", "engineMs"],
  ["parse (page)", "parse"],
  ["apply (page)", "apply"],
  ["draw after apply (to the first draw)", "draw"],
  ["one draw (tt:draw-start to tt:draw-end)", "drawDuration"],
  ["trigger to first visible ticks", "toFirstTicks"],
  ["trigger to applied", "triggerToApplied"],
  ["idle window wait (request-wanted to applied)", "idleWait"],
  ['trigger to "Grid updated."', "gridUpdated"],
];

function stageTable(result) {
  const lines = ["  Stage (ms)                                      p50        p95        runs"];
  for (const [label, key] of STAGES) {
    const values = result.counted.map((run) => run[key]).filter((value) => typeof value === "number");
    if (values.length === 0) continue;
    lines.push(`  ${label.padEnd(46)}  ${fixed(percentile(values, 50)).padStart(8)}   ${fixed(percentile(values, 95)).padStart(8)}   ${values.length}`);
  }
  return lines.join("\n");
}

function printWorkload({ title, measured, request, runsText, result, startupMs, browser, step, notes, targetRow, injection }) {
  const callValues = result.counted.map((run) => run.bridgeCall);
  process.stdout.write(
    `${renderReport({
      measured,
      request,
      caseRow: title,
      responseRow: `${result.expected.bytes} bytes (UTF-8) and ${result.expected.positions} positions in every counted run; ${result.discarded.length} run(s) discarded for a different response`,
      machine: machineText(),
      browser,
      build: "viewer measurement build (--features measure, release, dist/viewer-measure), the engine in a module Web Worker",
      clock: `performance.now() in the page, smallest step seen ${(step * 1000).toFixed(1)} microseconds (not cross-origin isolated, Chrome's coarser clock)`,
      runs: runsText,
      startup: startupMs,
      p50: percentile(callValues, 50),
      p95: percentile(callValues, 95),
      frameRows: null,
      fps: null,
      fpsRule: "",
      targetRow,
      notes: [
        "p50 and p95 above are the bridge call as one whole (the worker round trip); every stage follows below; the native engine time is a separate baseline and is never subtracted from them",
        "Start-up is the worker startup (tt:worker-created to tt:worker-ready, a cold page load), reported apart from the warm figures",
        `__ttInject.count() read ${injection[0]} at the start and ${injection[1]} at the end of this workload (zero: the measurement build's injection was neither armed nor fired; this script never arms it)`,
        ...notes,
      ],
    })}\n${stageTable(result)}\n\n`,
  );
}

const nativeNote = (letter) => `native baseline (kept apart): cargo run --release -p timetravel-measure -- --case ${letter} (or run with --native)`;

// ---------------------------------------------------------------------------
// The U5 re-run beside the B5 baseline (Bolt 6, NFR3.1)
// ---------------------------------------------------------------------------

/**
 * The B5 figures of docs/checkpoints/b5-u5-viewer-session-and-timeline.md ("Measured"),
 * taken at commit b195010 before the review fixes, in headless Chrome. The reviewer did not
 * reproduce them. They are quoted so this run reads directly beside them; they are not
 * limits, and nothing here is judged against them.
 */
const B5 = {
  typical: "15.8 / 16.4 ms",
  full: "9.8 / 10.4 ms",
  fullBytes: 1554942,
  first: "18.2 / 19.1 ms",
  firstBytes: 1531700,
  ticksP95: "33.1, 50.4, 34.6 ms",
  startup: "54.4 / 81.6 ms",
};

function comparisonWithB5(summary, startupList) {
  const figure = (result, key, percent) => (result ? percentile(result.counted.map((run) => run[key]).filter((value) => typeof value === "number"), percent) : null);
  const pair = (result, key) => (result ? `${fixed(figure(result, key, 50), 1)} / ${fixed(figure(result, key, 95), 1)} ms` : "not run");
  const bytes = (result) => (result ? `${result.expected.bytes} bytes` : "not run");
  const ticks = ["a", "b", "c"].map((name) => (summary[name] ? fixed(figure(summary[name], "toFirstTicks", 95), 1) : "not run")).join(", ");
  const rows = [
    ["Typical request (a), worker round trip p50 / p95", B5.typical, pair(summary.a, "bridgeCall")],
    [`Full-budget window (b), 119 bars, round trip p50 / p95 (B5 ${B5.fullBytes} bytes; this run ${bytes(summary.b)})`, B5.full, pair(summary.b, "bridgeCall")],
    [`First window of the 1,000-bar view (c), round trip p50 / p95 (B5 ${B5.firstBytes} bytes; this run ${bytes(summary.c)})`, B5.first, pair(summary.c, "bridgeCall")],
    ["Trigger to first visible ticks p95: typical (a), full-budget (b), 1,000-bar (c)", B5.ticksP95, `${ticks} ms`],
    [`Worker startup p50 / p95 (${startupList ? `${startupList.length} cold loads` : "not run"})`, B5.startup, startupList ? `${fixed(percentile(startupList, 50), 1)} / ${fixed(percentile(startupList, 95), 1)} ms` : "not run"],
  ];
  const counted = ["a", "b", "c"].map((name) => (summary[name] ? `(${name}) ${summary[name].counted.length} counted` : `(${name}) not run`)).join(", ");
  return [
    "Beside the B5 baseline (docs/checkpoints/b5-u5-viewer-session-and-timeline.md, section Measured): the U6 build, the same method of this script.",
    "The B5 figures were taken at commit b195010, before B5's review fixes, in headless Chrome, and the reviewer did not reproduce them; this run is a headless-Chrome measurement the reviewer did not reproduce either. No figure is a gate and none is judged here; the native baselines stay apart and are never subtracted.",
    `Runs this time: ${counted}.`,
    ...rows.map(([name, before, now]) => `  ${name}\n      B5: ${before}    this run: ${now}`),
  ].join("\n");
}

// ---------------------------------------------------------------------------
// Worker startup, memory, native baseline
// ---------------------------------------------------------------------------

async function startupFigures(page, url, runs) {
  const figures = [];
  for (let run = 0; run < runs; run += 1) {
    await openViewer(page, url);
    const marks = await readMarks(page, 0);
    const created = marks.find((mark) => mark.name === "tt:worker-created");
    const ready = marks.find((mark) => mark.name === "tt:worker-ready");
    if (!created || !ready) throw new Error("the worker marks are missing");
    figures.push(ready.at - created.at);
  }
  return figures;
}

const memoryRead = (page) => page.evaluate("window.__ttMeasure.memory()");

/** NFR3.7: the full-budget window, then a full cache (eight windows, then a click that selects a tick). */
async function memoryFigures(page, url, runs) {
  const rows = [];
  for (let run = 1; run <= runs; run += 1) {
    const idle = await treeRss(page.child.pid);
    let peak = idle;
    let sampling = true;
    const sampler = (async () => {
      while (sampling) {
        peak = Math.max(peak, await treeRss(page.child.pid));
        await sleep(150);
      }
    })();
    await openViewer(page, url);
    await setField(page, "settings-bars-input", "1000");
    await updateGrid(page);
    // The full-budget window.
    const since = await pageNow(page);
    await page.evaluate(`window.__ttMeasure.setView(${499 * BAR_FRAMES}, ${2 * BAR_FRAMES})`);
    await waitForRun(page, since);
    await sleep(100);
    const fullBudget = await memoryRead(page);
    // A full cache, built from the first window again: the view goes back to the whole range
    // and Update grid drops every tile (a new epoch); then seven more windows are loaded by
    // setting the view to bars 240, 360, 480, 600, 720, 840 and 960 in turn (a view a held
    // window already covers asks for nothing, so the tile count read below is what was built).
    await page.evaluate(`window.__ttMeasure.setView(0, ${1000 * BAR_FRAMES})`);
    await settle(page);
    await updateGrid(page);
    for (const bar of [240, 360, 480, 600, 720, 840, 960]) {
      const before = await pageNow(page);
      await page.evaluate(`window.__ttMeasure.setView(${(bar - 1) * BAR_FRAMES}, ${2 * BAR_FRAMES})`);
      await sleep(300);
      const marks = await readMarks(page, before);
      if (marks.some((mark) => mark.name === "tt:request-wanted")) await waitForRun(page, before);
    }
    // A click that selects a tick in the last view: the view starts at the origin of bar 960
    // (frame 0 of that bar is a tick of every row), so a click on the first row at the left
    // edge of the track selects it.
    const canvas = await page.centreOf("timeline-canvas");
    await page.clickAt(canvas.rect.x + LABEL + 1, canvas.rect.y + 56 + 18);
    await sleep(600);
    await settle(page);
    const fullCache = await memoryRead(page);
    sampling = false;
    await sampler;
    peak = Math.max(peak, await treeRss(page.child.pid));
    rows.push({ run, fullBudget, fullCache, idle, peak });
  }
  return rows;
}

function nativeBaseline() {
  const binary = join(repositoryRoot, "target", "release", "timetravel-measure");
  if (!existsSync(binary)) return "native baseline not run: build it first with cargo build --release -p timetravel-measure";
  const commit = spawnSync("git", ["rev-parse", "--short", "HEAD"], { cwd: repositoryRoot, encoding: "utf8" }).stdout.trim();
  const lines = [`Native baseline (kept apart; release binary, the checkout is at commit ${commit}; never subtracted from a browser figure; rebuild in release mode before taking figures)`];
  for (const letter of ["a", "h", "i"]) {
    const run = spawnSync(binary, ["--case", letter], { cwd: repositoryRoot, encoding: "utf8" });
    const keep = run.stdout.split("\n").filter((line) => /^(Case|Response|Runs|p50|p95):/.test(line));
    lines.push(...keep.map((line) => `  ${line}`));
  }
  return lines.join("\n");
}

// ---------------------------------------------------------------------------
// Run
// ---------------------------------------------------------------------------

const { server, url } = await startServer({ mounts: [["/", options.dist]], isolated: false });
const page = await launchBrowser("chrome", "window-latency");
try {
  await page.addInitScript(INIT_SCRIPT);
  const layout = await openViewer(page, url);
  const browser = await describeRun(page, layout);
  const step = await clockStep(page);
  process.stdout.write(`Window latency, ${browser}\nClock step ${(step * 1000).toFixed(1)} microseconds. Machine: ${machineText()}\n\n`);

  let startupMs = null;
  let startupList = null;
  // The figures the B5 evidence reports, kept for the comparison table at the end.
  const summary = {};
  const injectionCheck = async (when) => requireNoInjection(page, when);
  if (wants("startup") || wants("a") || wants("b") || wants("c")) {
    const figures = await startupFigures(page, url, options.startupRuns);
    startupList = figures;
    startupMs = percentile(figures, 50);
    process.stdout.write(
      `Worker startup, apart from the warm figures (tt:worker-created to tt:worker-ready, ${figures.length} cold page loads): p50 ${fixed(percentile(figures, 50), 1)} ms, p95 ${fixed(percentile(figures, 95), 1)} ms, min ${fixed(Math.min(...figures), 1)} ms, max ${fixed(Math.max(...figures), 1)} ms (the module download, the worker script load and WebAssembly instantiation; nothing is cached, the server sends no-cache headers)\n\n`,
    );
  }

  if (wants("a")) {
    await openViewer(page, url);
    const injectionA = [await injectionCheck("at the start of workload (a)")];
    const result = await workload(page, {
      warmup: options.warmupA,
      runs: options.runsA,
      kind: "update",
      prepare: async () => {
        await sleep(40);
      },
      trigger: async () => {
        await page.click("update-grid-button");
      },
    });
    injectionA.push(await injectionCheck("at the end of workload (a)"));
    summary.a = result;
    const p95 = percentile(result.counted.map((run) => run.bridgeCall), 95);
    printWorkload({
      injection: injectionA,
      title: "(a) the typical request: two bars, rows 2 to 6, 4/4 grouped 1+1+1+1, 120 quarter-note BPM, 48 kHz",
      measured: "the viewer's Update grid for the typical request: the worker round trip, the parse, apply and first draw of its window",
      request: "default settings, Update grid (bars 1 to 2, divisions 2 to 6)",
      runsText: `${result.counted.length} counted runs after ${options.warmupA} warm-ups (200 after 20 at the full count)`,
      result,
      startupMs,
      browser,
      step,
      targetRow: `Beside the 50 ms line (NFR3.1): worker round trip p95 ${fixed(p95)} ms against 50 ms; reported, not judged. The target stays on the native library and the initialized bridge; ${nativeNote("a")}`,
      notes: ["the page's own 'Grid updated.' time is in the stage table"],
    });
  }

  if (wants("b")) {
    await openViewer(page, url);
    await setField(page, "settings-bars-input", "1000");
    const injectionB = [await injectionCheck("at the start of workload (b)")];
    const result = await workload(page, {
      warmup: options.warmupBC,
      runs: options.runsBC,
      kind: "window",
      prepare: async () => {
        // Reset the cache. Update grid again drops every tile (a new epoch), but an identical
        // request keeps the view (FD U3), so the view goes back to the whole range first;
        // then wait for Update's first window (bars 1 to 119).
        await page.evaluate(`window.__ttMeasure.setView(0, ${1000 * BAR_FRAMES})`);
        await settle(page);
        await updateGrid(page);
        await sleep(60);
      },
      trigger: async () => {
        await page.evaluate(`(() => { window.__ttTriggerAt = performance.now(); window.__ttGridUpdatedAt = null; window.__ttMeasure.setView(${499 * BAR_FRAMES}, ${2 * BAR_FRAMES}); })()`);
      },
    });
    injectionB.push(await injectionCheck("at the end of workload (b)"));
    summary.b = result;
    printWorkload({
      injection: injectionB,
      title: "(b) a full-budget window: rows 2 to 6, 4/4, 48 kHz, a 1,000-bar range, bars 442 to 560 (119 bars, 9,996 estimated positions)",
      measured: "the viewer's window fetch: the worker round trip, the parse, apply and first draw of a full-budget window, triggered by setting the view to bars 500 and 501 with the measurement hook",
      request: "startBar 442, barCount 119, divisions 2 to 6 (the request of measure/case-h-window-119-bars-rows-2-6.json)",
      runsText: `${result.counted.length} counted runs after ${options.warmupBC} warm-ups (50 after 5 at the full count); the cache was reset by Update grid before every run`,
      result,
      startupMs,
      browser,
      step,
      targetRow: `50 ms (NFR3.1) applies to the typical request only; no target is set for this window (NFR3.4): the figures here propose a provisional window target at the checkpoint; ${nativeNote("h")}`,
      notes: ["the response bytes equal the native case h's response bytes when the request is the same"],
    });
  }

  if (wants("c")) {
    await openViewer(page, url);
    await setField(page, "settings-bars-input", "1000");
    const injectionC = [await injectionCheck("at the start of workload (c)")];
    const result = await workload(page, {
      warmup: options.warmupBC,
      runs: options.runsBC,
      kind: "update",
      prepare: async () => {
        await sleep(40);
      },
      trigger: async () => {
        await page.click("update-grid-button");
      },
    });
    injectionC.push(await injectionCheck("at the end of workload (c)"));
    summary.c = result;
    printWorkload({
      injection: injectionC,
      title: "(c) the first window of the 1,000-bar view: the click on Update grid (bars 1 to 119)",
      measured: "the viewer's Update grid for the 1,000-bar range: the worker round trip, the parse, apply and first draw of its first window; every row is a density band at Fit, so no tick is drawn",
      request: "bars to show 1,000, divisions 2 to 6; the window is bars 1 to 119 (the request of measure/case-i-first-window-1000-bar-view.json)",
      runsText: `${result.counted.length} counted runs after ${options.warmupBC} warm-ups (50 after 5 at the full count)`,
      result,
      startupMs,
      browser,
      step,
      targetRow: `50 ms (NFR3.1) applies to the typical request only; no target is set for this window (NFR3.4); ${nativeNote("i")}`,
      notes: ["the end point for ticks first visible is the first frame after the grid is applied (tt:first-draw); the time at which 'Grid updated.' appeared is reported beside it"],
    });
  }

  if (wants("memory")) {
    const rows = await memoryFigures(page, url, options.memoryRuns);
    process.stdout.write("Memory (NFR3.7): the viewer module and the bridge module are WebAssembly linear memory, read by __ttMeasure.memory() (the bridge's from inside the worker); whole-browser memory is the resident set size of the process tree read by ps. Side by side, never summed.\n");
    for (const row of rows) {
      process.stdout.write(
        `  run ${row.run}: full-budget window: viewer ${mebibytes(row.fullBudget.viewerLinearBytes)}, bridge ${mebibytes(row.fullBudget.bridgeLinearBytes)}, tiles ${row.fullBudget.tileCount} (pinned ${row.fullBudget.pinned}); full cache: viewer ${mebibytes(row.fullCache.viewerLinearBytes)}, bridge ${mebibytes(row.fullCache.bridgeLinearBytes)}, tiles ${row.fullCache.tileCount} (pinned ${row.fullCache.pinned}); whole browser: ${mebibytes(row.idle)} before the page, peak ${mebibytes(row.peak)}\n`,
      );
    }
    process.stdout.write("\n");
  }

  if (options.native) process.stdout.write(`${nativeBaseline()}\n\n`);
  process.stdout.write(`${comparisonWithB5(summary, startupList)}\n\n`);
  const injectionEnd = await injectionCheck("at the end of the script");
  process.stdout.write(`__ttInject.count() read ${injectionEnd} on the last page at the end of the script (every workload above read zero at its start and its end).\n`);
  const problems = page.console.filter((entry) => entry.level === "error" || entry.level === "warning");
  if (problems.length > 0) process.stderr.write(`window-latency: the console held ${JSON.stringify(problems)}\n`);
} finally {
  await page.close();
  server.close();
}
