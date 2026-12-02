// The keyboard-latency script (NFR3.2, NFR3.3, NFR3.5, NFR4.4, PD "The runtime path of a key
// press that waits for a window" and "How each figure is measured"). A PERFORMANCE script:
// it never arms an injection, and it reads window.__ttInject.count() at the start and at the
// end of every fresh page and fails the run if either reading is not zero. Run from the
// repository root after bash scripts/check.sh has built dist/viewer-measure:
//
//   node measure/keyboard-latency.mjs                     the full counts (see PROTOCOL below)
//   node measure/keyboard-latency.mjs --quick             a few presses of each, to prove the script works
//   node measure/keyboard-latency.mjs --only loaded       only the loaded-data actions
//   node measure/keyboard-latency.mjs --only waiting      only the press that waits for a window
//   node measure/keyboard-latency.mjs --only lr,cross,rows,enter,zoom,shift,homeend   some loaded classes
//   options: --samples N --pages N --warmup N --waiting-runs N --waiting-warmup N --dist dist/viewer-measure
//
// It serves the MEASUREMENT build on 127.0.0.1, opens it in headless Chrome and drives it with
// REAL key events (Input.dispatchKeyEvent). The marks it reads are the build's own (the four
// keyboard marks of Bolt 6 and U5's ten, all performance.mark entries with a detail):
//
//   tt:key-down       the key event reached the canvas's handler            detail { seq }
//   tt:move-started   the handled press is finished, or its move is pending detail { seq, waiting }
//   tt:request-wanted the planner wants a window (U5; marked by `pump`)
//   tt:request-sent / tt:response-received / tt:parsed / tt:applied   U5's marks (detail.id, kind)
//   tt:move-completed a waiting move landed                                 detail { seq, retargets }
//   tt:focus-frame    the first draw that shows the state change the press caused   detail { seq }
//
// PROTOCOL.
//   Fresh page: a new document load (navigation) of the viewer in the same headless Chrome
//   process: the page's JavaScript, the viewer's state, the module worker and the engine
//   are all new; the browser process and its disk caches are not (the server sends no-store).
//   Injection is never armed. __ttInject.count() is read right after the page is ready and
//   again after its last press; a non-zero reading fails the run ("the script FAILS").
//
//   LOADED-DATA ACTIONS (NFR3.2). One class per row of the report, each on fresh pages
//   (--pages, default 2) with --samples (default 40) counted presses of its rarest action
//   split between them, after --warmup (default 3) discarded presses per page. Every press is
//   sent only when the request gate is idle (no request in the worker, none waiting, none
//   received and not applied) and two animation frames have passed since the last one, then
//   after a random 0 to 17 ms, so the key reaches the page at a random phase of the display
//   frame (not phase-locked to the frame the script waited for, which would read about one
//   whole frame every time); a press is never measured while a load or a draw is in progress. The figure is
//   tt:focus-frame minus tt:key-down of the same seq, in milliseconds on the page's clock
//   (the keyboard event dispatch before the handler is not in it). "Frames" counts the
//   animation frames with a timestamp after the key event up to and including the one that
//   drew. A press that changed nothing (no tt:focus-frame 300 ms after tt:move-started, not
//   waiting) is a NO-OP and is listed apart; a press that unexpectedly waited for a window
//   is listed apart as WAITED. Not measured here (listed at the end): + - 0 anchored on a
//   span midpoint or a status stop, Enter on a span (it changes nothing, so it has no
//   tt:focus-frame).
//
//   A PRESS THAT WAITS FOR A WINDOW (NFR3.3). Fresh page, one press per page, --waiting-runs
//   (default 50) counted after --waiting-warmup (default 5) discarded. The page is the
//   default grid with a 1,000-bar range, rows 2 to 6: Update grid loads the first window
//   (bars 1 to 119), the view is set (with the measurement hook, a read-write of the view
//   only) to bars 118 and 119, the timeline is entered with the skip link and Enter, and
//   15 Right presses put the focus on the last 1/2 tick of bar 119 (frame 11,412,000), so
//   the next stop lies in bar 120, which no tile holds. The measured press is Right. No
//   injection is armed: the window is the real one, and the wait is the real wait. The five
//   phases of the design are read from the marks of that one press:
//
//     key-down -A- move-started -B- request-wanted -C- applied -D- move-completed -E- focus-frame
//
//   A key handling          tt:key-down -> tt:move-started (the key table, the stop search,
//                           the pending move and its reveal; the planner also runs inside
//                           the handler's key_press, so its work is in A)
//   B wait for the planner  tt:move-started -> tt:request-wanted (the handler's own pump()
//                           follows tt:move-started, so B is the distance from the end of
//                           the press to the pump that marks the request as wanted: close to
//                           zero for a waiting arrow). A and B are reported as the marks give
//                           them and also as A+B, "before the response" (key-down -> wanted)
//   C the U5 load           tt:request-wanted -> tt:applied of the window that completes the
//                           move; inside it: wanted -> request-sent (C1, the gate), sent ->
//                           response-received (C2, the worker round trip as one whole),
//                           response-received -> parsed (C3), parsed -> applied (C4)
//   D U6 work after the response   tt:applied -> tt:move-completed (the retry, the reveal)
//   E drawing               tt:move-completed -> tt:focus-frame
//
//   Phases add up exactly (A+B+C+D+E = the end-to-end total, which includes the wait). A
//   re-target (tt:move-completed detail.retargets > 0) passes through B and C once more per
//   further bar: B and C are then the sums of their pairs; those runs are reported apart from
//   the runs with no re-target (on this page windows are 119 bars wide, so a single Right
//   press is expected to need exactly one window: zero re-targets). A run that began waiting
//   and has no tt:move-completed after --exit-wait ms is an EXIT or DROP and is listed apart
//   with its marks; a run whose marks are not in the order above is listed and not counted.
//
//   Native baseline: the native searches' own timing (cargo test ... search_timing) and
//   the engine's native cases h and i are separate figures and are NEVER subtracted from any
//   figure here. No target is asserted; the script prints figures only and always exits 0
//   for a slow figure (it exits 1 for a failed run: injection counter not zero, the page did
//   not get ready, a press with no handler).

