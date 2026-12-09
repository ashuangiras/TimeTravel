# Red / green evidence, B3 (contract 0.6)

## Red 1: engine decoded path (`crates/timetravel-engine/tests/preroll.rs`)

Command: `cargo test -p timetravel-engine --locked --test preroll` on the 0.5 build
(branch `b3-u2-pre-roll-0-6`, after baseline commit `e2f7437`, no `src` change).

Result: 20 tests, 19 failed, 1 passed.

- The 19 failures are the 0.6 behaviours. Each request that names `"0.6"` gets
  `unsupported-version` ("Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5").
  `preroll_before_origin_is_still_raised_at_0_3_to_0_5_and_never_at_0_6` passes its
  0.3–0.5 loop and fails only at the 0.6 half (line 197).
- The one pass, `preroll_requests_that_name_0_1_to_0_5_keep_refusing_zero_negative_and_signed_positions`,
  is the pin on unchanged behaviour. It must stay green through every later step.

Green 1 (decoded path): after the behaviour (commit `4b8b0c0`) the same command gives 20 passed, 0 failed.

## Red 2 and green 2: the typed entries and the version gate

`crates/timetravel-engine/tests/preroll_typed.rs` builds each of 17 cases by hand for the typed entries and by JSON for
`answer_any_encoded`, at 0.5 and at 0.6, and compares the two answers (every error text identical, every result equal).
It could not compile before the typed types were signed (red: `expected u128, found i64`, `TypedFraction` for seconds); it
passes after (2 passed): at 0.5 all 17 are refused with version 0.5, at 0.6 16 are answered and the 17th (a `count` whose
end precedes its first frame) is refused as allowed-range, the same on both entries.

## Evidence that the model, not the engine, decided the expectations

- `fixtures/derivation/model_0_6.py` reproduces the 200 recorded 0.5 generated results byte for byte (length and SHA-256) before
  any 0.6 fixture was written from it.
- The 95 fixtures of `fixtures/contract-0.6/` and the 54 E3 lines were derived by the model; the engine then agreed on the
  first run of each (library decoded and typed, real CLI, bridge text entry, compiled Wasm in Node), with no fixture or engine
  edited to make them agree.
