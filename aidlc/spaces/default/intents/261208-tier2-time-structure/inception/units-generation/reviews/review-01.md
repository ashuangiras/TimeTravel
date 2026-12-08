## Review

**Verdict:** READY
**Reviewer:** aidlc-architecture-reviewer-agent
**Date:** 2026-12-08T13:40:17Z
**Iteration:** 1
**Verdict Dictated:** no

### Findings

| ID | Severity | Location | Finding | Required action | Status |
|---|---|---|---|---|---|
| R-01 | Minor | aidlc/spaces/default/intents/261208-tier2-time-structure/inception/units-generation/tier2-roadmap-and-first-increment.md > §3 "Engine types that must change" (P2 and P3 columns) | The owner asked which engine types change for each pre-roll option. The table names only `BarLayout::time_of`, `locate` and `Location.bar() -> u64` as the bar-reading sites. The code has more sites that take a `u64` bar and refuse bar 0: `BarLayout::span_count_of` and `locate_span_count` (`exact.rs` after line 1290), `bars_before = bar.checked_sub(1)` in `count.rs:79` and `operations.rs:297-300`, `RangeError::ZeroBar` with `bars_to_frames(u128, ...)` in `range.rs:192` and `:237`, the `location.bar() > max_bar` upper-bound checks at `timing.rs:514-516` and `cycle.rs:170`, and the viewer's `tiles.rs:340`. A reader sizing P2 or P3 (bar 0 or negative bars) from this table sees a smaller change than the code needs. | Add the missing bar-reading sites to the P2 and P3 columns, or add one row saying that every `checked_sub(1)` bar reader and the `max_bar` check become signed or gain a lower bound. Keep the viewer sites marked out of scope. | New |
| R-02 | Minor | aidlc/spaces/default/intents/261208-tier2-time-structure/inception/domain-design/decisions.md > ADR-004 versus unit-of-work.md > U5 and unit-of-work-dependency.md > row 3 and row 8 | The unit artifacts correct two claims in the approved ADR-004 without saying so. ADR-004 says the type move is "a pure refactor" and that `check.sh` "also names `exact.rs`". The units say U5 is not a pure move (`Num::from_split_time` at `exact.rs:728` and `Num::to_split_time` at `:902` name `SplitTime`, which uses the private `wide` module). They also say `check.sh` does not name `exact.rs`. I confirmed the units are right: `scripts/check.sh` names only `exact_wide.rs`, at line 530. The ADR's `check.sh` line numbers (431, 468, 572 to 583) also differ from the ones the units cite. A developer who reads both gets two answers. | Record the correction explicitly, for example as a note carried to Gate 5 or an erratum on ADR-004, so the unit artifacts and the ADR do not contradict each other. | New |
| R-03 | Minor | aidlc/spaces/default/intents/261208-tier2-time-structure/inception/units-generation/traceability.json > upstream_ids and coverage | The upstream IDs list only FR1.1 to FR7.1 and omit NFR1 to NFR7 from the requirements. NFR3 (compatibility, which is U0's purpose) and NFR2 (bound discipline, which is U1 and U4's limits) bear directly on these units. The project already carries a rule to add NFR2, NFR3 and NFR4 to the domain-design traceability for this same reason. FR1.1 to FR1.3 and FR1.5 are marked `Deferred`, although the Gate 4 document in this same stage delivers them. A reader of the file sees them as unmet. | Add NFR1 to NFR7 to `upstream_ids` and `coverage`, each with a target or an N/A reason. Mark the four Gate 4 rows `OK` with the document as the target, or say in the target that they are delivered in this stage. | New |
| R-04 | Minor | aidlc/spaces/default/intents/261208-tier2-time-structure/inception/units-generation/tier2-roadmap-and-first-increment.md > §5 comparison table row "Fixture and test-data cost" and recommendation point 2 | The recommended first increment is U0 plus U1. U0's 0.4 record would use most of the 374,371 bytes of headroom (the 0.3 record alone is 315,541; I confirmed both figures against `check.sh`'s counting rule, which gives 1,625,629 bytes now). U1's own 0.5 fixtures then add to that. The cell for A reads "one new version" and does not say this. "Independently shippable" depends on the cap being met or changed, which is the owner's Gate 6 decision (§6). | Say in the A column and in point 2 that A's shippability depends on the Gate 6 cap decision, and give the headroom arithmetic as an estimate. The cost is the same for B, C and D, so also say that U0's cost does not separate the candidates. | New |
| R-05 | Minor | aidlc/spaces/default/intents/261208-tier2-time-structure/inception/units-generation/tier2-roadmap-and-first-increment.md > §5 "Order afterwards" and §6 decision 2; unit-of-work-dependency.md > "Parallel development opportunities" | The owner asked for exact-crate and maps sequencing to stay open and for one recommendation, the first increment. Two places go further. "Order afterwards" says the helpful couplings "favour pre-roll before maps". §6 decision 2 recommends U3 and U5 as separate releases, and the unit split already builds that in. Both are labelled as recommendations or not a decision, so nothing is silently settled. They are still unrequested steer on the sequencing the owner wanted open. | Either drop both leans, or mark them explicitly as optional inputs to Gate 6 and say that folding U3 into U4 and U5 into U6 stays a valid variant. The unit artifacts themselves are topology-only; no change is needed there. | New |
| R-06 | Minor | aidlc/spaces/default/intents/261208-tier2-time-structure/inception/units-generation/unit-of-work-dependency.md > row 8 and row 9; tier2-roadmap-and-first-increment.md > §2 "Hard dependencies" | Three wording and consistency points. (1) Row 8 says a unit "changes the registered verification command, so its text changes". The registered command is `bash scripts/check.sh`, and the project rule keeps its invocation unchanged. What changes is the script's contents. (2) Row 8 lists U5 and U6 as hard, while §2 lists only U6 and the same row says U5 touches the script only if `exact_wide.rs` moves. (3) Row 9 says "The viewer itself does not change in this plan", yet it names `viewer-core/src/settings.rs:317` as a `Tempo` literal. Under the `ratio`-member option that literal fails to compile, so viewer-core source gets a mechanical edit, and U1's "Touches" does not list it. | Reword (1) to "the contents of `scripts/check.sh`, whose invocation stays the same". Align (2) between the two documents. For (3), say that a new `Tempo` field forces a mechanical edit in viewer-core (no behaviour change), and add it to U1's "Touches" under that spelling. | New |
| R-07 | Minor | aidlc/spaces/default/intents/261208-tier2-time-structure/inception/units-generation/unit-of-work.md > U1 "Touches" | The text cites `parse_tempo` at "`timeline.rs:246` and `:272`". Line 272 is `parse_tempo`; line 246 is the private helper `split_tempo`. The roadmap document cites `:272` correctly. | Name `split_tempo` at line 246 as the helper, or cite only line 272. | New |

