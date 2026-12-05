// The 10,000-point, eight-rate batch through the COMPILED WebAssembly bridge, in
// Node (contract 0.2, plan Step 10). Not part of scripts/check.sh, not shipped,
// and not a browser run: Node's WebAssembly engine is V8's, but the page, the
// worker and the browser's memory accounting are not involved, so nothing here
// says anything about browser memory.
//
//   cargo build -p timetravel-bridge --target wasm32-unknown-unknown --release --locked
//   wasm-bindgen --target nodejs --no-typescript --out-name timetravel_bridge \
//     --out-dir target/batch-wasm/pkg target/wasm32-unknown-unknown/release/timetravel_bridge.wasm
//   node measure/batch-wasm.mjs target/batch-wasm/pkg [--max-minutes 10]
//
// It generates, in memory and from valid inputs only, one `reexpress` request of
// 10,000 coordinates with eight target rates and `frameRounding` "nearest" (the
// Step 10 run), then one `resolve` request of the same coordinates with divisions
// 5 and 7 and `nearest` (the extra line). Each request runs in its own fresh Node
// process, so each has its own WebAssembly instance and its own resident memory
// (the linear memory never shrinks, so "after" is that case's peak).
//
// For each case it calls the bridge's one text entry, handleRequest, parses the
// response and compares EVERY point, and every conversion, with an independent
// recomputation done here in BigInt rationals (no code from the engine or the
// contract). The first miss stops the case with its path, and the script exits 1.
// Exit codes: 0 every check passed; 1 a check missed or a case failed; 2 usage;
// 3 the hang guard stopped the run (never a pass).
//
// The hang guard (--max-minutes, default 10) lives in the parent process, because
// a hung WebAssembly call blocks its own process's timers: the parent starts each
// case as a child process and kills it when the limit passes.
//
// Report sections: CHECKS (what was compared), MEASURED, ESTIMATES (computed and
// inferred, never mixed with the measured), COMPARISON (a difference line only).

import { execFileSync, spawn } from "node:child_process";
import { readFileSync, statSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual } from "node:util";
import { armHangGuard, parseMaxMinutes } from "./hang-guard.mjs";

const SCRIPT = "batch-wasm";
const DEFAULT_MAX_MINUTES = 10;
const CASE_ENV = "TT_BATCH_WASM_CASE";

// ---- The timeline and the generated inputs -------------------------------------

const POINTS = 10000;
const SAMPLE_RATE = 44100;
const TEMPO_BPM = 128; // quarter-note beats per minute, 4/4, every span one beat
const RATES = [8000, 11025, 16000, 22050, 32000, 44100, 48000, 96000];
const DIVISIONS = [5, 7];
const MAX_BAR = 2500;
const MAX_SPAN = 4;
const MAX_REQUEST_BYTES = 1048576;

// Computed beforehand with the same valid generator (contract summary, "Computed
// sizes of the largest 0.2 results"); they replace an earlier estimate whose
// generator put a fraction of 1 or more on 1,666 of its 10,000 points.
const COMPUTED = {
  reexpress: { responseBytes: 13002077, requestBytes: 835838 },
  resolve: { responseBytes: 2955143, requestBytes: 685791 },
};
// Inferred, not measured: 4.3 to 5.6 times the encoded size, the ratios measured
// on the U2 grid cases (WebAssembly linear memory over encoded response bytes).
const INFERRED_RATIO = [4.3, 5.6];

/** Point i: bar 1 + floor(i/4), span 1 + i mod 4, fraction (1 + i mod 4)/5 for even i and (1 + i mod 6)/7 for odd i. */
function coordinate(i) {
  const [numerator, denominator] = i % 2 === 0 ? [1 + (i % 4), 5] : [1 + (i % 6), 7];
  return {
    bar: 1 + Math.floor(i / 4),
    span: 1 + (i % 4),
    fraction: { numerator: String(numerator), denominator: String(denominator) },
  };
}

function timeline() {
  return {
    tempo: { value: String(TEMPO_BPM), note: "quarter" },
    meter: { numerator: 4, denominator: 4 },
    beatGrouping: [1, 1, 1, 1],
    sampleRate: SAMPLE_RATE,
  };
}

