# Tier 2 roadmap and first-increment recommendation (Gate 4)

Design-only. This is the document the owner asked for at Gate 4: the dependencies among the four roadmap items, a comparison of build orders, and one recommended, independently shippable first increment. It adds to the three standard Units Generation artifacts (`unit-of-work.md`, `unit-of-work-dependency.md`, `unit-of-work-story-map.md`); it does not replace them. The sequencing and the detailed plan of the selected increment belong to Delivery Planning (Gate 6), and its contract to Contract Design (Gate 5). Nothing is built, and no production code, test or fixture changes here.

Sources: `docs/proposals/substrate-review.md` (§3 "Tier 2: structure of time", lines 359 to 366; D6, D9, D12; §7 lines 995 to 1017; the dated Tier 1 closeout record at its top, which governs where it differs from the original text), the current code at `448c679`, and the approved requirements and domain design of this intent.

## 1. Baseline

| Item | Value |
|---|---|
| Shipped 0.4 baseline (code) | `448c679fcade267248aaba2f42d920321aed285f`, which is also `origin/main` |
| Current local `main` | `90030ec8aa1c6f6f6b8aa9334354d4a313bad62c`, **not pushed** |
| What `90030ec` changes | One file, `docs/proposals/substrate-review.md` (the Tier 1 closeout record). The four recorded `src` tree hashes are identical at `448c679` and `90030ec` |
| Baseline capture, first step of any code unit | Captured from the **unchanged `448c679` source tree before edits**; the pinned commit stays available if a clean checkout is needed |

Where the original roadmap and a later decision disagree, the later decision governs:

| Original roadmap text | Later decision | Governs |
|---|---|---|
| §7 step 5: "Alongside: the exact crate. Extract it, then move the viewer onto count, locate and resolve." (line 1016) | The Tier 1 closeout record at the top of the same file lists the viewer and exact-crate move as deferred by owner decision | The deferral. The crate is a Tier 2 item with its own sequencing decision; viewer adoption is separate |
| D12: "extract it after 0.2" | 0.2 to 0.4 have shipped without it | The Tier 2 decision of this intent (U5, U6), no longer "after 0.2" |
| Tier 2 table, maps: "`Timeline` becomes a list of segments" (line 363) | ADR-003 of this intent: a list of timelines behind a lookup that must be built first | ADR-003. It keeps the same end state but states the seam the code actually lacks |
| §7 step 6: "rational tempo, then pre-roll, then tempo and meter maps" (line 1017) | none | The roadmap order is one of the options compared in §5; this document does not treat it as settled |
| ADR-004 of the approved domain design: the type move is a "pure refactor", and `scripts/check.sh` names `exact.rs` | This stage's review of the code (`exact.rs:728`, `:902`, `:25`; `check.sh:530`) | The code. The move is a restructure because `Num` names `SplitTime` and `SplitTime` uses private parts, and `check.sh` names `exact_wide.rs` once and never `exact.rs`. ADR-004 is not edited (it was approved at Gate 3); this table is the correction |

## 2. The four roadmap items and what depends on what

| Roadmap item | Units | Changes the wire? | Changes what | Size (roadmap) |
|---|---|---|---|---|
| 1. Exact rational tempo | U1 | **yes**, a second tempo spelling | `TempoValue`, the decoder, the version list and messages, the recorded-lookup key. **No result type, no frame-domain type, no exact-arithmetic code** | S–M |
| 2. Pre-roll and negative positions | U2 | **yes** | the frame domain (`FramePosition`, `SplitTime`), `BarLayout`, five operation blocks, request and result types | M–L |
| 3. Tempo and meter maps | U3, then U4 | U3 no; **U4 yes** | five blocks read the built `Timeline` directly; `unavailableSpans`, `bars`, `spans` and phase change meaning across a change | L |
| 4. Public exact crate | U5, then U6 | **no** (Rust only) | `exact.rs` and `exact_wide.rs`, the package layout and `scripts/check.sh` | S–M |

