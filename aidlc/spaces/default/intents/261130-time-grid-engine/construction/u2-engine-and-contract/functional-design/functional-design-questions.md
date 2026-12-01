# Functional Design Questions — u2-engine-and-contract

Reference: the unit definition (`../../../inception/units-generation/unit-of-work.md`, `unit-of-work-story-map.md`), the stories and acceptance criteria (`../../../inception/user-stories/stories.md`), the requirements (`../../../inception/requirements-analysis/requirements.md`), the component catalogue (`../../../inception/domain-design/components.md`) and the contract (`../../../inception/contract-design/contract-summary.md`).

This is Bolt 2: the complete engine and the complete public contract. U1 already built the exact building blocks, the shared decoder and a support check that answers only two requests. U2 completes validation, makes the engine general (any tempo, counted note, meter, grouping, sample rate, start bar, bar count and division), adds the unavailable spans and the result-size guard, and removes the support check. Everything below stays inside the approved contract.

Settled already, so not asked again: the wire format, version `0.1`, the field order and error order of the contract; the limits (1 MiB, tempo 6+6 digits, 64 divisions, division 1,000,000, sample rate 1,000,000, start bar 1,000,000, bar count 10,000, 200,000 positions, `2^127 − 1`); the half-open range rule; nearest frame with an exact half going to the later frame; shared positions with ascending divisions; unavailable spans written once per division and beat group; the empty division list; the 64-level JSON limit from B1; U1's success fixtures and both limit regressions must pass unchanged; the intermediate-arithmetic test (every exact result whose reduced parts fit `2^127 − 1` must be kept) is a required U2 test; the bar-count limit N for the viewer stays open for browser design.

## Q1. [Architect] How does exact arithmetic keep every result that fits, when an intermediate product is larger?

Context: a product or a sum of two fractions can briefly exceed `2^127 − 1` even when the reduced answer fits. The contract says exactness is never given up to accept a value, and you asked for a test of this at the exact-value layer before U2 widens the range. U1's arithmetic uses checked 128-bit integers and reports overflow.

- A. Reduce before multiplying (divide out common factors first), and do sums with a 256-bit intermediate written in the engine itself. Every result whose reduced parts fit is kept; only a result that really does not fit is `unrepresentable-value`. No new dependency
- B. The same reduce-before-multiplying approach, but use a well-known open-source big-number crate for the intermediates. Less code to write and test, one more dependency and somewhat slower
- C. Reduce before multiplying only, and report `unrepresentable-value` when a sum's intermediate overflows. Smallest change, but it can refuse a value that does fit, which the contract forbids
- X. Other (please specify)

[Answer]: B. Reduce common factors first and use a maintained, open-source big-integer crate for intermediates that exceed the existing checked 128-bit path. Apply `2^127 − 1` to the reduced result. Test both a wide intermediate that reduces to a valid result and a reduced result that genuinely exceeds the bound. Measure the performance impact. (2026-12-01T10:21:05Z, **Mode:** chat)

## Q2. [Architect] How does the engine count the positions before it builds them, and how does it build them?

Context: a request with many bars and fine divisions must be refused before it is expanded (200,000 distinct positions at most), and the same bar-by-bar structure repeats: with one tempo and one meter every bar has identical beat groups.

- A. Work out the pattern of one beat group once: merge the available divisions' fractions in order (`k/d`, merged by exact value, each listing its divisions), stopping as soon as the pattern alone, times the number of bars, would pass 200,000. The count is then the pattern size times the bars, known before anything is expanded. Then place the pattern in every bar by adding that bar's exact offset. Cost grows with the result, not with the range, and refusals are quick
- B. Build every bar on its own with the same merge, counting as it goes and stopping at 200,001. Simpler to reason about, but a request for thousands of bars repeats the merge each time and spends time before refusing
- C. Count with a formula that removes overlaps between divisions (shared positions are where the fractions agree). Exact and fast to count, but harder to get right for 64 divisions and still needs the merge to build the list
- X. Other (please specify)

[Answer]: A. Compute the exact pattern for each beat group, since groups of different lengths can admit different divisions. Sum the distinct positions across one bar and multiply by the requested bar count. Reject requests over 200,000 before allocating the expanded positions. Reuse the patterns at each bar's exact offset. (2026-12-01T10:21:05Z, **Mode:** chat)

## Q3. [Architect] What do the typed Rust request fields look like?

Context: a Rust caller can pass a request directly, without JSON. The contract allows bounded integer types there, and says the tempo digit limits and the other limits still apply. The tempo is the one field where how it is written matters (`0000000120` is refused for its digits even though it reads as 120).

