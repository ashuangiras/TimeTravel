# Reliability Design — u3-surfaces

How the tool and the bridge keep giving one outcome per run and the same answer everywhere. Decisions are numbered RD1 to RD7. This is a design, not code.

## Sources

- **NR** `../nfr-requirements/reliability-requirements.md` (NFR2.1, NFR2.2, NFR2.3, NFR10.7 to NFR10.10, NFR1.1); **NDQ** Q3 A.
- **FD** `../functional-design/rules.md` (BR1 to BR4), `functional-spec.md` (S1 to S15); **CS** C2, C3.
- `crates/timetravel-cli/src/runner.rs` (exit constants `EXIT_OK` 0, `EXIT_INTERNAL_FAILURE` 1, `EXIT_REQUEST_FAILURE` 2; helpers `read_capped`, `caught`, `write_line`, `report`).

## Decisions

| ID | Decision | Serves |
|----|----------|--------|
| RD1 | **Exit codes keep their one source.** The argument refusal returns `EXIT_REQUEST_FAILURE` (2) through the runner's existing `report` helper, so it is written, counted and failure-handled exactly like every other request failure: if standard error cannot be written, the program exits 1 and writes nothing else. No second code path decides an exit code. | NFR10.7 |
| RD2 | **Argument refusal cannot hang** (SC1 of the security design): the reader is never touched. The test proving it is bounded at 10 seconds with kill and reap (SC6). | NFR10.8 |
| RD3 | **Write-failure exception unchanged.** A failure after part of a result reached standard output keeps that output, exits 1 and reports one `internal-failure` on standard error if it can; a read that fails part way never reaches the engine. The logic is covered by the existing runner tests; U3 adds one **real-process test** of the broken pipe: the program runs case d, whose request the test **generates itself** (10,000 bars of 4/4, no divisions, the same parameters as `measure/case-d-ruler-10000-bars-4-4.json`) so the pre-merge tests do not read a measurement file; the test first checks (through the library) that the whole result is over 1 MiB (it is 8,397,511 bytes, measured during review), reads exactly one byte from the program's standard output, drops that handle, then waits (bounded) and asserts exit code 1 and that standard error holds exactly one line that decodes as a structured `internal-failure`. | NFR10.9 |
| RD4 | **One cross-surface agreement test.** The existing `agreement.rs` stays the single place that compares the library, the real program (as a process) and the compiled bridge (in Node) as **full documents**. It gains: the argument cases (through `run_with_args` and the real process), the exact-cap and multibyte boundary requests, and tempo 121 (a result, built in the test from the one-bar request). The invalid-UTF-8 case remains inapplicable to the text-only bridge and is checked through the library's byte decoder and the real tool. | NFR2.1 |
| RD5 | **Superseded U1 outcomes stay asserted** at their current results: frame rounding `floor` is `invalid-field`, a very large sample rate is `limit-exceeded`, tempo 121 is a result. | NFR2.2 |
| RD6 | **Determinism.** No clock, randomness, environment or argument value reaches an answer; the same request gives the same bytes on every surface and across runs; the compatibility test of U2 covers builds. | NFR10.10 |
| RD7 | **Exact values stay strings** across both surfaces (SC7); the full-document comparisons catch any conversion. | NFR1.1 |

## Failure domains

| Failure | Shows as | Reach |
|---------|----------|-------|
| Any argument | One `unexpected-argument` error, exit 2, stdin unread | One run |
| Request failure | One error line on stderr, stdout empty, exit 2 | One run |
| Read, write or flush failure; caught panic; `internal-failure` | One `internal-failure` line (when stderr is writable), exit 1 | One run |
| Bridge call | One outcome document; a trap is the viewer guard's concern | One call |
| A hung child in a test | Killed and reaped after 10 seconds, test fails | The test |

## Assumptions & Open Questions

- The Rust runtime ignores the broken-pipe signal, so a write to a closed pipe returns an error (checked on the real program during review; RD3 keeps it checked on every run). [reviewed]
