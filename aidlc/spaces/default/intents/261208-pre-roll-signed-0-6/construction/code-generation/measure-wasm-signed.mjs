// Node and compiled-WebAssembly timing of the bridge's text entry for requests that read a position
// before bar 1 and the same requests that do not (contract 0.6, B3). A report, not a gate, and Node
// evidence, not browser evidence. Usage:
//   node measure-wasm-signed.mjs target/batch-wasm-0-6/pkg
import { createRequire } from "node:module";
import { performance } from "node:perf_hooks";
import path from "node:path";

const require = createRequire(import.meta.url);
const bridge = require(path.resolve(process.argv[2], "timetravel_bridge.js"));

const timeline =
  '"tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000';
const grid = (version, startBar) =>
  `{"version":"${version}",${timeline},"startBar":${startBar},"barCount":1,"divisions":[2]}`;
const points = (bar) =>
  Array.from({ length: 10 }, (_, i) => `{"bar":${bar},"span":${(i % 4) + 1},"fraction":{"numerator":"${i % 3}","denominator":"7"}}`).join(",");
const resolve = (version, bar) => `{"version":"${version}","operation":"resolve",${timeline},"points":[${points(bar)}]}`;
const locate = (version, frame) =>
  `{"version":"${version}","operation":"locate",${timeline},"times":[{"frame":"${frame}"}],"divisions":[3]}`;

const cases = [
  ["grid, one bar, bar 1, at 0.5", grid("0.5", 1)],
  ["grid, one bar, bar 1, at 0.6", grid("0.6", 1)],
  ["grid, one bar, bar -1, at 0.6", grid("0.6", -1)],
  ["resolve 10 points, bar 1, at 0.5", resolve("0.5", 1)],
  ["resolve 10 points, bar 1, at 0.6", resolve("0.6", 1)],
  ["resolve 10 points, bar -1, at 0.6", resolve("0.6", -1)],
  ["locate quantized, frame 1000, at 0.5", locate("0.5", 1000)],
  ["locate quantized, frame 1000, at 0.6", locate("0.6", 1000)],
  ["locate quantized, frame -1000, at 0.6", locate("0.6", -1000)],
];
const warm = 1000;
const runs = 10000;
const samples = cases.map(() => []);
for (let round = 0; round < warm + runs; round += 1) {
  cases.forEach(([label, text], index) => {
    const started = performance.now();
    const answer = bridge.handleRequest(text);
    const micros = (performance.now() - started) * 1000;
    if (answer.startsWith('{"kind":"error"')) throw new Error(`${label}: ${answer.slice(0, 160)}`);
    if (round >= warm) samples[index].push(micros);
  });
}
samples.forEach((values, index) => {
  values.sort((a, b) => a - b);
  const at = (fraction) => values[Math.ceil(values.length * fraction) - 1];
  console.log(`${cases[index][0].padEnd(40)}: p50 ${at(0.5).toFixed(2)} us  p95 ${at(0.95).toFixed(2)} us  (${values.length} runs after ${warm} warm-up)`);
});
console.log(`node ${process.version}, ${process.platform}-${process.arch}`);
