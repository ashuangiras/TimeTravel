# B3 (U2) checkpoint: pre-roll and signed positions, contract 0.6

The short summary of Bolt B3 of the Tier 2 plan, to be kept in its squash commit. The full evidence is in the AI-DLC record of the implementation intent `aidlc/spaces/default/intents/261208-pre-roll-signed-0-6/` (the contract proposal, the Code Generation plan, the unit-test instructions, the step 2 inventory, the red and green evidence, the code summary and the traceability file).

**The tested SHA is `1bff7292e5d7c5a022007ecf4635b28f3ac4e5ae`.** `check.sh` and `check-recorded.sh` were each run on it and passed. Every later commit changes documents and the intent record only (this checkpoint and the record files).

How the candidate moved: a first `check.sh` run on `6f20dca` stopped at the lint step on one `clippy::type_complexity` finding in a new test file (fixed in `ba0de6e`, a type alias); `check.sh` and `check-recorded.sh` then passed on `ba0de6e`. The advisory review of `ba0de6e` (READY, one Major and five Minor findings; see "Advisory review") led to `1bff729`: three added replay tests and three crate-comment edits. The candidate changed, so both checks were rerun and passed on `1bff729`, which is the evidence below; the results on `ba0de6e` are superseded.

## What changed

A request that names `"0.6"` may place, ask about and return positions before bar 1, beat 1. A request that names 0.1 to 0.5 is answered exactly as before.

- **Model (option B, bar 1 stays at frame 0).** Bar `b` starts at `(b - 1) x B` frames (`B` the bar length). Bars 0 to -999 exist (limit `pre-roll-bars` = 1,000 bars before bar 1; the lowest time is the start of bar -999). A time on a bar line belongs to the later bar.
- **One gate.** `ContractVersion::position_domain()` is read by the decoder and by the value checks of the decoded and the typed entries. At 0.1 to 0.5 a bar or start bar below 1 is `positive-whole-number`, a signed frame, seconds or window bound is `decimal-text`, and a target before bar 1 is `before-origin` (0.3 to 0.5), each with that request's own version.
- **Where signs are read (0.6):** `startBar`, every coordinate `bar`, and the `frame`, the numerator of `seconds` and the window bounds of `reexpress`, `locate`, `window`, `count`, `phase`, `unphase` and `coincidence`. Results carry negative `bar`, `frame`, `frames`, `nearestFrame`, `elapsedSeconds` numerators and range bounds. `remainder`, `fraction`, `span`, `divisions` and counts stay non-negative: -3,428 4/7 frames is frame -3,429 with remainder 3/7.
- **Ties** are unchanged and now tested below zero: `nearest(x) = floor(x + 1/2)`, an exact half goes to the later frame (-1/2 to 0, -3/2 to -1, 1/2 to 1), so `nearest(t + k) = nearest(t) + k`.
- **Windows** keep the 0.4 half-open rule with signed bounds; `[-96000, 0)` and `[0, 96000)` tile. The lowest first frame is `floor(-1000 B)` by exact time and `floor(-1000 B + 1/2)` by nearest frame, below it `limit-exceeded`, limit `pre-roll-bars`, at `window.firstFrame`. The order is allowed-range, then the lowest start, then the highest end.
- **`pre-roll-bars` refusals** are named at `points[i].bar` and the other coordinate bars, `startBar`, `times[i]`, `items[i].by`, `items[i].cycle`, `points[i]`, `anchor` and `window.firstFrame`. A `reexpress` frame names no bar and is judged against the 2^127 - 1 bound only. `before-origin` is never raised at 0.6.
- **Supported versions** are `0.1` to `0.6`; `LATEST_VERSION` is `"0.6"`; a ratio tempo is still read at 0.6.
- **Rust typed API: a source-breaking change, accepted by the owner.** `TypedCoordinate.bar` and `TypedGridRequest.start_bar` are `i64`; the frames of `TypedPoint`, `TypedTime`, `TypedInstant` and `TypedWindow` are `i128`; `TypedTime::Seconds` and `TypedInstant::Seconds` take a `TypedSignedFraction`; result bars are `i64`. The migration is stated in `docs/api.md` with before and after code. A typed request that names 0.1 to 0.5 with a negative value gets exactly the decoded request's error.
- Source changed: the contract (`version.rs`, `limits.rs`, `messages.rs`, `request.rs`, `result.rs`, `decode.rs`, `number.rs`, `fixtures.rs`), the engine (`api.rs`, `exact.rs`, `exact_wide.rs`, `operations.rs`, `range.rs`, `generator.rs`, `count.rs`, `window.rs`, `timing.rs`, `cycle.rs`, `coincidence.rs`), `timetravel-viewer-core` (`grid.rs`, a bar read at the boundary) and `timetravel-measure` (two typed window builders). No CLI, bridge or viewer behaviour changed; the viewer still sends decimal 0.1 requests.

