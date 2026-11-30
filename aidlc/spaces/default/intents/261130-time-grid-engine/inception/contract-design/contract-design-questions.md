# Contract Design — Questions

Reference: the approved units (`../units-generation/unit-of-work.md`, `unit-of-work-dependency.md`), the component catalogue and decisions (`../domain-design/components.md`, `decisions.md`), the requirements (`../requirements-analysis/requirements.md`) and the refined mockups (`../refined-mockups/interaction-spec.md`). A **contract** is a written agreement across a boundary: what crosses it, in what shape, and what happens when something goes wrong. Nothing in TimeTravel travels over a network, so the boundaries are the shared messages (request, result, error), the command line tool's process behaviour, the browser bridge, and the recorded-response files. Contract Design comes before any code is written, and it defines the **first-slice encoding** (what the walking skeleton U1 speaks) as the initial subset of the shared contract; later units extend it under its versioning rules. The bar-count limit N (browser design) stays open. The half-open range-membership rule is settled.

Answering the way you chose earlier: Chat. Say if you'd rather be guided through them here or edit the file.

## Q1. [Architect] Which boundaries get a written contract, and who owns each?

Context: the units and components point to four places where two parts must agree. (1) The **messages**: the request, the result and the error that the Rust library, the command line tool and the browser bridge all speak, owned by `GridContract`. (2) The **command line process**: standard input, standard output, standard error and the exit code. (3) The **browser bridge**: the WebAssembly call the viewer makes. (4) The **recorded-response files**: a request and the result it should give, used by the automated checks and the viewer's recorded mode. The Rust library's entry point (`EngineApi`) is described by the same messages; its Rust types are chosen later.

- A. Four contracts: the shared messages (one machine-readable schema, owned by `GridContract`), the command line process, the browser bridge, and the recorded-response file format. Each adapter and the recorded files follow the messages and add only their own medium's rules. A change to a contract merges together with the recorded examples it affects, so the automated agreement checks stay green
- B. One contract document that covers the messages and both adapters together
- C. Only the shared messages get a contract; the command line and the bridge are described in their own units' notes
- X. Other (please specify)

[Answer]: A. Write four contracts: shared messages, CLI process behavior, the WebAssembly bridge, and recorded-response files. `GridContract` owns message semantics. The other contracts reference those messages and define only their boundary-specific behavior. Update affected fixtures alongside contract changes. (2026-11-30T19:41:56Z, **Mode:** chat)

## Q2. [Architect] How are the messages written down on the wire?

Context: the same request and result must read the same through the library, the command line tool and the browser bridge, and the recorded files must be readable and comparable. The open decision is the wire format (FR5.6). It must also keep exact values exact (NFR1), which matters because a browser reads ordinary JSON numbers as approximate decimals once they are very large or fractional.

- A. JSON text (UTF-8), one document per request and per result, the same on all three surfaces and in the recorded files. Exact values are written as whole numbers only (see Q3), never as decimals, so nothing is rounded
- B. A compact binary format for the bridge and the library, with JSON only on the command line and in files
- C. JSON on the command line and in files, but native browser objects across the bridge, so the bridge has its own shape
- X. Other (please specify)

[Answer]: X. Use UTF-8 JSON with one document per request, result, or error on the CLI and WebAssembly bridge. Recorded files embed those same messages. The native Rust entry point uses typed equivalents and shares their semantics. It can accept a typed request directly. Tempo travels as decimal text. (2026-11-30T19:41:56Z, **Mode:** chat)

## Q3. [Architect] How are exact positions and times written?

Context: the viewer subtracts an exact viewport origin from an exact position before it converts anything to pixels (decision ADR-006), so the wire format must keep enough information for that. A position is an exact point that may fall between two frames (for example one seventh of a beat). Elapsed time is an exact fraction of a second.

- A. Plain JSON whole numbers only. A time position is a **whole frame plus an exact leftover fraction of a frame** (a numerator and a denominator in lowest terms, the denominator positive, and a numerator of 0 when it lands exactly on a frame). A musical position is its bar number, its beat-span number and an exact fraction of that span. Elapsed time is an exact fraction of a second. The limits (Q8) keep every whole number below 9,007,199,254,740,991, the largest a browser reads exactly, and a request that would go beyond is refused as unrepresentable (FR1.7)
- B. Every exact number is written as text (such as `"4800"` or `"1/5"`), so size never matters, but the viewer and the checks must parse text everywhere
- C. Whole frames as ordinary numbers, and fractions or very large values as text only when needed, so one field can have two forms
- X. Other (please specify)

[Answer]: X. Encode absolute frame addresses and counts as canonical decimal integer strings. Encode exact fractions as `{ "numerator": "…", "denominator": "…" }` in lowest terms, with a positive denominator and `0/1` for zero. Represent a position in frame units as a whole-frame address plus a fractional remainder. Keep its musical coordinate as bar, beat span, and exact fraction of that span, and its elapsed time as an exact fraction of a second. Small bounded fields such as meter and division can be JSON integers. Subtract the viewport origin exactly before projecting to pixels. (2026-11-30T19:41:56Z, **Mode:** chat)

## Q4. [Architect] What shape is a result, and how does it show shared positions?

Context: the first slice (U1) must return the first half-beat at frame 12,000 as reached by divisions 2, 4 and 6 (the viewer draws it once on three rows), and U2 extends the same result model. Requirements: each position once, in ascending order, each listing the divisions that reach it in ascending order (FR4.3, FR4.7); a finer division that does not fit is an unavailable span with its reason (FR4.4); an empty division list is valid (FR4.8).

