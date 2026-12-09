# Contract 0.7 proposal: tempo and meter maps, first scope (piecewise-constant changes at bar lines)

Status: **proposal for approval. No code, test or fixture is edited before approval.** Every number below marked *hand-derived* was worked out by hand for this proposal; the independent Python model re-derives each of them before any fixture is written (plan Step 9), and a difference is a finding, never a reason to copy the engine.

## 1. Recommendation in one paragraph

Build **contract 0.7** with one new optional request member, **`changes`**: a list of at most 256 **complete** definitions (`at.bar`, `tempo`, `meter`, `beatGrouping`), each taking effect at the **start of a bar** of 2 or more and holding until the next entry. The request's own `tempo`, `meter` and `beatGrouping` stay the definition from the **start of time** (all pre-roll bars and bar 1) up to the first change, so bar 1 is still frame 0 and nothing before bar 2 can change. Time stays exact across a join: the frame of a bar line is the exact sum of the lengths before it, never re-anchored or rounded. Musical durations are measured **in their own unit through the map** (a bar, a whole note or a span is whatever the map says it is where it falls), elapsed durations (`frames`, `seconds`) are elapsed time; `phase`, `unphase`, `offset` and `coincidence` follow that one rule. `window` and `count` cost the number of segments they touch, never the bars before them. `unavailableSpans` gains a bar range when a request has changes. A request without `changes` gets exactly its 0.6 answer. The lookup the five readers need is a **purely internal first step on the same branch**, proven by every frozen record before any wire change.

The roadmap items kept apart: the public exact-arithmetic crate, tempo ramps, sample-rate changes, viewer migration, changes before bar 2 (pre-roll), changes inside a bar, differently anchored cycles.

## 2. One worked example (hand-derived)

48,000 Hz. Bars 1 and 2: **140 quarter-note BPM, 4/4, grouping [2, 2]**. From bar 3: **90 quarter-note BPM, 7/8, grouping [3, 2, 2]** (a tempo change and a grouped meter change at the same bar line).

```json
"tempo": {"value":"140","note":"quarter"}, "meter": {"numerator":4,"denominator":4},
"beatGrouping": [2,2], "sampleRate": 48000,
"changes": [ {"at":{"bar":3}, "tempo":{"value":"90","note":"quarter"},
              "meter":{"numerator":7,"denominator":8}, "beatGrouping":[3,2,2]} ]
```

| Quantity | Exact value |
|---|---|
| Segment 1: quarter, group (2 quarters), bar | 144,000/7 = 20,571 3/7; 288,000/7 = 41,142 6/7; **576,000/7 = 82,285 5/7** frames |
| **The join: start of bar 3** (2 bars of segment 1) | **1,152,000/7 = frame 164,571, remainder 3/7** (not a whole frame) |
| Segment 2: quarter, eighth, groups, bar | 32,000; 16,000; **48,000, 32,000, 32,000**; **112,000** frames |
| Bar 4 starts; bar 5 starts | 1,936,000/7 = 276,571 3/7; 2,720,000/7 = 388,571 3/7 |
| Bar 0 (pre-roll, segment 1) | starts at −576,000/7 = frame −82,286, remainder 2/7 |
| `resolve` bar 3, span 2, fraction 1/2 | 1,600,000/7 = frame 228,571, remainder 3/7 |
| `locate` frame 164,571 (the frame before the join) | bar 2, span 2, fraction **95,999/96,000** |
| `locate` frame 164,572 (the frame after) | bar 3, span 1, fraction **1/84,000** (4/7 of a frame after the join) |
| `offset` +1 `bars` from bar 2, span 1, fraction 1/2 | bar 3, span 1, fraction **7/12**: 1/4 of a bar into bar 2 is 1/4 of a bar into bar 3, a duration of 628,000/7 = 89,714 2/7 frames, not 82,285 5/7 and not 112,000 |
| `offset` +2 `spans` from bar 2, span 2, fraction 1/2 | bar 3, span 2, fraction 1/2 (span count 3.5 to 5.5; bar 3 starts at count 4, three spans a bar) |
| `offset` +1 `whole-notes` from bar 2, span 2, fraction 1/2 (frame 144,000) | bar 3, span 3, fraction 1/2 = 1,824,000/7: 1/4 whole note is left in segment 1 (144,000/7 frames) and 3/4 of a 128,000-frame whole note is 96,000 frames in segment 2 |
| `offset` +48,000 `frames` (or +1 `seconds`) | plain elapsed time, whatever the map does |
| `phase`, cycle 2 `bars`, instant bar 4 span 1 fraction 0 | **cycle 1, phase 1/2** (three bars from bar 1, two bars a cycle). Reading the elapsed time with segment 1's bar length would say phase 49/72, which is wrong for the music; `unphase` of (1, 1/2) returns bar 4 exactly |
| `coincidence`, cycles 3 `bars` and 4 `bars`, count 2 | period **12 bars**; points bar 1 and bar 13 = 8,992,000/7 = frame 1,284,571, remainder 3/7 |
| `window` [140,000, 190,000), division 2, `time` | three ticks: bar 2 span 2 1/2 (frame 144,000); bar 3 span 1 0 (**the join**, 164,571 3/7); bar 3 span 1 1/2 (188,571 3/7). [140,000, 165,000) and [165,000, 190,000) tile it |
| `count` [0, 388,572), division 40,000, `time` | **240,001** (above the 200,000 `positions` limit: `count` has no position cap). In segment 1 a span is 41,142 6/7 frames, so the division is available (1.03 frames a step); in segment 2 spans 2 and 3 are 32,000 frames, so it is not (4/5 of a frame a step) |
| `unavailableSpans` of that count | `{division 40000, span 2, firstBar 3, lastBar 4, framesPerStep 4/5}` and the same for span 3: span 2 is available in bar 2 and unavailable from bar 3, which only a bar range can say |

