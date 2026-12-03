// Tests of the pure parts of measure/delivery-smoke.mjs (Bolt 7, unit U8):
// how requests and storage are classified (including "not observed"), the
// decisions on the empty state, the default grid and the console, the result and
// exit status of a run, and how a Chrome is found. They need no browser:
//
//   node --test measure/delivery-smoke.test.mjs
//
// Written before the smoke itself (the Bolt's custom ordering: the delivery
// script's own tests and the smoke's pure logic come first, the browser run is
// checked by the delivery check).

import assert from "node:assert/strict";
import test from "node:test";

import {
  DEFAULT_CHROME,
  DEFAULT_URL,
  EXIT_FAILED,
  EXIT_NOT_RUN,
  EXIT_PASSED,
  classifyRequest,
  decideConsole,
  decideDefaultGrid,
  decideEmptyState,
  describeStorageSurfaces,
  findChrome,
  inspectStorage,
  overallResult,
  parseArguments,
  summarizeRequests,
} from "./delivery-smoke.mjs";

const origin = "http://127.0.0.1:8080";
const viewerFiles = new Set(["index.html", "bridge-worker.js", "timetravel-viewer-bf139f045b29a35a.js", "bridge/timetravel_bridge_bg.wasm"]);
const context = { origin, viewerFiles };
const get = (url, source = "page") => ({ source, url, method: "GET" });

// ---------------------------------------------------------------------------
// Requests
// ---------------------------------------------------------------------------

test("a request for one of the viewer's own files on the viewer's origin is a viewer asset", () => {
  for (const url of [`${origin}/`, `${origin}/index.html`, `${origin}/timetravel-viewer-bf139f045b29a35a.js`, `${origin}/bridge/timetravel_bridge_bg.wasm`]) {
    assert.deepEqual(classifyRequest(get(url), context), { kind: "viewer-asset" }, url);
  }
  assert.deepEqual(classifyRequest(get(`${origin}/bridge-worker.js`, "worker"), context), { kind: "viewer-asset" });
});

test("a request to any other host is non-local and a problem, whatever the file", () => {
  for (const url of ["https://example.com/app.js", "http://localhost:8080/index.html", "http://192.168.0.5:8080/index.html"]) {
    const result = classifyRequest(get(url), context);
    assert.equal(result.kind, "non-local", url);
    assert.match(result.problem, /not 127\.0\.0\.1/);
  }
});

test("a request to 127.0.0.1 on another port, for an unknown file, or that is not a GET is a problem", () => {
  assert.equal(classifyRequest(get("http://127.0.0.1:9999/index.html"), context).kind, "other-local-origin");
  const unknown = classifyRequest(get(`${origin}/secret.json`), context);
  assert.equal(unknown.kind, "unknown-file");
  assert.match(unknown.problem, /secret\.json/);
  const post = classifyRequest({ source: "page", url: `${origin}/index.html`, method: "POST" }, context);
  assert.match(post.problem, /POST/);
  assert.equal(classifyRequest(get("not a url"), context).kind, "unparseable");
});

test("a same-origin dev-server connection is listed apart, and is neither an asset nor a problem", () => {
  assert.deepEqual(classifyRequest(get(`${origin}/.well-known/trunk/ws`), context), { kind: "dev-server-connection" });
  assert.deepEqual(classifyRequest({ source: "page", url: "ws://127.0.0.1:8080/.well-known/trunk/ws", method: "WEBSOCKET" }, context), { kind: "dev-server-connection" });
  // A connection to another host is never a dev-server connection.
  assert.equal(classifyRequest(get("https://example.com/.well-known/trunk/ws"), context).kind, "non-local");
  // An inline data: URL never leaves the machine and is listed as inline.
  assert.deepEqual(classifyRequest(get("data:,"), context), { kind: "inline-data" });
});

