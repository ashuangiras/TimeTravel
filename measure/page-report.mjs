// Runs the browser measurement page (measure/index.html) in headless Chrome or
// Firefox and prints its report, so the measurement can be repeated with one
// command and no clicking:
//
//   bash scripts/build-bridge-module.sh      (once; builds target/viewer-bridge/)
//   node measure/page-report.mjs [--browser chrome|firefox]               # case a
//   node measure/page-report.mjs --cases a,c,d,e,f,g                      # several cases
//   bash scripts/measure-bridge-wide.sh                                   # once, for case b
//   node measure/page-report.mjs --cases b                                # case b, forced-wide bridge
//
// Each case gets a fresh browser, a fresh page load and so a fresh WebAssembly
// instance, so the module's linear memory belongs to that case alone. Next to the
// page's own report it reads the whole-browser memory from outside: the resident
// set size (RSS) of the browser's process tree, sampled while the case runs
// (shared pages are counted once per process, so the sum overstates a little). That
// figure is reported apart from the WebAssembly linear memory.
//
// To measure by hand in any browser instead (Chrome, Firefox, Safari):
//
//   node measure/serve.mjs                    then open http://127.0.0.1:8090/
//                                             and press "Run measurement"
//                                             (add ?case=c to choose a case)
//
// It serves the page on 127.0.0.1 only, on a free port, for the length of the run.
// It is not part of scripts/check.sh and always exits 0 for a missed target.

import { execFile } from "node:child_process";
import { cpus, platform, arch } from "node:os";
import { existsSync } from "node:fs";
import { join } from "node:path";

import { browserKind, launchBrowser } from "./browsers.mjs";
import { MEASUREMENT_SITE, repositoryRoot, startServer } from "./serve.mjs";

function argumentValue(name) {
  const at = process.argv.indexOf(name);
  return at === -1 ? null : process.argv[at + 1];
}

const letters = (argumentValue("--cases") ?? argumentValue("--case") ?? "a").split(",").map((letter) => letter.trim());
const needsOrdinary = letters.some((letter) => letter !== "b");
const needsWide = letters.includes("b");
const ordinary = join(repositoryRoot, "target", "viewer-bridge", "timetravel_bridge_bg.wasm");
const wide = join(repositoryRoot, "target", "bridge-measure", "pkg", "timetravel_bridge_bg.wasm");
if (needsOrdinary && !existsSync(ordinary)) {
  process.stderr.write("page-report: target/viewer-bridge is missing. Run: bash scripts/build-bridge-module.sh\n");
  process.exit(1);
}
if (needsWide && !existsSync(wide)) {
  process.stderr.write("page-report: target/bridge-measure/pkg is missing. Run: bash scripts/measure-bridge-wide.sh\n");
  process.exit(1);
}

/** The resident set size, in bytes, of a process and all its descendants. */
function treeRss(rootPid) {
  return new Promise((resolveRss) => {
    execFile("ps", ["-axo", "pid=,ppid=,rss="], { maxBuffer: 16 * 1024 * 1024 }, (error, stdout) => {
      if (error) return resolveRss(0);
      const children = new Map();
      const rss = new Map();
      for (const line of stdout.split("\n")) {
        const [pid, ppid, kilobytes] = line.trim().split(/\s+/).map(Number);
        if (!Number.isFinite(pid)) continue;
        rss.set(pid, kilobytes * 1024);
        children.set(ppid, [...(children.get(ppid) ?? []), pid]);
      }
      let total = 0;
      const pending = [rootPid];
      while (pending.length > 0) {
        const pid = pending.pop();
        total += rss.get(pid) ?? 0;
        pending.push(...(children.get(pid) ?? []));
      }
      resolveRss(total);
    });
  });
}

const mebibytes = (bytes) => `${(bytes / 1048576).toFixed(1)} MiB`;
const sleep = (milliseconds) => new Promise((done) => setTimeout(done, milliseconds));

const { server, url } = await startServer({ mounts: MEASUREMENT_SITE });
const summary = [];
try {
  const machine = `${cpus()[0]?.model ?? "CPU not reported"} (${platform()} ${arch()}, ${cpus().length} logical processors)`;
  for (const letter of letters) {
    const page = await launchBrowser(browserKind(), `page-report-${letter}`);
    try {
      const idle = await treeRss(page.child.pid);
      let peak = idle;
      let sampling = true;
      const sampler = (async () => {
        while (sampling) {
          peak = Math.max(peak, await treeRss(page.child.pid));
          await sleep(150);
        }
      })();
      const bridgeOption = letter === "b" ? "&bridge=wide" : "";
      await page.navigate(`${url}?autorun=1&case=${letter}${bridgeOption}&machine=${encodeURIComponent(machine)}`);
      await page.waitFor("typeof measurementReport === 'string' || typeof measurementError === 'string'", {
        timeout: 900000,
        label: `the measurement of case ${letter}`,
      });
      sampling = false;
      await sampler;
      peak = Math.max(peak, await treeRss(page.child.pid));
      const report = await page.evaluate("globalThis.measurementReport ?? ('Measurement failed: ' + globalThis.measurementError)");
      const data = await page.evaluate("globalThis.measurementData ?? null");
      process.stdout.write(`${report}\n`);
      process.stdout.write(
        `Browser memory: whole-browser process tree, resident set size: ${mebibytes(idle)} idle before the page, peak ${mebibytes(peak)} while the case ran (sampled every 150 ms; shared pages counted once per process)\n\n`,
      );
      summary.push({ letter, data, idle, peak });
      const problems = page.console.filter((entry) => entry.level === "error" || entry.level === "warning");
      if (problems.length > 0) {
        process.stderr.write(`page-report: the console held ${JSON.stringify(problems)}\n`);
      }
    } finally {
      await page.close();
    }
  }
  if (summary.length > 1) {
    process.stdout.write("Summary (one line per case; times in ms, sizes in bytes)\n");
    for (const { letter, data, idle, peak } of summary) {
      if (!data) {
        process.stdout.write(`  ${letter}: failed\n`);
        continue;
      }
      process.stdout.write(
        `  ${letter}: p50 ${data.p50.toFixed(3)}, p95 ${data.p95.toFixed(3)}, response ${data.responseBytes}, wasm memory ${data.wasmMemoryAfter}, browser peak RSS ${peak} (idle ${idle}), start-up ${data.startup.toFixed(1)}\n`,
      );
    }
  }
} finally {
  server.close();
}

