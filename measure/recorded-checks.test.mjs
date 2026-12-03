// Tests of the pure parts of measure/recorded-checks.mjs (Bolt 8, unit U7;
// functional spec V1, V4; performance design P4; security design S6, S7): the
// no-engine decision, the banner and source-line decisions, the contrast words,
// the two plain-address decisions, the result list and exit status, the
// arguments, and the loopback loader server (a held answer and an HTTP 500).
// They need no browser:
//
//   node --test measure/recorded-checks.test.mjs
//
// Written before the checks (the Bolt's custom ordering): against the
// checkpoint-1 skeleton these fail on behaviour.

import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import {
  EXIT_FAILED,
  EXIT_NOT_RUN,
  EXIT_PASSED,
  EXIT_USAGE,
  decideBanner,
  decideDelayedLoader,
  decideFailedLoader,
  decideNoEngine,
  decideSourceLine,
  describeContrast,
  engineRequests,
  parseArguments,
  startLoaderServer,
  summarizeResults,
} from "./recorded-checks.mjs";

const origin = "http://127.0.0.1:8081";
const get = (path, source = "page") => ({ source, url: `${origin}${path}`, method: "GET" });
const clean = [get("/?recorded"), get("/index.html"), get("/timetravel-viewer-bf139f045b29a35a.js"), get("/timetravel-viewer-bf139f045b29a35a_bg.wasm"), get("/style.css")];

// ---------------------------------------------------------------------------
// V1: no engine at ?recorded
// ---------------------------------------------------------------------------

test("the viewer's own files, its own WebAssembly module included, start no engine", () => {
  assert.deepEqual(engineRequests(clean, { origin }), []);
  assert.deepEqual(decideNoEngine({ requests: clean, workersSeen: 0, origin }), { ok: true, problems: [] });
  // Control: the same list with one engine request is caught, so the empty answer above is a real one.
  assert.equal(engineRequests([...clean, get("/bridge-worker.js")], { origin }).length, 1);
});

test("each worker script, loader, the client core and anything under bridge/ is an engine request", () => {
  const paths = ["/bridge-worker.js", "/bridge-worker-measure.js", "/bridge-loader.js", "/bridge-loader-measure.js", "/bridge-client-core.js", "/recorded-loader.js", "/bridge/timetravel_bridge_bg.wasm", "/bridge/timetravel_bridge.js"];
  for (const path of paths) {
    const found = engineRequests([...clean, get(path)], { origin });
    assert.equal(found.length, 1, path);
    assert.ok(found[0].url.endsWith(path), path);
    const decision = decideNoEngine({ requests: [...clean, get(path)], workersSeen: 0, origin });
    assert.equal(decision.ok, false, path);
    assert.ok(decision.problems.join("\n").includes(path), `the problem names ${path}`);
  }
});

test("a request that comes from a worker is an engine request whatever it asks for", () => {
  const found = engineRequests([...clean, get("/anything.js", "worker")], { origin });
  assert.equal(found.length, 1);
  assert.equal(found[0].source, "worker");
});

test("a worker session at ?recorded is a problem even when it made no request", () => {
  const decision = decideNoEngine({ requests: clean, workersSeen: 1, origin });
  assert.equal(decision.ok, false);
  assert.match(decision.problems.join("\n"), /worker/);
});

test("the viewer's own wasm is not the engine module: only the bridge's name and folder are", () => {
  assert.deepEqual(engineRequests([get("/timetravel-viewer-abc_bg.wasm"), get("/bridging.js")], { origin }), []);
  assert.equal(engineRequests([get("/timetravel-viewer-abc_bg.wasm"), get("/bridging.js"), get("/bridge/timetravel_bridge_bg.wasm")], { origin }).length, 1);
});

// ---------------------------------------------------------------------------
// P4: the banner, in words, in every state
// ---------------------------------------------------------------------------

const B1 = "RECORDED RESPONSE MODE: no response shown yet (nothing is computed live; developer setting is on)";
const b2 = (name) => `RECORDED RESPONSE: ${name} (not computed live; developer setting is on)`;
const banner = (lines, expected, more = {}) => ({ lines, expected, role: null, ariaLive: null, insideLiveRegion: false, textNodesOnly: true, ...more });

