# fixtures/compat: what U1 returned, observed before U2 changed anything

These files record what the **unchanged U1 build** (the verified `main` at
`17bf5b0`) answered. U2 must return the same answers (BR6.4, BR6.5, NFR10.5). They
were written by one run of `cargo run -p timetravel-measure --bin compat_observe`
on that build, before any edit to the engine or contract crates. The program
refuses to run on any other engine or contract code, and a second run writes
byte-identical files (the generator has a fixed seed and no dependency).

| File | Holds |
|------|-------|
| `groups.json` | The four groups: one bar with divisions {5, 6} and two bars with divisions {2, 3, 4, 5, 6}, each with `frameRounding` omitted and with `nearest`. `nearest` adds `nearestFrame` to the result, so the two are separate cases with separate answers. For each group: its fixture, the fixture's digest, the canonical request, the observed answer text (exactly `encode_outcome(answer_encoded(request))`) and its SHA-256 digest. |
| `variants.json` | The generator's identity (program, version, algorithm, seed, command), the observed commit, the totals, and for every kind of variant in every group the number of requests and the observed outcome classes, including the refused ones (with the first request seen for each class). |
| `frozen-fixtures.sha256` | The digests of the four success fixtures in `fixtures/grid`, in `sha256sum` format (`shasum -a 256 -c fixtures/compat/frozen-fixtures.sha256`). Any edit to a fixture changes its digest; the compatibility check fails on it. |

The expected answers are the four success fixtures themselves: the observation
checks that the U1 build returned exactly each fixture's expected outcome before
it records anything.

## What the generator varies

Every group has seeded variants of its request. Nothing but the spelling changes
in the equivalent kinds (`intent: equivalent` in `variants.json`):

* **tempo spelling**: every spelling of 120 within the limits of 6 whole and 6
  decimal digits, exhaustively: whole part zero-padded to 3, 4, 5 or 6 digits,
  then no decimal point or a point followed by 1 to 6 zeros (28 spellings);
* **the dot**: `dotted` omitted and written `false`;
* **division order and repeats**: for every list length from the size of the set
  up to **64** entries, four patterns (cycled, reverse cycled, in blocks, seeded
  shuffle), each holding every member of the set at least once;
* **member order and layout**: the members of the request, of `tempo` and of
  `meter` in a seeded order; compact, spaced and multi-line layouts;
* **white space around the document**;
* **combined**: 1,000 seeded requests that combine all of the above;
* the canonical request as written in the fixture and with every field explicit.

The other kinds (`intent: different`) break a rule or change a value, and the
observation records whatever U1 did: 65 or more division entries, tempo with
7 whole or 7 decimal digits, tempo reading as another value or malformed, a dot
set to `true`, another note, meter, grouping, sample rate, start bar, bar count
or division set, other `frameRounding` and version values, missing, unknown and
repeated members, and document-level faults. They show that refusals stay
refusals, and with the same code, field, rule and limit name.

Exhaustive enumeration of division sequences up to 64 entries is not practical
(2^64 for two divisions alone), so the generator samples order and repetition
systematically (every length, four patterns) and by seed.

## Why every accepted variant reduces to one of the two cases (BR6.4)

U1 answered a request with a result only in two cases and refused everything else
with `not-yet-supported` or a more specific error. Before it decides, it applies
the same rules to every request:

1. The decoder reads members **by name**, so the order of members and the layout
   (white space, line breaks) cannot matter, and an absent `dotted` is read as
   `false`, the same as `false` written out.
2. The narrow limits count the tempo digits and the division entries **as
   supplied** (6 whole digits, 6 decimal digits, 64 entries). A tempo within the
   limits is read as 120 when its whole digits, with leading zeros removed, are
   `120` and every decimal digit is `0`: `120`, `0120`, `000120`, `120.0` and
   `120.000000` are one tempo. More than 64 entries is `limit-exceeded`, even
   when the entries reduce to {5, 6} (the 65-entry regression).
3. The divisions are compared as a **set** (sorted, repeats removed), so any
   order and any number of repeats up to 64 entries give the same case.
4. Every other field is compared with its one accepted value (`quarter`, 4/4,
   grouping 1+1+1+1, 48,000, start bar 1) and `frameRounding` is absent or
   `nearest`.

None of these spellings appears in the result: the result carries the numbers
the engine computed (`startBar`, `barCount`, frames, fractions) and no echo of
the tempo text, the order of the divisions or the layout of the request. So each
accepted variant reduces to the canonical request of its group and gets the
group's answer, and the observation confirms it: every grid result of every
variant is byte-identical to its group's answer (`gridResultsDifferentFromTheirGroupAnswer: 0`
in `variants.json`).

The two U1 limit regressions (`fixtures/raw/limit-regression-tempo-0000000120.json`
and `limit-regression-65-divisions.json`) and the three nesting-depth fixtures
stay as raw-input cases outside the viewer's recorded-response lookup.

## Later records

The frozen records of the later builds sit beside these files and are never rewritten: `outcomes-0-1.tsv`,
`outcomes-0-2.tsv` with `generated-0-2.jsonl`, `outcomes-0-3.tsv` with `generated-0-3.jsonl`, and
`outcomes-0-4.tsv` (521 cases: 73 operation fixtures, 39 raw cases, 400 generated requests) with
`generated-0-4.jsonl`, captured once from the unchanged 0.4 source tree (commit `448c679`) for contract
0.5. Each line is a label, a result kind, the byte length and the SHA-256 of the answer, and for an error
the whole text. The digests of the 0.4 pair are pinned in `crates/timetravel-engine/tests/compat_0_5.rs`;
`replay_0_5.rs` replays the record naming 0.5. Six lines whose answer lists the supported versions are
compared with their expected updated text and not rewritten.

## Later use

U2's compatibility test regenerates the variants and compares U2's answer for
each with the observation here (rounding omitted and `nearest` as separate
groups), and fails with the first differing request. U2 supersedes three raw U1
fixtures on purpose (BR6.1, BR6.5): `not-yet-supported-tempo-121`,
`not-yet-supported-frame-rounding-floor` and `large-integer-sample-rate`. Their
observed U1 outcomes remain readable in the commit history of `fixtures/raw`.
