# Code summary: B2 (U1), exact rational tempo in contract 0.5

## Files created or modified

| Area | Change |
|------|--------|
| `crates/timetravel-contract/src/version.rs` | five supported versions, `LATEST_VERSION` `"0.5"`, `operations()` for 0.5, `TempoForms` and `ContractVersion::tempo_forms()` (the one gate) |
| `crates/timetravel-contract/src/limits.rs`, `messages.rs`, `error.rs`, `lib.rs` | the two digit limits (12 and 7), four error constructors, docs and exports |
| `crates/timetravel-engine/src/input.rs`, `timeline.rs`, `api.rs`, `lib.rs` | new rules and limit names, `parse_ratio_tempo` and `parse_tempo_forms` (`parse_tempo` unchanged), `validate_timeline` takes the version, `reject` maps the new pairs |
| `crates/timetravel-engine/tests/rational_tempo.rs`, `crates/timetravel-contract/tests/tempo_ratio.rs` | new: the red-then-green tests |
| `crates/timetravel-engine/tests/fixtures.rs`, `replay_0_5.rs`, `reference_model.rs`, `compat_0_5.rs` | the 93 fixtures decoded and typed, the 0.5 replay of the 0.4 record, the decimal-equivalence property, and the one changed replay assertion |
| `crates/timetravel-cli/tests/agreement.rs`, `matrix.rs`, `support/model_0_4.rs` | the 93 fixtures on four surfaces; four ignored matrix tests (two replays, the seeded ratio set, LD-3); four ratio timelines, LD-3 and a shared seeded generator for the model |
| `crates/timetravel-contract/tests/recorded.rs` | the ratio text is part of the recorded-lookup key |
| about 25 test and document files | the five-version lists and the `0.6` probes (Step 4) |
| `fixtures/contract-0.5/` | new: 93 files, 106,816 bytes, derived by the Python model |
| `fixtures/derivation/` | new `model_0_5.py`, `generate_fixtures_0_5.py`, `MANIFEST-0.5.sha256`; README and MESSAGES updated; `generate_fixtures.py` and `MANIFEST.sha256` for the five-version list |
| `fixtures/raw/version-99-0.json`, `unsupported-version-0-9.json` | the only two live fixtures that changed (the supported list) |
| `scripts/check.sh` | `MATRIX_TEST_COUNT` 17 to 21 |
| `docs/` | `wire-reference.md`, `api.md`, `README.md`, `request-0.5.schema.json`, `outcome-0.5.schema.json`, `docs/checkpoints/b2-u1-rational-tempo-0-5.md`, `fixtures/compat/README.md` |

Commits on the branch `b2-u1-rational-tempo-0-5` (from `main` at `e1413c8`): `b91d291` red tests, `a0893c0` behaviour, `ff367c8` exceptions, `56041b6` fixtures, `0f624b6` replays, agreement, matrix and models, `4c88a67` documents and schemas (the candidate). The checkpoint and the intent records are the only later change.

## Key decisions

- One gate (`ContractVersion::tempo_forms`) for decoded and typed requests; the ratio is a different text in `tempo.value`, so `Tempo`, `TypedTempo`, the decoder and the recorded key are unchanged.
- The frozen records, their hashes, the capture and the generators are untouched; the six unsupported-version lines are compared exactly with their expected updated text.
- The 93 fixtures were derived by the Python model before the engine ran them. The single disagreement (the field of the smallest refused `phase` bound) was a model-side omission and is recorded.
- The 150,000-byte reporting threshold is crossed by the whole addition (157,581) though not by the fixture files (106,816); the cap holds with 5,197 bytes spare.
- LD-3 is its own ignored test, so the matrix count is 21 (the plan said 20).

## Test coverage summary

New or extended: 12 and 6 red-then-green tests, 4 library fixture tests, the 0.5 replay (508 of 512 requests), a decimal-equivalence property, the 93-fixture agreement test on four surfaces, 4 matrix tests (821-request replays at 0.5, 290 seeded ratio requests against the model, LD-3), 1 recorded-lookup test, the typed and decoded 0.4 gate on nine operations. `check.sh` and `check-recorded.sh` passed on `4c88a67`; line coverage 97.90 percent on a clean coverage run.

## Tests written but not executed in this stage

None. The browser evidence for the viewer is not part of this change (the viewer is unchanged).

## Deviations from the plan

- The matrix has 4 new tests and a count of 21, not 3 and 20: LD-3 is a test of its own.
- A separate `check_model_0_5.py` was not added; the independent checks are the Rust tests against the model-derived files.
- The first fixture draft was 2,348 bytes over the cap and was trimmed (no divisions on five of the extreme grid fixtures, shorter comments).
- The table printed in the `check.sh` coverage step was polluted by stale coverage artifacts; the clean figure is quoted and the cause is described in the checkpoint.
- A few test-file edits were made with shell appends and a script instead of the edit tool (`fixtures.rs`, `recorded.rs`, a throwaway generator for the schemas, which is kept as `make-schemas-0-5.py` in this folder); the resulting files were compiled, linted and tested.
- Two throwaway helpers for the measurements stayed out of the repository (`measure-wasm-ratio.mjs` is kept in this folder; the Rust micro-measurement example was deleted).
- The `check.sh` run was on battery power (kept awake, not on AC).

## Revision 1 (owner Request Changes at the Code Generation gate)

Commit `9484a76664988671ed9b9c8fbf9e5b4732752e19` replaces `4c88a67` as the candidate. It changes `crates/timetravel-engine/tests/reference_model.rs` (the decimal-equivalence test now runs over the 818-case generated set and the 3 refused cases at run time, with no committed fixture bytes; a model refusal of a success case fails and names the case) and `docs/wire-reference.md` (a table of written, reduced-output and computed limits, and the decisive corner check recorded as reviewer evidence). The kind is given as a separate table, not as a column of the limits table. `scripts/check.sh` coverage behaviour is unchanged. `check.sh` and `check-recorded.sh` were rerun once each on `9484a76` and passed. The exact diff from `4c88a67` is 3 files, +215 −40 (the third is the checkpoint document); nothing else changed.