## The baseline and the three exception classes

- **The shipped 0.5 baseline is frozen in the first commit `e2f7437`**, from a tree whose four `src` folders were verified against the recorded tree hashes: `fixtures/compat/outcomes-0-5.tsv` (61,942 bytes, SHA-256 `292ff1bf...e672b`) and `generated-0-5.jsonl` (87,179 bytes, `bd123ea3...a44ad`), 339 cases: the 93 fixtures of contract 0.5, 200 seeded ratio requests and 46 probes. `git diff a040fae -- fixtures/compat` shows these two files and a README edit (the README text only); the four older records and every frozen hash are untouched.
- **E1, the supported-version list.** Six recorded lines of the 0.1 to 0.4 records, two live raw fixtures and about 25 test files. Each recorded line is compared with its recorded text with two substrings replaced (each once) and with the literal six-version text. (The baseline itself holds no `version-99-0` line.)
- **E2, the probe that named 0.6.** `fixtures/contract-0.5/raw/tempo-ratio-at-0-6.json` is retargeted to 0.7. Its original bytes are a literal in `compat_0_6.rs` whose SHA-256 is the baseline's recorded request digest; the test asserts the live request differs from them in the version only and is the only live fixture whose digest differs, and asserts the 0.6 build's answer to the original bytes against `contract-0.6/grid/tempo-ratio-original-probe-at-0-6.json` (a grid result, derived by the model).
- **E3, recorded refusals of the position domain.** Found from the recorded answers: 54 lines (9 in the frozen records, 45 in the baseline), including `raw/offset-before-origin` and `raw/unphase-before-origin`, whose inputs are nonnegative and whose target was before bar 1. Each has the model's 0.6 answer in `fixtures/contract-0.6/e3-expected.tsv`: 48 results and 6 refusals (three `allowed-range`, two unchanged `decimal-text` for `+1` and `-0`, one `pre-roll-bars`). The engine's answer to each recorded request rewritten to 0.6 equals the model's. Each is also replayed as written at its own version by the compat tests (the same refusal as recorded).

## Fixtures and the data cap

`fixtures/contract-0.6/` (version-specific): 7 grid, 56 operation and 32 raw fixtures, 95 files, derived by the independent Python model (`fixtures/derivation/model_0_6.py`) before the engine ran them. The model first reproduced the 200 recorded 0.5 generated results byte for byte (length and SHA-256), so the model, not the engine, decided every expectation; the engine then agreed on the first run of all 95 fixtures and all 54 E3 lines, with no fixture or source edited to make them agree. The worked examples include the one-beat-before-origin resolve, the -3,428 4/7 case, a window across zero, the 40 BPM at 1 Hz tick at -1.5 frames (in `[-2, -1)` by time and `[-1, 0)` by nearest frame), a small window before the origin that succeeds where the whole bar would exceed the position cap, the floor at bar -999 and the first refused value of each path.

| Measure | Bytes |
|---|---|
| `fixtures/contract-0.6/` (95 files) | **156,043** |
| `e3-expected.tsv` | 7,966 |
| New derivation scripts and manifest (`model_0_6.py`, `generate_fixtures_0_6.py`, `MANIFEST-0.6.sha256`) | 66,622 |
| The frozen 0.5 baseline (commit 1) | 149,121 |
| **Test data, `check.sh` step 3c** | **2,385,457** against the owner's 2,400,000 cap (14,543 spare); 2,143,924 after commit 1 |

The data added after the baseline is 241,533 bytes, above the 150,000-byte reporting threshold; the cap holds. The estimate counted the fixtures and the model; the scripts and the manifest count too because step 3c counts the whole `fixtures/` tree. The union window `[-96000, 96000)` is stored only as a `count` fixture (its listing is the two block listings): that saved 20,727 bytes.

