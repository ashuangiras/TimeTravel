// Runs the COMPILED WebAssembly bridge in Node for the cross-surface agreement
// check (BR5.4). Started by crates/timetravel-cli/tests/agreement.rs:
//
//   node scripts/wasm-agreement.mjs <package-dir> <cases-dir> <case-count>
//
// <package-dir> holds the Node package that `wasm-bindgen --target nodejs`
// generated from timetravel_bridge.wasm. <cases-dir> holds one request text per
// file, named 0.txt, 1.txt, ... The script calls the bridge's one text entry,
// handleRequest, for each and prints:
//
//   module <TAB> <size of the .wasm file> <TAB> <typeof handleRequest>
//   <case number> <TAB> <the outcome document>      (one line per case)
//
// Outcome documents are compact JSON and never hold a raw newline or tab, so
// the lines are unambiguous. Any problem exits non-zero with a message on
// standard error; nothing is skipped quietly.

import { createRequire } from "node:module";
import { readFileSync, statSync } from "node:fs";
import { join, resolve } from "node:path";

function fail(message) {
  process.stderr.write(`wasm-agreement: ${message}\n`);
  process.exit(1);
}

const [packageDir, casesDir, countText] = process.argv.slice(2);
if (!packageDir || !casesDir || !countText) {
  fail("usage: node scripts/wasm-agreement.mjs <package-dir> <cases-dir> <case-count>");
}
const count = Number.parseInt(countText, 10);
if (!Number.isInteger(count) || count < 1) {
  fail(`the case count must be a positive whole number, not ${countText}`);
}

// The generated glue is CommonJS and instantiates the module on load.
const require = createRequire(import.meta.url);
const bridge = require(resolve(packageDir, "timetravel_bridge.js"));
if (typeof bridge.handleRequest !== "function") {
  fail("the compiled bridge exports no handleRequest function");
}

const lines = [];
const wasmFile = join(resolve(packageDir), "timetravel_bridge_bg.wasm");
lines.push(`module\t${statSync(wasmFile).size}\t${typeof bridge.handleRequest}`);

for (let index = 0; index < count; index += 1) {
  const text = readFileSync(join(casesDir, `${index}.txt`), "utf8");
  const document = bridge.handleRequest(text);
  if (typeof document !== "string" || /[\n\t]/.test(document)) {
    fail(`case ${index}: the outcome is not one compact line of text`);
  }
  lines.push(`${index}\t${document}`);
}

process.stdout.write(`${lines.join("\n")}\n`);
