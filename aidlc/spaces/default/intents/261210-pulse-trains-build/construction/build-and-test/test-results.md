# Test results: contract 0.8, pulse trains (A2)

## Attribution of every result

| Candidate | What it is | Results attributed to it |
|---|---|---|
| `6e84039` | the frozen code candidate | the full `check.sh`, the full `check-recorded.sh` and the 20,000-request differential against `a54f9f4` (not re-run in this stage, by the owner's instruction) |
| `8943501` | adds the run-time cross-surface cases (commit `1c0ca5b`, tests only), the checkpoint document and the `docs/api.md` paragraph | the targeted checks of the Code Generation revision and the second advisory review (READY) |
| `fe823b0` | final candidate: `8943501` plus the layout of the `Operation::ALL` paragraph in `docs/api.md` (`git diff 8943501..fe823b0`: that one file, 2 lines) | the workspace build and test run, the oracle comparison and the schema validation of this stage |

`git diff --name-only 6e84039..fe823b0` lists three paths: `crates/timetravel-cli/tests/agreement.rs`, `docs/api.md`, `docs/checkpoints/a2-pulse-trains-0-8.md`. No production source, fixture, script or manifest changed after `6e84039`; the full-check evidence is reused on that basis, and `check.sh` still runs on the exact squash commit after merge approval.

## Build

- `cargo build --workspace --locked` on `fe823b0`: success, no warning.
- `6e84039`, inside `check.sh`: format, lint (also force-wide), build with the shipped-build marker checks, dependency confinement, test-data size (2,990,126 of 3,000,000 bytes) and the downstream example all passed.

## Tests

| Run | Where | Result |
|---|---|---|
| `cargo test --workspace --locked --no-fail-fast` | `fe823b0`, this stage | **1,871 passed, 0 failed, 43 ignored** (121 result lines); the 43 ignored are the existing opt-in measurement and matrix tests |
| `bash scripts/check.sh` steps 4, 4b, 4c | `6e84039` | 1,869 passed, 0 failed, 43 ignored; the 821-request matrix and the 24,000 and 24,001 check passed (step 4c 3 min 23 s) |
| Agreement tests (library, real program, bridge text entry, compiled bridge in Node) | `8943501` and `fe823b0` | 57 passed, 0 failed (two new: PT2 and PT13 as pulses and counts, and GV1) |
| `cargo test -p timetravel-engine --test pulses` | `8943501` | 41 passed |
| `check.sh` step 5, the full-suite coverage command | `6e84039` | engine line coverage **97.89%** (regions 94.73%, functions 96.50%); floor 80% met; scope: exact arithmetic, engine, EngineApi, shared contract, decoder |
| `bash scripts/check-recorded.sh` | `6e84039` | passed; 13 of 13 browser checks (headless Chrome 158 only); steps before coverage 6 min 31 s; whole script 7 min 54 s |
| `bash scripts/check.sh` overall | `6e84039` | **passed in 23 min 18 s** (aim about five minutes: missed, measured; step times in `construction/code-generation/verification-evidence.md`) |
| Differential against `a54f9f4` | `6e84039` | 20,000 seeded requests: 17,948 identical for versions 0.1 to 0.7 or no version, 1,848 at 0.8 equal to the 0.7 answer with the version changed, 204 skipped (0.8 naming a new or unknown operation), **0 differences**; script `differential-a54f9f4.py` |

New test files and counts: contract `pulses_decode.rs` 38; engine `pulses.rs` 41, `pulses_typed.rs` 20, `pulses_properties.rs` 9, `pulses_order.rs` 4 (table-driven, 25 competing-error rows), `pulses_gate.rs` 7, `pulses_compat.rs` 3, `replay_0_8.rs` 17; CLI agreement 6 pulse-related plus the retargeted ones; engine `fixtures.rs` 4 `contract_0_8_*`.

No failure, no skipped test of this change, no loop-back.

## Oracle comparison of PT2, PT13 and GV1 (direct, field by field)

Script `construction/build-and-test/oracle_compare.py`, run on `fe823b0`. It reads the literal tables from `agreement.rs` (`PT2_PULSES`, `PT13_PULSES`, the GV1 values) and from the engine's `pulses.rs` (`PT2`, `PT13`), computes the same cases with the exact-Fraction model of `pulse_oracle.py` (no engine code, not run through the engine), and compares cycle, time (frame and remainder), coordinate, elapsed seconds and the frames pair.

```
PT2: agreement.rs PT2_PULSES: 9 rows, oracle 9 rows -> EQUAL
PT2: pulses.rs PT2: 9 rows, oracle 9 rows -> EQUAL
PT2: oracle count 9 == 9 rows: True
PT13: agreement.rs PT13_PULSES: 11 rows, oracle 11 rows -> EQUAL
PT13: pulses.rs PT13: 11 rows, oracle 11 rows -> EQUAL
PT13: oracle count 11 == 11 rows: True
GV1: literals [(-86400, 0, 1), (-10800, 0, 1), (172800, 0, 1), (232125, 75, 89), (248305, 55, 89)] -> EQUAL; all five present in agreement.rs: True
RESULT: every literal equals the oracle
```

This closes the re-review note that only PT2 had been hand-checked.

## 0.8 schema validation (the planned check)

Script `construction/build-and-test/validate_schemas_0_8.py` (jsonschema, draft-07), run on `fe823b0` with the release tool built from the unchanged production source (`cargo build --release` reported it current):

- the schemas themselves are valid draft-07 documents;
- **84 requests accepted** by `docs/schema/request-0.8.schema.json`: every request of `fixtures/contract-0.8/`, the 67 requests of `fixtures/contract-0.7/{ops,grid}` rewritten to 0.8, and the run-time cases (PT1, PT2, PT13 as `pulses` and `pulse-count`, the nearest-frame case with `frameRounding`, the 10,000-limit pair, GV1, a grid with `operation` omitted);
- **90 outcomes accepted** by `docs/schema/outcome-0.8.schema.json`: every expected document of the 0.8 fixtures and every answer the release tool gave to those requests;
- **6 refusals as intended**: `pulses` without `cycleLength`, `pulses` with `divisions`, an unknown operation name, `pulse-count` with `frameRounding`, a `pulses-result` without `positions`, an unknown outcome kind.

`jsonschema` was installed for this check only, into the git-ignored `target/schema-validate`.

## Browser behaviour

Not tested here and not claimed: this build changes no viewer, viewer-core or bridge-source logic (tree hashes equal to `a54f9f4`). The 13 checks of `check-recorded.sh` ran in headless Chrome 158 on `6e84039`; Safari, Firefox, VoiceOver and other screen readers, normal windows, a real trap outside headless Chrome and Node, and the 164-frame walkthrough remain unverified, unchanged by this work.

## Loop-Back Log

None (no failing command, no `Not Met` or `Unverified` target).
