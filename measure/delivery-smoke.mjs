// The browser smoke of the delivery check (Bolt 7, unit U8; NFR5.2, NFR9.2).
//
//   node measure/delivery-smoke.mjs [--url http://127.0.0.1:8080/] [--viewer-dir dist/viewer]
//
// It starts headless Chrome (a fresh profile under target/delivery-smoke/), opens
// the served viewer and checks, in order:
//
//   1. the viewer opens to its empty state (nothing said, nothing selected, no
//      "Previous result" label, no error);
//   2. pressing Update grid with a real click renders the default grid (status
//      "Grid updated.", two bars from bar 1, rows 1/2 to 1/6 beat, the drawing
//      changed), which also proves the local worker and WebAssembly files load;
//   3. the console of the page and of the worker stays empty;
//   4. every request of the page and of the worker goes to 127.0.0.1 and is for
//      one of the viewer's own files (the list is read from --viewer-dir); a
//      same-origin dev-server connection (Trunk's channel under
//      /.well-known/trunk/, or a WebSocket) is listed apart and is not an asset;
//   5. no storage area is used by the page or the worker.
//
// And it reports which requests and storage surfaces it actually observed. A
// surface it could not look at (the worker's requests, the worker's storage, the
// origin's usage, the worker's console) is "not observed": the smoke is then
// "not run" for that part (exit status 3) and never reports it clean. It is the
// delivery check's smoke, not an accessibility check (that is
// measure/browser-checks.mjs).
//
// Exit status: 0 every check passed and every surface was observed; 1 a check
// failed; 3 not run (no Chrome, Node older than 22, or a surface not observed).
// The last line printed is "result: passed", "result: FAILED ..." or
// "not run: <reason>".
//
// Chrome is found from TT_VERIFY_CHROME or the usual macOS place. Node 22 or
// later is needed (the built-in WebSocket client of cdp.mjs). The pure decisions
// are exported and tested by measure/delivery-smoke.test.mjs; the file runs its
// main only when it is executed directly.

