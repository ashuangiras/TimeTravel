# Unit test instructions: B1 (U0), freeze the 0.4 baseline

This is zero-Unit, stage-level work, so these commands are scoped to the test targets this work adds or reruns. Every command runs as written from the workspace root, under a time limit. Build and Test (skipped for this intent; it runs at B2) runs the whole suite and the coverage floor, and nothing here replaces it.

## Test strategy

Minimal, with the `bugfix` floor (a targeted regression, with the existing suite green) and the project's custom ordering. B1 adds no behaviour, so the tests are the record's integrity, its hashes and its replay. The new target is written first and fails until the capture has run. The test count is a planning figure; the gates are the replay equality and the data budget.

## Runner readiness (Step 1)

```bash
cargo test -p timetravel-engine --locked --test compat_0_4 --no-run
```

Expected: the target builds.

## Per-target commands

| What | Command | Tests |
|------|---------|-------|
| New target, before the capture (red run, recorded) | `cargo test -p timetravel-engine --locked --test compat_0_5` | the integrity and replay tests fail because the record is absent |
| The capture, once, on the unchanged tree | `caffeinate -d -i -m -u -t 1800 cargo test --release -p timetravel-engine --locked --test compat_0_5 -- --ignored --exact capture_outcomes_0_4` | one ignored test; refuses on any edited source and refuses to overwrite |
| New target, after the capture and the digests | `cargo test -p timetravel-engine --locked --test compat_0_5` | the integrity checks, the hash checks, the generator-quality check and the replay of the 0.4 record |
| The three earlier records against the unchanged build | `cargo test -p timetravel-engine --locked --test compat_0_4 --test compat_0_3 --test compat_0_2` | existing |
| The whole local check (once, last) | `caffeinate -d -i -m -u -t 1800 bash scripts/check.sh` | existing; step 3c holds the test data at or under 2,000,000 bytes |

The capture is the only command that writes a data file. It refuses if either `outcomes-0-4.tsv` or `generated-0-4.jsonl` exists, so a fallback recapture first deletes both (uncommitted) files.

## Fit rule (measured before anything is committed)

`wc -c fixtures/compat/outcomes-0-4.tsv fixtures/compat/generated-0-4.jsonl`: the two sizes together must be at most **269,371 bytes** (2,000,000 − 1,625,629 − 105,000). 400 generated requests first; if they do not fit, 200 (40 per operation across all five); if 200 do not fit, the measured totals go to the owner and the cap does not change.

## What the tests must show

- **The record is the unchanged 0.4 build's answer.** Every one of its lines equals the dispatcher's answer on the unchanged tree: an error by exact text, a result by byte length and SHA-256, `raw/version-99-0` included (no exception exists before B2).
- **It is whole.** 73 operation fixtures, 39 raw cases and the generated requests (400, or 200 in the fallback), once each, in order, with unique labels; the generated file equals what the seed regenerates; the header names `448c679`, the four tree hashes, the case count and the generated file's digest.
- **It covers the five operations.** At least 90 percent of the generated requests of each operation give a result.
- **It is frozen.** The SHA-256 of both files equals the constants in the test; the older frozen hashes are unchanged.
- **The earlier records still hold.** The 0.1, 0.2 and 0.3 records are answered as recorded by the unchanged build (`compat_0_4`, `compat_0_3`, `compat_0_2`).
- **The tree was not edited.** After the capture `git diff --quiet HEAD -- crates` is clean and the four `src` tree hashes equal the recorded ones.

## Coverage

The floor (80 percent line coverage on the engine, EngineApi, the shared contract and the decoder) is not judged here, because no source changes; Build and Test judges it on the full suite at B2, and no threshold is changed.

## Mocking and test data

No mocks. The test data are the two new files (about 0.2 MB) and the fixtures the 0.4 release already committed. The total stays under the 2,000,000-byte cap, measured by step 3c of `scripts/check.sh`.
