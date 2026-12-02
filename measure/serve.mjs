// A small static file server for the measurement and browser-check tools. It
// uses only Node's standard library and listens on 127.0.0.1 only (NFR7.2).
//
// Command line (the browser measurement page):
//
//   node measure/serve.mjs                         serve the measurement page on 127.0.0.1:8090
//   node measure/serve.mjs --port 8091             another port
//   node measure/serve.mjs --root dist/viewer      serve one folder as the site root
//
// By default the site is made of three folders, all inside the repository:
//
//   /          measure/             the measurement page and its script
//   /bridge/   target/viewer-bridge/  the bridge's WebAssembly module
//                                   (build it with: bash scripts/build-bridge-module.sh)
//   /bridge-wide/ target/bridge-measure/pkg/  the forced-wide bridge, case b only
//                                   (build it with: bash scripts/measure-bridge-wide.sh)
//   /fixtures/ fixtures/            the request fixtures
//
// The measurement page is served cross-origin isolated (COOP and COEP headers)
// so the browser's clock is as fine as it will give (5 microseconds in Chrome
// rather than 100), and nothing is cached, so the start-up time includes the
// download.

import { createServer } from "node:http";
import { createReadStream, existsSync, statSync } from "node:fs";
import { dirname, extname, join, normalize, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
export const repositoryRoot = resolve(here, "..");

const TYPES = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".mjs": "text/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".json": "application/json; charset=utf-8",
  ".wasm": "application/wasm",
};

export const MEASUREMENT_SITE = [
  ["/bridge/", join(repositoryRoot, "target", "viewer-bridge")],
  // The forced-wide bridge measurement build (scripts/measure-bridge-wide.sh), for
  // case b only; never copied into the shipped viewer.
  ["/bridge-wide/", join(repositoryRoot, "target", "bridge-measure", "pkg")],
  ["/fixtures/", join(repositoryRoot, "fixtures")],
  ["/", here],
];

/**
 * Starts the server on 127.0.0.1.
 *
 *   mounts    [[url prefix, folder], ...], the first prefix that matches wins
 *   port      0 picks a free port
 *   isolated  send the COOP and COEP headers (default true)
 *   override  optional (url path) => { status, body, contentType? } | null, to
 *             make a file fail on purpose (the browser checks use it for a
 *             failed start) or to serve a test-only replacement; `contentType`
 *             defaults to plain text, and a replacement ES module needs a
 *             JavaScript type, which a module script or module worker insists on
 */
export function startServer({ mounts, port = 0, isolated = true, override = null }) {
  const server = createServer((request, response) => {
    const url = new URL(request.url ?? "/", "http://127.0.0.1");
    const path = decodeURIComponent(url.pathname);
    const forced = override ? override(path) : null;
    if (forced) {
      response.writeHead(forced.status, { "Content-Type": forced.contentType ?? "text/plain; charset=utf-8", "Cache-Control": "no-store" });
      response.end(forced.body ?? "");
      return;
    }
    for (const [prefix, folder] of mounts) {
      if (!path.startsWith(prefix)) continue;
      let relative = path.slice(prefix.length);
      if (relative === "" || relative.endsWith("/")) relative += "index.html";
      const file = normalize(join(folder, relative));
      // Never serve anything outside the mounted folder.
      if (file !== folder && !file.startsWith(folder + sep)) break;
      if (!existsSync(file) || !statSync(file).isFile()) continue;
      const headers = {
        "Content-Type": TYPES[extname(file)] ?? "application/octet-stream",
        "Cache-Control": "no-store",
      };
      if (isolated) {
        headers["Cross-Origin-Opener-Policy"] = "same-origin";
        headers["Cross-Origin-Embedder-Policy"] = "require-corp";
      }
      response.writeHead(200, headers);
      createReadStream(file).pipe(response);
      return;
    }
    response.writeHead(404, { "Content-Type": "text/plain; charset=utf-8" });
    response.end("not found");
  });
  return new Promise((resolveStart, rejectStart) => {
    server.once("error", rejectStart);
    server.listen(port, "127.0.0.1", () => {
      const { port: bound } = server.address();
      resolveStart({ server, port: bound, url: `http://127.0.0.1:${bound}/` });
    });
  });
}

function parseArguments(argv) {
  const options = { port: 8090, root: null };
  for (let index = 0; index < argv.length; index += 1) {
    if (argv[index] === "--port") options.port = Number.parseInt(argv[++index], 10);
    else if (argv[index] === "--root") options.root = resolve(argv[++index]);
    else throw new Error(`unknown argument ${argv[index]}`);
  }
  if (!Number.isInteger(options.port) || options.port < 0 || options.port > 65535) {
    throw new Error("--port must be a whole number from 0 to 65535");
  }
  return options;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const options = parseArguments(process.argv.slice(2));
  const mounts = options.root ? [["/", options.root]] : MEASUREMENT_SITE;
  const { url } = await startServer({ mounts, port: options.port, isolated: options.root === null });
  process.stdout.write(`serving ${options.root ?? "the measurement page"} on ${url} (127.0.0.1 only); stop with Ctrl-C\n`);
}
