// A tiny Chrome DevTools Protocol client for the measurement and browser-check
// scripts. Node standard library only (the built-in WebSocket needs Node 22 or
// later); no browser-automation package is installed (plan decision 1).
//
// It starts Chrome headless with a throw-away profile inside the repository
// (target/measure-scratch/, git-ignored), talks to it over the debugging port
// that Chrome opens on 127.0.0.1, and drives the page with trusted input events
// (Input.dispatchMouseEvent and Input.dispatchKeyEvent), the same events a
// person's mouse and keyboard produce.

import { spawn } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const scratchRoot = resolve(here, "..", "target", "measure-scratch");

export const CHROME = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";

const sleep = (milliseconds) => new Promise((done) => setTimeout(done, milliseconds));
export { sleep };

const KEYS = {
  ArrowLeft: { code: "ArrowLeft", windowsVirtualKeyCode: 37 },
  ArrowUp: { code: "ArrowUp", windowsVirtualKeyCode: 38 },
  ArrowRight: { code: "ArrowRight", windowsVirtualKeyCode: 39 },
  ArrowDown: { code: "ArrowDown", windowsVirtualKeyCode: 40 },
  Enter: { code: "Enter", windowsVirtualKeyCode: 13, text: "\r" },
  Tab: { code: "Tab", windowsVirtualKeyCode: 9 },
  Space: { code: "Space", windowsVirtualKeyCode: 32, text: " ", key: " " },
  Home: { code: "Home", windowsVirtualKeyCode: 36 },
  End: { code: "End", windowsVirtualKeyCode: 35 },
  // The view keys of Bolt 6 (FD K1). `+` and `=` are the same physical key; the
  // keypad keys have the same `key` values as the main keys and a different `code`.
  "+": { code: "Equal", windowsVirtualKeyCode: 187, text: "+" },
  "=": { code: "Equal", windowsVirtualKeyCode: 187, text: "=" },
  "-": { code: "Minus", windowsVirtualKeyCode: 189, text: "-" },
  0: { code: "Digit0", windowsVirtualKeyCode: 48, text: "0" },
  NumpadAdd: { code: "NumpadAdd", windowsVirtualKeyCode: 107, text: "+", key: "+" },
  NumpadSubtract: { code: "NumpadSubtract", windowsVirtualKeyCode: 109, text: "-", key: "-" },
  Numpad0: { code: "Numpad0", windowsVirtualKeyCode: 96, text: "0", key: "0" },
};

/** The modifier bits of Input.dispatchKeyEvent. */
export const MODIFIERS = { alt: 1, ctrl: 2, meta: 4, shift: 8 };

/** One Chrome process and one page in it. */
export class ChromePage {
  static async launch(name, { width = 1400, height = 1000 } = {}) {
    const profile = join(scratchRoot, `chrome-profile-${name}-${process.pid}`);
    rmSync(profile, { recursive: true, force: true });
    mkdirSync(profile, { recursive: true });
    const child = spawn(
      CHROME,
      [
        `--user-data-dir=${profile}`,
        "--remote-debugging-port=0",
        "--headless=new",
        "--no-first-run",
        "--no-default-browser-check",
        "--disable-extensions",
        "--disable-background-networking",
        `--window-size=${width},${height}`,
        "about:blank",
      ],
      { stdio: ["ignore", "ignore", "ignore"] },
    );
    const portFile = join(profile, "DevToolsActivePort");
    for (let wait = 0; wait < 200 && !existsSync(portFile); wait += 1) await sleep(50);
    if (!existsSync(portFile)) {
      child.kill();
      throw new Error("Chrome did not open its debugging port");
    }
    const [port, path] = readFileSync(portFile, "utf8").trim().split("\n");
    const page = new ChromePage(child, profile, Number(port), `ws://127.0.0.1:${port}${path}`);
    await page.connect();
    return page;
  }