function buildRequest(kind, coordinates) {
  if (kind === "reexpress") {
    return {
      version: "0.2",
      operation: "reexpress",
      ...timeline(),
      points: coordinates.map((c) => ({ coordinate: c })),
      sampleRates: RATES,
      frameRounding: "nearest",
    };
  }
  return {
    version: "0.2",
    operation: "resolve",
    ...timeline(),
    points: coordinates,
    divisions: DIVISIONS,
    frameRounding: "nearest",
  };
}

/** Every input must be valid before the call: a request that is refused measures nothing. */
function assertValidInputs(coordinates, requestText) {
  const canonical = /^(0|[1-9][0-9]*)$/;
  if (coordinates.length !== POINTS) throw new Error(`generated ${coordinates.length} points, expected ${POINTS}`);
  coordinates.forEach((c, i) => {
    if (!canonical.test(c.fraction.numerator) || !canonical.test(c.fraction.denominator)) {
      throw new Error(`point ${i}: the fraction is not canonical decimal text`);
    }
    const numerator = BigInt(c.fraction.numerator);
    const denominator = BigInt(c.fraction.denominator);
    if (denominator < 1n) throw new Error(`point ${i}: the denominator is not positive`);
    if (!(numerator < denominator)) throw new Error(`point ${i}: the fraction is not below 1`);
    if (!(c.bar >= 1 && c.bar <= MAX_BAR)) throw new Error(`point ${i}: bar ${c.bar} is outside 1 to ${MAX_BAR}`);
    if (!(c.span >= 1 && c.span <= MAX_SPAN)) throw new Error(`point ${i}: span ${c.span} is outside 1 to ${MAX_SPAN}`);
  });
  const bytes = Buffer.byteLength(requestText, "utf8");
  if (!(bytes < MAX_REQUEST_BYTES)) throw new Error(`the request is ${bytes} bytes, not under ${MAX_REQUEST_BYTES}`);
  return bytes;
}

// ---- The independent recomputation: BigInt rationals ---------------------------

const gcd = (a, b) => {
  a = a < 0n ? -a : a;
  b = b < 0n ? -b : b;
  while (b !== 0n) [a, b] = [b, a % b];
  return a;
};
/** A reduced fraction {n, d} with d > 0. */
const rat = (n, d = 1n) => {
  if (d === 0n) throw new Error("division by zero in the recomputation");
  if (d < 0n) [n, d] = [-n, -d];
  const g = gcd(n, d);
  return { n: n / g, d: d / g };
};
const mul = (a, b) => rat(a.n * b.n, a.d * b.d);
const add = (a, b) => rat(a.n * b.d + b.n * a.d, a.d * b.d);
const text = (a) => ({ numerator: String(a.n), denominator: String(a.d) });

/** The time x (a non-negative rational, in frames) as whole frame plus remainder in [0, 1), and its nearest frame floor(x + 1/2). */
function splitFrames(x) {
  const frame = x.n / x.d; // x >= 0, so BigInt division is the floor
  const remainder = rat(x.n - frame * x.d, x.d);
  const nearest = (2n * x.n + x.d) / (2n * x.d);
  return { frame, remainder, nearest };
}

/** One conversion at `rate`, in the wire form of a `reexpress` entry of atRates. */
function conversion(seconds, rate) {
  const { frame, remainder, nearest } = splitFrames(mul(seconds, rat(BigInt(rate))));
  return {
    sampleRate: rate,
    time: { frame: String(frame), remainder: text(remainder) },
    frames: remainder.n === 0n ? [String(frame)] : [String(frame), String(frame + 1n)],
    nearestFrame: String(nearest),
  };
}

/** The exact time of a coordinate: beats from bar 1 (every span one beat in 4/4), frames per beat = rate x 60 / bpm, seconds = frames / rate. */
function exactTime(c) {
  const beats = add(rat(BigInt((c.bar - 1) * 4 + (c.span - 1))), rat(BigInt(c.fraction.numerator), BigInt(c.fraction.denominator)));
  const framesPerBeat = rat(BigInt(SAMPLE_RATE * 60), BigInt(TEMPO_BPM));
  const timeFrames = mul(beats, framesPerBeat);
  const seconds = mul(timeFrames, rat(1n, BigInt(SAMPLE_RATE)));
  return { beats, framesPerBeat, timeFrames, seconds };
}

// ---- Comparison: the first miss names its path ----------------------------------

class Miss extends Error {}

const shorten = (value) => {
  const shown = JSON.stringify(value);
  return shown.length > 300 ? `${shown.slice(0, 300)}...` : shown;
};

