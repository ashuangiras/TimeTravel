// The Chrome checks of the recorded-response build (Bolt 8, unit U7; functional
// spec V1, V2, V4, scenarios 1 to 16; performance design P4; security design S3,
// S6, S7; NFR6.1 to NFR6.3, NFR9.1, NFR10.3, NFR10.8).
//
//   node measure/recorded-checks.mjs [--shipped-dir dist/viewer] [--recorded-dir dist/viewer-recorded]
//                                    [--test-dir dist/viewer-recorded-test] [--max-minutes 20] [--only ID,ID]
//
// It lists PASS, FAIL or "not run" for every check, as browser-checks.mjs does.
// Exit status: 0 every check passed; 1 a check failed; 2 a usage error; 3 not run
// (no Chrome, Node older than 22, or a check that could not observe what it
// claims), which is never a pass. A hang guard (--max-minutes, default 20) stops
// the run with status 3, and every wait inside a check has its own limit.
//
// The folders it reads (built by scripts/check-recorded.sh):
//   --shipped-dir   dist/viewer, the shipped viewer (the live side of V2)
//   --recorded-dir  dist/viewer-recorded, the plain recorded build: `/` is live,
//                   `/?recorded` is recorded
//   --test-dir      dist/viewer-recorded-test, the same build with the generated
//                   responses of the multi-fixture walkthrough (V4) and the
//                   measurement hook window.__ttMeasure.setView, which sets the
//                   exact view the walkthrough needs (the recorded build has no
//                   other way to reach bars 500 and 501 exactly)
//   TT_RECORDED_BROKEN_DIR (default dist/viewer-recorded-broken), a variant whose
//                   fixtures cannot make a set (a duplicate name), for the M5 state
//
// THE CHECKS
//   R1  scenario 1, V1: `/?recorded` opens with banner B1, no source line, and no
//       worker, loader or engine module requested; console empty; the seven
//       storage surfaces of a page with no worker are empty
//   R2  scenario 2, V1: Update grid hits two-bar-divisions-2-6: banner B2, "Grid
//       updated.", still no engine
//   R3  V2, scenario 3, AC6.3.2: the same actions on the shipped viewer and on the
//       recorded build give the same inspector values for frames 4,000 and 4,800
//       (by click and by keyboard), with the pin fixture a hit (no alert) and the
//       source line the only difference
//   R4  scenarios 4 and 5: a settings change with no fixture, and a tempo typed
//       as 120.0, keep the previous grid, the banner and the source line, raise
//       the one alert, write the exact request on the console, and start no engine
//   R5  scenario 6: a first Update that misses says "Grid not computed", banner B1
//   R6  scenario 10: a pin miss keeps the selection and its source line, one alert
//       once, one console line with the pin request
//   R7  scenario 11: a row that needs a fetch and has no fixture is not added
//   R8  banner words in every state, not a live region, plain text, contrast (P4)
//   R9  scenario 14: the plain address of the recorded build is live (worker and
//       engine requested, no banner, the grid arrives)
//   R10 the plain address with a deliberately late loader: Update grid pressed at
//       once still gets its grid, and no failed start is said
//   R11 the plain address with a loader that answers HTTP 500: the existing
//       failed-start message and no hang
//   R12 scenario 16, S3: a set that cannot be built: alert, console.error, banner
//       B1, every Update a miss, no engine
//   R13 scenarios 8a to 8g, V4: the multi-fixture walkthrough on the test variant

