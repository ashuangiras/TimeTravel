// The browser measurement page's script (NFR3.3, NFR3.4, NFR3.5, NFR3.8).
//
// It initializes the bridge's WebAssembly module ONCE per page load and records
// the download and initialization time as its own number. It then runs the same
// warm-up and measured loop as the native timing program around the bridge call,
// including the conversion of the returned text into a result object
// (JSON.parse), timing each call with performance.now(), and prints the fixed
// report layout with the browser's name and version.
//
// Query options (all optional):
//   ?case=a..g   which measurement case of measure/cases.txt (default a)
//   ?bridge=wide load the forced-wide bridge measurement build (served from
//                target/bridge-measure/pkg/ as /bridge-wide/); case b only
//   ?autorun=1   start at once
//   ?machine=... the machine text for the report
//
// One page load is one WebAssembly instance, so the module's linear memory after
// the run belongs to that case alone; run each case in its own page load.

import { nearestRank, renderReport } from "./report.js";

const CASE_LIST = "cases.txt";

async function describeBrowser() {
  const data = navigator.userAgentData;
  if (data && data.getHighEntropyValues) {
    const { fullVersionList } = await data.getHighEntropyValues(["fullVersionList"]);
    const preferred =
      fullVersionList.find((entry) => entry.brand === "Google Chrome") ??
      fullVersionList.find((entry) => entry.brand === "Microsoft Edge") ??
      fullVersionList.find((entry) => !/not.?a.?brand|chromium/i.test(entry.brand));
    if (preferred) return `${preferred.brand} ${preferred.version}`;
  }
  const agent = navigator.userAgent;
  const firefox = agent.match(/Firefox\/(\S+)/);
  if (firefox) return `Firefox ${firefox[1]}`;
  const safari = agent.match(/Version\/(\S+).*Safari/);
  if (safari) return `Safari ${safari[1]}`;
  const chrome = agent.match(/Chrome\/(\S+)/);
  if (chrome) return `Chrome ${chrome[1]}`;
  return agent;
}

/** The smallest step the clock makes, in milliseconds, over many reads. */
function clockStep() {
  let smallest = Number.POSITIVE_INFINITY;
  let last = performance.now();
  for (let read = 0; read < 200000; read += 1) {
    const now = performance.now();
    if (now > last && now - last < smallest) smallest = now - last;
    last = now;
  }
  return smallest;
}

function machineText() {
  const given = new URLSearchParams(location.search).get("machine");
  if (given) return given;
  return `${navigator.platform}, ${navigator.hardwareConcurrency} logical processors (a page cannot read the CPU model; see the native report)`;
}

/** Parses measure/cases.txt: letter|file|expect|warm-up|runs|what. */
async function loadCases() {
  const response = await fetch(`/${CASE_LIST}`);
  if (!response.ok) throw new Error(`${CASE_LIST}: ${response.status}`);
  const cases = [];
  for (const raw of (await response.text()).split("\n")) {
    const line = raw.trim();
    if (line === "" || line.startsWith("#")) continue;
    const [letter, file, expect, warmUp, runs, ...what] = line.split("|");
    cases.push({ letter, file, expect, warmUp: Number(warmUp), runs: Number(runs), what: what.join("|") });
  }
  return cases;
}

async function loadRequest(file) {
  const response = await fetch(`/${file}`);
  if (!response.ok) throw new Error(`${file}: ${response.status}`);
  return (await response.text()).trim();
}

function megabytes(bytes) {
  return `${(bytes / 1048576).toFixed(1)} MiB`;
}