import { existsSync } from "node:fs";
import { join, resolve } from "node:path";

import { MODIFIERS, sleep } from "./cdp.mjs";
import { launchBrowser } from "./browsers.mjs";
import { startServer, repositoryRoot } from "./serve.mjs";
import {
  BAR_FRAMES,
  INIT_SCRIPT,
  clockStep,
  describeRun,
  fixed,
  gateIdle,
  machineText,
  openViewer,
  pageNow,
  percentile,
  q,
  readMarks,
  requireNoInjection,
  setField,
  setRows,
  settle,
  skipToTimeline,
  updateGrid,
} from "./viewer-driver.mjs";

const BAR = BAR_FRAMES;
/** The 1/2 row's step in frames at 120 quarter-note BPM, 4/4 and 48 kHz (half a beat). */
const HALF_BEAT = 12000;
const NO_OP_AFTER_MS = 300;

function parseArguments(argv) {
  const options = {
    dist: join(repositoryRoot, "dist", "viewer-measure"),
    samples: 40,
    pages: 2,
    warmup: 3,
    waitingRuns: 50,
    waitingWarmup: 5,
    exitWait: 6000,
    only: null,
  };
  const number = (name, value) => {
    const parsed = Number.parseInt(value, 10);
    if (!Number.isInteger(parsed) || parsed < 1) throw new Error(`${name} must be a positive whole number`);
    return parsed;
  };
  for (let index = 0; index < argv.length; index += 1) {
    const name = argv[index];
    if (name === "--quick") Object.assign(options, { samples: 5, pages: 1, warmup: 1, waitingRuns: 5, waitingWarmup: 1 });
    else if (name === "--samples") options.samples = number(name, argv[++index]);
    else if (name === "--pages") options.pages = number(name, argv[++index]);
    else if (name === "--warmup") options.warmup = number(name, argv[++index]);
    else if (name === "--waiting-runs") options.waitingRuns = number(name, argv[++index]);
    else if (name === "--waiting-warmup") options.waitingWarmup = number(name, argv[++index]);
    else if (name === "--exit-wait") options.exitWait = number(name, argv[++index]);
    else if (name === "--dist") options.dist = resolve(argv[++index]);
    else if (name === "--only") options.only = argv[++index].split(",");
    else if (name === "--browser") {
      if (argv[++index] !== "chrome") throw new Error("the keyboard-latency script measures in Chrome only (the marks and the DevTools key events)");
    } else throw new Error(`unknown argument ${name}`);
  }
  return options;
}

