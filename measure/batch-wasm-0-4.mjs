// The contract 0.4 bulk measurements through the COMPILED WebAssembly bridge, in
// Node (contract 0.4, 5.4 B; plan Step 12 B). Not part of scripts/check.sh, not
// shipped, and not a browser run: Node's WebAssembly engine is V8's, but the page,
// the worker and the browser's memory accounting are not involved, so nothing
// here says anything about browser memory or browser timing. It prints Node/Wasm
// figures only: the native scheduling-preparation report (`schedule_measure`) is
// a separate report and none of its figures appear here.
//
//   cargo build -p timetravel-bridge --target wasm32-unknown-unknown --release --locked
//   wasm-bindgen --target nodejs --no-typescript --out-name timetravel_bridge \
//     --out-dir target/batch-wasm-0-4/pkg target/wasm32-unknown-unknown/release/timetravel_bridge.wasm
//   node measure/batch-wasm-0-4.mjs target/batch-wasm-0-4/pkg [--max-minutes 10] [--quick]
//
// Six cases, each in its own fresh Node process (so each has its own WebAssembly
// instance and its own resident memory; the linear memory never shrinks, so
// "after" is that case's peak):
//
//   window-cap     one `window` of exactly 200,000 positions (TA, divisions [6],
//                  [0, 800,000,000)): every position compared with an integer
//                  recomputation; then the same kind of window with 200,040
//                  positions must be refused with `positions`, and `count` must
//                  answer it (200,040).
//   count-bars     `count` over a million bars: CT3 (TW, divisions [1,000,000,
//                  250,000, 3]), TA with [5, 6], and the 64-value high-divisor
//                  workload over one bar and over a million bars. Each count equals
//                  the sum of Euler's phi over the denominators that divide a
//                  requested division, times the spans, times the bars.
//   phase          one `phase` request with 10,000 instants in the three forms
//                  (a cycle of 3/4 bar from a shifted anchor, TB). Every cycle and
//                  phase and every coordinate equals a BigInt rational recomputation.
//   unphase        one `unphase` request with 10,000 items: every position equals
//                  the anchor + (cycle + phase) x length, recomputed exactly.
//   coincidence    one `coincidence` request with 16 cycles in five units and 1,000
//                  points (TA): the period equals a BigInt lcm of the lengths, is
//                  minimal (the gcd of period / length is 1), and every point is the
//                  anchor + k x period and a whole number of every cycle from it.
//   long-read      a 1,010,000-bar timeline (TA, divisions [5, 6]; 40,400,000
//                  positions) read from bar 1 to the endpoint as consecutive
//                  windows, each sized BY `count` (a binary search with `count`
//                  requests) to a response that fits the viewer worker's cap of
//                  8,388,608 UTF-16 code units: time per window. Every window's
//                  position count equals the independent count and the number of
//                  positions in its text; every 50th window and the first and last
//                  are compared in full with an integer recomputation; the counts
//                  add up to 40,400,000.
//
// The recomputations are written here in BigInt rationals (and exact integers) from
// the rules of contract 0.4 (docs/proposals/contract-0.4.md, 2.2 to 2.7), with no
// engine or contract code, and the script FAILS (exit 1) unless every result equals
// its recomputation.
//
// Exit codes: 0 every check passed; 1 a check missed or a case failed; 2 usage;
// 3 the hang guard stopped the run (never a pass). The hang guard (--max-minutes,
// default 10) lives in the parent process, because a hung WebAssembly call blocks
// its own process's timers: the parent starts each case as a child process and
// kills it when the limit passes.
//
// --quick runs every case at a tiny size for a smoke test: its figures are not
// measurements.
//
// Report sections: HEADER, one block per case (CHECKS, MEASURED), SUMMARY of the
// measured figures, CONTRACT FIGURES (computed by the contract, not measured) in a
// table of their own, and NOT MEASURED. The last line is `RESULT-JSON {...}`.

import { execFileSync, spawn } from "node:child_process";
import { readFileSync, statSync } from "node:fs";
import { createRequire } from "node:module";
import os from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { armHangGuard, parseMaxMinutes } from "./hang-guard.mjs";

const SCRIPT = "batch-wasm-0-4";
const DEFAULT_MAX_MINUTES = 10;
const CASE_ENV = "TT_BATCH_WASM_0_4_CASE";
const QUICK_ENV = "TT_BATCH_WASM_0_4_QUICK";
const CASES = ["window-cap", "count-bars", "phase", "unphase", "coincidence", "long-read"];
const VERSION = "0.4";

const MAX_BAR = 1010000;
const MAX_REQUEST_BYTES = 1048576;
const POSITIONS_LIMIT = 200000;
const VIEWER_RESPONSE_CAP = 8388608; // UTF-16 code units, the viewer worker's cap
const ITEMS_LIMIT = 10000;

// Figures the contract computes (docs/proposals/contract-0.4.md), shown apart from the measured ones.
const CONTRACT_FIGURES = {
  windowCapResponseBytes: 51381005, // WI5b, "51,381,005 B (computed)"
  highDivisorPerBar: 113712960n, // 5.4: a bar counts 113,712,960 ticks
  highDivisorMillionBars: 113712960000000n,
  highDivisorDenominators: 2039,
  highDivisorSpanCount: 28428240n,
  ct3: 4000008000000n,
};

// ---- BigInt rationals -----------------------------------------------------------

const gcd = (a, b) => {
  a = a < 0n ? -a : a;
  b = b < 0n ? -b : b;
  while (b !== 0n) [a, b] = [b, a % b];
  return a;
};
const lcm = (a, b) => (a / gcd(a, b)) * b;
/** A reduced fraction {n, d} with d > 0. */
const rat = (n, d = 1n) => {
  if (d === 0n) throw new Error("division by zero in the recomputation");
  if (d < 0n) [n, d] = [-n, -d];
  const g = gcd(n, d);
  return g === 0n ? { n: 0n, d: 1n } : { n: n / g, d: d / g };
};
const mul = (a, b) => rat(a.n * b.n, a.d * b.d);
const add = (a, b) => rat(a.n * b.d + b.n * a.d, a.d * b.d);
const sub = (a, b) => rat(a.n * b.d - b.n * a.d, a.d * b.d);
const cmp = (a, b) => {
  const left = a.n * b.d;
  const right = b.n * a.d;
  return left < right ? -1 : left > right ? 1 : 0;
};
const text = (a) => ({ numerator: String(a.n), denominator: String(a.d) });
/** floor of a rational (BigInt division truncates toward zero, so a negative non-integer is corrected). */
const floorRat = (a) => (a.n >= 0n ? a.n / a.d : -((-a.n + a.d - 1n) / a.d));
const parseText = (t) => rat(BigInt(t.numerator), BigInt(t.denominator));
/** The least common multiple of two positive rationals, lcm(a/b, c/d) = lcm(a, c) / gcd(b, d) in lowest terms (contract 2.7). */
const lcmRat = (x, y) => rat(lcm(x.n, y.n), gcd(x.d, y.d));

// ---- The independent timeline model (4/4 as 1+1+1+1, a quarter-note tempo) -------

/**
 * W = 60 x sampleRate / tempo x 4 frames a whole note, a span is W x its entry / 4, a bar is B = W (4/4). The
 * model of docs/proposals/contract-0.3.md 2.2, extended with the 0.4 units.
 */