### Notes

**Verdict basis.** There are no Critical findings and no Major findings. Six Minor items remain, and the artifacts are implementable as written.

**Citations.** I checked these against the code at 448c679; the crates tree is unchanged at HEAD 90030ec (`git diff` over `crates` is empty).
- Engine, `exact.rs`: 364, 459, 481, 728, 902, 916, 944, 1165, 1251, 1267.
- Engine, other files: `timing.rs` 107, 518, 535, 284, 495, 497; `cycle.rs` 166, 180, 193, 249; `coincidence.rs` 218; `operations.rs` 302; `generator.rs` 463; `api.rs` 113, 232, 479, 677.
- Contract and viewer-core: `request.rs` 47, 220, 337, 417, 534; `result.rs` 66, 86, 116, 135; `limits.rs` 72; `settings.rs` 317; `fixtures.rs` 616; `decode.rs` 766; `estimate.rs` 146.
- Test guard and script: the `git diff --quiet HEAD -- crates` guard at `compat_0_3.rs:471` and `compat_0_4.rs:641`, with the doc comment at `compat_0_3.rs:469`; the `check.sh` lines 414 to 427, 463, 469, 514, 530, 635 and 682.
- Type claims: neither `Tempo` nor `TypedTempo` is `#[non_exhaustive]`; about twenty files build a `Tempo {` or `TypedTempo {` literal; `exact.rs` is documented as Internal.
- Rounding and negatives: `nearest` sends an exact half to the later value; the constructors refuse a negative; `Num::floor_u64` and `ceil_u64` turn a negative into 0; `locate` refuses a negative; and `offset` and `phase` raise `BeforeOrigin` at the cited lines.
- Tier 2 text: the substrate-review Tier 2 table (lines 359 to 366), D12 and the §7 build order match the quotes.

**Arithmetic.**
- At 120 BPM, 4/4 and 48 kHz: a quarter note is 24,000 frames and a bar is 96,000. P3 puts bar 2 at 24,000 + 96,000 = 120,000.
- 400/3 BPM gives 21,600 frames per quarter note. The decimal 133.333333 gives 21,600.000054, and 4 × 1,009,999 × 0.000054 ≈ 218.
- −24,000/7 frames is −3,428 4/7: floor −3,429, remainder 3/7, nearest −3,429.
- −1/96,000 s at 48 kHz is −1/2 frame: floor −1, remainder 1/2, the engine's `nearest` gives 0 and the viewer's display rounding gives −1.
- Magnitude: 6.2 × 10^22 × 10^6 ≈ 6 × 10^28 at 12 digits, and 21 or 22 digits to reach 2^127 − 1 ≈ 1.7 × 10^38.
- Test data: 1,625,629 bytes counted with `check.sh`'s own rule, giving 374,371 headroom; the 0.3 record is 315,541 bytes.

**DAG.** The edges are U1, U2, U3 and U5 each on U0, U4 on U3, and U6 on U5. This is acyclic, with direct edges only. The yaml block, the mermaid graph and the text fallback agree. The unit table, the story map (31 requirements, the same set as `traceability.json`) and the traceability targets agree. The story-map rows that name more Units than the traceability target (FR2.4, FR3.5, FR4.3, FR5.1, FR6.5) are explained in the story map.

**Gate 4 instructions.**
- (1) Frame 0, bar-1 stability, and the engine and wire types are shown per option, with P3b separate.
- (2) Three alternatives (B, C, D) are compared with A.
- (3) Hard and helpful couplings are split with code evidence. The lookup is hard in existence and helpful as its own release. The crate edge is hard only for ADR-004 option A.
- (4) One increment is recommended, and only in the separate document.
- (5) Tempo spelling, negative-position model, rounding, maps and crate sequencing are open. The Tier 1 closeout in `docs/proposals/substrate-review.md` is untouched.
- (6) The unit artifacts name no implementation order; "The code does not fix which comes first" appears wherever order comes up.

**Validation tools.** The stage definition names none that I was given; I ran no engine tool. I used `git diff`, `grep` and `wc` for the checks above. I ran no tests, and none are relevant to a design-only intent.