  constructor(child, profile, port, browserUrl) {
    this.child = child;
    this.profile = profile;
    this.port = port;
    this.browserUrl = browserUrl;
    this.nextId = 1;
    this.pending = new Map();
    this.listeners = new Map();
    this.console = [];
    // Every request the page and its dedicated workers made, as the DevTools
    // Network domain reports them: { source: "page" | "worker", url, method }.
    this.requests = [];
    // The dedicated workers the page has started and this client is attached
    // to, by session id: { url, type }. `workersSeen` counts every worker ever
    // attached, so a check can tell "no worker was attached" (a gap) from "the
    // worker made no request".
    this.workers = new Map();
    this.workersSeen = 0;
    this.sessionId = null;
    this.supportsEmulation = true;
    this.cannotRun = {};
  }

  async connect() {
    this.socket = new WebSocket(this.browserUrl);
    await new Promise((open, fail) => {
      this.socket.addEventListener("open", open, { once: true });
      this.socket.addEventListener("error", () => fail(new Error("could not connect to Chrome")), { once: true });
    });
    this.socket.addEventListener("message", (message) => this.receive(JSON.parse(message.data)));
    const { targetId } = await this.send("Target.createTarget", { url: "about:blank" });
    const { sessionId } = await this.send("Target.attachToTarget", { targetId, flatten: true });
    this.sessionId = sessionId;
    await this.send("Page.enable");
    await this.send("Runtime.enable");
    await this.send("Log.enable");
    await this.send("Network.enable");
    this.on("Runtime.consoleAPICalled", (event) => {
      this.console.push({
        source: "console",
        level: event.type,
        text: event.args.map((arg) => arg.value ?? arg.description ?? "").join(" "),
      });
    });
    this.on("Runtime.exceptionThrown", (event) => {
      this.console.push({ source: "exception", level: "error", text: event.exceptionDetails.text + " " + (event.exceptionDetails.exception?.description ?? "") });
    });
    this.on("Log.entryAdded", (event) => {
      this.console.push({ source: `log:${event.entry.source}`, level: event.entry.level, text: `${event.entry.text} ${event.entry.url ?? ""}`.trim() });
    });
    this.on("Network.requestWillBeSent", (event) => {
      this.requests.push({ source: "page", url: event.request.url, method: event.request.method });
    });
    // Auto-attach to the page's dedicated workers (flattened sessions), so the
    // requests and console output of the bridge's worker are seen too. Each
    // worker is held at its start until its domains are enabled, so its first
    // requests (its own imports and the WebAssembly file) are not missed.
    this.on("Target.attachedToTarget", (event) => {
      this.workerAttached(event).catch(() => {});
    });
    this.on("Target.detachedFromTarget", (event) => {
      this.workers.delete(event.sessionId);
    });
    await this.send("Target.setAutoAttach", { autoAttach: true, waitForDebuggerOnStart: true, flatten: true }, this.sessionId);
  }

  /** A target the page started (a dedicated worker) is attached: observe it, then let it run. */
  async workerAttached({ sessionId, targetInfo, waitingForDebugger }) {
    const record = { url: targetInfo.url, type: targetInfo.type };
    try {
      if (targetInfo.type === "worker") {
        this.workers.set(sessionId, record);
        this.workersSeen += 1;
        await this.send("Runtime.enable", {}, sessionId);
        await this.send("Network.enable", {}, sessionId);
        // A worker target may not offer the Log domain; the console API and
        // exceptions above are what the checks rely on.
        await this.send("Log.enable", {}, sessionId).catch(() => {});
      }
    } finally {
      if (waitingForDebugger) await this.send("Runtime.runIfWaitingForDebugger", {}, sessionId).catch(() => {});
    }
  }

