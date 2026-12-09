# Cross-unit traceability: TimeTravel contract 0.7 (B4)

**Verdict: PASS.** `aidlc engine sensor-traceability --stage build-and-test` reports `pass: true`, no uncovered element and no hand-offs. The intent has no Units (zero-Unit scope), so the single traced element is the work itself.

| ID | Decision | Covered | Built in | Verified by |
|---|---|---|---|---|
| B4-U3-U4 | Contract 0.7: tempo and meter maps (`changes`, piecewise constant at bar boundaries), the internal `TimelineMap` lookup, the frozen 0.6 baseline, supported versions 0.1 to 0.7 | yes | `crates/timetravel-contract/src/{version,limits,messages,request,result,decode,decode/changes}.rs`, `crates/timetravel-engine/src/{timeline,runs,api,exact,timing,cycle,coincidence,window,count,range,operations}.rs`; tests `crates/timetravel-engine/tests/{changes,changes_gate,maps,maps_properties,maps_typed,maps_scope,timeline_map,replay_0_7,compat_0_7}.rs` | engine `maps` (59), `fixtures`, `replay_0_7`, `compat_0_2` to `compat_0_7`; CLI `agreement`, `matrix` (`check.sh` steps 4, 4b, 4c, 5 at `f0762fa`); the three R1 tests at `4d92ad1` |

Decisions traced inside B4-U3-U4, each with its evidence:

| Decision | Evidence |
|---|---|
| Model: the top-level definition is segment 1 (pre-roll and bar 1); up to 256 complete entries at strictly ascending bars 2 to 1,010,000; `changes: []` equals omission; unknown field at 0.1 to 0.6 | `changes.rs`, `changes_gate.rs`, `maps.rs`; fixtures `changes-*`; raw cases |
| Time is exact across a join; worked example 140 BPM 4/4 [2,2] to 90 BPM 7/8 [3,2,2] at bar 3 resolves to frame 228,571 remainder 3/7 | `worked_resolve_bar_3_span_2_half_is_frame_228571_remainder_3_7`; `model_0_7.py` |
| Measures: `frames`/`seconds` are elapsed time; `whole-notes`, `bars`, `spans` measured through the map; `coincidence` needs one class else `unit-mix` | `maps.rs`, `maps_properties.rs`; fixtures `coincidence-*` |
| `window` and `count` work per segment and never walk from bar 1; the last supported bar and terminal window match 0.6 for a no-op map | far-end fixtures; `maps_scope.rs`; the Node/Wasm far-versus-near measurement |
| `unavailableSpans` scope per operation, `firstBar`/`lastBar` runs, 10,000-entry cap (no `field`, last refusal) | `maps_scope.rs`; fixtures `unavailable-*` |
| Exact-value refusal (owner, 2026-12-09): a required result above 2^127 - 1 is `unrepresentable-value`; 256 changes is an input limit; the refusal point depends on the tempo sequence | fixtures `remainder-*`; R1 tests in `maps.rs` at `4d92ad1`; `docs/wire-reference.md` |
| Internal lookup first and proven: `TimelineMap` changed no answer before the wire changed | commit `4f35490`; `red-green-evidence.md` |
| Compatibility: frozen records untouched; classes L, A, G, P, C apart; original-version replay and rewritten-version replay | `compat_0_2` to `compat_0_7`, `replay_0_7`, `matrix` (see `test-results.md`) |
| Typed Rust API source break documented with a migration note; crate versions and struct policy unchanged | `docs/api.md` |
| Data cap 3,000,000 bytes | `check.sh` step 3c: 2,856,171 bytes |
