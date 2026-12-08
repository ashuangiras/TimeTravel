# Red and green evidence (B2)

## Red, Step 2 (before any source edit; tree = `main` e1413c8 plus the two new test files)

- `cargo test -p timetravel-engine --locked --test rational_tempo`: **12 tests, 11 FAILED, 1 passed**. Every failure is the right one: the request names `0.5`, which this build answers with `unsupported-version` (`Supported versions: 0.1, 0.2, 0.3, 0.4`). The one passing test, `rational_tempo_a_slash_text_at_0_1_to_0_4_is_the_old_tempo_text_error_with_the_requests_version`, is the gate regression guard: it holds today and must keep holding. (A first draft had three vacuous passes, two equal refusals compared with each other; they were strengthened to require a grid result before the run above.)
- `cargo test -p timetravel-contract --locked --test tempo_ratio`: **does not compile**: 9 errors, all missing new items (`limits::TEMPO_NUMERATOR_DIGITS`, `limits::TEMPO_DENOMINATOR_DIGITS`, `TempoForms`, `ContractVersion::tempo_forms`, `ContractError::tempo_ratio_text`, `tempo_numerator_digits`, `tempo_denominator_digits`, `tempo_ratio_denominator`).

## Green, Step 3 (after the behaviour; commit after `b91d291`)

- `cargo test -p timetravel-engine --locked --test rational_tempo`: **12 passed, 0 failed** (the 11 red tests turned green; the gate guard stayed green).
- `cargo test -p timetravel-contract --locked --test tempo_ratio`: **6 passed** (it compiles now).
- `cargo clippy -p timetravel-contract -p timetravel-engine --locked --all-targets -- -D warnings`: clean.
- Not green by design at this point: the older tests that still assert the four-version list or use `0.5` as an unsupported version (Step 4 closes them).

## Green, Steps 4 to 7 (commits `ff367c8`, `56041b6`, `0f624b6`, `4c88a67`)

- **Step 4:** contract, engine and bridge tests, CLI `agreement` (48) and `process` (17) green after the five-version lists and the `0.6` probes; the six frozen lines are compared exactly (two substring replacements, each once, equal a written-out five-version text, and the live answer equals both).
- **Step 5:** 93 fixtures derived by `model_0_5.py` before the engine read them. The engine ran them for the first time on the library, decoded and typed: grid (13) and raw (39) passed at once; the operation test stopped at the first difference, `bound-phase-smallest-refused`, where the model named `points[0]` and the engine `cycleLength`. The engine was right (contract 0.4's order checks the cycle summary before the points, wire-reference step 7); the model's predicate ignored the summary. The generator now decides the field from the model's own summary check and the bound pair was regenerated; after that all 93 passed, so it is the only disagreement found. Fixtures: 4 of 4 `contract_0_5` tests pass.
- **Step 6:** `replay_0_5` (508 of 512 requests of the 0.4 record replayed at 0.5 with only the version changed), `reference_model` decimal-equivalence property, 49 `agreement` tests (the new one over 93 cases on four surfaces), `matrix` 21 ignored tests (the two 821-request replays at 0.5, the seeded ratio set against the model, LD-3 against the model on the library and the real program), 26 `recorded` tests.
- **`bash scripts/check.sh` on `4c88a67`: PASSED, 19 min 10 s** (aim 5 min, missed; cause not examined). Test data 1,994,803 bytes (limit 2,000,000). **`bash scripts/check-recorded.sh` on `4c88a67`: PASSED, 5 min 42 s**, headless Chrome 13 of 13.
- **Coverage.** The coverage table inside that `check.sh` run showed 92.80 percent lines because stale coverage artifacts of earlier builds in `target/llvm-cov-target` were merged (`messages.rs`, `version.rs`, `error.rs` counted twice). After `cargo llvm-cov clean --workspace` the same command on the same commit gives **97.90 percent line coverage** (6,818 lines, 143 missed), above the 80 percent floor; B1 reported 97.75.

## Revision 1 (owner Request Changes), candidate `9484a76`

- The decimal-equivalence test now covers the generated set at run time: 818 success cases (18 worked examples, 400 matrix, 400 seeded) in up to four spellings each (decimal, reduced ratio, raw digits over a power of ten in 255 cases, unreduced in 818) and the 3 refused cases. Mutation checks: a wrong model tempo failed naming `worked example #0 (tempo 120)` at the first range difference, and a forced model refusal failed naming the same case. Unmutated run: 1 passed in about 40 s.
- `bash scripts/check.sh` on `9484a76`: PASSED, 14 min 14 s (aim 5 min, missed; cause not examined); coverage printed 97.90 percent itself (the stale artifacts had been removed by the earlier manual clean; `check.sh` was not changed); data 1,994,803 bytes; matrix 21 passed. `bash scripts/check-recorded.sh` on `9484a76`: PASSED, 4 min 46 s, Chrome 13 of 13.
- Provenance of the coverage figures: 92.80 from the first `check.sh` run on `4c88a67` (stale artifacts); 97.90 from a separate run on `4c88a67` after `cargo llvm-cov clean --workspace`; 97.90 from the second `check.sh` run on `9484a76`.