- A. Fields mirror the wire request: the tempo is its text (so one tempo rule, including the digit counts, serves the encoded and typed paths), whole numbers are 64-bit unsigned integers, and the note and frame rounding are enumerations. Any value the type can hold is checked against the same limits; only a value below 1 or above a limit is an error, never a silent wrap
- B. The tempo is already an exact fraction in the typed request, so callers parse the text themselves and the digit limits apply only to encoded requests. Simpler for callers, but two paths then follow different tempo rules and the same input can behave differently
- X. Other (please specify)

[Answer]: A. Keep tempo as text, use bounded unsigned integers for whole-number fields, and use enums for the counted note and rounding option. Apply the same semantic checks to typed and decoded requests. (2026-12-01T10:21:05Z, **Mode:** chat)

## Q4. [Architect] Which contract version does U2 speak, and what is the version policy?

Context: U1 speaks `0.1` and U2 must return the same results for everything U1 accepts. U2 adds validation, new results for new inputs and the unavailable spans, all inside the schema the `0.1` contract already defines. The requirements ask for a documented policy: before 1.0 a version may break compatibility, from 1.0 a breaking change needs a new major version.

- A. U2 stays at `0.1`, the only supported version. No wire field is added, because the first slice already defined the full result. The policy is documented in the contract and the `not-yet-supported` code stays in the vocabulary for future use but is never returned by U2
- B. U2 moves to `0.2` and supports both `0.1` and `0.2`. Cleaner history, but it adds a second version to test on every surface without any new field to justify it
- X. Other (please specify)

[Answer]: A. Keep `0.1` as the only supported version. U2 expands which requests succeed within the existing schema. Keep `not-yet-supported` reserved in the error vocabulary. (2026-12-01T10:21:05Z, **Mode:** chat)

## Q5. [Quality] How do we prove that every request U1 accepts gets the same result from U2?

Context: you asked to see at the U2 checkpoint that U1's success fixtures still return identical results and its limit regressions still pass. U1's support check and its recorded cases are replaced when U2 makes the engine general. The Contract Design reference model checked 21,475 generated requests that U1 accepts; that model was a planning check and is not saved in the project.

- A. Record U1's real answers now, from the verified `main` build, before U2 changes the engine: a generator in the project lists every request U1 accepts (the two cases, with and without `frameRounding`, every tempo spelling U1 reads as 120, every division order and repeat it allows), and a small file records the exact answer text of each group plus the full text of the four fixtures. A U2 test regenerates the requests and compares each answer with the recorded one, and also runs both limit regressions
- B. Only the four U1 grid fixtures and the two limit regressions. Small and quick, but it does not cover the many other requests U1 accepts
- C. A recorded answer for every one of the generated requests (one digest per request). Strongest and easiest to debug, but a large file in the project
- X. Other (please specify)

[Answer]: X. Capture the four success fixtures from the verified U1 build at `17bf5b0` before changing the engine. Compare U2 against those results and a reproducible set of equivalent requests covering tempo spellings, omitted and explicit defaults, division order and duplicates, and the 64-entry boundary. Run both limit regressions and keep the nesting-depth fixtures. Division sequences up to 64 entries make exhaustive enumeration impractical. Document why the accepted variants reduce to the same two cases, and use generated tests to verify that normalization and the resulting output. (2026-12-01T10:21:05Z, **Mode:** chat)

## Q6. [Architect] AC1.2.5 mentions a start bar and bar count "whose sum exceeds the limit". The approved contract has no such limit. How is that sentence handled?

Context: the contract limits the start bar to 1,000,000 and the bar count to 10,000 separately, each tested at the limit and one beyond. The largest end bar is 1,010,000, which is far inside the exact arithmetic bound, so no legal request can fail on the sum alone.

- A. No separate sum limit. Each field's limit is tested at the limit and one beyond; the derived end bar is covered by the arithmetic bound. The sum sentence of AC1.2.5 is traced as not applicable, with this reason, and the contract note says so
- B. Add a public `end-bar` limit (start bar + bar count − 1, for example 1,010,000) with its own error, so the sentence is met literally. Needs a contract addition and a new limit name
- X. Other (please specify)

[Answer]: A. Test the separate start-bar and bar-count limits, including a request at both maxima with an empty division list. The largest inclusive end bar is 1,009,999. The exclusive end is 1,010,000. Trace the separate sum-limit sentence in AC1.2.5 as inapplicable because the approved contract has no such limit. (2026-12-01T10:21:05Z, **Mode:** chat)