function makeTimeline({ name, tempo, sampleRate }) {
  const sr = BigInt(sampleRate);
  const W = mul(rat(60n * sr, BigInt(tempo)), rat(4n));
  const B = W;
  const SPAN_LENGTHS = [1n, 1n, 1n, 1n].map((g) => mul(W, rat(g, 4n)));
  const SPAN_STARTS = [];
  let at = rat(0n);
  for (const length of SPAN_LENGTHS) {
    SPAN_STARTS.push(at);
    at = add(at, length);
  }
  if (cmp(at, B) !== 0) throw new Error("the span lengths do not add up to the bar length: the recomputation's timeline is wrong");
  /** The exclusive end of the supported timeline, L = 1,010,000 bars. */
  const L = mul(rat(BigInt(MAX_BAR)), B);
  const available = (j, d) => cmp(mul(SPAN_LENGTHS[j], rat(1n, BigInt(d))), rat(1n)) >= 0;

  const timeOfCoordinate = (bar, span, fraction) => add(add(mul(rat(BigInt(bar - 1)), B), SPAN_STARTS[span - 1]), mul(fraction, SPAN_LENGTHS[span - 1]));

  /** The coordinate of a time t >= 0: the later span on a boundary, the later bar on a bar line. */
  const coordinateOfTime = (t) => {
    const bar = floorRat(mul(t, rat(B.d, B.n))) + 1n;
    const inBar = sub(t, mul(rat(bar - 1n), B));
    let j = 0;
    while (j + 1 < SPAN_STARTS.length && cmp(inBar, SPAN_STARTS[j + 1]) >= 0) j += 1;
    const fraction = mul(sub(inBar, SPAN_STARTS[j]), rat(SPAN_LENGTHS[j].d, SPAN_LENGTHS[j].n));
    return { bar: Number(bar), span: j + 1, fraction };
  };

  /** A position of the time t, with `nearestFrame` (a request with frameRounding nearest). */
  const positionOfTime = (t, divisions) => {
    const c = coordinateOfTime(t);
    const frame = floorRat(t);
    const remainder = sub(t, rat(frame));
    const members = divisions.filter((d) => available(c.span - 1, d) && mul(c.fraction, rat(BigInt(d))).d === 1n);
    return {
      coordinate: { bar: c.bar, span: c.span, fraction: text(c.fraction) },
      time: { frame: String(frame), remainder: text(remainder) },
      elapsedSeconds: text(mul(t, rat(1n, sr))),
      frames: remainder.n === 0n ? [String(frame)] : [String(frame), String(frame + 1n)],
      nearestFrame: String(floorRat(add(t, rat(1n, 2n)))),
      divisions: members,
    };
  };

  /** The length of one unit, in frames (`spans` only in an equal grouping, which every timeline here has). */
  const unitFrames = (unit) => {
    switch (unit) {
      case "frames":
        return rat(1n);
      case "seconds":
        return rat(sr);
      case "whole-notes":
        return W;
      case "bars":
        return B;
      case "spans":
        return SPAN_LENGTHS[0];
      default:
        throw new Error(`unknown unit ${unit}`);
    }
  };

  /** The time in frames of an instant of the wire (one of the three forms). */
  const instantTime = (instant) => {
    if (instant.coordinate) return timeOfCoordinate(instant.coordinate.bar, instant.coordinate.span, parseText(instant.coordinate.fraction));
    if (instant.frame !== undefined) return add(rat(BigInt(instant.frame)), instant.remainder ? parseText(instant.remainder) : rat(0n));
    return mul(parseText(instant.seconds), rat(sr));
  };

  const wire = () => ({
    tempo: { value: String(tempo), note: "quarter" },
    meter: { numerator: 4, denominator: 4 },
    beatGrouping: [1, 1, 1, 1],
    sampleRate: Number(sampleRate),
  });

  /** Throws unless every division is available in every span (so every `unavailableSpans` is expected to be empty). */
  const assertAvailable = (divisions) => {
    divisions.forEach((d) =>
      SPAN_LENGTHS.forEach((_, j) => {
        if (!available(j, d)) throw new Error(`${name}: division ${d} is not available in span ${j + 1}: the empty unavailableSpans expectation would be wrong`);
      }),
    );
  };

  return { name, sr, W, B, L, SPAN_LENGTHS, SPAN_STARTS, available, timeOfCoordinate, coordinateOfTime, positionOfTime, unitFrames, instantTime, wire, assertAvailable };
}

// TA: 120 quarter-note BPM, 4/4, 48 kHz (B = 96,000). TB: 128 BPM, 4/4, 44.1 kHz (B = 165,375/2). TW: 60 BPM, 4/4, 1 MHz (B = 4,000,000).
const TA = makeTimeline({ name: "TA", tempo: 120, sampleRate: 48000 });
const TB = makeTimeline({ name: "TB", tempo: 128, sampleRate: 44100 });
const TW = makeTimeline({ name: "TW", tempo: 60, sampleRate: 1000000 });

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

const expectKind = (document, kind, responseText) => {
  if (document.kind !== kind) throw new Miss(`kind: expected "${kind}", got ${shorten(document.kind)} (response starts ${shorten(responseText.slice(0, 300))})`);
  check("version", document.version, VERSION);
};

const bytesOf = (value) => Buffer.byteLength(typeof value === "string" ? value : JSON.stringify(value), "utf8");

// ---- Euler's phi, divisors and the independent count -----------------------------

/** phi(n) for every n up to `limit`, by a linear sieve. */
function totients(limit) {
  const phi = new Uint32Array(limit + 1);
  const primes = [];
  const composite = new Uint8Array(limit + 1);
  phi[1] = 1;
  for (let i = 2; i <= limit; i += 1) {
    if (!composite[i]) {
      primes.push(i);
      phi[i] = i - 1;
    }
    for (const p of primes) {
      const next = i * p;
      if (next > limit) break;
      composite[next] = 1;
      if (i % p === 0) {
        phi[next] = phi[i] * p;
        break;
      }
      phi[next] = phi[i] * (p - 1);
    }
  }
  return phi;
}

/** The distinct denominators q that divide some division, and the number of distinct ticks a span of those divisions holds: the sum of phi(q) (the lowest-terms fractions p/q in [0, 1), contract 2.4). */
function ticksPerSpan(divisions, phi) {
  const denominators = new Set();
  for (const d of divisions) {
    for (let i = 1; i * i <= d; i += 1) {
      if (d % i === 0) {
        denominators.add(i);
        denominators.add(d / i);
      }
    }
  }
  let total = 0n;
  for (const q of denominators) total += BigInt(phi[q]);
  return { denominators: denominators.size, perSpan: total };
}

// ---- The case plumbing (runs in a child process: one case, one WebAssembly instance) --

const fmt = (n) => n.toLocaleString("en-US");
const mib = (bytes) => `${(bytes / 1048576).toFixed(2)} MiB`;
const withMib = (bytes) => `${fmt(bytes)} bytes (${mib(bytes)})`;
const ms = (value) => `${value.toFixed(1)} ms`;
const msFine = (value) => `${value.toFixed(3)} ms`;

function say(line = "") {
  process.stdout.write(`${line}\n`);
}

/** The nearest-rank percentile of a list sorted ascending. */
const nearestRank = (sorted, percent) => (sorted.length === 0 ? null : sorted[Math.ceil((percent / 100) * sorted.length) - 1]);

/**
 * A call longer than this by the wall clock than by the process's CPU time was not computing: the machine was asleep
 * or the process was suspended. (Found in the first full run: macOS "Maintenance Sleep" froze a case for about 15 minutes
 * and the monotonic clock of Node counted the sleep.) Such a figure is flagged and never taken for a timing.
 */
const STALL_MS = 1000;

/** Runs `fn`, timing it by the wall clock and by the process's CPU time (user + system); `stalled` says the wall time is mostly not CPU. */
function timed(fn) {
  const cpuBefore = process.cpuUsage();
  const started = performance.now();
  const value = fn();
  const wallMs = performance.now() - started;
  const cpu = process.cpuUsage(cpuBefore);
  const cpuMs = (cpu.user + cpu.system) / 1000;
  return { value, wallMs, cpuMs, stalled: wallMs - cpuMs > STALL_MS };
}

/**
 * Loads the nodejs-target package and captures the WebAssembly instance the glue creates (the glue keeps its
 * instance private and exports only handleRequest): the constructor is wrapped for the duration of the require,
 * then restored. The memory read is the instance's own exported `memory`.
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

/** The request envelope shared by the five new operations. */
const envelope = (timeline, operation, fields) => ({ version: VERSION, operation, ...timeline.wire(), ...fields });

// ---- window-cap -------------------------------------------------------------------

/**
 * TA, divisions [6]: a tick every 4,000 frames from frame 0 (a span is 24,000 frames, six ticks), so tick i is at
 * frame 4,000 i, in span number floor(i / 6) (zero-based, four to a bar), at fraction (i mod 6) / 6. Exact integers.
 */
