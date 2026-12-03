// The frame-rate script (NFR4.1, NFR4.2, NFR4.3, NFR3.8). Run from the repository
// root after bash scripts/check.sh has built dist/viewer-measure:
//
//   node measure/frame-rate.mjs                      the four workloads of NFR4.1, three runs each
//   node measure/frame-rate.mjs --workloads 1,4b     some of them (1, 2, 3, 4a, 4b)
//   node measure/frame-rate.mjs --workloads 5,6      Bolt 6's keyboard workloads (held Right across a window
//                                                    boundary and back; keyboard zoom on the focus), apart from U5's
//   node measure/frame-rate.mjs --rounds 1 --min-frames 120     a short run, to prove the script works
//   node measure/frame-rate.mjs --baseline [--rounds N]         U1's three Zoom in presses (NFR4.3)
//   options: --dist dist/viewer-measure   (the measurement build; built from index-measure.html,
//            see measure/README.md: trunk build --release --offline --locked --features measure
//            --dist dist/viewer-measure --html-output index.html crates/timetravel-viewer/index-measure.html)
//
// It serves the MEASUREMENT build of the viewer on 127.0.0.1 (a free port, for the
// length of the run), opens it in headless Chrome and drives it with REAL pointer and
// wheel events over the DevTools protocol. All four workloads use the same event rate:
// one input event is dispatched per animation frame (the script awaits the next frame
// before each event), and one wheel notch is one event of deltaY +-100 followed by 20 idle
// frames. A run is the gesture sequence of the workload repeated until at least
// --min-frames (600) frames are recorded; each workload is run --rounds (3) times and every
// run is listed.
//
//   (1) default grid: two bars, rows 2 to 6. 3 notches in at the track centre, a drag of
//       100 events right then 100 left at 6 px an event, 3 notches out.
//   (2) 1,000-bar range, rows 2 to 6. 9 notches in at the track centre, a drag of 100 right
//       and 100 left at 6 px, 9 notches out; windows load during the gesture.
//   (3) the heaviest Fit view: two bars and 12 rows with the 12 largest divisions d for which
//       the Fit step is at least 4 px, track / (8 d) >= 4, that is d_max = floor(track / 32)
//       and the rows d_max - 11 to d_max (computed from the recorded track width and printed).
//       1 notch in at the centre, a drag of 50 events right, 100 left and 50 right at 6 px, 1
//       notch out.
//   (4) the close-up at the single-frame floor: (4a) from a two-bar range, notches in at the
//       pixel where frame 4,000 lies at Fit, round(4000 / 192000 x track); (4b) from a
//       1,000-bar range, at x = 0, the range start; as many notches in as the floor needs
//       (found by the script and printed), a drag of 100 events left then 100 right at 4 px,
//       then the same number of notches out.
//
// WHAT IS COUNTED. A frame is the interval between two consecutive requestAnimationFrame
// timestamps. The ACTIVE-INTERACTION figures count every frame from the first event of the
// sequence to 20 frames after its last event, EXCEPT idle window wait: a frame lying wholly
// between tt:request-wanted and the tt:applied that leaves nothing wanted, with no event
// dispatched in it and none of the three response tasks (tt:response-received, tt:parsed,
// tt:applied, and the tt:first-draw of the draw that follows) in it. A frame in which a
// response is received, parsed, applied or drawn IS counted, and is marked as such when it is
// slow. The FULL GESTURE INCLUDING IDLE WAIT is reported beside it, labelled, with the idle
// wait itself as its own figure and the frames in which an event was dispatched alone. The
// viewer's own draw time (tt:draw-end - tt:draw-start) is reported beside them.
// Chrome's version, the run mode (headless), the window, the device pixel ratio and the track
// width are printed. Native baseline and browser timings are never subtracted from one another.
// Nothing here is a gate; the script always exits 0 for a missed target.

import { existsSync } from "node:fs";
import { join, resolve } from "node:path";