test("B1: no response shown yet", () => {
  assert.deepEqual(decideBanner(banner([B1], { kind: "B1" })), { ok: true, problems: [] });
  assert.equal(decideBanner(banner([b2("x")], { kind: "B1" })).ok, false);
});

test("B2: the initial fixture, one line", () => {
  assert.deepEqual(decideBanner(banner([b2("two-bar-divisions-2-6")], { kind: "B2", initial: "two-bar-divisions-2-6" })), { ok: true, problems: [] });
  const wrongName = decideBanner(banner([b2("other")], { kind: "B2", initial: "two-bar-divisions-2-6" }));
  assert.equal(wrongName.ok, false);
  assert.match(wrongName.problems.join("\n"), /two-bar-divisions-2-6/);
  assert.equal(decideBanner(banner([b2("a"), "Also from: b"], { kind: "B2", initial: "a" })).ok, false, "B2 has no second line");
});

test("B3: the also from line follows in the same box", () => {
  const expected = { kind: "B3", initial: "n1", alsoText: "n2, n3, n4, and 1 more" };
  assert.deepEqual(decideBanner(banner([b2("n1"), "Also from: n2, n3, n4, and 1 more"], expected)), { ok: true, problems: [] });
  assert.equal(decideBanner(banner([b2("n1")], expected)).ok, false, "the second line is missing");
  assert.equal(decideBanner(banner([b2("n1"), "Also from: n2"], expected)).ok, false);
});

test("a state with no banner at all is a failure, and the words must be there", () => {
  const none = decideBanner(banner(null, { kind: "B1" }));
  assert.equal(none.ok, false);
  assert.match(none.problems.join("\n"), /no banner/i);
  assert.equal(decideBanner(banner(["something else"], { kind: "B1" })).ok, false);
});

test("the banner is not a live region and not announced (B4)", () => {
  for (const more of [{ role: "alert" }, { role: "status" }, { role: "log" }, { ariaLive: "polite" }, { ariaLive: "assertive" }, { insideLiveRegion: true }]) {
    const decision = decideBanner(banner([B1], { kind: "B1" }, more));
    assert.equal(decision.ok, false, JSON.stringify(more));
    assert.match(decision.problems.join("\n"), /live|announce|role/i);
  }
});

test("the banner's lines are plain text nodes (security design S1)", () => {
  const decision = decideBanner(banner([B1], { kind: "B1" }, { textNodesOnly: false }));
  assert.equal(decision.ok, false);
  assert.match(decision.problems.join("\n"), /text node/);
});

test("the contrast of the banner is reported against the 4.5:1 aim, never as a pass or fail", () => {
  assert.match(describeContrast(7.04), /7\.04:1/);
  assert.match(describeContrast(7.04), /meets the 4\.5:1 aim/);
  assert.match(describeContrast(3.1), /3\.10:1/);
  assert.match(describeContrast(3.1), /below the 4\.5:1 aim/);
  assert.match(describeContrast(3.1), /design aim/);
  assert.match(describeContrast(4.5), /meets/, "exactly 4.5 meets it");
});

// ---------------------------------------------------------------------------
// I1: the inspector's source line
// ---------------------------------------------------------------------------

test("the source line is the first body line under the unchanged Selected tick heading", () => {
  const facts = { heading: "Selected tick", bodyLines: ["Source: recorded response two-bar-divisions-2-6", "Bar 1, beat 1, 1/5 of a beat"], expectedName: "two-bar-divisions-2-6" };
  assert.deepEqual(decideSourceLine(facts), { ok: true, problems: [] });
  assert.equal(decideSourceLine({ ...facts, bodyLines: [facts.bodyLines[1], facts.bodyLines[0]] }).ok, false, "not first");
  assert.equal(decideSourceLine({ ...facts, heading: "Selected tick (recorded)" }).ok, false, "the heading is unchanged (AX-01)");
  assert.equal(decideSourceLine({ ...facts, expectedName: "another" }).ok, false);
});

test("with no source captured there is no source line at all", () => {
  const live = { heading: "Selected tick", bodyLines: ["Bar 1, beat 1, 1/5 of a beat"], expectedName: null };
  assert.deepEqual(decideSourceLine(live), { ok: true, problems: [] });
  const stray = decideSourceLine({ ...live, bodyLines: ["Source: recorded response x", ...live.bodyLines] });
  assert.equal(stray.ok, false);
  assert.match(stray.problems.join("\n"), /Source:/);
});

