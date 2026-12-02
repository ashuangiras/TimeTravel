// The browser checks of the viewer (B1 checkpoint 4, rewritten section by section
// for Bolt 5): the DOM-level checks and the manual checklist of
// unit-test-instructions.md and the accessibility checklist, driven in headless
// Chrome with real mouse and keyboard events over the DevTools protocol
// (measure/cdp.mjs). Not part of scripts/check.sh.
//
//   trunk build --release --offline --locked                                        (dist/viewer)
//   trunk build --release --offline --locked --features measure --dist dist/viewer-measure \
//       --html-output index.html crates/timetravel-viewer/index-measure.html        (dist/viewer-measure)
//   node measure/browser-checks.mjs [--shots] [--only V1,S14,...]
//   (bash scripts/check.sh runs both builds; the second command is the measurement
//   variant, built from its own page so that it loads the measurement shim and worker)
//
// It serves dist/viewer and dist/viewer-measure on 127.0.0.1 (free ports, for the
// length of the run), prints one line per check (pass or FAIL, with what was
// seen), and exits 1 if any check failed. --shots also saves PNGs of the canvas
// into target/measure-scratch/ (git-ignored).
//
// THE CHECK LIST (Bolt 5, checkpoint 4, steps 13 to 15). Each id says the step
// that built the interaction it checks:
//
//   Step 13  W1   the module worker starts and a window round trip works
//            W2   the page stays responsive while a request is pending
//   Step 14  P1   page structure: skip link, landmarks, headings, one status and one alert region
//            P2   AC7.1.3 and S5: keyboard only, the Tab order, scenario 14 (bar 2, one bar)
//            S15  scenario 15 and S1 to S3b: the messages, focus on the field, nothing sent
//            M1   each message is announced once (the live regions add one element per line)
//            E3   (with U1) Update grid stays enabled and focused while pending, "Updating ...", newest wins
//   Step 15  R1   scenario 6: the Add refusals, the 12-row cap, Add before the first grid
//            R2   scenario 7 and focus after Remove (R5)
//            R3   AC7.2.2 path: Remove and the selection (scenario 8, interim rule)
//            R4   scenario 27 and R6: the wait text while an update or a row fetch is pending
//            R5   R2: a row that needs a fetch is tentative, a dense row commits at once
//   Step 16  F1   density bands at the 1,000-bar Fit, ticks at a one-bar view, the same words in each row label's description
//            F2   AC7.3.6, T7: the single-frame inset at the floor (h3, one mark per frame, 24 px apart)
//            F3   scenarios 28 to 28d: the exact 225-frame views 0, 600, 1,425 and 2,400 (the hatched spans, then the ticks)
//            F4   scenario 28e: the 48 kHz regression, a 1/24001 row is too big on its own and never requested
//   Step 17  P3   T4/T5, scenarios 11a, 11b, 23: drag exactness, whole dx since the press, both clamps, click versus drag
//            P4   T3, scenario 10: wheel anchoring, the default scroll prevented over the canvas only
//            P5   T12, scenarios 22 to 24 and Q9: click and drag, frames 4,800 and 4,000 by pointer
//            P6   T11, scenarios 20 and 20b: the scrollbar thumb, track click and thumb drag
//            P7   SC3, NFR10.4: a canvas narrowed to 320 px keeps working; a width below the label column is ignored
//            P8   SC3: pointercancel ends a gesture with no hit
//   Step 18  N1   scenarios 2, 3, 18: the first window, the window at bars 500 and 501, the last permitted window
//            N2   scenario 16: a pan during a pending window, one more request for the latest view
//            N3   scenarios 17 and 29: a failed window is shown once, never resent, and its bars say so
//            N4   scenarios 26a and 26b: a row change during a live window fetch; a failed row fetch
//            N5   SC9: a worker failure during a window fetch, the page responsive, the latched wording
//            N6   scenarios 8b, 8c, 12: the pinned tile, a membership query, the selection kept as unverified
//            N7   PD4a, SC5: a too-large answer fails only that request and latches nothing
//
// Bolt 6 (U6), checkpoint 3a, plan steps 11 and 12 (each id says what it checks; the
// U6 functional design's rule and scenario numbers are in each name):
//
//   Step 11  KB1  K1, scenarios 5 and 7: the exact key table, with and without Shift, Ctrl, Meta and Alt;
//                 the page stops the default action only for a handled key
//            KB1b K1: a held key is a new press each time; a composing key is not handled
//            KB2  K2, AC7.3.7, scenario 6: keys typed in the Tempo and Add fields change nothing
//            KB3  K3, F6, scenario 1: the skip link puts the focus on the timeline and lands the first stop;
//                 with no grid yet the timeline takes the focus and nothing is announced
//   Step 12  KB4  scenarios 1 to 4 and the Q9 path by keyboard: the focus line is written once per landing
//            KB5  scenarios 19a, 19f, 19g, 47 (as far as the page reaches them): a blocked move says why once
//            KB6  scenario 26: the unverified lines and the one announcement
//        (the scenarios that need a failed or a held window are checkpoint 4, with the injection)
//
// Bolt 6 (U6), checkpoint 3b, plan steps 13 to 15. The views are read from the measurement
// build (a read only); the checks marked SHIPPED use the shipped build and no hook:
//
//   Step 13  SP1  SHIPPED. Scenario 36 (P1, P2, N5; AC7.2.3): four real + presses to 164.0625 frames, then
//                 Down x5, Right, Right, Left, Left; the eleven focus lines; Enter on a span (scenario 37)
//            SP1b the same key presses on the measurement build, the views read and compared with N4's arithmetic
//            SP2  SHIPPED. Scenarios 43 and 46 (F1, F6, P4, H1): a row with no tick in view, its status stop,
//                 Right, Down, Down, and the label clicks; Enter on a status stop does nothing
//            SP2b the same with the exact view [1,000, 1,164): the views of scenario 43
//   Step 14  VK1  scenarios 7 to 12 (Z1 to Z3; AC7.3.3 to AC7.3.5): `+`, `=`, `-`, `0` and the keypad keys,
//                 an off-screen focus revealed and zoomed on, Shift+Right, End, Home and the clamped edges
//            CL1  scenarios 33, 33b, 33d (F6, H1): the pointer entry reveals nothing, the keyboard entry does
//            CL2  SHIPPED. Scenario 40 and the span preview: a click on a span focuses it and keeps the selection
//            PR1  repair (F5, F6): a press that ends without a pointer up leaves no stale pointer-entry flag; the next
//                 Tab into the canvas reveals an off-screen stored focus
//            ZB1  repair (Z1, AC7.3.2): the Zoom buttons keep the focused tick at the same pixel as + and - do; with
//                 nothing focused Zoom in keeps the left edge
//            SE1  SHIPPED. Scenarios 23 and 24 (S2, S3; AC7.2.2): the three outcomes after a removal
//            SE3  SHIPPED. Scenarios 30 to 32 (AC7.5.1, AC7.5.3): the focus line and the selection through an update
//            SE2  scenario 25 (S4, I3): "Not checked yet" and the one announcement (U5's __delayIf stub)
//            SE2b scenario 27: "The check failed for" (U5's __delayIf and __failIf stubs)
//   Step 15  HV1  SHIPPED. Scenario 39 (H2, I4; NFR6.4): the hover preview, hidden from assistive technology,
//                 removed by a key, a wheel turn, leave and a press
//            PM1  scenarios 13, 14 and 20 (N2, N3): a pending move waits for bar 561 and completes (U5's __delays stub)
//            PM2  scenarios 15, 16 and 44 (N3, A1): a newer key, a blur, a wheel turn, a drag, Zoom in, Zoom out
//                 and Fit range each invalidate the move; the late window moves nothing
//            PM3  scenarios 19 and 19g (N3, N7): a refused window (U5's __failIf stub): the alert, no N7 line,
//                 then the reason once
//        PM1 to PM3 hold a window's answer back with U5's existing check stubs (window.__delays, __failIf), the
//        "running" stage only; checkpoint 4's injection repeats them by the held request id with the stage reported.
//
// Bolt 6 (U6), checkpoint 4b-i, the correctness half of plan step 18: the measurement build's injection
// (window.__ttInject: delayWindows, holdApplied, failNextWindow, clear, count) against the real page, the real
// worker and the real engine. Every check reads the stage of the held request BY ITS ID: the marks tt:inject-held
// (detail id and stage "deliver" or "apply"), tt:response-received and tt:applied, and window.__ttMeasure.gate()
// ({ inFlight, inFlightKind, waiting, waitingKind, receivedUnapplied }). Injection is used here only; the performance
// scripts never arm it and read __ttInject.count() as zero at the start and end. After the results the script
// prints an injection scenario report: pass, fail or not run, the stage reached, the scenarios that run only as
// logic tests and the ones the page cannot reach, with the reason.
//
//            IJ1  13, 14, 20: delayWindows, stage RUNNING; the marks in order, retargets 0, one-shot arm
//            IJ2  13, 14: holdApplied, stage RECEIVED-BUT-UNAPPLIED (in receivedUnapplied, not in flight)
//            IJ3  13, 14: stage QUEUED (a held window ahead of it; gate().waiting), the one press survives
//            IJ4a 15, 16, 44: nine cancelling actions at the RUNNING stage; the late answer moves nothing
//            IJ4b the same at the RECEIVED-BUT-UNAPPLIED stage
//            IJ4c the same at the QUEUED stage
//            IJ5  19, 19g: failNextWindow (a real engine refusal): the alert once, the move dropped, no N7 line, a
//                 later Right announces the reason once, no latch, the failed window never resent, the next loads
//            IJ6  19h(c): an older window failure does not suppress the N7 line
//            IJ7  eligibility: row, pin and membership requests leave an arm armed; count() arithmetic
//            IJ8  48, 49: a status stop at the loaded window's edge and in an unheld bar, stage RUNNING
//            IJ9  52: the range edge (RangeEnd, both directions), silent
//
// X4 (the real trap) compares the settled canvas with the previous-result drawing an ordinary failed update leaves
// (it used to compare it with the pixels before the update, which raced the one legitimate redraw).
//
// The checks of the U1 page that still hold are kept under their old ids (V1, V2,
// A1 to A4, K1, S1, E1 to E3, T1, G1 to G3, C1, D1, AX-*) and were adapted where
// the page changed (the promise-returning bridge, the new texts, the track width
// that follows the canvas, the previous-result border after a failed update).
// Scenario 21 (eviction with every tile in view) is covered natively only. The
// Step 16 to 18 checks that need the exact view or the draw count run on the
// measurement build (dist/viewer-measure): it has window.__ttMeasure (setView and
// view), which the shipped build does not.
//
// Step 20 adds the correctness evidence of monitoring-design.md, on the shipped
// page unless it says otherwise:
//
//   X1   network and storage (NFR9.3): every request of the page AND of the worker goes to 127.0.0.1
//        (the worker's imports and its WebAssembly file are seen through the worker session), and
//        no storage area is used by either
//   X2   console (NFR10.5): a full session wrote nothing on the page or in the worker; a probe line
//        written in the worker is seen, which proves the worker's console is being observed
//   X3   announcements and structure (NFR6.1, NFR6.3, NFR6.4): focusing the Timeline adds no line to
//        the status or alert region; its accessible name and description; one Tab stop; visible focus
//   X4   a REAL trap inside the real worker (a test-only replacement of bridge/timetravel_bridge.js
//        served through the server's override, whose handleRequest runs a hand-assembled module
//        containing `unreachable`): one latch, one message, one console line, the page stays
//        responsive to pan, zoom and Update grid. Unverified until it has run
//   X5   a worker START failure (the server answers 500 for the .wasm file): the page stays responsive,
//        one latch, one message, one console line
//   X6   the worker round trip on the measurement build: the marks, their details and the memory read
//
// A check that cannot cover the worker (no worker session could be attached) is reported as a
// GAP, not as passed. Stubs: a simulated trap and a simulated failed start replace members of the
// page's global `timetravelBridge` object (the bridge guard's replaceable seam); one failed start is
// also made for real by serving a 500 for the bridge's .wasm file, and a trap for real by X4. A request
// can be held back (window.__delays) so that a call is pending long enough to be seen. The scripts say
// which is which in each result.

import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";

import { browserKind, launchBrowser } from "./browsers.mjs";
import { MODIFIERS, sleep } from "./cdp.mjs";
import { repositoryRoot, startServer } from "./serve.mjs";

const withShots = process.argv.includes("--shots");
// --url <base>: check the viewer served at <base> (for example the one `trunk serve` serves at
// http://127.0.0.1:8080/) instead of serving dist/viewer here; the check that needs this script's
// own server to fail a file (G3) is then skipped. --only A1,A3: run just those checks.
const argumentValue = (name) => {
  const at = process.argv.indexOf(name);
  return at === -1 ? null : process.argv[at + 1];
};
const externalBase = argumentValue("--url");
const only = argumentValue("--only")?.split(",") ?? null;
const fixtureRequest = JSON.parse(readFileSync(join(repositoryRoot, "fixtures/grid/two-bar-divisions-2-6.json"), "utf8")).request;

// The timeline's geometry, in CSS pixels (Layout::STANDARD in timetravel-viewer-core).
const LABEL = 150;
let TRACK = 720; // updated from the canvas's real width by open(): the track is the canvas less the label column
const RULER = 56;
const ROW = 36;
const SCROLLBAR = 16; // the strip under the rows
const INSET = 84; // the single-frame inset under the scrollbar strip, at the floor only
const INSET_TOP = () => RULER + 5 * ROW + SCROLLBAR;
const ROWS = { "1/2": 0, "1/3": 1, "1/4": 2, "1/5": 3, "1/6": 4 };
const SPAN_FIRST_BEAT = 24000;
const tickPoint = (row, frame, span = SPAN_FIRST_BEAT) => ({ x: LABEL + (frame / span) * TRACK, y: RULER + ROWS[row] * ROW + ROW / 2 });

const results = [];
// The stage each injection check reached, by check id (printed in the injection report after the results).
const stageNotes = new Map();
const failWasm = { on: false };
// The real worker trap (X4): while `on`, the server answers /bridge/timetravel_bridge.js with a
// test-only module (below) and serves the real glue as /bridge/real-glue.js.
const trapBridge = { on: false };
let activePage = { cannotRun: {} };

/** A check that could only be done in part: reported as a gap, never as passed. */
class Gap extends Error {}

async function check(id, name, how, run) {
  if (only && !only.includes(id)) return;
  if (id === "G3" && externalBase) return;
  const cannot = activePage.cannotRun?.[id];
  if (cannot) {
    results.push({ id, name, pass: null, detail: `not run: ${cannot}`, how });
    return;
  }
  try {
    const detail = await run();
    results.push({ id, name, pass: true, detail: detail ?? "", how });
  } catch (error) {
    if (error instanceof Gap) results.push({ id, name, pass: null, detail: `GAP (listed as unverified, not passed): ${error.message}`, how });
    else results.push({ id, name, pass: false, detail: error.message, how });
  }
}

function expect(condition, message) {
  if (!condition) throw new Error(message);
}
const same = (actual, wanted, label) => expect(actual === wanted, `${label}: expected ${JSON.stringify(wanted)}, saw ${JSON.stringify(actual)}`);

// ---------------------------------------------------------------------------
// Page helpers
// ---------------------------------------------------------------------------

const COUNTER_SCRIPT = `(() => {
  // Counts every call of the bridge's text entry (and what each was given), and
  // can hold an answer back: window.__delays is a list of milliseconds, taken one
  // per call, that the answer is delayed by after the worker has given it (so a
  // call stays pending that long). It does not change what the call returns.
  let current;
  window.__calls = [];
  window.__delays = [];
  window.__delayIf = null;
  window.__failIf = null;
  Object.defineProperty(globalThis, "timetravelBridge", {
    configurable: true,
    get() { return current; },
    set(value) {
      current = value;
      if (value && !value.__counted) {
        const handle = value.handleRequest;
        value.handleRequest = (text) => {
          window.__calls.push(text);
          // window.__delayIf, a function of the parsed request, holds the answers it names back
          // for the milliseconds it returns (checkpoint 3b: a membership query held back); a call
          // it does not name takes the next entry of window.__delays, as before.
          let delay = window.__delays.shift() ?? 0;
          // window.__failIf, a function of the parsed request, makes the answer the real
          // engine's error document (an engine refusal of an invalid request): a failed fetch.
          let parsed = null;
          try { parsed = JSON.parse(text); } catch (error) { parsed = null; }
          const held = window.__delayIf && parsed ? window.__delayIf(parsed) : 0;
          if (held) delay = held;
          const failing = window.__failIf && parsed && window.__failIf(parsed);
          const answer = handle.call(value, failing ? "not a request" : text);
          return delay ? Promise.resolve(answer).then((result) => new Promise((done) => setTimeout(() => done(result), delay))) : answer;
        };
        value.__counted = true;
      }
    },
  });
  // Every element added inside the status region or the alert region, in order:
  // each one is one announcement (M1).
  window.__live = [];
  new MutationObserver((records) => {
    for (const record of records) {
      for (const node of record.addedNodes) {
        if (node.nodeType !== 1 || node.matches("[role=status], [role=alert]")) continue;
        const region = (record.target.closest ? record.target.closest("[role=status], [role=alert]") : null) ?? null;
        if (region) window.__live.push({ role: region.getAttribute("role"), text: node.textContent });
      }
    }
  }).observe(document, { childList: true, subtree: true });
})()`;

// The alert lines exist only while there is an alert: a missing one reads as empty text.
const NO_ELEMENT = '{ textContent: "", innerHTML: "", getAttribute: () => null }';
const q = (id) => (id === "error-text" ? `(document.querySelector('[data-testid="${id}"]') ?? ${NO_ELEMENT})` : `document.querySelector('[data-testid="${id}"]')`);

function pageTools(page) {
  const tools = {
    text: (id) => page.evaluate(`${q(id)}?.textContent ?? null`),
    active: () => page.evaluate(`document.activeElement?.getAttribute("data-testid") ?? document.activeElement?.tagName ?? null`),
    calls: () => page.evaluate("window.__calls.length"),
    hash: () =>
      page.evaluate(`(() => {
        const s = ${q("timeline-canvas")}.toDataURL();
        let h = 2166136261;
        for (let i = 0; i < s.length; i += 1) { h ^= s.charCodeAt(i); h = Math.imul(h, 16777619); }
        return (h >>> 0).toString(16) + ":" + s.length;
      })()`),
    async open(base) {
      page.console.length = 0;
      if (page.requests) page.requests.length = 0;
      await page.navigate(base);
      await page.waitFor(`document.querySelector('[data-testid="timeline-canvas"]') !== null && typeof timetravelBridge !== "undefined"`, { label: "the viewer" });
      await page.evaluate("timetravelBridge.whenReady().then(() => true)");
      // The track follows the canvas's width, rounded down; the page syncs it at its first frames.
      await page.evaluate("new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)))");
      TRACK = (await page.evaluate(`Math.floor(${q("timeline-canvas")}.getBoundingClientRect().width)`)) - LABEL;
    },
    async clickAndWait(testId) {
      const before = await tools.hash();
      await page.click(testId);
      await page.waitFor(`(() => { const s = ${q("timeline-canvas")}.toDataURL(); return s.length > 0; })()`);
      for (let wait = 0; wait < 100 && (await tools.hash()) === before; wait += 1) await sleep(20);
    },
    async updateGrid() {
      await page.click("update-grid-button");
      await page.waitFor(`${q("status-line")}.textContent === "Grid updated."`, { label: "Grid updated." });
      await sleep(60);
    },
    async zoomIn(times) {
      for (let press = 0; press < times; press += 1) await tools.clickAndWait("zoom-in-button");
    },
    async setField(testId, value) {
      await page.evaluate(`(() => { const e = ${q(testId)}; e.focus(); e.select(); })()`);
      await page.type(value);
    },
    async clickTick(row, frame) {
      const { x, y } = tickPoint(row, frame);
      await page.clickCanvasAt("timeline-canvas", x, y);
      await sleep(60);
    },
    frame: async () => (await tools.text("inspector-frame"))?.replace(/,/g, "") ?? null,
    async prepareZoomed(base) {
      await tools.open(base);
      await tools.updateGrid();
      await tools.zoomIn(3);
    },
    // ---- Bolt 5 helpers ----
    alerts: () => page.evaluate(`[...document.querySelectorAll('[data-testid="error-text"]')].map((e) => e.textContent)`),
    live: () => page.evaluate("window.__live.slice()"),
    clearLive: () => page.evaluate("window.__live.length = 0"),
    rowDivisions: () => page.evaluate(`[...document.querySelectorAll('[data-testid^="row-"][data-testid$="-remove-button"]')].map((b) => Number(b.getAttribute("data-testid").split("-")[1]))`),
    canvasHeight: () => page.evaluate(`${q("timeline-canvas")}.getBoundingClientRect().height`),
    button: (id) => page.evaluate(`({ text: ${q(id)}.textContent, disabled: ${q(id)}.disabled })`),
    /** Types into the Add field and activates Add (a real click on the button). */
    async addRow(text) {
      await tools.setField("add-row-input", text);
      await page.click("add-row-button");
      await sleep(60);
    },
    /** Waits until no request is in the worker: the status shows an answer, not "Updating". */
    async settled() {
      await page.waitFor(`!${q("status-line")}.textContent.startsWith("Updating") && !${q("status-line")}.textContent.startsWith("Loading")`, { label: "the viewer to settle" });
      await sleep(60);
    },
    // ---- Steps 16 to 18 helpers (the measurement hook exists on the measure build only) ----
    mview: async () => JSON.parse(await page.evaluate("window.__ttMeasure.view()")),
    drawCount: () => page.evaluate(`Number(${q("timeline-canvas")}.getAttribute("data-draw-count") ?? 0)`),
    /** Sets the exact view in whole frames (clamped like any change) and waits for the draw and the planner. */
    async setView(origin, span) {
      const before = await tools.drawCount();
      const changed = await page.evaluate(`window.__ttMeasure.setView(${origin}, ${span})`);
      if (changed) await page.waitFor(`Number(${q("timeline-canvas")}.getAttribute("data-draw-count")) > ${before}`, { label: "a draw" });
      await sleep(150);
      await tools.settled();
      return changed;
    },
    rowDescription: (division) => page.evaluate(`document.getElementById("row-${division}-description")?.textContent ?? null`),
    /** The requests the page has sent, parsed. */
    requests: () => page.evaluate("window.__calls.map((text) => { try { return JSON.parse(text); } catch (error) { return null; } })"),
    /**
     * A pixel survey of one horizontal line of the canvas (y in CSS pixels): the clusters of
     * columns that differ from the line's most common colour by at least `min` (the sum of the
     * three channel differences; a tick is about 530, a hatch line about 230, a beat line about
     * 330), between x = from and x = to of the track, and how many CSS pixels differ.
     */
    survey: (y, { min = 400, from = 0, to = TRACK, baseY = null } = {}) =>
      page.evaluate(`(() => {
        const canvas = ${q("timeline-canvas")};
        const scale = canvas.width / canvas.getBoundingClientRect().width;
        const context = canvas.getContext("2d");
        const data = context.getImageData(0, Math.round(${y} * scale), canvas.width, 1).data;
        const reference = ${baseY === null ? "data" : `context.getImageData(0, Math.round(${baseY} * scale), canvas.width, 1).data`};
        const x0 = Math.round(${LABEL} * scale), x1 = Math.round((${LABEL} + ${TRACK}) * scale);
        const counts = new Map();
        const colour = (i) => reference[i * 4] + "," + reference[i * 4 + 1] + "," + reference[i * 4 + 2];
        for (let i = x0; i < x1; i += 1) counts.set(colour(i), (counts.get(colour(i)) ?? 0) + 1);
        const base = [...counts.entries()].sort((a, b) => b[1] - a[1])[0][0].split(",").map(Number);
        const clusters = [];
        let differing = 0;
        let open = null;
        for (let i = x0; i < x1; i += 1) {
          const d = Math.abs(data[i * 4] - base[0]) + Math.abs(data[i * 4 + 1] - base[1]) + Math.abs(data[i * 4 + 2] - base[2]);
          const x = i / scale - ${LABEL};
          const on = d >= ${min} && x >= ${from} && x <= ${to};
          if (on) differing += 1 / scale;
          if (on && open === null) open = x;
          if (!on && open !== null) { clusters.push({ x: (open + x) / 2, width: x - open }); open = null; }
        }
        if (open !== null) clusters.push({ x: open, width: 1 });
        return { clusters, differing };
      })()`),
    /** Sets a select by its value, as a person choosing the option does. */
    setSelect: (id, value) => page.evaluate(`(() => { const e = ${q(id)}; e.value = ${JSON.stringify(value)}; e.dispatchEvent(new Event("change", { bubbles: true })); })()`),
    /** The 7/8 grouped 2+2+3 at 1,500 Hz, one bar, with a 1/1000 row (scenario 28). */
    async sevenEightWithRow1000(url) {
      await tools.open(url);
      await tools.setSelect("settings-meter-select", "7/8");
      await tools.setSelect("settings-grouping-select", "2+2+3");
      await tools.setField("settings-sample-rate-input", "1500");
      await tools.setField("settings-bars-input", "1");
      await tools.updateGrid();
      await tools.settled();
      await tools.addRow("1000");
      await tools.settled();
    },
  };
  return tools;
}

// ---------------------------------------------------------------------------
// The real worker trap (X4): a TEST-ONLY replacement of bridge/timetravel_bridge.js
// ---------------------------------------------------------------------------

// A module whose one exported function, `trap`, has the single instruction
// `unreachable` (the hand-assembled module of scripts/wasm-guard-check.mjs):
// calling it is a real WebAssembly trap. The replacement passes every request on to
// the real engine (the real glue is served as /bridge/real-glue.js) except one whose
// tempo is 77, which it answers by calling `trap()`, so the first window of an Update
// grid works and a later request traps inside the real module worker.
const TRAP_BRIDGE_MODULE = `// TEST-ONLY replacement served by measure/browser-checks.mjs (check X4); never shipped.
import realInit, { handleRequest as realHandle } from "./real-glue.js";
const TRAP_MODULE = new Uint8Array([
  0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,
  0x01, 0x04, 0x01, 0x60, 0x00, 0x00,
  0x03, 0x02, 0x01, 0x00,
  0x07, 0x08, 0x01, 0x04, 0x74, 0x72, 0x61, 0x70, 0x00, 0x00,
  0x0a, 0x05, 0x01, 0x03, 0x00, 0x00, 0x0b,
]);
let trap = null;
export default async function init(options) {
  await realInit(options);
  trap = (await WebAssembly.instantiate(TRAP_MODULE)).instance.exports.trap;
}
export function handleRequest(text) {
  const tempo = JSON.parse(text).tempo;
  if (tempo && tempo.value === "77") trap();
  return realHandle(text);
}
`;

// ---------------------------------------------------------------------------
// The checks
// ---------------------------------------------------------------------------