## Red and green

- **Red 1 (before any source edit):** `tests/preroll.rs` 20 tests, 19 failed (`0.6` was an unsupported version), 1 passed (the guard that 0.1 to 0.5 keep their refusals). **Green:** 20 of 20.
- **Red 2:** `tests/preroll_typed.rs` could not compile until the typed types were signed. **Green:** the typed and the decoded entries give the same answer for 17 cases (every operation) at 0.5 (all refused, version 0.5) and 0.6 (16 answered, one refused as allowed-range).
- Details in `red-green-evidence.md` of the intent record.

## Results

- **`bash scripts/check.sh` passed on `1bff729`**: 22 min 18 s against the 5-minute aim (missed; lint 13 s, force-wide lint 26 s, build 1 min 09 s, tests 8 min 51 s, force-wide tests 4 min 16 s, matrix 3 min 17 s, coverage 3 min 57 s; the cause of the slowness is not examined; the earlier run on `ba0de6e` took 25 min 37 s). AC power, machine kept awake, coverage artifacts cleaned before the run. Line coverage **97.89 percent** (engine, EngineApi, shared contract and decoder; 7,123 lines, 150 missed) against the 80 percent floor.
- **`bash scripts/check-recorded.sh` passed on `1bff729`**: 6 min 00 s, browser checks ran (report `target/check-recorded/report-1bff729-20261209T002713Z.txt`).
- **Cross-surface agreement.** The 95 new fixtures give the committed result or error on the library (decoded and typed, `fixtures.rs`), the real `timetravel` program, the bridge's text entry and the compiled bridge in Node (`agreement.rs`). The 821 matrix requests replay at 0.6 (operation omitted, and named `grid`) on the library, the program and the compiled bridge and equal the 0.1 baseline but the version. `MATRIX_TEST_COUNT` is 23 (21 before).
- **Replays, in three separate groups.**
  1. **0.6 rewrite replays (the version of a recorded request changed to 0.6; answer equals the record with only the version changed): 851 additional cases from the 0.1 to 0.3 records**, namely 16 grid fixtures of 0.1, 414 generated requests and examples of 0.2, and 421 of 0.3. The 0.4 record and the 0.5 baseline are rewritten the same way (listed below), apart from this count.
  2. **The 821 matrix requests**, replayed at 0.6 (operation omitted, and named `grid`) on the library, the program and the compiled bridge; reported on their own, not added to group 1.
  3. **The earlier raw cases, replayed under their original versions** by the compat tests (`compat_0_2` to `compat_0_5`, `compat_0_6`): the same refusals as recorded, with only the six E1 lines and the E2 probe differing as stated above.
  Detail of `replay_0_6.rs`: the 0.4 record rewritten to 0.6 (every line but the four that name an operation or version their own did not know and the three E3 lines) and the 0.5 baseline rewritten to 0.6 (every line but the 45 E3 lines and the five that do not name 0.5 once, E2 among them) equal their records with only the version changed; so do the 16 grid fixtures of the 0.1 record, the 414 generated requests and examples of the 0.2 record and the 421 of the 0.3 record. The other lines of the 0.1 to 0.3 records are raw cases about their own version's gating (replayed as written by the compat tests) and the 0.1 record's 821 matrix requests (replayed at 0.6 on three surfaces by the matrix).
- **Properties.** 480 seeded cases (`preroll_properties.rs`): `locate` inverts `resolve` for bars -999 to 12 on four timelines; the nearest frame translates by whole frames on both sides of zero; `count` is additive across zero and `window` lists exactly the ticks `count` counts, in order and inside the window; offset by bars and back returns to the start.
- **Gates.** Every operation's typed entry and decoded entry agree at 0.5 and 0.6 (above). The new tests also pass under the engine's `force-wide` harness.

## Measurements (reports, never gates, never subtracted from one another)

Machine: Apple M1 Pro, macOS, AC power. Built from the commit named.

