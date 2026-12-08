# Requirements Analysis: clarifying questions

**Result: no clarifying question is asked at this stage.** The requirements are clear across the six dimensions for a design-only intent: the owner's brief names the four roadmap items, what to compare for each, the compatibility and evidence rules, the exclusions, and the Gate 1 clarification (written-input bounds against reduced-output bounds, now verified in `requirements.md`, "The bounds that already exist"). A question about a corner is asked only when it depends on a fact about the owner's world that the code review cannot supply, and none does here.

The choices that **are** open belong to the owner and are deliberately **not** put as ordinary questions here, because each needs options, a concrete example, the caller-visible consequence and a recommendation, which the design stages produce. They are carried as the open questions of `requirements.md` and will be put at the later gates:

| # | Open decision | Put to the owner at |
|---|---------------|---------------------|
| 1 | Tempo spelling (ratio object, `p/q` string, or a new member of the `tempo` object) and its written limits | Gate 5 (contract design), with the build order at Gate 4 |
| 2 | Negative-position semantics and the smallest first scope (signed positions, bar 0 and negative bars, or an anacrusis) | Gate 4 and Gate 5 |
| 3 | The half-tie rule for negative exact halves and the floor and nearest contract | Gate 5 |
| 4 | Whether and when tempo and meter maps come; where changes may occur | Gate 4 |
| 5 | Exact-crate sequencing; viewer adoption (separate) | Gate 4 |
| 6 | The first increment and whether it is a wire change (the version number follows) | Gate 4 |
| 7 | The test-data cap (raise it, shrink the next generated record, or store digests only) | Gate 6 |

No `[Answer]:` tag is needed: nothing is waiting for an answer in this file.
