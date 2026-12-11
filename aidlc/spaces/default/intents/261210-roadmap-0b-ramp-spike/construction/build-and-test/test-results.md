# Test results: roadmap stage 0b (exact stepped-ramp feasibility spike)

Frozen SHA `8eb5607bab03cc564543d3829c81ee3d8e3fce65`. The full-check and spike evidence is attributed to that SHA and is reused at this stage, except the one re-run noted below.

## Full check (`bash scripts/check.sh`, unchanged, run once on the frozen SHA)

**PASSED** in 22 min 04 s (aim about 5 min, measured, not a gate); coverage floor 80% met (workspace total 94.73% lines, 96.50% functions, 97.89% regions). It proves the shipped tree is unchanged: the experiment is outside the workspace.

## The experiment

| Check | Result |
|---|---|
| Known-answer tests (`tools/test_gen.py`, `test_oracle.py`) | 26 passed (they failed first with `ModuleNotFoundError`); re-run by the advisory reviewer and at this stage |
| Mutation check (`tools/mutation_check.py`) | 3 of 3 detected (an oracle fraction, a wrong tempo string, unreduced strings) |
| Rust layer | fmt and clippy `-D warnings` clean; `--check-only` 14 PASS; Rust and Python lattices agree on all 84 (case, rate, q) maps |
| Clean offline locked build, fresh target directory | finished; 15 registry packages equal the repository lock (0 differences) |
| G1 reproducer (`tools/g1_repro.py`) | exit 0, "G1 reproduces" |
| **Re-run at this stage** | `tools/run.py --case R1 --rate 48000 --q 8`: (a)=0, ok=941, (b)=0, (c)=0, matching the recorded run |

## Spike results by failure class

(a) input-limit failures, (b) exact-output refusals, (c) oracle mismatches. From `spike-report.md` and `evidence/`.

| Run | Maps | Requests ok | (a) | (b) | (c) |
|---|---|---|---|---|---|
| Primary lattice q = 8, R1 to R4, three rates | 12 | 11,292 | 0 | 0 | 0 |
| q = 1, 2, 4, 16, 32 | 60 | 941 per map | 0 | 0 | 0 |
| q = 64 at 44.1k and 48k | 8 | 941 per map | 0 | 0 | 0 |
| q = 64 at 96k | 4 | none sent | 56 of 256 steps (7-digit denominator limit) | 0 | 0 |
| Control: distinct integer tempos | 1 | 469 | 0 | 470 | 2 (G1) |
| Control: distinct one-decimal tempos | 1 | 334 | 0 | 605 | 2 (G1) |
| Control: repeated tempos | 1 | 941 | 0 | 0 | 0 |

Smallest margin to 2^127 − 1 on the primary lattice: 94.0 bits; across all sendable lattices 91.9 bits. Internal `Num` arithmetic (reported apart, not a wire result): 0 of 84 ramp maps take the wide path over 1,024 steps.

## Decisions on record

- **Part 1 (shipped 0.8 wire):** accepted by the owner on 2026-12-10 as a **provisional** go for the tested bar-aligned ramps only. It is not a ramp decision in `docs/proposals/substrate-review.md`, and no ramp implementation was started.
- **Part 2 (a separate gate after 0.11):** span-boundary changes, more than 256 steps, `unavailableSpans` limits, the `bars` measure inside a bar, quantized `locate`, and G1 on the new bar layout.
- **G1 (open):** the observed refusal is a `grid` of bar 28 on a 28-segment map (tempos 100 to 127, 4/4, 48 kHz) answering `unrepresentable-value` / `exact-value-bound` where `resolve` answers the start of bars 28 and 29 with every component under 2^127 − 1. The **cause is an inference** (the start of bar 29 as one fraction has a 39-digit numerator); the engine source was not read.

## Findings carried (none blocks this stage)

The advisory review was READY with six Minor notes: coverage limits (`locate` unquantized, divisions 2 and 3 only, one machine) now stated in the go conditions; the experiment lock was edited by hand (see build instructions); `run.py` compares only the refusal `code`, not its `rule`, `limit` or `field`; timing figures have no raw file in `evidence/`; the `check.sh` runtime misses the five-minute aim (measured, not a gate). Timings are informational, headless, single machine, built from `d80919024f4e7297af274a6fac9f0d13b59e0b78` (shipped crates equal `9162421`).

Not run: `check-recorded.sh` (no viewer, bridge-source or lookup file changed).