import { spawn } from "node:child_process";
import { accessSync, constants, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { ChromePage, sleep } from "./cdp.mjs";

export const DEFAULT_URL = "http://127.0.0.1:8080/";
export const DEFAULT_CHROME = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
export const EXIT_PASSED = 0;
export const EXIT_FAILED = 1;
export const EXIT_NOT_RUN = 3;

const DEV_SERVER_PREFIX = "/.well-known/trunk/";
const DEFAULT_ROWS = ["1/2 beat", "1/3 beat", "1/4 beat", "1/5 beat", "1/6 beat"];

// ---------------------------------------------------------------------------
// Pure decisions (tested without a browser)
// ---------------------------------------------------------------------------

/**
 * Classifies one request of the page or of the worker. `origin` is the viewer's
 * own origin (for example http://127.0.0.1:8080); `viewerFiles` is the set of
 * the viewer's files relative to its root, or null when the list was not
 * available. Returns { kind, problem? }; a result with a `problem` fails the
 * requests check.
 */
export function classifyRequest(request, { origin, viewerFiles }) {
  if (request.url.startsWith("data:")) return { kind: "inline-data" };
  let url;
  try {
    url = new URL(request.url);
  } catch {
    return { kind: "unparseable", problem: `not a URL: ${request.url}` };
  }
  if (url.hostname !== "127.0.0.1") {
    return { kind: "non-local", problem: `host ${url.hostname} is not 127.0.0.1` };
  }
  if (url.host !== new URL(origin).host) {
    return { kind: "other-local-origin", problem: `${url.host} is not the viewer's own server (${new URL(origin).host})` };
  }
  if (url.protocol === "ws:" || url.protocol === "wss:" || url.pathname.startsWith(DEV_SERVER_PREFIX)) {
    return { kind: "dev-server-connection" };
  }
  if (request.method !== "GET") {
    return { kind: "viewer-asset", problem: `method ${request.method}, not GET` };
  }
  const path = decodeURIComponent(url.pathname).replace(/^\//, "");
  if (path === "" || viewerFiles === null || viewerFiles.has(path)) return { kind: "viewer-asset" };
  return { kind: "unknown-file", problem: `${path} is not a file of the viewer` };
}

/**
 * Counts the requests by source and kind, lists the problems, and says what could
 * not be observed. With `expectWorker` false (the recorded page at `?recorded`,
 * Bolt 8) no worker is expected: the worker's own requests are then not missing,
 * and a worker session or a worker request is itself a problem.
 */
export function summarizeRequests(requests, { origin, viewerFiles, workersSeen, expectWorker = true }) {
  const bySource = { page: 0, worker: 0 };
  const kinds = {};
  const problems = [];
  const devServer = [];
  for (const request of requests) {
    bySource[request.source] = (bySource[request.source] ?? 0) + 1;
    const { kind, problem } = classifyRequest(request, { origin, viewerFiles });
    kinds[kind] = (kinds[kind] ?? 0) + 1;
    if (kind === "dev-server-connection") devServer.push(request.url);
    if (problem) problems.push(`${request.source} request ${request.method} ${request.url}: ${problem}`);
  }
  const notObserved = [];
  if (expectWorker) {
    if (workersSeen === 0 || bySource.worker === 0) {
      notObserved.push(`the worker's own requests (worker sessions attached: ${workersSeen}, worker requests seen: ${bySource.worker})`);
    }
  } else if (workersSeen > 0 || bySource.worker > 0) {
    problems.push(`a worker was started although none is expected (worker sessions attached: ${workersSeen}, worker requests seen: ${bySource.worker})`);
  }
  return { total: requests.length, bySource, kinds, problems, devServer, notObserved };
}

/**
 * Judges the storage areas. `raw.page` holds the page's readings (a number, or
 * for cookies a string; undefined or null when the surface could not be read),
 * `raw.usage` the origin's usage by type from the Storage domain (null when not
 * read) and `raw.worker` the worker's readings (null when no worker session was
 * attached). A surface that could not be read is "not observed", never clean.
 * With `expectWorker` false the worker's three surfaces are not inspected at all
 * (seven surfaces remain), because the page has no worker.
 */
export function inspectStorage(raw, { expectWorker = true } = {}) {
  const surfaces = [];
  const count = (name, value) => surfaces.push({ name, observed: typeof value === "number", used: typeof value === "number" && value !== 0 });
  const page = raw.page ?? {};
  count("page localStorage", page.localStorage);
  count("page sessionStorage", page.sessionStorage);
  surfaces.push({ name: "page cookies", observed: typeof page.cookie === "string", used: typeof page.cookie === "string" && page.cookie !== "" });
  count("page indexedDB", page.indexedDB);
  count("page cacheStorage", page.cacheStorage);
  count("page serviceWorkers", page.serviceWorkers);
  surfaces.push({ name: "origin usage by type", observed: Array.isArray(raw.usage), used: false });
  for (const item of Array.isArray(raw.usage) ? raw.usage : []) {
    if (item.usage > 0) surfaces.push({ name: `usage of ${item.storageType}`, observed: true, used: true, extra: true });
  }
  if (expectWorker) {
    const worker = raw.worker ?? {};
    count("worker indexedDB", worker.indexedDB);
    count("worker cacheStorage", worker.cacheStorage);
    // A worker has no localStorage: its type must be "undefined".
    surfaces.push({ name: "worker localStorage", observed: typeof worker.localStorage === "string", used: typeof worker.localStorage === "string" && worker.localStorage !== "undefined" });
  }
  const base = surfaces.filter((surface) => !surface.extra);
  return {
    surfaces,
    used: surfaces.filter((surface) => surface.used).map((surface) => surface.name),
    notObserved: base.filter((surface) => !surface.observed).map((surface) => surface.name),
    observed: base.filter((surface) => surface.observed).length,
    total: base.length,
  };
}

/**
 * The words that say which storage surfaces are inspected (Bolt 8). With a
 * worker (the default) there are ten: the page's six, the origin's usage by type
 * and the worker's three. With `expectWorker` false (the recorded page at
 * `?recorded`, where no worker is expected) there are seven, and the worker's
 * three are not inspected.
 */
export function describeStorageSurfaces({ expectWorker = true } = {}) {
  const page = "page localStorage, sessionStorage, cookies, IndexedDB, Cache Storage, service workers and the origin's usage by type";
  if (expectWorker) {
    return "page localStorage, sessionStorage, cookies, IndexedDB, Cache Storage, service workers, the origin's usage by type, and the worker's IndexedDB, Cache Storage and localStorage (10 surfaces)";
  }
  return `${page} (7 surfaces; the worker's three are not inspected because no worker is expected)`;
}

/** The empty state of a freshly opened viewer. */
export function decideEmptyState(facts) {
  const problems = [];
  if (facts.status.trim() !== "") problems.push(`the status line says "${facts.status}" before anything was pressed`);
  if (facts.error.trim() !== "") problems.push(`the error line says "${facts.error}"`);
  if (!facts.inspectorText.startsWith("Nothing selected yet")) problems.push(`the inspector does not say nothing is selected: "${facts.inspectorText}"`);
  if (facts.hasPreviousResult) problems.push('a "Previous result" label is shown');
  return { ok: problems.length === 0, problems };
}

/** The default grid after Update grid. */
export function decideDefaultGrid(facts) {
  const problems = [];
  if (facts.status !== "Grid updated.") problems.push(`the status line says "${facts.status}", not "Grid updated."`);
  if (facts.error.trim() !== "") problems.push(`the error line says "${facts.error}"`);
  if (JSON.stringify(facts.rowLabels) !== JSON.stringify(DEFAULT_ROWS)) problems.push(`the rows are ${JSON.stringify(facts.rowLabels)}, not ${JSON.stringify(DEFAULT_ROWS)}`);
  if (facts.startBar !== "1" || facts.bars !== "2") problems.push(`the range is start bar ${facts.startBar}, ${facts.bars} bars, not bar 1 and 2 bars`);
  if (!facts.canvasChanged) problems.push("the timeline drawing did not change after Update grid");
  return { ok: problems.length === 0, problems };
}

/**
 * The console of the page and of the worker must be empty. With `allowInfo`
 * (Bolt 8: the recorded page's own console lines) the page's `console.info` lines
 * that begin "TimeTravel recorded mode:" are ignored, and nothing else is: the
 * same text at another level, or from a worker, is still a problem.
 */
export function decideConsole(entries, { allowInfo = false } = {}) {
  const kept = allowInfo
    ? entries.filter((entry) => !(entry.source === "console" && entry.level === "info" && entry.text.startsWith("TimeTravel recorded mode:")))
    : entries;
  const problems = kept.slice(0, 10).map((entry) => `${entry.source} ${entry.level}: ${entry.text}`);
  if (kept.length > 10) problems.push(`and ${kept.length - 10} more`);
  return { ok: kept.length === 0, problems };
}

/** The outcome of a run: failed wins over not run, not run wins over passed. */
export function overallResult({ failures, notRun }) {
  if (failures.length > 0) return { exitCode: EXIT_FAILED, line: `result: FAILED (${failures.join("; ")})` };
  if (notRun.length > 0) return { exitCode: EXIT_NOT_RUN, line: `not run: ${notRun.join("; ")}` };
  return { exitCode: EXIT_PASSED, line: "result: passed" };
}

/** Finds Chrome: TT_VERIFY_CHROME, else the usual macOS place. `exists` says whether a path is an executable. */
export function findChrome(env, exists) {
  const path = env.TT_VERIFY_CHROME || DEFAULT_CHROME;
  if (exists(path)) return { path };
  return { notRun: `no Chrome found at ${path} (set TT_VERIFY_CHROME to a Chrome executable)` };
}

export function parseArguments(argv) {
  const options = { url: DEFAULT_URL, viewerDir: "dist/viewer", help: false };
  for (let index = 0; index < argv.length; index += 1) {
    const argument = argv[index];
    if (argument === "--help" || argument === "-h") options.help = true;
    else if (argument === "--url" || argument === "--viewer-dir") {
      if (index + 1 >= argv.length) throw new Error(`${argument} needs a value`);
      index += 1;
      if (argument === "--url") options.url = argv[index];
      else options.viewerDir = argv[index];
    } else throw new Error(`unknown argument: ${argument}`);
  }
  return options;
}

// ---------------------------------------------------------------------------
// The browser run
// ---------------------------------------------------------------------------

const here = dirname(fileURLToPath(import.meta.url));
const scratchRoot = resolve(here, "..", "target", "delivery-smoke");

export const isExecutable = (path) => {
  try {
    accessSync(path, constants.X_OK);
    return statSync(path).isFile();
  } catch {
    return false;
  }
};

/** Every file under a folder, relative to it, with forward slashes; null when the folder does not exist. */
export function listFiles(folder) {
  if (!existsSync(folder)) return null;
  const files = new Set();
  const walk = (directory, prefix) => {
    for (const entry of readdirSync(directory, { withFileTypes: true })) {
      if (entry.isDirectory()) walk(join(directory, entry.name), `${prefix}${entry.name}/`);
      else files.add(`${prefix}${entry.name}`);
    }
  };
  walk(folder, "");
  return files;
}

/** Starts Chrome headless on a fresh profile and connects to it (what ChromePage.launch does, with a Chrome path of our choosing). */
export async function launchChrome(chromePath) {
  const profile = join(scratchRoot, `chrome-profile-${process.pid}`);
  rmSync(profile, { recursive: true, force: true });
  mkdirSync(profile, { recursive: true });
  const child = spawn(
    chromePath,
    [
      `--user-data-dir=${profile}`,
      "--remote-debugging-port=0",
      "--headless=new",
      "--no-first-run",
      "--no-default-browser-check",
      "--disable-extensions",
      "--disable-background-networking",
      "--window-size=1400,1000",
      "about:blank",
    ],
    { stdio: ["ignore", "ignore", "ignore"] },
  );
  let spawnError = null;
  child.once("error", (error) => {
    spawnError = error;
  });
  const portFile = join(profile, "DevToolsActivePort");
  for (let wait = 0; wait < 200 && !existsSync(portFile) && !spawnError; wait += 1) await sleep(50);
  if (!existsSync(portFile)) {
    child.kill();
    throw new Error(`Chrome did not open its debugging port${spawnError ? ` (${spawnError.message})` : ""}`);
  }
  const [port, path] = readFileSync(portFile, "utf8").trim().split("\n");
  const page = new ChromePage(child, profile, Number(port), `ws://127.0.0.1:${port}${path}`);
  await page.connect();
  return page;
}

const FNV = `(text) => { let hash = 2166136261; for (let i = 0; i < text.length; i += 1) { hash = Math.imul(hash ^ text.charCodeAt(i), 16777619) >>> 0; } return text.length + ":" + hash; }`;

/** What the page shows now: the facts the decisions above read. */
const readState = (page) =>
  page.evaluate(`(() => {
    const text = (id) => { const e = document.querySelector('[data-testid="' + id + '"]'); return e ? e.textContent : ""; };
    const value = (id) => { const e = document.querySelector('[data-testid="' + id + '"]'); return e ? e.value : ""; };
    const rowLabels = [...document.querySelectorAll('[data-testid^="row-"]')]
      .filter((e) => /^row-[0-9]+$/.test(e.getAttribute("data-testid")))
      .map((e) => e.textContent.replace(e.querySelector("button")?.textContent ?? "", "").trim());
    const canvas = document.querySelector('[data-testid="timeline-canvas"]');
    const fingerprint = ${FNV};
    return {
      status: text("status-line"), error: text("error-line"), inspectorText: text("inspector-body").trim(),
      hasPreviousResult: document.body.innerText.includes("Previous result"), rowLabels,
      startBar: value("settings-start-bar-input"), bars: value("settings-bars-input"),
      settings: { tempo: value("settings-tempo-input"), counts: value("settings-counts-select"), meter: value("settings-meter-select"), grouping: value("settings-grouping-select"), sampleRate: value("settings-sample-rate-input") },
      drawing: canvas ? fingerprint(canvas.toDataURL()) : null,
    };
  })()`);

const attempt = async (read) => {
  try {
    return await read();
  } catch {
    return undefined;
  }
};

export async function readPageStorage(page, origin) {
  const reading = (expression) => attempt(() => page.evaluate(expression));
  const quota = await attempt(() => page.send("Storage.getUsageAndQuota", { origin }));
  return {
    page: {
      localStorage: await reading("localStorage.length"),
      sessionStorage: await reading("sessionStorage.length"),
      cookie: await reading("document.cookie"),
      indexedDB: await reading("indexedDB.databases().then((list) => list.length)"),
      cacheStorage: await reading("caches.keys().then((list) => list.length)"),
      serviceWorkers: await reading("navigator.serviceWorker.getRegistrations().then((list) => list.length)"),
    },
    usage: quota?.usageBreakdown ?? null,
  };
}

export async function readWorkerStorage(page) {
  const reading = await attempt(() => page.evaluateInWorker(`(async () => ({ indexedDB: (await indexedDB.databases()).length, cacheStorage: (await caches.keys()).length, localStorage: typeof localStorage }))()`));
  return reading?.attached ? reading.value : null;
}

/** Writes a probe line in the worker's console and says whether the smoke saw it (then the worker's console is being observed). */
async function probeWorkerConsole(page) {
  const probe = await attempt(() => page.evaluateInWorker(`console.log("worker console probe"); "written"`));
  if (!probe?.attached) return false;
  for (let wait = 0; wait < 40; wait += 1) {
    if (page.console.some((entry) => entry.source === "worker-console" && entry.text.includes("worker console probe"))) return true;
    await sleep(25);
  }
  return false;
}

const out = (line) => process.stdout.write(`${line}\n`);
const list = (names) => (names.length === 0 ? "none" : names.join(", "));
const pathOf = (url) => {
  try {
    return new URL(url).pathname.replace(/^\//, "") || "/";
  } catch {
    return url;
  }
};

async function runChecks(page, options) {
  const failures = [];
  const notRun = [];
  const origin = new URL(options.url).origin;
  page.on("Network.webSocketCreated", (event) => page.requests.push({ source: "page", url: event.url, method: "WEBSOCKET" }));
  out(`browser: ${await page.label()} (headless, a fresh profile under target/delivery-smoke/)`);
  out(`opening: ${options.url}`);

  await page.navigate(options.url);
  await page.waitFor(`document.querySelector('[data-testid="timeline-canvas"]') !== null && document.querySelector('[data-testid="status-line"]') !== null`, { timeout: 60000, label: "the viewer to open" });
  await sleep(500);

  const empty = await readState(page);
  const emptyState = decideEmptyState(empty);
  out(`check empty state: ${emptyState.ok ? "passed" : "FAILED"} (status line empty, inspector "${empty.inspectorText.slice(0, 40)}...", no "Previous result" label, no error)`);
  for (const problem of emptyState.problems) out(`  - ${problem}`);
  if (!emptyState.ok) failures.push("empty state");

  await page.click("update-grid-button");
  await page
    .waitFor(`(() => { const t = (id) => (document.querySelector('[data-testid="' + id + '"]') ?? {}).textContent ?? ""; return t("status-line") === "Grid updated." || t("error-line").trim() !== ""; })()`, { timeout: 60000, label: "Update grid to finish" })
    .catch(() => {});
  await sleep(500);

  // The console and the requests are read before anything else touches the page.
  const consoleEntries = page.console.slice();
  const requests = page.requests.slice();

  const after = await readState(page);
  const grid = decideDefaultGrid({ ...after, canvasChanged: after.drawing !== null && after.drawing !== empty.drawing });
  out(`check default grid: ${grid.ok ? "passed" : "FAILED"} (Update grid pressed; status "${after.status}"; rows ${after.rowLabels.join(", ")}; start bar ${after.startBar}, ${after.bars} bars; settings ${after.settings.tempo} ${after.settings.counts} BPM, ${after.settings.meter} grouped ${after.settings.grouping}, ${after.settings.sampleRate} Hz; the drawing ${after.drawing !== empty.drawing ? "changed" : "did not change"})`);
  for (const problem of grid.problems) out(`  - ${problem}`);
  if (!grid.ok) failures.push("default grid");

  const workerConsoleObserved = await probeWorkerConsole(page);
  const consoleCheck = decideConsole(consoleEntries);
  out(`check console: ${consoleCheck.ok ? "passed" : "FAILED"} (${consoleEntries.length} entries on the page and the worker before the worker console probe; worker console ${workerConsoleObserved ? "observed: the probe line was seen" : "NOT observed: the probe line was not seen"})`);
  for (const problem of consoleCheck.problems) out(`  - ${problem}`);
  if (!consoleCheck.ok) failures.push("console");
  if (!workerConsoleObserved) notRun.push("the worker's console was not observed (no worker session, or its probe line was not seen)");

  const viewerFiles = listFiles(resolve(options.viewerDir));
  const summary = summarizeRequests(requests, { origin, viewerFiles, workersSeen: page.workersSeen });
  const assets = summary.kinds["viewer-asset"] ?? 0;
  const pageFiles = requests.filter((request) => request.source === "page" && !summary.devServer.includes(request.url)).map((request) => pathOf(request.url));
  const workerFiles = requests.filter((request) => request.source === "worker").map((request) => pathOf(request.url));
  out(`check requests: ${summary.problems.length === 0 ? "passed" : "FAILED"} (${summary.total} requests: page ${summary.bySource.page}, worker ${summary.bySource.worker}; ${assets} for the viewer's own files on ${new URL(origin).host}, all GET; inline data ${summary.kinds["inline-data"] ?? 0})`);
  out(`  page requests: ${list(pageFiles)}`);
  out(`  worker requests: ${list(workerFiles)}`);
  out(`  dev-server connection (same origin, listed apart): ${summary.devServer.length === 0 ? "none observed" : summary.devServer.join(", ")}`);
  for (const problem of summary.problems) out(`  - ${problem}`);
  if (summary.problems.length > 0) failures.push("requests");
  if (viewerFiles === null) notRun.push(`the viewer's file list (${options.viewerDir}) was not found, so the requests were not checked against it`);
  notRun.push(...summary.notObserved.map((what) => `not observed: ${what}`));

  const storage = inspectStorage({ ...(await readPageStorage(page, origin)), worker: await readWorkerStorage(page) });
  out(`check storage: ${storage.used.length === 0 ? "passed" : "FAILED"} (${storage.observed} of ${storage.total} surfaces inspected: page localStorage, sessionStorage, cookies, IndexedDB, Cache Storage, service workers, the origin's usage by type, and the worker's IndexedDB, Cache Storage and localStorage; used: ${list(storage.used)})`);
  if (storage.used.length > 0) failures.push("storage");
  if (storage.notObserved.length > 0) notRun.push(`storage surfaces not observed: ${storage.notObserved.join(", ")}`);

  out(
    `observed: requests of the page ${summary.bySource.page > 0 ? `yes (${summary.bySource.page})` : "NO"}; requests of the worker ${summary.notObserved.length === 0 ? `yes (${summary.bySource.worker}, ${page.workersSeen} worker session attached)` : "NO"}; ` +
      `console of the page yes, of the worker ${workerConsoleObserved ? "yes" : "NO"}; storage surfaces ${storage.observed} of ${storage.total}; WebSocket connections observed for the page only (${requests.filter((request) => request.method === "WEBSOCKET").length} seen)`,
  );
  return { failures, notRun };
}

export async function main(argv, env) {
  let options;
  try {
    options = parseArguments(argv);
  } catch (error) {
    process.stderr.write(`delivery-smoke: ${error.message}\nusage: node measure/delivery-smoke.mjs [--url <url>] [--viewer-dir <folder>]\n`);
    return 2;
  }
  if (options.help) {
    out("usage: node measure/delivery-smoke.mjs [--url <url>] [--viewer-dir <folder>]");
    return EXIT_PASSED;
  }
  const chrome = findChrome(env, isExecutable);
  if (chrome.notRun) return finish({ failures: [], notRun: [chrome.notRun] });
  if (typeof WebSocket === "undefined") {
    return finish({ failures: [], notRun: [`Node 22 or later is needed for the browser smoke (found ${process.version})`] });
  }
  let page;
  const stop = (code) => async () => {
    await page?.close().catch(() => {});
    process.exit(code);
  };
  process.once("SIGTERM", stop(143));
  process.once("SIGINT", stop(130));
  try {
    page = await launchChrome(chrome.path);
    return finish(await runChecks(page, options));
  } catch (error) {
    out(`error: ${error.message}`);
    return finish({ failures: [`the smoke could not finish: ${error.message}`], notRun: [] });
  } finally {
    await page?.close().catch(() => {});
  }
}

function finish(parts) {
  const result = overallResult(parts);
  out(result.line);
  return result.exitCode;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  process.exit(await main(process.argv.slice(2), process.env));
}
