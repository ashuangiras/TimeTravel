## Review

**Verdict:** READY
**Reviewer:** aidlc-architecture-reviewer-agent
**Date:** 2026-12-01T22:54:12Z
**Iteration:** 2
**Verdict Dictated:** no

Scope: `performance-design.md`, `security-design.md`, `logical-components.md` and `traceability.json` of u5-viewer-session-and-timeline, read against `nfr-requirements/*` and `functional-design/functional-spec.md` (U2b, R2, W5, W5b, W5c, W6), and against `scripts/check.sh` (`build_viewer`). No validation tool is defined for this stage; I checked by reading and by comparing the NFR ids defined upstream, covered in `traceability.json` and cited in the design text.

Status of the earlier minors (the two earlier passes of this iteration): all are fixed in the current artifacts and agree across the files.

- PD5 has its own row with its own NFR cell (NFR4.1, NFR4.2, NFR10.6).
- The `handling` set is owned by the session in PD4, LC36 and LC38; the page only reports receipt and apply.
- LC35 and PD2 both say the gate owns no latch; PD3, SC9 and Decision 3 name the session as the single latch owner.
- PD2 now says a planner run never withdraws a pending Update grid or membership query, and that only a newer Update replaces a waiting Update.
- PD3, LC47 and the failure-domain table agree. The client core records the first failure, rejects the request in the worker or else the next `handleRequest` (and `whenReady` if not yet settled), and ignores later events. No waiting request is held by the shim.
- PD4a states the 16 MiB cap for every answer. It covers a window or row fetch, an Update grid (update failure, previous grid kept) and a membership query (Unverified, shown once), and it never latches.
- SC4, SC8 and LC47 explain the route for `memory` and `engineMs`: an optional extension table is passed in only by `bridge-loader-measure.js` and `bridge-worker-measure.js`. The shipped core files and shipped worker name neither, and a measurement message reaching a shipped page is a protocol failure. The step-3 search list includes `engineMs`, and upstream NFR4.4 lists `engineMs` too.
- LC48 is in the inventory (the diagram label calls it "loader core, existing").
- The diagram arrows match the inventory.
- LC44 lists `bridge-client-core.js`, `bridge-worker.js` and `bridge-worker-core.js` as additions to the required-file list in `build_viewer()`. The existing `build_viewer()` already builds the measurement dist with `--features measure --dist dist/viewer-measure`, so the described change is only the page it builds from and the extra files.
- Traceability now has rows for NFR1.1, NFR8.2 and NFR9.1, the NFR4.2 row names the idle window wait (`tt:request-wanted` to `tt:applied`), and the NFR10.1 row says the Node guard check is the check because the repository has no JavaScript linter.

No Critical or Major finding is open. The new inconsistencies below are small wording and coverage gaps introduced by, or left after, the fixes.

### New findings

| Severity | Location | Finding | Required action |
|---|---|---|---|
| Minor | aidlc/spaces/default/intents/261130-time-grid-engine/construction/u5-viewer-session-and-timeline/nfr-design/logical-components.md > LC35 and "Decisions to confirm" row 2; performance-design.md > PD2 | LC35 ("one waiting (set or withdrawn by each planner run)") and Decision 2 ("the planner owns the slot (sets or withdraws it on every run)") were not updated with the new PD2 exception that a planner run never withdraws a pending Update grid or membership query, so read alone they still say the opposite. PD2 also lets a window fetch (higher priority) replace a waiting membership query, but never says whether that displaced query is dropped or offered again when the slot frees. It also cites FD W5c for when a query is dropped, while the rule that drops a query once a held tile gives the row's status is FD W5 (W5c covers an in-flight superseded call). | Add the same exception to LC35 and Decision 2. In PD2 say that a membership query displaced by a higher-priority request is offered again by the session when the slot is free and the row is still Unverified, and correct the citation to W5. Add this case to the gate tests. |
| Minor | aidlc/spaces/default/intents/261130-time-grid-engine/construction/u5-viewer-session-and-timeline/nfr-design/logical-components.md > LC47 and LC44 | The Node check lists for LC47 ("a superseded trap, a worker failure, a malformed message") and LC44 ("a superseded trap and a worker failure") do not name the idle worker failure, the one case that PD3 now defines specially (record the failure, reject the next `handleRequest` and an unsettled `whenReady`, ignore later events). | Add the idle failure, the first-failure-wins case and the ignored later event to the fake-worker cases of LC47 and LC44. |
| Minor | aidlc/spaces/default/intents/261130-time-grid-engine/construction/u5-viewer-session-and-timeline/nfr-design/traceability.json > coverage and upstream_ids | Four NFR ids defined in the NFR Requirements files have no row and are not in `upstream_ids`: NFR7.1 (verified platform and versions recorded at the checkpoint), NFR8.1 (pure-logic tests first, with the two-commit evidence), NFR8.3 (coverage floor engine-only, viewer-core coverage reported) and NFR9.2 (open-source toolchain). `NFR10.9` is listed as covered but is a U1 id, not one of this unit's NFR Requirements ids. | Add coverage rows for NFR7.1, NFR8.1, NFR8.3 and NFR9.2, each pointing at the design text that carries it (for example LC44, LC43, the technology section) or marked N/A with a reason. Note in the `NFR10.9` row that the id is carried from U1. |
| Minor | aidlc/spaces/default/intents/261130-time-grid-engine/construction/u5-viewer-session-and-timeline/nfr-design/logical-components.md > Dependencies diagram and Component inventory | The extension table is passed to LC47 by the measurement files (LC42), but the diagram draws LC42 only to LC37, LC38, LC39 and LC40, not LC47. In the inventory, LC47 and LC48 follow LC46 out of numeric order. Both are cosmetic. | Add a dotted LC42 to LC47 arrow and place LC47 and LC48 in numeric order or note why they are listed last. |

### Prior findings

None.

### Findings

| ID | Severity | Location | Finding | Required action | Status |
|---|---|---|---|---|---|
| - | - | - | No findings | No action required | Resolved |