const options = parseArguments(process.argv.slice(2));
if (!existsSync(join(options.dist, "index.html"))) {
  process.stderr.write(
    `keyboard-latency: ${options.dist} is missing. Run: bash scripts/check.sh, or build the measurement variant:\n  trunk build --release --offline --locked --features measure --dist dist/viewer-measure --html-output index.html crates/timetravel-viewer/index-measure.html\n`,
  );
  process.exit(1);
}

// ---------------------------------------------------------------------------
// One press, read from the marks
// ---------------------------------------------------------------------------

const frameCountBetween = (frames, from, to) => frames.filter((time) => time > from && time <= to).length;

/**
 * Sends one real key press and reads what the page marked for it. `since` is the page time
 * taken just before the press. Returns { kind, marks, ... } with kind "done" (a
 * tt:focus-frame of the press's seq), "noop", "exit" (began waiting, never completed) or
 * "no-key-down" (no handler ran).
 */
async function press(page, key, modifiers, { exitWait }) {
  await page.evaluate("(() => { const r = window.__ttRecorder; r.frames.length = 0; r.events.length = 0; r.on = true; })()");
  const since = await pageNow(page);
  await page.press(key, modifiers);
  const startedAt = Date.now();
  let seenStarted = null;
  let result = null;
  while (result === null) {
    const marks = await readMarks(page, since);
    const keyDown = marks.find((mark) => mark.name === "tt:key-down");
    if (!keyDown) {
      if (Date.now() - startedAt > 800) result = { kind: "no-key-down", marks };
    } else {
      const seq = keyDown.detail.seq;
      const started = marks.find((mark) => mark.name === "tt:move-started" && mark.detail.seq === seq);
      const frame = marks.find((mark) => mark.name === "tt:focus-frame" && mark.detail.seq === seq);
      if (started) {
        seenStarted ??= Date.now();
        const waited = started.detail.waiting === true;
        if (frame && (!waited || marks.some((mark) => mark.name === "tt:move-completed"))) result = { kind: "done", marks, seq, keyDown, started, frame, waited };
        else if (!waited && Date.now() - seenStarted > NO_OP_AFTER_MS) result = { kind: "noop", marks, seq, keyDown, started };
        else if (waited && Date.now() - seenStarted > exitWait) result = { kind: "exit", marks, seq, keyDown, started };
      }
      if (result === null && Date.now() - startedAt > exitWait + 3000) result = { kind: "exit", marks, seq, keyDown, started: started ?? null };
    }
    if (result === null) await sleep(8);
  }
  const recorded = await page.evaluate("(() => { const r = window.__ttRecorder; r.on = false; return r.frames.slice(); })()");
  result.frames = result.keyDown && result.frame ? frameCountBetween(recorded, result.keyDown.at, result.frame.at) : null;
  return result;
}

/**
 * What each press is allowed to find: nothing in flight, two animation frames since the last
 * one. A random 0 to 17 ms follows, so the press reaches the page at a random phase of the
 * display frame and not always just after the frame the script waited for (without it every
 * press would be phase-locked to the animation frame and read about one whole frame).
 */
async function quiet(page) {
  await gateIdle(page);
  await page.evaluate("new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(() => done(true))))");
  await sleep(Math.random() * 17);
}

// ---------------------------------------------------------------------------
// Loaded-data actions
// ---------------------------------------------------------------------------

const focusLine = (page) => page.evaluate(`${q("inspector-focus-line")}?.textContent ?? ""`);

