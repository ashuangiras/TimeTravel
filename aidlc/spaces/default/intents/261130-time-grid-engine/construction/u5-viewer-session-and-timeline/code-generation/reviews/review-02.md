## Review
**Verdict:** READY
**Reviewer:** aidlc-architecture-reviewer-agent
**Date:** 2026-12-02
**Iteration:** 2

### New findings
- [minor] Chrome and timing figures are the builder's and were not re-run: the 60 Chrome checks, the 61 Node cases, the coverage figure and the `check.sh` times (5 min 25 s, 6 min 47 s, 6 min 05 s) could not be reproduced in this pass. They are internally consistent (the step times in checkpoint-evidence section 2 add up to 5 min 25 s and 6 min 05 s; 251 missed of 4,218 lines is 94.05 %). Section 2 states openly that the later runs miss the 5-minute aim, so nothing is hidden. No change needed; the person should weigh them as reported figures.

### Prior findings
None. (The engine registered no finding IDs for iteration 1; its record `1.json` has `findings: []`.) For the record, the iteration 1 major and minors are resolved:
- Major (a waiting Update's number stayed in `updates`): resolved. `forget_waiting_update` is called before `gate.offer(Update, ...)` in `begin_update`, in `latch_bridge` before `clear_waiting`, and in `replan` on the latched branch. Those are the only three places a waiting Update can be dropped. `clear_waiting` has no other caller than the Member-only branch at the end of `replan`, which is guarded by `waiting_kind() == Some(Member)`. `plan_slot` never replaces or withdraws a waiting Update (`bridge_gate.rs`), and the `offer(Member)` in `replan` is unreachable while an Update waits, because `replan` returns early on `update_pending()`. The helper reads only the waiting slot and only when its kind is Update, so it cannot drop the number of an Update in flight (that one is in `in_worker`, and `finish_without_applying` removes it on answer or failure) or touch a waiting non-Update. In the latch test the in-flight Update 1 is removed by `finish_without_applying` and the waiting Update 2 by `forget_waiting_update`. Both new tests assert `update_pending() == false` and that Add and Remove work.
- Minor (selection verdict read one tile): resolved. `TileStore::reaching` is the sorted, de-duplicated union of the divisions listed by every tile holding the position. `GridSession::membership` still filters to committed rows. `Navigation::evidence` adds `reaching.contains(&division)` to the existing tests, so a row counts as reaching if any tile lists it, and the selection is cleared only when every shown row is known and none reaches. `row_removed` still uses `membership` only to refresh `selection.divisions` after a retained selection. The new two-tile test (rows 1/2 to 1/6 plus a row fetch for 1/8) keeps the selection while 1/8 remains.
- Minor (selection drawn without a marker): resolved as an owner decision recorded in checkpoint-evidence section 8 (the inspector status belongs to U6); not a code defect.
- Minor (traceability): resolved. `crates/timetravel-viewer/Cargo.toml` names Leptos and the Canvas 2D web-sys features (NFR7.2). `tests/settings_message.rs` holds the markup-in-typed-text test `nfr10_2_markup_in_a_field_is_refused_as_text_and_the_problem_never_echoes_it` (NFR10.2).
- Minor (unit-test-instructions counts): resolved. The actual counts (315, 711 with 10 ignored, 61, 60, 94.05 %) are added beside the planning table.

**Checks run.** `cargo test -p timetravel-viewer-core --locked` passed 315 tests with 0 failures, matching the evidence. The fix-commit diff touches only `session.rs`, `tiles.rs`, `navigation.rs`, the new tests and documents; it adds no other behaviour change.

### Findings

| ID | Severity | Location | Finding | Required action | Status |
|---|---|---|---|---|---|
| - | - | - | No findings | No action required | Resolved |