function windowCapSteps(quick) {
  TA.assertAvailable([5, 6]);
  const end = quick ? 8000000n : 800000000n;
  const positions = Number(end / 4000n); // the ticks at 0, 4,000, ..., end - 4,000
  if (end % 4000n !== 0n) throw new Error("the window end is not a multiple of the tick step");
  const expectedPosition = (i) => {
    const spanNumber = Math.floor(i / 6);
    const frame = BigInt(i) * 4000n;
    return {
      coordinate: { bar: Math.floor(spanNumber / 4) + 1, span: (spanNumber % 4) + 1, fraction: text(rat(BigInt(i % 6), 6n)) },
      time: { frame: String(frame), remainder: { numerator: "0", denominator: "1" } },
      elapsedSeconds: text(rat(frame, TA.sr)),
      frames: [String(frame)],
      divisions: [6],
    };
  };
  const windowStep = {
    label: `window of ${fmt(positions)} positions (TA, divisions [6], [0, ${fmt(Number(end))}))`,
    request: envelope(TA, "window", { window: { firstFrame: "0", endFrameExclusive: String(end) }, divisions: [6] }),
    verify(document, responseText) {
      expectKind(document, "window-result", responseText);
      check("keys", Object.keys(document).sort(), ["kind", "positions", "unavailableSpans", "version", "window"]);
      check("window", document.window, { firstFrame: "0", endFrameExclusive: String(end), frameCount: String(end) });
      check("positions.length", document.positions?.length, positions);
      if (!quick && positions !== POSITIONS_LIMIT) throw new Error("the full-size window is not at the positions limit");
      document.positions.forEach((position, i) => check(`positions[${i}]`, position, expectedPosition(i)));
      check("unavailableSpans", document.unavailableSpans, []);
      return [
        `${fmt(positions)} positions, every one equal to the integer recomputation (tick i at frame 4,000 i, span floor(i / 6), fraction (i mod 6) / 6, divisions [6]), in order`,
        `the first position is at frame 0 and the last at frame ${fmt(Number(end) - 4000)}; frameCount ${fmt(Number(end))}; unavailableSpans empty`,
        quick ? "QUICK size: not the positions limit" : `exactly the positions limit of ${fmt(POSITIONS_LIMIT)}`,
      ];
    },
  };
  // 5,001 bars of divisions [5, 6]: 40 a bar = 200,040 positions, one window over the limit.
  const bars = 5001n;
  const overEnd = bars * 96000n;
  const refusedStep = {
    label: `window of ${fmt(Number(bars) * 40)} positions (TA, divisions [5, 6], 5,001 bars): refused`,
    request: envelope(TA, "window", { window: { firstFrame: "0", endFrameExclusive: String(overEnd) }, divisions: [5, 6] }),
    verify(document, responseText) {
      if (document.kind !== "error") throw new Miss(`kind: expected "error", got ${shorten(document.kind)} (response starts ${shorten(responseText.slice(0, 200))})`);
      check("version", document.version, VERSION);
      check("code", document.code, "limit-exceeded");
      check("limit", document.limit, { name: "positions", value: String(POSITIONS_LIMIT) });
      if ("field" in document) throw new Miss(`the positions limit names no field, got ${shorten(document.field)}`);
      return [`refused with limit-exceeded, limit positions ${fmt(POSITIONS_LIMIT)}, no position built (the window holds ${fmt(Number(bars) * 40)}: 5,001 bars x 40 ticks)`];
    },
  };
  const countStep = {
    label: "count of the same 5,001 bars (answers above the cap)",
    request: envelope(TA, "count", { window: { firstFrame: "0", endFrameExclusive: String(overEnd) }, divisions: [5, 6] }),
    verify(document, responseText) {
      expectKind(document, "count-result", responseText);
      check("response", document, {
        kind: "count-result",
        version: VERSION,
        window: { firstFrame: "0", endFrameExclusive: String(overEnd), frameCount: String(overEnd) },
        count: String(bars * 40n),
        unavailableSpans: [],
      });
      return [`count ${fmt(Number(bars) * 40)} = 5,001 bars x 4 spans x 10 distinct ticks a span (5 + 6 - 1, the span start shared)`];
    },
  };
  return [windowStep, refusedStep, countStep];
}

// ---- count-bars -------------------------------------------------------------------

const HIGH_DIVISORS = [
  332640, 360360, 393120, 415800, 443520, 471240, 480480, 491400, 498960, 514080, 524160, 526680, 540540,
  554400, 556920, 574560, 582120, 589680, 600600, 604800, 617760, 622440, 628320, 637560, 642600, 655200,
  665280, 685440, 687960, 693000, 695520, 702240, 706860, 718200, 720720, 739200, 742560, 748440, 753480,
  756000, 766080, 771120, 772200, 776160, 785400, 786240, 790020, 803880, 807840, 813960, 831600, 856800,
  861840, 887040, 900900, 907200, 917280, 926640, 942480, 957600, 960960, 970200, 982800, 997920,
];

function countBarsSteps() {
  const phi = totients(1000000);
  const SPANS_PER_BAR = 4n;
  /** A `count` step: bars of the timeline from frame 0, the expected count from the phi model. */
  const step = (label, timeline, divisions, bars, contractFigure) => {
    timeline.assertAvailable(divisions);
    const { denominators, perSpan } = ticksPerSpan(divisions, phi);
    const end = BigInt(bars) * timeline.B.n; // B is a whole number of frames here
    if (timeline.B.d !== 1n) throw new Error(`${timeline.name}: the bar is not a whole number of frames`);
    const expected = perSpan * SPANS_PER_BAR * BigInt(bars);
    return {
      label,
      request: envelope(timeline, "count", { window: { firstFrame: "0", endFrameExclusive: String(end) }, divisions }),
      verify(document, responseText) {
        expectKind(document, "count-result", responseText);
        check("response", document, {
          kind: "count-result",
          version: VERSION,
          window: { firstFrame: "0", endFrameExclusive: String(end), frameCount: String(end) },
          count: String(expected),
          unavailableSpans: [],
        });
        const lines = [`count ${fmt(Number(expected))} = ${fmt(Number(perSpan))} ticks a span (the sum of phi over ${fmt(denominators)} reduced denominators) x 4 spans x ${fmt(bars)} bars`];
        if (contractFigure !== undefined) {
          lines.push(contractFigure === expected ? `equals the figure the contract computes (${contractFigure})` : `DIFFERS from the figure the contract computes (${contractFigure}): reported, not edited away`);
        }
        return lines;
      },
    };
  };
  if (HIGH_DIVISORS.length !== 64 || new Set(HIGH_DIVISORS).size !== 64) throw new Error("the high-divisor list is not 64 distinct values");
  return [
    step("count of a million bars, CT3 (TW, divisions [1,000,000, 250,000, 3])", TW, [1000000, 250000, 3], 1000000, CONTRACT_FIGURES.ct3),
    step("count of a million bars (TA, divisions [5, 6])", TA, [5, 6], 1000000, 40000000n),
    step("count of one bar, the 64 high divisors (TW)", TW, HIGH_DIVISORS, 1, CONTRACT_FIGURES.highDivisorPerBar),
    step("count of a million bars, the 64 high divisors (TW)", TW, HIGH_DIVISORS, 1000000, CONTRACT_FIGURES.highDivisorMillionBars),
  ];
}

// ---- phase and unphase ------------------------------------------------------------

const PHASE_CYCLE = { amount: { numerator: "3", denominator: "4" }, unit: "bars" };
const PHASE_ANCHOR = { coordinate: { bar: 2, span: 3, fraction: { numerator: "1", denominator: "3" } } };

/** The cycle summary of a cycle in a time unit (the supported case 1): cycleFrames, its denominator and numerator. */
function cycleSummary(timeline, cycleLength) {
  const cycle = mul(parseText(cycleLength.amount), timeline.unitFrames(cycleLength.unit));
  return { cycle, summary: { cycleFrames: text(cycle), loopCycles: String(cycle.d), loopFrames: String(cycle.n) } };
}

/** Instant i of the phase request, in one of the three forms; every one is a time within [0, L). */
function phasePoint(i) {
  if (i % 3 === 0) {
    const point = { frame: String((i * 7919) % 80000000) };
    if (i % 5 !== 0) point.remainder = { numerator: String(1 + (i % 6)), denominator: "7" };
    return point;
  }
  if (i % 3 === 1) return { seconds: { numerator: String(i * 37 + 1), denominator: String(1 + (i % 11)) } };
  return { coordinate: { bar: 1 + ((i * 97) % MAX_BAR), span: 1 + (i % 4), fraction: text(rat(BigInt(i % 5), 5n)) } };
}

