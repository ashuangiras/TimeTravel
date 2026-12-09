# Contract 0.6 proposal: pre-roll and signed positions

One proposal for the owner's approval, with the implementation plan in `code-generation-plan.md` beside it. Nothing in code, tests or fixtures is edited until both are approved. It reuses the approved Tier 2 design (`aidlc/spaces/default/intents/261208-tier2-time-structure/`, in particular `inception/units-generation/tier2-roadmap-and-first-increment.md` section 3 for the P1, P2 and P3 comparison, and `inception/contract-design/contract-summary.md` for the bound rules) and the shipped 0.5 evidence (`main` = `origin/main` = `a040fae7abfaba500bd3802218f559bb4f94ad30`).

## 1. Recommendation in one paragraph

**Ship contract 0.6 with signed time and bars before bar 1, bounded to 1,000 bars: option B below.** Bar 1, beat 1 stays at frame 0, so every existing frame, coordinate and answer is unchanged. Bar 0, bar −1 and so on exist with the same bar length, down to bar −999 (a new limit, `pre-roll-bars` = 1,000). Frames, seconds and bar numbers may be negative in all ten operations, in requests that name `"0.6"` only. A **pickup measure is not in this release**: it can be added later as one optional field without changing anything here. Requests that name 0.1 to 0.5 behave exactly as they do today, including every `before-origin` and `positive-whole-number` refusal. The shipped 0.5 build is frozen as a hash-verified baseline in the first commit of the branch, in the same delivery.

## 2. The three options, with one example

**The example (used for every option).** 120 quarter-note BPM, 4/4 grouped 1+1+1+1, 48 kHz: a beat is 24,000 frames and a bar is 96,000 frames. A caller has a song with a **one-beat pickup** that sounds on the fourth beat of the bar before bar 1, preceded by **one bar of count-in clicks**. The caller wants: (1) the musical coordinate of frame −24,000; (2) the beat ticks of the count-in bar and the pickup bar; (3) every half-beat tick in the window [−48,000, 48,000); (4) bar 1 beat 1 moved back by one beat; (5) frame −24,000 at 44.1 kHz.

| | **A. Signed time only (P1)** | **B. Signed time, bar 0 and negative bars (P2)** | **C. Pickup measure** |
|---|---|---|---|
| Idea | frames, seconds and remainders may be negative; bars stay 1 and up | the time axis is signed and the bars before bar 1 exist with the same length | a request names a pickup length; either frame 0 moves (C1, "moved origin") or bar 0 is truncated (C2, "short bar 0") |
| Where frame 0 is | start of bar 1 beat 1 (as today) | start of bar 1 beat 1 (as today) | C1: start of the pickup, so **bar 1 is at 24,000**; C2: start of bar 1 beat 1 (as today) |
| Do existing bar-1 frames keep their values? | yes | yes | C1: **no** when the new field is set (every frame moves by 24,000); C2: yes |
| (1) frame −24,000 as a coordinate | **no coordinate exists**: the result needs an optional `coordinate`, or the request is refused | bar 0, span 4, fraction 0 | C1: frame −24,000 does not exist (the pickup note is frame 0); C2: bar 0, span 1, fraction 0 (bar 0 has one span) |
| (2) ticks of the count-in bar and pickup bar | **impossible**: no grid tick before frame 0 | yes: `grid` with `startBar` −1 and `barCount` 2 gives bars −1 and 0 | C1: the count-in bar cannot exist; C2: yes, with a one-span bar 0 |
| (3) window [−48,000, 48,000), division 2 | only the ticks from 0: 4 of the 8 (0, 12,000, 24,000, 36,000) | all 8, across zero: −48,000, −36,000, −24,000, −12,000, 0, 12,000, 24,000, 36,000 (coordinates bar 0 span 3, 3 and 1/2, 4, 4 and 1/2, then bar 1) | C1: n/a; C2: the ticks of the short bar 0 (no tick at −48,000 or −36,000 in bar 0) |
| (4) bar 1 beat 1 offset by −1 beat | a time (−24,000), no coordinate | bar 0, span 4, fraction 0 | C2 as above |
| (5) −24,000 at 44.1 kHz | works: frame −22,050 | works | works (C2) |
| New field | none | none | **one** (the pickup length) |
| Result shape change | `coordinate` becomes optional (every consumer must handle its absence) | `bar` fields may be 0 or negative (no field is optional) | C1: a new origin concept; C2: bar 0 has fewer spans |
| `before-origin` | gone for offsets and unphase, but the answer has no coordinate | gone (replaced by `pre-roll-bars` far below zero) | stays for C1 |

