# Contract 0.4 checkpoint: `window`, `count`, `phase`, `unphase`, `coincidence` and the 0.1 to 0.3 compatibility checks

The short summary of the contract 0.4 work, to be kept in its squash commit. The full evidence will be in the AI-DLC record of this intent (`aidlc/spaces/default/intents/261208-contract-0-4-window-phas/`: the Code Generation plan, the unit-test instructions, and the Build and Test record). Work done on the branch `contract-0-4-window-phase` from `main` at `dc25b11` (the 0.3 build, where the frozen 0.3 baseline was captured). The design is the approved [contract 0.4 proposal](../proposals/contract-0.4.md), revision 3 (decisions D-1 to D-10, M-1 and M-2, with R-1 and R-2 accepted, approved 2026-12-08).

**This checkpoint was written during Code Generation, at the documentation step (Step 11 of the plan). It states what is committed and what was checked while the documents were written. It does not record any Build and Test result, coverage figure, check run time or measurement: every one of those is pending, and is marked so below.**

## What 0.4 delivers

- **`window`:** the grid's ticks inside a half-open range of whole frames `[firstFrame, endFrameExclusive)`, as the grid's own positions in the grid's order, at most 200,000. Membership is by **exact time**, restricted to [0, *L*) (*L* the exact end of bar 1,010,000), under two assignments: `time` (the default) and `nearest-frame`. Adjacent windows tile under both, including up to the endpoint. Distinct exact ticks that round to one sample are distinct positions. The terminal endpoints are ⌈*L*⌉ for `time` and ⌈*L* + 1/2⌉ for `nearest-frame`; one frame beyond is `limit-exceeded`, `bar-number`, at `window.endFrameExclusive`. `unavailableSpans` lists only the spans the window touches (R-1).
- **`count`:** the number of distinct exact ticks the same `window` request selects, as a canonical decimal string, **without building them**, so it answers above the 200,000-position cap (the window is refused with `positions` exactly when the count is above it). It takes the fields of `window` except `frameRounding`.
- **`phase` and `unphase`:** the cycle index (a signed decimal string, negative before the anchor) and the exact phase (at least 0, never 1) of an instant, and the exact inverse. Instants are a coordinate, a frame or seconds (R-2); the cycle length is an unsigned amount in `frames`, `seconds`, `whole-notes`, `bars` or `spans`; positions are derived from the exact anchor, so a loop does not drift. `unphase` equals `offset` of the anchor by (`cycle` + `phase`) × `cycleLength`.
- **`coincidence`:** the period of cycles that share one anchor and the first `count` meeting points (default 3, 0 to 1,000; 0 returns the period alone, even when the next occurrence is beyond the timeline). The rule `unit-mix` refuses `spans` mixed with another unit in an unequal grouping, a stated 0.4 scope choice.
- **The supported cases.** `cycleFrames`, `loopCycles` and `loopFrames` of `phase` and `unphase`, and `periodFrames` and `periodSeconds` of `coincidence`, are present **only in the supported cases** of the contract. Their absence does not mean a cycle is irregular (every two-span cycle of 2+3+2+3 is 60,000 frames, and is not a supported case). `loopFrames` is a sample-aligned timing length and says nothing about audible seams.
- **Version gate.** The five operations exist from 0.4 only; the earlier versions keep their exact errors. The supported versions are `0.1`, `0.2`, `0.3` and `0.4`, and a 0.4 `grid`, `resolve`, `reexpress`, `locate` or `offset` request is the 0.3 request with the version `"0.4"`.
- **Limits and rule.** New limits `cycles-per-request` (16) and `coincidence-count` (1,000); `positions` also bounds a `window`; `points-per-request` also counts the `points` of `phase` and the `items` of `unphase`; `bar-number` also covers instants, `unphase` positions, `coincidence` points and a window's end. New rule `unit-mix`.
- **The entries.** `answer_any_encoded` (what the program and the bridge call) answers the five operations for 0.4; new `answer_window`, `answer_count`, `answer_phase`, `answer_unphase`, `answer_coincidence` and the typed `answer_window_typed`, `answer_count_typed`, `answer_phase_typed`, `answer_unphase_typed`, `answer_coincidence_typed`, with `TypedWindowRequest`, `TypedCountRequest`, `TypedPhaseRequest`, `TypedUnphaseRequest`, `TypedCoincidenceRequest`, `TypedWindow`, `TypedInstant`, `TypedCycleLength`, `TypedUnphaseItem` and `Assign`; `WindowResult`, `CountResult`, `PhaseResult`, `UnphaseResult`, `CoincidenceResult` and five new `Answer` variants. **An exhaustive `match` on `Answer` in a consumer stops compiling** (the Rust API carries no stability promise); `answer_encoded`, `answer_typed`, `decode_request`, `Outcome`, `encode_outcome` and `decode_outcome` are unchanged, so the viewer compiles untouched.
- **Fixtures:** 111 new files (31 `window/`, 13 `count/`, 12 `phase/`, 6 `unphase/`, 11 `coincidence/` and 38 in `raw/`) and two changed existing files, `fixtures/raw/version-99-0.json` and `fixtures/raw/unsupported-version-0-9.json`, whose list is now `["0.1","0.2","0.3","0.4"]` and whose message ends `Supported versions: 0.1, 0.2, 0.3, 0.4.` (envelope version still `0.1`). **Every expectation was derived by the independent exact-fraction Python model committed under `fixtures/derivation/`, before any engine code existed**, never by the engine; the Rust reference model must reproduce each file and never writes one.
- **Documents:** `docs/wire-reference.md` (versions 0.1 to 0.4, the five operations, the terminal-window rule, `unavailableSpans` of `window` and `count`, the rule `unit-mix`, the new limits and field paths, the version gate, sizes in a computed table), `docs/api.md` (the new entries and typed requests, the section sizes and execution model, the fractional bar-line example with sample-bin scheduling and exact section selection, the supported-case metadata, a worked `window` example on the three interfaces, the exhaustive-match warning, the compatibility notes), two new JSON Schema files (`docs/schema/request-0.4.schema.json`, `docs/schema/outcome-0.4.schema.json`; the 0.1 to 0.3 files are unchanged), the README's compatibility section, counts and layout, and the contract-summary amendments committed in `1720fc2`.

