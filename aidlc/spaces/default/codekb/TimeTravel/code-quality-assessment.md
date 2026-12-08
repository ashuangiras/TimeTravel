# Code quality assessment

Snapshot `90030ec` (shipped contract 0.4 at `448c679`). Nothing was run: figures marked "record" come from the 0.4 Build and Test record (`aidlc/spaces/default/intents/261208-contract-0-4-window-phas/construction/build-and-test/test-results.md`) at the tested commit `86903b3`, whose `crates/*/src` equal this snapshot's.

## Ratings (3-point scale, from reading, not measurement)

| Aspect | Rating | Evidence |
|---|---|---|
| Naming clarity | good | domain names (`BarLayout`, `SplitTime`, `Placer`, `unavailable_spans`) with doc comments that cite the contract section |
| Function size | not measured | `api.rs` is 3,181 lines in one file; no per-function measurement was made |
| Error handling | good | every failure is an error value; clippy denies `unwrap`, `expect`, `panic`, indexing; first problem wins with a fixed order |
| Test presence | good | see below; every operation has fixtures, unit tests, a model comparison and a three-surface agreement test |
| Duplication | fair | bar start `(b − 1) × B` in four engine places plus the viewer (`range.rs:185-197`, `exact.rs:1251`, `operations.rs:292-310`, `count.rs:70-90`, `tiles.rs:632-640`); two fraction types (`ExactFraction`, viewer `Ratio`) |
| Dead code | good (not exhaustively checked) | `clippy -D warnings` on all targets is a step of the pre-merge check |

## Tests

- Per-file `#[test]` counts (this scan's `grep -c`): engine tests 20 files (for example `reference_model.rs` 82, `exact.rs` 51, `timing.rs` 48, `generator.rs` 42, `api.rs` 40); contract tests 9 files (`window.rs` 57, `operations.rs` 30, `timing.rs` 30); CLI `agreement.rs` 46, `matrix.rs` 17, `process.rs` 15; viewer-core about 30 files; in-`src` tests in `exact_wide.rs` (5), `runner.rs` (24), bridge (14).
- Record at `86903b3`: `check.sh` PASSED, 3,351 `test result` lines summed (not distinct tests; the suite runs again under `force-wide` and under coverage), 69 ignored; line coverage 97.75% against the 80% floor; `check-recorded.sh` PASSED; `verify-clean-checkout.sh` on `448c679`: Full run: yes.
- Independent oracles: `BigRational` models (`reference_model.rs` 7,922 lines, `support_0_4.rs`), an `i128` model (`cli/tests/support/model_0_4.rs`), Python derivations (`fixtures/derivation/`).
- Ignored by design (run by step 4c or on purpose): `matrix.rs` tests, `model_agrees_on_divisions_24000_and_24001`, the three `capture_outcomes_*` tests, the fixture and matrix regenerators.
- Gaps found by reading: `ExactFraction::nearest` for a negative exact half is not pinned by any test (`tests/exact.rs:141-154` and `:457` use non-negative values); the only negative-value tests are floor and ceil of −1/2 (`tests/exact.rs:73-74`) and the `Negative` refusals. No frozen 0.4 record exists (`outcomes-0-4.tsv` absent). Browser and latency evidence for 0.2 to 0.4 is limited (see `business-overview.md`).

## Linting and gates

`cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; a second clippy run for the engine with `force-wide`; wasm32 clippy for the bridge and the viewer (shipped and `measure` feature); build with shipped-output marker searches (`force-wide` marker, measurement-only names, recorded-mode strings, `guard_check`); dependency confinement (3b); committed test data at most 2,000,000 bytes with required files present (3c); tests (4), engine tests under `force-wide` (4b), cross-surface matrix with declared counts (4c), coverage (5). The aim of five minutes is a measured miss: 15 min 03 s at `86903b3` (record).

## Documentation

`README.md`, `docs/api.md` (integration guide), `docs/wire-reference.md`, `docs/browser-support.md`, schemas, 11 checkpoint files, three contract proposals. Doc comments are extensive and quote requirement and decision IDs (BR, NFR, D). Drift found:

- `docs/api.md:1078` ("What is internal") omits `coincidence`, `count`, `cycle`, `timing`, `window` that `engine/src/lib.rs:158-169` lists.
- `contract/src/result.rs:8-9` says only a `locate` residual numerator may be negative; `PhasePoint.cycle` (`result.rs:388-390`) is signed too.
- `docs/proposals/substrate-review.md` line references are from commit `1e5d6a6` and mostly stale (for example `parse_tempo` is at `timeline.rs:272`, not 249).
- Some messages hard-code a number as text instead of reading `limits.rs`: the tempo digit-limit messages say "6 digits" literally (`messages.rs:524-541`), while other messages format `limits::BAR_NUMBER` (`messages.rs:719`, `:745-776`).

## Technical debt signals

| Signal | Location | Why it matters for Tier 2 |
|---|---|---|
| One-timeline assumption spread over many modules | `timeline.rs`, `exact.rs` (`BarLayout`), `range.rs`, `generator.rs`, `timing.rs`, `count.rs`, `window.rs`, `cycle.rs`, `coincidence.rs`, viewer `estimate.rs`, `tiles.rs`, `planner.rs` | a map or a moved origin touches all of them |
| Negative values refused in many places | `exact.rs:365`, `:460`, `:494`, `:955`, `:1269`, `:1314`; `api.rs:476-481`, `:1425`, `:1992`, `:2720` | negative faults map to `internal-failure` today (`api.rs:476-481`), so a bug that produces one surfaces as an engine failure, not a request error |
| `api.rs` size and breadth | `api.rs` 3,181 lines | every operation and every typed wrapper changes in one file |
| `exact.rs` mixes concerns | `exact.rs:1132-1328` | blocks a clean extraction of an exact crate |
| Field lists not version-aware | `decode.rs:716-726` | a field added after 0.2 is accepted by older versions unless made version-aware |
| Frozen records tied to source trees | `compat_0_2.rs:64`, `compat_0_3.rs:66`, `compat_0_4.rs:105` | each capture must happen before any source edit; guards refuse otherwise |
| Test data headroom | 1,625,629 of 2,000,000 bytes (read-only count) | about 374 KB for new fixtures and records; `TEST_DATA_REQUIRED` needs a manual update (`check.sh:636`) |
| Slow gate | `check.sh` 15 min 03 s at `86903b3` (record) | the aim is five minutes; a measured miss, not a gate |
| Lint allows | `contract/src/result.rs:616`, `engine/src/exact.rs:51` | two scoped allows; zero TODO, FIXME, HACK in the five scanned source trees |
| Viewer tied to 0.1 and one bar length | `settings.rs:316`, `tiles.rs:632-640`, `estimate.rs:138-152` | unchanged since `1e5d6a6`; unverified in Safari, Firefox after Bolt 2, screen readers |

## Process notes carried in the records (not correctness failures)

Tests and implementation were committed together in the 0.4 Code Generation work (no red-first commit in history); `check.sh` aim missed; Safari, Firefox after Bolt 2, VoiceOver and other screen readers, non-headless windows, a real trap outside headless Chrome and Node, and the 164-frame walkthrough remain unverified (`docs/proposals/substrate-review.md`, Tier 1 closeout).
