# Cross-Unit Traceability — Build and Test

Source: `aidlc engine sensor-traceability --stage build-and-test`, run on 2026-12-04 after Step 9. **Verdict: pass.** 129 requirement and acceptance-criterion IDs were traced: 50 functional requirements (FR), 10 non-functional requirement groups (NFR1 to NFR10) and 69 acceptance criteria (AC). **Uncovered: 0. Handed off with no builder: 0.** Each ID below is built or tested by the Unit and file shown; an NFR group that a Unit marked `N/A` by handing it to another Unit is counted in the last column; the sensor's `handed_off` list (a criterion handed off that no Unit built) is empty.

Verification of the targets behind these IDs is in `build-and-test-summary.md` (Target Verification Matrix) and `test-results.md`; browser behaviour named here was run in headless Chrome 158 only, and Node-only checks are integration evidence.

## Functional requirements (50): all covered, through acceptance criteria

| FR | Covered through |
|----|-----------------|
| FR1.1 to FR1.5 | AC1.1.1 to AC1.1.5 |
| FR1.6 | AC1.1.1 to AC1.1.5 and AC1.2.1 to AC1.2.5 |
| FR1.7, FR1.8 | AC1.2.1 to AC1.2.5 |
| FR2.1 to FR2.7 | AC2.1.1 to AC2.1.6 |
| FR3.1 to FR3.4 | AC3.1.1 to AC3.1.4 |
| FR4.1 to FR4.5, FR4.7, FR4.8 | AC4.1.1 to AC4.1.6 |
| FR4.6 | AC4.2.1, AC4.2.2 |
| FR5.1, FR5.3 to FR5.6 | AC5.1.1 to AC5.1.5 |
| FR5.2 | AC5.1.1 to AC5.1.5 and AC6.2.1 to AC6.2.3 |
| FR6.1 to FR6.3 | AC6.1.1 to AC6.1.5 |
| FR6.4, FR6.5 | AC6.2.1 to AC6.2.3 |
| FR6.6 | AC6.3.1, AC6.3.2 |
| FR7.1, FR7.2 | AC7.1.1 to AC7.1.3 |
| FR7.3 | AC7.2.1 to AC7.2.3 |
| FR7.4 to FR7.6 | AC7.3.1 to AC7.3.7 |
| FR7.7, FR7.8 | AC7.4.1 to AC7.4.5 |
| FR7.9 to FR7.11 | AC7.5.1 to AC7.5.8 |

## Non-functional requirement groups (10): all covered

| NFR | Units that build or test it | Handed-off entries (`N/A` taken up by another Unit) |
|-----|------------------------------|------------------------------------------------------|
| NFR1 | U1, U2, U3, U4 | 1 |
| NFR2 | U1 to U5 | 2 |
| NFR3 | U1 to U7 | 12 |
| NFR4 | U1 to U7 | 5 |
| NFR5 | U1 to U7 | 4 |
| NFR6 | U1 to U7 | 5 |
| NFR7 | U1, U4, U5, U6, U7, U8 | 1 |
| NFR8 | U1, U2, U3, U5, U6, U7, U8 | 0 |
| NFR9 | U1 to U8 | 1 |
| NFR10 | U1 to U8 | 2 |

## Acceptance criteria (69): all covered

