// What the window-latency and frame-rate scripts share (Step 20): driving the
// viewer's MEASUREMENT build in headless Chrome, reading its performance marks and
// the whole-browser memory. Node standard library only; Chrome only (the marks and
// the worker sessions need the DevTools protocol). Not part of scripts/check.sh.

import { execFile } from "node:child_process";
import { cpus, arch, platform } from "node:os";

import { sleep } from "./cdp.mjs";

/** The timeline's label column in CSS pixels (Layout::STANDARD); the track is the canvas less this. */
export const LABEL = 150;
/** One bar of 4/4 at 120 quarter-note BPM and 48 kHz, in frames, and the default two-bar range. */
export const BAR_FRAMES = 96000;

export const q = (testId) => `document.querySelector('[data-testid="${testId}"]')`;

/** The ten marks of the measurement build (PD, "How each figure is measured"). */
export const TEN_MARKS = [
  "tt:request-wanted",
  "tt:request-sent",
  "tt:response-received",
  "tt:parsed",
  "tt:applied",
  "tt:first-draw",
  "tt:draw-start",
  "tt:draw-end",
  "tt:worker-created",
  "tt:worker-ready",
];

/**
 * Installed in every page before its own scripts: the time of the last click (the
 * triggering event of the window workloads), the time "Grid updated." appeared, and a
 * recorder of animation frames and input events for the frame-rate workloads. It
 * reads nothing the page does not already show and changes nothing.
 */
export const INIT_SCRIPT = `(() => {
  window.__ttTriggerAt = null;
  window.__ttGridUpdatedAt = null;
  window.addEventListener("click", () => { window.__ttTriggerAt = performance.now(); window.__ttGridUpdatedAt = null; }, true);
  new MutationObserver(() => {
    if (window.__ttGridUpdatedAt !== null || window.__ttTriggerAt === null) return;
    const line = document.querySelector('[data-testid="status-line"]');
    if (line && line.textContent === "Grid updated.") window.__ttGridUpdatedAt = performance.now();
  }).observe(document, { childList: true, subtree: true, characterData: true });
  // The recorder of the frame-rate workloads: the time of every animation frame and
  // of every pointer or wheel event that reaches the page, while it is recording.
  const recorder = { on: false, frames: [], events: [] };
  window.__ttRecorder = recorder;
  const frame = (time) => { if (recorder.on) recorder.frames.push(time); requestAnimationFrame(frame); };
  requestAnimationFrame(frame);
  for (const type of ["pointerdown", "pointermove", "pointerup", "wheel", "keydown"]) {
    window.addEventListener(type, () => { if (recorder.on) recorder.events.push(performance.now()); }, true);
  }
})()`;

/** Opens the viewer at a URL and waits until the worker has started and the canvas is laid out. */
export async function openViewer(page, url) {
  page.console.length = 0;
  if (page.requests) page.requests.length = 0;
  await page.navigate(url);
  await page.waitFor(`document.querySelector('[data-testid="timeline-canvas"]') !== null && typeof timetravelBridge !== "undefined"`, { label: "the viewer" });
  const ready = await page.evaluate("timetravelBridge.whenReady().then((value) => value === null)");
  if (ready !== true) throw new Error("the bridge worker did not start");
  await page.evaluate("new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)))");
  const hook = await page.evaluate('typeof window.__ttMeasure === "object" && typeof window.__ttMeasure.memory === "function"');
  if (!hook) throw new Error("this build has no __ttMeasure hook; build it with --features measure from index-measure.html (see measure/README.md)");
  return layoutOf(page);
}

/** The geometry the figures are reported with. */
export async function layoutOf(page) {
  const geometry = await page.evaluate(`(() => {
    const box = ${q("timeline-canvas")}.getBoundingClientRect();
    return { canvasWidth: Math.floor(box.width), canvasHeight: box.height, dpr: window.devicePixelRatio, innerWidth: window.innerWidth, innerHeight: window.innerHeight };
  })()`);
  return { ...geometry, track: geometry.canvasWidth - LABEL };
}

export async function setField(page, testId, value) {
  await page.evaluate(`(() => { const e = ${q(testId)}; e.focus(); e.select(); })()`);
  await page.type(value);
}

/** Waits until nothing is loading: the status line shows an answer, not "Updating" or "Loading". */
export async function settle(page, pauseMs = 80) {
  await page.waitFor(`!${q("status-line")}.textContent.startsWith("Updating") && !${q("status-line")}.textContent.startsWith("Loading")`, { label: "the viewer to settle", timeout: 30000 });
  await sleep(pauseMs);
}

/**
 * Presses Update grid and waits until its first window has been applied. It counts the
 * `tt:applied` marks of an update before the press (the status line may still read
 * "Grid updated." from the last time, so it cannot tell the new grid from the old).
 */
export async function updateGrid(page) {
  const applied = `performance.getEntriesByType("mark").filter((m) => m.name === "tt:applied" && m.detail.kind === "update").length`;
  const before = await page.evaluate(applied);
  await page.click("update-grid-button");
  await page.waitFor(`${applied} > ${before}`, { label: "the update's first window", timeout: 30000 });
  await page.waitFor(`${q("status-line")}.textContent === "Grid updated."`, { label: "Grid updated.", timeout: 30000 });
  await settle(page);
}

export const rowDivisions = (page) =>
  page.evaluate(`[...document.querySelectorAll('[data-testid^="row-"][data-testid$="-remove-button"]')].map((b) => Number(b.getAttribute("data-testid").split("-")[1]))`);

