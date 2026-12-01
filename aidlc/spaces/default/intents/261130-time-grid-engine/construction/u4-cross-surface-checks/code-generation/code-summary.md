# Code Summary — u4-cross-surface-checks (Bolt 4)

What Code Generation built for U4, as of plan Steps 1 to 14. Branch `bolt-4-u4-cross-surface-checks`, from `main` at `95d3aed`; the commits fold into one squash commit after the owner approves the Bolt. The full evidence is in `checkpoint-evidence.md` in this folder and the short summary in `docs/checkpoints/b4-u4-cross-surface-checks.md`.

## Files created or modified

Nothing in the engine, the decoder, the bridge, the program or the viewer changed; `Cargo.lock` did not change and no dependency was added.

| Path | What changed |
|------|--------------|
| `crates/timetravel-contract/src/recorded.rs` (new), `src/lib.rs` | `RecordedSet` (build from fixture texts, refuse an unreadable text, an unkeyable request, duplicate names and duplicate keys), `lookup` as one hash read on a private `LookupKey` (tempo text exact, defaults applied, at most 64 supplied divisions checked before sorting, divisions sorted numerically and deduplicated, rounding as supplied), `RecordedExample`, `RecordedSetError`. Obeys the crate's lints |
| `crates/timetravel-contract/tests/recorded.rs`, `tests/error_matrix.rs` (new) | The lookup and build-failure tests (S8 to S13, numeric ordering, determinism, no-panic, timing) and the error-matrix completeness test (a small reader for the limits table, both directions) |
| `crates/timetravel-engine/tests/reference_model.rs` | The recorded-example writer and `regenerate_recorded_examples`; regeneration equality, engine-versus-record on both call paths, the model versus the four U1 records, the 60,000-byte limit, the hand-worked values; the ignored `model_agrees_on_divisions_24000_and_24001` |
| `crates/timetravel-engine/tests/compat.rs`, `tests/fixtures.rs` | Changed in place: the four U1 files stay pinned by digest and name; other files in `fixtures/grid/` are allowed |
| `crates/timetravel-cli/tests/support/mod.rs` (new) | The bounded wait (60 s per program run, 300 s for the Node batch), the stream summary, the Node runner with an optional answers directory, the difference reporter |
| `crates/timetravel-cli/tests/matrix.rs` (new) | The ignored step 4c tests: the tested-range check, the 821 requests on the library, the real program and the compiled bridge, the refused section, the CLI half of the 24,000/24,001 check |
| `crates/timetravel-cli/tests/agreement.rs`, `tests/process.rs` | Every recorded example and every raw error case on three surfaces, with the expected document proved first; both use the shared module |
| `scripts/check.sh` | Step 4c: two named cargo commands with declared counts (7 and 1), output captured and printed, exactly one `test result:` line each, a declared count of zero refused |
| `scripts/wasm-agreement.mjs` | An optional fourth argument, an answers directory; the three-argument mode is unchanged |
| `fixtures/grid/` (12 new), `fixtures/raw/` (10 new), `fixtures/matrix/divisions-24000-24001.json` (new) | The twelve recorded examples written by the independent model, the ten error cases, the one small shared request |
| `README.md`, `docs/checkpoints/b4-u4-cross-surface-checks.md` | The step 4c line with its two on-demand commands, the recorded examples and the regenerate command, the checkpoint summary |
| `aidlc/.../inception/contract-design/contract-summary.md` | C4 only: the lookup key rule and the amended sentence for divisions 24,000 and 24,001 (checked against the model at run time, not recorded); the contract version stays `0.1` |

## Review notes built in

The engine half of the 24,000/24,001 check is one exact-named ignored test in `reference_model.rs` (the recorded deviation from NFR3.6's own-file wording); the shared test module carries `#![allow(dead_code)]`; the limits-table reader is new; the numeric key sort handles negative numbers; step 4c never runs `--ignored` workspace-wide; the matrix scratch folder is `target/agreement/matrix/`, cleared at the start and removed at the end.

## How it was checked

`bash scripts/check.sh` passed in 4 min 28 s with step 4c taking 56 s (aims: 90 s and about five minutes, both met) and 97.69% engine-scope line coverage; `cargo test --workspace --locked` gives 489 passed, 0 failed, 10 ignored. The step 4c guard was proved by three failing runs (a wrong exact name, a wrong declared count, a declared count of zero).

## Decisions kept open for the owner at the checkpoint

The twelve recorded examples and their names; step 4c's form and the measured times; the exact-named model half in `reference_model.rs`; the departure for divisions 24,000 and 24,001 and the amended C4 sentence.
