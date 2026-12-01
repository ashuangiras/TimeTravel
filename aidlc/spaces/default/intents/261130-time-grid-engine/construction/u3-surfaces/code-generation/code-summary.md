# Code Summary — u3-surfaces (Bolt 3)

What Code Generation built for U3, the complete command line tool and the complete browser bridge, as of plan Steps 1 to 12 (Step 13 is the final check and the commit of the records; the owner's approval of the Bolt follows). Branch `bolt-3-u3-surfaces`, from `main` at `dd1015f`; seven commits (`267ebea` to `17998b7`) that the squash merge will fold into one. The full evidence is in `checkpoint-evidence.md` in this folder.

## Files created or modified

Everything is under the repository root. 15 files changed, about 2,050 lines added and 80 removed. Nothing in the engine, the decoder, the bridge or the viewer changed; `scripts/check.sh` and `Cargo.lock` did not change.

| Path | What changed |
|------|--------------|
| `crates/timetravel-contract/src/messages.rs` | `ContractError::unexpected_argument()`: code `malformed-request`, rule `unexpected-argument`, no field, the constant message "The tool takes no arguments. Send the request on standard input: timetravel < request.json" (BR1.2) |
| `crates/timetravel-contract/tests/vocabulary.rs` | The constructor added to the list the vocabulary test compares with the contract summary's rule table, and a message test (shows the invocation, names no argument) |
| `crates/timetravel-cli/src/runner.rs` | `run_with_args(arguments, input, stdout, stderr, engine)`: if any argument is given, the one `unexpected-argument` error is written through the existing `report` helper (exit 2) without touching `input`; otherwise `run` is called unchanged. Arguments are `OsString` and never decoded. 8 new tests with injected streams |
| `crates/timetravel-cli/src/lib.rs`, `src/main.rs` | `run_with_args` exported; `main` passes `std::env::args_os().skip(1)` |
| `crates/timetravel-cli/tests/process.rs` (new) | Real-process tests with a bounded wait (10 s, then kill and reap): the argument refusal with standard input held open (ordinary, `--help`, non-UTF-8 argument), the broken pipe on case d (exit 1, one `internal-failure`), and two tests of the wait helper itself |
| `crates/timetravel-cli/tests/agreement.rs` | Tempo 121, a request of exactly 1,048,576 bytes (S7), a multibyte request over the cap by one byte (S9), and a test naming the one case the bridge cannot take (`raw/invalid-utf-8`); the Node check counts the new cases |
| `crates/timetravel-measure/src/cli_measure.rs` (new) | The end-to-end measurement of the real executable: fresh process per run, concurrent drains into a tally, per-run checks, nearest-rank p50 and p95, a separate peak-memory pass under `/usr/bin/time -l` parsed by label, the report with no verdict; 18 unit tests |
| `crates/timetravel-measure/src/shared.rs` (new), `src/main.rs`, `Cargo.toml` | The case-list reader and the nearest-rank percentile moved unchanged into `shared.rs` (`pub(crate)`) and included by both programs; the `cli_measure` binary declared; the timing program's behaviour and report unchanged |
| `aidlc/.../inception/contract-design/contract-summary.md` | The vocabulary row, the sentence in the versioning paragraph (a caller treats an unknown rule under a known code as that code) and the C2 arguments line; the contract version stays `0.1` |
| `README.md`, `measure/README.md`, `docs/checkpoints/b3-u3-surfaces.md` | The "no arguments" line and the refusal's message; the `cli_measure` command and method; the tool's baselines with date and method; the short checkpoint summary |

## Review notes built in

All five Infrastructure Design review notes and the seven NFR Design review notes named in the plan were built as stated: `cli_measure` ignores the counts of `measure/cases.txt` and runs a, c, e, f, g; the first memory pass is case g and needs exit status 2; stderr is split by line, never at the first newline; the byte unit is confirmed by the typical request's figure between 1 MiB and 1 GiB; case g is checked for `limit-exceeded` on `positions`; the broken-pipe test generates case d's request itself; the red commit compiles through a stub `run_with_args`.

## Lint exceptions

One scoped allow family, in `shared.rs`: `#[allow(dead_code, reason = …)]` on the four `Case` fields that `cli_measure` does not read, each with its reason, because Clippy runs with `-D warnings` over every target. No crate-wide allow, no `unsafe`, no dependency.

## How it was checked

`bash scripts/check.sh` passed in 3 min 00 s with 97.39 % engine line coverage; `cargo test --workspace --locked` gives 444 passed (37 new), 0 failed, 1 ignored. The CLI measurement ran once in full with every run checked. See `checkpoint-evidence.md`.

## Decisions kept open for the owner at the checkpoint

The message wording; contract version `0.1` with the unknown-rule sentence; the split of real-process tests into `process.rs`; the shared helper file; the CLI baselines.
