# Risk and sequencing rationale: Tier 2 first increment

Design-only. A **Bolt** is one build pass over a piece of the work that ends in something that runs and is verified; the plan has two (`bolt-plan.md`): **B1** freezes the shipped 0.4 baseline, **B2** adds exact rational tempo as contract 0.5. **WSJF** (weighted shortest job first) ranks work by value, urgency and risk reduction over size; it is not used for the ordering, for the reason below.

## Why this order

**The order is mandated, not scored.** B1 must come first for three separate reasons:

1. **The owner's instruction** (Gate 2 and Gate 4): capture the baseline from the unchanged `448c679` source tree before any edit, even though the first increment changes the wire.
2. **The capture guard.** The capture test refuses to run unless `git diff --quiet HEAD -- crates` is clean and the four recorded `src` trees match (`compat_0_4.rs:641` is the precedent); B2 is the first work that changes those trees. The pinned commit would allow a later capture from a clean checkout, so the code alone does not force the order; the instruction and the guard's design do.
3. **The evidence B2 needs.** Every claim "old answers are intact" is a comparison with something captured; B2's replays compare the 0.5 build with the 0.4 record.

B2 depends on B1 and on nothing else; it is the smallest wire change that has a visible gain (exact tempos such as 400/3), chosen at Gate 4 over pre-roll, maps and the exact crate. There is no value-first or risk-first choice left to make inside two serial Bolts, so no scoring model is applied. The sequence respects the dependency DAG of Units Generation (U1 depends on U0 only); there is no deviation from topological order.

## Risks and how the plan answers them

| # | Risk | Likelihood | Effect | Answer in the plan |
|---|---|---|---|---|
| R1 | The test-data cap: the 0.4 record plus U1's fixtures exceed 2,000,000 bytes (the proposed option is projected about 63,000 bytes under, and could be 20,000 to 100,000) | medium | B2 cannot add its fixtures | the size is **measured** at B1 before anything is committed, with a reserve for B2's upper estimate (105,000 bytes), the 200-case fallback across all five operations, and the owner's decision before the cap is touched (implementation plan §3 step 0.5 and §8); the cap stays 2,000,000 |
| R2 | A probe or an assertion is missed when `0.5` becomes a supported version | medium | a test silently stops testing, or fails late | the exceptions inventory (implementation plan §7) is mechanical, found in the data by code, with a definition of done: a search finds only the new positive tests |
| R3 | The gate admits a ratio at `0.1` to `0.4`, or refuses one at `0.5` | low | a compatibility break or a missing feature | one gate method read in one function for both paths; tests at every version on decoded and typed requests |
| R4 | The magnitude claim is wrong for some output component | low | `unrepresentable-value` on a legal grid request | a derived conservative bound for every required output component (§5) plus the independent model's corner fixtures; a violation stops the plan |
| R5 | Non-grid operations return `unrepresentable-value` for requests the owner expects to succeed | medium (by design) | surprise | stated separately (§6): the two rules are unchanged; no general factor is claimed for the thresholds; B2 derives each operation's threshold with the independent model and pins the largest success and smallest refusal per operation |
| R6 | The wider tempo range exposes untested behaviour at the extremes | low | a wrong answer at 1/9,999,999 or 999,999,999,999 | both extremes are fixtures on the grid and one non-grid operation, derived by the independent model |
| R7 | Direct callers of `parse_tempo` and `Limits` (for example `crates/timetravel-engine/tests/timeline.rs`) break when they gain a version or two limit fields | high (certain) | a mechanical edit | listed as part of step 1.2; no behaviour change |
| R8 | The baseline capture is run on a changed tree or twice | low | the baseline is wrong | the capture refuses on any other tree and refuses to overwrite |
| R9 | The machine sleeps or a run hangs (accepted lessons from earlier Bolts) | medium | lost or misleading measurements | `caffeinate`, power plugged in, a time limit on every long run, commit attribution beside every figure |
| R10 | The independent model and the engine share a mistaken reading of the grammar | low | a wrong spec passes | the model is derived from the contract text, in Python and in Rust, and the decimal-equivalence property ties the new grammar to the existing one |

**Standing instruction carried here:** keep correctness and performance apart, keep native and Node/WebAssembly measurements separate, and attribute each check to the commit it ran on. The plan keeps the measurements outside the gates (§9).