**Why not A.** A cannot place a tick or a coordinate before bar 1, so it answers only conversions; its `coordinate` becomes optional in every result, which is a result-shape change as large as signing `bar`, for far less use. **Why not C1.** It silently changes the meaning of every frame for a request that opts in, and has no negative time, so no count-in. **Why not C2 now.** It is B plus one field and a truncated bar 0, so it can be added later without a break: the frames are identical, only the span numbering of bar 0 differs. **B** is the smallest scope that gives a caller a coordinate and a tick before bar 1.

## 3. The recommended scope, exactly

**The model.** Bar `b` (any integer from −999 to 1,010,000) starts at `(b − 1) × B` frames, `B` being the bar length. Bar 1 beat 1 is frame 0. Every bar has the layout of the request's one timeline (tempo, meter, grouping, rate); there are no maps. A time on a bar line belongs to the later bar, as today (so frame 0 is bar 1 span 1, and −96,000 is bar 0 span 1).

**The new limit.** `pre-roll-bars` = 1,000: at most 1,000 bars lie before bar 1 (bars 0 to −999). The lowest addressable time is the start of bar −999, −1,000 × B frames. It is a written limit for a bar number, and a derived limit for a time (it is judged after the time has been located).

**The gate.** One place decides it: `ContractVersion::position_domain()` (the `tempo_forms()` pattern of 0.5), read by the decoder and by `validate_*` for decoded and typed requests alike. A request that names 0.1 to 0.5 gets today's errors for a negative or zero bar (`positive-whole-number`), a signed frame or seconds text (`decimal-text`) and a time before bar 1 (`before-origin`, at 0.3 to 0.5 only), with that request's version. `tempo_forms()` is extended so that a ratio tempo is still valid at 0.6 (the fall-back arm the 0.5 review warned about).

### 3.1 Which operations and fields accept or return negative values (0.6 only)

| Operation | Request fields that accept a negative value | Result fields that may be negative |
|---|---|---|
| `grid` | `startBar` (−999 to 1,000,000; 0 allowed; `barCount` unchanged at 1 to 10,000) | `range.startBar`, `range.firstFrame`, `range.endFrameExclusive`, `bars[].bar`, `bars[].start`, `bars[].end`, `beatSpans[]`, every position's `coordinate.bar`, `time.frame`, `frames`, `nearestFrame`, `elapsedSeconds` |
| `resolve` | `points[].bar` | each point's `coordinate.bar`, `time.frame`, `frames`, `nearestFrame`, `elapsedSeconds` |
| `reexpress` | `points[].coordinate.bar`; `points[].frame` (signed text) | `elapsedSeconds`, each rate's `frame`, `frames`, `nearestFrame` |
| `locate` | `times[].frame` (signed text); `times[].seconds` (signed numerator) | the located `coordinate.bar`, `time`, `elapsedSeconds`, the residual and distance (already signed since 0.3) |
| `offset` | `items[].from.bar`; `items[].by.amount` (already signed since 0.3), so the target may be before bar 1 | the target's `coordinate.bar`, `time`, `elapsedSeconds` |
| `window`, `count` | `window.firstFrame`, `window.endFrameExclusive` (signed text) | positions as in `grid`; `window.firstFrame`, `window.endFrameExclusive`; `frameCount` stays non-negative |
| `phase` | `anchor` and `points[]` instants: `coordinate.bar`, `frame`, `seconds` | `points[].coordinate.bar`; `cycle` (already signed) |
| `unphase` | `anchor`; `items[].cycle` (already signed); a position below zero is now allowed | positions' `coordinate.bar`, `time`, `elapsedSeconds` |
| `coincidence` | `anchor`; `count` unchanged (0 to 1,000, forward from the anchor) | points' `coordinate.bar`, `time`, `elapsedSeconds` |

**Stays non-negative in every operation:** `remainder` (always the part of a frame in [0, 1), so a negative frame is written as floor plus remainder: −3,428 4/7 is frame −3,429, remainder 3/7), a coordinate's `fraction` in [0, 1), `span`, `divisions`, `sampleRate`, `sampleRates`, `barCount`, `count`, cycle lengths, `frameCount`, `cycleFrames`, periods, and every `unavailableSpans` entry. A signed integer on the wire is canonical text: an optional `-` and digits, no `-0`, no `+`, no leading zero (rule `decimal-text`, the 0.3 signed-numerator rule). A `bar` is a JSON number as today and may be 0 or negative at 0.6. A signed seconds value is `{numerator: "-1", denominator: "96000"}` with the denominator at least 1. Magnitudes keep the existing bound, 2^127 − 1, as written (`unrepresentable-value`, at the item's own path).

