# Ramp spike (roadmap stage 0b)

A standalone experiment that asks one question of shipped **contract 0.8**: can a tempo ramp be
written today as **exact bar-aligned steps** (one `changes` entry per bar, 64 steps), and does
every operation answer exactly, or does the wire need a wider bound before a ramp stage?

It is not part of the TimeTravel workspace (the Rust crate has its own `[workspace]`), no
shipped crate depends on it, and `scripts/check.sh` neither builds nor tests it. It adds no
third-party dependency (the experiment's `Cargo.lock` holds only packages already in the
repository lock). Standard-library Python 3 and Rust only. No fixture bytes are committed: every
request is generated at run time from fixed seeds, and outputs go under `target/` or the intent
record.

## What it does

- `tools/gen.py`: the lattice (a whole note of `a/q` frames, tempo `240·sr·q/a`), the tempo-string
  rule (reduce first, integer below 10^6, otherwise `n/d`; the written limits are then judged
  on the string sent), the four 64-step cases R1 to R4 (90→150, 150→90, 60→180, 180→60 BPM, then
  8 more bars at the last tempo), meters cycling by step, the three controls and the requests.
- `tools/oracle.py`: an exact `Fraction` model of the contract. It shares no code with the engine
  and reads only the request text (tempo strings as sent).
- `tools/run.py`: sends every request to the release CLI, compares the answer field by field with
  the oracle, scans bar by bar in order, compares the largest reduced component with 2^127 − 1,
  and reports **three failure classes apart**:
  - **(a) input-limit failures**: a tempo string fails the written limits. Counted before any wire
    call; one probe request shows the engine refuses the same string for the same rule. Never
    counted as an engine refusal.
  - **(b) exact-output refusals**: the engine refuses (`unrepresentable-value`, or the `pulses`
    limit) and the oracle's exact value shows the refusal is right.
  - **(c) oracle mismatches**: a differing field, a refusal the oracle does not justify, a success
    the oracle says must be refused, or an accepted output above 2^127 − 1.
- `src/main.rs`: the **internal** arithmetic (`Num`, no wire bound, up to 1,024 steps), a
  `--check-only` self-test, and in-process timings through the shipped entry points.
- `tools/test_gen.py`, `tools/test_oracle.py`: known-answer tests written before the code.
- `tools/mutation_check.py`: shows the comparison and the limit check can fail.
- `tools/crosscheck.py`: the Rust lattice against the Python lattice.

## Commands (from the repository root unless noted)

Long commands go through the wall-clock wrapper and run under `caffeinate -d -i`; set
`PYTHONDONTWRITEBYTECODE=1` for Python.

```sh
cargo build --release -p timetravel-cli --locked          # the shipped CLI under test
PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s experiments/ramp-spike/tools -p 'test_*.py'
PYTHONDONTWRITEBYTECODE=1 python3 experiments/ramp-spike/tools/mutation_check.py

( cd experiments/ramp-spike && cargo fmt --check && cargo clippy --all-targets --offline --locked -- -D warnings )
( cd experiments/ramp-spike && cargo run --release --offline --locked -- --check-only )

python3 experiments/ramp-spike/tools/run.py --controls
python3 experiments/ramp-spike/tools/run.py --case R1 --rate 48000 --q 8
python3 experiments/ramp-spike/tools/run.py --all --q 8 --max-minutes 30          # primary lattice
python3 experiments/ramp-spike/tools/run.py --all --q 1,2,4,16,32,64 --max-minutes 30   # sensitivity

( cd experiments/ramp-spike && cargo run --release --offline --locked -- --internal --out ../../target/ramp-spike-out/internal.json )
python3 experiments/ramp-spike/tools/crosscheck.py target/ramp-spike-out/internal.json

python3 experiments/ramp-spike/tools/run.py --case R1 --rate 48000 --q 8 --dump-requests target/ramp-spike-out/requests
( cd experiments/ramp-spike && cargo run --release --offline --locked -- --timings --requests ../../target/ramp-spike-out/requests/R1-48000-q8 )
```

Results are written to `target/ramp-spike-out/` (JSON and Markdown). The `--out` option writes
elsewhere.

## What is a result and what is a target

- **Results**: the three failure-class counts, first refusals (with the bar and the oracle's exact
  magnitude), margins to 2^127 − 1, the oracle comparison, the internal `Num` table. They decide
  Part 1 of the go decision, and a pass is **provisional evidence for bar-aligned ramps only**.
- **Informational, not gates**: the timings (a headless, single-machine, release-build
  measurement; the commit the binary was built from is printed beside the figures).
- **Not exercised here (Part 2, a separate later gate)**: span-boundary changes, more than 256
  steps, `unavailableSpans` limits and the `bars` measure inside a bar need contract 0.11.
- The oracle models only divisions that are available (a step of one frame or more), and
  `locate` without quantization (`divisions` empty). The spike's requests stay inside both.
