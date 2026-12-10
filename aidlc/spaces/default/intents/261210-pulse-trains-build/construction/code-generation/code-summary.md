# Code Summary: contract 0.8, pulse trains (`pulses` and `pulse-count`)

Branch `a2-pulse-trains` from `a54f9f4`. Code frozen at `6e84039` (81 files changed from `a54f9f4`); the checkpoint document `d7b1bfa` makes 82. After the Code Generation review (Request Changes) two commits were added: `1c0ca5b` (tests only) and `8943501` (documents only), still 82 files changed. Final candidate `8943501`.

## Files created or modified

| Commit | What | Main files |
|---|---|---|
| C1 `c22649b` | red tests | contract `pulses_decode.rs`; engine `pulses.rs`, `pulses_typed.rs`, `pulses_properties.rs`, `pulses_order.rs`, `pulses_gate.rs`, `pulses_compat.rs`, `replay_0_8.rs` |
| C2 `0f50ca2`, fix `cc59ae3` | contract crate | `version.rs` (eight versions; four gates, each with a 0.8 arm), `request.rs`, `result.rs`, `decode.rs` (A2-D11 order), `messages.rs`, `limits.rs`, `lib.rs`; `docs/schema/{request,outcome}-0.8.schema.json` |
| C3 `8197e55` | engine | new `pulse.rs`; `api.rs` (typed and decoded entries, `answer_any` dispatch); `window.rs` (`cut` extracted, no behaviour change); retargeted tests; PT1 doctest |
| C4 `57690d0` | cli and bridge | `agreement.rs` (eight-version lists, three new cross-surface tests), doc comments, bridge unit test |
| C5 `8c74527` | fixtures | the four live fixtures, `fixtures/contract-0.8/` (1 grid, 5 ops, 6 raw), four edited generators and manifests, new `generate_fixtures_0_8.py` and `MANIFEST-0.8.sha256`, fixture tests |
| C6 `85e4a27`, C7 `6e84039` | documents | `docs/wire-reference.md`, `docs/api.md`, `README.md`, `fixtures/compat/README.md`, `fixtures/derivation/{README,MESSAGES}.md` |
| C8 `d7b1bfa` | checkpoint | `docs/checkpoints/a2-pulse-trains-0-8.md` |
| C9 `1c0ca5b` | tests only (review round 1) | `agreement.rs`: PT2, PT13 and GV1 built at run time, run on the library, the real program, the bridge text entry and the compiled bridge in Node; each asserts surface agreement and the independently calculated table (a deliberate change of one literal makes it fail); no production code, no committed fixture bytes |
| C10 `8943501` | documents only | `docs/api.md` (`Operation::ALL` paragraph), checkpoint document (carried-forward items) |

Not changed: the viewer, viewer-core, exact and measure crates (identical tree hashes), the frozen compatibility records and their SHA-256 pins.

## Key implementation decisions