**Hard dependencies** (the code or the guard forces them):

- Every code unit needs the frozen 0.4 baseline (U0) first. The capture guard refuses once a recorded source tree changes, and a Rust-only unit changes those trees too.
- Maps need a bar-start and length lookup to exist. There is none today.
- U1, U2 and U4 are each a wire change, so their version numbers are strictly linear when released; they also share one set of unknown-field lists, the messages, `MATRIX_TEST_COUNT` and one test-data cap (a script constant the owner could change), so building them in parallel would conflict. They are built one after another. The code does not fix which first.
- U6 changes the text of the registered verification command (`scripts/check.sh` names `exact_wide.rs` once, the package lists, the `force-wide` feature and the num-bigint tree checks). It does not name `exact.rs`.

**Helpful refactors, not required:**

- **The timeline lookup (U3)** is unavoidable *inside* maps, but shipping it alone first, with no wire change, lets the frozen records prove it changed nothing before any segment exists.
- **The restructure of `exact.rs` (U5)** is required only for the no-timeline-vocabulary crate boundary (ADR-004 option A). It is not a file move: `Num` stays but names `SplitTime` (`exact.rs:728`, `:902`), and `SplitTime` uses the private `wide` module, so the seam between them has to be designed. If the crate takes all of `exact.rs`, U5 is not needed.
- **Rational tempo before maps**: a segment carries a tempo, so the spelling is fixed once.
- **Pre-roll before maps**: a segment start can be signed from the start instead of widened later.
- **Pre-roll before the crate**: the public sign domain is published once.

The dependency graph and the full table are in `unit-of-work-dependency.md`.

## 3. Pre-roll: bar numbering is not the same thing as signed elapsed time

Two separate axes are bundled under "pre-roll". Mixing them hides what each option costs.

- **Elapsed time axis:** may a frame, a second or a remainder be negative? Where is frame 0?
- **Bar numbering axis:** which bars exist, and what are they called?

All examples use 120 quarter-note BPM, 4/4, 48 kHz: a quarter note is 24,000 frames and a bar is 96,000 frames.

| | **P1: signed time only** | **P2: signed time plus bar 0 and negative bars** | **P3: anacrusis (a moved origin)** |
|---|---|---|---|
| Idea | Frames, seconds and remainders may be negative. Bar numbers stay at 1 and up | The time axis is signed, and bars before bar 1 exist with the same length: bar 0, bar −1, … | A request names a pickup length `a`. Frame 0 is the start of the pickup; bar 1 beat 1 is at frame `a` |
| **Where frame 0 is** | the start of bar 1 beat 1, as today | the start of bar 1 beat 1, as today | **the start of the pickup**, not bar 1 |
| Bar 1 beat 1 is at | frame 0 | frame 0 | frame `a` (24,000 for a one-quarter pickup) |
| Bar 2 beat 1 is at | frame 96,000 | frame 96,000 | frame `a + 96,000` (120,000) |
| Bar 0 | does not exist | exists: frames [−96,000, 0); its fourth beat starts at −24,000 | exists as a short bar: frames [0, `a`) |
| **Do existing bar-1 coordinates keep their exact frame values?** | **Yes** | **Yes** | **Yes for a request that omits the new field** (it answers as today); **no for a request that sets it**, because every bar-1 and later frame moves by `a` |
| A beat before the origin | frame −24,000 exactly, **with no musical coordinate** | frame −24,000, coordinate bar 0, fourth beat | not representable (nothing is before frame 0) |
| Can a grid tick before frame 0 exist? | **No.** There are no bars before bar 1, so a window crossing zero yields only ticks from frame 0 on | Yes: a window that crosses zero enumerates both sides | n/a (no negative frames) |
| What it can answer | conversions only: `reexpress` a negative time at other rates, `offset` to a time before bar 1 (a signed `locate` residual already ships in 0.3) | conversions, coordinates and ticks on both sides of frame 0 | a pickup bar and the same bars as today, shifted |
| `before-origin` | disappears for offsets to a time before bar 1, but the answer has no coordinate | disappears for offsets to a negative time | stays, with frame 0 now the start of the pickup |