/** The default two-bar grid, loaded, with the timeline entered by the keyboard. */
async function twoBarPage(page, url) {
  await openViewer(page, url);
  const start = await requireNoInjection(page, "at the start of the page");
  await updateGrid(page);
  await settle(page);
  await gateIdle(page);
  await skipToTimeline(page);
  return start;
}

async function zoomedPage(page, url) {
  const start = await twoBarPage(page, url);
  for (let step = 0; step < 3; step += 1) {
    await quiet(page);
    await page.press("+");
    await sleep(120);
  }
  return start;
}

async function twelveRowsPage(page, url) {
  await openViewer(page, url);
  const start = await requireNoInjection(page, "at the start of the page");
  await updateGrid(page);
  await setRows(page, [2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13]);
  await settle(page);
  await gateIdle(page);
  await skipToTimeline(page);
  return start;
}

/** Windows 442 to 560 and 561 to 679 both held, the focus on the last 1/2 tick of bar 560. */
async function boundaryPage(page, url) {
  await openViewer(page, url);
  const start = await requireNoInjection(page, "at the start of the page");
  await setField(page, "settings-bars-input", "1000");
  await updateGrid(page);
  await gateIdle(page);
  await page.evaluate(`window.__ttMeasure.setView(${499 * BAR}, ${2 * BAR})`); // bars 500 and 501: the window of bars 442 to 560
  await gateIdle(page);
  await settle(page);
  await page.evaluate(`window.__ttMeasure.setView(${618 * BAR}, ${2 * BAR})`); // bars 619 and 620: the window of bars 561 to 679
  await gateIdle(page);
  await settle(page);
  await page.evaluate(`window.__ttMeasure.setView(${558 * BAR}, ${2 * BAR})`); // bars 559 and 560, inside the first of them
  await gateIdle(page);
  await settle(page);
  await skipToTimeline(page);
  await page.hold("ArrowRight", 14); // fifteen ticks on: the last 1/2 tick of bar 560 (frame 53,748,000)
  await sleep(200);
  await gateIdle(page);
  const line = await focusLine(page);
  if (!line.includes("53,748,000")) throw new Error(`the boundary set-up did not put the focus on frame 53,748,000: "${line}"`);
  return start;
}

const R = { label: "Right", key: "ArrowRight", modifiers: 0 };
const L = { label: "Left", key: "ArrowLeft", modifiers: 0 };
const U = { label: "Up", key: "ArrowUp", modifiers: 0 };
const D = { label: "Down", key: "ArrowDown", modifiers: 0 };
const ENTER = { label: "Enter (select the focused tick)", key: "Enter", modifiers: 0 };
const PLUS = { label: "+ (zoom in on the focused tick)", key: "+", modifiers: 0 };
const MINUS = { label: "- (zoom out on the focused tick)", key: "-", modifiers: 0 };
const ZERO = { label: "0 (fit the range)", key: "0", modifiers: 0 };
const SHIFT_R = { label: "Shift+Right (pan)", key: "ArrowRight", modifiers: MODIFIERS.shift };
const SHIFT_L = { label: "Shift+Left (pan)", key: "ArrowLeft", modifiers: MODIFIERS.shift };
const HOME = { label: "Home (view to the range start)", key: "Home", modifiers: 0 };
const END = { label: "End (view to the range end)", key: "End", modifiers: 0 };
const setup = (step) => ({ ...step, measured: false });
const repeated = (step, count) => Array.from({ length: count }, () => step);