- A. The result holds the contract version, the range (first frame, exclusive end frame, frame count), the bar and beat structure for the ruler, **one list of positions** (each position once, with its exact coordinates, its frame or the two frames around it, and the ascending list of divisions that reach it), and a list of unavailable spans (division, beat span, reason, frames per step). A row is the positions whose list contains that division
- B. One list of positions **per division**, and a separate list of shared positions, so a viewer row reads its own list directly
- C. One list of positions, and per-division lists that point into it by number
- X. Other (please specify)

[Answer]: A. Return the version, compact frame range, bars and beat spans, one ordered list of exact positions, and unavailable spans with reasons. Each position lists its requested divisions in ascending order. In the U1 viewer request, the half-beat appears once at frame **12,000**, with memberships `[2, 4, 6]`. Empty divisions still return the range and ruler structure. (2026-11-30T19:41:56Z, **Mode:** chat)

## Q5. [Architect] What integer-frame rule applies when a single frame is needed for a position between two frames?

Context: FR3.4 leaves this open. The result already gives the frame for a position on a frame and the **two frames** around a position between frames, never a silently rounded one (FR3.2). This rule is separate from range membership. It applies only where some caller needs one frame for a position that falls between two. None of the first-slice ticks (every one lies exactly on a frame) needs it.

- A. The contract states one rule, "the first frame at or after the position" (round up). It runs in the same direction as the range rule, so a position belongs to the frame that comes at or after it, and it is tested separately. Results still carry both neighbouring frames
- B. The same, but "the last frame at or before the position" (round down)
- C. The same, but "the nearest frame", with exact halves going to the later frame
- D. The contract offers no single-frame conversion at all; results carry the two neighbouring frames and a caller chooses its own rule
- X. Other (please specify)

[Answer]: C. When a caller explicitly asks for one frame, round to the nearest, with exact halves going to the later frame. For example, `24,000/7` frames maps to **3,429**, and `82,687.5` maps to **82,688**. The grid result keeps the exact position and its neighbouring frames. Range membership continues to use the settled half-open rule. (2026-11-30T19:41:56Z, **Mode:** chat)

## Q6. [Architect] How are versions written, and what is the policy for changes?

Context: every request and result names the contract version (FR5.1). Before 1.0 a version may break compatibility; from 1.0 a break needs a new major version (FR5.4). An unsupported version is refused with the list of supported versions (FR5.5). The same request under the same version must give identical data on every surface (FR5.2).

- A. A text `major.minor` such as `0.1`; the request names one exact version and the engine supports a listed set. The contract stays 0.x through the MVP, and the owner declares 1.0 explicitly. Additive changes (new optional fields) raise the minor number. **Requests with unknown fields are refused** with a field-specific error, so a typo is never silently ignored, while **callers ignore unknown fields in results**
- B. The same, but unknown fields in a request are ignored
- C. A single whole number version (`1`, `2`, ...) with no minor part; any change raises it
- X. Other (please specify)

[Answer]: A. Start at `0.1`. Requests name an exact version, and unsupported versions report the supported set. Reject unknown request fields and allow callers to ignore unknown result fields. Increment the minor version for additive schema changes. The owner explicitly declares `1.0`, after which breaking changes require a new major version. (2026-11-30T19:41:56Z, **Mode:** chat)

## Q7. [Architect] What exactly does the first slice speak, and what happens outside it?

Context: U1 handles only 120 quarter-note BPM, 4/4 and 48 kHz, for the one-bar request and the two-bar viewer request. Contract Design defines its encoding as the initial subset of the shared contract (so U2 extends it and does not replace it).

- A. The request has the **complete shape from the first slice** (tempo, counted note, meter, beat grouping, sample rate, start bar, bar count, divisions). U1's engine accepts only the fixed configuration and answers any other well-formed request with a clear `not-yet-supported` error; U2 removes that restriction without changing the shape, so recorded examples written in U1 stay valid
- B. U1's request has only the fields it needs (start bar, bar count, divisions) and the configuration is implied; U2 adds the other fields in the next minor version
- C. The complete request shape, but anything outside the fixed configuration is treated as an ordinary invalid value
- X. Other (please specify)

[Answer]: A. Use the full request shape from U1. Support the approved one-bar CLI and parity case with divisions `5` and `6`, and the two-bar viewer case with divisions `2` through `6`, both from bar 1 at **120 quarter-note BPM, 4/4, and 48 kHz**. Valid requests outside U1's supported subset return `not-yet-supported`. U2 expands support while preserving the approved U1 success fixtures. (2026-11-30T19:41:56Z, **Mode:** chat)

## Q8. [Architect] What are the numeric limits?

Context: FR1.8 and FR4.6 require documented limits, a value at a limit accepted and one just beyond refused, and the result-size check done before positions are generated. They must keep every whole number in a result below 9,007,199,254,740,991 (Q3). The tested range in NFR2 is test coverage, not a limit. N, the viewer's own bar limit, must stay at or below the bar-count limit plus one.