/** Compares a parsed value with the expected one, key set and array length included; throws a Miss naming the first difference. */
function check(path, actual, expected) {
  if (Array.isArray(expected)) {
    if (!Array.isArray(actual)) throw new Miss(`${path}: expected an array, got ${shorten(actual)}`);
    if (actual.length !== expected.length) throw new Miss(`${path}: expected ${expected.length} entries, got ${actual.length}`);
    expected.forEach((item, index) => check(`${path}[${index}]`, actual[index], item));
  } else if (expected !== null && typeof expected === "object") {
    if (actual === null || typeof actual !== "object" || Array.isArray(actual)) {
      throw new Miss(`${path}: expected an object, got ${shorten(actual)}`);
    }
    for (const key of Object.keys(expected)) {
      if (!(key in actual)) throw new Miss(`${path}: the field "${key}" is missing (got keys ${shorten(Object.keys(actual))})`);
      check(`${path}.${key}`, actual[key], expected[key]);
    }
    for (const key of Object.keys(actual)) {
      if (!(key in expected)) throw new Miss(`${path}: the extra field "${key}" is not in the contract's result`);
    }
  } else if (actual !== expected) {
    throw new Miss(`${path}: expected ${shorten(expected)}, got ${shorten(actual)}`);
  }
}

function parseResponse(responseText) {
  try {
    return JSON.parse(responseText);
  } catch (error) {
    throw new Miss(`the response is not JSON: ${error.message}`);
  }
}

/** The `reexpress` check. Returns the counts. */
function verifyReexpress(responseText, coordinates) {
  const document = parseResponse(responseText);
  if (document.kind !== "reexpress-result") throw new Miss(`kind: expected "reexpress-result", got ${shorten(document.kind)} (response starts ${shorten(responseText.slice(0, 200))})`);
  check("version", document.version, "0.2");
  check("keys", Object.keys(document).sort(), ["kind", "points", "version"]);
  check("points.length", document.points?.length, POINTS);
  let conversions = 0;
  for (let i = 0; i < POINTS; i += 1) {
    const exact = exactTime(coordinates[i]);
    const point = document.points[i];
    check(`points[${i}] keys`, Object.keys(point).sort(), ["atRates", "elapsedSeconds"]);
    check(`points[${i}].elapsedSeconds`, point.elapsedSeconds, text(exact.seconds));
    check(`points[${i}].atRates.length`, point.atRates.length, RATES.length);
    for (let j = 0; j < RATES.length; j += 1) {
      check(`points[${i}].atRates[${j}].sampleRate`, point.atRates[j].sampleRate, RATES[j]);
      check(`points[${i}].atRates[${j}]`, point.atRates[j], conversion(exact.seconds, RATES[j]));
      conversions += 1;
    }
  }
  return { points: POINTS, conversions };
}

/** The `resolve` check. Returns the counts. */
function verifyResolve(responseText, coordinates) {
  const document = parseResponse(responseText);
  if (document.kind !== "resolve-result") throw new Miss(`kind: expected "resolve-result", got ${shorten(document.kind)} (response starts ${shorten(responseText.slice(0, 200))})`);
  check("version", document.version, "0.2");
  check("keys", Object.keys(document).sort(), ["kind", "points", "unavailableSpans", "version"]);
  check("points.length", document.points?.length, POINTS);
  let conversions = 0;
  for (let i = 0; i < POINTS; i += 1) {
    const c = coordinates[i];
    const exact = exactTime(c);
    const atTimelineRate = conversion(exact.seconds, SAMPLE_RATE);
    // Self-check of the recomputation: seconds x rate is the time in frames.
    if (mul(exact.seconds, rat(BigInt(SAMPLE_RATE))).n !== exact.timeFrames.n || mul(exact.seconds, rat(BigInt(SAMPLE_RATE))).d !== exact.timeFrames.d) {
      throw new Error(`point ${i}: the recomputation disagrees with itself`);
    }
    // A division d is available in a span when a step is at least one frame; with every span one beat it is the same for all.
    for (const d of DIVISIONS) {
      if (mul(exact.framesPerBeat, rat(1n, BigInt(d))).n < mul(exact.framesPerBeat, rat(1n, BigInt(d))).d) {
        throw new Error(`division ${d} is not available in this timeline: the empty unavailableSpans expectation would be wrong`);
      }
    }
    const members = DIVISIONS.filter((d) => mul(rat(BigInt(c.fraction.numerator), BigInt(c.fraction.denominator)), rat(BigInt(d))).d === 1n);
    check(`points[${i}]`, document.points[i], {
      coordinate: c,
      time: atTimelineRate.time,
      elapsedSeconds: text(exact.seconds),
      frames: atTimelineRate.frames,
      nearestFrame: atTimelineRate.nearestFrame,
      divisions: members,
    });
    conversions += 1;
  }
  check("unavailableSpans", document.unavailableSpans, []);
  return { points: POINTS, conversions };
}