test("summarizeRequests counts by source and kind, lists problems, and says when the worker was not observed", () => {
  const requests = [
    get(`${origin}/`),
    get(`${origin}/timetravel-viewer-bf139f045b29a35a.js`),
    get(`${origin}/bridge-worker.js`, "worker"),
    get(`${origin}/bridge/timetravel_bridge_bg.wasm`, "worker"),
  ];
  const clean = summarizeRequests(requests, { ...context, workersSeen: 1 });
  assert.equal(clean.total, 4);
  assert.deepEqual(clean.bySource, { page: 2, worker: 2 });
  assert.equal(clean.kinds["viewer-asset"], 4);
  assert.deepEqual(clean.problems, []);
  assert.deepEqual(clean.devServer, []);
  assert.deepEqual(clean.notObserved, []);

  const noWorker = summarizeRequests(requests.slice(0, 2), { ...context, workersSeen: 0 });
  assert.equal(noWorker.notObserved.length, 1, "no worker session attached: the worker's requests were not observed");
  assert.match(noWorker.notObserved[0], /worker/);
  const silentWorker = summarizeRequests(requests.slice(0, 2), { ...context, workersSeen: 1 });
  assert.equal(silentWorker.notObserved.length, 1, "a worker that was attached but made no request is not observed either");

  const bad = summarizeRequests([...requests, get("https://example.com/x.js"), get(`${origin}/.well-known/trunk/ws`)], { ...context, workersSeen: 1 });
  assert.equal(bad.problems.length, 1);
  assert.match(bad.problems[0], /example\.com/);
  assert.deepEqual(bad.devServer, [`${origin}/.well-known/trunk/ws`]);
  assert.equal(bad.kinds["dev-server-connection"], 1);
});

// ---------------------------------------------------------------------------
// Storage
// ---------------------------------------------------------------------------

const emptyPage = { localStorage: 0, sessionStorage: 0, cookie: "", indexedDB: 0, cacheStorage: 0, serviceWorkers: 0 };
const emptyUsage = [
  { storageType: "indexeddb", usage: 0 },
  { storageType: "cache_storage", usage: 0 },
];
const emptyWorker = { indexedDB: 0, cacheStorage: 0, localStorage: "undefined" };

test("storage that is inspected and empty on the page and in the worker is clean, and each surface is counted as observed", () => {
  const result = inspectStorage({ page: emptyPage, usage: emptyUsage, worker: emptyWorker });
  assert.deepEqual(result.used, []);
  assert.deepEqual(result.notObserved, []);
  assert.equal(result.observed, result.total);
  assert.equal(result.total, 6 + 1 + 3, "six page surfaces, the origin's usage by type, three worker surfaces");
});

test("a storage area in use is named", () => {
  const result = inspectStorage({
    page: { ...emptyPage, cookie: "a=b", indexedDB: 2 },
    usage: [{ storageType: "indexeddb", usage: 4096 }],
    worker: { ...emptyWorker, cacheStorage: 1 },
  });
  assert.deepEqual(result.used.sort(), ["page cookies", "page indexedDB", "usage of indexeddb", "worker cacheStorage"].sort());
  assert.deepEqual(result.notObserved, []);
});

test("a surface that could not be inspected is not observed, never clean", () => {
  const noWorker = inspectStorage({ page: emptyPage, usage: emptyUsage, worker: null });
  assert.deepEqual(noWorker.used, []);
  assert.deepEqual(noWorker.notObserved.sort(), ["worker cacheStorage", "worker indexedDB", "worker localStorage"].sort());
  assert.ok(noWorker.observed < noWorker.total);

  const noUsage = inspectStorage({ page: { ...emptyPage, serviceWorkers: undefined }, usage: null, worker: emptyWorker });
  assert.ok(noUsage.notObserved.includes("page serviceWorkers"));
  assert.ok(noUsage.notObserved.includes("origin usage by type"));
});

// ---------------------------------------------------------------------------
// The page's states
// ---------------------------------------------------------------------------

const defaultRows = ["1/2 beat", "1/3 beat", "1/4 beat", "1/5 beat", "1/6 beat"];

test("the empty state: nothing said, nothing selected, no earlier result", () => {
  const empty = { status: "", error: "", inspectorText: "Nothing selected yet. Select a tick on the timeline, or move focus to the timeline and press Enter.", hasPreviousResult: false };
  assert.deepEqual(decideEmptyState(empty), { ok: true, problems: [] });
  const dirty = decideEmptyState({ ...empty, status: "Grid updated.", error: "boom", inspectorText: "Selected tick 4,000", hasPreviousResult: true });
  assert.equal(dirty.ok, false);
  assert.equal(dirty.problems.length, 4);
});