## 3. The contract, exactly

### 3.1 The wire

`changes` is a member of **every** operation's request from 0.7 (optional; absent and `[]` mean one segment). At 0.1 to 0.6 the field is an **unknown field** exactly as `operation` is at 0.1: `invalid-field`, rule `unknown-field`, path `changes`.

Each entry is an object with four required members and no others:

| Member | Type | Meaning |
|---|---|---|
| `at` | object with one member `bar` (a whole number) | where the entry starts: the **start of that bar**. Worded as a position, not as `startBar`, so a later version can add `span` and `fraction` without renaming |
| `tempo` | the same object as the top-level `tempo` (decimal, or `p/q` from 0.5, with `note` and `dotted`) | the tempo from there on |
| `meter` | the same object as the top-level `meter` | the meter from there on |
| `beatGrouping` | the same list as the top-level one | its entries add up to **this entry's** `meter.numerator` |

The sample rate is one per request. An entry that names `sampleRate` is an unknown field at `changes[i].sampleRate`.

**Order of checks** (D5 holds: the first failure ends the request, nothing partial). `changes` is read after `sampleRate` and before the operation's own fields. First its count as supplied (`limit-exceeded`, limit `changes-per-request`, 256, field `changes`), then each entry in order, and inside an entry its fields in the order `at`, `tempo`, `meter`, `beatGrouping`, each with the checks of the top-level field of that name (the same rules and limits, reported at `changes[i].tempo.value` and so on).

| Case | Code | Rule or limit | Field |
|---|---|---|---|
| `changes` at 0.1 to 0.6 | `invalid-field` | `unknown-field` | `changes` |
| not an array; an entry or `at` not an object | `invalid-field` | `wrong-type` | `changes`, `changes[i]`, `changes[i].at` |
| more than 256 entries | `limit-exceeded` | `changes-per-request` | `changes` |
| `at`, `at.bar`, `tempo`, `meter` or `beatGrouping` missing | `invalid-field` | `required` | `changes[i].at` and so on |
| `at.bar` not a whole number | `invalid-field` | `whole-number` | `changes[i].at.bar` |
| `at.bar` below 2 (bar 1, 0 or negative) | `invalid-field` | `allowed-range` | `changes[i].at.bar` |
| `at.bar` above 1,010,000 | `limit-exceeded` | `bar-number` | `changes[i].at.bar` |
| `at.bar` not greater than the previous entry's | `invalid-field` | **`change-order`** (new) | `changes[i].at.bar` |
| a tempo, meter or grouping fault | as the top-level field | as the top-level field | `changes[i].tempo.value`, `changes[i].meter.numerator`, `changes[i].beatGrouping` |
| an unknown member | `invalid-field` | `unknown-field` | `changes[i].x` |

A zero-length segment cannot occur (the starts are whole bars in strictly ascending order). An entry identical to the one before it is accepted (a no-op). An empty list is accepted and behaves exactly as an absent `changes` (3.8). A change at bar 1,010,000, the last bar a coordinate may name, is accepted and defines that last bar, so it moves the end of the timeline `L` (3.2); a change at a bar no operation reaches cannot exist, because 1,010,000 is the largest `at.bar`.

### 3.2 Segments, bar 1 and pre-roll

The request's top-level `tempo`, `meter` and `beatGrouping` are **segment 1**. It holds from the start of time, **through every pre-roll bar (bars 0 to −999) and bar 1**, up to the first `at.bar`. Bar 1 starts at frame 0 as in 0.6. A pre-roll bar is laid out with segment 1's bar length, so a count-in at a different tempo is **not expressible** in 0.7. Allowing `at.bar` of 1 or below later is purely additive (the refusal moves) and needs no change of the `changes` shape, which is why 0.7 does not build it.

