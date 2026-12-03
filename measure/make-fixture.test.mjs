// Tests of measure/make-fixture.mjs (Bolt 8, unit U7; security design S10, NFR2.1,
// NFR10.2). They need no browser and no built command line tool: a stub program
// stands in for `timetravel`, and every file is made under target/ (git-ignored),
// never in a tracked folder.
//
//   node --test measure/make-fixture.test.mjs
//
// Written before the tool (the Bolt's custom ordering): against the checkpoint-1
// skeleton these fail on behaviour.

import assert from "node:assert/strict";
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import {
  DEFAULT_CLI,
  DEFAULT_OUT,
  EXIT_NOT_WRITTEN,
  EXIT_USAGE,
  EXIT_WRITTEN,
  buildFixtureText,
  checkName,
  main,
  makeFixture,
  parseArguments,
} from "./make-fixture.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const repository = resolve(here, "..");
const scratch = join(repository, "target", "make-fixture-test");
mkdirSync(scratch, { recursive: true });

const request = '{"version":"0.1","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":1,"divisions":[2,3,4,5,6]}';
const result = '{"kind":"grid-result","version":"0.1","range":{"startBar":1,"barCount":1},"bars":[],"positions":[],"unavailableSpans":[]}';
const refusal = '{"kind":"error","version":"0.1","code":"invalid-field","rule":"tempo-format","message":"The tempo is not a number."}';

/** A fresh folder under target/make-fixture-test/. */
const fresh = () => mkdtempSync(join(scratch, "run-"));

/**
 * A stub of the command line tool: a Node program that records the exact bytes it
 * received on standard input in `<dir>/received.txt`, then behaves as asked.
 */
function stubCli(dir, { stdout = `${result}\n`, stderr = "", status = 0 } = {}) {
  const path = join(dir, "stub-timetravel.mjs");
  const body = `#!/usr/bin/env node
import { readFileSync, writeFileSync } from "node:fs";
const input = readFileSync(0);
writeFileSync(${JSON.stringify(join(dir, "received.txt"))}, input);
process.stdout.write(${JSON.stringify(stdout)});
process.stderr.write(${JSON.stringify(stderr)});
process.exit(${status});
`;
  writeFileSync(path, body);
  chmodSync(path, 0o755);
  return path;
}

const received = (dir) => readFileSync(join(dir, "received.txt"), "utf8");
const ran = (dir) => existsSync(join(dir, "received.txt"));

/** The context a program gets: a request on standard input, and its two output lines. */
function context(dir, stdin = request) {
  const lines = { out: [], err: [] };
  return { stdin, cwd: dir, out: (line) => lines.out.push(line), err: (line) => lines.err.push(line), lines };
}

// ---------------------------------------------------------------------------
// The name rule, held to the cases the Rust tests use
// ---------------------------------------------------------------------------

const cases = readFileSync(join(repository, "crates", "timetravel-viewer", "tests", "name-cases.txt"), "utf8")
  .split("\n")
  .filter((line) => line.trim() !== "" && !line.startsWith("#"))
  .map((line) => {
    const space = line.indexOf(" ");
    const kind = space === -1 ? line : line.slice(0, space);
    const name = space === -1 ? "" : line.slice(space + 1);
    assert.ok(kind === "valid" || kind === "invalid", `unknown case kind: ${kind}`);
    return { valid: kind === "valid", name };
  });

test("the shared name cases are read (the same list the Rust tests read)", () => {
  assert.ok(cases.filter((entry) => entry.valid).length >= 20);
  assert.ok(cases.filter((entry) => !entry.valid).length >= 11);
});

test("the name rule gives each shared case its verdict", () => {
  for (const { valid, name } of cases) {
    const verdict = checkName(name);
    assert.equal(verdict.ok, valid, `${JSON.stringify(name)} should be ${valid ? "valid" : "invalid"}: ${JSON.stringify(verdict)}`);
  }
});

test("a rejected name says why: empty, too long, or the first bad character", () => {
  assert.match(checkName("").reason, /empty/);
  assert.match(checkName("a".repeat(81)).reason, /81/);
  assert.match(checkName("a".repeat(81)).reason, /80/);
  assert.match(checkName("Abc").reason, /"A"/);
  assert.match(checkName("a<b").reason, /"<"/);
});

test("markup characters in a name are rejected", () => {
  for (const name of ["a<b", "a>b", "a&b", 'a"b', "a'b", "<b>x</b>"]) assert.equal(checkName(name).ok, false, name);
});

// ---------------------------------------------------------------------------
// The arguments
// ---------------------------------------------------------------------------

test("the defaults: out is fixtures/viewer, the tool is target/debug/timetravel, no overwrite", () => {
  const options = parseArguments(["my-name", "A description."]);
  assert.equal(options.name, "my-name");
  assert.equal(options.description, "A description.");
  assert.equal(options.outDir, DEFAULT_OUT);
  assert.equal(options.cliPath, DEFAULT_CLI);
  assert.equal(options.requestFile, null);
  assert.equal(options.force, false);
  assert.equal(DEFAULT_OUT, "fixtures/viewer");
  assert.equal(DEFAULT_CLI, "target/debug/timetravel");
});