**Engine types that must change**

| Type or function | Today | P1 | P2 | P3 |
|---|---|---|---|---|
| `FramePosition::from_fraction` (`exact.rs:364`) | refuses a negative (`ExactError::Negative`) | accepts | accepts | unchanged |
| `SplitTime::new` / `from_fraction` (`exact.rs:459`, `:481`) | refuses a negative | accepts | accepts | unchanged |
| `Num::to_split_time`, `Num::floor_u64` / `ceil_u64` (`exact.rs:902`, `:916`, `:944`) | a negative becomes 0 or an error | new rule needed | new rule needed (bar readers become signed) | unchanged |
| `BarLayout::locate` (`exact.rs:1267`) | refuses a negative time | returns "before bar 1" | returns a negative bar | returns bar 0 for [0, `a`) |
| `BarLayout::time_of(bar: u64, …)` (`exact.rs:1251`) and `Location.bar() -> u64` (`:1165`) | bar must be ≥ 1 (`(b − 1) × B`) | unchanged | `bar` becomes signed | the start becomes `a + (b − 1) × B`; bar 0 allowed |
| `ItemFault::BeforeOrigin` (`timing.rs:107`, raised at `:518`, `:535`; `cycle.rs:166`, `:180`) | raised | no longer raised for a time, still for a coordinate | no longer raised | unchanged |
| `map_exact_error` (`api.rs:479`): `Negative` maps to `engine-failure` | yes | the arm goes away | the arm goes away | unchanged |
| `OriginModel` (ADR-002) | implicit (frame 0, bar 1) | not needed | explicit (first bar number) | explicit (origin and pickup) |
| Half-tie rule for negative exact halves | `nearest` sends an exact half to the greater value: −1/2 → 0, −3/2 → −1 (untested for negatives today) | must be pinned | must be pinned | not needed |

**Wire types that must change**

| Type (request / result) | Today | P1 | P2 | P3 |
|---|---|---|---|---|
| `ExactText` (unsigned canonical text, `request.rs:220`) used by `TimeInput::Frame.frame` and `WindowSpec.first_frame` / `end_frame_exclusive` (`request.rs:417`, `:534`) | non-negative only | a signed form is needed | a signed form is needed | unchanged |
| `TimeInput::Seconds(FractionInput)` (`request.rs:417`) | unsigned numerator | signed | signed | unchanged |
| `CoordinateInput.bar`, `GridRequest.start_bar: WholeNumber` (`request.rs:47`, `:337`) | `positive-whole-number` rule | unchanged | the rule changes to allow 0 and negatives | the rule allows 0 |
| `MusicalCoordinate.bar`, `Range.start_bar`, `Bar.bar: u64` (`result.rs:66`, `:86`, `:116`) | `u64` | unchanged | signed | unchanged (0 allowed) |
| `Position.coordinate` (`result.rs:135`) is required | always present | **optional** for a time before bar 1, or such results are refused | present | present |
| Result `frame: String` fields (`FramePosition`, `BoundaryPoint`, `Range`, `WindowBounds`) | strings, no sign written for non-negative | may carry `-` (roadmap F6 says the approved text already allows signed values) | may carry `-` | unchanged |
| `BAR_NUMBER` limit (`limits.rs:72`, 1,010,000) | upper bound on bar | unchanged | becomes a range, ±1,010,000 or another figure | unchanged |
| A request field for the pickup or origin | none | none | none | **new field** |

**Negative fractional-frame example (P1 and P2).** One seventh of a quarter note before bar 1 beat 1 is −24,000/7 frames, that is −3,428 4/7. Written as floor plus remainder in [0, 1): frame −3,429, remainder 3/7. The nearest frame is −3,429 (the remainder is below 1/2).