function phaseSteps(quick) {
  const count = quick ? 100 : ITEMS_LIMIT;
  const points = Array.from({ length: count }, (_, i) => phasePoint(i));
  const anchor = TB.instantTime(PHASE_ANCHOR);
  const { cycle, summary } = cycleSummary(TB, PHASE_CYCLE);
  points.forEach((point, i) => {
    const t = TB.instantTime(point);
    if (!(t.n >= 0n && cmp(t, TB.L) < 0)) throw new Error(`points[${i}] is not inside the timeline`);
  });
  return [
    {
      label: `phase, ${fmt(count)} instants in three forms (TB, a cycle of 3/4 bar from the anchor bar 2 span 3 fraction 1/3)`,
      request: envelope(TB, "phase", { cycleLength: PHASE_CYCLE, anchor: PHASE_ANCHOR, points }),
      verify(document, responseText) {
        expectKind(document, "phase-result", responseText);
        check("keys", Object.keys(document).sort(), ["cycleFrames", "kind", "loopCycles", "loopFrames", "points", "version"]);
        check("cycleFrames", document.cycleFrames, summary.cycleFrames);
        check("loopCycles", document.loopCycles, summary.loopCycles);
        check("loopFrames", document.loopFrames, summary.loopFrames);
        check("points.length", document.points?.length, count);
        let negative = 0;
        let atZero = 0;
        points.forEach((point, i) => {
          const t = TB.instantTime(point);
          const x = mul(sub(t, anchor), rat(cycle.d, cycle.n)); // the position in cycle units
          const index = floorRat(x);
          const phase = sub(x, rat(index));
          if (index < 0n) negative += 1;
          if (phase.n === 0n) atZero += 1;
          const c = TB.coordinateOfTime(t);
          check(`points[${i}]`, document.points[i], { coordinate: { bar: c.bar, span: c.span, fraction: text(c.fraction) }, cycle: String(index), phase: text(phase) });
        });
        return [
          `${fmt(count)} of ${fmt(count)} points equal to the BigInt recomputation (cycle = floor((t - anchor) / cycle), phase = the exact remainder, coordinate of t), in request order`,
          `cycle summary: cycleFrames ${summary.cycleFrames.numerator}/${summary.cycleFrames.denominator}, loopCycles ${summary.loopCycles}, loopFrames ${summary.loopFrames}`,
          `coverage inside this batch: ${fmt(negative)} negative cycle indices, ${fmt(atZero)} instants at phase exactly 0`,
        ];
      },
    },
  ];
}

const UNPHASE_DIVISIONS = [5, 7];

/** Item i of the unphase request: a cycle index from -2 and a phase below 1; the position is checked to be inside the timeline. */
function unphaseItem(i) {
  const q = 1 + (i % 12);
  return { cycle: String(((i * 104729) % 1300000) - 2), phase: text(rat(BigInt((i * 7) % q), BigInt(q))) };
}

function unphaseSteps(quick) {
  const count = quick ? 100 : ITEMS_LIMIT;
  const items = Array.from({ length: count }, (_, i) => unphaseItem(i));
  const anchor = TB.instantTime(PHASE_ANCHOR);
  const { cycle, summary } = cycleSummary(TB, PHASE_CYCLE);
  TB.assertAvailable(UNPHASE_DIVISIONS);
  const timeOf = (item) => add(anchor, mul(add(rat(BigInt(item.cycle)), parseText(item.phase)), cycle));
  items.forEach((item, i) => {
    const t = timeOf(item);
    if (!(t.n >= 0n && cmp(t, TB.L) < 0)) throw new Error(`items[${i}] is not inside the timeline`);
  });
  return [
    {
      label: `unphase, ${fmt(count)} items (TB, a cycle of 3/4 bar from the anchor bar 2 span 3 fraction 1/3, divisions [5, 7], nearest)`,
      request: envelope(TB, "unphase", { cycleLength: PHASE_CYCLE, anchor: PHASE_ANCHOR, items, divisions: UNPHASE_DIVISIONS, frameRounding: "nearest" }),
      verify(document, responseText) {
        expectKind(document, "unphase-result", responseText);
        check("keys", Object.keys(document).sort(), ["cycleFrames", "kind", "loopCycles", "loopFrames", "points", "unavailableSpans", "version"]);
        check("cycleFrames", document.cycleFrames, summary.cycleFrames);
        check("loopCycles", document.loopCycles, summary.loopCycles);
        check("loopFrames", document.loopFrames, summary.loopFrames);
        check("points.length", document.points?.length, count);
        let negative = 0;
        items.forEach((item, i) => {
          if (BigInt(item.cycle) < 0n) negative += 1;
          check(`points[${i}]`, document.points[i], TB.positionOfTime(timeOf(item), UNPHASE_DIVISIONS));
        });
        check("unavailableSpans", document.unavailableSpans, []);
        return [
          `${fmt(count)} of ${fmt(count)} points equal to the BigInt recomputation (anchor + (cycle + phase) x cycle, as a position with nearestFrame and divisions), in request order`,
          `cycle summary: cycleFrames ${summary.cycleFrames.numerator}/${summary.cycleFrames.denominator}, loopCycles ${summary.loopCycles}, loopFrames ${summary.loopFrames}; unavailableSpans empty`,
          `coverage inside this batch: ${fmt(negative)} negative cycle indices (down to -2); cycles up to ${fmt(1299997)}`,
        ];
      },
    },
  ];
}

// ---- coincidence ------------------------------------------------------------------

/**
 * Sixteen cycles in five units (TA, equal spans, so `spans` converts to frames). Reduced to bars every numerator is
 * 1 to 8 and the numerators' lcm is 840, so the period is 840 bars and the 1,000th point is in bar 839,162.
 */
const COINCIDENCE_CYCLES = [
  ["2", "3", "bars"],
  ["3", "4", "bars"],
  ["5", "8", "bars"],
  ["7", "9", "bars"],
  ["4", "5", "bars"],
  ["6", "7", "bars"],
  ["8", "9", "bars"],
  ["7000", "1", "frames"],
  ["9600", "1", "frames"],
  ["1", "2", "whole-notes"],
  ["2", "5", "seconds"],
  ["3", "8", "seconds"],
  ["7", "10", "seconds"],
  ["5", "1", "spans"],
  ["3", "1", "spans"],
  ["2", "3", "spans"],
].map(([numerator, denominator, unit]) => ({ amount: { numerator, denominator }, unit }));

const COINCIDENCE_ANCHOR = { coordinate: { bar: 2, span: 2, fraction: { numerator: "0", denominator: "1" } } };
const COINCIDENCE_DIVISIONS = [5, 6];

