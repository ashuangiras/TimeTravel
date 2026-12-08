# Requirements: TimeTravel Tier 2, "Structure of time" (discovery and contract design)

**Intent:** `tier2-time-structure` (plan `tier2-discovery-contract`, design-only). **Stage:** Requirements Analysis, depth Standard. **Status:** draft for the Gate 2 approval of this record.

This stage states what the Tier 2 design must deliver and what it must respect. It decides none of the open design questions (tempo spelling, negative-position semantics, rounding, maps, exact-crate sequencing); those are listed as open questions and are put to the owner with options, examples and a recommendation at the later gates. No production code, test or fixture is changed by this intent.

## Sources

- **[desc]** Initial description: "Start discovery and contract design for TimeTravel Tier 2 (structure of time): exact rational tempo, pre-roll and negative positions, tempo and meter maps, public exact-arithmetic crate. Use docs/proposals/substrate-review.md as the roadmap. Bring a scoped proposal and one implementation plan for the first increment; stop for approval before editing production code, tests or fixtures."
- **[brief]** The owner's messages of 2026-12-08 (the discovery brief, the plan edit to six stages and the Gate 1 approval): the four roadmap items and what to compare for each; the compatibility and evidence rules; "keep the Tier 1 closeout intact"; the exclusion list; the Gate 1 clarification on written-input bounds versus reduced-output bounds.
- **[roadmap]** `docs/proposals/substrate-review.md`: the accepted Tier 1 closeout (decision record, 2026-12-08), section 3 "Tier 2: structure of time", D6, D9, D12, section 7 and section 5.0.
- **[scan]** The focused code review of this intent, `inception/reverse-engineering/developer-scan.md`, and the published code knowledge base in `aidlc/spaces/default/codekb/TimeTravel/` (nine files; `kind: partial`).
- **[0.4]** The shipped baseline: contract 0.4 at commit `448c679fcade267248aaba2f42d920321aed285f`. Commit `90030ec8aa1c6f6f6b8aa9334354d4a313bad62c` (the Tier 1 closeout record in `docs/proposals/substrate-review.md`) is a documentation-only commit on top of it; the four `src` trees that guard the frozen records (contract, engine, CLI, bridge) are identical at both.
- **[memory]** `aidlc/spaces/default/memory/{org,team,project}.md`, in particular the project rule "ALWAYS preserve exact musical positions and elapsed times in the engine and across its public interfaces" and the testing posture (engine and contract tests first; 80% engine line coverage; one local check command).

## Intent analysis

**Goal.** Decide, with evidence, how TimeTravel's single constant-tempo, constant-meter, non-negative timeline becomes a timeline with *structure*: tempo that can be written exactly, positions before bar 1, tempo and meter that change between bars, and exact arithmetic that other Rust code can share. The owner wants (1) a scoped Tier 2 roadmap with dependencies and a recommended order, (2) one concrete implementation and verification plan for a first increment that can ship on its own, and (3) a short list of decisions that need the owner's judgement.

**Type and scope.** A design-only intent on a shipped brownfield Rust workspace (five crates in scope; Rust 1.93, edition 2024). Complexity: standard. The work touches the contract (decoder, check order, vocabulary, limits), the engine (timeline, range, generator, operations), the compatibility records and the local check script, and possibly the build layout (an extracted crate). The viewer, MIDI ticks, tempo ramps, sample-rate maps, multi-timeline alignment, pulse trains and playback are outside this handoff.

**What is already known.** Tier 1 is complete and accepted (the 0.2 to 0.4 operations, verified on library, CLI and compiled Wasm). Every request has one tempo, one meter, one sample rate and its own bar 1 at frame 0 [scan B]. The 2^127 − 1 bound applies to reduced required outputs and the same bound is applied to each exact integer *as written* in a request (see the bounds table below). Frozen records exist for 0.1, 0.2 and 0.3; there is no frozen 0.4 record yet [scan C-6].

## The bounds that already exist (verified for the Gate 1 clarification)

The owner asked that bounds on **written input components** be kept apart from bounds on **reduced outputs**, and that each be verified against the contract and the code before any limit is proposed for rational tempo or signed positions. Verified against `crates/timetravel-contract/src/limits.rs`, `crates/timetravel-contract/src/request.rs`, `crates/timetravel-engine/src/{api,exact,input}.rs` and the contract summary ("Magnitude", "Limits, in one place"), as read in the scan:

