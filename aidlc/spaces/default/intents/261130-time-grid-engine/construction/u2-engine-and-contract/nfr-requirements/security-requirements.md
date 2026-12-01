# Security Requirements — u2-engine-and-contract

How the complete engine protects against hostile or broken requests and keeps its new dependency contained. TimeTravel has no accounts, no stored data and no network at run time, so authentication, authorization and compliance do not apply. The real risks are crashes, runaway work and memory from a request, memory-safety mistakes, and a third-party crate reaching further than it should.

## Sources

- **REQ** `../../../inception/requirements-analysis/requirements.md`: NFR9 (cost and local delivery), NFR10 (error handling).
- **CS** `../../../inception/contract-design/contract-summary.md`: the limits and the check order.
- **FD** `../functional-design/rules.md`: BR4.9 (the size guard), BR5.2 (the wide fallback), BR6.6 (the engine never depends on the contract).
- **NQ** `nfr-requirements-questions.md`: Q1 and Q5, both answered A.
- **TS** `tech-stack-decisions.md`: the crate and the lint decisions.
- **U1** `../../u1-walking-skeleton/nfr-requirements/security-requirements.md`: unsafe code forbidden in the engine and contract crates; plain-text display; 127.0.0.1; no telemetry.
- **CR** `../../../ideation/feasibility/constraint-register.md`: C-10 (local delivery only) and C-11 (open-source tools only).

## Threats considered

| Threat | Where it could occur | Handled by |
|--------|----------------------|------------|
| A request that makes the engine do unbounded work or allocate without limit (very fine divisions, thousands of bars, 64 divisions) | `EngineApi`, `GridGenerator` | NFR10.7 |
| A request that triggers a panic, overflow or out-of-range access | The engine and contract | NFR10.2, NFR10.3, NFR10.8 |
| Memory-safety bugs in our own code | The engine and contract crates | NFR10.8 |
| The new big-integer crate, or a test-only crate, reaching code it should not | The engine's exact-arithmetic module | NFR10.9 |
| A dependency with an unsuitable licence or an unknown version | The build | NFR9.1 |
| Data leaving the machine or being kept | Anywhere | NFR9.3 |
| Error text from the engine treated as markup by a viewer | The viewer (U5 to U7) | NFR10.10 |

## Requirements

| ID | Requirement | How it is verified | Source |
|----|-------------|--------------------|--------|
| NFR10.7 | The work and memory an accepted request needs are bounded by the contract's limits, and a request over the position limit is refused before expansion with bounded work (NFR3.11). Nothing in the engine loops or allocates in proportion to an unchecked input value: every input-sized quantity is checked against its limit first. | The limit and refusal tests (NFR3.11, NFR3.12) and the seeded and boundary tests (NFR10.2). | REQ NFR10, CS |
| NFR10.8 | The engine and the contract crates keep forbidding unsafe code in their own source (`forbid(unsafe_code)`). A third-party crate used inside the exact-arithmetic module does not change this. | The crate attribute and the compiler. | U1 NFR10.6, FD BR5.5 |
| NFR10.9 | The big-integer crate (NFR1.7) and its helper crates are dependencies of the **engine crate only**, and are used only inside the exact-arithmetic module files; no other engine module, no public type and no contract type exposes or re-exports them. The reference-model crate is a **test-only** (development) dependency of the engine crate, absent from every shipped build. The contract crate keeps `serde` and `serde_json` as its only dependencies. **Checks in the pre-merge command:** (1) a source search showing `num_bigint`, `num_integer` and `num_traits` appear only in the exact-arithmetic module's files of the engine crate, and in no `pub` signature or re-export of the engine; (2) `cargo tree -e normal` for the engine, the command line tool and the bridge (with the WebAssembly target for the bridge) shows the big-integer crate at its pinned version and shows no `num-rational`; (3) `cargo tree -e dev` for the engine shows the second, older `num-bigint` (0.4.x) only beneath `num-rational`; (4) `cargo tree -p timetravel-contract -e normal` lists only `serde`, `serde_json` and their own dependencies. | The four checks in `scripts/check.sh`. | NQ Q1, Q4, FD BR5.2 |
| NFR9.1 | Each new dependency is recorded with its **version, licence and release date** in the tech-stack record, and the resolved versions are committed in `Cargo.lock`. Licences are checked by hand at this stage; no dependency-audit tool is added and the pre-merge command stays local. | The tech-stack record and the committed lock file. | NQ Q5, REQ NFR9 |
| NFR9.3 | Nothing is sent over a network or stored at run time by the engine. | Inspection; the engine has no I/O. | REQ NFR9, CR C-10 |
| NFR10.10 | Engine and error text stays plain text (no markup, no formatting codes), so any consumer can display it safely. | The message tests (NFR10.6); the viewer's plain-text display is U5's. | U1 NFR10.9 |

## Assumptions & Open Questions

- Licences are checked by hand against the registry entries recorded on 2026-12-01; a machine check would need an extra tool, which the owner kept out of the pre-merge command. [NQ Q5]
