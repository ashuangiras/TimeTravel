# Security Requirements — u4-cross-surface-checks

The security posture of the lookup and the checks, for Bolt 4 (unit U4). The lookup is a pure function over fixture text and request values in the contract crate: no network, no files, no clock, no processes. The checks start the real program and Node with fixed arguments. The relevant concerns are untrusted text in fixtures and requests, resource use, and what the checks might run or leak. Every requirement has a detailed ID that extends its inception ID.

## Sources

- **REQ** `../../../inception/requirements-analysis/requirements.md`: NFR1, NFR8, NFR9, NFR10.
- **FD** `../functional-design/rules.md` (BR2.x, BR3.x, BR4.x); **NQ** `nfr-requirements-questions.md`.
- **U1, U2, U3** security requirements.

## Threats considered

| Threat | Where | Handling |
|--------|-------|----------|
| A fixture text or a recorded request contains an instruction or markup | `RecordedSet`, the checks | Fixture text is parsed as data (JSON) and never run, shown as markup or used as a path or command. A text that is not a fixture is a `RecordedSetError`, not a panic |
| A malformed, huge or hostile request reaches the lookup | `lookup` | The lookup takes an already decoded request (decoding applies the contract limits). A request of more than 64 supplied division entries has no key and is a miss; the key is built with bounded work (sort and deduplicate of at most 64 entries); no allocation grows with anything else in the request |
| Two records could answer one request, so a caller silently gets a different answer than the engine | `RecordedSet` | Building refuses duplicate lookup keys and duplicate names (BR2.2). A set is never partly built |
| The lookup gives a recorded answer that differs from the engine's | Viewer, later | Every recorded `expected` equals the library's answer, checked on all surfaces (BR1.3, BR3.1) |
| A check starts the wrong program or runs a shell command built from fixture text | The checks | The program is the one Cargo builds for the test; Node is run with a fixed script path and fixed arguments; request text goes only to standard input or a case file, never into a command line or shell |
| A hung or runaway child process stalls the pre-merge command | The checks | Every wait is bounded (60 s); a hung child is killed and reaped (NFR3.7) |
| A 25 MB or 60 MB result exhausts memory in a test | The checks | Output is read concurrently and compared; nothing is kept beyond the comparison; the large expected result is never committed to Git and is never written by the library or the model; only the bridge's own answer passes through a scratch file under `target/agreement/` that the test removes |
| A fixture carries a secret or a machine path | Committed test data | Fixtures hold only requests and results; the data-size and presence step and review of the staged files catch other files |

## Requirements

| ID | Requirement | How it is verified | Source |
|----|-------------|--------------------|--------|
| NFR10.1 | `RecordedSet::new` and `lookup` **never panic** on any input they can be given: any texts (including empty, binary-looking, truncated, nested too deeply, or JSON of the wrong shape) and any decoded request. Every failure is a `RecordedSetError` naming the example, and a miss is a plain value. | Tests with unreadable texts, a text that is not a fixture, an example with a request that cannot be keyed (65 division entries), duplicate names and duplicate keys; a seeded set of random requests that never panics. | FD BR2.2, BR2.4, REQ NFR10 |
| NFR10.2 | The lookup is **deterministic and read-only**: it never changes the set, reads no file, environment variable or clock, and gives the same answer for the same request every time. | A test calls `lookup` twice and with the set shared by reference; inspection that the crate has no I/O in this module. | FD BR2.4, REQ NFR10 |
| NFR10.3 | A request of more than 64 supplied division entries is a **miss** (not a deduplicated match), so a request refused by the engine for size never resolves to a success record. | S12 of the functional spec (65 entries reducing to {5, 6}). | FD BR2.3, U2 NFR10 |
| NFR10.4 | Every error case is **proved to be its intended failure** by its committed expected document before surfaces are compared, so a case cannot drift into another error unnoticed, and full documents are compared across the surfaces that can take it. | The error-matrix tests of BR4.1 and BR4.2. | FD BR4.1, BR4.2, REQ NFR10 |
| NFR10.5 | Process and Node checks use **fixed arguments and no shell**; request and fixture text goes to standard input or to files the check itself writes under its own work folder, never into an argument. | Inspection of the helper; the real-process tests. | REQ NFR9, NFR10 |
| NFR10.6 | `unsafe` code stays forbidden in the engine and contract crates and is not introduced in the tool, the bridge or the tests. | The compiler lints and `scripts/check.sh`, unchanged. | U1 NFR10.6 |
| NFR9.1 | U4 adds **no dependency** and no network use. Nothing is stored, logged or sent. | The lock file and the dependency checks of `scripts/check.sh` are unchanged (and the reference model keeps its test-only `num-rational` in the engine crate only). | REQ NFR9, NQ Q1 |

## Assumptions & Open Questions

- The viewer's handling of the recorded text it receives is U7's. [U7]
- No hardening of the host (file permissions, sandboxing) is in scope: delivery is local. [REQ NFR9]
