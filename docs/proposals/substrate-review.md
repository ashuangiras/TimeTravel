# TimeTravel as a time substrate: review and proposals

**Status:** four layers. **(1) The original roadmap proposal (2026-12-04)**, everything below the decision records, is a proposal from a read-only review: no code, dependency, fixture or commit was changed by it; this file and the 0.2 contract draft beside it were the only additions. **(2) The accepted Tier 1 closeout (2026-12-08)** is the first decision record below: Tier 1 is complete, with explicitly accepted limitations. **(3) The Tier 2 closeout (2026-12-09)** is the second decision record: Tier 2 is complete, with explicitly accepted limitations, now that its fourth item, the exact-arithmetic crate, is on `origin/main`. **(4) The stage 0a addendum (2026-12-11)** records the decisions of the schema-validation and conformance foundation. The proposal text is left as written; where a later decision superseded an entry, the records and a note in section 7 say so, and the records govern.

**Decisions taken (2026-12-04):** the owner approved drafting the 0.2 contract with D1, D2 (b), D4 (a, approximate bounds deferred), D5, D10, D11 and D13 as recommended here. The draft and its remaining decisions are in [contract-0.2.md](contract-0.2.md).

## Decision record: Tier 1 is complete, with accepted limitations (2026-12-08)

**Decision (owner, 2026-12-08, after a read-only review of the roadmap against 0.1 to 0.4):** Tier 1, the coordinate family of section 3, is **complete**, with the limitations listed below accepted explicitly. The test used: each of the six Tier 1 features of the original brief (section 4, "Planned features") shipped, is verified on the library, the command line tool and the compiled WebAssembly bridge, and every 0.1 to 0.3 answer in the frozen records and the specified replays is preserved. The review itself defines no completion criterion for a tier, so this is the criterion applied.

**What shipped, by release** (each squash commit is on `origin/main`):

| Release | Operations | Squash commit | Tested commit and local checks |
|---|---|---|---|
| 0.2 | the operation envelope, `resolve`, `reexpress`, the shared inverse fixtures (D13) | `048b583` | `1311a65`: `check.sh` PASS (2,323 results, 97.58% lines), `check-recorded.sh` PASS |
| 0.3 | `locate` with optional quantization, `offset` | `dc25b11` | `6830163`: `check.sh` PASS (2,736 results, 97.56% lines), `check-recorded.sh` PASS |
| 0.4 | `window`, `count`, `phase`, `unphase`, `coincidence` | `448c679` | `86903b3`: `check.sh` PASS (3,351 results, 97.75% lines), `check-recorded.sh` PASS; `verify-clean-checkout.sh` on `448c679`: Full run: yes |

The 80% line-coverage floor was never lowered. "Results" are the per-binary `test result` lines of `check.sh` summed; they are not a count of distinct tests. Evidence per release: `docs/checkpoints/0-2-operations.md`, `0-3-locate-offset.md` and `0-4-window-phase.md`, and the Build and Test records under `aidlc/spaces/default/intents/261204-contract-0-2-operations/`, `261207-contract-0-3-locate-offs/` and `261208-contract-0-4-window-phas/` (`construction/build-and-test/`).

**Tier 1 rows and status** (the brief's six features, with the review's two companions split out):

