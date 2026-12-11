# Code Summary: roadmap stage 0a, schema validation and conformance foundation

Branch `roadmap-0a-foundation` from `9162421`, worked in the isolated worktree `target/wt-0a`. Nine commits, head `3c69d4e` (the first six reached `4c86633`; the advisory review's findings were fixed in three more: `8441080` differential script, `4a7c4a4` substitution and sensitivity tests, `3c69d4e` documents). The only shipped-tree edits are the workspace member in `Cargo.toml`, the 40 new `Cargo.lock` entries, an addendum in `docs/proposals/substrate-review.md` and one sentence in `docs/wire-reference.md`. `scripts/check.sh`, `scripts/setup-tools.sh`, `README.md` and every shipped crate are unchanged.

## Files and commits

| Commit | What | Files |
|---|---|---|
| `6248b3c` | the test-only crate and the pinned dev-dependency | `crates/timetravel-conformance/{Cargo.toml,src/lib.rs}`, root `Cargo.toml`, `Cargo.lock` |
| `eaa542a`, `8577aa9` | schema tests with run-time, version-specific corpora; exhaustive structural mutations; refused documents replayed at all eight versions | `tests/schemas_build.rs`, `tests/request_corpus.rs`, `tests/outcome_corpus.rs`, `tests/support/mod.rs` |
| `cc534c5` | the unsupported-version error finding across the outcome schemas | `tests/outcome_corpus.rs` |
| `530b749` | previous-release differential tool | `scripts/differential.py` (`--self-test`) |
| `4c86633` | conformance checklist and the stage 0a decision record | crate documentation, `docs/proposals/substrate-review.md` |

Evidence in the intent record: `evidence/lockfile-trees-and-offline.md` and `evidence/tests-mutation-differential-findings.md`. The code lives on the branch, not in the main working tree, so `traceability.json` points at record files (the traceability check needs targets that exist in the tree it runs in).

## Decisions as built

- **D1** a separate test-only crate keeps the validator out of every crate the existing checks examine.
- **D2** corpora are generated at run time (3,227 request documents, 3,143 answers plus 540 recorded documents, 6,148 version-gate negatives, 16,606 structural request mutants, 39,500 value substitutions, 7,493 answer mutants), with expectations from the library and a version table; no committed bytes.
- **D3** a negative is asserted only where a schema can express it; the gaps are recorded and printed (derived `before-origin` below 0.6, 17 cases; pattern-only `version` before 0.4).
- **D4** `scripts/differential.py` is committed, standard library only, and not part of `check.sh`.
- **D5** the decision record is an addendum in `docs/proposals/substrate-review.md`.

## Results in one place

20 tests pass in about a minute and a half. Apart from the one build-dependent `unsupported-version` error (`outcome-0.4` to `outcome-0.7`, 56 validations excluded from the positive check), no schema is stricter than the library. Four weakenings (dropped `required`, widened enum, removed `additionalProperties` on a request, dropped `required` on an outcome) are all caught after the corpora were strengthened; the first corpus design missed two of them. The lockfile gains exactly 40 entries (the crate and 39 third-party packages), none changed or removed; three existing dependency lines now name `r-efi 6.0.0` and `getrandom 0.4.3` because second versions exist. The CLI, bridge and viewer trees equal their baselines (29, 38 and 498 lines), with no `jsonschema` and no `timetravel-conformance`. After `cargo fetch --locked`, `cargo test -p timetravel-conformance --offline --locked` and `cargo build --workspace --offline --locked` pass. `scripts/differential.py` against `a54f9f4`: 20,000 requests, 0 different (seed 20261211; seed 7 also 0).

## Findings carried to the owner

- `{"version":"0.9"}` is answered with `supportedVersions` up to 0.8; `outcome-0.4` to `outcome-0.7` type that list as versions up to their own and refuse it, `outcome-0.1` to `0.3` and `0.8` accept it. The schema files are not changed; a fix is the owner's decision.
- `docs/wire-reference.md` still says the 0.6 to 0.8 schemas have no committed test; the addendum says that is superseded and the statement itself is not edited here.
- The decision record is written from what the plan and the repository support; the approved roadmap text is not in the repository.

## Deviations from the plan

The shared test module is `tests/support/mod.rs`. The first corpus design failed the mutation check and was strengthened. One `sed -i` and one `rm` of an untracked draft were used by the builder (visible only in the history of `outcome_corpus.rs`). The empty-cache `cargo fetch` rehearsal was not done; the offline checks used a populated cache.