| # | Kind | Bound | What it is judged on | Where | Refused with |
|---|------|-------|----------------------|-------|--------------|
| W1 | Written | 1,048,576 bytes; 64 nesting levels | the encoded document (never a typed request) | `limits.rs` `REQUEST_BYTES`, `JSON_NESTING_DEPTH` | `limit-exceeded` |
| W2 | Written | tempo text: at most 6 digits before and 6 after the point | the digits **as supplied** (leading zeros count; `0000000120` is refused), not the value | `limits.rs` `TEMPO_WHOLE_DIGITS`, `TEMPO_DECIMAL_DIGITS` | `limit-exceeded` (`tempo-whole-digits`, `tempo-decimal-digits`) |
| W3 | Written | sample rate and start bar and each division at most 1,000,000; bar count at most 10,000; at most 64 divisions **as supplied** (before duplicates are removed) | the integer as written | `limits.rs` | `limit-exceeded` |
| W4 | Written | a coordinate's `bar` at most 1,010,000 (`bar-number`) | the bar as written | `limits.rs` `BAR_NUMBER` | `limit-exceeded` |
| W5 | Written | entries of `points`, `times`, `items` at most 10,000; `sampleRates` 8; `cycleLengths` 16; `count` at most 1,000 | the list length **as supplied, before any entry is read** | `limits.rs` | `limit-exceeded` |
| W6 | Written | each exact integer component of a request (a frame, a numerator, a denominator, a `cycle`, a window frame) at most 2^127 − 1 | the component **as written**, even when the fraction it belongs to would reduce to something that fits (R1); written fractions need not be reduced (D10) | `api.rs` `exact_value`, `signed_value`; `request.rs` `exceeds_bound` | `unrepresentable-value` at the component's own path |
| O1 | Reduced output | 2^127 − 1 on every normalized numerator and denominator the answer **requires** | the reduced result; a larger intermediate never refuses when the reduced result fits (`exact.rs` module docs; fixtures RS5 and `offset-source-beyond-bound-target-fits`) | `exact.rs` `MAX_MAGNITUDE`, `exact_wide.rs` | `unrepresentable-value` naming the item |
| O2 | Output size | 200,000 positions after exact deduplication, decided from the count before any position is built | the result length (for `window`, over the window's own ticks) | `limits.rs` `POSITIONS` | `limit-exceeded` (`positions`) |
| O3 | Computed position | bar at most 1,010,000 and not before bar 1, beat 1 | the **computed** position (offset targets, located bars, phase and cycle points, coincidence points) | `timing.rs`, `cycle.rs`, `window.rs`, `coincidence.rs` | `bar-number`, `before-origin` |
| O4 | Consumer cap (not a wire limit) | 8,388,608 UTF-16 code units | the answer text, checked in the viewer worker | viewer, not the contract | request fails in the viewer only |

Two consequences the design must respect: a limit proposed for a **new written** field (for example a rational tempo's numerator and denominator) is a written bound (W-kind) and is judged on the text as supplied, while the **reduced** product that follows from it (for example the frame length of a bar) is an output bound (O1) judged after reduction; and the only grid-wide magnitude guarantee, "no legal grid request reaches 2^127 − 1" (largest frame address about 6.2 × 10^22), was derived for a decimal tempo and does **not** carry over to a rational tempo or to accumulated lengths without being re-derived.

## Functional requirements

Each requirement is a requirement on the **design deliverables** of this intent unless it says otherwise. "The design" means the Tier 2 roadmap, the first-increment contract and the implementation and verification plan produced by the later stages.

### FR1 Tier 2 roadmap, comparison and recommendation

- **FR1.1** The design shall assess all four roadmap items (exact rational tempo; pre-roll and negative positions; tempo and meter maps; public exact-arithmetic crate) against the current contract, API and code, citing files and lines.
- **FR1.2** The design shall give one Tier 2 roadmap with the dependencies between the four items, stated from the code (for example which items change the wire contract, which change `Timeline`, which are Rust-only).
- **FR1.3** The design shall compare the roadmap order with at least two credible alternatives and recommend exactly one first increment, explaining why it can ship independently, which later choices it leaves open and what would justify a different order.
- **FR1.4** The design shall not assign a contract version until it is known whether the first increment changes the wire contract.
- **FR1.5** The design shall confirm the current `main` SHA, name the shipped 0.4 baseline (`448c679`) and identify later documentation-only commits (`90030ec`) separately.

### FR2 Exact rational tempo

- **FR2.1** The design shall compare a ratio object with a canonical `p/q` string, and shall show how each interacts with: the existing decimal tempo text (kept as is); counted-note and dotted semantics; the written component limits (bounds table W2, W6); the error paths and field paths; and the recorded lookup key, which is the tempo text as written (`recorded.rs`).
- **FR2.2** The design shall include a worked example of a tempo that no finite decimal can express exactly, for instance 400/3 quarter-note BPM at 48 kHz (a quarter note is exactly 21,600 frames in 4/4 or any meter at 48 kHz; the decimal 133.333333 gives 21,600.000054 frames per quarter note and drifts by about 218 frames by bar 1,010,000 in 4/4, that is 4 quarter notes × 1,009,999 bars × 0.000054 frames), and say what the existing decimal path does with it.
- **FR2.3** The design shall state which exact bounds apply to the new written components (W-kind) and to the lengths derived from them (O-kind), re-deriving the grid magnitude guarantee for a rational tempo rather than assuming it.
- **FR2.4** Every answer to an existing decimal-tempo request shall be unchanged (see NFR3).
- **FR2.5** The design shall state the behaviour (accepted, or refused with which code, rule and field path) for each tempo corner: a zero or negative component, a sign, whitespace, leading zeros, an unreduced ratio, two spellings of one tempo and their recorded lookup keys, and a spelling that exceeds a written limit.

### FR3 Pre-roll and negative positions

- **FR3.1** The design shall compare three distinct models: signed positions before a fixed origin; bar 0 and negative bars; an anacrusis (a pickup before bar 1 with bar 1 still starting at frame 0 or at a moved origin). It shall recommend the smallest useful first scope.
- **FR3.2** The design shall specify, for each model, how exact coordinates, floor and nearest frames, exact half-ties, half-open windows that cross zero and `before-origin` behave for old and new requests, and shall show at least one negative fractional-frame example with exact values.
- **FR3.3** The design shall state the rounding consequence of the current `nearest` rule for negative exact halves (an exact half goes to the greater value, so −1/2 → 0 and −3/2 → −1) and how the viewer's display rounding differs [scan Q4], without choosing a rule here.
- **FR3.4** The design shall list which fields would become signed on the wire, which stay unsigned, and the effect on `positive-whole-number`, `decimal-text`, `before-origin` and `bar-number`.
- **FR3.5** A request that is valid under 0.1 to 0.4 shall keep its answer, and an error that a request naming a supported version gets today (including `before-origin` and `positive-whole-number`) shall stay the same for that request under that version, unless the owner explicitly decides otherwise for a **new** version (a request that names the new version may differ). NFR3 states the same rule.

### FR4 Tempo and meter maps

- **FR4.1** The design shall assess piecewise-constant tempo and meter changes: where a change may occur (bar lines only, or any span boundary), how segment boundaries are named, and how invalid, duplicate, unordered, zero-length, empty-list and bar-1 changes are handled (accepted or refused, with code, rule and field path).
- **FR4.2** The design shall show how the engine keeps exact time across a join (frame plus remainder from the previous segment, no float).
- **FR4.3** The design shall state the effect on every existing operation: `grid`, `resolve`, `reexpress`, `locate`, `offset` (`bars` and `spans` across a change), `phase`, `unphase`, `coincidence` (changing durations), `window`, `count`, including the meaning of range-scoped `unavailableSpans` (today it has no bar field [scan]).
- **FR4.4** The design shall revisit the magnitude limits for accumulated rational lengths and explain how a short `window` or `count` stays bounded in cost on a long map (no walk from bar 1).
- **FR4.5** The design shall include a worked example with a tempo change and a grouped meter change, giving exact expected coordinates and frames on both sides of the join.
- **FR4.6** The design shall propose a limit on the number of changes per request, classified as a written bound (it is counted as supplied, before any change is read, like the other list limits), and shall say how a change entry's own components are bounded.

### FR5 Public exact-arithmetic crate

- **FR5.1** The design shall verify whether extraction helps the first increment or can be a separate Rust-only change, from the code (what in `exact.rs` is timeline logic: `BarLayout`, `Location`, `coprime_count`).
- **FR5.2** If extraction is part of the selected first increment, the design shall define the smallest public API, the package and coverage implications (`scripts/check.sh` steps 2b, 3, 3b, 4b, 4c and the coverage package list) and the tests for behavioural equivalence. If it is not, the API is **not** to be specified in detail.
- **FR5.3** Viewer adoption shall be treated as its own decision, with the measurements needed before adopting it (for example WebAssembly size).

### FR6 Compatibility, baseline and evidence plan for the first increment

- **FR6.1** The plan shall freeze a 0.4 baseline from `448c679` **before any source edit under `crates/`, whether or not the first increment changes the wire contract**: the capture test refuses to run once any file under `crates/` differs from the recorded state and needs the four recorded `src` tree hashes, which are identical at `448c679` and `90030ec` [scan C-5, C-6]. A Rust-only extraction changes the engine tree and would lose the baseline just as a wire change would. There is no frozen 0.4 record today. Pass/fail: the capture commit exists, made on unchanged sources, before the first commit that edits `crates/`.
- **FR6.2** The plan shall account for the test-data cap: 1,625,629 of 2,000,000 bytes are used (374,371 bytes of headroom) and the 0.3 record (`outcomes-0-3.tsv` plus `generated-0-3.jsonl`) is 315,541 bytes, so a comparable 0.4 record would use most of the headroom (estimate; the plan shall compute it) and the plan shall say how the new fixtures fit or what must change (a decision for the owner).
- **FR6.3** The plan shall enumerate every version-list and message update (the supported-versions list, `version-99-0`, `unsupported-version-0-9`, the operation-set message wording, tests that name an unsupported version) and shall preserve prior-version dispatch, results, errors and replays.
- **FR6.4** The plan shall reuse the independent exact reference model, the frozen records and the Rust / real CLI / compiled Wasm agreement checks where applicable, with expectations derived independently of the engine.
- **FR6.5** For a Rust-only extraction the plan shall propose equivalence checks without a wire version change.
- **FR6.6** Correctness checks and performance measurements shall be separate: performance is measured and reported, not a gate.

### FR7 Decisions for the owner

- **FR7.1** Each decision that needs the owner shall be put with its options, a concrete example, the caller-visible consequence and a recommendation. The decisions known now: tempo spelling; negative-position semantics and the tie rule; the smallest first scope for positions; whether and when maps; exact-crate sequencing; viewer adoption (separate); which item is the first increment and whether it changes the wire contract; the test-data cap.

## Non-functional requirements

- **NFR1 Exactness.** No float enters any exact path; the design shall preserve exact musical positions and elapsed times in the engine and across its public interfaces (project rule). Where an answer cannot be exact, the design says so and refuses rather than approximating (D4 (a), unchanged).
- **NFR2 Bound discipline.** Every limit in the design is classified as a written bound or a reduced-output bound (bounds table), is verified against the current implementation, and states what is judged (the text as written, or the reduced result). Wide intermediates never refuse.
- **NFR3 Compatibility.** Accepted 0.1 to 0.4 behaviour stays intact: the frozen records (`outcomes-0-1.tsv`, `outcomes-0-2.tsv`, `generated-0-2.jsonl`, `outcomes-0-3.tsv`, `generated-0-3.jsonl`) and their replays, apart from the documented unsupported-version lines, are unchanged and never rewritten. The Tier 1 closeout in `docs/proposals/substrate-review.md` stays intact.
- **NFR4 Consumer neutrality.** The contract text names no consumer (viewer, renderer or scheduler). Origin: the owner's brief ("Keep the contract consumer-neutral") and the 0.4 contract's own rule.
- **NFR5 Design only.** This intent changes no production code, test or fixture; it does not commit, merge or push without a separate approval. Discovery reuses current evidence and reruns no full test suite.
- **NFR6 Verifiability.** Each requirement of the first increment is checkable on the library, the real CLI and the compiled Wasm bridge (or, for a Rust-only change, by named equivalence checks), through the one local check command (`bash scripts/check.sh`), with the 80% engine coverage floor never lowered.
- **NFR7 Honest evidence.** Estimates are labelled as estimates; measurements state their commit; browser and playback behaviour stays marked unverified (no Tier 2 claim about either).

## Constraints

- The accepted contract text is the authority: a field is usable only under the version that defines it, and operations are version-gated [scan C-2]; unknown-field lists are per operation, not per version, so a field added after 0.2 needs a version-aware list [scan].
- The decoder preserves the tempo text as written (`Tempo.value: String`) and several readers use it (encoder, recorded lookup key, messages, the viewer's untrimmed input) [scan Q1].
- `exact.rs` and the package name `timetravel-engine` are named in `scripts/check.sh` steps 2b, 3, 3b, 4b, 4c and the coverage list (lines 94 and 96); step 3b names `exact_wide.rs` as the only file that may name the big-integer crate [scan A-10]; a standalone crate touches all of them.
- `crates/timetravel-engine/src/exact_wide.rs` is the only file that names the big-integer crate; `force-wide` is a test and measurement feature, never shipped.
- The project forbids a paid or closed-source dependency in the required build and verification toolchain.
- One documented local command runs format, lint, build, tests and coverage; the five-minute aim is already missed and measured (15 min 03 s at 0.4), not a gate.
- Test data stays below `TEST_DATA_LIMIT_BYTES` (2,000,000) unless the owner decides to change it.
- Frozen-record capture is possible only on unchanged `crates/` sources whose four `src` tree hashes (contract, engine, CLI, bridge) match the constants the capture test records; the hashes the next capture would record are listed in the scan (C-6) and are identical at `448c679` and `90030ec`.

## Assumptions

- **[assumption] A1** Tier 2 items are independent enough to be sequenced; the code review shows rational tempo touches only the decoder, `parse_tempo` and the readers of the tempo text, while maps touch every operation (`validate_timeline` is called by all ten operations). *Reason:* to be confirmed by the domain and units stages, which will state the dependency graph.
- **[assumption] A2** The owner wants the first increment to be a single releasable step with its own frozen baseline, as 0.2, 0.3 and 0.4 were. *Reason:* the owner's brief asks for "one concrete implementation plan for the first increment" that "can ship independently".
- **[assumption] A3** A new wire field or spelling is gated to the version that defines it, as earlier versions did. *Reason:* the contract's versioning rule and the unknown-field lists in `decode.rs`; the owner can correct this.
- **[assumption] A4** The test-data cap and the check script's required-file list may need an owner decision for a new frozen record. *Reason:* the headroom is 374,371 bytes against a comparable record of about 315 KB.
- **[assumption] A5** The corner checklist's file, network and identity sections do not apply: the product is a local library, CLI and WebAssembly bridge with no accounts or storage. The corners that do apply are carried as follows, each as a requirement the design must settle (not decided here):
  - **Rational tempo (formats and numbers):** a zero or negative numerator or denominator; a sign; whitespace and leading zeros; an unreduced `p/q` (accepted for other exact fractions by D10); two spellings of one tempo (for example `120` and `240/2`) against the recorded lookup key, which is the tempo text as written; a spelling that does not fit the existing digit limits. **FR2.5** requires the design to state the behaviour for each.
  - **Maps (formats and time):** an empty change list; a change at bar 1; a change at a bar already named; unordered or duplicate changes; a zero-length segment; a change inside a bar. **FR4.1** requires the design to state the behaviour for each, and **FR4.6** a limit on the number of changes per request.
  - **Positions (numbers):** zero, negative, very large, exact halves at negative values, a window that crosses zero. **FR3.2** to **FR3.4** cover them.
  - **Compatibility:** an old request keeps its answer (FR3.5, NFR3).

## Out of scope

Pulse trains (A2), MIDI ticks (A4), tempo ramps, sample-rate maps, multi-timeline alignment, per-cycle anchors, viewer migration (including viewer adoption of any new crate, which is its own decision), audio playback, GPU work, GitHub Actions, any production code, test or fixture change, and any change to the Tier 1 closeout record.

## Open questions

Left open on purpose for the later gates (each will be put with options, an example, the consequence and a recommendation):

1. **Tempo spelling:** a ratio object, a `p/q` string, or a new member of the `tempo` object; and its written limits.
2. **Negative-position semantics:** signed positions before a fixed origin, bar 0 and negative bars, or an anacrusis; which is the smallest first scope; whether wire frame fields become signed.
3. **Rounding:** the half-tie rule for negative exact halves (engine today: greater value; viewer display: away from zero) and the floor and nearest contract for negative positions.
4. **Maps:** whether and when piecewise-constant tempo and meter maps come, where changes may occur, and how the magnitude analysis is redone.
5. **Exact-crate sequencing:** whether extraction is part of the first increment, a separate Rust-only change, or later; and (separately) viewer adoption.
6. **First increment and version:** which item (or pair) is first and whether it is a wire change (the version number follows from that).
7. **Test-data cap:** raise the 2,000,000-byte cap, shrink the generated set of the next frozen record, or store digests only.