- A. Proposed values:

  | Limit | Value |
  |-------|-------|
  | Tempo | up to 6 whole digits and up to 6 decimal digits, greater than 0 |
  | Sample rate | 1 to 1,000,000 frames per second |
  | Start bar | 1 to 1,000,000 |
  | Bar count | 1 to 10,000 |
  | Division (whole number) | 1 to 1,000,000 |
  | Divisions in one request | up to 64 (before duplicates are removed) |
  | Subdivision positions in one result | up to 200,000, checked before anything is expanded |
  | Request size on the command line | up to 1 MiB |
  | Largest whole number in any result | 9,007,199,254,740,991 |

- B. Tighter values: tempo up to 4 whole and 3 decimal digits, sample rate 1 to 384,000, start bar up to 100,000, bar count up to 1,000, division up to 100,000, up to 32 divisions, up to 50,000 positions, request size up to 256 KiB
- X. Other (please specify)

[Answer]: X. Use A's operational limits: **6 whole and 6 decimal tempo digits**, **1,000,000 Hz**, **start bar 1,000,000**, **10,000 bars**, **division 1,000,000**, **64 supplied divisions before deduplication**, **200,000 distinct subdivision positions**, and **1 MiB per encoded request** at the CLI and bridge. Use **`2^127 − 1`** as the maximum magnitude for normalized exact integer components on the wire and return `unrepresentable-value` if a required value exceeds it. Check the subdivision-position budget before allocating the expanded result. One-frame eligibility and the result-size budget are separate checks. Test each limit and the first value beyond it. (2026-11-30T19:41:56Z, **Mode:** chat)

## Q9. [Architect] What does an error look like?

Context: failures must be specific, never partial or silent (NFR10). An error names a stable code and a human-readable message (FR6.3), names the field and rule for an invalid value (FR1.7), names the limit and suggests a narrower request (FR4.6), and lists supported versions for an unsupported one (FR5.5). The viewer shows the plain message first and the code second.

- A. One error object per failed request: the contract version, a stable lowercase code (`malformed-request`, `invalid-field`, `unsupported-version`, `limit-exceeded`, `unrepresentable-value`, `not-yet-supported`, `internal-failure`), a message, and where they apply the field, the rule, the limit, a suggestion and the supported versions. The **first problem found** is reported, checking fields in a fixed order (tempo, counted note, meter, beat grouping, sample rate, start bar, bar count, divisions), so the same bad request always gives the same error
- B. The same error object, but it lists **every problem found** in the request in one `problems` list
- C. The same, with numeric codes instead of words
- X. Other (please specify)

[Answer]: A. Return one structured error with a stable lowercase code, a plain-language message, and applicable details. Validate the document and version before checking fields in a fixed order. Use a supported error-envelope version when the requested version is missing or unsupported, and include the requested version separately when it can be read. (2026-11-30T19:41:56Z, **Mode:** chat)

## Q10. [Architect] What exit codes does the command line tool use?

Context: success exits with zero. Invalid requests and internal failures must use different non-zero codes (FR6.3), and the same distinction must be testable.

- A. `0` success, `2` invalid request (empty or malformed input, an invalid value, an unsupported version, a limit exceeded, not yet supported), `1` internal failure
- B. `0` success, `64` invalid request, `70` internal failure (the BSD "sysexits" convention for usage and software errors)
- C. A different code for each group: `0` success, `2` malformed input, `3` invalid value, `4` limit exceeded, `5` unsupported version, `6` not yet supported, `1` internal failure
- X. Other (please specify)

[Answer]: A. Use `0` for success, `1` for internal failure, and `2` for request failures, including malformed input, unsupported versions, exceeded limits, unrepresentable values, and U1's `not-yet-supported` cases. (2026-11-30T19:41:56Z, **Mode:** chat)

## Q11. [Architect] What does the command line tool do with standard input and standard error on success?

Context: the first slice (AC6.1.1) leaves standard error on success open for this stage. A caller needs to know whether any text on standard error always means a failure.

- A. Standard error is **empty on success** (guaranteed and tested), so any output there means a failure. The tool reads standard input to its end as one UTF-8 JSON document (trailing whitespace allowed), and writes the result as one line of JSON ending with a newline
- B. Standard error may carry warnings on success; it is not guaranteed empty and no check asserts on it
- C. Standard error is empty by default and carries diagnostics only when a `--verbose` option is given
- X. Other (please specify)

[Answer]: A. Read one UTF-8 JSON document from standard input through EOF, allowing trailing JSON whitespace and enforcing the byte limit while reading. On success, write one newline-terminated result to stdout and leave stderr empty. On failure, write one newline-terminated structured error to stderr and leave stdout empty. (2026-11-30T19:41:56Z, **Mode:** chat)

## Q12. [Architect] How is the tempo text read (whitespace and leading zeros)?

Context: the tempo is written as base-10 digits with an optional decimal point followed by digits, and read exactly (`133.3` is exactly 1333/10). A sign, an exponent, `.5` or `5.` are refused (FR1.6). The settings form and the engine must agree on what else is accepted.

- A. No whitespace anywhere (a space before, inside or after is refused); leading zeros are accepted (`0120` is 120); trailing zeros after the point are accepted and read exactly (`120.0` is 120); the tempo travels as text and is never converted to a floating-point number
- B. Surrounding whitespace is trimmed first, then the same rules as A
- C. No whitespace, and no leading zeros except a single `0` before the point
- X. Other (please specify)

[Answer]: A. Reject whitespace inside the tempo string, signs, exponents, `.5`, and `5.`. Accept leading and trailing zeros within the digit limits. Count the supplied digits before normalization. Parse `133.3` as exactly `1333/10`. (2026-11-30T19:41:56Z, **Mode:** chat)

