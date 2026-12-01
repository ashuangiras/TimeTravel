// The frame-rate script (NFR4.1, NFR4.2, NFR3.8). Run from the repository root:
//
//   trunk build --release --offline --features measure --dist dist/viewer-measure
//   node measure/frame-rate.mjs [--rounds N] [--dist dist/viewer-measure] [--browser chrome|firefox]
//
// It serves the MEASUREMENT build of the viewer on 127.0.0.1 (a free port, for
// the length of the run), opens it in headless Chrome, presses Update grid, then
// applies the three Zoom in presses one at a time with real mouse events.
//
// For each press it notes the time of the press (the page's own click event),
// waits until the timeline's read-only draw count (data-draw-count, which only
// the measurement build carries) increases, and counts the animation frames from
// the press to the first frame after that increase. Idle time between presses is
// never counted. It reports, per press, the frames, the milliseconds from press
// to redraw and the frame rate computed from them, then the same overall, in the
// fixed report layout (measure/report.js), with the browser version.
//
// A single press yields only a frame or two, so the per-press figure depends on
// where in a frame the press fell; the overall figure is the baseline. Neither
// is a gate and the script always exits 0 for a missed target. With --rounds N it
// repeats Fit range and the three presses N times and pools every press.

import { arch, cpus, platform } from "node:os";
import { existsSync } from "node:fs";
import { join, resolve } from "node:path";

import { browserKind, launchBrowser } from "./browsers.mjs";
import { sleep } from "./cdp.mjs";
import { renderReport } from "./report.js";
import { repositoryRoot, startServer } from "./serve.mjs";

const IDLE_BETWEEN_PRESSES_MS = 600;
const PRESSES = 3;

function parseArguments(argv) {
  const options = { rounds: 1, dist: join(repositoryRoot, "dist", "viewer-measure") };
  for (let index = 0; index < argv.length; index += 1) {
    if (argv[index] === "--rounds") options.rounds = Number.parseInt(argv[++index], 10);
    else if (argv[index] === "--dist") options.dist = resolve(argv[++index]);
    else if (argv[index] === "--browser") index += 1; // read by browsers.mjs
    else throw new Error(`unknown argument ${argv[index]}`);
  }
  if (!Number.isInteger(options.rounds) || options.rounds < 1) throw new Error("--rounds must be a positive whole number");
  return options;
}