function coincidenceSteps(quick) {
  const count = quick ? 20 : 1000;
  const cycles = COINCIDENCE_CYCLES.map((c) => mul(parseText(c.amount), TA.unitFrames(c.unit)));
  const period = cycles.reduce((p, c) => lcmRat(p, c));
  // Minimal: every common multiple is a multiple of the period, and P / m is a common multiple only if m divides every P / c_i.
  const quotients = cycles.map((c) => mul(period, rat(c.d, c.n)));
  quotients.forEach((q, i) => {
    if (q.d !== 1n) throw new Error(`the period is not a whole number of cycles ${i + 1}`);
  });
  const common = quotients.reduce((g, q) => gcd(g, q.n), 0n);
  if (common !== 1n) throw new Error(`the period is not minimal: the gcd of period / length is ${common}`);
  const anchor = TA.instantTime(COINCIDENCE_ANCHOR);
  const timeOf = (k) => add(anchor, mul(rat(BigInt(k)), period));
  const last = timeOf(count - 1);
  if (!(cmp(last, TA.L) < 0)) throw new Error("the last point is beyond the timeline: the generated request would be refused");
  TA.assertAvailable(COINCIDENCE_DIVISIONS);
  return [
    {
      label: `coincidence, 16 cycles in five units, ${fmt(count)} points (TA, anchor bar 2 span 2, divisions [5, 6], nearest)`,
      request: envelope(TA, "coincidence", { cycleLengths: COINCIDENCE_CYCLES, anchor: COINCIDENCE_ANCHOR, count, divisions: COINCIDENCE_DIVISIONS, frameRounding: "nearest" }),
      verify(document, responseText) {
        expectKind(document, "coincidence-result", responseText);
        check("keys", Object.keys(document).sort(), ["kind", "periodFrames", "periodSeconds", "points", "unavailableSpans", "version"]);
        check("periodFrames", document.periodFrames, text(period));
        check("periodSeconds", document.periodSeconds, text(mul(period, rat(1n, TA.sr))));
        check("points.length", document.points?.length, count);
        for (let k = 0; k < count; k += 1) {
          const t = timeOf(k);
          // Every cycle is at phase 0 at every point: (t - anchor) is a whole number of every cycle.
          cycles.forEach((c, j) => {
            if (mul(sub(t, anchor), rat(c.d, c.n)).d !== 1n) throw new Error(`point ${k} is not a whole number of cycle ${j + 1} from the anchor: the recomputation is wrong`);
          });
          check(`points[${k}]`, document.points[k], TA.positionOfTime(t, COINCIDENCE_DIVISIONS));
        }
        check("unavailableSpans", document.unavailableSpans, []);
        return [
          `period ${text(period).numerator} frames = ${text(mul(period, rat(1n, TA.B.n))).numerator} bars: the BigInt lcm of the 16 lengths (lcm(a/b, c/d) = lcm(a, c) / gcd(b, d), folded); minimal, because the gcd of period / length over the 16 cycles is 1`,
          `${fmt(count)} of ${fmt(count)} points equal to anchor + k x period (k = 0 first, the anchor), each a whole number of every one of the 16 cycles from the anchor; the last is in bar ${TA.coordinateOfTime(last).bar}`,
          "periodSeconds equals the period over the sample rate; no periodSpans (not every cycle is in spans); unavailableSpans empty",
        ];
      },
    },
  ];
}

// ---- long-read --------------------------------------------------------------------

/** The ticks of one bar of TA with divisions [5, 6], derived from the rational model: offsets from the bar start, coordinates and divisions. */
function tickTemplate() {
  const divisions = [5, 6];
  TA.assertAvailable(divisions);
  const ticks = [];
  TA.SPAN_LENGTHS.forEach((length, j) => {
    const seen = new Set();
    for (const d of divisions) {
      for (let k = 0; k < d; k += 1) {
        const fraction = rat(BigInt(k), BigInt(d));
        const key = `${fraction.n}/${fraction.d}`;
        if (seen.has(key)) continue;
        seen.add(key);
        ticks.push({ span: j + 1, fraction, offset: add(TA.SPAN_STARTS[j], mul(fraction, length)) });
      }
    }
  });
  ticks.sort((a, b) => cmp(a.offset, b.offset));
  const offsets = ticks.map((tick) => {
    if (tick.offset.d !== 1n) throw new Error("a tick of TA is not on a whole frame: the integer model does not apply");
    return Number(tick.offset.n);
  });
  return { ticks, offsets, divisions };
}

function longRead(ctx, quick) {
  const { ticks, offsets, divisions } = tickTemplate();
  const PER_BAR = ticks.length; // 40
  const BAR_FRAMES = Number(TA.B.n);
  const TOTAL = PER_BAR * MAX_BAR; // 40,400,000
  const END = Number(TA.L.n); // 96,960,000,000, the endpoint of `time` (L is whole for TA); exact in a double (< 2^53)
  if (TA.L.d !== 1n || !Number.isSafeInteger(END)) throw new Error("the endpoint of TA is not a safe integer");
  const frameOfTick = (n) => Math.floor(n / PER_BAR) * BAR_FRAMES + offsets[n % PER_BAR];
  /** The number of ticks with frame < f. */
  const ticksBefore = (f) => {
    let lo = 0;
    let hi = TOTAL;
    while (lo < hi) {
      const mid = Math.floor((lo + hi) / 2);
      if (frameOfTick(mid) < f) lo = mid + 1;
      else hi = mid;
    }
    return lo;
  };
  const expectedPosition = (n) => {
    const tick = ticks[n % PER_BAR];
    const frame = frameOfTick(n);
    const members = divisions.filter((d) => mul(tick.fraction, rat(BigInt(d))).d === 1n);
    return {
      coordinate: { bar: Math.floor(n / PER_BAR) + 1, span: tick.span, fraction: text(tick.fraction) },
      time: { frame: String(frame), remainder: { numerator: "0", denominator: "1" } },
      elapsedSeconds: text(rat(BigInt(frame), TA.sr)),
      frames: [String(frame)],
      divisions: members,
    };
  };
  const stalls = [];
  const call = (request) => {
    const requestText = JSON.stringify(request);
    const { value: responseText, wallMs, cpuMs, stalled } = timed(() => ctx.bridge.handleRequest(requestText));
    return { responseText, elapsed: wallMs, cpuMs, stalled, requestBytes: bytesOf(requestText) };
  };
  const windowRequest = (f, e) => envelope(TA, "window", { window: { firstFrame: String(f), endFrameExclusive: String(e) }, divisions });
  const countRequest = (f, e) => envelope(TA, "count", { window: { firstFrame: String(f), endFrameExclusive: String(e) }, divisions });
  let countCalls = 0;
  let countMs = 0;
  const countOf = (f, e) => {
    const { responseText, elapsed, cpuMs, stalled } = call(countRequest(f, e));
    countCalls += 1;
    if (stalled) stalls.push({ what: "count request", wallMs: elapsed, cpuMs });
    countMs += stalled ? cpuMs : elapsed;
    const document = parseResponse(responseText);
    expectKind(document, "count-result", responseText);
    return Number(document.count);
  };

  // How many bytes a position takes where it is largest: the end of the timeline (11-digit frames, 7-digit bars).
  const probeFirst = END - 100 * BAR_FRAMES;
  const probe = call(windowRequest(probeFirst, END));
  const probePositions = ticksBefore(END) - ticksBefore(probeFirst);
  const bytesPerPosition = probe.responseText.length / probePositions;
  const target = Math.floor((0.9 * VIEWER_RESPONSE_CAP) / bytesPerPosition);

  /** The largest end e (a whole frame) with count(f, e) at most `target`: a binary search with `count` requests. */
  const windowEnd = (f) => {
    if (countOf(f, END) <= target) return END;
    let lo = f;
    let hi = END;
    while (hi - lo > 1) {
      const mid = Math.floor((lo + hi) / 2);
      if (countOf(f, mid) <= target) lo = mid;
      else hi = mid;
    }
    return lo;
  };

  // The span of the timeline the run reads: all of it, or in a quick run the first windows and the last ones.
  const approxWindowFrames = Math.floor((target / PER_BAR) * BAR_FRAMES);
  const segments = quick ? [[0, 3], [END - Math.floor(2.5 * approxWindowFrames), Infinity]] : [[0, Infinity]];
  const times = [];
  const sizes = [];
  const responseUnits = [];
  const requestSizes = [];
  let total = 0;
  let fullyCompared = 0;
  let index = 0;
  let lastEnd = 0;
  let sizingMs = 0;
  let verifyMs = 0;
  const failures = [];
  for (const [start, limit] of segments) {
    let f = start;
    for (let inSegment = 0; f < END && inSegment < limit; inSegment += 1, index += 1) {
      const sizingStart = performance.now();
      const e = windowEnd(f);
      sizingMs += performance.now() - sizingStart;
      if (e <= f) throw new Error(`no window starts at frame ${f}: one frame holds more than ${target} ticks`);
      const expectedCount = ticksBefore(e) - ticksBefore(f);
      const { responseText, elapsed, cpuMs: windowCpuMs, stalled: windowStalled, requestBytes } = call(windowRequest(f, e));
      if (windowStalled) stalls.push({ what: `window ${index}`, wallMs: elapsed, cpuMs: windowCpuMs });
      const verifyStart = performance.now();
      const engineCount = countOf(f, e);
      if (engineCount !== expectedCount) throw new Miss(`window ${index} [${f}, ${e}): count says ${engineCount}, the integer model ${expectedCount}`);
      if (expectedCount > target) throw new Miss(`window ${index} holds ${expectedCount} positions, more than the target ${target}`);
      if (responseText.length > VIEWER_RESPONSE_CAP) throw new Miss(`window ${index}: the response is ${responseText.length} UTF-16 code units, over the viewer cap ${VIEWER_RESPONSE_CAP}`);
      if (!responseText.startsWith(`{"kind":"window-result","version":"${VERSION}"`)) throw new Miss(`window ${index}: not a window-result (starts ${shorten(responseText.slice(0, 120))})`);
      // The number of positions in the text, without parsing it.
      let occurrences = 0;
      for (let at = responseText.indexOf('{"coordinate":'); at !== -1; at = responseText.indexOf('{"coordinate":', at + 1)) occurrences += 1;
      if (occurrences !== expectedCount) throw new Miss(`window ${index}: the text holds ${occurrences} positions, expected ${expectedCount}`);
      const isLast = e === END;
      if (quick || index % 50 === 0 || isLast) {
        const document = parseResponse(responseText);
        check("window", document.window, { firstFrame: String(f), endFrameExclusive: String(e), frameCount: String(e - f) });
        check("positions.length", document.positions?.length, expectedCount);
        const first = ticksBefore(f);
        document.positions.forEach((position, i) => check(`window ${index} positions[${i}]`, position, expectedPosition(first + i)));
        check("unavailableSpans", document.unavailableSpans, []);
        fullyCompared += 1;
      }
      if (!windowStalled) times.push(elapsed);
      sizes.push(expectedCount);
      responseUnits.push(responseText.length);
      requestSizes.push(requestBytes);
      total += expectedCount;
      lastEnd = e;
      f = e;
      verifyMs += performance.now() - verifyStart;
      // Progress on standard error (the report goes to standard output), so a long read can be told from a hung one.
      if (index % 100 === 0) {
        process.stderr.write(`${SCRIPT}: long-read window ${index} done at frame ${f} of ${END}; so far sizing ${ms(sizingMs)}, window calls ${ms(times.reduce((a, b) => a + b, 0))}, checks ${ms(verifyMs)}\n`);
      }
    }
  }
  if (lastEnd !== END) throw new Miss(`the last window ends at ${lastEnd}, not at the endpoint ${END}`);
  if (!quick && total !== TOTAL) throw new Miss(`the windows hold ${total} positions in all, expected ${TOTAL}`);
  return { times, sizes, responseUnits, requestSizes, total, fullyCompared, countCalls, countMs, target, bytesPerPosition, TOTAL, windows: sizes.length, probe, stalls };
}

