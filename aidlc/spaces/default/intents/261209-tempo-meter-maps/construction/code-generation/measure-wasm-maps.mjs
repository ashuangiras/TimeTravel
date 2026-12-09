// Node and compiled-WebAssembly timing of the bridge's text entry for contract 0.7 maps (B4).
// A report, not a gate, and Node evidence, not browser evidence. Usage:
//   node measure-wasm-maps.mjs target/batch-wasm-0-7/pkg
import { createRequire } from "node:module";
import { performance } from "node:perf_hooks";
import path from "node:path";

const require = createRequire(import.meta.url);
const bridge = require(path.resolve(process.argv[2], "timetravel_bridge.js"));

const timeline =
  '"tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000';

// 256 changes spread over the whole range: bar 2, then every 3,900 bars; four tempos (100, 120, 150, 180 BPM)
// so the exact bar starts keep small denominators (many distinct tempos would hit the 2^127 - 1 output bound).
const tempos = [100, 120, 150, 180];
const manyChanges = () => {
  const entries = [];
  for (let i = 0; i < 256; i += 1) {
    const bar = i === 0 ? 2 : 2 + i * 3900;
    entries.push(
      `{"at":{"bar":${bar}},"tempo":{"value":"${tempos[i % 4]}","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1]}`,
    );
  }
  return `"changes":[${entries.join(",")}]`;
};
const one = '"changes":[{"at":{"bar":3},"tempo":{"value":"90","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[3,2,2]}]';
const many = manyChanges();

const grid = (version, extra, startBar) =>
  `{"version":"${version}",${timeline}${extra ? "," + extra : ""},"startBar":${startBar},"barCount":1,"divisions":[2]}`;
const points = (bar) =>
  Array.from({ length: 10 }, (_, i) => `{"bar":${bar},"span":${(i % 4) + 1},"fraction":{"numerator":"${i % 3}","denominator":"7"}}`).join(",");
const resolve = (extra, bar) => `{"version":"0.7","operation":"resolve",${timeline}${extra ? "," + extra : ""},"points":[${points(bar)}]}`;
const count = (extra, first, end) =>
  `{"version":"0.7","operation":"count",${timeline}${extra ? "," + extra : ""},"window":{"firstFrame":"${first}","endFrameExclusive":"${end}"},"divisions":[3]}`;
const windowOp = (extra, first, end) =>
  `{"version":"0.7","operation":"window",${timeline}${extra ? "," + extra : ""},"window":{"firstFrame":"${first}","endFrameExclusive":"${end}"},"divisions":[3]}`;

// A frame near bar 1,009,000 in the 256-change map, found with the engine itself.
const farBar = 999000;
const farAnswer = JSON.parse(
  bridge.handleRequest(
    `{"version":"0.7","operation":"resolve",${timeline},${many},"points":[{"bar":${farBar},"span":1,"fraction":{"numerator":"0","denominator":"1"}}]}`,
  ),
);
if (!farAnswer.points) throw new Error(JSON.stringify(farAnswer).slice(0, 300));
const farFrame = BigInt(farAnswer.points[0].time.frame);
const span = 96000n * 4n;

const cases = [
  ["grid one bar, bar 1, 0.6 (no changes)", grid("0.6", "", 1).replace('"0.7"', '"0.6"')],
  ["grid one bar, bar 1, 0.7 (no changes)", grid("0.7", "", 1)],
  ["grid one bar, bar 1, 0.7, one change", grid("0.7", one, 1)],
  ["grid one bar, bar 1, 0.7, 256 changes", grid("0.7", many, 1)],
  ["grid one bar, bar 1,009,000, 256 changes", grid("0.7", many, farBar)],
  ["resolve 10 points, bar 1, 256 changes", resolve(many, 1)],
  ["resolve 10 points, bar 1,009,000, 256 changes", resolve(many, farBar)],
  ["count 4 bars, near bar 1, 256 changes", count(many, 0, 384000)],
  ["count 4 bars, near bar 1,009,000, 256 changes", count(many, farFrame.toString(), (farFrame + span).toString())],
  ["window 4 bars, near bar 1, 256 changes", windowOp(many, 0, 384000)],
  ["window 4 bars, near bar 1,009,000, 256 changes", windowOp(many, farFrame.toString(), (farFrame + span).toString())],
];
const warm = 300;
const runs = 3000;
const samples = cases.map(() => []);
for (let round = 0; round < warm + runs; round += 1) {
  cases.forEach(([label, text], index) => {
    const started = performance.now();
    const answer = bridge.handleRequest(text);
    const micros = (performance.now() - started) * 1000;
    if (answer.startsWith('{"kind":"error"')) throw new Error(`${label}: ${answer.slice(0, 200)}`);
    if (round >= warm) samples[index].push(micros);
  });
}
samples.forEach((values, index) => {
  values.sort((a, b) => a - b);
  const at = (fraction) => values[Math.ceil(values.length * fraction) - 1];
  console.log(`${cases[index][0].padEnd(52)}: p50 ${at(0.5).toFixed(2)} us  p95 ${at(0.95).toFixed(2)} us  (${values.length} runs after ${warm} warm-up)`);
});
console.log(`node ${process.version}, ${process.platform}-${process.arch}`);