Bar `b` starts at `start(b)`: for `b` of 1 or below, `(b − 1) × B1` with `B1` segment 1's bar length; for a bar in the segment that starts at bar `s` (start time `T`), `T + (b − s) × B`. `T` for the next segment is that sum at its own start bar, exact.

**The last supported bar and the end of the timeline, confirmed against 0.6.** The last bar a position may be in is **bar 1,010,000** at every version (`bar-number`; the largest grid range ends at bar 1,009,999, so a coordinate may name one bar past it). At 0.6 the engine's end of the timeline is `L = 1,010,000 × B`, the **end of bar 1,010,000** (`window.rs`: `timeline_end(layout, bars.max)` with `bars.max` = 1,010,000), and the lowest start is `(−999 − 1) × B`, 1,000 bars before frame 0. A window may end at most at `⌈L⌉` (`time`) or `⌈L + 1/2⌉` (`nearest-frame`); a larger end is `limit-exceeded` `bar-number` at `window.endFrameExclusive`; a located time at or after `L`, or an offset target in bar 1,010,001, is `bar-number`. With a map, `L` is the end of bar 1,010,000 computed through the segments (`start(1,010,001)`): the same endpoints, the same refusals and the same paths, with the exact sum in place of `1,010,000 × B`. For a map with no effective change (3.8) `L` and both endpoints equal the 0.6 values exactly. A change at bar 1,010,000 changes `L` (the last bar takes that segment's length), and a fixture pins both endpoints for it (plan Step 9).

### 3.3 What happens exactly at a join

1. The join is the **exact** start of the later bar (section 2: 164,571 3/7, a remainder, not a rounded frame). It is the sum of the earlier segment's bar lengths; the later segment is laid out from there.
2. An instant exactly at the join is in the **later** bar and its first span (the 0.3 rule: a time on a bar line belongs to the later bar). Every tick of the earlier segment is strictly before it; the earlier last bar lists no tick at its end.
3. `locate` is exact on both sides (frames 164,571 and 164,572 above). A quantized `locate` finds its neighbours across the join: the tick below may be the last tick of the previous segment's last bar, the tick above the first of the next segment.
4. `window` and `count` decide membership on the exact time, so adjacent windows tile across a join under both assignment rules; the half-frame shift of `nearest-frame` applies to the window ends, never to the join.
5. Every **measure** (3.4) is continuous at the join: no jump, no gap, no overlap.
6. The change is instantaneous. There is no ramp: a ramp is a different contract.

### 3.4 Measures: the one rule for durations that vary

Define for every unit a **measure** `m(t)`, an exact, strictly increasing, piecewise-linear function of the time `t`, with `m(0) = 0` (bar 1 beat 1):