  /** What a worker session reports: its console, exceptions, log entries and requests. */
  receiveFromTarget(message) {
    const params = message.params ?? {};
    switch (message.method) {
      case "Runtime.consoleAPICalled":
        this.console.push({ source: "worker-console", level: params.type, text: params.args.map((arg) => arg.value ?? arg.description ?? "").join(" ") });
        break;
      case "Runtime.exceptionThrown":
        this.console.push({ source: "worker-exception", level: "error", text: params.exceptionDetails.text + " " + (params.exceptionDetails.exception?.description ?? "") });
        break;
      case "Log.entryAdded":
        this.console.push({ source: `worker-log:${params.entry.source}`, level: params.entry.level, text: `${params.entry.text} ${params.entry.url ?? ""}`.trim() });
        break;
      case "Network.requestWillBeSent":
        this.requests.push({ source: "worker", url: params.request.url, method: params.request.method });
        break;
      default:
        break;
    }
  }

  /**
   * Evaluates an expression in the first attached dedicated worker. Returns
   * `{ attached: false }` when no worker session is attached (the caller reports
   * that as a gap, never as a pass), else `{ attached: true, value }`.
   */
  async evaluateInWorker(expression, { awaitPromise = true } = {}) {
    const [sessionId] = [...this.workers.keys()];
    if (!sessionId) return { attached: false };
    const { result, exceptionDetails } = await this.send("Runtime.evaluate", { expression, awaitPromise, returnByValue: true }, sessionId);
    if (exceptionDetails) throw new Error(`worker script failed: ${exceptionDetails.exception?.description ?? exceptionDetails.text}`);
    return { attached: true, value: result.value };
  }

  receive(message) {
    if (message.id !== undefined) {
      const waiting = this.pending.get(message.id);
      if (!waiting) return;
      this.pending.delete(message.id);
      if (message.error) waiting.reject(new Error(`${waiting.method}: ${message.error.message}`));
      else waiting.resolve(message.result);
      return;
    }
    // An event of a worker's own session; the page's session and the browser's
    // events go to the listeners.
    if (message.sessionId && message.sessionId !== this.sessionId) {
      this.receiveFromTarget(message);
      return;
    }
    for (const listener of this.listeners.get(message.method) ?? []) listener(message.params);
  }

  on(method, listener) {
    this.listeners.set(method, [...(this.listeners.get(method) ?? []), listener]);
  }

  send(method, params = {}, session = null) {
    const id = this.nextId;
    this.nextId += 1;
    const message = { id, method, params };
    // `session`: a worker's session id; `false` sends to the browser itself (the
    // Storage domain lives there); by default the page's session.
    if (session) message.sessionId = session;
    else if (session !== false && this.sessionId && !method.startsWith("Target.") && !method.startsWith("Browser.")) message.sessionId = this.sessionId;
    return new Promise((resolveSend, rejectSend) => {
      this.pending.set(id, { resolve: resolveSend, reject: rejectSend, method });
      this.socket.send(JSON.stringify(message));
    });
  }

  /** The browser's own product string, e.g. "Chrome/158.0.8127.89". */
  async product() {
    const { product, userAgent } = await this.send("Browser.getVersion");
    return { product, userAgent };
  }

  /** A readable name and version, e.g. "Google Chrome 158.0.8127.89". */
  async label() {
    const { product } = await this.product();
    return `Google Chrome ${product.replace(/^(Headless)?Chrome\//, "")}`;
  }

  async navigate(url) {
    const loaded = new Promise((done) => this.on("Page.loadEventFired", () => done()));
    await this.send("Page.navigate", { url });
    await loaded;
  }

  /** Evaluates an expression in the page and returns its value. */
  async evaluate(expression, { awaitPromise = true } = {}) {
    const { result, exceptionDetails } = await this.send("Runtime.evaluate", {
      expression,
      awaitPromise,
      returnByValue: true,
    });
    if (exceptionDetails) {
      throw new Error(`page script failed: ${exceptionDetails.exception?.description ?? exceptionDetails.text}`);
    }
    return result.value;
  }

  /** Polls an expression until it is truthy; returns the value, or throws. */
  async waitFor(expression, { timeout = 10000, label = expression } = {}) {
    const deadline = Date.now() + timeout;
    for (;;) {
      const value = await this.evaluate(expression);
      if (value) return value;
      if (Date.now() > deadline) throw new Error(`timed out waiting for ${label}`);
      await sleep(25);
    }
  }