test("the options: --request-file, --out, --cli and --force", () => {
  const options = parseArguments(["n", "d", "--request-file", "r.json", "--out", "somewhere", "--cli", "/bin/tool", "--force"]);
  assert.equal(options.requestFile, "r.json");
  assert.equal(options.outDir, "somewhere");
  assert.equal(options.cliPath, "/bin/tool");
  assert.equal(options.force, true);
});

test("a usage error throws: a missing name or description, an unknown option, a missing value", () => {
  assert.throws(() => parseArguments([]), /name/);
  assert.throws(() => parseArguments(["only-a-name"]), /description/);
  assert.throws(() => parseArguments(["n", "d", "--nope"]), /unknown argument: --nope/);
  assert.throws(() => parseArguments(["n", "d", "--out"]), /--out needs a value/);
  assert.equal(parseArguments(["--help"]).help, true);
});

// ---------------------------------------------------------------------------
// The file's text
// ---------------------------------------------------------------------------

test("the fixture text is U4's format: name, description, the request exactly as given, the expected outcome", () => {
  const text = buildFixtureText({ name: "my-name", description: 'A "quoted" description.', requestText: request, resultText: result });
  assert.ok(text.includes(`"request": ${request}`), "the request is in the file exactly as given");
  assert.deepEqual(Object.keys(JSON.parse(text)), ["name", "description", "request", "expected"]);
  assert.equal(JSON.parse(text).name, "my-name");
  assert.equal(JSON.parse(text).description, 'A "quoted" description.');
  assert.deepEqual(JSON.parse(text).request, JSON.parse(request));
  assert.deepEqual(JSON.parse(text).expected, JSON.parse(result));
});

// ---------------------------------------------------------------------------
// Making a fixture
// ---------------------------------------------------------------------------

test("a good run writes <out>/<name>.json with the exact request passed to the tool on standard input", async () => {
  const dir = fresh();
  const io = context(dir);
  const code = await main(["my-name", "A description.", "--cli", stubCli(dir), "--out", join(dir, "out")], io);
  assert.equal(code, EXIT_WRITTEN, io.lines.err.join("\n"));
  assert.equal(received(dir), request, "the tool received exactly the request text");
  const path = join(dir, "out", "my-name.json");
  assert.ok(existsSync(path), "the file is written");
  const fixture = JSON.parse(readFileSync(path, "utf8"));
  assert.equal(fixture.name, "my-name");
  assert.deepEqual(fixture.request, JSON.parse(request));
  assert.deepEqual(fixture.expected, JSON.parse(result));
  assert.ok(io.lines.out.join("\n").includes("my-name.json"), "it says where the file is");
});

test("the request is passed byte for byte, even with a trailing newline, and the file stays valid JSON", async () => {
  const dir = fresh();
  const text = `${request}\n`;
  const code = await main(["my-name", "d", "--cli", stubCli(dir), "--out", join(dir, "out")], context(dir, text));
  assert.equal(code, EXIT_WRITTEN);
  assert.equal(received(dir), text);
  assert.deepEqual(JSON.parse(readFileSync(join(dir, "out", "my-name.json"), "utf8")).request, JSON.parse(request));
});

test("the request is read from --request-file when it is given", async () => {
  const dir = fresh();
  const file = join(dir, "request.json");
  writeFileSync(file, request);
  const code = await main(["my-name", "d", "--request-file", file, "--cli", stubCli(dir), "--out", join(dir, "out")], context(dir, "this standard input is not used"));
  assert.equal(code, EXIT_WRITTEN);
  assert.equal(received(dir), request);
});

test("a missing request file is reported and nothing is run or written", async () => {
  const dir = fresh();
  const io = context(dir);
  const code = await main(["my-name", "d", "--request-file", join(dir, "nope.json"), "--cli", stubCli(dir), "--out", join(dir, "out")], io);
  assert.notEqual(code, EXIT_WRITTEN);
  assert.equal(ran(dir), false);
  assert.equal(existsSync(join(dir, "out", "my-name.json")), false);
  assert.match(io.lines.err.join("\n"), /nope\.json/);
});

test("a bad name is refused before anything is run", async () => {
  for (const name of ["", "Bad", "a b", "a/b", "a<b", "a".repeat(81)]) {
    const dir = fresh();
    const io = context(dir);
    const code = await main([name, "d", "--cli", stubCli(dir), "--out", join(dir, "out")], io);
    assert.notEqual(code, EXIT_WRITTEN, JSON.stringify(name));
    assert.equal(ran(dir), false, `the tool was run for ${JSON.stringify(name)}`);
    assert.equal(existsSync(join(dir, "out")), false, "no folder, no file");
  }
});