## Q13. [Architect] What are the timeout, retry and failure rules at each boundary?

Context: every call is local, fast and deterministic, so the same request always gives the same result. The bridge needs the WebAssembly module to load before the first call.

- A. No timeouts and no automatic retries are part of the contract: a call returns one result or one error, and a caller may safely re-send the same request because it is deterministic. If the WebAssembly module cannot load or start, the bridge reports one `internal-failure` error in the same shape, and the viewer shows it as an engine error
- B. As A, plus a bounded wait in the bridge and the command line tool, after which they report an internal failure
- X. Other (please specify)

[Answer]: A. The contract defines no automatic timeouts or retries. Callers may resubmit the same deterministic request. If WebAssembly initialization fails, the browser-facing adapter reports `internal-failure` in the shared error shape so the viewer can apply its agreed recovery behavior. `N` stays open for browser design; the selected bar count must satisfy both the browser's eventual bound and the contract's request limit. (2026-11-30T19:41:56Z, **Mode:** chat)

## Q14. [Architect] Follow-up: which fields are JSON integers and which are decimal text?

Context: Q3 says frame addresses and counts are decimal text, fractions are `{ "numerator": "…", "denominator": "…" }` text, and "small bounded fields such as meter and division can be JSON integers". The list below turns that into one rule per field, so a producer and a consumer cannot disagree. The browser's own arithmetic on the text values is a viewer design matter (the viewer does no musical arithmetic beyond the exact viewport subtraction).

- A. **JSON integers:** the meter numerator and denominator, the beat-grouping entries, each division, the sample rate, the start bar, the bar count, a bar number and a beat-span number inside a position, the number of divisions in a list, and the contract's `major` and `minor` parts. **Decimal text:** every frame address and frame count (the range's first frame, exclusive end and count, and each position's whole frame and neighbouring frames), every numerator and denominator of an exact fraction (a fraction of a beat span, a fractional remainder of a frame, elapsed time), and the tempo. Every other number is bounded by the limits in Q8
- B. As A, but every number in a **result** is text (including bar and beat-span numbers); the request keeps the integers above
- X. Other (please specify)

[Answer]: X. Use A's field split, with the version kept as text. Use JSON integers for meter numerator and denominator, beat-grouping entries, division numbers, sample rate, start bar, bar count, and bar and beat-span indices. Use decimal strings for tempo, frame addresses and frame counts, and all exact fraction numerators and denominators. The version is one string, such as `"0.1"`. (2026-11-30T19:44:16Z, **Mode:** chat)

## Q15. [Architect] Follow-up: how does a caller ask for one frame (Q5)?

Context: Q5 says "when a caller explicitly asks for one frame" the contract rounds to the nearest frame, exact halves going to the later frame. The grid result always keeps the exact position and its neighbouring frames and never replaces them with a rounded frame (FR3.2, FR3.3). The first-slice ticks all lie on a frame and need no conversion.

- A. An optional request field (for example `frameRounding: "nearest"`) that adds one extra `nearestFrame` text value to every position in the result; without it, results carry no such value
- B. A separate library function, and a matching command line and bridge operation, that takes one exact position and returns its nearest frame; the grid request and result are unchanged
- C. The rule is documented and provided as a Rust library function only; it is not part of the request, command line or bridge messages
- X. Other (please specify)

[Answer]: A. Make integer-frame conversion opt-in. An optional `frameRounding: "nearest"` adds `nearestFrame` as a decimal string to each returned position. Exact halves go to the later frame. Omit `nearestFrame` when rounding isn't requested. The exact coordinate, neighbouring frames, and range membership stay the same. (2026-11-30T19:44:16Z, **Mode:** chat)

## Q16. [Architect] Follow-up: how is the 200,000-position budget counted before the result is built (Q8)?

Context: Q8 sets the budget as 200,000 distinct subdivision positions, checked before the expanded result is allocated. Shared positions (such as frame 12,000 reached by divisions 2, 4 and 6) count once in the result, but counting them once exactly requires working out which divisions coincide.

- A. Count each requested division's positions in the range and **add them up** (an upper bound: a shared position counts once for each division reaching it); reject if the total is over 200,000. This needs no expansion and is cheap, but can refuse a request whose distinct positions would fit
- B. Count the **distinct positions** exactly by stepping through them in order with a counter and storing nothing, and reject as soon as the count reaches 200,001. Nothing is allocated, and a request whose distinct positions fit is never refused
- X. Other (please specify)

[Answer]: B. Count distinct positions exactly before allocating the result. Merge the ordered subdivision streams by exact position and count a shared tick once, even when several divisions reach it. Reject as soon as the count reaches **200,001**. An accepted response still carries every matching division for each position. (2026-11-30T19:44:16Z, **Mode:** chat)

## Q17. [Architect] Review changes: how is every error classified, who owns encoded-request validation, and what do the limits count?

Context: after the first review of `contract-summary.md` (R-01 to R-08), the owner asked for these changes before approval. The questions above are unchanged; where a later answer differs, Q17 prevails.