- **Native grid, case a** (the decimal 0.1 request, 25,305 bytes, 500 runs after 100 warm-up), `main` build `a040fae` and candidate `ba0de6e`, alternated three times: p50 0.099 ms on both; p95 0.104 to 0.109 ms on `main`, 0.103 to 0.105 ms on the candidate. No measurable difference, far inside the 50 ms target.
- **Node `v26.3.0` and the compiled bridge** (`measure-wasm-signed.mjs` in the intent record; 10,000 runs after 1,000, one candidate build, requests that do and do not read a position before bar 1; Node evidence, not browser evidence), p50 and p95 in microseconds:

| Request | at 0.5, bar 1 | at 0.6, bar 1 | at 0.6, before bar 1 |
|---|---|---|---|
| grid, one bar, division 2 | 22.87 / 28.87 | 22.46 / 25.08 | 23.21 / 25.71 (bar -1) |
| resolve, 10 points | 56.38 / 66.58 | 55.67 / 62.75 | 57.75 / 63.67 (bar -1) |
| locate, quantized | 16.63 / 22.71 | 16.21 / 18.71 | 16.71 / 18.92 (frame -1000) |

- **Computed, not measured:** a negative number adds at most one byte to each exact-integer field that can now be negative, so every worst case of the earlier result-size tables grows by at most 5 bytes a position (at most 1,000,000 bytes at the 200,000-position limit, under 2 percent of the 54 to 60 MB cases); a negative bar is never longer than the 7-digit largest bar. Stated in `docs/wire-reference.md`.
- The frame-rate measurements were not re-run (the viewer does not change).

## What B3 does not do

A pickup or origin field, a first bar number other than 1, more than 1,000 bars of pre-roll, tempo and meter maps, the public exact-arithmetic crate, viewer adoption of 0.6 (the viewer keeps sending 0.1 decimal requests) and rounding rules other than the unchanged tie rule stay out.

## Owner decision on the `reexpress` frame exception (2026-12-09)

Accepted by the owner: in a 0.6 `reexpress` request, a `frame` input is judged against the exact-value bound (magnitude at most 2^127 - 1) only. Frame-only conversion therefore may go earlier than the pre-roll floor (a frame of -10^21 is answered, with elapsed seconds and the frames at each rate). The floor stays for every operation that locates or addresses bars: coordinate bars, `startBar`, `locate` times, `offset` targets, `unphase` positions, `phase` and `coincidence` instants and anchors, and window starts. The wire reference states the carve-out; this is the owner's acceptance of review finding R-02.

## Advisory review

One advisory pass on `ba0de6e` (verdict READY; findings go to the owner, none blocks). **R-01 (Major):** the rewrite-to-0.6 replay covered only the 0.4 record and the 0.5 baseline, not the 0.1 to 0.3 records the proposal's section 4 names; fixed in `1bff729` (above); the reviewer's own hand run of the 800 generated requests had found no difference. **R-02:** the `reexpress` frame carve-out (judged against 2^127 - 1 only, not the floor, because it names no bar) is a build decision the proposal does not name; it is stated in the wire reference and here, and a `reexpress` frame of -10^21 is answered while the same value in `locate` is `pre-roll-bars`. **R-03:** the `fixtures/compat` wording (fixed above; `code-summary.md`, frozen after the review, still says "only the two new baseline files", which this document corrects). **R-04:** three crate comments said 0.1 to 0.5; fixed in `1bff729`. **R-05:** the two new schemas are not exercised by any test or tool of the repository; a one-off hand-written check of the writer accepted the request and expected document of all 95 fixtures, but it is not committed. **R-06:** the `check.sh` time and the fixture headroom are carried below.

## Unverified

- **No browser evidence for 0.6** (the viewer is unchanged; the Chrome checks of `check-recorded.sh` ran and passed, and the viewer was not changed to send a 0.6 request).
- **The `check.sh` runtime miss** (22 min 18 s on the final candidate, 25 min 37 s on the one before, against about 5 minutes; earlier Bolts ran 7 to 19 minutes) is recorded; its cause is not examined.
- **The two 0.6 schemas** (`docs/schema/request-0.6.schema.json`, `outcome-0.6.schema.json`) are not checked by any committed test; see R-05.
- **Fixture headroom** is 14,543 bytes of the 2,400,000-byte cap; a later Bolt that adds fixtures must reckon with it.
- **Typed API source break:** every Rust caller of the typed entries needs the edits in `docs/api.md`; the crates are unpublished and make no stability promise.
