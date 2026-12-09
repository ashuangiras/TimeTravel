# B5 red and green evidence

Written in Step 2 (red tests). The green rows are added in Steps 3 to 5. Not committed; the record is carried into the intent record at Step 8.

## Step 2: red

| Step | Command | Result |
|---|---|---|
| 2 | `cargo test -p timetravel-engine --locked --test layout` | Does not compile (red, as intended): `error[E0432]: unresolved import timetravel_engine::coprime` (`tests/layout.rs:13`: "could not find `coprime` in `timetravel_engine`") and `error[E0432]: unresolved import timetravel_engine::layout` (`tests/layout.rs:15`: "could not find `layout` in `timetravel_engine`"); `could not compile timetravel-engine (test "layout") due to 2 previous errors`. |
| 2 | Scratch validation of `crates/timetravel-exact/tests/api_surface.rs` against today's engine module: a temporary copy under `crates/timetravel-engine/tests/zz_scratch_api_surface.rs` with `use timetravel_engine::exact as timetravel_exact;`; `cargo test -p timetravel-engine --locked --test zz_scratch_api_surface --test zz_scratch_failure_conditions --test zz_scratch_layout` | api_surface: **16 passed, 0 failed**. Also **16 passed** with `--features force-wide`. |
| 2 | Same command, `failure_conditions.rs` (temporary copy `zz_scratch_failure_conditions.rs`) | failure_conditions: **22 passed, 0 failed**. Also **22 passed** with `--features force-wide`. |
| 2 | Same command, `layout.rs` (temporary copy with the imports pointed at today's `timetravel_engine::exact`) | layout: **12 passed, 0 failed** (11 moved tests, 1 new: `exact_layout_locate_returns_a_location`, which names `Location` so the import is used). |
| 2 | The three scratch files deleted | `ls crates/timetravel-engine/tests | grep zz` finds nothing; none committed. |
| 2 | `bash scripts/verify-exact-example.sh` (the crate and the example do not exist yet) | Fails (red, as intended), exit 1: `verify-exact-example: FAILED: crates/timetravel-exact/Cargo.toml does not exist (the crate is not there yet)`. |
| 2 | Script dry run (not committed): the script copied beside a throwaway fake crate under `target/` (today's `exact.rs` as `lib.rs`, the plan's example) | Checks (a) to (d) all printed `ok` and the script printed `verify-exact-example: ok`; the throwaway tree was removed. This shows the green path of the script, not that the real crate passes. |
| 2 | `cargo fmt --all -- --check`; `rustfmt --check --edition 2024` on the three new test files | Clean. |

## Finding recorded for Step 5 (crate docs and the two baseline corner cases)

The plan's example "the start of bar 18 is exact and the start of bar 19 is `Overflow`" holds for the **resolved position's components** (whole frame, remainder in [0, 1), elapsed seconds), each judged as its own reduced fraction, not for the sum as one fraction. Checked by Python `fractions` and by `remainder-threshold.py`: the sum of the first N bar lengths 115,200,000 / (1000 + k - 1), as one reduced fraction, has a part beyond `2^127 - 1` from **N = 16** (fits for N <= 15). The components all fit for N <= 17 (bar 18), and for N = 18 (bar 19) the elapsed seconds (numerator about 1.3 x 10^39) are beyond the bound while the whole frame (2,056,177) and the remainder fit. `tests/failure_conditions.rs` pins both facts: `the_refusal_depends_on_the_sequence_summed_not_on_a_count_of_operations` (single fraction: ok to 15, refused 16 to 21) and `the_start_of_bar_18_answers_and_the_start_of_bar_19_refuses` (components: ok to N = 17, seconds refused at N = 18). The crate docs should say "the start of bar 19 is refused" about the output's components, not "the sum".

## Steps 3 to 5: green

| Step | Commit | Command | Result |
|---|---|---|---|
| 1 | `e093d1e` | `cargo test --release -p timetravel-engine --locked --test compat_0_8 -- --ignored --exact capture_outcomes_0_7` (once, unchanged tree, guards: `git diff --quiet HEAD -- crates`, four `src` tree hashes) | 70 cases captured (50 generated, 20 corner); replay `compat_0_8` 10 passed, 1 ignored; data 89,140 bytes (the size-S first try, 124,771 bytes, exceeded the 100,000-byte stop rule and was reduced to 5 per operation before capture) |
| 3 | `9f355c9` | U5 gate: search of `exact.rs`/`exact_wide.rs` for `crate::` and timeline words; layout 12, exact 40, timeline 24, timeline_map 15, count 19, api 40, generator 42, range 18, `compat_0_2` to `compat_0_8` 75 (7 ignored), `replay_0_5` to `replay_0_7` 27, `reference_model` 75 passed (8 ignored, about 60 s); `git diff -M` and a body comparison; fmt; clippy `-D warnings` | all passed; moved bodies identical; the conductor re-ran the search and `layout`, `exact`, `compat_0_8`, `timeline_map` (12, 40, 10, 15 passed) |
| 4 | `968ab23` | `cargo test -p timetravel-exact --locked` (5 unit, `api_surface` 16, `exact` 39, `failure_conditions` 22), also `--features force-wide`; engine targeted set and `reference_model`; `compat_0_8` and `exact_bound_api` with `force-wide`; `cargo tree`; `check.sh` steps 3 and 3b run in isolation; `Cargo.lock` diff | the previously red crate tests now pass with no expectation changed; num-bigint 0.5.1 only below `timetravel-exact`; `Cargo.lock` differs by the new package, the moved edge and `num-rational` under the crate's dev-dependencies; the conductor re-ran the crate tests (all passed) |
| 5 | `7183b97` | doctests (3), `cargo doc` with `-D warnings`, example run, `bash scripts/verify-exact-example.sh` (a to d ok), fmt, clippy, engine targeted tests | all passed; no support-tier name in the generated docs; the conductor re-ran the standalone check and the example |
| 6 | `9e29b2b` | comment-only edits (engine `layout.rs` doc, `tests/timing.rs`, `tests/layout.rs` header) | fmt clean, `cargo doc` clean, `layout` 12 and `timing` 48 passed |
| 6 | `55b3b67`, `1743b5f` | the advisory review (READY, 5 Minor, all fixed before the freeze): `cargo fmt`, `cargo doc -D warnings`, doctests (3), clippy on the exact crate, `bash scripts/verify-exact-example.sh` (a to d ok, support-tier names now read from the crate: 10 names), the extended `force-wide` feature listing run by hand for the CLI (engine and exact crate, shipped `[]`, control `[force-wide]`), `bash -n` on both scripts | all passed |
| 7 | frozen `1743b5f` | `bash scripts/check.sh` once (32 min 02 s): all steps passed incl. 3d; coverage 98.02 percent lines; test data 2,945,311 bytes | PASSED |
| 7 | frozen `1743b5f` | `bash scripts/check-recorded.sh` once (7 min 56 s), report `target/check-recorded/report-1743b5f-20261209T125420Z.txt` | PASSED, browser checks ran |
| 7 | frozen `1743b5f` | pre/post differential, `1b32b28` release CLI against `1743b5f`, 20,000 seeded requests | identical, 0 mismatches |
| 7 | `cd3075f` | documents only (checkpoint results) | no rerun needed; results stay attributed to `1743b5f` |

Red to green: the 12 `layout` tests (compile failure at `c8ee0a1`, pass at `9f355c9`), the crate's `api_surface` (16) and `failure_conditions` (22) (not compiled at `c8ee0a1`, pass at `968ab23`), and `scripts/verify-exact-example.sh` (exit 1 at `c8ee0a1`, `ok` at `7183b97`).