| Requirement | Shipped as | Status |
|---|---|---|
| Resolve | `resolve`, 0.2 | Met |
| Locate | `locate`, 0.3 | Met |
| Quantize, exact residual, tie to the later tick | `divisions` and `frameRounding` on `locate`, 0.3 | Met |
| Offset | `offset`, 0.3; "beats" is the `spans` unit (D6; contract-0.3 D-3) | Met |
| Phase | `phase` and its inverse `unphase`, 0.4; an instant may be a coordinate, a frame or seconds (a superset of the brief's "coordinate") | Met |
| Coincidence of several cycles, with their period | `coincidence`, 0.4, for cycles that share one anchor (D8) | Met, as scoped by D8 |
| Window | `window` with `count` as its sizing tool, 0.4 | Met |
| Re-express | `reexpress`, 0.2 | Met |

**Governing scope decisions**, which take precedence over this document's original roadmap wherever they differ:

- **Approximate bounds** deferred: D4 (a) above, restated by the owner when the 0.2 contract was approved. Results are exact, or `unrepresentable-value` when a required reduced output exceeds 2^127 − 1.
- **MIDI ticks** deferred, no release assigned: [contract-0.3.md](contract-0.3.md) D-3 ("Approved: the five units; MIDI ticks deferred, with no release assigned"); repeated in [contract-0.4.md](contract-0.4.md) section 9.
- **A caller-chosen minimum step (A5)**, per-cycle anchors (D8, D-6), pulse trains (A2), window paging by a cursor and `count` per division: out of the 0.4 increment (contract-0.4.md sections 7 and 9; the owner's decision 5 of 2026-12-08).
- **Loop length (A6)** reported only in the supported cases, and `loopFrames` is a sample-aligned timing length, not a statement about audible seams: contract-0.4.md D-10 (revision 3).
- **Viewer migration, tempo and meter maps, rational tempo, pre-roll and negative positions, the exact crate, audio playback, GPU work and GitHub Actions** kept outside the 0.3 and 0.4 scopes by the owner. Tempo and meter changes, audio playback and phase alignment were already out of scope in the first release ([`requirements.md`](../../aidlc/spaces/default/intents/261130-time-grid-engine/inception/requirements-analysis/requirements.md#L176), lines 176 to 177; D9).

**Original roadmap entries superseded** (the entry, then what governs):

| Original entry | Superseded by |
|---|---|
| Section 7 step 3: "MIDI ticks as a unit of both (A4)" in 0.3 | contract-0.3.md D-3: deferred, no release |
| Section 7 step 4: "the minimum step (A5)" in 0.4 | contract-0.4.md section 9 and decision 5: outside 0.4, needs its own decision |
| Section 7 step 4: "the loop length (A6)" reported in phase and coincidence results | contract-0.4.md D-10: reported only in the supported cases |
| Section 7 step 5: "move the viewer onto count, locate and resolve", and the exact crate | excluded from the 0.3 and 0.4 scopes; the viewer is unchanged since commit `1e5d6a6` |
| The brief's "coordinate" as the input of `phase` | contract-0.4.md D-9 (R-2): an instant is a coordinate, a frame or seconds |

The release order (D3: 0.2 envelope, resolve and reexpress; 0.3 locate and offset; 0.4 phase, coincidence, window and count) and the other items of section 7 stand. The section 7 statements that the Seed Designer or Ratio Space "milestone" is "reached" are the reviewer's inferred readings of capability; no such tool exists in the repository.

**Deferred features** (not built, by explicit decision; none is a Tier 1 requirement or blocks Tier 1): MIDI ticks; differently anchored coincidence; approximate bounds; a caller-chosen minimum step; pulse trains; tempo and meter maps; rational tempo; pre-roll and negative positions; the exact crate; the viewer's migration to the new operations.

**Browser and playback evidence** (what exists is listed first and the unverified items are marked; separate from the deferred list):

- **Browser evidence that exists (headless Chrome, one platform, Apple-silicon macOS):** (a) the 13 recorded-mode checks of `check-recorded.sh`, run for each release (at `1311a65`, `6830163` and `86903b3`); and (b) the clean-delivery browser smoke, step 9 (`browser-smoke`) of `scripts/verify-clean-checkout.sh`, which ran on the exact 0.4 squash commit `448c679` as part of its Full run: yes (report `target/verify-clean-checkout/448c679fcade-20261208T100439Z.txt`; it drives `measure/delivery-smoke.mjs` against `trunk serve`'s debug build of a fresh clone: a real click on Update grid renders the default grid through the worker and the WebAssembly module, with an empty console and local requests only; it shows the viewer works on the existing grid path, not that it uses the new operations). Neither is the full viewer suite.
- **Browser behaviour that is unverified:** the full Chrome viewer suite (`node measure/browser-checks.mjs`) and browser latency were not run for 0.2, 0.3 or 0.4. Safari, Firefox after Bolt 2, screen readers and VoiceOver, normal non-headless windows, a real trap outside headless Chrome and Node, and the 164-frame manual walkthrough also stay unverified ([`browser-support.md`](../browser-support.md)). The viewer does not call the new operations, so this affects no Tier 1 operation.
- **Real-time playback:** no end-to-end playback evidence exists. The repository has no scheduler, no audio callback and no consumer, and none is claimed. The Tier 1 wording asks only for offline block rendering ("Renderer"); audio playback is out of scope. The benchmarks below are measurements, not playback evidence.

**Benchmarks, kept separate from playback:** the Node/Wasm bulk runs of 0.2, 0.3 and 0.4 (for example 10,000 × 8 `reexpress`, 10,000 `locate` times, and the 200,000-position `window`, 51,381,004 bytes of response text) and the 0.4 native scheduling-preparation report (first-window preparation about 50 µs at p50, with 0 of 1,000 misses at the informational 1, 2 and 5 ms thresholds; dense divisions miss 1 ms). They are informational, not gates, and are attributed to the commits named in `construction/build-and-test/test-results.md` of the 0.4 record.

**Recorded process gaps** (not correctness failures): tests and implementation were committed together in the 0.4 Code Generation work, so the history shows no red-first commit; `check.sh` took 15 min 03 s at `86903b3` against a five-minute aim (a measured miss, not a gate).

## Decision record: Tier 2 is complete, with accepted limitations (2026-12-09)

**Decision (owner, 2026-12-09, after B5 reached `origin/main`):** Tier 2, the structure-of-time family of section 3, is **complete**, with the limitations listed below accepted explicitly. The test used is the one applied to Tier 1: each of the four Tier 2 items of section 3 shipped to `origin/main`, is verified on the library, the command line tool and the compiled WebAssembly bridge (the crate on the library and by a standalone Rust package), and every earlier answer in the frozen records and the specified replays is preserved. The review defines no completion criterion for a tier, so this is the criterion applied. Tier 2 is recorded as complete only after its last item, B5, was on `origin/main` (`70b5b18`).

**What shipped, by Bolt** (each squash commit is on `origin/main`, in this order; the build order was the review's section 7 step 6, rational tempo, then pre-roll, then maps, with the crate last):

| Tier 2 item (section 3) | Bolt and release | Squash commit | Tested commit and local checks | Clean-delivery check on the squash commit |
|---|---|---|---|---|
| (enabling) a frozen 0.4 baseline before any source edit | B1, U0 | `e1413c8` | `5b50909`: `check.sh` 20 min 43 s, passed (the record's two files became required test data) | `Full run: yes` |
| Exact rational tempo | B2, U1, contract 0.5 | `a040fae` | `9484a76`: `check.sh` 14 min 14 s, `check-recorded.sh` 4 min 46 s, both passed; 97.90% lines | `Full run: yes` |
| Pre-roll and negative positions | B3, U2, contract 0.6 | `bc36cfe` | `1bff729`: `check.sh` 22 min 18 s, 97.89% lines; `check-recorded.sh` 6 min 00 s, both passed | `Full run: yes` |
| Tempo and meter maps | B4, U3 and U4, contract 0.7 | `1b32b28` | `f0762fa` (full checks: `check.sh` 30 min 02 s, 97.94% lines; `check-recorded.sh` 7 min 49 s) and `4d92ad1` (targeted checks for the revision), both passed | `Full run: yes` |
| Public exact-arithmetic crate | B5, U5 and U6, no wire change | `70b5b18` | `1743b5f`: `check.sh` 32 min 02 s, 98.02% lines; `check-recorded.sh` 7 min 56 s, both passed; the 70-case 0.7 baseline; a 20,000-request comparison with the `1b32b28` build, 0 mismatches | `Full run: yes` |

The 80% line-coverage floor was never lowered. Evidence per Bolt: `docs/checkpoints/b1-u0-baseline-0-4.md`, `b2-u1-rational-tempo-0-5.md`, `b3-u2-pre-roll-0-6.md`, `b4-u3-u4-tempo-meter-maps-0-7.md` and `b5-u5-u6-exact-crate.md`, the Build and Test records under `aidlc/spaces/default/intents/` (`261208-baseline-0-4-freeze/`, `261208-rational-tempo-0-5/`, `261208-pre-roll-signed-0-6/`, `261209-tempo-meter-maps/`, `261209-exact-crate/`, in `construction/build-and-test/`), and the design record `261208-tier2-time-structure/` (roadmap and first increment: `inception/units-generation/tier2-roadmap-and-first-increment.md`; ADRs: `inception/domain-design/decisions.md`). The B5 decision record, with the exception to ADR-004, is `261209-exact-crate/construction/code-generation/decision-record.md`.

**Tier 2 rows and status** (the four items of section 3, with the enabling step):

| Requirement | Shipped as | Status |
|---|---|---|
| Exact rational tempo | `p/q` accepted in `tempo.value` from contract 0.5 (numerator at most 12 digits, denominator at most 7) | Met |
| Pre-roll and negative positions | signed frames and times and bars 0 to -999 from contract 0.6, bar 1 fixed at frame 0, an exact half going to the later frame, windows across zero | Met, as scoped by option B (no pickup or origin field, no first bar other than 1, at most 1,000 pre-roll bars) |
| Tempo and meter maps | piecewise-constant `changes` at bar boundaries from contract 0.7 (up to 256 complete entries), exact across a join, in every operation, with an internal timeline lookup built and proven first | Met, as scoped (no tempo ramps, no sample-rate changes, no changes inside a bar, coincidence only for cycles that share one anchor) |
| Public exact-arithmetic crate | `crates/timetravel-exact` (`publish = false`): the exact arithmetic with a minimal documented stable tier (`MAX_MAGNITUDE`, `ExactError`, `ExactFraction`, `Num`) and a hidden support tier (`FramePosition`, `SplitTime`, `WIDE_FORCED` and seven `Num` helpers); the timeline logic (`BarLayout`, `Location`, the coprime counting) stays in the engine; `Num`'s failure conditions are documented apart from the reduced-result size bound; one downstream example serves as example, doctest and the program of a standalone package whose only direct dependency is the crate | Met, as scoped (a workspace crate for use by path or git revision, not published; the Rust API makes no promise to third parties) |

**Governing scope decisions**, which take precedence over this document's original Tier 2 text wherever they differ:

- **Maps are piecewise constant at bar boundaries.** The accumulated remainder of a map is exact, so a result whose reduced output component exceeds 2^127 - 1 is refused (`unrepresentable-value`), never approximated (D4, accepted at the B4 approval). **256 changes is an input limit; where the refusal begins depends on the tempo sequence**, not on the number of changes: with one 4/4 bar per segment at 48,000 Hz and tempos 100.0, 100.1, ... the start of bar 18 is answered and the start of bar 19 is refused (its elapsed seconds), while 256 changes that alternate two tempos answer bar 257. The same example is in the crate docs, `docs/api.md` and the frozen 0.7 baseline.
- **The crate is a workspace crate, not a published one.** ADR-004's list put `SplitTime` in the engine; B5 moved `SplitTime` and `FramePosition` with the crate as support-tier types because `Num` names `SplitTime` in two conversions and `SplitTime` uses the wide path's private parts. The exception is recorded in the B5 decision record; ADR-004 itself is not edited.
- **`timetravel_engine::exact` no longer exists** (it was documented as internal); a migration note is in `docs/api.md`. The Rust typed API source breaks of B3 and B4 (signed types, `changes`) are documented there too.
- **Original roadmap entries superseded** (the entry, then what governs):

| Original entry | Superseded by |
|---|---|
| Tier 2 table: "`Timeline` becomes a list of segments" | ADR-003 of `261208-tier2-time-structure`: a list of timelines behind a lookup built first (B4, U3) |
| Tier 2 table, public exact crate: "None (Rust only)" for the contract | confirmed: no wire change; the crate's own API and stability policy are in `docs/api.md` |
| Tier 1 record, "Deferred features": tempo and meter maps, rational tempo, pre-roll and negative positions, the exact crate | shipped in B2 to B5 as above; the other deferred features of that list are unchanged |
| Section 7 step 5: "Alongside: the exact crate. Extract it, then move the viewer onto count, locate and resolve" | the crate shipped in B5; **the viewer's move is not part of Tier 2** (see below) |

**Deferred features** (not built, by explicit decision; none is a Tier 2 requirement): **viewer adoption** of the new operations and of the crate (the viewer is unchanged since `1e5d6a6` apart from the type adaptation the signed results of 0.6 needed in `viewer-core` (B3: a result bar before bar 1 is refused as unshowable) and one `changes: Vec::new()` literal (B4); it still sends 0.1 decimal requests; its own decision, with the WebAssembly-size and latency measurements first); tempo ramps; sample-rate changes; changes inside a bar; differently anchored coincidence; a pickup or origin field and a first bar other than 1; more than 1,000 bars of pre-roll; approximate bounds; MIDI ticks; pulse trains; a caller-chosen minimum step; publishing the crate or a facade crate (A8); `#[non_exhaustive]` on `ExactError`.

**Accepted limitations** (what Tier 2 is complete *with*):

- **Browser evidence:** the only browser evidence is headless Chrome 158 on one platform (`check-recorded.sh` and the clean-delivery smoke step 9 on each squash commit). No browser path for 0.5, 0.6, 0.7 or the crate exists (the viewer does not use them). Safari, Firefox after Bolt 2, screen readers and VoiceOver, normal non-headless windows, a real trap outside headless Chrome and Node, and the 164-frame manual walkthrough stay unverified ([`browser-support.md`](../browser-support.md)).
- **Schemas:** the request and outcome schemas of 0.6 and 0.7 are checked only by one-off hand-written scripts at writing time, by no committed test.
- **Runtime:** `check.sh` grew from 14 min 14 s (B2) to 22 min 18 s (B3), 30 min 02 s (B4) and 32 min 02 s (B5) against a five-minute aim. A measured miss, not a gate; the cause is not examined and no check was dropped to save time.
- **Test data:** 2,945,311 of 3,000,000 bytes after B5 (54,689 spare); the cap was raised twice by the owner (2,400,000 at B3, 3,000,000 at B4). The 0.7 baseline is 5 requests per operation plus 20 corner cases because the size-S first try exceeded the stop rule; breadth beyond it comes from the earlier records, the 821-request matrix and a one-off 20,000-request comparison.
- **Exact-refusal reach:** the accumulated-remainder limit reaches further than "ordinary tempos stay small" suggests (reviewer evidence from one run: on `resolve` of the last bar of a one-bar-per-segment map the refusal begins at 31 distinct integer tempos or 19 distinct one-decimal tempos). Raising it needs a different representation of bar starts, a later increment.
- **Performance:** measured, never gated. The typical grid request stayed at about 0.1 ms p95 across B3 to B5; one single-run heavy case (B5, case h) read about 6 percent slower at p50 on the candidate, not repeated.
- **Process gaps:** B2 ran the full checks on two candidates (`4c88a67`, then `9484a76`) before the later practice of one full run on a frozen SHA after the advisory review (B5); the clean-delivery check on the exact squash commit (`Full run: yes`) ran for every Tier 2 squash commit.

**What this does not claim:** that the viewer, a renderer or any consumer uses the new capabilities (none exists in the repository), that the crate is ready for third parties, or that the deferred features above are unnecessary.

## Addendum: roadmap stage 0a, schema validation and conformance foundation (2026-12-11)

**Status:** an addendum, not a tier closeout. It records the decisions of stage 0a of the owner's approved feature-complete roadmap (revision 1, with the corrections of 2026-12-10). That roadmap is the owner's document and is not reproduced here; where it and this record differ, the roadmap governs, and this record states only what stage 0a needed and what it built. The text above and below is unchanged.

**The three tiers, as they stand.** Tier 1 (the coordinate family) is complete (record of 2026-12-08). Tier 2 (the structure of time) is complete (record of 2026-12-09). Tier 3 of section 3 ("surface and later") is the open part; its item A2, pulse trains, shipped as contract 0.8 on `origin/main` (`9162421`), and the rest is sequenced by the approved roadmap, not by this file. The viewer has not adopted any operation after 0.1; that stays its own decision.

**Stage 0a builds** (all test-only or documentation; no shipped crate changes, no wire change):

- `crates/timetravel-conformance`: a test-only crate that checks all sixteen committed JSON Schemas (`grid-request-0.1`, `request-0.2` to `request-0.8`, `outcome-0.1` to `outcome-0.8`) with a pinned validator. They are valid Draft-07 documents, compile with no network, and are judged against positive and negative corpora generated at run time and specific to each version. Expectations come from the library and a literal version table in the test source, never from the validator under test.
- `scripts/differential.py`: a previous-release comparison of the command line tool over seeded mutated requests for all twelve operations. It is standard library only and is not part of `scripts/check.sh`; it runs at the freeze of each stage, against a build of the previous release made in a temporary worktree.
- The per-feature conformance checklist in the crate documentation, and this addendum.
- An earlier idea, a one-off comparison of an in-repo validator with a reference one, was dropped: the validator itself is the reference.

**Decision: the dependency (owner approved, 2026-12-10).** `jsonschema = { version = "=0.64.1", default-features = false }`, as a dev-dependency of `timetravel-conformance` and of nothing else. MIT-licensed, maintained, minimum Rust 1.85 (the toolchain is 1.93). Default features are off because they add network retrieval of remote schemas, which no check uses. The pin is exact; a new release is a deliberate change that needs approval. `Cargo.lock` gained 40 entries (the crate and 39 third-party packages, all under permissive licences) and no existing package changed version or checksum; the only edits to existing entries are three dependency lines that now name a version because a second version of `r-efi` and of `getrandom` is present. The validator is in no shipped dependency tree: the command line tool, the bridge and the viewer trees, and the contract's direct dependencies (`serde` and `serde_json`), are unchanged. The crate has an empty library, so `cargo build --workspace` does not compile the validator; `cargo test --workspace` and `cargo clippy --workspace --all-targets` do. The alternative, a small in-repo validator for the keywords the schemas use, was not needed.

**Cold cache.** With an empty cargo cache even `--offline` fails, because the registry index is missing, as it already does for today's dependencies. Run `cargo fetch --locked` once, online; after it `cargo test -p timetravel-conformance --offline --locked` and `cargo build --workspace --offline --locked` work. The step is documented (here and in the crate documentation), not scripted: `scripts/setup-tools.sh` and `scripts/check.sh` are unchanged.

**Decision: the runtime-case policy.** No fixture bytes are committed for these checks. Committed test data stays at the cap of 3,000,000 bytes and is not touched (2,990,126 bytes at A2, 9,874 spare; `check.sh` step 3c enforces only the cap). Every document is generated at run time from fixtures that are read and never written, and from cases built in the tests (the A2 pulse cases among them). A later stage prefers run-time cross-surface and compatibility cases to new committed files for the same reason.

**Decision: what a schema is held to.** A request or answer the library produces must validate (a schema stricter than the library is a defect; the one case found is the build-dependent `unsupported-version` error below). A feature a version does not have must be refused by that version's schema. A structural mutation the library refuses (a wrong type, a missing required member, an unknown member) and a substituted value it refuses (a value outside an enumeration, a bad spelling of a number, a number just outside a bound, an empty array) must be refused by the schema. A rule that `docs/wire-reference.md` lists under "What the schemas cannot express" is counted and printed, not asserted: the schemas are documentation of the wire, not a second decoder. The earlier statements in that file that the 0.6, 0.7 and 0.8 schemas are checked by no committed test are superseded for all sixteen files by this stage (one sentence in that file now says so).

**Sensitivity.** The tests were shown to be able to fail, and the check is committed (`crates/timetravel-conformance/tests/sensitivity.rs`). The first design did not notice a dropped `required` member or a widened enumeration, and a later review showed it also missed widened `note` and beat-note denominator enumerations unless a fixture happened to carry the value. The corpus now replaces a value by one the library refuses at every enumerated position (found by asking the library, not the schema), every string, every integer (just outside and on the bounds) and every array of a sample chosen to cover every member the corpus holds for each operation at each version. The sensitivity tests weaken in-memory copies of schemas and require the matching judgment to find something, with the unweakened control finding nothing: widened enumerations (`note`, beat-note denominator, `assign`, `frameRounding`, in 0.4, 0.5 and 0.8), loosened bounds (a maximum, a minimum and a minimum item count, in 0.3, 0.6 and 0.8), a dropped `required` member, an opened object, and two outcome weakenings. A widening by a value no test tries (one outside the pool of every enumerated word in the schemas, a list of near misses and the integers up to 70 and the round numbers above) cannot be noticed; that is the limit.

**Findings about the schemas** (recorded, none fixed here, since the schema files are unchanged by stage 0a):

- An `unsupported-version` error lists the versions of the build that made it. The smallest request that shows it is `{"version":"0.9"}`: this build answers with `"version":"0.1"` and `"supportedVersions":["0.1",...,"0.8"]`. `outcome-0.4` to `outcome-0.7` type `supportedVersions` as the versions up to their own, so they refuse the 0.8 build's error; `outcome-0.1` to `outcome-0.3` (a pattern only) and `outcome-0.8` accept it.
- Before 0.4 the outcome schemas type `version` only as a pattern, so an answer that names a later version validates against them; from 0.4 it is a list and a later version is refused.
- A request whose `span` is above the number of beat spans is refused by the library (`allowed-range`) and accepted by every request schema from 0.2 (the schema states only a minimum of 1); it is the one bound-rule gap the substitution checks count.
- A target that a request derives before bar 1 is `before-origin` below 0.6 whatever the request's spelling. That is a derived value a schema cannot express; 17 cases in the corpus show it.

**Apart from the one build-dependent `unsupported-version` case above, no schema was found stricter than the library.**

**Not claimed.** That the schemas describe every rule of the wire (the list above stays the limit); that the differential tool replaces the frozen baselines; or that stage 0a changes any behaviour of the contract, the engine or the viewer.

The review header below is unchanged from 2026-12-04.

---

**Reviewed:** commit `1e5d6a6` (2026-12-04). Every line reference points at that commit.

**Revision 2 (2026-12-04), after the owner accepted the direction.** Changes from the first version:

- **Inverse fixtures.** Shared exact fixtures now pin resolve and locate as inverses, in both directions, inside the 0.2 contract, although locate still ships in 0.3 (5.1, D13).
- **Compatibility with 0.1.** The claim is stated precisely, separating identified 0.1 requests from failures before the version is identified. D2 now recommends the rule that keeps the digest-frozen fixtures unchanged (5.0, D2).
- **Window counting.** Counting and enumeration are restricted to the window, with a fixture where the enclosing bar is too dense for a grid (5.6, D7).
- **Coincidence anchors.** Differently anchored cycles are stated as not covered (5.5, D8).
- **Release order.** The order now follows the brief's priority, with what the Seed Designer and Ratio Space can do after each release (section 7, D3).
- **Re-express.** It no longer returns a coordinate, so 0.2 needs no locate (5.7).

How to read it:

- **Seen** marks what I read in the repository, with the file and line.
- **Inferred** marks my reasoning from what I saw. Check it before relying on it.
- **Not determined** marks what the repository cannot settle.
- Verdicts are *confirmed*, *contradicted* or *unclear*.
- Sizes are relative: **S** is one engine module plus its contract types and tests, **M** is several modules or a contract mechanism, **L** changes the timeline model or every surface. I did not estimate time.

What I ran: two existing checks that are read-only and offline. `shasum -a 256 -c fixtures/compat/frozen-fixtures.sha256` passed (4 of 4), and `cargo tree --offline --locked` gave the dependency graph in 1.1. I did not run `scripts/check.sh` or `cargo test`, because both build into `target/` and `dist/`. The expected values in section 5 were worked by hand, and I re-checked the arithmetic with exact rational arithmetic outside the repository (Python's `fractions`), not with the engine.

## 1. Inventory

### 1.1 Workspace and crates

Seen: seven crates in one workspace ([`Cargo.toml:3`](../../Cargo.toml#L3)) at version 0.1.0, edition 2024, `rust-version = "1.93"` and `publish = false` ([`Cargo.toml:14`](../../Cargo.toml#L14)). The toolchain is pinned to 1.93.1 with rustfmt, clippy, llvm-tools-preview and the `wasm32-unknown-unknown` target ([`rust-toolchain.toml`](../../rust-toolchain.toml)). The workspace denies `unsafe_code` and every clippy warning. The engine and the contract also forbid unsafe code and deny `unwrap`, `expect`, `panic`, indexing and float arithmetic, and the engine denies unchecked arithmetic outside its unit tests ([`engine/src/lib.rs:122`](../../crates/timetravel-engine/src/lib.rs#L122)). `examples/rust-quickstart/` is a separate project outside the workspace.

| Crate | What it holds | `src` lines | Normal dependencies | Tests |
|---|---|---|---|---|
| `timetravel-contract` | Request, result and error types; limits; the one decoder; the encoder; fixture formats; the recorded-response lookup | 2,469 | serde 1.0.229, serde_json 1.0.154 | 74 |
| `timetravel-engine` | Exact arithmetic, timeline, range resolver, grid generator, `EngineApi` | 2,995 | contract, num-bigint =0.5.1 (tests only: num-rational 0.4.2) | 229 |
| `timetravel-cli` | The runner and the `timetravel` program | 793 | contract, engine | 53 |
| `timetravel-bridge` | `handleRequest(text)`, built as its own WebAssembly module | 336 | contract, engine, wasm-bindgen =0.2.130 (wasm32 only) | 9 |
| `timetravel-viewer-core` | The viewer's logic in plain Rust | 10,652 | contract | 585 |
| `timetravel-viewer` | The Leptos 0.8 page on Canvas 2D and its worker scripts | 4,229 | viewer-core, leptos, wasm-bindgen, web-sys, js-sys; contract with the `recorded` feature | 38 |
| `timetravel-measure` | Native timing, `cli_measure`, `compat_observe` | 3,200 | contract, engine | 32 |

Lines count `src/**/*.rs`. Tests count `#[test]` attributes in `src/` and `tests/`; doctests are not counted.

### 1.2 How a request is answered

Seen: one path serves all three surfaces. The CLI hands `answer_encoded` to its runner ([`cli/src/main.rs:20`](../../crates/timetravel-cli/src/main.rs#L20)). The bridge returns `encode_outcome(&answer_encoded(..))` ([`bridge/src/lib.rs:104`](../../crates/timetravel-bridge/src/lib.rs#L104)). `answer_encoded` is `decode_request` followed by `answer` ([`api.rs:381`](../../crates/timetravel-engine/src/api.rs#L381)). `answer` checks the fields in a fixed order ([`api.rs:573`](../../crates/timetravel-engine/src/api.rs#L573)) and then runs `Timeline::new`, `range::resolve`, `generator::plan` (the size guard, before any position exists), `GridPlan::expand` and `translate` ([`api.rs:630`](../../crates/timetravel-engine/src/api.rs#L630)).

### 1.3 Public and internal API

Seen ([`api.md`, "What is internal"](../api.md#what-is-internal); [`engine/src/lib.rs:98`](../../crates/timetravel-engine/src/lib.rs#L98)):

- **For consumers:** `api::{answer_typed, answer_encoded, answer, TypedGridRequest, TypedTempo, TypedMeter}`, `timeline::CountedNote` and `generator::FrameRounding`; the contract's result and error types, `encode_*`, `decode_outcome`, `decode_request`, `encode_request`, the versions and `limits`; `timetravel_bridge::{handle_request, start_failure_document}` and the WebAssembly export `handleRequest`; and the `timetravel` program.
- **Internal, though declared `pub`:** `exact`, `input`, `range`, most of `timeline` and `generator`, `ValidatedRequest`, `answer_with`, `map_exact_error` and the `force-wide` feature; in the contract, the `fixtures` module, `RecordedSet` and its kin, and the `ContractError` constructors. "Internal" is a documented status, not Rust visibility: `timetravel-measure` imports `timetravel_engine::exact::WIDE_FORCED` ([`measure/src/main.rs:43`](../../crates/timetravel-measure/src/main.rs#L43)).

### 1.4 Tests, fixtures and checks

Seen:

- **Fixtures.** `fixtures/grid/` holds 16 grid fixtures (a request and its expected outcome). The four from U1 are frozen by SHA-256; the reference model writes the other twelve, and a test fails if a committed file differs. `fixtures/raw/` holds 29 raw-input cases. `fixtures/matrix/` holds the 821-request matrix, its manifest and the 24,000/24,001 request. `fixtures/compat/` records what U1 answered, and `fixtures/viewer/` holds two pinned-tile fixtures. The formats are contract C4, parsed with `deny_unknown_fields` ([`contract/src/fixtures.rs`](../../crates/timetravel-contract/src/fixtures.rs)).
- **The independent reference model** ([`reference_model.rs:40`](../../crates/timetravel-engine/tests/reference_model.rs#L40)) uses `BigRational` and no engine code. The same file generates the matrix (`cases`, [:464](../../crates/timetravel-engine/tests/reference_model.rs#L464)) and the recorded fixtures (`recorded`, [:1054](../../crates/timetravel-engine/tests/reference_model.rs#L1054)).
- **Cross-surface tests.** [`agreement.rs`](../../crates/timetravel-cli/tests/agreement.rs) compares the library, the real program, the bridge's text entry and the compiled WebAssembly in Node, byte for byte. [`matrix.rs`](../../crates/timetravel-cli/tests/matrix.rs) is `#[ignore]`d and run by step 4c.
- **Tests that read the approved contract.** [`error_matrix.rs:29`](../../crates/timetravel-contract/tests/error_matrix.rs#L29) and [`vocabulary.rs:15`](../../crates/timetravel-contract/tests/vocabulary.rs#L15) parse `contract-summary.md` under `aidlc/`.
- **[`scripts/check.sh`](../../scripts/check.sh)** runs, in order:
  - 0 environment; 1 format; 2 lint, and 2b lint with `force-wide`;
  - 3 build with the shipped-build marker checks;
  - 3b dependency confinement: num-bigint may be named only in [`exact_wide.rs`](../../crates/timetravel-engine/src/exact_wide.rs) ([:530](../../scripts/check.sh#L530));
  - 3c committed test data at most 2,000,000 bytes ([:635](../../scripts/check.sh#L635)); 633,220 bytes are used today;
  - 4 tests and the real-trap check, and 4b the engine tests with `force-wide`;
  - 4c the cross-surface matrix with declared test counts ([:695](../../scripts/check.sh#L695));
  - 5 line coverage of at least 80% ([:76](../../scripts/check.sh#L76)), measured on the engine and the contract only ([:96](../../scripts/check.sh#L96)).
- **Other scripts.** `setup-tools.sh` with `tool-versions.env`, `build-bridge-module.sh`, `wasm-agreement.mjs`, `wasm-guard-check.{sh,mjs}`, `verify-clean-checkout.sh` (the delivery check), `check-recorded.sh`, `check-shipped-markers.sh` and `measure-bridge-wide.sh`, with tests for three of them.

### 1.5 Contract documents

Seen:

- **Approved:**
  - [`contract-summary.md`](../../aidlc/spaces/default/intents/261130-time-grid-engine/inception/contract-design/contract-summary.md): C1 messages and the shared decoder, C2 the CLI process, C3 the bridge, C4 recorded files. Versioning is at [:616](../../aidlc/spaces/default/intents/261130-time-grid-engine/inception/contract-design/contract-summary.md#L616).
  - [`contract-design-questions.md`](../../aidlc/spaces/default/intents/261130-time-grid-engine/inception/contract-design/contract-design-questions.md): the owner's answers, Q1 to Q19.
  - [`decisions.md`](../../aidlc/spaces/default/intents/261130-time-grid-engine/inception/domain-design/decisions.md): ADR-001 to ADR-009.
  - [`requirements.md`](../../aidlc/spaces/default/intents/261130-time-grid-engine/inception/requirements-analysis/requirements.md): the out-of-scope list is at [:174](../../aidlc/spaces/default/intents/261130-time-grid-engine/inception/requirements-analysis/requirements.md#L174).
- **As built:** [`wire-reference.md`](../wire-reference.md), with the four recorded differences X1 to X4 ([:437](../wire-reference.md#L437)); the draft-07 schemas in [`docs/schema/`](../schema/); and [`api.md`](../api.md).
- **Two AI-DLC intents, both complete:** `time-grid-engine` (scope mvp) and `public-api-docs` (scope bugfix).

### 1.6 The viewer

Seen:

- A Leptos client-side app drawing on Canvas 2D ([`viewer/src/lib.rs`](../../crates/timetravel-viewer/src/lib.rs)). The page crate holds the app, drawing, pointer handling, a scheduler and the bridge guard.
- `timetravel-viewer-core` holds the logic: the grid session, the planner and its estimate, tiles, the viewport, navigation, the inspector, the drawing plan, messages, settings, rows and its own exact `Ratio` type.
- The engine runs in a module Web Worker (`bridge-worker*.js`) as its own WebAssembly module: 311,899 bytes in `dist/viewer/bridge/`, against 1,268,050 bytes for the viewer's own module.
- Three builds: shipped, `measure` and `recorded`. `check.sh` proves the shipped build carries no measurement or recorded markers.
- The viewer asks for windows of bars sized by its own budget of 10,000 estimated positions ([`estimate.rs:18`](../../crates/timetravel-viewer-core/src/estimate.rs#L18)).

## 2. Verified and contradicted beliefs

### 2.1 The beliefs of the brief's section 3

| # | Belief | Verdict | Seen | Note |
|---|---|---|---|---|
| B1 | The crates; Rust 1.93; edition 2024; `publish = false` | confirmed | [`Cargo.toml:3`](../../Cargo.toml#L3), [:14](../../Cargo.toml#L14); the toolchain pins 1.93.1 | |
| B2 | The request fields; no operation field; unknown fields refused; each request has its own bar 1 and one tempo | confirmed | The three allow-lists ([`decode.rs:39`](../../crates/timetravel-contract/src/decode.rs#L39)); the unknown-field check ([:270](../../crates/timetravel-contract/src/decode.rs#L270)); one tempo, meter and sample rate ([`timeline.rs:104`](../../crates/timetravel-engine/src/timeline.rs#L104)); bar b starts at (b − 1) × bar length ([`range.rs:185`](../../crates/timetravel-engine/src/range.rs#L185)); 6 + 6 tempo digits ([`limits.rs:35`](../../crates/timetravel-contract/src/limits.rs#L35)) | `dotted` and `frameRounding` are optional; `divisions` is required but may be empty |
| B3 | The result fields | confirmed | [`result.rs:180`](../../crates/timetravel-contract/src/result.rs#L180), [:132](../../crates/timetravel-contract/src/result.rs#L132), [:163](../../crates/timetravel-contract/src/result.rs#L163) | A result also has `kind` and `version` ([:201](../../crates/timetravel-contract/src/result.rs#L201)). Ruler points carry `nearestFrame` when asked, but never `elapsedSeconds` ([:51](../../crates/timetravel-contract/src/result.rs#L51)) |
| B4 | Coordinates are bar + span + fraction; positions are frame + remainder, remainder in [0, 1) | confirmed | [`result.rs:63`](../../crates/timetravel-contract/src/result.rs#L63), [:38](../../crates/timetravel-contract/src/result.rs#L38); floor and Euclidean remainder in [`exact.rs:357`](../../crates/timetravel-engine/src/exact.rs#L357) | |
| B5 | `divisions: []` is valid and still returns the ruler | confirmed | [`generator.rs:166`](../../crates/timetravel-engine/src/generator.rs#L166); [`one-bar-no-divisions.json`](../../fixtures/grid/one-bar-no-divisions.json) | |
| B6 | The limits | confirmed, wording narrowed | [`limits.rs:20`](../../crates/timetravel-contract/src/limits.rs#L20) to :57 | The 64 divisions are counted as supplied, before duplicates are removed ([:48](../../crates/timetravel-contract/src/limits.rs#L48)). The 2^127 − 1 bound applies to each reduced integer component of an exact result; intermediates may exceed it on the wide path ([`exact.rs:1`](../../crates/timetravel-engine/src/exact.rs#L1), [`exact_wide.rs:74`](../../crates/timetravel-engine/src/exact_wide.rs#L74)). Six more limits exist: tempo digits (6 and 6); sample rate, start bar and division (1,000,000 each); and nesting depth (64) |
| B7 | The `exact` module is internal | confirmed, as a documented status | [`exact.rs:1`](../../crates/timetravel-engine/src/exact.rs#L1); [`lib.rs:98`](../../crates/timetravel-engine/src/lib.rs#L98) | It is declared `pub` ([`lib.rs:137`](../../crates/timetravel-engine/src/lib.rs#L137)) and imported by `timetravel-measure` |
| B8 | The viewer is verified only in headless Chrome, partly in Firefox, and not in Safari | confirmed from the record (not re-run) | [`browser-support.md:11`](../browser-support.md#L11), [:16](../browser-support.md#L16), [:17](../browser-support.md#L17) | Firefox 160 headless ran 23 of 26 checks at Bolt 2 and was not re-run for Bolts 3 to 8 |

The brief's section 2 also says that an exact half goes to the later frame and that ranges are half-open. Both are confirmed ([`exact.rs:296`](../../crates/timetravel-engine/src/exact.rs#L296); [`range.rs:245`](../../crates/timetravel-engine/src/range.rs#L245)).

### 2.2 The questions of the brief's section 5

**Q1. Are beat spans split linearly, as start + f × (end − start)? Confirmed.**

Seen:

- A beat span lasts W × g ÷ d frames, where W is the whole note, g the span's grouping entry and d the meter denominator ([`timeline.rs:168`](../../crates/timetravel-engine/src/timeline.rs#L168)).
- In each bar, the first span starts at (b − 1) × B ([`range.rs:193`](../../crates/timetravel-engine/src/range.rs#L193)). Each span ends at its start plus its length, and that end is the next span's start ([`range.rs:199`](../../crates/timetravel-engine/src/range.rs#L199)).
- A tick is at span start + fraction × span length ([`generator.rs:434`](../../crates/timetravel-engine/src/generator.rs#L434)). Since end − start is exactly the length, every tick is start + f × (end − start).
- `build_position` ([`generator.rs:427`](../../crates/timetravel-engine/src/generator.rs#L427)) accepts any exact fraction; only its caller restricts it to j/d ([`generator.rs:414`](../../crates/timetravel-engine/src/generator.rs#L414)).
- The reference model uses the same formula, independently ([`reference_model.rs:319`](../../crates/timetravel-engine/tests/reference_model.rs#L319)).

Inferred: resolving any fraction inside a span is the same computation. Because the arithmetic is exact, the result does not depend on the order of operations. A new operation therefore agrees with the grid on every shared point by mathematics, not because it shares code. The only possible failure is a reduced result above 2^127 − 1 (see Q2 and D4).

**Q2. How is `exact` structured, and what would extracting it take? Structure confirmed; the cost of extraction is inferred.**

Seen:

- **Types.** `ExactFraction { numerator: i128, denominator: i128 }` has private fields and is always in lowest terms with a positive denominator ([`exact.rs:67`](../../crates/timetravel-engine/src/exact.rs#L67)). There is also `FramePosition { frame, remainder }` ([:347](../../crates/timetravel-engine/src/exact.rs#L347)), the error enum `ExactError { Overflow, DivisionByZero, Negative }`, and `MAX_MAGNITUDE = i128::MAX` ([:25](../../crates/timetravel-engine/src/exact.rs#L25)).
- **Width.** Each operation first tries checked 128-bit arithmetic. When a step overflows, it repeats the operation on `num-bigint` in the private child module `exact_wide.rs` ([`exact.rs:21`](../../crates/timetravel-engine/src/exact.rs#L21); [`exact_wide.rs:99`](../../crates/timetravel-engine/src/exact_wide.rs#L99), [:107](../../crates/timetravel-engine/src/exact_wide.rs#L107)). It then reduces the result and applies the bound to the reduced form ([`exact_wide.rs:74`](../../crates/timetravel-engine/src/exact_wide.rs#L74)). Comparison never cross-multiplies ([`exact.rs:319`](../../crates/timetravel-engine/src/exact.rs#L319)).
- **Rounding.** `floor` ([:273](../../crates/timetravel-engine/src/exact.rs#L273)), `ceil` ([:282](../../crates/timetravel-engine/src/exact.rs#L282)) and `nearest`, where an exact half goes to the greater value ([:296](../../crates/timetravel-engine/src/exact.rs#L296)). On positions: `from_fraction` (floor plus remainder; it refuses negative values, [:357](../../crates/timetravel-engine/src/exact.rs#L357)), `frames` ([:390](../../crates/timetravel-engine/src/exact.rs#L390)) and `nearest_frame` ([:404](../../crates/timetravel-engine/src/exact.rs#L404)).
- **Dependencies.** Only the standard library and num-bigint; nothing from the timeline, range, generator or contract. The `force-wide` feature and its marker string are at [`exact_wide.rs:26`](../../crates/timetravel-engine/src/exact_wide.rs#L26).

Inferred, what extraction takes:

1. Move `exact.rs`, `exact_wide.rs` and `tests/exact.rs` into a new crate that depends on num-bigint.
2. Move `force-wide` into that crate, and forward it from the engine and from `timetravel-measure`.
3. Update `check.sh`:
   - the rule that only one named file may use num-bigint ([:530](../../scripts/check.sh#L530));
   - the tree check that num-bigint is reached only through the engine;
   - the `force-wide` feature and marker proofs;
   - the coverage package list and ignore pattern ([:96](../../scripts/check.sh#L96)), so that the 80% floor still covers the new crate.
4. Settle a public API:
   - names (`nearest` means "an exact half goes toward +∞");
   - display and parsing of canonical text;
   - negation, absolute value and reciprocal;
   - gcd and lcm of fractions, which coincidence needs (5.5);
   - a signed `FramePosition` if pre-roll is built.
5. Give the crate its own stability promise.

Size: S for the move, M with the API work. The viewer's `Ratio` ([`ratio.rs`](../../crates/timetravel-viewer-core/src/ratio.rs)) is a second, narrower implementation: it has no wide path and returns `None` when an intermediate overflows. It could switch to the extracted crate, but the cost in viewer WebAssembly size is not determined.

**Q3. Where is the single rounding rule, and is it reused for ruler boundaries, ticks and `nearestFrame`? Confirmed.**

Seen:

- The nearest-frame rule is written once, in `ExactFraction::nearest` ([`exact.rs:296`](../../crates/timetravel-engine/src/exact.rs#L296)). It is applied through `FramePosition::nearest_frame` ([:404](../../crates/timetravel-engine/src/exact.rs#L404)) to ticks ([`generator.rs:440`](../../crates/timetravel-engine/src/generator.rs#L440)) and to every bar and span boundary of the ruler ([`api.rs:675`](../../crates/timetravel-engine/src/api.rs#L675)).
- The two other whole-frame conversions are each written once too:
  - floor, for a frame address ([`exact.rs:273`](../../crates/timetravel-engine/src/exact.rs#L273), [:357](../../crates/timetravel-engine/src/exact.rs#L357)), with the next frame up for `frames` ([:390](../../crates/timetravel-engine/src/exact.rs#L390));
  - ceiling, for range bounds ([`range.rs:245`](../../crates/timetravel-engine/src/range.rs#L245)).
- Two separate copies of a rounding rule exist:
  - the reference model's own floor(x + 1/2) ([`reference_model.rs:142`](../../crates/timetravel-engine/tests/reference_model.rs#L142)), independent by design;
  - the viewer's display rounding, "half up (half away from zero when negative)" ([`ratio.rs:138`](../../crates/timetravel-viewer-core/src/ratio.rs#L138)). For negative values this is not the engine's rule.

Inferred: each new operation should say which of the three conversions it uses: floor, ceiling, or nearest with halves going later. The viewer's display rule disagrees with the engine only for negative values, which do not exist yet but would with pre-roll.

**Q4. How does the decoder refuse unknown fields, how are error codes and rules defined, and what is the smallest change that lets a request name an operation? The mechanism is confirmed; the change is inferred.**

Seen:

- The decoder has three fixed allow-lists ([`decode.rs:39`](../../crates/timetravel-contract/src/decode.rs#L39) to :51).
- Checks run in this order: the document ([:164](../../crates/timetravel-contract/src/decode.rs#L164)), the root object, the version ([:246](../../crates/timetravel-contract/src/decode.rs#L246)), unknown fields ([:270](../../crates/timetravel-contract/src/decode.rs#L270); the root in document order, then `tempo`, then `meter`) and the field shapes ([:313](../../crates/timetravel-contract/src/decode.rs#L313)).
- Codes are the `ErrorCode` enum ([`error.rs:17`](../../crates/timetravel-contract/src/error.rs#L17)); `not-yet-supported` is reserved and never returned ([:51](../../crates/timetravel-contract/src/error.rs#L51)). An error is an `ErrorBody` ([:96](../../crates/timetravel-contract/src/error.rs#L96)).
- Rule names are strings set by the constructors in `messages.rs`, and every constructor writes `version: CURRENT_VERSION` ([`messages.rs:94`](../../crates/timetravel-contract/src/messages.rs#L94)).
- The engine has its own `Rule` and `LimitName` enums ([`input.rs:100`](../../crates/timetravel-engine/src/input.rs#L100), [:117](../../crates/timetravel-engine/src/input.rs#L117)), mapped to the contract's errors in `reject` ([`api.rs:510`](../../crates/timetravel-engine/src/api.rs#L510)).

Inferred, the smallest change:

1. Add `"0.2"` to `SUPPORTED_VERSIONS` ([`version.rs:33`](../../crates/timetravel-contract/src/version.rs#L33)).
2. After the version check, read an optional `operation` string and choose the allow-list by version and operation. A 0.1 request then still refuses `operation` as an unknown field.
3. Make `GridRequest` one variant of a request enum, and make `Outcome` ([`result.rs:201`](../../crates/timetravel-contract/src/result.rs#L201)) an enum over the result kinds.
4. Generalize `encode_outcome` ([`encode.rs:103`](../../crates/timetravel-contract/src/encode.rs#L103)), the CLI runner's engine type ([`runner.rs:129`](../../crates/timetravel-cli/src/runner.rs#L129), [:172](../../crates/timetravel-cli/src/runner.rs#L172)) and the bridge call ([`bridge/src/lib.rs:104`](../../crates/timetravel-bridge/src/lib.rs#L104)).

The change also needs:

- a decision on the error `version` (X3; see D2);
- a fix to the fallback error text, which hard-codes 0.1 ([`encode.rs:22`](../../crates/timetravel-contract/src/encode.rs#L22));
- new schema files;
- new rows in `contract-summary.md`, because two tests parse it (R1).

Section 5.0 gives the design.

**Q5. How are the fixtures, the reference model and `check.sh` organised, and where would tests of new operations go? The organisation is confirmed (see 1.4); the placement is inferred.**

Inferred, for each new operation:

- **Unit tests:** `crates/timetravel-engine/tests/<operation>.rs`.
- **The model:** a `BigRational` function beside `model::solve` in `reference_model.rs`, compared with the engine on both entry paths, as for the grid.
- **Shared cases:** a new section of `cases`, written to `fixtures/matrix/`. The manifest's `requestForm` says "version 0.1" today ([`manifest.json:5`](../../fixtures/matrix/manifest.json#L5)).
- **Recorded examples:** `fixtures/<operation>/*.json` in the C4 `RecordedExample` shape, which is generic over request and outcome; `Outcome` must learn the new kinds. A separate folder keeps them out of the viewer's recorded set, which is built from `fixtures/grid/` and `fixtures/viewer/` ([`viewer/build.rs:5`](../../crates/timetravel-viewer/build.rs#L5)).
- **Error cases:** one raw-input case in `fixtures/raw/` for each new rule and limit, because `error_matrix.rs` requires a case for every documented entry.
- **Agreement:** `agreement.rs` and `matrix.rs`, extended to the new kinds.
- **Round-trip properties:** seeded tests in the model file, like the existing seeded set. The workspace has no property-testing crate.

**Q6. How do the CLI, bridge and library share code, and what keeps their answers identical? Confirmed.**

Seen:

- All three use the one path in 1.2.
- One encoder writes compact JSON in struct field order ([`encode.rs:26`](../../crates/timetravel-contract/src/encode.rs#L26), [:33](../../crates/timetravel-contract/src/encode.rs#L33), [:88](../../crates/timetravel-contract/src/encode.rs#L88)).
- The byte cap is enforced three times: by the runner while reading ([`runner.rs:35`](../../crates/timetravel-cli/src/runner.rs#L35)), by the bridge on the UTF-8 length ([`bridge/src/lib.rs:101`](../../crates/timetravel-bridge/src/lib.rs#L101)) and again by the decoder ([`decode.rs:351`](../../crates/timetravel-contract/src/decode.rs#L351)).
- What keeps the answers identical is that single path plus these tests:
  - `agreement.rs`: four surfaces, byte for byte, anchored to the fixtures;
  - `matrix.rs`: 821 requests on three surfaces;
  - `fixtures.rs` and `compat.rs`;
  - the reference model, compared with the library on both entry paths.

Inferred: the surfaces differ only in the CLI's trailing newline and in the medium (standard output or standard error, or a return value). A new operation inherits this agreement if it enters through the same encoded entry.

**Q7. Does the `unavailableSpans` rule match what an audio renderer needs? Confirmed as implemented; it only partly fits a renderer (inferred).**

Seen: a division is unavailable in a span when its step is shorter than one frame ([`generator.rs:468`](../../crates/timetravel-engine/src/generator.rs#L468)), so a step of exactly one frame is available. There is one entry per division and span number, always with the reason `step-shorter-than-one-frame` ([`api.rs:740`](../../crates/timetravel-engine/src/api.rs#L740)).

Inferred:

- The one-frame rule gives each tick of a division its own frame: if the step is at least 1, floor(t + step) ≥ floor(t) + 1, and the same holds for the nearest frame. Event scheduling needs exactly this.
- A periodic signal needs more. A cycle shorter than 2 frames is above the Nyquist frequency and aliases. A cycle of exactly 2 frames is the Nyquist frequency itself, where the samples of a sine depend on its phase. Today a step between 1 and 2 frames is reported available.
- Proposal: keep the rule, which is about addressing and purely about time. Add a caller-chosen exact minimum step (A5) and a `cycleFrames` field in phase results (5.4), so that a renderer can apply 2 frames, or more, without arithmetic of its own.

**Q8. Does a floating-point number enter an exact path anywhere? Confirmed: no.**

Seen:

- There is no `f32` or `f64` in the source of the engine, contract, CLI or bridge.
- Float arithmetic is denied in the engine ([`engine/src/lib.rs:128`](../../crates/timetravel-engine/src/lib.rs#L128)) and the contract ([`contract/src/lib.rs:82`](../../crates/timetravel-contract/src/lib.rs#L82)).
- The decoder keeps every number as its token text ([`decode.rs:157`](../../crates/timetravel-contract/src/decode.rs#L157)) and reads integers digit by digit ([`number.rs:22`](../../crates/timetravel-contract/src/number.rs#L22)). Tempo text becomes its digits over a power of ten ([`timeline.rs:249`](../../crates/timetravel-engine/src/timeline.rs#L249)).
- The contract crate uses serde_json without the `arbitrary_precision` feature and never parses a number into a float.
- In the viewer, floats appear only at pixels:
  - `Ratio::to_f64` is the one conversion from an exact value ([`ratio.rs:133`](../../crates/timetravel-viewer-core/src/ratio.rs#L133)).
  - Pointer coordinates are floored to whole pixels ([`hit.rs:260`](../../crates/timetravel-viewer-core/src/hit.rs#L260)).
  - Hit testing turns a float pixel into an exact time at a thousandth of a pixel ([`hit.rs:176`](../../crates/timetravel-viewer-core/src/hit.rs#L176)).
  - Requests are built from whole bar numbers ([`planner.rs:31`](../../crates/timetravel-viewer-core/src/planner.rs#L31) to :45).

Inferred: no float reaches an engine request. The one conversion from a float to an exact value is in hit testing, where an approximate result is acceptable.

### 2.3 Further findings in the code

**F1. The viewer re-derives time arithmetic.** Seen:

- `bar_of` finds the bar that holds an exact time ([`estimate.rs:146`](../../crates/timetravel-viewer-core/src/estimate.rs#L146)).
- `range_extent` multiplies a bar length by a bar count ([`estimate.rs:138`](../../crates/timetravel-viewer-core/src/estimate.rs#L138)).
- `estimate` gives an upper bound on positions, checked against the viewer's own budget ([`estimate.rs:58`](../../crates/timetravel-viewer-core/src/estimate.rs#L58)).
- `is_eligible` works out the pixel spacing of a division ([`planner.rs:311`](../../crates/timetravel-viewer-core/src/planner.rs#L311)).
- `member_request` fetches a whole bar to learn whether one division reaches the selected tick, and gives up when that bar is over budget ([`planner.rs:615`](../../crates/timetravel-viewer-core/src/planner.rs#L615)).

ADR-006 rejects "a viewer that recomputes positions or memberships" ([`decisions.md:51`](../../aidlc/spaces/default/intents/261130-time-grid-engine/inception/domain-design/decisions.md#L51)). Inferred: these are the first consumer's workarounds for operations the engine lacks: locate, count and membership.

**F2. Two exact-fraction types exist:** the engine's `ExactFraction` and the viewer's `Ratio`.

**F3. A negative position surfaces as an internal failure.** Seen: `from_fraction` refuses negative values ([`exact.rs:357`](../../crates/timetravel-engine/src/exact.rs#L357)), and `map_exact_error` maps `Negative` to `engine-failure` ([`api.rs:413`](../../crates/timetravel-engine/src/api.rs#L413)).

**F4. The error version is fixed.** Every error carries `CURRENT_VERSION` ([`messages.rs:94`](../../crates/timetravel-contract/src/messages.rs#L94)), and the encoder's fallback text hard-codes 0.1 ([`encode.rs:22`](../../crates/timetravel-contract/src/encode.rs#L22)). This is harmless with one supported version and a blocker with two (D2).

**F5. Ruler boundaries have no `elapsedSeconds`,** while positions do ([`result.rs:51`](../../crates/timetravel-contract/src/result.rs#L51) against [:132](../../crates/timetravel-contract/src/result.rs#L132)).

**F6. The approved contract already allows negative exact values.** It writes canonical decimal strings with "no sign for non-negative values" ([`contract-summary.md:29`](../../aidlc/spaces/default/intents/261130-time-grid-engine/inception/contract-design/contract-summary.md#L29)). The wire reference says "no sign" ([`wire-reference.md:26`](../wire-reference.md#L26)), because 0.1 has no negative values.

**F7. Two tests read the approved `contract-summary.md`** ([`error_matrix.rs:29`](../../crates/timetravel-contract/tests/error_matrix.rs#L29), [`vocabulary.rs:15`](../../crates/timetravel-contract/tests/vocabulary.rs#L15)). Every new rule and limit must first be approved there.

**F8. Two checks run outside `check.sh`:** the quickstart and the check of the schemas against the fixtures ([`api.md`](../api.md#quickstart-rust); [`wire-reference.md`, "The schema files"](../wire-reference.md#the-schema-files)).

Not determined:

- whether `cargo test` and `check.sh` pass at `1e5d6a6` (not run; the AI-DLC record says Build and Test was approved);
- whether `dist/` matches this commit (it was built locally before this review);
- what num-bigint would add to the viewer's WebAssembly size.

## 3. Assessment of planned features

### Tier 1: the coordinate family

All six features need the operation envelope (Tier 3, item 1) first, and all share the conventions of 5.0.

| Feature | Where it would live | Reuses | Size | Contract and version | New limits and rules | Risks |
|---|---|---|---|---|---|---|
| Resolve | Engine `resolve.rs`, contract request and result types, an `api` entry | `Timeline` span lengths; the span starts of `build_bar` ([`range.rs:190`](../../crates/timetravel-engine/src/range.rs#L190)); the formula of `build_position` ([`generator.rs:427`](../../crates/timetravel-engine/src/generator.rs#L427)); `FramePosition` and `nearest_frame`; `check_divisions` and availability, for membership | S | The minor version that adds the envelope; result kind `resolve-result` | `points-per-request`, `bar-number`; `decimal-text`, and `allowed-range` on new fields | Caller-chosen denominators can reach the 2^127 − 1 bound (D4) |
| Locate and quantize | Engine `locate.rs` | `floor` and comparison from `exact`; `Timeline`. Per division, the two neighbouring ticks floor(x·d)/d and ceil(x·d)/d, not `build_pattern` | M | Kind `locate-result` | `item-form`; `bar-number` on the located bar | The tie rule across span and bar lines; spans where no division is available. A pattern holds one entry per tick, so a large available division can exceed the 200,000-position budget ([`generator.rs:384`](../../crates/timetravel-engine/src/generator.rs#L384)), although quantize needs only the neighbouring ticks (R5) |
| Offset | Engine `offset.rs` | Resolve and locate | M | Kind `offset-result` | `before-origin`; `allowed-value` for the unit | What "a beat" means in an uneven meter must be named (D6) |
| Phase and coincidence | Engine `cycle.rs`; gcd and lcm of fractions added to `exact` | Resolve | M | Kinds `phase-result` and `coincidence-result` | `cycles-per-request`, `coincidence-count`, `unit-mix`; `greater-than-zero` for cycle lengths | Span-count cycles in an uneven meter have no constant length in frames; starting offsets per cycle are deferred (D8); "phase alignment" was out of scope (D9) |
| Window | Engine `window.rs` | The grid's merge, restricted to the clipped part of each span the window touches, and `plan`'s budget ([`generator.rs:578`](../../crates/timetravel-engine/src/generator.rs#L578)) for spans wholly inside it (5.6) | M | Kind `window-result` | `positions`, counted only over the window's own ticks; `bar-number`; `allowed-range` | Membership by exact time and by nearest frame both tile the timeline, but they differ (D7) |
| Re-express | Engine `rates.rs` | Resolve; time × target rate ÷ source rate | S | Kind `reexpress-result` | `sample-rates-per-request` | None found |

### Tier 2: structure of time

| Feature | Where | Reuses | Size | Contract and version | Limits and rules | Risks |
|---|---|---|---|---|---|---|
| Tempo and meter maps | `Timeline` becomes a list of segments; every operation is affected | `exact`, the range resolver and the patterns, per segment | L | A new optional field (such as `changes`) in a new minor version. An `unavailableSpans` entry applies to "every bar of the range" ([`contract-summary.md:269`](../../aidlc/spaces/default/intents/261130-time-grid-engine/inception/contract-design/contract-summary.md#L269)), which stops being true across a change, so its meaning changes | A limit on segments per request. The magnitude analysis must be redone, because each join adds a length with its own denominator, and the denominators multiply | Out of scope by the owner's decision ([`requirements.md:177`](../../aidlc/spaces/default/intents/261130-time-grid-engine/inception/requirements-analysis/requirements.md#L177); intent capture [Q5](../../aidlc/spaces/default/intents/261130-time-grid-engine/ideation/intent-capture/intent-capture-questions.md#L57)). The viewer assumes one bar length ([`estimate.rs:138`](../../crates/timetravel-viewer-core/src/estimate.rs#L138)). Recorded fixtures |
| Exact rational tempo | `parse_tempo` ([`timeline.rs:249`](../../crates/timetravel-engine/src/timeline.rs#L249)) and the decoder | Everything else | S–M | A second tempo spelling (`p/q`, or a `ratio` object) in a new version | Digit limits on p and q. The contract's magnitude figure (6.2 × 10^22, [`contract-summary.md:31`](../../aidlc/spaces/default/intents/261130-time-grid-engine/inception/contract-design/contract-summary.md#L31)) assumed a decimal tempo | One tempo with two spellings: the recorded lookup keys on the tempo text as written ([`contract-summary.md:689`](../../aidlc/spaces/default/intents/261130-time-grid-engine/inception/contract-design/contract-summary.md#L689)) |
| Pre-roll and negative positions | `FramePosition`, the range resolver, the contract, the viewer | Floor and nearest already work for negative values | M–L | Signed frame strings, which the approved text already allows (F6). A decision on bar numbering: bar 0 and below, a moved origin, or an anacrusis | `before-origin` disappears for offsets | Negative values map to `internal-failure` today (F3). `bar_of` returns nothing for a negative offset ([`estimate.rs:146`](../../crates/timetravel-viewer-core/src/estimate.rs#L146)). The viewer's display rounding differs (Q3) |
| Public exact crate | A new crate, `crates/timetravel-exact` | `exact.rs`, `exact_wide.rs`, `tests/exact.rs` | S–M | None (Rust only) | None | `check.sh` steps 3b and 5 name the engine's file and package (Q2) |

### Tier 3: surface and later

| Feature | Size | Assessment |
|---|---|---|
| A named-operation envelope | M | The prerequisite for every other new operation; the design is in 5.0. Put a field in the request document rather than adding separate entry points: separate CLI entry points would reverse the owner's no-argument rule (C2, [`contract-summary.md:628`](../../aidlc/spaces/default/intents/261130-time-grid-engine/inception/contract-design/contract-summary.md#L628); [NFR10.1](../../aidlc/spaces/default/intents/261130-time-grid-engine/construction/u3-surfaces/nfr-requirements/security-requirements.md#L27)), and the bridge contract is one call with one document (C3, [`contract-summary.md:641`](../../aidlc/spaces/default/intents/261130-time-grid-engine/inception/contract-design/contract-summary.md#L641)) |
| Batching, size caps and compact output | M–L | A result at the positions limit is 54 to 60 MB and needs about 250 MiB of WebAssembly memory ([`wire-reference.md:399`](../wire-reference.md#L399)). The CLI builds the whole result before it writes, at 255 to 281 MiB at peak ([`README.md:256`](../../README.md#L256)). Start with the cheapest tools: an exact count (A1), the window operation (paging by frames) and a cap the caller sets. Compact output that drops derivable fields is safe: `frames` follows from `time`, and `elapsedSeconds` from `time` and the sample rate. An encoding as patterns plus bar offsets would push time arithmetic back onto consumers. A batch document needs an outcome per item, which the all-or-nothing rule of 0.1 does not have (D5) |
| Multi-timeline alignment and tempo ramps | L | Inferred: if beat duration is linear in beat position (the brief's case), time is a quadratic in beat position. Resolve is then exact, and only the inverse operations (locate, window and quantize) need a square root, and so bounds. If tempo is linear in time, beat position is a quadratic in time, so the directions swap: locate is exact and resolve needs the square root. If tempo is linear in beat position, time is a logarithm of beat position and neither direction is exact. Decide which ramp shape to support, the bounds format and the precision before building. Aligning two timelines that share a sample rate and an origin is locate on one after resolve on the other; it needs only an origin-offset field |

## 4. Additional features (ranked)

The test for each: it is exact, purely about time, used by several consumers, and expensive or error-prone to reimplement.

| Rank | Feature | Consumers | Evidence | Size |
|---|---|---|---|---|
| A1 | An exact tick count without expanding the grid (`count`) | The viewer, the renderer (block sizing), exporters, any interface that pages | `plan` already computes exact totals per bar ([`generator.rs:578`](../../crates/timetravel-engine/src/generator.rs#L578), [:511](../../crates/timetravel-engine/src/generator.rs#L511)), but no entry exposes them. The viewer keeps its own upper-bound estimate and budget ([`estimate.rs:58`](../../crates/timetravel-viewer-core/src/estimate.rs#L58)). The positions error says only "more than 200000" ([`messages.rs:476`](../../crates/timetravel-contract/src/messages.rs#L476)) | S |
| A2 | Pulse trains: the ticks of a rational cycle that crosses spans (a half-note triplet, 3 over 2 beats, 7 in a bar) | The rhythm generator, ratio space, the seed designer | The generator divides each span on its own ([`generator.rs:384`](../../crates/timetravel-engine/src/generator.rs#L384), [:534](../../crates/timetravel-engine/src/generator.rs#L534)), so a cycle across span boundaries cannot be requested. Neither the Seed Designer nor Ratio Space needs it for a first milestone (section 7); it is the next feature both would use after 0.4 | M |
| A3 | A conformance suite and round-trip properties | Every consumer, and any second implementation | The model and the matrix cover the grid only (`reference_model.rs`; [`manifest.json:5`](../../fixtures/matrix/manifest.json#L5) says "version 0.1"). There is no property-testing crate, but the seeded-generator pattern exists | M |
| A4 | MIDI ticks (PPQ) as a unit | Analysis (MIDI onsets), exporters (MIDI files), the rhythm generator | Not in the code: the only note unit is `CountedNote`. Ticks = whole notes × 4 × PPQ, exactly, and quantizing to whole ticks uses the same tie rule | S–M |
| A5 | A minimum step chosen by the caller | The renderer (2 frames for periodic signals), the seed designer, the viewer (its minimum pixel gap) | The threshold is fixed at one frame ([`generator.rs:468`](../../crates/timetravel-engine/src/generator.rs#L468)), and the viewer has its own spacing rule ([`planner.rs:311`](../../crates/timetravel-viewer-core/src/planner.rs#L311)) | S |
| A6 | The whole-frame loop length | The seed designer (seamless loops), the renderer (wavetables) | The smallest number of cycles that lasts a whole number of frames is the denominator of the cycle length in frames: trivial exactly, easy to get wrong in floats. Report it in phase and coincidence results | S |
| A7 | Timecode labels: SMPTE, including 30000/1001 drop-frame, and CD frames | Exporters, song structure | Not in the code; the brief's exporters need it. Frame rates are rational and drop-frame is a counting rule, so it is exact | M |
| A8 | One Rust facade crate with a stability promise | Every Rust consumer | Today two crates must be pinned to one revision and no stability is promised ([`api.md`](../api.md#compatibility-and-toolchain)); internal modules are `pub` (B7) | S–M |
| A9 | `elapsedSeconds` on ruler boundaries | Exporters, song structure (bar lines in seconds) | F5. Resolve also covers it | S |
| A10 | A prepared-timeline handle in the bridge | The renderer and the viewer (many small requests) | The typical request takes 0.25 ms at p95 through the bridge ([`wire-reference.md:392`](../wire-reference.md#L392)), and JSON dominates large results. Inferred to be of low value until window and batch measurements show a need | M |

Considered and left out:

- **Nested equal subdivisions.** Dividing a span by d1 and each part by d2 gives exactly the ticks of division d1 × d2, so nothing new is needed.
- **Irregular groupings inside a span** (fifths grouped 2 + 3). Resolve can already express them; a generator form can wait until a consumer asks.
- **Swing and groove functions.** These are musical, so consumers compose them from resolve and offset (principle 2).
- **Membership** ("which of these divisions reach this point") is part of the resolve design (5.1), which replaces the viewer's `member_request` (F1).

## 5. Proposed designs for Tier 1

### 5.0 Conventions for every operation

#### The envelope

```json
{"version":"0.2","operation":"resolve","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"points":[]}
```

- `operation` is a string, optional, defaulting to `"grid"`. Its allowed values are those the requested version defines: `grid`, `resolve` and `reexpress` in 0.2; `locate` and `offset` added in 0.3; `phase`, `coincidence`, `window` and `count` added in 0.4 (section 7). Any other value is `invalid-field` with the rule `allowed-value`. In a 0.1 request, `operation` remains an unknown field, and every answer to a request identified as 0.1 stays byte for byte as it is today ("Compatibility with 0.1" below gives the exact scope).
- The timeline fields `tempo`, `meter`, `beatGrouping` and `sampleRate` keep their 0.1 rules, order and errors. `startBar` and `barCount` belong to `grid` only. `divisions` and `frameRounding` keep their 0.1 rules wherever an operation accepts them.
- A 0.2 grid request is a 0.1 request with the new version string, and its result is the same document with `"version":"0.2"`.
- Results are `{"kind":"<operation>-result","version":"<the request's version>",...}`; `grid-result` keeps its name. Errors keep their shape, and X4 (`requestedVersion` on two errors only) is unchanged.
- In the library, a new entry, `answer_any_encoded(&[u8]) -> Result<Answer, ContractError>` with `Answer` an enum over the result kinds, serves the CLI and the bridge. Each operation also gets a typed entry (`answer_resolve_typed` and so on). The existing `answer_encoded` stays grid-only and refuses another operation with `allowed-value` on `operation`.

The check order extends [How a request is checked](../wire-reference.md#how-a-request-is-checked). It keeps the existing step numbers, which other documents cite, and inserts one step, as the contract did with U1's step 5b:

1. Size.
2. Document.
3. Version.
   - **3b. Operation (new):** `wrong-type`, then `allowed-value`.
4. Unknown fields, checked against the operation's own field list.
5. Shapes: the timeline fields first, then the operation's fields in their table order. Within a list, its length limit comes first, then each entry in order, and within an entry its parts in order.
6. Values, in the same order.
7. Derived values, item by item: a located or computed bar against `bar-number`, `before-origin`, and `unrepresentable-value`.

The first problem ends the request (D5), with the item named in `field`, as in `points[3].fraction`. X1 holds unchanged: the byte and nesting limits apply to every encoded request.

#### Compatibility with 0.1

The decoder identifies a request's version at step 3. That splits every answer into two classes, which the compatibility claim treats differently.

**1. Requests whose supported version the decoder has identified.** The version is present, a string, written `major.minor` and supported. Every answer to a request identified as 0.1, result or error, stays byte for byte what the build returns today. Seen, the fixtures this covers:

- the 16 grid fixtures, including the four frozen by digest ([`frozen-fixtures.sha256`](../../fixtures/compat/frozen-fixtures.sha256));
- both viewer fixtures, the compatibility variants of `fixtures/compat/` and the 821 requests of the matrix;
- 20 of the 29 raw-input cases, every one whose error comes after step 3: `bar-count-over-limit`, `division-over-limit`, `frame-rounding-floor`, `grouping-sum-3-in-4-4`, `invalid-tempo-text-abc`, `large-integer-sample-rate`, `limit-regression-65-divisions`, `limit-regression-tempo-0000000120`, `meter-numerator-33`, `missing-bar-count`, `nesting-depth-at-limit`, `positions-over-limit`, `start-bar-over-limit`, `start-bar-zero`, `tempo-7-decimal-digits`, `tempo-zero`, `unknown-field`, `whole-number-1-0`, `whole-number-1e0` and `wrong-type-sample-rate`.

An identified 0.2 request gets answers carrying `"version":"0.2"`.

**2. Failures before a supported version is identified.** These are steps 1 and 2 and step 3's own refusals: `request-bytes`, `empty-input`, `not-utf-8`, `not-json`, `json-nesting-depth`, `duplicate-key`, `not-an-object`, and the version's `required`, `wrong-type`, `version-format` and `unsupported-version`. No request version exists for them, so the claim in class 1 cannot cover them, and D2 decides their `version`.

- **Proposed rule:** such an error carries the lowest supported version, which is 0.1 for as long as 0.1 is supported. The errors a host or the CLI runner builds outside any decoded request follow the same rule: an argument, a read or write failure, a caught panic, the WebAssembly start failure and the encoder's fallback text.
- **Fixtures that change under the proposed rule: one.** [`version-99-0.json`](../../fixtures/raw/version-99-0.json) gains `"supportedVersions":["0.1","0.2"]` and the message "Contract version 99.0 is not supported. Supported versions: 0.1, 0.2." An `unsupported-version` error lists the supported versions, so this file changes under any rule. The other eight cases of class 2 stay byte-identical, including the two whose digests [`compat.rs`](../../crates/timetravel-engine/tests/compat.rs#L621) freezes. Outside the fixtures, the same supported list is asserted by a doctest ([`version.rs:23`](../../crates/timetravel-contract/src/version.rs#L23)), by tests at [`vocabulary.rs:198`](../../crates/timetravel-contract/tests/vocabulary.rs#L198), [`decoder.rs:202`](../../crates/timetravel-contract/tests/decoder.rs#L202), [`api.rs:507`](../../crates/timetravel-engine/tests/api.rs#L507), [`api.rs:1364`](../../crates/timetravel-engine/tests/api.rs#L1364) and [`bridge/src/lib.rs:209`](../../crates/timetravel-bridge/src/lib.rs#L209), and by the example at [`wire-reference.md:100`](../wire-reference.md#L100).
- **Fixtures that would change under the contract summary's current wording**, "the highest supported version": nine. `empty-input`, `invalid-json`, `invalid-utf-8`, `nesting-depth-invalid-json`, `nesting-depth-over-limit`, `not-an-object`, `repeated-key` and `version-99` would each change `"version":"0.1"` to `"0.2"`, and `version-99-0` would change as above as well. Two of them, `nesting-depth-over-limit` and `nesting-depth-invalid-json`, are frozen by SHA-256 in `compat.rs` ([:621](../../crates/timetravel-engine/tests/compat.rs#L621)), which also compares the whole error, so that test's digests would have to be re-frozen. The inline error texts of the decoder, nesting, bridge and CLI tests, the fallback text ([`encode.rs:22`](../../crates/timetravel-contract/src/encode.rs#L22)) and the start-failure document would change too.

#### Exact values in a request

- **Exact integer text** is the canonical decimal string results already use: digits, no leading zeros, and `"0"` for zero. A leading `-` is allowed only where a field is signed (offset amounts). Anything else is `invalid-field` with the new rule `decimal-text`. A component above 2^127 − 1 is `unrepresentable-value`, with `field` set.
- **A fraction** is `{"numerator": "...", "denominator": "..."}`. A zero denominator is `positive-whole-number`. A request's fractions need not be in lowest terms; results are always reduced.
- **A coordinate** is `{"bar": n, "span": n, "fraction": {...}}`, the shape results use:
  - `bar` runs from 1 to 1,010,000 (`positive-whole-number`; limit `bar-number`);
  - `span` runs from 1 to the number of `beatGrouping` entries (`positive-whole-number`; `allowed-range`);
  - `fraction` is at least 0 and below 1 (`allowed-range`).
- **A frame position** is `{"frame": "...", "remainder": {...}}`. `remainder` is optional (default 0/1) and is at least 0 and below 1 (`allowed-range`).
- **A duration** is `{"amount": <fraction>, "unit": "<unit>"}`. The amount is signed only in offsets. The units:
  - `frames`;
  - `seconds`: × the sample rate;
  - `whole-notes`: × the whole note W, so a dotted eighth is 3/16;
  - `bars`: × the bar length B;
  - `spans`: a count of beat spans. A point's span count is (bar − 1) × n + (span − 1) + fraction, for n spans a bar, so one unit is one beat span whatever its length.

  Any other unit is `allowed-value`.

Why 1,010,000: the largest grid request (start bar 1,000,000, 10,000 bars) ends at the start of bar 1,010,000, so a coordinate must be able to name that point. Bar numbers also stay JSON integers far below 2^53, as the contract wants for small fields.

#### Output pieces

A **point** has the grid's position shape: `coordinate`, `time`, `elapsedSeconds` and `frames`. `nearestFrame` follows only with `frameRounding: "nearest"`, and `divisions` only when the request has `divisions`: it lists, ascending, the requested divisions that are available in that span and whose ticks include the point.

Result lists answer in request order and keep duplicates, unlike grid positions, so entry i answers input i. Signed results (residuals, cycle indices) use the same canonical text with a leading `-`.

#### New vocabulary

New rules, all `invalid-field` and additive under the versioning rules:

| Rule | From | Meaning |
|---|---|---|
| `decimal-text` | 0.2 | An exact integer is not canonical decimal text, or has a sign in a field that is unsigned |
| `item-form` | 0.2 | An item names neither or both of its two forms: `coordinate` or `frame` in re-express (0.2); `frame` or `seconds` in locate (0.3) |
| `before-origin` | 0.3 | An offset lands before bar 1, beat 1 |
| `unit-mix` | 0.4 | Coincidence cycles mix the span count with time units in a meter whose spans differ in length |

Existing rules on new fields:

- `required`, `wrong-type`, `unknown-field` and `whole-number`, as in 0.1;
- `positive-whole-number`: bar, span, denominators, target sample rates, count;
- `allowed-range`: the span number, the fraction and remainder ranges, the window order, an empty cycle or rate list;
- `allowed-value`: operation, unit, assign;
- `greater-than-zero`: cycle lengths.

New limits (`limit-exceeded`):

| `limit.name` | From | Value | What it bounds |
|---|---|---|---|
| `points-per-request` | 0.2 | 10,000 | Entries of `points` (0.2), `times` or `items` (0.3) |
| `bar-number` | 0.2 | 1,010,000 | A bar in a coordinate, given or computed |
| `sample-rates-per-request` | 0.2 | 8 | Entries of `sampleRates` |
| `cycles-per-request` | 0.4 | 16 | Entries of `cycles` |
| `coincidence-count` | 0.4 | 1,000 | `count` in coincidence |

These limits are reused:

- `positions`, in window;
- `divisions-per-request` and `division`;
- `sample-rate`, for each target rate;
- `request-bytes` and `json-nesting-depth`.

10,000 coordinates of about 70 bytes each fit under the 1 MiB request cap, and their result is about 3 MB. The values are proposals (D11). `unrepresentable-value` becomes reachable by valid requests of the new operations (D4).

#### Timelines used by the fixtures

A counted note lasts 60 × sample rate ÷ tempo frames. A whole note W is that, divided by the counted note's value. A span lasts W × its grouping entry ÷ the meter denominator, and a bar B lasts W × numerator ÷ denominator ([`timeline.rs:151`](../../crates/timetravel-engine/src/timeline.rs#L151) to :175).

| Name | Tempo, meter, rate | W | Span starts and lengths | B |
|---|---|---|---|---|
| TA | 120 quarter-note BPM, 4/4 as 1+1+1+1, 48 kHz | 96,000 | Starts 0, 24,000, 48,000, 72,000; each 24,000 long | 96,000 |
| TB | 128 quarter-note BPM, 4/4 as 1+1+1+1, 44.1 kHz | 165,375/2 | Starts k × 165,375/8; each 165,375/8 = 20,671.875 long | 165,375/2 = 82,687.5 |
| TC | 120 quarter-note BPM, 7/8 as 2+2+3, 48 kHz | 96,000 | Starts 0, 24,000, 48,000; lengths 24,000, 24,000, 36,000 | 84,000 |
| TD | 133.3 quarter-note BPM, 4/4 as 1+1+1+1, 48 kHz | 115,200,000/1,333 | Starts k × 28,800,000/1,333; each about 21,605.40 long | 115,200,000/1,333 |

The fixtures would be files in the C4 `RecordedExample` shape (`name`, `description`, `request`, `expected`) under `fixtures/<operation>/`. Each error example would be a raw-input case in `fixtures/raw/`.

Notation in the tables:

- (b, s, p/q) is a coordinate.
- "f + r" is a frame and its remainder.
- Error messages are illustrative only, because callers match on the code and the rule.
- Error documents follow D2: an error found after the version is identified carries that version. The examples below are all found after step 3, so each carries the version of its operation's release: 0.2 for resolve and reexpress, 0.3 for locate and offset, and 0.4 for phase, coincidence and window (section 7).

### 5.1 resolve

Turns coordinates into frames, seconds and division membership, including points that no division reaches.

| Field | JSON type | Required | Meaning and allowed values | Refused with |
|---|---|---|---|---|
| `points` | array of coordinates | yes, may be empty | At most 10,000 | `points-per-request`; each entry as under "Exact values in a request" |
| `divisions` | array of integers | no, default `[]` | As in grid; used only for each point's `divisions` and for `unavailableSpans` | as in grid |
| `frameRounding` | string | no | `"nearest"` | `allowed-value` |

Result: `{"kind":"resolve-result","version":"0.2","points":[point...],"unavailableSpans":[...]}`, with `unavailableSpans` as in a grid result (empty when there are no divisions).

Meaning: time = (bar − 1) × B + start(span) + fraction × length(span), the grid's own formula ([`generator.rs:434`](../../crates/timetravel-engine/src/generator.rs#L434)). A requested division reaches a point when it is available in that span and fraction × division is a whole number.

Properties:

- Resolving the coordinate of any position p of a grid request, with the same divisions and rounding, gives p exactly.
- Resolving the coordinate that locate returns for a time t gives t back.

| Fixture | Input | Working | Expected |
|---|---|---|---|
| RS1 `resolve-one-seventh-matches-grid` | TA, `nearest`, divisions [7]; (1, 1, 1/7) | 1/7 × 24,000 = 24,000/7; 7 × 3,428 = 23,996 | 3,428 + 4/7; frames 3428, 3429; nearest 3429 (4/7 > 1/2); seconds 1/14; divisions [7]. This is `positions[1]` of [`one-seventh-of-a-beat-and-nearest.json`](../../fixtures/grid/one-seventh-of-a-beat-and-nearest.json) |
| RS2 `resolve-128-bpm-between-frames` | TB, `nearest`, divisions [5]; (1, 1, 1/5), (2, 1, 0), (1, 3, 2/3) | (a) 1/5 × 165,375/8 = 33,075/8. (b) B = 165,375/2. (c) 165,375/4 + 2/3 × 165,375/8 = 165,375/4 + 165,375/12 = 165,375/3 | (a) 4,134 + 3/8; frames 4134, 4135; nearest 4134; seconds 3/32; [5]. (b) 82,687 + 1/2; frames 82687, 82688; nearest 82688 (the half goes later); seconds 15/8; [5]. (c) 55,125 + 0; frames 55125; nearest 55125; seconds 5/4; [] (2/3 × 5 is not whole). (a) and (b) match the wire reference's own examples |
| RS3 `resolve-7-8-keeps-order-and-duplicates` | TC, divisions [3]; (1, 3, 1/3), (1, 1, 1/2), (1, 3, 1/3) | 48,000 + 1/3 × 36,000 = 60,000; 1/2 × 24,000 = 12,000 | Three points, in request order: 60,000 (seconds 5/4, [3]); 12,000 (seconds 1/4, []); 60,000 again (seconds 5/4, [3]) |
| RS4 `resolve-fractional-tempo-far-bar` | TD, `nearest`; (1, 2, 1/2), (1,010,000, 1, 0) | 3/2 × 28,800,000/1,333 = 43,200,000/1,333, and 1,333 × 32,408 = 43,199,864. 1,009,999 × 115,200,000/1,333 = 116,351,884,800,000/1,333, and 1,333 × 87,285,735,033 = 116,351,884,798,989 | 32,408 + 136/1,333; frames 32408, 32409; nearest 32408; seconds 900/1,333. Then 87,285,735,033 + 1,011/1,333; frames 87285735033, 87285735034; nearest 87285735034; seconds 2,423,997,600/1,333. Bar 1,010,000 is the `bar-number` limit and starts at the end of the largest grid range |
| RS-E1 `resolve-fraction-not-below-one` | TA; (1, 1, 1/1) | | `{"kind":"error","version":"0.2","code":"invalid-field","field":"points[0].fraction","rule":"allowed-range","message":"..."}` |

RS1 in full, the request and then the result:

```json
{"version":"0.2","operation":"resolve","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"points":[{"bar":1,"span":1,"fraction":{"numerator":"1","denominator":"7"}}],"divisions":[7],"frameRounding":"nearest"}
```

```json
{"kind":"resolve-result","version":"0.2","points":[{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"1","denominator":"7"}},"time":{"frame":"3428","remainder":{"numerator":"4","denominator":"7"}},"elapsedSeconds":{"numerator":"1","denominator":"14"},"frames":["3428","3429"],"nearestFrame":"3429","divisions":[7]}],"unavailableSpans":[]}
```

#### Shared inverse fixtures (part of the 0.2 contract)

These files pin the correspondence between coordinates and times in both directions before 0.2 is locked. From 0.2, resolve is tested against them. When locate ships in 0.3, it must pass the same files unchanged, both from each `time` and from each `elapsedSeconds`.

**The rule they pin.** This text joins C1 in 0.2, although the locate operation itself arrives in 0.3:

- A representable time t has exactly one coordinate. Its bar is floor(t ÷ B) + 1; its span is the one whose half-open interval [start, end) holds t; its fraction is (t − start) ÷ length.
- A time on a span or bar boundary belongs to the later span, with fraction 0, as a tick does.
- Resolve maps that coordinate back to t exactly.

**Representable** means: the coordinate is valid under 5.0 (bar 1 to 1,010,000, span in range, fraction in [0, 1)); the time lies from 0 up to, but not including, the start of bar 1,010,001; and every component fits 2^127 − 1. Outside that set both operations refuse with an error, and nothing is a pair.

**The format** is a new C4 shape, `InverseCase`: one JSON file per case in `fixtures/inverse/`, strict like the other C4 shapes.

- `name` and `description`.
- `timeline`: exactly the four timeline fields as a request writes them, without a version, so one file serves 0.2 and 0.3 alike.
- `pairs`: a list of `{"coordinate", "time", "elapsedSeconds"}`, all canonical, with every fraction in lowest terms, so both directions round-trip as text and not just as values.

The reference model writes the files, implementing both directions in `BigRational` from 0.2, and a test fails when a committed file differs, as for the recorded grid fixtures. In 0.2 the model is checked in both directions and the engine's resolve on all three surfaces; in 0.3 the engine's locate is added, on all three surfaces.

The timelines are TB and TC (5.0) and a new one, TE: 128 quarter-note BPM, 7/8 grouped 2+2+3, 44.1 kHz. In TE an eighth note lasts W ÷ 8 = 165,375/16 frames, so the spans last 165,375/8, 165,375/8 and 496,125/16 frames, and a bar lasts 1,157,625/16 = 72,351.5625 frames. Bar 2's bar line and both span boundaries inside bar 1 fall between frames. Because 1,157,625 is odd, only the origin and every sixteenth bar line after it (bars 17, 33 and so on) fall on whole frames.

**IV1 `inverse-4-4-fractional-bar-boundary` (TB):**

| Coordinate | Time | Seconds | What it pins |
|---|---|---|---|
| (1, 1, 0) | 0 + 0 | 0 | The origin |
| (1, 1, 1/5) | 4,134 + 3/8 | 3/32 | A tick between frames |
| (1, 2, 1/15) | 22,050 + 0 | 1/2 | A whole frame inside a span, reached from half a second |
| (1, 4, 165,371/165,375) | 82,687 + 0 | 82,687/44,100 | The last whole frame before the bar line |
| (2, 1, 0) | 82,687 + 1/2 | 15/8 | The bar line, between frames; the boundary belongs to the later span |
| (2, 1, 4/165,375) | 82,688 + 0 | 20,672/11,025 | The first whole frame after the bar line |

**IV2 `inverse-7-8-uneven-whole-frames` (TC):**

| Coordinate | Time | Seconds | What it pins |
|---|---|---|---|
| (1, 2, 0) | 24,000 + 0 | 1/2 | The boundary between the two two-eighth spans |
| (1, 2, 23,999/24,000) | 47,999 + 0 | 47,999/48,000 | The last frame of span 2 |
| (1, 3, 0) | 48,000 + 0 | 1 | The boundary into the three-eighth span |
| (1, 3, 1/7) | 53,142 + 6/7 | 31/28 | A point between frames in the long span |
| (1, 3, 35,999/36,000) | 83,999 + 0 | 83,999/48,000 | The last frame of bar 1 |
| (2, 1, 0) | 84,000 + 0 | 7/4 | A bar line on a whole frame |

**IV3 `inverse-7-8-fractional-boundaries` (TE):**

| Coordinate | Time | Seconds | What it pins |
|---|---|---|---|
| (1, 2, 0) | 20,671 + 7/8 | 15/32 | A span boundary between frames |
| (1, 3, 0) | 41,343 + 3/4 | 15/16 | The boundary into the long span, between frames |
| (1, 3, 1/3) | 51,679 + 11/16 | 75/64 | An eighth-note tick inside the long span |
| (1, 3, 55,124/55,125) | 72,351 + 0 | 8,039/4,900 | The last whole frame of bar 1 |
| (2, 1, 0) | 72,351 + 9/16 | 105/64 | The bar line, between frames |
| (2, 1, 1/47,250) | 72,352 + 0 | 2,584/1,575 | The first whole frame of bar 2 |
| (2, 3, 2/7) | 122,554 + 11/16 | 1,245/448 | A point no division names, in bar 2's long span |
| (1,010,000, 1, 0) | 73,075,005,773 + 7/16 | 106,049,895/64 | The last bar a coordinate can name |

Working for IV3:

- **The last frame of bar 1.** It lies in span 3, which starts at 165,375/4 = 661,500/16, so its fraction is (72,351 − 661,500/16) ÷ (496,125/16) = (1,157,616 − 661,500)/496,125 = 496,116/496,125 = 55,124/55,125 (dividing by 9).
- **The first frame of bar 2.** (72,352 − 1,157,625/16) ÷ (165,375/8) = 7/16 × 8/165,375 = 7/330,750 = 1/47,250.
- **(2, 3, 2/7).** 1,157,625/16 + 661,500/16 + 2/7 × 496,125/16 = 1,960,875/16.
- **The last bar.** 1,009,999 × 1,157,625/16 = 1,169,200,092,375/16, and 16 × 73,075,005,773 = 1,169,200,092,368. Bar 1,010,001 starts at 73,075,078,125 + 0; from that frame on, no time has a representable coordinate, and locate will refuse it with `bar-number`.

IV3 in part (the file holds all eight pairs):

```json
{"name":"inverse-7-8-fractional-boundaries","description":"128 quarter-note BPM, 7/8 grouped 2+2+3, 44.1 kHz: the bar line of bar 2 and the two span boundaries of bar 1 fall between frames.","timeline":{"tempo":{"value":"128","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3],"sampleRate":44100},"pairs":[{"coordinate":{"bar":1,"span":3,"fraction":{"numerator":"55124","denominator":"55125"}},"time":{"frame":"72351","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"8039","denominator":"4900"}},{"coordinate":{"bar":2,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"72351","remainder":{"numerator":"9","denominator":"16"}},"elapsedSeconds":{"numerator":"105","denominator":"64"}},{"coordinate":{"bar":2,"span":1,"fraction":{"numerator":"1","denominator":"47250"}},"time":{"frame":"72352","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"2584","denominator":"1575"}}]}
```

### 5.2 locate (with quantize)

Turns frames or exact seconds into coordinates. With divisions, it also returns the nearest tick and the exact residual.

| Field | JSON type | Required | Meaning and allowed values | Refused with |
|---|---|---|---|---|
| `times` | array | yes, may be empty | At most 10,000. Each entry is exactly one of `{"frame": "...", "remainder": {...}}` and `{"seconds": <fraction>}` | `points-per-request`; `item-form` at `times[i]` |
| `divisions` | array of integers | no, default `[]` | When not empty, each entry also gets its nearest tick | as in grid |
| `frameRounding` | string | no | `"nearest"` | `allowed-value` |

Result: `{"kind":"locate-result","version":"0.3","located":[{"point":point,"nearestTick":point,"residual":<signed fraction>}...],"unavailableSpans":[...]}`.

Meaning:

- **The coordinate.** bar = floor(t ÷ B) + 1. The span is the one whose [start, end) holds the time, and fraction = (t − start) ÷ length. A time on a boundary belongs to the later span, as a tick does. A located bar above 1,010,000 is `limit-exceeded` (`bar-number`) at `times[i]`.
- **The candidates** for `nearestTick` are exactly the positions that a grid request with the same divisions would return, in any bar.
- **The nearest tick** wins by exact distance. An exact tie goes to the later tick, the rule `nearestFrame` already uses.
- **The residual** is t − the tick's time, in frames, signed and exact.
- If no requested division is available in any span, there is no tick: `nearestTick` and `residual` are left out, and `unavailableSpans` says why.

Properties: locating the time of a resolved coordinate c gives c back; resolving a located time t gives t back; residual = t − the time of `nearestTick`. The shared inverse fixtures (5.1) make the first two properties part of the 0.2 contract: locate ships in 0.3 and must pass those files unchanged, from each time and from each number of seconds.

| Fixture | Input | Working | Expected |
|---|---|---|---|
| LQ1 `locate-frames-quantize-5-6` | TA, divisions [5, 6]; frames 4,800, 4,400, 4,399, 4,401 | The nearby ticks are 4,000 (1/6, [6]) and 4,800 (1/5, [5]); their midpoint is 4,400 | 4,800 → (1, 1, 1/5), seconds 1/10, [5]; tick 4,800; residual 0. 4,400 → (1, 1, 11/60), seconds 11/120; a tie, so the later tick 4,800; residual −400. 4,399 → (1, 1, 4,399/24,000), seconds 4,399/48,000; tick 4,000 [6]; residual 399. 4,401 → (1, 1, 1,467/8,000), seconds 1,467/16,000; tick 4,800; residual −399 |
| LQ2 `locate-tie-across-a-beat` | TA, divisions [3]; frame 20,000 | The ticks (1, 1, 2/3) at 16,000 and (1, 2, 0) at 24,000 are 4,000 frames away on each side | (1, 1, 5/6); tick (1, 2, 0) at 24,000, [3]; residual −4,000 |
| LQ3 `locate-seconds-128-bpm` | TB, `nearest`, divisions [4]; seconds 1/2 | 1/2 × 44,100 = 22,050. Span 2 runs from 20,671.875 to 41,343.75, so the fraction is (11,025/8) ÷ (165,375/8) = 1/15. The candidates (1, 2, 0) at 20,671.875 and (1, 2, 1/4) at 25,839.84375 are 1,378.125 and 3,789.84375 frames away | The point is (1, 2, 1/15) at 22,050 + 0, nearest 22050, seconds 1/2, divisions []. The tick is (1, 2, 0) at 20,671 + 7/8, frames 20671 and 20672, nearest 20672, seconds 15/32, [4]. Residual 11,025/8 |
| LQ4 `locate-around-a-bar-line-between-frames` | TB; 82,687 + 1/2; 82,688; 82,687 | Bar 2 starts at 82,687.5. (82,688 − 82,687.5) ÷ (165,375/8) = 4/165,375. (82,687 − 496,125/8) ÷ (165,375/8) = (661,496 − 496,125)/165,375 | (2, 1, 0); (2, 1, 4/165,375); (1, 4, 165,371/165,375) |
| LQ-E1 `locate-item-form` | TA; `{"frame":"4800","seconds":{"numerator":"1","denominator":"10"}}` | | `invalid-field`, `times[0]`, `item-form` |

LQ1 in full. The request:

```json
{"version":"0.3","operation":"locate","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"times":[{"frame":"4800"},{"frame":"4400"},{"frame":"4399"},{"frame":"4401"}],"divisions":[5,6]}
```

The first two entries of `located` (the result also holds the other two and `"unavailableSpans":[]`):

```json
[{"point":{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"1","denominator":"5"}},"time":{"frame":"4800","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"1","denominator":"10"},"frames":["4800"],"divisions":[5]},"nearestTick":{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"1","denominator":"5"}},"time":{"frame":"4800","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"1","denominator":"10"},"frames":["4800"],"divisions":[5]},"residual":{"numerator":"0","denominator":"1"}},
{"point":{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"11","denominator":"60"}},"time":{"frame":"4400","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"11","denominator":"120"},"frames":["4400"],"divisions":[]},"nearestTick":{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"1","denominator":"5"}},"time":{"frame":"4800","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"1","denominator":"10"},"frames":["4800"],"divisions":[5]},"residual":{"numerator":"-400","denominator":"1"}}]
```

### 5.3 offset

Adds a signed duration to a coordinate, carrying across spans and bar lines.

| Field | JSON type | Required | Meaning and allowed values | Refused with |
|---|---|---|---|---|
| `items` | array | yes, may be empty | At most 10,000. Each is `{"from": <coordinate>, "by": <duration>}`, and `by.amount` is signed | `points-per-request`; each part as under "Exact values in a request" |
| `divisions` | array of integers | no | The membership of each target | as in grid |
| `frameRounding` | string | no | `"nearest"` | `allowed-value` |

Result: `{"kind":"offset-result","version":"0.3","points":[point...]}`, the targets in request order.

Meaning:

- **For `frames`, `seconds`, `whole-notes` and `bars`:** target time = time(from) + amount × the unit's length in frames. The target is then located as in 5.2.
- **For `spans`:** target span count c = count(from) + amount, and the coordinate comes from the count: bar = floor(c ÷ n) + 1, span = (floor(c) mod n) + 1, fraction = c − floor(c).
- A target before the origin is `invalid-field` at `items[i].by`, with the rule `before-origin`. A target bar above 1,010,000 is `bar-number`.

Properties:

- Offsets in one unit compose: offsetting by a and then by b gives the same point as offsetting by a + b.
- An offset of 0 returns the same coordinate.
- The units agree: one bar is B frames, one whole note is W frames, and one second is the sample rate in frames.

| Fixture | Input | Working | Expected |
|---|---|---|---|
| OF1 `offset-dotted-eighth-over-a-beat` | TA; from (1, 1, 3/4) by 3/16 whole-notes | 3/4 × 24,000 = 18,000; 3/16 × 96,000 = 18,000 | 36,000 → (1, 2, 1/2); seconds 3/4 |
| OF2 `offset-push-over-a-bar-line` | TB, `nearest`; from (2, 1, 0) by −10 frames | 165,375/2 − 10 = 165,355/2. In span 4 of bar 1, which starts at 496,125/8: (661,420 − 496,125)/165,375 = 165,295/165,375 = 33,059/33,075 | (1, 4, 33,059/33,075); 82,677 + 1/2; frames 82677, 82678; nearest 82678 (the half goes later); seconds 33,071/17,640 |
| OF3 `offset-spans-in-7-8` | TC; from (1, 3, 1/2) by 1 span; from (1, 1, 0) by 3/2 spans; from (1, 1, 0) by 7/2 spans | The span counts become 5/2 + 1 = 7/2, then 3/2, then 7/2 | (2, 1, 1/2) at 96,000, a move of 30,000 frames (half of a 36,000-frame span, then half of a 24,000-frame span); (1, 2, 1/2) at 36,000; (2, 1, 1/2) at 96,000 |
| OF4 `offset-bars-seconds-frames-agree` | TA; from (1, 4, 1/2) by 1/2 bars; from (1, 1, 0) by 1/3 seconds; from (1, 1, 0) by 16,000 frames | 84,000 + 48,000 = 132,000; 1/3 × 48,000 = 16,000 | (2, 2, 1/2) at 132,000; (1, 1, 2/3) at 16,000; (1, 1, 2/3) at 16,000 |
| OF-E1 `offset-before-origin` | TA; from (1, 1, 1/4) by −1/2 seconds | 6,000 − 24,000 = −18,000 | `invalid-field`, `items[0].by`, `before-origin` |

OF1 in full, the request and then the result:

```json
{"version":"0.3","operation":"offset","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"items":[{"from":{"bar":1,"span":1,"fraction":{"numerator":"3","denominator":"4"}},"by":{"amount":{"numerator":"3","denominator":"16"},"unit":"whole-notes"}}]}
```

```json
{"kind":"offset-result","version":"0.3","points":[{"coordinate":{"bar":1,"span":2,"fraction":{"numerator":"1","denominator":"2"}},"time":{"frame":"36000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"3","denominator":"4"},"frames":["36000"]}]}
```

### 5.4 phase

Gives each coordinate's cycle index and exact phase for an arbitrary cycle length.

| Field | JSON type | Required | Meaning and allowed values | Refused with |
|---|---|---|---|---|
| `cycle` | duration | yes | A positive length in any unit | `greater-than-zero`; `decimal-text` for a sign; `allowed-value` for the unit |
| `anchor` | coordinate | no, default (1, 1, 0) | Where cycle 0 starts | as a coordinate |
| `points` | array of coordinates | yes, may be empty | At most 10,000 | as in resolve |

Result: `{"kind":"phase-result","version":"0.4","cycleFrames":<fraction>,"points":[{"coordinate":...,"cycle":"<signed whole number>","phase":<fraction>}...]}`.

Meaning:

- c = (u(point) − u(anchor)) ÷ the cycle length, where u is the time in the cycle's unit, or the span count for `spans`.
- `cycle` = floor(c); it is negative before the anchor.
- `phase` = c − floor(c), in [0, 1). It is the angle of the radial view, as a fraction of a turn.
- `cycleFrames` is the cycle's length in frames, given only when it is constant: always for time units, and for `spans` only when every span has the same length. A renderer can compare it with 2 frames (Q7) and read the whole-frame loop length from its denominator (A6).

Properties: the phase is exactly 0 at the anchor plus any whole number of cycles. The points where every cycle of a coincidence request has phase 0 are that request's coincidence points.

| Fixture | Input | Working | Expected |
|---|---|---|---|
| PH1 `phase-three-beat-cycle-in-4-4` | TA; cycle 3 spans; (1, 1, 0), (1, 4, 0), (2, 2, 1/2) | Span counts 0, 3 and 4 + 1 + 1/2 = 11/2, each divided by 3 | cycleFrames 72,000. Cycle 0, phase 0; cycle 1, phase 0; c = 11/6, so cycle 1, phase 5/6 |
| PH2 `phase-cycle-between-frames` | TB; cycle 1/1,000 seconds; (1, 1, 1/5) | 44,100/1,000 = 441/10 frames; (33,075/8) ÷ (441/10) = 375/4 | cycleFrames 441/10; cycle 93, phase 3/4 |
| PH3 `phase-dotted-quarter-over-7-8` | TC; cycle 3/8 whole-notes; (2, 1, 0) and (4, 1, 0); then anchor (1, 2, 0) with (2, 1, 0), (4, 1, 0) and (1, 1, 0) | 3/8 × 96,000 = 36,000. 84,000 ÷ 36,000 = 7/3, and 252,000 ÷ 36,000 = 7. From the anchor at 24,000: 60,000 ÷ 36,000 = 5/3; 228,000 ÷ 36,000 = 19/3; −24,000 ÷ 36,000 = −2/3 | cycleFrames 36,000. Cycle 2, phase 1/3; cycle 7, phase 0. With the anchor: cycle 1, phase 2/3; cycle 6, phase 1/3; cycle −1, phase 1/3 |
| PH4 `phase-span-cycle-uneven-meter` | TC; cycle 1 span; (1, 3, 1/2) | The span count is 5/2 | No `cycleFrames`, because the spans are 24,000 or 36,000 frames long; cycle 2, phase 1/2 |
| PH-E1 `phase-zero-cycle` | TA; a cycle of 0/1 bars | | `invalid-field`, `cycle.amount`, `greater-than-zero` |

PH1 in full, the request and then the result:

```json
{"version":"0.4","operation":"phase","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"cycle":{"amount":{"numerator":"3","denominator":"1"},"unit":"spans"},"points":[{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}},{"bar":1,"span":4,"fraction":{"numerator":"0","denominator":"1"}},{"bar":2,"span":2,"fraction":{"numerator":"1","denominator":"2"}}]}
```

```json
{"kind":"phase-result","version":"0.4","cycleFrames":{"numerator":"72000","denominator":"1"},"points":[{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"cycle":"0","phase":{"numerator":"0","denominator":"1"}},{"coordinate":{"bar":1,"span":4,"fraction":{"numerator":"0","denominator":"1"}},"cycle":"1","phase":{"numerator":"0","denominator":"1"}},{"coordinate":{"bar":2,"span":2,"fraction":{"numerator":"1","denominator":"2"}},"cycle":"1","phase":{"numerator":"5","denominator":"6"}}]}
```

### 5.5 coincidence

Gives the exact points where several cycles meet, and their period.

| Field | JSON type | Required | Meaning and allowed values | Refused with |
|---|---|---|---|---|
| `cycles` | array of durations | yes | 1 to 16 positive cycles, all starting at the anchor | `allowed-range` (empty); `cycles-per-request`; `greater-than-zero`; `unit-mix` |
| `anchor` | coordinate | no, default (1, 1, 0) | The shared start | as a coordinate |
| `count` | integer | no, default 3 | How many coincidence points to list: 1 to 1,000 | `positive-whole-number`; `coincidence-count` |
| `frameRounding` | string | no | `"nearest"` | `allowed-value` |

Result: `{"kind":"coincidence-result","version":"0.4","periodFrames":<fraction>,"periodSeconds":<fraction>,"points":[point...]}`. When every cycle is in `spans` and the spans differ in length, `periodSpans` replaces the two period fields.

Meaning:

- Each cycle is converted to frames, or to spans.
- The period P is their least common multiple. For fractions in lowest terms, lcm(a/b, c/d) = lcm(a, c) ÷ gcd(b, d), folded over the list.
- The points are the anchor + k × P, for k from 0 to count − 1.
- Mixing `spans` with time units when the spans differ in length is `unit-mix`, because those coincidences are not evenly spaced.

Properties: every cycle has phase 0 at every point, and P divided by each cycle is a whole number.

**What shared-anchor coincidence does not cover.** It answers one question only: when cycles that all start at the same anchor meet again. It does not cover cycles anchored at different points, such as a three-beat cycle from bar 1 and a five-eighth cycle from beat 2. For those it cannot say whether they ever meet, where, or with what period, and anchor + k × P is the wrong answer for them. Phase still works for each such cycle with its own anchor, but their meeting points are not available from the engine until per-cycle anchors exist (D8).

The mathematics of that extension (inferred):

- Two cycles of lengths a and b, anchored at x and y, meet exactly when y − x is a whole multiple of gcd(a, b). For fractions in lowest terms, gcd(p/q, r/s) = gcd(p, r) ÷ lcm(q, s).
- When they meet, the meetings repeat every lcm(a, b). Otherwise they never meet exactly. For example, half-bar and third-bar cycles anchored 1/6 bar apart meet, at half a bar; anchored 1/12 bar apart, they never do.
- Three or more cycles meet exactly when every pair does: the generalized Chinese remainder theorem, after scaling the fractions to whole numbers.

| Fixture | Input | Working | Expected |
|---|---|---|---|
| CO1 `coincidence-3-against-4` | TA; cycles of 1/3 and 1/4 bars; count 3 | lcm(1, 1) ÷ gcd(3, 4) = 1 bar | periodFrames 96,000; periodSeconds 2; (1, 1, 0) at 0, (2, 1, 0) at 96,000, (3, 1, 0) at 192,000 |
| CO2 `coincidence-two-thirds-and-three-quarters-of-a-bar` | TA; cycles of 2/3 and 3/4 bars | lcm(2, 3) ÷ gcd(3, 4) = 6 bars (9 and 8 cycles) | periodFrames 576,000; periodSeconds 12; bars 1, 7 and 13, at 0, 576,000 and 1,152,000 |
| CO3 `coincidence-half-second-and-beat-at-128` | TB; cycles of 1/2 second and 1 span | 22,050 = 2 × 3² × 5² × 7², and 165,375/8 has 165,375 = 3³ × 5³ × 7². lcm = 2 × 3³ × 5³ × 7² = 330,750, divided by gcd(1, 8) = 1 | periodFrames 330,750 (16 beats, 15 half-seconds, 4 bars); periodSeconds 15/2; (1, 1, 0) at 0, (5, 1, 0) at 330,750, (9, 1, 0) at 661,500 |
| CO4 `coincidence-between-frames` | TB, `nearest`; cycles of 3 spans and 1 bar | 3 × 165,375/8 = 496,125/8, and 165,375/2: lcm(496,125, 165,375) ÷ gcd(8, 2) = 496,125/2 | periodFrames 496,125/2 (3 bars); periodSeconds 45/8; (1, 1, 0) at 0; (4, 1, 0) at 248,062 + 1/2, frames 248062 and 248063, nearest 248063; (7, 1, 0) at 496,125 |
| CO-E1 `coincidence-unit-mix` | TC; cycles of 1 span and 1/2 second | The spans are 24,000 or 36,000 frames long | `invalid-field`, `cycles[1].unit`, `unit-mix` |

CO1 in full, the request and then the result:

```json
{"version":"0.4","operation":"coincidence","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"cycles":[{"amount":{"numerator":"1","denominator":"3"},"unit":"bars"},{"amount":{"numerator":"1","denominator":"4"},"unit":"bars"}],"count":3}
```

```json
{"kind":"coincidence-result","version":"0.4","periodFrames":{"numerator":"96000","denominator":"1"},"periodSeconds":{"numerator":"2","denominator":"1"},"points":[{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"0","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"0","denominator":"1"},"frames":["0"]},{"coordinate":{"bar":2,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"96000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"2","denominator":"1"},"frames":["96000"]},{"coordinate":{"bar":3,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"192000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"4","denominator":"1"},"frames":["192000"]}]}
```

### 5.6 window

Returns the ticks that fall in a half-open range of frames.

| Field | JSON type | Required | Meaning and allowed values | Refused with |
|---|---|---|---|---|
| `window` | object | yes | `{"firstFrame": "...", "endFrameExclusive": "..."}`: whole frames, with the end at or after the first | `decimal-text`; `allowed-range` at `window.endFrameExclusive` |
| `divisions` | array of integers | yes, may be empty | As in grid. Include division 1 to get beat-span starts; span 1 at fraction 0 is the bar line | as in grid |
| `assign` | string | no, default `"time"` | `"time"` or `"nearest-frame"` | `allowed-value` |
| `frameRounding` | string | no | `"nearest"`; implied by `assign: "nearest-frame"` | `allowed-value` |

Result: `{"kind":"window-result","version":"0.4","window":{"firstFrame":"...","endFrameExclusive":"...","frameCount":"..."},"positions":[...],"unavailableSpans":[...]}`. The positions are exactly as a grid result has them, in the same order. `unavailableSpans` lists, for the span numbers the window touches, the divisions that are unavailable there.

Meaning. Counting and enumeration are both restricted to the requested frames:

- **Membership.** Both rules select ticks by exact time in a half-open interval [a′, b′):
  - with `time`, the interval is [firstFrame, endFrameExclusive);
  - with `nearest-frame`, it is [firstFrame − 1/2, endFrameExclusive − 1/2), because a tick's nearest frame lies in [a, b) exactly when its time lies in [a − 1/2, b − 1/2) (an exact half goes to the later frame).

  With whole-frame bounds, the `time` rule is the same as the tick's floor frame lying in the window.
- **Enumeration.** For each beat span that [a′, b′) overlaps, with start S and length L, the window clips the span to the fractions [f_lo, f_hi), where f_lo = max(0, (a′ − S) ÷ L) and f_hi = min(1, (b′ − S) ÷ L).
  - Each requested division d that is available in that span contributes only the ticks j/d with ⌈d × f_lo⌉ ≤ j < ⌈d × f_hi⌉.
  - The contributions are merged by exact value, a shared tick once, exactly as the grid merges a span.
  - A span wholly inside the window contributes its whole pattern; a span outside it contributes nothing. No tick outside the window is ever generated.
- **Counting.** The `positions` limit applies to the window's own positions: the number of distinct ticks the enumeration selects, counted before any position is built and stopped as soon as it passes 200,000, as the grid's `plan` stops ([`generator.rs:578`](../../crates/timetravel-engine/src/generator.rs#L578)). Ticks of the covering bars that lie outside the window are never counted, so a window can succeed where a grid request for its enclosing bar is refused (WI5).
- **Limits.** A covered bar above 1,010,000 is `bar-number`.

Properties: under either rule, the windows [a, b) and [b, c) together hold exactly the ticks of [a, c), because the two intervals tile. Every position equals the grid's position at the same coordinate.

Timeline TW, used by WI5 only: 60 quarter-note BPM, 4/4 as 1+1+1+1, 1,000,000 Hz (the sample-rate limit). A span lasts 60 × 1,000,000 ÷ 60 = 1,000,000 frames, and a bar 4,000,000.

| Fixture | Input | Working | Expected |
|---|---|---|---|
| WI1 `window-512-frame-block` | TB, `nearest`, divisions [4]; [5,120, 5,632) | 1/4 × 165,375/8 = 165,375/32 = 5,167.96875 | One position: (1, 1, 1/4) at 5,167 + 31/32, frames 5167 and 5168, nearest 5168, seconds 15/128, [4]. frameCount 512 |
| WI2 `window-adjacent-blocks-tile` | TA, divisions [5, 6]; [3,600, 4,800), [4,800, 6,000) and [3,600, 6,000) | The ticks are 4,000 (1/6) and 4,800 (1/5); the next ones are 8,000 and 9,600 | (1, 1, 1/6) at 4,000, [6]; then (1, 1, 1/5) at 4,800, [5]; then both. The tick on the shared bound belongs to the later window only |
| WI3 `window-assign-by-nearest-frame` | TB, divisions [1]; [82,176, 82,688) and [82,688, 83,200), each with `time` and with `nearest-frame` | Bar 2 starts at 82,687 + 1/2, whose nearest frame is 82,688. Under `nearest-frame` the intervals are [82,175.5, 82,687.5) and [82,687.5, 83,199.5). The span starts before and after are at 62,015.625 and 103,359.375 | With `time`: (2, 1, 0) in the first window and none in the second. With `nearest-frame`: none in the first and (2, 1, 0) in the second |
| WI4 `window-over-a-bar-line-in-7-8` | TC, divisions [2, 3]; [83,000, 85,000) | Bar 1's last ticks are at 66,000 and 72,000; bar 2's first are at 84,000, 92,000 and 96,000 | One position: (2, 1, 0) at 84,000, [2, 3] |
| WI5 `window-inside-a-bar-too-dense-for-a-grid` | TW, divisions [250,000]; [999,990, 1,000,010) | The step is 1,000,000/250,000 = 4 frames, so the division is available, and one bar holds 4 × 250,000 = 1,000,000 positions. Span 1 is clipped to f ≥ 999,990/1,000,000, so j runs from ⌈249,997.5⌉ = 249,998 to 249,999. Span 2 is clipped to f < 10/1,000,000, so j < ⌈2.5⌉ = 3, that is 0, 1, 2. The count is 5 | Five positions, all on whole frames, each [250000]: (1, 1, 124,999/125,000) at 999,992, seconds 124,999/125,000; (1, 1, 249,999/250,000) at 999,996, seconds 249,999/250,000; (1, 2, 0) at 1,000,000, seconds 1; (1, 2, 1/250,000) at 1,000,004, seconds 250,001/250,000; (1, 2, 1/125,000) at 1,000,008, seconds 125,001/125,000. frameCount 20. The same five under `nearest-frame` |
| WI5c `window-control-grid-for-the-bar-is-refused` | TW, the grid request `startBar` 1, `barCount` 1, divisions [250,000] | 1,000,000 positions in the bar; the grid's size guard refuses it before any position is built | `limit-exceeded`, limit `positions` with the value 200000, and the suggestion. This is the grid refusal that WI5 succeeds against |
| WI-E1 `window-end-before-first` | TA; firstFrame 4,800, endFrameExclusive 4,000 | | `invalid-field`, `window.endFrameExclusive`, `allowed-range` |

WI5 and WI5c are kept in `fixtures/window/` beside the others, out of the viewer's recorded set.

WI1 in full, the request and then the result:

```json
{"version":"0.4","operation":"window","tempo":{"value":"128","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":44100,"window":{"firstFrame":"5120","endFrameExclusive":"5632"},"divisions":[4],"frameRounding":"nearest"}
```

```json
{"kind":"window-result","version":"0.4","window":{"firstFrame":"5120","endFrameExclusive":"5632","frameCount":"512"},"positions":[{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"1","denominator":"4"}},"time":{"frame":"5167","remainder":{"numerator":"31","denominator":"32"}},"elapsedSeconds":{"numerator":"15","denominator":"128"},"frames":["5167","5168"],"nearestFrame":"5168","divisions":[4]}],"unavailableSpans":[]}
```

### 5.7 reexpress

Gives the same instant as a frame and remainder at other sample rates.

| Field | JSON type | Required | Meaning and allowed values | Refused with |
|---|---|---|---|---|
| `points` | array | yes, may be empty | At most 10,000. Each is exactly one of `{"coordinate": ...}` and `{"frame": "...", "remainder": {...}}`, a frame position at `sampleRate` | `points-per-request`; `item-form` |
| `sampleRates` | array of integers | yes | 1 to 8 target rates, each from 1 to 1,000,000 | `allowed-range` (empty); `sample-rates-per-request`; `positive-whole-number` and `sample-rate` at `sampleRates[i]` |
| `frameRounding` | string | no | `"nearest"` | `allowed-value` |

Result: `{"kind":"reexpress-result","version":"0.2","points":[{"elapsedSeconds":...,"atRates":[{"sampleRate":n,"time":...,"frames":[...],"nearestFrame":"..."}]}]}`.

Meaning: s = time ÷ `sampleRate`. At rate r, the time is s × r, split into a frame and a remainder as everywhere else. Entry i answers point i. The result gives no coordinate: for a frame input that would need locate, which ships in 0.3, and a caller that wants one can ask resolve or locate. So re-express needs no `bar-number` check on frame inputs.

Properties: re-expressing at rate r and back gives the input exactly. A point lands on a whole frame at r exactly when s × r is a whole number.

| Fixture | Input | Working | Expected |
|---|---|---|---|
| RE1 `reexpress-one-seventh-at-three-rates` | TA; (1, 1, 1/7); rates 44,100, 48,000 and 96,000 | s = 1/14 | 3,150 + 0 (a whole frame: frames 3150); 3,428 + 4/7; 6,857 + 1/7 |
| RE2 `reexpress-sixteenth-at-128-bpm` | TB; (1, 1, 1/4); the same three rates | A beat lasts 15/32 s, so s = 15/128 | 165,375/32 = 5,167 + 31/32; 5,625 + 0; 11,250 + 0 |
| RE3 `reexpress-frame-input` | TA; frame 1; rates 44,100 and 96,000 | s = 1/48,000; 44,100/48,000 = 147/160 | Seconds 1/48,000; then 0 + 147/160 (frames 0 and 1); then 2 + 0 |
| RE-E1 `reexpress-too-many-rates` | TA; nine rates | | `limit-exceeded`, `sampleRates`, limit `sample-rates-per-request` with the value 8 |

RE1 in full, the request and then the result:

```json
{"version":"0.2","operation":"reexpress","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"points":[{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"1","denominator":"7"}}}],"sampleRates":[44100,48000,96000]}
```

```json
{"kind":"reexpress-result","version":"0.2","points":[{"elapsedSeconds":{"numerator":"1","denominator":"14"},"atRates":[{"sampleRate":44100,"time":{"frame":"3150","remainder":{"numerator":"0","denominator":"1"}},"frames":["3150"]},{"sampleRate":48000,"time":{"frame":"3428","remainder":{"numerator":"4","denominator":"7"}},"frames":["3428","3429"]},{"sampleRate":96000,"time":{"frame":"6857","remainder":{"numerator":"1","denominator":"7"}},"frames":["6857","6858"]}]}]}
```

## 6. Open decisions and risks

### Decisions for the owner

**D1. How a request names its operation.**

- Options: a field in the request document, called `operation` or `kind`; or separate entry points.
- Recommendation: `operation`, optional, defaulting to `grid`. `kind` already names document types in outcomes and fixtures. Separate entry points conflict with C2 (no arguments) and C3 (one call).

**D2. The error `version` once two versions are supported (X3). Revised.**

- The split, from "Compatibility with 0.1" in 5.0. An error found after the decoder identifies a supported version carries that version; nothing else is proposed for it, and every answer to an identified 0.1 request stays byte-identical. The question is only what an error carries when no supported version was identified, and what the errors a host or the CLI runner builds outside a decoded request carry.
- Options:
  - (a) The contract summary's current wording: the highest supported version, "0.2". Nine raw cases change, two of them frozen by digest in `compat.rs`, plus the inline texts of several tests, the fallback text and the start-failure document.
  - (b) The lowest supported version, "0.1" for as long as 0.1 is supported. One raw case changes, [`version-99-0.json`](../../fixtures/raw/version-99-0.json), whose supported list grows under any rule.
- Recommendation: (b). It keeps the 0.1 compatibility claim true for every fixture except the one that lists the versions, and it leaves the digest-frozen fixtures alone. It also matches the owner's own answer to contract question Q9, "use a supported error-envelope version when the requested version is missing or unsupported" ([`contract-design-questions.md:117`](../../aidlc/spaces/default/intents/261130-time-grid-engine/inception/contract-design/contract-design-questions.md#L117)). "Highest" was a narrowing added in the contract summary, so (b) amends that summary's three places ([:241](../../aidlc/spaces/default/intents/261130-time-grid-engine/inception/contract-design/contract-summary.md#L241), [:447](../../aidlc/spaces/default/intents/261130-time-grid-engine/inception/contract-design/contract-summary.md#L447), [:582](../../aidlc/spaces/default/intents/261130-time-grid-engine/inception/contract-design/contract-summary.md#L582)) and turns X3 from a recorded difference into the rule for errors without an identified version. Every such error uses only 0.1 vocabulary, so "0.1" describes it exactly. X4 is unaffected.

**D3. Which operations each minor version adds. Revised.**

- Options: the first version's order (0.3: locate, window and count; 0.4: offset, phase and coincidence); or the brief's own priority order, which puts offset and phase before window.
- Recommendation: the brief's order.
  - 0.2: the envelope, resolve and reexpress, with the inverse fixtures (D13).
  - 0.3: locate with quantize, and offset.
  - 0.4: phase, coincidence, window and count.

  Offset needs locate for its result coordinate, so it can arrive no earlier than 0.3. Moving it there gives the Seed Designer its first usable milestone at 0.3 instead of 0.4. The renderer waits for window until 0.4. Section 7 shows what each consumer can do after each release.

**D4. The magnitude guarantee.**

- Options:
  - (a) Keep "no valid request reaches 2^127 − 1" for grid only, and let the new operations return `unrepresentable-value`.
  - (b) Use tight input limits, such as denominators of at most 1,000,000.
  - (c) Return the exact floor frame with bounds on the remainder instead of refusing (principle 1).
- Recommendation: (a). Option (b) breaks the round trip: at 133.3 BPM, frame 1 is located at (1, 1, 1,333/28,800,000), and within the 0.1 limits a located denominator can reach about 18 digits (my estimate). Option (c) is better in principle but more work; keep it for later.

**D5. Error granularity in bulk operations.**

- Options: all-or-nothing, as in 0.1; or an outcome per item.
- Recommendation: all-or-nothing now. Outcomes per item belong with batching (Tier 3).

**D6. What "beats" means.**

- Options: `spans`, a count of beat spans (proposed); or time-linear quarter notes.
- Recommendation: the span count, which is what a player of 7/8 grouped 2+2+3 counts. With meter maps, `bars` must become a count too.

**D7. Window membership and counting. Revised.**

- Options: exact time (the default) and nearest frame (an option); a positions limit counted inside the window or over the covering bars; with or without a ruler in window results.
- Recommendation: both rules, each defined as exact-time membership in a half-open interval, with `time` as the default. Enumeration and counting are restricted to the window as specified in 5.6, so a small window succeeds inside a bar too dense for a grid request (WI5 against WI5c). No ruler: `divisions` [1] gives the span starts.

**D8. Coincidence when cycles start at different points. Revised.**

- Options: a shared anchor (proposed); or a start per cycle.
- Recommendation: a shared anchor in 0.4, stated as a limit in the contract text. **Shared-anchor coincidence does not cover differently anchored cycles:** it cannot say whether they meet, where, or with what period (5.5). Per-cycle starts can follow as an additive field. Two cycles meet exactly when the distance between their anchors is a whole multiple of the gcd of their lengths, and three or more exactly when every pair does. The result must therefore be able to say "never" as well as list meetings.

**D9. Scope.**

- The question: tempo, meter and sample-rate changes, and phase alignment, were out of scope for the first version ([`requirements.md:176`](../../aidlc/spaces/default/intents/261130-time-grid-engine/inception/requirements-analysis/requirements.md#L176); intent capture Q5).
- Recommendation: phase and coincidence only compute times and leave alignment to consumers. Tempo and meter maps need an explicit new scope decision.

**D10. How inputs are spelled.**

- Options: whether canonical decimal text is required; whether lowest terms are required.
- Recommendation: require canonical text, so that results can be fed back unchanged; do not require lowest terms.

**D11. Limit values.**

- Proposed: 10,000 points, `bar-number` 1,010,000, 16 cycles, 1,000 coincidences and 8 rates.
- Recommendation: confirm them. They are sized to the 1 MiB request cap.

**D12. The exact crate.**

- Open: its names, and whether the viewer adopts it.
- Recommendation: extract it after 0.2, and measure the viewer's WebAssembly size before adopting it there.

**D13. Shared inverse fixtures in the 0.2 contract. New.**

- Options: specify locate's coordinate rule only when locate ships (0.3); or pin it in 0.2 with fixtures that both operations must pass.
- Recommendation: pin it in 0.2 (5.1). Concretely:
  - a new C4 shape, `InverseCase`, in `fixtures/inverse/`;
  - three cases, IV1 to IV3 (20 pairs), covering a bar line between frames in 4/4, an uneven 7/8 grouping on whole frames, a 7/8 grouping whose bar line and span boundaries fall between frames, and the last bar a coordinate can name;
  - the coordinate rule added to C1.

  Resolve is held to them from 0.2, and locate must pass them unchanged in 0.3, from times and from seconds.

### Risks

| # | Risk | Mitigation |
|---|---|---|
| R1 | Two tests read `contract-summary.md` (F7), so new vocabulary fails them until the approved document has it | Approve the 0.2 contract text first, as for 0.1: the C1 additions and the rule and limit tables |
| R2 | Generalizing `Outcome`, `encode_outcome`, the runner and the bridge touches every surface | Extend `agreement.rs` and `matrix.rs` before the first new kind ships. Keep every answer to an identified 0.1 request byte-identical; under D2 (b) the only fixture change is `version-99-0` |
| R3 | The viewer's own arithmetic (F1) drifts from the new semantics; meter maps would break `range_extent` and `bar_of` | Move the viewer onto count, locate and resolve as they arrive |
| R4 | A negative time caused by a bug surfaces as `internal-failure` (F3) | Check `before-origin` before building any position |
| R5 | Quantize with large divisions. An available division d gives a pattern of d entries per span, and a division up to 1,000,000 is available wherever a span is at least that many frames long (at 1 MHz, a quarter note at 60 BPM). Quantizing through `build_pattern` would then cost that much or be refused by the 200,000-position budget | Quantize works per division, from the two neighbouring ticks, in time proportional to the number of divisions per point. Window generates and counts only the ticks inside its clipped spans (5.6), so its cost follows its own size, not its bars' |
| R6 | New crates fall outside the coverage floor ([`check.sh:96`](../../scripts/check.sh#L96)) | Add them to `COVERAGE_PACKAGES`, and keep them out of the ignore pattern |
| R7 | The test-data cap: 633,220 of 2,000,000 bytes are used | The proposed fixtures are small, and any new matrix stores requests only |
| R8 | Signed strings | Only the new result kinds carry them, so a 0.1 reader never meets one; JavaScript reads them with `BigInt("-400")` |
| R9 | Browser gaps: Safari never run, Firefox not run since Bolt 2 | Unchanged by these proposals; any viewer change inherits them |

## 7. Suggested build order

The release plan follows D3 as revised, in the brief's own priority order:

> **Superseded entries (decision records of 2026-12-08 and 2026-12-09, at the top of this document):** MIDI ticks (A4) in step 3, the minimum step (A5) and the loop length (A6) as written in step 4, and the viewer and exact-crate move of step 5 were changed or deferred by later owner decisions. The records name the governing decision for each. Step 5's exact crate and step 6's rational tempo, pre-roll and tempo and meter maps all shipped (B2 to B5), in the order of step 6 with the crate last; the viewer's move did not, and is deferred (Tier 2 record, "Deferred features").

1. **Decide and approve.** Settle D1, D2, D4, D5, D9, D11 and D13, and approve the 0.2 contract text, including the inverse-fixture format and the coordinate rule. The tests read the approved text (R1).
2. **Version 0.2: the envelope, resolve and reexpress.**
   - Contents:
     - the inverse fixtures IV1 to IV3, checked by the model in both directions and by the engine's resolve on three surfaces;
     - fixtures RS and RE;
     - the D2 rule and its one changed raw case;
     - a raw-input case for each new rule and limit of 0.2 (`decimal-text`, `item-form`, `points-per-request`, `bar-number`, `sample-rates-per-request`);
     - agreement tests on the new kinds.
   - Why here: the smallest operations prove the envelope on all three surfaces, and the inverse fixtures fix locate's rule before resolve's contract is locked.
3. **Version 0.3: locate with quantize, and offset.**
   - Contents: the two operations; MIDI ticks as a unit of both (A4); `before-origin`; locate passing IV1 to IV3 unchanged; the round-trip properties (A3).
   - Why here: locate is the brief's second priority, and offset, its third, needs locate for its result coordinate.
4. **Version 0.4: phase, coincidence, window and count.**
   - Contents: the four operations, with count (A1) reusing the window's counting; the loop length (A6) and the minimum step (A5); window's tiling properties.
   - Why here: phase and coincidence share the lcm work; window and count serve the renderer and replace the viewer's budget arithmetic.
5. **Alongside: the exact crate.** Extract it (Tier 2, item 4), then move the viewer onto count, locate and resolve. This removes the second fraction type and the viewer's own arithmetic (F1, F2).
6. **After a new scope decision:** rational tempo, then pre-roll, then tempo and meter maps.
7. **Later:** pulse trains (A2), per-cycle anchors (D8), batching and compact output, the ramp policy, and multi-timeline alignment.

### What the Seed Designer and Ratio Space can do after each release

The repository defines no milestones for these tools, so each first usable milestone below is my reading of the brief (inferred; correct it if it differs):

- **Seed Designer:** one editable cycle laid over a chosen length (a rational number of bars, beat spans, note values or seconds), with its crossings and envelope points as exact frames and its durations in note values. Reading the cycle as a waveform or filter at audio rate is a second step.
- **Ratio Space:** several cycles whose lengths are rational numbers of bars, all starting together, with their exact onsets, the phase of any point in each, and their coincidence points and period.

| After | Seed Designer | Ratio Space |
|---|---|---|
| 0.2 | Exact frames, seconds and frames at other rates for any point it can name as (bar, span, fraction). A cycle exactly one beat span long maps phase to fraction directly. Any other length needs the tool to split phases across spans itself, the arithmetic the substrate exists to remove, and durations in note values are not available. **Milestone: not yet** | Exact frames for onsets it can name as coordinates, such as k/3 of a span. A cycle that crosses span boundaries, its phase and its coincidences all need the tool's own time arithmetic. **Milestone: not yet** |
| 0.3 | Crossings and envelope points as offsets from the cycle's anchor by phase × length, in bars, spans, whole notes, seconds or frames, carried across span and bar lines. Durations in note values as whole-note offsets. Edited or analysed points back to coordinates (locate), and snapped to divisions with exact residuals (quantize). At most 10,000 points a request. **Milestone: reached** for the rhythm, envelope and song-form readings, within one tempo and meter | Exact onsets of each cycle as offsets from the shared anchor by k × length: the tool chooses k in its own ratio arithmetic, and the engine does every conversion to time. Onsets back to coordinates. Phase and coincidence still need the tool's own time arithmetic. **Milestone: not yet** |
| 0.4 | The waveform and filter readings: `cycleFrames`, the whole-frame loop length (A6) and a minimum step (A5) for the Nyquist check. The grid drawn block by block behind the cycle (window) | The phase of any point in any cycle; exact coincidence points, and the period, of cycles that share an anchor. **Milestone: reached.** Still not covered: cycles anchored at different points (D8) |
| Later | Pulse trains with a repeated phase pattern, so that a reading over a whole song is one request instead of many | Pulse trains, for onsets over long ranges, merged with grid ticks and enumerated block by block; per-cycle anchors (D8) |

**Pulse trains (A2) are not needed by either tool for its first usable milestone.** Both can list their own points (crossings, or k × length) and send them to offset, 10,000 a request, with the engine doing every conversion to time. Pulse trains matter afterwards:

- for readings that run to many thousands of repetitions;
- for cycle onsets merged with grid ticks, with shared onsets listed once, as in a grid;
- for rendering cycles block by block.

So A2 belongs after 0.4, as the next feature both tools would use. Song form across tempo or meter changes needs the maps of Tier 2, which wait for the scope decision in step 6.