const LOADED_CLASSES = [
  { id: "lr", title: "Left and Right on the 1/2 row inside a loaded two-bar view", prepare: twoBarPage, cycle: [R, L] },
  { id: "cross", title: "Right and Left across a window boundary with both windows held (bars 560 and 561, 1,000-bar range)", prepare: boundaryPage, cycle: [R, L], afterFirst: "53,760,000" },
  { id: "rows", title: "Down and Up across 12 rows (two-bar view, rows 1/2 to 1/13)", prepare: twelveRowsPage, cycle: [...repeated(D, 11), ...repeated(U, 11)] },
  { id: "enter", title: "Enter on a tick (the arrow before each Enter moves the focus to a different tick and is not counted)", prepare: twoBarPage, cycle: [setup(R), ENTER, setup(L), ENTER] },
  { id: "zoom", title: "+, - and 0 anchored on the focused tick (two-bar range, down to three steps and back)", prepare: twoBarPage, cycle: [PLUS, PLUS, MINUS, MINUS, PLUS, ZERO] },
  { id: "shift", title: "Shift+Right and Shift+Left panning (three zoom steps in)", prepare: zoomedPage, cycle: [SHIFT_R, SHIFT_L] },
  { id: "homeend", title: "End and Home (three zoom steps in)", prepare: zoomedPage, cycle: [END, HOME] },
];
const LOADED_IDS = LOADED_CLASSES.map((entry) => entry.id);

/** Runs one loaded-data class over fresh pages; returns its samples by label and what was set aside. */
async function runLoadedClass(page, url, spec) {
  const labels = [...new Set(spec.cycle.filter((step) => step.measured !== false).map((step) => step.label))];
  const rarest = Math.min(...labels.map((label) => spec.cycle.filter((step) => step.label === label && step.measured !== false).length));
  const cycles = Math.ceil(Math.ceil(options.samples / rarest) / options.pages) * options.pages;
  const perPage = cycles / options.pages;
  const samples = new Map(labels.map((label) => [label, []]));
  const noops = new Map(labels.map((label) => [label, 0]));
  const waited = new Map(labels.map((label) => [label, 0]));
  const problems = [];
  const readings = [];
  let discarded = 0;
  for (let index = 0; index < options.pages; index += 1) {
    const start = await spec.prepare(page, url);
    let seen = 0;
    for (let cycle = 0; cycle < perPage; cycle += 1) {
      for (const step of spec.cycle) {
        await quiet(page);
        const outcome = await press(page, step.key, step.modifiers, options);
        if (spec.afterFirst && cycle === 0 && step === spec.cycle[0]) {
          await page.waitFor(`${q("inspector-focus-line")}.textContent.includes(${JSON.stringify(spec.afterFirst)})`, { label: `the focus line to read frame ${spec.afterFirst} (${spec.id})`, timeout: 3000 });
        }
        if (step.measured === false) continue;
        seen += 1;
        if (seen <= options.warmup) {
          discarded += 1;
          continue;
        }
        if (outcome.kind === "no-key-down") problems.push(`${step.label}: no tt:key-down (no handler ran)`);
        else if (outcome.kind === "noop") noops.set(step.label, noops.get(step.label) + 1);
        else if (outcome.kind === "exit") problems.push(`${step.label}: began waiting and never completed`);
        else if (outcome.waited) waited.set(step.label, waited.get(step.label) + 1);
        else samples.get(step.label).push({ ms: outcome.frame.at - outcome.keyDown.at, frames: outcome.frames });
      }
    }
    const end = await requireNoInjection(page, "at the end of the page");
    readings.push([start, end]);
  }
  return { spec, labels, samples, noops, waited, problems, readings, discarded, cycles, perPage };
}

// ---------------------------------------------------------------------------
// A press that waits for a window: five phases from one run's marks
// ---------------------------------------------------------------------------

