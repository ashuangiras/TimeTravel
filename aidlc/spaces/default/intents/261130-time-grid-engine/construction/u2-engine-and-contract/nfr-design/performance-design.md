# Performance Design — u2-engine-and-contract

How the engine is built so that the heavy cases stay cheap, and how the baselines are measured. Targets and gates are unchanged: under 50 ms p95 for the typical request, everything else a recorded baseline, nothing a merge gate.

## Sources

- **NR** `../nfr-requirements/performance-requirements.md`, `scalability-requirements.md`, `tech-stack-decisions.md`.
- **NDQ** `nfr-design-questions.md`: Q2 (pre-merge runtime about five minutes).
- **FD** `../functional-design/rules.md`: BR4.2, BR4.9, BR4.10, BR5.1, BR5.2.
- **U1** `../../u1-walking-skeleton/nfr-design/performance-design.md`: the native timing program and the browser measurement page this design extends.

## Design

| ID | Design | Source |
|----|--------|--------|
| NFR3.1 | The typical request stays on the checked 128-bit path: no heap allocation for exact values, one pattern per distinct group size (one for 4/4 grouped 1+1+1+1), and one pass to place it in each bar. The measured figures from B1 (native p95 0.110 ms) leave a wide margin to 50 ms; the baseline is re-measured at the checkpoint on the same fixture. | NR NFR3.1, FD BR4.2 |
| NFR3.2 | The native timing program and the browser measurement page of U1 keep their layout (warm-up discarded, p50 and p95, start-up reported once and separately, result conversion included on the bridge path) and gain the cases a to g as named rows. | NR NFR3.2, U1 |
| NFR3.3 | The checkpoint report lists every case with its p50 and p95 natively and through the bridge, and a proposed numeric target for each heavy case for the owner's approval. No target is set before that review. | NR NFR3.3 |
| NFR3.4 | The seven cases are fixed requests stored as files beside the measurement tools: (a) the two-bar typical request; (b) the same with `force-wide`; (c) one bar, 192 kHz, division 50,000 (200,000 positions); (d) 10,000 bars 4/4 with no divisions; (e) 10,000 bars of 32/4 grouped as 32 single beats with no divisions; (f) 10,000 bars 4/4 at 48 kHz with division 5 (200,000 positions); (g) the same with division 6 (refused, 240,000). Each report row carries its letter. | NR NFR3.4, NFR3.16 |
| NFR3.5 | `force-wide` is an engine Cargo feature, off by default, that only changes which path the exact-arithmetic module tries first. The native measurement program forwards it through its own optional feature of the same name. The forced-wide bridge is a **separate** measurement build of the bridge crate made with `cargo build -p timetravel-bridge --target wasm32-unknown-unknown --release --target-dir target/bridge-measure --features timetravel-engine/force-wide` (Cargo accepts a dependency's feature in this form, so no manifest feature is added to the bridge; a plain `--features force-wide` would fail), whose wasm-bindgen output goes to `target/bridge-measure/pkg/` and is loaded by the measurement page through a query option; it is never copied into `dist/viewer`. The shipped builds are checked as in `security-design.md` (NFR10.9). | NR NFR3.5 |
| NFR3.6 | The measurement tools report met or missed and never fail the pre-merge command; they are not part of it. | NR NFR3.6 |
| NFR3.7 | A later Bolt that changes engine behaviour or the bridge re-runs the same cases and compares with the baselines stored in the Bolt's evidence file. | NR NFR3.7 |
| NFR3.10 | Cost follows the answer: the ruler is built from bar offsets by one multiplication each (no loop over frames); positions are placed from the cached pattern. A million-frame range with no divisions costs only the ruler. | NR NFR3.10 |
| NFR3.11 | The pattern for a group size is built by a k-way merge over the available divisions' fractions, ordered by exact value, with the weighted running total checked after each entry; the build stops at the first entry that makes the weighted total times the bar count exceed 200,000. At most about 200,001 entries are produced for a refused request. | NR NFR3.11, FD BR4.9 |
| NFR3.12 | The wide-arithmetic fallback runs only when a checked step overflows. Ordinary requests never touch it, so it adds no cost to the typical case; case (b) shows its cost. | NR NFR3.1, FD BR5.2 |
| NFR4.1 | Not part of U2; handed to U5, U6 and U8. | NR NFR4.1 |
| NFR5.1 | The updated browser checks are rerun in the browsers the agent can drive, with versions recorded and the rest marked unverified. | NR NFR5.1 |
| NFR5.2 | Handed to U5, U6 and U8. | NR NFR5.2 |
| NFR6.1 | Not part of U2. | NR NFR6.1 |
| NFR8.3 | The pre-merge command aims for about **five minutes** (owner decision). It prints each step's time and the total. The seeded sets are sized from the first full run so that the total stays near the aim; the full forced-wide engine suite and its separate Clippy run are kept. If the command runs long, the slow steps are named at the checkpoint with a proposal, and the matrix, boundary and U1 compatibility checks are never the ones shortened. | NDQ Q2, NR NFR8.3 |

## Assumptions & Open Questions

- Which seeded sets to shrink if the five-minute aim is exceeded is decided from the measured step times at the checkpoint, with the owner. [NDQ Q2]
