# Bolt plan: Tier 2 first increment (exact rational tempo)

Design-only: nothing is built in this intent. A **Bolt** is one build pass over a piece of the work that ends in something that runs and is verified. A **mob** is the group (here a single AI developer agent, with the owner approving) that builds a Bolt. The **walking skeleton** (the first slice that runs end to end) does not apply: the product already runs end to end, and the owner's Gate 4 selection is two serial Bolts. The detailed steps, checks, bounds and data budget are in [`implementation-and-verification-plan.md`](./implementation-and-verification-plan.md).

Units: **U0** freeze the shipped 0.4 baseline; **U1** exact rational tempo as contract 0.5 (`p/q` inside `tempo.value`). Both come from `inception/units-generation/unit-of-work.md`; the contract is `inception/contract-design/contract-summary.md`. The dependency DAG (U1 depends on U0 only) and the baseline commit `448c679` are unchanged.

**Traceability.** U0 implements FR6.1 and holds the record that proves FR2.4 and FR3.5; U1 implements FR2.1 to FR2.5, all in `inception/requirements-analysis/requirements.md`. The components they change are `CompatibilityRecords` (U0), and `TempoValue`, `TimelineDefinition`, `ContractVocabulary`, `ContractDecoder` and `EngineApi` (U1), as catalogued in `inception/domain-design/components.md`; `RecordedLookup` and `ViewerCore` are unchanged.

| Bolt | Unit | Order | Walking skeleton |
|---|---|---|---|
| **B1** | U0 | first | no (a record and its test; no product code) |
| **B2** | U1 | second, only after B1 is merged | no |

## B1: freeze the 0.4 baseline (U0)

- **Included Unit:** U0 (`u0-baseline-0-4`).
- **What it delivers:** `fixtures/compat/outcomes-0-4.tsv` and `generated-0-4.jsonl`, captured once from the **unchanged `448c679` source tree before any edit**, with their SHA-256 digests, a capture test (`compat_0_5.rs`, a new file, not edited afterwards) and a replay of the 0.1 to 0.4 records against the unchanged build.
- **Definition of Done:**
  1. the four recorded `src` tree hashes match at capture time and `git diff --quiet HEAD -- crates` is clean;
  2. both files are committed as the **first commit**, with their digests in the test and the two names in `TEST_DATA_REQUIRED`;
  3. the replays of all four records are green on the unchanged 0.4 build;
  4. the files' measured size is recorded, and **room is reserved for the upper estimate of B2's fixtures (105,000 bytes) before the frozen files and their hashes are committed**: 400 generated requests if the record is at most 269,371 bytes, otherwise the 200-case fallback across all five new operations, and if that still does not fit, the measured totals go to the owner before the cap (2,000,000, unchanged) is touched (implementation plan §3 step 0.5 and §8);
  5. `bash scripts/check.sh` passes on the tested commit, with results attributed to that commit.
- **Confidence hypothesis (what shipping it proves):** the frozen answers of the shipped 0.4 contract exist and replay, for every operation and every error path, so later changes can be compared with them; and the projected data size is a measured size.
- **Expected demo:** the capture's output (case counts, sizes, digests) and the green replay of four records. No behaviour changes.
- **Stop point:** the owner reviews the measured size and the checkpoint summary (`docs/checkpoints/`); **squash merge and push each need their own approval**, and the clean-delivery verification on the exact squash commit must report `Full run: yes` before push.

## B2: exact rational tempo, contract 0.5 (U1)

- **Included Unit:** U1 (`u1-rational-tempo`).
- **What it delivers:** contract `0.5`: `p/q` accepted inside `tempo.value` (numerator at most 12 digits, denominator at most 7, leading zeros counted as written, unreduced accepted), the version gate read in one place for decoded and typed requests, the new rules and limits, the independent model and fixtures, the exceptions of the compatibility inventory, the replays at 0.5, the documents and the two new schemas.
- **Definition of Done:**
  1. the failing tests were committed first and their failing output is recorded;
  2. `400/3` at `0.5` gives exactly 21,600 frames per quarter note at 48 kHz, and the same text at `0.1` to `0.4` returns the **old** `tempo-text` answer with the request's version, on the library, the real CLI and the compiled WebAssembly bridge, and through the typed API;
  3. every decimal-tempo answer is unchanged, and every tempo text without a slash gets the unchanged rules, limits and messages at 0.5;
  4. the decimal-equivalence property holds over the model's generated set;
  5. every frozen record replays (an error by exact text, a result by byte length and SHA-256) with only the six `unsupported-version` lines checked apart, and no frozen file is edited;
  6. the exceptions inventory (implementation plan §7) is empty: no probe names `0.5` as an unsupported version and no live assertion lists four versions;
  7. the §5 bound fixtures and the §6 `unrepresentable-value` cases pass;
  8. `bash scripts/check.sh` and `bash scripts/check-recorded.sh` pass on the tested commit, and `scripts/verify-clean-checkout.sh` on the exact squash commit reports `Full run: yes`;
  9. the measurements (implementation plan §9) are reported separately and are not gates.
- **Confidence hypothesis:** an exact tempo can be added as a new spelling of one existing field without changing a struct, the decoder, the lookup key or any existing answer, and the output-bound guarantee holds with the wider range.
- **Expected demo:** the worked example of the contract (§9): the same request at `0.5` and at `0.4`, the exact frames and the old error, shown through the real CLI; the compatibility, agreement and correctness results across Rust, CLI and compiled WebAssembly; the native and Node/WebAssembly measurements as two separate reports.
- **Stop points:** Build and Test approval, squash-merge approval, push approval, each separate, as in Tier 1.
- **Carried from the B1 review (owner decision 2026-12-08):**
  - **New 0.5 fixtures go in a version-specific directory**, so the 0.4 fixture folders (`fixtures/window`, `count`, `phase`, `unphase`, `coincidence`, `raw`) keep their current file counts (31, 13, 12, 6, 11) and the B1 record's label and count checks stay valid. The directory name is settled in B2's plan.
  - **What `compat_0_5.rs` may change in B2:** the replay assertions, and only for the inventoried compatibility exceptions (implementation plan §7). Each exception is compared **exactly** with its expected updated response (for example the recorded 0.4 text with `, 0.5` added to the supported list), never skipped. **What it may not change:** the capture, the generators, the seed, the case constants, the header, the frozen data files and their hashes.

## What is not in either Bolt

Pre-roll and negative positions, rounding of negative values, tempo and meter maps, the exact crate and viewer adoption stay open and unplanned. The viewer's behaviour and the recorded-lookup key are unchanged.
