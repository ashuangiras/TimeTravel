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

### The frozen 0.5 baseline (for contract 0.6)

`outcomes-0-5.tsv` (339 cases) with `generated-0-5.jsonl` (246 requests) record what the **unchanged 0.5 build**
(source commit `a040fae`) answered, captured once by `crates/timetravel-engine/tests/compat_0_6.rs` before any
0.6 source edit. The capture refuses to run unless the four `src` folders (contract, engine, CLI, bridge) are
exactly the trees recorded in the test and in the file's header, and refuses to overwrite a file; the SHA-256
of both files is pinned in the test. The file has the same columns as `outcomes-0-4.tsv` (label, result kind,
byte length and SHA-256 of the answer, and for an error the whole text) with one more, the SHA-256 of the
request's bytes for a fixture of contract 0.5 (`-` for the others). It holds:

* **93 fixtures of contract 0.5** (13 grid, 41 operation examples, 39 raw cases), labelled `c05/…`. The request
  digest detects a later change of a live fixture file; the one fixture that was changed, E2 below, is replayed
  from its original bytes instead.
* **200 seeded ratio-tempo requests**, 20 for each of the ten operations (SplitMix64, seed `0x6202612080001`;
  their texts are the first 200 lines of `generated-0-5.jsonl`).
* **46 probes that name 0.5**: a zero or negative `bar` or `startBar`, a signed `frame`, `seconds` or window
  bound, and nonnegative inputs whose derived target lies before bar 1 (an `offset` or `unphase`). They are the
  refusals the 0.6 gate must keep giving to a request that names 0.5 (the last 46 lines of the jsonl).

### The replays of contract 0.6, and their three exception classes

`crates/timetravel-engine/tests/replay_0_6.rs` sends every request of the 0.4 record and of the 0.5 baseline again
naming `"0.6"` and requires the recorded answer with only the version changed (an error by exact text, a result
by byte length and SHA-256). Every line is replayed except the ones in these classes, which are kept apart and
each compared exactly, never skipped:

* **E1, supported-version list changes.** The six recorded unsupported-version answers (`outcomes-0-1` line 855,
  `outcomes-0-2` line 43, three lines of `outcomes-0-3` and one of `outcomes-0-4`) gain `0.6` in the list and the
  message sentence. Each is compared with the recorded text with two substrings replaced, each once. The 0.5
  baseline holds no such line apart from E2.
* **E2, a probe that named 0.6 and is now valid.** `c05/raw/tempo-ratio-at-0-6` named 0.6 and the 0.5 build
  refused it as an unsupported version. The live fixture `fixtures/contract-0.5/raw/tempo-ratio-at-0-6.json` now
  names 0.7 (its request differs only in that string) and expects the six-version unsupported-version error (since contract 0.7 it names 0.8 and expects the seven-version error, class A below). The
  record holds the SHA-256 of the original request, the test carries the original request as a literal, and it
  asserts separately that the 0.6 build answers those exact bytes with
  `fixtures/contract-0.6/grid/tempo-ratio-original-probe-at-0-6.json`, a result derived by the independent model.
  It is a result change, never mixed with E1.
* **E3, refusals of the position domain.** A recorded refusal that depended on the position domain has another
  answer at 0.6: a bar or `startBar` below 1 (`positive-whole-number`), a signed frame or seconds (`decimal-text`),
  or a target before bar 1 reached from nonnegative inputs (`before-origin`, such as `raw/offset-before-origin` and
  `raw/unphase-before-origin`). The set is found by scanning every recorded answer of the five records; today it
  is 54 lines (1 of the 0.1 record, 1 of 0.2, 4 of 0.3, 3 of 0.4 and 45 of the 0.5 baseline). Each is still
  replayed as written at its own version (the same refusal), is left out of the version rewrite, and has an
  explicit expected 0.6 answer in `fixtures/contract-0.6/e3-expected.tsv` (`record:label`, kind, byte length,
  SHA-256 and, for an error, the text), derived by the model. The replay asserts that the set it finds equals that
  file's keys.