## What is preserved

The design, and what the plan requires the checks to show. The test results are pending: **no compatibility result is claimed here.**

- **The frozen records are never rewritten.** `fixtures/compat/outcomes-0-1.tsv` (869 cases, SHA-256 `603067c635e1d3881d8d74e793528001cc1e20bf17d9ab67a0be7cd838231f7d`), `outcomes-0-2.tsv` (`444803b0dfaee1eb824681fad642d96c08451869354e040fc0a954662d403236`) with `generated-0-2.jsonl` (`0dd68cc508b1e4351d7d65aad12b01165b3ff7d1f429dfeda9d31d2bc365da62`), and the new `outcomes-0-3.tsv` (945 cases, `6bf6e12205f5ed855107dc11202f5e3acd24f21e8b08765333d46aab8193b9cf`) with `generated-0-3.jsonl` (400 seeded `locate` and `offset` requests, `24e6577fa559f795e0958719354945a160916063be81c74aa217378446969488`). The five SHA-256 values were recomputed with `shasum -a 256` while this document was written; the first three match the values the plan records. The 0.3 record was captured from the unchanged `dc25b11` sources by the ignored test `capture_outcomes_0_3` and committed alone as the first commit of the branch (`ea1b71a`).
- **What the checks must show (pending).** The 0.4 dispatcher answers every request of the three records as the record does (errors by exact text, results by length and SHA-256) on the library, the real program and the compiled bridge, with `version-99-0` and `unsupported-version-0-9` the only lines that differ, checked apart; the 0.1, 0.2 and 0.3 corpora replayed with the version `"0.4"` give the record's answer with only the `version` changed, apart from the requests that name an operation 0.4 newly recognizes, which are excluded, listed and checked unchanged under their own version; the version gate keeps the exact earlier errors.

