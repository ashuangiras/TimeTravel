# Code Summary: roadmap stage 0b, exact stepped-ramp feasibility spike

Branch `roadmap-0b-ramp-spike` from `9162421` (shipped contract 0.8), worked in the isolated worktree `target/wt-0b`. Four commits so far: `1f4bfcd`, `ae37432`, `d809190` and `8eb5607` (the G1 reproducer). The shipped tree is unchanged: `git diff --stat 9162421 -- crates scripts docs/schema fixtures README.md Cargo.lock Cargo.toml` is empty.

## Files created

| Commit | What | Files |
|---|---|---|
| `1f4bfcd` | known-answer tests, written first (they failed with `ModuleNotFoundError` before any tool existed) | `experiments/ramp-spike/tools/test_gen.py`, `test_oracle.py` |
| `ae37432` | generator, oracle, driver | `tools/gen.py` (lattice, tempo strings, requests), `tools/oracle.py` (independent Fraction model), `tools/run.py` (driver, comparison, scans, tables), `tools/crosscheck.py` |
| `d809190` | Rust layer, mutation check, README, own lock | `src/main.rs` (`Num` accumulation to 1,024 steps, `--check-only`, `--timings`), `tools/mutation_check.py`, `README.md`, `Cargo.toml`, `Cargo.lock` |
| `8eb5607` | G1 reproducer | `tools/g1_repro.py` |

The code lives on the branch `roadmap-0b-ramp-spike` (worktree `target/wt-0b`), not in the main working tree, so `traceability.json` points at the record files that name each file (the traceability check needs targets that exist in the tree it runs in).

In the intent record (not committed to the product tree): `spike-report.md` and the raw tables under `evidence/`.

## Decisions as built

- **D1** a ramp is a list of exact bar-aligned steps on a lattice (`tools/gen.py`); no new wire concept.
- **D2** primary lattice q = 8; q = 1, 2, 4, 16, 32, 64 are sensitivity runs (`tools/run.py`).
- **D3** the oracle shares no code with the engine (`tools/oracle.py`).
- **D4** no committed fixture bytes; outputs stay under `target/` and in the record (`README.md`).
- **D5** the report holds a recommendation; the owner accepted Part 1 as a provisional go for bar-aligned ramps only, and Part 2 stays a separate gate after 0.11 (`spike-report.md`).

## Results in one place

Reported by failure class, input-limit (a), exact-output refusal (b) and oracle mismatch (c): primary lattice 11,292 requests, 0 (a), 0 (b), 0 (c); sensitivity runs 63,988 requests, 56 (a) in four q = 64 maps at 96 kHz, 0 (b), 0 (c); controls reproduce the documented 31 integer and 19 one-decimal tempo reach (b), with finding G1 as four explained (c). Smallest margin to 2^127 − 1 on the primary lattice 94.0 bits.

## Deviations from the plan

The substrate-review addendum was skipped on the owner's instruction (no ramp decision is recorded in the proposal); the mutation check is a committed script; timings use `answer_any_encoded` for all 12 operations plus the typed entries for five; the experiment's `Cargo.lock` was written by hand to the repository lock's exact versions because `serde 1.0.229` is yanked and offline `cargo update --precise` cannot select it (checked: all 15 registry packages equal the repository lock in version, source and checksum; a clean offline locked release build and clippy succeed).
