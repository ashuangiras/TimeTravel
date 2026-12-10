# Verification evidence: contract 0.8 (pulses, pulse-count)

Recorded after the advisory review noted that the check results were not stored. Everything below was observed on the frozen candidate `6e84039` (code identical to the checkpoint commit `d7b1bfa`, which adds one document).

## `bash scripts/check.sh` (run once, under `caffeinate -d -i` and a 4,500 s limit; `cargo llvm-cov clean --workspace` first)

Result: `check: PASSED`. Step times:

| Step | Time |
|---|---|
| 1 format | 0 m 02 s |
| 2 lint | 1 m 16 s |
| 2b lint (engine and exact, force-wide) | 1 m 01 s |
| 3 build and shipped-build marker checks | 0 m 56 s |
| 3b dependency confinement | 0 m 03 s |
| 3c test-data size and presence | 0 m 05 s |
| 3d downstream example | 0 m 04 s |
| 4 tests | 3 m 53 s |
| 4b tests (engine and exact, force-wide) | 8 m 03 s |
| 4c cross-surface matrix | 3 m 23 s |
| 5 coverage | 4 m 32 s |
| total | 23 m 18 s (aim about 5 m: missed) |

Step 4 totals: 1,869 passed, 0 failed, 43 ignored. Coverage `TOTAL`: regions 94.73%, functions 96.50%, lines 97.89%; the floor of 80% (exact arithmetic, engine, EngineApi, shared contract, decoder) was met.

## `bash scripts/check-recorded.sh` (once, same frozen SHA)

`check-recorded: PASSED`; 13 passed, 0 failed, 0 not run in the browser step; steps before coverage 6 m 31 s against the ten-minute aim; whole script 7 m 54 s. Report file: `target/check-recorded/report-6e84039-20261210T182059Z.txt` (git-ignored).

## Differential against `a54f9f4`

`differential-a54f9f4.py` (this folder) mutates the fixtures' requests with a seeded generator and runs the release command-line builds of `a54f9f4` (built in a temporary worktree under `target/`, removed afterwards) and `6e84039`. Run: `python3 differential-a54f9f4.py 20000 20261210` with the old build at `target/diff-a54f9f4/target/release/timetravel`.

Result: `seed 20261210: requests 20000; identical (versions 0.1-0.7, malformed or unversioned) 17948; 0.8 equals 0.7 with the version changed 1848; skipped (0.8 naming a new or unknown operation) 204; DIFFERENT 0`. The one normalised difference is the supported-version list in an unsupported-version error. A 300-request smoke run first reported two differences, both that list; the normaliser was then added.

## Test-data size (the step 3c rule)

2,990,126 bytes at `6e84039` against 2,945,311 at `a54f9f4`: additions 44,815 bytes (stop rule 45,000; cap 3,000,000). The 45,000-byte rule is a measurement made with the step 3c computation; it is not enforced by `check.sh`, which enforces only the cap.

## Other checks

- Viewer, viewer-core, exact and measure crates: tree hashes equal to `a54f9f4` (`git rev-parse <rev>:crates/<name>`).
- Frozen records: `git diff a54f9f4 --stat` over `fixtures/compat`, `fixtures/contract-0.6/e3-expected.tsv` and `fixtures/contract-0.7/changes-probes-expected.tsv` shows only the `fixtures/compat/README.md` documentation change.
- Advisory review of C1 to C6 (before the freeze, by the code-review agent): READY, one minor documentation finding, fixed in C7.

## Review round 1: targeted checks on `8943501e41a5c55e8c349c0e429779f4aec98e08` (2026-12-10)

Commits after the frozen candidate: `d7b1bfa` (checkpoint document), `1c0ca5b` (tests only, `crates/timetravel-cli/tests/agreement.rs`: PT2, PT13 and GV1 on the library, the real program, the bridge text entry and the compiled bridge in Node, with the written tables) and `8943501` (documents only: `docs/api.md`, the checkpoint document).

**Diff verified before reuse.** `git diff --name-only 6e84039..8943501` lists exactly three paths: `crates/timetravel-cli/tests/agreement.rs`, `docs/api.md`, `docs/checkpoints/a2-pulse-trains-0-8.md`; none is production source, a fixture, a script or a manifest. Test data is unchanged (2,990,126 bytes, additions 44,815 against `a54f9f4`, no committed fixture bytes added). Files changed against `a54f9f4`: 81 at `6e84039`, 82 at `d7b1bfa` and at `8943501`.