| AC | Unit: file |
|----|------------|
| AC1.1.1 | U1 and U2: `crates/timetravel-engine/src/timeline.rs` |
| AC1.1.2 to AC1.1.5, AC1.2.1 to AC1.2.4 | U2: `crates/timetravel-engine/tests/timeline.rs` |
| AC1.2.5 | U2: `crates/timetravel-engine/tests/api.rs` |
| AC2.1.1 | U1 and U2: `crates/timetravel-engine/src/range.rs` |
| AC2.1.2 to AC2.1.6 | U2: `crates/timetravel-engine/tests/range.rs` |
| AC3.1.1 | U1 and U2: `crates/timetravel-engine/src/generator.rs` |
| AC3.1.2 to AC3.1.4 | U2: `crates/timetravel-engine/tests/generator.rs` |
| AC4.1.1 | U1 and U2: `crates/timetravel-engine/tests/generator.rs` |
| AC4.1.2 to AC4.1.5, AC4.2.1, AC4.2.2 | U2: `crates/timetravel-engine/tests/generator.rs` |
| AC4.1.6 | U2: `crates/timetravel-engine/tests/api.rs` |
| AC5.1.1 | U1 and U2: `crates/timetravel-engine/tests/fixtures.rs` |
| AC5.1.2, AC5.1.5 | U2: `crates/timetravel-engine/tests/api.rs` |
| AC5.1.3, AC5.1.4 | U2: `crates/timetravel-contract/tests/vocabulary.rs` |
| AC6.1.1 | U1: `crates/timetravel-cli/src/runner.rs`; U8: `scripts/test-verify-clean-checkout.sh` |
| AC6.1.2 | U3: `crates/timetravel-cli/tests/process.rs` |
| AC6.1.3, AC6.1.4 | U3: `crates/timetravel-cli/tests/agreement.rs` |
| AC6.1.5 | U8: `scripts/verify-clean-checkout.sh` |
| AC6.2.1 | U1: `crates/timetravel-cli/tests/agreement.rs`; U4: `crates/timetravel-cli/tests/matrix.rs` |
| AC6.2.2 | U4: `crates/timetravel-engine/tests/reference_model.rs` |
| AC6.2.3 | U4: `crates/timetravel-cli/tests/matrix.rs` |
| AC6.3.1, AC6.3.2 | U7: `measure/recorded-checks.mjs` |
| AC7.1.1 | U1: `crates/timetravel-viewer/src/app.rs`; U5: `measure/browser-checks.mjs` |
| AC7.1.2 | U5: `crates/timetravel-viewer-core/tests/settings_message.rs` |
| AC7.1.3 | U5: `measure/browser-checks.mjs` |
| AC7.2.1 | U1: `crates/timetravel-viewer-core/src/layout.rs`; U5: drawing-plan tests |
| AC7.2.2 | U5: `crates/timetravel-viewer-core/tests/rows.rs`; U6 tests |
| AC7.2.3 | U5: `crates/timetravel-viewer-core/tests/drawing_plan.rs`; U6 tests |
| AC7.3.1 | U1: `crates/timetravel-viewer-core/src/viewport.rs`; U5: viewport tests |
| AC7.3.2 | U5: `crates/timetravel-viewer-core/tests/viewport.rs`; U6 tests |
| AC7.3.3 | U6: `crates/timetravel-viewer-core/tests/viewport.rs` |
| AC7.3.4, AC7.3.5, AC7.3.7 | U6: `measure/browser-checks.mjs` |
| AC7.3.6 | U5: `crates/timetravel-viewer-core/tests/drawing_plan.rs`; U6 tests |
| AC7.4.1 | U1: `crates/timetravel-viewer-core/src/navigation.rs`; U6: navigation tests |
| AC7.4.2 | U6: `crates/timetravel-viewer-core/tests/navigation_moves.rs` |
| AC7.4.3, AC7.4.4 | U6: `crates/timetravel-viewer-core/tests/inspector.rs` |
| AC7.4.5 | U6: `crates/timetravel-viewer-core/tests/hit.rs` |
| AC7.5.1, AC7.5.3, AC7.5.7 | U6: `crates/timetravel-viewer-core/tests/selection.rs` |
| AC7.5.2 | U5: `crates/timetravel-viewer-core/tests/settings_message.rs`; U6 tests |
| AC7.5.4, AC7.5.6 | U5: `crates/timetravel-viewer-core/tests/session.rs`; U6 tests |
| AC7.5.5 | U5: `measure/browser-checks.mjs`; U6: `crates/timetravel-viewer-core/tests/page_state.rs` |
| AC7.5.8 | U5: `crates/timetravel-viewer-core/tests/drawing_plan.rs`; U6 tests |

## Findings for the approval gate

- **No uncovered requirement or criterion.** No criterion was handed off with no Unit building it.
- Criteria that are verified only in headless Chrome 158 (the AC7 family) or only by a person (the manual walkthrough, Safari, Firefox, screen readers) are reported as Unverified targets in the Target Verification Matrix, not as uncovered IDs: eight `UNV-*` rows.
