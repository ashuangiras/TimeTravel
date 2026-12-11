# Spike report: roadmap stage 0b, exact stepped-ramp feasibility on shipped contract 0.8

Status: results of the spike and a **recommendation**. On 2026-12-10 the owner accepted Part 1 as a provisional go for the tested bar-aligned ramps only (section 8); Part 2 stays a separate gate after 0.11. Nothing here records a ramp decision in `docs/proposals/substrate-review.md`, and no ramp implementation was started.

- Branch `roadmap-0b-ramp-spike` (worktree `target/wt-0b`), base `9162421` (A2, contract 0.8).
- CLI under test: `target/release/timetravel`, built with `cargo build --release -p timetravel-cli --locked --offline` at `HEAD` = `9162421`. The later commits on the branch add only `experiments/ramp-spike/`; `git diff --stat 9162421 -- crates scripts docs/schema fixtures README.md` is empty, so the shipped code is the code of `9162421`.
- Tool commits: `1f4bfcd` (tests first), `ae37432` (generator, oracle, driver), `d809190` (Rust layer, mutation check, README, lock). The evidence files print `d80919024f4e…` as "CLI build commit": that is `HEAD` when the run started (the tool commit), not a different CLI.
- Evidence, raw: `evidence/controls.{json,md}`, `evidence/primary-q8.{json,md}`, `evidence/sensitivity.{json,md}`, `evidence/internal-num.json` (all in this folder).

## 1. Question and answer in one paragraph

A ramp is written today as exact bar-aligned steps: one `changes` entry per bar, 64 steps, then 8 more bars at the last tempo (72 bars), meters cycling over 4/4, 7/8 [2,2,3], 3/4, 5/8 [3,2], 6/8 [3,3], 12/8, at 44.1, 48 and 96 kHz. If each step's tempo is **snapped to a lattice** (the whole note is exactly `a/q` frames, so the tempo is `240·sr·q/a`), then on the primary lattice (q = 8) **all 12 maps × 13 per-bar scans (the 12 operations plus a bar-start `resolve`) × 72 bars, and 5 whole-map requests per map, were answered by the shipped CLI exactly as the independent oracle says: 11,292 requests, 0 refusals, 0 oracle mismatches, 0 input-limit failures**, with at least 94.0 bits (a factor of 2.0 × 10^28) of margin below 2^127 − 1. The same lattice at q = 1, 2, 4, 16 and 32 passes at every rate, and q = 64 passes at 44.1 and 48 kHz. Tempos that are **not** snapped to a lattice fail early: the controls reproduce the documented reach (a start that sums 30 distinct integer tempos, or 18 distinct one-decimal tempos, is refused). So the exactness of a bar-aligned ramp is a property of the tempo sequence (a constant whole-note denominator), not of the number of steps: on the wire this was shown for 64 steps in 72 bars (the repeated-tempo control for 72 bars); beyond that only the internal `Num` layer was run, to 1,024 steps, and that is not a wire result.

The recommendation (section 8): **Part 1 go, provisional, for bar-aligned stepped ramps on lattice-snapped tempos only**. Part 2 stays a separate later gate.

## 2. Method