| Unit | Measure `m(t)` | Linear where |
|---|---|---|
| `frames`, `seconds` | `t`, or `t ÷ sampleRate` | everywhere (elapsed time) |
| `whole-notes` | the whole notes elapsed: in each segment elapsed frames ÷ that segment's whole-note length (set by the tempo and counted note, not the meter) | in each segment |
| `bars` | **bar space**: `(bar − 1) + (t − start(bar)) ÷ length of that bar`. A bar is one unit, whatever its length | in each bar |
| `spans` | the **span count**: every beat span is one unit, whatever its length (0.3's definition, now over the map: bars before × spans per bar of their segment, plus the span, plus its fraction) | in each span |

In a single segment the first, second and fourth are exactly today's lengths (`bars`: elapsed ÷ `B`), and `spans` is today's span count. Then:

* `offset` by `amount` of a unit moves the **measure**: the target `t'` solves `m(t') = m(t) + amount`. It is exact and invertible: `+n` then `−n` returns the coordinate exactly.
* `phase` and `unphase` count in the cycle's own unit: position `(m(t) − m(anchor)) ÷ length`, cycle index the floor, phase the rest in [0, 1). A boundary belongs to the later cycle, as today.
* `coincidence` finds the period and the points in one measure (3.7).

This is the rule that makes "one bar later" mean one bar later where the bars differ, and it is the same rule 0.4 already uses for `spans` (span progress, not elapsed progress). **Rejected alternatives** (section 8): convert a musical duration to frames at the tempo of the starting point (discontinuous, order-dependent, not invertible), and refuse musical units in a map (it removes the main use).

### 3.5 The existing operations over a map

* **`grid`**: each bar of the range takes its beat groups, bar length and available divisions from its segment; the list of bars and positions is otherwise as today. `startBar` and `barCount` keep their limits and the 200,000 `positions` check (counted before anything is built).
* **`resolve`**: a coordinate's `span` is judged against the span count **of its bar's segment** (`allowed-range` at `points[i].span`, the message naming that count). The rest is as today; each point's divisions are those available in its span of its bar.
* **`reexpress`**: unchanged except that coordinates resolve through the map.
* **`locate`**: finds the segment of the time, then the coordinate as today; a quantized `locate` as in 3.3 (3); a bar above 1,010,000 is `bar-number`, one below the floor `pre-roll-bars`, as at 0.6.
* **`offset`**: 3.4. `frames` and `seconds` are elapsed time. A target below bar −999 is `pre-roll-bars`, above bar 1,010,000 is `bar-number`, as at 0.6; `before-origin` is not raised at 0.7.
* **`phase`, `unphase`**: 3.4. The `cycleFrames` member stays "in the supported cases only", and with changes it is reported only for a cycle in `frames` or `seconds` (a `bars`, `whole-notes` or `spans` cycle has no constant length in frames, and its absence says nothing else).
* **`window`, `count`**: **no walk from bar 1.** The segment of each end of the interval is found by binary search; the work is one pass over the segments the interval overlaps (each a whole-bars count times the per-bar count, plus the at most two cut bars at the two ends of the interval, since a join is a bar line), the same method as 0.4 per segment. The terminal endpoint is `⌈L⌉` for `time` and `⌈L + 1/2⌉` for `nearest-frame` over the map's `L`.

### 3.6 `coincidence` over a map, and what it does not cover

Cycles that all start at **one shared anchor** (as at 0.4): the points are the anchor plus `k` periods **in the measure of their unit**. With `changes`, every cycle must belong to one **class**: elapsed (`frames` and `seconds` together), `whole-notes`, `bars` or `spans`; the first cycle whose class differs is `unit-mix` at `cycleLengths[j].unit` (the 0.4 rule, now decided by the request shape: any non-empty `changes`). The period is the least common multiple of the lengths in that measure. It is reported in the class's own member: `periodFrames` and `periodSeconds` (elapsed class, as at 0.4), `periodSpans` (as at 0.4), and **two new members, `periodBars` and `periodWholeNotes`**, present only for an all-`bars` or all-`whole-notes` request **with changes**. A request without changes is answered as at 0.6.

**Differently anchored cycles are not covered** (as at 0.4): with durations that vary, the instants at which two differently anchored cycles meet have no closed form and no bound on the search, so 0.7 neither adds nor implies them.

### 3.7 `unavailableSpans` over a map: which bars each operation reports

Eight operations emit the list: `grid`, `resolve`, `locate`, `offset`, `unphase`, `coincidence`, `window` and `count`. (`reexpress` and `phase` have no such member and gain none.) An entry is `{division, span, reason, framesPerStep}` today. Whether a division is available in a span depends on the bar's segment (tempo and groups), so **when a request has at least one change** each entry gains **`firstBar` and `lastBar`** (inclusive): a **run** of consecutive bar numbers, taken from the operation's **reported bars** (below), in which that division is unavailable in that span with that `framesPerStep`. Adjacent bars of equal triple merge into one run, across segments; **a bar that is not a reported bar never belongs to a run**, so two reported bars with a gap between them are two runs. Entries are ordered by division, then span, then `firstBar`. A request with no changes, or `changes: []`, gets the 0.6 list: no new members, the same entries, the same scope and order.

| Operation | Reported bars when the request has changes (without changes: the 0.6 list, unchanged) |
|---|---|
| `grid` | every bar of the range `startBar` to `startBar + barCount − 1` (one run per equal stretch), every span of each |
| `resolve` | the bar of each answered point (`points[i]`), every span of each such bar |
| `offset` | the bar of each answered target point (`points[i]`), every span of each |
| `unphase` | the bar of each answered point, every span of each |
| `locate` | the bar of each located coordinate and of each `nearestTick`, every span of each |
| `coincidence` | the bar of the anchor and of every returned point (with `count` 0, the anchor's bar alone), every span of each |
| `window`, `count` | the bars the interval touches, **only the spans it touches** (the 0.4 rule, now per bar); an empty window reports none |

**A query for bars 2 and 100 reports bars 2 and 100 and nothing between them.** A `resolve` of two points, one in bar 2 and one in bar 100, lists runs `[2, 2]` and `[100, 100]` even when bars 3 to 99 have the same unavailability; a caller who wants the stretch asks `grid` or `count` over it. Rejected: reporting the intervening range (it names bars the request never read, and its size would depend on the gap), and keeping the timeline-wide list (up to 2,048 entries for every segment, independent of the query). Entries are computed after the items are answered, so for the point operations they depend only on the answered bars.

**The cap: `unavailable-entries`, 10,000 entries in one list**, counted after runs are merged. It can only be reached with changes (without them a list has at most 2,048 entries: 64 divisions by 32 groups). The worst case, a grid over many segments with every division unavailable in every group, is about 2,048 entries a segment times up to 257 segments, about 526,000 entries of about 120 bytes. The figure is my call (see Assumptions in the plan).

* **Error.** `limit-exceeded`, `limit.name` `unavailable-entries`, `limit.value` 10,000, **no `field`** (it is a computed bound on a derived list, like `positions`, which also names no field), with a `suggestion` ("Use fewer divisions, fewer changes or a narrower range."). It never names a request member, because no one member is at fault.
* **Precedence.** It is the **last refusal decided before the result is returned**: every request-validation failure, every per-item failure and every other limit the same request could hit comes first, so it never hides a documented earlier error. In order: for `grid`, all validation (including `changes`), then `positions` (200,000), then `unavailable-entries`; for `window`, validation, the first-frame floor (`pre-roll-bars`), the endpoint (`bar-number`), `positions`, then `unavailable-entries`; for `count`, validation, the endpoint, then `unavailable-entries`; for `resolve`, `offset`, `unphase`, `locate` and `coincidence`, each item (or the anchor, period and points) in request order, **an item failure first**, then `unavailable-entries` once every item is answered. When both a `positions` failure and an entries failure apply, `positions` wins. The pair of boundary cases (exactly 10,000 allowed, 10,001 refused, built at run time) and one precedence case per operation family are tests.

### 3.8 When `changes` is absent, empty, or a no-op

* **Omitted `changes` and `changes: []` behave identically** at 0.7: the same answer, byte for byte, for every operation (the 0.6 answer with the version changed). The decoder treats an empty list as no list; a typed empty vector is the same request. At 0.6 and earlier `changes: []` is an unknown field, like any other `changes`.
* **A non-empty list that repeats the same tempo, meter and grouping** (a no-op map, for example an entry at bar 2 and another at bar 5 equal to the top level) **keeps the timing exactly**: every frame, remainder, coordinate, tick, count, window membership, offset, phase, cycle index, `L` and both window endpoints equal the no-map answer. It is still a map, so it **follows the documented map rules for everything that is metadata or a compatibility choice**, and only for these:
  1. `unavailableSpans` entries carry `firstBar` and `lastBar` and are scoped to the reported bars of 3.7 (the list can be shorter or longer than the no-map list).
  2. `coincidence` accepts one class of cycle only (3.6), so a mix that 0.6 accepted (for example `bars` with `seconds`) is `unit-mix`; its period is reported in the class's own member (`periodBars` or `periodWholeNotes`, not `periodFrames`/`periodSeconds`, for those classes).
  3. `phase` and `unphase` report `cycleFrames` (and `unphase`'s `loopCycles` and `loopFrames`) only for a `frames` or `seconds` cycle (3.5).
* The test asserts exactly this split: for every recorded 0.6 fixture and a seeded set, add a no-op map and require equality of the timing members, with the three families above checked against their explicit expected forms and nothing else allowed to differ.


## 4. Compatibility with 0.1 to 0.6

* A request that names 0.1 to 0.6 gets the answer the 0.6 build gives it, byte for byte, apart from the inventoried exceptions below. A request that names 0.7 **without** `changes` (or with `changes: []`) gets its 0.6 answer with only the version changed.
* **One gate.** `ContractVersion::timeline_changes()` (new, in `version.rs`, beside `position_domain()` and `tempo_forms()`) is the **only** place a version selects the behaviour. The decoder reads it; the typed `validate_*` functions read it first among the value checks, so a typed request below 0.7 with a non-empty `changes` gets the decoded path's error (`unknown-field` at `changes`). A typed request with an empty list is the same request at any version.
* **The compatibility replay is two checks, never one.** Both run over every recorded request of the five frozen records and the new 0.6 baseline.
  1. **Original-version check (as written).** Each request is sent unchanged to the 0.7 build and must return exactly what the record holds. Only classes **L** and **A** below differ. In particular **every captured 0.6 request that carries `changes` still returns the exact 0.6 `unknown-field` error at `changes`, as recorded** (the 0.6 gate is `timeline_changes()` false).
  2. **Rewritten-version check.** Each request that names its own version exactly once is sent again naming 0.7; the answer, with `"version":"0.7"` written back to the original version, must equal the record. The requests that cannot equal their record each have an **explicit expected response**, listed below by class and never skipped: **G**, **P** and **C**.
* **The inventory keeps five classes apart** (Step 2 finds each by scan; the lists, counts and expected responses are separate files or constants, and a line in two classes is a finding):
  * **L, supported-list changes.** Every recorded unsupported-version answer lists the supported versions; from 0.7 it lists seven, not six. Compared exactly (two substring replacements, each once, equal a literal, and the live answer equals both), as at 0.6. These lines name an unsupported version, so they are checked as written only. The count is set by the scan (six at 0.6).
  * **A, version-activation probes.** A request that names 0.7 and was an unsupported-version case becomes valid: the live fixture `fixtures/contract-0.5/raw/tempo-ratio-at-0-6.json` (and any other live fixture the scan finds naming 0.7). It is retargeted to **0.8** (asserted to differ only in that string). Its **original bytes** are kept by the baseline's request digest and a literal in the replay test, and the replay asserts separately that those bytes now give the committed model-derived 0.7 result. The two assertions never share an expected value.
  * **G, inherited operation-gating exceptions.** Lines that name an operation or field their own version did not know (the four of the 0.4 record, the five of the 0.5 baseline, `raw/version-99-0`, and the 0.6 baseline's equivalents): there is no earlier version to rewrite them to. They are replayed as written only, each listed by label in an explicit constant (carried forward from `replay_0_6.rs` and extended by the scan).
  * **P, inherited position-domain lines.** The 54 recorded refusals of 0.6's position-domain class (9 frozen, 45 in the 0.5 baseline). Rewritten to 0.7 they equal their **0.6 expected outcomes** in `fixtures/contract-0.6/e3-expected.tsv` with the version rewritten (48 results, 6 refusals), not their records; each is also replayed as written at its own version. No new file is needed; the set must equal that file's keys.
  * **C, requests that carry `changes`.** The new baseline's about 30 probes (ten operations, each with an empty list, one valid entry and one malformed entry). As written at 0.6: the exact `unknown-field` error. Rewritten to 0.7: an **explicit expected response** each, derived by the model and committed in `fixtures/contract-0.7/changes-probes-expected.tsv` (about 4,000 bytes): the empty list equals the answer to the same request without `changes`, the valid entry its map result, the malformed entry its 0.7 refusal with code, rule and field path. The scan asserts the set of recorded requests carrying `changes` equals this list.
* **The frozen records stay intact.** Nothing in `fixtures/compat/` is edited; the changes-bearing probes live only in the new baseline; no existing fixture folder gains a file.
* **Rust typed API: a source break.** Every typed request struct gains `changes: Vec<TypedChange>` (bars `i64`, the other members as the existing typed tempo, meter and grouping), and every decoded request struct gains `changes`. Rust callers that build a request by struct literal add `changes: Vec::new()`. About 100 sites in this workspace change mechanically (in `api.rs`, the contract's decoder and fixtures, tests, the CLI support code, the viewer-core settings and the measure crate; the Step 2 inventory counts them exactly). **This needs the owner's explicit acceptance again**, as in 0.6, and a migration note in `docs/api.md`. The recorded-lookup key ignores `changes` (only 0.1 requests are looked up, and the 0.1 decoder cannot carry one); a test pins it.

## 5. The bounds, re-derived

* **Written bounds** (judged on the text as supplied): 256 entries; `at.bar` 2 to 1,010,000; each entry's tempo digits (12 and 7, or 6 and 6 for a decimal), meter numerator 1 to 32, grouping as the top level. Counted before any entry is read, as the other list limits.
* **The largest frame address does not grow.** Every bar is at most as long as the longest bar of any segment, so the end of the timeline is at most 1,010,000 times the largest bar length: the same corner as 0.5 and 0.6 (about 6.2 × 10^23, far below 2^127 − 1). The **integer part of a frame** can never reach the bound.
* **What does change: the remainder.** A bar start is a sum of up to 256 exact bar lengths, each a rational whose denominator comes from its tempo's numerator. The denominator of the sum is the least common multiple of those denominators. With ordinary tempos (120, 133.5, 400/3) it stays small. With several segments of coprime 12-digit tempo numerators it grows by about 12 digits a segment and passes 2^127 − 1 (about 39 digits) after four. The grid's guarantee that no legal request reaches the bound **no longer holds for a request with several different rational tempos**: a required reduced output (a remainder, a phase, a period) above the bound is `unrepresentable-value`, naming the point or item (D4, unchanged: **no approximation, no refusal of a wide intermediate**; the sums are `Num`, exact at any size). The corner is committed as a fixture pair: a 16-segment map that stays representable, and a map of four coprime 12-digit tempos whose fifth bar start is refused (the model finds the smallest such map). **This is a limit the owner accepts at this approval.**
* **Computed bound:** `unavailable-entries` (3.7); the 200,000 `positions` check as today (`count` has none).
* Classification for the contract's limits table (ADR-005): `changes-per-request` and `at.bar` **written**; `unavailable-entries` **computed**; the 2^127 − 1 on outputs **reduced-output**.

## 6. The lookup: an internal first step on the same branch

There is no timeline lookup today: five readers compute `(b − 1) × B` and read the one `Timeline` directly (`range.rs`, `generator.rs`, `operations.rs` and `timing.rs`, `window.rs`/`count.rs`, `cycle.rs`/`coincidence.rs`; the `BarLayout` is built per request in `Context::new`). Plan Step 4 adds an **internal** `TimelineMap` (a list of segments, each a `Timeline` with its `BarLayout`, its start bar, its exact start time and its available divisions), with a one-segment map equal to today's timeline, and moves the readers to it with **no wire change and no version change**. Its lookups: `bar_start(b)`, `segment_of_bar(b)`, `locate(t)` (binary search), `spans_in_bar(b)`, and the measure `m` and its inverse per unit. Proof before anything else is built: every frozen record (0.1 to 0.6, the 0.6 baseline) and the 95 contract-0.6 fixtures replay byte for byte, and the targeted checks for the engine pass. The map stays internal (documented so, like `Timeline` and `BarLayout`); the public exact-arithmetic crate is not touched.

## 7. Baseline, data and the cap decision

**The 0.6 baseline (first commit).** A new capture test `compat_0_7.rs` (the `compat_0_6.rs` pattern) refuses to run unless the four `src` trees equal those of `bc36cfe9`: contract `1818d134d42bb7bed06e84965d786a6f42850976`, engine `bfe677c37e61951c3fcf6af9c9c3592f0f22e990`, CLI `35c0ca3d65731ae967f7ccbf6016809df1a3e286`, bridge `92ce30d81ba885cf29e1d3c4dd5246c9e9b56e77`. It records the unchanged 0.6 build's answers to **(a)** the 95 `contract-0.6` fixtures plus the live fixtures that name a version above 0.6, each with the SHA-256 of its request bytes; **(b)** a seeded set of 0.6 requests across all ten operations (signed positions, ratio tempos); **(c)** 30 probes that name 0.6 and carry `changes` (each of the ten operations with an empty list, one valid entry and one malformed entry), whose answers are today's `unknown-field` refusals at `changes`. It goes in the same delivery: no dependency needs a separate release.

**Measured and estimated bytes.** The 0.5 record measured 149,121 bytes for 339 cases (61,942 outcomes, 87,179 requests); the 0.6 record has about the same number of cases and slightly larger requests.

| Baseline option | Content | Bytes (estimate) |
|---|---|---|
| S | (a) + 100 generated requests + 30 probes | about 90,000 |
| **M (recommended)** | (a) + **200** generated + 30 probes | **about 152,000** |
| L | (a) + 400 generated + 40 probes | about 240,000 |

**New 0.7 data (estimate, with the 0.6 lesson).** About 100 to 110 fixture files at about 2,000 bytes each (the 0.6 average was 1,642; maps lengthen every request and result): 150,000 to 210,000 bytes; the model, generator and manifest (about 90,000); schemas and documents (about 5,000): **about 305,000 bytes at the upper estimate**. The 0.6 estimate (190,000) came in at 241,533, 27 percent over, so the per-file price is raised from the 0.6 average rather than repeated; the levers if it runs high are `count`-only expectations for big claims (the 0.6 union window saved 20,727 bytes) and fewer grid fixtures.

**The cap.** Test data is 2,385,457 bytes against the 2,400,000 cap (14,543 spare), so the baseline alone does not fit. **Decision: a 3,000,000-byte total cap for this delivery**, with: baseline M if 2,385,457 + M + 330,000 is within the cap (it is: about 2,865,000), else S, else stop and bring the measured totals; reserve 330,000 for the new data; **150,000 and 220,000 are reporting thresholds** (new data, then the total), not stops; **stop if `check.sh` step 3c would pass 3,000,000**. Estimated total with M and the upper estimate: about 2,840,000, about 160,000 under; with the 0.6 overshoot applied to the whole new data, about 2,925,000, still under. Rejected: 2,900,000 (would not hold the 0.6 overshoot), baseline L (about 90,000 more bytes for no extra class of evidence), and keeping 2,400,000 (impossible).

## 8. Alternatives considered

| Decision | Recommended | Alternative | Why not |
|---|---|---|---|
| Where a change may occur | bar lines | any span boundary | spans differ in count and length across segments, so a span-boundary change needs the coordinate model settled first; `at` can widen additively later |
| Entry shape | **complete** (tempo, meter, grouping all required) | partial entries that inherit | complete entries are self-contained and need no inheritance rule; making fields optional later only accepts more, the reverse would break callers |
| Segment 1 and pre-roll | top level covers pre-roll and bar 1; changes at bar 2 or more | allow changes at bar 1 or below | a count-in at another tempo is a separate design (bar 1 stays at frame 0 and the pre-roll becomes several segments); additive later |
| A musical duration across a join | the measure of its unit | frames at the starting tempo; or refuse in a map | the first is discontinuous and not invertible; the second removes the use |
| `unavailableSpans` | bar runs only when there are changes | always add bars; or one entry per segment | always adding breaks the byte identity of a 0.7 request with 0.6; per segment multiplies entries for no gain |
| `coincidence` | one class, period in its own measure | refuse every non-elapsed unit in a map | refusing leaves the polyrhythm use (3 against 4 bars) out |
| Typed API | add `changes` to each typed request | a separate map argument | a separate argument breaks the single-request shape the CLI and bridge share |

## 9. Roadmap items that are not prerequisites

The **public exact-arithmetic crate**, **tempo ramps**, **sample-rate changes**, **viewer migration** and **changes before bar 2** stay separate: the first is a Rust-only move with its own sequencing, the second and third change the continuous-time model and the result shape, the fourth needs browser design, and the fifth is additive. Nothing here requires any of them.

## 10. Decisions this approval makes

1. Contract 0.7 with `changes` as in 3.1, bar lines only, complete entries, segment 1 through pre-roll and bar 1, the limit of 256, and the new rule `change-order`.
2. The measure rule of 3.4 for `offset`, `phase`, `unphase` and `coincidence`; `frames` and `seconds` as elapsed time.
3. `coincidence` over a map as in 3.6 (one class, `periodBars` and `periodWholeNotes`), and the explicit statement that differently anchored cycles are not covered.
4. `unavailableSpans` with `firstBar` and `lastBar` only when there are changes, scoped to the bars each operation reports, and the 10,000-entry limit.
5. The accumulated-remainder limit of section 5 accepted (an exact refusal, never an approximation).
6. The Rust typed-API source break **accepted again**, with the migration note.
7. Version 0.7 and the single gate `timeline_changes()`; 0.1 to 0.6 unchanged; the compatibility replay as two checks (as written, rewritten) with five separately inventoried classes: **L** supported-list changes, **A** version-activation probes, **G** inherited operation-gating exceptions, **P** inherited position-domain lines (compared with their 0.6 expected outcomes) and **C** the probes that carry `changes` (as written: the exact 0.6 `unknown-field`; rewritten: an explicit expected response each).
8. `unavailableSpans` scope per operation (3.7: the reported bars, no intervening range), the cap's error shape (no `field`) and its precedence (last refusal before the result); the no-op rules of 3.8; the last supported bar and terminal window as at 0.6 (3.2).
9. The internal lookup as plan Step 4, on this branch, proven before the wire changes.
10. The 0.6 baseline in the same delivery, baseline M with the fallback ladder, and a **3,000,000-byte total test-data cap** (unchanged).
11. The cadence: focused checks while building; `check.sh` and `check-recorded.sh` **once** on the final candidate, attributed to its exact SHA, and **reused at each later gate while the tested files are identical** (the diff against the tested SHA is empty outside approved documents and intent records); the affected checks rerun if code, fixtures or scripts change afterwards; the full clean-delivery check runs on the exact squash SHA; merge and push stay separate approvals.

## Addendum (2026-12-09): the measured reach of the accumulated-remainder limit

The advisory review of the finished build measured how far section 5's remainder consequence reaches, and it is narrower than "with ordinary tempos it stays small" suggests. It depends on the number of DISTINCT tempo values, not on the number of segments. On `resolve` of the last bar of a map with one 4/4 bar per segment at 48 kHz, the output is refused (`unrepresentable-value` at `points[0]`) once the bar start sums 30 distinct integer tempos (a 30-segment map answers, a 31-segment map is refused), 18 distinct one-decimal tempos (an 18-segment map answers, a 19-segment map is refused) or 38 distinct tempos from the integers 90 to 129; a 10,000-point `resolve` on a 256-segment map of one-decimal tempos stopped at `points[82]`. A map that cycles among a handful of tempos is unaffected. This is the behaviour the owner accepted (exact refusal, never an approximation); the wire reference now states the measured reach, and the checkpoint brings it back to the owner as a finding with the choice of leaving it or planning a later increment that changes what an output may carry. The 30 and 38 figures are reviewer evidence from one run. **Revision R1 (2026-12-09)** pins the one-decimal case with run-time tests and no fixture file: on that map a start that sums 17 distinct tempos (bar 18) answers and the start that sums 18 (bar 19) is refused at `points[18]`, and a 256-change map that alternates two tempos answers bar 257. **256 is an input limit only; where a refusal begins depends on the tempo sequence.**