/** The five phases of one waiting press, or the reason its marks do not qualify. */
function phasesOf(outcome) {
  const { marks, keyDown, started, frame } = outcome;
  const completed = marks.find((mark) => mark.name === "tt:move-completed" && mark.at >= started.at);
  if (!completed) return { problem: "no tt:move-completed" };
  const order = [keyDown.at, started.at];
  // Pairs of tt:request-wanted -> the tt:applied of a window or row fetch, between the press and the completion.
  const pairs = [];
  let open = null;
  for (const mark of marks) {
    if (mark.at < started.at || mark.at > completed.at) continue;
    if (mark.name === "tt:request-wanted" && open === null) open = mark.at;
    else if (mark.name === "tt:applied" && open !== null && (mark.detail.kind === "window" || mark.detail.kind === "row")) {
      pairs.push({ wanted: open, applied: mark.at, id: mark.detail.id });
      open = null;
    }
  }
  if (pairs.length === 0) return { problem: "no tt:request-wanted to tt:applied pair before the move completed" };
  let boundary = started.at;
  let phaseB = 0;
  let phaseC = 0;
  const parts = { send: 0, call: 0, parse: 0, apply: 0 };
  for (const pair of pairs) {
    order.push(pair.wanted, pair.applied);
    phaseB += pair.wanted - boundary;
    phaseC += pair.applied - pair.wanted;
    boundary = pair.applied;
    const received = marks.find((mark) => mark.name === "tt:response-received" && mark.detail.id === pair.id);
    const parsed = marks.find((mark) => mark.name === "tt:parsed" && mark.detail.id === pair.id);
    const sent = received ? marks.filter((mark) => mark.name === "tt:request-sent" && mark.at <= received.at).at(-1) : null;
    if (!received || !parsed || !sent) return { problem: `marks of request ${pair.id} are incomplete` };
    parts.send += sent.at - pair.wanted;
    parts.call += received.at - sent.at;
    parts.parse += parsed.at - received.at;
    parts.apply += pair.applied - parsed.at;
  }
  order.push(completed.at, frame.at);
  if (order.some((time, index) => index > 0 && time < order[index - 1])) return { problem: `the marks are not in the order key-down, move-started, wanted, applied, completed, focus-frame: ${JSON.stringify(order)}` };
  const a = started.at - keyDown.at;
  const d = completed.at - boundary;
  const e = frame.at - completed.at;
  const total = frame.at - keyDown.at;
  if (Math.abs(a + phaseB + phaseC + d + e - total) > 1e-6) return { problem: "the phases do not add up" };
  return { a, b: phaseB, ab: a + phaseB, c: phaseC, parts, d, e, total, retargets: completed.detail.retargets, completedSeq: completed.detail.seq, seq: outcome.seq, pairs: pairs.length };
}

/** The window-waiting set-up on a fresh page; returns the focus line before the press. */
async function waitingPage(page, url) {
  await openViewer(page, url);
  const start = await requireNoInjection(page, "at the start of the page");
  await setField(page, "settings-bars-input", "1000");
  await updateGrid(page); // the first window, bars 1 to 119
  await gateIdle(page);
  await page.evaluate(`window.__ttMeasure.setView(${117 * BAR}, ${2 * BAR})`); // bars 118 and 119, inside it: nothing is sent
  await gateIdle(page);
  await settle(page);
  await skipToTimeline(page);
  await page.hold("ArrowRight", 14); // fifteen ticks on: the last 1/2 tick of bar 119, frame 11,412,000
  await sleep(200);
  await gateIdle(page);
  const line = await focusLine(page);
  if (!line.includes("11,412,000")) throw new Error(`the waiting set-up did not put the focus on frame ${117 * BAR + 15 * HALF_BEAT}: "${line}"`);
  const heldBefore = await page.evaluate("window.__ttMeasure.gate()");
  return { start, line, heldBefore };
}

async function runWaiting(page, url) {
  const counted = [];
  const exits = [];
  const unusable = [];
  const readings = [];
  let discarded = 0;
  let noWait = 0;
  for (let run = 0; run < options.waitingWarmup + options.waitingRuns; run += 1) {
    const { start, line } = await waitingPage(page, url);
    await sleep(Math.random() * 17); // a random phase of the display frame, as for the loaded-data presses
    const outcome = await press(page, "ArrowRight", 0, options);
    const after = await focusLine(page);
    const end = await requireNoInjection(page, "at the end of the page");
    readings.push([start, end]);
    if (run < options.waitingWarmup) {
      discarded += 1;
      continue;
    }
    if (outcome.kind === "exit") exits.push({ run, line, marks: outcome.marks.map((mark) => `${mark.name}${mark.detail?.kind ? `:${mark.detail.kind}` : ""}`) });
    else if (outcome.kind !== "done") unusable.push({ run, kind: outcome.kind });
    else if (!outcome.waited) noWait += 1;
    else {
      const phases = phasesOf(outcome);
      if (phases.problem) unusable.push({ run, kind: phases.problem });
      else counted.push({ ...phases, frames: outcome.frames, landed: after });
    }
  }
  return { counted, exits, unusable, readings, discarded, noWait };
}