## The frozen 0.6 baseline (for contract 0.7)

`outcomes-0-6.tsv` (329 cases) with `generated-0-6.jsonl` (230 requests) record what the **unchanged 0.6 build**
(source commit `bc36cfe`) answered, captured once by `crates/timetravel-engine/tests/compat_0_7.rs` before any 0.7
source edit. The capture refuses to run unless the four `src` folders (contract, engine, CLI, bridge) are exactly
the trees recorded in the test and in the file's header, and refuses to overwrite a file; the SHA-256 of both files
is pinned in the test. The file has the same columns and the same format as `outcomes-0-5.tsv` (label, result
kind, byte length and SHA-256 of the answer, the SHA-256 of the request's bytes for a fixture or `-` for a
generated request or probe, and for an error the whole text), under a header of `#` lines. It holds:

* **95 fixtures of contract 0.6** (7 grid, 56 operation examples, 32 raw cases), labelled `c06/…`, and **4 live
  fixtures** that name a version above 0.6 or a malformed version (`live/contract-0.5/raw/tempo-ratio-at-0-6`,
  `live/raw/unsupported-version-0-9`, `live/raw/version-99`, `live/raw/version-99-0`). The request digest detects
  a later change of a live fixture file; the fixtures that were changed (class A below) are replayed from their
  original bytes instead.
* **200 seeded 0.6 requests**, 20 for each of the ten operations (signed positions, ratio tempos; SplitMix64, seed
  `0x7202612090001`; their texts are the first 200 lines of `generated-0-6.jsonl`).
* **30 probes that name 0.6 and carry `changes`**: for each of the ten operations an empty list, one valid entry
  and one malformed entry, labelled `c06/changes/<operation>-<empty|valid|malformed>` (lines 201 to 230 of the
  jsonl). Every recorded answer is the 0.6 `unknown-field` refusal at `changes`.

### The replays of contract 0.7: two checks and five classes

The compatibility replay of 0.7 is **two checks, never one**, over every recorded request of the five frozen
records (0.1 to 0.5) and of the 0.6 baseline:

1. **The original-version check (as written).** Each request is sent unchanged to the 0.7 build and must return
   exactly what the record holds, an error by exact text and a result by byte length and SHA-256. This runs in
   `compat_0_2.rs` to `compat_0_7.rs`. Only classes L and A below differ, and every captured 0.6 request that
   carries `changes` still returns the exact 0.6 `unknown-field` error at `changes`, as recorded.
2. **The rewritten-version check.** Each request that names its own version exactly once is sent again naming
   `"0.7"`; the answer, with `"version":"0.7"` written back to the original version, must equal the record. This is
   `crates/timetravel-engine/tests/replay_0_7.rs`. It covers 16 requests of the 0.1 record, 414 of the 0.2
   record, 421 of the 0.3 record, 505 of the 0.4 record, 289 of the 0.5 baseline and 294 of the 0.6 baseline:
   **1,939 in all, of which 851 come from the 0.1 to 0.3 records** (the 821 matrix requests of the 0.1 record are
   replayed at 0.7 by the cross-surface matrix, `crates/timetravel-cli/tests/matrix.rs`, and are not in these
   counts).

The lines that cannot equal their record are in **five classes**. They are found by scanning every record, counted
apart and printed apart (`cargo test -p timetravel-engine --test replay_0_7 -- --nocapture`); a line is in one
class only, and each has its own explicit expected response, never skipped:

| Class | What | Count | Where the expectation lives |
|-------|------|-------|-----------------------------|
| **L**, supported-list changes | A recorded unsupported-version answer lists the supported versions, which are now seven. Checked as written only (the request names no version the rewrite can replace): two substring replacements, each once, equal a literal, and the live answer equals both | 8 lines in 5 records (`outcomes-0-1` 1, `-0-2` 1, `-0-3` 3, `-0-4` 1, `-0-6` 2) | the seven-version literals of `compat_0_2.rs` to `compat_0_5.rs`, `compat_0_7.rs` and `replay_0_7.rs` (`class_l_…`), and the live files `fixtures/raw/version-99-0.json` and `unsupported-version-0-9.json` |
| **A**, version-activation probes | A recorded request that names 0.7 was an unsupported-version case at 0.6 and is a valid request at 0.7: the live fixtures `fixtures/contract-0.5/raw/tempo-ratio-at-0-6.json` and `fixtures/contract-0.6/raw/version-0-7-is-unsupported.json`, retargeted to **0.8** (asserted to differ only in that string). The original bytes are kept by the request digest in the baseline and by a literal in the test, and the replay asserts separately that they now give the committed model-derived 0.7 result; the two assertions never share an expected value | 2 | the retargeted fixtures (the 0.8 error) and `fixtures/contract-0.7/grid/tempo-ratio-original-probe-at-0-7.json` and `version-0-7-original-probe-at-0-7.json` (the 0.7 result of the original bytes), written by `fixtures/derivation/probe_results_0_7.py` |
| **G**, inherited operation-gating lines | Lines that name an operation or field their own version did not know, or that do not name a version exactly once: there is no earlier version to rewrite them to. Replayed as written only | 14 as listed (9 apart from L and A: 3 in the 0.4 record, 5 in the 0.5 baseline, 1 in the 0.6 baseline) | the constants `G_0_4` (the four of the 0.4 record: `operation-count-in-0-1-request`, `operation-phase-in-0-2-request`, `operation-window-in-0-3-request`, `version-99-0`), `G_0_5` (the five of the 0.5 baseline: `tempo-ratio-at-0-1` to `-0-4` and `-0-6`) and `G_0_6` (the five of the 0.6 baseline, among them `live/raw/version-99`) in `replay_0_7.rs`, asserted equal to the scan |
| **P**, inherited position-domain lines | The recorded refusals of 0.6's position-domain class (a bar or `startBar` below 1, a signed frame or seconds, a derived target before bar 1). Rewritten to 0.7 each equals its **0.6 expected outcome** with the version rewritten, not its record; each is also replayed as written at its own version | 54 (9 in the frozen records, 45 in the 0.5 baseline; 48 results and 6 refusals) | `fixtures/contract-0.6/e3-expected.tsv`; the set found must equal that file's keys |
| **C**, requests that carry `changes` | The 30 `c06/changes/*` probes. As written at 0.6: the exact `unknown-field` error. Rewritten to 0.7: an explicit expected response each (the empty list equals the answer to the same request without `changes`, the valid entry its map result, the malformed entry its 0.7 refusal) | 30 | `fixtures/contract-0.7/changes-probes-expected.tsv`, derived by the model; the test asserts that the set of recorded requests carrying `changes` equals these 30 labels |

The inventory behind these counts is `aidlc/spaces/default/intents/261209-tempo-meter-maps/construction/code-generation/step2-inventory.md`.
Nothing else in this folder is edited by 0.7: the two files of the 0.6 baseline were added and no earlier file changed.

## Contract 0.8 (`replay_0_8.rs`)

Same two checks, naming `"0.8"`, over all records including `outcomes-0-7.tsv` (70 cases). L: the eight lines list eight versions. A: the live probes now name `0.9`; their 0.8 results are `contract-0.8/grid/version-0-7-original-probe-at-0-8.json` and the 0.7 `tempo-ratio-original-probe-at-0-7.json` rewritten to 0.8 at run time. G, P, C as in 0.7. New: N (`pulses` requests, none recorded) and O (`raw/operation-not-in-0-4`, now naming twelve operations).

## Later use

U2's compatibility test regenerates the variants and compares U2's answer for
each with the observation here (rounding omitted and `nearest` as separate
groups), and fails with the first differing request. U2 supersedes three raw U1
fixtures on purpose (BR6.1, BR6.5): `not-yet-supported-tempo-121`,
`not-yet-supported-frame-rounding-floor` and `large-integer-sample-rate`. Their
observed U1 outcomes remain readable in the commit history of `fixtures/raw`.
