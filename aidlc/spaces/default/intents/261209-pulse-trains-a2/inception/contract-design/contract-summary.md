# Contract 0.8 proposal: pulse trains (A2)

Status: proposal for design approval. No production code is written. Base: `origin/main` at `a54f9f4`.

Sources: `docs/proposals/substrate-review.md` (A2, section 7, the Tier 2 closeout of 2026-12-09), `docs/wire-reference.md` (0.4 `window`, `count`, `phase`, `unphase`; 0.6 pre-roll and the floor; 0.7 measures, maps and the check order), the shipped engine and contract crates, and `experiments/scheduling/`. Every acceptance value below was calculated with exact fractions in [pulse_oracle.py](./pulse_oracle.py), which shares no code with the engine, and where the shipped 0.7 build can answer the same question (`unphase` of the anchor by *k* cycles) the script compares the two: all 15 pulse cases (PT1 to PT13, PX1, PX2), the 3 cases that keep 0.7 capabilities in existing operations (GV1 to GV3), the 8 boundary existence checks and the 24 competing-error probes on `phase`, `unphase`, `coincidence` and `window` agree.

Decision labels: decisions of this proposal are **A2-D1 to A2-D11** (A2-D11 is the validation order of section 7). Earlier contract decisions are written with their contract, for example "0.2 D4" (the exact bound), "0.2 D2" (the error version) and "0.4 D8" (a shared anchor for coincidence).

## 1. Recommendation in one paragraph

Add **two operations to contract 0.8**: `pulses` (the pulses of one train inside a half-open frame window) and `pulse-count` (how many). A train is a repeating step of a rational length in one unit (`frames`, `seconds`, `whole-notes`, `bars` or `spans`) from an anchor, counted in the same measures that `offset`, `phase` and `unphase` already use. The step is the request's `cycleLength`, the same member and shape `phase` has; this document calls it the "period" in prose. Everything about windows is reused from `window` and `count`: whole-frame bounds, the two assignment rules, exact tiling, the ends of the timeline and the rule that `count` always equals the length of the positions. The new work is small: choosing the cycle indices that fall in a window, a written check order, and a bound on the output. 0.8 has its own operation set, but it inherits every 0.7 capability: no request at 0.1 to 0.7 can name the new operations, every existing request keeps its behaviour, and a 0.8 request still accepts ratio tempos, bars before bar 1 and `changes` and still means `grid` when `operation` is omitted. The one intentional change to an existing diagnostic is the supported-version list in an unsupported-version error. The viewer and prepared timelines stay out of this intent.

## 2. Contracts table

| # | Provider Unit | Consumer | Mechanism | Owner |
|---|---------------|----------|-----------|-------|
| 1 | Engine (`EngineApi`, new `pulse.rs`) | CLI (`timetravel`), WebAssembly bridge, Rust callers | One JSON request, one JSON answer, versioned wire contract 0.8 | Contract crate (`timetravel-contract`) |
| 2 | Engine typed API (`timetravel_engine::api`) | Downstream Rust callers (Seed Designer, Ratio Space, schedulers) | Typed requests `TypedPulsesRequest`, `TypedPulseCountRequest` and four entry points | Engine crate; no stability promise (section 9) |

## 3. The concrete case

120 quarter-note BPM, 4/4 grouped 1+1+1+1, 48 kHz. One whole note is 96,000 frames, one bar is 96,000, one span is 24,000 and one eighth note is 12,000. A pulse every three eighth notes is a cycle length of 3/8 `whole-notes`, which is 36,000 frames. The anchor is bar 1, span 1, fraction 0 (frame 0).

| k (`cycle`) | Frame | Coordinate (bar, span, fraction) | Where it sits |
|---|---|---|---|
| 0 | 0 | (1, 1, 0) | the anchor, a bar line |
| 1 | 36,000 | (1, 2, 1/2) | the middle of span 2 (a tick of division 2) |
| 2 | 72,000 | (1, 4, 0) | the start of span 4 |
| 3 | 108,000 | (2, 1, 1/2) | **past the bar line**: bar 2 starts at 96,000 and has no pulse on it |
| 4 | 144,000 | (2, 3, 0) | the start of span 3 of bar 2 |
| 5 | 180,000 | (2, 4, 1/2) | the middle of the last span |
| 6 | 216,000 | (3, 2, 0) | |
| 7 | 252,000 | (3, 3, 1/2) | |
| 8 | 288,000 | (4, 1, 0) | the train meets a bar line again after 3 bars: 8 pulses in 3 bars |

This is why the grid cannot give it. The generator divides each span on its own, so a cycle that crosses span and bar boundaries has to be computed over the whole timeline, which is what the measure does.

The request, and its answer for the window [0, 144,000), which holds exactly the four pulses 0, 36,000, 72,000 and 108,000:

```json
{"version":"0.8","operation":"pulses","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"cycleLength":{"amount":{"numerator":"3","denominator":"8"},"unit":"whole-notes"},"anchor":{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}}},"window":{"firstFrame":"0","endFrameExclusive":"144000"}}
```

```json
{"kind":"pulses-result","version":"0.8","window":{"firstFrame":"0","endFrameExclusive":"144000","frameCount":"144000"},"positions":[{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"0","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"0","denominator":"1"},"frames":["0"],"cycle":"0"},{"coordinate":{"bar":1,"span":2,"fraction":{"numerator":"1","denominator":"2"}},"time":{"frame":"36000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"3","denominator":"4"},"frames":["36000"],"cycle":"1"},{"coordinate":{"bar":1,"span":4,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"72000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"3","denominator":"2"},"frames":["72000"],"cycle":"2"},{"coordinate":{"bar":2,"span":1,"fraction":{"numerator":"1","denominator":"2"}},"time":{"frame":"108000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"9","denominator":"4"},"frames":["108000"],"cycle":"3"}]}
```

(A pulse position carries no `divisions`: a pulse is not a grid position. The result has no `unavailableSpans` either, because a request names no divisions.)

## 4. The same train across a tempo or meter change

The unit decides what stays constant. In all four cases bars 1 and 2 are 120 BPM 4/4, the change is at bar 3, and the anchor is bar 1, frame 0.

| Case | Change at bar 3 | Cycle length | Pulses (frame, coordinate) after the join |
|---|---|---|---|
| PT2 | 90 BPM, 7/8 grouped 2+2+3 | 3/8 `whole-notes` | 224,000 (3,2,0); 272,000 (3,3,1/3); 320,000 (4,1,1/2) |
| PT3 | the same change | 3/4 `seconds` (elapsed time) | 216,000 (3,1,3/4); 252,000 (3,2,7/8); 288,000 (3,3,2/3); 324,000 (4,1,5/8) |
| PT4 | 120 BPM, 7/8 grouped 2+2+3 (meter only) | 3/8 `whole-notes` | 216,000 (3,2,0); 252,000 (3,3,1/3); 288,000 (4,1,1/2) |
| PT5 | the same meter change | 1/2 `bars` | 192,000 (3,1,0); 234,000 (3,2,3/4); 276,000 (4,1,0) |

How to read them:

- **PT2.** In whole notes the train follows the tempo. Bar 3 starts at frame 192,000, exactly 2 whole notes in. Pulse 5 (15/8 whole notes) is at 180,000 and pulse 6 (18/8) is at 224,000, so that one step is 44,000 frames, not 36,000: the first 1/8 whole note is 12,000 frames at 96,000 a whole note, the next 2/8 is 32,000 at 128,000. The join falls between two pulses and nothing jumps, because every measure is continuous at the join (0.7, join rule 5).
- **PT3.** A cycle length in `seconds` ignores the change: 36,000 frames every step, and only the coordinates differ.
- **PT4.** A meter change alone does not move whole-note pulses (the whole-note length depends on the tempo and the counted note, not on the meter), so the spacing stays 36,000 and only the coordinates change.
- **PT5.** In `bars` the unit is the bar, whatever its length. A half bar is 48,000 frames in 4/4 and 42,000 in this 7/8 (a bar of 84,000), and the pulses land on the bar lines.
- **PT9** (`spans`, 3 spans, 7/8 from bar 3) gives pulses at span counts 0, 3, 6 and 9: frames 0, 72,000, 144,000 and 216,000. **PT11** (`spans`, a fractional 5/2 in the same map) crosses the uneven 7/8 bar: frames 0, 60,000, 120,000, 180,000, 240,000 and 312,000, the last gap longer (72,000) because the spans there are longer.

A fractional join, PT8 (140 BPM 4/4 grouped 2+2, then 90 BPM 7/8 grouped 3+2+2 at bar 3, join at frame 164,571 3/7): pulses at 154,285 5/7 (2,2,3/4), 196,571 3/7 (3,1,2/3), 244,571 3/7 (3,3,0) and 292,571 3/7 (4,1,1/3). Positions are always the exact frame plus remainder; a pulse is never replaced by a rounded frame.

**What this does not cover.** Two trains with different anchors, and their meetings, are not covered. Shared-anchor `coincidence` answers only cycles that start at one anchor, and it says nothing about differently anchored cycles (0.4 D8, unchanged). A pulse request has one anchor and one train.

## 5. Definitions

**Measure.** `measure(t)` is the one 0.7 defines for the cycle length's unit: elapsed frames or seconds; whole notes elapsed (linear in each segment, set by tempo and counted note); bar space (a bar is one unit whatever its length); the span count (a span is one unit). It is exact, strictly increasing and continuous at a join. The engine already has it as `TimelineMap::measure` and its inverse `time_at`.