// ---------------------------------------------------------------------------
// Report
// ---------------------------------------------------------------------------

const ms = (value) => fixed(value, 1).padStart(8);
const stat = (values) => `p50 ${ms(percentile(values, 50))}  p95 ${ms(percentile(values, 95))}  min ${ms(Math.min(...values))}  max ${ms(Math.max(...values))}`;

function printLoaded(result) {
  const { spec } = result;
  process.stdout.write(`${spec.title}\n`);
  process.stdout.write(`  ${result.readings.length} fresh page(s), ${result.perPage} cycle(s) each, ${result.discarded} warm-up press(es) discarded; __ttInject.count() at each page's start and end: ${result.readings.map((pair) => pair.join(" to ")).join("; ")}\n`);
  for (const label of result.labels) {
    const values = result.samples.get(label).map((sample) => sample.ms);
    const frames = result.samples.get(label).map((sample) => sample.frames);
    const extra = [];
    if (result.noops.get(label) > 0) extra.push(`${result.noops.get(label)} no-op press(es), listed apart`);
    if (result.waited.get(label) > 0) extra.push(`${result.waited.get(label)} press(es) that unexpectedly waited for a window, listed apart`);
    process.stdout.write(`  ${label.padEnd(44)} n ${String(values.length).padStart(3)}  ${values.length === 0 ? "no counted press" : `${stat(values)} ms  frames p50 ${fixed(percentile(frames, 50), 0)} p95 ${fixed(percentile(frames, 95), 0)}`}${extra.length ? `  [${extra.join("; ")}]` : ""}\n`);
  }
  for (const problem of result.problems) process.stdout.write(`  PROBLEM: ${problem}\n`);
  process.stdout.write("\n");
}

function printWaiting(result) {
  const plain = result.counted.filter((run) => run.retargets === 0);
  const retargeted = result.counted.filter((run) => run.retargets > 0);
  process.stdout.write("A Right press that waits for a window (the next stop lies in bar 120, which no tile holds; no injection armed)\n");
  process.stdout.write(`  ${options.waitingRuns} runs requested after ${options.waitingWarmup} discarded warm-up run(s), each on a fresh page (the press is the first window wait of its page): ${result.counted.length} counted (${plain.length} with no re-target, ${retargeted.length} re-targeted), ${result.exits.length} exit/drop, ${result.unusable.length} set aside, ${result.noWait} landed at once\n`);
  process.stdout.write(`  __ttInject.count() at each page's start and end: ${result.readings.every(([a, b]) => a === 0 && b === 0) ? `0 and 0 in all ${result.readings.length} pages` : JSON.stringify(result.readings)}\n`);
  const rows = (runs, title) => {
    if (runs.length === 0) return;
    process.stdout.write(`  ${title} (${runs.length} runs, ms on the page's clock)\n`);
    const line = (name, key) => process.stdout.write(`    ${name.padEnd(62)} ${stat(runs.map((run) => key(run)))}\n`);
    line("A  key handling (key-down to move-started)", (run) => run.a);
    line("B  wait for the planner (move-started to request-wanted)", (run) => run.b);
    line("A+B before the response (key-down to request-wanted)", (run) => run.ab);
    line("C  the U5 load (request-wanted to applied)", (run) => run.c);
    line("     C1 wanted to request-sent (the gate)", (run) => run.parts.send);
    line("     C2 request-sent to response-received (worker round trip)", (run) => run.parts.call);
    line("     C3 response-received to parsed", (run) => run.parts.parse);
    line("     C4 parsed to applied", (run) => run.parts.apply);
    line("D  U6 work after the response (applied to move-completed)", (run) => run.d);
    line("E  drawing (move-completed to focus-frame)", (run) => run.e);
    line("   end-to-end total, including the wait (key-down to focus-frame)", (run) => run.total);
    line("   after the response, D+E", (run) => run.d + run.e);
    process.stdout.write(`    frames between key-down and focus-frame: p50 ${fixed(percentile(runs.map((run) => run.frames), 50), 0)}, p95 ${fixed(percentile(runs.map((run) => run.frames), 95), 0)}\n`);
  };
  rows(plain, "Runs with no re-target");
  rows(retargeted, "Runs that re-targeted (listed apart; B and C are the sums over their pairs)");
  if (retargeted.length === 0) process.stdout.write("  Re-targeted runs: none. On this page a window is 119 bars wide, so one Right press needs one window; a re-target needs a window narrower than the move (scenarios 50 and 51 are logic tests).\n");
  if (result.exits.length > 0) {
    process.stdout.write(`  Exits and drops (began waiting, no tt:move-completed within ${options.exitWait} ms; listed apart, not in the figures above):\n`);
    for (const exit of result.exits) process.stdout.write(`    run ${exit.run}: ${exit.marks.join(", ")}\n`);
  } else process.stdout.write("  Exits and drops: none.\n");
  for (const item of result.unusable) process.stdout.write(`  Set aside (not counted): run ${item.run}: ${item.kind}\n`);
  const landed = new Set(result.counted.map((run) => run.landed));
  process.stdout.write(`  The focus line after the press, in every counted run: ${[...landed].map((text) => JSON.stringify(text)).join(", ")}\n\n`);
}

