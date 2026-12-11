# Stage 0a evidence: tests, mutation check, differential, findings

Final commit of the code work on `roadmap-0a-foundation`: `3c69d4e`. Counts, commands and durations of the final run are in `test-results.md`.

```
3c69d4e docs: carried notes and the exact wording of what the checks establish; one sentence in wire-reference
4a7c4a4 conformance: unlisted-value, bad-spelling and bound substitutions; committed sensitivity tests
8441080 scripts: differential.py skips only operations the new binary alone has
4c86633 docs: conformance checklist in the crate documentation and the stage 0a decision record
530b749 scripts: add differential.py, a previous-release comparison of the command line tool
cc534c5 conformance: record the unsupported-version error finding across the outcome schemas
8577aa9 conformance: exhaustive structural mutations, replayed refusals, support module folder
eaa542a conformance: validate all sixteen schemas against run-time, version-specific corpora
6248b3c conformance: add the test-only timetravel-conformance crate and the pinned jsonschema dev-dependency
```

## Baseline (before any edit)

`cargo test -p timetravel-contract --locked --test vocabulary`: 17 passed. `cargo metadata --locked`: 193 packages.

## Tests (`cargo test -p timetravel-conformance --offline --locked`)

| File | Tests | Time (debug) |
|---|---|---|
| `schemas_build.rs` | 4 | 0.1 s |
| `request_corpus.rs` | 8 | about 19 s |
| `outcome_corpus.rs` | 5 | about 37 s |
| `sensitivity.rs` | 3 | about 30 s |

20 passed, 0 failed, about 1 min 35 s in all. Corpus sizes: 3,227 request documents (all twelve operations present; 129 with `changes`, 462 with a ratio tempo, 165 with a signed position); 3,143 answers kept (84 over 512 KiB skipped) plus 540 recorded expected documents. Version-gate negatives: 6,148 (each pair of a gated feature and an earlier version is exercised, checked by the test). Structural request mutants: 16,606 (wrong type 8,054, missing 6,251, unknown member 2,301; the sample is chosen by coverage, not by chance). Value substitutions: 39,500 (unlisted values at enumerated positions 24,549, bad spellings 6,105, bounds 8,649, emptied arrays 197), with 56 enumerated positions found by asking the library. Answer mutants: 7,493. The whole-corpus census replays every document at the versions: 23,970 judgments agree. No fixture bytes were committed; committed test data stays 2,990,126 bytes.

Which documents are replayed at every version is now decided by the size of their encoded answer (more than 256 KiB: own version only), not by elapsed time, so the corpus is the same on every machine. This replaced a 40 ms timer; the positive request validations per version are 844, 1,108, 1,540, 2,049, 2,402, 2,534, 2,625 and 2,731 at 0.1 to 0.8, against floors of 100.

Other checks on the final tree: `cargo fmt --all --check` clean; `cargo clippy -p timetravel-conformance --all-targets --locked -- -D warnings` clean (the workspace clippy and the lock and tree facts were verified at `4c86633`; `Cargo.toml` and `Cargo.lock` have not changed since); `PYTHONDONTWRITEBYTECODE=1 python3 scripts/differential.py --self-test` ok.

`check.sh` and `check-recorded.sh` were not run (orchestrator, on the frozen SHA). `check-recorded.sh`: no viewer, bridge-source or lookup code changed.

## Mutation check (the tests can fail)

### The procedure (repeatable; nothing is written to the schema files)

`crates/timetravel-conformance/tests/sensitivity.rs` holds the check. Each case is a `Weakening { schema, pointer, edit }` applied by `Validators::load_weakened` to the in-memory copy of one committed schema (`Edit::Push` adds a value to an array such as an `enum`, `Edit::Set` replaces a node such as a `maximum`, `Edit::RemoveItem` removes an entry of a `required` list, `Edit::RemoveMember` removes a member such as `additionalProperties`). The case then runs the judgment it names at the version it names (restricted to that version) and requires at least one finding. The control runs the same judgment on the unweakened schemas and requires none. A weakening whose pointer finds nothing panics, so a case cannot pass by weakening nothing.

- To repeat all of them: `cargo test -p timetravel-conformance --locked --test sensitivity -- --nocapture` (it prints each case, the number of findings and the first).
- To add one: add a `case(...)` with the schema name, the JSON Pointer into the schema file and the edit.
- To repeat one by hand: make the same edit to a copy of the schema file and run `cargo test -p timetravel-conformance --test request_corpus` (or `outcome_corpus`) against it.

