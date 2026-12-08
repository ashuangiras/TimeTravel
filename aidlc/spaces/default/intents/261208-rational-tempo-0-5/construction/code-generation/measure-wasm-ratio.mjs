// Node and compiled-WebAssembly timing of the bridge's text entry for one decimal and
// two ratio spellings of the same tempo (contract 0.5, B2 Step 8). A report, not a gate,
// and Node evidence, not browser evidence. Usage:
//   node measure-wasm-ratio.mjs target/batch-wasm/pkg
import { createRequire } from "node:module";
import { performance } from "node:perf_hooks";
import path from "node:path";

const require = createRequire(import.meta.url);
const bridge = require(path.resolve(process.argv[2], "timetravel_bridge.js"));

const request = (tempo) =>
  `{"version":"0.5","tempo":{"value":"${tempo}","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":1,"divisions":[]}`;
const spellings = ["120", "133.333333", "400/3", "2000000/15000"];
const requests = spellings.map(request);
const warm = 1000;
const runs = 10000;
const samples = spellings.map(() => []);
for (let round = 0; round < warm + runs; round += 1) {
  requests.forEach((text, index) => {
    const started = performance.now();
    const answer = bridge.handleRequest(text);
    const micros = (performance.now() - started) * 1000;
    if (!answer.startsWith('{"kind":"grid-result"')) throw new Error(`${spellings[index]}: ${answer.slice(0, 120)}`);
    if (round >= warm) samples[index].push(micros);
  });
}
samples.forEach((values, index) => {
  values.sort((a, b) => a - b);
  const at = (fraction) => values[Math.ceil(values.length * fraction) - 1];
  console.log(`tempo ${spellings[index].padStart(14)}: p50 ${at(0.5).toFixed(2)} us  p95 ${at(0.95).toFixed(2)} us  (${values.length} runs after ${warm} warm-up)`);
});
console.log(`node ${process.version}, ${process.platform}-${process.arch}`);