  /** The centre of the element with the given data-testid, in CSS pixels. */
  async centreOf(testId, offset = { x: 0, y: 0 }) {
    const rect = await this.evaluate(`(() => {
      const element = document.querySelector('[data-testid="${testId}"]');
      if (!element) return null;
      element.scrollIntoView({ block: "center", inline: "center" });
      const box = element.getBoundingClientRect();
      return { x: box.left, y: box.top, width: box.width, height: box.height };
    })()`);
    if (!rect) throw new Error(`no element with data-testid ${testId}`);
    return { x: rect.x + rect.width / 2 + offset.x, y: rect.y + rect.height / 2 + offset.y, rect };
  }

  /** A real mouse click at a point, in CSS pixels from the page's top left. */
  async clickAt(x, y) {
    await this.send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y });
    await this.send("Input.dispatchMouseEvent", { type: "mousePressed", x, y, button: "left", clickCount: 1 });
    await this.send("Input.dispatchMouseEvent", { type: "mouseReleased", x, y, button: "left", clickCount: 1 });
  }

  /** Clicks the element with the given data-testid at its centre. */
  async click(testId) {
    const { x, y } = await this.centreOf(testId);
    await this.clickAt(x, y);
  }

  /** Clicks the canvas at a point given in the canvas's own CSS pixels. */
  async clickCanvasAt(testId, canvasX, canvasY) {
    const { rect } = await this.centreOf(testId);
    await this.clickAt(rect.x + canvasX, rect.y + canvasY);
  }

  /**
   * A real mouse drag on the canvas, in the canvas's own CSS pixels: press at
   * `from`, move to `to` in `steps` moves, release there. `stop: true` leaves the
   * button down (so a check can look at the view mid-gesture); `release()` is then
   * returned to end it.
   */
  async dragCanvas(testId, from, to, { steps = 6, stop = false } = {}) {
    const { rect } = await this.centreOf(testId);
    const at = (x, y) => ({ x: rect.x + x, y: rect.y + y });
    const start = at(from.x, from.y);
    await this.send("Input.dispatchMouseEvent", { type: "mouseMoved", ...start });
    await this.send("Input.dispatchMouseEvent", { type: "mousePressed", ...start, button: "left", buttons: 1, clickCount: 1 });
    for (let step = 1; step <= steps; step += 1) {
      const point = at(from.x + ((to.x - from.x) * step) / steps, from.y + ((to.y - from.y) * step) / steps);
      await this.send("Input.dispatchMouseEvent", { type: "mouseMoved", ...point, button: "left", buttons: 1 });
    }
    const end = at(to.x, to.y);
    const release = () => this.send("Input.dispatchMouseEvent", { type: "mouseReleased", ...end, button: "left", buttons: 0, clickCount: 1 });
    if (stop) return release;
    await release();
    return null;
  }

  /**
   * A real mouse move over the canvas with no button down, to a point given in the
   * canvas's own CSS pixels (this is what raises the hover preview).
   */
  async moveCanvasTo(testId, canvasX, canvasY) {
    const rect = await this.evaluate(`(() => { const box = document.querySelector('[data-testid="${testId}"]').getBoundingClientRect(); return { x: box.left, y: box.top }; })()`);
    await this.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: rect.x + canvasX, y: rect.y + canvasY, buttons: 0 });
  }

  /** A real mouse move to a point of the page, in CSS pixels from its top left. */
  async moveMouseTo(x, y) {
    await this.send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y, buttons: 0 });
  }

  /** One real wheel notch at a point of the canvas (a negative deltaY scrolls up, zooming in). */
  async wheelCanvasAt(testId, canvasX, canvasY, deltaY) {
    const { rect } = await this.centreOf(testId);
    await this.send("Input.dispatchMouseEvent", { type: "mouseWheel", x: rect.x + canvasX, y: rect.y + canvasY, deltaX: 0, deltaY });
  }

  /** One real key press: a key name from the table above, or one character. */
  async press(name, modifiers = 0) {
    const known = KEYS[name];
    const key = known ? (known.key ?? name) : name;
    const base = known ?? { code: `Key${name.toUpperCase()}`, windowsVirtualKeyCode: name.toUpperCase().charCodeAt(0), text: name };
    const down = { type: base.text ? "keyDown" : "rawKeyDown", key, code: base.code, windowsVirtualKeyCode: base.windowsVirtualKeyCode, modifiers };
    if (base.text) down.text = base.text;
    await this.send("Input.dispatchKeyEvent", down);
    await this.send("Input.dispatchKeyEvent", { type: "keyUp", key, code: base.code, windowsVirtualKeyCode: base.windowsVirtualKeyCode, modifiers });
  }

  /**
   * A held key: one key down, then `repeats` more key downs with `autoRepeat` set (the
   * events' `repeat` is true, as a held key's are), then one key up. Each repeat is a
   * new press for the viewer (FD K1).
   */
  async hold(name, repeats, modifiers = 0) {
    const known = KEYS[name];
    const key = known ? (known.key ?? name) : name;
    const base = known ?? { code: `Key${name.toUpperCase()}`, windowsVirtualKeyCode: name.toUpperCase().charCodeAt(0), text: name };
    for (let press = 0; press <= repeats; press += 1) {
      const down = { type: base.text ? "keyDown" : "rawKeyDown", key, code: base.code, windowsVirtualKeyCode: base.windowsVirtualKeyCode, modifiers, autoRepeat: press > 0 };
      if (base.text) down.text = base.text;
      await this.send("Input.dispatchKeyEvent", down);
    }
    await this.send("Input.dispatchKeyEvent", { type: "keyUp", key, code: base.code, windowsVirtualKeyCode: base.windowsVirtualKeyCode, modifiers });
  }

  /**
   * A held key at a real repeat cadence (Bolt 6 workloads): `presses` key downs in all,
   * the first with `autoRepeat` false and the rest true, the n-th sent `n x cadenceMs` after
   * the first (the schedule is absolute, so a slow reply does not stretch the cadence), then
   * one key up. `hold()` above sends its events back to back; this one paces them.
   */
  async holdAtCadence(name, presses, cadenceMs, modifiers = 0) {
    const known = KEYS[name];
    const key = known ? (known.key ?? name) : name;
    const base = known ?? { code: `Key${name.toUpperCase()}`, windowsVirtualKeyCode: name.toUpperCase().charCodeAt(0), text: name };
    const started = Date.now();
    for (let press = 0; press < presses; press += 1) {
      const wait = started + press * cadenceMs - Date.now();
      if (wait > 0) await sleep(wait);
      const down = { type: base.text ? "keyDown" : "rawKeyDown", key, code: base.code, windowsVirtualKeyCode: base.windowsVirtualKeyCode, modifiers, autoRepeat: press > 0 };
      if (base.text) down.text = base.text;
      await this.send("Input.dispatchKeyEvent", down);
    }
    await this.send("Input.dispatchKeyEvent", { type: "keyUp", key, code: base.code, windowsVirtualKeyCode: base.windowsVirtualKeyCode, modifiers });
  }

  /** Types text into the focused element. */
  async type(text) {
    await this.send("Input.insertText", { text });
  }

  /** Runs a script in every page loaded from now on, before the page's own scripts. */
  async addInitScript(source) {
    await this.send("Page.addScriptToEvaluateOnNewDocument", { source });
  }

  /** Saves a PNG of the page (or of a clip) into the git-ignored scratch folder. */
  async screenshot(fileName, clip = null) {
    const { data } = await this.send("Page.captureScreenshot", clip ? { format: "png", clip: { ...clip, scale: 1 } } : { format: "png" });
    mkdirSync(scratchRoot, { recursive: true });
    const path = join(scratchRoot, fileName);
    writeFileSync(path, Buffer.from(data, "base64"));
    return path;
  }

  async close() {
    try {
      this.socket.close();
    } catch {
      // already closed
    }
    this.child.kill();
    await sleep(100);
    rmSync(this.profile, { recursive: true, force: true });
  }
}