// ---- Running a case ---------------------------------------------------------------

function stepsOf(kind, quick) {
  switch (kind) {
    case "window-cap":
      return windowCapSteps(quick);
    case "count-bars":
      return countBarsSteps();
    case "phase":
      return phaseSteps(quick);
    case "unphase":
      return unphaseSteps(quick);
    case "coincidence":
      return coincidenceSteps(quick);
    default:
      throw new Error(`no steps for ${kind}`);
  }
}

const LABELS = {
  "window-cap": "window at the positions limit, its refusal one window over, and count above the cap",
  "count-bars": "count over a million bars and the 64-value high-divisor workload",
  phase: "phase, 10,000 instants",
  unphase: "unphase, 10,000 items",
  coincidence: "coincidence, 16 cycles, 1,000 points",
  "long-read": "a 1,010,000-bar timeline read as windows sized by count",
};

function runCase(kind, packageDir, quick) {
  say(`==== ${LABELS[kind]}${quick ? " [QUICK: tiny size, not a measurement]" : ""} ====`);
  const rssAtStart = process.memoryUsage().rss;
  // The inputs are built and validated before the bridge is loaded: a request that is refused measures nothing.
  const steps = kind === "long-read" ? null : stepsOf(kind, quick);
  const { bridge, linearMemory } = loadBridge(packageDir);
  const ctx = { bridge, linearMemory };
  const memoryBefore = linearMemory();
  const rssBefore = process.memoryUsage().rss;
  let failure = null;
  let record;
  if (kind === "long-read") {
    record = runLongReadCase(ctx, quick, { rssAtStart, rssBefore, memoryBefore });
    failure = record.failure;
  } else {
    // The steps were built above (and validated); run them here.
    const { results, failure: stepFailure } = runPrebuilt(steps, ctx);
    failure = stepFailure;
    record = reportSteps(kind, results, ctx, { rssAtStart, rssBefore, memoryBefore, failure });
  }
  say(`CASE-JSON ${JSON.stringify(record)}`);
  return failure === null;
}

/** Runs steps that were already built. */
function runPrebuilt(steps, ctx) {
  const results = [];
  let failure = null;
  for (const step of steps) {
    const requestText = JSON.stringify(step.request);
    const requestBytes = bytesOf(requestText);
    if (requestBytes > MAX_REQUEST_BYTES) throw new Error(`${step.label}: the generated request is ${requestBytes} bytes, over ${MAX_REQUEST_BYTES}`);
    const first = timed(() => ctx.bridge.handleRequest(requestText));
    const responseText = first.value;
    const firstMs = first.wallMs;
    const linearAfterFirst = ctx.linearMemory();
    const responseBytes = bytesOf(responseText);
    const responseUtf16 = responseText.length;
    let checks = [];
    let secondMs = null;
    let secondStalled = false;
    let stepFailure = null;
    try {
      checks = step.verify(parseResponse(responseText), responseText);
      const second = timed(() => ctx.bridge.handleRequest(requestText));
      secondMs = second.wallMs;
      secondStalled = second.stalled;
      if (second.value !== responseText) throw new Miss("the second call returned different text from the first call");
    } catch (error) {
      stepFailure = error instanceof Miss ? `first miss: ${error.message}` : `error: ${error.message}`;
    }
    results.push({ label: step.label, requestBytes, responseBytes, responseUtf16, firstMs, secondMs, firstStalled: first.stalled, secondStalled, firstCpuMs: first.cpuMs, linearAfterFirst, linearAfterSecond: ctx.linearMemory(), checks, failure: stepFailure });
    if (stepFailure !== null) {
      failure = stepFailure;
      break;
    }
  }
  return { results, failure };
}

function reportSteps(kind, results, ctx, { rssAtStart, rssBefore, memoryBefore, failure }) {
  const memoryAfter = ctx.linearMemory();
  const maxRssKiB = process.resourceUsage().maxRSS;
  const rssAfter = process.memoryUsage().rss;
  say();
  say("CHECKS");
  for (const r of results) {
    say(`  [${r.label}]`);
    for (const line of r.checks) say(`    ${line}`);
    if (r.failure !== null) say(`    NOT PASSED: ${r.failure}`);
  }
  say();
  say("MEASURED (this run; Node, not a browser)");
  say(`  succeeded: ${failure === null ? "yes" : `no, ${failure}`}`);
  for (const r of results) {
    say(`  [${r.label}]`);
    say(`    request:  ${withMib(r.requestBytes)} in UTF-8 (the byte cap is ${fmt(MAX_REQUEST_BYTES)})`);
    say(`    response: ${withMib(r.responseBytes)} in UTF-8; ${fmt(r.responseUtf16)} UTF-16 code units (${((r.responseUtf16 / VIEWER_RESPONSE_CAP) * 100).toFixed(1)}% of the viewer worker's cap of ${fmt(VIEWER_RESPONSE_CAP)}; ${r.responseUtf16 <= VIEWER_RESPONSE_CAP ? "within" : "OVER"} the cap)`);
    say(`    handleRequest call time: first call ${ms(r.firstMs)}; second call (same request) ${r.secondMs === null ? "not run" : ms(r.secondMs)}; no verdict`);
    if (r.firstStalled || r.secondStalled) {
      say(`    STALLED: ${r.firstStalled ? `the first call took ${ms(r.firstMs)} by the wall clock but ${ms(r.firstCpuMs)} of CPU time` : "the second call took far longer by the wall clock than by CPU time"}: the machine was asleep or the process suspended; the figure above is NOT a timing. Run again with the machine kept awake.`);
    }
    say(`    WebAssembly linear memory after the first call ${withMib(r.linearAfterFirst)}; after the second ${withMib(r.linearAfterSecond)}`);
  }
  say("  WebAssembly linear memory of the module instance (the instance's exported memory, buffer.byteLength; it never shrinks, so the last figure is the case's peak):");
  say(`    before the first call:     ${withMib(memoryBefore)}`);
  say(`    after the last call:       ${withMib(memoryAfter)}`);
  say("  Node process resident set size (the whole process, a separate figure; never added to the linear memory):");
  say(`    at process start:          ${withMib(rssAtStart)}`);
  say(`    before the first call:     ${withMib(rssBefore)}`);
  say(`    after the last call:       ${withMib(rssAfter)}`);
  say(`    peak of the process:       ${withMib(maxRssKiB * 1024)}  (process.resourceUsage().maxRSS, ${fmt(maxRssKiB)} KiB; over the whole case, so it includes this script's own generation, parse and recomputation)`);
  say();
  return {
    case: kind,
    succeeded: failure === null,
    failure,
    steps: results.map((r) => ({ label: r.label, requestBytes: r.requestBytes, responseBytes: r.responseBytes, responseUtf16: r.responseUtf16, firstMs: Number(r.firstMs.toFixed(1)), secondMs: r.secondMs === null ? null : Number(r.secondMs.toFixed(1)), stalled: r.firstStalled || r.secondStalled, linearAfterFirst: r.linearAfterFirst, linearAfterSecond: r.linearAfterSecond })),
    linearMemoryBefore: memoryBefore,
    linearMemoryAfter: memoryAfter,
    rssAtStart,
    rssAfter,
    maxRssBytes: maxRssKiB * 1024,
  };
}

