# B5 decision record: the public exact-arithmetic crate (U5, U6)

Status: **approved by the owner on 2026-12-09** (Plan Approval of the Code Generation plan for B5, revision 1). Approved scope: B5 is one delivery with separate U5 and U6 source commits; the ADR-004 exception below; decisions D2 to D8; the advisory review and any resulting source fixes before the candidate is frozen; `check.sh` and `check-recorded.sh` once each on the frozen SHA; the clean-delivery check on the exact squash commit; merge and push each approved separately; Tier 2 recorded as complete only after B5 reaches `origin/main`. This record was finalized after Step 5 of the plan (all five source commits and the documents exist) and is carried into `docs/checkpoints/b5-u5-u6-exact-crate.md`. Governing documents: `docs/proposals/substrate-review.md` (Tier 2 item 4), `261208-tier2-time-structure` (units U5 and U6, ADR-004, FR5).

## Exception to ADR-004: `SplitTime` and `FramePosition` move with the crate

**ADR-004** (Gate 3 of `261208-tier2-time-structure`, `inception/domain-design/decisions.md`) says: *if an exact crate is extracted, its boundary is the pure arithmetic; `BarLayout`, `Location`, `SplitTime` and the coprime-count helpers move to the engine's range side first, as their own step.* Alternative rejected there: extract all of `exact.rs`, because the public API would carry `BarLayout` and `Location`.

**What this record does instead (approved by the owner on 2026-12-09):**

| Item | ADR-004 | B5 |
|---|---|---|
| `BarLayout`, `Location` | stay in the engine | stay in the engine (new module `layout.rs`) |
| `coprime_count`, `coprime_count_by_primes`, `distinct_prime_factors` | stay in the engine | stay in the engine (new module `coprime.rs`) |
| `SplitTime` | moves to the engine | **moves with the crate**, support tier (`#[doc(hidden)]`, no promise) |
| `FramePosition` | with the arithmetic | with the crate, support tier |
| `Num`, `ExactFraction`, `ExactError`, `MAX_MAGNITUDE` | with the crate | with the crate; stable tier |

**Why.** The code at `1b32b28` (`crates/timetravel-engine/src/exact.rs`) shows that `SplitTime` is not timeline-shaped in the way ADR-004 assumed, and that it cannot be left behind cheaply:
- `Num::from_split_time` (line 739) and `Num::to_split_time` (line 912) name `SplitTime`, and `Num` stays.
- `SplitTime` uses the private wide module (`wide::split_product`, `wide::seconds`, `wide::scaled`, `wide::add_remainders`) and the private fields of `ExactFraction`; a type that stays in the engine cannot reach them across a crate boundary.
- Its vocabulary is arithmetic: a whole number plus a remainder in `[0, 1)`, with `seconds(divisor: u64)` and `scaled(numerator: u64, denominator: u64)`. It holds no tempo, meter, bar, span or sample-rate value (the sample rate arrives as a plain `u64`).
Keeping it in the engine would need a redesign of `Num`'s conversions and of the wide path's interface: a larger, riskier change than the extraction itself, in a delivery whose promise is "every answer unchanged".

**Consequences.** (+) No private field crosses the boundary; U5 is a pure move of the genuinely timeline-shaped items, and U6 a pure move of one self-contained module. (+) Timeline-specific logic (`BarLayout`, `Location`, coprime counting) stays in the engine. (−) The crate's public surface carries two frame-flavoured names (`FramePosition`, `SplitTime`); they are support tier, hidden from the docs, and may change in any commit, so no caller is promised them. (−) ADR-004's "pure refactor" claim was already corrected in the Tier 2 roadmap document (§1); this record corrects its type list. ADR-004 is not edited (approved at Gate 3).

**Alternatives rejected.** (a) Follow ADR-004 literally and redesign `Num`'s conversions so `SplitTime` can live in the engine: rejected for risk and size. (b) Extract everything including `BarLayout` and `Location`: rejected by ADR-004 for the same reason it gave (timeline vocabulary in the public API). (c) Do not extract: not rejected, but it leaves Tier 2 item 4 open and the viewer's second fraction type unaddressed.

## Other decisions of B5 (all approved 2026-12-09)

| ID | Decision |
|---|---|
| D2 | `timetravel_engine::exact` is removed with no re-export; the engine's tests and `timetravel-measure` import `timetravel_exact`; migration note in `docs/api.md`. |
| D3 | Crate `timetravel-exact`, `publish = false`, workspace version. |
| D4 | The engine's `force-wide` feature forwards to the crate's. |
| D5 | The 0.7 baseline is size S, measured, stop rule 100,000 bytes, cap unchanged. |
| D6 | The Tier 2 closeout is a separate docs-only record, written only after B5 has reached `origin/main`; it needs its own merge and push approval. Until then Tier 2 is not recorded as complete. |
| D7 | The advisory review and every source fix it causes precede the freeze; `check.sh` and `check-recorded.sh` run once each on the frozen SHA; the clean-delivery check runs on the exact squash commit; merge and push are approved separately. |
| D8 | One downstream example file serves as example, doctest and the program of a temporary standalone package with `timetravel-exact` as its only direct dependency. |

## `Num` failure conditions are documented apart from the size bound

The plan's "Failure conditions" tables (operation faults versus the reduced-result size bound; which `Num` operations can fail before `to_fraction`: `divided_by` (`DivisionByZero`), `gcd` and `lcm` (`Negative`, then `DivisionByZero`); `plus`, `minus`, `times`, `negated`, `floor`, `ceil` return a `Result` but no input makes them fail in this version) become crate documentation and `docs/api.md`, and `tests/failure_conditions.rs` pins every row.