**Half-tie example.** At 48 kHz, −1/96,000 second is exactly −1/2 frame: floor −1, remainder 1/2. The engine's `nearest` sends an exact half to the greater value, giving **0**. The viewer's display rounding is half away from zero, which gives **−1**. A rule must be pinned before a negative half can be returned (Gate 5, only if pre-roll is selected).

The relationship to bar numbering is the point: **P1 is the smallest change in types but cannot place a grid tick before frame 0, because no bar exists there. P2 gives ticks and coordinates but changes every `bar` field. P3 needs no negative frame at all but changes frame values for a request that opts in.** None is chosen here.

**The other reading of "anacrusis" (P3b).** FR3.1 also allows a pickup *before* bar 1 with bar 1 still at frame 0. Then frame 0 is the start of bar 1 beat 1, the pickup occupies frames [−`a`, 0), and existing bar-1 coordinates keep their exact frame values. It is P2 with a truncated bar 0: it needs everything P1 needs (signed frames), the signed `bar` fields of P2 for bar 0 and a new field for the pickup length. It is distinct from P3 (moved origin) and is listed so that "anacrusis" is not read as one option.

## 4. Rational tempo, and the spelling options for Gate 5

**Why it matters.** A decimal tempo has at most 6 digits before and 6 after the point, as supplied. 400/3 quarter-note BPM has no finite decimal. At 48 kHz it is exactly 21,600 frames per quarter note (86,400 per 4/4 bar). The nearest decimal, 133.333333, gives 21,600.000054 frames per quarter note, a drift of about 218 frames by bar 1,010,000 in 4/4 (4 quarter notes × 1,009,999 bars × 0.000054).

**What the code shows about its size.** The tempo text is parsed in one function (`parse_tempo`, `timeline.rs:272`, called once at `api.rs:677`) and results never echo it. Today `"400/3"` returns `invalid-field`, rule `tempo-text`, on `tempo.value`. The tempo text as written is also read by the encoder, the recorded-lookup key (`timetravel-contract/src/recorded.rs`), the error messages and the viewer's settings.

**The two spelling shapes (details at Gate 5).**

| | `"400/3"` inside `tempo.value` | a `ratio` member of `tempo` (`{"numerator": "400", "denominator": "3"}`) |
|---|---|---|
| New field? | no; the same field gets a second grammar | yes, and exactly one of `value` and `ratio` |
| Effect on struct literals | none: `Tempo { value, note, dotted }` and `TypedTempo { value, note, dotted }` keep their shape (`settings.rs:317`, `fixtures.rs:616`, `decode.rs:766`, `api.rs:232`, and about twenty test, CLI-support, measure and example files still compile). The typed doc comment on `TypedTempo.value` (`api.rs:113`) states the grammar and would be amended | **a field is added to `Tempo` and to `TypedTempo`**, so every one of those places stops compiling, and Rust callers who build `TypedTempo` literals break (neither struct is `#[non_exhaustive]`). A one-time edit across about twenty files, or a different type shape such as a constructor |
| Fit with existing rules | the grammar per version must be gated (0.1 to 0.4 keep `tempo-text`) | reuses the canonical-decimal-string and unreduced-fraction rules (D10) and `FractionInput` |
| Recorded lookup | a different key than the decimal spelling of the same tempo (text as written) | a different key too |