// ---------------------------------------------------------------------------
// The plain address of the recorded build is live
// ---------------------------------------------------------------------------

const rows = ["1/2 beat", "1/3 beat", "1/4 beat", "1/5 beat", "1/6 beat"];

test("a late loader still gives the grid: Update grid pressed at once, the grid arrives, no failed start is said", () => {
  const facts = { status: "Grid updated.", error: "", rowLabels: rows, elapsedMs: 1700, delayMs: 1500, loaderRequested: true };
  assert.deepEqual(decideDelayedLoader(facts), { ok: true, problems: [] });
  assert.equal(decideDelayedLoader({ ...facts, error: "The engine could not start in the browser. Reload the page to try again. (internal-failure)", status: "" }).ok, false);
  assert.equal(decideDelayedLoader({ ...facts, rowLabels: [] }).ok, false, "no grid");
  assert.equal(decideDelayedLoader({ ...facts, loaderRequested: false }).ok, false, "the check did not exercise the loader");
  assert.equal(decideDelayedLoader({ ...facts, elapsedMs: 100 }).ok, false, "the grid cannot arrive before the loader was released");
});

const failedStart = "The engine could not start in the browser. Reload the page to try again.";

test("a loader that fails gives the existing failed-start message and no hang", () => {
  const facts = { error: `${failedStart} (internal-failure)`, status: "", settled: true, gridShown: false };
  assert.deepEqual(decideFailedLoader(facts), { ok: true, problems: [] });
  assert.equal(decideFailedLoader({ ...facts, settled: false }).ok, false, "a hang");
  assert.equal(decideFailedLoader({ ...facts, error: "" }).ok, false, "silent");
  assert.equal(decideFailedLoader({ ...facts, gridShown: true }).ok, false, "a grid appeared from nowhere");
  assert.equal(decideFailedLoader({ ...facts, error: "Something else failed." }).ok, false, "not the existing wording");
});

// ---------------------------------------------------------------------------
// The result list and the exit status
// ---------------------------------------------------------------------------

test("PASS, FAIL and not run are listed one line each, with the detail", () => {
  const summary = summarizeResults([
    { id: "V1", name: "no engine", status: "pass", detail: "5 requests" },
    { id: "V2", name: "same values", status: "fail", detail: "frame differs" },
    { id: "B1", name: "banner", status: "not-run", detail: "no Chrome" },
  ]);
  assert.equal(summary.lines.length, 3);
  assert.match(summary.lines[0], /^PASS\s+V1\s+no engine/);
  assert.match(summary.lines[1], /^FAIL\s+V2\s+same values/);
  assert.match(summary.lines[2], /^not run\s+B1\s+banner/i);
  assert.ok(summary.lines[1].includes("frame differs"));
  assert.deepEqual([summary.passed, summary.failed, summary.notRun], [1, 1, 1]);
});

test("the exit status: all pass is 0, a failure is 1, anything not run is 3 and never a pass, failed wins", () => {
  const pass = { id: "V1", name: "a", status: "pass", detail: "" };
  const fail = { id: "V2", name: "b", status: "fail", detail: "" };
  const notRun = { id: "V3", name: "c", status: "not-run", detail: "" };
  assert.equal(summarizeResults([pass, pass]).exitCode, EXIT_PASSED);
  assert.equal(summarizeResults([pass, fail]).exitCode, EXIT_FAILED);
  assert.equal(summarizeResults([pass, notRun]).exitCode, EXIT_NOT_RUN);
  assert.equal(summarizeResults([fail, notRun]).exitCode, EXIT_FAILED);
  assert.equal(summarizeResults([]).exitCode, EXIT_NOT_RUN, "no results at all is not a pass");
  assert.deepEqual([EXIT_PASSED, EXIT_FAILED, EXIT_USAGE, EXIT_NOT_RUN], [0, 1, 2, 3]);
});

// ---------------------------------------------------------------------------
// The arguments
// ---------------------------------------------------------------------------

test("the defaults name the three built folders and a 20-minute limit", () => {
  assert.deepEqual(parseArguments([]), { shippedDir: "dist/viewer", recordedDir: "dist/viewer-recorded", testDir: "dist/viewer-recorded-test", maxMinutes: 20, only: null, help: false });
});