[Answer]: Request Changes. Resolve the error classification and boundary ownership before approving. **R-01 and R-04 (error classification):** Invalid UTF-8, invalid JSON, empty input, or a root value that isn't a request object returns `malformed-request`. A missing required field, wrong JSON field type, unknown field, or invalid field value returns `invalid-field` with the field path. A well-formed value above a documented input limit returns `limit-exceeded`. A required exact result beyond the normalized representation bound returns `unrepresentable-value`. For `version`, `"99"` is an invalid field value, while `"99.0"` is a well-formed but unsupported version and returns `unsupported-version`. Make the schema and prose agree, and add an example for each case. **R-02 (one owner for encoded-request validation):** `GridContract` owns the shared byte-limit policy, document parsing, version check, and unknown-field check. The CLI enforces the byte cap while reading stdin. The browser bridge enforces the same UTF-8 byte cap at its boundary. Both use the shared decoder and error rules. `EngineApi` handles typed and decoded requests through the same semantic validation path. **R-03 (internal handoffs):** Document the U5/U6 selection-cleared notice through the input owned by `Messages`. Document how the viewer consumes a recorded result, reports its source, and handles a missing match. Check each remaining unit edge and label it as a data interface, test dependency, or build dependency as appropriate. **R-05 and R-06 (what the limits count):** The 200,000 budget is the maximum length of `positions` after exact deduplication. Check it before allocating that list. Bound ruler data by the requested bar count and the maximum beat groups per bar. Also document how unavailable spans are represented at large ranges: they can grow even when `positions` is empty, so the position cap alone doesn't bound them. Test the `2^127 − 1` representation boundary directly in the exact-value layer if no legal wire request can reach it. Keep reachable request-limit tests at the public interfaces. **R-07 and R-08 (examples and public vocabulary):** Show `82,687.5` rounding to 82,688 when conversion is requested. U1 accepts the optional `frameRounding: "nearest"` on both supported requests and returns the same integer in `nearestFrame` for its on-frame positions. Define the public `rule` and `limit.name` identifiers in this contract. Mark `N` as open for browser design within Functional Design. Rerun the schema, example and architecture checks, then return the revised contract for approval. (2026-11-30T19:58:29Z, **Mode:** chat)

## Q18. [Architect] Review changes (second round): how is U1's validation staged, and how are the schemas and fixtures separated?

Context: after the second review of `contract-summary.md` (R-09 to R-18), the owner asked for these changes before approval. Where a later answer differs from an earlier one, Q18 prevails.

[Answer]: Request Changes. Keep U1 focused on proving the end-to-end path. It should speak the agreed `0.1` contract from the start, with full validation delivered in U2. **R-11 (staged validation):** U1 implements the shared decoder checks for request size, UTF-8, JSON, version, unknown fields, and basic field shape. It answers the two agreed cases and accepts the optional `frameRounding: "nearest"` on both. Once a request passes U1's checks, return `not-yet-supported` if it falls outside those cases. Document that U1 has not established full semantic validity. U2 completes field validation, general grid generation, and derived-value and result-size checks. Update `unit-of-work.md` and the contract together. **R-09 (response schemas):** The boundary-point schema must accept `nearestFrame` when rounding is requested. Response schemas must allow callers to ignore unknown fields. Keep request schemas strict. Validate the examples against the schemas as well as checking that they parse. **R-10 (fixtures):** Keep typed request/result pairs for cross-surface grid checks and viewer recorded mode. Allow boundary tests to supply raw JSON text or bytes so they can cover malformed JSON, invalid UTF-8, wrong field types, and unknown fields. Generate oversized input in the test. **R-12 through R-18 (remaining gaps):** Specify validation order within tempo and beat grouping, add the integer type to the meter denominator schema, and align the error-detail table with the examples. Correct the maximum-frame estimate to about 6.2 × 10^22. Test `EngineApi`'s mapping to `unrepresentable-value` directly with a supplied boundary error. Reject duplicate JSON keys as `malformed-request` with a `duplicate-key` rule. If no eligible requested division reaches a beat-span start, keep that boundary in the ruler without adding it to `positions`. Record the U6→U5 build dependency and the U2→U1 test dependency. Rerun the schema, example, traceability, and architecture checks, then return the revised contract for approval. (2026-11-30T20:11:01Z, **Mode:** chat)

## Q19. [Architect] Review changes (third round): how are U1's successes preserved, how are large integers carried, and what is the validation precedence?

Context: after the third review of `contract-summary.md` (R-12, R-14, R-19), the owner asked for these changes before approval. Where a later answer differs from an earlier one, Q19 prevails.

[Answer]: Request Changes. Fix the three remaining points in one pass. R-19 is a compatibility issue: U2 should continue to accept every request that succeeded in U1, not just the recorded fixtures. **R-19 (preserve U1 successes):** In U1, enforce the tempo digit limits before normalizing the tempo and the 64-entry division limit before deduplicating. Return `limit-exceeded` for `0000000120` and for 65 division entries that reduce to `{5, 6}`. Add those two regression cases and keep the rest of full semantic validation in U2. **R-14 (check large integers before narrowing):** Preserve the original integer token, or an exact representation of it, until the field-limit check. A correctly spelled positive integer above a documented maximum returns `limit-exceeded` for that field, even when it's too large for the native request type. Test `99999999999999999999999` in `sampleRate`. **R-12 (make validation precedence explicit):** For tempo, use syntax → whole-digit limit → fractional-digit limit → positivity. `0.0000000` therefore returns `limit-exceeded` with `tempo-decimal-digits`. For beat grouping, validate entries in order before checking their sum. In `4/4`, `[0, 3]` fails at `beatGrouping[0]` with `positive-whole-number`. Update the contract and U1 scope together, rerun the checks, and return for approval. (2026-11-30T20:21:40Z, **Mode:** chat)

