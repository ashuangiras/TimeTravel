# fixtures/derivation: the independent derivation of the fixtures of contracts 0.4, 0.5 and 0.6

This folder holds the Python model that **derives** every expected document of the contract 0.4
fixtures (`fixtures/window`, `count`, `phase`, `unphase`, `coincidence` and the new files of `raw`),
the random checks of that model, the wording of the new error messages and a manifest of hashes.

- It is **not run by `scripts/check.sh`**, adds no tool to the build and needs only `python3`
  (standard library only). It is a one-off derivation, kept so the fixtures can be audited and
  regenerated, as the 0.3 schema check was.
- **Independence rule.** An expectation comes **only** from `model.py` (exact `Fraction`
  arithmetic, with a brute-force path for every operation). It never comes from the Rust engine
  and never from the Rust reference model (`reference_model.rs`), which must *reproduce* these
  files and never writes one. A disagreement between the two models is a finding, reported, not
  edited away.

## Files

| File | What it is |
|---|---|
| `model.py` | the model: timelines, `window`, `count`, `phase`, `unphase`, `coincidence`, the endpoints, the cut to [0, L), touched spans, brute-force variants |
| `generate_fixtures.py` | builds every fixture from the model and writes them; writes `MANIFEST.sha256` |
| `check_model.py` | random brute-force checks of the model, the contract's own numbers, the raw cases against contract tables 2.8 and 6.4, and the files on disk against what the generator renders |
| `MESSAGES.md` | every error message and suggestion chosen for 0.4, keyed by (operation, field, rule or limit) |
| `MANIFEST.sha256` | SHA-256 of the three scripts and of every fixture file written (`sha256sum -c` format, sorted by path) |
| `model_0_5.py`, `generate_fixtures_0_5.py` | the contract 0.5 model (a ratio tempo as exact `p/q`, with the grid, resolve, reexpress and locate documents) and the generator of `fixtures/contract-0.5/` (13 grid, 41 operation and 39 raw files; the other operations come from `model.py`); `python3 fixtures/derivation/generate_fixtures_0_5.py` writes them and `MANIFEST-0.5.sha256` (`shasum -a 256 -c`), deterministically |
| `model_0_6.py`, `generate_fixtures_0_6.py` | the contract 0.6 model (positions before bar 1: bar *b* starts at (*b* − 1) × *B* frames, bars down to −999, negative frames and seconds, the lowest time −1,000 × *B*, the lowest window start, and `answer(request)`, which reads a request of any of the ten operations the way the contract's steps do) and the generator of `fixtures/contract-0.6/` and `e3-expected.tsv`; `python3 fixtures/derivation/generate_fixtures_0_6.py` writes them and `MANIFEST-0.6.sha256` (`shasum -a 256 -c`), deterministically. `model.py` and `model_0_5.py` are not edited by it |
| `MANIFEST-0.6.sha256` | SHA-256 of the six scripts (`generate_fixtures.py`, `generate_fixtures_0_5.py`, `generate_fixtures_0_6.py`, `model.py`, `model_0_5.py`, `model_0_6.py`), of the 95 fixture files of `fixtures/contract-0.6/` and of `e3-expected.tsv` (102 lines, sorted by path) |

Where the model and the engine first differed (found when the engine ran the files): in the `phase` bound
pair the cycle summary leaves the 2^127 − 1 bound at the same size as the point, and the summary is checked
first, so the refusal names `cycleLength` (contract 0.4's order), not `points[0]`. The generator now
decides that field from the model's own summary check.

## How to rerun

From the repository root:

```
python3 fixtures/derivation/generate_fixtures.py
python3 fixtures/derivation/check_model.py
```

`generate_fixtures.py` is deterministic: running it twice gives identical files and an identical
manifest. It writes only the fixture files and `MANIFEST.sha256`, with paths taken from the
repository root. Verify the manifest with `shasum -a 256 -c fixtures/derivation/MANIFEST.sha256`.

`check_model.py` accepts `--quick` (fewer random cases) and `--no-oracle`. **Oracle:** the random
checks also compare the model, read-only, with the *shipped* release CLI
(`target/release/timetravel`) on operations that existed before 0.4 only (`grid` at 0.1, `locate`
and `offset` at 0.3), to confirm the coordinate rule, the tick set and that `unphase` equals
`offset` of the anchor. No 0.4 operation is ever sent to it and nothing it returns is written to a
fixture. If the binary is missing, those checks are skipped with a message.

## What is generated

111 new files and 2 changed ones. Counts: window 31, count 13, phase 12, unphase 6, coincidence 11,
raw 38. Not stored (contract 6): CT1 (a test derives it), WI5b and WS1 (checked at run time).
The two changed files are `fixtures/raw/version-99-0.json` and
`fixtures/raw/unsupported-version-0-9.json` (the supported list now ends `"0.5"` and the message
sentence ends "Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5."; it ended `"0.4"` when 0.4 added these
files; the envelope version stays `"0.1"`; the description of the second now says "including 0.5").

### File names (multi-file rows of contract section 6)

| Contract row | Files |
|---|---|
| WI2 | `window-adjacent-blocks-tile-first` / `-second` / `-whole` ([3600,4800), [4800,6000), [3600,6000)) |
| WI3 | `window-assign-by-nearest-frame-time-first` / `-time-second` / `-nearest-frame-first` / `-nearest-frame-second` |
| `window-at-the-origin` | `window-at-the-origin-nearest-frame`, `window-at-the-origin-time` |
| WT2 | `window-terminal-tiles-time-1` / `-time-2` / `-nearest-frame-1` / `-nearest-frame-2` / `-nearest-frame-3` |
| WT3 | `window-last-tick-fractional-end-time`, `window-last-tick-fractional-end-nearest-frame` |
| BL1 | `window-bar-line-dense-bins-nearest-frame-first` / `-second` |
| BL2 | `window-bar-line-dense-bins-time-first` / `-second` |
| PH4b | `phase-two-span-cycle-in-2-3-2-3`, `phase-two-span-cycle-in-2-3-2-3-as-frames` |
| counts of 8 and 32 bars | `count-8-bars-divisions-5-6`, `count-32-bars-divisions-5-6` |
| the cap | `count-at-the-materialization-cap`, `count-just-above-the-cap` |
| terminal counts | `count-terminal-time`, `count-terminal-nearest-whole` |
| the beyond-the-timeline pair | `coincidence-period-beyond-the-timeline-count-0` / `-count-1` |

Every other fixture has the name the contract gives it. `WI5c` is the raw file
`window-control-grid-for-the-bar-is-refused` (a 0.4 grid request with the operation omitted).

### Choices of this derivation (contract leaves them open)

- **PH5** (`phase-bar-cycle-counted-in-spans`) is stored as the **3-span variant only** (a request
  carries one cycle length). The contract's 1-bar comparison (phase 11/14 for the same first
  instant) is checked in `check_model.py` and is left to the engine tests.
- **Explicit `assign`.** Fixtures whose contract row names `time` write `"assign":"time"`; the
  others omit it (the default), so both forms are exercised.
- **`count`.** `coincidence` fixtures write `count` only where the contract names it (CO1, CO6,
  period only, beyond-the-timeline); the others use the default of 3.
- **Divisions in `unphase` and `coincidence`** decide each point's `divisions` and list every
  unavailable division (as `offset` does); only `window` and `count` list the touched spans.
- **Wording of messages:** see `MESSAGES.md`.
- **Request layout.** Compact JSON, keys in the engine's order (`version`, `operation`, timeline,
  then the operation's fields in the contract's table order); one position or point a line in
  `expected`, as in the 0.3 fixtures.