| Piece | What it is |
|---|---|
| Lattice | whole note = `a/q` frames, tempo (quarter-note BPM) = `240·sr·q/a`; step `i` target `T_i = T_start + (T_end − T_start)·i/63`, `a_i = round(240·sr·q/T_i)` with a half going up; the tempo used is the exact ratio of that lattice value. The Rust layer recomputes all 84 (case, rate, q) sums of `a_i` in integers and they equal the Python values (`tools/crosscheck.py`: 84 maps, 0 different). |
| Tempo string | reduce first; denominator 1 and below 10^6 → integer; otherwise the reduced `n/d`. The written limits (12 digits over 7 for a ratio, 6 whole digits for a decimal) are judged on the string sent. A self-test parses every string back with `Fraction` and requires exact equality. |
| Cases | R1 90→150, R2 150→90, R3 60→180, R4 180→60 BPM; 64 steps (one per bar) + 8 bars; rates 44,100 / 48,000 / 96,000; primary q = 8, sensitivity q ∈ {1, 2, 4, 16, 32, 64}. |
| Controls | one 4/4 bar per segment at 48 kHz, 72 bars: distinct integer tempos 100, 101, …; distinct one-decimal tempos 100.0, 100.1, …; two alternating tempos (a repeated-values baseline of the same length). |
| Operations | `grid`, `resolve`, `locate`, `offset`, `window`, `count`, `phase`, `unphase`, `coincidence`, `pulses`, `pulse-count`, `reexpress` (to 22,050, 44,100, 96,000 Hz), plus a bar-start `resolve` used only for the batched cross-check. Units of `offset`, `phase`, `unphase`, `pulses` rotate over bars, whole-notes, frames, seconds and spans; `coincidence` rotates over bars, whole-notes, frames and spans; `window`, `count`, `pulses`, `pulse-count` alternate `time` and `nearest-frame`; instants alternate coordinate, frame and seconds forms. Requests are built with fixed seeds at run time; no fixture bytes are committed. |
| Oracle | `tools/oracle.py`, a Python `Fraction` model that reads only the request text and shares no code with the engine. Its expected values come before the code: 26 known-answer tests (the scheduling experiment's Scenario A and B literals, 17 worked fixtures of 0.7 over a map, the `grid` worked fixture, the 0.8 pulse fixtures, the four-coprime-tempo remainder corner, and the documented distinct-tempo reach) failed first (no module) and pass now. |
| Scan | for every map and operation, one request per bar, bar 1 to bar 72, **in order** (sequential within a scan; scans of different operations of one map run in parallel). The first refusal and any later success are recorded. |
| Comparison | every output field against the oracle with `==` on integers and text, exact; a refusal is accepted only when the oracle's exact would-be value shows a component above 2^127 − 1 (or, for `pulses`, more than 10,000 pulses). |
| Bound, direct | the largest integer in every accepted output (and the oracle's for refusals) is compared with 2^127 − 1 = 170141183460469231731687303715884105727; margins are reported in bits and as a ratio. |

### Failure classes (reported apart everywhere)

- **(a) input-limit failures**: a tempo string fails the written limits. Counted before any wire call, never as an engine refusal. One probe request per such map shows the shipped CLI refuses the same string, for the same rule, at the same field.
- **(b) exact-output refusals**: the engine refuses (`unrepresentable-value`; or the `pulses` limit), and the oracle's exact magnitude proves it.
- **(c) oracle mismatches**: a differing field; a refusal the oracle does not justify; a success the oracle says must be refused; an accepted output above 2^127 − 1. A diagnostic note (“explained”) may be attached; an explained mismatch is still a mismatch and is counted.

## 3. Results

### 3.1 Primary lattice, q = 8, R1 to R4 × 3 rates (12 maps; 941 requests each; run of 39.8 s, not partial)

| Case | Rates | (a) input-limit steps | requests ok | (b) exact-output refusals | (c) oracle mismatches | later success after a first refusal |
|---|---|---|---|---|---|---|
| R1 90→150 | 44.1k, 48k, 96k | 0, 0, 0 | 941 each | 0 | 0 | n/a (no refusal) |
| R2 150→90 | 44.1k, 48k, 96k | 0, 0, 0 | 941 each | 0 | 0 | n/a |
| R3 60→180 | 44.1k, 48k, 96k | 0, 0, 0 | 941 each | 0 | 0 | n/a |
| R4 180→60 | 44.1k, 48k, 96k | 0, 0, 0 | 941 each | 0 | 0 | n/a |
| **Total** | | **0** | **11,292** | **0** | **0** | |

Every scan string is `o` for all 72 bars in every operation. The batched `resolve` of all 72 bar starts agrees with the 72 one-per-bar results in all 12 maps (`agrees_with_per_bar`: true). The five whole-map requests per map (grid of all 72 bars, `window`, `count`, `pulses`, `pulse-count` over the whole range) are all accepted and equal the oracle.

Smallest margin to 2^127 − 1 per operation over these 12 maps (accepted outputs; the largest component of any accepted output has at most 10 digits):

| Operation | min margin (bits) | min margin (ratio) | Where |
|---|---|---|---|
| grid | 95.9 | 7.3 × 10^28 | R3 / 96 kHz |
| resolve | 94.0 | 2.0 × 10^28 | R3 / 96 kHz |
| locate | 94.0 | 2.0 × 10^28 | R1 / 96 kHz |
| offset | 96.0 | 7.8 × 10^28 | R3 / 96 kHz |
| window | 95.9 | 7.3 × 10^28 | R3 / 96 kHz |
| count | 103.2 | 1.2 × 10^31 | R4 / 96 kHz |
| phase | 101.4 | 3.4 × 10^30 | R1 / 96 kHz |
| unphase | 96.0 | 7.8 × 10^28 | R3 / 96 kHz |
| coincidence | 97.5 | 2.2 × 10^29 | R1 / 96 kHz |
| pulses | 94.7 | 3.2 × 10^28 | R3 / 96 kHz |
| pulse-count | 103.2 | 1.2 × 10^31 | R4 / 96 kHz |
| reexpress | 94.0 | 2.0 × 10^28 | R1 / 96 kHz |

The margin is the same order for every case because every bar length is `a_i/q` times the meter, so a bar start has a denominator dividing `q·lcm(meter denominators)`, however many different tempos are summed.

### 3.2 Lattice sensitivity: q ∈ {1, 2, 4, 16, 32, 64} (72 maps; 237.6 s, not partial)

| q | rates | (a) input-limit steps | requests ok | (b) | (c) |
|---|---|---|---|---|---|
| 1, 2, 4, 16, 32 | all three | 0 | 941 per map (60 maps) | 0 | 0 |
| 64 | 44.1k, 48k | 0 | 941 per map (8 maps) | 0 | 0 |
| 64 | 96k, R1 | **17 of 64 steps** (first step 4, `tempo-denominator-digits`, `1474560000/15879877`) | 0 requests sent | 0 | 0 |
| 64 | 96k, R2 | **17 of 64** (first step 7, `1474560000/10219723`) | 0 sent | 0 | 0 |
| 64 | 96k, R3 | **11 of 64** (first step 4, `1474560000/22438957`) | 0 sent | 0 | 0 |
| 64 | 96k, R4 | **11 of 64** (first step 19, `1474560000/10119529`) | 0 sent | 0 | 0 |

Totals: 63,988 requests ok, 56 input-limit steps in 4 maps, 0 exact-output refusals, 0 mismatches. For the four failing maps the probe request shows the shipped CLI refusing the same string: `limit-exceeded`, limit `tempo-denominator-digits`, at `changes[i].tempo.value` for the same step, so the failure is the **written input limit** (an 8-digit denominator), **not** an engine refusal and not a 2^127 − 1 problem. Smallest margins over the sensitivity runs are 91.9 bits (resolve, q = 64, 48 kHz) to 103.2 bits (count). q only has to be small enough to keep the reduced denominator within 7 digits.

At q = 8 the longest tempo text has 9 digits over 7: the 7-digit denominator limit is the binding constraint of the whole design (at 96 kHz and q = 8 the slowest tempo that fits is 18.4 BPM), not the exact bound. The lattice approximates the line within 9.4 × 10^-7 relative at q = 8 (7.6 × 10^-6 at q = 1, 1.3 × 10^-7 at q = 64).

### 3.3 Controls (48 kHz, 4/4, one bar per segment, 72 bars; 10.6 s)

| Control | (a) | requests ok | (b) exact-output refusals | (c) oracle mismatches | First refusal (bar of the request) |
|---|---|---|---|---|---|
| distinct integers 100, 101, … | 0 | 469 | 470 | 2 (both explained, see 3.4) | `resolve` of a bar start: bar 31 (a start summing **30** distinct tempos); other operations bar 30 to 31 |
| distinct one-decimal 100.0, 100.1, … | 0 | 334 | 605 | 2 (both explained, see 3.4) | `resolve` of a bar start: bar 19 (a start summing **18** distinct tempos); others bar 18 to 19 |
| two alternating tempos (repeated values), same length | 0 | 941 | 0 | 0 | none in 72 bars; smallest margin 103.0 bits |

- The documented reach is **reproduced exactly** and, in addition, matches the oracle on every request: a start summing 30 distinct integer tempos is refused (the 31st bar), one summing 18 distinct one-decimal tempos is refused (the 19th bar); the repeated-tempo baseline of the same length is never refused. The refusal follows the number of **distinct** tempo values, not the map length.
- Every (b) refusal is justified by the oracle with its exact magnitude (first refusals: 39 digits for the integers, 40 to 42 digits for the one-decimals, 0.05 to 12.0 bits above 2^127 − 1 across the operations).
- `count` and `pulse-count` are never refused (their outputs are small whole numbers); other operations are refused from about the same bar.
- Ordered-scan finding: refusal is **not monotone per bar** when the request content changes with the bar. In the integer control, `phase` and `reexpress` each have one success after the first refusal (bar 32 for `phase`, bar 31 for `reexpress`): the unit and instant forms rotate with the bar number, and that bar's output components happen to fit. The oracle predicts these successes too (no mismatch). It is not a sign of an engine inconsistency.
- The batched `resolve` of all 72 starts is refused at `points[30]` (integers) and `points[18]` (one-decimals), the 31st and 19th bars, equal to the first one-per-bar refusal in both controls. An all-or-nothing request names the first failing point, as the contract says.

### 3.4 Finding G1 (class (c), explained): `grid` refuses earlier than the oracle's component-wise model

In both distinct-tempo controls the `grid` request of one bar was refused at two bars (integers 28 and 29; one-decimals 16 and 17) where the oracle's reduced components all fit (largest 36 to 38 digits, below 2^127 − 1). Counted as 4 class (c) mismatches (2 per control), kept visible. The likely cause (an inference from the exact values; the engine source was not read for it): the start of the next bar **taken as one reduced fraction** is above 2^127 − 1 (a 39-digit numerator at bar 28 for integers, at bar 16 for one-decimals), although the reported whole frame, remainder and elapsed seconds each fit. The `Num` table (section 6) shows the same thresholds (first wide start after 28 and after 16 bars). The other eleven operations did not show it. This is a divergence between the engine's `grid` and the contract text ("a wide intermediate alone never refuses; each reduced output is judged"); it is a finding, not decided here. It does not occur on the primary lattice (0 mismatches there), because every start there has a small denominator.

**G1 record (owner request, 2026-12-10).** Status: **open, recorded, not fixed**; the engine is unchanged in this spike and G1 is not part of the ramp decision. The reproducer is `experiments/ramp-spike/tools/g1_repro.py` (exit 0 when G1 reproduces; run on the binary built from `d809190`, shipped crates equal to `9162421`).

- **Smallest reproducible request found** (searched over the distinct-integer family at 48 kHz, 4/4, one bar per segment: 27 segments with bar 27 answers; 28 segments with bar 28 is the first refusal): a `grid` of `startBar` 28, `barCount` 1, `divisions` `[]`, with `tempo` `100` quarter, 4/4, `beatGrouping` `[1,1,1,1]`, `sampleRate` 48000, and `changes` at bars 2 to 28 giving tempos 101, 102, ..., 127 (same meter and grouping), contract version 0.8. The reproducer builds it (about 5 KB of JSON) so that no fixture is committed.
- **Contract expectation.** `docs/wire-reference.md` ("Magnitude"): "a required exact result above [2^127 − 1] is `unrepresentable-value` ... a wide intermediate alone never refuses a point whose reduced outputs fit", and the 0.5 to 0.7 operation rules: "the bound applies to required reduced outputs only". The outputs `grid` writes for this request are, per bar and beat span, a whole frame and a remainder, each reduced. They are: bar 28 starts at frame 2,765,756 with remainder 736955995334871418457563582996/875243072585663999189799976149 and ends at frame 2,856,465 with remainder 55957959286345118178949176066085/111155870218379327897104596970923. Every component is below 2^127 − 1 (largest 33 digits), and `resolve` answers exactly those two starts (bar 28 and bar 29) with `resolve-result`. So the expectation is a `grid-result`.
- **Actual `grid` refusal** (exit code 2): `{"kind":"error","version":"0.8","code":"unrepresentable-value","rule":"exact-value-bound","limit":{"name":"exact-integer-magnitude","value":"170141183460469231731687303715884105727"},"message":"A required exact value is too large to represent."}`. The refusal names no `field`.
- **What the exact values show.** The independent Fraction oracle gives the start of bar 29 as one fraction with a 39-digit numerator (above the bound) and a 33-digit denominator, while its whole frame (2,856,465) and its remainder both fit. So the refusal is consistent with `grid` judging the end of the last bar as one fraction rather than as the frame and remainder it writes. That is an inference from the numbers; the engine source was not changed or read for this record.
- **Documentation note.** `docs/wire-reference.md` ("Magnitude") also says "No grid request within the documented limits reaches [the bound]", and that paragraph treats `grid` as refused "the same way" as `resolve` for the distinct-tempo case, without saying at which bar. In this family `resolve` of a bar start is first refused at bar 31, and `grid` of one bar is refused from bar 28, two bars earlier. The same two-bar gap appears for one-decimal tempos (`grid` from bar 16 or 17, `resolve` from bar 19). Whether the documented rule or the `grid` behaviour should change is a contract decision for a later stage, not for this spike.

## 4. First-refusal findings and bit margins

- **Primary lattice, q ≤ 32 (all rates) and q = 64 at 44.1/48 kHz: no refusal in any operation, any bar.** There is no first refusal to name.
- **q = 64 at 96 kHz: the first failure is an input-limit failure** (class (a)), at the first step whose reduced tempo has an 8-digit denominator, before any engine arithmetic (step 4 for R1 and R3, step 7 for R2, step 19 for R4). The cause is the written 7-digit denominator limit.
- **Controls: the first refusal is a class (b) exact-output refusal** whose cause is the sum of different tempo denominators (about 12 digits more per distinct tempo) passing 2^127 − 1, shown by the oracle's magnitude.
- Smallest margins to 2^127 − 1: 94.0 bits (2.0 × 10^28) at the primary lattice; 91.9 bits across all lattices that can be sent; 0.05 bits above (refused) at the first control refusals.

## 5. Direct bound check

Every accepted output of every run was scanned for its largest integer: none was above 2^127 − 1 (a success above the bound would have been a class (c) mismatch; there is none). For refusals, the oracle's exact value is above the bound in every case that the engine refused, and no engine refusal was unjustified except the four explained `grid` cases of 3.4.

## 6. Internal arithmetic, separately (`Num`, no wire bound, up to 1,024 steps)

This is not a wire result. `Num` (stable tier) accumulates the bar starts exactly with no wire bound; the hidden tier (`to_split_time` and `seconds`) reproduces how the engine forms a position (a whole frame, a remainder and elapsed seconds, each reduced). For 1,024 steps (the 64 lattice tempos repeating, meters cycling), 84 ramp maps (4 cases × 3 rates × 7 lattices): the start of every bar stays a **small** value; **0 of 84 take the wide path**, and the largest component at step 1,024 has at most 12 digits. The controls: distinct integers take the wide path from the start of bar 29 (28 bars summed), as one fraction, and a position is refused from the start of bar 31; distinct one-decimals from bar 17 and bar 19; the repeated-tempo control never. The self-test (`--check-only`, 14 checks) reproduces the engine's own pinned thresholds with `Num`: four coprime 12-digit tempos answer bar 4 and refuse bar 5; 17 summed one-decimal tempos answer and 18 refuse; 29 summed integers answer and 30 refuse. So the engine's wire refusals above come from the same exact values, not from the arithmetic being unable to compute them. Beyond the lattice the exact arithmetic is not the limit: the wide path computes distinct-tempo starts of 878 digits without refusal; only the **output bound** refuses.

## 7. Timings (informational, not gates)

Release build, headless, single machine (Apple, 10 cores, macOS), 3,000 calls after 300 warm-ups, three runs. Commit the binary was built from: `d80919024f4e7297af274a6fac9f0d13b59e0b78` (shipped crates equal `9162421`). Map R1, 48 kHz, q = 8, 72 bars, 63 changes. p50 / p95 in ms, run 1 / run 2 / run 3:

| Case | p50 | p95 |
|---|---|---|
| typed `resolve`, 72 bar starts | 0.186 / 0.185 / 0.181 | 0.202 / 0.200 / 0.203 |
| typed `window`, one bar, divisions [2,3] | 0.143 / 0.141 / 0.138 | 0.160 / 0.153 / 0.155 |
| typed `count`, whole map | 0.209 / 0.210 / 0.205 | 0.227 / 0.241 / 0.224 |
| typed `pulses`, one bar, 3/8 whole note | 0.101 / 0.101 / 0.099 | 0.107 / 0.115 / 0.106 |
| typed `pulse-count`, whole map | 0.097 / 0.097 / 0.094 | 0.103 / 0.103 / 0.105 |
| `answer_any_encoded`, one bar, each of the 12 operations | 0.38 to 0.46 | 0.42 to 0.55 |

The encoded entry decodes the roughly 10 KB request (63 changes) each call, which is most of its 0.4 ms; the typed entries do not. The largest single call in 9,000 was 2.4 ms (reexpress, run 1), one outlier. The timings are headless single-machine figures; none is a gate, and none is compared with the 0.5 ms reference of the scheduling experiment as a verdict.

## 8. Go decision

### Part 1: shipped 0.8 on the wire (decided by this spike) — recommendation: **GO, provisional**

**Owner decision (2026-12-10): accepted as a provisional go for the tested bar-aligned ramps only.** Part 2 stays a separate gate after 0.11. G1 is recorded in section 3.4 and left open; the engine and any ramp implementation are outside this spike.

Part 1 requires, for every case, rate and operation at the primary lattice: no refusal on the map; outputs equal to the oracle; every tempo string within the written input limits; a positive margin to 2^127 − 1. **All four hold** (sections 3.1, 4): 11,292 requests, 0 refusals, 0 mismatches, 0 input-limit failures, minimum margin 94.0 bits. A pass is **provisional evidence for bar-aligned ramps only**.

Conditions to carry with the go: (1) tempos must be **snapped to a lattice** (a constant whole-note denominator); a ramp of arbitrary exact tempos reproduces the 18/30-tempo refusal reach (section 3.3) and cannot be requested past it; (2) q must keep the reduced tempo denominator within 7 digits (q = 64 at 96 kHz does not), and the written 7-digit denominator limit, not 2^127 − 1, is the binding constraint of a ramp on the wire; (3) the ramp is an approximation of the line (within 9.4 × 10^-7 relative at q = 8) and is the same on every surface; (4) finding G1 (grid refuses earlier on distinct tempos) is open and does not affect the lattice; (5) the evidence is one map family on one machine, with `locate` unquantized and divisions 2 and 3 only.

### Part 2: confirmation (separate gate, not decided here)

The items below cannot be exercised on shipped 0.8 and need a re-run after the map-semantics stage (0.11) exists. That confirmation is required before the ramp stage.

| Item | What the re-run will check |
|---|---|
| Span-boundary changes (a change not at a bar start) | the same lattice, tempos changing inside a bar: bar-start sums keep a small denominator, every operation stays equal to the oracle, the first refusal if any and its bar, margin to 2^127 − 1 |
| More than 256 steps | a ramp of 257 to 1,024 steps (section 6 shows `Num` is exact there): the wire still answers, or where the first refusal or limit falls, and its class |
| `unavailableSpans` limits | the 10,000-entry cap with a map of this size, and runs of unavailable divisions across steps; this spike used only available divisions (2 and 3), so it did not exercise them |
| The `bars` measure inside a bar | `bars`-unit offsets, phases and pulses that start and end inside a bar over a ramp: exactness of bar space across steps |
| Other (from this spike) | quantized `locate` (this spike used `divisions` empty); finding G1 on the new bar layout; re-measurement of timings on the new semantics |

## 9. Deviations from the plan, and limits of this evidence

1. **Step 8 substrate-review addendum not written**, on the owner's instruction: the report is a recommendation only.
2. **Mutation check as in-memory mutations, committed** (`tools/mutation_check.py`) instead of a throwaway copy under `target/`: no mutated copy exists on disk, nothing to discard. Result: 3 of 3 mutations detected (an oracle fraction altered by 1/10^6 frame at bar 10 gives 62 class (c) mismatches from bar 11, first at `points[0].elapsedSeconds.denominator`; a tempo string for a different tempo stops the run at parse-back; unreduced strings scaled by 10^7 fail the written limits, 64 of 64 steps, and the engine refuses the first with `limit-exceeded` / `tempo-denominator-digits` at `tempo.value`).
3. **Timings use `answer_any_encoded` for the 12 operations** (request files written by `run.py --dump-requests`) plus typed `resolve`, `window`, `count`, `pulses`, `pulse-count`; the plan named "the shipped entry points as the scheduling experiment does". Both are shipped engine entry points; no new dependency.
4. **Grid and `locate` coverage:** `locate` is unquantized; divisions are 2 and 3 (always available). The oracle raises `Unsupported` for anything else (the one 0.7 fixture with division 40,000 is skipped in the oracle tests for that reason).
5. **The experiment's `Cargo.lock`** was edited by hand (not by `cargo update`) to the exact package versions of the repository's `Cargo.lock`, because the repository's `serde 1.0.229` family is marked yanked in the index and cannot be selected by an offline `cargo update --precise`. Verified: every package in it is in the repository lock; `--locked` builds and clippy pass.
6. **Sample-size note:** the scan requests are one point per request, so a refusal localizes to a bar; multi-item requests are covered by the batched `resolve` and the whole-map requests only.
7. **Not run:** `scripts/check.sh`, `check-recorded.sh` (Step 9 belongs to the orchestrator).
8. Evidence is from one machine and one CLI build; the claims are "no counterexample on 12 + 72 ramp maps and 3 controls", not a proof for all tempos.

## 10. Targeted checks run

- `python3 -m unittest discover -s experiments/ramp-spike/tools -p 'test_*.py'`: 26 tests, OK (written first, failed first with `ModuleNotFoundError`).
- `cargo fmt`, `cargo clippy --all-targets --offline --locked -- -D warnings` in `experiments/ramp-spike`: clean.
- `cargo run --release --offline --locked -- --check-only`: 14 PASS.
- `tools/crosscheck.py` on the Rust lattice: 84 maps, 0 different.
- `tools/mutation_check.py`: 3 of 3 detected.
- `git diff --stat 9162421 -- crates scripts docs/schema fixtures README.md`: empty.
