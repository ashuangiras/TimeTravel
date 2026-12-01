// Runs the browser measurement page (measure/index.html) in headless Chrome and
// prints its report, so the measurement can be repeated with one command and no
// clicking:
//
//   bash scripts/build-bridge-module.sh      (once; builds target/viewer-bridge/)
//   node measure/page-report.mjs [--browser chrome|firefox]
//
// To measure by hand in any browser instead (Chrome, Firefox, Safari):
//
//   node measure/serve.mjs                    then open http://127.0.0.1:8090/
//                                             and press "Run measurement"
//
// It serves the page on 127.0.0.1 only, on a free port, for the length of the run.
// It is not part of scripts/check.sh and always exits 0 for a missed target.

import { cpus, platform, arch } from "node:os";
import { existsSync } from "node:fs";
import { join } from "node:path";

import { browserKind, launchBrowser } from "./browsers.mjs";
import { MEASUREMENT_SITE, repositoryRoot, startServer } from "./serve.mjs";

const bridge = join(repositoryRoot, "target", "viewer-bridge", "timetravel_bridge_bg.wasm");
if (!existsSync(bridge)) {
  process.stderr.write("page-report: target/viewer-bridge is missing. Run: bash scripts/build-bridge-module.sh\n");
  process.exit(1);
}

const { server, url } = await startServer({ mounts: MEASUREMENT_SITE });
const page = await launchBrowser(browserKind(), "page-report");
try {
  const machine = `${cpus()[0]?.model ?? "CPU not reported"} (${platform()} ${arch()}, ${cpus().length} logical processors)`;
  await page.navigate(`${url}?autorun=1&machine=${encodeURIComponent(machine)}`);
  await page.waitFor("typeof measurementReport === 'string' || typeof measurementError === 'string'", { timeout: 120000, label: "the measurement" });
  const report = await page.evaluate("globalThis.measurementReport ?? ('Measurement failed: ' + globalThis.measurementError)");
  process.stdout.write(`${report}\n`);
  const problems = page.console.filter((entry) => entry.level === "error" || entry.level === "warning");
  if (problems.length > 0) {
    process.stderr.write(`page-report: the console held ${JSON.stringify(problems)}\n`);
  }
} finally {
  await page.close();
  server.close();
}
