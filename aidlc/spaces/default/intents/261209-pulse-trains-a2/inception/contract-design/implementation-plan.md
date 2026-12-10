# Implementation plan: contract 0.8, pulse trains (A2)

Status: **proposed, waiting for approval. No production code is written.** Design: [contract-summary.md](./contract-summary.md) (approved 2026-12-10, A2-D1 to A2-D11). Base: `origin/main` at `a54f9f4`. Branch: `a2-pulse-trains` (already created from it).

## 0. Mechanics

- After approval of this plan I add the two later stages to this intent (`aidlc engine orchestrate next --add code-generation,build-and-test`); the Deployment Pipeline stays out of scope, as for B4 and B5. Code Generation then opens with its own plan-approval step that points at this file.
- Team practice applies: engine and contract layers are test-first (the red tests are their own commit), the browser viewer is untouched, and the approvals for the plan, Code Generation, Build and Test, the squash merge and the push stay separate.

## 1. Commits (separate source commits on `a2-pulse-trains`)

| # | Commit | Contents | Targeted check before the next commit |
|---|---|---|---|
| C1 | **red tests** | New test files, written from the design's independent values: contract `pulses_decode.rs` (the operation names and `from_name`, the four gates, PG1 to PG3 and PG8, decode and encode of both operations); engine `pulses.rs` (PT1 to PT13, PX1, PX2, CL1 to CL5, CU1 to CU6, PC1 to PC3), `pulses_typed.rs` (typed requests, PG5), `pulses_properties.rs` (PT-TILE: 6,000 seeded window triples under both rules, count = length, the clamp), `pulses_order.rs` (every PV row for both operations, table-driven), `pulses_gate.rs` (PG1, PG2, PG6, PG7 over `Operation::ALL`), `pulses_compat.rs` (the two replays and the 0.8-against-0.7 differential, no committed bytes). The expected values are literals taken from [pulse_oracle.py](./contract-design/pulse_oracle.py); none is computed by the code under test | they fail to compile or fail: recorded, nothing else |
| C2 | **contract crate** | `Operation::{Pulses, PulseCount}`, `ALL_0_8`, `as_str`, `from_name` (scans `ALL_0_8`); the four gates in `version.rs` (`operations()`, `tempo_forms()`, `position_domain()`, `timeline_changes()`) each with a 0.8 arm; `SUPPORTED_VERSIONS` (8), `LATEST_VERSION`, `latest()`; `PulsesRequest`, `PulseCountRequest`, `AnyRequest` and `Answer` variants, `PulsePosition`, `PulsesResult`, `PulseCountResult`; decode and encode in the A2-D11 order (names, shape, `changes` in step 5, values); `limits::PULSES` and its error constructor; the doc comments and the three doctests in `version.rs`; `docs/schema/request-0.8.schema.json` and `outcome-0.8.schema.json`; the contract tests that pin the list, the latest version or an unsupported `"0.8"` (retargeted to `"0.9"`) | `cargo fmt`, `cargo clippy -p timetravel-contract --all-targets -- -D warnings`, `cargo test -p timetravel-contract` (including doctests). The workspace does **not** build yet: the engine's exhaustive matches on `Answer` need the new arms (the documented source break), so C2 is checked alone |
| C3 | **engine** | `pulse.rs`: the count and the enumeration over `TimelineMap::measure` and `time_at` with `Num` (`floor`, `ceil`, `times`, `divided_by`: no new exact-crate surface), the clamp to the timeline, the check order 7.1 to 7.6, positions built with the existing position code; `TypedPulsesRequest`, `TypedPulseCountRequest`, `answer_pulses`, `answer_pulse_count`, `answer_pulses_typed`, `answer_pulse_count_typed`; `answer_any` dispatch; a doctest of the PT1 request on the typed entry (the working example for a downstream Rust caller); the engine tests that pin the list or an unsupported `"0.8"`; the doc comments in `lib.rs` and `api.rs` | the **contract gate** first (section 3), then `cargo test -p timetravel-engine` for the named files and `compat_0_2.rs` to `compat_0_8.rs`, `replay_0_5.rs` to `replay_0_7.rs`, `maps*.rs`, `window.rs`, `cycle.rs`; clippy for engine, with and without `--features force-wide` |
| C4 | **CLI and bridge** | doc comments (`main.rs` line 5, bridge `lib.rs` line 5), the bridge unit test that pins the supported list, `agreement.rs` and the other CLI tests (list and unsupported `"0.8"` retargeted), and cross-surface cases for `pulses` and `pulse-count` (library, the real `timetravel` program, the compiled WebAssembly bridge in Node) | `cargo test -p timetravel-cli -p timetravel-bridge`; `bash scripts/build-bridge-module.sh` then the Node agreement step |
| C5 | **fixtures and generators** | the four live fixtures: `version-99-0` and `unsupported-version-0-9` (new list), `tempo-ratio-at-0-6` and `version-0-7-is-unsupported` (retargeted to `"0.9"`); `fixtures/contract-0.8/grid/` (the two original requests); `generate_fixtures.py`, `_0_5`, `_0_6`, `probe_results_0_7.py` edited; the four manifests regenerated in the order of the design; new `generate_fixtures_0_8.py` writing the committed 0.8 fixtures and `MANIFEST-0.8.sha256`; `fixtures/derivation/README.md`, `MESSAGES.md` | rerun the generators: `git diff` limited to the intended lines and the committed files equal a rerun; the step 3c size rule (section 5) |
| C6 | **documentation** | `docs/wire-reference.md` (0.8, the two operations, the check order, the corrected anchor text already in the working tree), `docs/api.md` (the typed entries, the **stability policy: the Rust API carries no promise**, the migration note for the three enums and `SUPPORTED_VERSIONS`), the root `README.md`, `fixtures/compat/README.md` | markdown links check by `grep`; the doctests run in C3 |
| C7 | **advisory review fixes** | any source change the review (section 6) asks for, as separate commits when they touch source | the targeted checks of the commit's own files |
| F | **freeze** | the SHA after C7; nothing but documents changes after it | section 4 |
| C8 | **checkpoint** | `docs/checkpoints/a2-pulse-trains-0-8.md` (results, measurements, limits), documents only | none; carry forward the freeze results with their SHA |