## Consolidated Summary Confirmation

- Boundaries (Q1): four contracts. The shared messages (owned by `GridContract`, which owns message semantics), the command line process, the WebAssembly bridge and the recorded-response files. The other three reference those messages and define only their own boundary rules. Affected recorded examples are updated alongside any contract change.
- Wire format (Q2, Q14): UTF-8 JSON, one document per request, result or error on the command line and the bridge; recorded files embed the same messages; the native Rust entry point uses typed equivalents with the same meaning and may accept a typed request directly. JSON integers for meter numerator and denominator, beat-grouping entries, divisions, sample rate, start bar, bar count, and bar and beat-span indices. Decimal strings for the tempo, frame addresses and frame counts, and every numerator and denominator of an exact fraction. The version is one string such as `"0.1"`.
- Exact values (Q3): fractions are `{ "numerator": "…", "denominator": "…" }` in lowest terms with a positive denominator and `0/1` for zero. A time position is a whole-frame address plus a fractional remainder; its musical coordinate is bar, beat span and an exact fraction of that span; its elapsed time is an exact fraction of a second. The viewer subtracts the exact viewport origin before projecting to pixels.
- Result shape (Q4): the version, the compact frame range, bars and beat spans, one ordered list of exact positions (each lists its requested divisions in ascending order) and unavailable spans with reasons. The U1 viewer request returns the half-beat once at frame 12,000 with memberships `[2, 4, 6]`. An empty division list still returns the range and ruler structure.
- Integer-frame rule (Q5, Q15): nearest frame, exact halves to the later frame (`24,000/7` frames maps to 3,429; `82,687.5` maps to 82,688). It is opt-in: an optional `frameRounding: "nearest"` adds `nearestFrame` as a decimal string to each position, and it is omitted otherwise. The exact coordinate, neighbouring frames and range membership are unchanged, and range membership keeps the settled half-open rule.
- Versioning (Q6): starts at `0.1`; a request names an exact version; an unsupported version reports the supported set; unknown request fields are refused and callers ignore unknown result fields; additive schema changes raise the minor number; the owner explicitly declares `1.0`, after which breaking changes need a new major version.
- First slice (Q7): the full request shape from U1 at 120 quarter-note BPM, 4/4 grouped 1+1+1+1 and 48 kHz from bar 1. Two cases: one bar with divisions {5, 6}, and two bars with {2, 3, 4, 5, 6}, with division sets compared after deduplication. Any other valid request returns `not-yet-supported`. U2 expands support and keeps U1's approved success examples valid.
- Limits (Q8, Q16): tempo of 6 whole and 6 decimal digits (digits counted as supplied, before normalization), sample rate 1,000,000 Hz, start bar 1,000,000, 10,000 bars, division 1,000,000, 64 supplied divisions before deduplication, 200,000 distinct subdivision positions, and 1 MiB per encoded request at the command line and the bridge. Distinct positions are counted exactly by merging the ordered division streams and counting a shared tick once, rejecting as soon as the count reaches 200,001, before the result is allocated. The maximum magnitude for normalized exact integer components is `2^127 − 1`; a required value above it returns `unrepresentable-value`. An intermediate product may exceed that bound even when the reduced result fits, so checked arithmetic with reduction or wider intermediates preserves valid exact results. One-frame eligibility and the result-size budget are separate checks, and each limit and the first value beyond it is tested.
- Errors (Q9): one structured error with a stable lowercase code, a plain-language message and the details that apply. The 1 MiB cap is enforced before parsing, then the document, the version, unknown fields, and the fields in the order tempo, counted note, meter, beat grouping, sample rate, start bar, bar count and divisions (field-specific limits are checked during field validation), then derived-value and result-size limits, then U1 support. A supported error-envelope version is used when the requested version is missing or unsupported, and the requested version is included separately when it can be read. Codes: `malformed-request`, `invalid-field`, `unsupported-version`, `limit-exceeded`, `unrepresentable-value`, `not-yet-supported`, `internal-failure`. Oversized input returns `limit-exceeded` and empty input returns `malformed-request`.
- Command line tool (Q10, Q11): exit `0` for success, `1` for internal failure, `2` for request failures (malformed input, unsupported versions, exceeded limits, unrepresentable values and `not-yet-supported`). It reads one UTF-8 JSON document from standard input through end of input (trailing JSON whitespace allowed, byte limit enforced while reading). On success it writes one newline-terminated result to standard output and leaves standard error empty; on failure it writes one newline-terminated structured error to standard error and leaves standard output empty.
- Tempo text (Q12): whitespace inside the string, signs, exponents, `.5` and `5.` are refused; leading and trailing zeros are accepted within the digit limits; `133.3` is exactly 1333/10.
- Timeouts and retries (Q13): no automatic timeouts or retries in the contract; a caller may resubmit the same deterministic request; if WebAssembly initialization fails, the browser-facing adapter reports `internal-failure` in the shared error shape so the viewer applies its agreed recovery behaviour.
- Review changes (Q17, owner's decisions; where they differ from a bullet above, they prevail):
  - Error classification: invalid UTF-8, invalid JSON, empty input, or a root value that is not a request object is `malformed-request`. A missing required field, a wrong JSON field type, an unknown field or an invalid field value is `invalid-field`, with the field path. A well-formed value above a documented input limit is `limit-exceeded`. A required exact result beyond the normalized representation bound is `unrepresentable-value`. For `version`, `"99"` is an invalid field value (`invalid-field`) and `"99.0"` is well formed but unsupported (`unsupported-version`). The schema and the prose agree, with an example for each case.
  - One owner for encoded-request validation: `GridContract` owns the shared byte-limit policy, document parsing, version check and unknown-field check, as one shared decoder with the shared error rules. The command line tool enforces the byte cap while reading standard input, the browser bridge enforces the same UTF-8 byte cap at its boundary, and both use the shared decoder. `EngineApi` handles typed and decoded requests through the same semantic validation path, so a typed Rust call starts at semantic validation.
  - Internal handoffs: the selection-cleared notice from U6 `Navigation` to the input owned by U5 `Messages` is documented; so is how the viewer consumes a recorded result, reports its source (live, or recorded with the example name) and handles a missing match. Every remaining unit edge is checked and labelled a data interface, a test dependency or a build dependency.
  - What the limits count: the 200,000 budget is the maximum length of `positions` after exact deduplication (span starts included), checked before that list is allocated. Ruler data is bounded by the requested bar count (at most 10,000) and the maximum number of beat groups per bar (at most 32, the meter numerator). Unavailable spans are documented as bounded when `positions` is empty. The `2^127 − 1` boundary is tested directly in the exact-value layer, because no legal wire request can reach it; reachable request-limit tests stay at the public interfaces.
  - Examples and vocabulary: `82,687.5` frames rounds to 82,688 in an example when conversion is requested. U1 accepts the optional `frameRounding: "nearest"` on both supported requests and returns the same integer in `nearestFrame` for its on-frame positions. The public `rule` and `limit.name` identifiers are defined in the contract. N stays open for browser design within Functional Design.
- Details I propose to complete these decisions (confirm or correct):
  - Unavailable spans are written once per division and beat-group number, with no bar number, and apply to every bar in the range. With one tempo and one meter for the whole timeline, a group has the same length in every bar, so availability never differs between bars. That bounds them to at most 64 divisions times 32 groups, 2,048 entries.
  - When `frameRounding` is requested, the bar and beat-span boundary points in the ruler also carry `nearestFrame`, so bar 2 starting at 82,687.5 frames shows 82,688. A second example, the first 1/5 tick at 128 BPM and 44.1 kHz (4,134 and 3/8 frames), shows nearest giving 4,134 where "the first frame at or after" would give 4,135.
  - Check order: the decoder checks the size cap, then UTF-8, JSON and the root object (`malformed-request`), then the version (missing, wrong type or not `major.minor` is `invalid-field`; well formed but unsupported is `unsupported-version`), then unknown fields, then the shape of every field in the fixed order (missing, wrong type, a number that is not a whole number). Semantic validation then checks field values in the same order (rules first, then limits), then derived values and result size, then U1 support. A whole number of any size is read exactly, so one above a limit is `limit-exceeded`; a number with a fraction or exponent where a whole number is required is `invalid-field` with the rule `whole-number`.
  - The error's `version` is the requested version when it is supported, and otherwise the highest supported version.
  - Public `rule` names: `required`, `wrong-type`, `unknown-field`, `version-format`, `whole-number`, `positive-whole-number`, `tempo-text`, `greater-than-zero`, `allowed-value`, `allowed-range`, `grouping-sum` (for `invalid-field`); `not-utf-8`, `not-json`, `empty-input`, `not-an-object` (for `malformed-request`); `exact-value-bound` (for `unrepresentable-value`); `first-slice-subset` (for `not-yet-supported`); `engine-failure`, `wasm-start-failure` (for `internal-failure`).
  - Public `limit.name` values: `request-bytes` (1,048,576), `tempo-whole-digits` (6), `tempo-decimal-digits` (6), `sample-rate` (1,000,000), `start-bar` (1,000,000), `bar-count` (10,000), `division` (1,000,000), `divisions-per-request` (64), `positions` (200,000) and `exact-integer-magnitude` (`2^127 − 1`).
  - Selection-cleared notice: `Messages` owns an input that accepts a reason, either `update-changed-grid` (a successful update with changed settings or range) or `row-removed`; `Navigation` supplies it when reconciliation clears the selection, and `Messages` owns the wording ("Nothing selected yet" and the reason).
  - Recorded results: in recorded mode `GridSession` asks `RecordedResponses` for the record matching the request. A record's expected outcome is used as if the bridge had returned it, and the displayed grid carries its source (`live`, or `recorded` with the example name) for the inspector and the banner. A miss is not a contract error: `GridSession` keeps the current grid and `Messages` reports "No recorded response matches these settings".
- Second-round review changes (Q18, owner's decisions; where they differ from a bullet above, they prevail):
  - Staged validation: U1 speaks the agreed `0.1` contract from the start and implements the shared decoder checks for request size, UTF-8, JSON, version, unknown fields and basic field shape. It answers the two agreed cases and accepts the optional `frameRounding: "nearest"` on both. A request that passes U1's checks and falls outside those cases returns `not-yet-supported`. The contract and `unit-of-work.md` both say that U1 has not established full semantic validity. U2 completes field validation, general grid generation, and the derived-value and result-size checks.
  - Response schemas: the boundary-point schema accepts `nearestFrame` when rounding is requested, and every response schema allows callers to ignore unknown fields. Request schemas stay strict. The examples are validated against the schemas, not only parsed.
  - Fixtures: typed request and result pairs serve the cross-surface grid checks and the viewer's recorded mode. A separate kind of raw-input case lets boundary tests supply raw JSON text or bytes for malformed JSON, invalid UTF-8, wrong field types and unknown fields. Oversized input is generated in the test.
  - Remaining gaps: the order of checks within tempo and within beat grouping is specified; the meter denominator schema has the integer type; the error-detail table matches the examples; the maximum frame address is corrected to about 6.2 × 10^22; `EngineApi`'s mapping to `unrepresentable-value` is tested directly with a supplied boundary error; duplicate JSON keys are `malformed-request` with the rule `duplicate-key`; a beat-span start that no eligible requested division reaches stays in the ruler and is not added to `positions`; the U6→U5 build dependency and the U2→U1 test dependency are recorded.
- Details I propose to complete these decisions (confirm or correct):
  - "Basic field shape" in U1 means all of decoder step 5: a missing required field, a wrong JSON type (including `null`) and integer-token spelling (`1.0`, `1e0` give `whole-number`). The rules and limits on field values (tempo text, allowed values, positive whole numbers, grouping sum, the input limits) belong to U2. So in U1 a well-formed request that is outside the two cases returns `not-yet-supported`, even if its values are invalid; for example a tempo of `abc` returns `not-yet-supported` in U1 and `invalid-field` from U2. U1's success results stay valid in U2. `not-yet-supported` fixtures recorded in U1 may be superseded in U2.
  - Order within tempo (U2): the text syntax (`tempo-text`), then the whole-digit limit, then the decimal-digit limit, then `greater-than-zero`. Order within beat grouping (U2): each entry below 1 in order (`positive-whole-number`), then the sum against the numerator (`grouping-sum`, which also covers an empty list).
  - The `unavailableSpans` and `positions` rule for a beat-span start: it is in `positions` only when at least one requested division is available in that span, and then every available requested division reaches it. It is always in the ruler.
  - Raw-input cases: each has a `name`, a `description`, an `input` that is either `{ "text": "<JSON text>" }` or `{ "bytesHex": "<bytes as hex>" }` (for input that is not valid UTF-8), and an `expected` error. They are used only through the command line tool and the bridge, because a typed Rust call has no encoded input. They are not consulted by the viewer's lookup. `RecordedResponses` (U4) owns both fixture formats.
  - The meter denominator schema is `type: integer` with the allowed values 1, 2, 4, 8, 16 and 32.
  - The error-detail table lists, for each code, the fields beyond the always-present `kind`, `version`, `code` and `message`, as the examples show them.
- Third-round review changes (Q19, owner's decisions; where they differ from a bullet above, they prevail):
  - Preserving U1 successes: U2 continues to accept every request that succeeded in U1. So U1 enforces the tempo digit limits on the tempo text as supplied, before normalizing it, and the 64-entry division limit before removing duplicates. `0000000120` and 65 division entries that reduce to {5, 6} return `limit-exceeded` in U1, as in U2. Those two regression cases are added. All other semantic validation stays in U2.
  - Large integers: the decoder preserves the original integer token, or an exact representation of it, until the field-limit check. A correctly spelled positive integer above a documented maximum returns `limit-exceeded` for that field even when it is too large for the native request type. `99999999999999999999999` in `sampleRate` is a test case.
  - Validation precedence: for tempo, syntax, then the whole-digit limit, then the fractional-digit limit, then positivity, so `0.0000000` returns `limit-exceeded` with `tempo-decimal-digits`. For beat grouping, the entries are validated in order before the sum is checked, so `[0, 3]` in 4/4 fails at `beatGrouping[0]` with `positive-whole-number`. The contract and U1's scope are updated together.
- Details I propose to complete these decisions (confirm or correct):
  - U1 counts the tempo digits only when the tempo text has the form digits with an optional decimal point and digits. Any other tempo text passes steps 1 to 5 and returns `not-yet-supported` in U1, and `invalid-field` (`tempo-text`) from U2. The two U1 limit checks run in the fixed field order: the tempo digit limits (whole, then fractional) first, then the 64-entry division limit, then the recognition of the two cases.
  - A very large integer in a field whose limit U1 does not enforce (for example `99999999999999999999999` in `sampleRate`) still reaches the end of step 5 as an exact value. In U1 it returns `not-yet-supported`, because it is outside the two cases. The `sampleRate` test that expects `limit-exceeded` with `limit.name` `sample-rate` runs from U2; the U1 test expects `not-yet-supported`.
  - The encoded-request decoder preserves large integer tokens (or an exact representation) long enough to classify them correctly. The typed Rust API applies the same semantic limits to the values its types can represent; it may use bounded integer types and does not need to carry raw JSON tokens or arbitrary-size integers (owner's correction). The Rust representation itself stays a Functional Design choice.
  - The heading of step 6 says "in the order given for each field" in place of "rules before limits within a field", because the owner's tempo order has a limit before a rule (positivity).
  - The new regression cases and examples: `0000000120` (`tempo-whole-digits`), 65 entries reducing to {5, 6} (`divisions-per-request`), `0.0000000` (`tempo-decimal-digits`), `[0, 3]` in 4/4 (`positive-whole-number` at `beatGrouping[0]`) and `99999999999999999999999` in `sampleRate`.
- Still open: N, which browser design decides within Functional Design, and the selected bar count must satisfy both the browser's bound and the contract's request limit. Nothing else from the contract decisions remains open.

Does this all look correct before I generate the artifacts?

- Looks correct
- Request changes

[Answer]: Looks correct