// ---- The case (runs in a child process: one case, one WebAssembly instance) -----

const fmt = (n) => n.toLocaleString("en-US");
const mib = (bytes) => `${(bytes / 1048576).toFixed(2)} MiB`;
const withMib = (bytes) => `${fmt(bytes)} bytes (${mib(bytes)})`;
const ms = (value) => `${value.toFixed(1)} ms`;

function say(line = "") {
  process.stdout.write(`${line}\n`);
}

/**
 * Loads the nodejs-target package and captures the WebAssembly instance the glue
 * creates. The generated glue keeps its instance private (it exports only
 * handleRequest), so the instance is caught as it is made: the constructor is
 * wrapped for the duration of the require, then restored. The memory read is the
 * instance's own exported `memory`, the one the glue reads its strings from.
 */
function loadBridge(packageDir) {
  const Original = WebAssembly.Instance;
  const created = [];
  WebAssembly.Instance = class extends Original {
    constructor(...args) {
      super(...args);
      created.push(this);
    }
  };
  let bridge;
  try {
    bridge = createRequire(import.meta.url)(resolve(packageDir, "timetravel_bridge.js"));
  } finally {
    WebAssembly.Instance = Original;
  }
  if (typeof bridge.handleRequest !== "function") throw new Error("the compiled bridge exports no handleRequest function");
  if (created.length !== 1) throw new Error(`expected the glue to create one WebAssembly instance, saw ${created.length}`);
  const memory = created[0].exports.memory;
  if (!(memory instanceof WebAssembly.Memory)) throw new Error("the instance exports no WebAssembly.Memory named memory");
  const bytes = memory.buffer.byteLength;
  if (!(bytes > 0) || bytes % 65536 !== 0) throw new Error(`memory.buffer.byteLength is ${bytes}, not a positive multiple of the 64 KiB page`);
  return { bridge, linearMemory: () => memory.buffer.byteLength };
}

