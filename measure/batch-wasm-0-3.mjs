// The contract 0.3 batches through the COMPILED WebAssembly bridge, in Node
// (plan Step 10). Not part of scripts/check.sh, not shipped, and not a browser
// run: Node's WebAssembly engine is V8's, but the page, the worker and the
// browser's memory accounting are not involved, so nothing here says anything
// about browser memory.
//
//   cargo build -p timetravel-bridge --target wasm32-unknown-unknown --release --locked
//   wasm-bindgen --target nodejs --no-typescript --out-name timetravel_bridge \
//     --out-dir target/batch-wasm-0-3/pkg target/wasm32-unknown-unknown/release/timetravel_bridge.wasm
//   node measure/batch-wasm-0-3.mjs target/batch-wasm-0-3/pkg [--max-minutes 10]
//
// Four cases, each in its own fresh Node process (so each has its own WebAssembly
// instance and its own resident memory; the linear memory never shrinks, so
// "after" is that case's peak):
//
//   locate      one 10,000-time `locate` request (timeline TB: 128 quarter-note BPM,
//               4/4, 44.1 kHz; divisions 5 and 7; frameRounding nearest; times near
//               ticks, bars 1 to 2,500). Every item must succeed and every point,
//               nearestTick and residual must equal an independent recomputation.
//   offset      the LARGEST VALID `offset` batch whose encoded request is at most
//               1,048,576 bytes, found here by construction (items are added until the
//               next one would pass the cap). Every item must succeed and every target
//               must equal an independent recomputation.
//   over-cap    that batch plus one more item: the refusal must be limit-exceeded,
//               limit request-bytes.
//   draft-offset  a DIAGNOSTIC, not a check: the offset generator exactly as the
//               accepted draft's model wrote it, to compare its computed figures with
//               this run. It reports what the engine says about that request.
//
// The recomputation is written here in BigInt rationals from the rules of the
// accepted draft (docs/proposals/contract-0.3.md, 2.3 to 2.6), with no engine or
// contract code: a time is an exact rational number of frames; the coordinate is
// found from the span lengths; the nearest tick is found by scanning EVERY tick of
// the bars around the time (the later tick on a tie); the residual is time - tick,
// in frames. The offset generator draws its amounts from Python's random.Random(7)
// as the draft's model did; a Mersenne Twister with Python's seeding is
// implemented below so the same request is built here (checked against values
// printed by Python, and against the draft's computed request size).
//
// Exit codes: 0 every check passed; 1 a check missed or a case failed; 2 usage;
// 3 the hang guard stopped the run (never a pass). The hang guard (--max-minutes,
// default 10) lives in the parent process, because a hung WebAssembly call blocks
// its own process's timers: the parent starts each case as a child process and
// kills it when the limit passes.
//
// Report sections: CHECKS, MEASURED (per case), then, after every case, COMPUTED
// (the draft's figures) and INFERRED (memory from a 0.2 ratio) in tables of their
// own, never mixed with the measured, and COMPARISON. The last line is
// `RESULT-JSON {...}`.

import { execFileSync, spawn } from "node:child_process";
import { readFileSync, statSync } from "node:fs";
import { createRequire } from "node:module";
import os from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { armHangGuard, parseMaxMinutes } from "./hang-guard.mjs";

const SCRIPT = "batch-wasm-0-3";
const DEFAULT_MAX_MINUTES = 10;
const CASE_ENV = "TT_BATCH_WASM_0_3_CASE";
const CASES = ["locate", "offset", "over-cap", "draft-offset"];

// ---- The timeline TB and the limits --------------------------------------------

const TIMES = 10000;
const SAMPLE_RATE = 44100n;
const TEMPO_BPM = 128n; // quarter-note beats per minute
const NOTE_VALUE = [1n, 4n]; // a quarter note is 1/4 of a whole note
const METER = [4n, 4n];
const GROUPING = [1n, 1n, 1n, 1n];
const DIVISIONS = [5, 7];
const MAX_BAR = 1010000;
const MAX_REQUEST_BYTES = 1048576;
const VIEWER_RESPONSE_CAP = 8388608; // UTF-16 code units, the viewer worker's cap

// Computed beforehand by the draft's independent Python model (docs/proposals/contract-0.3.md, 2.10).
// Response sizes there include the trailing newline the command line tool adds; the bridge returns the text without it.
const COMPUTED = {
  locate: { items: 10000, requestBytes: 705674, responseBytes: 6757228 },
  offset: { items: 6951, requestBytes: 1048442, responseBytes: 2045384, nextItemRequestBytes: 1048593 },
  offset10000Bound: 11315577, // THEORETICAL BOUND: a shape bound, no request reaches it
  offsetMostItemsUnderCap: 7331, // the smallest possible item, computed
};
// Inferred, not measured: the one measured 0.2 ratio of WebAssembly linear memory to encoded response bytes
// (75.06 MiB for a 13,002,077-byte reexpress response, 6.05 times).
const INFERRED_RATIO = 6.05;

// ---- Python's Mersenne Twister, to build the draft's random amounts -------------

