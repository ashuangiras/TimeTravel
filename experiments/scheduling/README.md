# Scheduling experiment

A standalone Rust program that exercises the shipped contract 0.7 typed API as a
scheduler would: a one-bar pre-roll, a tempo and meter change, adjacent lookahead
windows, and a later edit that keeps what was already handed over. It is not part
of the TimeTravel workspace (it has its own `[workspace]` table) and no shipped
crate depends on it.

It depends by path on `timetravel-contract` and `timetravel-engine` only.

## Run

```sh
cd experiments/scheduling
cargo fmt --check
cargo clippy --all-targets --offline -- -D warnings
cargo run --release --offline               # checks, then timings
cargo run --release --offline -- --check-only
```

One `PASS`/`FAIL` line per criterion; the exit code is non-zero on any failure.
Use a release build for timings.

## What is the caller's policy

The engine answers exact, stateless queries. This program supplies:

- the lookahead length and which windows are committed (the horizon);
- the edit rule: a change may start only at a bar boundary, and the scheduler
  uses the first bar start at or after the horizon;
- which cached windows survive an edit: a window that ends at or before the edit
  bar's start frame is kept, any other uncommitted window is queried again;
- resending the whole map (`changes`) with every request.

`src/oracle.rs` recomputes every expected tick with exact rationals and shares no
code with the engine. The literal tables in `src/main.rs` were derived separately
with Python fractions.

## Scenarios

- **A** (integer frames): 48 kHz, 120 BPM 4/4 from bar 0, 90 BPM 7/8 grouped 2+2+3
  from bar 3; eight 80,000-frame windows from -96,000; commit W1-W4 (horizon
  224,000); edit at bar 4 to 60 BPM 7/8 2+2+3.
- **B** (fractional frames): 140 BPM 4/4 grouped 2+2, 90 BPM 7/8 grouped 3+2+2
  from bar 3, under both `time` and `nearest-frame` assignment.
- **C**: a 16-change map (a change at every bar from 2 to 17).

Edit waits (a consequence of the next-bar rule) are reported apart from the
native call timings.
