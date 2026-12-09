# Cross-unit traceability: TimeTravel contract 0.6 (B3)

**Verdict: PASS.** `aidlc engine sensor-traceability --stage build-and-test` reports `pass: true`, no uncovered element and no hand-offs. The intent has no Units (zero-Unit scope), so the single traced element is the work itself.

| ID | Decision | Covered | Built in | Verified by |
|---|---|---|---|---|
| B3-U2 | Contract 0.6: positions before bar 1 (option B, bar 1 stays at frame 0, bars 0 to -999, signed frames and seconds, limit `pre-roll-bars` 1,000), one version gate, unchanged tie rule, windows across zero, the typed-API source break, supported versions 0.1 to 0.6 | yes | `crates/timetravel-contract/src/{version,limits,messages,request,result,decode}.rs`, `crates/timetravel-engine/src/{api,exact,exact_wide,timing,cycle,coincidence,window,count,range,operations}.rs`; tests `crates/timetravel-engine/tests/preroll.rs` | engine `preroll`, `preroll_typed`, `preroll_properties`, `fixtures`, `replay_0_6`, `compat_0_6`; CLI `agreement`, `matrix` (`check.sh` steps 4, 4b, 4c, 5 at `1bff729`) |

Decisions traced inside B3-U2, each with its evidence:

| Decision | Evidence |
|---|---|
| Model and floor: bar `b` starts at `(b-1) x B`; floor at bar -999; refusal paths named | `fixtures/contract-0.6` raw cases; `preroll.rs` |
| One gate `position_domain()` for decoder, decoded and typed entries | `preroll_typed.rs` (17 cases, 0.5 and 0.6); review Q2 |
| Ties: an exact half goes to the later frame, tested below zero | `preroll.rs`, `preroll_properties.rs`, fixtures `reexpress-half-frame-ties-nearest`, `window-tie-*` |
| Windows across zero tile; lowest start; small window under the position cap succeeds where the whole bar would not | fixtures `window-tiling-*`, `window-small-window-in-bar-0-of-a-huge-grid`, `window-full-bar-over-the-position-cap` |
| `before-origin` only at 0.3 to 0.5 | `preroll.rs`, replays |
| Compatibility: frozen records untouched; E1, E2, E3 compared exactly and apart; 851 rewrite cases, 821 matrix cases, earlier raw cases as written | `compat_0_2` to `compat_0_6`, `replay_0_6`, `matrix` (see `test-results.md`) |
| Accepted exception: a `reexpress` frame is judged against the exact-value bound only (owner, 2026-12-09) | `contract-proposal.md` addendum; checkpoint document; fixture `reexpress-negative-frame-to-other-rates`; wire reference "The floor" |
| Typed Rust API source break documented with a migration note | `docs/api.md` |
| Data cap 2,400,000 bytes | `check.sh` step 3c: 2,385,457 bytes |