## Verification status

| Status | What |
|--------|------|
| **Committed on the branch** | Derivation scripts and the 111 fixtures with the two changed (`1720fc2`, 2026-12-08 02:08:08 +0100); the contract crate (`e615169`); the engine (`cb26fd7`); the three-surface agreement tests for the 0.4 operations (`1caa7e0`); the independent Rust reference model (`5d0f563`). At this writing the branch also holds `6e2aa2a` (compatibility checks, the seeded 0.4 matrix, the run-time window checks and the two one-line edits to `scripts/check.sh`) and `86ad3ec` (the native scheduling-preparation program and the Node/Wasm bulk script); they were not reviewed or run for this document |
| **Checked while this document was written** | The one-off schema check below. The debug `timetravel` build already in the checkout answered the `count` request of `fixtures/count/count-8-bars-divisions-5-6.json` with the fixture's document (exit 0), a 0.3 request that names `count` with the 0.3 `allowed-value` error (exit 2), a `phase` request carrying `divisions` with `unknown-field` and a `coincidence` request without `count` with three points; the commit that binary was built from was not recorded. A script of 296 bytes found every relative link target in the README, `docs/api.md` and `docs/wire-reference.md` present (apart from this file before it was written), and one of 483 bytes found every `#fragment` of a link to a Markdown file that exists matching a heading; a combined script of 623 bytes, run again after this file was written and covering it too, reported no missing target and no unmatched fragment (the heading-to-fragment rule is an approximation of GitHub's); there is no link checker in the repository and none was added |
| **Pending: Build and Test record** | The full suite (`cargo test --workspace --locked`), the engine with `force-wide`, step 4c (the 17 matrix tests), the 80% line-coverage floor, `cargo fmt`, `clippy`, `bash scripts/check.sh`, `bash scripts/check-recorded.sh`, and `bash scripts/verify-clean-checkout.sh <exact squash commit>` with `Full run: yes`. Their results, the tested commit and the step times are not in this document |
| **Pending: documents not compiled or run** | The Rust program of the `window` example in `docs/api.md` was not compiled or run as printed (its body is the rustdoc example of `answer_window_typed`, a doctest); the `printf` and JavaScript forms of the same example were not run; the two `count` commands of the wire reference were run once, as stated above |
| **Not yet measured** | **No measurement exists in these documents.** The native scheduling-preparation report (T1 and T2 apart, first-window misses at 1, 2 and 5 ms, the short-window and section workloads, the terminal and cap cases, the 64-value high-divisor `count`) and the Node/Wasm bulk report (the 200,000-position window, `count` over a million bars, 10,000 `phase` and `unphase` items, `coincidence` with 16 cycles and 1,000 points, response sizes and memory) are separate reports with separate tables, still to be run and recorded; neither is a gate. The only size figures here are the computed ones below |
| **Unverified** | The full Chrome viewer suite (`node measure/browser-checks.mjs`) and browser latency for 0.4: the viewer source is unchanged but the bridge module it loads changed. Node byte-equality tests are Node evidence, not browser evidence. Safari, Firefox after B2, screen readers (VoiceOver included), normal non-headless windows, a real trap outside headless Chrome and Node, the 164-frame manual walkthrough and other platforms stay unverified; all earlier browser evidence is headless Chrome 158 only |
| **Deferred (release dates TBD)** | MIDI ticks, a caller-chosen minimum step, pulse trains, per-cycle anchors, window paging by a cursor, `count` per division, tempo and meter maps, a request-wide `by` for `offset`, and the viewer's migration to the new operations |

## One-off schema check, outside the repository checks

