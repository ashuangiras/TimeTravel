// Picks the browser the measurement and check scripts drive: Chrome over the
// DevTools protocol (the default) or Firefox over WebDriver BiDi, both headless,
// both started from the installed applications with a throw-away profile in
// target/measure-scratch/ (git-ignored). Safari cannot be driven this way (see
// measure/README.md).
//
//   node measure/<script>.mjs --browser firefox

import { ChromePage } from "./cdp.mjs";
import { FirefoxPage } from "./bidi.mjs";

/** The browser named by `--browser <name>` in the arguments; Chrome when absent. */
export function browserKind(argv = process.argv) {
  const at = argv.indexOf("--browser");
  const kind = at === -1 ? "chrome" : argv[at + 1];
  if (kind !== "chrome" && kind !== "firefox") {
    throw new Error(`--browser must be chrome or firefox, not ${kind}`);
  }
  return kind;
}

export function launchBrowser(kind, name) {
  return kind === "firefox" ? FirefoxPage.launch(name) : ChromePage.launch(name);
}