## Contract 0.6: pre-roll and signed positions

`model_0_6.py` and `generate_fixtures_0_6.py` derive `fixtures/contract-0.6/` before the engine reads a negative
position. The rules are those of the contract 0.6 proposal: bar *b* starts at (*b* − 1) × *B* frames (bar 1 is
frame 0), bars go down to −999 (`pre-roll-bars`, 1,000 bars), a negative frame is its floor plus a remainder
below 1, the nearest frame is ⌊*x* + 1/2⌋ for negatives too, and the lowest window start is ⌊−1,000 × *B*⌋ for
`time` and ⌊−1,000 × *B* + 1/2⌋ for `nearest-frame`. The independence rule is the one above: every request value
and every expected document is computed with Python `Fraction`, never typed by hand and never taken from the
engine. `model.py` and `model_0_5.py` are not edited; the 0.6 files add the signed variants and a function
`answer(request)` that reads a request of any of the ten operations and returns the answer document.

```
python3 fixtures/derivation/generate_fixtures_0_6.py
shasum -a 256 -c fixtures/derivation/MANIFEST-0.6.sha256
```

The generator is deterministic. It writes only `fixtures/contract-0.6/` and `MANIFEST-0.6.sha256`, and reads,
never writes, the frozen records under `fixtures/compat/` and the raw fixtures of earlier contracts.

**What is generated:** 95 fixture files, 7 under `grid/`, 56 under `ops/` and 32 under `raw/` (the floor at every
path, the signed-text rule, the written bound, the window order, the unchanged `bar-number` and `start-bar`
refusals and the unsupported version `0.7`), and `e3-expected.tsv`: the expected 0.6 answer of each of the 54
recorded refusals of the position domain in the frozen records (E3, see `fixtures/compat/README.md`), with the
columns `record:label`, kind, byte length, SHA-256 and, for an error, its text. The model derives each from the
recorded request with its version replaced by 0.6. `grid/tempo-ratio-original-probe-at-0-6.json` is the 0.6
answer to the request that the 0.5 fixture `tempo-ratio-at-0-6` named until 0.6 made `0.6` a supported version
(E2).

**What changed in earlier files.** Three live fixtures changed and no others: `fixtures/raw/version-99-0.json`
and `fixtures/raw/unsupported-version-0-9.json` (the supported list now ends `"0.6"` and the sentence reads
"Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6."), regenerated by `generate_fixtures.py`, and
`fixtures/contract-0.5/raw/tempo-ratio-at-0-6.json`, regenerated by `generate_fixtures_0_5.py`, which now names
`0.7` so that it stays an unsupported-version probe. Their manifests, `MANIFEST.sha256` and `MANIFEST-0.5.sha256`,
were regenerated with them.