test("a tool that fails writes no file and says its exit status", async () => {
  const dir = fresh();
  const io = context(dir);
  const code = await main(["my-name", "d", "--cli", stubCli(dir, { stdout: "", status: 1 }), "--out", join(dir, "out")], io);
  assert.equal(code, EXIT_NOT_WRITTEN);
  assert.equal(existsSync(join(dir, "out", "my-name.json")), false);
  assert.match(io.lines.err.join("\n"), /exit(ed)? (status|code)? ?1|status 1/);
});

test("a tool that writes to standard error writes no file, even when it exits 0 with a result", async () => {
  const dir = fresh();
  const io = context(dir);
  const code = await main(["my-name", "d", "--cli", stubCli(dir, { stderr: "a diagnostic\n" }), "--out", join(dir, "out")], io);
  assert.equal(code, EXIT_NOT_WRITTEN);
  assert.equal(existsSync(join(dir, "out", "my-name.json")), false);
  assert.match(io.lines.err.join("\n"), /standard error|stderr/);
});

test("an error result writes no file and names the error", async () => {
  for (const status of [0, 1]) {
    const dir = fresh();
    const io = context(dir);
    const code = await main(["my-name", "d", "--cli", stubCli(dir, { stdout: `${refusal}\n`, status }), "--out", join(dir, "out")], io);
    assert.equal(code, EXIT_NOT_WRITTEN, `exit ${status}`);
    assert.equal(existsSync(join(dir, "out", "my-name.json")), false);
    assert.match(io.lines.err.join("\n"), /invalid-field|error/);
  }
});

test("extra output writes no file: two lines, text that is not a result, or nothing at all", async () => {
  for (const stdout of [`${result}\n${result}\n`, `${result}\nextra\n`, "not json\n", "", `[${result}]\n`]) {
    const dir = fresh();
    const code = await main(["my-name", "d", "--cli", stubCli(dir, { stdout }), "--out", join(dir, "out")], context(dir));
    assert.equal(code, EXIT_NOT_WRITTEN, JSON.stringify(stdout));
    assert.equal(existsSync(join(dir, "out", "my-name.json")), false, JSON.stringify(stdout));
  }
});

test("a missing tool says to build it and writes nothing", async () => {
  const dir = fresh();
  const io = context(dir);
  const code = await main(["my-name", "d", "--cli", join(dir, "no-such-tool"), "--out", join(dir, "out")], io);
  assert.equal(code, EXIT_NOT_WRITTEN);
  assert.equal(existsSync(join(dir, "out", "my-name.json")), false);
  assert.match(io.lines.err.join("\n"), /cargo build --workspace --locked/);
});

test("an existing file is never overwritten unless --force is given", async () => {
  const dir = fresh();
  const out = join(dir, "out");
  mkdirSync(out, { recursive: true });
  const path = join(out, "my-name.json");
  writeFileSync(path, "ORIGINAL");
  const io = context(dir);
  const code = await main(["my-name", "d", "--cli", stubCli(dir), "--out", out], io);
  assert.equal(code, EXIT_NOT_WRITTEN);
  assert.equal(readFileSync(path, "utf8"), "ORIGINAL", "untouched");
  assert.match(io.lines.err.join("\n"), /already exists|--force/);
  assert.equal(ran(dir), false, "the tool is not even run for a file it could not write");
  const forced = await main(["my-name", "d", "--cli", stubCli(dir), "--out", out, "--force"], context(dir));
  assert.equal(forced, EXIT_WRITTEN);
  assert.notEqual(readFileSync(path, "utf8"), "ORIGINAL");
});

test("--out names the folder (made when missing) and the default is fixtures/viewer under the working folder", async () => {
  const dir = fresh();
  const deep = join(dir, "a", "b");
  assert.equal(await main(["named", "d", "--cli", stubCli(dir), "--out", deep], context(dir)), EXIT_WRITTEN);
  assert.ok(existsSync(join(deep, "named.json")));
  const code = await main(["by-default", "d", "--cli", stubCli(dir)], context(dir));
  assert.equal(code, EXIT_WRITTEN);
  assert.ok(existsSync(join(dir, "fixtures", "viewer", "by-default.json")), "the default folder is fixtures/viewer");
});

test("makeFixture gives the path of what it wrote, or the reason it wrote nothing", () => {
  const dir = fresh();
  const good = makeFixture({ name: "my-name", description: "d", requestText: request, outDir: join(dir, "out"), cliPath: stubCli(dir), force: false });
  assert.equal(good.ok, true);
  assert.equal(good.path, join(dir, "out", "my-name.json"));
  const bad = makeFixture({ name: "my-name", description: "d", requestText: request, outDir: join(dir, "out2"), cliPath: stubCli(dir, { status: 1 }), force: false });
  assert.equal(bad.ok, false);
  assert.ok(typeof bad.reason === "string" && bad.reason.length > 0);
});