### Results (final design; the reviewer's three enumerations are cases 1 to 3)

| # | Weakening (in memory) | Judgment, version | Findings | Caught by test |
|---|---|---|---|---|
| 1 | `request-0.8` `/definitions/Tempo/properties/note/enum` gains `"sixty-fourth"` | substitutions, 0.8 | 24 | `widened_enumerations_are_noticed` |
| 2 | `request-0.8` `/definitions/Meter/properties/denominator/enum` gains `64` | substitutions, 0.8 | 48 | `widened_enumerations_are_noticed` |
| 3 | `request-0.8` `/definitions/Assign/enum` gains `"floor"` | substitutions, 0.8 | 4 | `widened_enumerations_are_noticed` |
| 4 | `request-0.8` `/definitions/FrameRounding/enum` gains `"floor"` | substitutions, 0.8 | 9 | `widened_enumerations_are_noticed` |
| 5 | the same weakening | replayed refusals, 0.8 | 1 (`fixtures/raw/frame-rounding-floor.json`) | `widened_enumerations_are_noticed` |
| 6 | `request-0.5` note enum gains `"sixty-fourth"` | substitutions, 0.5 | 10 | `widened_enumerations_are_noticed` |
| 7 | `request-0.4` beat-note denominator enum gains `3` | substitutions, 0.4 | 10 | `widened_enumerations_are_noticed` |
| 8 | `request-0.8` meter numerator `maximum` 32 becomes 64 | substitutions, 0.8 | 48 | `loosened_bounds_are_noticed` |
| 9 | `request-0.8` `ReexpressRequest` `sampleRates` `minItems` 1 becomes 0 | substitutions, 0.8 | 1 | `loosened_bounds_are_noticed` |
| 10 | `request-0.8` coincidence `count` `minimum` 0 becomes -5 | substitutions, 0.8 | 2 | `loosened_bounds_are_noticed` |
| 11 | `request-0.8` `ChangeAt` bar `minimum` 2 becomes 0 | substitutions, 0.8 | 24 | `loosened_bounds_are_noticed` |
| 12 | `request-0.6` `GridRequest` `barCount` `minimum` 1 becomes 0 | substitutions, 0.6 | 1 | `loosened_bounds_are_noticed` |
| 13 | `request-0.3` `SampleRate` `minimum` 1 becomes 0 | substitutions, 0.3 | 5 | `loosened_bounds_are_noticed` |
| 14 | `request-0.8` `PulsesRequest.required` loses `cycleLength` | structural, 0.8 | 6 | `dropped_requirements_and_opened_objects_are_noticed` |
| 15 | `request-0.8` `PulsesRequest` loses `additionalProperties` | structural, 0.8 | 6 | `dropped_requirements_and_opened_objects_are_noticed` |
| 16 | `outcome-0.8` `PulseCountResult.required` loses `count` | answer mutations, 0.8 | 2 | `dropped_requirements_and_opened_objects_are_noticed` |
| 17 | `outcome-0.8` `ContractError` `code` enum gains `"not-a-code"` | answer mutations, 0.8 | 2 | `dropped_requirements_and_opened_objects_are_noticed` |

Control (unweakened committed schemas, same judgments): 0 findings in every judgment and version used. The corpus tests themselves (`cargo test -p timetravel-conformance --offline --locked`, 20 passed) are the full-version control: they run the same judgments at all eight versions on the committed schemas and find nothing.

### History

The first design (random mutation locations) did not notice a dropped `required` member or a widened enumeration; the structural mutations were made exhaustive and the refused documents replayed at all versions. A later review showed it still missed widened note, beat-note denominator and assign enumerations (only `assign` was caught, by a raw fixture), so the substitutions above were added and the check was made a committed test.

### Limits of the check

A widening by a value no test tries cannot be noticed. The unlisted values tried are every word any committed schema lists in an `enum` or `const`, 22 near misses, and the integers -8 to 70 and nine round numbers above; the numbers tried at a bound are 18 values from -1000 to 1001 around the stated bounds. The outcome schemas have no enumerated position the library can refuse an unlisted value at (they type `rule`, `limit.name` and `field` only as strings and ignore unknown members); the outcome rows are `kind`, an error `code`, and the number of `frames`, so no further outcome substitutions were added.

