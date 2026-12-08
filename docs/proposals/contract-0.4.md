# Contract 0.4: draft for approval (window, count, phase, unphase, coincidence)

**Status:** a draft, 2026-12-08, **revision 3 (the same day).** Revision 2 applied the owner's contract decisions 1 to 5, the section-size and live-scheduling requirements and the compatibility requirements. **Revision 3 applies the owner's acceptance of R-1 and R-2 and three further clarifications** (whole-frame windows against exact musical cuts; the metadata conditions; the native repeated-edit benchmark). Contract design only. Nothing is applied: no contract text, code, fixture, test, commit or push was changed. This file is the only addition, and it stays uncommitted until the owner decides. The implementation and verification plan is [section 10](#10-implementation-and-verification-plan); it waits for approval.

**Goal.** TimeTravel 0.4 answers exact timing queries over sample-sized windows, bars and sections, with bounded work, so that any consumer that prepares events ahead of playback can use it. The contract names no consumer.

**What changed in revision 3** (on top of revision 2, which is listed after it):

| Change | Where |
|---|---|
| **Accepted: `window` and `count` report only the touched unavailable spans** (R-1); **instants may be a coordinate, a frame or seconds, and `unphase` keeps its name** (R-2); **the derivation scripts are committed under `fixtures/derivation/` and stay outside `scripts/check.sh`** | 2.3, 2.5, 7, 10 |
| **Whole-frame windows against exact musical cuts**, shown with the bar line at 82,687.5 frames: sample-bin scheduling by `nearest-frame` assignment, and exact section selection by filtering a covering window on each position's exact time. The endpoint and tiling rules are unchanged; no new request field | 3.2, 6.1 |
| **The metadata conditions are explicit** and called the *supported cases* (`cycleFrames`, `loopCycles`, `loopFrames`, `periodFrames`, `periodSeconds`): absence does not mean a cycle is irregular. The 2+3+2+3 grouping is the example of a constant two-span duration that 0.4 does not report. `loopFrames` is described as a sample-aligned timing length, not as a statement about audible seams | 2.5, 2.7, 6.2 |
| **The native repeated-edit benchmark** reports the time to the first replacement window apart from the time to rebuild the remaining lookahead, with deadline misses for the first window against a stated budget; the "64 divisions with 240 divisors each" workload is replaced by a concrete, valid list of 64 high-divisor values (only five values up to 1,000,000 have 240 divisors) | 2.4, 5.4 |
| Fixtures: 111 new files (was 102); two existing files change, as before | 6, 5.2 |

**What changed in revision 2** (kept for the record):

| Change | Where |
|---|---|
| **Terminal-window rule.** Tick membership is restricted to exact source times in [0, *L*) (*L* the exact end of bar 1,010,000). The largest legal exclusive endpoint is ⌈*L*⌉ for `time` and ⌈*L* + 1/2⌉ for `nearest-frame`; a request beyond it keeps the range error. This replaces the first draft's rule (refuse an interval end above *L*), which refused the last rounded bin of a `nearest-frame` window | 2.3, 2.4, 3, 6.1 |
| **New fixtures for it:** the last tick, adjacent terminal windows with no gap or duplicate, and requests beyond the endpoint, on a timeline whose *L* is a whole number (TA) and one whose *L* is not (TF) | 6.1, 6.4 |
| `count` counts distinct exact ticks; two distinct ticks in one sample count twice (new fixture) | 2.4, 6.1 |
| The prose example of 7/8 grouped 2+2+3 is corrected: consecutive 2-span cycles are 48,000, 60,000 and 60,000 frames, then they repeat | 2.5, 6.2 |
| `coincidence`: `count` 0 returns the period alone even when the next occurrence is beyond the timeline; with a positive `count` the anchor is the first occurrence; `unit-mix` is documented as a 0.4 scope choice | 2.7 |
| **New:** section sizes (a bar, 8 bars, 32 bars), the intended execution model and the native scheduling-preparation measurement plan | 3.1, 5.4 |
| **New:** the implementation and verification plan | 10 |

**Based on:** the shipped 0.3 contract at commit `dc25b11ff9d99680704539a05133cb245bbf99ab` (verified at `6830163`; [wire reference](../wire-reference.md), [0.3 draft](contract-0.3.md)), the [substrate proposal](substrate-review.md) (sections 5.4 to 5.6, 7 and decisions D3, D7, D8), the 20 shared inverse fixtures in [`fixtures/inverse/`](../../fixtures/inverse/), and the acceptance cases WI3, WI5 and WI5c kept since the [0.2 draft](contract-0.2.md).

**What was checked.** Every number below was computed with exact rational arithmetic (Python `Fraction`) in a model written for this draft, kept outside the repository (the session folder: `model04.py`, `test04_window.py`, `test04_cycles.py`, `test04_terminal.py`, `fixtures04*.py`, `sizes04.py`). It implements each operation as specified here and, separately, by brute force. **No fixture expectation below was produced by the engine or by Rust code**: the expectations are the model's, and the plan ([10](#10-implementation-and-verification-plan)) keeps them independent of the engine. It checked:

- window enumeration against a brute-force scan of every tick of every overlapping bar, on 3,000 random windows (both membership rules); the exact count against the enumeration on the same windows; 800 random partitions into adjacent windows (no event lost, none repeated, counts add up);
- the tick sets against **the shipped 0.3 engine** (the release CLI, run read-only as an oracle: grid positions of the covering bars, filtered by exact time) on 240 windows, and the coordinate rule against the engine's `locate` on 480 times;
- 2,400 phase and unphase round trips in both directions, and 2,207 unphase targets against the engine's `offset` of the anchor by (cycle + phase) × length, in all five units;
- 400 random coincidence requests: the period against a brute-force search, every cycle at phase 0 at every point, and every point against the engine's `offset`. Where the engine refused a point it was for the bar limit, which this draft also specifies;
- **(revision 2)** the terminal rule on 776 random windows ending at the endpoint, under both rules (the enumeration equals a brute-force scan, the count equals the enumeration, and the windows tile with no gap or duplicate), and, on 800 random timelines, that **the last legal tick lies at least one frame before *L*** (the smallest distance seen was exactly 1 frame), so that its rounded bin never exceeds the endpoint minus one under either rule. That follows from the availability rule (a division's step is one frame or more) and is why the final bin of an endpoint window is always legal but never holds a tick ([2.3](#23-window));
- **(revision 3)** exact sections: on 600 random timelines and random fractional cuts [*a*, *b*), the covering window [⌊*a*⌋, ⌈*b*⌉) under `time`, filtered by each position's exact time, equals a brute-force selection of the exact section (22 ticks dropped at the start side and 19 at the end side over the run); the 2+3+2+3 grouping: every two-span cycle from 300 random anchors (any span, any fraction) is exactly 60,000 frames; and the concrete high-divisor workload of 5.4 against an independent count (the sum of Euler's φ over the denominators).

No test, check or build of the repository was run; the only repository file used is the existing release binary, as an oracle.

**Seen, inferred, proposed.** *Seen* is read in the repository or computed by the model. *Proposed* is this draft's text. *Inferred* is an estimate and is labelled. Names of Rust items and message wording are proposals, fixed in Functional Design as for 0.1 to 0.3.

---

## 1. Summary of the draft

| | |
|---|---|
| **Operations added** | `window` (the grid's ticks inside a half-open frame range), `count` (how many ticks that range holds, without building them), `phase` (cycle index and exact phase of an instant), `unphase` (the instant of a cycle index and phase: the inverse), `coincidence` (where cycles that share an anchor meet, and their period) |
| **Versions** | The five operations exist from version `"0.4"` only. 0.1, 0.2 and 0.3 behaviour is byte for byte unchanged, with two documented changes of expected answers ([section 5](#5-compatibility-and-verification)) |
| **Exactness** | Everything is an exact fraction. Membership in a window is decided by exact time. No result is ever rounded to a frame except the existing `nearestFrame` |
| **New limits** | `cycles-per-request` (16) and `coincidence-count` (1,000). `positions` (200,000) now also bounds a window. `points-per-request` (10,000) also counts `points` of `phase` and `items` of `unphase` |
| **New rule** | `unit-mix` (under `invalid-field`) |
| **New fixtures** | 111 new files (31 window, 13 count, 12 phase, 6 unphase, 11 coincidence, 38 raw-input) plus a frozen record of what the unchanged 0.3 build answers. Two existing fixtures change: `version-99-0` and `unsupported-version-0-9` |
| **Decisions** | The owner's decisions 1 to 5 and the acceptance of R-1 and R-2 are applied ([section 7](#7-decisions)). **No contract decision remains open.** Roadmap extras are in [section 9](#9-roadmap-extras-and-what-is-not-in-04) |

---

## 2. The draft contract text

Written to be applied to the contract summary the way the 0.2 and 0.3 texts were, after approval.

### 2.1 The envelope and the version rule

- `operation` keeps its meaning: optional, default `grid`, checked at step 3b. **Its allowed values depend on the request's version:** 0.2 `grid`, `resolve`, `reexpress`; 0.3 adds `locate` and `offset`; **0.4 adds `window`, `count`, `phase`, `unphase` and `coincidence`.** Any other string is `invalid-field`, rule `allowed-value`, field `operation`. The message names the set of the request's own version. A 0.4 request gets "Operation must be one of grid, resolve, reexpress, locate, offset, phase, unphase, coincidence, window or count."; 0.2 and 0.3 requests keep their messages ("…grid, resolve or reexpress." and "…grid, resolve, reexpress, locate or offset.").
- A 0.3 request that names one of the five new operations is refused exactly as today ([`operation-not-in-0-3`](../../fixtures/raw/operation-not-in-0-3.json) names `phase` and is unchanged). A 0.2 request that names any of them keeps the 0.2 error, and a 0.1 request keeps `unknown-field`.
- A 0.4 `grid`, `resolve`, `reexpress`, `locate` or `offset` request is the 0.3 request with the version `"0.4"`, and its result is the 0.3 document with `"version":"0.4"` and nothing else changed.
- Every result carries the version of its request, and an error found after the decoder identified a supported version carries that version (so a 0.4 error says `"0.4"`); an error found before carries `"0.1"` (D2, unchanged).
- **The supported versions become `0.1`, `0.2`, `0.3` and `0.4`.** Every still-unsupported version gets the updated list ([5.2](#52-the-two-existing-fixtures-that-change)).
- Result kinds: `window-result`, `count-result`, `phase-result`, `unphase-result`, `coincidence-result`. In Rust, `Answer` gains five variants, which breaks an exhaustive `match` in a consumer; the Rust API carries no stability promise ([api.md](../api.md#compatibility-and-toolchain)).

### 2.2 Shared input forms

**Timeline fields** (`tempo`, `meter`, `beatGrouping`, `sampleRate`): exactly the grid's, with the grid's rules, order and errors, in every operation.

**An instant** (anchor and points of `phase`, anchor of `unphase` and `coincidence`) is an object with exactly one of three forms:

| Form | Fields | Meaning |
|---|---|---|
| coordinate | `coordinate`: `{bar, span, fraction}` as in 0.2 (bar 1 to 1,010,000, span 1 to the number of beat spans, fraction at least 0 and below 1, any terms) | the time of that coordinate (as `resolve` computes it) |
| frame | `frame` (canonical decimal text, 0 or more) and optional `remainder` (a fraction, default `0/1`, below 1) | `frame + remainder` frames from the origin |
| seconds | `seconds` (a fraction, at least 0) | `seconds × sampleRate` frames, exactly |

Neither or more than one form, or a `remainder` without `frame`, is `invalid-field`, rule `item-form`, at the instant's path. An instant is never negative (a sign is `decimal-text`). The default anchor is `{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}}}`, the origin. An instant whose bar is above 1,010,000 is `limit-exceeded`, limit `bar-number`, at its path.

**A cycle length** (`cycleLength`, and each entry of `cycleLengths`) is `{"amount": <fraction>, "unit": "<unit>"}`; both fields are required. The amount is an **unsigned** fraction (a sign is `decimal-text`), terms in any form, and must be greater than zero (`greater-than-zero`, at `…amount`). The units are those of 0.3 `offset`:

| `unit` | One unit is | In frames |
|---|---|---|
| `frames` | one sample frame | 1 |
| `seconds` | one second | the sample rate |
| `whole-notes` | one whole note | W |
| `bars` | one bar | B |
| `spans` | one beat span, whatever its length | not constant in an uneven meter |

(W and B as in 0.1 and [0.3 section 2.2](contract-0.3.md#22-shared-input-forms).) Any other string is `allowed-value`, at `…unit`.

**A cycle** is the stretch of time from the anchor plus *k* lengths to the anchor plus *k* + 1 lengths, for a whole number *k* (the cycle index, negative before the anchor). In every unit but `spans` the position of an instant in cycle units is (its time − the anchor's time) ÷ (the length in frames). **In `spans` it is (its span count − the anchor's span count) ÷ the length in spans**, where the span count of a coordinate is (bar − 1) × n + (span − 1) + fraction for n spans a bar (decision D6 of the proposal, as in 0.3 `offset`). A `spans` cycle therefore counts beat spans, not frames: in 7/8 grouped 2+2+3 it is not proportional to time ([2.5](#25-phase) and fixture PH5).

**A window** is `{"firstFrame": "...", "endFrameExclusive": "..."}`, two canonical decimal strings of 0 or more, with the end at or after the first (an empty window is valid). Frames are whole numbers.

**A position** in a result is the grid's position (`coordinate`, `time`, `elapsedSeconds`, `frames`, `nearestFrame` only on request, `divisions`), as in `resolve`, `locate` and `offset`.

### 2.3 `window`

| Field | JSON type | Required | Meaning and allowed values | Refused with |
|---|---|---|---|---|
| `version`, `operation` | | yes | `"0.4"`, `"window"` | |
| `tempo`, `meter`, `beatGrouping`, `sampleRate` | as for the grid | yes | the grid's | as for the grid |
| `window` | object | yes | `{firstFrame, endFrameExclusive}`, two whole numbers, the end at or after the first, at most the endpoint | `required`; `decimal-text`; `allowed-range` at `window.endFrameExclusive`; `limit-exceeded` `bar-number` above the endpoint |
| `divisions` | array of integers | no, default `[]` | as for the grid | as for the grid |
| `assign` | string | no, default `"time"` | `"time"` or `"nearest-frame"` | `allowed-value` |
| `frameRounding` | string | no | `"nearest"` adds `nearestFrame` to every position | `allowed-value` |

`startBar`, `barCount`, `points`, `times`, `items` and any other field are `unknown-field`, and the message names the operation.

**Result.** `{"kind":"window-result","version":"0.4","window":{"firstFrame","endFrameExclusive","frameCount"},"positions":[…],"unavailableSpans":[…]}`.

- `positions` are the grid's positions that the window selects, **in the grid's order** (ascending exact musical position), each identical to the grid's position at the same coordinate (same `time`, `elapsedSeconds`, `frames`, and `divisions`: every requested division that is available in the position's span and reaches it, ascending).
- `nearestFrame` is present when the request has `frameRounding: "nearest"` **or** `assign: "nearest-frame"` (the frame a position was assigned to is then always visible).
- `unavailableSpans` lists, in the grid's order (by division, then by span), the requested divisions that are **unavailable in the beat-span numbers the window touches**: a span number is touched when the window's exact interval, cut as in the membership rule below, overlaps that span in at least one bar. Availability depends only on the span number, so the entry is the grid's own entry (`division`, `span`, `reason`, `framesPerStep`). A window of a bar or more touches every span number; an empty window touches none and gets `[]`; so does an empty `divisions`. (Decided by the owner, 2026-12-08: the substrate proposal's rule. `locate` and `offset` keep listing everything; the difference is stated here and pinned by `window-skips-an-unavailable-division`. `count` follows the same rule.)
- `frameCount` is `endFrameExclusive − firstFrame`.

**Membership: exact time in a half-open interval, restricted to [0, *L*).** Let *L* be the exact exclusive end of the supported timeline, the end of bar 1,010,000: *L* = 1,010,000 × B frames (an exact fraction, not always a whole number). A tick is a position at exact source time *x* with 0 ≤ *x* < *L*; there is no tick before the origin and none at or after *L* (it would be in bar 1,010,001). A tick is in the window when

- `assign: "time"`: *a* ≤ *x* < *b*, with *a* = `firstFrame` and *b* = `endFrameExclusive`. With whole-frame bounds this is the same as the tick's **floor frame** lying in [*a*, *b*).
- `assign: "nearest-frame"`: *a* − 1/2 ≤ *x* < *b* − 1/2. The nearest frame of a tick is ⌊*x* + 1/2⌋ (an exact half goes to the later frame, the rule `nearestFrame` already uses), and ⌊*x* + 1/2⌋ lies in [*a*, *b*) exactly when *x* lies in [*a* − 1/2, *b* − 1/2).

and the interval is cut to [0, *L*): the part of it below 0 or at or above *L* holds no tick. A tick whose time is a whole frame is in the same window under both rules. **The assigned frame bin of every legal tick is retrievable**: under `time` it is ⌊*x*⌋, under `nearest-frame` ⌊*x* + 1/2⌋, and a window over exactly that frame returns it.

**Adjacent windows tile.** For whole frames *a* ≤ *b* ≤ *c*, the intervals of [*a*, *b*) and [*b*, *c*) are adjacent half-open intervals under either rule (both are shifted by the same amount), so a tick is in exactly one of them, and together they hold exactly the ticks of [*a*, *c*). Nothing is lost and nothing is repeated, including a tick that is between frames on the shared bound (WI3), and this holds up to the endpoint below. Every position equals the grid's position at the same coordinate.

**Enumeration is restricted to the window.** For each beat span that the cut interval [*a*′, *b*′) overlaps, with start *S* and length *Ls* (frames), the window keeps the fractions from *f*lo = max(0, (*a*′ − *S*) ÷ *Ls*) up to, but not including, *f*hi = min(1, (*b*′ − *S*) ÷ *Ls*). Each requested division *d* that is **available** in that span (*d* ≤ *Ls*, the grid's rule) contributes only the ticks *j*/*d* with ⌈*d* · *f*lo⌉ ≤ *j* < ⌈*d* · *f*hi⌉. The contributions are merged by exact value, a shared tick once, as the grid merges a span. A span the interval does not overlap contributes nothing, and **no tick outside the window is ever generated**; a span's start is a position only when some requested division is available there, as in the grid. **Distinct exact ticks are distinct positions even when they round to the same sample** (the two ticks of `window-two-ticks-in-one-sample` are both in frame 1).

**Counting for the limit.** `positions` (200,000) bounds the window's **own** positions, the distinct ticks the enumeration selects: it is decided from the count of [2.4](#24-count) **before any position is built** (and does not build the ticks of the covering bars outside the window). A window can therefore succeed where a grid request for its enclosing bar is refused: [WI5 against WI5c](#61-window-and-count). A window of more than 200,000 positions is `limit-exceeded`, limit `positions` value `"200000"`, field absent, with a `suggestion` that names a shorter window, fewer divisions, and the `count` operation. The cap bounds what is **materialized**; `count` answers above it.

**The terminal window.** The largest legal exclusive integer endpoint of a query is

- `time`: **⌈*L*⌉**;
- `nearest-frame`: **⌈*L* + 1/2⌉**.

This is the grid's own range rule (the end of the last bar, rounded up to the first whole frame at or after it), shifted by 1/2 for `nearest-frame`. A request whose `endFrameExclusive` is **above the applicable endpoint** is `limit-exceeded`, limit `bar-number` 1010000, at `window.endFrameExclusive` (the range error of the first draft, kept); one that ends at the endpoint is valid, and its last bin straddles *L* when *L* is not a whole number (under `nearest-frame` it also does for a whole-number *L*, and its last bin ends exactly at *L* only when the fraction of *L* is 1/2). The check depends on the frames and the rule only, never on the divisions. Why this is the right endpoint: a tick has *x* < *L*, so its bin ⌊*x*⌋ is below ⌈*L*⌉ and its bin ⌊*x* + 1/2⌋ is below ⌈*L* + 1/2⌉; **no legal tick's bin is ever beyond the endpoint, so no legal tick is unreachable and no window that holds a legal tick is refused**. **A finding, checked in the model:** a tick is always at least one frame before *L* (the last tick of a span is at its end minus one step, and a step is one frame or more), so the last bin or two below the endpoint are legal but hold no tick: for TA, whose *L* is a whole number, a division with a one-frame step puts the last tick at frame *L* − 1, in the last bin of `time`, and the `nearest-frame` bin [*L*, *L* + 1) is legal and empty. The fixtures exercise the edge on a whole-number *L* (TA) and a fractional one (TF, *L* = 89,501,538,461 + 7/13), with the last tick, adjacent windows to the endpoint (no gap, no duplicate) and requests one frame beyond it ([6.1](#61-window-and-count), [6.4](#64-raw-input-cases)).

**Cost.** The work is proportional to the window's own size (at most 200,000 positions), through the clipped spans; it never depends on the size of the covering bars.

### 2.4 `count`

`count` takes the fields of `window` except `frameRounding` (an unknown field there), in the same order: timeline, `window`, `divisions`, `assign`.

**Result.** `{"kind":"count-result","version":"0.4","window":{"firstFrame","endFrameExclusive","frameCount"},"count":"<decimal>","unavailableSpans":[…]}`.

**What it counts.** `count` is **the number of distinct exact ticks (positions) that `window` selects for the same request**: the same membership (exact time in the half-open interval, both rules, restricted to [0, *L*)), the same terminal endpoints, the same division availability, **a tick that several requested divisions share counted once** (its division membership is merged, as in a position's `divisions`), span starts included when some requested division is available. **Distinct exact ticks that round to the same sample count separately**: TA with divisions 24,000 and 23,999 has the ticks 1 and 1 + 1/23,999 frames, two ticks and two positions in frame 1 (`window-two-ticks-in-one-sample`, `count-two-ticks-in-one-sample`). It is a canonical decimal string, 0 when no tick is selected (an empty window, no divisions, no division available).

**The endpoints are the window's** ([2.3](#23-window)): a request whose `endFrameExclusive` is above ⌈*L*⌉ (`time`) or ⌈*L* + 1/2⌉ (`nearest-frame`) is `limit-exceeded`, `bar-number`, at `window.endFrameExclusive`, and a count up to the endpoint is valid. `unavailableSpans` follows the window's rule (the spans the window touches).

**Agreement with `window`** (properties, tested on every surface):

1. If `window` answers (a valid request whose count is within the cap), `count` equals the length of its `positions`.
2. An otherwise valid `window` above the cap is refused with `positions`, exactly when `count` is above 200,000 (the other checks being equal). `count` itself has **no** positions limit, so it stays available above the materialization cap: it answers 1,000,000 for the bar that WI5c refuses, 200,040 for 5,001 bars at 40 ticks a bar, and 4,000,008,000,000 for a window of a million bars ([CT3](#61-window-and-count)).
3. For whole frames *a* ≤ *b* ≤ *c* up to the endpoint: count[*a*, *b*) + count[*b*, *c*) = count[*a*, *c*), under either rule.

**It builds nothing, by this computation (specified; the implementation may differ if it gives the same answers).** A tick of a span is a fraction *p*/*q* in lowest terms, and it belongs to division *d* exactly when *q* divides *d*. The distinct ticks of a span's available divisions are therefore the lowest-terms fractions whose denominator divides some available division. For a clipped span [*f*lo, *f*hi) the count is the sum, over every denominator *q* that divides an available division, of the number of integers *p* in [⌈*q* · *f*lo⌉, ⌈*q* · *f*hi⌉) coprime to *q* (for *q* = 1, the one fraction 0), and that number is an alternating sum over the squarefree divisors *e* of *q*: Σ μ(*e*) (⌊(*hi* − 1) ÷ *e*⌋ − ⌊(*lo* − 1) ÷ *e*⌋). Bars lying wholly inside the window all have the same count, so they are counted once and multiplied; only the (at most two) bars the window cuts are clipped. **Cost** (inferred upper bound, not measured): at most 64 divisions of at most 1,000,000, each with at most 240 divisors (only five values up to 1,000,000 reach 240: 720,720, 831,600, 942,480, 982,800 and 997,920), give at most 15,360 denominators if no two share a divisor, each with at most 2^7 terms, for at most 32 distinct span lengths: below 10^8 integer operations, and independent of the window's length. **A concrete high-divisor workload** is in [5.4](#54-performance-measurements-planned-not-gates): the 64 values up to 1,000,000 with the most divisors have 2,039 distinct reduced denominators (their divisors overlap heavily) and 36,693 terms per span, and their per-span count, 28,428,240, equals the independent sum of Euler's φ over those denominators. The model checks this computation against the enumeration on 3,000 random windows and against brute force; the large fixture CT3 also has a hand check ([6.1](#61-window-and-count)).

### 2.5 `phase`

| Field | JSON type | Required | Meaning and allowed values | Refused with |
|---|---|---|---|---|
| `version`, `operation` | | yes | `"0.4"`, `"phase"` | |
| `tempo`, `meter`, `beatGrouping`, `sampleRate` | as for the grid | yes | the grid's | as for the grid |
| `cycleLength` | cycle length | yes | one length, any unit (2.2) | `required`; `greater-than-zero`; `decimal-text`; `allowed-value` |
| `anchor` | instant | no, default the origin | where cycle 0 starts | as an instant |
| `points` | array of instants | yes, may be empty | at most 10,000 entries, counted as supplied before any entry is read | `limit-exceeded` `points-per-request`; each entry as an instant |

**Result.** `{"kind":"phase-result","version":"0.4",[cycle summary],"points":[{"coordinate","cycle","phase"},…]}`.

- `points[i]` answers `points[i]`, in request order, repeats kept. `coordinate` is the instant's coordinate (reduced; for a time given as a frame or seconds it is the 0.3 coordinate of that time).
- **`cycle`** is the cycle index, a canonical signed decimal string: ⌊*x*⌋ for *x* the instant's position in cycle units (2.2). It is negative before the anchor.
- **`phase`** is *x* − ⌊*x*⌋, a reduced fraction in [0, 1): the exact fraction of a turn.
- **The cycle summary** (`cycleFrames`, `loopCycles`, `loopFrames`) is emitted **in the supported cases below, and only in them** (it is absent otherwise):
  1. **the unit is not `spans`** (`frames`, `seconds`, `whole-notes`, `bars`): the length in frames is the amount times the unit's length, always constant;
  2. **the unit is `spans` and all `beatGrouping` entries are equal**: one span is one length, so the cycle is the amount times it;
  3. **the unit is `spans` and the amount is a whole multiple of the number of spans in a bar**: the cycle is a whole number of bars.

  **These are the supported cases for 0.4, not a statement about every constant cycle.** The absence of the summary does not mean the cycle is irregular. Example: in the grouping **2+3+2+3** (10/8, 120 quarter-note BPM, 48 kHz: spans of 24,000, 36,000, 24,000 and 36,000 frames) every **two-span cycle is exactly 60,000 frames from any anchor**, although the grouping is unequal and two spans are less than a bar (4 spans); it is none of the three cases, so `phase` and `unphase` report no summary for it ([`phase-two-span-cycle-in-2-3-2-3`](#62-phase-and-unphase)). The caller who wants the length in frames asks for the same cycle in `frames` (60,000) and gets the summary. A later release may widen the cases without changing any answer that 0.4 gives.
  `cycleFrames` is the length in frames (a reduced fraction). `loopCycles` is the smallest number of cycles that last a whole number of frames, the denominator of `cycleFrames`; `loopFrames` is that many cycles in frames, the numerator. **`loopFrames` is a sample-aligned timing length**: after `loopCycles` cycles the exact cycle timing falls again on the sample grid, so the same pattern of sample positions repeats every `loopFrames` frames. **It says nothing about audio**: whether rendered audio loops without an audible seam depends on the rendered signal (its content, phase, envelopes and filters), which TimeTravel does not see.

**Phase 0 and phase 1.** An instant at exactly the anchor plus *k* whole lengths has cycle *k* and phase exactly 0: **a boundary belongs to the later cycle, and the phase is never 1.** The instant one frame earlier in a 96,000-frame cycle has phase 95,999/96,000 (PH7). The exact phase of a time that lies between frames is exact too (PH6).

**Spans in an uneven meter.** A `spans` cycle is a cycle of span counts, **not of frames**, so its progress is **span progress**, which differs from **elapsed-time progress** whenever the spans differ in length. In 7/8 grouped 2+2+3 (spans of 24,000, 24,000 and 36,000 frames), the instant (1, 3, 1/2) is 5/6 of the way through a 3-span cycle (PH5), although it is 11/14 of the way through the same cycle measured in time (a 1-bar cycle: 66,000 of 84,000 frames). **Consecutive 2-span cycles are 48,000, 60,000 and 60,000 frames long, and then the pattern repeats** (2 spans, two bars of 3 spans make 3 cycles and 168,000 frames): the cycles start at frames 0, 48,000, 108,000 and 168,000, then 216,000, so a 2-span cycle has no `cycleFrames` (UP4). To measure a cycle in time, use `bars`, `whole-notes`, `seconds` or `frames`.

**Bounds and errors** (derived values, step 7, in this order): the anchor (a bar above 1,010,000 is `limit-exceeded` `bar-number` at `anchor`, or at `anchor.coordinate.bar` for a coordinate anchor; **an invalid anchor is refused before an invalid cycle summary**); the cycle summary (`unrepresentable-value` at `cycleLength`); then each point in order: its bar above 1,010,000 (`limit-exceeded` `bar-number` at `points[i]`), then a required output above 2^127 − 1 after reduction (`unrepresentable-value` at `points[i]`). The required outputs are `coordinate`, `cycle` and `phase`. Wide intermediates never refuse.

**Properties** (tested), when the request is valid and the outputs fit the limits: `phase` and `unphase` are **exact inverses over the supported inputs**. For every instant in [0, *L*) (the timeline), unphasing the cycle and phase that `phase` returned gives back the instant's time exactly, and for every cycle index and phase whose `unphase` position is within the timeline, phasing that position gives back the same cycle index and phase. The phase is exactly 0 at the anchor plus any whole number of cycles. **Every cycle is derived from the exact anchor**, so rounding a frame never carries into the next cycle ([2.6](#26-unphase)).

### 2.6 `unphase`

The inverse of `phase`: from a cycle index and a phase to an exact instant.

| Field | JSON type | Required | Meaning and allowed values | Refused with |
|---|---|---|---|---|
| `version`, `operation` | | yes | `"0.4"`, `"unphase"` | |
| `tempo`, `meter`, `beatGrouping`, `sampleRate` | as for the grid | yes | the grid's | as for the grid |
| `cycleLength`, `anchor` | as in `phase` | `cycleLength` yes | | as in `phase` |
| `items` | array | yes, may be empty | at most 10,000, counted as supplied. Each is `{"cycle": "<signed decimal>", "phase": <fraction>}`, both required | `points-per-request`; `required`; `decimal-text` for a non-canonical `cycle` (`+1`, `-0`, `01`); `allowed-range` at `items[i].phase` for a phase not in [0, 1) |
| `divisions` | array of integers | no, default `[]` | as for the grid; they decide each point's `divisions` and `unavailableSpans`, and add no points | as for the grid |
| `frameRounding` | string | no | `"nearest"` adds `nearestFrame` | `allowed-value` |

**Result.** `{"kind":"unphase-result","version":"0.4",[cycle summary],"points":[…],"unavailableSpans":[…]}`: the shape of an `offset-result` with the cycle summary of `phase`. `points[i]` answers `items[i]` and is a position.

**Meaning.** With *x* = `cycle` + `phase`: for every unit but `spans`, the time is the anchor's time + *x* × the length in frames; for `spans`, the span count is the anchor's + *x* × the length in spans, and the position is the coordinate of that count (2.2, as in `offset`). **Equivalently, `unphase` is `offset` of the anchor by (`cycle` + `phase`) × `cycleLength`.** The model checks this against the shipped `offset` on 2,207 targets in all five units. An exact landing on a span boundary is the later span with fraction `0/1`, and on a bar line the later bar.

**Phase 0 and 1.** A phase of 0 is the start of the cycle. **A phase of 1 is refused (`allowed-range`, at `items[i].phase`)**: it is phase 0 of the next cycle, and accepting it would make the inverse many-to-one. A negative phase cannot be written (`decimal-text`); **a negative cycle index is allowed whenever the resulting position is within the timeline** (at or after the origin, in a bar of 1,010,000 or less): with the anchor at bar 2, cycle −1 of a 1-bar cycle is bar 1 (`unphase-negative-cycle`).

**Errors** (step 7: the anchor first, then the cycle summary, then each item in order): an anchor in a bar above 1,010,000 is `limit-exceeded`, `bar-number`, at `anchor` (at `anchor.coordinate.bar` for a coordinate anchor), and is refused before an invalid cycle summary; a position before the start of bar 1, beat 1 is `invalid-field`, rule `before-origin`, at `items[i].cycle` (never clamped); a bar above 1,010,000 is `limit-exceeded`, `bar-number`, at `items[i].cycle`; a required output above 2^127 − 1 after reduction is `unrepresentable-value` at `items[i]`. A position at exactly the origin is valid.

**The loop does not drift.** Every position is computed from the exact anchor as anchor + *x* × length, never as a sum of rounded loops. A bar of 128 quarter-note BPM, 4/4 at 44.1 kHz is 82,687½ frames (TB). Position *k* of a 1-bar cycle is *k* × 165,375/2 frames exactly, so its nearest frame is within half a frame of it for every *k*, up to bar 1,010,000, whereas repeating a loop rounded to 82,688 frames is *k*/2 frames late after *k* loops: 504,999½ frames, about 11.45 s at 44.1 kHz, at *k* = 1,009,999 (UP1). The exact positions also repeat exactly in sample terms: `loopCycles` is 2 and `loopFrames` is 165,375, so the pattern of sample positions of two bars repeats every 165,375 frames. That is a timing statement; it does not say that rendered audio loops without an audible seam.

### 2.7 `coincidence`

| Field | JSON type | Required | Meaning and allowed values | Refused with |
|---|---|---|---|---|
| `version`, `operation` | | yes | `"0.4"`, `"coincidence"` | |
| `tempo`, `meter`, `beatGrouping`, `sampleRate` | as for the grid | yes | the grid's | as for the grid |
| `cycleLengths` | array of cycle lengths | yes | 1 to 16 lengths, **all starting at the one anchor** | `allowed-range` (empty); `limit-exceeded` `cycles-per-request` (more than 16, counted as supplied before any entry); each entry as in 2.2; `unit-mix` |
| `anchor` | instant | no, default the origin | the one shared start | as an instant |
| `count` | integer | no, default 3 | how many coincidence points to list, 0 to 1,000 (0 lists no point and returns the period alone) | `whole-number`; `allowed-range` below 0; `limit-exceeded` `coincidence-count` above 1,000 |
| `divisions`, `frameRounding` | | no | as in `unphase` | as for the grid |

**Result.** `{"kind":"coincidence-result","version":"0.4",[period],"points":[…],"unavailableSpans":[…]}`. `points` are positions.

**What a coincidence is.** An instant at which **every** cycle is at phase 0, with all cycles starting at the shared anchor. Cycle *i* has phase 0 exactly at the anchor plus whole multiples of its length *c*i, so the coincidences are the anchor plus the whole multiples of the **period** *P*, the least positive length that is a whole multiple of every *c*i, and the points are the anchor + *k* × *P* for *k* = 0 to `count` − 1. For lengths in lowest terms, lcm(*a*/*b*, *c*/*d*) = lcm(*a*, *c*) ÷ gcd(*b*, *d*), folded over the list.

**The period fields.**

- `periodFrames` and `periodSeconds` (= `periodFrames` ÷ the sample rate) are emitted **in the supported cases below, and only in them**: (1) every cycle is in a time unit (`frames`, `seconds`, `whole-notes`, `bars`); (2) the grouping has equal spans, so every cycle, `spans` included, converts to frames; (3) every cycle is in `spans` and *P* is a whole multiple of the number of spans in a bar. As for the cycle summary, **these are the supported cases for 0.4**: a period that is a constant number of frames for another reason (as two-span cycles in 2+3+2+3) is not reported in frames, and its absence does not mean the coincidences are irregular. All-`spans` requests always report `periodSpans`.
- `periodSpans` is present when every cycle is in `spans`.

**Units. Mixing `spans` with another unit in an unequal grouping is a 0.4 scope choice, not a mathematical impossibility.** Cycles in different units are converted to frames and combined. When the spans of the meter are **all equal**, a `spans` cycle is a constant number of frames and converts. When they are **not all equal**, a `spans` cycle is a length in span counts, and combining it with a cycle in time would need the meeting points of a span-count cycle and a time cycle, which the engine could solve piecewise but 0.4 does not offer. So a request that mixes `spans` with another unit in an unequal grouping is `invalid-field`, rule `unit-mix`, at the first entry whose kind (`spans` or not) differs from the first entry's: `cycleLengths[i].unit` (CO-E1). The restriction can be lifted later without changing any answer that 0.4 gives. A request whose cycles are all in `spans` works in span counts in any meter; its period is *P* spans, and its points are the anchor's span count + *k* × *P* (CO5, CO6).

**Shared-anchor coincidence does not cover differently anchored cycles.** It answers one question only: when cycles that all start at the same anchor meet again. It does not say whether, where or how often cycles with different anchors meet, and *anchor + k × P* is **wrong** for them. Example (TA, computed): a half-bar cycle from bar 1 and a third-bar cycle that starts 1/12 bar (8,000 frames) later **never** meet, yet the shared-anchor formula would claim a meeting at one bar (96,000 frames), where the second cycle is at phase 3/4; the same two cycles starting 1/6 bar apart meet at 48,000 frames and then every 96,000. Phase still works for each cycle with its own anchor; the meeting points of differently anchored cycles are not offered until per-cycle anchors are decided ([D-6](#d-6-coincidence-keeps-the-shared-anchor)).

**Bounds and errors** (derived values, step 7, in this order): the anchor (a bar above 1,010,000 is `limit-exceeded` `bar-number` at `anchor`, or at `anchor.coordinate.bar` for a coordinate anchor; **an invalid anchor is refused before an invalid period**); the period, a required output above 2^127 − 1 after reduction is `unrepresentable-value` at `cycleLengths` (two cycles of 10^20 + 39 and 10^20 + 129 frames have a period of about 10^40; CO-E5); then each point *k* in order: a bar above 1,010,000 is `limit-exceeded` `bar-number` at `count` (cycles of 2,000 bars with `count` 506 reach bar 1,010,001 at *k* = 505, and `count` 505 is valid; CO-E6), then a required output above 2^127 − 1 is `unrepresentable-value` at `count`. Nothing is returned for any point (all or nothing). **`count` 0 returns the period alone, with `points` empty, even when the next occurrence (the anchor plus one period) lies beyond the supported timeline**: only the period's own representability bounds it. **For a positive `count`, the anchor is the first occurrence** (*k* = 0), and every further occurrence must be within the timeline, so a period of more than the timeline with `count` 2 is `bar-number`, while the same cycles with `count` 1 return the anchor and with `count` 0 the period.

**Properties** (tested): every cycle is at phase 0 at every point (checked with `phase`); *P* divided by each cycle is a whole number and no shorter positive length has that property (brute force); every point is `offset` of the anchor by *k* × *P*.

### 2.8 The check order, field paths, rules and limits

**Check order** ([How a request is checked](../wire-reference.md#how-a-request-is-checked)): the numbered steps keep their numbers.

- **3b** uses the version's own operation set (2.1).
- **4, unknown fields:** the fields the operation defines, then the nested objects in order: `window`; `cycleLength` and its `amount`; the entries of `cycleLengths`; `anchor` and its form; the entries of `points` or `items` and their parts.
- **5, shapes, in the field table's order:** `window` operations: `window` (`firstFrame`, `endFrameExclusive`), `divisions`, `assign`, `frameRounding`. `phase`: `cycleLength` (`amount.numerator`, `amount.denominator`, `unit`), `anchor`, `points` and each instant (`item-form` first, then its parts). `unphase`: `cycleLength`, `anchor`, `items` and each entry (`cycle`, `phase.numerator`, `phase.denominator`), `divisions`, `frameRounding`. `coincidence`: `cycleLengths` and each entry, `anchor`, `count`, `divisions`, `frameRounding`. A non-canonical exact integer (`"-0"`, `"+1"`, `"01"`) is `decimal-text`.
- **6, values:** the counts first (`points-per-request` for `points` and `items`, `cycles-per-request` and the empty list for `cycleLengths`, `coincidence-count`), then each entry in order: the denominator of 1 or more, the amount greater than zero, an exact component above 2^127 − 1 (`unrepresentable-value`, as written, at its own path), the unit, a phase below 1, the window order.
- **7, derived values:** the window's end against the endpoint (⌈*L*⌉ for `time`, ⌈*L* + 1/2⌉ for `nearest-frame`; `bar-number`), then the window's size against `positions` (`window` only); **for `phase`, `unphase` and `coincidence`, the anchor first** (a bar above 1,010,000 is `limit-exceeded`, `bar-number`, at `anchor` for a frame or seconds anchor, at `anchor.coordinate.bar` for a coordinate anchor), **then** the period or cycle summary; then each point, item or instant in order: bar, origin, representability. **A request whose anchor and cycle summary (or period) are both invalid is refused at the anchor.** This is the order the 0.4 engine has, documented in the Build and Test stage and pinned by a regression test; it changes no answer.
- **All or nothing (D5):** each step runs over every item before the next starts; within a step the lowest index is reported.

**Field paths:** `window`, `window.firstFrame`, `window.endFrameExclusive`, `assign`, `cycleLength`, `cycleLength.amount`, `cycleLength.amount.numerator`, `cycleLength.amount.denominator`, `cycleLength.unit`, `cycleLengths`, `cycleLengths[0]` and the same parts below it, `anchor`, `anchor.coordinate.bar` and so on, `anchor.frame`, `anchor.remainder`, `anchor.seconds`, `points[0]` and the instant's parts, `items[0].cycle`, `items[0].phase`, `items[0].phase.numerator`, `count`. Where an `unphase` item is refused for its value, `before-origin` and the bar limit name `items[0].cycle` (the cycle index is what moved the position), `unrepresentable-value` names `items[0]`.

**Vocabulary.** One new rule: `unit-mix` (`invalid-field`). `item-form` also covers an instant. `greater-than-zero` (the tempo's rule today) also covers a cycle length. `decimal-text`, `allowed-range`, `allowed-value`, `unknown-field`, `required`, `wrong-type`, `whole-number`, `positive-whole-number` and `exact-value-bound` are reused. New limits (`limit-exceeded`):

| `limit.name` | Value | What it bounds |
|---|---|---|
| `cycles-per-request` | 16 | entries of `cycleLengths` |
| `coincidence-count` | 1,000 | `count` of `coincidence` |

These are reused: `positions` (a `window` only), `points-per-request` (also `points` of `phase` and `items` of `unphase`), `bar-number`, `divisions-per-request` and `division`, `request-bytes` and `json-nesting-depth`. Additive under the versioning rules.

**Error examples** (each a raw-input case, [6.4](#64-raw-input-cases)): all carry `"0.4"`.

| Case | `code` / `rule` | `field` |
|---|---|---|
| Window end before its first frame | `invalid-field` / `allowed-range` | `window.endFrameExclusive` |
| Window ends one frame beyond the endpoint (⌈*L*⌉, or ⌈*L* + 1/2⌉ for `nearest-frame`) | `limit-exceeded`, `bar-number` | `window.endFrameExclusive` |
| 200,001 positions in a window | `limit-exceeded`, `positions` | none |
| `assign` is `floor` | `invalid-field` / `allowed-value` | `assign` |
| Cycle of zero | `invalid-field` / `greater-than-zero` | `cycleLength.amount` |
| Phase of 1 | `invalid-field` / `allowed-range` | `items[0].phase` |
| Instant with two forms | `invalid-field` / `item-form` | `points[0]` |
| Seventeen cycles | `limit-exceeded`, `cycles-per-request` | `cycleLengths` |
| `count` 1,001 | `limit-exceeded`, `coincidence-count` | `count` |
| Mixed `spans` and seconds in 7/8 | `invalid-field` / `unit-mix` | `cycleLengths[1].unit` |

### 2.9 The schema additions (YAML, as in the contract summary)

```yaml
  # ---- 0.4: window, count, phase, unphase, coincidence ----
  Operation:          # the allowed set depends on the request's version; 0.4 adds the last five
    type: string
    enum: [grid, resolve, reexpress, locate, offset, phase, unphase, coincidence, window, count]
  InstantInput:       # exactly one form; otherwise item-form at its path
    type: object
    additionalProperties: false
    properties:
      coordinate: { $ref: '#/definitions/CoordinateInput' }
      frame:      { $ref: '#/definitions/DecimalString' }
      remainder:  { $ref: '#/definitions/FractionInput' }         # with frame only; below 1
      seconds:    { $ref: '#/definitions/FractionInput' }         # at least 0
    oneOf:
      - { required: [coordinate], not: { anyOf: [ { required: [frame] }, { required: [seconds] }, { required: [remainder] } ] } }
      - { required: [frame], not: { anyOf: [ { required: [coordinate] }, { required: [seconds] } ] } }
      - { required: [seconds], not: { anyOf: [ { required: [coordinate] }, { required: [frame] }, { required: [remainder] } ] } }
  CycleLengthInput:
    type: object
    additionalProperties: false
    required: [amount, unit]
    properties:
      amount: { $ref: '#/definitions/FractionInput' }             # unsigned; zero: greater-than-zero
      unit:   { type: string, enum: [frames, seconds, whole-notes, bars, spans] }
  WindowSpec:
    type: object
    additionalProperties: false
    required: [firstFrame, endFrameExclusive]
    properties:
      firstFrame:        { $ref: '#/definitions/DecimalString' }
      endFrameExclusive: { $ref: '#/definitions/DecimalString' }  # at or after firstFrame: allowed-range
  WindowRequest:      # CountRequest is the same without frameRounding and with operation: count
    type: object
    additionalProperties: false
    required: [version, operation, tempo, meter, beatGrouping, sampleRate, window]
    properties:
      version: { $ref: '#/definitions/GridRequest/properties/version' }
      operation: { const: window }
      tempo: { $ref: '#/definitions/GridRequest/properties/tempo' }
      meter: { $ref: '#/definitions/GridRequest/properties/meter' }
      beatGrouping: { $ref: '#/definitions/GridRequest/properties/beatGrouping' }
      sampleRate: { $ref: '#/definitions/GridRequest/properties/sampleRate' }
      window: { $ref: '#/definitions/WindowSpec' }
      divisions: { $ref: '#/definitions/GridRequest/properties/divisions' }
      assign: { type: string, enum: [time, nearest-frame] }
      frameRounding: { type: string, enum: [nearest] }
  PhaseRequest:
    type: object
    additionalProperties: false
    required: [version, operation, tempo, meter, beatGrouping, sampleRate, cycleLength, points]
    properties:
      operation: { const: phase }
      cycleLength: { $ref: '#/definitions/CycleLengthInput' }
      anchor: { $ref: '#/definitions/InstantInput' }               # default: the origin
      points: { type: array, x-limit: { name: points-per-request, maximum: 10000 }, items: { $ref: '#/definitions/InstantInput' } }
      # version and the timeline fields as in WindowRequest
  UnphaseRequest:
    type: object
    additionalProperties: false
    required: [version, operation, tempo, meter, beatGrouping, sampleRate, cycleLength, items]
    properties:
      operation: { const: unphase }
      cycleLength: { $ref: '#/definitions/CycleLengthInput' }
      anchor: { $ref: '#/definitions/InstantInput' }
      items:
        type: array
        x-limit: { name: points-per-request, maximum: 10000 }
        items:
          type: object
          additionalProperties: false
          required: [cycle, phase]
          properties:
            cycle: { $ref: '#/definitions/SignedDecimalString' }
            phase: { $ref: '#/definitions/FractionInput' }         # at least 0 and below 1: allowed-range
      divisions: { $ref: '#/definitions/GridRequest/properties/divisions' }
      frameRounding: { type: string, enum: [nearest] }
  CoincidenceRequest:
    type: object
    additionalProperties: false
    required: [version, operation, tempo, meter, beatGrouping, sampleRate, cycleLengths]
    properties:
      operation: { const: coincidence }
      cycleLengths: { type: array, minItems: 1, x-limit: { name: cycles-per-request, maximum: 16 }, items: { $ref: '#/definitions/CycleLengthInput' } }
      anchor: { $ref: '#/definitions/InstantInput' }
      count: { type: integer, minimum: 0, x-limit: { name: coincidence-count, maximum: 1000 } }
      divisions: { $ref: '#/definitions/GridRequest/properties/divisions' }
      frameRounding: { type: string, enum: [nearest] }
  CycleSummary:       # present only when every cycle has one length in frames
    properties:
      cycleFrames: { $ref: '#/definitions/Fraction' }
      loopCycles:  { $ref: '#/definitions/DecimalString' }         # the denominator of cycleFrames
      loopFrames:  { $ref: '#/definitions/DecimalString' }         # its numerator
  WindowResult:
    type: object                       # open
    required: [kind, version, window, positions, unavailableSpans]
    properties:
      kind: { const: window-result }
      window: { type: object, required: [firstFrame, endFrameExclusive, frameCount] }
      positions: { type: array, maxItems: 200000, items: { $ref: '#/definitions/GridResult/properties/positions/items' } }
      unavailableSpans: { $ref: '#/definitions/GridResult/properties/unavailableSpans' }
  CountResult:
    type: object
    required: [kind, version, window, count, unavailableSpans]
    properties:
      kind: { const: count-result }
      count: { $ref: '#/definitions/DecimalString' }
  PhaseResult:
    type: object
    required: [kind, version, points]
    properties:
      kind: { const: phase-result }
      points:
        type: array
        maxItems: 10000
        items:
          type: object
          required: [coordinate, cycle, phase]
          properties:
            coordinate: { $ref: '#/definitions/Coordinate' }
            cycle: { $ref: '#/definitions/SignedDecimalString' }
            phase: { $ref: '#/definitions/Fraction' }              # at least 0, below 1, lowest terms
      # plus CycleSummary
  # UnphaseResult: the shape of OffsetResult plus CycleSummary. CoincidenceResult: positions and unavailableSpans
  # plus periodFrames, periodSeconds (constant period) and periodSpans (all cycles in spans), each a Fraction.
```

### 2.10 Rust names (proposed)

New entries in `timetravel_engine::api` beside the earlier ones: `answer_window`, `answer_count`, `answer_phase`, `answer_unphase`, `answer_coincidence`, each also as a `_typed` entry taking a typed request (`TypedWindowRequest { window: TypedWindow { first_frame: u128, end_frame_exclusive: u128 }, divisions, assign: Assign, frame_rounding }`, `TypedInstant { Coordinate | Frame | Seconds }`, `TypedCycleLength { amount: TypedFraction, unit: DurationUnit }`). `Assign` is an enum of `Time` and `NearestFrame`. `Answer` gains `Window`, `Count`, `Phase`, `Unphase` and `Coincidence`. The count of `count` is a `u128`. The grid entries stay grid-only and unchanged.

### 2.11 Sizes and limits (computed, not measured)

Computed with the model, compact JSON with the trailing newline, on **valid requests whose items all succeed**:

| Case | Request | Response | Cap that binds |
|---|---|---|---|
| `phase`, 10,000 frame instants (TB, cycle 1/7 bar) | 219,095 B | 1,583,137 B (158.3 B a point) | the item cap (`points-per-request`) |
| `phase`, 10,000 coordinate instants | 834,692 B | 1,426,689 B | the item cap; the byte cap (1,048,576) is not reached |
| `unphase`, 10,000 items (TB, divisions 5 and 7, `nearest`) | 608,075 B | 2,874,705 B (287.5 B an item) | the item cap |
| `coincidence`, 1,000 points (TB, one cycle of 1 bar, `nearest`) | 321 B | 283,077 B | `coincidence-count` |
| `count` | about 300 B | 178 B | none |
| `window` at the positions limit: TA, division 6, [0, 800,000,000), 200,000 positions | about 330 B | **51,381,005 B** (256.9 B a position) | `positions` (the same 200,000 as the grid) |
| `window`, TB, divisions 5 and 7, 11,001 positions | about 330 B | 2,887,723 B | |

- The response of a window at the limit is about 51 MB, as large as the largest grid result (the wire reference puts a grid at the limit at 54 to 60 MB). **The viewer worker refuses answers above 8,388,608 UTF-16 code units**, so, for all-ASCII positions of about 257 to 288 bytes, **only windows of about 29,000 to 32,600 positions fit** (computed). A renderer that pages must size its blocks with `count` first. This constrains the future viewer integration; the 0.4 limits are unchanged.
- **Inferred, not measured:** scaling the measured Wasm linear-memory ratios of 0.2 and 0.3 (4.8 to 6.4 times the response) gives about 250 to 330 MiB for a window at the limit. The planned measurement ([5.4](#54-performance-measurements-planned-not-gates)) replaces it.

---

## 3. Behaviour at span boundaries, bar boundaries and the origin

| Situation | Rule | Fixture |
|---|---|---|
| A tick between frames on a window bound | `time`: in the window whose floor frame lies in it; `nearest-frame`: in the window whose nearest frame lies in it. Exactly one window of two adjacent ones | [WI3](#61-window-and-count) |
| A tick on a whole-frame bound | in the later window, under both rules | WI2 |
| The origin | the interval is cut at 0, so frame 0 is covered by `[0, b)` under both rules | [`window-at-the-origin`](#61-window-and-count) |
| An empty window | valid; no positions, count 0 | `window-empty`, `count-empty-window` |
| A window inside a bar too dense for a grid | only its own ticks are counted and built | WI5 against WI5c |
| **The last legal tick** (exact time below *L*, at least one frame before it) | retrievable in its assigned bin under both rules | [`window-last-tick-at-the-end-of-the-timeline`](#61-window-and-count), `window-last-tick-fractional-end` |
| **Adjacent windows to the endpoint** | no gap, no duplicate; the bin beyond the last tick is legal and empty | `window-terminal-tiles`, `window-terminal-nearest-whole` |
| **The endpoint** | a window ending at ⌈*L*⌉ (`time`) or ⌈*L* + 1/2⌉ (`nearest-frame`) is valid; one frame more is `bar-number` | `window-beyond-the-endpoint-time`, `-nearest-frame`, `-fractional-end` |
| Two distinct ticks in one sample | two positions, two in the count | `window-two-ticks-in-one-sample`, `count-two-ticks-in-one-sample` |
| A division unavailable in a span the window touches | adds no position there; reported in `unavailableSpans`; a span the window does not touch is not listed | `window-skips-an-unavailable-division` |
| Phase at a cycle boundary | phase 0, the later cycle, never phase 1 | PH7 |
| An instant before the anchor | a negative cycle index and a phase in [0, 1) | PH3b, PH7 |
| A time between frames | an exact phase, no rounding | PH6 |
| A span cycle across unequal spans | counts spans, not frames; no `cycleFrames` unless the cycle is whole bars; 2-span cycles in 2+2+3 are 48,000, 60,000, 60,000 frames, then repeat | PH4, PH5, UP4 |
| `unphase` landing on a span boundary or a bar line | the later span or bar, fraction `0/1` | UP1, UP4 |
| `unphase` before the origin | `before-origin`, never a clamp | `unphase-before-origin` |
| Coincidence with `count` 0 | the period alone, no points, even when the next occurrence is beyond the timeline | CO7, `coincidence-period-beyond-the-timeline-count-0` |
| Coincidence with `count` 1 | the anchor only | `coincidence-period-beyond-the-timeline-count-1` |
| A coincidence point in bar 1,010,001 | `bar-number` at `count`, nothing returned | `coincidence-point-beyond-the-last-bar` |

---

### 3.1 Section sizes, the execution model and live scheduling

**A window is an exact time range.** A caller who knows where a bar, a phrase or a section begins and ends in frames queries it by giving those two frames. The same request covers a sample-sized block, one bar, 8 bars or 32 bars; the contract has no notion of "section", so the boundaries come from the caller (from `resolve` of a coordinate, or from its own timeline). Adjacent half-open windows tile, so a long section can be taken as consecutive windows with no event lost or repeated.

**What a window can hold depends on tick density and on the size of the output, not on the length of the range.** At 120 quarter-note BPM, 4/4, with divisions 5 and 6 (TA, 48 kHz), each span holds 5 + 6 − 1 = 10 distinct ticks (the span start is shared), so:

| Range | Frames | Distinct ticks (computed) | Materialized response (computed) |
|---|---|---|---|
| 1 bar (2 s) | 96,000 | **40** | 9,988 B |
| 8 bars (16 s) | 768,000 | **320** | 78,660 B |
| 32 bars (64 s) | 3,072,000 | **1,280** | 317,893 B |
| the 200,000-position cap | 480,000,000 (5,000 bars, 2 h 47 min) | 200,000 (5,001 bars: 200,040, refused as a window, answered by `count`) | about 51 MB |

A denser division set changes the picture: 8 divisions (1,000, 1,500, 2,000, 2,400, 3,000, 4,000, 4,800, 6,000) give 44,800 ticks a bar, so 4 bars reach the cap and one bar is about 11.5 MB (inferred from about 257 bytes a position); 12 divisions (5, 6, 7, 9, 10, 12, 16, 24, 32, 48, 60, 64) give 624 a bar, 4,992 in 8 bars and 19,968 in 32 bars (computed). The 200,000-position cap is unchanged. A caller **sizes an unfamiliar range with `count`** (cheap, no positions built, available above the cap) and **tiles a dense section into adjacent half-open windows** whose counts are within the cap and within what it wants to materialize at once; the four 8-bar tiles of the example above equal the 32-bar window position for position (checked in the model).

**The intended execution model** (stated for any consumer that prepares work ahead of playback; the contract names none):

1. A scheduler prepares **upcoming windows** ahead of a deadline, with the native typed Rust API (`answer_window_typed`, `answer_count_typed`), which has no JSON, no byte cap and no encoded size; the encoded paths (CLI, Wasm) are for hosts that cannot call Rust.
2. After an edit that changes the timeline or the divisions, the scheduler **discards the affected future schedule and rebuilds it** from the new request; windows are independent, so a rebuild touches only the windows from the edit onward.
3. The real-time audio callback **consumes prepared events** and does not call TimeTravel.
4. **Two quantities are separate:** the cost of a *section-wide* query (a bar, 8 or 32 bars, the whole piece, which may be done at leisure or by `count`), and the amount that must be *prepared before the next playback deadline* (a short lookahead window, which sets the budget). The contract bounds the work of each (the work of a window follows its own tick count; a count does not depend on the range), but does not decide the lookahead budget, which is the consumer's.

The native measurement plan that turns this into evidence is [5.4](#54-performance-measurements-planned-not-gates). It reports preparation times and how often a stated budget is missed, and says plainly which real-time conclusions it supports.

### 3.2 Whole-frame windows and exact musical cuts

**Window bounds are whole frames; a musical cut can fall between frames.** The bounds of a window are two whole frame numbers, so a window is a **sample bin** or a run of sample bins. The start of bar 2 at 128 quarter-note BPM, 4/4, 44.1 kHz (TB) is at **82,687.5 frames**, which no bound can name. The contract adds no field for fractional bounds. A caller has two ways to use whole-frame windows with such a cut, and both rest on the rules already stated (half-open windows, the endpoints, tiling):

**(1) Sample-bin scheduling, with `nearest-frame` assignment.** A caller that fills sample bins asks for each bin's events with `assign: "nearest-frame"`: every tick is in exactly one bin, the bin of the sample it is rendered on (`nearestFrame`, which the result carries). The bar-2 downbeat at 82,687 + 1/2 has nearest frame 82,688, so it is in the bin that starts at 82,688 and not in the one before. With a dense division, divisions [20,000] (a step of 1,323/1,280 ≈ 1.0336 frames, so there are ticks within a frame of the bar line), four-frame bins around it (computed):

| Bin | Assignment | Ticks (exact time, nearest frame) |
|---|---|---|
| [82,684, 82,688) | `nearest-frame` | 82,684 + 511/1,280 (82,684); 82,685 + 277/640 (82,685); 82,686 + 597/1,280 (82,686): **3 ticks; the downbeat is not here** |
| [82,688, 82,692) | `nearest-frame` | **82,687 + 1/2, the bar-2 downbeat (82,688)**; 82,688 + 683/1,280 (82,689); 82,689 + 363/640 (82,690); 82,690 + 769/1,280 (82,691): 4 ticks |
| [82,684, 82,688) | `time` | the same three **and the downbeat** (floor frame 82,687): 4 ticks |
| [82,688, 82,692) | `time` | 82,688 + 683/1,280; 82,689 + 363/640; 82,690 + 769/1,280; 82,691 + 203/320: 4 ticks, **without the downbeat** |

Each tick is in one bin under either assignment; they differ only for a tick whose time is between frames, as at the bar line (fixtures `window-bar-line-dense-bins-nearest-frame` and `-time`, two files each, and WI3 for division 1).

**(2) Exact section selection, by filtering a covering window.** A caller that wants exactly the ticks of an exact section [*a*, *b*) (a bar, a phrase, a section; *a* and *b* exact times, possibly fractional, for instance from `resolve` of a coordinate) queries the **covering window** [⌊*a*⌋, ⌈*b*⌉) with `assign: "time"` and **keeps the positions whose exact time, `time.frame` plus `time.remainder`, lies in [*a*, *b*)**. The covering window holds every tick of the section (a tick with *x* ≥ *a* has ⌊*x*⌋ ≥ ⌊*a*⌋, and one with *x* < *b* has ⌊*x*⌋ < ⌈*b*⌉) and, besides, only the ticks in [⌊*a*⌋, *a*) and [*b*, ⌈*b*⌉), each interval less than one frame wide, which the filter drops. The covering end ⌈*b*⌉ is at most ⌈*L*⌉ whenever *b* ≤ *L*, so the endpoint rule never refuses it. Example (TB, divisions [4]):

- **Bar 1 = [0, 82,687.5).** The covering window [0, 82,688) returns **17** positions: the 16 ticks of bar 1 and, last, the bar-2 downbeat (2,1,0) at 82,687 + 1/2 (floor frame 82,687, so it is in the window). The filter *x* < 82,687.5 drops it: **16**, the ticks of bar 1.
- **Bar 2 = [82,687.5, 165,375).** The covering window [82,687, 165,375) returns **16** positions, the first being the downbeat at 82,687 + 1/2; the filter drops none (there is no tick of bar 1 in [82,687, 82,687.5): a tick is always at least one frame before the next bar line).
- **A count of the section** is the count of the covering window minus the ticks in its slack: `count` of [0, 82,688) is 17, the slack tick is read from the one-frame window [82,687, 82,688) (it holds the downbeat), so the exact count of bar 1 is 16. The slack windows are one frame wide, so they hold a handful of positions at most.

Fixtures `window-covering-bar-1-by-time` and `window-covering-bar-2-by-time` hold the two covering windows, and `count-covering-bar-1-by-time` the count 17; a seeded test (below) checks the rule against a brute-force exact selection. **No new request field, no change to the endpoints or to tiling.** What 0.4 does not offer is a window with fractional bounds; an exact selection is always this filter.

The model checks the covering-and-filter rule on 600 random timelines and random fractional cuts, against a brute-force selection of the exact section: it is always equal (22 ticks were dropped at the start side and 19 at the end side over the run).

## 4. Exactness, rounding and arithmetic, in one place

1. **No floating point anywhere.** Times, cycle lengths, phases and periods are exact rationals. A count is an exact integer.
2. **The bound applies to required reduced outputs; wide intermediates never refuse** (as in 0.2 and 0.3). The required outputs are: for `window`, the positions; for `count`, the count (at most about 2 × 10^15, never near the bound); for `phase`, the coordinates, cycle indices, phases and the cycle summary; for `unphase`, the positions and the cycle summary; for `coincidence`, the period and the positions. A request component above 2^127 − 1 is refused as written, at its own path.
3. **Rounding.** None except `nearestFrame` (⌊*x* + 1/2⌋, an exact half to the later frame). Window membership is decided on the exact time, never on a rounded frame; `nearest-frame` is membership of the nearest frame, which is the same decision shifted by 1/2.
4. **Phases and periods are computed from the exact anchor**, never accumulated, so there is no drift ([2.6](#26-unphase)).
5. **Order of evaluation** is the fixed check order of 2.8, so the same bad request always gets the same error.

---

## 5. Compatibility and verification

### 5.1 What is preserved

- **0.1:** every answer to a request identified as 0.1 stays byte for byte what it is, with `version-99-0` the one documented changed response in the frozen corpus. `operation` in a 0.1 request is still `unknown-field`.
- **0.2 and 0.3:** every answer to a request identified as 0.2 or 0.3 stays byte for byte what the shipped 0.3 build returns. That includes a 0.2 request naming `locate`, `phase` or any other operation (its 0.2 error and message) and a 0.3 request naming one of the five new operations ([`operation-not-in-0-3`](../../fixtures/raw/operation-not-in-0-3.json)).
- **Explicitly versioned 0.4 requests are new support.** They were refused by the 0.3 build as an unsupported version, so they are not a compatibility exception.
- The grid entries of the Rust API stay grid-only and unchanged; the viewer is not changed by 0.4.

**Operation errors that stay exact** (each checked byte for byte on the three surfaces): the existing [`operation-in-0-1-request`](../../fixtures/raw/operation-in-0-1-request.json), [`operation-not-in-0-2`](../../fixtures/raw/operation-not-in-0-2.json), [`operation-wrong-type`](../../fixtures/raw/operation-wrong-type.json), `operation-not-in-0-3`, the 0.3 raw cases, and three new pinning cases: `operation-window-in-0-3-request` (a 0.3 request naming `window` with its fields: the 0.3 `allowed-value` error, five names), `operation-phase-in-0-2-request` (the 0.2 error, three names) and `operation-count-in-0-1-request` (`unknown-field`).

### 5.2 The two existing fixtures that change

Adding 0.4 to the supported list changes every `unsupported-version` answer, because each lists the supported versions. **Two existing fixture files change, and only these two:**

- [`fixtures/raw/version-99-0.json`](../../fixtures/raw/version-99-0.json): `"supportedVersions":["0.1","0.2","0.3","0.4"]` and the message "Contract version 99.0 is not supported. Supported versions: 0.1, 0.2, 0.3, 0.4."
- [`fixtures/raw/unsupported-version-0-9.json`](../../fixtures/raw/unsupported-version-0-9.json) (added in 0.3): the same list and sentence. **`"0.9"` is still refused as unsupported** (as the 0.3 draft said it would be); only its list and message change. The envelope `version` stays `"0.1"` and `requestedVersion` stays `"0.9"`.

Every other `unsupported-version` case, for any well-formed version that is still unsupported (`"99.0"`, `"0.5"`, `"1.0"`, `"0.0"`), gets the same updated list; nothing else in the fixtures lists the versions. The frozen records keep their one line each (the 0.1 and 0.2 records' `version-99-0`), which is the documented exception, and the new frozen 0.3 record holds both. **The tests and documents that treat `"0.4"` as an unsupported example change with it, to `"0.5"`:** `grep` finds 16 places in 9 test files (`decoder.rs` ×2, the contract `operations.rs`, the contract `timing.rs` ×4, `agreement.rs` ×2, `compat_0_3.rs`, `api.rs`, the engine `operations.rs` ×2, `timing_typed.rs`, the engine `timing.rs` ×2), the version-negotiation text of the wire reference, and the "planned, not in 0.3" notes of the README and the API guide. They are test code and documents, not fixtures; the expected answers of `"0.5"` are the same as those of `"0.4"` today. The `"0.4"` in `fixtures/matrix/requests.jsonl` line 425 is a tempo value, not a version.

### 5.3 Correctness checks (gates)

1. **A frozen 0.3 record, new.** Before any code changes, an ignored capture test (the mechanism of `capture_outcomes_0_2`: it refuses to run after a source edit and refuses to overwrite) records what the unchanged 0.3 build answers, from commit `dc25b11`, into `fixtures/compat/outcomes-0-3.tsv` and a seeded generated set (requests stored, answers as length and SHA-256, errors in full), committed alone and never rewritten. Contents: the 41 0.3 fixtures, the 20 inverse pairs as `locate` requests, a seeded `locate` and `offset` set, and the 0.3 corpus of earlier releases. The 0.1 record (869 cases) and the 0.2 record (457 cases) stay as they are. The 0.4 dispatcher is compared with all three on the library, the real CLI process and the compiled Wasm; **the only lines that differ are `version-99-0` and `unsupported-version-0-9`** (the documented exceptions), checked apart.
2. **Replays.** The grid, viewer and 821 matrix requests, and the 0.2 and 0.3 records' requests, rewritten to version 0.4 (with `operation` omitted and with the operation each already names), equal the record's answers apart from the `version` field. The replay excludes only the frozen requests that name an operation 0.4 newly recognizes (expected: `operation-not-in-0-3`, which names `phase`, and the cases naming `locate` or `offset`), each verified unchanged under its own version, and a test asserts that the excluded set is exactly that.
3. **The new fixtures on three surfaces: native Rust, the real CLI and the compiled Wasm.** Each of the 111 new fixture files is answered identically (byte for byte) by native Rust (the decoded entries and the typed entries), the real `timetravel` process and the compiled Wasm bridge in Node, and equals its committed expected document. Invalid UTF-8 stays covered on the Rust and CLI byte-input paths; the Wasm text interface cannot receive those bytes.
4. **Exact fixture expectations are derived independently of the engine, in three layers.** (a) **The expected documents come from an independent derivation**: the exact-fraction model of this draft (Python, outside the engine, with a brute-force path for every operation), run before any engine code exists and committed first, so that every new test starts red. (b) **The extended `BigRational` reference model of `reference_model.rs` re-derives them in Rust** (window by brute force: every tick of every overlapping bar, filtered by exact time, no clipping; count by enumeration for small windows and by inclusion–exclusion over the requested divisions for large ones; phase, unphase and a brute-force period search) and **must reproduce every committed file; the model never writes a fixture**, which reverses the 0.3 arrangement (where the Rust model generated the files). (c) The engine is then held to the files. A fixture is accepted only when (a) and (b) agree; a disagreement is a finding, not an edit. The derivation scripts are kept under `fixtures/derivation/` with the SHA-256 of their output, are not run by `scripts/check.sh` (a one-off, as the 0.3 schema check was), and need no new tool in the build.
5. **Seeded properties, on all three surfaces:** `count` equals the length of the window's `positions` for every valid, materializable query, and an otherwise valid window above the cap returns the `positions` error exactly when `count` is above 200,000; adjacent windows tile under both rules (random partitions, including partitions ending at the endpoint); unphase of phase and phase of unphase round trip over supported inputs; unphase equals `offset` of the anchor by (cycle + phase) × length, which ties the new operations to the shipped one; every coincidence point has phase 0 under every cycle, the period is minimal, and every point equals `offset` by *k* × *P*. A seeded 0.4 matrix is added to the ignored matrix tests (step 4c); its test count is confirmed against the actual ignored list before the full run, as in 0.2 and 0.3.
6. **A window at the positions limit** (TA, division 6, [0, 800,000,000), 200,000 positions, about 51 MB) is checked at run time against the reference model, not stored as a fixture, as the existing `divisions-24000-24001` case is.
7. **Coverage:** the 80% line-coverage floor on the engine, EngineApi, contract and decoder stays; the new modules are inside it.
8. **Existing local checks** (`scripts/check.sh`, `scripts/check-recorded.sh`, and `scripts/verify-clean-checkout.sh <exact squash commit>` with `Full run: yes`) stay. GitHub Actions stays out.

### 5.4 Performance measurements (planned, not gates)

Two kinds of measurement, **kept apart** in the report and in every table: **A. native scheduling-preparation evidence**, and **B. compiled Node/Wasm bulk evidence**. Both are measurements, never merge gates, reported apart from the estimates of 2.11 and 3.1. Browser latency stays unverified until it is run in a browser.

**A. Native Rust scheduling-preparation measurement.** A new native program in `crates/timetravel-measure` (a new binary beside the existing native timing program, in the same fixed report layout, outside `scripts/check.sh`, release profile), calling the **typed** entries (`answer_window_typed`, `answer_count_typed`) in-process: no JSON, no process start, no Wasm. Workloads (TA, 120 quarter-note BPM, 4/4, 48 kHz, unless stated):

| Workload | What is queried | Divisions and event counts (computed) |
|---|---|---|
| **Short lookahead windows** | consecutive windows of 480, 4,800 and 48,000 frames (10 ms, 100 ms, 1 s) sliding across a 32-bar region | sparse [5, 6] (40 a bar: about 0.2, 2 and 20 events a window); medium [5, 6, 7, 9, 10, 12, 16, 24, 32, 48, 60, 64] (624 a bar); dense [1,000, 1,500, 2,000, 2,400, 3,000, 4,000, 4,800, 6,000] (44,800 a bar: about 224, 2,240 and 22,400 events a window) |
| **Section queries** | 8-bar and 32-bar windows; the same ranges by `count` only | sparse 320 and 1,280 events; medium 4,992 and 19,968; dense (cap-limited) the largest section within 200,000 (4 bars), and the 8- and 32-bar ranges tiled into adjacent windows within the cap |
| **Repeated edits** | a scheduler holding *H* seconds of prepared windows of 100 ms (4,800 frames); a random edit (a changed division set, alternating sparse [5, 6] and medium) invalidates every window from the edit to the horizon, and they are rebuilt in order on one thread. **Two times are recorded apart for every edit:** **T1, the time to the first replacement window** (the earliest invalidated window, the one playback reaches first), and **T2, the time to rebuild the remaining lookahead** (the other invalidated windows up to the horizon); their sum is reported as a third figure and never replaces either | 1,000 edits for each horizon *H* of 1 s, 4 s and 16 s (10, 40 and 160 windows); the number of windows and events rebuilt per edit; T1 and T2 each with p50, p95, p99 and worst |
| **Section and cap cases** | the last windows of the timeline; a window at 200,000 positions; a `count` of a million bars (CT3); and a `count` over a concrete high-divisor workload (below) | confirms or corrects the inferred cost of 2.4 |

**Deadline misses for the first window** are measured against a **stated time budget B1**: the first replacement window must be ready within B1 of the edit. The program takes B1 as an input and reports every value it is given; the plan proposes **1 ms, 2 ms and 5 ms** (the owner may change them). For each B1 it reports misses over edits (T1 above B1) and, when there are none, the 95% upper bound 3/*n* of the true miss rate. For the remaining windows it reports, as a derived figure with its assumption stated (playback runs in real time and reaches the first replacement window B1 after the edit, then one window every 100 ms), the fraction of edits in which every remaining window was ready before playback reached it. T1 and T2 are never merged into one percentile.

**The high-divisor `count` workload (a concrete, valid request).** Timeline TW (60 quarter-note BPM, 4/4, 1,000,000 Hz: every span is 1,000,000 frames, so every division up to 1,000,000 is available), 64 distinct divisions, each at most 1,000,000 (the `division` limit) and 64 in all (the `divisions-per-request` limit), chosen as **the 64 values up to 1,000,000 with the most divisors** (ties by value). Only five values up to 1,000,000 have 240 divisors (720,720, 831,600, 942,480, 982,800 and 997,920); the others in the list have 192 to 224. The inputs:

```
332640 360360 393120 415800 443520 471240 480480 491400 498960 514080 524160 526680 540540
554400 556920 574560 582120 589680 600600 604800 617760 622440 628320 637560 642600 655200
665280 685440 687960 693000 695520 702240 706860 718200 720720 739200 742560 748440 753480
756000 766080 771120 772200 776160 785400 786240 790020 803880 807840 813960 831600 856800
861840 887040 900900 907200 917280 926640 942480 957600 960960 970200 982800 997920
```

Windows: one bar [0, 4,000,000) and a million bars [0, 4,000,000,000,000), both by `count` (a window would need over 113 million positions a bar, far above the cap). **Computed, not measured:** the values have 2,039 distinct reduced denominators between them and 36,693 Möbius terms per span; the count of one span is 28,428,240 (the independent sum of Euler's φ over the denominators), so **a bar counts 113,712,960 ticks and a million bars 113,712,960,000,000**. This workload is a concrete high-divisor case, **not a proven worst case** (the upper bound of 2.4 is looser). The measured times replace the inferred cost.

Each case records: **the workload** (request shape, window length, divisions); **the machine** (model, chip, core count, memory, macOS version); **the build profile** (release, opt-level, LTO, `rustc` version, the commit); **event counts** (per query: minimum, median, maximum; total built); **the sample count** (at least 1,000 measured queries per case after at least 100 warm-up queries; 1,000 edits per repeated-edit scenario, each edit one sample of T1 and one of T2); the **p50, p95, p99 and the worst observed time**, in the same unit; and, **for an explicit budget** (stated, as above: B1 for the first replacement window; for the short lookahead windows a budget per window length, which the program takes as input and prints), **how often preparation misses it** (misses over samples, and, when there are no misses, the 95% upper bound 3/*n* of the true miss rate). The timer is a monotonic clock around the call alone; allocation, the typed request building and the result drop are inside it and said so. The machine is idle and nothing else is controlled; any load test is a separate, labelled run.

**Which conclusions the evidence supports, and which it does not.** It is **scheduling-preparation evidence**: the distribution of the time one thread of this machine needs to prepare a window or a rebuild with the native typed API, and how often it misses the budgets stated. It supports statements such as "on this machine and build, preparing a 100 ms window of density *D* took *p*99 ms in *n* samples", "the first replacement window after an edit took *p*99 ms and missed a 2 ms budget in *m* of *n* edits" and "rebuilding the rest of a 4 s lookahead took *p*95 ms". It does **not** support a hard real-time guarantee: the machine runs a general-purpose scheduler without real-time priority, the program is single-threaded and uncontended, the engine allocates, the audio callback is not measured, the worst observed time is a sample maximum and not a bound, and no other hardware or load is tried. A consumer that needs a guarantee sets its own margin over the worst observed time and prepares further ahead.

**B. Compiled Node/Wasm bulk measurements** (as for 0.2 and 0.3, a release bridge built from the commit reported, run in Node, not in a browser): a window at the positions limit (200,000 positions: request and response bytes, linear memory before and after, resident peak, cold and warm call time); `count` over a million bars; `phase` and `unphase` with 10,000 items; `coincidence` with 16 cycles and 1,000 points; and a 1,010,000-bar timeline read as windows sized by `count` to fit the viewer worker's cap (time per window). Response sizes and memory are reported here only, never mixed with the native figures.

---

## 6. Proposed fixtures

Files in the C4 `RecordedExample` shape (`name`, `description`, `request`, `expected`) under `fixtures/window/`, `fixtures/count/`, `fixtures/phase/`, `fixtures/unphase/` and `fixtures/coincidence/`; each error is a raw-input case in `fixtures/raw/`. Timelines: TA 120 quarter-note BPM, 4/4 as 1+1+1+1, 48 kHz (B = 96,000, spans 24,000); TB 128 BPM, 4/4, 44.1 kHz (B = 165,375/2 = 82,687.5, spans 20,671.875); TC 120 BPM, 7/8 as 2+2+3, 48 kHz (spans 24,000, 24,000, 36,000, B = 84,000); TE 128 BPM, 7/8 as 2+2+3, 44.1 kHz (B = 1,157,625/16; the end of bar 1,010,000 is 73,075,078,125); **TF 130 BPM, 4/4 as 1+1+1+1, 48 kHz** (B = 1,152,000/13, spans 288,000/13; the end of bar 1,010,000, *L*, is 89,501,538,461 + 7/13, not a whole number); **TW 60 BPM, 4/4, 1,000,000 Hz** (spans 1,000,000 frames, B = 4,000,000). *L* is 96,960,000,000 for TA, a whole number. "f + r" is a frame and its remainder; (b, s, p/q) is a coordinate. Messages are illustrative.

### 6.1 window and count

| Fixture | Input | Expected |
|---|---|---|
| **WI1** `window-512-frame-block` | TB, `nearest`, divisions [4]; [5,120, 5,632) | one position: (1,1,1/4) at 5,167 + 31/32, frames 5167 and 5168, nearest 5168, seconds 15/128, [4]; frameCount 512 |
| **WI2** `window-adjacent-blocks-tile` (3 files) | TA, divisions [5, 6]; [3,600, 4,800), [4,800, 6,000), [3,600, 6,000) | (1,1,1/6) at 4,000 [6]; then (1,1,1/5) at 4,800 [5]; then both. The tick on the shared bound is in the later window only |
| **WI3** `window-assign-by-nearest-frame` (4 files) | TB, divisions [1]; [82,176, 82,688) and [82,688, 83,200), each with `time` and with `nearest-frame` | bar 2 starts at 82,687 + 1/2, nearest frame 82,688. `time`: (2,1,0) in the first window (floor frame 82,687), none in the second. `nearest-frame` (intervals [82,175.5, 82,687.5) and [82,687.5, 83,199.5)): none in the first, (2,1,0) in the second, with `nearestFrame` 82,688. The neighbouring span starts, 62,015.625 and 103,359.375, are in neither window. Each window is empty or holds the one tick, never both, never neither |
| **WI4** `window-over-a-bar-line-in-7-8` | TC, divisions [2, 3]; [83,000, 85,000) | one position: (2,1,0) at 84,000 [2, 3]. Bar 1's last ticks (66,000, 72,000) and bar 2's next (92,000, 96,000) are outside |
| **WI5** `window-inside-a-bar-too-dense-for-a-grid` | TW, divisions [250,000]; [999,990, 1,000,010) | step 4 frames, one bar holds 1,000,000 positions; the window holds **5**, all on whole frames, each [250000]: (1,1,124,999/125,000) at 999,992; (1,1,249,999/250,000) at 999,996; (1,2,0) at 1,000,000; (1,2,1/250,000) at 1,000,004; (1,2,1/125,000) at 1,000,008. frameCount 20. The same five under `nearest-frame` |
| **WI5c** `window-control-grid-for-the-bar-is-refused` (raw) | TW, the **grid** request `startBar` 1, `barCount` 1, divisions [250,000] | `limit-exceeded`, limit `positions` 200000, with the suggestion. The grid refusal that WI5 succeeds against |
| `window-empty` | TA, divisions [1]; [5,000, 5,000) | no positions, frameCount 0 |
| `window-at-the-origin` (2 files) | TA, divisions [1]; [0, 24,000) with `nearest-frame`; and [1, 24,001) with `time` | the first: one position (1,1,0) at 0, nearest 0. The second: (1,2,0) at 24,000 only (the origin tick is before the window) |
| **WT1** `window-last-tick-at-the-end-of-the-timeline` | TA, divisions [24,000], `time`; [96,959,999,998, 96,960,000,000). *L* = 1,010,000 × 96,000 = 96,960,000,000, a whole number, so ⌈*L*⌉ = *L* and the window ends at the endpoint | the last two legal ticks, one frame apart, both [24000]: (1,010,000,4,11,999/12,000) at frame 96,959,999,998 and **(1,010,000,4,23,999/24,000) at frame 96,959,999,999, the last tick (one frame before *L*)**; frameCount 2; `unavailableSpans` empty |
| **WT2** `window-terminal-tiles` (5 files) | the same timeline and divisions. `time`: [*L* − 2, *L* − 1) and [*L* − 1, *L*). `nearest-frame`: [*L* − 2, *L* − 1), [*L* − 1, *L*) and [*L*, *L* + 1) (⌈*L* + 1/2⌉ = *L* + 1) | `time`: one tick in each. `nearest-frame` (exact intervals [*L* − 2.5, *L* − 1.5), [*L* − 1.5, *L* − 0.5) and [*L* − 0.5, *L* + 0.5) cut to below *L*): one tick in each of the first two, `nearestFrame` 96,959,999,998 and 96,959,999,999; **the third, the bin at frame *L* that straddles the end, is legal and empty**. No gap and no duplicate: the tiles together are the two ticks of WT1 |
| `window-terminal-nearest-whole` | the same, `nearest-frame`, [*L* − 2, *L* + 1) (the endpoint) | both ticks, `nearestFrame` 96,959,999,998 and 96,959,999,999; equal to the three tiles of WT2 together |
| **WT3** `window-last-tick-fractional-end` (2 files) | **TF**: 130 quarter-note BPM, 4/4 as 1+1+1+1, 48 kHz (B = 1,152,000/13, spans 288,000/13), *L* = 1,163,520,000,000/13 = 89,501,538,461 + 7/13; divisions [22,153] (step 1.00004 frames). `time` [89,501,538,459, 89,501,538,462) (⌈*L*⌉ = 89,501,538,462); and `nearest-frame` [89,501,538,460, 89,501,538,463) (⌈*L* + 1/2⌉ = 89,501,538,463) | two ticks in each: (1,010,000,4,22,151/22,153) at 89,501,538,459 + 155,049/287,989 and **(1,010,000,4,22,152/22,153) at 89,501,538,460 + 155,060/287,989, the last tick, 288,000/287,989 (about 1.00004) frames before *L***. `time`: frames [89,501,538,459, …460] and [89,501,538,460, …461]. `nearest-frame`: `nearestFrame` 89,501,538,460 and 89,501,538,461. The bins above the last tick up to the endpoint are legal and empty: `time` [89,501,538,461, …462) and `nearest-frame` [89,501,538,462, …463) hold no tick (count 0) |
| `window-two-ticks-in-one-sample` | TA, divisions [24,000, 23,999]; [1, 2) | **two** positions, both with floor frame 1: (1,1,1/24,000) at frame 1 exactly [24000] and (1,1,1/23,999) at 1 + 1/23,999 [23999], frames 1 and 2. Distinct exact ticks that round to one sample are two positions |
| `window-one-bar-divisions-5-6` | TA, divisions [5, 6]; [384,000, 480,000) (bar 5) | **40** positions, from (5,1,0) at 384,000 [5, 6], then (5,1,1/6) at 388,000, (5,1,1/5) at 388,800, … to (5,4,4/5) at 475,200 and (5,4,5/6) at 476,000; 9,988 B (computed) |
| **BL1** `window-bar-line-dense-bins-nearest-frame` (2 files) | TB, divisions [20,000] (step 1,323/1,280 frames), `nearest-frame`; [82,684, 82,688) and [82,688, 82,692) | first bin: 3 positions, 82,684 + 511/1,280 (`nearestFrame` 82,684), 82,685 + 277/640 (82,685), 82,686 + 597/1,280 (82,686); **second bin: the bar-2 downbeat (2,1,0) at 82,687 + 1/2, `nearestFrame` 82,688, then 82,688 + 683/1,280 (82,689), 82,689 + 363/640 (82,690), 82,690 + 769/1,280 (82,691)**: 4 positions ([3.2](#32-whole-frame-windows-and-exact-musical-cuts)) |
| **BL2** `window-bar-line-dense-bins-time` (2 files) | the same, `time` | first bin: the same three and **the downbeat** (floor frame 82,687): 4 positions; second bin: 82,688 + 683/1,280, 82,689 + 363/640, 82,690 + 769/1,280, 82,691 + 203/320, **without the downbeat**: 4 positions |
| **BL3** `window-covering-bar-1-by-time` | TB, divisions [4], `time`; [0, 82,688) (the covering window of the exact bar 1, [0, 82,687.5)) | **17** positions: the 16 ticks of bar 1 and, last, **(2,1,0) at 82,687 + 1/2** (nearest not requested); the exact-time filter *x* < 82,687.5 leaves 16 |
| **BL4** `window-covering-bar-2-by-time` | TB, divisions [4], `time`; [82,687, 165,375) (the covering window of the exact bar 2, [82,687.5, 165,375)) | **16** positions, from (2,1,0) at 82,687 + 1/2 to (2,4,3/4) at 160,207 + 1/32; the filter *x* ≥ 82,687.5 drops none |
| `window-skips-an-unavailable-division` | TC, divisions [30,000]; [47,990, 48,010) | span 3 only: 9 positions from 48,000 in steps of 1.2 frames (48,000, 48,001 + 1/5, 48,002 + 2/5, …); the window touches spans 2 and 3, so `unavailableSpans` lists **only span 2** (division 30,000, framesPerStep 4/5); span 1, which the window does not touch, is not listed (the whole-list rule of `locate` and `offset` would add it; decided against, [D-8](#d-8-the-unavailablespans-of-a-window-r-1-accepted-2026-12-08)) |
| **CT1** `count-matches-the-window` (derived) | every window fixture above, as a `count` request | each count equals the length of the corresponding `positions`: WI1 1; WI2 1, 1, 2; WI3 `time` 1, 0 and `nearest-frame` 0, 1; WI4 1; WI5 5; WT1 2; WT2 `time` 1, 1 and `nearest-frame` 1, 1, 0; WT2 whole 2; WT3 2 and 2; `window-two-ticks-in-one-sample` 2; one bar 40. A test derives these |
| **CT2** `count-a-bar-the-window-refuses` | TW, divisions [250,000]; [0, 4,000,000) | `"count":"1000000"`; the window of the same request is WI5c's `positions` refusal |
| **CT3** `count-without-expanding` | TW, divisions [1,000,000, 250,000, 3]; [0, 4,000,000,000,000) (a million bars) | `"count":"4000008000000"`. Hand check, by inclusion–exclusion over one span: 1,000,000 + 250,000 + 3 − 250,000 − 1 − 1 + 1 = 1,000,002 distinct fractions (the three sets overlap in 0 only, except 250,000 inside 1,000,000), times 4 spans = 4,000,008 a bar, times 1,000,000 bars |
| `count-no-division-available` | TA, divisions [24,001]; [0, 96,000) | `"count":"0"`; four unavailable spans (framesPerStep 24,000/24,001) |
| `count-empty-window` | TA, divisions [1]; [5,000, 5,000) | `"count":"0"` |
| `count-assign-nearest-frame-boundary` | TB, divisions [1]; [82,688, 83,200) with `nearest-frame` (WI3's second window) | `"count":"1"` (the tick at 82,687 + 1/2 is in this window by nearest frame, and `time` counts 0 for the same frames) |
| `count-covering-bar-1-by-time` | TB, divisions [4]; [0, 82,688) with `time` (BL3's covering window) | `"count":"17"`: the covering window counts the bar-2 downbeat too; the exact count of bar 1 is 16 once the slack tick (read from the one-frame window [82,687, 82,688)) is removed ([3.2](#32-whole-frame-windows-and-exact-musical-cuts)) |
| `count-two-ticks-in-one-sample` | TA, divisions [24,000, 23,999]; [1, 2) | `"count":"2"` (two distinct exact ticks, one sample) |
| `count-8-bars-divisions-5-6` and `count-32-bars-divisions-5-6` | TA, divisions [5, 6]; [0, 768,000) and [0, 3,072,000) | `"count":"320"` and `"count":"1280"` (40 distinct ticks a bar; the shared tick at each span start counted once) |
| `count-at-the-materialization-cap` and `count-just-above-the-cap` | TA, divisions [5, 6]; [0, 480,000,000) (5,000 bars) and [0, 480,096,000) (5,001 bars) | `"count":"200000"` and `"count":"200040"`: the count answers above the cap |
| `count-terminal-time` and `count-terminal-nearest-whole` | the windows of WT1 and `window-terminal-nearest-whole` | `"count":"2"` each |
| **WI5b** `window-at-the-positions-limit` (run time, not stored) | TA, division 6; [0, 800,000,000) | 200,000 positions, 51,381,005 B (computed); checked against the model at run time |
| **WS1** `window-8-and-32-bars` (run time, not stored) | TA, divisions [5, 6]; [0, 768,000) and [0, 3,072,000) | 320 positions (78,660 B) and 1,280 positions (317,893 B, computed); the 32-bar window equals four consecutive 8-bar windows position for position, and each count equals its `positions`; checked against the model at run time |
| `window-one-beyond-the-positions-limit` (raw) | TA, division 6, [0, 800,000,001) | `limit-exceeded`, `positions` 200000 (count 200,001) |
| `window-5001-bars-over-the-cap` (raw) | TA, divisions [5, 6]; [0, 480,096,000) | `limit-exceeded`, `positions` 200000 (count 200,040); the same request as `count-just-above-the-cap` answers there |

`WI5`, in full, request and then result (the result is written on one line here and in the fixture file):

```json
{"version":"0.4","operation":"window","tempo":{"value":"60","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":1000000,"window":{"firstFrame":"999990","endFrameExclusive":"1000010"},"divisions":[250000]}
```

```json
{"kind":"window-result","version":"0.4","window":{"firstFrame":"999990","endFrameExclusive":"1000010","frameCount":"20"},"positions":[{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"124999","denominator":"125000"}},"time":{"frame":"999992","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"124999","denominator":"125000"},"frames":["999992"],"divisions":[250000]},{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"249999","denominator":"250000"}},"time":{"frame":"999996","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"249999","denominator":"250000"},"frames":["999996"],"divisions":[250000]},{"coordinate":{"bar":1,"span":2,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"1000000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"1","denominator":"1"},"frames":["1000000"],"divisions":[250000]},{"coordinate":{"bar":1,"span":2,"fraction":{"numerator":"1","denominator":"250000"}},"time":{"frame":"1000004","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"250001","denominator":"250000"},"frames":["1000004"],"divisions":[250000]},{"coordinate":{"bar":1,"span":2,"fraction":{"numerator":"1","denominator":"125000"}},"time":{"frame":"1000008","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"125001","denominator":"125000"},"frames":["1000008"],"divisions":[250000]}],"unavailableSpans":[]}
```

`WI3`, second window with `nearest-frame`, in full (the first window is the same request with `[82176, 82688)` and answers `"positions":[]`):

```json
{"version":"0.4","operation":"window","tempo":{"value":"128","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":44100,"window":{"firstFrame":"82688","endFrameExclusive":"83200"},"divisions":[1],"assign":"nearest-frame"}
```

```json
{"kind":"window-result","version":"0.4","window":{"firstFrame":"82688","endFrameExclusive":"83200","frameCount":"512"},"positions":[{"coordinate":{"bar":2,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"82687","remainder":{"numerator":"1","denominator":"2"}},"elapsedSeconds":{"numerator":"15","denominator":"8"},"frames":["82687","82688"],"nearestFrame":"82688","divisions":[1]}],"unavailableSpans":[]}
```

`CT3`, in full:

```json
{"version":"0.4","operation":"count","tempo":{"value":"60","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":1000000,"window":{"firstFrame":"0","endFrameExclusive":"4000000000000"},"divisions":[1000000,250000,3]}
```

```json
{"kind":"count-result","version":"0.4","window":{"firstFrame":"0","endFrameExclusive":"4000000000000","frameCount":"4000000000000"},"count":"4000008000000","unavailableSpans":[]}
```

### 6.2 phase and unphase

| Fixture | Input | Expected |
|---|---|---|
| **PH1** `phase-three-beat-cycle-in-4-4` | TA; cycle 3 spans; instants (1,1,0), (1,4,0), (2,2,1/2) | cycleFrames 72,000, loopCycles 1, loopFrames 72,000. Cycle 0 phase 0; cycle 1 phase 0 (span count 3); span count 11/2, 11/6 of a cycle: cycle 1, phase 5/6 |
| **PH2** `phase-cycle-between-frames` | TB; cycle 1/1,000 second; (1,1,1/5) | the cycle is 441/10 frames (loopCycles 10, loopFrames 441); (1,1,1/5) is at 33,075/8 frames, 375/4 cycles: cycle 93, phase 3/4 |
| **PH3** `phase-dotted-quarter-over-7-8` | TC; cycle 3/8 whole-notes (36,000 frames); (2,1,0), (4,1,0) | cycleFrames 36,000. (2,1,0): cycle 2, phase 1/3; (4,1,0): cycle 7, phase 0 |
| **PH3b** `phase-dotted-quarter-with-anchor` | the same, anchor (1,2,0) (frame 24,000); (2,1,0), (4,1,0), (1,1,0) | cycle 1, phase 2/3; cycle 6, phase 1/3; **cycle −1, phase 1/3** (24,000 frames before the anchor is −2/3 of a cycle) |
| **PH4** `phase-span-cycle-uneven-meter` | TC; cycle 1 span; (1,3,1/2) | no cycle summary (spans of 24,000 and 36,000 frames; a 1-span cycle is not a supported case); span count 5/2: cycle 2, phase 1/2 |
| **PH4b** `phase-two-span-cycle-in-2-3-2-3` (2 files, the second named `…-as-frames`) | **TG**: 120 quarter-note BPM, **10/8 as 2+3+2+3**, 48 kHz (spans 24,000, 36,000, 24,000, 36,000; B = 120,000); cycle 2 spans; instants (1,2,0), (1,3,0), (1,4,1/2), (2,1,0) | **no cycle summary**, although every two-span cycle is exactly 60,000 frames from any anchor (none of the three supported cases: not a time unit, the spans are unequal, and 2 is not a multiple of 4). Span progress: (1,2,0) cycle 0, phase 1/2; (1,3,0) cycle 1, phase 0; (1,4,1/2) cycle 1, phase 3/4; (2,1,0) cycle 2, phase 0. **The same instants with a cycle of 60,000 `frames`** (a supported case) report cycleFrames 60,000, loopCycles 1, loopFrames 60,000 and the elapsed-time phases 2/5, 0, 7/10, 0 (frames 24,000, 60,000, 102,000 and 120,000): span progress and elapsed-time progress differ at the same instants |
| **PH5** `phase-bar-cycle-counted-in-spans` | TC; cycle 3 spans (one bar); (1,3,1/2), (2,1,0), (2,3,0); then the same instants with a cycle of 1 bar | cycleFrames 84,000 (3 spans is a whole bar), loopCycles 1. **Spans: (1,3,1/2) is cycle 0, phase 5/6; (2,1,0) is cycle 1, phase 0; (2,3,0) is cycle 1, phase 2/3.** With 1 bar the same first instant is cycle 0, phase **11/14** (66,000 of 84,000 frames): a span cycle counts spans, a bar cycle counts time |
| **PH6** `phase-loop-of-82687-and-a-half-frames` | TB; cycle 1 bar; frames 0, 82,687, 82,688, 165,374, 165,375, 165,376 and 82,687 + 1/2 | cycleFrames 165,375/2, **loopCycles 2, loopFrames 165,375**. 0: cycle 0, phase 0. 82,687: (1,4,165,371/165,375), cycle 0, phase 165,374/165,375. **82,688: (2,1,4/165,375), cycle 1, phase 1/165,375.** 165,374: cycle 1, phase 165,373/165,375. 165,375: (3,1,0), cycle 2, phase 0. 165,376: cycle 2, phase 2/165,375. **82,687 + 1/2: (2,1,0), cycle 1, phase exactly 0** |
| **PH7a** `phase-just-below-one-and-at-the-boundary` | TA; cycle 1 bar; frames 95,999, 96,000, 96,001 | cycle 0, phase 95,999/96,000; cycle 1, phase 0; cycle 1, phase 1/96,000. The phase is never 1 |
| **PH7b** `phase-negative-cycles` | TA; cycle 1 bar, anchor (2,1,0); frames 0, 48,000, 96,000, 192,000 | cycle −1, phase 0; cycle −1, phase 1/2; cycle 0, phase 0; cycle 1, phase 0 |
| `phase-instant-as-seconds` | TB; cycle 1 whole-note (165,375/2 frames); `seconds` 1/2 | frame 22,050: (1,2,1/15), cycle 0, phase 4/15 |
| **UP1** `unphase-loop-does-not-drift` | TB, `nearest`; cycle 1 bar; cycles 0, 1, 2, 3, 10, 1,000, 1,009,999, phase 0 | the exact frames: 0; 82,687 + 1/2 (nearest 82,688); 165,375; 248,062 + 1/2 (nearest 248,063); 826,875; 82,687,500; **83,514,292,312 + 1/2 (nearest 83,514,292,313, at (1,010,000,1,0))**. A loop rounded to 82,688 frames is late by 1/2, 1, 3/2, 5, 500 and **504,999.5** frames at those cycles (an early 82,687 loop by the same amounts). cycleFrames 165,375/2, loopCycles 2, loopFrames 165,375 |
| `unphase-inverse-of-phase-three-beat` | TA; cycle 3 spans; (0, 0), (1, 0), (1, 5/6) | (1,1,0), (1,4,0), (2,2,1/2): the instants of PH1 |
| `unphase-inverse-of-phase-loop` | TB; cycle 1 bar; (1, 1/165,375), (2, 0), (1, 0) | (2,1,4/165,375) at frame 82,688; (3,1,0) at 165,375; (2,1,0) at 82,687 + 1/2: the instants of PH6 |
| `unphase-negative-cycle` | TA; cycle 1 bar, anchor (2,1,0); (−1, 1/2) | (1,3,0) at 48,000 |
| **UP4** `unphase-span-cycle-uneven-meter` | TC; cycle 2 spans; (0, 1/2), (1, 0), (1, 1/2), (2, 0), (3, 0), (4, 0) | (1,2,0) at 24,000; (1,3,0) at 48,000; (2,1,0) at 84,000; (2,2,0) at 108,000; (3,1,0) at 168,000; (3,3,0) at 216,000. **The phase-0 starts of cycles 0 to 4 are frames 0, 48,000, 108,000, 168,000 and 216,000: the cycles are 48,000, 60,000 and 60,000 frames long, and then the pattern repeats (cycle 3 starts two bars, 168,000 frames, after cycle 0)**; no cycle summary |
| `unphase-sevenths-of-a-bar-reach-division-7` | TB, divisions [7], `nearest`; cycle 1/7 bar (loopCycles 2, loopFrames 23,625); cycles 0 to 7, phase 0 | (1,1,0) at 0; (1,1,4/7) at 11,812 + 1/2, nearest 11,813; (1,2,1/7) at 23,625; (1,2,5/7) at 35,437 + 1/2; (1,3,2/7) at 47,250; (1,3,6/7) at 59,062 + 1/2; (1,4,3/7) at 70,875; **(2,1,0) at 82,687 + 1/2**; every one reached by division 7 |

`PH6` first part, in full (request, then result), with the instants of the fractional-frame bar boundary:

```json
{"version":"0.4","operation":"phase","tempo":{"value":"128","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":44100,"cycleLength":{"amount":{"numerator":"1","denominator":"1"},"unit":"bars"},"points":[{"frame":"0"},{"frame":"82687"},{"frame":"82688"},{"frame":"165374"},{"frame":"165375"},{"frame":"165376"},{"frame":"82687","remainder":{"numerator":"1","denominator":"2"}}]}
```

```json
{"kind":"phase-result","version":"0.4","cycleFrames":{"numerator":"165375","denominator":"2"},"loopCycles":"2","loopFrames":"165375","points":[{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"cycle":"0","phase":{"numerator":"0","denominator":"1"}},{"coordinate":{"bar":1,"span":4,"fraction":{"numerator":"165371","denominator":"165375"}},"cycle":"0","phase":{"numerator":"165374","denominator":"165375"}},{"coordinate":{"bar":2,"span":1,"fraction":{"numerator":"4","denominator":"165375"}},"cycle":"1","phase":{"numerator":"1","denominator":"165375"}},{"coordinate":{"bar":2,"span":4,"fraction":{"numerator":"165367","denominator":"165375"}},"cycle":"1","phase":{"numerator":"165373","denominator":"165375"}},{"coordinate":{"bar":3,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"cycle":"2","phase":{"numerator":"0","denominator":"1"}},{"coordinate":{"bar":3,"span":1,"fraction":{"numerator":"8","denominator":"165375"}},"cycle":"2","phase":{"numerator":"2","denominator":"165375"}},{"coordinate":{"bar":2,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"cycle":"1","phase":{"numerator":"0","denominator":"1"}}]}
```

`UP1` request (the first four items of its result are the first four positions of `unphase-loop-does-not-drift`, shown here for cycles 0 to 3 and `nearest`):

```json
{"version":"0.4","operation":"unphase","tempo":{"value":"128","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":44100,"cycleLength":{"amount":{"numerator":"1","denominator":"1"},"unit":"bars"},"items":[{"cycle":"0","phase":{"numerator":"0","denominator":"1"}},{"cycle":"1","phase":{"numerator":"0","denominator":"1"}},{"cycle":"2","phase":{"numerator":"0","denominator":"1"}},{"cycle":"3","phase":{"numerator":"0","denominator":"1"}}],"frameRounding":"nearest"}
```

```json
{"kind":"unphase-result","version":"0.4","cycleFrames":{"numerator":"165375","denominator":"2"},"loopCycles":"2","loopFrames":"165375","points":[{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"0","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"0","denominator":"1"},"frames":["0"],"nearestFrame":"0","divisions":[]},{"coordinate":{"bar":2,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"82687","remainder":{"numerator":"1","denominator":"2"}},"elapsedSeconds":{"numerator":"15","denominator":"8"},"frames":["82687","82688"],"nearestFrame":"82688","divisions":[]},{"coordinate":{"bar":3,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"165375","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"15","denominator":"4"},"frames":["165375"],"nearestFrame":"165375","divisions":[]},{"coordinate":{"bar":4,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"248062","remainder":{"numerator":"1","denominator":"2"}},"elapsedSeconds":{"numerator":"45","denominator":"8"},"frames":["248062","248063"],"nearestFrame":"248063","divisions":[]}],"unavailableSpans":[]}
```

### 6.3 coincidence

| Fixture | Input | Expected |
|---|---|---|
| **CO1** `coincidence-3-against-4` | TA; cycles 1/3 and 1/4 bar; count 3 | lcm(1, 1) ÷ gcd(3, 4) = 1 bar: periodFrames 96,000, periodSeconds 2; (1,1,0) at 0, (2,1,0) at 96,000, (3,1,0) at 192,000 |
| **CO2** `coincidence-two-thirds-and-three-quarters-of-a-bar` | TA; cycles 2/3 and 3/4 bar | lcm(2, 3) ÷ gcd(3, 4) = 6 bars: periodFrames 576,000, periodSeconds 12; bars 1, 7, 13 at 0, 576,000, 1,152,000 |
| **CO3** `coincidence-half-second-and-beat-at-128` | TB; cycles 1/2 second and 1 span (the spans are equal) | 22,050 and 165,375/8 frames: periodFrames 330,750 (15 half-seconds, 16 beats, 4 bars), periodSeconds 15/2; (1,1,0), (5,1,0) at 330,750, (9,1,0) at 661,500 |
| **CO4** `coincidence-between-frames` | TB, `nearest`; cycles 3 spans and 1 bar | 496,125/8 and 165,375/2 frames: periodFrames 496,125/2 (3 bars), periodSeconds 45/8; (1,1,0) at 0; **(4,1,0) at 248,062 + 1/2, frames 248,062 and 248,063, nearest 248,063**; (7,1,0) at 496,125 |
| **CO5** `coincidence-spans-in-7-8-whole-bars` | TC; cycles 2 and 3 spans (all in spans; spans unequal) | periodSpans 6; the period is two whole bars, so also periodFrames 168,000 and periodSeconds 7/2; (1,1,0), (3,1,0) at 168,000, (5,1,0) at 336,000 |
| **CO6** `coincidence-spans-in-7-8-not-whole-bars` | TC; cycles 2 and 4 spans | periodSpans 4 and **no** periodFrames (a bar is 3 spans): (1,1,0) at 0; (2,2,0) at 108,000; (3,3,0) at 216,000 |
| `coincidence-period-only` | TA; cycles 1/3 and 1/4 bar; count 0 | periodFrames 96,000, periodSeconds 2, `points` empty |
| `coincidence-from-an-anchor` | TA; cycles 8,000 and 12,000 frames; anchor (1,2,0) | period 24,000 frames: (1,2,0) is the anchor itself at 24,000, then (1,3,0) at 48,000 and (1,4,0) at 72,000 (the anchor plus 0, 1 and 2 periods) |
| `coincidence-period-beyond-the-timeline-count-0` | TA; one cycle of 2,000,000 bars (the period, 192,000,000,000 frames, is longer than the 1,010,000-bar timeline); `count` 0 | periodFrames 192,000,000,000, periodSeconds 4,000,000, `points` empty: **the period alone**, though the next occurrence is outside the timeline |
| `coincidence-period-beyond-the-timeline-count-1` | the same; `count` 1 | the same period and one point, **the anchor (1,1,0) at frame 0, the first occurrence**; `count` 2 would be `bar-number` (CO-E6 pins the boundary) |
| `coincidence-spans-and-time-in-even-spans` | TA; cycles 1 span and 1/2 second (the spans are equal, so no `unit-mix`) | periodFrames 24,000, periodSeconds 1/2; (1,1,0), (1,2,0), (1,3,0) |

`CO6`, in full (request, then result):

```json
{"version":"0.4","operation":"coincidence","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3],"sampleRate":48000,"cycleLengths":[{"amount":{"numerator":"2","denominator":"1"},"unit":"spans"},{"amount":{"numerator":"4","denominator":"1"},"unit":"spans"}],"count":3}
```

```json
{"kind":"coincidence-result","version":"0.4","periodSpans":{"numerator":"4","denominator":"1"},"points":[{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"0","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"0","denominator":"1"},"frames":["0"],"divisions":[]},{"coordinate":{"bar":2,"span":2,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"108000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"9","denominator":"4"},"frames":["108000"],"divisions":[]},{"coordinate":{"bar":3,"span":3,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"216000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"9","denominator":"2"},"frames":["216000"],"divisions":[]}],"unavailableSpans":[]}
```

### 6.4 raw-input cases

| Fixture | Input | Expected error (all `0.4` unless noted) |
|---|---|---|
| `window-end-before-first` | TA; first 4,800, end 4,000 | `invalid-field`, `window.endFrameExclusive`, `allowed-range` |
| `window-beyond-the-endpoint-time` | TA, divisions [24,000], `time`; [*L* − 2, *L* + 1) = [96,959,999,998, 96,960,000,001) (one frame beyond the endpoint ⌈*L*⌉ = *L*) | `limit-exceeded`, `bar-number` 1010000, `window.endFrameExclusive` |
| `window-beyond-the-endpoint-nearest-frame` | the same, `nearest-frame`; [*L* − 2, *L* + 2) (one frame beyond the endpoint *L* + 1) | the same |
| `window-beyond-the-endpoint-fractional-end` | TF, divisions [22,153], `time`; [89,501,538,459, 89,501,538,463) (one frame beyond ⌈*L*⌉ = 89,501,538,462); the same window under `nearest-frame` is valid (its endpoint is …463) | the same |
| `count-beyond-the-endpoint-time` and `count-beyond-the-endpoint-nearest-frame` | the first two requests above, as `count` | the same |
| `window-assign-not-allowed` | `assign` `"floor"` | `invalid-field`, `assign`, `allowed-value` |
| `window-first-frame-sign` | `firstFrame` `"-1"` | `invalid-field`, `window.firstFrame`, `decimal-text` |
| `window-one-beyond-the-positions-limit` | TA, division 6, [0, 800,000,001) | `limit-exceeded`, `positions` 200000 |
| **WI5c** `window-control-grid-for-the-bar-is-refused` | TW grid, bar 1, divisions [250,000], version `"0.4"` | `limit-exceeded`, `positions` 200000, `suggestion` |
| `window-with-grid-field` | a window request carrying `startBar` | `invalid-field`, `startBar`, `unknown-field` |
| `window-5001-bars-over-the-cap` | TA, divisions [5, 6]; [0, 480,096,000) | `limit-exceeded`, `positions` 200000 (count 200,040) |
| `count-with-frame-rounding` | a count request carrying `frameRounding` | `invalid-field`, `frameRounding`, `unknown-field` |
| `phase-zero-cycle` | TA; a cycle of 0/1 bars | `invalid-field`, `cycleLength.amount`, `greater-than-zero` |
| `phase-negative-cycle` | amount numerator `"-1"` | `invalid-field`, `cycleLength.amount.numerator`, `decimal-text` |
| `phase-unit-not-allowed` | unit `beats` | `invalid-field`, `cycleLength.unit`, `allowed-value` |
| `phase-instant-item-form` | an instant with `frame` and `seconds` | `invalid-field`, `points[0]`, `item-form` |
| `phase-instant-beyond-the-last-bar` | TE; frame 73,075,078,125 | `limit-exceeded`, `bar-number`, `points[0]` |
| `phase-cycle-index-beyond-bound` | TA; cycle 1/(2^127 − 1) frames; frame 96,000 (cycle index about 1.6 × 10^43) | `unrepresentable-value`, `exact-value-bound`, `points[0]` |
| `unphase-phase-one` | phase 1/1 | `invalid-field`, `items[0].phase`, `allowed-range` |
| `unphase-phase-negative` | phase numerator `"-1"` | `invalid-field`, `items[0].phase.numerator`, `decimal-text` |
| `unphase-cycle-plus-sign` | cycle `"+1"` | `invalid-field`, `items[0].cycle`, `decimal-text` |
| `unphase-missing-phase` | an item with only `cycle` | `invalid-field`, `items[0].phase`, `required` |
| `unphase-before-origin` | TA; cycle 1 bar; (−1, 1/2) from the origin | `invalid-field`, `items[0].cycle`, `before-origin` |
| `unphase-bar-beyond-the-limit` | TA; cycle 1 bar; (1,010,000, 0) (cycle 1,009,999 is valid, UP1) | `limit-exceeded`, `bar-number`, `items[0].cycle` |
| `coincidence-no-cycles` | `cycleLengths` `[]` | `invalid-field`, `cycleLengths`, `allowed-range` |
| `coincidence-too-many-cycles` | 17 cycles | `limit-exceeded`, `cycles-per-request` 16, `cycleLengths` |
| `coincidence-count-over-limit` | `count` 1,001 | `limit-exceeded`, `coincidence-count` 1000, `count` |
| `coincidence-count-negative` | `count` −1 | `invalid-field`, `count`, `allowed-range` |
| `coincidence-zero-cycle` | a cycle of 0/1 frames | `invalid-field`, `cycleLengths[0].amount`, `greater-than-zero` |
| **CO-E1** `coincidence-unit-mix` | TC; cycles of 1 span and 1/2 second | `invalid-field`, `cycleLengths[1].unit`, `unit-mix` |
| **CO-E5** `coincidence-period-beyond-bound` | TA; cycles of 100,000,000,000,000,000,039 and 100,000,000,000,000,000,129 frames (both prime) | `unrepresentable-value`, `exact-value-bound`, `cycleLengths` (the period, 10,000,000,000,000,000,016,800,000,000,000,000,005,031 frames, is above 170,141,183,460,469,231,731,687,303,715,884,105,727) |
| **CO-E6** `coincidence-point-beyond-the-last-bar` | TA; one cycle of 2,000 bars; `count` 506 | `limit-exceeded`, `bar-number`, `count` (point 505 is in bar 1,010,001; `count` 505 is valid) |
| `operation-window-in-0-3-request` | a 0.3 request naming `window`, with `window` and `divisions` | `0.3`, `invalid-field`, `operation`, `allowed-value`, "Operation must be one of grid, resolve, reexpress, locate or offset." |
| `operation-phase-in-0-2-request` | a 0.2 request naming `phase`, with its fields | `0.2`, `invalid-field`, `operation`, `allowed-value`, "Operation must be one of grid, resolve or reexpress." |
| `operation-count-in-0-1-request` | a 0.1 request naming `count`, with a `window` | `0.1`, `invalid-field`, `operation`, `unknown-field` |
| `operation-not-in-0-4` | a 0.4 request naming `ramp` | `0.4`, `invalid-field`, `operation`, `allowed-value`, "Operation must be one of grid, resolve, reexpress, locate, offset, phase, unphase, coincidence, window or count." |
| `grid-0-4-error-carries-0-4` | a 0.4 grid request with start bar 0 | `0.4`, `invalid-field`, `startBar`, `positive-whole-number` |

Counts (the raw rows above are the canonical raw list; the 6.1 rows that say "raw" are the same files): **31 window files** (WI1, three WI2, four WI3, WI4, WI5, `window-empty`, two `window-at-the-origin`, `window-skips-an-unavailable-division`, WT1, the five files of WT2, `window-terminal-nearest-whole`, the two of WT3, `window-two-ticks-in-one-sample`, `window-one-bar-divisions-5-6`, the four of BL1 and BL2, BL3 and BL4); **13 count files** (CT2, CT3, `count-no-division-available`, `count-empty-window`, `count-assign-nearest-frame-boundary`, `count-covering-bar-1-by-time`, `count-two-ticks-in-one-sample`, the two bar counts, the two cap counts, the two terminal counts); **12 phase files** (PH1, PH2, PH3, PH3b, PH4, the two of PH4b, PH5, PH6, PH7a, PH7b, `phase-instant-as-seconds`); **6 unphase files** (UP1, the two inverses, `unphase-negative-cycle`, UP4, the sevenths); **11 coincidence files** (CO1 to CO6, `coincidence-period-only`, `coincidence-from-an-anchor`, `coincidence-spans-and-time-in-even-spans` and the two beyond-the-timeline files); and **38 raw-input files** (13 window and count, 6 phase, 6 unphase, 8 coincidence, 5 version and operation): **111 new files**, with CT1, WI5b and WS1 generated or checked at run time and not stored. The two changed files are `version-99-0` and `unsupported-version-0-9`.

---

## 7. Decisions

**The owner's decisions 1 to 5 of 2026-12-08, the acceptance of R-1 and R-2, and the three clarifications of the third revision are applied** and are recorded below as D-1 to D-10 with the revision they caused. **No contract decision remains open.**

### D-1: window membership, the end of the timeline and the result (owner decisions 1 and 2)

- **Membership:** exact time in a half-open interval, restricted to [0, *L*), with `time` the default and `nearest-frame` the same decision shifted by 1/2 ([2.3](#23-window)). `window` and `count` are separate operations; both assignments, half-open windows, the 200,000-position cap on materialized windows, clipped enumeration, WI3, WI5 and WI5c are kept.
- **`nearestFrame` is included automatically whenever `assign` is `nearest-frame`.**
- **The terminal rule (owner decision 2):** the largest exclusive endpoint is ⌈*L*⌉ for `time` and ⌈*L* + 1/2⌉ for `nearest-frame`; a request beyond it is `bar-number` at `window.endFrameExclusive`; every legal tick is retrievable in its assigned bin; `count` follows the same membership and endpoints. This replaces the first draft's refusal of any interval end above *L*.
- **`unavailableSpans`:** the spans the window touches (accepted, D-8).

### D-2: what `count` counts (owner decision 3)

- **Applied:** the number of distinct exact ticks, with shared division membership merged; distinct exact ticks that round to the same sample count separately; `count` stays available above the materialization cap; `count` equals the returned position count for the same valid, materializable query; an otherwise valid window above the cap returns the `positions` error; CT3 is kept as the evidence that `count` can answer a range far larger than a materialized section. It takes the `window` fields without `frameRounding`.
- **Left out:** per-division counts and the number of bars touched.

### D-3: phase and unphase (owner decision 4)

- **Applied:** `phase` and `unphase` are exact inverses over supported inputs; canonical phase in [0, 1) and never 1; negative cycle indices allowed when the resulting time is within the timeline; span progress is distinguished from elapsed-time progress under unequal grouping (PH5); every cycle is derived from the exact anchor so rounding cannot drift (UP1); the 7/8 2+2+3 prose is corrected (48,000, 60,000 and 60,000 frames, then repeat); the loop metadata (`cycleFrames`, `loopCycles`, `loopFrames`, the proposal's A6) is kept where it applies.

### D-4: coincidence (owner decision 5)

- **Applied:** shared anchor; the proposed names and limits (16 cycles, `count` 0 to 1,000); `count` 0 returns the period alone even when the next occurrence is outside the timeline; for a positive count the anchor is the first occurrence; `unit-mix` is kept in unequal grouping and documented as a 0.4 scope choice. Per-cycle anchors, pulse trains, cursors, a caller-defined minimum step, per-division counts, MIDI ticks, tempo and meter maps, viewer migration, audio playback and GPU execution stay outside this increment.

### D-5: version gating and the two changed fixtures

- **Proposed, and in line with the compatibility requirements:** the five operations exist from 0.4 only; 0.1 to 0.3 answers are byte for byte unchanged; `version-99-0` and `unsupported-version-0-9` change (list and message) and are the only existing fixtures that do; the frozen 0.1 and 0.2 records are preserved and a frozen 0.3 record is captured first, from `dc25b11`, and never rewritten; the tests that name `"0.4"` as unsupported move to `"0.5"`.

### D-6: coincidence keeps the shared anchor

- **Applied:** all cycles start at one anchor (the proposal's D8). Differently anchored cycles are out of scope, and the contract text says so, with the example of 2.7 (a half-bar and a third-bar cycle that start 1/12 bar apart never meet, yet the shared-anchor formula would claim bar 2). A later additive `anchors` field would need a result that can say "never" as well as list meetings.

### D-7: new vocabulary and limits

- **Applied:** the operation names `window`, `count`, `phase`, `unphase`, `coincidence`; the rule `unit-mix`; the limits `cycles-per-request` 16 and `coincidence-count` 1,000; `positions` reused for windows; `points-per-request` reused for `points` and `items`.

### D-8: the `unavailableSpans` of a window (R-1, accepted 2026-12-08)

- **Accepted:** `window` and `count` report **only the touched unavailable spans**: a division is listed for the span numbers the cut interval overlaps. `locate` and `offset` keep listing everything. Example (TC, division 30,000, window [47,990, 48,010)): one entry, span 2, not spans 1 and 2. Why: the metadata scales with the window (64 unavailable divisions and a 20-frame window inside one span give 64 entries, about 8 KB, instead of 256, about 32 KB). Pinned by `window-skips-an-unavailable-division`.

### D-9: instants and the name `unphase` (R-2, accepted 2026-12-08)

- **Accepted:** the anchor and the points of `phase`, and the anchor of `unphase` and `coincidence`, may be **an exact coordinate, a frame (with an optional remainder) or seconds** (exactly one form, `item-form` otherwise), wherever the draft allows an instant; the name **`unphase`** stays. Example: phasing an onset at frame 123,456 takes one request.

### D-10: whole-frame windows, exact sections and the metadata conditions (clarifications of 2026-12-08)

- **Applied:** [3.2](#32-whole-frame-windows-and-exact-musical-cuts) states how whole-frame windows serve sample-bin scheduling (`nearest-frame`) and exact sections (a covering window filtered on exact time), with no new request field; the endpoint and tiling rules are unchanged. [2.5](#25-phase) and [2.7](#27-coincidence) state the conditions for `cycleFrames`, `loopCycles`, `loopFrames`, `periodFrames` and `periodSeconds` as the supported cases of 0.4, with 2+3+2+3 as the example of a constant duration that is not reported, and describe `loopFrames` as a sample-aligned timing length. [5.4](#54-performance-measurements-planned-not-gates) reports the first replacement window apart from the rebuild of the remaining lookahead, with a concrete high-divisor workload.

---

## 8. Drafting choices made within the proposals (overrule any)

- Fields are `cycleLength` (one) and `cycleLengths` (several) rather than the proposal's `cycle` and `cycles`, so that a result's `cycle` always means the cycle index.
- `unphase` and `coincidence` accept `divisions` and `frameRounding` as `offset` does (membership of each point, and the full `unavailableSpans`); `phase` returns coordinates only.
- A cycle length is an unsigned fraction; `greater-than-zero` is the rule for a zero length.
- `count` in `coincidence` may be 0 (owner decision 5).
- `loopCycles` and `loopFrames` are the denominator and numerator of `cycleFrames`, written out so that a caller does not have to know that.
- Field paths for refused `unphase` items follow the 0.3 `offset` convention (`items[i].cycle` for the origin and bar limits, `items[i]` for an unrepresentable output); a coincidence point's errors name `count`; a window beyond the endpoint names `window.endFrameExclusive`.
- The window at the positions limit, and the 8- and 32-bar windows, are run-time checks, not stored fixtures (about 51 MB, 78 KB and 318 KB).
- The terminal fixtures use TA (a whole-number *L*) and TF (a fractional *L*); the last tick is always at least one frame before *L*, so the final bins are legal and empty (found in the model, [2.3](#23-window)).
- The derivation scripts are committed under `fixtures/derivation/` and are not run by `scripts/check.sh` (the owner's decision, 2026-12-08; [5.3](#53-correctness-checks-gates)).
- **Amendment during Build and Test (2026-12-08).** The text of 2.5, 2.6, 2.7 and 2.8 did not say where an invalid anchor falls against an invalid cycle summary or period. It now says what the implemented 0.4 engine does and what the committed fixtures already agree with: **the anchor first, then the summary or period, then the points** (`unit-mix` is raised after every cycle length passes its own checks and before the anchor). Nothing the engine answers changes; the order is pinned by `phase_and_unphase_judge_an_invalid_anchor_before_an_invalid_cycle_summary` and `coincidence_judges_an_invalid_anchor_before_an_invalid_period`.

## 9. Roadmap extras and what is not in 0.4

**Need a separate decision (not drafted, or drafted only as noted):**

| Item | Where it stands | Why it needs its own decision |
|---|---|---|
| A smaller window positions limit | the 200,000 limit is kept (owner decision 1); a full window answer is about 51 MB and the viewer worker accepts about 29,000 to 32,600 positions | a different limit changes a documented number and a consumer's paging; the draft makes `count` the sizing tool and tiling the way to page |
| A5, a caller-chosen minimum step | out of this increment (owner decision 5) | a new field on `window`, `unphase` and the grid, and a new availability rule |
| A2, pulse trains | out of this increment | its own operation and result shape; needed after 0.4 by Ratio Space and the renderer |
| Per-cycle anchors (D-6) | out of this increment | the result must be able to say "never" |
| Window paging by a cursor | out of this increment | adjacent windows and `count` already page without one |
| `count` per division | out of this increment | a feature of its own |
| Mixing `spans` with time cycles in an unequal grouping (`unit-mix`) | a 0.4 scope choice (2.7) | it can be lifted later without changing any 0.4 answer |
| Elapsed-time phase reported beside span phase for a `spans` cycle | not drafted | PH5 shows the two differ (5/6 against 11/14); the contract keeps one definition per unit and tells callers to use `bars` for time |

**Kept outside this draft, as asked:** MIDI ticks (still no release assigned), tempo and meter maps, rational tempo, pre-roll and negative positions, viewer migration (the viewer is not changed by 0.4), audio playback, GPU work, a request-wide `by`, batching with per-item outcomes, the exact crate, and GitHub Actions.

---

## 10. Implementation and verification plan

**For approval. No production code, fixture, test, commit, merge or push is made until this plan is approved.** There is no open contract decision. Scope: window, count, phase, unphase and coincidence, as specified above. Shape: the same two-stage intent as 0.2 and 0.3 (Code Generation, then Build and Test, one body of work, no Units), on a branch `contract-0-4-window-phase` from `main` at `dc25b11`. Each stage ends at its own completion gate; **the squash merge and the push each need a separate approval**; GitHub Actions stays out; MIDI ticks and every item of [section 9](#9-roadmap-extras-and-what-is-not-in-04) stay out.

### 10.1 Steps (Code Generation)

| # | Step | Result and evidence |
|---|---|---|
| 1 | **Branch, green start, frozen 0.3 baseline.** Branch from `dc25b11`; run format, clippy and the workspace tests on the unchanged tree. Add an ignored capture test (the mechanism of `capture_outcomes_0_2`: refuses to run after a source edit, refuses to overwrite) and record what the unchanged 0.3 build answers into `fixtures/compat/outcomes-0-3.tsv` and a seeded `generated-0-3.jsonl` (the 41 0.3 fixtures, the 20 inverse pairs as `locate`, a seeded `locate` and `offset` set, and the earlier corpora). **Commit it alone.** The 0.1 and 0.2 records and their SHA-256 values (`603067c6…231f7d`, `444803b0…403236`, `0dd68cc5…da62`) stay unchanged | the hashes of the new files are recorded; a test fails if any of the five frozen files changes |
| 2 | **The expectations, independently, before any code.** Derive the 111 new fixture files and the two changed ones with the exact-fraction model of this draft; **commit the Python derivation scripts under `fixtures/derivation/`** (not run by `scripts/check.sh`, no new tool in the build, a README naming how to rerun them) with a manifest of their SHA-256 and of each fixture's SHA-256, and the fixtures under `fixtures/`. The loaders and the tests that read them fail (red) | no expected value comes from the engine or from the Rust reference model |
| 3 | **Contract crate** (red first): version 0.4 and the supported list; the per-version operation sets and messages; request and result types (`WindowRequest`, `CountRequest`, `PhaseRequest`, `UnphaseRequest`, `CoincidenceRequest`, `InstantInput`, `CycleLengthInput`, `WindowSpec`, `Assign`); decoding in the check order of 2.8; the rule `unit-mix`; the limits `cycles-per-request` and `coincidence-count`; field paths and messages; fixture parsers | contract tests for every rule, path and limit; 111 + 2 fixtures decode |
| 4 | **Engine, exact layer:** fraction gcd and lcm, floor and ceiling, the coprime count by Möbius, with the wide fallback only in `exact_wide.rs`; the endpoint arithmetic ⌈*L*⌉ and ⌈*L* + 1/2⌉ | exact tests, including the large and wide cases (CT3, CO-E5, the phase bound) |
| 5 | **Engine, operations:** `window.rs` (clipped enumeration, both assignments, the cut to [0, *L*), the endpoint rule, touched spans, the count-before-build cap check), `count.rs`, `cycle.rs` (`phase`, `unphase`, the cycle summary), `coincidence.rs`; the entries `answer_window`, `answer_count`, `answer_phase`, `answer_unphase`, `answer_coincidence` and their typed forms; `Answer` gains five variants | the engine reproduces every committed expectation |
| 6 | **Reference model in Rust:** extend `reference_model.rs` (`BigRational`) with window (brute force, no clipping), count (enumeration, and inclusion–exclusion for large windows), phase, unphase, coincidence (brute-force period). It **must reproduce** the committed files and never writes one | a disagreement with the Python derivation is a finding, reported, not edited away |
| 7 | **Three surfaces:** the CLI runner and the bridge dispatch the new operations; extend `agreement.rs` and `process.rs`; every new fixture is answered identically by native Rust (decoded and typed), the real CLI process and the compiled Wasm in Node, and equals its committed file | the agreement tests (extended) |
| 8 | **Compatibility:** `compat_0_4.rs` compares the 0.4 dispatcher with the three frozen records on all three surfaces (only `version-99-0` and `unsupported-version-0-9` differ, checked apart), the replays under 0.4 (`operation` omitted and the named operation), the exclusion set (asserted exactly), prior-version gating, and the unsupported-version rule for any other version. The 16 places in 9 test files that name `"0.4"` as unsupported move to `"0.5"` | `compat_0_4` and the existing compat tests green |
| 9 | **Matrix and run-time checks:** a seeded 0.4 matrix in the ignored matrix tests (step 4c of `check.sh`), the 200,000-position window (WI5b), the 8- and 32-bar windows (WS1); `MATRIX_TEST_COUNT` and the required test-data list in `scripts/check.sh` (the two one-line edits of 0.3, nothing else), the count **confirmed against `matrix --ignored --list` before the full run** | the step 4c count equals the list |
| 10 | **Documents:** wire reference (operations, endpoints, `unavailableSpans`, limits, rules), API guide (the typed entries, section sizes and the execution model of 3.1), README, `docs/schema/request-0.4.schema.json` and `outcome-0.4.schema.json` (validated by a one-off script outside `check.sh`, no new validator or CI step), the checkpoint summary, the contract-summary amendments; the version-negotiation text moves `"0.4"` to supported | links and examples checked |
| 11 | **Measurements** (reported apart, never gates): (A) the native scheduling-preparation program in `crates/timetravel-measure`, release profile, workloads and records as in 5.4, **with T1 (first replacement window) and T2 (rebuild of the remaining lookahead) reported apart, first-window misses against the stated budgets B1 = 1, 2 and 5 ms, and the 64-value high-divisor `count` workload listed in 5.4**; (B) `measure/batch-wasm-0-4.mjs` for the compiled bridge in Node, response sizes and memory | the two reports, each labelled, with machine and build; native and Node/Wasm figures never in one table |
| 12 | **Local checks and the Code Generation gate:** `cargo llvm-cov clean --workspace` first (stale instrumented binaries inflated the 0.3 denominator once), then format, clippy and `scripts/check.sh` (about 14 minutes at 0.3, a measured miss against the five-minute aim, never a gate), and `scripts/check-recorded.sh`; coverage at or above the 80% floor; the code summary, the traceability and one review; **gate: approve Code Generation** | tested commit, coverage, runtime, failures and gaps reported |

### 10.2 Build and Test and the closing steps

13. **Build and Test:** `build-instructions`, `integration-test-instructions` (Standard), `test-results` with the tested SHA, coverage, runtime and the measurements of step 11 as **measurements** (native evidence and Node/Wasm evidence in separate tables, estimates in a third), the Target Verification Matrix, the traceability. **The full Chrome viewer suite and browser latency stay unverified for 0.4**; hosted CI is out of scope; the schema check is a one-off. **Gate: approve Build and Test.**
14. **Separate approvals, not part of this plan's approval:** the local squash merge into `main` (the 0.4 records and intent status included; the hook-written audit shards and unrelated working-tree files left out), the exact-commit checks and `bash scripts/verify-clean-checkout.sh <squash commit>` (must report `Full run: yes`); then, separately, a plain fast-forward push of `main` with `origin/main` confirmed against the local SHA, no tags, releases or Actions.

### 10.3 Verification map

| Requirement | Checked by | Surfaces |
|---|---|---|
| Window membership, both assignments, half-open tiling | WI1 to WI5, the tile fixtures; seeded random partitions against the brute-force models | Rust, CLI, Wasm |
| The terminal rule: last tick retrievable, no gap or duplicate, rejection beyond the endpoint | WT1 to WT3, `window-terminal-*`, the beyond-the-endpoint raw cases, a seeded test ending partitions at the endpoint under both rules, on a whole-number and a fractional *L* | Rust, CLI, Wasm |
| `count` equals the returned position count; above the cap the window is refused and `count` answers | CT1 (derived for every window fixture), CT2, CT3, the cap fixtures, `window-5001-bars-over-the-cap`, a seeded property | Rust, CLI, Wasm |
| Two distinct ticks in one sample count twice | `window-two-ticks-in-one-sample`, `count-two-ticks-in-one-sample` | Rust, CLI, Wasm |
| Phase and unphase exact inverses; negative indices; no drift | PH1 to PH7, the inverse fixtures, UP1 (1,009,999 loops), seeded round trips both ways, `unphase` = `offset` of the anchor | Rust, CLI, Wasm |
| Span progress against elapsed time; 2+2+3 cycles of 48,000, 60,000, 60,000; the 2+3+2+3 constant cycle that is not reported | PH4, PH4b (both files), PH5, UP4 | Rust, CLI, Wasm |
| **Exact sections by covering window and filter; sample-bin scheduling by `nearest-frame`** | BL1 to BL4, `count-covering-bar-1-by-time`, WI3; a seeded test that the covering window [⌊*a*⌋, ⌈*b*⌉) filtered by exact time equals a brute-force exact selection, on random fractional cuts | Rust, CLI, Wasm |
| **The metadata conditions** (`cycleFrames`, `loopCycles`, `loopFrames`, `periodFrames`, `periodSeconds` present in the supported cases and only there) | one fixture for each supported case and for an absent case (PH1, PH2, PH4, PH4b, PH5, CO1, CO5, CO6); a test that enumerates the conditions | Rust, CLI, Wasm |
| Coincidence period, `count` 0, anchor first, `unit-mix`, bounds | CO1 to CO6, the beyond-the-timeline files, the raw cases, a seeded brute-force period check | Rust, CLI, Wasm |
| Section sizes (40, 320, 1,280 ticks) and tiling | `window-one-bar-divisions-5-6`, the count files, WS1 | Rust, CLI, Wasm |
| 0.1, 0.2 and 0.3 preserved; the two changed fixtures; gating | the three frozen records, the replays, the exclusion set, `operation-*` raw cases | Rust, CLI, Wasm |
| Exact expectations independent of the engine | the Python derivation (step 2) and the Rust reference model (step 6), neither written by the engine | n/a |
| Scheduling-preparation evidence | native program (step 11 A): p50, p95, p99, worst; T1 (first replacement window) and T2 (rebuild of the rest) apart; first-window misses against B1 = 1, 2 and 5 ms; the high-divisor `count` workload | native Rust only |
| Bulk sizes and memory | Node/Wasm batch (step 11 B) | compiled Wasm in Node only |

### 10.4 Risks and what is already known

- **Runtime:** `check.sh` took 14 min 10 s at 0.3; the new matrix tests add to step 4c. No check is dropped; the miss is reported.
- **Test-data size:** 1,047,878 of 2,000,000 bytes are used. The frozen 0.3 record (about 230 KB, from the sizes of the 0.2 record) and the 111 files (about 160 KB, inferred) fit; the stored fixtures avoid the 8- and 32-bar and 51 MB windows on purpose.
- **Coverage gotcha:** clean `target/llvm-cov-target` before the coverage run.
- **Measurement honesty:** the native figures say how long preparation took on this machine, not that a real-time deadline is guaranteed ([5.4](#54-performance-measurements-planned-not-gates)). Browser evidence stays unverified.
- **Nothing blocks:** every contract decision is settled, so step 2 can start on approval.

### 10.5 What approval of this plan covers

Approval covers steps 1 to 14 as written, the intent and branch above, and the derivation scripts committed under `fixtures/derivation/` outside `scripts/check.sh`. It does not cover the squash merge or the push.
