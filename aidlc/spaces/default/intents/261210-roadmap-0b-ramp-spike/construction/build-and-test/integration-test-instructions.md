# Integration test instructions: roadmap stage 0b

There is one stage-level record and no deployed service. The only integration boundary is the standalone experiment against the real shipped command-line tool and the real engine entry points.

| Boundary | What is checked | Command |
|---|---|---|
| Experiment against the shipped release command-line tool | generated requests are answered exactly as the independent Fraction oracle says, by failure class | `python3 experiments/ramp-spike/tools/run.py --case R1 --rate 48000 --q 8` (one case, about 4 s); `--all --q 8 --max-minutes 30` for the primary lattice; `--controls`; `--all --q 1,2,4,16,32,64 --max-minutes 30` for the sensitivity runs |
| Experiment against the shipped engine entry points (in-process) | the internal `Num` accumulation to 1,024 steps and informational timings | `cd experiments/ramp-spike && cargo run --release --offline --locked -- --check-only` and `-- --timings` |
| G1 | the smallest request that shows the `grid` refusal | `python3 experiments/ramp-spike/tools/g1_repro.py target/release/timetravel` (exit 0 when it reproduces) |

Record the commit the release binary was built from beside any figure (`git rev-parse HEAD`).