export async function addRow(page, division) {
  await setField(page, "add-row-input", String(division));
  await page.click("add-row-button");
  await page.waitFor(`document.querySelector('[data-testid="row-${division}-remove-button"]') !== null`, { label: `the 1/${division} row`, timeout: 30000 });
  await settle(page);
}

export async function removeRow(page, division) {
  await page.click(`row-${division}-remove-button`);
  await page.waitFor(`document.querySelector('[data-testid="row-${division}-remove-button"]') === null`, { label: `the 1/${division} row removed` });
  await settle(page);
}

/** Changes the rows to exactly `wanted` (2 to 12 rows, so a row is added whenever there is room and removed whenever more than two remain). */
export async function setRows(page, wanted) {
  for (let step = 0; step < 100; step += 1) {
    const have = await rowDivisions(page);
    const unwanted = have.filter((d) => !wanted.includes(d));
    const missing = wanted.filter((d) => !have.includes(d));
    if (unwanted.length === 0 && missing.length === 0) return;
    if (missing.length > 0 && have.length < 12) await addRow(page, missing[0]);
    else if (unwanted.length > 0 && have.length > 2) await removeRow(page, unwanted[0]);
    else throw new Error(`could not set the rows to ${wanted}: they are ${have}`);
  }
  throw new Error(`could not set the rows to ${wanted} in 100 steps`);
}

/** The tt: marks written at or after a page time. */
export const readMarks = (page, since = 0) =>
  page.evaluate(`performance.getEntriesByType("mark").filter((m) => m.name.startsWith("tt:") && m.startTime >= ${since}).map((m) => ({ name: m.name, at: m.startTime, detail: m.detail }))`);

export const pageNow = (page) => page.evaluate("performance.now()");

/**
 * The measurement build's injection counter (window.__ttInject.count(): arms and
 * consumptions since the page loaded, never reset by clear()). A performance run must
 * read zero at its start and at its end (PD "How the measurement build's injection
 * reaches the lifecycle", NFR4.4); no performance script ever arms an injection.
 */
export async function injectionCount(page) {
  const value = await page.evaluate('typeof window.__ttInject === "object" && typeof window.__ttInject.count === "function" ? window.__ttInject.count() : null');
  if (typeof value !== "number") throw new Error("this build has no __ttInject; build the measurement build (see measure/README.md), dist/viewer-measure may be stale");
  return value;
}

/** Reads the counter and throws unless it is zero; `when` says which reading this is. */
export async function requireNoInjection(page, when) {
  const count = await injectionCount(page);
  if (count !== 0) throw new Error(`the injection counter read ${count} ${when}; a performance run needs zero (it is discarded)`);
  return count;
}

/** Moves the keyboard focus to the timeline the way a person does: the skip link, then Enter. */
export async function skipToTimeline(page) {
  await page.evaluate(`${q("skip-link")}.focus()`);
  await page.press("Enter");
  await sleep(100);
}

/** Waits until the request gate is empty: nothing in the worker, nothing waiting, nothing received and not applied. */
export const gateIdle = (page, timeout = 15000) =>
  page.waitFor(`(() => { const g = window.__ttMeasure.gate(); return g.inFlight === null && g.waiting === false && g.receivedUnapplied.length === 0; })()`, { label: "the request gate to be idle", timeout });

/** The smallest step performance.now() shows in this page, in milliseconds (the clock's resolution). */
export function clockStep(page) {
  return page.evaluate(`(() => { let step = Infinity; let last = performance.now(); for (let i = 0; i < 200000; i += 1) { const now = performance.now(); if (now > last) { step = Math.min(step, now - last); last = now; } } return step; })()`);
}

/** The resident set size, in bytes, of a process and all its descendants (read with ps). */
export function treeRss(rootPid) {
  return new Promise((resolveRss) => {
    execFile("ps", ["-axo", "pid=,ppid=,rss="], { maxBuffer: 16 * 1024 * 1024 }, (error, stdout) => {
      if (error) return resolveRss(0);
      const children = new Map();
      const rss = new Map();
      for (const line of stdout.split("\n")) {
        const [pid, ppid, kilobytes] = line.trim().split(/\s+/).map(Number);
        if (!Number.isFinite(pid)) continue;
        rss.set(pid, kilobytes * 1024);
        children.set(ppid, [...(children.get(ppid) ?? []), pid]);
      }
      let total = 0;
      const pending = [rootPid];
      while (pending.length > 0) {
        const pid = pending.pop();
        total += rss.get(pid) ?? 0;
        pending.push(...(children.get(pid) ?? []));
      }
      resolveRss(total);
    });
  });
}

export const mebibytes = (bytes) => `${(bytes / 1048576).toFixed(1)} MiB`;

export const machineText = () => `${cpus()[0]?.model ?? "CPU not reported"} (${platform()} ${arch()}, ${cpus().length} logical processors)`;

/** The browser, the run mode and the window, recorded with every figure (NFR4.2, NFR5.1). */
export async function describeRun(page, layout) {
  const label = await page.label();
  return `${label} (headless, driven with real mouse and key events; window ${layout.innerWidth} x ${layout.innerHeight} CSS px, device pixel ratio ${layout.dpr}, canvas ${layout.canvasWidth} px, track ${layout.track} px)`;
}

/** Percentile by nearest rank (as in measure/report.js) of unsorted numbers; null for none. */
export function percentile(values, percent) {
  const sorted = values.filter((value) => Number.isFinite(value)).sort((a, b) => a - b);
  if (sorted.length === 0) return null;
  return sorted[Math.ceil((percent * sorted.length) / 100) - 1];
}

export const fixed = (value, digits = 3) => (value === null || value === undefined ? "n/a" : value.toFixed(digits));
