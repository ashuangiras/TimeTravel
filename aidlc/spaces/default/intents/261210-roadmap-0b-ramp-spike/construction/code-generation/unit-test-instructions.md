# Unit test instructions: roadmap stage 0b (exact stepped-ramp feasibility spike)

Run from the repository root. Long commands go through the wall-clock wrapper (`aidlc/spaces/default/intents/261208-baseline-0-4-freeze/construction/code-generation/run-with-timeout.py SECONDS COMMAND`) under `caffeinate -d -i`; set `PYTHONDONTWRITEBYTECODE=1` for Python. No here-document or here-string of 512 bytes or more.

## Setup

- A release build of the shipped CLI: `cargo build --release -p timetravel-cli --locked`; record `git rev-parse HEAD` beside every figure.
- Python 3 standard library only (`fractions`, `unittest`, `json`, `subprocess`). No package is installed.

## Targeted commands (during development)

| Purpose | Command |
|---|---|
| Known-answer tests (fail first, then pass) | `PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s experiments/ramp-spike/tools -p 'test_*.py'` |
| Rust layer fmt and lint | `cd experiments/ramp-spike && cargo fmt --check && cargo clippy --all-targets --offline -- -D warnings` |
| Rust self-test | `cd experiments/ramp-spike && cargo run --release --offline -- --check-only` |
| Controls | `python3 experiments/ramp-spike/tools/run.py --controls` |
| One case | `python3 experiments/ramp-spike/tools/run.py --case R1 --rate 48000 --q 8` |
| Full spike (primary lattice) | `python3 experiments/ramp-spike/tools/run.py --all --q 8 --max-minutes 30` |
| Lattice sensitivity | `python3 experiments/ramp-spike/tools/run.py --all --q 1,2,4,16,32,64 --max-minutes 30` |
| Timings (informational) | `cd experiments/ramp-spike && cargo run --release --offline -- --timings` (three runs, 3,000 calls after 300 warm-ups) |
| Shipped tree unchanged | `git diff --stat 9162421 -- crates scripts docs/schema fixtures README.md` (empty apart from the planned addendum) |

No full `check.sh` between steps.

## Full check (once, on the frozen SHA)

`bash scripts/check.sh` (unchanged), to prove the shipped tree is unchanged; `check-recorded.sh` is not re-run (no viewer, bridge-source or lookup change; the reason is recorded). After the squash merge: `check.sh` and `bash scripts/verify-clean-checkout.sh <squash SHA>` (`Full run: yes`).

## Expected coverage

The 80% line-coverage floor is scoped to the engine, EngineApi, the shared contract, the decoder and the exact crate; this work adds no production code in them, so it does not move. The experiment is outside the workspace and outside coverage.

## Mocking and stubbing

None. The spike talks to the real shipped CLI and engine; the oracle is a separate Fraction model whose expected values are derived by hand and from the scheduling experiment's literals.

## Test data

No committed bytes. All requests are generated at run time from fixed seeds. The largest outputs stay under `target/` and in the intent record; the fixture cap (3,000,000 bytes, 9,874 spare) is untouched.