- The wire member is `cycleLength` (unit and amount); the anchor is optional with default (1,1,0); pulse `k` satisfies `measure(t) = measure(anchor) + k * cycleLength` in frames, seconds, whole notes, bars or spans, so the lattice runs into pre-roll with negative `cycle` indices and across `changes`.
- Membership follows the `window` rules (`time` or `nearest-frame`) clamped to the timeline `[F, L)`. `pulse-count` is the difference of two ceilings, may exceed the 10,000 `pulses` limit and refuses only above 2^127 - 1.
- A2-D11 order: `window`, `cycleLength`, `anchor`, `assign`, `frameRounding` in steps 4 to 6 (a coordinate anchor's bar limits are step 6), then 7.1 to 7.6.
- Version gate: `Operation::ALL` keeps ten names for 0.4 to 0.7; `ALL_0_8` has twelve; `pulses` and `pulse-count` at 0.2 to 0.7 give the same answer as any unknown name, at 0.1 `unknown-field`.
- Compatibility replay: frozen requests under their original versions, then rewritten to `"0.8"` with named exception classes (L, A, G, P, C, N, O) in `replay_0_8.rs`.

## Test coverage

- `cargo test --workspace` on the frozen candidate `6e84039`: 1,869 passed, 0 failed, 43 ignored. Engine line coverage 97.89% (floor 80%). On `8943501` the targeted checks (fmt, clippy for the CLI, the agreement tests: 57 passed, `pulses`: 41 passed, CLI and bridge tests) are green; the full-check results are not re-run (see `verification-evidence.md`).
- New test files: eight (list above), plus new cases in `fixtures.rs`, `fixtures_format.rs`, `agreement.rs`.
- `check.sh` PASSED (23 min 18 s); `check-recorded.sh` PASSED (13 of 13 browser checks); 20,000-request differential against `a54f9f4`: 0 differences.
- Advisory reviews: READY twice (before the freeze, one minor documentation finding fixed in C7; at the gate, one major finding, closed by C9, and five minor, closed or carried forward below).

## Tests written but not executed

- None skipped. The 43 ignored tests are the existing opt-in measurement and matrix tests; the matrix ones ran in `check.sh` step 4c.
- Not run: any Safari, Firefox, VoiceOver or normal-window browser check (no viewer change in this build).

## Deviations from the plan

1. **Fixture budget.** The plan estimated 42,100 bytes of additions; the first measurement was 71,114 (and 3,016,425 total, over the cap). PT2, PT13 and GV1 became run-time tests (PX2 and CL4 stay as fixtures), and the 400/3 class A probe's committed 0.8 result became the 0.7 fixture rewritten at run time (the plan named two committed grid files; one remains). Final additions 44,815 bytes against the 45,000 stop rule; total 2,990,126 of 3,000,000, **so 9,874 bytes of headroom remain; only the cap is enforced (`check.sh` step 3c), the 45,000-byte rule is a manual measurement.**
2. **Fixture tests added.** The plan listed no tests for the committed 0.8 fixtures; `contract_0_8_*` tests in `fixtures.rs`, a format test and an agreement test were added so that every committed fixture is checked.
3. **Three existing tests retargeted beyond the plan's list:** `timing.rs` and `window.rs` (contract) and `fixtures_format.rs` pinned the seven-name list for the two live fixtures; they now pin eight names, with no assertion weakened.
4. **Regeneration order.** `probe_results_0_7.py` rewrites `MANIFEST-0.7.sha256`, so it runs before `generate_fixtures_0_7.py`, not after (the plan said after). Reruns are idempotent.
5. **Two 0.7 grid probe fixtures** (`contract-0.7/grid/*-original-probe-at-0-7.json`) changed by about 51 bytes each because their prose says "retargeted to 0.9" now; they are generator output, not frozen records.
6. **Runtime miss (carried forward).** `check.sh` took 23 min 18 s against the five-minute aim (earlier runs 6 to 8 minutes); step 4c alone took 3 min 23 s against about 1 min. Only that step has a stated comparison, so about 14 minutes of the increase have no investigated cause. It is a measured target, not a gate, and every later squash commit runs `check.sh` (step times: `verification-evidence.md`).
7. **Cross-surface agreement** for PT2, PT13 and GV1 (library only after deviation 1) was added at run time in `agreement.rs` (commit `1c0ca5b`): library, real program, bridge text entry and compiled bridge agree with each other and with the independent tables; no committed bytes, no production change. Closes review finding R-01.
8. **Traceability and counts (review findings R-02, R-03).** The A2-D4, A2-D6, A2-D9 and A2-D10 rows now name the test or document that holds the decision (`pulses.rs`, `fixtures.rs`, `docs/api.md`, `scripts/check.sh`: the last enforces the cap only). The file count is 81 at `6e84039`, 82 with the checkpoint document, and 82 at `8943501`.
9. **`Operation::ALL`.** It intentionally keeps the ten legacy operations; callers that enumerate the operations of 0.8 use `ContractVersion::operations()` or `Operation::ALL_0_8` (`docs/api.md`; the rustdoc on `Operation::ALL` already says so, and no production file was changed). Closes R-06.

## Release notes for the owner

- The one intended change to an old answer is the supported-version list, which now ends `0.8` in every unsupported-version error and in the `operation` message of 0.8 requests.
- `Operation`, `AnyRequest` and `Answer` gain variants and `SUPPORTED_VERSIONS` has eight entries; the migration note is in `docs/api.md`. No stability is promised.
- The five-minute `check.sh` aim remains missed and measured; performance figures are not gates.