/** random.Random(seed) for a non-negative integer seed, and randrange for a small range, as CPython does them. */
class PyRandom {
  constructor(seed) {
    this.mt = new Uint32Array(624);
    this.index = 624;
    const mt = this.mt;
    mt[0] = 19650218;
    for (let i = 1; i < 624; i += 1) {
      const prev = mt[i - 1] ^ (mt[i - 1] >>> 30);
      mt[i] = (Math.imul(1812433253, prev) + i) >>> 0;
    }
    const key = [seed];
    let i = 1;
    let j = 0;
    for (let k = Math.max(624, key.length); k > 0; k -= 1) {
      const prev = mt[i - 1] ^ (mt[i - 1] >>> 30);
      mt[i] = ((mt[i] ^ Math.imul(prev, 1664525)) + key[j] + j) >>> 0;
      i += 1;
      j += 1;
      if (i >= 624) {
        mt[0] = mt[623];
        i = 1;
      }
      if (j >= key.length) j = 0;
    }
    for (let k = 623; k > 0; k -= 1) {
      const prev = mt[i - 1] ^ (mt[i - 1] >>> 30);
      mt[i] = ((mt[i] ^ Math.imul(prev, 1566083941)) - i) >>> 0;
      i += 1;
      if (i >= 624) {
        mt[0] = mt[623];
        i = 1;
      }
    }
    mt[0] = 0x80000000;
  }

  next32() {
    const mt = this.mt;
    if (this.index >= 624) {
      for (let k = 0; k < 624; k += 1) {
        const y = (mt[k] & 0x80000000) | (mt[(k + 1) % 624] & 0x7fffffff);
        mt[k] = mt[(k + 397) % 624] ^ (y >>> 1) ^ (y & 1 ? 0x9908b0df : 0);
      }
      this.index = 0;
    }
    let y = mt[this.index];
    this.index += 1;
    y ^= y >>> 11;
    y ^= (y << 7) & 0x9d2c5680;
    y ^= (y << 15) & 0xefc60000;
    y ^= y >>> 18;
    return y >>> 0;
  }

  /** randrange(start, stop) for a width of 7 (three bits, rejecting 7), as CPython's _randbelow does. */
  randrange(start, stop) {
    const width = stop - start;
    const bits = width.toString(2).length;
    let r = this.next32() >>> (32 - bits);
    while (r >= width) r = this.next32() >>> (32 - bits);
    return start + r;
  }
}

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

// ---- The independent timeline model (the draft's 2.2) ---------------------------

// W = 60 x sampleRate / (T x v) frames, a span is W x its entry / the meter denominator, B = W x numerator / denominator.
const W = mul(rat(60n * SAMPLE_RATE, TEMPO_BPM), rat(NOTE_VALUE[1], NOTE_VALUE[0]));
const B = mul(W, rat(METER[0], METER[1]));
const SPAN_LENGTHS = GROUPING.map((g) => mul(W, rat(g, METER[1])));
const SPAN_STARTS = [];
{
  let at = rat(0n);
  for (const length of SPAN_LENGTHS) {
    SPAN_STARTS.push(at);
    at = add(at, length);
  }
  if (cmp(at, B) !== 0) throw new Error("the span lengths do not add up to the bar length: the recomputation's timeline is wrong");
}
/** A division d is available in span j when a step is one frame or more. */
const available = (j, d) => cmp(mul(SPAN_LENGTHS[j], rat(1n, BigInt(d))), rat(1n)) >= 0;

/** The exact time, in frames, of a coordinate (bar, span 1-based, fraction rational). */
function timeOfCoordinate(bar, span, fraction) {
  return add(add(mul(rat(BigInt(bar - 1)), B), SPAN_STARTS[span - 1]), mul(fraction, SPAN_LENGTHS[span - 1]));
}

/** The coordinate of a time t >= 0 (the draft's 2.3): later span on a boundary, later bar on a bar line. */
function coordinateOfTime(t) {
  const bar = floorRat(mul(t, rat(B.d, B.n))) + 1n;
  const inBar = sub(t, mul(rat(bar - 1n), B));
  let j = 0;
  while (j + 1 < SPAN_STARTS.length && cmp(inBar, SPAN_STARTS[j + 1]) >= 0) j += 1;
  const fraction = mul(sub(inBar, SPAN_STARTS[j]), rat(SPAN_LENGTHS[j].d, SPAN_LENGTHS[j].n));
  return { bar: Number(bar), span: j + 1, fraction };
}

/** A grid position of the time t, in the wire form of a resolve point; `nearest` is the frameRounding. */
function positionOfTime(t) {
  const c = coordinateOfTime(t);
  const frame = floorRat(t);
  const remainder = sub(t, rat(frame));
  const nearestFrame = floorRat(add(t, rat(1n, 2n)));
  const members = DIVISIONS.filter((d) => available(c.span - 1, d) && mul(c.fraction, rat(BigInt(d))).d === 1n);
  return {
    coordinate: { bar: c.bar, span: c.span, fraction: text(c.fraction) },
    time: { frame: String(frame), remainder: text(remainder) },
    elapsedSeconds: text(mul(t, rat(1n, SAMPLE_RATE))),
    frames: remainder.n === 0n ? [String(frame)] : [String(frame), String(frame + 1n)],
    nearestFrame: String(nearestFrame),
    divisions: members,
  };
}

