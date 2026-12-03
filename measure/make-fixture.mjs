// Makes a recorded-response fixture from a request (Bolt 8, unit U7; security
// design S10, NFR2.1, NFR10.2).
//
//   node measure/make-fixture.mjs <name> <description> [--request-file <file>] [--out <dir>] [--cli <path>] [--force]
//
// The request text comes from --request-file or, without it, from standard input.
// The tool runs the built command line tool (default target/debug/timetravel,
// the program `cargo build --workspace --locked` builds), passes the exact
// request text to it on standard input, and writes `<out>/<name>.json` in U4's
// format (name, description, the request exactly as given, the expected outcome)
// only when the tool exits 0, writes nothing to standard error and prints one
// line that is a valid success result (kind "grid-result"). The default folder
// is fixtures/viewer/. An existing file is never overwritten unless --force.
//
// The name rule is the one of crates/timetravel-viewer/src/name_rule.rs, held to
// the same cases (crates/timetravel-viewer/tests/name-cases.txt): 1 to 80
// characters from a to z, 0 to 9 and "-". A bad name is refused before anything
// is run.
//
// Exit status: 0 the file was written; 1 nothing was written (the reason is
// printed); 2 a usage error (including a rejected name).

import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

export const DEFAULT_OUT = "fixtures/viewer";
export const DEFAULT_CLI = "target/debug/timetravel";
export const EXIT_WRITTEN = 0;
export const EXIT_NOT_WRITTEN = 1;
export const EXIT_USAGE = 2;

const MAX_NAME = 80;
const USAGE = "usage: node measure/make-fixture.mjs <name> <description> [--request-file <file>] [--out <dir>] [--cli <path>] [--force]";

/** The name rule: { ok: true } or { ok: false, reason }. */
export function checkName(name) {
  if (name === "") return { ok: false, reason: "the name is empty" };
  const characters = [...name];
  if (characters.length > MAX_NAME) {
    return { ok: false, reason: `the name is ${characters.length} characters long; at most ${MAX_NAME} are allowed` };
  }
  for (const character of characters) {
    if (!/^[a-z0-9-]$/.test(character)) {
      return { ok: false, reason: `the name has the character ${JSON.stringify(character)}; only a to z, 0 to 9 and "-" are allowed` };
    }
  }
  return { ok: true };
}

/** The arguments: { name, description, requestFile, outDir, cliPath, force, help }; a usage error throws. */
export function parseArguments(argv) {
  const options = { name: null, description: null, requestFile: null, outDir: DEFAULT_OUT, cliPath: DEFAULT_CLI, force: false, help: false };
  const positional = [];
  for (let index = 0; index < argv.length; index += 1) {
    const argument = argv[index];
    if (argument === "--help" || argument === "-h") options.help = true;
    else if (argument === "--force") options.force = true;
    else if (argument === "--request-file" || argument === "--out" || argument === "--cli") {
      if (index + 1 >= argv.length) throw new Error(`${argument} needs a value`);
      index += 1;
      if (argument === "--request-file") options.requestFile = argv[index];
      else if (argument === "--out") options.outDir = argv[index];
      else options.cliPath = argv[index];
    } else if (argument.startsWith("--")) throw new Error(`unknown argument: ${argument}`);
    else positional.push(argument);
  }
  if (options.help) return options;
  if (positional.length < 1) throw new Error("a fixture name is needed");
  if (positional.length < 2) throw new Error("a description is needed");
  if (positional.length > 2) throw new Error(`unexpected argument: ${positional[2]}`);
  [options.name, options.description] = positional;
  return options;
}

