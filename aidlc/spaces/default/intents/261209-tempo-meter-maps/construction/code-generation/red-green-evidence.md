# Red and green evidence: B4, contract 0.7

All results are attributed to the commit they ran on. The final candidate is `f0762fab004e2b1e4965337b8670e100dcd66c7c`.

## Red (commit `1c845be`, before any behaviour; run on the tree as it was)

| File | Tests | Result |
|---|---|---|
| `crates/timetravel-contract/tests/changes.rs` | 25 | 2 guards pass (`changes` is an unknown field at 0.1 to 0.6 on every operation; a later unsupported version is still unsupported), 23 fail (every 0.7 request answered `unsupported-version`) |
| `crates/timetravel-contract/tests/changes_gate.rs` | 1 | does not compile (`ContractVersion::timeline_changes` missing) |
| `crates/timetravel-engine/tests/maps.rs` | 56 | 2 guards pass (the 256 limit constant; the far-end expected values against the independent model), 54 fail (`unsupported-version`) |
| `crates/timetravel-engine/tests/timeline_map.rs` | 15 | does not compile (`TimelineMap` missing) |
| `crates/timetravel-engine/tests/compat_0_7.rs` (baseline, commit `1aeb55b`) | 9 (+1 ignored capture) | before the record existed 5 integrity/replay tests failed; after the one capture, 9 pass |

## Green, by step

| Step and commit | Result |
|---|---|
| 4, the lookup (`4f35490`) | `timeline_map` 15/15; every existing engine test, every frozen-record replay and the 95 contract-0.6 fixtures byte for byte; `reference_model` 75 passed, 8 ignored; no wire change |
| 5, the contract layer (`096d675`) | `changes` 25/25, `changes_gate` 1/1; the only red tests left were classes L and A |
| 6a (`99539e0`) | `maps.rs` 39 of 56, `maps_typed` 8/8 |
| 6b (`6ef26e5`) | `maps.rs` 56/56 (one expected value was wrong and was corrected after an independent check), `maps_scope` 7/7 |
| 8, exceptions (`0a92a14`) | every class L and A test passes in full |
| 9, model and fixtures (`c33d078`) | 200 recorded 0.6 results reproduced by the model byte for byte; section 2 of the proposal re-derived (22 checks); 138 requests compared with the release CLI, one message wording difference (resolved: the engine's top-level wording for engine-owned entry faults) |
| 10, tests (`9bf2c16`) | fixtures (decoded and typed) 109 files, `replay_0_7`, `maps_properties` (7 tests, 400 random maps each), agreement 51 tests, matrix 27 passed in 209 s |

## The one full run on the final candidate (`f0762fa`)

* `bash scripts/check.sh`: PASSED in 30 min 02 s (aim about 5 min: missed; cause not examined): step 4 11 min 42 s, step 4b 6 min 29 s, step 4c 4 min 07 s, step 5 4 min 58 s. Line coverage 97.94 percent (8,477 lines, 175 missed), regions 94.73, functions 96.68. Test data 2,856,171 bytes of 3,000,000 (143,829 spare).
* `bash scripts/check-recorded.sh`: PASSED in 7 min 49 s, browser checks ran; report `target/check-recorded/report-f0762fa-20261209T061448Z.txt`.

## Revision R1 (targeted only)

| Check | Result |
|---|---|
| `cargo test -p timetravel-engine --locked --test maps` | 59 of 59 (56 before); the three new remainder tests passed on first run against values derived independently in `remainder-threshold.py` |
| `cargo fmt --all -- --check` | clean |
| `cargo clippy -p timetravel-engine --locked --tests -- -D warnings` | clean |

These tests passed without a prior red run because they pin behaviour that already existed (the exact refusal, accepted at the B4 approval); they were written against independently derived expectations, not against engine output. `check.sh` and `check-recorded.sh` are not re-run: results carry forward attributed to `f0762fa`.