function runCase(kind, packageDir) {
  const label =
    kind === "reexpress"
      ? "reexpress, 10,000 points x 8 target rates (the Step 10 run)"
      : "resolve, 10,000 points, divisions 5 and 7 (the extra line, same checks)";
  say(`==== ${label} ====`);
  const rssAtStart = process.memoryUsage().rss;

  const coordinates = Array.from({ length: POINTS }, (_, i) => coordinate(i));
  const requestText = JSON.stringify(buildRequest(kind, coordinates));
  const requestBytes = assertValidInputs(coordinates, requestText);
  const { bridge, linearMemory } = loadBridge(packageDir);

  // The cold call: the first call of a fresh instance; its text is the one checked.
  const memoryBefore = linearMemory();
  const rssBefore = process.memoryUsage().rss;
  const coldStart = performance.now();
  const responseText = bridge.handleRequest(requestText);
  const coldMs = performance.now() - coldStart;
  const memoryAfterCold = linearMemory();
  const rssAfter = process.memoryUsage().rss;
  const responseBytes = Buffer.byteLength(responseText, "utf8");

  let counts = null;
  let failure = null;
  try {
    // The accessor really reads the instance that ran: it cannot hold less than the answer it just produced.
    if (memoryAfterCold < responseBytes) throw new Error(`the linear memory read (${memoryAfterCold}) is smaller than the response (${responseBytes}): the accessor is not the instance that ran`);
    counts = kind === "reexpress" ? verifyReexpress(responseText, coordinates) : verifyResolve(responseText, coordinates);
  } catch (error) {
    failure = error instanceof Miss ? `first miss: ${error.message}` : `error: ${error.message}`;
  }

  // Five warm calls (same request, same instance), timed with no verdict; each must return the same text.
  const warm = [];
  let warmSame = null;
  if (failure === null) {
    warmSame = true;
    for (let run = 0; run < 5; run += 1) {
      const start = performance.now();
      const again = bridge.handleRequest(requestText);
      warm.push(performance.now() - start);
      if (again !== responseText) warmSame = false;
    }
    if (!warmSame) failure = "first miss: a warm call returned different text from the cold call";
  }
  const memoryAfterWarm = linearMemory();
  const maxRssKiB = process.resourceUsage().maxRSS;
  const sortedWarm = [...warm].sort((a, b) => a - b);

  say();
  say("CHECKS");
  if (counts) {
    say(`  kind and version: ${kind}-result, 0.2`);
    say(`  points: ${fmt(counts.points)} of ${fmt(POINTS)} equal to the independent BigInt recomputation (point i answers input i; the times strictly increase, so a swapped point would miss)`);
    say(
      kind === "reexpress"
        ? `  conversions: ${fmt(counts.conversions)} of ${fmt(POINTS * RATES.length)} (8 per point, sampleRate values ${RATES.join(", ")} in request order): time.frame, time.remainder, frames, nearestFrame, and each point's elapsedSeconds all equal`
        : `  per point: coordinate echo, time, elapsedSeconds, frames, nearestFrame and divisions equal; unavailableSpans empty (${fmt(counts.conversions)} times checked)`,
    );
    say(`  the five warm calls returned the cold call's text byte for byte: ${warmSame ? "yes" : "no"}`);
  } else {
    say(`  not completed: ${failure}`);
  }
  say(`  inputs checked before the call: ${fmt(POINTS)} points, every fraction below 1, bars 1 to ${MAX_BAR}, spans 1 to ${MAX_SPAN}, request under ${fmt(MAX_REQUEST_BYTES)} bytes`);

  say();
  say("MEASURED (this run; Node, not a browser)");
  say(`  succeeded: ${failure === null ? "yes" : `no, ${failure}`}`);
  say(`  request: ${withMib(requestBytes)} in UTF-8`);
  say(`  response: ${withMib(responseBytes)} in UTF-8`);
  say("  WebAssembly linear memory of the module instance (the instance's exported memory, buffer.byteLength):");
  say(`    before the call:           ${withMib(memoryBefore)}`);
  say(`    after the cold call:       ${withMib(memoryAfterCold)}`);
  say(`    after the 5 warm calls:    ${withMib(memoryAfterWarm)}  (it never shrinks, so this is the peak)`);
  say("  Node process resident set size (the whole process, a separate figure; never added to the linear memory):");
  say(`    at process start:          ${withMib(rssAtStart)}`);
  say(`    before the call:           ${withMib(rssBefore)}`);
  say(`    after the cold call:       ${withMib(rssAfter)}`);
  say(`    peak of the process:       ${withMib(maxRssKiB * 1024)}  (process.resourceUsage().maxRSS, ${fmt(maxRssKiB)} KiB; over the whole case, so it includes this script's own JSON.parse and recomputation after the call)`);
  say("  handleRequest call time (the text in, the text out; no JSON.parse), no verdict:");
  say(`    cold call:                 ${ms(coldMs)}`);
  say(warm.length === 5 ? `    5 warm calls:              median ${ms(sortedWarm[2])}, max ${ms(sortedWarm[4])}` : "    5 warm calls:              not run");

  const computed = COMPUTED[kind];
  say();
  say("ESTIMATES (computed or inferred; NOT measured)");
  say("  | quantity                                   | kind     | value |");
  say("  |--------------------------------------------|----------|-------|");
  say(`  | response bytes, valid-input generator      | computed | ${fmt(computed.responseBytes)} bytes |`);
  say(`  | request bytes, valid-input generator       | computed | ${fmt(computed.requestBytes)} bytes |`);
  let inferredRange = null;
  if (kind === "reexpress") {
    inferredRange = INFERRED_RATIO.map((ratio) => (computed.responseBytes * ratio) / 1048576);
    say(`  | linear memory, 4.3 to 5.6 x encoded size   | inferred | ${inferredRange[0].toFixed(1)} to ${inferredRange[1].toFixed(1)} MiB (about 53 to 70 MiB) |`);
  } else {
    say("  | linear memory                              | -        | not estimated for this extra line |");
  }

  say();
  say("COMPARISON (one line per figure; the sources stay in their own tables above)");
  say("  (the computed sizes count the trailing newline the command line tool adds; the bridge returns the text without it, so a measured response is expected to be 1 byte shorter)");
  const diff = (measured, expected) => `${measured - expected >= 0 ? "+" : "-"}${fmt(Math.abs(measured - expected))} bytes`;
  say(`  response: measured ${fmt(responseBytes)}, computed ${fmt(computed.responseBytes)}, difference ${diff(responseBytes, computed.responseBytes)}`);
  say(`  request:  measured ${fmt(requestBytes)}, computed ${fmt(computed.requestBytes)}, difference ${diff(requestBytes, computed.requestBytes)}`);
  if (inferredRange) {
    const inside = memoryAfterWarm / 1048576 >= inferredRange[0] && memoryAfterWarm / 1048576 <= inferredRange[1];
    say(`  linear memory: measured ${mib(memoryAfterWarm)}, inferred ${inferredRange[0].toFixed(1)} to ${inferredRange[1].toFixed(1)} MiB, ${inside ? "inside" : "outside"} that range (${(memoryAfterWarm / computed.responseBytes).toFixed(2)} x the computed response bytes)`);
  }
  say();
  return failure === null;
}

