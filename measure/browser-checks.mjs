// The browser checks of B1 checkpoint 4 (plan Step 20): the DOM-level checks and
// the manual checklist of unit-test-instructions.md and the accessibility
// checklist, driven in headless Chrome with real mouse and keyboard events over
// the DevTools protocol (measure/cdp.mjs). Not part of scripts/check.sh.
//
//   trunk build --release --offline                                        (dist/viewer)
//   trunk build --release --offline --features measure --dist dist/viewer-measure
//   node measure/browser-checks.mjs [--shots]
//
// It serves dist/viewer and dist/viewer-measure on 127.0.0.1 (free ports, for the
// length of the run), prints one line per check (pass or FAIL, with what was
// seen), and exits 1 if any check failed. --shots also saves PNGs of the canvas
// into target/measure-scratch/ (git-ignored).
//
// Stubs: a simulated trap and a simulated failed start replace members of the
// page's global `timetravelBridge` object (the bridge guard's replaceable seam);
// one failed start is also made for real by serving a 500 for the bridge's
// .wasm file. The scripts say which is which in each result.

import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";

import { browserKind, launchBrowser } from "./browsers.mjs";
import { sleep } from "./cdp.mjs";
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
const TRACK = 720;
const RULER = 56;
const ROW = 36;
const ROWS = { "1/2": 0, "1/3": 1, "1/4": 2, "1/5": 3, "1/6": 4 };
const SPAN_FIRST_BEAT = 24000;
const tickPoint = (row, frame, span = SPAN_FIRST_BEAT) => ({ x: LABEL + (frame / span) * TRACK, y: RULER + ROWS[row] * ROW + ROW / 2 });

