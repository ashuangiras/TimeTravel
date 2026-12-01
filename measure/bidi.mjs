// A tiny WebDriver BiDi client that drives headless Firefox with the same
// methods as ChromePage (measure/cdp.mjs), so the measurement and browser-check
// scripts can run in either browser. Node standard library only (the built-in
// WebSocket needs Node 22 or later); Firefox's own remote-agent speaks the
// protocol on a port on 127.0.0.1, so no driver and no package is installed.
//
// Differences from the Chrome driver, all in what the protocol offers: there is
// no emulation of the colour scheme or the window size, and no raw "mouse moved"
// event, so those checks run in Chrome only.

import { spawn } from "node:child_process";
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const scratchRoot = resolve(here, "..", "target", "measure-scratch");

export const FIREFOX = "/Applications/Firefox.app/Contents/MacOS/firefox";

const sleep = (milliseconds) => new Promise((done) => setTimeout(done, milliseconds));

// WebDriver's code points for the keys the checks press.
const KEYS = {
  ArrowLeft: "\uE012",
  ArrowUp: "\uE013",
  ArrowRight: "\uE014",
  ArrowDown: "\uE015",
  Enter: "\uE006",
  Tab: "\uE004",
  Space: " ",
};
const SHIFT = "\uE008";

export class FirefoxPage {
  static async launch(name) {
    const profile = join(scratchRoot, `firefox-profile-${name}-${process.pid}`);
    rmSync(profile, { recursive: true, force: true });
    mkdirSync(profile, { recursive: true });
    // A quiet profile: no start page, no default-browser question, no update check.
    writeFileSync(
      join(profile, "user.js"),
      [
        'user_pref("browser.shell.checkDefaultBrowser", false);',
        'user_pref("browser.startup.homepage_override.mstone", "ignore");',
        'user_pref("app.update.auto", false);',
        'user_pref("app.update.enabled", false);',
        'user_pref("datareporting.policy.dataSubmissionEnabled", false);',
        'user_pref("toolkit.telemetry.reportingpolicy.firstRun", false);',
      ].join("\n"),
    );
    for (let attempt = 0; attempt < 8; attempt += 1) {
      const port = 30000 + Math.floor(Math.random() * 20000);
      const child = spawn(FIREFOX, ["--headless", "--no-remote", "--profile", profile, `--remote-debugging-port=${port}`, "about:blank"], {
        stdio: ["ignore", "ignore", "pipe"],
      });
      let log = "";
      child.stderr.on("data", (chunk) => {
        log += chunk.toString();
      });
      for (let wait = 0; wait < 200 && !log.includes("WebDriver BiDi listening") && child.exitCode === null; wait += 1) await sleep(50);
      if (log.includes("WebDriver BiDi listening")) {
        const page = new FirefoxPage(child, profile, `ws://127.0.0.1:${port}/session`);
        await page.connect();
        return page;
      }
      child.kill();
      await sleep(200);
    }
    throw new Error("Firefox did not open its WebDriver BiDi port");
  }

  constructor(child, profile, url) {
    this.child = child;
    this.profile = profile;
    this.url = url;
    this.nextId = 1;
    this.pending = new Map();
    this.listeners = new Map();
    this.console = [];
    this.context = null;
    this.version = "";
    this.supportsEmulation = false;
    // A headless Firefox window is never the active window (document.hasFocus() stays false). Firefox then
    // fires no focus events on elements, even on a plain page, and does not activate a focused button
    // from the keyboard. The checks work around both and say so.
    this.keyboardActivatesButtons = false;
    this.deliversFocusEvents = false;
    // Checks this driver cannot make, by id, with the reason that is recorded.
    this.cannotRun = {
      "AX-15": "in headless Firefox the window is never active, and :focus-visible is not applied consistently, so a focus outline cannot be observed (the stylesheet's :focus-visible rule is the same for every browser)",
      "AX-27/28": "the driver has no colour-scheme emulation",
      "AX-29": "the driver has no window-size emulation",
    };
  }

  async connect() {
    this.socket = new WebSocket(this.url);
    await new Promise((open, fail) => {
      this.socket.addEventListener("open", open, { once: true });
      this.socket.addEventListener("error", () => fail(new Error("could not connect to Firefox")), { once: true });
    });
    this.socket.addEventListener("message", (message) => this.receive(JSON.parse(message.data)));
    const created = await this.command("session.new", { capabilities: {} });
    this.version = created.capabilities.browserVersion;
    await this.command("session.subscribe", { events: ["log.entryAdded"] });
    const tree = await this.command("browsingContext.getTree", {});
    this.context = tree.contexts[0].context;
    this.on("log.entryAdded", (entry) => {
      const kind = entry.type === "console" ? "console" : entry.type === "javascript" ? "exception" : `log:${entry.type}`;
      this.console.push({ source: kind, level: entry.level === "warn" ? "warning" : entry.level, text: entry.text ?? "" });
    });
  }

