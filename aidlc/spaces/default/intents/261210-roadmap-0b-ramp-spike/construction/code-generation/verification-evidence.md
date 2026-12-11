# Verification evidence: roadmap stage 0b (ramp feasibility spike)

Frozen SHA: `8eb5607bab03cc564543d3829c81ee3d8e3fce65` on branch `roadmap-0b-ramp-spike` (worktree `target/wt-0b`, base `9162421`, four commits, only `experiments/ramp-spike/` changed). The worktree was clean when the full check ran and after it.

| Check | Result |
|---|---|
| `bash scripts/check.sh` (unchanged) on `8eb5607` | **PASSED**, 22 min 04 s (aim about 5 min, measured and not a gate); coverage floor 80% met (engine scope; total lines 94.73%, functions 96.50%, regions 97.89%) |
| Step times | format 2 s; lint 1 m 43 s; lint force-wide 11 s; build and marker checks 2 m 34 s; dependency confinement 2 s; test-data size 12 s; downstream example 4 s; tests 4 m 45 s; tests force-wide 3 m 50 s; cross-surface matrix 3 m 43 s; coverage 4 m 57 s |
| Shipped tree unchanged | `git diff --stat 9162421 -- crates scripts docs/schema fixtures README.md Cargo.lock Cargo.toml` empty |
| `check-recorded.sh` | not re-run: no viewer, bridge-source or lookup file changed |
| Known-answer tests (`tools/test_gen.py`, `test_oracle.py`) | 26 passed (they failed first with `ModuleNotFoundError`) |
| Mutation check | 3 of 3 mutations detected |
| Rust layer | `cargo fmt --check`, `cargo clippy --all-targets --offline --locked -D warnings` clean; `--check-only` 14 PASS |
| Clean offline locked build of the experiment | `cargo build --release --offline --locked` in a fresh target directory: finished (13.6 s); also clippy and the self-test with `--offline --locked` |
| Hand-edited `experiments/ramp-spike/Cargo.lock` | 15 registry packages, all equal to the repository `Cargo.lock` in version, source and checksum (0 differences); the four path packages are `ramp-spike` and the three workspace crates |
| G1 reproducer | `tools/g1_repro.py target/release/timetravel` prints "G1 reproduces" (exit 0) |
| Advisory review | READY, iteration 1, six Minor notes (report wording fixed or recorded; none blocks) |
| Fixture cap | no committed fixture bytes; `fixtures/` untouched |