test("the options and the usage errors", () => {
  const options = parseArguments(["--shipped-dir", "a", "--recorded-dir", "b", "--test-dir", "c", "--max-minutes", "5", "--only", "V1,V2"]);
  assert.deepEqual([options.shippedDir, options.recordedDir, options.testDir, options.maxMinutes], ["a", "b", "c", 5]);
  assert.deepEqual(options.only, ["V1", "V2"]);
  assert.throws(() => parseArguments(["--nope"]), /unknown argument: --nope/);
  assert.throws(() => parseArguments(["--test-dir"]), /--test-dir needs a value/);
  assert.throws(() => parseArguments(["--max-minutes", "0"]), /--max-minutes must be a positive number/);
  assert.equal(parseArguments(["--help"]).help, true);
});

// ---------------------------------------------------------------------------
// The loopback loader server
// ---------------------------------------------------------------------------

const scratch = resolve(dirname(fileURLToPath(import.meta.url)), "..", "target", "recorded-checks-test");
mkdirSync(scratch, { recursive: true });

function site() {
  const root = mkdtempSync(join(scratch, "site-"));
  writeFileSync(join(root, "index.html"), "<!doctype html><title>x</title>");
  writeFileSync(join(root, "bridge-loader.js"), "export const loaded = true;");
  writeFileSync(join(root, "other.js"), "export {};");
  return root;
}

test("the loader server listens on 127.0.0.1 only and serves the folder", async () => {
  const server = await startLoaderServer({ root: site(), mode: "normal" });
  try {
    assert.match(server.url, /^http:\/\/127\.0\.0\.1:\d+\/$/);
    assert.ok(server.port > 0);
    const index = await fetch(`${server.url}index.html`);
    assert.equal(index.status, 200);
    assert.match(await index.text(), /<title>x<\/title>/);
    assert.equal((await fetch(`${server.url}other.js`)).status, 200);
    assert.equal((await fetch(`${server.url}missing.js`)).status, 404);
    assert.equal((await fetch(`${server.url}..%2F..%2Fpackage.json`)).status, 404, "nothing outside the folder");
  } finally {
    await server.close();
  }
});

test("in delay mode only the loader is held back, for the time asked, and it is then served", async () => {
  const server = await startLoaderServer({ root: site(), mode: "delay", delayMs: 300 });
  try {
    const startedIndex = Date.now();
    assert.equal((await fetch(`${server.url}index.html`)).status, 200);
    assert.ok(Date.now() - startedIndex < 250, "the page itself is not held");
    const started = Date.now();
    const loader = await fetch(`${server.url}bridge-loader.js`);
    const elapsed = Date.now() - started;
    assert.equal(loader.status, 200);
    assert.match(await loader.text(), /loaded = true/);
    assert.ok(elapsed >= 280, `the loader was held ${elapsed} ms, not about 300`);
    const logged = server.log.find((entry) => entry.path === "/bridge-loader.js");
    assert.ok(logged, "the request is logged");
    assert.equal(logged.status, 200);
    assert.ok(logged.heldMs >= 280);
  } finally {
    await server.close();
  }
});

test("in fail mode the loader answers HTTP 500 at once and everything else is normal", async () => {
  const server = await startLoaderServer({ root: site(), mode: "fail" });
  try {
    const started = Date.now();
    const loader = await fetch(`${server.url}bridge-loader.js`);
    assert.equal(loader.status, 500);
    assert.ok(Date.now() - started < 250);
    assert.equal((await fetch(`${server.url}index.html`)).status, 200);
    assert.equal(server.log.find((entry) => entry.path === "/bridge-loader.js")?.status, 500);
  } finally {
    await server.close();
  }
});

test("closing the server frees the port and stops the held answers", async () => {
  const server = await startLoaderServer({ root: site(), mode: "delay", delayMs: 60000 });
  assert.ok(server.port > 0, "the server is listening");
  const pending = fetch(`${server.url}bridge-loader.js`).then(
    (response) => response.status,
    () => "closed",
  );
  await new Promise((resolveWait) => setTimeout(resolveWait, 50));
  await server.close();
  assert.equal(await pending, "closed", "the held request ended when the server closed");
  await assert.rejects(fetch(`${server.url}index.html`), "nothing listens any more");
});