  receive(message) {
    if (message.type === "event") {
      for (const listener of this.listeners.get(message.method) ?? []) listener(message.params);
      return;
    }
    const waiting = this.pending.get(message.id);
    if (!waiting) return;
    this.pending.delete(message.id);
    if (message.type === "error") waiting.reject(new Error(`${waiting.method}: ${message.error} ${message.message}`));
    else waiting.resolve(message.result);
  }

  on(method, listener) {
    this.listeners.set(method, [...(this.listeners.get(method) ?? []), listener]);
  }

  command(method, params) {
    const id = this.nextId;
    this.nextId += 1;
    return new Promise((resolveCommand, rejectCommand) => {
      this.pending.set(id, { resolve: resolveCommand, reject: rejectCommand, method });
      this.socket.send(JSON.stringify({ id, method, params }));
    });
  }

  /** The browser's version. */
  async product() {
    return { product: `Firefox ${this.version}`, userAgent: "" };
  }

  async label() {
    return `Firefox ${this.version}`;
  }

  send(method) {
    return Promise.reject(new Error(`${method} is not available in Firefox`));
  }

  async navigate(url) {
    await this.command("browsingContext.navigate", { context: this.context, url, wait: "complete" });
  }

  /** Evaluates an expression in the page and returns its JSON value. */
  async evaluate(expression, { awaitPromise = true } = {}) {
    const wrapped = awaitPromise ? `(async () => { const __v = await (${expression}); return __v === undefined ? "undefined" : JSON.stringify(__v); })()` : `(() => { const __v = (${expression}); return __v === undefined ? "undefined" : JSON.stringify(__v); })()`;
    const reply = await this.command("script.evaluate", {
      expression: wrapped,
      target: { context: this.context },
      awaitPromise,
      resultOwnership: "none",
    });
    if (reply.type === "exception") {
      throw new Error(`page script failed: ${reply.exceptionDetails.text}`);
    }
    const text = reply.result.value;
    return text === "undefined" ? undefined : JSON.parse(text);
  }

  async waitFor(expression, { timeout = 10000, label = expression } = {}) {
    const deadline = Date.now() + timeout;
    for (;;) {
      const value = await this.evaluate(expression);
      if (value) return value;
      if (Date.now() > deadline) throw new Error(`timed out waiting for ${label}`);
      await sleep(25);
    }
  }

  async addInitScript(source) {
    await this.command("script.addPreloadScript", { functionDeclaration: `() => { ${source} }` });
  }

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

  async clickAt(x, y) {
    await this.command("input.performActions", {
      context: this.context,
      actions: [
        {
          type: "pointer",
          id: "mouse",
          parameters: { pointerType: "mouse" },
          actions: [
            { type: "pointerMove", x: Math.round(x), y: Math.round(y), origin: "viewport" },
            { type: "pointerDown", button: 0 },
            { type: "pointerUp", button: 0 },
          ],
        },
      ],
    });
  }

  async click(testId) {
    const { x, y } = await this.centreOf(testId);
    await this.clickAt(x, y);
  }

  async clickCanvasAt(testId, canvasX, canvasY) {
    const { rect } = await this.centreOf(testId);
    await this.clickAt(rect.x + canvasX, rect.y + canvasY);
  }

  async keys(actions) {
    await this.command("input.performActions", { context: this.context, actions: [{ type: "key", id: "keyboard", actions }] });
    await this.command("input.releaseActions", { context: this.context });
  }

  /** One real key press: a key name from the table above, or one character; modifiers 8 means Shift. */
  async press(name, modifiers = 0) {
    const value = KEYS[name] ?? name;
    const actions = [];
    if (modifiers === 8) actions.push({ type: "keyDown", value: SHIFT });
    actions.push({ type: "keyDown", value }, { type: "keyUp", value });
    if (modifiers === 8) actions.push({ type: "keyUp", value: SHIFT });
    await this.keys(actions);
  }

  async type(text) {
    const actions = [];
    for (const character of text) actions.push({ type: "keyDown", value: character }, { type: "keyUp", value: character });
    await this.keys(actions);
  }

  async screenshot(fileName) {
    const { data } = await this.command("browsingContext.captureScreenshot", { context: this.context });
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
    await sleep(300);
    rmSync(this.profile, { recursive: true, force: true });
  }
}