const results = [];
const failWasm = { on: false };
let activePage = { cannotRun: {} };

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
    results.push({ id, name, pass: false, detail: error.message, how });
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
  // Counts every call of the bridge's text entry (and what each was given),
  // without changing what it does. Set on the loader's own assignment.
  let current;
  window.__calls = [];
  Object.defineProperty(globalThis, "timetravelBridge", {
    configurable: true,
    get() { return current; },
    set(value) {
      current = value;
      if (value && !value.__counted) {
        const handle = value.handleRequest;
        value.handleRequest = (text) => { window.__calls.push(text); return handle.call(value, text); };
        value.__counted = true;
      }
    },
  });
})()`;

const q = (id) => `document.querySelector('[data-testid="${id}"]')`;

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
      await page.navigate(base);
      await page.waitFor(`document.querySelector('[data-testid="timeline-canvas"]') !== null && typeof timetravelBridge !== "undefined"`, { label: "the viewer" });
      await page.evaluate("timetravelBridge.whenReady().then(() => true)");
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
  };
  return tools;
}

// ---------------------------------------------------------------------------
// The checks
// ---------------------------------------------------------------------------

async function run() {
  const shipped = await startServer({
    mounts: [["/", join(repositoryRoot, "dist", "viewer")]],
    isolated: false,
    override: (path) => (failWasm.on && path.endsWith("timetravel_bridge_bg.wasm") ? { status: 500, body: "forced failure" } : null),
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
      for (let stop = 0; stop < 8; stop += 1) {
        await page.press("Tab");
        order.push(await t.active());
      }
      same(order.at(-1), "update-grid-button", "the eighth Tab stop");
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
      await page.press("Tab");
      order.push(await t.active());
      await page.press("Tab");
      order.push(await t.active());
      await page.press("Tab");
      order.push(await t.active());
      same(order.at(-1), "timeline-canvas", "the Tab stop after Fit range");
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

    // ---- Settings, errors and the newest-only rule --------------------------
    await check("Z1", "Zoom clamps (W9): a fourth Zoom in changes nothing; three Zoom out presses and Fit range both return the overview", "CDP, real mouse clicks, canvas pixels", async () => {
      await t.open(base);
      await t.updateGrid();
      const overview = await t.hash();
      await t.zoomIn(3);
      const firstBeat = await t.hash();
      expect(firstBeat !== overview, "three Zoom in presses did not change the view");
      await page.click("zoom-in-button");
      await sleep(150);
      same(await t.hash(), firstBeat, "a fourth Zoom in press");
      for (let press = 0; press < 3; press += 1) await t.clickAndWait("zoom-out-button");
      same(await t.hash(), overview, "after three Zoom out presses");
      await page.click("zoom-out-button");
      await sleep(150);
      same(await t.hash(), overview, "a fourth Zoom out press");
      await t.zoomIn(3);
      await t.clickAndWait("fit-range-button");
      same(await t.hash(), overview, "after Fit range");
      return "overview -> 3 x Zoom in (first beat) -> a 4th Zoom in changes nothing -> 3 x Zoom out gives the overview again, a 4th Zoom out changes nothing; Fit range from the first beat gives the overview (identical canvas pixels)";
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
      same(await t.hash(), hash, "canvas after the error (grid, viewport, selection)");
      same(await page.evaluate(`${q("settings-tempo-input")}.value`), "abc", "typed tempo kept");
      same(await t.active(), "update-grid-button", "focus after the error");
      await t.setField("settings-tempo-input", "120");
      await t.setField("settings-start-bar-input", "abc");
      const callsBefore = await t.calls();
      await page.click("update-grid-button");
      await page.waitFor(`${q("error-text")}.textContent.startsWith("Settings problem.")`, { label: "the settings problem" });
      const problem = await t.text("error-text");
      same(await t.calls(), callsBefore, "bridge calls during a settings problem");
      same(await t.frame(), "4800", "selection after the settings problem");
      same(await t.hash(), hash, "canvas after the settings problem");
      return `engine error "${error}"; settings problem "${problem}" with no engine call; frame 4,800 still selected and the canvas unchanged; focus on ${await t.active()}`;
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

    await check("E3", "Update grid stays enabled and focused while a request is pending (BR7.3); the newest press wins and a stale answer is ignored", "CDP; a delayed answer from a stub of the bridge's ready promise", async () => {
      await t.open(base);
      await page.evaluate(`(() => {
        const real = timetravelBridge.handleRequest;
        let started = 0;
        timetravelBridge.whenReady = () => { started += 1; const mine = started; return new Promise((done) => setTimeout(() => done(null), mine === 1 ? 900 : 20)); };
        window.__errorDoc = (message) => {
          const doc = JSON.parse(real(JSON.stringify({ ...${JSON.stringify(fixtureRequest)}, tempo: { value: "abc", note: "quarter" } })));
          doc.message = message;
          return JSON.stringify(doc);
        };
        timetravelBridge.handleRequest = (text) => (text.includes('"120.0"') ? window.__errorDoc("STALE ANSWER: SHOULD NEVER BE SHOWN") : real(text));
      })()`);
      await t.setField("settings-tempo-input", "120.0");
      await page.click("update-grid-button");
      await sleep(100);
      same(await t.text("status-line"), "Updating grid...", "status while pending");
      same(await page.evaluate(`${q("update-grid-button")}.disabled`), false, "Update grid disabled while pending");
      same(await t.active(), "update-grid-button", "focus while pending");
      await t.setField("settings-tempo-input", "120");
      await page.click("update-grid-button");
      await page.waitFor(`${q("status-line")}.textContent === "Grid updated."`, { label: "the newest answer" });
      await sleep(1200);
      same(await t.text("status-line"), "Grid updated.", "status after the stale answer arrived");
      same(await t.text("error-text"), "", "error text after the stale answer arrived");
      same(page.console.length, 0, "console entries");
      return "while pending: status 'Updating grid...', Update grid enabled and focused; the newest press's result shows 'Grid updated.' and the older press's late error answer (900 ms) never appeared";
    });

    // ---- Literal text -------------------------------------------------------
    await check("T1", "Engine and error text containing markup characters is shown literally (NFR10.9)", "CDP; an engine error whose message is markup (stub of the bridge's text entry) and typed markup", async () => {
      await t.open(base);
      const markup = `<img src=x onerror="window.__xss=1"> <b>bold</b> &amp; <script>window.__xss=2</script>`;
      await page.evaluate(`(() => {
        const real = timetravelBridge.handleRequest;
        const doc = () => { const d = JSON.parse(real(JSON.stringify({ ...${JSON.stringify(fixtureRequest)}, tempo: { value: "abc", note: "quarter" } }))); d.message = ${JSON.stringify(markup)}; return JSON.stringify(d); };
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
      return `lang=${info.lang}; headings: ${info.headings.join("; ")}; labels: ${info.labels.join(", ")}. U1 note: the mock-up's "Timeline settings" h2 and the skip link, landmark regions and Add/Remove controls belong to U5 and U6`;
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

const browser = await run();
const failed = results.filter((result) => result.pass === false);
process.stdout.write(`Browser: ${browser} (headless, driven with real mouse and key events)\n\n`);
for (const result of results) {
  const mark = result.pass === null ? "SKIP" : result.pass ? "PASS" : "FAIL";
  process.stdout.write(`${mark}  ${result.id}  ${result.name}\n      how: ${result.how}\n      ${result.pass === null ? "note" : result.pass ? "saw" : "FAILED"}: ${result.detail}\n`);
}
const skipped = results.filter((result) => result.pass === null).length;
process.stdout.write(`\n${results.length - failed.length - skipped} of ${results.length} checks passed${skipped ? `, ${skipped} not run` : ""}${failed.length ? `; failed: ${failed.map((result) => result.id).join(", ")}` : ""}\n`);
process.exit(failed.length === 0 ? 0 : 1);
