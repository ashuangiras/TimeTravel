<!-- INVARIANT: examples are single-line HTML comments so a fresh template parses to total=0 (MEMORY_EMPTY). Do NOT un-comment or split across lines. t100 guards this. -->
> This file is kept up to date automatically while the stage runs.

## Interpretations
<!-- example: 2026-05-29T10:14:32Z — chose REST over GraphQL; the consuming team only needs CRUD, revisit if subscriptions land -->
- 2026-12-09T18:40:00Z — read "the smallest public API" as the fewest new public items: two operations (`pulses`, `pulse-count`), four contract types, two typed entry points, no new crate.
- 2026-12-09T18:40:00Z — the stage's upstream artifacts (unit-of-work and the dependency graph) were skipped by plan; the boundaries here are the one wire contract and the typed Rust API, so the contracts table has two rows.

## Deviations
<!-- example: 2026-05-29T10:14:32Z — skipped the optional caching layer the stage prose suggested; the dataset is small enough that it adds risk -->
- 2026-12-09T18:40:00Z — no questions file: the owner's request already fixed the scope, the concrete case and the topics to decide, so the open decisions go to the approval gate as a table instead of a Q&A round.

## Tradeoffs
<!-- example: 2026-05-29T10:14:32Z — picked TDD over BDD this run; the team is unit-first and the domain is well-understood -->
- 2026-12-09T18:40:00Z — new operations over a `train` member of `window`: a pulse is not a grid position and a merged count would need enumeration or an undesigned number-theoretic count; merging stays an additive later step.
- 2026-12-09T18:40:00Z — limit 10,000 pulses over 200,000: a limit can be raised later but not lowered, and 200,000 positions are 48 MB typical.
- 2026-12-09T19:20:00Z — checked the proposal against the shipped `unphase` (14 cases and 8 boundary existence checks agree) rather than only against my own model, so the oracle is independent for the values and the engine path is independent for the lattice.
- 2026-12-09T19:20:00Z — a separate 0.8 operation set (`Operation::ALL_0_8`) over appending to `ALL`: appending would accept `pulses` at 0.4 to 0.7 and change their messages; keeping `ALL` also keeps the tests that pin its length.
- 2026-12-09T19:20:00Z — wire member `cycleLength` over `period`: same shape, errors and paths as `phase`, and `period` already means the coincidence period in results.
- 2026-12-09T19:20:00Z — the exceptions to "byte for byte" were found by reading the unsupported-version builder: the supported list is in the error text, so four live fixtures and seven test files name 0.8 or the list; they are listed in the proposal.
- 2026-12-09T20:30:00Z — `LimitName` was never a place for wire limits: the wire limit names are strings built in `messages.rs`, so `pulses` needs a constant and a constructor, not an enum variant.
- 2026-12-09T20:30:00Z — checked on the shipped `phase` that a coordinate anchor's bar limits are step 6 (after `cycleLength`, before later fields) and a frame anchor's are derived; the pulse order copies that and four competing-error cases pin it.
- 2026-12-09T20:30:00Z — the compatibility inventory now comes from searching the repository (27 Rust files mention the list, the latest version or a `"0.8"` request, plus four fixture generators); it is stated as a starting point that the compiler and one workspace test run complete.
- 2026-12-09T21:00:00Z — the shipped build orders names (root, then nested), then shapes, then values, and `changes` is parsed in step 5; I checked 16 competing-error probes on `phase`, `unphase` and `window` and the proposal's order copies them. For the pair no shipped operation has (a window next to a cycle length) the order is decided: `window`, `cycleLength`, `anchor` in steps 4 to 6, which flips the earlier PV11/PV12 expectation (a window fault now beats a coordinate-anchor bar fault).
- 2026-12-09T21:00:00Z — corrected `docs/wire-reference.md` (steps 6 and 7 for the anchor of `phase`, `unphase`, `coincidence`) in the working tree because it is a documentation error in the shipped contract text; left uncommitted for the owner.

## Open questions
<!-- example: 2026-05-29T10:14:32Z — confirm the retention window with compliance before the next stage hardens the schema -->
- 2026-12-09T19:20:00Z — field path of an unrepresentable count or pulse is proposed as `window` for both (A2-D6); the alternative is a per-pulse path.
- 2026-12-09T19:20:00Z — the fixture estimate is now about 40 KB of 54,689 spare and still unmeasured; the B5 first try also exceeded its estimate, so a 45 KB stop rule is written into the proposal.
- 2026-12-09T19:20:00Z — the cycle-index corner (about 10^28 by a rough bound) is estimated, not computed; the proposal says so and leaves the computation to Code Generation.
