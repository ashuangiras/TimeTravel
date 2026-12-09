# Cross-unit traceability: TimeTravel B5 (U5, U6)

**Verdict: PASS.** `aidlc engine sensor-traceability --stage build-and-test` reports `pass: true`, no uncovered element and no hand-offs. The intent has no Units (zero-Unit scope), so the single traced element is the work itself.

| ID | Decision | Covered | Built in | Verified by |
|---|---|---|---|---|
| B5-U5-U6 | The public exact-arithmetic crate: U5 moves `BarLayout`, `Location` and the coprime counting into the engine's `layout.rs` and `coprime.rs`; U6 moves the arithmetic into `crates/timetravel-exact`; contract 0.7, every wire answer and the viewer unchanged | yes | `crates/timetravel-exact/{Cargo.toml,src/lib.rs,src/wide.rs,examples/downstream.rs}`, `crates/timetravel-engine/src/{layout,coprime}.rs`, engine imports, `scripts/{check.sh,verify-exact-example.sh}`; tests `crates/timetravel-exact/tests/{exact,api_surface,failure_conditions}.rs`, `crates/timetravel-engine/tests/{layout,exact_bound_api,compat_0_8}.rs` | engine and crate tests, `compat_0_2` to `compat_0_8`, `replay_0_5` to `replay_0_7`, `agreement`, `matrix` (`check.sh` steps 3d, 4, 4b, 4c, 5 at `1743b5f`); the 20,000-request comparison |

Decisions traced inside B5-U5-U6, each with its evidence:

| Decision | Evidence |
|---|---|
| U5 then U6 as separate source commits in one delivery; U5 gate before U6 | commits `9f355c9` and `968ab23`; `red-green-evidence.md` |
| Frozen 0.7 baseline captured first from the unchanged tree, size S under the cap with the stop rule | `e093d1e`; `compat_0_8.rs`; 70 cases, 89,140 bytes (stop rule fired once) |
| ADR-004 exception: `SplitTime` and `FramePosition` move with the crate as support-tier types; `BarLayout`, `Location`, coprime counting stay in the engine | `decision-record.md`; `layout.rs`, `coprime.rs` |
| No `timetravel_engine::exact` re-export; migration note | `docs/api.md`; `968ab23` |
| `timetravel-exact`, `publish = false`, workspace version; engine `force-wide` forwards | `crates/timetravel-exact/Cargo.toml`; `check.sh` steps 3, 4b |
| Minimal public API: stable tier (`MAX_MAGNITUDE`, `ExactError`, `ExactFraction`, `Num`) and hidden support tier; stability policy | crate docs; `docs/api.md`; `api_surface.rs`; `cargo doc -D warnings` |
| `Num` failure conditions documented apart from the reduced-result size bound; the sequence-dependent refusal recorded as an example, not a limit | crate docs; `docs/api.md`; `failure_conditions.rs` (22); baseline corner cases |
| One downstream example: example, doctest, standalone package with `timetravel-exact` as its sole direct dependency | `examples/downstream.rs`; `check.sh` step 3d; doctests |
| Advisory review and its fixes before the freeze; `check.sh` and `check-recorded.sh` once each on the frozen SHA | review READY; fixes `55b3b67`, `1743b5f`; results in `test-results.md` |
| Unchanged behaviour: contract, CLI, bridge, viewer sources and fixtures byte-identical; 20,000-request comparison | tree hashes; differential, 0 mismatches |
| Data cap 3,000,000 bytes | `check.sh` step 3c: 2,945,311 bytes |
| Tier 2 recorded as complete only after B5 reaches `origin/main` (separate closeout) | `decision-record.md` D6; not claimed anywhere in this delivery |
