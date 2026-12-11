# Test results: roadmap stage 0a (schema validation and conformance foundation)

Frozen SHA `3c69d4e0a6a7b90ffcafbf144347a6d61acbbc2d`. The full-check evidence is attributed to that SHA and is reused at this stage; nothing in the product tree changed after it.

## Full check (`bash scripts/check.sh`, unchanged)

**PASSED** in 21 min 30 s (aim about 5 min, measured, not a gate). Steps: format 1 s; lint 1 m 12 s; lint force-wide 9 s; build and shipped-build marker checks 2 m 01 s; dependency confinement 2 s; test-data size 8 s; downstream example 4 s; tests 6 m 34 s; tests force-wide 3 m 41 s; cross-surface matrix 3 m 17 s; coverage 4 m 19 s.

## Coverage

The coverage run reported a workspace total of 94.73% lines (14,980 lines, 789 missed), 96.50% functions and 97.89% regions; the 80% floor (scope: exact arithmetic, engine, EngineApi, shared contract, decoder) was met. This stage adds no production code in that scope, so the figure does not move. The floor was not lowered.

## The new crate (`cargo test -p timetravel-conformance`, debug build)

| File | Tests | Result | Time in the full check |
|---|---|---|---|
| `schemas_build.rs` | 4 | pass | 0.09 s |
| `request_corpus.rs` | 8 | pass | 16.7 s |
| `outcome_corpus.rs` | 5 | pass | 31.8 s |
| `sensitivity.rs` | 3 | pass | 26.2 s |
| library | 0 | pass | 0 |
| total | 20 | 0 failed | |

Corpus sizes (from the builder's final run): 3,227 request documents (2,881 answered by the library); 3,143 answers kept plus 540 recorded documents; 6,148 version-gate negatives; 24,463 structural request mutants; 39,500 value, spelling, bound and emptied-array substitutions; 7,493 answer mutants. No committed fixture bytes (test data stays at 2,990,126 of 3,000,000).

## Sensitivity (the tests can fail)

`tests/sensitivity.rs` weakens in-memory copies of the schemas and requires the judgments to notice. 16 weakenings are caught (four widened enumerations of `request-0.8`, one each in `request-0.5` and `request-0.4`; six loosened bounds; two dropped or opened requirements of the `request-0.8` pulses request; one dropped requirement and one widened enumeration of `outcome-0.8`), and the unweakened control finds nothing. A weakening that finds nothing to change panics. The exact procedure is in `evidence/tests-mutation-differential-findings.md`. Limits: a widening by a value no test tries cannot be noticed, and the outcome schemas have no enumerated position the library can refuse, so no outcome substitutions exist.

## Differential (`scripts/differential.py`, `a54f9f4` against the branch release build)

`--self-test` ok. Seed 20261211: 20,000 requests, 62 not compared (the 0.8 pulse operations only the new binary has), 1,486 identical after the version rename, **0 DIFFERENT**. Seed 7: 71, 1,461, **0 DIFFERENT**.

## Offline locked verification

After `cargo fetch --locked`, `cargo test -p timetravel-conformance --offline --locked` passed (20) and `cargo build --workspace --offline --locked` passed (the build at `4c86633`; only tests, documents and `scripts/differential.py` changed after it, and `Cargo.toml` and `Cargo.lock` did not). **These ran with a populated cache; a cold-cache fetch rehearsal is unverified.**

## Findings carried (none blocks this stage)

- **`unsupported-version` schema mismatch (open compatibility decision).** `{"version":"0.9"}` is answered with `supportedVersions` up to `0.8`; `outcome-0.4` to `outcome-0.7` type that list as versions up to their own and refuse it; `outcome-0.1` to `0.3` and `0.8` accept it. This predates this stage (the schemas were committed earlier and are unchanged here) and is left open as a separate compatibility decision; the schema files are unchanged. The positive corpus excludes these 56 validations and the test prints the verdicts.
- Before 0.4 the outcome schemas type `version` only as a pattern; a derived `before-origin` below 0.6 cannot be expressed by a schema (17 corpus cases). Both are counted and printed, not asserted.
- The advisory review's seven findings (one Major, six Minor) are fixed; the review was advisory with one pass.
- The decision record is written from what the plan and the repository support: the approved roadmap text is not in the repository.
- Not verified: an empty-cache `cargo fetch` rehearsal; `check-recorded.sh` (not run: no viewer, bridge-source or lookup file changed).