/** Every tick of one bar, as offsets in frames from the bar's start: the points j/d of each span where d is available, without repeats. */
function tickTemplate() {
  const ticks = [];
  SPAN_LENGTHS.forEach((length, j) => {
    const seen = new Set();
    for (const d of DIVISIONS) {
      if (!available(j, d)) continue;
      for (let k = 0; k < d; k += 1) {
        const fraction = rat(BigInt(k), BigInt(d));
        const key = `${fraction.n}/${fraction.d}`;
        if (seen.has(key)) continue;
        seen.add(key);
        ticks.push({ span: j + 1, fraction, offset: add(SPAN_STARTS[j], mul(fraction, length)) });
      }
    }
  });
  return ticks;
}

// ---- The generated requests ------------------------------------------------------

const bytesOf = (value) => Buffer.byteLength(typeof value === "string" ? value : JSON.stringify(value), "utf8");

function timeline() {
  return {
    tempo: { value: String(TEMPO_BPM), note: "quarter" },
    meter: { numerator: Number(METER[0]), denominator: Number(METER[1]) },
    beatGrouping: GROUPING.map(Number),
    sampleRate: Number(SAMPLE_RATE),
  };
}

/** The draft's locate request: time i is the tick (bar 1 + i/4, span 1 + i mod 4, fraction (1 + i mod 6)/(7 or 5)) plus (i mod 3 - 1)/3 of a frame. */
function buildLocateRequest() {
  const times = [];
  for (let i = 0; i < TIMES; i += 1) {
    const bar = 1 + Math.floor(i / 4);
    const span = 1 + (i % 4);
    const fraction = rat(BigInt(1 + (i % 6)), i % 2 ? 7n : 5n);
    const t = add(timeOfCoordinate(bar, span, fraction), rat(BigInt((i % 3) - 1), 3n));
    const frame = floorRat(t);
    const remainder = sub(t, rat(frame));
    times.push(remainder.n === 0n ? { frame: String(frame) } : { frame: String(frame), remainder: text(remainder) });
  }
  return { version: "0.3", operation: "locate", ...timeline(), times, divisions: DIVISIONS, frameRounding: "nearest" };
}

/**
 * One offset item i. Bars from 2 up (no amount of -3/8 whole note can reach the origin). The amount is
 * randrange(-3, 4)/8 whole notes from Random(7), reduced. Variant "draft" is the draft's model exactly: the
 * fraction is (1 + i mod 6)/5 for even i, which is 5/5 = 1 for one even item in three. Variant "valid" uses
 * (1 + i mod 4)/5 there (1/5 to 4/5, as the 0.2 batch does), so every `from` fraction is below 1.
 */
function offsetItem(i, variant, rng) {
  const bar = 2 + Math.floor(i / 4);
  const span = 1 + (i % 4);
  const fraction =
    i % 2 ? rat(BigInt(1 + (i % 6)), 7n) : variant === "draft" ? rat(BigInt(1 + (i % 6)), 5n) : rat(BigInt(1 + (i % 4)), 5n);
  const amount = rat(BigInt(rng.randrange(-3, 4)), 8n);
  const json = { from: { bar, span, fraction: text(fraction) }, by: { amount: text(amount), unit: "whole-notes" } };
  return { bar, span, fraction, amount, json };
}

/**
 * The largest batch whose encoded request is at most 1,048,576 bytes: items are added in order until the next
 * one would pass the cap (the draft's loop). Returns the items, the item that did not fit and the sizes.
 */
function buildOffsetBatch(variant) {
  const rng = new PyRandom(7);
  const envelope = { version: "0.3", operation: "offset", ...timeline(), items: [], divisions: DIVISIONS, frameRounding: "nearest" };
  const envelopeBytes = bytesOf(envelope);
  const metas = [];
  let used = envelopeBytes;
  for (let i = 0; ; i += 1) {
    const meta = offsetItem(i, variant, rng);
    const addBytes = bytesOf(meta.json) + (metas.length > 0 ? 1 : 0);
    if (used + addBytes > MAX_REQUEST_BYTES) {
      return { envelope, envelopeBytes, metas, next: meta, nextAddBytes: addBytes, requestBytes: used };
    }
    metas.push(meta);
    used += addBytes;
  }
}

const requestOf = (batch, extra = []) => ({ ...batch.envelope, items: [...batch.metas, ...extra].map((m) => m.json) });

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
  check("version", document.version, "0.3");
};

/** The time in frames of a request time entry, read back from the request text itself (not from the generator). */
const timeOfRequestItem = (item) => add(rat(BigInt(item.frame)), item.remainder ? parseText(item.remainder) : rat(0n));

/** Every input must be valid before the call: a request that is refused measures nothing. */
function assertValidLocate(request, requestText) {
  const canonical = /^(0|[1-9][0-9]*)$/;
  if (request.times.length !== TIMES) throw new Error(`generated ${request.times.length} times, expected ${TIMES}`);
  request.times.forEach((item, i) => {
    if (!canonical.test(item.frame)) throw new Error(`times[${i}]: frame is not canonical decimal text`);
    if (item.remainder) {
      const r = parseText(item.remainder);
      if (!(r.n >= 0n && cmp(r, rat(1n)) < 0)) throw new Error(`times[${i}]: the remainder is not in [0, 1)`);
    }
  });
  const bytes = bytesOf(requestText);
  if (!(bytes <= MAX_REQUEST_BYTES)) throw new Error(`the request is ${bytes} bytes, over ${MAX_REQUEST_BYTES}`);
  return bytes;
}