function runLongReadCase(ctx, quick, { rssAtStart, rssBefore, memoryBefore }) {
  let outcome = null;
  let failure = null;
  const started = performance.now();
  try {
    outcome = longRead(ctx, quick);
  } catch (error) {
    failure = error instanceof Miss ? `first miss: ${error.message}` : `error: ${error.message}`;
  }
  const wallMs = performance.now() - started;
  const memoryAfter = ctx.linearMemory();
  const maxRssKiB = process.resourceUsage().maxRSS;
  const rssAfter = process.memoryUsage().rss;
  say();
  say("CHECKS");
  let summary = null;
  if (outcome) {
    const sortedTimes = [...outcome.times].sort((a, b) => a - b);
    const sortedUnits = [...outcome.responseUnits].sort((a, b) => a - b);
    const sortedSizes = [...outcome.sizes].sort((a, b) => a - b);
    summary = {
      windows: outcome.windows,
      target: outcome.target,
      totalPositions: outcome.total,
      fullyCompared: outcome.fullyCompared,
      p50: nearestRank(sortedTimes, 50),
      p95: nearestRank(sortedTimes, 95),
      p99: nearestRank(sortedTimes, 99),
      worst: sortedTimes[sortedTimes.length - 1],
      minUnits: sortedUnits[0],
      maxUnits: sortedUnits[sortedUnits.length - 1],
      minPositions: sortedSizes[0],
      maxPositions: sortedSizes[sortedSizes.length - 1],
      countCalls: outcome.countCalls,
      countMs: outcome.countMs,
      timedWindows: outcome.times.length,
      stalls: outcome.stalls,
    };
    say(`  [read ${fmt(outcome.windows)} windows${quick ? " (QUICK: the first windows and the last ones only)" : " from the origin to the endpoint of the 1,010,000-bar timeline"}]`);
    say(`    probe: a 100-bar window at the end of the timeline took ${fmt(outcome.probe.responseText.length)} UTF-16 code units, ${outcome.bytesPerPosition.toFixed(1)} per position, so a window of at most ${fmt(outcome.target)} positions (90% of the cap at that size) is sized with count`);
    say(`    every window: ${fmt(outcome.countCalls)} count requests in all sized the windows (a binary search for the largest end with at most ${fmt(outcome.target)} positions) and the last count of each equals the integer model's count; the response text holds exactly that many positions; its length is within the cap`);
    say(`    ${fmt(outcome.fullyCompared)} windows (every 50th, the first and the last${quick ? "; in a quick run all" : ""}) compared in full with the integer recomputation, position by position`);
    say(`    the windows are consecutive and half-open (each starts at the previous end) and the last ends at the endpoint 96,960,000,000; ${quick ? "QUICK: the total is not checked" : `the counts add up to ${fmt(outcome.total)} = ${fmt(outcome.TOTAL)} (40 ticks x 1,010,000 bars)`}`);
  } else {
    say(`  NOT PASSED: ${failure}`);
  }
  say();
  say("MEASURED (this run; Node, not a browser)");
  say(`  succeeded: ${failure === null ? "yes" : `no, ${failure}`}`);
  if (summary) {
    say("  time per window (the `window` handleRequest call alone; the verification and the count requests are outside it), no verdict:");
    say(`    windows read: ${fmt(summary.windows)}; timed: ${fmt(summary.timedWindows)}; p50 ${msFine(summary.p50)}, p95 ${msFine(summary.p95)}, p99 ${msFine(summary.p99)}, worst ${msFine(summary.worst)}`);
    if (summary.stalls.length > 0) {
      say(`    STALLED: ${summary.stalls.length} call(s) took far longer by the wall clock than by CPU time (the machine was asleep or the process suspended) and are NOT in the figures above or below: ${summary.stalls.map((s) => `${s.what} wall ${ms(s.wallMs)} / CPU ${ms(s.cpuMs)}`).join("; ")}`);
    }
    say(`    positions a window: ${fmt(summary.minPositions)} to ${fmt(summary.maxPositions)}; response size a window: ${fmt(summary.minUnits)} to ${fmt(summary.maxUnits)} UTF-16 code units (largest ${((summary.maxUnits / VIEWER_RESPONSE_CAP) * 100).toFixed(1)}% of the viewer worker's cap of ${fmt(VIEWER_RESPONSE_CAP)})`);
    say(`    the count requests that sized the windows: ${fmt(summary.countCalls)} in all, ${ms(summary.countMs)} in all (${msFine(summary.countMs / summary.countCalls)} each)`);
    say(`    the whole read, wall time including the verification: ${ms(wallMs)}${summary.stalls.length > 0 ? " (includes the stalled time above)" : ""}`);
  }
  say("  WebAssembly linear memory of the module instance (the instance's exported memory, buffer.byteLength):");
  say(`    before the first call:     ${withMib(memoryBefore)}`);
  say(`    after the last call:       ${withMib(memoryAfter)}  (it never shrinks, so this is the peak)`);
  say("  Node process resident set size (a separate figure; never added to the linear memory):");
  say(`    at process start:          ${withMib(rssAtStart)}`);
  say(`    before the first call:     ${withMib(rssBefore)}`);
  say(`    after the last call:       ${withMib(rssAfter)}`);
  say(`    peak of the process:       ${withMib(maxRssKiB * 1024)}  (process.resourceUsage().maxRSS, ${fmt(maxRssKiB)} KiB; includes this script's own parsing and recomputation)`);
  say();
  return {
    case: "long-read",
    succeeded: failure === null,
    failure,
    summary: summary ? { ...summary, wallMs: Number(wallMs.toFixed(1)) } : null,
    linearMemoryBefore: memoryBefore,
    linearMemoryAfter: memoryAfter,
    rssAtStart,
    rssAfter,
    maxRssBytes: maxRssKiB * 1024,
  };
}

// ---- The parent: the hang guard and the cases -----------------------------------

function run(command, args) {
  try {
    return execFileSync(command, args, { encoding: "utf8" }).trim();
  } catch {
    return "unknown";
  }
}

function usage(message) {
  if (message) process.stderr.write(`${SCRIPT}: ${message}\n`);
  process.stderr.write(`usage: node measure/batch-wasm-0-4.mjs <package-dir> [--max-minutes <n>] [--quick] [--cases <a,b,...>]   (default ${DEFAULT_MAX_MINUTES} minutes, every case; cases: ${CASES.join(", ")})\n`);
  process.exit(2);
}

/** Runs one case in a child process, forwards its output, and returns its exit code and CASE-JSON record. */
function runChild(kind, packageDir, quick, setCurrent) {
  return new Promise((done) => {
    const child = spawn(process.execPath, [fileURLToPath(import.meta.url), packageDir], {
      stdio: ["ignore", "pipe", "inherit"],
      env: { ...process.env, [CASE_ENV]: kind, [QUICK_ENV]: quick ? "1" : "" },
    });
    setCurrent(child);
    let record = null;
    let pending = "";
    child.stdout.on("data", (chunk) => {
      pending += chunk.toString("utf8");
      const lines = pending.split("\n");
      pending = lines.pop();
      for (const line of lines) {
        if (line.startsWith("CASE-JSON ")) record = JSON.parse(line.slice("CASE-JSON ".length));
        else process.stdout.write(`${line}\n`);
      }
    });
    child.on("error", () => done({ code: 1, record }));
    child.on("exit", (status) => done({ code: status === null ? 1 : status, record }));
  });
}

