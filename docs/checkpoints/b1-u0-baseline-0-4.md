# B1 (U0) checkpoint: the frozen 0.4 baseline

The short summary of Bolt B1 of the Tier 2 plan, to be kept in its squash commit. The full evidence is in the AI-DLC record of the implementation intent `aidlc/spaces/default/intents/261208-baseline-0-4-freeze/` (the Code Generation plan, the unit-test instructions, the code summary and the traceability file). The design is the approved delivery plan, section 3, of `aidlc/spaces/default/intents/261208-tier2-time-structure/inception/delivery-planning/implementation-and-verification-plan.md`. Work done on the branch `b1-u0-baseline-0-4`, cut from `main` at `2fa5f82`.

**B1 changes no behaviour.** No file of the contract, engine, CLI or bridge `src` folders changed, and no frozen file or fixture was edited.

## What B1 adds

- `fixtures/compat/outcomes-0-4.tsv` and `fixtures/compat/generated-0-4.jsonl`: what the **unchanged 0.4 build** answered to 512 requests of the five operations 0.4 added (`window`, `count`, `phase`, `unphase`, `coincidence`): 73 operation fixtures, 39 raw cases (the 38 added in 0.4 and `version-99-0` in its 0.4 form) and 400 seeded generated requests (80 per operation). A result is kept as its byte length and SHA-256, an error as its full text. The 0.3 list is not re-answered (the 0.4 build already matched the 0.1, 0.2 and 0.3 records).
- `crates/timetravel-engine/tests/compat_0_5.rs`: the ignored capture `capture_outcomes_0_4`, the integrity and hash checks, a check that the generated requests mostly give results, and the replay of the record. The capture and the record are never edited after this commit.
- `scripts/check.sh`: the two new files are required test data.

## Source the baseline was captured from

Source commit `448c679fcade267248aaba2f42d920321aed285f`; `src` tree hashes (identical on the branch, whose later commits add only documents, this test and the record): contract `fb0b750d2ca06b35d3100134935852b22f5cfea5`, engine `76779853e4f3e418f641bdf013d4a798b26dce0b`, CLI `6ef5222ee09d57f139503eb310378f8758b3e953`, bridge `575154530edd8956600a57ee3e50284e16b06803`. The capture refuses any other tree and was followed by `git diff --quiet HEAD -- crates` (clean).

## Measured sizes and the fit rule

| File | Bytes | Lines | SHA-256 |
|------|-------|-------|---------|
| `outcomes-0-4.tsv` | 61,525 | 521 (9 header, 512 cases) | `84a88657740b73149ff06a6e5b3267d5b3c4f21cae26854caae5666cc1e31920` |
| `generated-0-4.jsonl` | 150,068 | 400 | `c87ac01f4065283ae07852aad59fe68a49b5b0981661f56b43ac20b338ff5bfd` |
| **Together** | **211,593** | | |

The ceiling was 269,371 bytes (2,000,000 − 1,625,629 − 105,000 reserved for B2). The 400-case record fits with 57,778 bytes to spare, so the 200-case fallback was not used. The 2,000,000-byte cap is unchanged; step 3c of `scripts/check.sh` passed with the new files.

## Results

- All 400 generated requests and all 73 fixtures give a result; the 39 raw cases are errors by design.
- Replay on the unchanged build: the new target (7 tests) and the earlier `compat_0_4` (19), `compat_0_3` (13) and `compat_0_2` (7) all passed.
- Before the capture the new target was run red: 4 of its tests failed because the record did not exist.
- **`bash scripts/check.sh` passed on commit `5b509091b1211f1cea458b07300e85777336562c`**, the commit that holds the record and the test; this document is the only later change (documentation). The run took 20 min 43 s against the 5-minute aim (tests 7 min 54 s, coverage 4 min 24 s, force-wide tests 3 min 34 s, matrix 2 min 01 s), a missed measured target, far slower than the 6 to 8 minutes of earlier runs; **the cause is unverified** (the new target adds under a second, so B1's tests are not the cause, but machine load, sleep or an earlier regression have not been checked). Line coverage 97.75 percent, above the 80 percent floor.

## Owner decisions at the B1 close (2026-12-08)

- Approved. The 400 generated requests and the 2,000,000-byte cap stay. The passing `check.sh` evidence from `5b50909` is reused.
- **R-01 and R-02 carry into B2 planning** (also recorded in `bolt-plan.md`). New 0.5 fixtures go in a version-specific directory, so the current 0.4 folder counts stay valid. The capture, generator, seed, case constants, frozen files and hashes stay intact. The replay assertions may change only for the inventoried compatibility exceptions, each compared exactly with its expected updated response.

## Not done here

Contract 0.5 (B2), the compatibility-exception inventory of section 7 of the plan, the squash merge and the push: each needs the owner's separate approval.