The squash merge includes the intent record and `pulse_oracle.py` and excludes the audit shards, `docs/time-travel-capabilities.md`, `intents.json` and `memory/project.md`, as in B5.

## 2. Public API and stability (as approved in the design)

Contract: `Operation::{Pulses, PulseCount}` (+ `ALL_0_8`), `PulsesRequest`, `PulseCountRequest`, `PulsePosition`, `PulsesResult`, `PulseCountResult`, `AnyRequest` and `Answer` variants, `limits::PULSES`. Engine: `TypedPulsesRequest`, `TypedPulseCountRequest`, `answer_pulses`, `answer_pulse_count`, `answer_pulses_typed`, `answer_pulse_count_typed`. Nothing else is public; `pulse.rs` is internal. The typed anchor is required. **Stability policy:** none promised; the source break on `Operation`, `AnyRequest` and `Answer` (and the type of `SUPPORTED_VERSIONS`) is recorded in the `docs/api.md` migration note, crate versions do not change, no `#[non_exhaustive]` yet (A2-D9). Timeline-specific logic stays in the engine; the viewer is untouched.

## 3. The contract gate (between C2 and C3, and again at C3)

Before engine work starts, `cargo test -p timetravel-contract` is green with these checks (PG3, PG8): the four gates return the 0.7 values at 0.8 and the earlier values at 0.1 to 0.7 (held as literals); `from_name` recognizes both new names; `Operation::ALL` still has ten names and neither new one; a decoded request naming `pulses` at 0.2 to 0.7 gives the same bytes as one naming `"frobnicate"`; an omitted `operation` at 0.8 is `grid`. At C3 the same file also runs against the engine (typed refusal at 0.7, acceptance at 0.8).

## 4. Verifying that 0.7 behaviour is unchanged