import { createServer } from "node:http";
import { createReadStream, existsSync, statSync } from "node:fs";
import { extname, join, normalize, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

import { contrastHelperSource } from "./contrast.mjs";
import {
  decideConsole,
  describeStorageSurfaces,
  findChrome,
  inspectStorage,
  isExecutable,
  launchChrome,
  listFiles,
  readPageStorage,
  summarizeRequests,
} from "./delivery-smoke.mjs";
import { armHangGuard, parseMaxMinutes } from "./hang-guard.mjs";
import { repositoryRoot, startServer } from "./serve.mjs";
import { sleep } from "./cdp.mjs";

export const EXIT_PASSED = 0;
export const EXIT_FAILED = 1;
export const EXIT_USAGE = 2;
export const EXIT_NOT_RUN = 3;

// ---------------------------------------------------------------------------
// Pure decisions (tested without a browser)
// ---------------------------------------------------------------------------

/** The paths the recorded page must never request at `?recorded` (FS V1, security design S6). */
export const ABSENT_AT_RECORDED = [
  /^bridge\//,
  /^bridge-worker[^/]*\.js$/,
  /^bridge-loader[^/]*\.js$/,
  /^bridge-client-core\.js$/,
  /^recorded-loader\.js$/,
];

const pathOf = (url) => {
  try {
    return decodeURIComponent(new URL(url).pathname).replace(/^\//, "");
  } catch {
    return url;
  }
};

/** The requests that start or load the engine: a worker script, a loader, the client core, anything under bridge/, or any request of a worker. */
export function engineRequests(requests, _context) {
  return requests.filter((request) => request.source === "worker" || ABSENT_AT_RECORDED.some((pattern) => pattern.test(pathOf(request.url))));
}

/** V1: no worker script, no loader, no engine module, no worker session: { ok, problems }. */
export function decideNoEngine({ requests, workersSeen, origin }) {
  const problems = engineRequests(requests, { origin }).map((request) => `${request.source} request for the engine: ${request.url}`);
  if (workersSeen > 0) problems.push(`a worker session was attached (workers seen: ${workersSeen}); no worker is expected`);
  return { ok: problems.length === 0, problems };
}

const BANNER_EMPTY = "RECORDED RESPONSE MODE: no response shown yet (nothing is computed live; developer setting is on)";
const bannerFirst = (name) => `RECORDED RESPONSE: ${name} (not computed live; developer setting is on)`;

/**
 * The banner in words in every state (P4): `facts` is { lines, expected, role,
 * ariaLive, insideLiveRegion, textNodesOnly } and `expected` is { kind: "B1" | "B2" | "B3",
 * initial, alsoText }. Returns { ok, problems }.
 */
export function decideBanner({ lines, expected, role, ariaLive, insideLiveRegion, textNodesOnly }) {
  const problems = [];
  if (!Array.isArray(lines) || lines.length === 0) {
    problems.push("no banner is shown");
  } else {
    const wanted = expected.kind === "B1" ? [BANNER_EMPTY] : expected.kind === "B2" ? [bannerFirst(expected.initial)] : [bannerFirst(expected.initial), `Also from: ${expected.alsoText}`];
    if (JSON.stringify(lines) !== JSON.stringify(wanted)) problems.push(`the banner reads ${JSON.stringify(lines)}, not ${JSON.stringify(wanted)}`);
  }
  if (["alert", "status", "log"].includes(role)) problems.push(`the banner has the role "${role}": it would be announced, and it must not be a live region (B4)`);
  if (ariaLive !== null && ariaLive !== undefined) problems.push(`the banner has aria-live="${ariaLive}": it must not be announced (B4)`);
  if (insideLiveRegion) problems.push("the banner is inside a live region: a change of its text would be announced (B4)");
  if (!textNodesOnly) problems.push("the banner's lines are not plain text nodes (security design S1)");
  return { ok: problems.length === 0, problems };
}

/** I1: the inspector's first body line is the source line, or there is none: { ok, problems }. */
export function decideSourceLine({ heading, bodyLines, expectedName }) {
  const problems = [];
  if (heading !== "Selected tick") problems.push(`the inspector heading reads "${heading}", not "Selected tick" (AX-01)`);
  if (expectedName === null) {
    const stray = bodyLines.find((line) => line.startsWith("Source:"));
    if (stray !== undefined) problems.push(`a source line "${stray}" is shown although no source was captured (a line starting "Source:")`);
  } else if (bodyLines[0] !== `Source: recorded response ${expectedName}`) {
    problems.push(`the first body line reads ${JSON.stringify(bodyLines[0])}, not "Source: recorded response ${expectedName}"`);
  }
  return { ok: problems.length === 0, problems };
}

/** The contrast ratio of the banner against the 4.5:1 aim, as words (a design aim, never a gate). */
export function describeContrast(ratio) {
  return ratio >= 4.5 ? `${ratio.toFixed(2)}:1, meets the 4.5:1 aim` : `${ratio.toFixed(2)}:1, below the 4.5:1 aim (a design aim, not a gate)`;
}

const DEFAULT_ROWS = ["1/2 beat", "1/3 beat", "1/4 beat", "1/5 beat", "1/6 beat"];
const FAILED_START = "The engine could not start in the browser. Reload the page to try again.";

/** The plain address with a loader held back on purpose: the grid must arrive and no failed start is said. */
export function decideDelayedLoader({ status, error, rowLabels, elapsedMs, delayMs, loaderRequested }) {
  const problems = [];
  if (error.includes("could not start")) problems.push(`the page said "${error}" although the loader was only late`);
  if (status !== "Grid updated.") problems.push(`the status line says "${status}", not "Grid updated."`);
  if (JSON.stringify(rowLabels) !== JSON.stringify(DEFAULT_ROWS)) problems.push(`no default grid: the rows are ${JSON.stringify(rowLabels)}`);
  if (!loaderRequested) problems.push("the loader was never requested, so the check did not exercise the wait");
  if (elapsedMs < delayMs) problems.push(`the grid arrived after ${elapsedMs} ms, before the loader was released at ${delayMs} ms`);
  return { ok: problems.length === 0, problems };
}

/** The plain address with a loader that fails (HTTP 500): the existing failed-start message, and no hang. */
export function decideFailedLoader({ error, status, settled, gridShown }) {
  const problems = [];
  if (!settled) problems.push("the page hung: no answer within the limit");
  else if (!error.includes(FAILED_START)) problems.push(`the error line says ${JSON.stringify(error)}, not the existing failed-start message`);
  if (gridShown) problems.push(`a grid was shown (status "${status}") although the loader failed`);
  return { ok: problems.length === 0, problems };
}

/** The list of results and the exit status: { lines, passed, failed, notRun, exitCode }. */
export function summarizeResults(results) {
  const mark = { pass: "PASS", fail: "FAIL", "not-run": "not run" };
  const lines = results.map((result) => `${mark[result.status].padEnd(7)} ${result.id}  ${result.name}${result.detail ? `: ${result.detail}` : ""}`);
  const count = (status) => results.filter((result) => result.status === status).length;
  const [passed, failed, notRun] = [count("pass"), count("fail"), count("not-run")];
  let exitCode = EXIT_PASSED;
  if (failed > 0) exitCode = EXIT_FAILED;
  else if (notRun > 0 || passed === 0) exitCode = EXIT_NOT_RUN;
  return { lines, passed, failed, notRun, exitCode };
}

/** The arguments; an unknown argument or a bad value throws. */
export function parseArguments(argv) {
  const options = { shippedDir: "dist/viewer", recordedDir: "dist/viewer-recorded", testDir: "dist/viewer-recorded-test", maxMinutes: parseMaxMinutes(argv), only: null, help: false };
  for (let index = 0; index < argv.length; index += 1) {
    const argument = argv[index];
    if (argument === "--help" || argument === "-h") options.help = true;
    else if (["--shipped-dir", "--recorded-dir", "--test-dir", "--max-minutes", "--only"].includes(argument)) {
      if (index + 1 >= argv.length) throw new Error(`${argument} needs a value`);
      index += 1;
      if (argument === "--shipped-dir") options.shippedDir = argv[index];
      else if (argument === "--recorded-dir") options.recordedDir = argv[index];
      else if (argument === "--test-dir") options.testDir = argv[index];
      else if (argument === "--only") options.only = argv[index].split(",");
    } else throw new Error(`unknown argument: ${argument}`);
  }
  return options;
}

const TYPES = { ".html": "text/html; charset=utf-8", ".js": "text/javascript; charset=utf-8", ".css": "text/css; charset=utf-8", ".json": "application/json; charset=utf-8", ".wasm": "application/wasm" };

/**
 * A loopback server for the plain-address checks: it serves the folder `root`
 * on 127.0.0.1 and, for `/bridge-loader.js` only, either holds the answer back
 * for `delayMs` (`mode: "delay"`), answers HTTP 500 at once (`mode: "fail"`), or
 * serves it normally (`mode: "normal"`). Returns { url, port, log, close }; `log`
 * holds { path, status, heldMs } for every answered request.
 */
export async function startLoaderServer({ root, mode = "normal", delayMs = 0 }) {
  const base = resolve(root);
  const log = [];
  const timers = new Set();
  const serve = (response, path, status, started) => {
    const file = normalize(join(base, path === "/" ? "index.html" : path));
    if (!(file === base || file.startsWith(base + sep)) || !existsSync(file) || !statSync(file).isFile()) {
      log.push({ path, status: 404, heldMs: Date.now() - started });
      response.writeHead(404, { "Content-Type": "text/plain; charset=utf-8" });
      response.end("not found");
      return;
    }
    log.push({ path, status, heldMs: Date.now() - started });
    response.writeHead(status, { "Content-Type": TYPES[extname(file)] ?? "application/octet-stream", "Cache-Control": "no-store" });
    createReadStream(file).pipe(response);
  };
  const server = createServer((request, response) => {
    const started = Date.now();
    let path;
    try {
      path = decodeURIComponent(new URL(request.url ?? "/", "http://127.0.0.1").pathname);
    } catch {
      response.writeHead(400);
      response.end();
      return;
    }
    if (path === "/bridge-loader.js" && mode === "fail") {
      log.push({ path, status: 500, heldMs: 0 });
      response.writeHead(500, { "Content-Type": "text/plain; charset=utf-8", "Cache-Control": "no-store" });
      response.end("forced failure");
      return;
    }
    if (path === "/bridge-loader.js" && mode === "delay") {
      const timer = setTimeout(() => {
        timers.delete(timer);
        serve(response, path, 200, started);
      }, delayMs);
      timers.add(timer);
      return;
    }
    serve(response, path, 200, started);
  });
  await new Promise((done, fail) => {
    server.once("error", fail);
    server.listen(0, "127.0.0.1", done);
  });
  const { port } = server.address();
  return {
    url: `http://127.0.0.1:${port}/`,
    port,
    log,
    close: () =>
      new Promise((done) => {
        for (const timer of timers) clearTimeout(timer);
        timers.clear();
        server.close(() => done());
        server.closeAllConnections();
      }),
  };
}

// ---------------------------------------------------------------------------
// The Chrome run
// ---------------------------------------------------------------------------

const here = fileURLToPath(new URL(".", import.meta.url));
const out = (line) => process.stdout.write(`${line}\n`);

// The timeline's geometry, in CSS pixels (Layout::STANDARD in timetravel-viewer-core).
const LABEL = 150;
const RULER = 56;
const ROW = 36;
let TRACK = 720; // updated from the canvas's real width by open()

const Q9_ROWS = { "1/2": 0, "1/3": 1, "1/4": 2, "1/5": 3, "1/6": 4 };
const UPDATE_MISS = "No recorded response matches these settings. Recorded mode is still on; nothing was computed live. Choose settings that match a recording, or ask a developer.";
const CHECK_MISS = "No recorded response covers this check. Recorded mode is still on; nothing was computed live.";
const ROW_MISS = "No recorded response covers this row change. The previous rows are still shown. Recorded mode is still on; nothing was computed live.";
const CONSOLE_MISS = "TimeTravel recorded mode: no recorded response matches this request: ";

class Gap extends Error {}

const q = (id) => `document.querySelector('[data-testid="${id}"]')`;
const rAF2 = "new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)))";

function expect(condition, message) {
  if (!condition) throw new Error(message);
}

/** Runs one step with a limit, so nothing waits for ever. */
function limited(promise, ms, label) {
  let timer;
  const stop = new Promise((_, reject) => {
    timer = setTimeout(() => reject(new Error(`${label} did not finish within ${ms / 1000} s`)), ms);
  });
  return Promise.race([promise, stop]).finally(() => clearTimeout(timer));
}

function tools(page) {
  const t = {
    text: (id) => page.evaluate(`${q(id)}?.textContent ?? null`),
    reset() {
      page.console.length = 0;
      page.requests.length = 0;
      page.workers.clear();
      page.workersSeen = 0;
    },
    async open(url) {
      t.reset();
      await page.navigate(url);
      await page.waitFor(`${q("timeline-canvas")} !== null && ${q("status-line")} !== null`, { timeout: 30000, label: "the viewer to open" });
      await page.evaluate(rAF2);
      TRACK = (await page.evaluate(`Math.floor(${q("timeline-canvas")}.getBoundingClientRect().width)`)) - LABEL;
    },
    async setField(testId, value) {
      await page.evaluate(`(() => { const e = ${q(testId)}; e.focus(); e.select(); })()`);
      await page.type(value);
    },
    async updateGrid() {
      await page.click("update-grid-button");
      await page.waitFor(`${q("status-line")}.textContent === "Grid updated."`, { timeout: 30000, label: "Grid updated." });
      await sleep(80);
    },
    async pressUpdate() {
      await page.click("update-grid-button");
    },
    async zoomIn(times) {
      for (let press = 0; press < times; press += 1) {
        await page.click("zoom-in-button");
        await sleep(120);
        await page.evaluate(rAF2);
      }
    },
    alerts: () => page.evaluate(`[...document.querySelectorAll('[data-testid="error-text"]')].map((e) => e.textContent)`),
    async waitAlert(text, label) {
      await page.waitFor(`[...document.querySelectorAll('[data-testid="error-text"]')].some((e) => e.textContent.startsWith(${JSON.stringify(text.slice(0, 60))}))`, { timeout: 20000, label });
    },
    status: () => t.text("status-line"),
    rowLabels: () => page.evaluate(`[...document.querySelectorAll('[data-testid^="row-"]')].filter((e) => /^row-[0-9]+$/.test(e.getAttribute("data-testid"))).map((e) => e.querySelector(".row-label-text").textContent)`),
    active: () => page.evaluate(`document.activeElement?.getAttribute("data-testid") ?? null`),
    /** The banner's facts for decideBanner, or null lines when there is none. */
    banner: () =>
      page.evaluate(`(() => {
        const box = ${q("recorded-banner")};
        if (!box) return { lines: null, role: null, ariaLive: null, insideLiveRegion: false, textNodesOnly: true };
        const lines = [...box.querySelectorAll('[data-testid="recorded-banner-line"]')];
        return {
          lines: lines.map((e) => e.textContent), role: box.getAttribute("role"), ariaLive: box.getAttribute("aria-live"),
          insideLiveRegion: box.closest('[aria-live], [role="alert"], [role="status"], [role="log"]') !== null,
          textNodesOnly: lines.every((e) => [...e.childNodes].every((n) => n.nodeType === 3)),
        };
      })()`),
    /** The inspector's heading, its body lines (the source line first, then the values) and the values. */
    inspector: () =>
      page.evaluate(`(() => {
        const body = ${q("inspector-body")};
        const text = (id) => ${q("inspector-position")} && document.querySelector('[data-testid="' + id + '"]')?.textContent;
        return {
          heading: document.getElementById("inspector-heading").textContent,
          bodyLines: [...body.querySelectorAll('[data-testid="inspector-source"], dd')].map((e) => e.textContent),
          values: ["inspector-position", "inspector-exact-position", "inspector-elapsed", "inspector-frame", "inspector-shared-by"].map((id) => text(id) ?? null),
          hasValues: ${q("inspector-position")} !== null,
        };
      })()`),
    tickPoint(row, frame, origin = 0, span = 24000) {
      return { x: LABEL + ((frame - origin) / span) * TRACK, y: RULER + Q9_ROWS[row] * ROW + ROW / 2 };
    },
    async clickTick(row, frame, origin = 0, span = 24000) {
      const { x, y } = t.tickPoint(row, frame, origin, span);
      await page.clickCanvasAt("timeline-canvas", x, y);
      await sleep(300);
      await page.evaluate(rAF2);
    },
    async keyboardQ9() {
      await page.evaluate(`${q("skip-link")}.focus()`);
      await page.press("Enter");
      const frames = [];
      for (const keys of [["ArrowDown", "ArrowDown", "ArrowDown", "ArrowRight", "Enter"], ["ArrowDown", "ArrowRight", "Enter"]]) {
        for (const key of keys) await page.press(key);
        await sleep(300);
        frames.push(await t.inspector());
      }
      return frames;
    },
    infoLines: () => page.console.filter((entry) => entry.source === "console" && entry.level === "info").map((entry) => entry.text),
    missRequests: () =>
      t
        .infoLines()
        .filter((line) => line.startsWith(CONSOLE_MISS))
        .map((line) => JSON.parse(line.slice(CONSOLE_MISS.length))),
    async setView(origin, span) {
      const changed = await page.evaluate(`window.__ttMeasure.setView(${origin}, ${span})`);
      await sleep(400);
      await page.evaluate(rAF2);
      await sleep(200);
      return changed;
    },
  };
  return t;
}

/** The request, console and storage observation of a recorded page (S7): problems, and what was seen. */
async function observeRecorded(page, origin, folder) {
  const files = listFiles(resolve(folder));
  const problems = [];
  const engine = decideNoEngine({ requests: page.requests, workersSeen: page.workersSeen, origin });
  problems.push(...engine.problems);
  const summary = summarizeRequests(page.requests, { origin, viewerFiles: files, workersSeen: page.workersSeen, expectWorker: false });
  problems.push(...summary.problems);
  const consoleCheck = decideConsole(page.console, { allowInfo: true });
  problems.push(...consoleCheck.problems);
  const storage = inspectStorage({ ...(await readPageStorage(page, origin)), worker: null }, { expectWorker: false });
  if (storage.used.length > 0) problems.push(`storage in use: ${storage.used.join(", ")}`);
  if (storage.notObserved.length > 0) problems.push(`storage not observed: ${storage.notObserved.join(", ")}`);
  return { problems, seen: `${summary.total} requests (page ${summary.bySource.page}, none for the engine), ${storage.observed} of ${storage.total} storage surfaces inspected` };
}

const fail = (problems) => {
  if (problems.length > 0) throw new Error(problems.join("; "));
};

export async function main(argv, env) {
  let options;
  try {
    options = parseArguments(argv);
  } catch (error) {
    process.stderr.write(`recorded-checks: ${error.message}\nusage: node measure/recorded-checks.mjs [--shipped-dir <d>] [--recorded-dir <d>] [--test-dir <d>] [--max-minutes <n>] [--only ID,ID]\n`);
    return EXIT_USAGE;
  }
  if (options.help) {
    out("usage: node measure/recorded-checks.mjs [--shipped-dir <d>] [--recorded-dir <d>] [--test-dir <d>] [--max-minutes <n>] [--only ID,ID]");
    return EXIT_PASSED;
  }
  const results = [];
  const finish = () => {
    const summary = summarizeResults(results);
    for (const line of summary.lines) out(line);
    out(`${summary.passed} passed, ${summary.failed} failed, ${summary.notRun} not run`);
    out(summary.exitCode === EXIT_PASSED ? "result: passed" : summary.exitCode === EXIT_FAILED ? "result: FAILED" : "not run: some checks were not run (never a pass)");
    return summary.exitCode;
  };
  const chrome = findChrome(env, isExecutable);
  if (chrome.notRun) {
    results.push({ id: "all", name: "every Chrome check", status: "not-run", detail: chrome.notRun });
    return finish();
  }
  if (typeof WebSocket === "undefined") {
    results.push({ id: "all", name: "every Chrome check", status: "not-run", detail: `Node 22 or later is needed (found ${process.version})` });
    return finish();
  }
  const folders = {
    shipped: resolve(repositoryRoot, options.shippedDir),
    recorded: resolve(repositoryRoot, options.recordedDir),
    test: resolve(repositoryRoot, options.testDir),
    broken: resolve(repositoryRoot, env.TT_RECORDED_BROKEN_DIR || "dist/viewer-recorded-broken"),
  };
  const servers = [];
  let page;
  const stopAll = async () => {
    await page?.close().catch(() => {});
    for (const server of servers) server.close?.();
  };
  const disarm = armHangGuard({ script: "recorded-checks", minutes: options.maxMinutes, onStop: stopAll });
  const serve = async (folder) => {
    const started = await startServer({ mounts: [["/", folder]], isolated: false });
    servers.push(started.server);
    return started;
  };
  try {
    const need = (name) => {
      if (!existsSync(join(folders[name], "index.html"))) throw new Gap(`${folders[name]} is not built (run scripts/check-recorded.sh, or the build command in README.md)`);
    };
    page = await launchChrome(chrome.path);
    const t = tools(page);
    out(`browser: ${await page.label()} (headless, a fresh profile under target/delivery-smoke/); ${describeStorageSurfaces({ expectWorker: false })}`);

    async function check(id, name, run) {
      if (options.only && !options.only.includes(id)) return;
      try {
        const detail = await limited(run(), 180000, `check ${id}`);
        results.push({ id, name, status: "pass", detail: detail ?? "" });
      } catch (error) {
        if (error instanceof Gap) results.push({ id, name, status: "not-run", detail: `GAP: ${error.message}` });
        else results.push({ id, name, status: "fail", detail: error.message });
      }
    }

    const recorded = { server: null };
    const servedRecorded = async () => {
      need("recorded");
      recorded.server ??= await serve(folders.recorded);
      return recorded.server;
    };
    const asRecorded = async () => `${(await servedRecorded()).url}?recorded`;
    const expectedBanner = async (expected) => {
      const facts = await t.banner();
      fail(decideBanner({ ...facts, expected }).problems);
    };

    await check("R1", "Scenario 1, V1: ?recorded opens with banner B1, no source line and no engine requested", async () => {
      const base = await asRecorded();
      await t.open(base);
      await expectedBanner({ kind: "B1" });
      const inspector = await t.inspector();
      fail(decideSourceLine({ heading: inspector.heading, bodyLines: inspector.bodyLines, expectedName: null }).problems);
      expect(!inspector.hasValues, "a tick is shown before anything was selected");
      const observed = await observeRecorded(page, new URL(base).origin, folders.recorded);
      fail(observed.problems);
      return `banner B1; ${observed.seen}; console empty`;
    });

    await check("R2", "Scenario 2, V1: Update grid is a hit on two-bar-divisions-2-6: banner B2, still no engine", async () => {
      await t.open(await asRecorded());
      await t.updateGrid();
      await expectedBanner({ kind: "B2", initial: "two-bar-divisions-2-6" });
      expect(JSON.stringify(await t.rowLabels()) === JSON.stringify(DEFAULT_ROWS), "the default rows");
      const observed = await observeRecorded(page, new URL(page.requests[0].url).origin, folders.recorded);
      fail(observed.problems);
      expect(page.console.length === 0, `the console is not empty after a hit: ${JSON.stringify(page.console)}`);
      return `"Grid updated.", banner B2 with no Also from line; ${observed.seen}`;
    });

    await check("R3", "V2, AC6.3.2, scenario 3: live and recorded give the same inspector values for frames 4,000 and 4,800, by click and by keyboard", async () => {
      need("shipped");
      const live = await serve(folders.shipped);
      const run = async (url, label) => {
        const seen = { click: [], key: [] };
        await t.open(url);
        await t.updateGrid();
        await t.zoomIn(3);
        for (const [row, frame] of [["1/6", 4000], ["1/5", 4800]]) {
          await t.clickTick(row, frame);
          seen.click.push(await t.inspector());
        }
        const alertsByClick = await t.alerts();
        await t.open(url);
        await t.updateGrid();
        await t.zoomIn(3);
        seen.key = await t.keyboardQ9();
        return { ...seen, alertsByClick, label };
      };
      const liveRun = await run(live.url, "live");
      const recordedRun = await run(await asRecorded(), "recorded");
      const problems = [];
      for (const way of ["click", "key"]) {
        liveRun[way].forEach((shown, index) => {
          const other = recordedRun[way][index];
          if (JSON.stringify(shown.values) !== JSON.stringify(other.values)) problems.push(`${way} ${index}: live ${JSON.stringify(shown.values)} differs from recorded ${JSON.stringify(other.values)}`);
          if (shown.values[3] !== (way === "click" ? ["4,000", "4,800"] : ["4,800", "4,000"])[index]) problems.push(`${way} ${index}: the frame is ${shown.values[3]}`);
          const sourced = decideSourceLine({ heading: other.heading, bodyLines: other.bodyLines, expectedName: "two-bar-divisions-2-6" });
          problems.push(...sourced.problems);
          const plain = decideSourceLine({ heading: shown.heading, bodyLines: shown.bodyLines, expectedName: null });
          problems.push(...plain.problems);
        });
      }
      if (recordedRun.alertsByClick.length > 0) problems.push(`the pin fixture should be a hit, but an alert is shown: ${JSON.stringify(recordedRun.alertsByClick)}`);
      fail(problems);
      return "frames 4,000 then 4,800 (800 apart), by click and by Down/Right/Enter, read identically live and recorded; the recorded inspector adds only the source line; pin hit, no alert";
    });

    await check("R4", "Scenarios 4 and 5: a miss keeps the previous grid, banner and source line, raises the one alert and logs the exact request", async () => {
      const base = await asRecorded();
      await t.open(base);
      await t.updateGrid();
      await t.zoomIn(3);
      await t.clickTick("1/5", 4800);
      const before = await t.inspector();
      await t.setField("settings-bars-input", "5");
      await t.pressUpdate();
      await t.waitAlert(UPDATE_MISS, "the Update miss alert");
      await sleep(300);
      const after = await t.inspector();
      const problems = [];
      if ((await t.alerts()).join("|") !== UPDATE_MISS) problems.push(`alerts: ${JSON.stringify(await t.alerts())}`);
      if (JSON.stringify(before.bodyLines) !== JSON.stringify(after.bodyLines)) problems.push("the inspector changed after the miss");
      problems.push(...decideBanner({ ...(await t.banner()), expected: { kind: "B2", initial: "two-bar-divisions-2-6" } }).problems);
      if ((await t.active()) !== "update-grid-button") problems.push(`focus is on ${await t.active()}, not Update grid`);
      const misses = t.missRequests();
      if (misses.length !== 1 || misses[0].barCount !== 5) problems.push(`console miss lines: ${JSON.stringify(misses)}`);
      // Scenario 5: the tempo as typed.
      await t.setField("settings-bars-input", "2");
      await t.setField("settings-tempo-input", "120.0");
      await t.pressUpdate();
      await page.waitFor(`document.querySelectorAll('[data-testid="error-text"]').length >= 1 && ${q("status-line")}.textContent !== "Updating grid..."`, { timeout: 20000, label: "the second miss" });
      await sleep(400);
      const second = t.missRequests();
      if (second.length !== 2 || second[1].tempo.value !== "120.0") problems.push(`the tempo miss was not logged with the text as typed: ${JSON.stringify(second.at(-1)?.tempo)}`);
      const observed = await observeRecorded(page, new URL(base).origin, folders.recorded);
      problems.push(...observed.problems);
      fail(problems);
      return `bars 5 and tempo 120.0 each missed: the X1 alert, banner B2 and the 4,800 source line kept, focus on Update grid, two console lines with the exact requests; ${observed.seen}`;
    });

    await check("R5", "Scenario 6: a first Update that misses says Grid not computed, banner B1, nothing live", async () => {
      const base = await asRecorded();
      await t.open(base);
      await t.setField("settings-start-bar-input", "3");
      await t.setField("settings-bars-input", "1");
      await t.pressUpdate();
      await t.waitAlert(UPDATE_MISS, "the Update miss alert");
      await page.waitFor(`${q("status-line")}.textContent === "Grid not computed"`, { timeout: 10000, label: "Grid not computed" });
      await expectedBanner({ kind: "B1" });
      const observed = await observeRecorded(page, new URL(base).origin, folders.recorded);
      fail(observed.problems);
      return `"Grid not computed", the X1 alert, banner B1; ${observed.seen}`;
    });

    await check("R6", "Scenario 10: a pin miss keeps the selection and its source line, one alert once, one console line", async () => {
      const base = await asRecorded();
      await t.open(base);
      for (const division of [4, 5, 6]) await page.click(`row-${division}-remove-button`);
      await t.setField("settings-start-bar-input", "5");
      await t.setField("settings-bars-input", "4");
      await t.updateGrid();
      await expectedBanner({ kind: "B2", initial: "bars-5-to-8" });
      await t.clickTick("1/2", 5 * 96000, 4 * 96000, 4 * 96000);
      await t.waitAlert(CHECK_MISS, "the check miss alert");
      const inspector = await t.inspector();
      const problems = decideSourceLine({ heading: inspector.heading, bodyLines: inspector.bodyLines, expectedName: "bars-5-to-8" }).problems;
      const alerts = await t.alerts();
      if (alerts.length !== 1 || alerts[0] !== CHECK_MISS) problems.push(`alerts: ${JSON.stringify(alerts)}`);
      const misses = t.missRequests();
      if (misses.length !== 1 || misses[0].startBar !== 6 || misses[0].barCount !== 1) problems.push(`the console line is not the pin request of bar 6: ${JSON.stringify(misses)}`);
      const observed = await observeRecorded(page, new URL(base).origin, folders.recorded);
      problems.push(...observed.problems);
      fail(problems);
      return `selected a tick in bar 6: source "bars-5-to-8" kept, the alert once, one console line (the pin request); ${observed.seen}`;
    });

    await check("R7", "Scenario 11: a row that needs a fetch and has no fixture is not added", async () => {
      const base = await asRecorded();
      await t.open(base);
      await t.updateGrid();
      await t.setField("add-row-input", "7");
      await page.click("add-row-button");
      await t.waitAlert(ROW_MISS, "the row miss alert");
      const rows = await t.rowLabels();
      const problems = [];
      if (JSON.stringify(rows) !== JSON.stringify(DEFAULT_ROWS)) problems.push(`the rows changed: ${JSON.stringify(rows)}`);
      const misses = t.missRequests();
      if (misses.length !== 1 || !misses[0].divisions.includes(7)) problems.push(`the console line is not the row request: ${JSON.stringify(misses)}`);
      const observed = await observeRecorded(page, new URL(base).origin, folders.recorded);
      problems.push(...observed.problems);
      fail(problems);
      return `1/7 was not added, the previous rows stayed, one alert, one console line; ${observed.seen}`;
    });

    await check("R8", "P4: the banner says RECORDED RESPONSE in words in every state, is not a live region, and its contrast is reported", async () => {
      const base = await asRecorded();
      const problems = [];
      const states = [];
      await t.open(base);
      for (const [label, expected] of [["empty", { kind: "B1" }]]) {
        problems.push(...decideBanner({ ...(await t.banner()), expected }).problems.map((p) => `${label}: ${p}`));
        states.push(label);
      }
      // Pending: read in the same task as the click, before the next frame.
      const pending = await page.evaluate(`(() => { ${q("update-grid-button")}.click(); return { status: ${q("status-line")}.textContent, banner: [...document.querySelectorAll('[data-testid="recorded-banner-line"]')].map((e) => e.textContent) }; })()`);
      problems.push(...decideBanner({ ...(await t.banner()), lines: pending.banner, expected: { kind: "B1" } }).problems.map((p) => `pending: ${p}`));
      states.push("pending");
      await page.waitFor(`${q("status-line")}.textContent === "Grid updated."`, { timeout: 30000, label: "Grid updated." });
      problems.push(...decideBanner({ ...(await t.banner()), expected: { kind: "B2", initial: "two-bar-divisions-2-6" } }).problems.map((p) => `after a hit: ${p}`));
      states.push("a hit");
      await t.setField("settings-bars-input", "5");
      await t.pressUpdate();
      await t.waitAlert(UPDATE_MISS, "the miss alert");
      problems.push(...decideBanner({ ...(await t.banner()), expected: { kind: "B2", initial: "two-bar-divisions-2-6" } }).problems.map((p) => `after a failed update: ${p}`));
      states.push("a failed update");
      const liveText = await page.evaluate(`[...document.querySelectorAll('[role="status"], [role="alert"], [aria-live]')].map((e) => e.textContent).join(" ")`);
      if (liveText.includes("RECORDED RESPONSE")) problems.push("a live region's text contains the banner text: it was announced");
      const ratio = await page.evaluate(`(() => { ${contrastHelperSource()} const el = ${q("recorded-banner")}; return ratio(rgb(getComputedStyle(el).color), background(el)); })()`);
      fail(problems);
      return `the words in ${states.join(", ")}; no role or aria-live, outside every live region, plain text nodes; contrast ${describeContrast(ratio)}`;
    });

    await check("R9", "Scenario 14: the plain address of the recorded build is live", async () => {
      const server = await servedRecorded();
      await t.open(server.url);
      await t.updateGrid();
      const problems = [];
      if ((await t.banner()).lines !== null) problems.push("a banner is shown at the plain address");
      const inspector = await t.inspector();
      problems.push(...decideSourceLine({ heading: inspector.heading, bodyLines: inspector.bodyLines, expectedName: null }).problems);
      const origin = new URL(server.url).origin;
      const summary = summarizeRequests(page.requests, { origin, viewerFiles: listFiles(folders.recorded), workersSeen: page.workersSeen });
      problems.push(...summary.problems, ...summary.notObserved);
      const engine = engineRequests(page.requests, { origin });
      if (!engine.some((request) => pathOf(request.url) === "bridge-loader.js")) problems.push("the loader was not requested");
      if (!engine.some((request) => pathOf(request.url).endsWith("timetravel_bridge_bg.wasm"))) problems.push("the engine module was not requested");
      problems.push(...decideConsole(page.console).problems);
      fail(problems);
      return `live: ${engine.length} engine requests (loader, worker, engine module), no banner, no source line, "Grid updated."; ${summary.total} requests all for the viewer's files`;
    });

    await check("R10", "The plain address with a late loader: Update grid pressed at once still gets its grid", async () => {
      need("recorded");
      const delayMs = 1500;
      const slow = await startLoaderServer({ root: folders.recorded, mode: "delay", delayMs });
      servers.push(slow);
      const started = Date.now();
      t.reset();
      await page.navigate(slow.url);
      await page.waitFor(`${q("update-grid-button")} !== null`, { timeout: 30000, label: "the viewer" });
      await page.evaluate(`${q("update-grid-button")}.click()`);
      await page.waitFor(`${q("status-line")}.textContent === "Grid updated." || ${q("error-text")} !== null`, { timeout: 60000, label: "the grid or an error" });
      const elapsedMs = Date.now() - started;
      const facts = {
        status: await t.status(),
        error: (await t.alerts()).join(" "),
        rowLabels: await t.rowLabels(),
        elapsedMs,
        delayMs,
        loaderRequested: slow.log.some((entry) => entry.path === "/bridge-loader.js" && entry.status === 200),
      };
      fail(decideDelayedLoader(facts).problems);
      await slow.close();
      return `the loader was held ${slow.log.find((entry) => entry.path === "/bridge-loader.js")?.heldMs} ms; the first Update grid waited for it and the grid arrived after ${elapsedMs} ms with no failed-start message`;
    });

    await check("R11", "The plain address with a loader that answers HTTP 500: the existing failed-start message, no hang", async () => {
      need("recorded");
      const broken = await startLoaderServer({ root: folders.recorded, mode: "fail" });
      servers.push(broken);
      t.reset();
      await page.navigate(broken.url);
      await page.waitFor(`${q("update-grid-button")} !== null`, { timeout: 30000, label: "the viewer" });
      await page.evaluate(`${q("update-grid-button")}.click()`);
      let settled = true;
      try {
        await page.waitFor(`${q("error-text")} !== null`, { timeout: 20000, label: "the failed-start message" });
      } catch {
        settled = false;
      }
      const facts = { error: (await t.alerts()).join(" "), status: await t.status(), settled, gridShown: (await t.status()) === "Grid updated." };
      await broken.close();
      fail(decideFailedLoader(facts).problems);
      return `the loader answered 500; Update grid said "${facts.error}" and the page stayed responsive`;
    });

    await check("R12", "Scenario 16, S3: a set that cannot be built keeps recorded mode, shows the alert and misses every request", async () => {
      need("broken");
      const server = await serve(folders.broken);
      const base = `${server.url}?recorded`;
      await t.open(base);
      const alertsAtStart = await t.alerts();
      const wanted = "Recorded responses could not be loaded: two examples share a name (two-bar-divisions-2-6). Recorded mode is still on; nothing was computed live.";
      const problems = [];
      if (alertsAtStart.join("|") !== wanted) problems.push(`start-up alert: ${JSON.stringify(alertsAtStart)}`);
      problems.push(...decideBanner({ ...(await t.banner()), expected: { kind: "B1" } }).problems);
      const errors = page.console.filter((entry) => entry.source === "console" && entry.level === "error");
      if (errors.length !== 1 || errors[0].text !== wanted) problems.push(`console.error lines: ${JSON.stringify(errors)}`);
      await t.pressUpdate();
      await t.waitAlert(UPDATE_MISS, "the Update miss");
      await page.waitFor(`${q("status-line")}.textContent === "Grid not computed"`, { timeout: 10000, label: "Grid not computed" });
      const engine = decideNoEngine({ requests: page.requests, workersSeen: page.workersSeen, origin: new URL(base).origin });
      problems.push(...engine.problems);
      fail(problems);
      return "the M5 alert and one console.error line, banner B1, an Update grid that misses (Grid not computed), no engine request";
    });

    await check("R13", "Scenarios 8a to 8g, V4: the multi-fixture walkthrough on the test variant", async () => {
      need("test");
      const server = await serve(folders.test);
      const base = `${server.url}?recorded`;
      await t.open(base);
      if (!(await page.evaluate("typeof window.__ttMeasure?.setView === 'function'"))) throw new Gap("the test variant has no window.__ttMeasure.setView");
      const problems = [];
      const first = "range-1000-first-window";
      const around = "range-1000-around-bar-500";
      const banner = (name, also) => (also ? { kind: "B3", initial: name, alsoText: also } : { kind: "B2", initial: name });
      const sourceOf = async (name) => {
        const inspector = await t.inspector();
        return decideSourceLine({ heading: inspector.heading, bodyLines: inspector.bodyLines, expectedName: name }).problems;
      };
      // 8a, 8b
      problems.push(...decideBanner({ ...(await t.banner()), expected: { kind: "B1" } }).problems);
      await t.setField("settings-bars-input", "1000");
      await t.updateGrid();
      problems.push(...decideBanner({ ...(await t.banner()), expected: banner(first) }).problems);
      await t.setView(2 * 96000, 192000);
      await t.clickTick("1/2", 2 * 96000 + 12000, 2 * 96000, 192000);
      problems.push(...(await sourceOf(first)).map((p) => `8b: ${p}`));
      if ((await t.alerts()).length > 0) problems.push(`8b: an alert is shown: ${JSON.stringify(await t.alerts())}`);
      // 8c
      await t.setView(499 * 96000, 192000);
      problems.push(...decideBanner({ ...(await t.banner()), expected: banner(first, around) }).problems.map((p) => `8c: ${p}`));
      problems.push(...(await sourceOf(first)).map((p) => `8c (the bar 3 tick): ${p}`));
      // 8d
      await t.clickTick("1/2", 499 * 96000 + 12000, 499 * 96000, 192000);
      problems.push(...(await sourceOf(around)).map((p) => `8d: ${p}`));
      problems.push(...decideBanner({ ...(await t.banner()), expected: banner(first, around) }).problems.map((p) => `8d: ${p}`));
      // 8f
      await t.setView(799 * 96000, 192000);
      await t.waitAlert("No recorded response covers bars 742 to 860.", "the window miss alert");
      problems.push(...(await sourceOf(around)).map((p) => `8f: ${p}`));
      problems.push(...decideBanner({ ...(await t.banner()), expected: banner(first, around) }).problems.map((p) => `8f: ${p}`));
      const misses = t.missRequests();
      if (misses.length !== 1 || misses[0].startBar !== 742 || misses[0].barCount !== 119) problems.push(`8f: the console line is ${JSON.stringify(misses)}`);
      // 8g
      await t.setField("settings-bars-input", "5");
      await t.pressUpdate();
      await t.waitAlert(UPDATE_MISS, "the Update miss alert");
      problems.push(...(await sourceOf(around)).map((p) => `8g: ${p}`));
      problems.push(...decideBanner({ ...(await t.banner()), expected: banner(first, around) }).problems.map((p) => `8g: ${p}`));
      const observed = await observeRecorded(page, new URL(base).origin, folders.test);
      problems.push(...observed.problems.filter((problem) => !problem.includes("measure")));
      fail(problems);
      return `the first window, the window around bar 500 and their pins were hits: the two source labels (first window for bar 3, around bar 500 for bar 500), the Also from line, a window miss at bars 742 to 860 and an Update miss that left both labels and the banner unchanged; ${observed.seen}`;
    });
  } catch (error) {
    results.push({ id: "run", name: "the run", status: "fail", detail: `the run could not finish: ${error.message}` });
  } finally {
    disarm();
    await stopAll();
  }
  void here;
  return finish();
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const code = await main(process.argv.slice(2), process.env);
  // Let a piped stdout drain before exiting, so the whole list is seen.
  process.stdout.write("", () => process.exit(code));
}