// ---- The parent: the hang guard and the two cases -------------------------------

function git(args) {
  try {
    return execFileSync("git", args, { encoding: "utf8" }).trim();
  } catch {
    return "unknown";
  }
}

function usage(message) {
  if (message) process.stderr.write(`${SCRIPT}: ${message}\n`);
  process.stderr.write(`usage: node measure/batch-wasm.mjs <package-dir> [--max-minutes <n>]   (default ${DEFAULT_MAX_MINUTES})\n`);
  process.exit(2);
}

async function parent() {
  const argv = process.argv.slice(2);
  let minutes;
  try {
    minutes = parseMaxMinutes(argv, DEFAULT_MAX_MINUTES);
  } catch (error) {
    usage(error.message);
  }
  const positional = argv.filter((argument, index) => !argument.startsWith("--") && argv[index - 1] !== "--max-minutes");
  if (positional.length !== 1) usage("exactly one <package-dir> is needed");
  const packageDir = positional[0];
  let wasmSize;
  try {
    wasmSize = statSync(join(resolve(packageDir), "timetravel_bridge_bg.wasm"));
    readFileSync(join(resolve(packageDir), "timetravel_bridge.js"), "utf8");
  } catch (error) {
    usage(`${packageDir} is not a wasm-bindgen --target nodejs package of timetravel_bridge (${error.message})`);
  }

  say(`${SCRIPT}: contract 0.2 batch through the compiled WebAssembly bridge, in Node ${process.version} on ${process.platform}/${process.arch}.`);
  say("This is Node, not a browser: no browser memory or browser timing is claimed.");
  say(`Repository HEAD now: ${git(["rev-parse", "HEAD"])}; uncommitted changes under crates/: ${git(["status", "--porcelain", "--", "crates"]) === "" ? "none" : "YES (the binary may not match HEAD)"}`);
  say(`Package: ${packageDir}; timetravel_bridge_bg.wasm is ${fmt(wasmSize.size)} bytes, written ${wasmSize.mtime.toISOString()}. The .wasm does not record its commit: tie it to HEAD only if the build was made from this tree.`);
  say(`Hang guard: ${minutes} minutes for the whole run (--max-minutes).`);
  say();

  let current = null;
  const disarm = armHangGuard({
    script: SCRIPT,
    minutes,
    onStop: async () => {
      if (current) current.kill("SIGKILL");
    },
  });
  let allPassed = true;
  for (const kind of ["reexpress", "resolve"]) {
    const code = await new Promise((done) => {
      current = spawn(process.execPath, [fileURLToPath(import.meta.url), packageDir], {
        stdio: "inherit",
        env: { ...process.env, [CASE_ENV]: kind },
      });
      current.on("error", () => done(1));
      current.on("exit", (status) => done(status === null ? 1 : status));
    });
    if (code !== 0) allPassed = false;
  }
  disarm();
  say(allPassed ? `${SCRIPT}: every check passed.` : `${SCRIPT}: a check missed or a case failed; this is not a pass.`);
  process.exit(allPassed ? 0 : 1);
}

const kind = process.env[CASE_ENV];
if (kind === undefined) {
  await parent();
} else {
  if (kind !== "reexpress" && kind !== "resolve") usage(`${CASE_ENV} must be reexpress or resolve`);
  let passed = false;
  try {
    passed = runCase(kind, process.argv[2]);
  } catch (error) {
    process.stderr.write(`${SCRIPT}: ${kind}: ${error.message}\n`);
  }
  process.exit(passed ? 0 : 1);
}
