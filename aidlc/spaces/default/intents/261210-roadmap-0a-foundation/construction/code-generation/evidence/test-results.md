# Stage 0a evidence: final test results

Final commit of the code work: `3c69d4e` on `roadmap-0a-foundation` (base `9162421`); the worktree `target/wt-0a` is clean (`git status --short` prints nothing).

## Commands and results

| Command (run from the worktree root) | Result |
|---|---|
| `cargo fmt --all --check` | clean |
| `cargo clippy -p timetravel-conformance --all-targets --locked -- -D warnings` | clean |
| `cargo test -p timetravel-conformance --offline --locked` | **20 passed, 0 failed**, about 1 min 35 s (debug build, wrapped in `run-with-timeout.py` under `caffeinate`) |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/differential.py --self-test` | `self-test: ok` (seed 7 deterministic, seed 8 differs, identical binaries 0 differences in 400, an altered answer detected in 143 of 400) |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/differential.py target/diff-a54f9f4/target/release/timetravel target/release/timetravel 20000 <seed>` | seeds 20261211 and 7: DIFFERENT 0 (details in `tests-mutation-differential-findings.md`) |

`Cargo.toml` and `Cargo.lock` are unchanged since `4c86633`, so the lockfile, tree and offline-build facts of `lockfile-trees-and-offline.md` still hold. `scripts/check.sh` and `check-recorded.sh` were not run (the orchestrator runs `check.sh` once on the frozen SHA; no viewer, bridge-source or lookup code changed).

## Tests by file

| File | Tests | Duration |
|---|---|---|
| `tests/schemas_build.rs` | 4 | 0.07 s |
| `tests/request_corpus.rs` | 8 | 19.2 s |
| `tests/outcome_corpus.rs` | 5 | 38.7 s |
| `tests/sensitivity.rs` | 3 | 30.2 s |
| library and doc tests | 0 | 0 s |

Test names: `schemas_build`: `the_repository_holds_exactly_the_sixteen_schema_files_of_the_version_table`, `every_schema_is_a_valid_draft_07_document`, `every_schema_compiles_and_refers_only_to_its_own_definitions`, `the_validator_accepts_a_known_request_and_refuses_an_empty_object`. `request_corpus`: the corpus-content test, the positive test, the version-gate test, the named gate cases, the structural mutations, the limit rows, the substitutions (`unlisted_values_bad_spellings_and_out_of_bound_numbers_are_refused_wherever_the_schema_can_say_so`) and the known-gaps census. `outcome_corpus`: the corpus-content test, the positive test, the later-kind-or-version negatives, the answer mutations and the unsupported-version error test. `sensitivity`: `widened_enumerations_are_noticed`, `loosened_bounds_are_noticed`, `dropped_requirements_and_opened_objects_are_noticed`.

## Counts printed by the final run

- Request corpus: 3,227 documents. Positive request validations per version at 0.1 to 0.8: 844, 1,108, 1,540, 2,049, 2,402, 2,534, 2,625, 2,731. Version-gate negatives 6,148; derived `before-origin` gaps recorded 17. Census: 23,970 judgments agree, 7 not a document, 3 other version.
- Structural request mutants (total, refused by the decoder): wrong type 8,054 (8,054), missing 6,251 (5,870), unknown member 2,301 (2,301).
- Value substitutions (mutants, refused by the library): unlisted values at enumerated positions 24,549 (23,605), bad spellings 6,105 (5,939), bounds 8,649 (6,065), emptied arrays 197 (95); 56 enumerated positions found; documented gaps counted: grouping sum (beat-grouping edits), change order, limit codes, a `span` above the number of beat spans, an unsupported version spelled into `version`.
- Outcome corpus: 3,143 answers kept (84 over 512 KiB skipped), 540 recorded documents; positive validations per version 846, 1,332, 1,842, 2,520, 3,002, 3,486, 3,828, 4,049; 366 replayed answers; 56 validations excluded because an `unsupported-version` error lists a later build's versions. Answer mutants: wrong type 3,934 (3,934), missing 3,424 (3,251), kind row 103, three frames 16, error code 16.
- Committed test data (check.sh step 3c's own count): 2,990,126 bytes, unchanged.
