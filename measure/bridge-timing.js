// The browser measurement page's script (NFR3.3, NFR3.4, NFR3.5, NFR3.8).
//
// It initializes the bridge's WebAssembly module ONCE and records the download
// and initialization time as its own number. It then runs the same warm-up and
// measured loop as the native timing program around the bridge call, including
// the conversion of the returned text into a result object (JSON.parse), timing
// each call with performance.now(), and prints the fixed report layout with the
// browser's name and version.

import { nearestRank, renderReport } from "./report.js";

const WARM_UP_RUNS = 100;
const MEASURED_RUNS = 500;
const FIXTURE = "fixtures/grid/two-bar-divisions-2-6.json";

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

async function loadRequest() {
  const response = await fetch(FIXTURE.startsWith("/") ? FIXTURE : `/${FIXTURE}`);
  if (!response.ok) throw new Error(`${FIXTURE}: ${response.status}`);
  const fixture = await response.json();
  return JSON.stringify(fixture.request);
}

async function measure() {
  const requestText = await loadRequest();

  // Start-up: the JS glue, the .wasm download and its initialization, once.
  const startedAt = performance.now();
  const bridge = await import("./bridge/timetravel_bridge.js");
  await bridge.default({ module_or_path: new URL("./bridge/timetravel_bridge_bg.wasm", import.meta.url) });
  const startup = performance.now() - startedAt;

  // The first answer must be the grid result: a timing of an error is worthless.
  const first = JSON.parse(bridge.handleRequest(requestText));
  if (first.kind !== "grid-result") throw new Error(`the typical request gave ${first.kind}`);

  let sink = 0;
  const call = () => {
    const text = bridge.handleRequest(requestText);
    // The conversion into the result form the viewer reads.
    const outcome = JSON.parse(text);
    sink += outcome.bars.length;
  };
  for (let run = 0; run < WARM_UP_RUNS; run += 1) call();
  const samples = [];
  for (let run = 0; run < MEASURED_RUNS; run += 1) {
    const before = performance.now();
    call();
    samples.push(performance.now() - before);
  }
  samples.sort((a, b) => a - b);

  const step = clockStep();
  return renderReport({
    measured:
      "WebAssembly bridge text entry in the browser: copy the request text in, decode, run EngineApi, serialize, copy the result text out, then convert it with JSON.parse",
    request: `${FIXTURE} (${requestText.length} bytes of request text)`,
    machine: machineText(),
    browser: await describeBrowser(),
    build: "release build of the bridge module (target/viewer-bridge, no wasm-opt pass)",
    clock: `performance.now(), smallest step seen ${(step * 1000).toFixed(1)} microseconds, crossOriginIsolated ${self.crossOriginIsolated}`,
    runs: `warm-up ${WARM_UP_RUNS} (discarded), measured ${MEASURED_RUNS}`,
    startup,
    p50: nearestRank(samples, 50),
    p95: nearestRank(samples, 95),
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
