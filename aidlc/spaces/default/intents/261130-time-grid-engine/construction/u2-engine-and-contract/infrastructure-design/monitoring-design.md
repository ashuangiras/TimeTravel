# Monitoring Design — u2-engine-and-contract

There is no runtime monitoring: no service, log, metric stream or alert exists. "Monitoring" is the measurements and evidence recorded at the Bolt checkpoint, in U1's fixed report layout.

## Sources

- **NDS** `../nfr-design/performance-design.md`, `scalability-design.md`, `observability-design.md`; **NR** `../nfr-requirements/performance-requirements.md`, `scalability-requirements.md`, `observability-requirements.md`.
- **NDQ** `../nfr-design/nfr-design-questions.md`: Q2 (per-step timings and the total).

## Checkpoint measurements

| Metric | Cases and method | Recorded as | Gate |
|--------|------------------|-------------|------|
| Engine speed, native | Cases a to g (typical, forced-wide, 200,000 positions alone, 4/4 10,000-bar ruler, largest ruler, combined maximum, refused for size); warm p50 and p95 | A report row per case with the runs, machine and Rust version | Recorded; 50 ms p95 target for case a only; never a gate (NFR3.1 to NFR3.6) |
| Engine speed, bridge | The same cases through the initialized bridge including result conversion; case b through the forced-wide bridge measurement build; start-up reported separately | A report row per case with the browser and version | Recorded; never a gate |
| Response size | Encoded response bytes for cases c, d, e, f natively and through the bridge | Report rows; then written into the contract summary and README as expected sizes | Recorded (NFR3.13, NFR3.15) |
| Memory | Peak native process memory; bridge WebAssembly linear memory after the call, reported apart from whole-browser memory | Report rows with how each was read | Recorded (NFR3.13) |
| Pre-merge run time | Per-step times and the total printed by `scripts/check.sh` | Report row; the aim is about five minutes; if exceeded, the slow steps are named with a proposal | Recorded (NFR8.3, NDQ Q2) |
| Dependencies | Version, licence and release date of each new crate; the resolved versions from `Cargo.lock` | Report table | Recorded (NFR9.1) |
| Compatibility with U1 | The observation on `17bf5b0`, the frozen fixtures, the generated groups compared and the limit regressions | Report section | The check itself is a gate in the command (NFR10.5) |
| Browsers | Updated browser checks rerun in the drivable browsers; versions; what is unverified | Report section | Recorded (NFR5.1) |

## Where the evidence lives

The full evidence is a file in the unit record (`construction/u2-engine-and-contract/code-generation/checkpoint-evidence.md`); a short summary goes in `docs/checkpoints/` and into the Bolt's squash commit, as in B1.

## Assumptions & Open Questions

- Numeric targets for the heavy cases are proposed from the baselines at the checkpoint, for the owner's approval. [NR NFR3.3]