**Final candidate: `fe823b0f70111c5a52449974aeb491a7790fffe3` (C11).** The re-review of this round was run on `8943501`; `8943501..fe823b0` changes only the layout of `docs/api.md` (the `Operation::ALL` paragraph moved out of the migration table, which the re-review found rendering stray rows). `git diff --name-only 6e84039..fe823b0` still lists only the three paths above. The code summary names `8943501` because it was reviewed in that state; the targeted checks below ran on `8943501` and the code, tests and scripts are identical at `fe823b0`.

**Notes from the re-review, not changed here (to weigh at the gate):** the plan's step checkboxes are unchecked, and its Revision 1 Step 13 says 82 and 83 changed files where git reports 81 (at `6e84039`) and 82 (with the checkpoint); the PT2, PT13 and GV1 tables in `agreement.rs` are copies of the literals in the engine's `pulses.rs`, which were derived from `pulse_oracle.py` (the oracle itself exits 0 when run, and the reviewer hand-checked PT2 only; PT13 and GV1 were checked by the engine matching them, not by a second independent hand calculation).

**Targeted checks on `8943501`** (the plan's rule for a post-freeze test-only or document-only change: only the checks the diff affects):
- `cargo fmt --all --check`: clean.
- `cargo clippy -p timetravel-cli --all-targets --locked -- -D warnings`: clean.
- `cargo test -p timetravel-cli --locked --test agreement`: 57 passed, 0 failed (55 before; the two new tests are `agreement_pulse_trains_across_changes_and_a_ratio_tempo_are_identical_on_every_surface_and_equal_the_oracle` and `agreement_gv1_resolve_at_0_8_keeps_ratio_tempo_pre_roll_and_changes_on_every_surface`).
- `cargo test -p timetravel-engine --locked --test pulses`: 41 passed (the source of the literals).
- `cargo test -p timetravel-cli -p timetravel-bridge --locked --no-fail-fast`: all green (bridge 14, CLI unit 24, process 17, panic 2, matrix 2 with 27 ignored, doctest 1).
- Mutation check on `1c0ca5b`: changing one remainder of the PT13 table (12 to 13) made the new test fail with a text difference, and the revert passed.

**Full-check evidence stays attributed to `6e84039`.** `check.sh` (23 min 18 s) and `check-recorded.sh` above, and the 20,000-request differential, were run on `6e84039` and are not claimed for `8943501`. The Code Generation workflow and the plan (unit-test-instructions, "Full checks") require no fresh full run for a change of this kind: after the freeze only the checks the diff affects are rerun. The existing pipeline rule still applies at merge: `check.sh` (and `check-recorded.sh` when recorded mode can be affected, `verify-clean-checkout.sh` with `Full run: yes`) runs on the exact squash commit before the push request.

## Build and Test: results on `fe823b0` (2026-12-10)

Recorded in full in `construction/build-and-test/test-results.md` and the Target Verification Matrix of `build-and-test-summary.md`. Attribution is unchanged: full `check.sh`, `check-recorded.sh` and the differential on `6e84039`; the targeted results on `8943501`; the following on the final candidate `fe823b0f70111c5a52449974aeb491a7790fffe3`:
- `cargo build --workspace --locked`: success; `cargo test --workspace --locked --no-fail-fast`: 1,871 passed, 0 failed, 43 ignored (121 result lines).
- `construction/build-and-test/oracle_compare.py`: the PT2, PT13 and GV1 literals of `agreement.rs` and `pulses.rs` equal the exact-Fraction oracle (`pulse_oracle.py`, in `261209-pulse-trains-a2/inception/contract-design/`) field by field; exit 0.
- `construction/build-and-test/validate_schemas_0_8.py`: 84 requests and 90 outcomes accepted by the 0.8 schemas, 6 invalid documents refused; exit 0 (`jsonschema` installed only into the git-ignored `target/schema-validate`).
- Test data 2,990,126 bytes (additions 44,815); viewer, viewer-core, exact and measure trees equal to `a54f9f4`.