### 3.2 Half-frame ties

The rule is **unchanged and now pinned for negatives: an exact half goes to the later (greater) frame**, that is `nearest(x) = floor(x + 1/2)` (`exact.rs:298` already says so; it is untested below zero). So −1/2 → 0, −3/2 → −1, +1/2 → 1. Two reasons for keeping it rather than "half away from zero": it keeps `nearest(t + k) = nearest(t) + k` for every whole `k`, so a window tiling by `nearest-frame` is the same on both sides of zero, and it changes no existing answer. The viewer's display rounding (half away from zero) is a display matter and does not change. Concrete cases, in the fixtures:

- **A window fixture at a real tie: 40 BPM, 4/4 grouped 1+1+1+1, 1 Hz, division 1** (the beat spans themselves). A quarter note is 1.5 frames and a bar is 6 frames, so bar 0 starts at −6 and its beats start at −6, −4.5, −3 and **−1.5**. The tick at −1.5 (bar 0, span 4, fraction 0) is frame −2 with remainder 1/2, and its nearest frame is **−1** (`floor(−1.5 + 1/2)`). With `assign` `time` it is in the window **[−2, −1)** (floor −2) and not in [−1, 0); with `nearest-frame` it is in **[−1, 0)** and not in [−2, −1). Each of those two windows holds exactly that one tick, and the adjacent windows hold none of it.
- **A direct rounding test of −0.5 → 0** (a `reexpress` point at frame −1 with remainder 1/2: nearest frame 0), beside −1.5 → −1 and +0.5 → 1, and the translation property `nearest(t + k) = nearest(t) + k`.

### 3.3 Windows crossing zero, and the new endpoint

A `window` or `count` selects ticks by exact time in the half-open range `[firstFrame, endFrameExclusive)`, exactly as in 0.4, with both bounds signed. The ranges [−96,000, 0) and [0, 96,000) tile: every tick is in exactly one, and the tick at time 0 is in the second (it is bar 1 span 1). The tick count and the 200,000-position limit are unchanged, and nothing is built outside the range. The **lowest window start** mirrors the highest end: `firstFrame` may not be below ⌊−1,000 × B⌋ for `assign` `time`, nor ⌊−1,000 × B + 1/2⌋ for `nearest-frame`; a lower start is `limit-exceeded`, limit `pre-roll-bars`, at `window.firstFrame`. The order inside `window` is: the order of the two bounds (`allowed-range`), then the lowest start, then the highest end (`bar-number`), as the existing checks run.

### 3.4 When `before-origin` still applies