import { browserKind, launchBrowser } from "./browsers.mjs";
import { sleep } from "./cdp.mjs";
import { renderReport } from "./report.js";
import { repositoryRoot, startServer } from "./serve.mjs";
import {
  BAR_FRAMES,
  INIT_SCRIPT,
  LABEL,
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

const FRAME_MS = 16.7;
// Chrome without cross-origin isolation rounds performance.now() and the animation-frame
// timestamps to 0.1 ms, so frames at the display's own 16.67 ms cadence show as 16.6 to 16.8
// ms and some count as "over 16.7 ms". The count of frames over 20 ms (a vsync actually
// missed) is printed beside it, so the figure is not mistaken for dropped frames.
const MISSED_VSYNC_MS = 20;
const IDLE_FRAMES_AFTER_NOTCH = 20;
const FRAME_WAIT_MS = 10000;
const RESPONSE_TASK_MARKS = new Set(["tt:response-received", "tt:parsed", "tt:applied", "tt:first-draw"]);

function parseArguments(argv) {
  const options = { rounds: null, minFrames: 600, dist: join(repositoryRoot, "dist", "viewer-measure"), workloads: ["1", "2", "3", "4a", "4b"], baseline: false, maxMinutes: 20 };
  for (let index = 0; index < argv.length; index += 1) {
    const name = argv[index];
    if (name === "--rounds") options.rounds = Number.parseInt(argv[++index], 10);
    else if (name === "--min-frames") options.minFrames = Number.parseInt(argv[++index], 10);
    else if (name === "--dist") options.dist = resolve(argv[++index]);
    else if (name === "--workloads") options.workloads = argv[++index].split(",");
    else if (name === "--baseline") options.baseline = true;
    else if (name === "--max-minutes") options.maxMinutes = Number.parseFloat(argv[++index]);
    else if (name === "--browser") index += 1; // read by browsers.mjs
    else throw new Error(`unknown argument ${name}`);
  }
  options.rounds ??= options.baseline ? 1 : 3;
  if (!Number.isInteger(options.rounds) || options.rounds < 1) throw new Error("--rounds must be a positive whole number");
  if (!Number.isInteger(options.minFrames) || options.minFrames < 1) throw new Error("--min-frames must be a positive whole number");
  if (!(options.maxMinutes > 0)) throw new Error("--max-minutes must be a positive number");
  const known = ["1", "2", "3", "4a", "4b", "5", "6"];
  const unknown = options.workloads.filter((name) => !known.includes(name));
  if (unknown.length > 0) throw new Error(`unknown workload ${unknown}; the workloads are ${known}`);
  return options;
}

const options = parseArguments(process.argv.slice(2));
if (!existsSync(join(options.dist, "index.html"))) {
  process.stderr.write(
    `frame-rate: ${options.dist} is missing. Run bash scripts/check.sh, or build the measurement variant:\n  trunk build --release --offline --locked --features measure --dist dist/viewer-measure --html-output index.html crates/timetravel-viewer/index-measure.html\n`,
  );
  process.exit(1);
}

// ---------------------------------------------------------------------------
// Real input, one event per animation frame
// ---------------------------------------------------------------------------

class Input {
  constructor(page, rect) {
    this.page = page;
    this.rect = rect;
  }

  // A page that is not drawing (a sleeping or locked display, a hidden window) never fires the
  // frame callback, so each wait has its own limit and names the cause.
  nextFrame() {
    return this.page.evaluate(
      `new Promise((done, fail) => { const timer = setTimeout(() => fail(new Error("no animation frame in ${FRAME_WAIT_MS} ms: the page is not drawing (display asleep, screen locked or window hidden?)")), ${FRAME_WAIT_MS}); requestAnimationFrame(() => { clearTimeout(timer); done(true); }); })`,
    );
  }

  async idleFrames(count) {
    for (let frame = 0; frame < count; frame += 1) await this.nextFrame();
  }

  mouse(type, x, y, buttons = 0, extra = {}) {
    return this.page.send("Input.dispatchMouseEvent", { type, x: this.rect.x + x, y: this.rect.y + y, button: buttons ? "left" : "none", buttons, ...extra });
  }

  /** One wheel notch (one event of deltaY, then idle frames). */
  async notch(x, y, deltaY) {
    await this.nextFrame();
    await this.page.send("Input.dispatchMouseEvent", { type: "mouseWheel", x: this.rect.x + x, y: this.rect.y + y, deltaX: 0, deltaY });
    await this.idleFrames(IDLE_FRAMES_AFTER_NOTCH);
  }

  /** One key press (down and up), one event per animation frame like the pointer workloads. */
  async key(name, modifiers = 0) {
    await this.nextFrame();
    await this.page.press(name, modifiers);
  }

  /** A held key at a real repeat cadence: `presses` key downs `cadenceMs` apart, then the key up. */
  async holdKey(name, presses, cadenceMs, modifiers = 0) {
    await this.nextFrame();
    await this.page.holdAtCadence(name, presses, cadenceMs, modifiers);
  }

  /** One drag: the press, a move per frame for each segment ({ count, dx } at y), the release. */
  async drag(x, y, segments) {
    await this.nextFrame();
    await this.mouse("mouseMoved", x, y);
    await this.nextFrame();
    await this.mouse("mousePressed", x, y, 1, { clickCount: 1 });
    let at = x;
    for (const { count, dx } of segments) {
      for (let event = 0; event < count; event += 1) {
        await this.nextFrame();
        at += dx;
        await this.mouse("mouseMoved", at, y, 1);
      }
    }
    await this.nextFrame();
    await this.mouse("mouseReleased", at, y, 0, { button: "left", clickCount: 1 });
  }
}

// ---------------------------------------------------------------------------
// The workloads
// ---------------------------------------------------------------------------

/** Wheel notches in at (x, y) until the view is at the floor; the number it took (at most 40). */
async function notchesToFloor(page, input, x, y) {
  for (let notches = 1; notches <= 40; notches += 1) {
    await input.notch(x, y, -100);
    const view = JSON.parse(await page.evaluate("window.__ttMeasure.view()"));
    if (view.atFloor) return notches;
  }
  throw new Error("the view did not reach the floor in 40 notches");
}

async function setupViewer(page, url, { bars }) {
  const layout = await openViewer(page, url);
  if (bars !== 2) await setField(page, "settings-bars-input", String(bars));
  await updateGrid(page);
  await settle(page);
  return layout;
}

/** What a workload needs: its setup, its sequence and the numbers it prints. */
async function prepareWorkload(page, url, name) {
  const y = 100;
  if (name === "1" || name === "2") {
    const layout = await setupViewer(page, url, { bars: name === "1" ? 2 : 1000 });
    const notches = name === "1" ? 3 : 9;
    const cx = LABEL + layout.track / 2;
    return {
      layout,
      title: name === "1" ? "(1) default grid: two bars, rows 2 to 6" : "(2) 1,000-bar range, rows 2 to 6 (windows load during the gesture)",
      details: `${notches} notches in at the track centre (x = ${cx}), a drag of 100 events right then 100 left at 6 px, ${notches} notches out`,
      async sequence(input) {
        for (let notch = 0; notch < notches; notch += 1) await input.notch(cx, y, -100);
        await input.drag(cx, y, [{ count: 100, dx: 6 }, { count: 100, dx: -6 }]);
        for (let notch = 0; notch < notches; notch += 1) await input.notch(cx, y, 100);
      },
    };
  }
  if (name === "3") {
    const layout = await openViewer(page, url);
    const dMax = Math.floor(layout.track / 32);
    const rows = Array.from({ length: 12 }, (_, index) => dMax - 11 + index);
    await updateGrid(page);
    await setRows(page, rows);
    await settle(page);
    const cx = LABEL + layout.track / 2;
    const sum = rows.reduce((a, b) => a + b, 0);
    return {
      layout,
      title: "(3) the heaviest Fit view: two bars and 12 rows",
      details: `track ${layout.track} px: d_max ${dMax}, rows 1/${rows[0]} to 1/${dMax} (sum ${sum}, ${4 * (1 + sum)} estimated positions a bar, about ${2 * 4 * sum} ticks at Fit); 1 notch in at the track centre, a drag of 50 events right, 100 left and 50 right at 6 px, 1 notch out`,
      async sequence(input) {
        await input.notch(cx, y, -100);
        await input.drag(cx, y, [{ count: 50, dx: 6 }, { count: 100, dx: -6 }, { count: 50, dx: 6 }]);
        await input.notch(cx, y, 100);
      },
    };
  }
  // (4a) and (4b): the close-up at the floor.
  const wide = name === "4b";
  const layout = await setupViewer(page, url, { bars: wide ? 1000 : 2 });
  const x = wide ? LABEL : LABEL + Math.round((4000 / 192000) * layout.track);
  const rect = (await page.centreOf("timeline-canvas")).rect;
  const notches = await notchesToFloor(page, new Input(page, rect), x, y);
  return {
    layout,
    title: wide ? "(4b) the close-up at the single-frame floor, from a 1,000-bar range" : "(4a) the close-up at the single-frame floor, from a two-bar range",
    details: `${notches} notches in at x = ${x - LABEL} of the track (${wide ? "the range start" : "frame 4,000 at Fit"}), a drag of 100 events left then 100 right at 4 px, ${notches} notches out`,
    async sequence(input) {
      for (let notch = 0; notch < notches; notch += 1) await input.notch(x, y, -100);
      await input.drag(LABEL + layout.track / 2, y, [{ count: 100, dx: -4 }, { count: 100, dx: 4 }]);
      for (let notch = 0; notch < notches; notch += 1) await input.notch(x, y, 100);
    },
  };
}

// ---------------------------------------------------------------------------
// One run and its analysis
// ---------------------------------------------------------------------------

async function runOnce(page, workload) {
  await page.click("fit-range-button");
  await settle(page, 250);
  const rect = (await page.centreOf("timeline-canvas")).rect;
  const input = new Input(page, rect);
  const since = await pageNow(page);
  await page.evaluate("(() => { const r = window.__ttRecorder; r.frames.length = 0; r.events.length = 0; r.on = true; })()");
  let sequences = 0;
  for (;;) {
    await workload.sequence(input);
    sequences += 1;
    const { frames, events } = await page.evaluate("({ frames: window.__ttRecorder.frames.length, events: window.__ttRecorder.events.length })");
    if (frames >= options.minFrames + IDLE_FRAMES_AFTER_NOTCH && events > 0) break;
    if (sequences > 50) throw new Error("the sequence did not record enough frames in 50 repeats");
  }
  await input.idleFrames(IDLE_FRAMES_AFTER_NOTCH);
  const recorded = await page.evaluate("(() => { const r = window.__ttRecorder; r.on = false; return { frames: r.frames.slice(), events: r.events.slice() }; })()");
  const marks = await readMarks(page, since);
  return { sequences, ...analyse(recorded.frames, recorded.events, marks) };
}

function analyse(frames, events, marks, { heldGapMs = null } = {}) {
  const firstEvent = events[0];
  const lastEvent = events.at(-1);
  const at = (time) => {
    for (let k = 1; k < frames.length; k += 1) if (frames[k] >= time) return k;
    return frames.length - 1;
  };
  const startK = at(firstEvent);
  const endK = Math.min(at(lastEvent) + IDLE_FRAMES_AFTER_NOTCH, frames.length - 1);
  // The windows of idle wait: tt:request-wanted to the tt:applied that leaves nothing wanted.
  const waits = [];
  let open = null;
  for (const mark of marks) {
    if (mark.name === "tt:request-wanted" && open === null) open = mark.at;
    else if (mark.name === "tt:applied" && mark.detail.outstanding === false && open !== null) {
      waits.push({ from: open, to: mark.at });
      open = null;
    }
  }
  if (open !== null) waits.push({ from: open, to: frames[endK] });
  // A held key (the keyboard workloads): its key downs form clusters at the repeat cadence. Every
  // frame from the first key down of a cluster to one cadence after its last is the key being
  // held, which is active interaction even when no key down falls in that very frame (the
  // cadence is two frames), so such a frame is never idle wait. Pointer and wheel workloads have
  // no clusters (heldGapMs is null) and are classified exactly as before.
  const clusters = [];
  if (heldGapMs !== null) {
    for (const time of events) {
      const last = clusters.at(-1);
      if (last && time - last.to <= heldGapMs) {
        last.to = time;
        last.count += 1;
      } else clusters.push({ from: time, to: time, count: 1 });
    }
  }
  const held = clusters.map((cluster) => [cluster.from, cluster.to + (heldGapMs ?? 0)]);
  const responseTimes = marks.filter((mark) => RESPONSE_TASK_MARKS.has(mark.name)).map((mark) => mark.at);
  const inside = (time, from, to) => time > from && time <= to;
  const rows = [];
  for (let k = startK; k <= endK; k += 1) {
    const from = frames[k - 1];
    const to = frames[k];
    const hasEvent = events.some((time) => inside(time, from, to));
    const hasResponse = responseTimes.some((time) => inside(time, from, to));
    const whollyInWait = waits.some((wait) => from >= wait.from && to <= wait.to);
    const keyHeld = held.some(([begin, end]) => from >= begin && to <= end);
    const idleWait = !hasEvent && !hasResponse && !keyHeld && whollyInWait;
    rows.push({ ms: to - from, hasEvent, hasResponse, idleWait, heldWait: !hasEvent && !hasResponse && keyHeld && whollyInWait });
  }
  const active = rows.filter((row) => !row.idleWait);
  const draws = [];
  let started = null;
  for (const mark of marks) {
    if (mark.name === "tt:draw-start") started = mark.at;
    else if (mark.name === "tt:draw-end" && started !== null) {
      draws.push(mark.at - started);
      started = null;
    }
  }
  const slow = active.filter((row) => row.ms > FRAME_MS);
  // Per cluster: the key downs, the observed repeat gaps and the windows the planner wanted while it was held.
  const holds = clusters.map((cluster, index) => ({
    presses: cluster.count,
    wanted: marks.filter((mark) => mark.name === "tt:request-wanted" && mark.at >= cluster.from && mark.at < (clusters[index + 1]?.from ?? Infinity)).length,
  }));
  const gaps = [];
  for (let index = 1; index < events.length; index += 1) if (events[index] - events[index - 1] <= (heldGapMs ?? 0)) gaps.push(events[index] - events[index - 1]);
  return {
    full: rows.map((row) => row.ms),
    active: active.map((row) => row.ms),
    eventFrames: rows.filter((row) => row.hasEvent).map((row) => row.ms),
    slow: slow.length,
    slowWithResponse: slow.filter((row) => row.hasResponse).length,
    missedVsync: active.filter((row) => row.ms > MISSED_VSYNC_MS).length,
    idleFrames: rows.length - active.length,
    heldWaitFrames: rows.filter((row) => row.heldWait).length,
    waits: waits.map((wait) => wait.to - wait.from),
    draws,
    holds,
    gaps,
    requests: marks.filter((mark) => mark.name === "tt:request-sent").length,
    bytes: marks.filter((mark) => mark.name === "tt:response-received").reduce((sum, mark) => sum + (mark.detail.bytes ?? 0), 0),
  };
}

const p = (values, percent) => fixed(percentile(values, percent), 1);

function runRow(number, run) {
  const waits = run.waits.length === 0 ? "none" : `${run.waits.length} wait(s), p50 ${p(run.waits, 50)} ms, p95 ${p(run.waits, 95)} ms`;
  return `Run ${number}: ACTIVE INTERACTION (idle window wait excluded) p50 ${p(run.active, 50)} ms, p95 ${p(run.active, 95)} ms, ${run.slow} of ${run.active.length} frames over ${FRAME_MS} ms (${run.slowWithResponse} of the slow ones had a response received, parsed, applied or drawn in them; ${run.missedVsync} were over ${MISSED_VSYNC_MS} ms, a missed vsync); FULL GESTURE INCLUDING IDLE WAIT (${run.full.length} frames, ${run.idleFrames} idle-wait) p50 ${p(run.full, 50)} ms, p95 ${p(run.full, 95)} ms; frames with an event dispatched p50 ${p(run.eventFrames, 50)} ms, p95 ${p(run.eventFrames, 95)} ms (${run.eventFrames.length} frames); draw p50 ${p(run.draws, 50)} ms, p95 ${p(run.draws, 95)} ms (${run.draws.length} draws); idle window wait ${waits}; ${run.requests} request(s), ${run.bytes} response bytes; ${run.sequences} sequence(s)`;
}

// ---------------------------------------------------------------------------
// Bolt 6: workloads 5 and 6 (the keyboard; NFR4.1, NFR4.2, NFR4.3). Reported apart from U5's four.
// ---------------------------------------------------------------------------
//
//   (5) held arrow across a window boundary. The default grid with a 1,000-bar range, rows 2 to 6.
//       The first window is bars 1 to 119 (it ends at frame 11,424,000). The view is set (with the
//       measurement hook) to two bars from the 1/2 tick with index 931 (frame 11,172,000); the
//       timeline is entered by the keyboard (skip link, Enter), so the focus is that tick, and the
//       21st Right press lands on the first tick after the window, index 952 (frame 11,424,000):
//       the held key crosses the first window boundary on the 21st press. A held Right of 60 key
//       downs at a 33 ms cadence follows, 20 idle frames, a held Left of 60 key downs (the
//       return), 20 idle frames. Before every repetition the cache is reset by choosing Update grid
//       again (a new epoch; the view goes back to the whole range first, as in window-latency.mjs),
//       and the focus is placed on the start tick by the keyboard. A run is one fresh page and
//       repeats the sequence until at least --min-frames frames are recorded; each sequence is
//       analysed on its own (the reset between them is not recorded) and pooled in the run.
//       Window waits: a frame wholly inside a wait with no key down and no response task in it is
//       IDLE WAIT, unless the key is held (from the first key down of a hold to one cadence after
//       its last): a held key is active interaction, so those frames count as active and are
//       reported as "frames inside a window wait while the key was held". The return is reported:
//       the windows the planner wanted during each hold (zero in the Left hold means the first
//       window was still held on the return).
//
//   (6) keyboard zoom anchored on the focus. The default two-bar grid (rows 2 to 6; a 1,000-bar
//       range is all density bands at Fit, so it has no tick to focus), the focus on the 1/6-row
//       tick at frame 4,000 set by the keyboard (Down four times, Right once) and selected with
//       Enter, so the selected tick is the anchor. The number of `+` presses from Fit to the
//       single-frame floor is found by the script and printed. The sequence is: `+` to the floor,
//       `0` once at the bottom (back to Fit), `+` to the floor again, `-` back up to one step below
//       Fit, `0` once at the top (to Fit). One key press per animation frame (the script awaits the
//       next frame before each key, as for the pointer workloads), 20 idle frames after the last.
//       Zoom changes no data the loaded tile lacks, so no window wait is expected; any is reported.

const HALF_BEAT_FRAMES = 12000;
const KEY_CADENCE_MS = 33;
const HELD_PRESSES = 60;
const W5_START_TICK = 931;
const W5_START_FRAME_TEXT = "11,172,000";

const focusLineOf = (page) => page.evaluate(`${q("inspector-focus-line")}?.textContent ?? ""`);
const expectFocusLine = (page, text, label) =>
  page.waitFor(`${q("inspector-focus-line")}.textContent.includes(${JSON.stringify(text)})`, { label, timeout: 5000 });
const idleGate = (page) => gateIdle(page);

const WORKLOAD_5 = {
  title: "(5) held Right across a window boundary, then held Left on the return: 1,000-bar range, rows 2 to 6",
  details: `from the 1/2 tick at frame ${W5_START_FRAME_TEXT} (the first window, bars 1 to 119, ends at frame 11,424,000): ${HELD_PRESSES} held Right key downs at a ${KEY_CADENCE_MS} ms cadence (the 21st crosses the boundary), 20 idle frames, ${HELD_PRESSES} held Left key downs, 20 idle frames; the page is opened afresh before every repetition after the first (its focus and cache are then new)`,
  // A hold is every key down of a run with no gap over six cadences (about 200 ms): a slow
  // reply from the protocol does not split a hold; the 20 idle frames between the Right hold and
  // the Left hold (about 330 ms and a key up) do.
  heldGapMs: 6 * KEY_CADENCE_MS,
  async open(page, url) {
    const layout = await openViewer(page, url);
    await setField(page, "settings-bars-input", "1000");
    await updateGrid(page); // the first window, bars 1 to 119
    await settle(page);
    return { layout, floorPresses: null };
  },
  async reset(page, first, url) {
    if (!first) {
      // The focus of the previous sequence is stored, and keyboard entry would reveal it and move the
      // view away from the start tick: every repetition after the first begins on a fresh page.
      await WORKLOAD_5.open(page, url);
    }
    await idleGate(page);
    await page.evaluate(`window.__ttMeasure.setView(${W5_START_TICK * HALF_BEAT_FRAMES}, ${2 * BAR_FRAMES})`);
    await idleGate(page);
    await settle(page);
    await skipToTimeline(page);
    await expectFocusLine(page, W5_START_FRAME_TEXT, `the focus line to read frame ${W5_START_FRAME_TEXT}`);
  },
  async sequence(input) {
    await input.holdKey("ArrowRight", HELD_PRESSES, KEY_CADENCE_MS);
    await input.idleFrames(IDLE_FRAMES_AFTER_NOTCH);
    await input.holdKey("ArrowLeft", HELD_PRESSES, KEY_CADENCE_MS);
  },
};

const WORKLOAD_6 = {
  title: "(6) keyboard zoom anchored on the selected 1/6 tick (frame 4,000): two-bar range, rows 2 to 6",
  heldGapMs: null,
  async open(page, url) {
    const layout = await openViewer(page, url);
    await updateGrid(page);
    await settle(page);
    await idleGate(page);
    await skipToTimeline(page);
    for (let down = 0; down < 4; down += 1) {
      await page.press("ArrowDown");
      await sleep(80);
    }
    await expectFocusLine(page, "1/6", "the focus on the 1/6 row");
    await page.press("ArrowRight");
    await expectFocusLine(page, "4,000", "the focus on frame 4,000");
    await page.press("Enter");
    await sleep(300);
    await idleGate(page);
    // The number of `+` presses from Fit to the single-frame floor.
    let floorPresses = null;
    for (let presses = 1; presses <= 60 && floorPresses === null; presses += 1) {
      await page.press("+");
      await sleep(120);
      if (JSON.parse(await page.evaluate("window.__ttMeasure.view()")).atFloor) floorPresses = presses;
    }
    if (floorPresses === null) throw new Error("the view did not reach the single-frame floor in 60 `+` presses");
    await page.press("0");
    await sleep(200);
    await idleGate(page);
    const line = await focusLineOf(page);
    if (!line.includes("4,000")) throw new Error(`workload 6: the focus left frame 4,000 during the set-up: "${line}"`);
    return { layout, floorPresses };
  },
  async reset() {},
  details(state) {
    return `from Fit, ${state.floorPresses} \`+\` presses reach the single-frame floor; the sequence is \`+\` ${state.floorPresses} times, \`0\` at the bottom, \`+\` ${state.floorPresses} times, \`-\` ${state.floorPresses - 1} times, \`0\` at the top; one key press per animation frame, anchored on the selected 1/6 tick (frame 4,000)`;
  },
  async sequence(input, state) {
    const k = state.floorPresses;
    for (let press = 0; press < k; press += 1) await input.key("+");
    await input.key("0");
    for (let press = 0; press < k; press += 1) await input.key("+");
    for (let press = 0; press < k - 1; press += 1) await input.key("-");
    await input.key("0");
  },
};

/** One sequence, recorded and analysed on its own. */
async function recordKeyboardSequence(page, workload, state) {
  const rect = (await page.centreOf("timeline-canvas")).rect;
  const input = new Input(page, rect);
  const since = await pageNow(page);
  await page.evaluate("(() => { const r = window.__ttRecorder; r.frames.length = 0; r.events.length = 0; r.on = true; })()");
  await workload.sequence(input, state);
  await input.idleFrames(IDLE_FRAMES_AFTER_NOTCH);
  const recorded = await page.evaluate("(() => { const r = window.__ttRecorder; r.on = false; return { frames: r.frames.slice(), events: r.events.slice() }; })()");
  const marks = await readMarks(page, since);
  if (recorded.events.length === 0) throw new Error("no key event reached the page during the sequence");
  return analyse(recorded.frames, recorded.events, marks, { heldGapMs: workload.heldGapMs });
}

/** The sums and lists of several sequences analysed apart, as one run. */
function pool(list) {
  const sum = (key) => list.reduce((total, part) => total + part[key], 0);
  const all = (key) => list.flatMap((part) => part[key]);
  return {
    sequences: list.length,
    full: all("full"),
    active: all("active"),
    eventFrames: all("eventFrames"),
    slow: sum("slow"),
    slowWithResponse: sum("slowWithResponse"),
    missedVsync: sum("missedVsync"),
    idleFrames: sum("idleFrames"),
    heldWaitFrames: sum("heldWaitFrames"),
    waits: all("waits"),
    draws: all("draws"),
    holds: all("holds"),
    gaps: all("gaps"),
    requests: sum("requests"),
    bytes: sum("bytes"),
  };
}

/** One run of workload 5 or 6: a fresh page, the sequence repeated to the frame count. */
async function keyboardRun(page, url, workload) {
  const state = await workload.open(page, url); // a new document load: a fresh page
  const injectionStart = await requireNoInjection(page, "at the start of the run");
  const parts = [];
  const endFocus = [];
  let recorded = 0;
  while (recorded < options.minFrames) {
    await workload.reset(page, parts.length === 0, url);
    const part = await recordKeyboardSequence(page, workload, state);
    parts.push(part);
    endFocus.push(await focusLineOf(page));
    recorded += part.active.length + part.idleFrames;
    if (parts.length > 50) throw new Error("the sequence did not record enough frames in 50 repeats");
  }
  const injectionEnd = await requireNoInjection(page, "at the end of the run");
  return { ...pool(parts), state, endFocus, injectionStart, injectionEnd };
}

function keyboardRunRows(name, number, run) {
  const rows = [runRow(number, run)];
  if (name === "5") {
    const cadence = run.gaps.length === 0 ? "n/a" : `p50 ${p(run.gaps, 50)} ms, p95 ${p(run.gaps, 95)} ms, max ${fixed(Math.max(...run.gaps), 1)} ms between key downs (${run.gaps.length} gaps within holds; asked for ${KEY_CADENCE_MS} ms)`;
    const halves = run.holds.map((hold) => hold.wanted);
    const right = halves.filter((_, index) => index % 2 === 0);
    const left = halves.filter((_, index) => index % 2 === 1);
    rows.push(`  repeat cadence observed in the page: ${cadence}`);
    rows.push(`  windows the planner wanted during each hold: Right ${JSON.stringify(right)}, Left ${JSON.stringify(left)} (one entry per sequence; a Left of zero means the first window was still held on the return, a Left of one or more means it was evicted or not held)`);
    rows.push(`  frames inside a window wait while the key was held (counted as active interaction, not idle wait): ${run.heldWaitFrames}`);
    rows.push(`  the focus after each sequence: ${run.endFocus.map((text) => JSON.stringify(text)).join(", ")}`);
  } else {
    rows.push(`  Zoom steps from Fit to the single-frame floor: ${run.state.floorPresses}; one key press per animation frame; requests during the runs: ${run.requests}`);
  }
  rows.push(`  __ttInject.count(): ${run.injectionStart} at the start and ${run.injectionEnd} at the end of this run (zero: no injection was armed or fired)`);
  return rows;
}

async function keyboardWorkload(page, url, name, browser) {
  const workload = name === "5" ? WORKLOAD_5 : WORKLOAD_6;
  const runs = [];
  for (let round = 1; round <= options.rounds; round += 1) runs.push(await keyboardRun(page, url, workload));
  const details = typeof workload.details === "function" ? workload.details(runs[0].state) : workload.details;
  const pooledActive = runs.flatMap((run) => run.active);
  const totalMs = pooledActive.reduce((sum, ms) => sum + ms, 0);
  const fps = (pooledActive.length / totalMs) * 1000;
  const frameRows = [];
  runs.forEach((run, index) => frameRows.push(...keyboardRunRows(name, index + 1, run)));
  frameRows.push(`All runs together (active interaction): p50 ${p(pooledActive, 50)} ms, p95 ${p(pooledActive, 95)} ms over ${pooledActive.length} frames, ${runs.reduce((sum, run) => sum + run.slow, 0)} over ${FRAME_MS} ms`);
  const windowWaits = runs.flatMap((run) => run.waits);
  frameRows.push(`Idle window waits of these runs, apart from the active figures: ${windowWaits.length === 0 ? "none" : `${windowWaits.length} wait(s), p50 ${p(windowWaits, 50)} ms, p95 ${p(windowWaits, 95)} ms, max ${fixed(Math.max(...windowWaits), 1)} ms`}`);
  return renderReport({
    measured: `${workload.title}: keyboard pan and zoom with real key events (${details})`,
    request: `4/4, 120 quarter-note BPM, 48 kHz; track ${runs[0].state.layout.track} px; sequence repeated until at least ${options.minFrames} frames; each run on a fresh page`,
    machine: machineText(),
    browser,
    build: "viewer measurement build (--features measure, release, dist/viewer-measure), the engine in a module Web Worker; injection never armed",
    clock: "requestAnimationFrame timestamps in the page; marks from performance.now()",
    runs: `${runs.length} run(s) of this workload, all listed; ${runs.reduce((sum, run) => sum + run.active.length, 0)} active-interaction frames measured in all`,
    startup: null,
    p50: null,
    p95: null,
    frameRows,
    fps,
    fpsRule: "met when the active-interaction frames, pooled over the runs, come at 60 FPS or more (frames divided by their total time)",
    notes: [
      "Bolt 6's keyboard workload, reported apart from U5's four; the U5 figures are re-run separately beside the B5 baseline",
      "the 60 FPS target is separate from the 50 ms engine target, from window latency and from keyboard latency (NFR4.5); none is derived from another and none is a gate",
      "a frame is marked as caused by a response when a tt:response-received, tt:parsed, tt:applied or tt:first-draw mark falls in it; such frames are counted, never excluded",
      "FULL GESTURE figures include idle window wait and are labelled as such; the repeat cadence of a held key is the key-down gap above, not a frame time",
    ],
  });
}

// ---------------------------------------------------------------------------
// U1's baseline (NFR4.3): the three Zoom in presses
// ---------------------------------------------------------------------------

const PRESS_PROBE = `(() => {
  const canvas = document.querySelector('[data-testid="timeline-canvas"]');
  const draws = () => Number(canvas.getAttribute("data-draw-count") ?? "0");
  window.__frames = [];
  const record = (time) => { window.__frames.push(time); requestAnimationFrame(record); };
  requestAnimationFrame(record);
  window.__probe = null;
  window.__arm = (testId) => {
    const button = document.querySelector('[data-testid="' + testId + '"]');
    const probe = { done: false, before: draws(), frames: 0 };
    window.__probe = probe;
    button.addEventListener("click", () => {
      probe.pressedAt = performance.now();
      const tick = () => {
        probe.frames += 1;
        if (draws() > probe.before) { probe.redrawnAt = performance.now(); probe.after = draws(); probe.done = true; }
        else requestAnimationFrame(tick);
      };
      requestAnimationFrame(tick);
    }, { capture: true, once: true });
  };
  return canvas.hasAttribute("data-draw-count");
})()`;

async function press(page, testId) {
  await page.evaluate(`window.__arm(${JSON.stringify(testId)})`);
  await page.click(testId);
  await page.waitFor("window.__probe.done", { timeout: 5000, label: `the redraw after ${testId}` });
  await sleep(150);
  const probe = await page.evaluate("window.__probe");
  const times = await page.evaluate(`window.__frames.filter((time) => time >= ${probe.pressedAt - 100} && time <= ${probe.redrawnAt + 100})`);
  const gaps = times.slice(1).map((time, index) => time - times[index]).sort((a, b) => a - b);
  return { frames: probe.frames, ms: probe.redrawnAt - probe.pressedAt, draws: probe.after - probe.before, longestGap: gaps.at(-1) ?? null, medianGap: gaps[Math.floor(gaps.length / 2)] ?? null };
}

async function baseline(page, url) {
  const IDLE_BETWEEN_PRESSES_MS = 600;
  const PRESSES = 3;
  await openViewer(page, url);
  if (!(await page.evaluate(PRESS_PROBE))) throw new Error("this build has no data-draw-count; build it with --features measure");
  const update = await press(page, "update-grid-button");
  await page.waitFor("document.querySelector('[data-testid=\"status-line\"]').textContent === 'Grid updated.'", { label: "Grid updated." });
  const presses = [];
  for (let round = 1; round <= options.rounds; round += 1) {
    if (round > 1) {
      await page.click("fit-range-button");
      await sleep(IDLE_BETWEEN_PRESSES_MS);
    }
    for (let number = 1; number <= PRESSES; number += 1) {
      await sleep(IDLE_BETWEEN_PRESSES_MS);
      presses.push({ round, number, ...(await press(page, "zoom-in-button")) });
    }
  }
  const rate = (frames, ms) => (frames / ms) * 1000;
  const gapText = (item) => (item.longestGap === null ? "no frame gap seen" : `animation-frame gaps around the press: longest ${item.longestGap.toFixed(1)} ms, median ${item.medianGap.toFixed(1)} ms`);
  const frameRows = presses.map(
    (item) => `Press ${item.number}${options.rounds > 1 ? ` (round ${item.round})` : ""}: ${item.frames} frame${item.frames === 1 ? "" : "s"}, ${item.ms.toFixed(1)} ms from press to redraw, ${rate(item.frames, item.ms).toFixed(1)} FPS (${item.draws} draw${item.draws === 1 ? "" : "s"} counted); ${gapText(item)}`,
  );
  const totalFrames = presses.reduce((sum, item) => sum + item.frames, 0);
  const totalMs = presses.reduce((sum, item) => sum + item.ms, 0);
  frameRows.push(`Overall: ${totalFrames} frames in ${totalMs.toFixed(1)} ms, ${rate(totalFrames, totalMs).toFixed(1)} FPS`);
  frameRows.push(`Update grid, for information and not counted above: ${update.frames} frame${update.frames === 1 ? "" : "s"}, ${update.ms.toFixed(1)} ms from the press to the first frame after the redraw, the whole round trip through the worker`);
  return { frameRows, fps: rate(totalFrames, totalMs), runs: presses.length };
}

// ---------------------------------------------------------------------------
// Run
// ---------------------------------------------------------------------------

const { server, url } = await startServer({ mounts: [["/", options.dist]], isolated: false });
const page = await launchBrowser(browserKind(), "frame-rate");
// A hang guard for the whole run (a normal run takes about 5 minutes): it stops Chrome and exits 3,
// never a pass. It is not a performance gate.
const watchdog = setTimeout(() => {
  process.stderr.write(`frame-rate: stopped after ${options.maxMinutes} minutes without finishing (a hang guard, --max-minutes). The results above are partial; the run is not a pass.\n`);
  page.close().catch(() => {}).finally(() => process.exit(3));
  setTimeout(() => process.exit(3), 5000).unref();
}, options.maxMinutes * 60000);
try {
  await page.addInitScript(INIT_SCRIPT);
  const layout = await openViewer(page, url);
  const browser = await describeRun(page, layout);

  if (options.baseline) {
    const result = await baseline(page, url);
    process.stdout.write(
      `${renderReport({
        measured: "viewer redraw after each of 3 Zoom in presses (two-bar overview to the first beat), from the press to the first animation frame after the draw count rises (U1's method, NFR4.3), now with the engine in a worker",
        request: "the viewer's default settings (120 quarter-note BPM, 4/4 grouped 1+1+1+1, 48 kHz, start bar 1, 2 bars, divisions 2 to 6) after Update grid",
        machine: machineText(),
        browser,
        build: "viewer measurement build (--features measure, release, dist/viewer-measure)",
        clock: "performance.now() in the page; frames counted with requestAnimationFrame",
        runs: `${result.runs} Zoom in presses in ${options.rounds} round${options.rounds === 1 ? "" : "s"}, 600 ms idle before each (idle time excluded)`,
        startup: null,
        p50: null,
        p95: null,
        frameRows: result.frameRows,
        fps: result.fps,
        fpsRule: "met when the overall rate is at least 60 FPS",
        notes: [
          "each press is one discrete step, so this is U1's baseline method repeated for comparison (NFR4.3), not the four workloads",
          "a press yields one or two frames, so frames divided by milliseconds is bounded by how soon after the press the next animation frame falls, not by how fast the viewer can draw",
          "the engine is not called by zoom; the figure is the viewer's own redraw, kept separate from the engine's p95",
        ],
      })}\n`,
    );
  } else {
    process.stdout.write(`Frame rate, workloads ${options.workloads.join(", ")} (U5's are 1, 2, 3, 4a and 4b; Bolt 6's keyboard workloads are 5 and 6, reported apart), ${browser}\nMachine: ${machineText()}\nEach workload: ${options.rounds} run(s), each at least ${options.minFrames} frames; one input event per animation frame (workload 5: a held key at ${KEY_CADENCE_MS} ms), 20 idle frames after each wheel notch; active-interaction figures exclude idle window wait, full-gesture figures are labelled and include it.\n\n`);
    for (const name of options.workloads) {
      if (name === "5" || name === "6") {
        process.stdout.write(`${await keyboardWorkload(page, url, name, browser)}\n\n`);
        continue;
      }
      const workload = await prepareWorkload(page, url, name);
      // The measurement build's injection counter, which a performance run needs at zero (NFR4.4).
      const injectionStart = await requireNoInjection(page, `at the start of workload ${name}`);
      const runs = [];
      for (let round = 1; round <= options.rounds; round += 1) runs.push(await runOnce(page, workload));
      const injectionEnd = await requireNoInjection(page, `at the end of workload ${name}`);
      const pooledActive = runs.flatMap((run) => run.active);
      const totalMs = pooledActive.reduce((sum, ms) => sum + ms, 0);
      const fps = (pooledActive.length / totalMs) * 1000;
      process.stdout.write(
        `${renderReport({
          measured: `${workload.title}: pan and zoom with real pointer and wheel events (${workload.details})`,
          request: `4/4, 120 quarter-note BPM, 48 kHz; track ${workload.layout.track} px; sequence repeated until at least ${options.minFrames} frames`,
          machine: machineText(),
          browser,
          build: "viewer measurement build (--features measure, release, dist/viewer-measure), the engine in a module Web Worker",
          clock: "requestAnimationFrame timestamps in the page; marks from performance.now()",
          runs: `${runs.length} run(s) of this workload, all listed; ${runs.reduce((sum, run) => sum + run.active.length, 0)} active-interaction frames measured in all`,
          startup: null,
          p50: null,
          p95: null,
          frameRows: [...runs.map((run, index) => runRow(index + 1, run)), `All runs together (active interaction): p50 ${p(pooledActive, 50)} ms, p95 ${p(pooledActive, 95)} ms over ${pooledActive.length} frames, ${runs.reduce((sum, run) => sum + run.slow, 0)} over ${FRAME_MS} ms`],
          fps,
          fpsRule: "met when the active-interaction frames, pooled over the runs, come at 60 FPS or more (frames divided by their total time)",
          notes: [
            "the 60 FPS target is separate from the 50 ms engine target, from window latency and from memory (NFR4.3); none is derived from another and none is a gate",
            "a frame is marked as caused by a response when a tt:response-received, tt:parsed, tt:applied or tt:first-draw mark falls in it; such frames are counted, never excluded",
            `__ttInject.count() read ${injectionStart} at the start and ${injectionEnd} at the end of these runs (zero: no injection was armed or fired)`,
          ],
        })}\n\n`,
      );
    }
  }
  const problems = page.console.filter((entry) => entry.level === "error" || entry.level === "warning");
  if (problems.length > 0) process.stderr.write(`frame-rate: the console held ${JSON.stringify(problems)}\n`);
} finally {
  clearTimeout(watchdog);
  await page.close();
  server.close();
}