// Installed once in the page. arm(testId) returns at once; the probe it makes
// settles when the next click on that button has been drawn.
const PROBE = `(() => {
  const canvas = document.querySelector('[data-testid="timeline-canvas"]');
  const draws = () => Number(canvas.getAttribute("data-draw-count") ?? "0");
  // The time of every animation frame, kept to show the display's own cadence around each press.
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
        if (draws() > probe.before) {
          probe.redrawnAt = performance.now();
          probe.after = draws();
          probe.done = true;
        } else {
          requestAnimationFrame(tick);
        }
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
  // The gaps between animation frames from 100 ms before the press to 100 ms after the redraw.
  const times = await page.evaluate(`window.__frames.filter((time) => time >= ${probe.pressedAt - 100} && time <= ${probe.redrawnAt + 100})`);
  const gaps = times.slice(1).map((time, index) => time - times[index]).sort((a, b) => a - b);
  return {
    frames: probe.frames,
    ms: probe.redrawnAt - probe.pressedAt,
    draws: probe.after - probe.before,
    longestGap: gaps.at(-1) ?? null,
    medianGap: gaps[Math.floor(gaps.length / 2)] ?? null,
  };
}

const options = parseArguments(process.argv.slice(2));
if (!existsSync(join(options.dist, "index.html"))) {
  process.stderr.write(
    `frame-rate: ${options.dist} is missing. Run: trunk build --release --offline --features measure --dist dist/viewer-measure\n`,
  );
  process.exit(1);
}

const { server, url } = await startServer({ mounts: [["/", options.dist]], isolated: false });
const page = await launchBrowser(browserKind(), "frame-rate");
try {
  await page.navigate(url);
  const ready = await page.waitFor("typeof timetravelBridge !== 'undefined' ? timetravelBridge.whenReady().then((x) => x === null) : false", { label: "the bridge" });
  if (ready !== true) throw new Error("the bridge did not start");
  await page.waitFor("document.querySelector('[data-testid=\"timeline-canvas\"]') !== null", { label: "the timeline" });
  const hasCount = await page.evaluate(PROBE);
  if (!hasCount) throw new Error("this build has no data-draw-count; build it with --features measure");

  // Set-up, outside the zoom figures: Update grid shows the two-bar grid. It is also timed on its own, end to
  // end (the bridge call, the viewer's conversion of the result, and the first draw), as extra information.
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
  const gapText = (p) => (p.longestGap === null ? "no frame gap seen" : `animation-frame gaps around the press: longest ${p.longestGap.toFixed(1)} ms, median ${p.medianGap.toFixed(1)} ms`);
  const frameRows = presses.map(
    (p) =>
      `Press ${p.number}${options.rounds > 1 ? ` (round ${p.round})` : ""}: ${p.frames} frame${p.frames === 1 ? "" : "s"}, ${p.ms.toFixed(1)} ms from press to redraw, ${rate(p.frames, p.ms).toFixed(1)} FPS (${p.draws} draw${p.draws === 1 ? "" : "s"} counted); ${gapText(p)}`,
  );
  const totalFrames = presses.reduce((sum, p) => sum + p.frames, 0);
  const totalMs = presses.reduce((sum, p) => sum + p.ms, 0);
  frameRows.push(`Overall: ${totalFrames} frames in ${totalMs.toFixed(1)} ms, ${rate(totalFrames, totalMs).toFixed(1)} FPS`);
  frameRows.push(
    `Update grid, for information and not counted above: ${update.frames} frame${update.frames === 1 ? "" : "s"}, ${update.ms.toFixed(1)} ms from the press, through the bridge call and the viewer's conversion of the result, to the first frame after the redraw`,
  );

  const browserLabel = await page.label();
  process.stdout.write(
    `${renderReport({
      measured: `viewer redraw after each of ${PRESSES} Zoom in presses (two-bar overview to the first beat), from the press to the first animation frame after the draw count rises`,
      request: "the viewer's default settings (120 quarter-note BPM, 4/4 grouped 1+1+1+1, 48 kHz, start bar 1, 2 bars, divisions 2 to 6) after Update grid",
      machine: `${cpus()[0]?.model ?? "CPU not reported"} (${platform()} ${arch()}, ${cpus().length} logical processors)`,
      browser: `${browserLabel} (headless, driven with real mouse events)`,
      build: "viewer measurement build (--features measure, release, dist/viewer-measure)",
      clock: "performance.now() in the page; frames counted with requestAnimationFrame",
      runs: `${presses.length} Zoom in presses in ${options.rounds} round${options.rounds === 1 ? "" : "s"}, ${IDLE_BETWEEN_PRESSES_MS} ms idle before each (idle time excluded)`,
      startup: null,
      p50: null,
      p95: null,
      frameRows,
      fps: rate(totalFrames, totalMs),
      fpsRule: "met when the overall rate is at least 60 FPS",
      notes: [
        "each press is one discrete step, so this is an early baseline; continuous pan and zoom is measured when it exists (U5, U6)",
        "a press yields one or two frames, so frames divided by milliseconds is bounded by how soon after the press the next animation frame falls, not by how fast the viewer can draw; the animation-frame gaps show whether any frame was dropped around the press",
        "the engine is not called by zoom; the figure is the viewer's own redraw, kept separate from the engine's p95",
      ],
    })}\n`,
  );
  const problems = page.console.filter((entry) => entry.level === "error" || entry.level === "warning");
  if (problems.length > 0) process.stderr.write(`frame-rate: the console held ${JSON.stringify(problems)}\n`);
} finally {
  await page.close();
  server.close();
}