async function measure() {
  const params = new URLSearchParams(location.search);
  const letter = params.get("case") ?? "a";
  const wide = params.get("bridge") === "wide";
  const cases = await loadCases();
  const chosen = cases.find((entry) => entry.letter === letter);
  if (!chosen) throw new Error(`no case ${letter} in ${CASE_LIST}`);
  if (wide && letter !== "b") throw new Error("the forced-wide bridge measures case b only");
  if (!wide && letter === "b") throw new Error("case b needs the forced-wide bridge: add ?bridge=wide");
  const requestText = await loadRequest(chosen.file);

  // Start-up: the JS glue, the .wasm download and its initialization, once.
  const folder = wide ? "bridge-wide" : "bridge";
  const startedAt = performance.now();
  const bridge = await import(`./${folder}/timetravel_bridge.js`);
  const exports = await bridge.default({
    module_or_path: new URL(`./${folder}/timetravel_bridge_bg.wasm`, import.meta.url),
  });
  const startup = performance.now() - startedAt;
  const wasmAtStart = exports.memory.buffer.byteLength;

  // The first answer must be the expected kind: a timing of the wrong outcome is
  // worthless. The refused case must be the size refusal and nothing else.
  const firstText = bridge.handleRequest(requestText);
  const first = JSON.parse(firstText);
  if (first.kind !== chosen.expect) throw new Error(`case ${letter} gave ${first.kind}, expected ${chosen.expect}`);
  if (first.kind === "error" && !(first.code === "limit-exceeded" && first.limit?.name === "positions")) {
    throw new Error(`case ${letter} was refused, but not as limit-exceeded on positions: ${firstText}`);
  }
  // Bytes of the UTF-8 text the module returned (what crosses the boundary).
  const responseBytes = new TextEncoder().encode(firstText).length;

  let sink = 0;
  const call = () => {
    const text = bridge.handleRequest(requestText);
    // The conversion into the result form the viewer reads.
    const outcome = JSON.parse(text);
    sink += outcome.kind === "grid-result" ? outcome.bars.length : 1;
  };
  for (let run = 0; run < chosen.warmUp; run += 1) call();
  const samples = [];
  for (let run = 0; run < chosen.runs; run += 1) {
    const before = performance.now();
    call();
    samples.push(performance.now() - before);
  }
  samples.sort((a, b) => a - b);

  const wasmAfter = exports.memory.buffer.byteLength;
  const heap = performance.memory ? performance.memory.usedJSHeapSize : null;
  const step = clockStep();
  const p50 = nearestRank(samples, 50);
  const p95 = nearestRank(samples, 95);
  const memoryRow =
    `WebAssembly linear memory of this module instance ${wasmAfter} bytes (${megabytes(wasmAfter)}) after the runs, ` +
    `${wasmAtStart} bytes (${megabytes(wasmAtStart)}) just after initialization; ` +
    (heap === null
      ? "JavaScript heap not exposed by this browser; "
      : `JavaScript heap in use ${megabytes(heap)} (Chrome's coarse figure); `) +
    "whole-browser memory is read from outside by measure/page-report.mjs and reported apart";
  globalThis.measurementData = {
    letter,
    wide,
    warmUp: chosen.warmUp,
    runs: chosen.runs,
    p50,
    p95,
    startup,
    responseBytes,
    wasmMemoryAfter: wasmAfter,
    wasmMemoryAtStart: wasmAtStart,
    jsHeapUsed: heap,
  };
  return renderReport({
    measured:
      "WebAssembly bridge text entry in the browser: copy the request text in, decode, run EngineApi, serialize, copy the result text out, then convert it with JSON.parse",
    request: `measure/${chosen.file} (${requestText.length} bytes of request text)`,
    caseRow: `${chosen.letter} - ${chosen.what}`,
    wideRow: wide
      ? "forced (separate force-wide measurement build of the bridge, target/bridge-measure/pkg)"
      : "only on overflow (ordinary shipped build of the bridge)",
    responseRow: `${responseBytes} bytes of encoded response (${first.kind})`,
    machine: machineText(),
    browser: await describeBrowser(),
    build: wide
      ? "release build of the bridge module with force-wide (target/bridge-measure, no wasm-opt pass)"
      : "release build of the bridge module (target/viewer-bridge, no wasm-opt pass)",
    clock: `performance.now(), smallest step seen ${(step * 1000).toFixed(1)} microseconds, crossOriginIsolated ${self.crossOriginIsolated}`,
    runs: `warm-up ${chosen.warmUp} (discarded), measured ${chosen.runs}`,
    startup,
    p50,
    p95,
    memoryRow,
    targetApplies: letter === "a" || letter === "b",
    frameRows: null,
    fps: null,
    fpsRule: "",
    notes: [
      "start-up is the JS glue import, the .wasm download and its initialization, taken once before the loop and never part of the 50 ms figure",
      "the conversion here is JSON.parse in JavaScript; the viewer parses the result inside its own WebAssembly module, which this page does not include",
      `checksum ${sink} (keeps the conversion from being optimized away)`,
    ],
  });
}

const output = document.getElementById("report");
const button = document.getElementById("run");

async function run() {
  button.disabled = true;
  output.textContent = "Measuring...";
  try {
    const text = await measure();
    output.textContent = text;
    globalThis.measurementReport = text;
  } catch (error) {
    output.textContent = `Measurement failed: ${error && error.message ? error.message : error}`;
    globalThis.measurementReport = null;
    globalThis.measurementError = String(error);
  } finally {
    button.disabled = false;
  }
}

button.addEventListener("click", run);
if (new URLSearchParams(location.search).has("autorun")) {
  run();
}
