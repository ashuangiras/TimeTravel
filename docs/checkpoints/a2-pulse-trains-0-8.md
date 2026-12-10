# A2 checkpoint: pulse trains, contract 0.8

The short summary of roadmap item A2, kept in its squash commit. The design, the independent oracle (`pulse_oracle.py`) and the Code Generation record are in the AI-DLC intent records `261209-pulse-trains-a2` and `261210-pulse-trains-build`.

## What 0.8 delivers

- **Two new operations, `pulses` and `pulse-count`.** A pulse train repeats a cycle length (in frames, seconds, whole notes, bars or beat spans) from an anchor (default bar 1, span 1, fraction 0). Pulse `k` sits where the measure of the unit equals the anchor's plus `k` cycle lengths, so the train runs back into pre-roll with negative `cycle` indices and across tempo and meter changes (`changes`).
- **Window rules.** Membership uses the rules of `window` (`time` or `nearest-frame`), clamped in time to the timeline. Adjacent half-open windows return each pulse once, and `pulse-count` equals the number of pulses `pulses` lists.
- **Bounds.** `pulses` lists at most 10,000 pulses (`limit-exceeded`, limit `pulses`, naming the count). `pulse-count` is not bound by that limit: it answers above 10,000 and refuses only above 2^127 - 1 (`unrepresentable-value` at `window`). Distinct pulses that round to one frame keep separate `cycle` indices.
- **Compatibility.** Versions 0.1 to 0.7 keep their operation sets: `pulses` and `pulse-count` there give the same answer as any unknown operation (0.1: `unknown-field`). Version 0.8 has twelve operations and inherits the other three gates (tempo forms, position domain, `changes`) from 0.7; an omitted `operation` is still `grid`. The one intended change to an old answer is the supported-version list, which now ends `0.8`.
- **Rust API.** `Operation`, `AnyRequest` and `Answer` gain variants; `Operation::ALL` keeps the ten names of 0.4 to 0.7 and `Operation::ALL_0_8` lists twelve; `SUPPORTED_VERSIONS` has eight entries and `LATEST_VERSION` is `"0.8"`. No stability is promised (see `docs/api.md`).
- **No viewer change.** The viewer, viewer-core, exact and measure crates are byte-identical to `a54f9f4` (same tree hashes).

## Checks run on the frozen candidate `6e84039`

| Check | Result |
|-------|--------|
| `bash scripts/check.sh` | **PASSED in 23 min 18 s** (aim about five minutes: missed, measured). Tests 1,869 passed, 0 failed, 43 ignored; engine line coverage 97.89% (floor 80%). Step 4c took 3 min 23 s against about 1 min in earlier runs; the cause was not investigated. |
| `bash scripts/check-recorded.sh` | **PASSED**: 13 of 13 browser checks; steps before coverage 6 min 31 s against the ten-minute aim; whole script 7 min 54 s. |
| Differential against `a54f9f4` | 20,000 seeded mutated requests (seed 20261210) on the two release command-line builds: 17,948 requests naming 0.1 to 0.7 or no valid version were byte-identical (stdout, stderr, exit code), 1,848 requests naming 0.8 equalled the 0.7 answer with the version changed, 204 naming `pulses`, `pulse-count` or an unknown operation at 0.8 were skipped; 0 differences (the supported-version list was normalised, as the one intended change). |
| Independent oracle | `pulse_oracle.py` exits 0; 400 random timelines checked against the built command line by the reviewer, all matched. |
| Frozen records | `fixtures/compat/*`, `fixtures/contract-0.6/e3-expected.tsv` and `fixtures/contract-0.7/changes-probes-expected.tsv` are untouched (only `fixtures/compat/README.md` grew); their SHA-256 values are pinned by `pulses_compat.rs`. |
| Advisory review | READY; one minor documentation finding (the error and result version lists in `docs/wire-reference.md` omitted 0.8), fixed in C7. |

## Decisions made during Code Generation

- **Fixture budget.** The estimate of 42,100 bytes was low; the first measurement was 71,114 against the 45,000 stop rule and 3,016,425 total against the 3,000,000 cap. Following the stated order, the PT2, PT13 and GV1 fixtures were moved to run-time tests (literal expected values in `pulses.rs`; `pulses_typed.rs` and `pulses_properties.rs` also cover PT2 and PT13). Those three were first checked on the library only; after the Code Generation review they were added as run-time cross-surface cases in `agreement.rs` (commit `1c0ca5b`, no committed bytes): the library, the real program, the bridge text entry and the compiled bridge in Node agree with each other and with the independently calculated tables. PX2 and CL4 stay as fixtures.
- **The 400/3 class A probe.** Its committed 0.8 result would have repeated the 17,011-byte 0.7 fixture, so `fixtures/contract-0.8/grid/` holds only the version probe, and `replay_0_8.rs` takes the 400/3 expected result from `contract-0.7/grid/tempo-ratio-original-probe-at-0-7.json` with the version rewritten, and compares it with the 0.8 answer. This differs from the plan, which named two committed files.
- **Result.** Additions measured as `check.sh` step 3c does: 44,815 bytes against the 45,000 stop rule; committed test data 2,990,126 of 3,000,000 bytes.

## Limits that remain

- All browser evidence is still headless Chrome 158 only, and this release changed no viewer code: Safari, Firefox, VoiceOver and other screen readers, normal windows and the 164-frame walkthrough stay unverified.
- The 0.8 JSON Schema files were checked only by the `vocabulary` test, not by a general schema validator.
- Response size and time were measured once, by the reviewer: a 10,000-pulse answer is about 2.8 MB and a 256-change timeline answered in about 0.02 s. They are not recorded targets.
- The five-minute `check.sh` aim is missed and measured: 23 min 18 s on this run, against 6 to 8 minutes in earlier runs. Step times: lint 1 m 16 s, force-wide lint 1 m 01 s, tests 3 m 53 s, force-wide tests 8 m 03 s, matrix 3 m 23 s, coverage 4 m 32 s; only the matrix step (about 2.4 minutes above its earlier time) has a stated comparison, and the rest of the increase has no investigated cause. Every later squash commit runs `check.sh`, so each merge pays this. It is a measured target, not a gate.
- **Fixture headroom.** Committed test data is 2,990,126 of 3,000,000 bytes, so 9,874 bytes remain. Only the 3,000,000-byte cap is enforced (`check.sh` step 3c); the 45,000-byte additions rule is a manual measurement. The next operation that needs committed fixtures will meet the cap, which is why this build moved cases to run time. Raising the cap, or making run-time cases the norm, is a decision for the owner.
- **`Operation::ALL` is intentionally the ten legacy operations**; callers that enumerate the operations of 0.8 use `ContractVersion::operations()` or `Operation::ALL_0_8` (`docs/api.md`, migration note).