function summaryTable(records) {
  say("SUMMARY of the measured figures (Node and the compiled WebAssembly bridge only; sizes in bytes, times in ms, no verdict)");
  say("  | case / step | request bytes | response bytes | response UTF-16 | first call | second call | linear memory after |");
  say("  |-------------|---------------|----------------|-----------------|------------|-------------|---------------------|");
  for (const kind of CASES) {
    const r = records[kind];
    if (!r) {
      say(`  | ${kind} | not run | | | | | |`);
    } else if (r.steps) {
      for (const s of r.steps) say(`  | ${s.label} | ${fmt(s.requestBytes)} | ${fmt(s.responseBytes)} | ${fmt(s.responseUtf16)} | ${s.firstMs}${s.stalled ? " (STALLED: not a timing)" : ""} | ${s.secondMs ?? "-"} | ${mib(s.linearAfterSecond)} |`);
    } else if (r.summary) {
      const s = r.summary;
      say(`  | long-read: ${fmt(s.windows)} windows, p50 / p95 / p99 / worst ${s.p50.toFixed(3)} / ${s.p95.toFixed(3)} / ${s.p99.toFixed(3)} / ${s.worst.toFixed(3)} ms | (see the case) | ${fmt(s.maxUnits)} (largest) | ${fmt(s.maxUnits)} (largest) | per window | - | ${mib(r.linearMemoryAfter)} |`);
    }
  }
  say();
  say("  | case | linear memory before | linear memory after (peak) | Node resident, peak of the process |");
  say("  |------|----------------------|----------------------------|------------------------------------|");
  for (const kind of CASES) {
    const r = records[kind];
    if (r) say(`  | ${kind} | ${mib(r.linearMemoryBefore)} | ${mib(r.linearMemoryAfter)} | ${mib(r.maxRssBytes)} |`);
  }
  say();
}

async function parent() {
  const argv = process.argv.slice(2);
  let minutes;
  try {
    minutes = parseMaxMinutes(argv, DEFAULT_MAX_MINUTES);
  } catch (error) {
    usage(error.message);
  }
  const quick = argv.includes("--quick");
  const casesAt = argv.indexOf("--cases");
  const selected = casesAt === -1 ? CASES : (argv[casesAt + 1] ?? "").split(",");
  if (selected.length === 0 || selected.some((name) => !CASES.includes(name))) usage(`--cases takes a comma-separated list from ${CASES.join(", ")}`);
  const positional = argv.filter((argument, index) => !argument.startsWith("--") && argv[index - 1] !== "--max-minutes" && argv[index - 1] !== "--cases");
  if (positional.length !== 1) usage("exactly one <package-dir> is needed");
  const packageDir = positional[0];
  let wasmSize;
  try {
    wasmSize = statSync(join(resolve(packageDir), "timetravel_bridge_bg.wasm"));
    readFileSync(join(resolve(packageDir), "timetravel_bridge.js"), "utf8");
  } catch (error) {
    usage(`${packageDir} is not a wasm-bindgen --target nodejs package of timetravel_bridge (${error.message})`);
  }

  const environment = {
    commit: run("git", ["rev-parse", "HEAD"]),
    uncommittedChanges: run("git", ["status", "--porcelain"]) === "" ? "none" : "YES",
    node: process.version,
    wasmBindgen: run("wasm-bindgen", ["--version"]),
    rustc: run("rustc", ["--version"]),
    machine: `${process.platform}/${process.arch}, ${os.cpus()[0]?.model ?? "unknown CPU"}, ${os.cpus().length} logical cores, ${(os.totalmem() / 1073741824).toFixed(0)} GiB`,
    wasmBytes: wasmSize.size,
    wasmWritten: wasmSize.mtime.toISOString(),
  };
  say(`${SCRIPT}: contract ${VERSION} bulk measurements through the compiled WebAssembly bridge, in Node ${process.version}.`);
  say("This is Node evidence, NOT browser evidence: no browser memory, browser timing or viewer behaviour is claimed.");
  say("This report holds Node/Wasm figures only; the native scheduling-preparation report is a separate report and none of its figures are here.");
  if (quick) say("QUICK SMOKE RUN: every case at a tiny size; these figures are not measurements.");
  say(`Commit (git rev-parse HEAD): ${environment.commit}; uncommitted changes in the working tree: ${environment.uncommittedChanges === "none" ? "none" : "YES (the binary may not match the commit)"}`);
  say(`Tools: ${environment.wasmBindgen}; ${environment.rustc}; machine ${environment.machine}`);
  say(`Package: ${packageDir}; timetravel_bridge_bg.wasm is ${fmt(wasmSize.size)} bytes, written ${environment.wasmWritten}. The .wasm does not record its commit: tie it to the commit above only if the build was made from this tree.`);
  say(`Hang guard: ${minutes} minutes for the whole run (--max-minutes), counted by the wall clock. A machine that goes to sleep during the run (a laptop on battery does) loses that time: keep it awake (on mains power, \`caffeinate -s\`), or the guard may stop a healthy run. A call that took far longer by the wall clock than by CPU time is flagged STALLED and is not taken for a timing.`);
  say();

  let current = null;
  const disarm = armHangGuard({
    script: SCRIPT,
    minutes,
    onStop: async () => {
      if (current) current.kill("SIGKILL");
    },
  });
  const records = {};
  let allPassed = true;
  for (const kind of selected) {
    const { code, record } = await runChild(kind, packageDir, quick, (child) => {
      current = child;
    });
    records[kind] = record;
    if (code !== 0) allPassed = false;
  }
  disarm();

  summaryTable(records);

  const windowCap = records["window-cap"]?.steps?.[0];
  say("CONTRACT FIGURES (computed by the contract, NOT measured; shown apart from the measured ones)");
  say("  | quantity | kind | value |");
  say("  |----------|------|-------|");
  say(`  | WI5b: the 200,000-position window, response bytes | computed | ${fmt(CONTRACT_FIGURES.windowCapResponseBytes)} |`);
  say(`  | the 64-value high-divisor workload: distinct reduced denominators | computed | ${fmt(CONTRACT_FIGURES.highDivisorDenominators)} |`);
  say(`  | the 64-value high-divisor workload: ticks a span, a bar, a million bars | computed | ${CONTRACT_FIGURES.highDivisorSpanCount}, ${CONTRACT_FIGURES.highDivisorPerBar}, ${CONTRACT_FIGURES.highDivisorMillionBars} |`);
  if (windowCap && !quick) {
    const diff = windowCap.responseBytes - CONTRACT_FIGURES.windowCapResponseBytes;
    say(`  comparison: the measured window response is ${fmt(windowCap.responseBytes)} bytes, the contract's computed figure ${fmt(CONTRACT_FIGURES.windowCapResponseBytes)}, difference ${diff >= 0 ? "+" : "-"}${fmt(Math.abs(diff))} bytes (a computed figure that counts a trailing newline is 1 byte longer than the bridge's text)`);
  }
  say();
  say("NOT MEASURED HERE: browser memory, browser timing, the viewer worker's behaviour with these operations, CLI timing, native timing. The viewer worker's response cap (8,388,608 UTF-16 code units) is a constraint for any viewer integration of these operations; the figures above say how each measured response compares with it.");
  say();

  const json = { script: SCRIPT, quick, passed: allPassed, environment, cases: records };
  say(allPassed ? `${SCRIPT}: every check passed.` : `${SCRIPT}: a check missed or a case failed; this is not a pass.`);
  say(`RESULT-JSON ${JSON.stringify(json)}`);
  process.exit(allPassed ? 0 : 1);
}

const kind = process.env[CASE_ENV];
if (kind === undefined) {
  await parent();
} else {
  if (!CASES.includes(kind)) usage(`${CASE_ENV} must be one of ${CASES.join(", ")}`);
  let passed = false;
  try {
    passed = runCase(kind, process.argv[2], process.env[QUICK_ENV] === "1");
  } catch (error) {
    process.stderr.write(`${SCRIPT}: ${kind}: ${error.message}\n`);
  }
  process.exit(passed ? 0 : 1);
}
