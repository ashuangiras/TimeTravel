# Monitoring Design — u3-surfaces

There is no runtime monitoring: no service, log, metric stream or alert exists, and neither surface writes a log or keeps a counter. "Monitoring" is the measurements and evidence recorded at the Bolt checkpoint, in the fixed report layout of U1 and U2.

## Sources

- **NDS** `../nfr-design/performance-design.md` (PD2 to PD6), `observability-design.md` (OD1 to OD4), `scalability-design.md`; **NR** `../nfr-requirements/performance-requirements.md` (NFR3.3, NFR3.4), `observability-requirements.md` (NFR10.13).

## Checkpoint measurements

| Metric | Cases and method | Recorded as | Gate |
|--------|------------------|-------------|------|
| CLI end-to-end speed | The real release `timetravel` for the typical request (case a) and cases c, e, f, g: fresh process per run, warm caches, request on stdin, both output streams drained concurrently, clock from before the spawn to exit and end of file; nearest-rank p50 and p95, 200, 30 and 100 measured runs after 20, 3 and 10 warm-ups | A `cli_measure` report block per case with the run counts, machine, macOS, Rust and build rows | Recorded as a **baseline**; no target and no verdict (NFR3.3, NFR3.4) |
| CLI peak memory | One separate `/usr/bin/time -l` pass per case, parsed by the `maximum resident set size` label; exit code and the tool's stderr checked apart from the report | Report row per case, kept apart from the WebAssembly linear memory and whole-browser memory figures of U2 | Recorded (NFR3.4) |
| CLI response size | Bytes of the stdout line (success cases) or stderr line (case g), final newline included | Report row per case | Recorded (NFR3.4) |
| Library and bridge speed | Not re-measured: U3 changes neither path | U2's figures cited in the evidence | Not applicable (NFR3.1) |
| Pre-merge run time | Per-step times and the total printed by `scripts/check.sh` | Report row; aim about five minutes | Recorded (NFR8.1, NFR8.2) |
| Surface agreement | Count of raw-input cases and boundary cases compared across the library, the real program and the compiled bridge; argument cases; the two real-process tests | Report section | The tests are gates in `scripts/check.sh` (NFR2.1, NFR10.1, NFR10.8, NFR10.9) |
| Test count and coverage | Tests added and passing; engine line coverage | Report rows; the 80% floor stays the gate | Gate (80%), scoped as before |
| Browsers | Not rerun; the unverified items carried forward | Report section | Not applicable (NFR5.1) |

## Where the evidence lives

The full evidence is a file in the unit record (`construction/u3-surfaces/code-generation/checkpoint-evidence.md`); a short summary goes in `docs/checkpoints/` and into the Bolt's squash commit, as in B1 and B2; the CLI figures are also added to the README's expected-size note with date and method (NFR10.13).

## Assumptions & Open Questions

- If a CLI figure looks unsafe, it is recorded with a proposed fix for the owner's decision; no limit is added in U3. [NR NFR3.5]