**The train.** For a whole number *k* (the `cycle`, negative before the anchor) the pulse *k* is the instant *t* with `measure(t) = measure(anchor) + k × cycleLength`. The anchor is pulse 0.

**Anchor.** The same input as `phase`: a coordinate, a frame with an optional remainder, or seconds. On the wire it is optional with the default bar 1, span 1, fraction 0 (frame 0). It is checked like the `phase` anchor and need not be a grid tick.

**`cycleLength` (the "period").** `{amount, unit}`, the shape `phase` and `unphase` use: an unsigned fraction in any terms greater than zero, with exact components up to 2^127 − 1, in `frames`, `seconds`, `whole-notes`, `bars` or `spans`. It is one member in the wire request (`cycleLength`) and one field in the typed request (`cycle_length: TypedCycleLength`, the existing type, unchanged), with the same errors at the same paths (`cycleLength.amount.numerator`, `cycleLength.unit` and so on). Prose calls it the period; the word "period" in an existing result (`periodFrames`, `periodBars`, `periodWholeNotes`) means the meeting period of several cycles in `coincidence` and is unrelated: a pulse answer has no period member. There is no minimum cycle length: one shorter than a frame is valid and its pulses stay distinct positions (A5 stays out).

**Pre-roll.** The lattice runs backwards through bar 1 into the bars before it, down to the start of bar −999 (the 0.6 floor). In bars 0 to −999 the measure uses segment 1, as 0.7 states, so a count-in is laid out with the opening tempo and meter even when a `changes` entry follows. Pulses before the anchor have a negative `cycle`; a window may start below 0 and adjacent windows tile across frame 0 as `window` does. PT6: anchor bar 1, 3/8 whole notes, window [−96,000, 0) holds pulses −2 and −1 at −72,000 (0,2,0) and −36,000 (0,3,1/2); pulse −3 at −108,000 is outside. PT7: anchor bar 2 (frame 96,000), window [−96,000, 100,000) holds six pulses (cycle −5 to 0) at −84,000, −48,000, −12,000, 24,000, 60,000 and 96,000. PT12: the same anchor with a change to 90 BPM 7/8 at bar 2: the pre-roll pulses are unchanged and the pulses after the anchor are 144,000 (2,2,1/2) and 192,000 (2,3,2/3) (a 48,000-frame step in the faster segment, in place of 36,000).

**Frame assignment (exact versus rounded).** As `window`:

- `assign: "time"` (default): a pulse is in [*a*, *b*) when its exact time is, which is the same as its floor frame lying in [*a*, *b*).
- `assign: "nearest-frame"`: when its nearest frame (⌊*x* + 1/2⌋, an exact half going to the later frame) lies in [*a*, *b*). It also adds `nearestFrame` to every position, as does `frameRounding: "nearest"`.

The answer always carries the exact time; only membership and `nearestFrame` use rounding. PT8b: at 140 BPM 4/4 the whole note is 82,285 5/7 frames, so pulse 4 is at 123,428 4/7. In the windows [120,000, 123,429) and [123,429, 160,000), `time` puts pulse 4 in the first window and pulse 5 (154,285 5/7) in the second; `nearest-frame` puts pulse 4 (nearest frame 123,429) in the second window with pulse 5 and leaves the first empty.

**Distinct pulses that round to the same frame keep their own cycle indices.** Yes. A pulse is identified by its exact time and its `cycle`, never by a frame, so two pulses in one sample are two positions with two cycle indices; this is the `window` rule that distinct exact ticks are distinct positions. PX1 and PX2 (48 kHz, 120 BPM, a cycle length of 1/2 frame, anchor frame 0, window [0, 2)):

| `cycle` | Exact time | `time` rule | `nearest-frame` rule | Nearest frame | `frames` |
|---|---|---|---|---|---|
| −1 | −1/2 (bar 0, span 4, 47,999/48,000) | outside | in | 0 | `["-1","0"]` |
| 0 | 0 | in | in | 0 | `["0"]` |
| 1 | 1/2 | in | in | 1 | `["0","1"]` |
| 2 | 1 | in | in | 1 | `["1"]` |
| 3 | 3/2 | in | outside | 2 | `["1","2"]` |

`time` holds `cycle` 0, 1, 2 and 3 (two pairs share a floor frame); `nearest-frame` holds −1, 0, 1 and 2, with cycles −1 and 0 both at nearest frame 0 and cycles 1 and 2 both at nearest frame 1. A pulse a quarter frame before the window start can therefore belong to it under `nearest-frame`, which is the `window` rule too.

## 6. Windows, `count`, tiling and the ends of the timeline

For whole frames *a* ≤ *b* ≤ *c*, with *M*(x) the measure of x for `time` and of x − 1/2 for `nearest-frame`, each clamped to the timeline [*F*, *L*) (*F* the start of bar −999, −1,000 × *B*₁; *L* the end of bar 1,010,000):

- the pulses in [*a*, *b*) are the *k* whose pulse is on the timeline with *M*(*a*) ≤ measure(anchor) + *k* × cycleLength < *M*(*b*), that is *k* from ⌈(*M*(*a*) − μ₀) ÷ cycleLength⌉ up to ⌈(*M*(*b*) − μ₀) ÷ cycleLength⌉ − 1;
- `pulse-count` is the difference of those two ceilings. It builds nothing and costs the same for any window length;
- adjacent windows tile: [*a*, *b*) and [*b*, *c*) share *M*(*b*), so a pulse is in exactly one of them, including a pulse on or between frames at the shared bound, and `count`[*a*, *b*) + `count`[*b*, *c*) = `count`[*a*, *c*) under both rules;
- `count` equals the length of the positions of the same request, and the limit is decided from the count before anything is built.

PT1 windows: [0, 72,000) holds 0 and 36,000 (2); [72,000, 144,000) holds 72,000 and 108,000 (2); [144,000, 288,000) holds 144,000, 180,000, 216,000 and 252,000 (4); the pulse at 288,000 is in the next window. The three counts add up to 8, the count of [0, 288,000).

**The clamp.** The lattice is unbounded in both directions, but the timeline is not: a pulse before *F* or at or after *L* does not exist, even when its frame key would fall in the window. This matters only under `nearest-frame`, where the key is shifted by half a frame, and the tests below are built to catch a missing clamp. On the reference timeline (120 BPM, 4/4, 48 kHz): *F* = −96,000,000, *L* = 96,960,000,000, the lowest first frame is −96,000,000 under both rules, and the highest end is 96,960,000,000 under `time` and 96,960,000,001 under `nearest-frame` (0.6, "The lowest window start", and 0.4, "The terminal window"). The existence of the boundary pulses was confirmed with the shipped `unphase`: bar-start pulse −1000 exists and −1001 is `pre-roll-bars`; 1,009,999 exists and 1,010,000 is `bar-number`; and for a 1/2-frame cycle −192,000,000 exists, −192,000,001 is `pre-roll-bars`, 193,919,999,999 (time *L* − 1/2) exists and 193,920,000,000 (time *L*) is `bar-number`.

| ID | Request (reference timeline, anchor bar 1) | Expected |
|---|---|---|
| CL1 | 1 `bars`; [−96,000,000, −95,904,000); `time` | 1 pulse: `cycle` −1000 at −96,000,000 (bar −999, span 1, fraction 0) |
| CL2 | the same; `nearest-frame` | the same pulse |
| CL3 | 1/2 `frames`; [−96,000,000, −95,999,999); `time` | 2 pulses: −192,000,000 at −96,000,000 and −191,999,999 at −96,000,000 1/2 |
| CL4 | the same; `nearest-frame` | **1** pulse (−192,000,000). The pulse at −96,000,000.5 (`cycle` −192,000,001) has nearest frame −96,000,000 and would be in the window without the clamp; it is off the timeline, so it is not |
| CL5 | first frame −96,000,001, either rule | `limit-exceeded`, limit `pre-roll-bars`, at `window.firstFrame` |
| CU1 | 1 `bars`; [96,959,904,000, 96,960,000,000); `time` | 1 pulse: `cycle` 1,009,999 at 96,959,904,000 (bar 1,010,000). The pulse at *L* (`cycle` 1,010,000) does not exist |
| CU2 | the same cycle length; [96,959,904,000, 96,960,000,001); `nearest-frame` | the same 1 pulse. Without the clamp the pulse at *L* (nearest frame *L*) would make 2 |
| CU3 | 1/2 `frames`; [96,960,000,000, 96,960,000,001); `nearest-frame` | **1** pulse: `cycle` 193,919,999,999 at *L* − 1/2 (nearest frame *L*). The pulse at *L* itself is excluded |
| CU4 | 1/2 `frames`; [96,959,999,999, 96,960,000,000); `time` | 2 pulses: 193,919,999,998 and 193,919,999,999 |
| CU5 | 1/2 `frames`; [96,960,000,000, 96,960,000,000); `time` | 0 pulses (an empty window at the endpoint is valid) |
| CU6 | end 96,960,000,001 under `time`, or 96,960,000,002 under `nearest-frame` | `limit-exceeded`, limit `bar-number`, at `window.endFrameExclusive` |

## 7. How a request is checked: the order and the field paths

`pulses` and `pulse-count` follow the fixed order of the wire reference ("How a request is checked"): the first problem ends the request with exactly one error, and each step runs over the whole request before the next starts. Steps 1 and 2 (size, document) and 3 (version) are unchanged. For these two operations:

| Step | What is checked | Error and field |
|---|---|---|
| 3b | Operation, in the set of the request's version | **`operation` stays optional and an omitted one is `grid`**, at 0.8 as at 0.2 to 0.7; a value that is not text is `wrong-type`. At 0.8 the set has twelve names (the ten of 0.4 to 0.7 plus the two new ones). At 0.2 to 0.7, `pulses` and `pulse-count` are `invalid-field`, rule `allowed-value`, field `operation`, with the message of that version's own set, **byte for byte the answer to any other unknown name** at that version. At 0.1 the step does not run and `operation` is `unknown-field` |
| 4 | Unknown fields, in order. Names only: no value or type is judged here | the root first, in document order; then `tempo`; then `meter`; then `window`, `cycleLength` and its `amount`, `anchor` and its form (the nested order the wire reference gives for 0.4). `divisions` is an unknown field in both operations and `frameRounding` is an unknown field in `pulse-count` (as in `phase` and `count`). Below 0.7 `changes` is an unknown field at the root. **The members of the entries of `changes` are not looked at here**: each is found where the entry is read, in step 5 |
| 5 | Shape, then the parsing of `changes`, in the order of the field table | the timeline fields (`tempo`, `meter`, `beatGrouping`, `sampleRate`); then **`changes`**: the array, then each entry in order, with its unknown members, types and values in the order of the 0.7 refusals (a fault in the request's own tempo, meter, grouping or sample rate is reported before one in `changes`); then **`window`** (`firstFrame`, `endFrameExclusive`), **`cycleLength`** (`amount.numerator`, `amount.denominator`, `unit`), **`anchor`** (`item-form`, then its parts), `assign`, and for `pulses` `frameRounding`: `required`, `wrong-type`, `decimal-text`, `item-form` |
| 6 | Values, in the order of step 5 | the timeline field values and, for a typed request, the values of `changes` (0.7 order). Then **`window`'s order** (`invalid-field`, rule `allowed-range`, at `window.endFrameExclusive`). Then **`cycleLength`**: the denominator of 1 or more (`positive-whole-number` at `cycleLength.amount.denominator`), the amount greater than zero (`greater-than-zero` at `cycleLength.amount`), a component above 2^127 − 1 (`unrepresentable-value` at its own path), the unit (`allowed-value` at `cycleLength.unit`). Then **`anchor`**, as an instant, at the paths `phase` already uses; **for a coordinate anchor this includes its bar limits**: a bar above 1,010,000 is `limit-exceeded`, limit `bar-number`, and a bar below −999 is `limit-exceeded`, limit `pre-roll-bars`, both at `anchor.coordinate.bar`, judged first among the anchor's parts, then its span, its fraction's parts and their range. Then `assign` and `frameRounding` (`allowed-value` at their own names) |
| 7.1 | A frame or seconds anchor | a frame or seconds anchor has no bar until its time is located, so its limits are derived: below bar −999, `limit-exceeded`, limit `pre-roll-bars`; above bar 1,010,000, limit `bar-number`; both at `anchor`. An anchor time whose reduced value has a component above 2^127 − 1: `unrepresentable-value` at `anchor` |
| 7.2 | The window start | below ⌊*F*⌋ (`time`) or ⌊*F* + 1/2⌋ (`nearest-frame`): `limit-exceeded`, `pre-roll-bars`, at `window.firstFrame` |
| 7.3 | The window end | above ⌈*L*⌉ (`time`) or ⌈*L* + 1/2⌉ (`nearest-frame`): `limit-exceeded`, `bar-number`, at `window.endFrameExclusive` |
| 7.4 | The count | a count above 2^127 − 1: `unrepresentable-value`, field `window`. `pulse-count` ends here and returns the count |
| 7.5 | `pulses` only: the limit | a count above 10,000: `limit-exceeded`, limit `pulses`, value `"10000"`, **no `field`**, and a `suggestion` that names the count (7.4 has already made it writable), a shorter window and a longer cycle length |
| 7.6 | `pulses` only: each pulse, in ascending order | an output of the pulse (time, remainder, coordinate, `elapsedSeconds`, `frames`, `cycle`) with a component above 2^127 − 1: `unrepresentable-value`, field `window`. No partial result is returned |

Rules that follow:

- **The field order is `window`, `cycleLength`, `anchor`, `assign`, `frameRounding` in steps 4, 5 and 6 alike (A2-D11).** Step 4 takes the nested order the wire reference already gives for 0.4 (`window`, then `cycleLength`, then `anchor`); steps 5 and 6 follow it because the reference says values are checked "in the same order" as shapes, so the three steps agree and no field is judged first for one reason and last for another. A step never starts before the previous one has run over the whole request: an unknown name anywhere beats a shape fault anywhere, a shape fault beats a value fault, a value fault beats a derived fault. What the shipped build pins and what is decided here:
  - *pinned on the shipped `phase`, `unphase`, `coincidence` and `window`* (the oracle prints 24 probes, 8 of them direct `coincidence` probes on the 0.7 build): the root before nested names; `cycleLength` before `anchor` in every step; the top-level fields before `changes`, and `changes` before the operation's own fields; a coordinate anchor's bar limits (step 6) beat every later field and every derived fault, after `cycleLength` (and, in `coincidence`, after its counts and list entries); a frame or seconds anchor's limits are derived, so a step-6 fault wins over them; and, for the window, the end before the first frame, then the floor, then the endpoint;
  - *decided here, because no shipped operation has both a window and a cycle length*: `window` before `cycleLength` before `anchor` in steps 4 to 6. The consequence worth knowing: a window whose end is before its first frame beats a cycle-length fault and a coordinate-anchor bar fault (PV12 to PV14).
  
  Other consequences stated once: a frame or seconds anchor out of range is judged only at 7.1; a window whose end is before its first frame is `allowed-range` (step 6), not `pre-roll-bars`; a first frame below the floor is judged before an end above the endpoint; a request whose count is above both 2^127 − 1 and 10,000 is `unrepresentable-value`, because the limit needs a writable count.
- **There is no cycle-summary step.** Unlike `phase`, the answer reports no length in frames, so there is nothing to refuse at `cycleLength` after the value checks: a cycle length is judged only as an input.
- **There is no `unavailable-entries` step.** A pulse answer lists no unavailable spans.
- **A wide intermediate never refuses.** The measure of a window bound, of the anchor or of a pulse may pass 2^127 − 1 while the count or the reduced pulse fits (0.2 D4). Only an output is judged. A map whose bar starts have a huge denominator (0.7, "An accumulated remainder can be unrepresentable") therefore refuses a pulse at 7.6 exactly where that pulse's own time cannot be written, and `pulse-count` still answers (case PV25).
- **The cycle index** is an output like any other, so rule 7.6 is total. A rough bound from the contract limits (the slowest tempo, 1 MHz, the longest whole note, a one-frame window holding at most 10,000 pulses) puts the largest index a `pulses` answer can carry near 10^28, far below 2^127 − 1 (about 1.7 × 10^38), so no valid request is known to reach the rule; the corner test of section 12 measures it rather than assuming it.
- **A typed request** has no encoded form: its version is checked first and it then runs from step 6, as every typed operation does, including the version gate (a non-empty `changes` below 0.7 is `unknown-field` at `changes`).

Each precedence pair that can collide has a case for **both** operations (section 12, PV1 to PV25), so the order cannot change silently.

## 8. Bounded output

- **Positions limit for pulses: 10,000** (limit name `pulses`), the same size as `points-per-request`. A window that holds more is refused by `pulses` only. `pulse-count` has no such limit.
- **`pulse-count` can return a count above 10,000 where `pulses` refuses.** Yes, up to 2^127 − 1: period 1 frame at 48 kHz, window [0, 10,001): `pulses` is `limit-exceeded` and `pulse-count` answers `"10001"`; window [0, 96,960,000,000): `pulse-count` answers `"96960000000"`. Past 2^127 − 1 both refuse with `unrepresentable-value` at `window` (case PC3). The suggestion of the `pulses` refusal says that `pulse-count` gives the count.
- **Sizes.** A pulse position is about 239 bytes typical (a small fraction, a 5-digit frame) and at most about 684 bytes in the worst case (every number 39 digits, bar 1,010,000, with `nearestFrame`). So 10,000 pulses are about 2.4 MB typical and 6.8 MB worst case. The 0.4 limit of 200,000 would be 47.8 MB typical and 136.8 MB worst case: too large for block-by-block rendering.
- **Why 10,000 and not 200,000.** A limit can be raised later without breaking any caller and cannot be lowered without breaking one. Block rendering does not need more.
- **Exact bound.** A reduced component of any output above 2^127 − 1 is `unrepresentable-value` (0.2 D4).
- **Request limits** are the existing ones (256 changes, 1,048,576 request bytes, bar numbers up to 1,010,000).

## 9. What is reused, and the smallest public API

**Reused as it is.**

| Piece | Used for |
|---|---|
| `TimelineMap::measure` and `time_at` (`timeline.rs`) | the measure and its inverse |
| `cycle.rs` (`CycleLength`, `Instant`, the anchor handling of `phase_points`) | the cycle length and anchor parsing and checks |
| `window.rs` (`Window`, `Assignment`, the cut to the timeline, the terminal endpoints, the floor) | membership, endpoints, bounds, errors |
| `operations.rs` position building (`ResolvedPoint`) | coordinate, time, `elapsedSeconds`, `frames`, `nearestFrame` |
| Contract types `CycleLengthInput`, `InstantInput`, `WindowSpec`, `Assign`, `WindowBounds`, `FramePosition`, `MusicalCoordinate`, `Fraction` | request and answer fields |
| Typed types `TypedCycleLength`, `TypedInstant`, `TypedWindow`, `Assign`, `FrameRounding`, `TypedChange` | the typed request |
| Shipped `unphase` | the independent check of every pulse in the tests (offset of the anchor by *k* cycles) |

**New public items (the complete list proposed).**

| Crate | Item |
|---|---|
| contract | `Operation::{Pulses, PulseCount}` and `Operation::ALL_0_8` (twelve names); `PulsesRequest`, `PulseCountRequest`; `AnyRequest::{Pulses, PulseCount}`; `PulsePosition`, `PulsesResult`, `PulseCountResult`; `Answer::{Pulses, PulseCount}` (`AnswerOutcome` and the public `Outcome` are unchanged; the private wire form gains the two kinds); `limits::PULSES` and one error constructor for the `pulses` limit (the wire limit names are strings built in `messages.rs`, not an enum); the 0.8 decoder and encoder entries |
| engine | `TypedPulsesRequest`, `TypedPulseCountRequest`; the typed entry points `answer_pulses_typed` and `answer_pulse_count_typed`; the decoded entry points `answer_pulses` and `answer_pulse_count`; `answer_any` dispatches the two operations; one internal module `pulse.rs`. The engine's `LimitName` enum holds only the narrow input limits (tempo digits, sample rate, start bar, bar count, division, divisions per request) and **does not change** |

The typed requests follow `TypedPhaseRequest` and `TypedWindowRequest`: `version`, `tempo`, `meter`, `beat_grouping`, `sample_rate`, `changes`, `cycle_length: TypedCycleLength`, `anchor: TypedInstant`, `window: TypedWindow`, `assign: Assign`, and for `TypedPulsesRequest` `frame_rounding: FrameRounding`. **The typed anchor is required**, as in `TypedPhaseRequest` ("every field must be given: the typed request has no default, so the anchor is written"); the wire default of bar 1, span 1, fraction 0 applies only to a JSON request that leaves `anchor` out.

**What changes for a Rust caller (the compatibility inventory).**

| Change | Effect |
|---|---|
| `Operation`, `AnyRequest` and `Answer` gain variants (**three public enums**) | a caller that matches them exhaustively must add arms. **A source break**, as 0.2 to 0.4 were. `AnswerOutcome` is `Answer(Answer)` or `Error(ContractError)` and **does not change**; the private wire form behind its deserializer gains the two kinds, which no caller sees. The engine's `LimitName` does **not** change |
| `Operation::from_name` and `Operation::as_str` | `as_str` gains two arms; **`from_name` scans the twelve names (`ALL_0_8`) instead of `ALL`**, so it recognizes `pulses` and `pulse-count` at every version, and whether the request's version defines them stays the one question `ContractVersion::operations()` answers. The decoder's `read_operation` is `from_name(name).filter(operations().contains)`: at 0.2 to 0.7 a recognized but undefined name and an unrecognized name take the same `operation_allowed_value_in` path and give the same bytes. The doc comment of `Operation::ALL` ("every operation any version defines") becomes "the ten operations of 0.4 to 0.7" |
| `Outcome` | **unchanged**: it is the grid result or an error and never gains an operation variant (`docs/api.md`); the viewer depends on that |
| `SUPPORTED_VERSIONS` | its type changes from `[&str; 7]` to `[&str; 8]` and it gains `"0.8"`: a caller that writes the array type breaks; one that iterates or uses `.as_slice()` does not |
| `LATEST_VERSION` and `ContractVersion::latest()` | `"0.7"` becomes `"0.8"` |
| The four version gates of `ContractVersion` (`operations()`, `tempo_forms()`, `position_domain()`, `timeline_changes()`) | each gains a `"0.8"` arm and each keeps every arm for 0.1 to 0.7 as it is; the table in section 10 states each value. `Operation::ALL` (ten names) is **unchanged**, which keeps every earlier version's operation validation and message as it is |
| Public doc text and doctests in `version.rs` and `lib.rs` | name the supported list, the latest version and `parse("0.8")`; they change with the release (section 10) |
| Every existing request and result struct | **no field is added to any of them**, so there is no struct-literal break like 0.7's `changes` |
| Crate versions | unchanged |

The list is the proposal's best account from the code; the compiler and the workspace tests confirm it at Code Generation, and the migration note of `docs/api.md` states the final one. I recommend recording the break there rather than making the enums `#[non_exhaustive]` now (A2-D9).

**Why a wire change and not a Rust-only helper.** The substrate's practice is the same answer on the Rust library, the CLI and the WebAssembly bridge, checked automatically. A Rust-only helper would be smaller but would leave the other two surfaces without the feature and without the parity check.

## 10. Compatibility and the version gate

**Version behaviour in one table.** Rows 0.1 to 0.7 are today's behaviour and stay exactly so. 0.8 inherits every 0.7 capability and adds the two operations.

| Version | Operations | `operation` omitted | `pulses` / `pulse-count` named | Tempo text | Positions | `changes` |
|---|---|---|---|---|---|---|
| 0.1 | `grid` | the grid (the only operation: the `operation` member does not exist, and naming it, even as `"grid"`, is an unknown field) | `unknown-field` at `operation` | decimal | from bar 1 | unknown field |
| 0.2 | `grid`, `resolve`, `reexpress` | `grid` | `invalid-field`, `allowed-value`, at `operation` (message: this set) | decimal | from bar 1 | unknown field |
| 0.3 | the three plus `locate`, `offset` | `grid` | the same, this set | decimal | from bar 1 | unknown field |
| 0.4 | the five plus `phase`, `unphase`, `coincidence`, `window`, `count` (ten) | `grid` | the same, this set | decimal | from bar 1 | unknown field |
| 0.5 | the ten | `grid` | the same | decimal or ratio | from bar 1 | unknown field |
| 0.6 | the ten | `grid` | the same | decimal or ratio | to bar −999 | unknown field |
| 0.7 | the ten | `grid` | the same | decimal or ratio | to bar −999 | allowed |
| **0.8** | the ten **plus `pulses` and `pulse-count`** (twelve) | **`grid`** | accepted | decimal or ratio | to bar −999 | allowed |

**The four gates that make the table true.** In `crates/timetravel-contract/src/version.rs` the version decides four things, each as a `match` on literal version strings. 0.8 needs an arm in every one of them; an arm left out makes a 0.8 request lose a 0.7 capability, so each has a test (PG3, PG7).

| Method | Today | At 0.8 |
|---|---|---|
| `operations()` | 0.4 to 0.7: `Operation::ALL` (ten) | 0.8: the new `Operation::ALL_0_8` (twelve); `ALL` stays for 0.4 to 0.7 |
| `tempo_forms()` | 0.5, 0.6, 0.7: decimal or ratio; before 0.5: decimal only | 0.8: decimal or ratio |
| `position_domain()` | 0.6, 0.7: signed; before 0.6: from bar 1 | 0.8: signed |
| `timeline_changes()` | only 0.7 | 0.7 and 0.8 |

`is_0_1()` and `is_supported()` need no change in logic (the latter reads `SUPPORTED_VERSIONS`). Everything that decides whether an operation exists reads `operations()`: the decoder (`read_operation`), the allowed-value message (`operation_allowed_value_in`) and the engine's typed check. So at 0.2 to 0.7 a request that names `pulses` gets that version's own message, which does not echo the name and is therefore the same bytes as for any other unknown name. The 0.8 message names the twelve. (A numeric "from this minor version" comparison would remove this class of omission for good; it is a change to the shipped gates, not proposed here.)

**What stays exactly as it is.** Every request that does not name `pulses` or `pulse-count` is answered as before. The frozen records (`fixtures/compat/outcomes-0-1.tsv` to `outcomes-0-7.tsv` with their generated files, and the 0.6 and 0.7 fixture sets) are replayed in the two checks 0.7 used, as written and with the version rewritten to `"0.8"`; the rewrite gives the recorded answer with only the `version` changed. A runtime-generated differential (no committed bytes) compares each of the ten existing operations at 0.8 with the same request at 0.7, including ratio tempos, bars before bar 1 and `changes` (PG4, PG7, GV1 to GV3).

**Intentional changes to unsupported-version diagnostics.** These are the only changes to an existing diagnostic:

| What | Before (0.7 build) | At 0.8 |
|---|---|---|
| `supportedVersions` of an unsupported-version error | `["0.1",…,"0.7"]` | `["0.1",…,"0.8"]` |
| the message | `Contract version X is not supported. Supported versions: 0.1, …, 0.7.` | the same with `…, 0.7, 0.8.` |
| a request naming `"0.8"` | `unsupported-version` | answered (the table above) |
| a request naming `"0.9"` or `"99.0"` | `unsupported-version` | the same code, with the 0.8 list |
| the envelope `version` of that error, `requestedVersion`, `code` | `"0.1"`, as written, `unsupported-version` | unchanged |
| the allowed-value message for `operation` | names the version's own set | 0.1 to 0.7 unchanged; 0.8 names the twelve |

No other message, code, field path or limit changes.

**What must be edited, found by searching the repository at the base commit** (the compiler and one full workspace test run complete the list; nothing here is a claim that it is exhaustive beyond the search).

| Pinned thing | Where |
|---|---|
| Production source | `crates/timetravel-contract/src/version.rs` (the four gates, `SUPPORTED_VERSIONS`, `LATEST_VERSION`, `latest()`, the module docs and **the doctests at lines 43, 45 and 59**, which `cargo test` runs: the list, `LATEST_VERSION == "0.7"` and `parse("0.8")` being unsupported, which becomes `parse("0.9")`); `crates/timetravel-contract/src/request.rs` (`Operation::{Pulses, PulseCount}`, `ALL_0_8`, `as_str`, **`from_name`**, the doc of `ALL`); `crates/timetravel-contract/src/lib.rs` (crate docs that name the latest version, line 63) and `crates/timetravel-contract/src/limits.rs` (line 1, "contract versions 0.1 to 0.7", and the docs of the limits); **doc comments that name 0.7 as the newest version, all edited with the release**: `crates/timetravel-engine/src/lib.rs` (line 143, the list of versions), `crates/timetravel-engine/src/api.rs` (line 193, the `TypedGridRequest.version` doc "`0.1` to `0.7` are supported"; the other typed requests say "(`0.4`)" and similar and are checked at the same time), `crates/timetravel-bridge/src/lib.rs` (line 5, "any operation contract 0.1 to 0.7 define") and `crates/timetravel-cli/src/main.rs` (line 5, "any operation of contract 0.1 to 0.7"), and `version.rs` line 124 (`latest()`); `messages.rs` and `error.rs` (the unsupported-version builder reads the array and needs no logic change; the new `pulses` limit constructor and the docs of the limit names) |
| The bridge | `crates/timetravel-bridge/src/lib.rs`, the unit test `bridge_an_unsupported_version_lists_the_supported_ones`, which pins the seven names |
| Tests that pin the supported list or the unsupported text | contract `decoder.rs`, `fixtures_format.rs`, `operations.rs`, `tempo_ratio.rs`, `timing.rs`, `vocabulary.rs`, `window.rs`; engine `api.rs`, `compat_0_2.rs` to `compat_0_7.rs`, `fixtures.rs`, `maps_typed.rs`, `replay_0_7.rs`, `timing_typed.rs`; CLI `agreement.rs` (and `matrix.rs`, which matched the search and is to be checked) |
| Tests that send `"0.8"` as an unsupported request version (each is retargeted to `"0.9"` or rewritten) | contract `changes.rs` (the test `guard_a_later_unsupported_version_is_still_unsupported_with_changes`), `decoder.rs`, `operations.rs`, `tempo_ratio.rs`, `timing.rs`, `window.rs`; engine `api.rs`, `compat_0_3.rs`, `compat_0_4.rs`, `compat_0_6.rs`, `compat_0_7.rs`, `cycle.rs`, `operations.rs`, `replay_0_7.rs`, `timing.rs`, `timing_typed.rs`, `window.rs`; CLI `agreement.rs` |
| Tests that assert `LATEST_VERSION` or `latest()` is 0.7 | contract `operations.rs`, `tempo_ratio.rs`, `timing.rs`, `window.rs` (the engine `operations.rs` mention is a doc comment and is not edited) |
| Tests that pin the operation set, which **must pass untouched** | contract `tempo_ratio.rs` (`operations() == &Operation::ALL`, ten names), `timing.rs` (`ALL.len() == 10`), and the loops over `ALL` in `changes.rs` for the 0.7 `changes` rules (the one `"0.8"` test of that file is in the row above) |
| Live fixtures whose expected answer changes (class L) | `fixtures/raw/version-99-0.json`, `fixtures/raw/unsupported-version-0-9.json`; the lines of `fixtures/compat/outcomes-0-1.tsv` to `outcomes-0-6.tsv` that hold the list are compared with the expected updated text and never rewritten |
| Live fixtures whose request now has an answer (class A) | `fixtures/contract-0.5/raw/tempo-ratio-at-0-6.json` and `fixtures/contract-0.6/raw/version-0-7-is-unsupported.json` are retargeted from `"0.8"` to `"0.9"`; their original requests are kept in `fixtures/contract-0.8/grid/` |
| Fixture generators and manifests, which would undo the changes above if run unchanged | each generator writes its fixtures and the manifest that records the SHA-256 of the scripts and of every file it wrote, so a changed script changes its manifest. `generate_fixtures.py` writes `version-99-0` and `unsupported-version-0-9` and `MANIFEST.sha256`; `generate_fixtures_0_5.py` writes `tempo-ratio-at-0-6` and `MANIFEST-0.5.sha256`; `generate_fixtures_0_6.py` writes `version-0-7-is-unsupported` (its text says "names 0.8" and "the seven supported versions") and `MANIFEST-0.6.sha256`; `generate_fixtures_0_7.py` writes `MANIFEST-0.7.sha256`, which `probe_results_0_7.py` extends with the original 0.7 probes and whose prose says "before it was retargeted to 0.8". The first three, and `probe_results_0_7.py`, are edited to write the `"0.9"` probe, the eight-name list and the corrected prose; **all four manifests are regenerated** (in the order `generate_fixtures.py`, `_0_5`, `_0_6`, `_0_7`, then `probe_results_0_7.py`). A new **`generate_fixtures_0_8.py`** (one script, no separate probe script) writes the committed 0.8 fixtures, `fixtures/contract-0.8/grid/` (the two original requests that name `"0.8"`) and `MANIFEST-0.8.sha256`, as the 0.7 scripts did for 0.7; it carries a compact exact model of its own and shares no code with the engine. The proof: after the intended edits, rerunning the five existing generators leaves `git diff` limited to the four manifests' lines for the edited scripts and fixtures, and the committed files equal what a rerun produces. `fixtures/derivation/MESSAGES.md` and `README.md` change with them |
| Documentation | the root `README.md` (the version list in the opening paragraph, "the ten operations are", and a "Contract 0.8" paragraph with its own compatibility note in the style of the 0.7 one); `fixtures/compat/README.md` (the classes L, A, G, P and C get their 0.8 counterparts); `docs/wire-reference.md` (the list, "0.8 is unsupported" statements, the new operations, and **the anchor text of `phase`, `unphase` and `coincidence`: a coordinate anchor's bar limits are step 6**, corrected in this branch in three places: the step 6 value paragraph, the step 7 list, and the `coincidence` "Bounds" paragraph (line 490), because it is true of the shipped 0.4 to 0.7 behaviour: 24 probes on the 0.7 build, 8 of them direct `coincidence` probes, agree with the corrected text; the one thing that differs from `phase` is that in `coincidence` the `count` limit and the `cycleLengths` entries are judged before the anchor); `docs/api.md` (the migration note, the compatibility paragraph, the entry points). The historical `docs/checkpoints/*` and the 0.7 schema's own examples are not edited |

No other fixture changes; every other recorded answer stays byte for byte.

**Schemas.** Every version from 0.2 to 0.7 ships `docs/schema/request-0.N.schema.json` and `outcome-0.N.schema.json`. 0.8 adds both: `request-0.8.schema.json` (the 0.7 definitions plus the two request shapes and the two `operation` values) and `outcome-0.8.schema.json` (the 0.7 definitions plus the kinds `pulses-result` and `pulse-count-result` and the `pulses` limit name). Evidence: a committed text check in the style of `vocabulary.rs` that both files name the new operations, kinds and limit; and a one-off validation, recorded in the Build and Test record, of every committed 0.8 request and expected answer against the two schemas with a JSON Schema validator. The 0.6 and 0.7 schemas are validated by no committed test today; this release does not claim to close that gap.

**Test file names.** `compat_0_8.rs` already exists in the engine tests (the frozen 0.7 baseline of the exact-crate delivery) and is not reused. New files: `pulses.rs` (operation behaviour and the oracle cases), `pulses_typed.rs`, `pulses_properties.rs` (tiling, count agreement, the clamp), `pulses_gate.rs` (the version gate) and `pulses_compat.rs` (the two replays and the differential) in the engine tests, and `pulses_decode.rs` in the contract tests.

**Gate tests.**

- **PG1.** For each version 0.2 to 0.7 and each of `pulses` and `pulse-count`, the answer is byte for byte the answer to the same request naming `"frobnicate"`.
- **PG2.** At 0.1, `operation` is `unknown-field` even as `"pulses"`.
- **PG3.** For each of 0.1 to 0.7 and 0.8, `operations()`, `tempo_forms()`, `position_domain()` and `timeline_changes()` equal the table above: the test holds the values for 0.1 to 0.7 as literals taken from the 0.7 build, and for 0.8 the three non-operation gates equal their 0.7 value and `operations()` has twelve names.
- **PG4.** The differential: each of the ten operations at 0.8 equals its 0.7 answer with the version written back.
- **PG5.** A `TypedPulsesRequest` that names `"0.7"` is refused with the same error as the decoded request.
- **PG6.** At 0.8 a request with no `operation` is the grid: it equals the same request with `"operation":"grid"` and its 0.7 answer with the version written back (GV3).
- **PG7.** At 0.8, for each of the ten existing operations (looped over `Operation::ALL`, as `changes.rs` loops it for 0.7): a ratio tempo is accepted, a bar before bar 1 is accepted, and `changes` is accepted; each answer equals the 0.7 answer with the version written back.
- **PG8.** Both paths of the operation name. *Recognition:* `Operation::from_name("pulses")` is `Some(Operation::Pulses)` and `from_name("pulse-count")` is `Some(Operation::PulseCount)`; `as_str` and `from_name` round-trip for all twelve names; `Operation::ALL` still holds exactly ten names and neither new one; `ALL_0_8` is `ALL` plus the two. *Gate:* for each version 0.2 to 0.7, a decoded request naming `pulses` (recognized, not defined) and one naming `"frobnicate"` (not recognized) give the same bytes, and the typed `TypedPulsesRequest` and `TypedPulseCountRequest` at `"0.2"` to `"0.7"` are refused with the same error; at 0.8 both names are accepted.

## 11. Per-contract spec

```yaml shared-schema
contract: timetravel wire 0.8 (additions to 0.7)
operations:
  pulses:
    fields:
      version: "0.8"
      operation: "pulses"
      timeline: tempo, meter, beatGrouping, sampleRate, changes   # exactly as window
      cycleLength: {amount: unsigned fraction > 0, unit: frames|seconds|whole-notes|bars|spans}   # the phase cycle length
      anchor: optional instant (coordinate | frame+remainder | seconds), default (1, 1, 0)
      window: {firstFrame: whole number, endFrameExclusive: whole number}   # as window, signed from 0.6
      assign: optional "time" | "nearest-frame", default "time"
      frameRounding: optional "nearest"
    unknown fields: divisions
    result:
      kind: pulses-result
      version: "0.8"
      window: {firstFrame, endFrameExclusive, frameCount}
      positions: ascending by exact time, at most 10000, each
        {coordinate, time, elapsedSeconds, frames, nearestFrame?, cycle}   # cycle: canonical signed decimal string
  pulse-count:
    fields: as pulses, without frameRounding (an unknown field)
    result: {kind: pulse-count-result, version: "0.8", window: {...}, count: canonical decimal string}
limits:
  pulses: 10000   # positions of one pulses answer; pulse-count has none
check order: wire reference steps 1-3, then 4 unknown names (root, tempo, meter, window, cycleLength, anchor), 5 shape and the parsing of changes (timeline, changes, window, cycleLength, anchor, assign, frameRounding), 6 values in the same order (a coordinate anchor's bar limits here), then 7.1 frame or seconds anchor, 7.2 window start, 7.3 window end, 7.4 count (unrepresentable-value at window), 7.5 limit (pulses only), 7.6 each pulse (pulses only)
rules:
  - pulse k has measure(anchor) + k * cycleLength in the unit's 0.7 measure
  - pulses exist only on the timeline [start of bar -999, end of bar 1,010,000)
  - membership and tiling as window; count always equals the number of positions
  - distinct exact pulses are distinct positions, each with its own cycle, even in one sample
  - exact output only; a reduced component above 2^127 - 1 is unrepresentable-value
compatibility:
  - 0.8 inherits every 0.7 capability (ratio tempo, bars before bar 1, changes, the ten operations, an omitted operation meaning grid) and adds pulses and pulse-count; 0.1 to 0.7 keep their own operation sets, so pulses at 0.2-0.7 is invalid-field / allowed-value at operation, byte for byte as any unknown name, and at 0.1 operation is unknown
  - no existing request member, result member, limit or error changes; the unsupported-version list gains 0.8 and a request naming 0.8 is answered
```

## 12. Acceptance cases (independently calculated)

All frames are exact. Cases marked "oracle" are in `pulse_oracle.py`, which computes them with fractions and compares each success case with the shipped `unphase`; the boundary cases are computed from the definition (every *k* whose pulse is on the timeline and whose frame key lies in the window) and by the count formula, and agree.

**Success cases.**

| ID | Case | Expected |
|---|---|---|
| PT1 | 120 BPM 4/4, 48 kHz, 3/8 `whole-notes`, anchor (1,1,0), window [0, 288,000) | 8 pulses at 0; 36,000; 72,000; 108,000; 144,000; 180,000; 216,000; 252,000. Windows [0, 72,000), [72,000, 144,000), [144,000, 288,000) hold 2, 2 and 4; counts 2, 2, 4 and 8 |
| PT2 | PT1 with 90 BPM 7/8 grouped 2+2+3 from bar 3, window [0, 330,000) | 9 pulses; k 6, 7, 8 at 224,000 (3,2,0), 272,000 (3,3,1/3), 320,000 (4,1,1/2); step 5 to 6 is 44,000 frames |
| PT3 | the same map, 3/4 `seconds` | 10 pulses; k 6 to 9 at 216,000 (3,1,3/4), 252,000 (3,2,7/8), 288,000 (3,3,2/3), 324,000 (4,1,5/8) |
| PT4 | meter change only (120 BPM 7/8 from bar 3), 3/8 `whole-notes`, window [0, 300,000) | 9 pulses; k 6 to 8 at 216,000 (3,2,0), 252,000 (3,3,1/3), 288,000 (4,1,1/2) |
| PT5 | the same map, 1/2 `bars`, window [0, 300,000) | 7 pulses at 0, 48,000, 96,000, 144,000, 192,000, 234,000 (3,2,3/4), 276,000 (4,1,0) |
| PT6 | pre-roll, anchor bar 1, window [−96,000, 0) | 2 pulses: k −2 at −72,000 (0,2,0); k −1 at −36,000 (0,3,1/2) |
| PT7 | pre-roll, anchor bar 2, window [−96,000, 100,000) | 6 pulses, k −5 to 0, at −84,000, −48,000, −12,000, 24,000, 60,000, 96,000; split at 0: 3 and 3 |
| PT8 | 140 BPM 4/4 grouped 2+2, 90 BPM 7/8 grouped 3+2+2 from bar 3, 3/8 `whole-notes`, window [0, 330,000) | 9 pulses; k 5 to 8 at 154,285 5/7 (2,2,3/4), 196,571 3/7 (3,1,2/3), 244,571 3/7 (3,3,0), 292,571 3/7 (4,1,1/3); `frames` of k 1 are 30,857 and 30,858, `elapsedSeconds` 9/14 |
| PT8b | 140 BPM 4/4, windows [120,000, 123,429) and [123,429, 160,000) | `time`: pulse 4 (123,428 4/7) in the first, pulse 5 in the second. `nearest-frame`: the first is empty, the second holds pulses 4 and 5 |
| PT9 | `spans`, 3, 7/8 from bar 3 at 120 BPM, window [0, 300,000) | 4 pulses at 0, 72,000, 144,000, 216,000 |
| PT10 | the edit of the scheduling experiment (60 BPM 7/8 from bar 4) on the PT2 map | pulses 0 to 7 are identical before and after (the last at 272,000, before the edit bar at 304,000); k 8 moves 320,000 to 328,000, k 9 368,000 to 400,000, k 10 416,000 to 472,000 |
| PT11 | `spans`, 5/2, 7/8 from bar 3 at 120 BPM, window [0, 330,000) | 6 pulses at 0 (1,1,0), 60,000 (1,3,1/2), 120,000 (2,2,0), 180,000 (2,4,1/2), 240,000 (3,3,0), 312,000 (4,2,1/2) |
| PT12 | pre-roll with a change: 120 BPM 4/4, 90 BPM 7/8 grouped 2+2+3 from bar 2, anchor (2,1,0), 3/8 `whole-notes`, window [−96,000, 200,000) | 8 pulses, k −5 to 2: −84,000 (0,1,1/2), −48,000 (0,3,0), −12,000 (0,4,1/2), 24,000 (1,2,0), 60,000 (1,3,1/2), 96,000 (2,1,0), 144,000 (2,2,1/2), 192,000 (2,3,2/3) |
| PT13 | **rational tempo, pre-roll and a change together:** 400/3 BPM 4/4 (a whole note is 86,400 frames), then 267/2 BPM (133.5) 7/8 grouped 2+2+3 from bar 3; anchor (1,1,0); 3/8 `whole-notes`; window [−86,400, 260,000) | 11 pulses, k −2 to 8: −64,800 (0,2,0), −32,400 (0,3,1/2), 0 (1,1,0), 32,400 (1,2,1/2), 64,800 (1,4,0), 97,200 (2,1,1/2), 129,600 (2,3,0), 162,000 (2,4,1/2), 194,373 3/89 (3,2,0), 226,732 52/89 (3,3,1/3), 259,092 12/89 (4,1,1/2) |
| PX1 | 48 kHz, 120 BPM, 1/2 `frames`, anchor frame 0, window [0, 2), `time` | 4 pulses, `cycle` 0 to 3, at 0, 0 1/2, 1, 1 1/2; floor frames 0, 0, 1, 1 (two pairs share a sample), four positions |
| PX2 | the same, `nearest-frame` | 4 pulses, `cycle` −1 to 2, at −1/2 (bar 0), 0, 1/2, 1; nearest frames 0, 0, 1, 1; `cycle` −1 and 0 share nearest frame 0, `cycle` 1 and 2 share nearest frame 1, four positions |
| PT-TILE | 6,000 random window triples over the cases above, both rules | left + right = whole, in order; count = length; none twice, none lost |

**0.8 keeps every 0.7 capability: an existing operation and the default operation, with a ratio tempo, bars before bar 1 and `changes`** (the map of PT13). Each is sent at 0.8; the expected values below were calculated with the independent model and the same request was answered by the shipped 0.7 build with the same numbers, so the 0.8 answer must equal the 0.7 answer with the version written back.

| ID | Request | Expected |
|---|---|---|
| GV1 | `resolve` at 0.8 of (bar 0, span 1, 0), (0, 4, 1/2), (3, 1, 0), (3, 3, 1/2), (4, 1, 0) | frames −86,400; −10,800; 172,800; 232,125 75/89; 248,305 55/89 |
| GV2 | `window` at 0.8, divisions [1], [−90,000, 260,000), `time`, across zero | 16 ticks: bars 0 and 1 and 2 span starts at −86,400, −64,800, −43,200, −21,600, 0, 21,600, 43,200, 64,800, 86,400, 108,000, 129,600, 151,200; bar 3 at 172,800, 194,373 3/89, 215,946 6/89; bar 4 at 248,305 55/89 |
| GV3 | the grid at 0.8 with **no `operation`**, `startBar` 0, `barCount` 4, no divisions | the same answer as with `"operation":"grid"`; bar starts −86,400, 0, 86,400, 172,800; `endFrameExclusive` 248,306 |

**Both ends of the timeline, both rules:** CL1 to CL5 and CU1 to CU6 in section 6.

**Count against the limit, and the largest counts.**

| ID | Case | Expected |
|---|---|---|
| PC1 | 1 `frames`, 48 kHz, window [0, 10,000) | `pulses` answers 10,000 pulses; `pulse-count` `"10000"` |
| PC2 | the same, window [0, 10,001) | `pulses`: `limit-exceeded`, limit `pulses`, value `"10000"`, no `field`, the suggestion names 10,001; `pulse-count`: `"10001"` (**above 10,000, answered**). Window [0, 96,960,000,000): `pulse-count` `"96960000000"` |
| PC3 | 1/10^30 `frames`, 120 BPM 4/4, 48 kHz, window [0, 10^9) (a legal window: 10^9 is below the endpoint 96,960,000,000) | the count is 10^39, above 2^127 − 1 (about 1.7 × 10^38): both operations `unrepresentable-value`, field `window`; the limit is not reached, because the count is judged first |

**The order of refusals (section 7), for both operations.** Base request, unless a row says otherwise: 120 BPM, 4/4 grouped 1+1+1+1, 48 kHz, `cycleLength` 3/8 `whole-notes`, `anchor` (1,1,0), `window` [0, 144,000), `assign` omitted. Each case changes only what it names, so it has exactly the two faults named, and the expected error is the first. Every row reads the same for `pulses` and `pulse-count` unless it says otherwise. "Pinned by" says whether the shipped build already fixes the order (**S**: the shipped build answers the same two-fault request, or the same pair on a sibling operation, with this error; printed by the oracle) or the order is a **design expectation** (**D**: no shipped operation combines these two fields, so the expectation follows from A2-D11 and the written step order, and is proved by the new tests, not by the shipped build). Some **D** rows have a nearby shipped analogue that agrees and is named in the note below the table.

| ID | The request has | Expected (`code`, rule or limit, `field`) | Pinned by |
|---|---|---|---|
| PV1 | an unknown member `foo` at the root and an unknown member `window.extra` | `invalid-field`, `unknown-field`, `foo` | S |
| PV2 | unknown members `window.extra`, `cycleLength.extra` and `anchor.extra` | `invalid-field`, `unknown-field`, `window.extra` | D |
| PV3 | unknown members `cycleLength.extra` and `anchor.extra` | `invalid-field`, `unknown-field`, `cycleLength.extra` | S |
| PV4 | an unknown member `cycleLength.extra` and `window.firstFrame` written as a JSON number | `invalid-field`, `unknown-field`, `cycleLength.extra` (step 4 before 5) | S |
| PV5 | `divisions: [1]` and `sampleRate` written as the text `"48000"` | `invalid-field`, `unknown-field`, `divisions` | S |
| PV6 | `frameRounding: "nearest"` and an unknown member `window.extra` | **`pulse-count`:** `invalid-field`, `unknown-field`, `frameRounding` (an unknown root member). **`pulses`:** `invalid-field`, `unknown-field`, `window.extra` (`frameRounding` is defined) | S |
| PV7 | `sampleRate` as the text `"48000"` and an unknown member `zzz` in `changes[0]` | `invalid-field`, `wrong-type`, `sampleRate` (the entry's members are read in step 5, after the top-level fields) | S |
| PV8 | `changes[0].at.bar` of 1 and `window.firstFrame` written as a JSON number | `invalid-field`, `allowed-range`, `changes[0].at.bar` (`changes` before the operation's own fields) | S |
| PV9 | `window.firstFrame` written as a number and `cycleLength.unit` written as the number 5 | `invalid-field`, `wrong-type`, `window.firstFrame` | D |
| PV10 | `cycleLength.unit` as the number 5 and an `anchor` that has both `coordinate` and `frame` | `invalid-field`, `wrong-type`, `cycleLength.unit` | S |
| PV11 | an `anchor` that has both `coordinate` and `frame` and `assign` written as the number 5 | `invalid-field`, `item-form`, `anchor` | D |
| PV12 | `window` [100, 50) and a zero `cycleLength` amount | `invalid-field`, `allowed-range`, `window.endFrameExclusive` | D |
| PV13 | a zero `cycleLength` amount and a coordinate anchor in bar 1,010,001 | `invalid-field`, `greater-than-zero`, `cycleLength.amount` | S |
| PV14 | `window` [100, 50) and a coordinate anchor in bar 1,010,001; the same with bar −1,000 | `invalid-field`, `allowed-range`, `window.endFrameExclusive` in both (`window` before `anchor`) | D |
| PV15 | a coordinate anchor in bar 1,010,001 and `assign: "sometime"` | `limit-exceeded`, limit `bar-number`, `anchor.coordinate.bar` | D |
| PV16 | a coordinate anchor in bar −1,000 and `assign: "sometime"` | `limit-exceeded`, limit `pre-roll-bars`, `anchor.coordinate.bar` | D |
| PV17 | a frame anchor of `"-96000001"` and `assign: "sometime"` | `invalid-field`, `allowed-value`, `assign` (a frame anchor's limit is derived, step 7.1) | D |
| PV18 | `assign: "sometime"` and `frameRounding: "bogus"` | **`pulses`:** `invalid-field`, `allowed-value`, `assign`. **`pulse-count`:** `invalid-field`, `unknown-field`, `frameRounding` (step 4) | D |
| PV19 | a coordinate anchor in bar 1,010,001 and a first frame of −96,000,001 | `limit-exceeded`, limit `bar-number`, `anchor.coordinate.bar` (step 6 before 7.2) | D |
| PV20 | a frame anchor of `"-96000001"` and a first frame of −96,000,001 | `limit-exceeded`, limit `pre-roll-bars`, `anchor` (7.1 before 7.2) | D |
| PV21 | a first frame of −96,000,001 and an end of 96,960,000,001 under `time` | `limit-exceeded`, limit `pre-roll-bars`, `window.firstFrame` (7.2 before 7.3) | S (`window`) |
| PV22 | an end of 96,960,000,001 under `time` and a 1-frame `cycleLength` (a count above 10,000) | `limit-exceeded`, limit `bar-number`, `window.endFrameExclusive` (7.3 before 7.5; for `pulse-count` the same) | S (`window`) |
| PV23 | a count above 2^127 − 1 and above 10,000 (the request of PC3) | `unrepresentable-value`, `exact-value-bound`, `window` (7.4 before 7.5) | D |
| PV24 | a count of 10,001 (PC2) | **`pulses`:** `limit-exceeded`, limit `pulses`, value `"10000"`, no `field`. **`pulse-count`:** answers `"10001"` | D |
| PV25 | the four coprime 12-digit tempo map of the 0.7 fixtures (tempos 999999999989, …961, …959, …937), a cycle length of 100,000 `bars` from bar 1, window [0, 2) | **`pulse-count`:** answers `"2"` (the bar-space measure at frame 2 is about 173,611 and ⌈173,611 ÷ 100,000⌉ = 2). **`pulses`:** `unrepresentable-value`, `exact-value-bound`, `window` (7.6): pulse 1 is the start of bar 100,001, whose denominator is above 2^127 − 1. The shipped `unphase` refuses the same pulse (`items[0]` of a one-item request); the start of bar 4 of that map fits and bar 5 does not, as the 0.7 fixtures state | S (`unphase`) |

The wire reference's own rules fix the window's three checks (end before first, then the floor, then the endpoint), which PV21 and PV22 reuse. **Shipped analogues for the design rows PV15 to PV17, PV19 and PV20**, probed on the 0.7 build with `phase`, `unphase` and `coincidence` (all in the oracle): a coordinate anchor's bar limit beats every later field and derived fault but loses to the counts and the entries of the operation's own list (so, in `coincidence`, a `count` of 5,000 or a zero cycle length is reported first); a frame or seconds anchor's limit is derived and loses to any step-6 fault, a bad `frameRounding` included. PV15 to PV17 and PV19 to PV20 apply the same two rules to `assign` and the window, which are new neighbours of the anchor, so they stay design expectations until the new tests pin them. A coordinate anchor's bar fault therefore does **not** beat a window whose end is before its first frame: `window` comes first in steps 4 to 6 (A2-D11), so PV14 expects the window error.

**The version gate:** PG1 to PG8 (section 10). **Request errors that mirror `phase`:** a cycle length of 0/1, with a sign (`decimal-text`), with the unit `beats` (`allowed-value` at `cycleLength.unit`); `divisions` as an unknown field.

**The extreme corner for the cycle index** (rule 7.6): the slowest tempo (1/9,999,999 BPM as a ratio), 1,000,000 Hz, a counted note of 1/32, a meter of 32/1, a one-frame window at the far end of the timeline and the shortest cycle length that keeps the count at or below 10,000: the test checks that the largest `cycle` is below 10^30. Its value is computed independently at Code Generation (the oracle is extended), not claimed here.

**Fixture budget (everything the new work adds under `fixtures/` and non-source files under `crates/*/tests/`, which is what `check.sh` step 3c counts).** The data is at 2,945,311 of 3,000,000 bytes (54,689 spare). The cap stays at 3,000,000 and the stop rule stays at **45,000 bytes of additions**. The estimate, per item:

| Item | Bytes (estimate) |
|---|---|
| 8 committed success fixtures: PT1, PT2, PT13, PX2, CL4, CU2, `pulse-count` of PT1, GV1 (about 0.6 to 4 KB each) | 16,100 |
| 6 committed error fixtures, the `pulses` form only: PV15, PV21, PV23, PV24, PV25 and PG1 (under 1 KB each) | 5,400 |
| `fixtures/contract-0.8/grid/`: the two original requests that name `"0.8"` | 3,300 |
| `fixtures/derivation/generate_fixtures_0_8.py`: one script that writes the 14 fixtures above and the two kept probes and the manifest, with a compact independent model (the 0.7 generator is 43,571 bytes for 117 fixtures; there is no separate `probe_results_0_8.py`) | 14,000 |
| `fixtures/derivation/MANIFEST-0.8.sha256` (about 17 lines) | 1,700 |
| edits to the existing generators (`generate_fixtures.py`, `_0_5`, `_0_6`, `probe_results_0_7.py`: the `"0.9"` probe, the eight-name list, the corrected prose); the four existing manifests change content but not length | 600 |
| `fixtures/derivation/README.md` and `MESSAGES.md` | 1,000 |
| **Estimated additions** | **42,100** (about 2,900 under the stop rule; about 12,600 of the 54,689 spare bytes remain after) |

Everything else is run time, with its expected values in the test source and no committed bytes: PT3 to PT12 except PT13, GV2 and GV3, every row of the PV table for **both** operations (a table-driven `pulses_order.rs`), the `pulse-count` forms, the 10,000-pulse success (PC1), the 96,960,000,000 count, PT-TILE, the differential, the gate tests and the extreme corner. **The stop rule:** the additions are measured with the `check.sh` step 3c rule at the end of Code Generation. If they pass 45,000 bytes, more cases move to run-time tests in this order until they fit: PT13 and PT2 (about 7,500 bytes), then GV1, then PX2 and CL4; the generator and the manifest shrink with them. The cap is not raised.

## 13. Scope

**In (recommended):** `pulses` and `pulse-count` at contract 0.8; one train per request; the five cycle-length units; the `phase` anchor forms with the wire default; the full lattice including negative cycles and pre-roll; both assignment rules and the clamp to the timeline; the written check order; the 10,000 limit; the 0.8 operation set and the version gate; the typed Rust API and the decoded entry points; both 0.8 schemas; documentation (`docs/wire-reference.md`, `docs/api.md` including the migration note, the contract text); the acceptance cases above and a runtime differential; the compatibility replays.

**Out (named, not built):** merging pulses with grid ticks or annotating a pulse with the divisions that reach it; several trains in one request; coincidence of differently anchored trains and per-cycle anchors (0.4 D8); a caller-chosen minimum step (A5); the whole-frame loop length for a pulse train (A6); MIDI ticks (A4); a prepared-timeline handle (A10); a facade crate (A8); tempo ramps, changes inside a bar and sample-rate changes; window paging by a cursor; any viewer change; publishing the crate.

**Delivery outline (for planning after approval, not part of this approval):** one Bolt, with the contract crate and engine in separate commits, the oracle cases as tests first, the targeted checks during development and one run of each full check on the frozen candidate.

## 14. Decision record (the shape of the API)

- **Context.** A caller needs the pulses of a rational cycle that crosses spans and bar lines, block by block, with exact positions, rounding that does not lose or repeat a pulse, and a count it can trust.
- **Decision.** Two new operations, `pulses` and `pulse-count`, at contract 0.8, sharing the window machinery, taking the `phase` cycle length and anchor.
- **Consequences.** One additive wire change; a separate 0.8 operation set that leaves 0.1 to 0.7 untouched while 0.8 inherits every 0.7 capability through four version gates; the count has no cost in the length of the window; the output is bounded at 10,000; the Rust API grows by the items of section 9 and a documented source break on three enums.
- **Alternatives rejected.**
  1. *Extend `window` and `count` with a `train` member.* It would reuse the same request shape, but `window` is defined as "the grid's positions", a pulse is not a grid position, and a merged count needs the pulses enumerated (unbounded for `count`) or a number-theoretic count that is not designed. It can be added later as an additive member once merging is decided.
  2. *A Rust helper over `unphase` only.* It needs no wire change but leaves the choice of *k*, the window tiling, the clamp and the count to every caller, and breaks cross-surface parity.
  3. *Leave it to callers.* The substrate exists to remove exactly this arithmetic.
- **Security.** No new input class: the request is the existing decoder's, the cycle length is bounded by the exact bound, the output by 10,000, and the arithmetic is exact (no floating point, no wrap).

## 15. Open decisions (recommendation first)

| Contract | Question | Blocks |
|---|---|---|
| A2-D1 shape | New operations `pulses` and `pulse-count` (recommended) or a `train` member of `window` and `count` | the wire design |
| A2-D2 version | Version 0.8, additive, with its own operation set so 0.1 to 0.7 are untouched (recommended) | version negotiation, the gate tests |
| A2-D3 lattice | Full lattice with negative cycles (recommended) or forward only from the anchor | pre-roll behaviour, PT6, PT7, PT12 |
| A2-D4 limit | 10,000 pulses (recommended) or the 200,000 of `positions` | answer size, the `limit-exceeded` text |
| A2-D5 merging | Merging with grid ticks or annotating pulses with divisions: out of 0.8 (recommended), a later additive member | scope |
| A2-D6 error paths | `unrepresentable-value` at `window` for an unwritable count (7.4) and an unwritable pulse (7.6), with no `field` on the `pulses` limit (recommended); the alternative is a pulse path such as `positions[i]` | section 7, PC3, PV23, PV25 |
| A2-D7 trains | One train per request in 0.8 (recommended) or several answered separately | request shape |
| A2-D8 naming | The wire member is `cycleLength` and the typed field `cycle_length` (recommended: the same shape, errors and paths as `phase`, no clash with the `period*` members of `coincidence`); the alternative is a new member `period`. The anchor is optional on the wire and required in the typed request | the wire and typed API |
| A2-D9 Rust break | Accept the source break on the three enums `Operation`, `AnyRequest` and `Answer` and document it (recommended) or `#[non_exhaustive]` now | `docs/api.md` migration note |
| A2-D11 field order | `window`, `cycleLength`, `anchor`, `assign`, `frameRounding` in the unknown-field, shape and value steps alike, with `changes` parsed in step 5 (recommended); the alternative keeps the order `cycleLength`, `anchor`, `window` that `phase` and `window` would suggest separately, which makes a window fault lose to an anchor fault | section 7, PV2, PV9, PV11, PV12, PV14, PV18 |
| A2-D10 fixtures | Committed additions of about 42 KB, counting the generator, the manifests and the generator edits, with run-time comparisons for the rest (recommended); the cap stays 3,000,000 and the stop rule stays 45,000 bytes of additions, with a stated order for moving cases to run time | Build and Test |

## 16. Contract ownership rules

- The contract crate owns the wire spec and the limits; the engine owns the arithmetic; the CLI and the bridge own nothing of the semantics.
- A breaking change needs a new major version; an additive change is a new minor version in which consumers ignore unknown result fields.
- The 0.8 additions never change what a request without them returns, apart from the supported-version list.
- The exact-value rule (0.2 D4) holds: never approximate, never silently round; the viewer and callers may round for display.

## Sources

- `docs/proposals/substrate-review.md`: A2 (the next feature after 0.4), section 7 ("Later: pulse trains"), the Tier 2 closeout with the deferred list.
- `docs/wire-reference.md`: `window`, `count`, `phase`, `unphase`, `coincidence`, pre-roll and the floor (0.6), measures, maps and "An accumulated remainder can be unrepresentable" (0.7), "How a request is checked".
- `crates/timetravel-engine/src/{cycle,window,timeline,api}.rs` and `crates/timetravel-contract/src/{request,result,limits,version,decode,messages}.rs`; the existing tests named in section 10.
- `fixtures/raw/version-99-0.json`, `fixtures/raw/unsupported-version-0-9.json`, `fixtures/contract-0.5/raw/tempo-ratio-at-0-6.json`, `fixtures/contract-0.6/raw/version-0-7-is-unsupported.json` and `fixtures/contract-0.7/raw/remainder-four-coprime-12-digit-tempos-*.json`; `docs/schema/`.
- `experiments/scheduling/README.md`: the edit policy and its measurements (call timings far below the 0.5 ms reference, so no prepared timeline is needed for this work).
- [pulse_oracle.py](./pulse_oracle.py): the independent exact model and the comparison with the shipped `unphase`.