test("the default grid: Grid updated, two bars from bar 1, rows 1/2 to 1/6, a drawing that changed, no error", () => {
  const grid = { status: "Grid updated.", error: "", rowLabels: defaultRows, startBar: "1", bars: "2", canvasChanged: true };
  assert.deepEqual(decideDefaultGrid(grid), { ok: true, problems: [] });
  assert.equal(decideDefaultGrid({ ...grid, status: "Updating..." }).ok, false);
  assert.equal(decideDefaultGrid({ ...grid, error: "The engine failed." }).ok, false);
  assert.equal(decideDefaultGrid({ ...grid, rowLabels: defaultRows.slice(0, 4) }).ok, false);
  assert.equal(decideDefaultGrid({ ...grid, bars: "3" }).ok, false);
  assert.equal(decideDefaultGrid({ ...grid, canvasChanged: false }).ok, false);
  assert.equal(decideDefaultGrid({ ...grid, status: "", error: "x", canvasChanged: false }).problems.length, 3);
});

test("the console: empty passes, any entry of the page or the worker fails and is named", () => {
  assert.deepEqual(decideConsole([]), { ok: true, problems: [] });
  const result = decideConsole([
    { source: "console", level: "error", text: "boom" },
    { source: "worker-console", level: "log", text: "chatter" },
  ]);
  assert.equal(result.ok, false);
  assert.match(result.problems[0], /console error: boom/);
  assert.match(result.problems[1], /worker-console log: chatter/);
});

// ---------------------------------------------------------------------------
// The outcome
// ---------------------------------------------------------------------------

test("the outcome: failed wins over not run, not run wins over passed", () => {
  assert.deepEqual(overallResult({ failures: [], notRun: [] }), { exitCode: EXIT_PASSED, line: "result: passed" });
  const notRun = overallResult({ failures: [], notRun: ["the worker's own requests were not observed"] });
  assert.equal(notRun.exitCode, EXIT_NOT_RUN);
  assert.equal(notRun.line, "not run: the worker's own requests were not observed");
  const failed = overallResult({ failures: ["console: 1 entry"], notRun: ["a surface"] });
  assert.equal(failed.exitCode, EXIT_FAILED);
  assert.match(failed.line, /^result: FAILED/);
  assert.equal(EXIT_PASSED, 0);
  assert.equal(EXIT_FAILED, 1);
  assert.equal(EXIT_NOT_RUN, 3);
});

// ---------------------------------------------------------------------------
// Chrome and the arguments
// ---------------------------------------------------------------------------

test("Chrome comes from TT_VERIFY_CHROME or the usual macOS place, and no Chrome is 'not run'", () => {
  const exists = (path) => path === "/opt/chrome" || path === DEFAULT_CHROME;
  assert.deepEqual(findChrome({ TT_VERIFY_CHROME: "/opt/chrome" }, exists), { path: "/opt/chrome" });
  assert.deepEqual(findChrome({}, exists), { path: DEFAULT_CHROME });
  const missing = findChrome({ TT_VERIFY_CHROME: "/nonexistent/chrome" }, exists);
  assert.equal(missing.path, undefined);
  assert.equal(missing.notRun, "no Chrome found at /nonexistent/chrome (set TT_VERIFY_CHROME to a Chrome executable)");
  assert.match(findChrome({}, () => false).notRun, /^no Chrome found at \/Applications\/Google Chrome/);
});

test("the arguments: --url, --viewer-dir, and an unknown argument is an error", () => {
  assert.deepEqual(parseArguments([]), { url: DEFAULT_URL, viewerDir: "dist/viewer", help: false });
  assert.deepEqual(parseArguments(["--url", "http://127.0.0.1:9000/", "--viewer-dir", "out"]), { url: "http://127.0.0.1:9000/", viewerDir: "out", help: false });
  assert.throws(() => parseArguments(["--nope"]), /unknown argument: --nope/);
  assert.throws(() => parseArguments(["--url"]), /--url needs a value/);
  assert.equal(parseArguments(["--help"]).help, true);
  assert.equal(DEFAULT_URL, "http://127.0.0.1:8080/");
});

// ---------------------------------------------------------------------------
// Bolt 8 (U7): the recorded page at ?recorded has no worker, and its console may
// carry the recorded mode's own info lines. The options `expectWorker` and
// `allowInfo` default to what the delivery check has always done, and the
// helpers the recorded checks use are exported.
// ---------------------------------------------------------------------------

const pageOnly = [get(`${origin}/`), get(`${origin}/timetravel-viewer-bf139f045b29a35a.js`)];