**Written limits and the magnitude guarantee (indicative, to be re-derived at Gate 5).** Today the guarantee "no legal grid request reaches 2^127 − 1" rests on a largest frame address of about 6.2 × 10^22, reached at tempo 0.000001, a thirty-second note, meter 32/1, start bar 1,000,000 plus 10,000 bars and 1,000,000 Hz. With a rational tempo the slowest legal tempo is set by the denominator limit. Each extra digit allowed in the denominator multiplies that extreme by 10. At 12 digits it is about 6 × 10^28, still far below 2^127 − 1 (about 1.7 × 10^38). The guarantee would stop holding at roughly 21 digits **for the frame address alone**. Position numerators are further multiplied by divisions of up to 1,000,000, so the practical limit is about six digits lower, near 15 digits. This is arithmetic on the recorded figure, not a verified result; the independent reference model must confirm it, and the denominators of positions have to be checked too.

**Version and freeze note.** U0 freezes 0.4. Following the precedent of the earlier releases, whichever wire unit follows the first also freezes its predecessor's version, so the freeze rides with each wire unit, not a single one.

## 5. Build-order comparison and the recommendation

Candidates for the first increment. Each ships on its own; each starts with U0.

| | **A. Rational tempo (U0 + U1)** | **B. Pre-roll (U0 + U2)** | **C. Lookup, then maps (U0 + U3, then U4)** | **D. Exact crate (U0 + U5 + U6)** |
|---|---|---|---|---|
| Roadmap order | first | second | third | "alongside" in the original, deferred by the closeout |
| Caller-visible gain | exact tempos such as 400/3, no drift | negative times; with P2, ticks and coordinates before frame 0 | tempo and meter changes in one request | none (Rust only) |
| Wire change | **yes, small**: one tempo grammar, no result type | **yes, large**: signed fields; with P2 every `bar` field | U3 none; **U4 yes, large** | none |
| Code touched | `parse_tempo`, decoder, version list, messages, lookup key; the struct literals if a field is added | the frame domain, `BarLayout`, five blocks, request and result types | five blocks plus `EngineApi` and the decoder | `exact.rs` (including the `Num`/`SplitTime` seam), `exact_wide.rs`, package layout, `scripts/check.sh`; today `exact.rs` is documented as internal and would become public |
| Existing answers at risk | **none**: results never carry a tempo, no frame-domain code changes | before-origin behaviour, `nearest` on negatives, every bar field | `unavailableSpans`, `bars`, `spans`, phase, coincidence | none, but a large mechanical move |
| New choices it forces | the spelling; written limits per spelling | the model (P1, P2 or P3); the half-tie rule; signed fields | where a change may occur; a limit on changes; the cost bound for short windows | the public API; whether the viewer adopts it |
| Fixture and test-data cost | one new version; the new version's fixtures plus the 0.4 baseline (U0) | the largest new set (every operation, both sides of zero) | the largest (every operation, across a change) | none new; equivalence checks only |
| Reversibility | high (additive field, a version) | medium | low | medium (a package split) |
| What it leaves open | pre-roll model, maps, crate | tempo spelling, maps, crate | tempo spelling, pre-roll | tempo spelling, pre-roll, maps |
| Independence | needs only U0, **and room in the test-data cap** (see the note below) | needs only U0, and the same room | U4 needs U3, and the same room | U6 needs U5 (for the recommended boundary); no new fixtures |

**Recommendation: A, the rational tempo (U0 then U1), as the first increment.**

1. **Smallest wire change with a real gain.** It is the only wire unit that touches no result type and no frame-domain code, so every existing result, fixture and error stays untouched by construction. It closes a genuine exactness gap against the project rule that engine positions stay exact.
2. **It ships on its own.** It needs only U0 (the frozen baseline every code unit needs anyway). It uses `ExactFraction::new` as it is; it does not wait for the crate, the lookup or the origin model.
3. **It leaves everything else open.** Pre-roll (P1, P2 or P3), maps (where changes may occur) and the crate boundary are not constrained by it. It fixes the tempo shape once, which maps later embed in each segment.
4. **Its risks are bounded and checkable, and more numerous than first listed.** The couplings are: the `Tempo` and `TypedTempo` struct literals (about twenty files, public typed API), the viewer's settings literal, the recorded-lookup key, and the version-aware grammar gate (old versions must keep returning `tempo-text` for `"400/3"`). They are all known now, and the spelling that keeps the struct shape (a string in `value`) avoids the literal break entirely. The magnitude claim has an independent reference model to check against.