async function run() {
  const shipped = await startServer({
    mounts: [["/", join(repositoryRoot, "dist", "viewer")]],
    isolated: false,
    override: (path) => {
      if (failWasm.on && path.endsWith("timetravel_bridge_bg.wasm")) return { status: 500, body: "forced failure" };
      if (trapBridge.on && path === "/bridge/timetravel_bridge.js") return { status: 200, contentType: "text/javascript; charset=utf-8", body: TRAP_BRIDGE_MODULE };
      if (trapBridge.on && path === "/bridge/real-glue.js") {
        return { status: 200, contentType: "text/javascript; charset=utf-8", body: readFileSync(join(repositoryRoot, "dist", "viewer", "bridge", "timetravel_bridge.js"), "utf8") };
      }
      return null;
    },
  });
  const measured = await startServer({ mounts: [["/", join(repositoryRoot, "dist", "viewer-measure")]], isolated: false });
  const page = await launchBrowser(browserKind(), "browser-checks");
  const t = pageTools(page);
  activePage = page;
  const base = externalBase ?? shipped.url;
  await page.addInitScript(COUNTER_SCRIPT);
  const browser = await page.label();

  try {
    // ---- Opening ----------------------------------------------------------
    await check("V1", "The viewer opens with the pre-filled settings, 'Nothing selected yet' and no engine call (W6)", "CDP, real page", async () => {
      await t.open(base);
      const fields = await page.evaluate(`({
        tempo: ${q("settings-tempo-input")}.value, rate: ${q("settings-sample-rate-input")}.value,
        start: ${q("settings-start-bar-input")}.value, bars: ${q("settings-bars-input")}.value,
        counts: ${q("settings-counts-select")}.selectedOptions[0].textContent, meter: ${q("settings-meter-select")}.selectedOptions[0].textContent,
        grouping: ${q("settings-grouping-select")}.selectedOptions[0].textContent })`);
      same(fields.tempo, "120", "tempo");
      same(fields.rate, "48000", "sample rate");
      same(fields.start, "1", "start bar");
      same(fields.bars, "2", "bars to show");
      const empty = await t.text("inspector-empty");
      expect(empty?.startsWith("Nothing selected yet."), `inspector text: ${empty}`);
      same(await t.calls(), 0, "bridge calls on open");
      same(page.console.length, 0, "console entries on open");
      return `tempo ${fields.tempo}, ${fields.counts}, ${fields.meter}, ${fields.grouping}, ${fields.rate} Hz, start ${fields.start}, bars ${fields.bars}; inspector reads "${empty}"; 0 bridge calls; empty console`;
    });

    await check("V2", "Update grid sends the request built from the settings and shows 'Grid updated.' (W7); Update grid keeps browser focus", "CDP, real mouse click", async () => {
      await t.open(base);
      await page.click("update-grid-button");
      await page.waitFor(`${q("status-line")}.textContent === "Grid updated."`);
      same(await t.active(), "update-grid-button", "focused element after the answer");
      const calls = await page.evaluate("window.__calls");
      same(calls.length, 1, "bridge calls");
      expect(JSON.stringify(JSON.parse(calls[0])) === JSON.stringify(fixtureRequest), `request sent differs from the two-bar fixture: ${calls[0]}`);
      same(await t.text("error-text"), "", "error text");
      return `request text equals fixtures/grid/two-bar-divisions-2-6.json's request (${calls[0].length} bytes); status "Grid updated."; focus on Update grid`;
    });

    // ---- Step 13: the worker -------------------------------------------------
    await check("W1", "The module worker starts and a window round trip works (Step 13, PD1)", "CDP, real page; the worker's answer through the real client core", async () => {
      await t.open(base);
      const ready = await page.evaluate("timetravelBridge.whenReady().then((value) => String(value))");
      same(ready, "null", "whenReady settles with null once the module has started");
      const direct = await page.evaluate(`timetravelBridge.handleRequest(${JSON.stringify(JSON.stringify(fixtureRequest))}).then((text) => JSON.parse(text).kind ?? "document")`);
      expect(typeof direct === "string", "handleRequest settles with the answer text");
      const isPromise = await page.evaluate(`(async () => { const r = timetravelBridge.handleRequest(${JSON.stringify(JSON.stringify(fixtureRequest))}); const kind = Object.prototype.toString.call(r); await r; return kind; })()`);
      same(isPromise, "[object Promise]", "handleRequest returns a promise");
      await t.updateGrid();
      const calls = await page.evaluate("window.__calls");
      same(calls.length, 3, "the two direct calls and the page's own first window");
      same(await t.text("status-line"), "Grid updated.", "status");
      same(page.console.length, 0, `console entries: ${JSON.stringify(page.console)}`);
      return "whenReady() settled with null (the worker loaded the bridge module); handleRequest returned a promise; Update grid sent its first window through the worker and the grid showed; empty console";
    });

    await check("W2", "The page stays responsive while a request is pending in the worker (PD1)", "CDP; the answer is held back 700 ms", async () => {
      await t.open(base);
      await page.evaluate("window.__delays.push(700)");
      await page.click("update-grid-button");
      await sleep(80);
      same(await t.text("status-line"), "Updating grid.", "status while the call is pending");
      // The page answers events while the call is pending: typing and a Tab press.
      await t.setField("settings-tempo-input", "121");
      same(await page.evaluate(`${q("settings-tempo-input")}.value`), "121", "typing while pending");
      const frames = await page.evaluate(`new Promise((done) => { let n = 0; const start = performance.now(); const tick = () => { n += 1; if (performance.now() - start < 300) requestAnimationFrame(tick); else done(n); }; requestAnimationFrame(tick); })`);
      expect(frames >= 10, `animation frames in 300 ms while the call was pending: ${frames}`);
      await page.waitFor(`${q("status-line")}.textContent === "Grid updated."`, { label: "the held answer" });
      return `status "Updating grid." while the call was pending; typing worked; ${frames} animation frames in 300 ms; then the answer arrived and the grid showed`;
    });

    // ---- Acceptance: frames 4,000 and 4,800 by click ------------------------
    await check("A1", "AC7.3.1/AC7.4.1: three Zoom in presses, then click the 1/6 tick (frame 4,000), the 1/5 tick (frame 4,800), the 1/6 tick again, independently", "CDP, real mouse clicks", async () => {
      await t.prepareZoomed(base);
      const before = await t.text("inspector-empty");
      expect(before?.startsWith("Nothing selected"), "nothing selected before the first click");
      await t.clickTick("1/6", 4000);
      const first = { frame: await t.frame(), elapsed: await t.text("inspector-elapsed"), shared: await t.text("inspector-shared-by"), position: await t.text("inspector-position"), exact: await t.text("inspector-exact-position") };
      same(first.frame, "4000", "frame after clicking the 1/6 tick");
      await t.clickTick("1/5", 4800);
      const second = { frame: await t.frame(), elapsed: await t.text("inspector-elapsed"), shared: await t.text("inspector-shared-by") };
      same(second.frame, "4800", "frame after clicking the 1/5 tick");
      await t.clickTick("1/6", 4000);
      same(await t.frame(), "4000", "frame after clicking the 1/6 tick again");
      expect(first.elapsed.includes("1/12 s") && first.elapsed.includes("83.333"), `elapsed for 4,000: ${first.elapsed}`);
      expect(second.elapsed.includes("1/10 s") && second.elapsed.includes("100"), `elapsed for 4,800: ${second.elapsed}`);
      expect(first.shared.includes("1/6") && !first.shared.includes("1/5"), `shared by for 4,000: ${first.shared}`);
      expect(second.shared.includes("1/5") && !second.shared.includes("1/6"), `shared by for 4,800: ${second.shared}`);
      same(page.console.length, 0, "console entries");
      if (withShots) await page.screenshot("viewer-selected-4000.png");
      return `1/6 click -> frame 4,000 (${first.position}; ${first.exact}; ${first.elapsed}; shared by ${first.shared}); 1/5 click -> frame 4,800 (${second.elapsed}; shared by ${second.shared}); the 1/6 click again -> 4,000; the two are 800 frames apart; console empty`;
    });

    await check("A2", "Click hit testing: a click far from every tick leaves the selection; the timeline takes browser focus", "CDP, real mouse click", async () => {
      await t.prepareZoomed(base);
      await t.clickTick("1/5", 4800);
      same(await t.frame(), "4800", "selected before");
      // Over the label column: no hit.
      await page.clickCanvasAt("timeline-canvas", 40, RULER + ROW * 3 + 18);
      same(await t.frame(), "4800", "selection after a click on the labels");
      same(await t.active(), "timeline-canvas", "the timeline holds focus after a click");
      return "frame 4,800 stayed selected after a click on the label column; the canvas took browser focus";
    });

    // ---- Acceptance: frames 4,000 and 4,800 by keyboard ---------------------
    await check("A3", "AC7.4.1 by KEYBOARD alone: Tab to Update grid and Enter, Tab to Zoom in and Enter x3, Tab to the timeline; Down x3, Right, Enter -> 4,800; Down, Right, Enter -> 4,000", "CDP, real key events", async () => {
      await t.open(base);
      const order = [];
      for (let stop = 0; stop < 9; stop += 1) {
        await page.press("Tab");
        order.push(await t.active());
      }
      same(order.at(-1), "update-grid-button", "the ninth Tab stop (the skip link is the first)");
      // A focused button is activated with the Enter key. Headless Firefox does not activate even a plain
      // HTML button that way, so there the four button activations use the mouse and refocus the button;
      // every Tab stop and every tick key stays a real key press.
      const byMouse = page.keyboardActivatesButtons === false;
      const activate = async (testId) => {
        if (!byMouse) return page.press("Enter");
        await page.click(testId);
        return page.evaluate(`${q(testId)}.focus()`);
      };
      await activate("update-grid-button");
      await page.waitFor(`${q("status-line")}.textContent === "Grid updated."`, { label: "Grid updated. by keyboard" });
      await page.press("Tab");
      order.push(await t.active());
      same(order.at(-1), "zoom-in-button", "Tab after Update grid");
      for (let press = 0; press < 3; press += 1) {
        const before = await t.hash();
        await activate("zoom-in-button");
        for (let wait = 0; wait < 100 && (await t.hash()) === before; wait += 1) await sleep(20);
        expect((await t.hash()) !== before, `Zoom in press ${press + 1} did not redraw`);
      }
      // Zoom out, Fit range, the Add field, Add and the five Remove buttons come before the timeline.
      for (let stop = 0; stop < 10; stop += 1) {
        await page.press("Tab");
        order.push(await t.active());
      }
      same(order.at(-1), "timeline-canvas", "the Tab stop after the Remove buttons");
      // Headless Firefox fires no focus event on an element; the page's own focus handler then never runs.
      // There the focus event Tab would have caused is dispatched by hand, and the result says so.
      const syntheticFocus = page.deliversFocusEvents === false;
      if (syntheticFocus) await page.evaluate(`${q("timeline-canvas")}.dispatchEvent(new FocusEvent("focus"))`);
      await sleep(60);
      const landed = await t.text("inspector-focus-line");
      expect(landed.includes("1/2 beat tick, frame 0"), `focus line on arriving: ${landed}`);
      for (let step = 0; step < 3; step += 1) await page.press("ArrowDown");
      await page.press("ArrowRight");
      const at4800 = await t.text("inspector-focus-line");
      expect(at4800.includes("1/5 beat tick, frame 4,800"), `focus line: ${at4800}`);
      same(await t.text("inspector-empty") !== null, true, "Moving focus did not select (AX-17)");
      await page.press("Enter");
      same(await t.frame(), "4800", "frame after Enter on the 1/5 tick");
      await page.press("ArrowDown");
      await page.press("ArrowRight");
      const at4000 = await t.text("inspector-focus-line");
      expect(at4000.includes("1/6 beat tick, frame 4,000"), `focus line: ${at4000}`);
      same(await t.frame(), "4800", "Focus moved to 4,000, the inspector still reports 4,800 (AX-17)");
      await page.press("Enter");
      same(await t.frame(), "4000", "frame after Enter on the 1/6 tick");
      same(page.console.length, 0, "console entries");
      return `Tab order from the page start: ${order.join(" > ")}; ${byMouse ? "the four button activations by mouse and the timeline's focus event dispatched by hand (headless Firefox neither activates a focused button from the keyboard nor fires focus events, even on a plain page); " : "Update grid and Zoom in activated with Enter; "}focus lines "${landed}" / "${at4800}" / "${at4000}"; Enter on the timeline reported 4,800 then 4,000; console empty`;
    });

    await check("A4", "Click then keyboard (W11.6): click the 1/6 tick (4,000); Up lands on frame 0 of the 1/5 row; Right to 4,800; Enter reads 4,800", "CDP, real mouse and key events", async () => {
      await t.prepareZoomed(base);
      await t.clickTick("1/6", 4000);
      same(await t.frame(), "4000", "frame after the click");
      await page.press("ArrowUp");
      const up = await t.text("inspector-focus-line");
      expect(up.includes("1/5 beat tick, frame 0"), `focus line after Up: ${up}`);
      await page.press("ArrowRight");
      const right = await t.text("inspector-focus-line");
      expect(right.includes("1/5 beat tick, frame 4,800"), `focus line after Right: ${right}`);
      same(await t.frame(), "4000", "selection unchanged by moving focus");
      await page.press("Enter");
      same(await t.frame(), "4800", "frame after Enter");
      return `after Up: "${up}"; after Right: "${right}"; Enter -> frame 4,800`;
    });

    await check("K1", "Tab leaves the timeline (no keyboard trap) and Shift+Tab returns to it (AX-06)", "CDP, real key events", async () => {
      await t.prepareZoomed(base);
      await page.evaluate(`${q("timeline-canvas")}.focus()`);
      // Tab leaves the canvas: within three presses another element holds focus (headless Firefox first
      // passes through a stop on the page itself), and Shift+Tab then comes back to the canvas.
      let after = null;
      let presses = 0;
      while (presses < 3 && (after === null || after === "timeline-canvas")) {
        await page.press("Tab");
        presses += 1;
        after = await t.active();
      }
      expect(after !== "timeline-canvas", `focus stayed on the timeline after ${presses} Tab presses`);
      let back = after;
      let backPresses = 0;
      while (backPresses < 4 && back !== "timeline-canvas") {
        await page.press("Tab", 8);
        backPresses += 1;
        back = await t.active();
      }
      same(back, "timeline-canvas", "Shift+Tab");
      return `Tab moved focus off the timeline to <${after}> (${presses} press${presses === 1 ? "" : "es"}); Shift+Tab brought it back (${backPresses} press${backPresses === 1 ? "" : "es"})`;
    });

    // ---- Bolt 6, steps 11 and 12: the keys, the skip link, the focus line and the inspector ----
    // A document-level listener sees each key after the page's own handler on the canvas
    // has run, so `defaultPrevented` says whether the page stopped the default action.
    const RECORD_KEYS = `(() => {
      window.__keys = [];
      if (window.__keysInstalled) return;
      window.__keysInstalled = true;
      document.addEventListener("keydown", (e) => window.__keys.push({ key: e.key, shift: e.shiftKey, ctrl: e.ctrlKey, meta: e.metaKey, alt: e.altKey, repeat: e.repeat, prevented: e.defaultPrevented, target: e.target.getAttribute("data-testid") ?? e.target.tagName }));
    })()`;
    // Every text the focus line (the inspector's one live region) takes, in order: each is one announcement.
    const RECORD_FOCUS_LINE = `(() => {
      window.__focusLines = [];
      const element = document.querySelector('[data-testid="inspector-focus-line"]');
      new MutationObserver(() => window.__focusLines.push(element.textContent)).observe(element, { childList: true, characterData: true, subtree: true });
    })()`;
    const focusCanvas = async () => {
      await page.evaluate(`${q("timeline-canvas")}.focus()`);
      await sleep(80);
    };
    const keyLog = () => page.evaluate("window.__keys.slice()");
    const focusLines = () => page.evaluate("window.__focusLines.slice()");
    const describeKey = (name, modifiers) => [modifiers & MODIFIERS.ctrl ? "Ctrl+" : "", modifiers & MODIFIERS.meta ? "Meta+" : "", modifiers & MODIFIERS.alt ? "Alt+" : "", modifiers & MODIFIERS.shift ? "Shift+" : "", name].join("");

    await check("KB1", "FD K1, scenarios 5 and 7: exactly the keys of the table are handled (the page stops their default action and no other): the arrows, Enter, + and = and the keypad +, - and the keypad -, 0 and the keypad 0, Shift+Left, Shift+Right, Home, End; Shift with Up, Down, Enter, Home or End, and any key with Ctrl, Meta or Alt, are not", "CDP, real key events on the focused timeline; a document-level listener reads defaultPrevented", async () => {
      await t.prepareZoomed(base);
      await focusCanvas();
      await page.evaluate(RECORD_KEYS);
      const { shift, ctrl, meta, alt } = MODIFIERS;
      const handled = [["ArrowLeft", 0], ["ArrowRight", 0], ["ArrowUp", 0], ["ArrowDown", 0], ["Enter", 0], ["+", 0], ["=", 0], ["-", 0], ["0", 0], ["NumpadAdd", 0], ["NumpadSubtract", 0], ["Numpad0", 0], ["ArrowLeft", shift], ["ArrowRight", shift], ["Home", 0], ["End", 0], ["+", shift]];
      const refused = [["ArrowUp", shift], ["ArrowDown", shift], ["Enter", shift], ["Home", shift], ["End", shift], ["ArrowRight", ctrl], ["+", ctrl], ["0", meta], ["ArrowLeft", alt], ["-", ctrl], ["x", 0], ["Space", 0]];
      for (const [name, modifiers] of handled) await page.press(name, modifiers);
      const afterHandled = await keyLog();
      same(afterHandled.length, handled.length, "key events seen by the document");
      handled.forEach(([name, modifiers], index) => same(afterHandled[index].prevented, true, `${describeKey(name, modifiers)} handled, default prevented`));
      await page.evaluate(RECORD_KEYS);
      // The focus moves to a tick that is not the selected one, so Shift+Enter would show if it selected.
      await page.press("ArrowRight");
      await page.press("Home");
      await sleep(150);
      const hash = await t.hash();
      const line = await t.text("inspector-focus-line");
      const selectedBefore = await t.text("inspector-frame");
      await page.evaluate("window.__keys.length = 0");
      for (const [name, modifiers] of refused) await page.press(name, modifiers);
      const afterRefused = await keyLog();
      same(afterRefused.length, refused.length, "refused key events seen by the document");
      refused.forEach(([name, modifiers], index) => same(afterRefused[index].prevented, false, `${describeKey(name, modifiers)} not handled, default not prevented`));
      await sleep(120);
      same(await t.hash(), hash, "the drawing after the refused keys");
      same(await t.text("inspector-focus-line"), line, "the focus line after the refused keys");
      same(await t.text("inspector-frame"), selectedBefore, "the selection after the refused keys (Shift+Enter selects nothing)");
      return `${handled.length} presses handled with their default stopped (${handled.map(([name, modifiers]) => describeKey(name, modifiers)).join(", ")}); ${refused.length} not handled with their default left alone (${refused.map(([name, modifiers]) => describeKey(name, modifiers)).join(", ")}); the drawing, the focus line and the selection did not change after them`;
    });

    await check("KB1b", "FD K1: a held key is a new press each time (auto-repeat Right moves one stop each); a key while an input method composes is not handled", "CDP, real key events with autoRepeat; one synthetic keydown with isComposing", async () => {
      await t.prepareZoomed(base);
      await focusCanvas();
      await page.evaluate(RECORD_KEYS);
      same(await t.text("inspector-focus-line"), "Keyboard focus: 1/2 beat tick, frame 0 (press Enter to select it)", "the landing");
      await page.hold("ArrowRight", 3);
      const log = await keyLog();
      same(JSON.stringify(log.map((entry) => [entry.repeat, entry.prevented])), JSON.stringify([[false, true], [true, true], [true, true], [true, true]]), "the held key's events and whether each was handled");
      same(await t.text("inspector-focus-line"), "Keyboard focus: 1/2 beat tick, frame 48,000 (press Enter to select it)", "four presses moved four stops (frames 12,000 apart)");
      const line = await t.text("inspector-focus-line");
      const composed = await page.evaluate(`(() => { const e = new KeyboardEvent("keydown", { key: "ArrowRight", isComposing: true, bubbles: true, cancelable: true }); ${q("timeline-canvas")}.dispatchEvent(e); return e.defaultPrevented; })()`);
      same(composed, false, "a composing ArrowRight is not handled");
      await sleep(80);
      same(await t.text("inspector-focus-line"), line, "the focus line after the composing key");
      return `a held Right (one press and three auto-repeats, repeat false then true) was handled four times and moved the focus from frame 0 to frame 48,000; a keydown with isComposing was not handled and moved nothing`;
    });

    await check("KB2", "FD K2, AC7.3.7, scenario 6: typing +, -, 0 and an arrow key in the Tempo field or the Add field is just typing: the characters are entered, the key is not handled, the view, the focus and the selection do not change, nothing is sent", "CDP, real key events in the fields", async () => {
      await t.prepareZoomed(base);
      await focusCanvas();
      await t.clickTick("1/6", 4000);
      same(await t.frame(), "4000", "selected before");
      await page.evaluate(RECORD_KEYS);
      const hash = await t.hash();
      const line = await t.text("inspector-focus-line");
      const callsBefore = await t.calls();
      const seen = [];
      for (const testId of ["settings-tempo-input", "add-row-input"]) {
        await page.evaluate(`(() => { const e = ${q(testId)}; e.focus(); e.value = ""; })()`);
        for (const name of ["+", "-", "0", "ArrowLeft", "ArrowRight", "Home"]) await page.press(name);
        const value = await page.evaluate(`${q(testId)}.value`);
        same(value, "+-0", `${testId}: the typed characters`);
        seen.push(`${testId} holds "${value}"`);
      }
      const log = await keyLog();
      expect(log.length === 12 && log.every((entry) => entry.prevented === false), `no key typed in a field was handled: ${JSON.stringify(log.map((entry) => [entry.target, entry.key, entry.prevented]))}`);
      await sleep(120);
      same(await t.hash(), hash, "the drawing");
      same(await t.text("inspector-focus-line"), line, "the focus line");
      same(await t.frame(), "4000", "the selection");
      same(await t.calls(), callsBefore, "engine calls");
      return `${seen.join("; ")}; twelve key events in the two fields, none handled; the drawing, the focus line, the selected frame (4,000) and the number of engine calls did not change`;
    });

    await check("KB3", "FD K3, F6, scenario 1: Enter on the skip link puts the browser focus on the timeline and lands the focus on the 1/2 row's tick at frame 0, announced once; before a grid exists the timeline takes the focus and announces nothing", "CDP, real key events; a MutationObserver on the focus line", async () => {
      await t.open(base);
      await t.updateGrid();
      await page.evaluate(RECORD_FOCUS_LINE);
      await t.clearLive();
      await page.evaluate(`${q("skip-link")}.focus()`);
      same(await t.active(), "skip-link", "the skip link has the focus");
      await page.press("Enter");
      await sleep(100);
      same(await t.active(), "timeline-canvas", "focus after Enter on the skip link");
      same(JSON.stringify(await focusLines()), JSON.stringify(["Keyboard focus: 1/2 beat tick, frame 0 (press Enter to select it)"]), "the focus line, written once");
      same((await t.live()).length, 0, "status or alert lines added");
      await page.press("ArrowLeft");
      same((await focusLines()).length, 1, "Left at the first tick of the row announces nothing (scenario 4)");
      // Before a grid: the skip link still puts the focus on the timeline, which has no stop to focus yet.
      // (Update grid then takes the browser focus itself, S1, so the first grid landing a focus for a
      // timeline that holds the focus (F6 step 3) is a native test; the page cannot produce it.)
      await t.open(base);
      await page.evaluate(RECORD_FOCUS_LINE);
      await page.evaluate(`${q("skip-link")}.focus()`);
      await page.press("Enter");
      await sleep(100);
      same(await t.active(), "timeline-canvas", "focus after Enter on the skip link with no grid");
      same(await t.text("inspector-focus-line"), "Keyboard focus: none", "no stop to focus yet");
      same((await focusLines()).length, 0, "nothing was announced");
      same((await t.live()).length, 0, "status or alert lines added");
      return `Enter on the skip link: the canvas holds the focus and the focus line was written once ("Keyboard focus: 1/2 beat tick, frame 0 (press Enter to select it)"), no status or alert line; Left at the first tick added no announcement; with no grid yet the canvas took the focus, the line read "none" and nothing was announced`;
    });

    await check("KB4", "Scenarios 1 to 4 and the Q9 path by keyboard (U1, kept): the focus line is written once per landing and once when Enter changes whether the focused tick is selected; frames 4,800 then 4,000 are 800 apart; the selected tick is described as [X]", "CDP, real key events; a MutationObserver on the focus line", async () => {
      await t.prepareZoomed(base);
      await page.evaluate(RECORD_FOCUS_LINE);
      await page.evaluate(`${q("skip-link")}.focus()`);
      await page.press("Enter");
      for (const name of ["ArrowDown", "ArrowDown", "ArrowDown", "ArrowRight", "Enter"]) await page.press(name);
      same(await t.frame(), "4800", "frame after Enter on the 1/5 tick");
      for (const name of ["ArrowDown", "ArrowRight", "Enter"]) await page.press(name);
      same(await t.frame(), "4000", "frame after Enter on the 1/6 tick");
      const lines = await focusLines();
      same(JSON.stringify(lines), JSON.stringify([
        "Keyboard focus: 1/2 beat tick, frame 0 (press Enter to select it)",
        "Keyboard focus: 1/3 beat tick, frame 0 (press Enter to select it)",
        "Keyboard focus: 1/4 beat tick, frame 0 (press Enter to select it)",
        "Keyboard focus: 1/5 beat tick, frame 0 (press Enter to select it)",
        "Keyboard focus: 1/5 beat tick, frame 4,800 (press Enter to select it)",
        "Keyboard focus: 1/5 beat tick, frame 4,800 (selected, shown as [X])",
        "Keyboard focus: 1/6 beat tick, frame 0 (press Enter to select it)",
        "Keyboard focus: 1/6 beat tick, frame 4,000 (press Enter to select it)",
        "Keyboard focus: 1/6 beat tick, frame 4,000 (selected, shown as [X])",
      ]), "the focus line's nine texts, one per landing or selected-state change");
      return `nine actions (landing, Down x3, Right, Enter, Down, Right, Enter) wrote nine focus-line texts, none twice, and the inspector reported 4,800 and then 4,000 (800 frames apart); the selected states read "(selected, shown as [X])"`;
    });

    await check("KB5", "Scenarios 19a and 19g (as far as the page can reach them without injection), 19f and 47: a Right press on a tick whose row is a density band is blocked and says why once (\"1/2 beat row. zoom in to see ticks\"); more presses say nothing; the focus does not move and the view does not change", "CDP on the measurement build (the exact view); real key events; a MutationObserver on the status and alert regions", async () => {
      await t.open(measured.url);
      await t.setField("settings-bars-input", "1000");
      await t.updateGrid();
      await t.settled();
      same(await t.setView(0, 96000), true, "the view of bar 1");
      await focusCanvas();
      same(await t.text("inspector-focus-line"), "Keyboard focus: 1/2 beat tick, frame 0 (press Enter to select it)", "the landing");
      await page.press("0");
      await sleep(150);
      same(await t.rowDescription(2), "zoom in to see ticks", "the 1/2 row is a density band at Fit");
      const view = await t.mview();
      await page.evaluate(RECORD_FOCUS_LINE);
      await t.clearLive();
      await page.press("ArrowRight");
      await sleep(200);
      let lines = await t.live();
      same(JSON.stringify(lines), JSON.stringify([{ role: "status", text: "1/2 beat row. zoom in to see ticks" }]), "the one announcement of the reason");
      for (let press = 0; press < 3; press += 1) await page.press("ArrowRight");
      await sleep(200);
      lines = await t.live();
      same(lines.length, 1, "a repeat of the same blocked press announces nothing more (scenario 47, first part)");
      same((await focusLines()).length, 0, "the focus line was never written for it");
      same(JSON.stringify(await t.mview()), JSON.stringify(view), "the view did not change");
      await page.press("ArrowDown");
      await sleep(100);
      same(await t.text("inspector-focus-line"), "Keyboard focus: 1/3 beat row. zoom in to see ticks", "Down lands on the next row's status stop (no tick is in view)");
      await t.clearLive();
      await page.press("ArrowRight");
      await sleep(200);
      same((await t.live()).length, 0, "Right from a status stop whose own text says why announces nothing (scenario 19f)");
      return `at Fit (1,000 bars) the 1/2 row is a density band: Right on its tick announced "1/2 beat row. zoom in to see ticks" once, three more presses announced nothing, the focus line was not written and the view stayed ${JSON.stringify(view)}; Down landed on the 1/3 row's status stop ("Keyboard focus: 1/3 beat row. zoom in to see ticks") and Right there was silent. The announce-again-after-Down-and-Up half of scenario 47 needs a tick under the focus on a blocked row, which this page cannot reach (Down and Up from a band land on status stops): it stays a native test`;
    });

    await check("KB6", "Scenario 26, S4, I3 (the wording only; the page's own check): with only a row that is too big to ask left, the selected tick is kept as unverified: the inspector shows its lines and the unverified lines, the one announcement is \"Selection kept as unverified. Cannot be checked here: 1/24000 beat.\", and nothing says an answer is coming", "CDP, real mouse clicks (select, Remove); the status region's lines counted", async () => {
      await t.prepareZoomed(base);
      await t.addRow("24000");
      await t.settled();
      await t.clickTick("1/2", 12000);
      same(await t.frame(), "12000", "frame 12,000 selected");
      await sleep(300);
      await t.settled();
      await t.clearLive();
      for (const division of [2, 4, 6, 3, 5]) {
        await page.click(`row-${division}-remove-button`);
        await sleep(120);
      }
      await t.settled();
      same(await t.frame(), "12000", "the selection is kept");
      const lines = await page.evaluate(`[...document.querySelectorAll('[data-testid="inspector-unverified-line"]')].map((e) => e.textContent)`);
      same(JSON.stringify(lines), JSON.stringify([
        "Unverified selection: no shown row is known to reach this position.",
        "Cannot be checked here: 1/24000 beat. One bar of such a row has too many ticks for the viewer to ask the engine about it on its own (the viewer's limit is 10,000 positions in one request).",
      ]), "the inspector's unverified lines");
      const said = (await t.live()).filter((line) => line.text.startsWith("Selection kept"));
      same(JSON.stringify(said), JSON.stringify([{ role: "status", text: "Selection kept as unverified. Cannot be checked here: 1/24000 beat." }]), "the one announcement");
      expect(!lines.join(" ").includes("coming") && !lines.join(" ").includes("will be"), "no line promises an answer");
      return `after Remove 1/2, 1/4, 1/6, 1/3, 1/5 only 1/24000 was left: frame 12,000 stayed in the inspector with the lines ${JSON.stringify(lines)}; the status region was told once ${JSON.stringify(said[0].text)}`;
    });

    // ---- Bolt 6, checkpoint 3b, plan steps 13 to 15 -------------------------------------------
    // Spans and statuses as stops, the view keys, selection and clicks, the hover preview and the
    // cancellation of a pending move. The views are read from the measurement build
    // (window.__ttMeasure.view(), a read only; the keys and clicks are real events) and never from
    // the shipped build, which has no hook: the checks that must hold on shipped controls (SP1, CL2,
    // SE1, SE3, HV1) read the focus line, the inspector, the live regions and the canvas pixels only.
    const skipToTimeline = async () => {
      await page.evaluate(`${q("skip-link")}.focus()`);
      await page.press("Enter");
      await sleep(100);
    };
    const blurTimeline = async () => {
      await page.evaluate("document.activeElement.blur()");
      await sleep(60);
    };
    // A Ratio as the measurement hook prints it ("n" or "n/d"), as a number.
    const number = (text) => {
      const [top, bottom] = String(text).split("/");
      return bottom === undefined ? Number(top) : Number(top) / Number(bottom);
    };
    const exactView = async () => {
      const view = await t.mview();
      return { origin: number(view.origin), span: number(view.span), track: view.track };
    };
    const margin = (view) => (24 * view.span) / view.track; // m = 24 x span / track (FD N4)
    const close = (actual, wanted, label) => expect(Math.abs(actual - wanted) < 1e-6, `${label}: expected ${wanted}, saw ${actual}`);
    const viewIs = (view, origin, span, label) => {
      close(view.origin, origin, `${label}: origin`);
      close(view.span, span, `${label}: span`);
    };
    const rowTop = (index) => RULER + index * ROW;
    // How many pixels of a box of the canvas (CSS pixels) have the focus colour: the dashed focus bracket.
    const focusPixels = (box) =>
      page.evaluate(`(() => {
        const canvas = ${q("timeline-canvas")};
        const scale = canvas.width / canvas.getBoundingClientRect().width;
        const probe = document.createElement("canvas").getContext("2d");
        probe.fillStyle = getComputedStyle(document.documentElement).getPropertyValue("--focus").trim();
        probe.fillRect(0, 0, 1, 1);
        const wanted = probe.getImageData(0, 0, 1, 1).data;
        const x = Math.round(${box.x0} * scale), y = Math.round(${box.y0} * scale);
        const data = canvas.getContext("2d").getImageData(x, y, Math.round((${box.x1} - ${box.x0}) * scale), Math.round((${box.y1} - ${box.y0}) * scale)).data;
        let count = 0;
        for (let i = 0; i < data.length; i += 4) {
          if (Math.abs(data[i] - wanted[0]) < 12 && Math.abs(data[i + 1] - wanted[1]) < 12 && Math.abs(data[i + 2] - wanted[2]) < 12) count += 1;
        }
        return count;
      })()`);
    const SPAN_TEXT = (group) => `Keyboard focus: bar 1, beat group ${group}. 1/1000 beat is unavailable in this beat group: one step is shorter than one frame (3/4 frames a step).`;
    const STATUS_TEXT = (division) => `Keyboard focus: 1/${division} beat row. No tick of this row is in view. Press Left or Right to move along the row.`;

    // Scenario 36 (FD P1, P2, N4, N5; scenarios 35 and 37): 7/8 grouped 2+2+3 at 1,500 Hz, one bar, rows
    // 2 to 6 and 1000. The page is zoomed with four real `+` presses (2,625 frames halved four times is
    // 164.0625 frames), then Down x5, Right, Right, Left, Left. With `withViews` the measurement
    // build's read-only view is noted at each step (the shipped build has none).
    const twoSpanWalk = async (url, withViews) => {
      await t.sevenEightWithRow1000(url);
      await page.evaluate(RECORD_FOCUS_LINE);
      await t.clearLive();
      await skipToTimeline();
      await page.press("Enter"); // selects the tick at frame 0, to show later that Enter on a span leaves it alone
      const steps = [];
      const note = async (what) => {
        await sleep(150);
        const lines = await focusLines();
        steps.push({ what, line: lines.at(-1), count: lines.length, hash: await t.hash(), view: withViews ? await exactView() : null });
      };
      await note("landing and Enter");
      for (let press = 0; press < 4; press += 1) {
        await page.press("+");
        await sleep(100);
      }
      await note("four + presses");
      for (const what of ["Down to 1/3", "Down to 1/4", "Down to 1/5", "Down to 1/6", "Down to 1/1000"]) {
        await page.press("ArrowDown");
        await note(what);
      }
      const bracketSpan = await focusPixels({ x0: LABEL, y0: rowTop(5), x1: LABEL + TRACK, y1: rowTop(6) });
      const description = await t.rowDescription(1000);
      for (const [what, key] of [["Right to group 2", "ArrowRight"], ["Right to group 3", "ArrowRight"], ["Left to group 2", "ArrowLeft"], ["Left to group 1", "ArrowLeft"]]) {
        await page.press(key);
        await note(what);
      }
      return { steps, bracketSpan, description, live: await t.live() };
    };
    const TWO_SPAN_LINES = [
      "Keyboard focus: 1/2 beat tick, frame 0 (press Enter to select it)",
      "Keyboard focus: 1/2 beat tick, frame 0 (selected, shown as [X])",
      // The selection is the position, so the tick at frame 0 of every row that shares it is "selected" too.
      "Keyboard focus: 1/3 beat tick, frame 0 (selected, shown as [X])",
      "Keyboard focus: 1/4 beat tick, frame 0 (selected, shown as [X])",
      "Keyboard focus: 1/5 beat tick, frame 0 (selected, shown as [X])",
      "Keyboard focus: 1/6 beat tick, frame 0 (selected, shown as [X])",
      SPAN_TEXT(1),
      SPAN_TEXT(2),
      "Keyboard focus: 1/1000 beat tick, frame 1,500 (press Enter to select it)",
      SPAN_TEXT(2),
      SPAN_TEXT(1),
    ];

    await check("SP1", "Scenario 36 on SHIPPED controls (FD P1, P2, N5; AC7.2.3 by keyboard): 7/8 grouped 2+2+3 at 1,500 Hz, rows 2 to 6 and 1000; four real + presses (164.0625 frames), then Down x5, Right, Right, Left, Left: the stops are span 1, span 2, the first tick of group 3, span 2, span 1; each landing writes the focus line once; the spans' words are the same as the row's; Enter on a span selects nothing", "CDP, real key events on the shipped build (no measurement hook); a MutationObserver on the focus line; canvas pixels for the bracket", async () => {
      const walk = await twoSpanWalk(base, false);
      const lines = await focusLines();
      same(JSON.stringify(lines), JSON.stringify(TWO_SPAN_LINES), "the focus line's eleven texts, one per landing (the zoom wrote none)");
      same(walk.steps[1].count, 2, "four + presses wrote no focus line");
      expect(!walk.description.includes("zoom in to see ticks"), `the 1/1000 row is not a density band at 164 frames: "${walk.description}"`);
      expect(walk.description.includes("1/1000 beat is unavailable in this beat group: one step is shorter than one frame (3/4 frames a step)."), `the row's description carries the span's words: "${walk.description}"`);
      expect(walk.bracketSpan >= 30, `the focus bracket is drawn around the span (${walk.bracketSpan} px of the focus colour in the 1/1000 row)`);
      const hashes = walk.steps.slice(2).map((step) => step.hash);
      hashes.slice(1).forEach((hash, index) => expect(hash !== hashes[index], `the drawing changed at landing ${index + 3}`));
      same(walk.live.length, 0, "status or alert lines added by the whole walk");
      // Scenario 37: Enter on a span (here group 1's, reached again) leaves the selection and the inspector alone.
      await page.evaluate("window.__focusLines.length = 0");
      await t.clearLive();
      await page.press("Enter");
      await sleep(120);
      same((await focusLines()).length, 0, "Enter on a span wrote no focus line");
      same((await t.live()).length, 0, "Enter on a span announced nothing");
      same(await t.frame(), "0", "the inspector still describes frame 0");
      same(page.console.length, 0, "console entries");
      return `at ${TRACK} px of track: the eleven focus lines were exactly the expected ones (landing, the selected state, Down to 1/3, 1/4, 1/5 and 1/6 at frame 0, group 1's span, group 2's span, the first tick of group 3, group 2's span, group 1's span; the last six were ${JSON.stringify(TWO_SPAN_LINES.slice(5))}); each landing changed the drawing; the bracket is drawn around the span (${walk.bracketSpan} px); the row's description says the same words; no status or alert line; Enter on a span wrote no focus line, announced nothing and left frame 0 selected`;
    });

    await check("SP1b", "Scenario 36 (the same real key presses on the measurement build, the views read only): the zoom is 164.0625 frames; group 2's span is revealed with its start at the left margin, group 3's tick at the right margin, Left to group 2 needs no pan, Left to group 1 puts its end at the right margin (N4); the views differ from the native 225-frame numbers because the zoom does", "CDP, real key events; window.__ttMeasure.view() read only", async () => {
      const walk = await twoSpanWalk(measured.url, true);
      same(JSON.stringify(walk.steps.map((step) => step.line)), JSON.stringify([TWO_SPAN_LINES[1], TWO_SPAN_LINES[1], ...TWO_SPAN_LINES.slice(2)]), "the focus line after each step");
      const [, zoomed, , , , , span1, span2, tick3, back2, back1] = walk.steps;
      const span = 2625 / 16;
      viewIs(zoomed.view, 0, span, "after four + presses (anchor frame 0 stays at the left edge)");
      const m = margin(zoomed.view);
      viewIs(span1.view, 0, span, "group 1's span fits (Down never moves the view)");
      viewIs(span2.view, 750 - m, span, "group 2's span does not fit: its start at the left margin");
      viewIs(tick3.view, 1500 - span + m, span, "group 3's tick at the right margin");
      viewIs(back2.view, 1500 - span + m, span, "Left to group 2: its end is on the right margin already, no pan");
      viewIs(back1.view, 750 - span + m, span, "Left to group 1: its end at the right margin");
      return `track ${zoomed.view.track} px, span ${span}, m = ${m}: views [0, ${span}) after the zooms; group 2 [${span2.view.origin}, ${span2.view.origin + span}); group 3's tick [${tick3.view.origin}, ${tick3.view.origin + span}); back to group 2 the same; group 1 [${back1.view.origin}, ${back1.view.origin + span}) (the native test at 225 frames has [745.5, 970.5), [1,279.5, 1,504.5), [529.5, 754.5))`;
    });

    // Scenarios 43 and 46 (FD F1, F6, N1, N5, P4, H1): a loaded row with no tick in view. On the
    // measurement build the exact view [1,000, 1,164) is set; on the shipped build it is reached with real
    // controls (ten Zoom in presses, a drag, no focus stored) and the numbers are not compared.
    const statusWalk = async (url, exact) => {
      await t.open(url);
      await t.updateGrid();
      if (exact) {
        same(await t.setView(1000, 164), true, "the view [1,000, 1,164)");
      } else {
        await t.zoomIn(10);
        await page.dragCanvas("timeline-canvas", { x: LABEL + TRACK - 100, y: 20 }, { x: LABEL + 100, y: 20 });
        await sleep(200);
        await blurTimeline();
      }
      await page.evaluate(RECORD_FOCUS_LINE);
      await skipToTimeline();
      const seen = { lines: [], views: [] };
      const note = async () => {
        await sleep(150);
        seen.lines = await focusLines();
        if (exact) seen.views.push(await exactView());
      };
      await note();
      seen.statusPixels = await focusPixels({ x0: 0, y0: rowTop(0), x1: LABEL, y1: rowTop(1) });
      seen.description = await t.rowDescription(2);
      // Enter on a status stop does nothing and says nothing (FD P3).
      await t.clearLive();
      await page.press("Enter");
      await sleep(120);
      seen.enterOnStatus = { lines: (await focusLines()).length, frame: await t.frame(), live: (await t.live()).length };
      for (const key of ["ArrowRight", "ArrowDown", "ArrowDown"]) {
        await page.press(key);
        await note();
      }
      // Scenario 46: a click on the 1/3 row's label (no tick of it in view) lands its status stop and moves nothing.
      const beforeClick = { view: exact ? await exactView() : null, frame: await t.frame() };
      await page.clickCanvasAt("timeline-canvas", 40, rowTop(1) + ROW / 2);
      await note();
      seen.afterLabel = { view: exact ? await exactView() : null, frame: await t.frame(), active: await t.active(), beforeClick };
      await page.clickCanvasAt("timeline-canvas", 40, rowTop(4) + ROW / 2);
      await note();
      seen.afterTickLabel = { view: exact ? await exactView() : null };
      return seen;
    };
    const STATUS_LINES = [
      STATUS_TEXT(2),
      "Keyboard focus: 1/2 beat tick, frame 12,000 (press Enter to select it)",
      STATUS_TEXT(3),
      "Keyboard focus: 1/4 beat tick, frame 12,000 (press Enter to select it)",
      STATUS_TEXT(3),
      "Keyboard focus: 1/6 beat tick, frame 12,000 (press Enter to select it)",
    ];

    await check("SP2", "Scenarios 43 and 46 on SHIPPED controls (FD F1, F6, N1, N5, P4, H1): with no tick of any row in view the skip link lands the first row's status stop with the sentence of the row; Right goes to the 1/2 tick at frame 12,000; Down lands the 1/3 row's status stop (no tick at 12,000), Down the 1/4 tick; a click on a row's label lands its status stop or its tick at the anchor and never moves the view", "CDP, real controls: ten Zoom in presses, a drag, the skip link, keys and clicks on the shipped build", async () => {
      const seen = await statusWalk(base, false);
      same(JSON.stringify(seen.lines), JSON.stringify(STATUS_LINES), "the focus line's six texts (status, tick, status, tick, label click on 1/3, label click on 1/6)");
      expect(seen.description.includes("No tick of this row is in view. Press Left or Right to move along the row."), `the row's description carries the sentence: "${seen.description}"`);
      expect(seen.statusPixels >= 30, `the focus bracket is drawn around the row's label cell (${seen.statusPixels} px of the focus colour)`);
      same(seen.enterOnStatus.lines, 1, "Enter on the status stop wrote no focus line (P3)");
      same(seen.enterOnStatus.frame, null, "Enter on the status stop selected nothing (P3)");
      same(seen.enterOnStatus.live, 0, "Enter on the status stop announced nothing (P3)");
      same(seen.afterLabel.frame, seen.afterLabel.beforeClick.frame, "the selection after the label click");
      same(seen.afterLabel.active, "timeline-canvas", "the timeline holds the browser focus after the label click");
      return `lines ${JSON.stringify(seen.lines)}; the 1/2 row's description names the sentence; the bracket around its label cell is drawn (${seen.statusPixels} px); the label clicks moved no selection and the canvas kept the focus (the views are not readable on the shipped build)`;
    });

    await check("SP2b", "Scenarios 43 and 46 with the exact view [1,000, 1,164) (measurement build, view read only): Right reveals frame 12,000 at the right margin, [11,839.28, 12,003.28); Down and the two label clicks move no view", "CDP, real events; the measurement build's setView and read-only view", async () => {
      const seen = await statusWalk(measured.url, true);
      same(JSON.stringify(seen.lines), JSON.stringify(STATUS_LINES), "the focus line's six texts");
      const m = margin(seen.views[0]);
      viewIs(seen.views[0], 1000, 164, "the status landing moves nothing");
      viewIs(seen.views[1], 12000 - 164 + m, 164, "Right: the tick at the right margin (N4)");
      viewIs(seen.views[2], seen.views[1].origin, 164, "Down to the status stop");
      viewIs(seen.views[3], seen.views[1].origin, 164, "Down to the 1/4 tick");
      viewIs(seen.views[4], seen.views[1].origin, 164, "the click on the 1/3 label");
      viewIs(seen.views[5], seen.views[1].origin, 164, "the click on the 1/6 label");
      return `m = ${m}: the view after Right is [${seen.views[1].origin}, ${seen.views[1].origin + 164}) and did not change through the Downs and the two label clicks`;
    });

    // Scenarios 7 to 12 (FD K1, Z1 to Z3; AC7.3.3, AC7.3.4, AC7.3.5): the view keys by keyboard alone.
    await check("VK1", "Scenarios 7 to 12 (FD K1, Z1 to Z3; AC7.3.3 to AC7.3.5), keyboard only: `+` anchors on the focus (frame 4,000 keeps its pixel: [2,000, 98,000)); `=` and the keypad keys zoom and fit; an off-screen focus is revealed first and then zoomed on (origin 4,000 - m/2); `0` fits and keeps the stop; Shift+Right moves a quarter of the span; End, Home and the clamped edges; the focus line and the selection never change", "CDP on the measurement build (view read only); real key events; the focus line observed", async () => {
      await t.open(measured.url);
      await t.updateGrid();
      await skipToTimeline();
      await page.evaluate(RECORD_FOCUS_LINE);
      for (const key of ["ArrowDown", "ArrowDown", "ArrowDown", "ArrowDown", "ArrowRight"]) await page.press(key);
      same(await t.text("inspector-focus-line"), "Keyboard focus: 1/6 beat tick, frame 4,000 (press Enter to select it)", "the focus is the 1/6 tick at frame 4,000");
      await page.evaluate("window.__focusLines.length = 0");
      await t.clearLive();
      const lines = [];
      const frame = async () => {
        await sleep(150);
        return exactView();
      };
      const fit = await exactView();
      viewIs(fit, 0, 192000, "Fit");
      // Scenario 8
      await page.press("+");
      viewIs(await frame(), 2000, 96000, "scenario 8: + with the focus at 4,000 (it keeps its pixel)");
      // Scenario 7: `=`, the keypad keys
      await page.press("=");
      const equals = await frame();
      viewIs(equals, 2000 + 2000 / 2 - 0, 48000, "scenario 7: = zooms in as +");
      await page.press("NumpadAdd");
      const keypadIn = await frame();
      close(keypadIn.span, 24000, "scenario 7: the keypad + zooms in");
      await page.press("NumpadSubtract");
      close((await frame()).span, 48000, "scenario 7: the keypad - zooms out");
      await page.press("-");
      close((await frame()).span, 96000, "scenario 7: - zooms out");
      await page.press("Numpad0");
      viewIs(await frame(), 0, 192000, "scenario 7: the keypad 0 fits");
      // Scenario 9: the focus off screen
      await t.setView(96000, 96000);
      const offscreen = await exactView();
      const m9 = margin(offscreen);
      await page.press("+");
      viewIs(await frame(), 4000 - m9 / 2, 48000, "scenario 9: the focus is revealed at the left margin, then zoomed on (origin 4,000 - m/2)");
      // Scenario 10: 0
      await page.press("0");
      viewIs(await frame(), 0, 192000, "scenario 10: 0 fits");
      same(await t.text("inspector-focus-line"), "Keyboard focus: 1/6 beat tick, frame 4,000 (press Enter to select it)", "scenario 10: the focus line is unchanged");
      same((await focusLines()).length, 0, "no view key wrote the focus line");
      // Scenario 11: Shift+Right a quarter of the span
      await page.press("Enter");
      same(await t.frame(), "4000", "frame 4,000 selected");
      await page.evaluate("window.__focusLines.length = 0");
      await t.setView(0, 24000);
      await page.press("ArrowRight", MODIFIERS.shift);
      viewIs(await frame(), 6000, 24000, "scenario 11: Shift+Right moves a quarter of the span");
      same(await t.frame(), "4000", "scenario 11: the inspector still says frame 4,000");
      // Scenario 12: the edges
      await page.press("End");
      viewIs(await frame(), 168000, 24000, "scenario 12: End");
      await page.press("ArrowRight", MODIFIERS.shift);
      viewIs(await frame(), 168000, 24000, "scenario 12: Shift+Right at the end changes nothing");
      await page.press("Home");
      viewIs(await frame(), 0, 24000, "scenario 12: Home");
      await page.press("ArrowLeft", MODIFIERS.shift);
      viewIs(await frame(), 0, 24000, "scenario 12: Shift+Left at the start changes nothing");
      same(await t.frame(), "4000", "the selection is frame 4,000 throughout");
      same((await focusLines()).length, 0, "no view key wrote the focus line");
      same((await t.live()).length, 0, "no view key announced anything");
      lines.push(`+ [2,000, 98,000); = [${equals.origin}, ${equals.origin + equals.span}); off-screen focus: origin ${4000 - m9 / 2} (m = ${m9}); Shift+Right [6,000, 30,000); End [168,000, 192,000); Home [0, 24,000)`);
      return lines.join("; ");
    });

    // Clicks (FD H1; scenarios 33, 33b, 33d, 40, 41): the pointer entry reveals nothing, a keyboard entry does.
    await check("CL1", "Scenarios 33, 33b and 33d (FD F6, H1; measurement build, view read only): a press on empty canvas with no stored focus lands the first tick in view without moving the view (33d); a press on a tick with a stored off-screen focus moves no view and selects and focuses the tick under the pointer (33b); entering by the keyboard with the stored focus off screen reveals it at the margin (33)", "CDP, real mouse and key events; the measurement build's setView and read-only view", async () => {
      await t.open(measured.url);
      await t.updateGrid();
      await page.evaluate(RECORD_FOCUS_LINE);
      const fit = await exactView();
      // 33d: a click on empty canvas (the ruler), the timeline taking the browser focus by the press
      await page.clickCanvasAt("timeline-canvas", LABEL + 300, 20);
      await sleep(150);
      same(await t.active(), "timeline-canvas", "the press gave the timeline the focus");
      same(JSON.stringify(await focusLines()), JSON.stringify(["Keyboard focus: 1/2 beat tick, frame 0 (press Enter to select it)"]), "33d: the first tick in view, announced once");
      viewIs(await exactView(), fit.origin, fit.span, "33d: no view change");
      same(await t.text("inspector-empty") !== null, true, "33d: nothing is selected");
      // a click on the 1/2 tick at frame 72,000 (Fit, so it is in view)
      const at = (frame, span) => tickPoint("1/2", frame, span);
      const first = at(72000, 192000);
      await page.clickCanvasAt("timeline-canvas", first.x, first.y);
      await sleep(150);
      same(await t.frame(), "72000", "the click selected frame 72,000");
      same((await focusLines()).at(-1), "Keyboard focus: 1/2 beat tick, frame 72,000 (selected, shown as [X])", "the click focused it");
      // 33b: the view is moved so the stored focus is off screen, the timeline loses the focus, then a press on a tick in view
      await blurTimeline();
      await t.setView(120000, 48000);
      const away = await exactView();
      const count = (await focusLines()).length;
      const target = at(132000 - away.origin + 0, away.span);
      await page.clickCanvasAt("timeline-canvas", target.x, target.y);
      await sleep(150);
      viewIs(await exactView(), away.origin, away.span, "33b: the press moved no view");
      same(await t.frame(), "132000", "33b: the click selected the tick under the pointer");
      same((await focusLines()).length, count + 1, "33b: one line for the click's landing");
      // 33: Tab away, the view moves so the focus (132,000) is off screen, then the skip link enters by the keyboard
      await blurTimeline();
      await t.setView(0, 48000);
      const far = await exactView();
      const before = (await focusLines()).length;
      await skipToTimeline();
      const revealed = await exactView();
      viewIs(revealed, 132000 - far.span + margin(far), far.span, "33: the off-screen focus is revealed at the right margin by the keyboard entry");
      return `the view stayed [${fit.origin}, ${fit.origin + fit.span}) for the empty-canvas press (33d) and [${away.origin}, ${away.origin + away.span}) for the press on a tick (33b); the keyboard entry with the focus off screen moved the view to [${revealed.origin}, ${revealed.origin + revealed.span}) (line count ${before} -> ${(await focusLines()).length}: the focus line is rewritten only on a landing, FD I2)`;
    });

    // A press that ends without its pointer up (repair 2 of checkpoint 7; FD F5, F6): the page's press flag is
    // cleared by blur and lost pointer capture as well as pointer up and cancel, so the next keyboard entry is a
    // keyboard entry and reveals an off-screen stored focus.
    await check("PR1", "Repair (FD F5, F6; measurement build, view read only): a mouse press on the canvas that ends without a pointer up (the canvas loses the focus while the button is still down) does not leave the page believing the next focus is a pointer entry: Tab into the canvas then reveals the off-screen stored focus", "CDP, real mouse press (no release before the Tab), real Tab key; the measurement build's setView and read-only view", async () => {
      await t.open(measured.url);
      await t.updateGrid();
      await page.evaluate(RECORD_FOCUS_LINE);
      const at = (frame, span) => tickPoint("1/2", frame, span);
      const first = at(72000, 192000);
      await page.clickCanvasAt("timeline-canvas", first.x, first.y);
      await sleep(150);
      same(await t.frame(), "72000", "the click selected frame 72,000, which is now the stored focus");
      await blurTimeline();
      await t.setView(120000, 48000);
      const away = await exactView();
      // The press: pointer down on the empty ruler, so the canvas takes the focus by a pointer entry (nothing is revealed)...
      const { rect } = await page.centreOf("timeline-canvas");
      const press = { x: rect.x + LABEL + 300, y: rect.y + 20 };
      await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", ...press });
      await page.send("Input.dispatchMouseEvent", { type: "mousePressed", ...press, button: "left", buttons: 1, clickCount: 1 });
      await sleep(100);
      same(await t.active(), "timeline-canvas", "the press gave the canvas the focus");
      viewIs(await exactView(), away.origin, away.span, "the pointer entry reveals nothing");
      // ... which then ends without a pointer up: the canvas loses the focus with the button still down.
      await blurTimeline();
      const lost = await exactView();
      viewIs(lost, away.origin, away.span, "the blur moved no view");
      // The next Tab into the canvas (from the last Remove button) is a keyboard entry.
      await page.evaluate(`${q("row-6-remove-button")}.focus()`);
      await page.press("Tab");
      await sleep(150);
      same(await t.active(), "timeline-canvas", "Tab entered the canvas");
      const revealed = await exactView();
      viewIs(revealed, 72000 - margin(away), away.span, "the keyboard entry revealed the stored focus (72,000) at the left margin");
      await page.send("Input.dispatchMouseEvent", { type: "mouseReleased", ...press, button: "left", buttons: 0, clickCount: 1 });
      await sleep(60);
      return `the pointer entry left the view at [${away.origin}, ${away.origin + away.span}); after the press ended by a blur with no pointer up, Tab into the canvas moved it to [${revealed.origin}, ${revealed.origin + revealed.span}) so frame 72,000 is at the left margin`;
    });

    // The Zoom buttons anchor on the focus as the + and - keys do (repair 3 of checkpoint 7; FD Z1; AC7.3.2).
    await check("ZB1", "Repair (FD Z1; AC7.3.2; measurement build, view read only): with the 1/2 tick at frame 12,000 focused and the browser focus on the Zoom button, Zoom in and Zoom out keep that tick at the same pixel of the track (as + and - do), the focus line is unchanged; with nothing focused Zoom in keeps the left edge (the Q9 walkthrough)", "CDP, real mouse clicks on the Zoom buttons, real key events; the measurement build's read-only view", async () => {
      await t.open(measured.url);
      await t.updateGrid();
      await page.evaluate(RECORD_FOCUS_LINE);
      // Nothing focused: the left edge stays.
      await page.click("zoom-in-button");
      await sleep(150);
      const fit = 192000;
      const plain = await exactView();
      viewIs(plain, 0, fit / 2, "nothing focused: Zoom in keeps the left edge");
      await page.click("fit-range-button");
      await sleep(150);
      // The focus lands on the first tick, then Right: 12,000 (Fit, pixel 12,000 / 192,000 of the track).
      await skipToTimeline();
      await page.press("ArrowRight");
      await sleep(100);
      same((await focusLines()).at(-1), "Keyboard focus: 1/2 beat tick, frame 12,000 (press Enter to select it)", "the focus is the tick at frame 12,000");
      const lines = (await focusLines()).length;
      const share = 12000 / fit;
      const shareOf = (view) => (12000 - view.origin) / view.span;
      const expectShare = (view, label) => close(shareOf(view), share, `${label}: the focused tick's place on the track`);
      await page.click("zoom-in-button");
      await sleep(150);
      const once = await exactView();
      viewIs(once, 6000, fit / 2, "Zoom in once, anchored on the focused tick");
      expectShare(once, "Zoom in once");
      await page.click("zoom-in-button");
      await sleep(150);
      const twice = await exactView();
      viewIs(twice, 9000, fit / 4, "Zoom in twice");
      expectShare(twice, "Zoom in twice");
      await page.click("zoom-out-button");
      await sleep(150);
      const back = await exactView();
      viewIs(back, 6000, fit / 2, "Zoom out once");
      expectShare(back, "Zoom out once");
      same((await focusLines()).length, lines, "the Zoom buttons wrote no focus line");
      // The key does the same from the same state (the canvas takes the focus back by the skip link).
      await skipToTimeline();
      await page.press("+");
      await sleep(150);
      const key = await exactView();
      viewIs(key, 9000, fit / 4, "the + key from the same view");
      return `the focused tick at frame 12,000 stayed at ${(share * 100).toFixed(4)}% of the track: Zoom in [${once.origin}, ${once.origin + once.span}), again [${twice.origin}, ${twice.origin + twice.span}), Zoom out [${back.origin}, ${back.origin + back.span}); the + key from the same view gave [${key.origin}, ${key.origin + key.span}); nothing focused: Zoom in [${plain.origin}, ${plain.origin + plain.span})`;
    });

    await check("CL2", "Scenarios 40 and 39 (FD H1, H2, P2) on SHIPPED controls: a click on a span focuses it (announced once) and leaves the selection; the hover preview of a span carries the same words; Enter does nothing", "CDP, real mouse and key events on the shipped build", async () => {
      await t.sevenEightWithRow1000(base);
      await page.evaluate(RECORD_FOCUS_LINE);
      await skipToTimeline();
      for (let press = 0; press < 4; press += 1) {
        await page.press("+");
        await sleep(100);
      }
      await page.press("Enter");
      same(await t.frame(), "0", "frame 0 selected");
      await page.evaluate("window.__focusLines.length = 0");
      await t.clearLive();
      await page.clickCanvasAt("timeline-canvas", LABEL + TRACK / 2, rowTop(5) + ROW / 2);
      await sleep(150);
      same(JSON.stringify(await focusLines()), JSON.stringify([SPAN_TEXT(1)]), "the click on the span focuses it, once");
      same(await t.frame(), "0", "the selection is intact");
      same(await t.active(), "timeline-canvas", "the timeline holds the browser focus");
      await page.press("Enter");
      await sleep(100);
      same((await focusLines()).length, 1, "Enter on the span wrote nothing");
      same(await t.frame(), "0", "Enter on the span selected nothing");
      same((await t.live()).length, 0, "nothing was announced in the status or alert regions");
      await page.moveCanvasTo("timeline-canvas", LABEL + TRACK / 2 + 10, rowTop(5) + ROW / 2);
      await page.waitFor(`${q("hover-preview")} !== null`, { label: "the hover preview of the span" });
      same(await t.text("hover-preview"), "Bar 1, beat group 1. 1/1000 beat is unavailable in this beat group: one step is shorter than one frame (3/4 frames a step).", "the span's preview text (FD I4)");
      same((await focusLines()).length, 1, "hovering wrote no focus line");
      return "the click on group 1's span wrote the span's focus line once and left frame 0 selected; Enter on it wrote nothing and announced nothing; the hover preview of the span carried the same words";
    });

    // The hover preview (FD H2, I4; scenario 39; NFR6.4).
    await check("HV1", "Scenario 39 (FD H2, I4; NFR6.4) on SHIPPED controls: the 1/5 tick at frame 4,800 under the pointer shows \"1/5 beat tick: Bar 1, beat 1, 1/5 of a beat, frame 4,800\" beside the pointer; the element is aria-hidden, not live, never a pointer target and absent from the accessibility tree; it changes no focus and no selection and announces nothing; it is removed by the pointer leaving, a key press, a wheel turn, a press and a scroll", "CDP, real mouse and key events; the accessibility tree; the live regions", async () => {
      await t.prepareZoomed(base);
      await page.evaluate(RECORD_FOCUS_LINE);
      await t.clearLive();
      const present = () => page.evaluate(`${q("hover-preview")} !== null`);
      const hoverAt = async (row, frame) => {
        const { x, y } = tickPoint(row, frame);
        await page.moveCanvasTo("timeline-canvas", x, y);
        await page.waitFor(`${q("hover-preview")} !== null`, { label: "the hover preview" });
      };
      await hoverAt("1/5", 4800);
      same(await t.text("hover-preview"), "1/5 beat tick: Bar 1, beat 1, 1/5 of a beat, frame 4,800", "the preview text");
      const element = await page.evaluate(`(() => { const e = ${q("hover-preview")}; const s = getComputedStyle(e); return { hidden: e.getAttribute("aria-hidden"), events: s.pointerEvents, live: e.closest("[aria-live], [role=status], [role=alert]") !== null || e.hasAttribute("aria-live"), position: s.position }; })()`);
      same(element.hidden, "true", "aria-hidden");
      same(element.events, "none", "pointer-events");
      same(element.live, false, "not a live region");
      await page.send("Accessibility.enable");
      const { nodes } = await page.send("Accessibility.getFullAXTree");
      const named = nodes.filter((node) => !node.ignored && JSON.stringify(node).includes("1/5 beat tick:"));
      same(named.length, 0, "accessibility nodes that carry the preview text");
      same(await t.text("inspector-focus-line"), "Keyboard focus: none", "the preview moved no focus");
      same(await t.text("inspector-empty") !== null, true, "the preview selected nothing");
      same((await focusLines()).length, 0, "no focus line was written");
      same((await t.live()).length, 0, "nothing was announced");
      // a tick of the 1/6 row, then the preview goes with each cause
      const removal = [];
      await page.press("x");
      await sleep(60);
      removal.push(["a key press", await present()]);
      await hoverAt("1/6", 4000);
      await page.wheelCanvasAt("timeline-canvas", 300, 20, 100);
      await sleep(100);
      removal.push(["a wheel turn", await present()]);
      const after = tickPoint("1/2", 0);
      const hoverNear = async () => {
        await page.moveCanvasTo("timeline-canvas", after.x + 2, after.y);
        await page.waitFor(`${q("hover-preview")} !== null`, { label: "the hover preview at frame 0" });
      };
      await hoverNear();
      await page.moveMouseTo(5, 5);
      await sleep(100);
      removal.push(["the pointer leaving", await present()]);
      await hoverNear();
      const pressAt = await page.evaluate(`(() => { const b = ${q("timeline-canvas")}.getBoundingClientRect(); return { x: b.left + ${after.x + 2}, y: b.top + ${after.y} }; })()`);
      await page.send("Input.dispatchMouseEvent", { type: "mousePressed", ...pressAt, button: "left", buttons: 1, clickCount: 1 });
      await sleep(100);
      removal.push(["a press", await present()]);
      await page.send("Input.dispatchMouseEvent", { type: "mouseReleased", ...pressAt, button: "left", buttons: 0, clickCount: 1 });
      await sleep(60);
      await hoverNear();
      const scrollable = await page.evaluate("document.documentElement.scrollHeight > window.innerHeight + 40");
      if (scrollable) {
        await page.evaluate("window.scrollBy(0, 30)");
        await sleep(150);
        removal.push(["a scroll of the page", await present()]);
      }
      for (const [cause, shown] of removal) same(shown, false, `the preview after ${cause}`);
      return `the preview "1/5 beat tick: Bar 1, beat 1, 1/5 of a beat, frame 4,800" appeared beside the pointer; aria-hidden true, pointer-events none, not live, in none of the accessibility tree's ${nodes.length} nodes; no focus line, no status line, no selection; it was gone after ${removal.map(([cause]) => cause).join(", ")}${scrollable ? "" : " (the page is not tall enough to scroll at this window size, so the scroll cause was not run)"}`;
    });

    // Selection after a removal and an update (FD S2, S3, S4; scenarios 23 to 32; AC7.2.2, FR7.9, AC7.5.1, AC7.5.3).
    await check("SE1", "Scenarios 23 and 24 (FD S2, S3; AC7.2.2) on SHIPPED controls: with frame 12,000 selected, removing 1/4 keeps the selection and the shared-by list becomes 1/2 and 1/6; removing 1/2 and then 1/6 leaves no row that reaches it: the selection is cleared, the inspector says the row was removed and \"Row 1/6 beat removed. Selection cleared.\" is announced once", "CDP, real mouse clicks (select, Remove); the status region's lines counted", async () => {
      await t.open(base);
      await t.updateGrid();
      const at = tickPoint("1/2", 12000, 192000);
      await page.clickCanvasAt("timeline-canvas", at.x, at.y);
      await sleep(150);
      same(await t.frame(), "12000", "frame 12,000 selected");
      await t.clearLive();
      await page.click("row-4-remove-button");
      await sleep(150);
      await t.settled();
      same(await t.frame(), "12000", "scenario 23: the selection is kept");
      const shared = await t.text("inspector-shared-by");
      expect(shared.includes("1/2") && shared.includes("1/6") && !shared.includes("1/4"), `scenario 23: shared by "${shared}"`);
      same((await t.live()).filter((line) => line.text.includes("Selection")).length, 0, "scenario 23: nothing about the selection was announced");
      await page.click("row-2-remove-button");
      await sleep(150);
      same(await t.frame(), "12000", "the selection is kept while 1/6 reaches it");
      await page.click("row-6-remove-button");
      await sleep(200);
      await t.settled();
      same(await t.frame(), null, "scenario 24: the selection is cleared");
      same(await t.text("inspector-empty"), "Nothing selected yet. The row for the selected tick was removed.", "scenario 24: the inspector's text");
      const said = (await t.live()).filter((line) => line.text.includes("Selection cleared"));
      same(JSON.stringify(said), JSON.stringify([{ role: "status", text: "Row 1/6 beat removed. Selection cleared." }]), "scenario 24: the one announcement");
      return `Remove 1/4: frame 12,000 kept, shared by "${shared}", nothing announced; Remove 1/2 then 1/6 (rows 3 and 5 remain): cleared, the inspector reads "Nothing selected yet. The row for the selected tick was removed.", announced once: "${said[0].text}"`;
    });

    await check("SE3", "Scenarios 31, 32 and 30 (AC7.5.1, AC7.5.3, FD S2, F7) on SHIPPED controls: an Update grid with the same settings keeps the selection and the focus line; a changed one clears the selection and the focus (\"Keyboard focus: none\", \"Nothing selected yet.\")", "CDP, real key events and mouse clicks", async () => {
      await t.open(base);
      await t.updateGrid();
      await skipToTimeline();
      await page.press("Enter");
      await sleep(100);
      same(await t.frame(), "0", "frame 0 selected");
      const line = await t.text("inspector-focus-line");
      same(line, "Keyboard focus: 1/2 beat tick, frame 0 (selected, shown as [X])", "the focus line");
      await t.updateGrid(); // scenario 32: same settings and range
      same(await t.frame(), "0", "scenario 32: the selection is kept");
      same(await t.text("inspector-focus-line"), line, "scenario 32: the focus line is kept");
      await t.setField("settings-tempo-input", "121");
      await t.updateGrid(); // scenario 31: changed settings
      await sleep(150);
      same(await t.frame(), null, "scenario 31: the selection is cleared");
      expect((await t.text("inspector-empty")).startsWith("Nothing selected yet."), "scenario 31: the inspector's text");
      same(await t.text("inspector-focus-line"), "Keyboard focus: none", "scenario 31: the focus is cleared (the timeline does not hold the browser focus)");
      await skipToTimeline();
      same(await t.text("inspector-focus-line"), "Keyboard focus: 1/2 beat tick, frame 0 (press Enter to select it)", "entering the timeline again lands the first tick of the new grid (F6)");
      return `same settings: frame 0 and "${line}" kept; tempo 121: selection cleared ("Nothing selected yet."), focus line "Keyboard focus: none"; the skip link then landed the first tick of the new grid`;
    });

    // Scenarios 25, 27 and 28 (FD S3, S4; U5 scenarios 8b, 8d, 8e): the unverified state, as far as the page reaches it with
    // U5's own check stubs (window.__delayIf holds the first single-row query back; window.__failIf makes the engine refuse).
    const unverifiedLines = () => page.evaluate(`[...document.querySelectorAll('[data-testid="inspector-unverified-line"]')].map((e) => e.textContent)`);
    const selectionSaid = async () => (await t.live()).filter((line) => line.text.startsWith("Selection kept"));
    const unverifiedRun = async (failing) => {
      await t.open(base);
      await t.updateGrid();
      await t.addRow("2496");
      await t.settled();
      await page.evaluate(`(() => {
        let held = 1;
        window.__delayIf = (request) => (held > 0 && request.divisions.length === 1 && request.divisions[0] === 2496 ? (held -= 1, 2500) : 0);
        ${failing ? "window.__failIf = (request) => request.divisions.length === 1 && request.divisions[0] === 2496;" : ""}
      })()`);
      const at = tickPoint("1/2", 12000, 192000);
      await page.clickCanvasAt("timeline-canvas", at.x, at.y);
      await page.waitFor(`window.__calls.some((text) => { const r = JSON.parse(text); return r.divisions.length === 1 && r.divisions[0] === 2496; })`, { label: "the one-row query for 1/2496", timeout: 4000 });
      await t.clearLive();
      for (const division of [2, 4, 6]) {
        await page.click(`row-${division}-remove-button`);
        await sleep(120);
      }
      const during = { lines: await unverifiedLines(), frame: await t.frame(), said: await selectionSaid(), requests: await t.requests() };
      return during;
    };

    await check("SE2", "Scenario 25 (FD S3, S4, I3; U5 scenario 8b) as far as the page reaches it: with 1/2496 left out of the pinned tile and its query held back, removing 1/2, 1/4 and 1/6 retains the selection as unverified: \"Not checked yet: 1/2496 beat.\" under the first line and the one announcement \"Selection kept. Not yet checked whether 1/2496 beat reaches the selected tick.\"; when the answer comes the lines disappear silently and the selection is kept (scenario 28's older-rowset answer happens on this path but cannot be told apart on the page: it stays a native test)", "CDP, real mouse clicks; U5's check stub window.__delayIf holds the first single-row query for 2.5 s", async () => {
      const during = await unverifiedRun(false);
      same(JSON.stringify(during.lines), JSON.stringify(["Unverified selection: no shown row is known to reach this position.", "Not checked yet: 1/2496 beat."]), "scenario 25: the inspector's unverified lines while the query is out");
      same(during.frame, "12000", "scenario 25: the selection is kept");
      same(JSON.stringify(during.said), JSON.stringify([{ role: "status", text: "Selection kept. Not yet checked whether 1/2496 beat reaches the selected tick." }]), "scenario 25: the one announcement");
      await t.clearLive();
      await page.waitFor(`document.querySelector('[data-testid="inspector-unverified"]') === null`, { label: "the unverified lines to go", timeout: 8000 });
      await t.settled();
      same(await t.frame(), "12000", "the selection is kept once the engine says 1/2496 reaches it");
      same((await selectionSaid()).length, 0, "the lines went silently: nothing was announced about the selection");
      same((await t.live()).filter((line) => line.text.includes("cleared")).length, 0, "nothing was cleared");
      return `while the query was held back: ${JSON.stringify(during.lines)} and one announcement ${JSON.stringify(during.said[0].text)}; after the answer the lines went, frame 12,000 stayed and nothing was announced`;
    });

    await check("SE2b", "Scenario 27 (FD S3, S4; U5 scenario 8d) as far as the page reaches it: when the one-row query is refused by the engine the inspector reads \"The check failed for: 1/2496 beat.\" in place of \"Not checked yet\" and the state is announced once only", "CDP, real mouse clicks; U5's check stubs window.__delayIf and window.__failIf (the real engine's error document)", async () => {
      const during = await unverifiedRun(true);
      same(JSON.stringify(during.lines), JSON.stringify(["Unverified selection: no shown row is known to reach this position.", "Not checked yet: 1/2496 beat."]), "the state begins as not checked yet");
      await page.waitFor(`[...document.querySelectorAll('[data-testid="inspector-unverified-line"]')].some((e) => e.textContent === "The check failed for: 1/2496 beat.")`, { label: "the check failed line", timeout: 8000 });
      await sleep(300);
      same(JSON.stringify(await unverifiedLines()), JSON.stringify(["Unverified selection: no shown row is known to reach this position.", "The check failed for: 1/2496 beat."]), "the inspector after the failure");
      same(await t.frame(), "12000", "the selection is still kept");
      same((await selectionSaid()).length, 1, "one announcement in all (a text that changes in place is not announced again)");
      return `the state began as "Not checked yet: 1/2496 beat." and became "The check failed for: 1/2496 beat." when the refusal was applied; one announcement ${JSON.stringify(during.said[0].text)}; frame 12,000 kept`;
    });

    // The pending move on the real page (FD N2, N3; scenarios 13 to 16, 19, 19g, 20, 44), WITHOUT the checkpoint-4 injection:
    // U5's check stub window.__delays holds a window's answer back after the worker has returned (the "running" stage only).
    // A 1,000-bar range; the window of bars 442 to 560 is loaded; the view is bars 559 and 560; the focus is the last 1/2 tick
    // of bar 560 (frame 53,748,000) and Right asks for bar 561.
    const BAR = 96000;
    const pendingSetup = async () => {
      await t.open(measured.url);
      await t.setField("settings-bars-input", "1000");
      await t.updateGrid();
      await t.settled();
      await t.setView(499 * BAR, 2 * BAR); // bars 500 and 501: the window of bars 442 to 560 is asked for
      await t.settled();
      await t.setView(558 * BAR, 2 * BAR); // bars 559 and 560, inside the loaded window: nothing is sent
      await t.settled();
      await page.evaluate(RECORD_FOCUS_LINE);
      await skipToTimeline();
      await page.press("Enter"); // a selection, so "the selection is unchanged" means something
      await page.hold("ArrowRight", 14);
      await sleep(150);
      const setup = { first: await t.text("inspector-focus-line"), selected: await t.frame(), calls: await t.calls() };
      same(setup.selected, "53568000", "the selection is the first tick");
      same(setup.first, "Keyboard focus: 1/2 beat tick, frame 53,748,000 (press Enter to select it)", "the focus is the last tick of bar 560");
      viewIs(await exactView(), 558 * BAR, 2 * BAR, "bars 559 and 560");
      return setup;
    };
    const windowCovering561 = async (afterCall) => (await t.requests()).slice(afterCall).filter((request) => request && request.divisions?.length > 1 && request.startBar <= 561 && 561 < request.startBar + request.barCount);
    const startMove = async (setup, holdMs) => {
      await page.evaluate(`window.__delays.push(${holdMs})`);
      await page.press("ArrowRight");
      await page.waitFor(`window.__calls.length > ${setup.calls}`, { label: "the window for bar 561", timeout: 4000 });
      const revealed = await exactView();
      const m = margin(revealed);
      viewIs(revealed, 53760000 - 2 * BAR + m, 2 * BAR, "scenario 13: the first frame of bar 561 revealed at the right margin");
      same((await windowCovering561(setup.calls)).length, 1, "scenario 13: one window covering bar 561 was asked for");
      same((await focusLines()).at(-1), setup.first.includes("selected") ? setup.first : (await focusLines()).at(-1), "the focus line stays");
      return revealed;
    };
    const completed = "Keyboard focus: 1/2 beat tick, frame 53,760,000 (press Enter to select it)";

    await check("PM1", "Scenarios 13, 14 and 20 (FD N2, N3) with U5's __delays stub: Right on the last tick of the loaded window reveals the first frame of bar 561 ([53,571,840, 53,763,840) at 1,200 px), the focus stays, one window is asked for; a second Right while it waits is an identical new move and asks for nothing more; when the answer comes 2.5 s later the move completes onto frame 53,760,000 with one focus line and no further pan", "CDP, real key events; the measurement build's view (read only); window.__delays holds the window's answer back after the worker returned", async () => {
      const setup = await pendingSetup();
      const revealed = await startMove(setup, 2500);
      same((await focusLines()).at(-1), setup.first, "the focus line while waiting");
      const lines = (await focusLines()).length;
      await sleep(300);
      await page.press("ArrowRight"); // scenario 20
      await sleep(200);
      same((await windowCovering561(setup.calls)).length, 1, "scenario 20: still one window request");
      same((await focusLines()).length, lines, "the focus line is not written while the move waits");
      await page.waitFor(`document.querySelector('[data-testid="inspector-focus-line"]').textContent === ${JSON.stringify(completed)}`, { label: "the move to complete", timeout: 8000 });
      await sleep(200);
      same((await focusLines()).length, lines + 1, "scenario 14: the focus line is announced once");
      viewIs(await exactView(), revealed.origin, 2 * BAR, "scenario 14: no further pan (the tick is inside the margin)");
      same(await t.frame(), "53568000", "the selection is unchanged");
      return `the reveal gave [${revealed.origin}, ${revealed.origin + revealed.span}); one window for bar 561; a second Right asked for nothing more; after the held answer the focus line read "${completed}" once and the view stayed`;
    });

    const cancellations = [
      ["Left pressed (scenario 15)", async () => page.press("ArrowLeft")],
      ["the timeline blurred by Tab (scenario 16)", async () => page.press("Tab")],
      ["a wheel turn (scenario 44)", async () => page.wheelCanvasAt("timeline-canvas", LABEL + TRACK / 2, 20, -100)],
      ["a drag (scenario 44)", async () => page.dragCanvas("timeline-canvas", { x: LABEL + 600, y: 20 }, { x: LABEL + 500, y: 20 })],
      ["a click on the scrollbar track (scenario 44)", async () => page.clickCanvasAt("timeline-canvas", LABEL + 100, RULER + 5 * ROW + SCROLLBAR / 2)],
      [
        "a drag of the scrollbar thumb (scenario 44)",
        async () => {
          const bar = await t.mview();
          const from = { x: LABEL + bar.thumbStart + bar.thumbWidth / 2, y: RULER + 5 * ROW + SCROLLBAR / 2 };
          await page.dragCanvas("timeline-canvas", from, { x: from.x - 40, y: from.y });
        },
      ],
      ["the Zoom in button (scenario 44)", async () => page.evaluate(`${q("zoom-in-button")}.click()`)],
      ["the Zoom out button (scenario 44)", async () => page.evaluate(`${q("zoom-out-button")}.click()`)],
      ["the Fit range button (scenario 44)", async () => page.evaluate(`${q("fit-range-button")}.click()`)],
    ];
    await check("PM4", "Scenario 49 on the page (FD F1, N1 to N3; the 1/2 row of a freshly panned view): the view is bar 701, whose window is held back, so no row shows ticks; the skip link lands the first row's status stop; Right asks for the origin's own bar (the reveal is the origin point, so the view does not move) and waits silently; when the window arrives the move completes onto the first 1/2 tick at or after the anchor and N4 puts it at the right margin", "CDP, real key events; the measurement build (setView, read-only view); window.__delays holds the window of bar 701 back for 3 s", async () => {
      await t.open(measured.url);
      await t.setField("settings-bars-input", "1000");
      await t.updateGrid();
      await t.settled();
      await page.evaluate(RECORD_FOCUS_LINE);
      const origin = 700 * BAR + 80000; // bar 701 starts at 67,200,000; 1/2 ticks are at 67,272,000 and 67,284,000
      await page.evaluate(`window.__delays.push(3000)`);
      const calls = await t.calls();
      await page.evaluate(`window.__ttMeasure.setView(${origin}, 164)`);
      await sleep(250);
      same(await t.calls(), calls + 1, "the window for bar 701 was asked for");
      await skipToTimeline();
      const status = (await focusLines()).at(-1);
      expect(status.startsWith("Keyboard focus: 1/2 beat row. "), `the first row's status stop: ${status}`);
      const view = await exactView();
      viewIs(view, origin, 164, "the view before Right");
      await t.clearLive();
      await page.press("ArrowRight");
      await sleep(300);
      viewIs(await exactView(), origin, 164, "the reveal is the origin point, inside the band: the view does not move");
      same((await focusLines()).at(-1), status, "the focus stays while the move waits");
      same((await t.live()).filter((line) => line.text.startsWith("1/2 beat row.")).length, 0, "nothing is announced while it waits");
      same(await t.calls(), calls + 1, "no further request");
      await page.waitFor(`document.querySelector('[data-testid="inspector-focus-line"]').textContent === "Keyboard focus: 1/2 beat tick, frame 67,284,000 (press Enter to select it)"`, { label: "the move to complete", timeout: 8000 });
      const done = await exactView();
      viewIs(done, 67284000 - 164 + margin(done), 164, "the tick at the right margin");
      return `the status stop read "${status}"; Right waited with the view at [${origin}, ${origin + 164}) and announced nothing; after the held window the focus line read "Keyboard focus: 1/2 beat tick, frame 67,284,000 (press Enter to select it)" and the view became [${done.origin}, ${done.origin + done.span})`;
    });

    await check("PM2", "Scenarios 15, 16 and 44 (FD N3, A1) with U5's __delays stub: a pending move that waits for bar 561 is invalidated by a newer key (Left), a blur (Tab), a wheel turn, a drag, a click or a drag on the scrollbar, Zoom in, Zoom out or Fit range; when the late window arrives the focus does not move, the view does not move, nothing is announced and the selection is unchanged", "CDP, real key, wheel and mouse events (the three buttons are activated by a DOM click so the canvas keeps the focus); the measurement build's view (read only); window.__delays", async () => {
      const seen = [];
      for (const [what, act] of cancellations) {
        const setup = await pendingSetup();
        await startMove(setup, 1800);
        await act();
        await sleep(300);
        const linesAfterAction = await focusLines();
        const viewAfterAction = await exactView();
        const focusAfterAction = await t.text("inspector-focus-line");
        await t.clearLive();
        await sleep(2400); // the held answer comes
        await t.settled();
        same(JSON.stringify(await focusLines()), JSON.stringify(linesAfterAction), `${what}: the focus line after the late window`);
        same(await t.text("inspector-focus-line"), focusAfterAction, `${what}: the focus`);
        const viewLate = await exactView();
        viewIs(viewLate, viewAfterAction.origin, viewAfterAction.span, `${what}: the late window moved no view`);
        same(await t.frame(), "53568000", `${what}: the selection`);
        expect(!focusAfterAction.includes("53,760,000"), `${what}: the move did not complete (${focusAfterAction})`);
        const said = (await t.live()).filter((line) => line.text.startsWith("1/2 beat row.") || line.text.startsWith("Keyboard focus") || line.text.startsWith("Selection"));
        same(said.length, 0, `${what}: nothing was announced by the late window: ${JSON.stringify(said)}`);
        seen.push(`${what}: focus "${focusAfterAction.replace("Keyboard focus: ", "")}", view [${viewLate.origin}, ${viewLate.origin + viewLate.span}) unchanged by the late window`);
      }
      return seen.join("; ");
    });

    await check("PM3", "Scenarios 19 and 19g, as far as the page reaches them (FD N3, N7) with U5's __failIf stub: when the window for bar 561 is refused by the engine U5 shows its failure and alert, the move is dropped, focus and selection are unchanged and N7 adds nothing (the person has heard the cause); a later Right on the same tick is blocked and says \"1/2 beat row. Ticks could not be loaded for these bars.\" once; a further Right says nothing", "CDP, real key events; the real engine's error document for the window (window.__failIf)", async () => {
      const setup = await pendingSetup();
      await page.evaluate(`window.__failIf = (request) => request.divisions.length > 1 && request.startBar + request.barCount > 561`);
      await t.clearLive();
      await page.press("ArrowRight");
      await page.waitFor(`document.querySelectorAll('[data-testid="error-text"]').length > 0`, { label: "the alert of the failed window", timeout: 6000 });
      await sleep(300);
      const alerts = await t.alerts();
      expect(alerts.some((text) => text.includes("Ticks could not be loaded")), `U5's alert: ${JSON.stringify(alerts)}`);
      same(await t.text("inspector-focus-line"), setup.first, "scenario 19: the focus is unchanged");
      same(await t.frame(), "53568000", "scenario 19: the selection is unchanged");
      const blockedWords = (await t.live()).filter((line) => line.text.startsWith("1/2 beat row."));
      same(blockedWords.length, 0, `scenario 19: N7 adds nothing, the person heard the cause: ${JSON.stringify(blockedWords)}`);
      await t.clearLive();
      await page.press("ArrowRight");
      await sleep(300);
      same(JSON.stringify((await t.live()).filter((line) => line.text.startsWith("1/2 beat row."))), JSON.stringify([{ role: "status", text: "1/2 beat row. Ticks could not be loaded for these bars." }]), "scenario 19g: the reason, once");
      await page.press("ArrowRight");
      await page.press("ArrowRight");
      await sleep(300);
      same((await t.live()).filter((line) => line.text.startsWith("1/2 beat row.")).length, 1, "scenario 19g: a repeat says nothing");
      same(await t.text("inspector-focus-line"), setup.first, "the focus never moved");
      return `the refused window raised U5's alert (${JSON.stringify(alerts[0]).slice(0, 80)}...); the move was dropped with the focus and the selection unchanged and no N7 line; the next Right announced "1/2 beat row. Ticks could not be loaded for these bars." once; two more said nothing`;
    });

    // ---- Bolt 6, checkpoint 4b-i: the measurement build's injection (correctness half of plan step 18) ----
    // The real page, the real worker, the real engine. A request is held by the injection (window.__ttInject:
    // delayWindows after the worker returned, holdApplied after receipt and before apply, failNextWindow a real
    // engine refusal) and the stage it is in is read BY ITS ID from the marks (tt:inject-held, tt:response-received)
    // and from window.__ttMeasure.gate() ({ inFlight, inFlightKind, waiting, waitingKind, receivedUnapplied }):
    // delayWindows: the id is inFlight and has no tt:response-received yet ("running");
    // holdApplied: the id has tt:response-received, is in receivedUnapplied and is NOT inFlight;
    // a window planned while another one is held is in the waiting slot (gate().waiting), the "queued" stage.
    // The planner and `pump` run in one animation frame, so a request that is planned and not yet in the waiting
    // slot ("planned" alone) cannot be seen on the page: the waiting slot is where "planned" and "queued" meet.
    // Injection is used ONLY here; the performance scripts never arm it and read __ttInject.count() as zero.
    const markList = (name) => page.evaluate(`performance.getEntriesByName(${JSON.stringify(name)}).map((entry) => ({ at: entry.startTime, ...entry.detail }))`);
    const marksFor = async (name, id) => (await markList(name)).filter((entry) => entry.id === id);
    const gateNow = () => page.evaluate("window.__ttMeasure.gate()");
    const injected = () => page.evaluate("window.__ttInject.count()");
    const arm = async (call) => same(await page.evaluate(`window.__ttInject.${call}`), true, `__ttInject.${call} armed`);
    /** Waits for the next tt:inject-held of a stage ("deliver" or "apply") after `already` of them; returns the held request's id. */
    const waitHeld = async (stage, already = 0) => {
      await page.waitFor(`performance.getEntriesByName("tt:inject-held").filter((entry) => entry.detail.stage === "${stage}").length > ${already}`, { label: `tt:inject-held (${stage})`, timeout: 10000 });
      return (await markList("tt:inject-held")).filter((entry) => entry.stage === stage)[already].id;
    };
    const waitReleased = async (id) => page.waitFor(`performance.getEntriesByName("tt:inject-released").some((entry) => entry.detail.id === ${id})`, { label: `tt:inject-released for ${id}`, timeout: 12000 });
    const atMost = (entries, label) => expect(entries.every((entry, index) => typeof entry.at === "number" && (index === 0 || entry.at >= entries[index - 1].at)), `${label}: marks out of order or missing: ${JSON.stringify(entries)}`);
    const first = async (name, id, stage = null) => (await marksFor(name, id)).filter((entry) => stage === null || entry.stage === stage)[0];
    const moves = async () => ({
      started: (await markList("tt:move-started")).filter((entry) => entry.waiting === true),
      completed: await markList("tt:move-completed"),
    });
    const noteStage = (id, text) => stageNotes.set(id, text);

    await check("IJ1", "Scenarios 13, 14 and 20 with the injection (delayWindows), stage RUNNING: Right on the last loaded tick reveals bar 561 and the window for it is the held request: its id is in flight and has no tt:response-received; a second Right while it waits asks for nothing more; after the release the move completes onto frame 53,760,000 with one focus line, no further pan, one tt:move-completed with retargets 0, in the order key-down, move-started, held, released, response-received, parsed, applied, move-completed, focus-frame; the arm was one-shot", "CDP, real key events; the measurement build's marks, gate() and view (read only)", async () => {
      const setup = await pendingSetup();
      same(await injected(), 0, "count() at the start of the run");
      same(await page.evaluate("window.__ttInject.delayWindows(-5)"), false, "an unusable delay arms nothing");
      same(await injected(), 0, "an unusable delay is not counted");
      await arm("delayWindows(2500)");
      same(await injected(), 1, "count() after one arm");
      await t.clearLive();
      await page.press("ArrowRight");
      const id = await waitHeld("deliver");
      const during = await gateNow();
      same(during.inFlight, id, "the held id is the request in the worker");
      same(during.inFlightKind, "window", "its kind");
      expect(!during.receivedUnapplied.includes(id), `the held id is not received yet: ${JSON.stringify(during)}`);
      same((await marksFor("tt:response-received", id)).length, 0, "no tt:response-received for the held id yet (the worker has finished, the session has not been told)");
      same(await injected(), 2, "count() after the consumption");
      const revealed = await exactView();
      viewIs(revealed, 53760000 - 2 * BAR + margin(revealed), 2 * BAR, "scenario 13: bar 561's first frame revealed at the right margin");
      same((await focusLines()).at(-1), setup.first, "the focus stays while the move waits");
      same(await t.calls(), setup.calls + 1, "scenario 13: one window request");
      const lines = (await focusLines()).length;
      await sleep(300);
      await page.press("ArrowRight"); // scenario 20: an identical new move replaces the old one
      await sleep(300);
      same(await t.calls(), setup.calls + 1, "scenario 20: still one request");
      same((await focusLines()).length, lines, "nothing is written while the move waits");
      await waitReleased(id);
      await page.waitFor(`document.querySelector('[data-testid="inspector-focus-line"]').textContent === ${JSON.stringify(completed)}`, { label: "the move to complete", timeout: 8000 });
      await sleep(250);
      same((await focusLines()).length, lines + 1, "scenario 14: the focus line is announced once");
      viewIs(await exactView(), revealed.origin, 2 * BAR, "scenario 14: no further pan");
      same(await t.frame(), "53568000", "the selection is unchanged");
      same((await t.live()).filter((line) => line.text.startsWith("1/2 beat row.")).length, 0, "nothing was announced as a blocked move");
      const { started, completed: done } = await moves();
      same(started.length, 2, "two presses left a move waiting (scenario 20)");
      same(done.length, 1, "one tt:move-completed");
      same(done[0].retargets, 0, "retargets");
      same(done[0].seq, started[1].seq, "the move that completed is the replacing press's");
      const frame = (await markList("tt:focus-frame")).filter((entry) => entry.seq === done[0].seq);
      same(frame.length, 1, "one tt:focus-frame for the completed move");
      atMost([
        started[0],
        await first("tt:inject-held", id, "deliver"),
        await first("tt:inject-released", id, "deliver"),
        await first("tt:response-received", id),
        await first("tt:parsed", id),
        await first("tt:applied", id),
        done[0],
        frame[0],
      ], "scenario 14 marks");
      expect(started[0].at <= done[0].at && (await markList("tt:key-down")).length >= 2, "the key-down marks");
      const spare = (await markList("tt:inject-held")).length;
      await t.setView(699 * BAR, 2 * BAR); // the arm was one-shot: the next plain window is not held
      same((await markList("tt:inject-held")).length, spare, "no second hold: the arm was consumed");
      same(await injected(), 2, "count() did not move");
      same(page.console.length, 0, `console: ${JSON.stringify(page.console)}`);
      noteStage("IJ1", "running (delayWindows: the worker had returned, the session still saw the id in flight, no tt:response-received)");
      return `Right revealed [${revealed.origin}, ${revealed.origin + revealed.span}) and the held request ${id} was in flight with no response mark; a second Right added no request; after the release the focus line read the completed tick once, no further pan; one tt:move-completed (retargets 0); the marks were in order; the next plain window was not held; count() 0 > 1 > 2`;
    });

    await check("IJ2", "Scenarios 13 and 14 with the injection (holdApplied), stage RECEIVED-BUT-UNAPPLIED: the window's answer is received and parsed, its apply is held: the id is in receivedUnapplied and NOT in flight, tt:response-received is already marked, the move still waits (focus and focus line unchanged); after the release the move completes onto frame 53,760,000 once; the held id is cleared", "CDP, real key events; the measurement build's marks, gate() and view (read only)", async () => {
      const setup = await pendingSetup();
      await arm("holdApplied(2500)");
      await t.clearLive();
      await page.press("ArrowRight");
      const id = await waitHeld("apply");
      const during = await gateNow();
      expect(during.receivedUnapplied.includes(id), `the held id is received and not applied: ${JSON.stringify(during)}`);
      expect(during.inFlight !== id, `the held id is not in flight: ${JSON.stringify(during)}`);
      same((await marksFor("tt:response-received", id)).length, 1, "tt:response-received is already marked for the held id");
      same((await marksFor("tt:applied", id)).length, 0, "not applied yet");
      same(await injected(), 2, "count() after the consumption");
      const revealed = await exactView();
      viewIs(revealed, 53760000 - 2 * BAR + margin(revealed), 2 * BAR, "the reveal");
      same((await focusLines()).at(-1), setup.first, "the focus stays while the answer is held");
      const lines = (await focusLines()).length;
      await sleep(400);
      same((await moves()).completed.length, 0, "the move has not completed");
      await waitReleased(id);
      await page.waitFor(`document.querySelector('[data-testid="inspector-focus-line"]').textContent === ${JSON.stringify(completed)}`, { label: "the move to complete", timeout: 8000 });
      await sleep(250);
      same((await focusLines()).length, lines + 1, "the focus line is announced once");
      viewIs(await exactView(), revealed.origin, 2 * BAR, "no further pan");
      same(await t.frame(), "53568000", "the selection is unchanged");
      const after = await gateNow();
      expect(!after.receivedUnapplied.includes(id), `the held id is cleared once applied: ${JSON.stringify(after)}`);
      const { completed: done } = await moves();
      same(done.length, 1, "one tt:move-completed");
      same(done[0].retargets, 0, "retargets");
      atMost([
        await first("tt:response-received", id),
        await first("tt:parsed", id),
        await first("tt:inject-held", id, "apply"),
        await first("tt:inject-released", id, "apply"),
        await first("tt:applied", id),
        done[0],
      ], "holdApplied marks");
      same(page.console.length, 0, `console: ${JSON.stringify(page.console)}`);
      noteStage("IJ2", "received-but-unapplied (holdApplied: tt:response-received marked, id in receivedUnapplied, not in flight)");
      return `the answer for request ${id} was received and parsed and its apply held 2.5 s: the gate listed it in receivedUnapplied and not in flight, the focus line and focus did not change; after the release the move completed once onto frame 53,760,000; marks in order: response-received, parsed, held, released, applied, move-completed`;
    });

    await check("IJ3", "Scenarios 13 and 14 with the injection, stage QUEUED (the waiting slot): another plain window (bars 700 and 701) is held in the worker; Right reveals bar 561, the planner wants a window and it WAITS in the waiting slot (gate().waiting, kind window) behind the held one; the one press survives: when the held window is released the queued window goes out and the move completes onto frame 53,760,000", "CDP, real key events and setView (measurement build); marks, gate() and the view (read only)", async () => {
      const setup = await pendingSetup();
      await arm("delayWindows(3000)");
      await page.evaluate(`window.__ttMeasure.setView(${699 * BAR}, ${2 * BAR})`);
      const held = await waitHeld("deliver");
      same((await gateNow()).inFlight, held, "the window for bars 700 and 701 is the one in the worker");
      const callsBefore = await t.calls();
      await t.clearLive();
      await page.press("ArrowRight");
      await page.waitFor(`(() => { const g = window.__ttMeasure.gate(); return g.waiting === true && g.waitingKind === "window"; })()`, { label: "a window in the waiting slot", timeout: 4000 });
      const queued = await gateNow();
      same(queued.inFlight, held, "the held request still occupies the worker");
      same(queued.waitingKind, "window", "the waiting slot holds a window");
      same(await t.calls(), callsBefore, "nothing was sent: the worker is occupied");
      same((await focusLines()).at(-1), setup.first, "the focus stays while the move waits");
      const lines = (await focusLines()).length;
      await waitReleased(held);
      await page.waitFor(`document.querySelector('[data-testid="inspector-focus-line"]').textContent === ${JSON.stringify(completed)}`, { label: "the queued move to complete", timeout: 10000 });
      await sleep(250);
      same((await focusLines()).length, lines + 1, "the focus line is announced once");
      same(await t.calls(), callsBefore + 1, "exactly the queued window went out after the release");
      same(await injected(), 2, "the queued window consumed no arm");
      same(await t.frame(), "53568000", "the selection is unchanged");
      const { completed: done } = await moves();
      same(done.length, 1, "one tt:move-completed");
      same(page.console.length, 0, `console: ${JSON.stringify(page.console)}`);
      noteStage("IJ3", "planned and queued (the waiting slot behind a held running window: gate().waiting is true, waitingKind window), then sent and answered");
      return `with request ${held} held in the worker, Right waited in the waiting slot (waiting true, kind window, nothing sent); after the release the queued window went out (one more call) and the same press completed onto frame 53,760,000, announced once; the queued window consumed no arm`;
    });

    // The cancellation matrix (scenarios 15, 16 and 44, A1) at each stage the injection can hold a window in. A window for bar 561
    // is held; a newer action invalidates the pending move; after the held request is released and settled the late answer has
    // moved nothing: not the focus, not the view, not the selection, and nothing is announced.
    const lateRun = async (stage, [what, act]) => {
      const setup = await pendingSetup();
      await t.clearLive();
      let id;
      if (stage === "running") {
        await arm("delayWindows(1800)");
        await page.press("ArrowRight");
        id = await waitHeld("deliver");
        same((await gateNow()).inFlight, id, `${what}: held, running`);
      } else if (stage === "received") {
        await arm("holdApplied(1800)");
        await page.press("ArrowRight");
        id = await waitHeld("apply");
        const gate = await gateNow();
        expect(gate.receivedUnapplied.includes(id) && gate.inFlight !== id, `${what}: held, received but not applied: ${JSON.stringify(gate)}`);
      } else {
        await arm("delayWindows(2200)");
        await page.evaluate(`window.__ttMeasure.setView(${699 * BAR}, ${2 * BAR})`);
        id = await waitHeld("deliver");
        await page.press("ArrowRight");
        await page.waitFor(`window.__ttMeasure.gate().waiting === true`, { label: `${what}: the window in the waiting slot`, timeout: 4000 });
      }
      const waiting = (await moves()).started.length;
      same(waiting, 1, `${what}: the press left a move waiting`);
      await act();
      await sleep(300);
      const linesAfterAction = await focusLines();
      const viewAfterAction = await exactView();
      const focusAfterAction = await t.text("inspector-focus-line");
      await t.clearLive();
      await waitReleased(id);
      await sleep(900);
      await t.settled();
      same(JSON.stringify(await focusLines()), JSON.stringify(linesAfterAction), `${what}: the focus line after the late answer`);
      same(await t.text("inspector-focus-line"), focusAfterAction, `${what}: the focus`);
      viewIs(await exactView(), viewAfterAction.origin, viewAfterAction.span, `${what}: the late answer moved no view`);
      same(await t.frame(), "53568000", `${what}: the selection`);
      expect(!focusAfterAction.includes("53,760,000"), `${what}: the move did not complete (${focusAfterAction})`);
      same((await moves()).completed.length, 0, `${what}: no tt:move-completed`);
      same((await t.live()).filter((line) => /^(1\/2 beat row\.|Keyboard focus|Selection)/.test(line.text)).length, 0, `${what}: nothing was announced by the late answer`);
      const gate = await gateNow();
      expect(!gate.receivedUnapplied.includes(id) && gate.inFlight !== id, `${what}: the held request is finished: ${JSON.stringify(gate)}`);
      same((await marksFor("tt:response-received", id)).length, 1, `${what}: the late answer did arrive`);
      same(page.console.length, 0, `${what}: console ${JSON.stringify(page.console)}`);
      return `${what}: focus "${focusAfterAction.replace("Keyboard focus: ", "")}", view [${viewAfterAction.origin}, ${viewAfterAction.origin + viewAfterAction.span}) unchanged by the late answer of request ${id}`;
    };
    for (const [id, stage, words, noteText] of [
      ["IJ4a", "running", "RUNNING (delayWindows)", "running (delayWindows: in flight, no tt:response-received at the time of the action)"],
      ["IJ4b", "received", "RECEIVED-BUT-UNAPPLIED (holdApplied)", "received-but-unapplied (holdApplied: in receivedUnapplied, not in flight, at the time of the action)"],
      ["IJ4c", "queued", "QUEUED in the waiting slot (a held window ahead of it)", "queued (the move's window waited in the waiting slot behind a held running window at the time of the action)"],
    ]) {
      await check(id, `Scenarios 15, 16 and 44 (FD N3, A1), stage ${words}: a pending move that waits for bar 561 is invalidated by a newer key (Left), a blur (Tab), a wheel turn, a drag, a click or a drag on the scrollbar, Zoom in, Zoom out or Fit range; after the held request is released the late answer moves neither focus, nor view, nor selection, writes nothing to the focus line, announces nothing, and there is no tt:move-completed (the move shows tt:move-started waiting)`, "CDP, real key, wheel and mouse events; the measurement build's injection, marks, gate() and view (read only)", async () => {
        const seen = [];
        for (const action of cancellations) seen.push(await lateRun(stage, action));
        noteStage(id, noteText);
        return seen.join("; ");
      });
    }

    await check("IJ5", "Scenarios 19 and 19g with failNextWindow: the window for bar 561 is answered with the real engine's refusal (one fixed refused request through the real worker): U5's alert \"Ticks could not be loaded\" once, the move is dropped, focus and selection unchanged, N7 adds nothing; the bars say so; a later Right on the same tick announces \"1/2 beat row. Ticks could not be loaded for these bars.\" once and a repeat says nothing; only that request failed (no latch, no console line); the failed window is not sent again; the next window, a different one, loads", "CDP, real key events; the measurement build's injection and marks; the requests the page sent", async () => {
      const setup = await pendingSetup();
      await arm("failNextWindow()");
      same(await injected(), 1, "count() after the arm");
      await t.clearLive();
      await page.press("ArrowRight");
      await page.waitFor(`document.querySelectorAll('[data-testid="error-text"]').length > 0`, { label: "U5's alert of the refused window", timeout: 8000 });
      await sleep(400);
      same(await injected(), 2, "the refused request consumed the arm");
      const requests = await t.requests();
      const refused = requests.at(-1);
      same(`${refused.tempo.value}/${refused.version}`, "0000000120/0.1", "the request the real worker was asked is the fixed refused fixture");
      same(await t.calls(), setup.calls + 1, "one request for the window");
      const alerts = await t.alerts();
      same(alerts.filter((line) => line.startsWith("Ticks could not be loaded. The ticks already shown stay.")).length, 1, `the alert, once: ${JSON.stringify(alerts)}`);
      expect(!alerts.some((line) => line.startsWith("The engine failed")), `nothing latched: ${JSON.stringify(alerts)}`);
      same(await t.text("inspector-focus-line"), setup.first, "scenario 19: the focus is unchanged");
      same(await t.frame(), "53568000", "scenario 19: the selection is unchanged");
      same((await t.live()).filter((line) => line.text.startsWith("1/2 beat row.")).length, 0, "scenario 19: N7 adds nothing, the alert carried the cause");
      const { started, completed: done } = await moves();
      same(started.length, 1, "the press left a move waiting");
      same(done.length, 0, "the dropped move has no tt:move-completed");
      const gate = await gateNow();
      same(gate.inFlight, null, "the refused request is finished");
      same(gate.receivedUnapplied.length, 0, "nothing is left received and not applied");
      same(page.console.length, 0, `console: ${JSON.stringify(page.console)}`);
      same(await t.rowDescription(2), "Ticks could not be loaded for these bars.", "the bars of the failed window say so");
      // Scenario 19g, later: the same tick is blocked by a LoadFailed bar.
      await t.clearLive();
      const callsAfter = await t.calls();
      await page.press("ArrowRight");
      await sleep(300);
      same(JSON.stringify((await t.live()).filter((line) => line.text.startsWith("1/2 beat row."))), JSON.stringify([{ role: "status", text: "1/2 beat row. Ticks could not be loaded for these bars." }]), "scenario 19g: the reason, once");
      await page.press("ArrowRight");
      await page.press("ArrowRight");
      await sleep(300);
      same((await t.live()).filter((line) => line.text.startsWith("1/2 beat row.")).length, 1, "scenario 19g: a repeat says nothing");
      same(await t.calls(), callsAfter, "the failed window is not sent again");
      same(await t.text("inspector-focus-line"), setup.first, "the focus never moved");
      // Non-latching: a different window loads; the failed key stays failed.
      await t.setView(699 * BAR, 2 * BAR);
      same(await t.calls(), callsAfter + 1, "a different window is sent");
      same(await t.rowDescription(2), "", "its bars show ticks: the next valid window loaded");
      same(await injected(), 2, "the arm was one-shot");
      const sent = await t.calls();
      await t.setView(53571840, 2 * BAR); // the view whose window failed
      same(await t.calls(), sent, "the failed window is still not sent again");
      same(await t.rowDescription(2), "Ticks could not be loaded for these bars.", "the failed window's bars still say so");
      same((await t.alerts()).some((line) => line.startsWith("The engine failed")), false, "no latch");
      same(page.console.length, 0, `console after the whole run: ${JSON.stringify(page.console)}`);
      noteStage("IJ5", "running (the request was sent to the real worker and answered with the engine's refusal: a failed answer, never a trap)");
      return `the refused fixture (tempo 0000000120) went through the real worker as the window's outcome: U5's alert once, the move dropped with the focus and selection unchanged and no N7 line; a later Right announced "1/2 beat row. Ticks could not be loaded for these bars." once, two more said nothing, nothing was re-sent; the window for bars 700 and 701 then loaded, the failed view still showed the failure and sent nothing; no latch, console empty`;
    });

    await check("IJ6", "Scenario 19h(c) on the page: a window failure OLDER than the move does not suppress N7. The window for bar 561 fails (alert raised), the view is panned away, then Right on the same tick starts a move whose reveal brings the failed bar back into the plan: it is dropped at once and the N7 line is announced once (the failure is not newer than the move); the focus line is unchanged; this is the one accepted view change of a blocked press (the view reveals bar 561)", "CDP, real key events; the measurement build's injection and view (read only)", async () => {
      const setup = await pendingSetup();
      await arm("failNextWindow()");
      await page.press("ArrowRight");
      await page.waitFor(`document.querySelectorAll('[data-testid="error-text"]').length > 0`, { label: "U5's alert", timeout: 8000 });
      await sleep(300);
      // Panned to the LEFT of bar 561, so the reveal is again the minimal pan to the right band edge: the same view as the first
      // move's reveal, hence the same wanted window, the one that failed. (Panned to the right the reveal is the left band edge, a
      // different view whose window key differs: that window loads and the move completes; the failure is per window request.)
      await t.setView(99 * BAR, 2 * BAR);
      await t.settled();
      await t.clearLive();
      const calls = await t.calls();
      await page.press("ArrowRight");
      await sleep(500);
      await t.settled();
      const said = (await t.live()).filter((line) => line.text.startsWith("1/2 beat row."));
      same(JSON.stringify(said), JSON.stringify([{ role: "status", text: "1/2 beat row. Ticks could not be loaded for these bars." }]), "the older failure did not suppress: the reason, once");
      same(await t.text("inspector-focus-line"), setup.first, "the focus line is unchanged");
      same(await t.frame(), "53568000", "the selection is unchanged");
      same(await t.calls(), calls, "the failed window was not sent again");
      const view = await exactView();
      viewIs(view, 53760000 - 2 * BAR + margin(view), 2 * BAR, "the reveal of bar 561 (the accepted view change)");
      same((await moves()).completed.length, 0, "no tt:move-completed");
      same(page.console.length, 0, `console: ${JSON.stringify(page.console)}`);
      noteStage("IJ6", "planned then dropped at once (the failed bar re-entered the plan by the reveal; no request outstanding)");
      return `after the refusal the view was panned to bars 100 and 101; Right on the same tick revealed bar 561 [${view.origin}, ${view.origin + view.span}), found it LoadFailed, dropped the move and announced "${said[0].text}" once (the earlier failure was not newer than the move); nothing was sent`;
    });

    await check("IJ7", "Plain-window eligibility with a SELECTED tick and the count arithmetic: a row fetch (Add 7), the selected tick's pin fetch (a window request of the pinned bar) and a membership query each leave an armed delayWindows untouched (count() stays at the arm, no tt:inject-held, the request is not delayed); the first PLAIN window consumes it; clear() disarms but never resets count()", "CDP, real mouse clicks; the requests the page sent; the measurement build's injection and marks", async () => {
      await t.open(measured.url);
      await t.setField("settings-bars-input", "1000");
      await t.updateGrid();
      await t.settled();
      same(await injected(), 0, "count() on a fresh page");
      await t.setView(0, 2 * BAR); // bars 1 and 2 are held: nothing is asked for, so nothing consumes the arm below
      await arm("delayWindows(1500)");
      same(await injected(), 1, "one arm");
      // A row fetch: Add 7 (1/7 is eligible at a two-bar view and in no tile).
      await t.addRow("7");
      await page.waitFor(`document.querySelectorAll('[data-testid$="-remove-button"]').length === 6`, { label: "the row committed", timeout: 10000 });
      await t.settled();
      let requests = await t.requests();
      expect(requests.at(-1).divisions.includes(7), `the row fetch was sent: ${JSON.stringify(requests.at(-1).divisions)}`);
      same((await markList("tt:inject-held")).length, 0, "the row fetch was not held");
      same(await injected(), 1, "a row fetch consumed nothing");
      // The pin fetch: select a tick (the pinned bar's tile is fetched as a window request) and a membership query (1/2490 dense).
      await t.setView(0, 24000);
      await t.addRow("2490");
      await t.settled();
      await t.clickTick("1/2", 12000);
      same(await t.frame(), "12000", "frame 12,000 selected");
      await sleep(400);
      await t.settled();
      requests = await t.requests();
      const pin = requests.find((request, index) => index > 0 && request.divisions.length >= 5 && request.startBar === 1 && request.barCount === 1);
      expect(pin !== undefined, `the pinned tile's request (bar 1, every row that fits): ${JSON.stringify(requests.map((request) => [request.startBar, request.barCount, request.divisions]))}`);
      const member = requests.filter((request) => request.divisions.length === 1 && request.divisions[0] === 2490);
      same(member.length, 1, "one membership query for 1/2490");
      same((await markList("tt:inject-held")).length, 0, "neither the pin fetch nor the membership query was held");
      same(await injected(), 1, "a pin fetch and a membership query consumed nothing");
      const pinned = await page.evaluate("window.__ttMeasure.memory()");
      same(pinned.pinned, true, "the pin fetch completed normally (the pinned tile is held)");
      // The first plain window consumes the arm.
      await t.clearLive();
      await page.evaluate(`window.__ttMeasure.setView(${499 * BAR}, ${2 * BAR})`);
      const id = await waitHeld("deliver");
      same((await gateNow()).inFlightKind, "window", "the consumed request is a window");
      same(await injected(), 2, "the plain window consumed the arm");
      await waitReleased(id);
      await t.settled();
      same((await markList("tt:inject-held")).length, 1, "one hold in all");
      // clear() disarms and never resets count().
      await arm("failNextWindow()");
      same(await injected(), 3, "a new arm");
      await page.evaluate("window.__ttInject.clear()");
      same(await injected(), 3, "clear() keeps count()");
      const sent = await t.calls();
      await t.setView(699 * BAR, 2 * BAR);
      same(await t.calls(), sent + 1, "a plain window after clear() is sent normally");
      same(await injected(), 3, "a cleared arm is not consumed");
      same(await t.rowDescription(2), "", "and loads");
      same(page.console.length, 0, `console: ${JSON.stringify(page.console)}`);
      noteStage("IJ7", "n/a (eligibility: row, pin and membership requests ran unheld; the plain window was held while running)");
      return `with delayWindows armed (count 1): the row fetch for 1/7, the pin fetch (bar 1, six rows) and the membership query for 1/2490 all ran unheld and count() stayed 1; the first plain window (request ${id}) was held and count() became 2; a new arm made 3, clear() left 3 and the next window went out unharmed`;
    });

    await check("IJ8", "Scenarios 48 and 49 with the injection, stage RUNNING: (48) a status stop at the edge of the loaded window: the 1/2 row at the view [11,421,000, 11,421,164) in bar 119 (held, no tick in view), Right: Beyond bar 120, the reveal puts frame 11,424,000 at the right margin ([11,423,839.28, 11,424,003.28)), bar 120's window is the held request, nothing is announced while it waits, and after the release the move completes onto that tick; (49) a status stop whose origin lies in an unheld bar (view bar 701, its window held): the reveal is the origin point (the view does not move), the move waits silently and completes onto the first tick after the anchor", "CDP, real key events; the measurement build's injection, marks, gate() and view (read only)", async () => {
      // Scenario 48.
      await t.open(measured.url);
      await t.setField("settings-bars-input", "1000");
      await t.updateGrid();
      await t.settled();
      await page.evaluate(RECORD_FOCUS_LINE);
      const origin48 = 119 * BAR - 3000; // bar 119 ends at 11,424,000; no row has a tick in [11,421,000, 11,421,164)
      const calls48 = await t.calls();
      await t.setView(origin48, 164);
      same(await t.calls(), calls48, "bar 119 is held: the view asks for nothing");
      await skipToTimeline();
      const status = (await focusLines()).at(-1);
      same(status, STATUS_TEXT(2), "the 1/2 row's status stop (no tick of any row is in view)");
      const view = await exactView();
      viewIs(view, origin48, 164, "the view before Right");
      await arm("delayWindows(2200)");
      await t.clearLive();
      await page.press("ArrowRight");
      const id = await waitHeld("deliver");
      same((await gateNow()).inFlight, id, "bar 120's window is the held request");
      const revealed = await exactView();
      viewIs(revealed, 119 * BAR - 164 + margin(revealed), 164, "scenario 48: frame 11,424,000 revealed at the right margin");
      same((await focusLines()).at(-1), status, "the focus stays on the status stop while it waits");
      // U5's own "Loading ticks for bars ..." status is announced; the move announces nothing (no blocked-move line, no focus line).
      same((await t.live()).filter((line) => /^(1\/2 beat row\.|Keyboard focus)/.test(line.text)).length, 0, "nothing of the move is announced while it waits");
      await waitReleased(id);
      const completed48 = "Keyboard focus: 1/2 beat tick, frame 11,424,000 (press Enter to select it)";
      await page.waitFor(`document.querySelector('[data-testid="inspector-focus-line"]').textContent === ${JSON.stringify(completed48)}`, { label: "the move to complete", timeout: 8000 });
      viewIs(await exactView(), revealed.origin, 164, "scenario 48: no further pan (already at the right margin)");
      same((await moves()).completed.length, 1, "one tt:move-completed");
      same((await moves()).completed[0].retargets, 0, "retargets");
      // Scenario 49.
      await t.open(measured.url);
      await t.setField("settings-bars-input", "1000");
      await t.updateGrid();
      await t.settled();
      await page.evaluate(RECORD_FOCUS_LINE);
      const origin49 = 700 * BAR + 80000;
      await arm("delayWindows(2600)");
      const calls49 = await t.calls();
      await page.evaluate(`window.__ttMeasure.setView(${origin49}, 164)`);
      const id49 = await waitHeld("deliver");
      same(await t.calls(), calls49 + 1, "the window for bar 701 was asked for by the view");
      await skipToTimeline();
      const status49 = (await focusLines()).at(-1);
      expect(status49.startsWith("Keyboard focus: 1/2 beat row. "), `the first row's status stop: ${status49}`);
      await t.clearLive();
      await page.press("ArrowRight");
      await sleep(300);
      viewIs(await exactView(), origin49, 164, "scenario 49: the reveal is the origin point inside the band: the view does not move");
      same((await gateNow()).inFlight, id49, "the move waits for the held window (running)");
      same((await focusLines()).at(-1), status49, "the focus stays");
      same((await t.live()).filter((line) => /^(1\/2 beat row\.|Keyboard focus)/.test(line.text)).length, 0, "nothing of the move is announced while it waits");
      same(await t.calls(), calls49 + 1, "no further request");
      await waitReleased(id49);
      await page.waitFor(`document.querySelector('[data-testid="inspector-focus-line"]').textContent === "Keyboard focus: 1/2 beat tick, frame 67,284,000 (press Enter to select it)"`, { label: "the move to complete", timeout: 8000 });
      const done49 = await exactView();
      viewIs(done49, 67284000 - 164 + margin(done49), 164, "scenario 49: the tick at the right margin");
      same((await moves()).completed[0].retargets, 0, "retargets (bar 701 holds the tick: no re-target)");
      same(page.console.length, 0, `console: ${JSON.stringify(page.console)}`);
      noteStage("IJ8", "running (the held window was the request the move waited on: planned by the reveal in 48, by the view in 49)");
      return `48: the status stop at [${origin48}, ${origin48 + 164}) waited for bar 120 (revealed [${revealed.origin}, ${revealed.origin + 164})), announced nothing and completed onto frame 11,424,000; 49: the status stop at bar 701 waited with the view unmoved and completed onto frame 67,284,000`;
    });

    await check("IJ9", "Scenario 52, the range edge (both directions) and the silent no-ops on the page: Right at the last tick of a 1,000-bar range is RangeEnd (the focus stays, nothing is announced, no request, tt:move-started waiting false); Left at the first tick is the same; with the injection armed the no-op consumed nothing", "CDP, real key events (held Right); the measurement build's view and marks", async () => {
      await t.open(measured.url);
      await t.setField("settings-bars-input", "1000");
      await t.updateGrid();
      await t.settled();
      await t.setView(998 * BAR, 2 * BAR); // bars 999 and 1000; the last window (bars 882 to 1000) is wanted
      await t.settled();
      await page.evaluate(RECORD_FOCUS_LINE);
      await skipToTimeline();
      await page.hold("ArrowRight", 17); // 8 ticks a bar: far more than needed to reach the last 1/2 tick
      await sleep(400);
      const last = await t.text("inspector-focus-line");
      same(last, "Keyboard focus: 1/2 beat tick, frame 95,988,000 (press Enter to select it)", "the last 1/2 tick of the range");
      await arm("delayWindows(1000)");
      await t.clearLive();
      const calls = await t.calls();
      const view = await t.mview();
      const startedBefore = (await markList("tt:move-started")).length;
      await page.press("ArrowRight");
      await sleep(300);
      same(await t.text("inspector-focus-line"), last, "RangeEnd: the focus stays");
      same((await t.live()).length, 0, "RangeEnd: nothing is announced");
      same(await t.calls(), calls, "RangeEnd: no request");
      same(JSON.stringify(await t.mview()), JSON.stringify(view), "RangeEnd: the view does not move");
      const started = (await markList("tt:move-started")).slice(startedBefore);
      same(started.length, 1, "the press finished");
      same(started[0].waiting, false, "RangeEnd leaves no move waiting");
      same(await injected(), 1, "the no-op consumed no arm");
      await page.evaluate("window.__ttInject.clear()");
      // Left at the first tick of the range (a fresh page: a stored focus would be revealed by the keyboard entry).
      await t.open(measured.url);
      await t.setField("settings-bars-input", "1000");
      await t.updateGrid();
      await t.settled();
      await t.setView(0, 2 * BAR);
      await t.settled();
      await page.evaluate(RECORD_FOCUS_LINE);
      await skipToTimeline();
      await sleep(200);
      same(await t.text("inspector-focus-line"), "Keyboard focus: 1/2 beat tick, frame 0 (press Enter to select it)", "the first tick of the range");
      await t.clearLive();
      const callsLeft = await t.calls();
      await page.press("ArrowLeft");
      await sleep(300);
      same(await t.text("inspector-focus-line"), "Keyboard focus: 1/2 beat tick, frame 0 (press Enter to select it)", "RangeEnd (Left): the focus stays");
      same((await t.live()).length, 0, "RangeEnd (Left): nothing is announced");
      same(await t.calls(), callsLeft, "RangeEnd (Left): no request");
      same(page.console.length, 0, `console: ${JSON.stringify(page.console)}`);
      noteStage("IJ9", "n/a (no request: a range-edge press ends at once and leaves the armed delay unconsumed)");
      return `Right at frame 95,988,000 (the last 1/2 tick of bar 1,000) and Left at frame 0 were silent no-ops: the focus line did not change, nothing was announced or sent, the view stayed, tt:move-started said waiting false, and the armed delay was not consumed`;
    });

    // ---- Step 14: page structure and the settings form ----------------------
    await check("P1", "Page structure (Step 14; NFR6.1, NFR6.3, NFR6.4): the skip link is the first Tab stop and moves focus to the timeline (K3); header and main landmarks; h1 and h2 headings; one status region and one alert region; every control has a data-testid", "CDP, DOM inspection and real key events", async () => {
      await t.open(base);
      const info = await page.evaluate(`({
        landmarks: { header: document.querySelectorAll("header").length, main: document.querySelectorAll("main").length },
        headings: [...document.querySelectorAll("h1,h2,h3")].map((h) => h.tagName + " " + h.textContent),
        statusRegions: document.querySelectorAll("[role=status]").length,
        alertRegions: document.querySelectorAll("[role=alert]").length,
        liveRegions: [...document.querySelectorAll("[aria-live]")].map((e) => e.getAttribute("data-testid")),
        withoutTestId: [...document.querySelectorAll("a[href], button, input, select, canvas")].filter((e) => !e.getAttribute("data-testid")).length,
        canvas: (() => { const c = ${q("timeline-canvas")}; return { tabindex: c.getAttribute("tabindex"), label: c.getAttribute("aria-label"), describedby: c.getAttribute("aria-describedby"), inLive: c.closest("[aria-live], [role=status], [role=alert]") !== null }; })(),
        addLabel: ${q("add-row-input")}.closest("label").textContent.trim(),
        instructionsText: document.getElementById("timeline-instructions")?.textContent ?? "",
        removeNames: [...document.querySelectorAll('[data-testid$="-remove-button"]')].map((b) => b.getAttribute("aria-label")),
      })`);
      same(info.landmarks.header, 1, "header landmarks");
      same(info.landmarks.main, 1, "main landmarks");
      same(JSON.stringify(info.headings), JSON.stringify(["H1 TimeTravel", "H2 Timeline settings", "H2 Timeline", "H2 Selected tick"]), "headings");
      same(info.statusRegions, 1, "status regions");
      same(info.alertRegions, 1, "alert regions");
      same(JSON.stringify(info.liveRegions), JSON.stringify(["inspector-focus-line"]), "other live regions (the inspector's focus line only, M3)");
      same(info.withoutTestId, 0, "controls without a data-testid");
      same(info.canvas.tabindex, "0", "the timeline is one Tab stop");
      expect(info.canvas.label === "Timeline", `canvas name: ${info.canvas.label}`);
      same(info.canvas.describedby, "timeline-instructions", "canvas description");
      same(info.instructionsText.length > 40, true, "the instructions element has text");
      // The text names the keys of Bolt 6 (FD "Work outside the code"): one native test pins the whole text, this
      // check pins what a person reads on the real page.
      for (const part of ["Left, Right, Up or Down", "unavailable spans, which are stops too", "Enter to select", "plus or minus", "0 to fit the whole range", "Shift with Left or Right to pan", "Home or End"]) {
        expect(info.instructionsText.includes(part), `the instructions text names "${part}": ${info.instructionsText}`);
      }
      same(info.canvas.inLive, false, "the canvas is not a live region");
      same(info.addLabel, "Add row 1/", "the Add field's label");
      same(info.removeNames[3], "Remove 1/5 beat row", "a Remove button's accessible name");
      await page.press("Tab");
      same(await t.active(), "skip-link", "the first Tab stop");
      await page.press("Enter");
      await sleep(60);
      same(await t.active(), "timeline-canvas", "focus after the skip link is used (K3: the timeline)");
      return `one header, one main; headings ${info.headings.join(" | ")}; one role=status and one role=alert region (the only other live region is the inspector's focus line); every a, button, input, select and canvas has a data-testid; the canvas is one Tab stop, named "${info.canvas.label.slice(0, 40)}...", not live; Add label "${info.addLabel}"; Remove names ${info.removeNames.join(", ")}; the first Tab stop is the skip link and Enter on it moves focus to the timeline (K3)`;
    });

    await check("P2", "AC7.1.3, S5, scenario 14: keyboard only. The Tab order, then Start bar 2 and Bars to show 1 give bar 2 (frame 96,000 is its first tick)", "CDP, real key events only (Tab, typing, Enter)", async () => {
      await t.open(base);
      const order = [];
      for (let stop = 0; stop < 20; stop += 1) {
        await page.press("Tab");
        order.push(await t.active());
      }
      const wanted = ["skip-link", "settings-tempo-input", "settings-counts-select", "settings-meter-select", "settings-grouping-select", "settings-sample-rate-input", "settings-start-bar-input", "settings-bars-input", "update-grid-button", "zoom-in-button", "zoom-out-button", "fit-range-button", "add-row-input", "add-row-button", "row-2-remove-button", "row-3-remove-button", "row-4-remove-button", "row-5-remove-button", "row-6-remove-button", "timeline-canvas"];
      same(order.join(" > "), wanted.join(" > "), "the Tab order");
      await page.press("Tab");
      expect((await t.active()) !== "timeline-canvas", "no keyboard trap: another Tab leaves the timeline");
      // Scenario 14 with the keyboard alone, on a fresh page.
      await t.open(base);
      for (let stop = 0; stop < 7; stop += 1) await page.press("Tab"); // ... Sample rate, Start bar
      same(await t.active(), "settings-start-bar-input", "Tab stop 7");
      await page.type("2");
      await page.press("Tab");
      same(await t.active(), "settings-bars-input", "Tab stop 8");
      await page.type("1");
      await page.press("Tab");
      same(await t.active(), "update-grid-button", "Tab stop 9");
      await page.press("Enter");
      await page.waitFor(`${q("status-line")}.textContent === "Grid updated."`, { label: "Grid updated. by keyboard" });
      const request = JSON.parse((await page.evaluate("window.__calls"))[0]);
      same(`${request.startBar}/${request.barCount}`, "2/1", "the request's start bar and bar count");
      for (let stop = 0; stop < 11; stop += 1) await page.press("Tab"); // zoom in ... the timeline
      same(await t.active(), "timeline-canvas", "the Tab stop after the Remove buttons");
      await sleep(60);
      const landed = await t.text("inspector-focus-line");
      expect(landed.includes("1/2 beat tick, frame 96,000"), `focus line on arriving: ${landed}`);
      await page.press("Enter");
      same(await t.frame(), "96000", "frame of the first tick after Enter");
      const position = await t.text("inspector-position");
      expect(position.startsWith("Bar 2, beat 1"), `position: ${position}`);
      return `Tab order ${order.join(" > ")}; one more Tab leaves the timeline; keyboard only: Start bar 2 and Bars to show 1 sent startBar ${request.startBar}, barCount ${request.barCount}; the first tick of the grid is frame 96,000 ("${position}")`;
    });

    await check("S15", "Scenarios 15, 18 and S1 to S3b: each rule's message, focus on the first invalid field with its Problem: marker, nothing sent", "CDP, real events", async () => {
      await t.open(base);
      const fieldIds = { bars: "settings-bars-input", start: "settings-start-bar-input", rate: "settings-sample-rate-input" };
      const seen = [];
      const refused = async (label, fields, expectedText, focusId) => {
        for (const [id, value] of Object.entries(fields)) await t.setField(fieldIds[id], value);
        const callsBefore = await t.calls();
        await page.click("update-grid-button");
        await page.waitFor(`document.querySelectorAll('[data-testid="error-text"]').length > 0`, { label: `the ${label} message` });
        same(JSON.stringify(await t.alerts()), JSON.stringify([expectedText]), `${label}: the alert`);
        same(await t.active(), focusId, `${label}: the focused field`);
        same(await t.calls(), callsBefore, `${label}: engine calls`);
        const marked = await page.evaluate(`[...document.querySelectorAll("[data-testid$='-problem']")].map((e) => e.getAttribute("data-testid"))`);
        same(JSON.stringify(marked), JSON.stringify([`${focusId}-problem`]), `${label}: the Problem: marker`);
        same(await page.evaluate(`${q(focusId)}.getAttribute("aria-invalid")`), "true", `${label}: aria-invalid`);
        same(await page.evaluate(`${q(focusId)}.getAttribute("aria-describedby")`), "alert-area", `${label}: the field points at the alert region`);
        same(await t.text("status-line"), "", `${label}: nothing in the status region`);
        seen.push(`${label} -> "${expectedText}" (focus on ${focusId})`);
      };
      await refused("Bars to show 0", { bars: "0" }, "Bars to show needs a whole number of 1 or more.", fieldIds.bars);
      await refused("Bars to show 1001", { bars: "1001" }, "Bars to show can be at most 1,000.", fieldIds.bars);
      await refused("Start bar 0", { bars: "2", start: "0" }, "Start bar needs a whole number of 1 or more.", fieldIds.start);
      await refused("Start bar 1000001", { start: "1000001" }, "Start bar can be at most 1,000,000.", fieldIds.start);
      await refused("Start bar 1000000 and Bars to show 5 (scenario 18, S3b)", { start: "1000000", bars: "5" }, "This viewer shows bars up to 1,000,000. Lower Bars to show or Start bar.", fieldIds.bars);
      await refused("Sample rate abc", { start: "1", bars: "2", rate: "abc" }, "Settings problem. Sample rate must be a whole number, written with digits only.", fieldIds.rate);
      // S1: the first invalid field in the order of the bar wins.
      await refused("Sample rate abc and Bars 0 together", { bars: "0" }, "Settings problem. Sample rate must be a whole number, written with digits only.", fieldIds.rate);
      // Valid again: the last permitted range at bar 1,000,000 is accepted and the markers go.
      await t.setField(fieldIds.rate, "48000");
      await t.setField(fieldIds.start, "1000000");
      await t.setField(fieldIds.bars, "1");
      await page.click("update-grid-button");
      await page.waitFor(`${q("status-line")}.textContent === "Grid updated."`, { label: "the accepted last-bar range" });
      same((await t.alerts()).length, 0, "alerts after a valid update");
      same(await page.evaluate(`document.querySelectorAll("[data-testid$='-problem']").length`), 0, "Problem: markers after a valid update");
      same(await page.evaluate(`document.querySelectorAll("[aria-invalid]").length`), 0, "aria-invalid after a valid update");
      same(page.console.length, 0, "console entries");
      return `${seen.join("; ")}; then Start bar 1,000,000 with Bars to show 1 was accepted ("Grid updated.") and the markers were gone`;
    });

    await check("M1", "M1: each message is announced once: the status and alert regions add one element per line, a repeated line is a new element, no line is added twice", "CDP; a MutationObserver on the two regions", async () => {
      await t.open(base);
      await t.clearLive();
      await t.updateGrid();
      const first = await t.live();
      same(JSON.stringify(first), JSON.stringify([{ role: "status", text: "Updating grid." }, { role: "status", text: "Grid updated." }]), "an Update that succeeds");
      await t.clearLive();
      await t.setField("settings-bars-input", "0");
      await page.click("update-grid-button");
      await page.click("update-grid-button");
      const repeated = await t.live();
      same(JSON.stringify(repeated), JSON.stringify([{ role: "alert", text: "! Bars to show needs a whole number of 1 or more." }, { role: "alert", text: "! Bars to show needs a whole number of 1 or more." }]), "the same refusal twice is two announcements, one per press");
      await t.setField("settings-bars-input", "2");
      await t.clearLive();
      await t.setField("settings-tempo-input", "abc");
      await page.click("update-grid-button");
      await page.waitFor(`document.querySelectorAll('[data-testid="error-text"]').length > 0`, { label: "the engine error" });
      await sleep(150);
      const failed = await t.live();
      same(failed.length, 2, `lines announced for a failed update: ${JSON.stringify(failed)}`);
      same(failed[0].text, "Updating grid. The previous result stays shown.", "the status line");
      expect(failed[1].role === "alert" && failed[1].text.startsWith("! Tempo must be written as digits") && failed[1].text.endsWith("(invalid-field)"), `the alert line: ${failed[1]?.text}`);
      return `Update: "Updating grid." then "Grid updated." (2 lines); the same refusal twice: 2 alert elements; a failed update: the status line and one alert line (the engine's message, then its code), nothing twice`;
    });

    // ---- Step 15: rows --------------------------------------------------------
    await check("R1", "Scenario 6 (R1): the Add refusals each give their text and leave the rows; 7 is added, 7 again is refused; at 12 rows the next is refused; before a grid nothing is sent", "CDP, real events; the Add field and the Add button, and Enter in the field", async () => {
      await t.open(base);
      const NOT_A_NUMBER = "That row was not added. Enter a whole number of 1 or more.";
      const refusals = [["0", NOT_A_NUMBER], ["-1", NOT_A_NUMBER], ["1.5", NOT_A_NUMBER], ["x", NOT_A_NUMBER], ["1000001", "That row was not added. The largest division is 1,000,000."]];
      for (const [typed, text] of refusals) {
        await t.addRow(typed);
        same(JSON.stringify(await t.alerts()), JSON.stringify([text]), `Add "${typed}"`);
        same((await t.rowDivisions()).length, 5, `rows after Add "${typed}"`);
        same(await page.evaluate(`${q("add-row-input")}.value`), typed, `the field keeps "${typed}" so it can be corrected`);
      }
      same(await t.active(), "add-row-button", "focus stays on the control that was used (R2)");
      await t.addRow("7");
      same(JSON.stringify(await t.rowDivisions()), JSON.stringify([2, 3, 4, 5, 6, 7]), "rows after Add 7");
      same((await t.alerts()).length, 0, "alerts after an accepted Add");
      same(await page.evaluate(`${q("add-row-input")}.value`), "", "the field is cleared after an accepted Add");
      await t.addRow("7");
      same(JSON.stringify(await t.alerts()), JSON.stringify(["Row 1/7 beat is already shown."]), "Add 7 again");
      same(await t.calls(), 0, "engine calls before the first grid");
      same(await t.canvasHeight(), 56 + 6 * 36 + 16, "canvas height with 6 rows");
      // Enter in the field submits the Add form.
      await page.evaluate(`(() => { const e = ${q("add-row-input")}; e.focus(); e.select(); })()`);
      await page.type("8");
      await page.press("Enter");
      await sleep(60);
      same(JSON.stringify(await t.rowDivisions()), JSON.stringify([2, 3, 4, 5, 6, 7, 8]), "rows after Enter in the Add field");
      for (const division of [9, 10, 11, 12]) await t.addRow(String(division));
      same((await t.rowDivisions()).length, 11, "rows");
      await t.addRow("13");
      same((await t.rowDivisions()).length, 12, "twelve rows");
      same(await t.canvasHeight(), 56 + 12 * 36 + 16, "canvas height with 12 rows");
      await t.addRow("14");
      same(JSON.stringify(await t.alerts()), JSON.stringify(["That row was not added. At most 12 rows can be shown. Remove one first."]), "the 13th row");
      same((await t.rowDivisions()).length, 12, "rows after the refused 13th");
      same(await t.calls(), 0, "engine calls");
      same(page.console.length, 0, "console entries");
      return "0, -1, 1.5, x and 1000001 each refused with their R1 text and the five rows unchanged; 7 added (list of 6, canvas 288 px high); 7 again refused; Enter in the field adds; 12 rows (canvas 504 px); the 13th refused with the 12-row text; no engine call before the first grid";
    });

    await check("R2", "Scenario 7, R2 and R5: Add 7 after a grid is tentative until its fetch answers; Remove 3 leaves 2, 4, 5, 6, 7 with no engine request; focus follows R5", "CDP, real mouse clicks; the row fetch is held back 500 ms", async () => {
      await t.open(base);
      await t.updateGrid();
      const callsAfterGrid = await t.calls();
      await page.evaluate("window.__delays.push(500)");
      await t.addRow("7");
      same(await t.text("status-line"), "Updating rows. The previous rows stay shown.", "status while the row fetch is pending");
      same(JSON.stringify(await t.rowDivisions()), JSON.stringify([2, 3, 4, 5, 6]), "the previous rows stay shown while the fetch is pending");
      await page.waitFor(`document.querySelectorAll('[data-testid$="-remove-button"]').length === 6`, { label: "the committed row" });
      same(JSON.stringify(await t.rowDivisions()), JSON.stringify([2, 3, 4, 5, 6, 7]), "rows after the fetch");
      const rowRequest = JSON.parse((await page.evaluate("window.__calls")).at(-1));
      same(await t.calls(), callsAfterGrid + 1, "engine calls for the row");
      expect(rowRequest.divisions.map(String).includes("7"), `row request divisions: ${JSON.stringify(rowRequest.divisions)}`);
      same((await t.alerts()).length, 0, "alerts");
      // Remove 3: local, no request, focus on the next row's Remove button.
      const callsBeforeRemove = await t.calls();
      await page.click("row-3-remove-button");
      await sleep(120);
      same(JSON.stringify(await t.rowDivisions()), JSON.stringify([2, 4, 5, 6, 7]), "rows after Remove 3 (scenario 7)");
      same(await t.text("status-line"), "Row 1/3 beat removed.", "status after Remove");
      same(await t.calls(), callsBeforeRemove, "Remove sends no engine request");
      same(await t.active(), "row-4-remove-button", "focus after Remove 1/3: the row that took its place (R5)");
      same(await t.canvasHeight(), 56 + 5 * 36 + 16, "canvas height with 5 rows");
      // The last row: focus goes to the preceding row; with no rows left, to the Add field.
      await page.click("row-7-remove-button");
      await sleep(120);
      same(await t.active(), "row-6-remove-button", "focus after removing the last row");
      for (const division of [6, 5, 4]) {
        await page.click(`row-${division}-remove-button`);
        await sleep(100);
      }
      same(JSON.stringify(await t.rowDivisions()), JSON.stringify([2]), "one row left");
      same(await t.active(), "row-2-remove-button", "focus on the only remaining row's button");
      await page.click("row-2-remove-button");
      await sleep(120);
      same((await t.rowDivisions()).length, 0, "no rows left");
      same(await t.active(), "add-row-input", "focus goes to the Add field when no row remains");
      same(await t.canvasHeight(), 56 + 16, "canvas height with no rows");
      same(page.console.length, 0, "console entries");
      return "Add 7: status 'Updating rows. The previous rows stay shown.' and the five rows shown until the fetch answered, then six; Remove 3 left 2, 4, 5, 6, 7 with no engine call and focus on 1/4's button; removing the last row moved focus to 1/6's, and with no rows left to the Add field; canvas heights 288, 252 and 72";
    });

    await check("R3", "AC7.2.2 path (scenario 8, interim rule): Remove keeps the selection while a remaining row reaches it and clears it when none does", "CDP, real mouse clicks; frame 12,000 is reached by 1/2, 1/4 and 1/6", async () => {
      await t.prepareZoomed(base);
      await t.clickTick("1/2", 12000);
      same(await t.frame(), "12000", "selected frame");
      same(await t.text("inspector-shared-by"), "1/2 beat, 1/4 beat, 1/6 beat", "shared by");
      await page.click("row-4-remove-button");
      await sleep(100);
      same(await t.frame(), "12000", "kept after Remove 1/4");
      same(await t.text("inspector-shared-by"), "1/2 beat, 1/6 beat", "shared by after Remove 1/4");
      await page.click("row-2-remove-button");
      await sleep(100);
      same(await t.frame(), "12000", "kept after Remove 1/2 (1/6 still reaches it)");
      await page.click("row-6-remove-button");
      await sleep(100);
      expect((await t.text("inspector-empty"))?.startsWith("Nothing selected yet"), "cleared when no remaining row reaches it");
      same(await t.text("status-line"), "Row 1/6 beat removed. Selection cleared.", "status");
      same(JSON.stringify(await t.rowDivisions()), JSON.stringify([3, 5]), "rows left");
      return "frame 12,000 selected (shared by 1/2, 1/4, 1/6): Remove 1/4 kept it (shared by 1/2, 1/6), Remove 1/2 kept it, Remove 1/6 cleared it with 'Row 1/6 beat removed. Selection cleared.' (rows 1/3 and 1/5 do not reach it)";
    });

    await check("R4", "Scenario 27 and R6: while an update or a row fetch is pending Add and Remove stay enabled and focusable, say the wait text and change nothing", "CDP, real mouse clicks; answers held back 600 ms", async () => {
      await t.open(base);
      await page.evaluate("window.__delays.push(600)");
      await page.click("update-grid-button");
      await sleep(100);
      await t.clearLive();
      await page.click("row-3-remove-button");
      await t.addRow("7");
      const waits = (await t.live()).filter((line) => line.text === "Please wait. The grid is still updating.");
      same(waits.length, 2, `wait announcements during the update: ${JSON.stringify(await t.live())}`);
      same(JSON.stringify(await t.rowDivisions()), JSON.stringify([2, 3, 4, 5, 6]), "rows while the update is pending");
      same(await page.evaluate(`[${q("row-3-remove-button")}, ${q("add-row-button")}].map((b) => b.disabled)`).then(JSON.stringify), JSON.stringify([false, false]), "Add and Remove stay enabled");
      await page.waitFor(`${q("status-line")}.textContent === "Grid updated."`, { label: "the update" });
      await sleep(100);
      // A tentative row: its fetch is in flight.
      await page.evaluate("window.__delays.push(600)");
      await t.addRow("7");
      same(await t.text("status-line"), "Updating rows. The previous rows stay shown.", "status while the row fetch is pending");
      await t.clearLive();
      await page.click("row-3-remove-button");
      await t.addRow("8");
      const waits2 = (await t.live()).filter((line) => line.text === "Please wait. The grid is still updating.");
      same(waits2.length, 2, `wait announcements during the row fetch: ${JSON.stringify(await t.live())}`);
      same(JSON.stringify(await t.rowDivisions()), JSON.stringify([2, 3, 4, 5, 6]), "rows while the row fetch is pending");
      await page.waitFor(`document.querySelectorAll('[data-testid$="-remove-button"]').length === 6`, { label: "the committed row" });
      same(JSON.stringify(await t.rowDivisions()), JSON.stringify([2, 3, 4, 5, 6, 7]), "rows after the fetch");
      return "during a pending update and during a row fetch: Remove 1/3 and Add 7 or 8 each announced 'Please wait. The grid is still updating.' (one element per activation), both buttons enabled, rows unchanged; after the answers the row 1/7 was committed";
    });

    await check("R5", "R2 and scenario 2: a row no tile holds that is dense commits at once with no request; the 1,000-bar first window is bars 1 to 119", "CDP, real events; Bars to show 1,000", async () => {
      await t.open(base);
      await t.setField("settings-bars-input", "1000");
      await page.click("update-grid-button");
      await page.waitFor(`${q("status-line")}.textContent === "Grid updated."`, { label: "the 1,000-bar grid" });
      await sleep(400);
      const calls = await page.evaluate("window.__calls");
      same(calls.length, 1, "engine calls for the 1,000-bar update (the rows are density bands: nothing more is wanted)");
      const request = JSON.parse(calls[0]);
      same(`${request.startBar}/${request.barCount}`, "1/119", "the first window (scenario 2: 10,000 / 84 = 119 bars)");
      await t.addRow("7");
      same(JSON.stringify(await t.rowDivisions()), JSON.stringify([2, 3, 4, 5, 6, 7]), "rows after Add 7 on a dense view");
      same(await t.calls(), 1, "engine calls after Add 7 (committed at once, R2)");
      same((await t.alerts()).length, 0, "alerts");
      return "the 1,000-bar update sent one request for bars 1 to 119 and no more (every row is a density band at Fit); Add 7 on that view committed at once and sent nothing";
    });

    // ---- Settings, errors and the newest-only rule --------------------------
    await check("Z1", "Zoom clamps at the floor (T5, T7): one Zoom in more than the floor's steps of a 2-bar range changes nothing; Zoom out and Fit range return the overview", "CDP, real mouse clicks, canvas pixels", async () => {
      // The reachable spans are range / 2^k; the floor is the first at which adjacent frames are
      // 24 px apart, that is a span of at most track / 24 frames.
      await t.open(base);
      let steps = 0;
      while (192000 / 2 ** steps > TRACK / 24) steps += 1;
      await t.updateGrid();
      const overview = await t.hash();
      await t.zoomIn(steps);
      const floor = await t.hash();
      expect(floor !== overview, `${steps} Zoom in presses did not change the view`);
      await page.click("zoom-in-button");
      await sleep(150);
      same(await t.hash(), floor, `a Zoom in press after the floor (${steps} steps at ${TRACK} px)`);
      for (let press = 0; press < steps; press += 1) await t.clickAndWait("zoom-out-button");
      same(await t.hash(), overview, `after ${steps} Zoom out presses`);
      await page.click("zoom-out-button");
      await sleep(150);
      same(await t.hash(), overview, "a further Zoom out press");
      await t.zoomIn(5);
      await t.clickAndWait("fit-range-button");
      same(await t.hash(), overview, "after Fit range");
      return `overview -> ${steps} x Zoom in (the floor) -> one more changes nothing -> the same number of Zoom out presses gives the overview again, a further Zoom out changes nothing; Fit range gives the overview (identical canvas pixels)`;
    });

    await check("S1", "AC7.2.1: at the first-beat close-up the half-beat tick at frame 12,000 sits at one horizontal position on the 1/2, 1/4 and 1/6 rows and on no other row (W8)", "CDP; canvas pixels at that position, row by row", async () => {
      await t.prepareZoomed(base);
      const x = LABEL + (12000 / SPAN_FIRST_BEAT) * TRACK;
      const rows = await page.evaluate(`(() => {
        const canvas = ${q("timeline-canvas")};
        const scale = canvas.width / canvas.getBoundingClientRect().width;
        const context = canvas.getContext("2d");
        const differs = (a, b) => Math.abs(a[0] - b[0]) + Math.abs(a[1] - b[1]) + Math.abs(a[2] - b[2]) > 120;
        const pixel = (px, py) => Array.from(context.getImageData(Math.round(px * scale), Math.round(py * scale), 1, 1).data);
        return [0, 1, 2, 3, 4].map((row) => {
          const y = ${RULER} + row * ${ROW} + ${ROW} / 2;
          const background = pixel(${x} + 12, y);
          const columns = [-1, 0, 1].map((dx) => pixel(${x} + dx, y));
          return columns.some((column) => differs(column, background));
        });
      })()`);
      same(JSON.stringify(rows), JSON.stringify([true, false, true, false, true]), "rows with a tick at frame 12,000 (1/2, 1/3, 1/4, 1/5, 1/6)");
      return "pixels at the frame 12,000 column hold a tick on the 1/2, 1/4 and 1/6 rows and none on the 1/3 and 1/5 rows";
    });

    await check("E1", "An engine error and a settings problem leave the grid and selection intact; the settings are not lost (W7, NFR10.13)", "CDP, real events", async () => {
      await t.prepareZoomed(base);
      await t.clickTick("1/5", 4800);
      const hash = await t.hash();
      // "abc" stays invalid in every version (tempo-text); from U2 a tempo of 121 is a valid request.
      await t.setField("settings-tempo-input", "abc");
      await page.click("update-grid-button");
      await page.waitFor(`${q("error-text")}.textContent !== ""`, { label: "the engine error" });
      const error = await t.text("error-text");
      expect(error.endsWith("(invalid-field)") && error.startsWith("Tempo must be written as digits"), `error line: ${error}`);
      same(await t.frame(), "4800", "selection after the error");
      // The failed update leaves the grid as a "Previous result": the border and the
      // label are drawn (T10, new in U5), so the canvas differs from the fresh grid by
      // exactly that, and is the same from then on.
      for (let wait = 0; wait < 100 && (await t.hash()) === hash; wait += 1) await sleep(20);
      const previousHash = await t.hash();
      expect(previousHash !== hash, "the canvas shows the previous-result border and label after a failed update");
      same(await page.evaluate(`${q("settings-tempo-input")}.value`), "abc", "typed tempo kept");
      same(await t.active(), "update-grid-button", "focus after the error");
      await t.setField("settings-tempo-input", "120");
      await t.setField("settings-start-bar-input", "abc");
      const callsBefore = await t.calls();
      await page.click("update-grid-button");
      await page.waitFor(`${q("error-text")}.textContent === "Start bar needs a whole number of 1 or more."`, { label: "the settings problem" });
      const problem = await t.text("error-text");
      same(await t.calls(), callsBefore, "bridge calls during a settings problem");
      same(await t.frame(), "4800", "selection after the settings problem");
      same(await t.hash(), previousHash, "canvas after the settings problem (the same previous result)");
      return `engine error "${error}" (the grid stays as a previous result, drawn with its border and label); settings problem "${problem}" with no engine call; frame 4,800 still selected and the canvas unchanged by it; focus on ${await t.active()}`;
    });

    await check("E2", "A successful update with a changed request clears the selection; an identical request keeps it (W7, BR7.4)", "CDP, real events", async () => {
      await t.prepareZoomed(base);
      await t.clickTick("1/5", 4800);
      await page.click("update-grid-button");
      await page.waitFor(`${q("status-line")}.textContent === "Grid updated."`);
      await sleep(100);
      same(await t.frame(), "4800", "identical request keeps the selection");
      await t.setField("settings-tempo-input", "120.0");
      await page.click("update-grid-button");
      await page.waitFor(`${q("inspector-empty")} !== null`, { label: "the selection cleared" });
      await sleep(100);
      expect((await t.text("inspector-empty")).startsWith("Nothing selected yet"), "the selection is cleared by a changed request");
      same(await t.active(), "update-grid-button", "browser focus unmoved");
      return "identical request: frame 4,800 kept; tempo 120 -> 120.0: 'Nothing selected yet' shown, focus stayed on Update grid";
    });

    await check("E3", "Update grid stays enabled and focused while a request is pending and reads \"Updating ...\" (U1, BR7.3); the newest press wins and a stale answer is ignored (U2, scenario 9)", "CDP; the first answer is held back 900 ms and is an error document", async () => {
      await t.open(base);
      await page.evaluate(`(() => {
        const real = timetravelBridge.handleRequest;
        window.__errorDoc = async (message) => {
          const doc = JSON.parse(await real(JSON.stringify({ ...${JSON.stringify(fixtureRequest)}, tempo: { value: "abc", note: "quarter" } })));
          doc.message = message;
          return JSON.stringify(doc);
        };
        timetravelBridge.handleRequest = async (text) => {
          if (!text.includes('"120.0"')) return real(text);
          await new Promise((done) => setTimeout(done, 900));
          return window.__errorDoc("STALE ANSWER: SHOULD NEVER BE SHOWN");
        };
      })()`);
      await t.clearLive();
      await t.setField("settings-tempo-input", "120.0");
      await page.click("update-grid-button");
      await sleep(100);
      same(await t.text("status-line"), "Updating grid.", "status while pending");
      same(JSON.stringify(await t.button("update-grid-button")), JSON.stringify({ text: "Updating ...", disabled: false }), "Update grid while pending");
      same(await t.active(), "update-grid-button", "focus while pending");
      await t.setField("settings-tempo-input", "120");
      await page.click("update-grid-button");
      await page.waitFor(`${q("status-line")}.textContent === "Grid updated."`, { label: "the newest answer" });
      await sleep(1200);
      same(await t.text("status-line"), "Grid updated.", "status after the stale answer arrived");
      same((await t.alerts()).length, 0, "alerts after the stale answer arrived");
      same(JSON.stringify(await t.button("update-grid-button")), JSON.stringify({ text: "Update grid", disabled: false }), "Update grid after the answer");
      same(page.console.length, 0, "console entries");
      return "while pending: status 'Updating grid.', Update grid enabled, focused and reading 'Updating ...'; the newest press's result shows 'Grid updated.' and the older press's late error answer (900 ms) never appeared; the button text returned to 'Update grid'";
    });

    // ---- Literal text -------------------------------------------------------
    await check("T1", "Engine and error text containing markup characters is shown literally (NFR10.9)", "CDP; an engine error whose message is markup (stub of the bridge's text entry) and typed markup", async () => {
      await t.open(base);
      const markup = `<img src=x onerror="window.__xss=1"> <b>bold</b> &amp; <script>window.__xss=2</script>`;
      await page.evaluate(`(() => {
        const real = timetravelBridge.handleRequest;
        const doc = async () => { const d = JSON.parse(await real(JSON.stringify({ ...${JSON.stringify(fixtureRequest)}, tempo: { value: "abc", note: "quarter" } }))); d.message = ${JSON.stringify(markup)}; return JSON.stringify(d); };
        timetravelBridge.handleRequest = () => doc();
      })()`);
      await page.click("update-grid-button");
      await page.waitFor(`${q("error-text")}.textContent !== ""`);
      const shown = await t.text("error-text");
      same(shown, `${markup} (invalid-field)`, "the shown error line");
      const inside = await page.evaluate(`({ children: ${q("error-line")}.querySelectorAll("img, b, script").length, xss: typeof window.__xss, html: ${q("error-text")}.innerHTML })`);
      same(inside.children, 0, "markup elements created inside the status area");
      same(inside.xss, "undefined", "script side effects");
      expect(inside.html.includes("&lt;img"), `innerHTML: ${inside.html}`);
      // Markup typed into the tempo field goes to the real engine and back as text.
      await t.open(base);
      await t.setField("settings-tempo-input", "<b>120</b>");
      await page.click("update-grid-button");
      await page.waitFor(`${q("error-text")}.textContent !== ""`);
      const typed = await t.text("error-text");
      same(await page.evaluate(`document.querySelectorAll("header b, main b").length`), 0, "<b> elements in the page after typed markup");
      return `shown literally: "${shown}"; no img/b/script element and no script effect; typed "<b>120</b>" gave the real engine's text "${typed}" with no <b> element`;
    });

    // ---- The guard: failed start and trap ----------------------------------
    const guardScenario = async (label, breakBridge, expectedCode, consoleFragment) => {
      await t.prepareZoomed(base);
      await t.clickTick("1/5", 4800);
      const hash = await t.hash();
      page.console.length = 0;
      await page.evaluate(breakBridge);
      const callsBefore = await t.calls();
      await page.click("update-grid-button");
      await page.waitFor(`${q("error-text")}.textContent !== ""`, { label: `the ${label} error` });
      const first = await t.text("error-text");
      expect(first.endsWith(`(${expectedCode})`), `error line: ${first}`);
      same(await t.frame(), "4800", "selection kept");
      same(await t.hash(), hash, "canvas (previous grid, viewport, selection) kept");
      const consoleAfterFirst = page.console.map((entry) => `${entry.source}/${entry.level}: ${entry.text}`);
      same(consoleAfterFirst.length, 1, `console entries after the ${label}: ${JSON.stringify(consoleAfterFirst)}`);
      expect(consoleAfterFirst[0].includes(consoleFragment), `console: ${consoleAfterFirst[0]}`);
      // Latched: a second press shows the same error, calls nothing, writes nothing.
      await page.evaluate(`(() => { window.__before = window.__calls.length; })()`);
      await page.click("update-grid-button");
      await sleep(200);
      same(await t.text("error-text"), first, "the latched error");
      same(page.console.length, 1, "console entries after the second press");
      same(await page.evaluate("window.__calls.length - window.__before"), 0, "bridge calls while latched");
      // Even with the bridge repaired the latch holds until reload.
      await page.evaluate(`(() => { window.__restore(); })()`);
      await page.click("update-grid-button");
      await sleep(200);
      same(await t.text("error-text"), first, "the latched error with the bridge repaired");
      same(await page.evaluate("window.__calls.length - window.__before"), 0, "bridge calls while latched and repaired");
      same(await t.frame(), "4800", "selection kept through the latch");
      // A reload clears the latch.
      await t.open(base);
      await t.updateGrid();
      return { first, consoleLine: consoleAfterFirst[0], callsBefore };
    };

    await check("G1", "A failed start (simulated: the ready promise says the module could not start) shows internal-failure, keeps the grid and selection, writes one console line and latches until reload (S25)", "CDP; stub of timetravelBridge.whenReady", async () => {
      const seen = await guardScenario(
        "failed start",
        `(() => { const ready = timetravelBridge.whenReady; window.__restore = () => { timetravelBridge.whenReady = ready; }; timetravelBridge.whenReady = () => Promise.resolve("simulated: the bridge module could not be loaded"); })()`,
        "internal-failure",
        "the engine could not start: simulated",
      );
      return `error line "${seen.first}"; console: ${seen.consoleLine}; previous grid and selection (frame 4,800) kept; second press: same line, no bridge call, no new console line; still latched with the bridge repaired; a reload works again`;
    });

    await check("G2", "A trapped call (simulated: a stub throws a WebAssembly.RuntimeError) shows internal-failure, keeps the grid and selection, writes one console line and latches until reload (S25)", "CDP; stub of timetravelBridge.handleRequest (a simulated trap, not a real one)", async () => {
      const seen = await guardScenario(
        "trapped call",
        `(() => { const handle = timetravelBridge.handleRequest; window.__restore = () => { timetravelBridge.handleRequest = handle; }; timetravelBridge.handleRequest = (text) => { window.__calls.push(text); throw new WebAssembly.RuntimeError("unreachable"); }; })()`,
        "internal-failure",
        "the engine call failed",
      );
      return `error line "${seen.first}"; console: ${seen.consoleLine}; previous grid and selection (frame 4,800) kept; second press: same line, no bridge call, no new console line; still latched with the bridge repaired; a reload works again`;
    });

    await check("G3", "A REAL failed start (the server answers 500 for the bridge's .wasm file) gives the same internal-failure error; the console holds the guard's line", "CDP; a local server that fails one file", async () => {
      failWasm.on = true;
      try {
        await t.open(base);
        await page.click("update-grid-button");
        await page.waitFor(`${q("error-text")}.textContent !== ""`, { label: "the failed-start error" });
        const line = await t.text("error-text");
        expect(line === "The engine could not start in the browser. Reload the page to try again. (internal-failure)", `error line: ${line}`);
        const guard = page.console.filter((entry) => entry.source === "console");
        const browserOwn = page.console.filter((entry) => entry.source !== "console");
        same(guard.length, 1, `console API entries: ${JSON.stringify(page.console)}`);
        expect(guard[0].text.startsWith("TimeTravel: the engine could not start:"), `console: ${guard[0].text}`);
        return `error line "${line}"; the page's console write is the guard's one line "${guard[0].text}"; the browser itself also logged ${browserOwn.length} line(s) about the deliberately failed file: ${browserOwn.map((entry) => entry.text).join(" | ")}`;
      } finally {
        failWasm.on = false;
      }
    });

    await check("C1", "Normal operation and ordinary engine errors write nothing to the console (NFR10.14)", "CDP console, exceptions and log events across a full session", async () => {
      await t.prepareZoomed(base);
      await t.clickTick("1/6", 4000);
      await page.press("ArrowRight");
      await page.press("Enter");
      await t.setField("settings-tempo-input", "abc");
      await page.click("update-grid-button");
      await page.waitFor(`${q("error-text")}.textContent !== ""`);
      await t.setField("settings-start-bar-input", "x");
      await page.click("update-grid-button");
      await page.click("zoom-out-button");
      await page.click("fit-range-button");
      same(page.console.length, 0, `console entries: ${JSON.stringify(page.console)}`);
      return "load, Update grid, three zooms, clicks, keys, an engine error, a settings problem, Zoom out and Fit range: 0 console API calls, 0 exceptions, 0 browser log entries";
    });

    // ---- Draw count --------------------------------------------------------
    await check("D1", "The draw count exists in the measurement build and not in the shipped output", "file search of dist/ and the live pages", async () => {
      const files = (dir) => {
        const found = [];
        const walk = (path) => {
          for (const name of readdirSync(path)) {
            const full = join(path, name);
            if (statSync(full).isDirectory()) walk(full);
            else found.push(full);
          }
        };
        walk(dir);
        return found;
      };
      const holding = (dir) => files(join(repositoryRoot, dir)).filter((file) => readFileSync(file).includes("data-draw-count"));
      const inShipped = holding("dist/viewer");
      const inMeasure = holding("dist/viewer-measure");
      same(inShipped.length, 0, `files in dist/viewer holding data-draw-count: ${inShipped}`);
      expect(inMeasure.length > 0, "the measurement build does not contain data-draw-count");
      await t.prepareZoomed(base);
      same(await page.evaluate(`${q("timeline-canvas")}.hasAttribute("data-draw-count")`), false, "attribute on the shipped page");
      await page.navigate(measured.url);
      await page.waitFor(`document.querySelector('[data-testid="timeline-canvas"]') !== null`);
      await page.evaluate("timetravelBridge.whenReady().then(() => true)");
      const first = Number(await page.waitFor(`${q("timeline-canvas")}.getAttribute("data-draw-count")`, { label: "the draw count" }));
      await page.click("update-grid-button");
      await page.waitFor(`Number(${q("timeline-canvas")}.getAttribute("data-draw-count")) > ${first}`, { label: "the count to rise" });
      return `dist/viewer: no file holds data-draw-count and the live canvas has no such attribute; dist/viewer-measure: ${inMeasure.length} file(s) hold it and the live canvas count rose from ${first} to ${await page.evaluate(`${q("timeline-canvas")}.getAttribute("data-draw-count")`)} on Update grid`;
    });

    // ---- Step 16: the timeline canvas and its states ------------------------
    await check("F1", "Step 16, T1/T2: at the 1,000-bar Fit every row is a density band; at a one-bar view the rows show ticks; the same words are in each row label's description", "CDP; canvas pixels; the measurement build's setView for the exact view", async () => {
      await t.open(measured.url);
      await t.setField("settings-bars-input", "1000");
      await t.updateGrid();
      await t.settled();
      for (const division of [2, 3, 4, 5, 6]) {
        same(await t.rowDescription(division), "zoom in to see ticks", `1/${division} words at Fit`);
        const band = await t.survey(RULER + (division - 2) * ROW + 8, { min: 40, baseY: RULER + (division - 2) * ROW + 2 });
        expect(band.differing >= TRACK * 0.95, `1/${division}: the band tints ${band.differing} of ${TRACK} px at the top of the row`);
      }
      same(await t.setView(0, 96000), true, "the view of bar 1");
      const clusters = [];
      for (const division of [2, 3, 4, 5, 6]) {
        same(await t.rowDescription(division), "", `1/${division} words at one bar`);
        const band = await t.survey(RULER + (division - 2) * ROW + 8, { min: 40, baseY: RULER + (division - 2) * ROW + 2 });
        expect(band.differing < TRACK * 0.2, `1/${division}: no band at one bar (${band.differing} px tinted)`);
        clusters.push((await t.survey(RULER + (division - 2) * ROW + 18)).clusters.length);
      }
      const expected = [8, 12, 16, 20, 24]; // ticks of 1/2 .. 1/6 in one 4/4 bar
      expected.forEach((count, index) => expect(Math.abs(clusters[index] - count) <= 1, `1/${index + 2} ticks in one bar: expected ${count}, saw ${clusters[index]}`));
      return `1,000-bar Fit: all five rows say "zoom in to see ticks" and are tinted across the whole track; the bar-1 view: no words, no band, ${clusters.join(", ")} ticks on 1/2 to 1/6 (8, 12, 16, 20, 24 expected)`;
    });

    await check("F2", "Step 16, AC7.3.6, T7: at the floor the single-frame inset appears (h3 \"Single-frame zoom\", one mark per frame, adjacent frames 24 px or more apart); the step before it has none", "CDP; DOM; canvas pixels", async () => {
      await t.open(base);
      await t.updateGrid();
      let steps = 0;
      while (192000 / 2 ** steps > TRACK / 24) steps += 1;
      await t.zoomIn(steps - 1);
      same(await page.evaluate(`document.querySelectorAll("h3").length`), 0, "h3 before the floor");
      const high = await t.canvasHeight();
      await t.zoomIn(1);
      const headings = await page.evaluate(`[...document.querySelectorAll("h3")].map((h) => h.textContent)`);
      same(JSON.stringify(headings), JSON.stringify(["Single-frame zoom"]), "the inset heading at the floor");
      same(await page.evaluate(`document.querySelector("h3").closest(".timeline") !== null`), true, "the heading sits in the timeline");
      same(await t.canvasHeight(), high + INSET, "the canvas grows by the inset");
      const span = 192000 / 2 ** steps;
      const marks = await t.survey(INSET_TOP() + 38, { min: 120 }); // 1 px lines at fractional x are anti-aliased
      const frames = Math.ceil(span);
      expect(Math.abs(marks.clusters.length - frames) <= 1, `inset marks: expected about ${frames}, saw ${marks.clusters.length}`);
      const gaps = marks.clusters.slice(1).map((mark, index) => mark.x - marks.clusters[index].x);
      expect(Math.min(...gaps) >= 24, `adjacent frames at least 24 px apart: smallest gap ${Math.min(...gaps)}`);
      await page.click("zoom-in-button");
      await sleep(150);
      same(await page.evaluate(`document.querySelectorAll("h3").length`), 1, "still at the floor after another Zoom in");
      await t.clickAndWait("zoom-out-button");
      same(await page.evaluate(`document.querySelectorAll("h3").length`), 0, "no inset after Zoom out");
      return `${steps} Zoom in steps reach the floor (${span} frames at ${TRACK} px): h3 "Single-frame zoom" appears, the canvas grows by ${INSET} px, ${marks.clusters.length} frame marks (${frames} expected) at least ${Math.min(...gaps).toFixed(1)} px apart; one more step changes nothing; Zoom out removes the inset`;
    });

    await check("F3", "Scenarios 28 to 28d (AC7.2.3 drawing): 7/8 grouped 2+2+3 at 1,500 Hz with a 1/1000 row; the exact 225-frame views 0, 600, 1,425 and 2,400 show the hatched spans and then the ticks", "CDP; canvas pixels; the measurement build's setView (the exact view); a 1,200 px track", async () => {
      await t.sevenEightWithRow1000(measured.url);
      same(TRACK, 1200, "the track width of the scenario (the window must be at least 1,350 px wide)");
      same(JSON.stringify(await t.rowDivisions()), JSON.stringify([2, 3, 4, 5, 6, 1000]), "rows");
      same(await t.rowDescription(1000), "zoom in to see ticks", "28: a density band until the view is 225 frames or fewer");
      const hatch = (from, to) => t.survey(RULER + 5 * ROW + 31, { min: 60, from, to, baseY: RULER + 5 * ROW + 2 }); // the 1/1000 row, below its text
      const unavailable = "1/1000 beat is unavailable in this beat group: one step is shorter than one frame";
      same(await t.setView(0, 225), true, "view 0 to 225");
      expect((await t.rowDescription(1000)).includes(unavailable), "28a words: " + (await t.rowDescription(1000)));
      expect((await hatch(0, TRACK)).differing > TRACK * 0.1, "28a: the hatched span fills the row");
      same(await t.setView(600, 225), true, "view 600 to 825");
      expect((await t.rowDescription(1000)).includes(unavailable), "28b words");
      expect((await hatch(0, TRACK)).differing > TRACK * 0.1, "28b: hatched spans");
      same(await t.setView(1425, 225), true, "view 1,425 to 1,650");
      const left = await hatch(0, 390);
      expect(left.differing > 390 * 0.1, `28c: group 2's last 75 frames are hatched over x 0 to 400 (${left.differing} px)`);
      const ticks28c = (await t.survey(RULER + 5 * ROW + 18, { from: 410, to: TRACK - 5 })).clusters;
      expect(ticks28c.length >= 130 && ticks28c.length <= 134, `28c: group 3's ticks from 1,500: expected 133 to 134, saw ${ticks28c.length}`);
      const gaps = ticks28c.slice(1).map((tick, index) => tick.x - ticks28c[index].x);
      expect(Math.abs(gaps.reduce((sum, gap) => sum + gap, 0) / gaps.length - 6) < 0.3, "28c: the ticks are 6 px apart");
      same(await t.setView(2400, 225), true, "view 2,400 to 2,625");
      expect(!(await t.rowDescription(1000)).includes(unavailable), "28d: no hatched span, so no explanation");
      const ticks28d = (await t.survey(RULER + 5 * ROW + 18, { from: 0, to: TRACK })).clusters;
      expect(ticks28d.length >= 198 && ticks28d.length <= 200, `28d: 200 ticks drawn, saw ${ticks28d.length}`);
      expect((await hatch(0, TRACK)).differing < 8, "28d: no hatched span");
      return `rows 2 to 6 and 1000; at Fit the 1/1000 row says "zoom in to see ticks"; 0 to 225 and 600 to 825: hatched with the explanation in the row's description; 1,425 to 1,650: hatched over x 0 to 400 and ${ticks28c.length} ticks 6 px apart; 2,400 to 2,625: ${ticks28d.length} ticks and no hatching`;
    });

    await check("F4", "Scenario 28e, the 48 kHz regression: 4/4 at 48 kHz with a 1/24001 row is shown as too big on its own with the \"up to {n} ticks\" text, is never requested and draws nothing", "CDP; the row's description; the requests the page sent", async () => {
      await t.open(measured.url);
      await t.updateGrid();
      await t.addRow("24001");
      await t.settled();
      same(await t.setView(0, 225), true, "the 225-frame view");
      const words = await t.rowDescription(24001);
      expect(words.startsWith("Not shown: one bar of 1/24001 beat has up to ") && words.includes("more than the 10,000 this viewer requests at once"), `the row's words: ${words}`);
      const sent = (await t.requests()).filter((request) => request?.divisions?.includes(24001));
      same(sent.length, 0, "requests that asked for the 1/24001 row");
      const before = (await t.requests()).length;
      await t.setView(1000, 225);
      await t.setView(2000, 225);
      same((await t.requests()).length, before, "requests while the view moved (an over-budget row has no wanted item)");
      const row = await t.survey(RULER + 5 * ROW + 31, { min: 60, baseY: RULER + 5 * ROW + 2 });
      expect(row.differing > 0, "the row has a baseline marker (not blank)");
      return `the 1/24001 row says "${words.slice(0, 70)}..." in its description; no request names it, before or after two more pans (${before} requests in all); the row shows a baseline, not ticks`;
    });

    // ---- Step 17: pointer interaction --------------------------------------
    const OVERVIEW = { origin: "0", span: "192000" };
    await check("P3", "Step 17, T4/T5, scenarios 11a, 11b, 23: a drag pans by the whole dx since the press, exactly; below 4 px it is a click and pans nothing; both clamps hold", "CDP, real mouse press, moves and release; the measurement build's exact view", async () => {
      await t.open(measured.url);
      await t.updateGrid();
      await t.zoomIn(1); // span 96,000, origin 0
      await t.setView(24000, 96000);
      const press = { x: LABEL + 600, y: RULER + 2 * ROW + 4 };
      const per = (dx) => (dx * 96000) / TRACK; // frames for dx pixels at span 96,000
      await page.dragCanvas("timeline-canvas", press, { x: press.x + 120, y: press.y });
      await sleep(120);
      same((await t.mview()).origin, String(24000 - per(120)), "origin after dragging right by 120 px (the content follows the pointer)");
      await page.dragCanvas("timeline-canvas", press, { x: press.x - 240, y: press.y });
      await sleep(120);
      same((await t.mview()).origin, String(24000 - per(120) + per(240)), "origin after dragging left by 240 px");
      same((await t.mview()).span, "96000", "the span is unchanged by a drag");
      // The gesture is whole-dx since the press: out and back to the press point restores the view.
      const before = (await t.mview()).origin;
      const release = await page.dragCanvas("timeline-canvas", press, { x: press.x + 300, y: press.y }, { stop: true });
      await sleep(80);
      expect((await t.mview()).origin !== before, "the view moved mid-gesture");
      await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: (await page.centreOf("timeline-canvas")).rect.x + press.x, y: (await page.centreOf("timeline-canvas")).rect.y + press.y, button: "left", buttons: 1 });
      await sleep(80);
      same((await t.mview()).origin, before, "back at the press point: the view is the one at the press");
      await release();
      // Clamp (11b): a long drag right clamps at the range start, a long drag left at the range end.
      await page.dragCanvas("timeline-canvas", { x: LABEL + 100, y: press.y }, { x: LABEL + 1100, y: press.y });
      await sleep(120);
      same((await t.mview()).origin, "0", "clamped at the range start, no wrap");
      await page.dragCanvas("timeline-canvas", { x: LABEL + 1190, y: press.y }, { x: 2, y: press.y }); // the captured pointer leaves the track
      await sleep(120);
      same((await t.mview()).origin, "96000", "clamped at the range end (origin + span = 192,000)");
      // Scenario 23: 5 px is a drag; 3 px is a click that pans nothing.
      await t.setView(24000, 96000);
      await page.dragCanvas("timeline-canvas", press, { x: press.x + 5, y: press.y }, { steps: 1 });
      await sleep(120);
      expect((await t.mview()).origin !== "24000", "a 5 px move is a drag and pans");
      await t.setView(24000, 96000);
      await page.dragCanvas("timeline-canvas", press, { x: press.x + 3, y: press.y }, { steps: 1 });
      await sleep(120);
      same((await t.mview()).origin, "24000", "a 3 px move is a click and pans nothing");
      return "span 96,000 at origin 24,000: a drag right by 120 px gave origin 14,400, left by 240 px gave 33,600 (exact); out and back to the press point restored the view; long drags clamped at 0 and 96,000 without wrapping; a 5 px move panned and a 3 px move did not";
    });

    await check("P4", "Step 17, T3, scenario 10: one wheel notch is one factor-of-two step anchored on the pointer; wheel down restores; the default scroll is prevented over the canvas only", "CDP, real wheel events; the measurement build's exact view", async () => {
      await t.open(measured.url);
      await t.updateGrid();
      await page.evaluate(`window.__wheel = []; window.addEventListener("wheel", (event) => window.__wheel.push({ over: event.target.getAttribute("data-testid"), prevented: event.defaultPrevented }));`);
      same((await t.mview()).span, OVERVIEW.span, "the overview");
      await page.wheelCanvasAt("timeline-canvas", LABEL + 300, RULER + ROW, -100);
      await sleep(150);
      const zoomed = await t.mview();
      same(zoomed.span, "96000", "span after one notch up");
      same(zoomed.origin, "24000", "origin: p = 300 / 1,200 x 192,000 = 48,000; 48,000 - 24,000");
      await page.wheelCanvasAt("timeline-canvas", LABEL + 300, RULER + ROW, 100);
      await sleep(150);
      const out = await t.mview();
      same(out.span, OVERVIEW.span, "span after the notch down");
      same(out.origin, OVERVIEW.origin, "origin after the notch down");
      // Over the inspector the page's own scroll is not prevented.
      await page.send("Input.dispatchMouseEvent", { type: "mouseWheel", ...(await (async () => { const c = await page.centreOf("inspector"); return { x: c.x, y: c.y }; })()), deltaX: 0, deltaY: 100 });
      await sleep(100);
      const log = await page.evaluate("window.__wheel");
      same(log.length, 3, "wheel events seen");
      same(log[0].prevented && log[1].prevented, true, "prevented over the canvas");
      same(log[2].prevented, false, `not prevented over the inspector (${log[2].over})`);
      return "wheel up at x = 300 of the 1,200 px track: span 96,000, origin 24,000 (the pointer's position stays under it); wheel down: span 192,000, origin 0; the default scroll was prevented over the canvas and not over the inspector";
    });

    await check("P5", "Step 17, T12, scenarios 22 to 24 and Q9: a click below 4 px selects the tick within 6 px; a click away from any tick changes nothing; the 1/5 and 1/6 ticks give frames 4,800 and 4,000", "CDP, real mouse events; the wheel to reach the first beat", async () => {
      await t.open(base);
      await t.updateGrid();
      // Q9 by pointer: three wheel notches anchored at the origin reach the first beat.
      for (let notch = 0; notch < 3; notch += 1) {
        await page.wheelCanvasAt("timeline-canvas", LABEL, RULER + ROW, -100);
        await sleep(120);
      }
      const fifth = tickPoint("1/5", 4800);
      const sixth = tickPoint("1/6", 4000);
      // Scenario 22: press 3 px from the tick, release 2 px further: a click within 6 px.
      await page.dragCanvas("timeline-canvas", { x: fifth.x + 3, y: fifth.y }, { x: fifth.x + 5, y: fifth.y }, { steps: 1 });
      await sleep(80);
      same(await t.frame(), "4800", "the 1/5 tick");
      await page.dragCanvas("timeline-canvas", { x: sixth.x, y: sixth.y }, { x: sixth.x + 1, y: sixth.y }, { steps: 1 });
      await sleep(80);
      same(await t.frame(), "4000", "the 1/6 tick");
      // Scenario 24: a click 9 px from the nearest tick on the 1/6 row hits nothing: the selection stays.
      await t.clickTick("1/6", 4000);
      await page.clickCanvasAt("timeline-canvas", fifth.x + 100, tickPoint("1/2", 0).y);
      await sleep(80);
      same(await t.frame(), "4000", "a click on empty space keeps the selection");
      // Scenario 23: the same press moved 20 px is a drag: nothing selected, the view panned.
      await page.dragCanvas("timeline-canvas", { x: fifth.x, y: fifth.y }, { x: fifth.x + 20, y: fifth.y });
      await sleep(120);
      same(await t.frame(), "4000", "a drag selects nothing");
      return "three wheel notches at the origin reached the first beat; a click 3 px from the 1/5 tick (released 2 px further) selected frame 4,800; a click on the 1/6 tick selected 4,000; a click on empty space kept it; a 20 px drag from a tick selected nothing";
    });

    await check("P6", "Step 17, T11, scenarios 20 and 20b: the scrollbar thumb follows the view; a click on the track pages by one span; a thumb drag moves the origin by dx x (R - s) / travel; the 1,000-bar thumb is the 24 px minimum", "CDP, real mouse events; the measurement build's exact view", async () => {
      await t.open(measured.url);
      await t.updateGrid();
      await t.zoomIn(1);
      const strip = RULER + 5 * ROW + SCROLLBAR / 2;
      same((await t.mview()).thumbWidth, 600, "thumb: max(24, 1,200 x 96,000 / 192,000)");
      await page.clickCanvasAt("timeline-canvas", LABEL + 1000, strip);
      await sleep(150);
      same((await t.mview()).origin, "96000", "a click on the track pages by one visible span");
      same((await t.mview()).thumbStart, 600, "the thumb moved with it");
      await page.dragCanvas("timeline-canvas", { x: LABEL + 900, y: strip }, { x: LABEL + 600, y: strip });
      await sleep(150);
      same((await t.mview()).origin, "48000", "dragging the thumb 300 px left moves the origin by 300 x 96,000 / 600");
      // Scenario 20b: 1,000 bars, the last 1,000 frames.
      await t.setField("settings-bars-input", "1000");
      await t.updateGrid();
      await t.setView(96000000 - 1000, 1000);
      const bar = await t.mview();
      same(bar.thumbWidth, 24, "the minimum thumb");
      same(bar.thumbStart, TRACK - 24, "the thumb ends at the track's end");
      return "2-bar range at span 96,000: thumb 600 px; a click on the track gave origin 96,000 (thumb at 600); a 300 px thumb drag gave 48,000; 1,000 bars at the last 1,000 frames: a 24 px thumb ending at the track's end";
    });

    await check("P7", "Step 17, SC3, NFR10.4: with the canvas narrowed to 320 CSS px the pointer keeps working and the track follows it; a width below the label column is ignored", "CDP; the timeline element narrowed with a style and a resize event (the page's own minimum width is 1024 px, so the window itself is not narrowed); real mouse events", async () => {
      await t.open(measured.url);
      await t.updateGrid();
      const narrowTo = (px) => page.evaluate(`(() => { document.querySelector(".timeline").style.maxWidth = "${px}px"; window.dispatchEvent(new Event("resize")); })()`);
      await narrowTo(320);
      await sleep(300);
      const narrow = await t.mview();
      const canvasWidth = await page.evaluate(`Math.floor(${q("timeline-canvas")}.getBoundingClientRect().width)`);
      same(canvasWidth, 320, "the canvas is 320 px wide");
      same(narrow.track, canvasWidth - LABEL, "the track follows the canvas width (rounded down)");
      const startSpan = narrow.span;
      await page.wheelCanvasAt("timeline-canvas", LABEL + 20, RULER + ROW, -100);
      await sleep(150);
      expect((await t.mview()).span !== startSpan, "the wheel still zooms at 320 px");
      await page.dragCanvas("timeline-canvas", { x: LABEL + 100, y: RULER + 2 * ROW + 4 }, { x: LABEL + 20, y: RULER + 2 * ROW + 4 });
      await sleep(150);
      expect((await t.mview()).origin !== "0", "a drag still pans at 320 px");
      await narrowTo(140);
      await sleep(300);
      const tiny = await t.mview();
      same(tiny.track, narrow.track, "a canvas narrower than its label column leaves the track as it was");
      same(page.console.length, 0, `console entries: ${JSON.stringify(page.console)}`);
      await narrowTo(1350);
      await sleep(300);
      same((await t.mview()).track, TRACK, `back to the full width (${TRACK} px)`);
      return `with the canvas at 320 px the track was ${narrow.track} px (the label column is ${LABEL}); the wheel and a drag still worked; at 140 px (less than the label column) the track stayed ${tiny.track}; at full width it was ${TRACK} again; empty console`;
    });

    await check("P8", "Step 17, SC3: pointercancel ends the gesture with no hit and no selection; a pointermove with no press does nothing", "CDP, a real press; a dispatched pointercancel; a real release", async () => {
      await t.prepareZoomed(measured.url);
      const sixth = tickPoint("1/6", 4000);
      const before = await t.mview();
      await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 10, y: 10 });
      const release = await page.dragCanvas("timeline-canvas", { x: sixth.x, y: sixth.y }, { x: sixth.x + 1, y: sixth.y }, { steps: 1, stop: true });
      await page.evaluate(`${q("timeline-canvas")}.dispatchEvent(new PointerEvent("pointercancel", { pointerId: 1, bubbles: true }))`);
      await release();
      await sleep(100);
      expect((await t.text("inspector-empty"))?.startsWith("Nothing selected yet"), "no selection after pointercancel and release");
      same(JSON.stringify(await t.mview()), JSON.stringify(before), "no pan");
      // A move over the canvas with no button pressed changes nothing.
      await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", ...(await (async () => { const c = await page.centreOf("timeline-canvas"); return { x: c.x, y: c.y }; })()) });
      same(JSON.stringify(await t.mview()), JSON.stringify(before), "a hover pans nothing");
      return "a real press on the 1/6 tick, a pointercancel, then the release: nothing selected and the view unchanged; a hover with no button changed nothing";
    });

    // ---- Step 18: windows, row changes during loads, the failure paths -----
    await check("N1", "Step 18, scenarios 2, 3 and 18: the 1,000-bar first window is bars 1 to 119; the view at bars 500 and 501 asks for bars 442 to 560 and panning inside it sends nothing; the last permitted window starts at bar 999,941", "CDP; the measurement build's exact view; the requests the page sent", async () => {
      await t.open(measured.url);
      await t.setField("settings-bars-input", "1000");
      await t.updateGrid();
      await t.settled();
      let requests = await t.requests();
      same(requests.length, 1, "requests after the first update");
      same(`${requests[0].startBar}/${requests[0].barCount}`, "1/119", "the first window");
      await t.setView(499 * 96000, 192000);
      requests = await t.requests();
      same(requests.length, 2, "requests after the view moved to bars 500 and 501");
      same(`${requests[1].startBar}/${requests[1].barCount}`, "442/119", "scenario 3's window");
      await t.setView(500 * 96000, 192000);
      await t.setView(520 * 96000, 192000);
      same((await t.requests()).length, 2, "panning inside bars 442 to 560 sends nothing");
      same(await t.rowDescription(2), "", "the rows show ticks there");
      await t.setView(560 * 96000, 192000); // bars 561 and 562
      same((await t.requests()).length, 3, "panning to bar 561 sends one more request");
      // Scenario 18: Start bar 999,001 with 1,000 bars ends at bar 1,000,000.
      await t.open(measured.url);
      await t.setField("settings-start-bar-input", "999001");
      await t.setField("settings-bars-input", "1000");
      await t.updateGrid();
      await t.settled();
      await t.setView(999999 * 96000, 96000);
      const all = await t.requests();
      const last = all.at(-1);
      same(`${last.startBar}/${last.barCount}`, "999941/60", "the last permitted window");
      expect(all.every((request) => Number(request.startBar) + Number(request.barCount) - 1 <= 1000000), "no request reaches above bar 1,000,000");
      return `the 1,000-bar update asked for bars 1 to 119; bars 500 and 501 asked for 442 to 560; two pans inside it sent nothing; bar 561 sent one more; Start bar 999,001 at the last bar asked for 999,941 to 1,000,000 (60 bars) and no request reaches above bar 1,000,000`;
    });

    await check("N2", "Step 18, scenario 16: a pan is applied at once while a window is pending; the late answer is kept; one more request goes for the latest view; the page stays responsive", "CDP; the answer held back 700 ms; the measurement build's exact view", async () => {
      await t.open(measured.url);
      await t.setField("settings-bars-input", "1000");
      await t.updateGrid();
      await t.settled();
      await page.evaluate("window.__delays.push(700)");
      await page.evaluate(`window.__ttMeasure.setView(${499 * 96000}, 192000)`);
      await sleep(200);
      expect((await t.text("status-line")).startsWith("Loading ticks for bars 442 to 560"), `status: ${await t.text("status-line")}`);
      await page.evaluate(`window.__ttMeasure.setView(${699 * 96000}, 192000)`);
      await page.evaluate(`window.__ttMeasure.setView(${899 * 96000}, 192000)`);
      same((await t.mview()).origin, String(899 * 96000), "the pan is applied at once");
      const frames = await page.evaluate(`new Promise((done) => { let n = 0; const start = performance.now(); const tick = () => { n += 1; if (performance.now() - start < 300) requestAnimationFrame(tick); else done(n); }; requestAnimationFrame(tick); })`);
      expect(frames >= 10, `animation frames while the window was pending: ${frames}`);
      same((await t.requests()).length, 2, "one live request and nothing else yet");
      await page.waitFor(`window.__calls.length === 3`, { label: "the one more request" });
      await t.settled();
      const requests = await t.requests();
      same(`${requests[2].startBar}/${requests[2].barCount}`, "842/119", "the request for the latest view only");
      return `the first window (442 to 560) was held 700 ms; two more pans were applied at once (${frames} frames in 300 ms); then one request went for the latest view (842 to 960), not for the view in between`;
    });

    await check("N3", "Step 18, scenarios 17 and 29, W5b: a failed window is shown once with Problem and Code, its bars say \"Ticks could not be loaded for these bars.\", it is not sent again however the view moves, and a different window is sent", "CDP; the real engine's error document as the answer; the requests the page sent", async () => {
      await t.open(measured.url);
      await t.setField("settings-bars-input", "1000");
      await t.updateGrid();
      await t.settled();
      await page.evaluate("window.__failIf = (request) => request.startBar === 442");
      await t.setView(499 * 96000, 192000);
      const lines = await t.alerts();
      expect(lines.length >= 2, `alert lines: ${JSON.stringify(lines)}`);
      same(lines.filter((line) => line.startsWith("Ticks could not be loaded. The ticks already shown stay.")).length, 1, "the failure message, once");
      expect(lines.some((line) => line.startsWith("Problem:")) && lines.some((line) => line.startsWith("Code:")), `Problem and Code: ${JSON.stringify(lines)}`);
      same(await t.rowDescription(2), "Ticks could not be loaded for these bars.", "the bars say so (scenario 29)");
      const sent = (await t.requests()).length;
      // Moves that leave the wanted request unchanged: the view stays on bars 500 and 501.
      await t.setView(499 * 96000 + 5000, 190000);
      await t.setView(499 * 96000 + 20000, 150000);
      await t.setView(499 * 96000, 192000);
      same((await t.requests()).length, sent, "the failed request is never sent again while the wanted request is the same");
      same((await t.alerts()).length, lines.length, "nothing new is shown");
      // A different window (bars 501 and 502 want a different request) is sent normally (W5b).
      await t.setView(500 * 96000, 192000);
      same((await t.requests()).length, sent + 1, "a different wanted request is sent");
      await page.evaluate("window.__failIf = null");
      await t.setView(699 * 96000, 192000);
      same((await t.requests()).length, sent + 2, "another window is sent");
      same(await t.rowDescription(2), "", "its bars show ticks");
      return `bars 442 to 560 failed: ${JSON.stringify(lines)}; the rows said "Ticks could not be loaded for these bars."; three moves that kept the wanted request sent nothing (${sent} requests); bars 501 and 502 wanted a different request and it was sent; so was the view at bars 700 and 701, which loaded`;
    });

    await check("N4", "Step 18, scenarios 26a and 26b: a window fetch is live, then Add 7 supersedes it and its own fetch goes next; Remove during a window fetch commits at once; a failed row fetch drops the row", "CDP; answers held back; the measurement build's exact view", async () => {
      await t.open(measured.url);
      await t.setField("settings-bars-input", "1000");
      await t.updateGrid();
      await t.settled();
      // 26a: a live window, then Add 7 (1/7 is eligible and in no tile).
      await page.evaluate("window.__delays.push(700)");
      await page.evaluate(`window.__ttMeasure.setView(${499 * 96000}, 192000)`);
      await sleep(200);
      await t.addRow("7");
      expect((await t.text("status-line")).startsWith("Updating rows."), `status after Add: ${await t.text("status-line")}`);
      same(JSON.stringify(await t.rowDivisions()), JSON.stringify([2, 3, 4, 5, 6]), "the row is tentative until its fetch answers");
      await page.waitFor(`document.querySelectorAll('[data-testid$="-remove-button"]').length === 6`, { label: "the row committed", timeout: 15000 });
      await t.settled();
      const requests = await t.requests();
      const rowFetch = requests.at(-1);
      expect(rowFetch.divisions.includes(7), `the last request is the row fetch: ${JSON.stringify(rowFetch)}`);
      same(JSON.stringify(await t.rowDivisions()), JSON.stringify([2, 3, 4, 5, 6, 7]), "rows after the fetch");
      // 26b: Remove 3 while a window fetch is live commits at once.
      await page.evaluate("window.__delays.push(700)");
      await page.evaluate(`window.__ttMeasure.setView(${799 * 96000}, 192000)`);
      await sleep(200);
      await page.click("row-3-remove-button");
      await sleep(100);
      same(JSON.stringify(await t.rowDivisions()), JSON.stringify([2, 4, 5, 6, 7]), "Remove commits at once");
      await sleep(900);
      await t.settled();
      // 26a, the failure half: a failed row fetch drops the row.
      await page.evaluate("window.__failIf = (request) => request.divisions.includes(8)");
      await t.addRow("8");
      await page.waitFor(`document.querySelector('[data-testid="error-text"]') !== null`, { label: "the failure" });
      await sleep(200);
      same(JSON.stringify(await t.rowDivisions()), JSON.stringify([2, 4, 5, 6, 7]), "the failed row is dropped");
      const alerts = await t.alerts();
      expect(alerts.some((line) => line.startsWith("Row change failed.")) && alerts.length >= 2, `alerts: ${JSON.stringify(alerts)}`);
      return `26a: Add 7 during a live window left the row tentative, then committed after its own fetch (the window's late answer changed nothing); 26b: Remove 3 during a live window committed at once; a failed fetch for 1/8 dropped the row with ${JSON.stringify(alerts)}`;
    });

    await check("N5", "Step 18, SC9, the worker failure paths: a worker failure during a window fetch shows internal-failure, latches, keeps the grid and tiles and leaves the page responsive; Add that needs a fetch is then refused at once", "CDP; a stub of the bridge's text entry that rejects after 500 ms (a worker failure, not a real one)", async () => {
      await t.open(measured.url);
      await t.setField("settings-bars-input", "1000");
      await t.updateGrid();
      await t.settled();
      await page.evaluate(`(() => { timetravelBridge.handleRequest = () => new Promise((_, reject) => setTimeout(() => reject(Object.assign(new Error("simulated worker failure"), { name: "Error" })), 500)); })()`);
      await page.evaluate(`window.__ttMeasure.setView(${499 * 96000}, 192000)`);
      await sleep(150);
      const frames = await page.evaluate(`new Promise((done) => { let n = 0; const start = performance.now(); const tick = () => { n += 1; if (performance.now() - start < 250) requestAnimationFrame(tick); else done(n); }; requestAnimationFrame(tick); })`);
      expect(frames >= 8, `animation frames while the call was pending: ${frames}`);
      await t.setField("add-row-input", "7");
      same(await page.evaluate(`${q("add-row-input")}.value`), "7", "typing while the window is pending");
      await page.waitFor(`document.querySelector('[data-testid="error-text"]') !== null`, { label: "the failure", timeout: 15000 });
      const alerts = await t.alerts();
      expect(alerts.some((line) => line.startsWith("The engine failed. Reload the page to try again.")), `alerts: ${JSON.stringify(alerts)}`);
      same(page.console.filter((entry) => String(entry.text ?? entry).includes("TimeTravel")).length, 1, `one console line: ${JSON.stringify(page.console)}`);
      const after = await t.hash();
      await page.click("add-row-button");
      await sleep(150);
      const refused = await t.alerts();
      expect(refused.some((line) => line.startsWith("The engine failed. Reload the page to try again.")), `Add refused with the latched wording: ${JSON.stringify(refused)}`);
      same(JSON.stringify(await t.rowDivisions()), JSON.stringify([2, 3, 4, 5, 6]), "no tentative row");
      same(await t.hash(), after, "the canvas is unchanged by the refused Add");
      return `a worker failure after 500 ms of a pending window: ${frames} animation frames meanwhile, typing worked; then "${alerts[0]}" with one console line, the rows and tiles stayed, and Add was refused at once with the same wording`;
    });

    await check("N6", "Step 18, scenarios 8b, 8c and 12, R4: a selected tick pins its bar's tile; a row the pinned tile cannot hold is asked about on its own; the selection is kept while the engine says it is reached; a row that never fits stays unchecked and the selection is kept with the unverified words", "CDP, real mouse clicks; the requests the page sent; the measurement build", async () => {
      await t.prepareZoomed(measured.url);
      await t.addRow("2490");
      await t.settled();
      same(JSON.stringify((await t.rowDivisions()).at(-1)), "2490", "the 1/2490 row is shown (dense at this view)");
      await t.clickTick("1/2", 12000);
      same(await t.frame(), "12000", "frame 12,000 selected");
      await sleep(400);
      await t.settled();
      const sent = await t.requests();
      const pin = sent.find((request) => request.divisions.length === 5 && request.startBar === 1 && request.barCount === 1 && sent.indexOf(request) > 0);
      expect(pin !== undefined, `the pinned tile's request (bar 1, rows 2 to 6): ${JSON.stringify(sent.map((r) => r.divisions))}`);
      const query = sent.filter((request) => request.divisions.length === 1 && request.divisions[0] === 2490);
      same(query.length, 1, "one membership query for the 1/2490 row alone");
      // 8b: Remove 1/2, 1/4 and 1/6: rows 3, 5 and 2490 remain; 2490 reaches frame 12,000 (12,000 / 24,000 x 2,490 = 1,245).
      for (const division of [2, 4, 6]) {
        await page.click(`row-${division}-remove-button`);
        await sleep(100);
      }
      await t.settled();
      same(await t.frame(), "12000", "the selection is kept: the engine says the 2490 row reaches it");
      same(await t.rowDescription(2490), "zoom in to see ticks", "no unverified words for a row the engine answered for");
      same((await t.requests()).filter((request) => request.divisions.length === 1 && request.divisions[0] === 2490).length, 1, "the query was not sent again");
      // 8c: a 24,000 row never fits on its own: unverified, and the selection is kept.
      await t.addRow("24000");
      await t.settled();
      await page.click("row-2490-remove-button");
      await sleep(150);
      await t.settled();
      same(await t.frame(), "12000", "the selection survives while rows 3, 5 and 24000 remain");
      for (const division of [3, 5]) {
        await page.click(`row-${division}-remove-button`);
        await sleep(100);
      }
      await t.settled();
      same(await t.frame(), "12000", "no row reaches it but 1/24000 could not be checked: the selection is retained");
      // U6 (FD S4, scenario 26): the state is announced once, when it begins, and says why the row cannot be
      // checked; a later row removal does not repeat it, so the status line at the end is the removal's own.
      const kept = (await t.live()).filter((line) => line.text.startsWith("Selection kept"));
      same(JSON.stringify(kept), JSON.stringify([{ role: "status", text: "Selection kept as unverified. Cannot be checked here: 1/24000 beat." }]), "the one announcement of the unverified state");
      expect((await t.rowDescription(24000)).includes("Not yet checked whether this row reaches the selected tick."), `row words: ${await t.rowDescription(24000)}`);
      return `selecting frame 12,000 sent the pinned tile (bar 1, rows 2 to 6) and one query for the 1/2490 row alone; after Remove 1/2, 1/4, 1/6 the selection stayed (the engine lists frame 12,000 for 1/2490) and the query was not repeated; with 1/24000 (never fits) as the only row left the selection was retained and announced once: "${kept[0].text}"`;
    });

    await check("N7", "Step 18, PD4a, SC5: an answer over the cap (a stub that rejects with AnswerTooLarge) fails only that request: the failure is shown once with Problem and Code, nothing latches, and the next window loads", "CDP; a stub of the bridge's text entry (the worker's own cap check is in the Node cases)", async () => {
      await t.open(measured.url);
      await t.setField("settings-bars-input", "1000");
      await t.updateGrid();
      await t.settled();
      const hash = await t.hash();
      await page.evaluate(`(() => { const real = timetravelBridge.handleRequest; window.__realHandle = real; timetravelBridge.handleRequest = () => Promise.reject(Object.assign(new Error("the answer is over the cap"), { name: "AnswerTooLarge" })); })()`);
      await t.setView(499 * 96000, 192000);
      await page.waitFor(`document.querySelector('[data-testid="error-text"]') !== null`, { label: "the failure" });
      const lines = await t.alerts();
      expect(lines.length >= 1 && !lines.some((line) => line.includes("Reload the page")), `a failure of this request only: ${JSON.stringify(lines)}`);
      same(page.console.length, 0, `console entries (a too-large answer is not a latch): ${JSON.stringify(page.console)}`);
      same(await t.rowDescription(2), "Ticks could not be loaded for these bars.", "the bars say so");
      await page.evaluate("timetravelBridge.handleRequest = window.__realHandle");
      await t.setView(699 * 96000, 192000);
      same(await t.rowDescription(2), "", "the next window loads: the bridge is still usable");
      return `a too-large answer for bars 442 to 560 was shown as ${JSON.stringify(lines)} with an empty console and no latch; the rows said "Ticks could not be loaded for these bars."; with the stub removed the window at bars 700 and 701 loaded`;
    });

    // ---- Step 20: the correctness evidence of monitoring-design.md -------------
    const gapUnlessWorker = () => {
      if (!page.workers) throw new Gap("this browser driver has no worker sessions");
    };
    const distFiles = (dir) => {
      const found = [];
      const walk = (path, prefix) => {
        for (const name of readdirSync(path)) {
          if (statSync(join(path, name)).isDirectory()) walk(join(path, name), `${prefix}${name}/`);
          else found.push(`${prefix}${name}`);
        }
      };
      walk(join(repositoryRoot, dir), "");
      return found;
    };
    // A session that makes the page and the worker do real work: Update grid at 1,000 bars, then
    // wheel notches at the centre (a close view of bar 500 needs a window the first one does not
    // hold) and a drag, a row added, a tick clicked.
    const busySession = async (url) => {
      await t.open(url);
      await t.setField("settings-bars-input", "1000");
      await t.updateGrid();
      await t.settled();
      for (let notch = 0; notch < 9; notch += 1) {
        await page.wheelCanvasAt("timeline-canvas", TRACK / 2 + LABEL, 100, -100);
        await sleep(30);
      }
      await t.settled();
      await page.dragCanvas("timeline-canvas", { x: LABEL + 300, y: 120 }, { x: LABEL + 400, y: 120 }, { steps: 10 });
      await t.settled();
      await t.addRow("7");
      await t.settled();
    };

    await check("X1", "Step 20, NFR9.3: every request of the page and of the worker goes to 127.0.0.1 and is for one of the viewer's own files; no storage area is used by the page or the worker", "CDP Network domain on the page and, through auto-attach, on the worker; Storage usage; the page's and the worker's storage APIs", async () => {
      gapUnlessWorker();
      await busySession(base);
      const seen = page.requests.filter((request) => !request.url.startsWith("data:"));
      const outside = seen.filter((request) => new URL(request.url).hostname !== "127.0.0.1");
      same(outside.length, 0, `requests to a host other than 127.0.0.1: ${JSON.stringify(outside)}`);
      if (!externalBase) {
        const own = new Set(distFiles("dist/viewer"));
        const unknown = seen.filter((request) => {
          const path = decodeURIComponent(new URL(request.url).pathname).replace(/^\//, "");
          return path !== "" && !own.has(path);
        });
        same(unknown.length, 0, `requests for a file that is not in dist/viewer: ${JSON.stringify(unknown)}`);
      }
      same(seen.some((request) => request.method !== "GET"), false, "every request is a GET");
      const pageStorage = await page.evaluate(`(async () => ({
        local: localStorage.length, session: sessionStorage.length, cookie: document.cookie,
        databases: (await indexedDB.databases()).length, caches: (await caches.keys()).length,
        serviceWorkers: (await navigator.serviceWorker.getRegistrations()).length,
      }))()`);
      same(JSON.stringify(pageStorage), JSON.stringify({ local: 0, session: 0, cookie: "", databases: 0, caches: 0, serviceWorkers: 0 }), "the page's storage areas");
      const quota = await page.send("Storage.getUsageAndQuota", { origin: new URL(base).origin });
      const usedTypes = (quota.usageBreakdown ?? []).filter((item) => item.usage > 0);
      same(usedTypes.length, 0, `storage types with usage for the origin: ${JSON.stringify(usedTypes)}`);
      const workerRequests = seen.filter((request) => request.source === "worker");
      const worker = await page.evaluateInWorker(`(async () => ({ databases: (await indexedDB.databases()).length, caches: (await caches.keys()).length, localStorage: typeof localStorage }))()`);
      const pageOnly = `page: ${seen.length - workerRequests.length} request(s) to 127.0.0.1, all for files of dist/viewer; storage: localStorage, sessionStorage, cookies, IndexedDB, Cache Storage, service workers and the origin's usage by type are all empty`;
      if (!worker.attached || workerRequests.length === 0) {
        throw new Gap(`${pageOnly}; the worker's own requests could not be observed (worker sessions attached: ${page.workersSeen}, worker requests seen: ${workerRequests.length})`);
      }
      same(JSON.stringify(worker.value), JSON.stringify({ databases: 0, caches: 0, localStorage: "undefined" }), "the worker's storage APIs");
      expect(workerRequests.some((request) => request.url.endsWith("timetravel_bridge_bg.wasm")), `the worker's own requests: ${JSON.stringify(workerRequests.map((request) => request.url))}`);
      return `${seen.length} requests in all, every one to 127.0.0.1 and a GET; ${workerRequests.length} came from the worker (${workerRequests.map((request) => request.url.split("/").slice(3).join("/")).join(", ")}); page and worker storage empty (no IndexedDB database, no cache, no cookie, no localStorage, no service worker; the origin's usage by type is zero)`;
    });

    await check("X2", "Step 20, NFR10.5: a full session writes nothing to the console of the page or of the worker; a probe line written in the worker is seen, so the worker's console is being observed", "CDP console, exceptions and log events of the page and of the worker session", async () => {
      gapUnlessWorker();
      await busySession(base);
      await t.clickTick("1/2", 12000).catch(() => {});
      same(page.console.length, 0, `console entries after a full session on the page and in the worker: ${JSON.stringify(page.console)}`);
      const probe = await page.evaluateInWorker(`console.log("worker console probe"); "written"`);
      if (!probe.attached) throw new Gap("no worker session was attached, so the worker's console could not be observed");
      for (let wait = 0; wait < 40 && !page.console.some((entry) => entry.source === "worker-console"); wait += 1) await sleep(25);
      const seen = page.console.filter((entry) => entry.source === "worker-console");
      same(seen.length, 1, `the probe in the worker's console: ${JSON.stringify(page.console)}`);
      same(seen[0].text, "worker console probe", "the probe text");
      page.console.length = 0;
      return "a full session (Update grid at 1,000 bars, nine wheel notches, a drag, an Add, a click) left the page's and the worker's console empty; a console.log written inside the worker was seen as a worker-console entry, which proves the worker's console is observed";
    });

    await check("X3", "Step 20, NFR6.1, NFR6.3, NFR6.4: focusing the Timeline adds no line to the status or alert region; its accessible name and description; it is one Tab stop and not a live region; its focus ring is visible", "CDP: the accessibility tree, real Tab presses, a MutationObserver on the two regions", async () => {
      await t.open(base);
      await t.updateGrid();
      await page.send("Accessibility.enable");
      const { nodes } = await page.send("Accessibility.getFullAXTree");
      const instructions = await page.evaluate(`document.getElementById("timeline-instructions").textContent`);
      const timeline = nodes.filter((node) => !node.ignored && node.name?.value === "Timeline" && !["heading", "StaticText", "InlineTextBox"].includes(node.role?.value));
      same(timeline.length, 1, `non-heading accessibility nodes named "Timeline": ${JSON.stringify(timeline.map((node) => node.role?.value))}`);
      const description = timeline[0].description?.value ?? "";
      same(description, instructions, "the accessible description is the instructions text");
      await t.clearLive();
      let visits = 0;
      let focusedAt = -1;
      const order = [];
      for (let stop = 0; stop < 60; stop += 1) {
        await page.press("Tab");
        const now = await t.active();
        order.push(now);
        if (now === "timeline-canvas") {
          visits += 1;
          focusedAt = stop;
          const ring = await page.evaluate(`(() => { const s = getComputedStyle(${q("timeline-canvas")}); return { style: s.outlineStyle, width: parseFloat(s.outlineWidth) }; })()`);
          expect(ring.style !== "none" && ring.width >= 2, `the Timeline's focus ring: ${JSON.stringify(ring)}`);
        }
        if (stop > 0 && now === "skip-link") break;
      }
      same(visits, 1, `Tab stops on the Timeline in one pass: ${order.join(" > ")}`);
      expect(focusedAt >= 0, "the Timeline was reached by Tab");
      const lines = await t.live();
      same(lines.length, 0, `status or alert lines added while Tabbing through the page and focusing the Timeline: ${JSON.stringify(lines)}`);
      same(await page.evaluate(`${q("timeline-canvas")}.closest("[aria-live], [role=status], [role=alert]") === null && !${q("timeline-canvas")}.hasAttribute("aria-live")`), true, "the Timeline is not a live region");
      return `the accessibility tree has one non-heading node named "Timeline" whose description is the ${instructions.length}-character instructions text; one Tab stop on it in a full pass (${order.length} stops: ${order.join(" > ")}); no line was added to the status or alert region on the way, including when it took focus; not a live region; the focus ring is at least 2 px`;
    });

    await check("X4", "Step 20, SC9, NFR10.12: a REAL WebAssembly trap inside the real module worker: the page stays responsive to pan, zoom and Update grid, one latch, one message, one console line", "CDP in Chrome; the server's override serves a test-only bridge module whose handleRequest runs a hand-assembled `unreachable` module for tempo 77 and the real engine for everything else", async () => {
      trapBridge.on = true;
      try {
        // The drawing that a failed update leaves on screen is the previous result, the grid with its border and
        // label at reduced strength (T10, drawn at the frame after the failure is applied). It is NOT the pixels the
        // canvas had before the update: an earlier form of this check compared the canvas with those pixels right
        // after the alert appeared, which raced that one legitimate redraw (it passed when the read came first and
        // failed when the redraw had happened: "d7681234:27006" before, "ff0fed8f:29558" after). The reference is
        // taken from an ordinary engine refusal of the same grid (tempo 0000000120 through the same module), once the
        // drawing has settled; the trap must leave exactly that drawing, which says the grid is kept.
        const settledHash = async () => {
          await page.evaluate("new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)))");
          let last = await t.hash();
          for (let wait = 0; wait < 40; wait += 1) {
            await sleep(60);
            const next = await t.hash();
            if (next === last) return next;
            last = next;
          }
          throw new Error("the drawing did not settle");
        };
        await t.open(base);
        await t.updateGrid();
        const beforeFailure = await settledHash();
        await t.setField("settings-tempo-input", "0000000120");
        await page.click("update-grid-button");
        await page.waitFor(`${q("error-text")}.textContent !== ""`, { label: "the ordinary refusal", timeout: 15000 });
        const previousResult = await settledHash();
        expect(previousResult !== beforeFailure, "an ordinary failed update draws the previous result (the reference differs from the plain grid)");
        await t.open(base);
        await t.updateGrid();
        same(await t.text("status-line"), "Grid updated.", "the first window went through the replacement module to the real engine");
        same(page.console.length, 0, `console before the trap: ${JSON.stringify(page.console)}`);
        same(await settledHash(), beforeFailure, "the grid before the trap is the same grid as the reference's");
        const callsBefore = await t.calls();
        await t.setField("settings-tempo-input", "77");
        await page.click("update-grid-button");
        await page.waitFor(`${q("error-text")}.textContent.startsWith("The engine failed.")`, { label: "the trap's message", timeout: 15000 });
        const message = await t.text("error-text");
        same(message, "The engine failed. Reload the page to try again. (internal-failure)", "the latched wording");
        same((await t.alerts()).length, 1, "one message");
        const lines = page.console.map((entry) => `${entry.source}/${entry.level}: ${entry.text}`);
        same(lines.length, 1, `console entries after the trap: ${JSON.stringify(lines)}`);
        expect(/^console\/error: TimeTravel: the engine call failed: .*RuntimeError.*unreachable/.test(lines[0]), `the one console line: ${lines[0]}`);
        const hash = await settledHash();
        same(hash, previousResult, "the grid on screen is kept: exactly the previous result an ordinary failed update leaves");
        // Responsive: zoom by button, zoom by wheel, pan by drag, and Update grid again.
        await page.click("zoom-in-button");
        await sleep(120);
        const zoomed = await t.hash();
        expect(zoomed !== hash, "Zoom in still changes the view");
        await page.wheelCanvasAt("timeline-canvas", LABEL + 200, 100, -100);
        await sleep(120);
        const wheeled = await t.hash();
        expect(wheeled !== zoomed, "the wheel still zooms");
        await page.dragCanvas("timeline-canvas", { x: LABEL + 300, y: 120 }, { x: LABEL + 200, y: 120 }, { steps: 6 });
        await sleep(120);
        expect((await t.hash()) !== wheeled, "a drag still pans");
        const frames = await page.evaluate(`new Promise((done) => { let n = 0; const start = performance.now(); const tick = () => { n += 1; if (performance.now() - start < 300) requestAnimationFrame(tick); else done(n); }; requestAnimationFrame(tick); })`);
        expect(frames >= 10, `animation frames in 300 ms after the trap: ${frames}`);
        await page.click("update-grid-button");
        await sleep(200);
        same(await t.text("error-text"), message, "Update grid again shows the latched wording");
        same((await t.alerts()).length, 1, "still one message line");
        same(page.console.length, 1, "no second console line");
        same((await t.calls()) - callsBefore, 1, "only the trapping request reached the bridge; none after the latch");
        const replaced = page.requests.some((request) => request.source === "worker" && request.url.endsWith("/bridge/real-glue.js"));
        const via = page.workersSeen > 0 ? (replaced ? "the worker session saw the replacement module import the real glue (the trap ran in the real module worker)" : "a worker session was attached but did not report the replacement module's import") : "no worker session could be attached, so the worker's own requests were not observed";
        return `Update grid with tempo 77 trapped (real \`unreachable\`): "${message}"; console: ${lines[0]}; the grid stayed; Zoom in, the wheel and a drag still changed the view; ${frames} animation frames in 300 ms; Update grid again showed the same wording with no second console line and no bridge call; ${via}`;
      } finally {
        trapBridge.on = false;
      }
    });

    await check("X5", "Step 20, SC9: a worker START failure (the server answers 500 for the bridge's .wasm file): the page stays responsive, one latch, one message, one console line", "CDP in Chrome; a local server that fails one file; the real module worker", async () => {
      failWasm.on = true;
      try {
        await t.open(base);
        await page.click("update-grid-button");
        await page.waitFor(`${q("error-text")}.textContent !== ""`, { label: "the failed-start message", timeout: 15000 });
        const message = await t.text("error-text");
        same(message, "The engine could not start in the browser. Reload the page to try again. (internal-failure)", "the failed-start wording");
        same((await t.alerts()).length, 1, "one message");
        const guard = page.console.filter((entry) => entry.source === "console");
        same(guard.length, 1, `console API entries: ${JSON.stringify(page.console)}`);
        expect(guard[0].text.startsWith("TimeTravel: the engine could not start:"), `console: ${guard[0].text}`);
        same(page.console.some((entry) => entry.source === "worker-console" || entry.source === "worker-exception"), false, `the worker wrote to its console or threw: ${JSON.stringify(page.console)}`);
        const frames = await page.evaluate(`new Promise((done) => { let n = 0; const start = performance.now(); const tick = () => { n += 1; if (performance.now() - start < 300) requestAnimationFrame(tick); else done(n); }; requestAnimationFrame(tick); })`);
        expect(frames >= 10, `animation frames in 300 ms after the failed start: ${frames}`);
        await t.setField("settings-tempo-input", "121");
        same(await page.evaluate(`${q("settings-tempo-input")}.value`), "121", "typing still works");
        await page.click("zoom-in-button");
        await page.click("update-grid-button");
        await sleep(200);
        same(await t.text("error-text"), message, "Update grid again shows the same wording");
        same((await t.alerts()).length, 1, "still one message line");
        same(guard.length, page.console.filter((entry) => entry.source === "console").length, "no second console line");
        return `"${message}"; the guard's one console line "${guard[0].text}"; ${frames} animation frames in 300 ms; typing and the buttons still worked; a second Update grid showed the same wording with no new console line; the browser's own log entries about the deliberately failed file: ${page.console.filter((entry) => entry.source !== "console").length}`;
      } finally {
        failWasm.on = false;
      }
    });

    await check("X6", "Step 20, NFR4.4, PD10: the measurement build writes the ten marks with their details and answers __ttMeasure.memory(); the shipped page has none of them", "CDP; performance.getEntriesByType('mark') on the measurement build and on the shipped build", async () => {
      await t.open(measured.url);
      await t.setField("settings-bars-input", "1000");
      await t.updateGrid();
      await t.settled();
      await page.evaluate(`window.__ttMeasure.setView(${499 * 96000}, 192000)`);
      await sleep(300);
      await t.settled();
      const marks = await page.evaluate(`performance.getEntriesByType("mark").filter((m) => m.name.startsWith("tt:")).map((m) => ({ name: m.name, at: m.startTime, detail: m.detail }))`);
      const names = new Set(marks.map((mark) => mark.name));
      const ten = ["tt:request-wanted", "tt:request-sent", "tt:response-received", "tt:parsed", "tt:applied", "tt:first-draw", "tt:draw-start", "tt:draw-end", "tt:worker-created", "tt:worker-ready"];
      same(JSON.stringify(ten.filter((name) => !names.has(name))), "[]", "marks missing");
      const first = (name) => marks.find((mark) => mark.name === name);
      const windowReceived = marks.filter((mark) => mark.name === "tt:response-received" && mark.detail.kind === "window");
      expect(windowReceived.length >= 1, "a window's tt:response-received");
      const windowMark = windowReceived[0];
      expect(windowMark.detail.bytes > 100000, `the window's response bytes: ${windowMark.detail.bytes}`);
      expect(typeof windowMark.detail.engineMs === "number" && windowMark.detail.engineMs >= 0, `engineMs: ${windowMark.detail.engineMs}`);
      const windowParsed = marks.find((mark) => mark.name === "tt:parsed" && mark.detail.id === windowMark.detail.id);
      expect(windowParsed && windowParsed.detail.positions > 1000 && windowParsed.detail.bytes === windowMark.detail.bytes, `tt:parsed detail: ${JSON.stringify(windowParsed?.detail)}`);
      const sentBefore = marks.filter((mark) => mark.name === "tt:request-sent" && mark.at <= windowMark.at).pop();
      const wantedBefore = marks.filter((mark) => mark.name === "tt:request-wanted" && mark.at <= sentBefore.at).pop();
      const appliedMark = marks.find((mark) => mark.name === "tt:applied" && mark.detail.id === windowMark.detail.id);
      const firstDraw = marks.find((mark) => mark.name === "tt:first-draw" && appliedMark && mark.at >= appliedMark.at);
      const order = [wantedBefore?.at, sentBefore?.at, windowMark.at, windowParsed.at, appliedMark?.at, firstDraw?.at];
      expect(order.every((value, index) => typeof value === "number" && (index === 0 || value >= order[index - 1])), `the marks of one window are in order (wanted, sent, received, parsed, applied, first draw): ${JSON.stringify(order)}`);
      expect(first("tt:worker-created").at <= first("tt:worker-ready").at, "tt:worker-created comes before tt:worker-ready");
      const memory = await page.evaluate(`window.__ttMeasure.memory()`);
      expect(memory.viewerLinearBytes > 1000000 && memory.bridgeLinearBytes > 100000, `memory: ${JSON.stringify(memory)}`);
      expect(memory.tileCount >= 2 && memory.pinned === false, `tiles: ${JSON.stringify(memory)}`);
      expect(await page.evaluate(`typeof window.__ttBridgeMemoryBytes === "function"`), "__ttBridgeMemoryBytes exists on the page");
      await t.open(base);
      await t.updateGrid();
      const shippedMarks = await page.evaluate(`performance.getEntriesByType("mark").filter((m) => m.name.startsWith("tt:")).length`);
      same(shippedMarks, 0, "tt: marks on the shipped page");
      same(await page.evaluate(`[typeof window.__ttMeasure, typeof window.__ttBridgeMemoryBytes, ${q("timeline-canvas")}.hasAttribute("data-draw-count")].join(",")`), "undefined,undefined,false", "hook, accessor and draw count on the shipped page");
      return `all ten marks were written (${marks.length} in the session); the 119-bar window's response was ${windowMark.detail.bytes} bytes and ${windowParsed.detail.positions} positions, engineMs ${windowMark.detail.engineMs.toFixed(2)}; marks in order; memory() read ${JSON.stringify(memory)}; the shipped page has no tt: mark, no hook, no accessor and no draw count`;
    });

    // ---- Accessibility checklist -------------------------------------------
    await check("AX-01/03/04", "Headings, page language and visible labels (AX-01, AX-03, AX-04)", "DOM inspection", async () => {
      await t.open(base);
      const info = await page.evaluate(`({
        lang: document.documentElement.lang,
        headings: [...document.querySelectorAll("h1,h2,h3")].map((h) => h.tagName + " " + h.textContent),
        unlabelled: [...document.querySelectorAll("input, select")].filter((e) => !e.closest("label") || !e.closest("label").textContent.trim()).length,
        labels: [...document.querySelectorAll("label")].map((l) => l.textContent.trim()),
      })`);
      same(info.lang, "en", "page language");
      same(info.headings[0], "H1 TimeTravel", "h1");
      same(info.unlabelled, 0, "fields without a visible label");
      return `lang=${info.lang}; headings: ${info.headings.join("; ")}; labels: ${info.labels.join(", ")}`;
    });

    await check("AX-13", "A typed +, - or 0 in a settings field goes into the field and never zooms the view (AX-13)", "CDP, real key events", async () => {
      await t.prepareZoomed(base);
      const hash = await t.hash();
      await page.evaluate(`(() => { const e = ${q("settings-tempo-input")}; e.focus(); e.select(); })()`);
      for (const key of ["+", "-", "0", "="]) await page.press(key);
      await sleep(150);
      same(await t.hash(), hash, "canvas after typing + - 0 =");
      const value = await page.evaluate(`${q("settings-tempo-input")}.value`);
      expect(value.length > 0, "nothing was typed");
      return `typed into the Tempo field: "${value}"; the canvas (zoom) is unchanged`;
    });

    await check("AX-15", "Focus is visible on every interactive element: an outline of at least 2 px (AX-15)", "CDP Tab presses, computed style of each stop", async () => {
      await t.open(base);
      const stops = [];
      for (let stop = 0; stop < 12; stop += 1) {
        await page.press("Tab");
        const style = await page.evaluate(`(() => { const e = document.activeElement; const s = getComputedStyle(e); return { id: e.getAttribute("data-testid"), style: s.outlineStyle, width: parseFloat(s.outlineWidth), color: s.outlineColor }; })()`);
        stops.push(style);
      }
      const named = stops.filter((stop) => stop.id);
      expect(named.length >= 12, `only ${named.length} named stops in 12 Tabs: ${JSON.stringify(stops)}`);
      const weak = named.filter((stop) => stop.style === "none" || stop.width < 2);
      same(weak.length, 0, `stops with no 2 px outline: ${JSON.stringify(weak)}`);
      return `12 Tab stops, each with an outline of ${[...new Set(named.map((stop) => `${stop.width}px ${stop.style}`))].join(", ")}: ${named.map((stop) => stop.id).join(", ")}`;
    });

    await check("AX-16", "A focused tick, a selected tick and one that is both ([X]) look different (AX-16)", "CDP; canvas pixels of four states (and PNGs with --shots)", async () => {
      await t.prepareZoomed(base);
      const none = await t.hash();
      await page.evaluate(`${q("timeline-canvas")}.focus()`);
      await sleep(80);
      for (let step = 0; step < 4; step += 1) await page.press("ArrowDown"); // 1/6 row, frame 0
      await page.press("ArrowRight"); // frame 4,000
      await sleep(80);
      const focusedOnly = await t.hash();
      if (withShots) await page.screenshot("viewer-focused-4000.png");
      await page.press("Enter");
      await sleep(80);
      const both = await t.hash();
      if (withShots) await page.screenshot("viewer-focused-and-selected-4000.png");
      await page.press("ArrowRight"); // focus moves on to frame 8,000 of the 1/6 row; selection stays at 4,000
      await sleep(80);
      const selectedOnly = await t.hash();
      if (withShots) await page.screenshot("viewer-selected-4000-focus-elsewhere.png");
      const states = { none, focusedOnly, both, selectedOnly };
      same(new Set(Object.values(states)).size, 4, `canvas hashes: ${JSON.stringify(states)}`);
      return "four canvas states (nothing, focus only, focus and selection together, selection only) are all pixel-different";
    });

    await check("AX-18", "The selection is kept through zoom out and Fit range (AX-18)", "CDP", async () => {
      await t.prepareZoomed(base);
      await t.clickTick("1/6", 4000);
      await page.click("zoom-out-button");
      await sleep(80);
      same(await t.frame(), "4000", "after Zoom out");
      await page.click("fit-range-button");
      await sleep(80);
      same(await t.frame(), "4000", "after Fit range");
      return "frame 4,000 stayed in the inspector through Zoom out and Fit range";
    });

    await check("AX-20/21/22/25", "Text readout, focus line and status in text, announced by role; an error is never colour alone (AX-20, AX-21, AX-22, AX-25)", "DOM inspection after real interaction", async () => {
      await t.prepareZoomed(base);
      await t.clickTick("1/5", 4800);
      const readout = await page.evaluate(`({
        position: ${q("inspector-position")}.textContent, exact: ${q("inspector-exact-position")}.textContent,
        elapsed: ${q("inspector-elapsed")}.textContent, frame: ${q("inspector-frame")}.textContent, shared: ${q("inspector-shared-by")}.textContent,
        focus: ${q("inspector-focus-line")}.textContent, live: ${q("inspector-focus-line")}.getAttribute("aria-live"),
      })`);
      expect(readout.position.startsWith("Bar 1, beat 1"), `position: ${readout.position}`);
      expect(readout.focus.startsWith("Keyboard focus: "), `focus line: ${readout.focus}`);
      await t.setField("settings-tempo-input", "abc");
      await page.click("update-grid-button");
      await page.waitFor(`${q("error-text")}.textContent !== ""`);
      const roles = await page.evaluate(`({
        statusRole: ${q("status-line")}.getAttribute("role"), alertRole: ${q("error-line")}.getAttribute("role"),
        mark: ${q("error-line")}.querySelector(".status-mark").textContent, text: ${q("error-text")}.textContent,
      })`);
      same(roles.statusRole, "status", "status role");
      same(roles.alertRole, "alert", "error role");
      expect(roles.mark.includes("!") && roles.text.length > 0 && roles.text.includes("(invalid-field)"), `error line: ${JSON.stringify(roles)}`);
      return `readout: ${readout.position} | ${readout.exact} | ${readout.elapsed} | frame ${readout.frame} | shared by ${readout.shared} | focus line "${readout.focus}" (aria-live=${readout.live}); error line carries a "!" mark, the message and the code as text, role=alert; status role=status`;
    });

    await check("AX-27/28", "Contrast, a design aim (AX-27, AX-28): text and graphic colours against their backgrounds, light and dark themes", "computed styles; WCAG relative-luminance formula", async () => {
      const measureTheme = async (theme) => {
        await page.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: theme }] });
        await t.open(base);
        await t.setField("settings-tempo-input", "abc");
        await page.click("update-grid-button");
        await page.waitFor(`${q("error-text")}.textContent !== ""`);
        return page.evaluate(`(() => {
          const rgb = (c) => c.match(/[\\d.]+/g).slice(0, 3).map(Number);
          const lum = (c) => { const f = (v) => { v /= 255; return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }; return 0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2]); };
          const ratio = (a, b) => { const [hi, lo] = [lum(a), lum(b)].sort((x, y) => y - x); return (hi + 0.05) / (lo + 0.05); };
          const background = (el) => { for (let n = el; n; n = n.parentElement) { const c = getComputedStyle(n).backgroundColor; const m = c.match(/[\\d.]+/g); if (m && (m.length < 4 || Number(m[3]) > 0)) return rgb(c); } return [255, 255, 255]; };
          const roles = { "h1": "h1", "label": "label", "tempo input": '[data-testid="settings-tempo-input"]', "Update grid": '[data-testid="update-grid-button"]', "error line": '[data-testid="error-text"]', "inspector heading": "#inspector-heading", "inspector text": '[data-testid="inspector-focus-line"]' };
          const text = {};
          for (const [name, selector] of Object.entries(roles)) { const el = document.querySelector(selector); text[name] = ratio(rgb(getComputedStyle(el).color), background(el)).toFixed(2); }
          const root = getComputedStyle(document.documentElement);
          const token = (name) => { const hex = root.getPropertyValue(name).trim(); const n = parseInt(hex.slice(1), 16); return [(n >> 16) & 255, (n >> 8) & 255, n & 255]; };
          const page = token("--bg");
          const graphic = {};
          for (const name of ["--tick", "--selected", "--focus", "--border"]) graphic[name] = ratio(token(name), page).toFixed(2);
          return { text, graphic };
        })()`);
      };
      const light = await measureTheme("light");
      const dark = await measureTheme("dark");
      await page.send("Emulation.setEmulatedMedia", { features: [] });
      const lowText = [...Object.entries(light.text), ...Object.entries(dark.text)].filter(([, value]) => Number(value) < 4.5);
      const lowGraphic = [...Object.entries(light.graphic), ...Object.entries(dark.graphic)].filter(([, value]) => Number(value) < 3);
      return `design aim, not a gate. Text (target 4.5:1) light ${JSON.stringify(light.text)} dark ${JSON.stringify(dark.text)}; graphics (target 3:1) light ${JSON.stringify(light.graphic)} dark ${JSON.stringify(dark.graphic)}; below target: ${JSON.stringify([...lowText, ...lowGraphic])}`;
    });

    await check("AX-29", "Usable at 1024 CSS pixels wide (AX-29)", "CDP device metrics", async () => {
      await page.send("Emulation.setDeviceMetricsOverride", { width: 1024, height: 800, deviceScaleFactor: 1, mobile: false });
      try {
        await t.prepareZoomed(base);
        const widths = await page.evaluate(`({ scroll: document.scrollingElement.scrollWidth, client: document.scrollingElement.clientWidth })`);
        expect(widths.scroll <= widths.client, `the page scrolls sideways at 1024 px: ${JSON.stringify(widths)}`);
        await t.clickTick("1/6", 4000);
        same(await t.frame(), "4000", "selecting at 1024 px");
        return `no sideways scroll at 1024 px (scrollWidth ${widths.scroll}, clientWidth ${widths.client}); a click still selects frame 4,000`;
      } finally {
        await page.send("Emulation.clearDeviceMetricsOverride");
      }
    });

    if (withShots) {
      await t.prepareZoomed(base);
      await page.screenshot("viewer-first-beat.png");
      await t.open(base);
      await t.updateGrid();
      await page.screenshot("viewer-overview.png");
    }
  } finally {
    await page.close();
    shipped.server.close();
    measured.server.close();
  }
  return browser;
}

