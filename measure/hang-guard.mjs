// The hang guard of the browser check scripts (Bolt 8, unit U7; plan Step 11):
// `--max-minutes` with a default of 20, and a watchdog that stops a run that has
// not finished, with exit status 3 and never a pass. It is the pattern of
// measure/frame-rate.mjs, written once so it can be tested without a browser.
// measure/browser-checks.mjs imports it.

export const DEFAULT_MAX_MINUTES = 20;
export const EXIT_STOPPED = 3;

/** The limit in minutes from `--max-minutes <n>` in the arguments; `fallback` when absent. A value that is not a positive number throws. */
export function parseMaxMinutes(argv, fallback = DEFAULT_MAX_MINUTES) {
  const at = argv.indexOf("--max-minutes");
  if (at === -1) return fallback;
  const raw = argv[at + 1];
  const value = raw === undefined || raw.trim() === "" ? Number.NaN : Number(raw);
  if (!Number.isFinite(value) || !(value > 0)) throw new Error("--max-minutes must be a positive number");
  return value;
}

/**
 * Arms the watchdog. After `minutes` it writes a line naming the script and the
 * limit (and saying the run is not a pass), calls `onStop` (to close Chrome), and
 * then exits with status 3 (after `onStop` finishes, or after `graceMs` if it
 * hangs). Returns a function that disarms it. `timers` and `exit` stand in for
 * setTimeout, clearTimeout and process.exit in the tests.
 */
export function armHangGuard({
  script,
  minutes,
  onStop = async () => {},
  write = (line) => process.stderr.write(`${line}\n`),
  exit = (code) => process.exit(code),
  timers = { set: (callback, ms) => setTimeout(callback, ms), clear: (handle) => clearTimeout(handle) },
  graceMs = 5000,
}) {
  const handle = timers.set(async () => {
    write(`${script}: stopped after ${minutes} minutes without finishing (a hang guard, --max-minutes). The results above are partial; the run is not a pass.`);
    // Set before waiting, so a browser that will not close cannot keep the guard from exiting.
    const grace = timers.set(() => exit(EXIT_STOPPED), graceMs);
    try {
      await onStop();
    } catch {
      // Nothing more can be done; the exit below still happens.
    }
    timers.clear(grace);
    exit(EXIT_STOPPED);
  }, minutes * 60000);
  return () => timers.clear(handle);
}