No JSON Schema validator is installed on this machine, and none was added: `python3 -c "import jsonschema"` fails with `ModuleNotFoundError`, and the repository has no Node modules. So the two files `docs/schema/request-0.4.schema.json` and `docs/schema/outcome-0.4.schema.json` were **not validated by a validator**. Instead seven short `python3 -c` one-liners (each under 500 bytes) were run once from the shell on 2026-12-08, with the working directory at the repository root; **nothing was written to the repository**, nothing is part of `scripts/check.sh`, nothing re-runs them, and no validator, script or CI step is added. They check that the files parse and their `$ref`s resolve, and that the committed fixtures are consistent with the schemas' property names, required keys and enums. **They do not check patterns, `oneOf` branches, numeric ranges or limits in the schema files, nor the files against the draft-07 meta-schema**, so they are a consistency check, not a proof that a validator would accept every fixture. Run as `c='…'; echo "bytes ${#c}"; python3 -c "$c"`, the programs and their output were:

1. Parse and `$ref` resolution (216 bytes). Output: `request 30 []` and `outcome 24 []` (30 and 24 definitions, no unresolved reference).

   ```python
   import json,re
   for f in["request","outcome"]:
    t=open("docs/schema/%s-0.4.schema.json"%f).read();d=json.loads(t)["definitions"];print(f,len(d),[r for r in set(re.findall("#/definitions/([A-Za-z]+)",t))if r not in d])
   ```

2. The request of every new operation fixture against the request definition of its operation (409 bytes): only listed properties, every required one present, `assign` and `frameRounding` inside their enums. Output: `73` (31 `window`, 13 `count`, 12 `phase`, 6 `unphase`, 11 `coincidence`).

   ```python
   import json,glob
   d=json.load(open("docs/schema/request-0.4.schema.json"))["definitions"];n=0
   for f in glob.glob("fixtures/[wcpu]*/*.json"):
    r=json.load(open(f)).get("request")
    if r:
     s=d[r["operation"].capitalize()+"Request"];n+=1
     assert set(r)<=set(s["properties"])and set(s["required"])<=set(r),f
     for k in("assign","frameRounding"):assert k not in r or r[k]in d[k[0].upper()+k[1:]]["enum"],f
   print(n)
   ```

3. The expected document of every fixture that is an error or a 0.4 result against its outcome definition (380 bytes): every required key present and no key the definition does not list. Output: `179`.

   ```python
   import json,glob
   d=json.load(open("docs/schema/outcome-0.4.schema.json"))["definitions"];n=0
   for f in glob.glob("fixtures/*/*.json"):
    e=json.load(open(f)).get("expected")
    if e and(e["kind"]=="error"or e["version"]=="0.4"):
     s=d["ContractError"if e["kind"]=="error"else e["kind"].title().replace("-","")];n+=1
     assert set(s["required"])<=set(e)<=set(s["properties"]),f
   print(n)
   ```

4. Every decimal-text field of every 0.4 expected document matches the schema's `DecimalString` pattern (442 bytes). Output: `1656` strings.

   ```python
   import json,glob,re
   c=0
   def w(x):
    global c
    for k,v in(x.items()if type(x)==dict else enumerate(x)if type(x)==list else[]):
     if type(v)==str and k in("numerator","denominator","frame","count","firstFrame","endFrameExclusive","frameCount","loopCycles","loopFrames"):c+=1;assert re.match("^(0|[1-9][0-9]*)$",v),v
     w(v)
   for f in glob.glob("fixtures/*/*.json"):
    e=json.load(open(f)).get("expected")
    if e and e["version"]=="0.4":w(e)
   print(c)
   ```

5. Every position of a 0.4 result other than `phase-result` has the five keys the `Position` definition requires (315 bytes). Output: `179` positions and points.

   ```python
   import json,glob
   R=["coordinate","time","elapsedSeconds","frames","divisions"];n=0
   for f in glob.glob("fixtures/*/*.json"):
    e=json.load(open(f)).get("expected")or{}
    for p in e.get("positions",[])+e.get("points",[])if e.get("version")=="0.4"and e["kind"]!="phase-result"else[]:n+=1;assert set(R)<=set(p),f
   print(n)
   ```