1. **Frozen records, as written and rewritten.** The records `outcomes-0-1.tsv` to `outcomes-0-7.tsv` with their generated files are replayed twice, as in 0.7: as written (each answer equals the record; the supported-version lines and the four named live fixtures are compared with their expected updated text, never rewritten) and with the version rewritten to `"0.8"` (the recorded answer with only the version written back). The 0.7 record of B5 (`compat_0_8.rs`, 70 cases) must pass **untouched**.
2. **A runtime differential, no committed bytes.** In `pulses_compat.rs`, seeded requests of all ten existing operations (ratio and decimal tempos, bars before bar 1, `changes` of one to six entries) are sent at 0.7 and at 0.8 and must give the same answer with the version written back (PG4, PG7, GV1 to GV3).
3. **A one-off binary differential.** A release `timetravel` built at `a54f9f4` in a temporary worktree inside `target/` is compared with the candidate's release build on 20,000 seeded requests naming 0.7 and, rewritten, 0.8 (the B5 method; its script goes in the intent record, not in the repository; the worktree is removed afterwards).
4. **Untouched trees.** The git tree hashes of `crates/timetravel-viewer-core/src`, `crates/timetravel-viewer/src` and `crates/timetravel-exact/src` equal their `a54f9f4` values; the contract and engine changes are named in the checkpoint's diff.
5. **Cross-surface.** The library, the real program and the compiled WebAssembly bridge agree on every new fixture and on the 0.8 matrix of the existing operations.

## 5. Fixtures and the 3,000,000-byte cap

As in the design (section 12): estimated additions **42,100 bytes** (8 success and 6 error fixtures, the two kept probes, `generate_fixtures_0_8.py`, `MANIFEST-0.8.sha256`, the generator edits, the two derivation texts). The cap stays 3,000,000 (now 2,945,311). The **stop rule is 45,000 bytes of additions**, measured after C5 with the `check.sh` step 3c rule. If the measure passes it, cases move to run-time tests in this order until it fits: PT13 and PT2 (about 7,500 bytes), then GV1, then PX2 and CL4; the generator and manifest shrink with them. I stop and report rather than raise the cap.

## 6. Cadence of checks

- **During development:** only the targeted checks in the table, per commit; `cargo fmt` and `clippy -D warnings` on the crates the commit touches; the oracle script (`pulse_oracle.py`, about 7 seconds) as a read-only cross-check of the expected values when a case changes.
- **Advisory review before the freeze.** After C6 an independent review of the diff (the code-review agent) runs over C1 to C6, and any source fix is C7. Nothing is frozen until it is done.
- **On the frozen SHA, once each:** `cargo llvm-cov clean --workspace`, then `bash scripts/check.sh` (format, lint, force-wide lint, build and shipped-build markers, dependency confinement, test-data size and presence, the downstream example, native tests with the cross-surface agreement, engine coverage at or above 80%) and `bash scripts/check-recorded.sh`, both under `caffeinate` and the wall-clock wrapper, with the exact SHA recorded. The one-off binary differential is run on the same SHA. A failing step is fixed with a new commit and the affected checks are rerun; otherwise the evidence is reused.
- **Known measured misses carried forward, not gates:** `check.sh` took 32 min 02 s on B5 against the five-minute aim; the browser evidence stays headless Chrome 158 only (the viewer is unchanged and is not re-run); the 0.6 and 0.7 schemas are validated by no committed test, and the 0.8 pair is validated once by a JSON Schema validator over every committed 0.8 request and answer, recorded at Build and Test.
- **After the merge approval:** `bash scripts/verify-clean-checkout.sh` on the exact squash SHA with every step enabled, `Full run: yes`, report path and the commits that would reach `origin`. Push is a separate approval; Tier 2 is already recorded complete, so nothing in this plan changes the roadmap record except one status line for A2 in `docs/proposals/substrate-review.md`, as its own docs-only commit after the push.

## 7. Risks and what I will do

| Risk | Handling |
|---|---|
| The workspace does not build between C2 and C3 (exhaustive matches on `Answer`) | stated up front; C2 is checked on the contract crate alone; nothing is merged until C3 is green |
| `check.sh` runtime (about half an hour) | run once on the frozen SHA only, with a wall-clock limit and `caffeinate -d -i`, never waited on without a limit |
| A missed existing pin of the supported list or `"0.8"` | the design's inventory is a starting point; the full workspace test run is what completes it, and any extra file is named in the checkpoint |
| The 45,000-byte stop rule | measured at C5; order of moving cases to run time is fixed above |
| `from_name` now recognizes names a version does not define | covered by PG1 and PG8 on both paths |
| Count or index above 2^127 − 1, or a pulse whose time cannot be written | rules 7.4 and 7.6 with PC3 and PV25; the cycle-index corner is computed independently in the test, not assumed |

## 8. What I need from you

Approval of this plan (or changes). On approval I add the two stages, create the Code Generation plan and begin with C1.