/** What the command line tool's run gives, judged: { ok: true, resultText } or { ok: false, reason }. */
export function judgeCliRun(run) {
  if (run.error) return { ok: false, reason: `the tool could not be run: ${run.error.message}` };
  const stdout = run.stdout ?? "";
  const stderr = run.stderr ?? "";
  const line = stdout.endsWith("\n") ? stdout.slice(0, -1) : stdout;
  let parsed = null;
  if (line !== "" && !line.includes("\n")) {
    try {
      parsed = JSON.parse(line);
    } catch {
      parsed = null;
    }
  }
  const isObject = parsed !== null && typeof parsed === "object" && !Array.isArray(parsed);
  const errorInfo = isObject && parsed.kind === "error" ? `the tool answered an error (${parsed.code ?? "no code"})` : null;
  if (run.status !== 0) {
    return { ok: false, reason: `the tool exited with status ${run.status}${errorInfo ? `: ${errorInfo}` : ""}` };
  }
  if (stderr !== "") return { ok: false, reason: `the tool wrote to standard error: ${stderr.trim().slice(0, 200)}` };
  if (line === "") return { ok: false, reason: "the tool printed nothing" };
  if (line.includes("\n")) return { ok: false, reason: "the tool printed more than one line" };
  if (!isObject) return { ok: false, reason: "the tool's output is not one JSON result" };
  if (errorInfo) return { ok: false, reason: errorInfo };
  if (parsed.kind !== "grid-result") return { ok: false, reason: `the tool's output is not a grid result (kind ${JSON.stringify(parsed.kind)})` };
  return { ok: true, resultText: line };
}

/** The text of the fixture file: the request and the result exactly as they are, in U4's order. */
export function buildFixtureText({ name, description, requestText, resultText }) {
  return `{\n  "name": ${JSON.stringify(name)},\n  "description": ${JSON.stringify(description)},\n  "request": ${requestText.trim()},\n  "expected": ${resultText.trim()}\n}\n`;
}

/** Makes the fixture: { ok: true, path } or { ok: false, reason }. */
export function makeFixture({ name, description, requestText, outDir, cliPath, force }) {
  const named = checkName(name);
  if (!named.ok) return { ok: false, reason: `name rejected: ${named.reason}` };
  const path = join(outDir, `${name}.json`);
  if (existsSync(path) && !force) return { ok: false, reason: `${path} already exists (use --force to replace it)` };
  if (!existsSync(cliPath) || !statSync(cliPath).isFile()) {
    return { ok: false, reason: `the command line tool was not found at ${cliPath}; build it with: cargo build --workspace --locked` };
  }
  const run = spawnSync(cliPath, [], { input: requestText, encoding: "utf8", maxBuffer: 256 * 1024 * 1024 });
  const judged = judgeCliRun({ status: run.status, stdout: run.stdout, stderr: run.stderr, error: run.error });
  if (!judged.ok) return { ok: false, reason: judged.reason };
  const text = buildFixtureText({ name, description, requestText, resultText: judged.resultText });
  mkdirSync(outDir, { recursive: true });
  try {
    writeFileSync(path, text, { flag: force ? "w" : "wx" });
  } catch (error) {
    return { ok: false, reason: `${path} could not be written: ${error.message}` };
  }
  return { ok: true, path };
}

/** The program: returns the exit status. `context` is { stdin, cwd, out, err } (all optional). */
export async function main(argv, context = {}) {
  const out = context.out ?? ((line) => process.stdout.write(`${line}\n`));
  const err = context.err ?? ((line) => process.stderr.write(`${line}\n`));
  const cwd = context.cwd ?? process.cwd();
  let options;
  try {
    options = parseArguments(argv);
  } catch (error) {
    err(`make-fixture: ${error.message}`);
    err(USAGE);
    return EXIT_USAGE;
  }
  if (options.help) {
    out(USAGE);
    return EXIT_WRITTEN;
  }
  const named = checkName(options.name);
  if (!named.ok) {
    err(`make-fixture: name rejected: ${named.reason}`);
    return EXIT_USAGE;
  }
  let requestText;
  if (options.requestFile !== null) {
    const file = resolve(cwd, options.requestFile);
    try {
      requestText = readFileSync(file, "utf8");
    } catch (error) {
      err(`make-fixture: the request file ${file} could not be read: ${error.message}`);
      return EXIT_NOT_WRITTEN;
    }
  } else {
    requestText = context.stdin ?? readFileSync(0, "utf8");
  }
  const result = makeFixture({
    name: options.name,
    description: options.description,
    requestText,
    outDir: resolve(cwd, options.outDir),
    cliPath: resolve(cwd, options.cliPath),
    force: options.force,
  });
  if (!result.ok) {
    err(`make-fixture: nothing was written: ${result.reason}`);
    return EXIT_NOT_WRITTEN;
  }
  out(`make-fixture: wrote ${result.path}`);
  return EXIT_WRITTEN;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  process.exit(await main(process.argv.slice(2)));
}
