// Tests of the hang guard of the browser check scripts (Bolt 8, unit U7; plan Step
// 11): `--max-minutes` (default 20) and the watchdog that stops a run with exit
// status 3. They need no browser: the timers and the exit are stand-ins.
//
//   node --test measure/hang-guard.test.mjs
//
// The last test reads measure/browser-checks.mjs as text: importing it would run
// the whole browser check, so the wiring is checked from its source.
//
// Written before the code: against the checkpoint-1 skeleton these fail on
// behaviour.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import { DEFAULT_MAX_MINUTES, EXIT_STOPPED, armHangGuard, parseMaxMinutes } from "./hang-guard.mjs";

const here = dirname(fileURLToPath(import.meta.url));

test("the default limit is 20 minutes and the exit status of a stopped run is 3", () => {
  assert.equal(DEFAULT_MAX_MINUTES, 20);
  assert.equal(EXIT_STOPPED, 3);
  assert.equal(parseMaxMinutes([]), 20);
  assert.equal(parseMaxMinutes(["--only", "A1"]), 20);
});

test("--max-minutes takes a positive number, whole or fractional", () => {
  assert.equal(parseMaxMinutes(["--max-minutes", "5"]), 5);
  assert.equal(parseMaxMinutes(["--shots", "--max-minutes", "0.5", "--only", "A1"]), 0.5);
  assert.equal(parseMaxMinutes([], 7), 7, "the fallback is the caller's");
});

test("a value that is not a positive number is refused", () => {
  for (const bad of ["0", "-1", "abc", "", "NaN", "Infinity"]) {
    assert.throws(() => parseMaxMinutes(["--max-minutes", bad]), /--max-minutes must be a positive number/, JSON.stringify(bad));
  }
  assert.throws(() => parseMaxMinutes(["--max-minutes"]), /--max-minutes must be a positive number/);
});

/** Stand-ins for the timer functions and the exit: nothing runs until the test says. */
function fakes() {
  const state = { timers: [], cleared: [], exits: [], lines: [], stopped: 0 };
  return {
    state,
    options: {
      script: "browser-checks",
      minutes: 2,
      onStop: async () => {
        state.stopped += 1;
      },
      write: (line) => state.lines.push(line),
      exit: (code) => state.exits.push(code),
      timers: {
        set: (callback, ms) => {
          state.timers.push({ callback, ms });
          return state.timers.length;
        },
        clear: (handle) => state.cleared.push(handle),
      },
      graceMs: 5000,
    },
  };
}

test("the watchdog is armed for the whole limit, in milliseconds", () => {
  const { state, options } = fakes();
  armHangGuard(options);
  assert.equal(state.timers[0]?.ms, 2 * 60000);
  assert.deepEqual(state.exits, [], "nothing stops at once");
});

test("when it fires it says which script and which limit, stops the browser, and exits 3", async () => {
  const { state, options } = fakes();
  armHangGuard(options);
  await state.timers[0].callback();
  const said = state.lines.join("\n");
  assert.match(said, /browser-checks/);
  assert.match(said, /2 minutes/);
  assert.match(said, /--max-minutes/);
  assert.match(said, /not a pass/);
  assert.equal(state.stopped, 1, "the browser is closed");
  assert.deepEqual(state.exits, [3]);
});

test("a browser that will not close does not keep the guard from exiting: a second timer exits 3 after the grace period", async () => {
  const { state, options } = fakes();
  options.onStop = () => new Promise(() => {}); // never settles
  armHangGuard(options);
  state.timers[0].callback();
  await new Promise((resolve) => setImmediate(resolve));
  assert.equal(state.timers[1]?.ms, 5000, "a grace timer is set");
  state.timers[1].callback();
  assert.deepEqual(state.exits, [3]);
});

test("a run that finishes disarms the guard", () => {
  const { state, options } = fakes();
  const disarm = armHangGuard(options);
  disarm();
  assert.equal(state.cleared.length, 1);
  assert.equal(state.cleared[0], 1, "the first timer is the one cleared");
});

test("browser-checks.mjs reads --max-minutes through the guard and arms it", () => {
  const source = readFileSync(join(here, "browser-checks.mjs"), "utf8");
  assert.match(source, /from "\.\/hang-guard\.mjs"/);
  assert.match(source, /parseMaxMinutes\(/);
  assert.match(source, /armHangGuard\(/);
});
