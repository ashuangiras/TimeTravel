# Cross-unit traceability: roadmap stage 0a (schema validation and conformance foundation)

This build is zero-Unit (bugfix scope): the one stage-level Code Generation record is the only "unit". The IDs are the five decisions D1 to D5 of the approved plan (`code-generation-plan.md`); the plan has no FR, NFR or story IDs.

| ID | Decision | Covered | Owning stage | Target |
|---|---|---|---|---|
| D1 | a separate test-only crate keeps the validator out of every crate the existing checks examine | yes | code-generation (stage level) | `aidlc/spaces/default/intents/261210-roadmap-0a-foundation/construction/build-and-test/build-instructions.md` (tree and lockfile checks) |
| D2 | corpora generated at run time from existing sources; expectations from the library and a version table | yes | code-generation | `aidlc/spaces/default/intents/261210-roadmap-0a-foundation/construction/build-and-test/test-results.md` |
| D3 | a negative only where a schema can express it; gaps recorded, not asserted | yes | code-generation | `aidlc/spaces/default/intents/261210-roadmap-0a-foundation/construction/build-and-test/test-results.md` (findings carried) |
| D4 | `scripts/differential.py` committed, standard library only, outside `check.sh` | yes | code-generation | `aidlc/spaces/default/intents/261210-roadmap-0a-foundation/construction/build-and-test/test-results.md` (differential) |
| D5 | decision record as an addendum in `docs/proposals/substrate-review.md` | yes | code-generation | `aidlc/spaces/default/intents/261210-roadmap-0a-foundation/construction/code-generation/code-summary.md` |

The code and the addendum are on the branch `roadmap-0a-foundation`, not in the main working tree; the targets above are the record files that name them.