test("with expectWorker false, no worker session and no worker request is clean, not 'not observed'", () => {
  const summary = summarizeRequests(pageOnly, { ...context, workersSeen: 0, expectWorker: false });
  assert.deepEqual(summary.notObserved, []);
  assert.deepEqual(summary.problems, []);
  assert.equal(summary.total, 2);
  assert.deepEqual(summary.bySource, { page: 2, worker: 0 });
});

test("with expectWorker false, a worker that appears anyway is a problem", () => {
  const withWorker = [...pageOnly, get(`${origin}/bridge-worker.js`, "worker")];
  const seenRequest = summarizeRequests(withWorker, { ...context, workersSeen: 1, expectWorker: false });
  assert.equal(seenRequest.problems.length >= 1, true);
  assert.match(seenRequest.problems.join("\n"), /worker/);
  const seenSession = summarizeRequests(pageOnly, { ...context, workersSeen: 1, expectWorker: false });
  assert.match(seenSession.problems.join("\n"), /worker/, "a worker session alone is enough");
});

test("expectWorker defaults to true: the smoke of the shipped viewer still wants a worker", () => {
  const defaulted = summarizeRequests(pageOnly, { ...context, workersSeen: 0 });
  assert.equal(defaulted.notObserved.length, 1);
  assert.deepEqual(defaulted, summarizeRequests(pageOnly, { ...context, workersSeen: 0, expectWorker: true }));
});

test("with expectWorker false, seven surfaces are inspected and the worker's three are not counted", () => {
  const result = inspectStorage({ page: emptyPage, usage: emptyUsage, worker: null }, { expectWorker: false });
  assert.deepEqual(result.used, []);
  assert.deepEqual(result.notObserved, [], "no worker storage is expected, so none is missing");
  assert.equal(result.total, 7, "six page surfaces and the origin's usage by type");
  assert.equal(result.observed, 7);
  assert.ok(!result.surfaces.some((surface) => surface.name.startsWith("worker")));
});

test("with expectWorker false, storage in use on the page is still named", () => {
  const result = inspectStorage({ page: { ...emptyPage, localStorage: 1 }, usage: emptyUsage, worker: null }, { expectWorker: false });
  assert.deepEqual(result.used, ["page localStorage"]);
});

test("the report names seven surfaces without a worker and ten with one", () => {
  const without = describeStorageSurfaces({ expectWorker: false });
  assert.match(without, /7 surfaces/);
  assert.match(without, /no worker is expected/);
  assert.doesNotMatch(without, /IndexedDB, Cache Storage and localStorage/);
  const withWorker = describeStorageSurfaces({ expectWorker: true });
  assert.match(withWorker, /10 surfaces/);
  assert.match(withWorker, /worker/);
  assert.equal(describeStorageSurfaces(), withWorker, "the default is the delivery check's");
});

const infoLine = { source: "console", level: "info", text: "TimeTravel recorded mode: no recorded response matches this request: {}" };

test("with allowInfo, the recorded mode's own info lines are ignored and nothing else is", () => {
  assert.deepEqual(decideConsole([infoLine, infoLine], { allowInfo: true }), { ok: true, problems: [] });
  const other = decideConsole([infoLine, { source: "console", level: "info", text: "something else" }], { allowInfo: true });
  assert.equal(other.ok, false);
  assert.equal(other.problems.length, 1);
  assert.match(other.problems[0], /something else/);
  const asError = decideConsole([{ ...infoLine, level: "error" }], { allowInfo: true });
  assert.equal(asError.ok, false, "the same text at level error is a problem");
  const fromWorker = decideConsole([{ ...infoLine, source: "worker-console" }], { allowInfo: true });
  assert.equal(fromWorker.ok, false, "a worker is not expected to write it");
});

test("without allowInfo, an info line is a problem as it has always been", () => {
  const result = decideConsole([infoLine]);
  assert.equal(result.ok, false);
  assert.match(result.problems[0], /console info: TimeTravel recorded mode/);
  assert.deepEqual(decideConsole([infoLine], { allowInfo: false }), result);
});

test("the helpers the recorded checks reuse are exported", async () => {
  const smoke = await import("./delivery-smoke.mjs");
  for (const name of ["launchChrome", "readPageStorage", "readWorkerStorage", "decideConsole", "inspectStorage", "summarizeRequests", "findChrome"]) {
    assert.equal(typeof smoke[name], "function", name);
  }
});