/** Every `from` must be a valid coordinate and every target at or after the origin and in a bar of 1,010,000 or less. */
function assertValidOffset(metas) {
  metas.forEach((m, i) => {
    if (!(m.fraction.n >= 0n && cmp(m.fraction, rat(1n)) < 0)) throw new Error(`items[${i}]: the from fraction ${m.fraction.n}/${m.fraction.d} is not below 1`);
    if (!(m.bar >= 1 && m.bar <= MAX_BAR) || !(m.span >= 1 && m.span <= SPAN_LENGTHS.length)) throw new Error(`items[${i}]: from bar or span is out of range`);
    const target = add(timeOfCoordinate(m.bar, m.span, m.fraction), mul(m.amount, W));
    if (target.n < 0n) throw new Error(`items[${i}]: the target is before the origin`);
    if (coordinateOfTime(target).bar > MAX_BAR) throw new Error(`items[${i}]: the target is in a bar above ${MAX_BAR}`);
  });
}

/** The `locate` check. Returns the counts. */
function verifyLocate(responseText, request) {
  const document = parseResponse(responseText);
  expectKind(document, "locate-result", responseText);
  check("keys", Object.keys(document).sort(), ["kind", "located", "unavailableSpans", "version"]);
  check("located.length", document.located?.length, TIMES);
  SPAN_LENGTHS.forEach((_, j) =>
    DIVISIONS.forEach((d) => {
      if (!available(j, d)) throw new Error(`division ${d} is not available in span ${j + 1}: the empty unavailableSpans expectation would be wrong`);
    }),
  );

  const ticks = tickTemplate();
  const times = request.times.map(timeOfRequestItem);
  // Every time and every tick as an integer over one common denominator, so the scan over all ticks is exact and fast.
  let den = B.d;
  for (const tick of ticks) den = lcm(den, tick.offset.d);
  for (const t of new Set(times.map((x) => x.d))) den = lcm(den, t);
  const scaled = (x) => x.n * (den / x.d);
  const barScaled = scaled(B);
  const tickScaled = ticks.map((tick) => scaled(tick.offset));

  let exactTicks = 0;
  let ties = 0;
  let acrossBar = 0;
  for (let i = 0; i < TIMES; i += 1) {
    const t = times[i];
    const ts = scaled(t);
    const bar = coordinateOfTime(t).bar;
    let best = null;
    let tied = false;
    for (let bb = Math.max(1, bar - 1); bb <= bar + 1; bb += 1) {
      for (let k = 0; k < ticks.length; k += 1) {
        const tick = BigInt(bb - 1) * barScaled + tickScaled[k];
        const distance = ts > tick ? ts - tick : tick - ts;
        if (best === null || distance < best.distance) {
          best = { distance, tick, bar: bb, k };
          tied = false;
        } else if (distance === best.distance) {
          tied = true;
          if (tick > best.tick) best = { distance, tick, bar: bb, k }; // the later tick on a tie
        }
      }
    }
    if (best.bar > MAX_BAR) throw new Error(`time ${i}: the nearest tick is in bar ${best.bar}, above the limit: the generated input is not valid`);
    if (best.distance === 0n) exactTicks += 1;
    if (tied) ties += 1;
    if (best.bar !== bar) acrossBar += 1;
    const tickTime = rat(best.tick, den);
    const nearestTick = positionOfTime(tickTime);
    // Self-check of the recomputation: locating the tick's time gives the tick of the template.
    const tk = ticks[best.k];
    if (nearestTick.coordinate.bar !== best.bar || nearestTick.coordinate.span !== tk.span || nearestTick.coordinate.fraction.numerator !== String(tk.fraction.n) || nearestTick.coordinate.fraction.denominator !== String(tk.fraction.d)) {
      throw new Error(`time ${i}: the recomputation disagrees with itself about the nearest tick's coordinate`);
    }
    // The point's time is the time given, read back from the request.
    const given = request.times[i];
    const entry = document.located[i];
    check(`located[${i}].point.time.frame`, entry?.point?.time?.frame, given.frame);
    check(`located[${i}].point.time.remainder`, entry.point.time.remainder, given.remainder ?? { numerator: "0", denominator: "1" });
    check(`located[${i}]`, entry, { point: positionOfTime(t), nearestTick, residual: text(rat(ts - best.tick, den)) });
  }
  check("unavailableSpans", document.unavailableSpans, []);
  return { located: TIMES, ticksPerBar: ticks.length, exactTicks, ties, acrossBar };
}

