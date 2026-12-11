# Integration test instructions: roadmap stage 0a

There is one stage-level record and no deployed service. The only integration boundaries are the real library and decoder against the committed schema files, and the previous release against this build.

| Boundary | What is checked | Command |
|---|---|---|
| Real library and decoder against the 16 committed schemas | every request the library answers validates at its version, every answer validates from its version on, versions a feature does not exist at are refused, substitutions and structural mutations the library refuses are refused by the schema (known gaps counted) | `cargo test -p timetravel-conformance --offline --locked` (20 tests, about 1 minute debug; needs a populated cargo cache, see the build instructions) |
| Previous release against this build, over the real command-line tool | seeded mutated requests for all twelve operations give the same answers apart from the derived supported-version change and the new 0.8 operations | `PYTHONDONTWRITEBYTECODE=1 python3 scripts/differential.py <old-release-binary> target/release/timetravel 20000 <seed>`; `--self-test` shows identical binaries give 0 differences |
| The existing cross-surface checks | unchanged by this stage | `bash scripts/check.sh` steps 4 and 4c (passed on `3c69d4e`) |

The old release build is made in a temporary worktree inside `target/` (for example `git worktree add target/old a54f9f4`) and removed afterwards.