**Caveat on "independently shippable".** Every wire candidate (A, B, C) first needs the 0.4 record (U0) and then its own new fixtures inside one test-data cap, and the headroom is 374,371 bytes against a 0.3 record of 315,541 bytes. Whether A fits is a Gate 6 question (fit within the cap, or the owner changes the cap, which is a script constant). A is not weaker than B or C on this: it adds the fewest new fixtures, and only D adds none. But "ships on its own" is conditional on that Gate 6 decision for all of A, B and C.

**What it does not do:** it gives nothing for songs across tempo changes, count-ins or a standalone arithmetic crate. If those matter sooner, see below.

**Order afterwards (not a decision now, and not part of the recommendation).** The code shows no forced order among U2 and U4. §2 lists which helpful couplings would favour which order; sequencing beyond the first increment stays open until you decide it.

**What would justify a different first increment**

- **Pre-roll (B)** if a consumer needs count-ins or negative time before it needs exact tempos. It would also need the P1/P2/P3 decision first, which is the heavier choice.
- **The lookup (U3, then maps)** if song form across tempo or meter changes is the next consumer need. U3 can ship first with no wire risk and is replay-proven.
- **The crate (D)** if a second Rust consumer outside this workspace needs the arithmetic, or the viewer's second fraction type becomes a problem. Before the viewer adopts it, measure the viewer's WebAssembly size with and without it, the cold worker start (target 150 ms) and the warm round trip (25 ms), the time to first visible ticks (100 ms) and the frame rate (60 FPS); and run an equivalence corpus against the viewer's `i128` fraction. All of these are measurements, not merge gates, and browser behaviour stays unverified until run.
- **Not rational tempo** if the Gate 5 re-derivation of the magnitude bound requires limits that clash with the 6 + 6 digit decimal rules, or if the owner decides the exact tempo is not needed before maps.

## 6. Left open at Gate 4 and the decisions for the owner

**Decisions for you now**

1. **The first increment.** Options: A (recommended), B, C or D, as compared in §5. Example of the visible difference: under A, a request for 400/3 BPM gets exact 21,600-frame quarter notes; under C, the same song can change tempo at bar 9; under B, a count-in starts at frame −96,000.
2. **Whether U3 and U5 would be their own Rust-only releases or folded into U4 and U6 if those are ever selected.** This only becomes a question once U4 or U6 is chosen; it is not needed for the first increment and is listed so the option is not lost. A separate release lets the frozen records prove each step changed nothing.
3. **Confirm that wire versions are serialized.** Whichever of U1, U2 and U4 is selected first becomes the next minor version; the number is assigned at Gate 5, now known to be a wire change if A is selected.

**Still open, deliberately (per your instruction)**

- the tempo spelling (the `"400/3"` string or the `ratio` object, §4);
- the negative-position model and the half-tie rule (§3);
- integer-frame rounding for negative values;
- tempo and meter maps (where a change may occur, `unavailableSpans`, limits);
- the exact crate and its public API (defined in detail only if extraction is selected);
- viewer adoption of any of these.

**Carried forward to Gate 5:** the minor domain-design review notes (word the map segment start neutrally and exclude the sample rate from what a segment varies; a second alternative for ADR-005 and ADR-007 and a security line for ADR-001, ADR-003 and ADR-004; add NFR2, NFR3 and NFR4 to the domain-design traceability upstream IDs; the contract summary's limits table gains a `kind` column).

**At Gate 6 (projected fixture-data size):** 374,371 bytes of headroom against the 2,000,000-byte cap remain; the 0.3 record alone is 315,541 bytes. The plan will show the projected size of the 0.4 record and of the selected increment, and the options for fitting within or changing the cap.