/** The `offset` check: resolve `from`, add amount x W frames, re-express the target as a coordinate. */
function verifyOffset(responseText, metas) {
  const document = parseResponse(responseText);
  expectKind(document, "offset-result", responseText);
  check("keys", Object.keys(document).sort(), ["kind", "points", "unavailableSpans", "version"]);
  check("points.length", document.points?.length, metas.length);
  let zero = 0;
  let acrossBar = 0;
  metas.forEach((m, i) => {
    const from = timeOfCoordinate(m.bar, m.span, m.fraction);
    const target = add(from, mul(m.amount, W));
    if (m.amount.n === 0n) zero += 1;
    const expected = positionOfTime(target);
    if (expected.coordinate.bar !== m.bar) acrossBar += 1;
    check(`points[${i}]`, document.points[i], expected);
  });
  check("unavailableSpans", document.unavailableSpans, []);
  return { points: metas.length, zeroOffsets: zero, targetsInAnotherBar: acrossBar };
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

const LABELS = {
  locate: "locate, 10,000 times, divisions 5 and 7, nearest (the typical batch)",
  offset: "offset, the largest valid batch under the byte cap (found by construction)",
  "over-cap": "offset, that batch plus one more item (one item over the encoded byte cap)",
  "draft-offset": "offset, the draft's generator exactly as its model wrote it (a DIAGNOSTIC, not a check)",
};

function runCase(kind, packageDir) {
  say(`==== ${LABELS[kind]} ====`);
  const rssAtStart = process.memoryUsage().rss;

  // Inputs, built and validated before the bridge is loaded.
  let request;
  let batch = null;
  let metas = null;
  let preChecks = [];
  if (kind === "locate") {
    request = buildLocateRequest();
  } else {
    batch = buildOffsetBatch(kind === "draft-offset" ? "draft" : "valid");
    metas = batch.metas;
    request = kind === "over-cap" ? requestOf(batch, [batch.next]) : requestOf(batch);
  }
  const requestText = JSON.stringify(request);
  const requestBytes = bytesOf(requestText);
  if (kind === "locate") {
    assertValidLocate(request, requestText);
    preChecks = [`${fmt(TIMES)} times, every frame canonical decimal text, every remainder in [0, 1), request ${fmt(requestBytes)} bytes, at most ${fmt(MAX_REQUEST_BYTES)}`];
  } else if (kind === "offset") {
    if (requestBytes !== batch.requestBytes) throw new Error(`the encoded request is ${requestBytes} bytes but the construction counted ${batch.requestBytes}`);
    assertValidOffset(metas);
    if (!(requestBytes <= MAX_REQUEST_BYTES) || !(requestBytes + batch.nextAddBytes > MAX_REQUEST_BYTES)) throw new Error("the batch is not the largest one under the cap");
    preChecks = [
      `${fmt(metas.length)} items, every from fraction below 1, bars ${metas[0].bar} to ${metas[metas.length - 1].bar}, every target at or after the origin and in a bar of ${fmt(MAX_BAR)} or less`,
      `request ${fmt(requestBytes)} bytes, at most ${fmt(MAX_REQUEST_BYTES)}; the next item (${fmt(batch.nextAddBytes)} bytes with its comma) would make it ${fmt(requestBytes + batch.nextAddBytes)}, over the cap`,
    ];
  } else if (kind === "over-cap") {
    if (!(requestBytes > MAX_REQUEST_BYTES)) throw new Error(`the over-cap request is ${requestBytes} bytes, not over ${MAX_REQUEST_BYTES}`);
    preChecks = [`${fmt(metas.length + 1)} items (the largest batch of ${fmt(metas.length)} plus one); request ${fmt(requestBytes)} bytes, ${fmt(requestBytes - MAX_REQUEST_BYTES)} over ${fmt(MAX_REQUEST_BYTES)}`];
  } else {
    preChecks = [`${fmt(metas.length)} items from the draft's generator; request ${fmt(requestBytes)} bytes`];
  }

  const { bridge, linearMemory } = loadBridge(packageDir);

  // The cold call: the first call of a fresh instance; its text is the one checked.
  const memoryBefore = linearMemory();
  const rssBefore = process.memoryUsage().rss;
  const coldStart = performance.now();
  const responseText = bridge.handleRequest(requestText);
  const coldMs = performance.now() - coldStart;
  const memoryAfterCold = linearMemory();
  const rssAfter = process.memoryUsage().rss;
  const responseBytes = bytesOf(responseText);
  const responseUtf16 = responseText.length; // JS string length counts UTF-16 code units, the unit of the viewer worker's cap

  let counts = null;
  let failure = null;
  let diagnostic = null;
  try {
    if (kind !== "over-cap" && memoryAfterCold < responseBytes) {
      throw new Error(`the linear memory read (${memoryAfterCold}) is smaller than the response (${responseBytes}): the accessor is not the instance that ran`);
    }
    if (kind === "locate") counts = verifyLocate(responseText, request);
    else if (kind === "offset") counts = verifyOffset(responseText, metas);
    else if (kind === "over-cap") {
      const document = parseResponse(responseText);
      check("response", document, {
        kind: "error",
        version: "0.1",
        code: "limit-exceeded",
        limit: { name: "request-bytes", value: String(MAX_REQUEST_BYTES) },
        message: `The request is larger than the limit of ${MAX_REQUEST_BYTES} bytes.`,
      });
      counts = { refused: true };
    } else {
      // The diagnostic: report, do not judge.
      const document = parseResponse(responseText);
      const bad = metas.map((m, i) => (cmp(m.fraction, rat(1n)) >= 0 ? i : -1)).filter((i) => i >= 0);
      // What the draft's model computed: the same independent recomputation applied to ALL of the draft's items, taking a
      // fraction of 1 as the model did (the time of (bar, span, 1) is the start of the next span). Its size is the draft's figure.
      const modelResponse = {
        kind: "offset-result",
        version: "0.3",
        points: metas.map((m) => positionOfTime(add(timeOfCoordinate(m.bar, m.span, m.fraction), mul(m.amount, W)))),
        unavailableSpans: [],
      };
      diagnostic = {
        modelResponseBytesWithNewline: bytesOf(modelResponse) + 1,
        kind: document.kind,
        code: document.code,
        field: document.field,
        rule: document.rule,
        message: document.message,
        itemsWithFractionOneOrMore: bad.length,
        firstSuchItem: bad.length > 0 ? bad[0] : null,
        itemsInBatch: metas.length,
      };
      counts = { diagnostic: true };
    }
  } catch (error) {
    failure = error instanceof Miss ? `first miss: ${error.message}` : `error: ${error.message}`;
  }

  // One warm call (same request, same instance), timed with no verdict; it must return the same text.
  let warmMs = null;
  let warmSame = null;
  if (failure === null) {
    const start = performance.now();
    const again = bridge.handleRequest(requestText);
    warmMs = performance.now() - start;
    warmSame = again === responseText;
    if (!warmSame) failure = "first miss: the warm call returned different text from the cold call";
  }
  const memoryAfterWarm = linearMemory();
  const maxRssKiB = process.resourceUsage().maxRSS;

  say();
  say("CHECKS");
  for (const line of preChecks) say(`  input checked before the call: ${line}`);
  if (counts && kind === "locate") {
    say("  kind and version: locate-result, 0.3; key sets of the result and of every located entry exactly {point, nearestTick, residual}; unavailableSpans empty (every requested division is available in every span of TB)");
    say(`  located: ${fmt(counts.located)} of ${fmt(TIMES)} equal to the independent BigInt recomputation, in request order (item i answers time i: the point's time frame and remainder equal the request's)`);
    say(`  per item: point, nearestTick and residual all equal; the nearest tick is the least distance over EVERY tick of the bars around the time (${counts.ticksPerBar} ticks per bar), the later tick on a tie`);
    say(`  coverage of the rules inside this batch: ${fmt(counts.exactTicks)} times that are themselves ticks (residual 0), ${fmt(counts.ties)} exact ties, ${fmt(counts.acrossBar)} nearest ticks in another bar than the time`);
  } else if (counts && kind === "offset") {
    say("  kind and version: offset-result, 0.3; key sets of the result and of every point exactly the resolve-point shape; unavailableSpans empty");
    say(`  points: ${fmt(counts.points)} of ${fmt(metas.length)} equal to the independent BigInt recomputation, in request order (the target is from + amount x W frames, W = ${W.n}/${W.d}, re-expressed as a coordinate)`);
    say(`  coverage of the rules inside this batch: ${fmt(counts.zeroOffsets)} offsets of 0, ${fmt(counts.targetsInAnotherBar)} targets in another bar than their source`);
  } else if (counts && kind === "over-cap") {
    say('  the response equals the 0.1-envelope error {"kind":"error","version":"0.1","code":"limit-exceeded","limit":{"name":"request-bytes","value":"1048576"}} with its message');
  } else if (counts) {
    say(`  not a check. The engine answered: kind ${diagnostic.kind}${diagnostic.code ? `, code ${diagnostic.code}, rule ${diagnostic.rule ?? "-"}, field ${diagnostic.field ?? "-"}` : ""}`);
    if (diagnostic.message) say(`  message: ${diagnostic.message}`);
    say(`  items of the draft's batch whose from fraction is 1 or more: ${fmt(diagnostic.itemsWithFractionOneOrMore)} of ${fmt(diagnostic.itemsInBatch)}${diagnostic.firstSuchItem === null ? "" : `, the first is items[${diagnostic.firstSuchItem}]`}`);
    say(`  this script's recomputation, applied to every one of those items as the draft's model did, gives a response of ${fmt(diagnostic.modelResponseBytesWithNewline)} bytes with the trailing newline (the draft computed ${fmt(COMPUTED.offset.responseBytes)})`);
  } else {
    say(`  not completed: ${failure}`);
  }
  if (warmSame !== null) say(`  the warm call returned the cold call's text byte for byte: ${warmSame ? "yes" : "no"}`);

  say();
  say("MEASURED (this run; Node, not a browser)");
  say(`  succeeded: ${failure === null ? "yes" : `no, ${failure}`}`);
  say(`  request: ${withMib(requestBytes)} in UTF-8`);
  say(`  response: ${withMib(responseBytes)} in UTF-8; ${fmt(responseUtf16)} UTF-16 code units`);
  say(`  against the viewer worker's response cap of ${fmt(VIEWER_RESPONSE_CAP)} UTF-16 code units: the response is ${(responseUtf16 / VIEWER_RESPONSE_CAP * 100).toFixed(1)}% of it, ${responseUtf16 <= VIEWER_RESPONSE_CAP ? "within" : "OVER"} the cap`);
  say("  WebAssembly linear memory of the module instance (the instance's exported memory, buffer.byteLength):");
  say(`    before the call:           ${withMib(memoryBefore)}`);
  say(`    after the cold call:       ${withMib(memoryAfterCold)}`);
  say(`    after the warm call:       ${withMib(memoryAfterWarm)}  (it never shrinks, so this is the peak)`);
  say("  Node process resident set size (the whole process, a separate figure; never added to the linear memory):");
  say(`    at process start:          ${withMib(rssAtStart)}`);
  say(`    before the call:           ${withMib(rssBefore)}`);
  say(`    after the cold call:       ${withMib(rssAfter)}`);
  say(`    peak of the process:       ${withMib(maxRssKiB * 1024)}  (process.resourceUsage().maxRSS, ${fmt(maxRssKiB)} KiB; over the whole case, so it includes this script's own generation, parse and recomputation)`);
  say("  handleRequest call time (the text in, the text out; no JSON.parse), no verdict:");
  say(`    cold call:                 ${ms(coldMs)}`);
  say(`    one warm call:             ${warmMs === null ? "not run" : ms(warmMs)}`);
  say();

  // For the parent's comparison tables and the final JSON line.
  say(
    `CASE-JSON ${JSON.stringify({
      case: kind,
      succeeded: failure === null,
      failure,
      items: kind === "locate" ? TIMES : kind === "over-cap" ? metas.length + 1 : metas.length,
      requestBytes,
      responseBytes,
      responseUtf16,
      responseVersusViewerCap: Number((responseUtf16 / VIEWER_RESPONSE_CAP).toFixed(4)),
      linearMemoryBefore: memoryBefore,
      linearMemoryAfterCold: memoryAfterCold,
      linearMemoryAfterWarm: memoryAfterWarm,
      rssAtStart,
      rssAfterCold: rssAfter,
      maxRssBytes: maxRssKiB * 1024,
      coldMs: Number(coldMs.toFixed(1)),
      warmMs: warmMs === null ? null : Number(warmMs.toFixed(1)),
      largestBatchNextItemRequestBytes: kind === "offset" ? requestBytes + batch.nextAddBytes : undefined,
      counts,
      diagnostic,
    })}`,
  );
  return failure === null;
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
  process.stderr.write(`usage: node measure/batch-wasm-0-3.mjs <package-dir> [--max-minutes <n>]   (default ${DEFAULT_MAX_MINUTES})\n`);
  process.exit(2);
}

/** Runs one case in a child process, forwards its output, and returns its exit code and CASE-JSON record. */
function runChild(kind, packageDir, setCurrent) {
  return new Promise((done) => {
    const child = spawn(process.execPath, [fileURLToPath(import.meta.url), packageDir], {
      stdio: ["ignore", "pipe", "inherit"],
      env: { ...process.env, [CASE_ENV]: kind },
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

  const environment = {
    commit: run("git", ["rev-parse", "HEAD"]),
    sourceChangesUnderCrates: run("git", ["status", "--porcelain", "--", "crates"]) === "" ? "none" : "YES",
    node: process.version,
    wasmBindgen: run("wasm-bindgen", ["--version"]),
    rustc: run("rustc", ["--version"]),
    machine: `${process.platform}/${process.arch}, ${os.cpus()[0]?.model ?? "unknown CPU"}`,
    wasmBytes: wasmSize.size,
    wasmWritten: wasmSize.mtime.toISOString(),
  };
  say(`${SCRIPT}: contract 0.3 batches through the compiled WebAssembly bridge, in Node ${process.version}.`);
  say("This is Node evidence, NOT browser evidence: no browser memory, browser timing or viewer behaviour is claimed.");
  say(`Repository HEAD now: ${environment.commit}; uncommitted changes under crates/: ${environment.sourceChangesUnderCrates === "none" ? "none" : "YES (the binary may not match HEAD)"}`);
  say(`Tools: ${environment.wasmBindgen}; ${environment.rustc}; ${environment.machine}`);
  say(`Package: ${packageDir}; timetravel_bridge_bg.wasm is ${fmt(wasmSize.size)} bytes, written ${environment.wasmWritten}. The .wasm does not record its commit: tie it to HEAD only if the build was made from this tree.`);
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
  const records = {};
  let allPassed = true;
  for (const kind of CASES) {
    const { code, record } = await runChild(kind, packageDir, (child) => {
      current = child;
    });
    records[kind] = record;
    // The diagnostic is reported, never judged; the three checked cases must pass.
    if (code !== 0 && kind !== "draft-offset") allPassed = false;
    if (code !== 0 && kind === "draft-offset" && record === null) allPassed = false;
  }
  disarm();

  const L = records.locate;
  const O = records.offset;
  const C = records["over-cap"];
  const D = records["draft-offset"];

  // ---- COMPUTED: the accepted draft's figures, not measured ----
  say("COMPUTED (the accepted draft's own figures from its independent Python model; NOT measured)");
  say("  | quantity                                                    | kind     | value |");
  say("  |-------------------------------------------------------------|----------|-------|");
  say(`  | locate, 10,000 times: request bytes                         | computed | ${fmt(COMPUTED.locate.requestBytes)} |`);
  say(`  | locate, 10,000 times: response bytes (with trailing newline) | computed | ${fmt(COMPUTED.locate.responseBytes)} |`);
  say(`  | offset, ${fmt(COMPUTED.offset.items)} items: request bytes                          | computed | ${fmt(COMPUTED.offset.requestBytes)} (the next item would make it ${fmt(COMPUTED.offset.nextItemRequestBytes)}) |`);
  say(`  | offset, ${fmt(COMPUTED.offset.items)} items: response bytes (with trailing newline) | computed | ${fmt(COMPUTED.offset.responseBytes)} |`);
  say(`  | offset, 10,000 items: output bytes                          | computed | ${fmt(COMPUTED.offset10000Bound)}: THEORETICAL BOUND ONLY, no request reaches it (at most ${fmt(COMPUTED.offsetMostItemsUnderCap)} items fit under the byte cap) |`);
  say();

  // ---- INFERRED: memory from the measured 0.2 ratio, not measured for 0.3 ----
  const inferredLocate = (COMPUTED.locate.responseBytes * INFERRED_RATIO) / 1048576;
  const inferredOffset = (COMPUTED.offset.responseBytes * INFERRED_RATIO) / 1048576;
  say("INFERRED (WebAssembly linear memory scaled from the one measured 0.2 ratio of 6.05 x the encoded response bytes; NOT measured for 0.3)");
  say("  | quantity                                         | kind     | value |");
  say("  |--------------------------------------------------|----------|-------|");
  say(`  | locate, 10,000 times: linear memory               | inferred | about ${inferredLocate.toFixed(1)} MiB |`);
  say(`  | offset, ${fmt(COMPUTED.offset.items)} items: linear memory                   | inferred | about ${inferredOffset.toFixed(1)} MiB |`);
  say();

  // ---- COMPARISON: one line per figure, the sources stay in their own tables ----
  say("COMPARISON (computed against measured; one line per figure)");
  say("  (the computed response sizes count the trailing newline the command line tool adds; the bridge returns the text without it, so a measured response is expected to be 1 byte shorter)");
  const diff = (measured, expected) => `${measured - expected >= 0 ? "+" : "-"}${fmt(Math.abs(measured - expected))} bytes`;
  if (L) {
    say(`  locate request:  measured ${fmt(L.requestBytes)}, computed ${fmt(COMPUTED.locate.requestBytes)}, difference ${diff(L.requestBytes, COMPUTED.locate.requestBytes)}`);
    say(`  locate response: measured ${fmt(L.responseBytes)}, computed ${fmt(COMPUTED.locate.responseBytes)}, difference ${diff(L.responseBytes, COMPUTED.locate.responseBytes)} (expected -1 for the newline)`);
    const mibNow = L.linearMemoryAfterWarm / 1048576;
    say(`  locate linear memory: measured ${mib(L.linearMemoryAfterWarm)}, inferred about ${inferredLocate.toFixed(1)} MiB (${(L.linearMemoryAfterWarm / L.responseBytes).toFixed(2)} x the measured response bytes; ${mibNow >= inferredLocate ? "above" : "below"} the inference)`);
  }
  if (O) {
    say(`  offset items:    found ${fmt(O.items)} by construction, computed example ${fmt(COMPUTED.offset.items)}, difference ${O.items - COMPUTED.offset.items >= 0 ? "+" : "-"}${fmt(Math.abs(O.items - COMPUTED.offset.items))} items`);
    say(`  offset request:  measured ${fmt(O.requestBytes)}, computed ${fmt(COMPUTED.offset.requestBytes)}, difference ${diff(O.requestBytes, COMPUTED.offset.requestBytes)}`);
    say(`  offset response: measured ${fmt(O.responseBytes)}, computed ${fmt(COMPUTED.offset.responseBytes)}, difference ${diff(O.responseBytes, COMPUTED.offset.responseBytes)} (expected -1 for the newline; a different item count changes it)`);
    say(`  offset linear memory: measured ${mib(O.linearMemoryAfterWarm)}, inferred about ${inferredOffset.toFixed(1)} MiB (${(O.linearMemoryAfterWarm / O.responseBytes).toFixed(2)} x the measured response bytes)`);
  }
  if (D?.diagnostic) {
    const d = D.diagnostic;
    say(`  the draft's generator: ${fmt(D.items)} items (computed ${fmt(COMPUTED.offset.items)}), request ${fmt(D.requestBytes)} bytes (computed ${fmt(COMPUTED.offset.requestBytes)}), difference ${diff(D.requestBytes, COMPUTED.offset.requestBytes)}; ${fmt(d.itemsWithFractionOneOrMore)} of its items have a from fraction of 1 or more (the first is items[${d.firstSuchItem}]); the engine answered ${d.kind}${d.code ? ` ${d.code}/${d.rule ?? "-"} at ${d.field ?? "-"}` : ""}`);
    say(`  the draft's offset response: this script's recomputation for the draft's own items ${fmt(d.modelResponseBytesWithNewline)} bytes, the draft's computed figure ${fmt(COMPUTED.offset.responseBytes)}, difference ${diff(d.modelResponseBytesWithNewline, COMPUTED.offset.responseBytes)}; the valid batch's measured response differs from the draft's figure ${d.modelResponseBytesWithNewline === COMPUTED.offset.responseBytes ? `because ${fmt(d.itemsWithFractionOneOrMore)} of the draft's items were not valid requests (the recomputation reproduces the draft's figure exactly for the draft's own items)` : "and the recomputation does NOT reproduce the draft's figure for the draft's own items: unexplained"}`);
  }
  say();
  say("NOT MEASURED HERE: browser memory, browser timing, the viewer worker's behaviour with these operations, CLI timing. The viewer worker's response cap (8,388,608 UTF-16 code units) is a constraint for any future viewer integration of these operations; the figure above says how each measured response compares with it.");
  say();

  const json = {
    script: SCRIPT,
    passed: allPassed,
    environment,
    cases: records,
    computed: COMPUTED,
    inferred: { ratio: INFERRED_RATIO, locateMiB: Number(inferredLocate.toFixed(1)), offsetMiB: Number(inferredOffset.toFixed(1)) },
  };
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
    passed = runCase(kind, process.argv[2]);
  } catch (error) {
    process.stderr.write(`${SCRIPT}: ${kind}: ${error.message}\n`);
  }
  process.exit(passed ? 0 : 1);
}