**At 0.3 to 0.5 only, exactly as today** (an `offset` target before bar 1, an `unphase` position before the origin). At 0.6 it is never raised: a target below zero is answered with its coordinate, and a target below the start of bar −999 is `limit-exceeded`, limit `pre-roll-bars`, at the same path (`items[i].by`, `items[i].cycle`, `times[i]`, `points[i]`, `anchor`, `window.firstFrame`; a coordinate's own `bar` below −999 at its `bar` path, `startBar` at `startBar`). The rule name stays in the vocabulary for the earlier versions.

### 3.5 What this release does not do

A pickup or origin field; a first bar number other than 1; more than 1,000 bars of pre-roll; tempo and meter maps; the public exact-arithmetic crate; viewer adoption (the viewer keeps sending 0.1 decimal requests); rounding rules other than the tie rule above; any change to the tempo grammar.

## 4. Compatibility with 0.1 to 0.5

- **Behaviour.** No request that names 0.1 to 0.5 changes, including every refusal of a negative or zero bar, a signed frame or a time before bar 1. The replay evidence is the five frozen records (0.1 to 0.4, and the new 0.5 baseline), **replayed as written** (naming their own version; every line equal to its record, with the exceptions of E1 below) and **rewritten to 0.6** (the version swapped; every line equal to its record with only the version changed, with the exceptions of E2 and E3 below).
- **The exception inventory** (the exact lists are built by the mechanical inventory in Step 2 of the plan and are asserted equal to the lists in the tests, so a changed line cannot hide; each is compared exactly and never skipped). Three kinds, kept apart:
  - **E1, supported-version-list changes** (the answer lists one more version): the six recorded lines of the 0.1 to 0.4 records plus the 0.5 baseline's own `raw/version-99-0`; the two live raw fixtures `version-99-0` and `unsupported-version-0-9`; every test that lists five versions or uses `"0.6"` as an unsupported probe (the probe moves to `"0.7"`). Each recorded line is compared with its recorded text with two substrings replaced, each once.
  - **E2, a probe that named 0.6 and is now valid (a result change, not a list change).** `fixtures/contract-0.5/raw/tempo-ratio-at-0-6.json` names 0.6 and expects the unsupported-version error. The live fixture is **retargeted to `0.7`** (its request differs from the original only in that version string, asserted; its expected answer is the six-version unsupported error; its manifest line changes). The **original request bytes are preserved**: the baseline record (commit 1) holds their SHA-256 beside the recorded answer of the unchanged 0.5 build (the 0.5 build refused 0.6), and the replay test carries the original request as a literal, asserts its SHA-256 equals the recorded digest, and asserts **separately** that the 0.6 build answers those exact bytes with the committed result `fixtures/contract-0.6/grid/tempo-ratio-original-probe-at-0-6.json`, derived by the independent model (a grid result for 400/3 naming 0.6: the 0.5 ratio answer with `"version":"0.6"`). That result is never mixed into the supported-version-list changes of E1; a test asserts that the live fixture's digest differs from the recorded digest for this one label and for no other.
  - **E3, nonnegative inputs whose derived target was `before-origin`, and other position-domain refusals.** When a recorded request is rewritten to 0.6, a line whose answer was a refusal of the position domain now has a different answer. Found mechanically from the recorded answers (`before-origin`; `positive-whole-number` on a bar or `startBar`; `decimal-text` on a signed-capable field): in the frozen records today **`raw/offset-before-origin`** (0.3 record: an offset from bar 1 whose target lies before bar 1, **all inputs nonnegative**) and **`raw/unphase-before-origin`** (0.4 record: an unphase position before the origin), plus the zero-bar and signed-text raw cases the Step 2 search finds, plus the same classes in the new 0.5 baseline's probes and generated requests (a generated `offset` or `unphase` whose target falls before bar 1 is caught the same way). Each is **still replayed as written at its own version** (same refusal), and excluded from the version-rewrite replay with an explicit expected 0.6 outcome from the model (an `offset` or `unphase` result with a coordinate at bar 0 or below, or the new `pre-roll-bars` refusal), committed under `fixtures/contract-0.6/`. The replay test asserts that the excluded set equals the listed set.
  A request that names `"0.6"` is valid by definition.
- **Rust API.** The typed API has to carry signs: `TypedCoordinate.bar` and `TypedGridRequest.start_bar` become `i64`, frames and `TypedWindow` bounds `i128`, and `TypedInstant::Seconds` a signed fraction. **This is a source-breaking change for Rust callers of the typed entries** (the crates are unpublished and make no stability promise, `docs/api.md`). A typed request that names anything but 0.6 and carries a negative value gets exactly the error the JSON request gets.
- **CLI and bridge.** No source change expected beyond tests and doc comments: both carry the engine's text.

## 5. The bounds, re-derived

The largest frame address is still the end of the last bar, about 6.2054 × 10^23 at 1/9,999,999 with the thirty-second note, meter 32/1, 1 MHz and bar 1,010,000 (the 0.5 corner, 2.74 × 10^14 below 2^127 − 1). Pre-roll adds at most 1,000 bars on the negative side, which is below that by three orders of magnitude, so the bound statement does not change; the signed minimum is −1,000 × B and the bound on a written value stays the magnitude 2^127 − 1. A required exact output above the bound is `unrepresentable-value` as today. This is evidence from the corner search and a derivation, not a proof; the plan adds a committed corner test at the pre-roll floor (it also closes the 0.5 review finding R-02).

## 6. Baseline, data and the cap decision

**The 0.5 baseline (first commit).** A new capture test `compat_0_6.rs` (the `compat_0_5.rs` pattern) refuses to run unless the four `src` trees equal those of `a040fae7`: contract `266817839a773ce7b93f40bcccac597da67f6709`, engine `8e2032d3e3365e059e3af6aa5f835a4f5e776f0d`, CLI `c2aea115e452532494ebae9a661520e04566ef24`, bridge `688b065a9cd364003f3900d1b5b81e990d1694c1`. It records the unchanged 0.5 build's answers to: **(a)** the 93 `contract-0.5` fixtures (length, SHA-256 and, for errors, text, **plus the SHA-256 of each request's bytes**, so a later change of a live fixture file is detected and the original request is replayed from a literal, see E2); **(b)** a seeded set of ratio-tempo requests across all ten operations (requests stored in the record's own jsonl); **(c)** a seeded set of 0.5 requests that name a zero or negative bar, a signed frame or seconds, or **a nonnegative input whose derived target lies before bar 1** (the probes the gate must keep refusing exactly). Same delivery as pre-roll: there is no dependency that needs a separate release, because the capture needs only an unchanged `src` tree and the first commit has none of the changes.

**Measured and estimated bytes.** The record of (a) is measured: 93 cases, 47 results and 46 errors, **21,982 bytes** (computed from the real answers of the shipped CLI), plus about 6,000 bytes for the 93 request digests. The rest uses the measured averages of the 0.4 record (a generated request 375 bytes; an outcome line 99 bytes for a result, plus the error text, about 250 bytes, for an error).

| Baseline option | Content | Bytes |
|---|---|---|
| S | (a) + 100 ratio requests (10 per operation) + 50 negative probes | about 111,000 |
| **M (recommended)** | (a) + **200** ratio requests (20 per operation) + 50 negative probes | **about 159,000** |
| L | (a) + 400 ratio requests + 80 negative probes | about 276,000 |

**New pre-roll data (estimate).** B2's 93 fixtures were 106,816 bytes and its scripts and manifest 48,380. Pre-roll touches ten operations, signs and crossings: about 110 to 130 fixture files (100,000 to 130,000 bytes) and about 55,000 bytes of model, generator and manifest, **about 190,000 bytes at the upper estimate**, plus about 3,000 of documents.

**The cap.** Test data is 1,994,803 bytes against the 2,000,000 cap (5,197 spare). The baseline alone does not fit, so the cap cannot stay. **Decision: a 2,400,000-byte total test-data cap for this delivery, with baseline M and the fallback below.** Baseline M plus the upper estimate of the new data is about 1,994,803 + 159,000 + 190,000 + 3,000 = **about 2,347,000 bytes, about 53,000 under the new cap**. Rules: measure the baseline before committing it (as in B1) and reserve 193,000 bytes for the new data; if M does not fit under the reserve, use S; if S does not, stop and bring the measured totals; **stop if the total would pass 2,400,000**; 150,000 bytes of new data is a reporting threshold, not a stop. The rejected alternatives: keeping 2,000,000 (impossible: the baseline alone is 28,000 bytes at the minimum), and raising to 2,500,000 for baseline L (spends 100,000 more bytes for no extra class of evidence).

## 7. Roadmap items that are not prerequisites

- **Tempo and meter maps** are not needed: pre-roll extends the one timeline to the left. When maps come, a segment start is already a signed position, so this design makes them easier; it does not require them.
- **The public exact-arithmetic crate** is not needed: the signed work happens inside `exact.rs` and the engine API, and a crate extraction later is a Rust-only move. Doing it now would add a second public sign domain to design in the same release.

Both stay on the roadmap.

## 8. Decisions this approval makes

1. Option B, bounded: signed time and bars −999 to 1,010,000, bar 1 at frame 0; the pickup measure deferred; no first-bar-number field. The 1,000-bar limit `pre-roll-bars`, with the paths listed in 3.4.
2. The tie rule `floor(x + 1/2)` pinned for negatives, shown by the 40 BPM / 1 Hz / division 1 window fixture (the tick at −1.5 frames: window [−2, −1) for `time`, [−1, 0) for `nearest-frame`) and the direct −0.5 → 0 rounding test.
3. Version 0.6 and the single gate; 0.1 to 0.5 unchanged; the typed API widened: **the Rust typed-API migration note stays explicit** (`TypedCoordinate.bar` and `TypedGridRequest.start_bar` to `i64`; frames, `TypedWindow` bounds and `TypedInstant` seconds to signed types; stated in `docs/api.md` and the checkpoint as a source-breaking change for Rust callers).
4. The 0.5 baseline in the same delivery, option M, with the fallback ladder S then stop, and a **2,400,000-byte total test-data cap**.
5. The three kinds of exception, kept apart (E1 list changes; E2 the `tempo-ratio-at-0-6` probe, original bytes preserved and the new response asserted separately; E3 nonnegative inputs whose derived targets were `before-origin`, and the other position-domain refusals, excluded from the rewrite replay with explicit expected 0.6 outcomes).
6. The full checks run **once**, on the final candidate, in the same delivery as the baseline.

## Addendum (2026-12-09): the `reexpress` frame exception, accepted by the owner

A `reexpress` `frame` input names no bar. It is judged against the exact-value bound (2^127 - 1 in magnitude) only, so frame-only conversion may go earlier than the pre-roll floor. The floor applies to every operation that locates or addresses bars (coordinate bars, `startBar`, `locate` times, `offset` targets, `unphase` positions, `phase` and `coincidence` instants and anchors, window starts). Section 3.4's list of floor paths therefore has no `reexpress` frame path by design.
