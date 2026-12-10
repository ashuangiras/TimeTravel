# Cross-unit traceability: contract 0.8, pulse trains (A2)

Produced from `aidlc engine sensor-traceability --stage build-and-test` on `fe823b0`.

**Verdict: PASS.** 11 of 11 traced IDs are covered; no uncovered ID; no `handed_off` ID.

This build is zero-Unit (bugfix scope): the one stage-level Code Generation record is the only "unit". The IDs are the design decisions A2-D1 to A2-D11 of the approved contract design (`261209-pulse-trains-a2/inception/contract-design/contract-summary.md`); the design has no FR, NFR or story IDs.

| ID | Decision | Covered | Owning stage / unit | Target file |
|---|---|---|---|---|
| A2-D1 | two new operations `pulses` and `pulse-count` | yes | code-generation (stage level) | `crates/timetravel-engine/tests/pulses.rs` |
| A2-D2 | contract 0.8, additive, own operation set, 0.1 to 0.7 untouched | yes | code-generation | `crates/timetravel-engine/tests/pulses_gate.rs` |
| A2-D3 | full lattice with negative cycles | yes | code-generation | `crates/timetravel-engine/tests/pulses_properties.rs` |
| A2-D4 | 10,000-pulse limit; `pulse-count` may exceed it | yes | code-generation | `crates/timetravel-engine/tests/pulses.rs` |
| A2-D5 | no merging with grid ticks (`divisions` refused) | yes | code-generation | `crates/timetravel-contract/tests/pulses_decode.rs` |
| A2-D6 | `unrepresentable-value` at `window`, no `field` on the `pulses` limit | yes | code-generation | `crates/timetravel-engine/tests/fixtures.rs` (and `pulses.rs`, `pulses_order.rs`) |
| A2-D7 | one train per request | yes | code-generation | `crates/timetravel-contract/tests/pulses_decode.rs` |
| A2-D8 | wire member `cycleLength`, typed field `cycle_length` | yes | code-generation | `crates/timetravel-contract/tests/pulses_decode.rs` |
| A2-D9 | Rust source break on three enums documented, `Operation::ALL` stays ten | yes | code-generation | `docs/api.md` (evidence is the document; `pulses_decode.rs` pins `ALL` at ten and `ALL_0_8` at twelve) |
| A2-D10 | fixture budget: cap 3,000,000, stop rule 45,000 | yes | code-generation | `scripts/check.sh` (enforces the cap; the 45,000-byte rule is a manual measurement: 44,815 bytes) |
| A2-D11 | validation order `window`, `cycleLength`, `anchor`, `assign`, `frameRounding` | yes | code-generation | `crates/timetravel-engine/tests/pulses_order.rs` |

## Cross-unit findings

None. Build and Test findings are listed in `build-and-test-summary.md` under "Known limitations": the two plan-record discrepancies (unchecked step boxes; file counts in Revision 1 Step 13), the runtime miss and the fixture headroom.
