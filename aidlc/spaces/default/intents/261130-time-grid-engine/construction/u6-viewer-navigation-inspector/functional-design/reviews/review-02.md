## Review
**Verdict:** NOT-READY
**Reviewer:** aidlc-architecture-reviewer-agent
**Date:** 2026-12-02
**Iteration:** 2

### New findings
- [major] A row that is `Ticks` in view but shows no tick or span has no stop, yet N5 and F6 land on its status: F1 (as revised) gives a row a status stop only when **no** bar in view is `Ticks`. N5 rule (4) lands on "its status stop" when the new row has no visible tick or span, and F6 step 2 falls back to "the first row's status stop". N5 also claims the landing "cannot be" outside the view for rules 2 to 4. In `planner.rs` (`row_plans`, `fitted_state`) a loaded, eligible row is `Ticks` for every bar it holds, whether or not a tick falls inside the current view. At deep zoom (the 164-frame walkthrough of AC7.2.3, the 225-frame view of scenario 36, the Q9 zoom) most rows are `Ticks` with no tick in view. Down or Up onto such a row (anchor off screen, or no tick at the anchor) matches no rule: rules 1 to 3 find nothing and rule 4 names a stop F1 says does not exist. The same hole exists for Tab with no stored focus. An implementer would have to guess, and the keyboard path onto that row can fail. Change F1, N5 and F6 so every row has a defined landing: for example, when a `Ticks` row has no stop in view, land on its loaded stop nearest the anchor and reveal it (N4), or give that row a status stop with its own text (and say that text's source). Add a scenario (Down onto a `Ticks` row with no visible tick at the 164-frame view) and remove the "cannot be" claim in N5.
- [minor] A pending move can still wait forever on a `Waiting` bar: N3 says the move waits while the target segment is `Waiting`. In `planner.rs` `wanted_request` builds one request for the lowest missing visible bar, and `plan` sends nothing when that request is failed, suppressed or being handled (`blocks`). `fitted_state` shows every visible bar outside that covering request as `Waiting` (the `_ => Waiting` arm). With a wide view and a failed or suppressed lower window, the target bar can be `Waiting` with no request ever sent. The move stays pending until the next action or blur, so it is harmless but invisible. Say in N3 that this case is accepted, or drop the move when the planner has no request for the target bar.
- [minor] Pointer-gained focus with no stored focus is contradictory: F6 step 2 lands the focus on the first tick when the timeline gains the focus with no stored focus. H1 says `Hit::None` "changes nothing except the browser focus". For a pointer press on empty canvas with no stored focus the two rules disagree. State which wins (suggest: a pointer-gained focus applies F6 step 2 only after the click, and only if the click itself landed nothing), and add it to scenario 33b.
- [minor] Wording slips against the code and the state tables: the "Supplied by U5" paragraph writes `Selection.status`, but the State table, S1 and frontend-components.md name the field `unverified`. Scenario 19a says "`Blocked` or an immediate drop" and 19b "not started or is dropped at once". N1 and the additions table define the `Blocked` answer. N1's `Blocked` is also only knowable for bars in the plan, so for a bar outside the visible bars a row-wide `Dense` or over-budget row first costs one reveal and is then dropped by N3. Pick the wording `Blocked` for the row-wide states in 19a to 19d and note the one-reveal case.

### Prior findings
None.

### Findings

| ID | Severity | Location | Finding | Required action | Status |
|---|---|---|---|---|---|
| - | - | - | No findings | No action required | Resolved |