## Differential (`scripts/differential.py`)

- `--self-test` (current release binary, 400 requests): seed 7 deterministic, seed 8 differs; two copies of one binary give 0 differences (400 identical); an answer altered on purpose is detected in 143 of 400; `self-test: ok`. About 5 s.
- Old build `a54f9f4` (release, in a temporary worktree `target/diff-a54f9f4`, removed afterwards; `git worktree list` shows no leftover) against the branch's release build, 20,000 requests each, after the change of `8441080`:
  - seed 20261211: supported versions old 0.1 to 0.7, new 0.1 to 0.8 (added 0.8, derived from the binaries); identical after the supported-version list 18,452; added-version request equals the old latest with the version changed (and the operation list in the unknown-operation message rewritten) 1,486; **new operation, run on the new binary only and not compared, 62**; **DIFFERENT 0**.
  - seed 7: identical 18,468; renamed-version 1,461; new operation 71; **DIFFERENT 0**.
- What is skipped, exactly: a request that names a version only the new release has (0.8) **and** an operation that the new binary accepts and the old one rejects, derived by asking each binary about every name the mutator can write (that is `pulses` and `pulse-count`). The new binary is run on it and must answer. The made-up names (`zzz`, `Pulses`, `pulse_count`, the empty name) are unknown to both binaries and are compared like any other request; the first version of the script skipped them too (137 and 144 requests skipped, against 62 and 71 now). Comparing them showed one more intended difference, now handled by derivation: the message of the unknown-operation error lists the allowed operations, which differ between the releases.
- So the only differences between the two releases are the supported-version list, the operation list in the unknown-operation message at the added version, and the 0.8-named operations, as expected.

## Findings about the schemas

1. **An `unsupported-version` error of this build is refused by `outcome-0.4` to `outcome-0.7`.** Smallest request: `{"version":"0.9"}` (any well-formed unsupported version does it; `{"version":"99.0"}` too). This build answers `{"kind":"error","version":"0.1","requestedVersion":"0.9","code":"unsupported-version","message":"Contract version 0.9 is not supported. Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.","supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]}`. Verdicts per outcome schema (printed by `the_unsupported_version_error_of_this_build_is_judged_by_every_outcome_schema`): `outcome-0.1` true, `0.2` true, `0.3` true, `0.4` false, `0.5` false, `0.6` false, `0.7` false, `0.8` true. Cause: from 0.4 the schemas type `supportedVersions` entries as the versions up to their own, but the error lists the versions of the build that made it (the latest). Effect: a consumer validating answers with the schema of the version it asked for would reject this build's error. The positive corpus excludes these validations (56) by reading the floor from the document's own list. The schema files are not changed by stage 0a; fixing it (for example by typing the list as a pattern, or documenting the schema as "of the latest build's errors") is a decision for the owner.
2. Before 0.4 the outcome schemas type `version` only as a pattern: a later-version answer validates (369, 425 and 502 corpus answers at 0.1, 0.2 and 0.3). From 0.4 it is a list and a later version is refused (1,616 refusals checked).
3. A target the request derives before bar 1 is `before-origin` below 0.6 whatever the request's spelling (an `offset` or `unphase` that lands before the origin): a derived value no schema can express. 17 corpus cases at versions 0.3 to 0.5.
4. A coordinate's `span` above the number of beat spans is refused by the library (`allowed-range`) and accepted by every request schema from 0.2 (the schema states only a minimum of 1). It is the one bound-rule gap the substitution checks count (a documented gap in the wire reference).
5. **Apart from the one build-dependent `unsupported-version` case in finding 1 (`outcome-0.4` to `outcome-0.7`, 56 validations excluded from the positive check), no schema was found stricter than the library, and no request-schema rule that a schema can express was accepted when the library refused it.** (The earlier wording of this record, "no schema was found stricter than the library", was wrong for those four outcome schemas.)

## Carried notes

- A widening by a value no test tries cannot be noticed (see the limits of the check).
- The substitutions apply each position once per version and operation, in the first sampled document that shows it; the sample is chosen by coverage of the positions, not by chance.
- The version table in `tests/support/mod.rs` must be extended when the contract gains a version (checklist item 6 of the crate documentation); two tests fail with a message that says so until it is, and `tests/sensitivity.rs` needs cases for the members the new version adds.