// ---------------------------------------------------------------------------
// Run
// ---------------------------------------------------------------------------

const { server, url } = await startServer({ mounts: [["/", options.dist]], isolated: false });
const page = await launchBrowser("chrome", "keyboard-latency");
let failed = false;
try {
  await page.addInitScript(INIT_SCRIPT);
  const layout = await openViewer(page, url);
  const browser = await describeRun(page, layout);
  const step = await clockStep(page);
  process.stdout.write(
    `Keyboard latency (Bolt 6, NFR3.2 and NFR3.3), ${browser}\nMachine: ${machineText()}\nBuild: viewer measurement build (--features measure, release, dist/viewer-measure), the engine in a module Web Worker. Clock: performance.now() in the page, smallest step seen ${(step * 1000).toFixed(1)} microseconds (not cross-origin isolated).\nThese are headless-Chrome measurements the reviewer did not reproduce. The native baselines (the searches' timing, the engine's cases h and i) are separate and are never subtracted. No target is asserted; the figures are for the owner's decision (NFR3.5).\nProtocol: see the header of measure/keyboard-latency.mjs. Injection is never armed here.\n\n`,
  );
  const loadedWanted = options.only === null || options.only.includes("loaded") || LOADED_IDS.some((id) => options.only.includes(id));
  if (loadedWanted) {
    process.stdout.write(`== Keyboard actions on loaded data (tt:key-down to tt:focus-frame; ${options.samples} counted presses of the rarest action of each class over ${options.pages} fresh page(s); no wait for a window) ==\n\n`);
    for (const spec of LOADED_CLASSES) {
      if (options.only !== null && !options.only.includes("loaded") && !options.only.includes(spec.id)) continue;
      printLoaded(await runLoadedClass(page, url, spec));
    }
    process.stdout.write("Not measured by this script: +, - and 0 anchored on a span midpoint or on a status stop, and Enter on a span (it changes nothing, so it has no tt:focus-frame); they need the two-span set-up of scenario 36 and are listed as not run.\n\n");
  }
  if (options.only === null || options.only.includes("waiting")) {
    process.stdout.write("== A key press that waits for a window (NFR3.3): five phases from the marks of one run ==\n\n");
    printWaiting(await runWaiting(page, url));
  }
  const problems = page.console.filter((entry) => entry.level === "error" || entry.level === "warning");
  if (problems.length > 0) process.stderr.write(`keyboard-latency: the console held ${JSON.stringify(problems)}\n`);
} catch (error) {
  failed = true;
  process.stderr.write(`keyboard-latency: FAILED: ${error.message}\n`);
} finally {
  await page.close();
  server.close();
}
process.exit(failed ? 1 : 0);