/**
 * The injection report (checkpoint 4b-i): for each scenario of the U6 functional design that the injection or the
 * measurement build can drive, the check ids that cover it, its result, and the stage a held request reached; then
 * the scenarios that run only as logic tests and the ones the page cannot reach, with the reason.
 */
function printInjectionReport() {
  const outcome = (ids) => {
    const found = ids.map((id) => results.find((result) => result.id === id));
    if (found.some((result) => !result)) return "not run";
    if (found.some((result) => result.pass === false)) return "FAILED";
    if (found.some((result) => result.pass === null)) return "not run";
    return "passed";
  };
  const stage = (ids) => ids.map((id) => stageNotes.get(id)).filter(Boolean).join(" | ") || "n/a";
  const rows = [
    ["13", ["IJ1", "IJ2", "IJ3"], "the reveal of bar 561 and one window request, at each stage"],
    ["14", ["IJ1", "IJ2", "IJ3"], "the move completes after the release, announced once"],
    ["15", ["IJ4a", "IJ4b", "IJ4c"], "Left invalidates the move; the late answer moves nothing"],
    ["16", ["IJ4a", "IJ4b", "IJ4c"], "a blur (Tab) invalidates the move"],
    ["19", ["IJ5"], "a refused window (failNextWindow): the alert, the move dropped, no N7 line, no latch"],
    ["19g", ["IJ5"], "the reason once on a later Right, a repeat silent, the failed window never resent"],
    ["19h(c)", ["IJ6"], "an older window failure does not suppress the N7 line"],
    ["20", ["IJ1"], "a second Right while waiting: one request only"],
    ["44", ["IJ4a", "IJ4b", "IJ4c"], "wheel, drag, scrollbar click and thumb drag, Zoom in, Zoom out and Fit each invalidate the move"],
    ["48", ["IJ8"], "a status stop at the loaded window's edge: Beyond bar 120, reveal, load, complete"],
    ["49", ["IJ8"], "a status stop in an unheld bar: the reveal is the origin point, waits silently, completes"],
    ["52", ["IJ9"], "RangeEnd in both directions: silent, no request (the other outcomes: 13, 14, 15 to 19, 48, 49)"],
    ["eligibility", ["IJ7"], "row, pin and membership requests leave an arm armed; count() arithmetic; clear() keeps count()"],
  ];
  const lines = ["", "INJECTION SCENARIO REPORT (the measurement build; each stage is read by the held request's id from the marks and __ttMeasure.gate())"];
  for (const [scenario, ids, what] of rows) lines.push(`  ${outcome(ids).padEnd(7)} scenario ${scenario.padEnd(11)} ${ids.join("+").padEnd(16)} ${what}\n          stage reached: ${stage(ids)}`);
  lines.push(
    "  Covered on the page WITHOUT the injection (checks KB5 and PM1 to PM4, the same scenarios by U5's older check stubs): 19a, 19f, 19e (and 47, first half).",
    "  LOGIC TESTS ONLY (native, crates/timetravel-viewer-core/tests): 17 and 18 (an Update grid or a Remove cannot be pressed without blurring the canvas, scenario 16); 19h (a), (b), (d) (a row, pin or membership failure, an unrelated window failure, a map cleared by a new epoch, row_list_changed or drop_tentative_row: the injection fails plain windows only); the deferred queued line when a selection announcement shares the batch; a stalled wait (target Waiting with nothing outstanding).",
    "  NOT REACHABLE ON THE PAGE: 19b, 19c, 19d (the focused tick's own row cannot be OverBudget: such a row has no ticks, so no Right press starts on it; 19f is the page's form of it); 50 and 51 (a window that holds exactly the anchor's bar but not the next one cannot be produced: the planner's windows are up to 119 bars wide, centred on the view, so a re-target, `retargets` above 0, never happens on the page; the field is read as 0 in IJ1, IJ2, IJ3 and IJ8); a separate PLANNED stage (the planner and pump run in one animation frame: the waiting slot is where planned and queued meet).",
    "",
  );
  process.stdout.write(`${lines.join("\n")}\n`);
}

const browser = await run();
const failed = results.filter((result) => result.pass === false);
process.stdout.write(`Browser: ${browser} (headless, driven with real mouse and key events)\n\n`);
for (const result of results) {
  const mark = result.pass === null ? "SKIP" : result.pass ? "PASS" : "FAIL";
  process.stdout.write(`${mark}  ${result.id}  ${result.name}\n      how: ${result.how}\n      ${result.pass === null ? "note" : result.pass ? "saw" : "FAILED"}: ${result.detail}\n`);
}
const skipped = results.filter((result) => result.pass === null).length;
process.stdout.write(`\n${results.length - failed.length - skipped} of ${results.length} checks passed${skipped ? `, ${skipped} not run` : ""}${failed.length ? `; failed: ${failed.map((result) => result.id).join(", ")}` : ""}\n`);
printInjectionReport();
process.exitCode = failed.length === 0 ? 0 : 1;
