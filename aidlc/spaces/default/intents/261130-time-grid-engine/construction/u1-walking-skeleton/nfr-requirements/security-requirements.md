# Security Requirements — u1-walking-skeleton

How U1 protects against hostile or broken input and keeps the local viewer private. TimeTravel has no accounts, no stored data and no network at run time, so authentication, authorization and compliance do not apply; the real risks are crashes, overflow and unsafe display of text coming from untrusted input.

## Sources

- **REQ** `../../../inception/requirements-analysis/requirements.md`: NFR7 (local platform), NFR9 (cost and local delivery), NFR10 (error handling).
- **CS** `../../../inception/contract-design/contract-summary.md`: the 1 MiB byte cap, the check order, the error codes and exit codes, and the rule that stderr is empty on success.
- **NQ** `nfr-requirements-questions.md`: Q4 (local safety, answered A) and Q5 (failure handling, answered A).
- **CR** `../../../ideation/feasibility/constraint-register.md`: C-10 (local delivery only) and C-11 (open-source tools only).

## Threats considered

| Threat | Where it could occur | Handled by |
|--------|----------------------|------------|
| Hostile or malformed request text (oversized, truncated, invalid UTF-8, repeated keys, huge numbers) | The command line tool, the bridge, the decoder | NFR10.3, NFR10.7, NFR10.8 |
| Memory-safety bugs | The engine and contract code | NFR10.6 |
| Engine or error text interpreted as page markup | The viewer | NFR10.9 |
| The local viewer server reachable from other machines | The development server | NFR7.2 |
| Data leaving the machine or being kept | Anywhere | NFR9.3 |
| A closed-source dependency, or a dependency with a known vulnerability | The build | NFR9.4 enforces the open-source rule only; the vulnerability risk is accepted, as the owner chose in Q4 (no audit tool in the pre-merge command) |

## Requirements

| ID | Requirement | How it is verified | Source |
|----|-------------|--------------------|--------|
| NFR10.6 | The engine and contract crates forbid `unsafe` code (the compiler rejects it). Other crates avoid it unless a tool requires it, and any use is recorded with a reason. | A crate-level `forbid(unsafe_code)` setting, checked by the build. | NQ Q4 |
| NFR10.7 | The 1 MiB cap is enforced on encoded input before parsing, by the command line tool while reading standard input and by the bridge at its boundary. Oversized input returns `limit-exceeded`. | The test generates oversized input; through the command line tool it exits with code 2. | CS, REQ NFR10 |
| NFR10.8 | A malformed, truncated, oversized or non-UTF-8 request never causes a panic, an overflow or an out-of-bounds access: it yields either its result (for a supported request) or one structured error. Non-UTF-8 input is tested at the shared decoder and the command line tool; the bridge takes text only in U1, so it is tested with malformed JSON and invalid-field cases. | Tests for malformed, truncated, oversized and non-UTF-8 input at the decoder, the command line tool and (text cases) the bridge. | NQ Q4, Q5 |
| NFR10.9 | The viewer shows engine and error text as plain text and never builds page markup from it. | A viewer test that feeds text containing markup characters and checks it is shown literally. | NQ Q4 |
| NFR7.2 | The local viewer server binds to `127.0.0.1` only. | A check of the serve command's address, recorded at the checkpoint. | NQ Q4, REQ NFR7 |
| NFR9.3 | Grid processing is in memory only: no files read or written, no network calls and no data kept by the engine, the command line tool or the viewer at run time. | Code review of the entry points and a test that the command line tool reads only standard input and writes only standard output and standard error. | NQ Q4, REQ NFR9 |
| NFR9.4 | Every dependency is open source. The pre-merge command stays local, with no dependency-audit tool in it. | The resolved dependency list in the lock file, direct and indirect, listed at the checkpoint. | NQ Q4, CR C-11 |

## What does not apply

- Authentication, authorization, user data, secrets and compliance mapping: there are no accounts, no stored data and no network at run time. [REQ NFR9]
- No secret or credential is needed by any step. Nothing is hardcoded. [NQ Q4]

## Assumptions & Open Questions

- Dependency advisories are not checked in the pre-merge command; the owner chose to keep the check local. A manual advisory check can be added later. [NQ Q4]