6. The raw inputs that are JSON objects naming version `0.4` and one of the ten operations (the grid included), against the key shape of their request definition (447 bytes). Output: `34 32 ['count-with-frame-rounding.json', 'window-with-grid-field.json']`: 32 have the key shape of their definition, and the two that do not are the cases TimeTravel refuses for an unknown field.

   ```python
   import json,glob
   d=json.load(open("docs/schema/request-0.4.schema.json"))["definitions"];n=m=0;o=[]
   for f in glob.glob("fixtures/raw/*.json"):
    try:r=json.loads(json.load(open(f))["input"]["text"])
    except Exception:continue
    s=type(r)==dict and d.get(str(r.get("operation","grid")).capitalize()+"Request")
    if s and r.get("version")=="0.4":n+=1;k=set(r)<=set(s["properties"])and set(s["required"])<=set(r);m+=k;o+=[]if k else[f[13:]]
   print(n,m,o)
   ```

7. Every instant (the `anchor` and the `points` of `phase`) of the 73 requests has exactly one form (with a `remainder` only beside a `frame`), and every cycle length has one of the five units (476 bytes). Output: `[]`.

   ```python
   import json,glob
   U="frames seconds whole-notes bars spans".split();b=[]
   g=lambda i:(("coordinate"in i)+("seconds"in i)+("frame"in i)==1)and("remainder"not in i or"frame"in i)
   for f in glob.glob("fixtures/[wcpu]*/*.json"):
    r=json.load(open(f)).get("request")
    if r:
     I=[r.get("anchor",{"seconds":0})]+(r["points"]if r["operation"]=="phase"else[])
     L=r.get("cycleLengths",[r.get("cycleLength")])
     b+=[f]*(not all(map(g,I))or any(c and c["unit"]not in U for c in L))
   print(b)
   ```

The scripts were first written in longer forms and fixed while running (one crashed on the raw case `operation-not-in-0-4`, whose operation has no definition, and on raw inputs that are JSON arrays; one printed a harmless `SyntaxWarning` about `\w`); the versions above are the ones whose output is quoted, and counts and results of the earlier forms agreed with them where they ran to the end.

## Sizes

Computed with the proposal's independent model (not measured here; the figures are the proposal's, this checkpoint did not recompute them): a bar, 8 bars and 32 bars of divisions 5 and 6 at 120 quarter-note BPM, 4/4 and 48 kHz hold 40, 320 and 1,280 distinct ticks and their `window` responses are 9,988, 78,660 and 317,893 bytes; a `window` at the 200,000-position limit is 51,381,004 bytes of response text (measured through the compiled bridge in Node; the proposal said 51,381,005, which is the size the real CLI prints, the response text plus one trailing newline, confirmed by a direct byte count); 10,000 `phase` frame instants are 1,583,137 bytes (request 219,095), 10,000 `unphase` items 2,874,705 bytes (request 608,075), and a `coincidence` of 1,000 points 283,077 bytes. The full computed table is in [wire-reference.md](../wire-reference.md#result-sizes-of-the-04-operations). A WebAssembly memory figure for a window at the limit (about 250 to 330 MiB) is **inferred** from the 0.2 and 0.3 ratios, not measured.

## Constraints for later releases

This is a constraint, not a measurement. The viewer worker rejects an answer larger than 8,388,608 UTF-16 code units (16 MiB of UTF-16): `MAX_ANSWER_CODE_UNITS` in `crates/timetravel-viewer/bridge-worker-core.js`, checked on the answer's string length before it is posted, and the matching `TooLarge` failure in `crates/timetravel-viewer-core/src/session.rs`. For all-ASCII positions of about 257 to 288 bytes, only windows of about 29,000 to 32,600 positions fit it (computed), so a viewer that pages must size its blocks with `count` first. The viewer is not changed by 0.4 and the 200,000-position limit is not changed.

## Notes for the record

- **`unit-mix` in the check order.** The contract text fixes the rule, its path and its message, but does not place it against the other value checks. The engine raises it after every entry of `cycleLengths` has passed its own checks and before `anchor` and the other fields are looked at (the last check on `cycleLengths`, the position that the committed raw cases need); the wire reference states that position.
- GitHub Actions is out of scope; `scripts/check.sh` is the merge check. No dependency was added by the documents.
