# Code summary: B1 (U0), freeze the 0.4 baseline

## Files created or modified

| File | Change |
|------|--------|
| `crates/timetravel-engine/tests/compat_0_5.rs` | new: the ignored capture `capture_outcomes_0_4`, the SplitMix64 generators for the five operations, the integrity, hash, coverage and replay tests |
| `fixtures/compat/outcomes-0-4.tsv` | new, captured once: 512 cases, 61,525 bytes, SHA-256 `84a88657...1e31920` |
| `fixtures/compat/generated-0-4.jsonl` | new, captured once: 400 requests, 150,068 bytes, SHA-256 `c87ac01f...b5bfd` |
| `scripts/check.sh` | the two new files added to `TEST_DATA_REQUIRED` |
| `docs/checkpoints/b1-u0-baseline-0-4.md` | new: the checkpoint summary |

Commits on the branch `b1-u0-baseline-0-4` (from `main` at `2fa5f82`): `5b509091b1211f1cea458b07300e85777336562c` (record, test, `check.sh`) and `77570dd` (checkpoint summary, documentation only). No `src` file of the contract, engine, CLI or bridge crate changed: the four `src` trees equal those of `448c679`.

## Key decisions

- 400 generated requests (80 per operation) fit: the two files total 211,593 bytes against the ceiling of 269,371 (57,778 spare), so the 200-case fallback was not used and the cap was not touched.
- The record holds the 73 fixtures, the 39 raw cases and the generated requests; it does not re-answer the 0.3 list.
- The generator is tuned so every generated request gives a result (400 of 400); a standing test requires at least 90 percent per operation.
- `fixtures/compat/README.md` and `frozen-fixtures.sha256` do not list the 0.3 files, so they were not edited for the 0.4 files; the digests are in the test constants.
- The capture, generator, seed and constants are frozen from this commit.

## Test coverage summary

The new target has 7 tests that run and one ignored capture: the header and the regenerated requests, the labels in order, the five result kinds and the four-version `version-99-0` answer, the hashes of both files, the replay of every case on the unchanged build, and the result share of the generated requests. Red run before the capture: 4 failed (record absent), 3 passed. After the capture: all 7 pass; `compat_0_4` (19), `compat_0_3` (13) and `compat_0_2` (7) also pass.

## Tests written but not executed in this stage

None beyond the ignored capture, which was run once on purpose. Build and Test is skipped for this intent by design (it runs at B2); the 80 percent coverage floor was met by `check.sh` (97.75 percent line coverage), which ran on `5b509091b1211f1cea458b07300e85777336562c` and passed in 20 min 43 s (aim 5 min, missed).

## Deviations from the plan

- The plan said to cut the branch from `main` at the time; it was cut at `2fa5f82`.
- The build ran inline in the main session, not in a developer subagent.
- `run-with-timeout.py` was added to this intent's record folder to apply a wall-clock limit (the machine has no `timeout`); it is not part of the repository's source.
- `traceability.json` carries one row, `B1-U0` (the Bolt's own identifier from the delivery plan), because Requirements Analysis recorded no requirement IDs for this intent.
