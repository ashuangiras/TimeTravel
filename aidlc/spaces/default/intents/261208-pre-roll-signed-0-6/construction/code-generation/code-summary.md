# Code summary: B3 (U2), pre-roll and signed positions in contract 0.6

## What changed

Contract 0.6 reads positions before bar 1, beat 1. Bar `b` starts at `(b - 1) x B` frames, so bar 1 is still frame 0 and every
answer at 0.1 to 0.5 is unchanged. From 0.6: bars 0 to -999 (limit `pre-roll-bars` = 1,000), negative frames and negative seconds,
in every operation that names a position. The tie rule is unchanged and now tested below zero (an exact half goes to the later frame).
Supported versions are 0.1 to 0.6; a ratio tempo is still valid at 0.6.

## Files created or modified

| Area | Change |
|------|--------|
| `crates/timetravel-contract/src/version.rs`, `limits.rs`, `messages.rs`, `request.rs`, `result.rs`, `decode.rs`, `number.rs`, `fixtures.rs`, `lib.rs` | `PositionDomain` and `ContractVersion::position_domain()` (the one gate), six supported versions, `tempo_forms()` and `operations()` for 0.6, `PRE_ROLL_BARS`, `pre_roll_limit`, signed frame and seconds request types, `i64` bars in results, the decoder reads signed text only at 0.6 |
| `crates/timetravel-engine/src/exact.rs`, `exact_wide.rs`, `operations.rs`, `range.rs`, `generator.rs`, `count.rs`, `window.rs`, `timing.rs`, `cycle.rs`, `coincidence.rs` | the signed frame domain (negative whole frame, remainder in [0, 1)), `BarLayout` and `Bars` over `i64`, `BarBounds` (first and last bar) in place of the maximum bar, `ItemFault::PreRoll`, `WindowError::PreRoll` and the lowest window start |
| `crates/timetravel-engine/src/api.rs` | `validate_bar`, `validate_start_bar`, `bar_bounds`, the position gates (`gate_frame` and its callers) for typed requests, the signed typed types (a source break, documented), the pre-roll mappings |
| `crates/timetravel-viewer-core/src/grid.rs`, `crates/timetravel-measure/src/schedule_measure.rs` | read an `i64` bar at the boundary; typed window builders take `i128` |
| `crates/timetravel-engine/tests/preroll.rs`, `preroll_typed.rs`, `preroll_properties.rs`, `replay_0_6.rs` | new: the red-then-green tests, the typed-versus-decoded gate test, the seeded properties, the replays and the E3 check |
| `crates/timetravel-engine/tests/compat_0_6.rs`, `fixtures.rs`, `exact.rs`, `range.rs`, `operations.rs`, `timing_typed.rs`, about 25 other test files | the frozen 0.5 baseline (commit 1) and its E2 handling; the 0.6 fixtures decoded and typed; the signed-domain assertions; the five-version lists and `"0.6"` probes (E1); the typed values that cannot be written any more |
| `crates/timetravel-cli/tests/agreement.rs`, `matrix.rs`, `support/typed_0_4.rs` | the 95 fixtures on four surfaces; two matrix replays at 0.6 |
| `fixtures/contract-0.6/` | new: 95 files (7 grid, 56 ops, 32 raw), 156,043 bytes, and `e3-expected.tsv` (7,966 bytes) |
| `fixtures/compat/` | the frozen 0.5 baseline (commit 1): `outcomes-0-5.tsv` and `generated-0-5.jsonl`, 149,121 bytes; nothing else touched |
| `fixtures/derivation/` | new `model_0_6.py`, `generate_fixtures_0_6.py`, `MANIFEST-0.6.sha256`; `generate_fixtures.py`, `generate_fixtures_0_5.py` and their manifests for the six-version list and the retargeted probe |
| `fixtures/raw/version-99-0.json`, `unsupported-version-0-9.json`, `fixtures/contract-0.5/raw/tempo-ratio-at-0-6.json` | the only three live fixtures that changed (E1 twice, E2 once) |
| `scripts/check.sh` | cap 2,400,000, the baseline and the E3 file registered, `MATRIX_TEST_COUNT` 21 to 23 |
| `docs/` | `wire-reference.md`, `api.md` (with the typed-API migration note), `request-0.6.schema.json`, `outcome-0.6.schema.json`, `docs/checkpoints/b3-u2-pre-roll-0-6.md`, `README.md`, the compat and derivation READMEs |

Commits on `b3-u2-pre-roll-0-6` (from `main` at `a040fae`): `e2f7437` baseline freeze (first commit, no source change),
`07c0b73` red tests, `4b8b0c0` behaviour, fixtures, exceptions and replays, `6f20dca` documents and schemas.

## Key decisions

- One gate (`position_domain`) for the decoder and for both entries; a typed request below 0.6 with a negative value gets the decoded request's error.
- The independent model decided every expectation: it first reproduced the 200 recorded 0.5 generated results byte for byte; the 95 fixtures and the 54 E3 lines agreed with the engine on the first run.
- A `reexpress` frame is judged against the 2^127 - 1 bound only (it names no bar).
- The three exception classes stay apart: E1 (the supported-version list), E2 (the probe that named 0.6, preserved by its recorded digest and a literal, answered separately), E3 (54 recorded position-domain refusals, each with the model's 0.6 answer).
- Frozen records and hashes are untouched (`git diff a040fae -- fixtures/compat` shows only the two new baseline files).

## Deviations from the plan

- The union window `[-96,000, 96,000)` is stored as a `count` fixture only (the listing of the union is the two block listings); it saved 20,727 bytes against the cap.
- The Step 2 inventory said the baseline holds a `version-99-0` line; it does not (its only list-bearing line is the E2 probe), so E1 is the six recorded lines of the 0.1 to 0.4 records.
- The measurement tool `crates/timetravel-measure` needed a two-line source edit for the signed typed window.
