# Story map: requirements to units

Design-only. There are no user stories in this intent, so each row is keyed by the functional requirement (`FR{n}.{m}`) from `inception/requirements-analysis/requirements.md`. The Units are the candidate units in `unit-of-work.md`. A requirement whose deliverable is a design document for a later gate, not code, has `none` in its Units cell and is recorded as Deferred in `traceability.json` with the gate that settles it.

| Requirement | Units | Directory |
|---|---|---|
| FR1.1 | none | none |
| FR1.2 | none | none |
| FR1.3 | none | none |
| FR1.4 | none | none |
| FR1.5 | none | none |
| FR2.1 | U1 | u1-rational-tempo |
| FR2.2 | U1 | u1-rational-tempo |
| FR2.3 | U1 | u1-rational-tempo |
| FR2.4 | U1; U0 | u1-rational-tempo; u0-baseline-0-4 |
| FR2.5 | U1 | u1-rational-tempo |
| FR3.1 | U2 | u2-preroll |
| FR3.2 | U2 | u2-preroll |
| FR3.3 | U2 | u2-preroll |
| FR3.4 | U2 | u2-preroll |
| FR3.5 | U2; U0 | u2-preroll; u0-baseline-0-4 |
| FR4.1 | U4 | u4-tempo-meter-maps |
| FR4.2 | U4 | u4-tempo-meter-maps |
| FR4.3 | U4; U3 | u4-tempo-meter-maps; u3-timeline-lookup |
| FR4.4 | U4 | u4-tempo-meter-maps |
| FR4.5 | U4 | u4-tempo-meter-maps |
| FR4.6 | U4 | u4-tempo-meter-maps |
| FR5.1 | U6; U5 | u6-exact-crate; u5-exact-types-split |
| FR5.2 | U6 | u6-exact-crate |
| FR5.3 | none | none |
| FR6.1 | U0 | u0-baseline-0-4 |
| FR6.2 | none | none |
| FR6.3 | none | none |
| FR6.4 | none | none |
| FR6.5 | U6; U5; U3 | u6-exact-crate; u5-exact-types-split; u3-timeline-lookup |
| FR6.6 | none | none |
| FR7.1 | none | none |

Reached through: not applicable (no stories; every Unit is a library, spec or contract change consumed through the existing library, CLI and WebAssembly interfaces).

Cross-reference: the story map names every Unit that implements part of a requirement; `traceability.json` names the primary one. They are not meant to match one for one. U3 appears on FR6.5 because its behaviour-preserving check is itself an equivalence check with no wire change.

## Rows that span more than one unit

- **FR2.4, FR3.5** (existing answers stay unchanged): the new unit implements the rule, and U0 holds the frozen record that proves it.
- **FR4.3** (the effect of a map on every existing operation): U4 defines it; U3 is the refactor that makes the operations read through one lookup first.
- **FR5.1, FR6.5** (the crate and its equivalence checks): U5 moves the timeline-shaped types out first, U6 extracts; U3 is listed on FR6.5 because its behaviour-preserving check uses the same replay approach.

## Where the `none` rows are settled

| Requirement | Settled at |
|---|---|
| FR1.1, FR1.2, FR1.3, FR1.5 | Gate 4, in `tier2-roadmap-and-first-increment.md` (the roadmap, dependencies, comparison, recommendation and the confirmed baseline SHA) |
| FR1.4 | Gate 5 (contract design): the version number is assigned only once it is known whether the first increment changes the wire |
| FR5.3 | Outside this intent: viewer adoption is its own decision, with the measurements named in `tier2-roadmap-and-first-increment.md` §5 |
| FR6.2, FR6.3, FR6.4, FR6.6 | Gate 6 (delivery planning): the plan shows the projected fixture-data size, enumerates each version-list and message update, reuses the existing checks and keeps correctness gates separate from performance measurements |
| FR7.1 | Gates 4 to 6: each decision for the owner is put with options, an example, the caller-visible consequence and a recommendation |

## Implementation order within each unit

Not stated here. That is a Delivery Planning decision (Gate 6).
