# Test Targets Index — id to source file

Written because the Target Verification Matrix in `build-and-test-summary.md` has 150 rows (more than about 120). It maps every matrix Target ID to the source files that carry the target; the section or ID inside each file is in the matrix's Source column. Aliases (a target restated in several units) list every unit that restates it.

Path rule. A source `uN:KEY` is the file `<record>/construction/<unit folder>/<directory>/<file>`, with `<record>` = `aidlc/spaces/default/intents/261130-time-grid-engine`:

Unit folders: u1 = `u1-walking-skeleton`, u2 = `u2-engine-and-contract`, u3 = `u3-surfaces`, u4 = `u4-cross-surface-checks`, u5 = `u5-viewer-session-and-timeline`, u6 = `u6-viewer-navigation-inspector`, u7 = `u7-viewer-recorded-mode`, u8 = `u8-local-delivery`.

| Key | Directory and file inside the unit folder |
|-----|-------------------------------------------|
| `NR-perf` | `nfr-requirements/performance-requirements.md` (U1 to U7) |
| `NR-rel` | `nfr-requirements/reliability-requirements.md` (U1 to U4) |
| `NR-scal` | `nfr-requirements/scalability-requirements.md` (U1 to U4) |
| `NR-sec` | `nfr-requirements/security-requirements.md` |
| `NR-obs` | `nfr-requirements/observability-requirements.md` (U1 to U4) |
| `NR-tech` | `nfr-requirements/tech-stack-decisions.md` |
| `ND-perf`, `ND-rel`, `ND-sec`, `ND-obs`, `ND-scal` | `nfr-design/{performance,reliability,security,observability,scalability}-design.md` (as each unit has them) |
| `TC` | `code-generation/code-generation-plan.md`, section `## Testing Contract` |
| `UTI` | `code-generation/unit-test-instructions.md` |

Other sources: `mem-team` = `aidlc/spaces/default/memory/team.md`; `mem-project` = `aidlc/spaces/default/memory/project.md`; `README` = `README.md` (repository root); `1-8:TC` = the Testing Contract of all eight units (identical, `contract_sha256` `sha256:9c0666ead09740adea8264da2b2a27ff96127c0b56050b4b0447f8949ed99eaa`). Command sources are in `build-and-test-summary.md` (`## Step 9 commands`), `build-instructions.md` and `integration-test-instructions.md`; `measure/README.md`, `scripts/check.sh`, `scripts/check-recorded.sh` and `scripts/verify-clean-checkout.sh` are the files the commands come from.

| Target ID | Source files |
|-----------|--------------|
| TC-COV | 1-8:TC; mem-team |
| TC-CI | 1-8:TC; mem-project (org.md also: "CI execution before merge") |
| PRJ-CHECK | u1:NR-tech; mem-team |
| PRJ-Q9 | u1:NR-rel, NR-perf; mem-project |
| PRJ-HALF | mem-project |
| PRJ-BROWSER | u7:UTI; u8:NR-tech; mem-project |
| U1-NFR3.2 | u1:NR-perf; u2:NR-perf; u3:NR-perf; u4:NR-perf; u5:NR-perf |
| U1-NFR3.3 | u1:NR-perf; u2:NR-perf; u3:NR-perf; u4:NR-perf |
| U1-NFR3.4 | u1:NR-perf; u2:NR-perf |
| U1-NFR3.8 | u1:NR-obs; u2:NR-obs |
| U1-NFR4.1 | u1:NR-perf; u5:NR-perf |
| U1-NFR5.1 | u1:NR-perf; u5:NR-perf; u6:NR-perf; u7:NR-perf; u8:NR-tech |
| U1-NFR5.2 | u1:NR-perf; u5:NR-perf; u6:NR-perf |
| U1-NFR6.1 | u1:NR-perf |
| U1-NFR1.1 | u1:NR-rel; u2:NR-rel |
| U1-NFR1.2 | u1:NR-rel; u2:NR-rel |
| U1-NFR1.3 | u1:NR-rel; u5:NR-tech; u6:NR-tech |
| U1-NFR2.1 | u1:NR-rel; u3:NR-rel, NR-sec |
| U1-NFR10.2 | u1:NR-rel; u2:NR-rel; u3:NR-obs |
| U1-NFR10.3 | u1:NR-rel; u3:NR-sec |
| U1-NFR10.4 | u1:NR-rel; u3:NR-rel |
| U1-NFR10.5 | u1:NR-rel; u8:NR-sec |
| U1-NFR10.12 | u1:NR-rel; u5:NR-sec |
| U1-NFR3.7 | u1:NR-scal; u2:NR-rel, NR-tech; u4:NR-rel |
| U1-NFR10.6 | u1:NR-sec; u2:NR-sec; u4:NR-sec; u5:NR-sec; u6:NR-sec |
| U1-NFR10.7 | u1:NR-sec; u3:NR-sec |
| U1-NFR10.8 | u1:NR-sec; u2:NR-rel; u4:NR-sec |
| U1-NFR10.9 | u1:NR-sec; u5:NR-sec; u6:NR-sec |
| U1-NFR7.2 | u1:NR-sec; u5:NR-sec; u6:NR-sec; u7:NR-sec; u8:NR-sec |
| U1-NFR9.3 | u1:NR-sec; u5:NR-sec; u6:NR-sec; u7:NR-sec; u8:NR-sec |
| U1-NFR9.4 | u1:NR-sec, NR-tech; u2:NR-sec, NR-tech; u3:NR-sec; u4:NR-tech; u5:NR-tech; u6:NR-tech; u7:NR-tech |
| U1-NFR10.14 | u1:NR-obs; u4:NR-obs |
| U1-NFR7.1 | u1:NR-tech, NR-obs; u8:NR-tech |
| U1-NFR8.2 | u1:NR-tech |
| U1-NFR10.16 | u1:NR-tech |
| U2-NFR3.3-Nef | u3:NR-perf; u2:NR-perf |
| U2-NFR3.3-Nd | u3:NR-perf |
| U2-NFR3.3-Ng | u3:NR-perf |
| U2-NFR3.3-Nb | u3:NR-perf; u2:NR-perf |
| U2-NFR3.3-Bef | u3:NR-perf |
| U2-NFR3.3-Bd | u3:NR-perf |
| U2-NFR3.3-Bg | u3:NR-perf |
| U2-NFR3.3-Bb | u3:NR-perf |
| U2-NFR3.13 | u2:NR-scal; u3:NR-scal |
| U2-NFR3.14 | u2:NR-scal |
| U2-NFR3.5 | u2:NR-perf, NR-tech |
| U2-NFR1.2 | u2:NR-rel |
| U2-NFR1.5 | u2:NR-rel |
| U2-NFR1.6 | u2:NR-rel |
| U2-NFR2.1 | u2:NR-rel |
| U2-NFR2.2 | u2:NR-rel |
| U2-NFR2.5 | u2:NR-rel; u4:NR-scal |
| U2-NFR10.3 | u2:NR-rel, NR-tech |
| U2-NFR10.4 | u2:NR-rel |
| U2-NFR3.10 | u2:NR-scal |
| U2-NFR3.12 | u2:NR-scal; u3:NR-scal |
| U2-NFR3.15 | u2:NR-scal |
| U2-NFR5.1 | u2:NR-perf |
| U2-NFR10.9 | u2:NR-sec, NR-tech |
| U2-NFR1.7 | u2:NR-tech |
| U2-NFR8.6 | u2:NR-tech |
| U2-NFR9.1 | u2:NR-sec, NR-tech |
| U3-NFR10.1 | u3:NR-sec, NR-rel, ND-rel, ND-sec |
| U3-NFR10.9 | u3:NR-rel |
| U3-NFR2.2 | u3:NR-rel, ND-rel |
| U3-NFR10.12 | u3:NR-obs, NR-tech |
| U3-NFR3.3 | u3:NR-perf, NR-scal, ND-perf |
| U4-NFR3.3-B | u4:NR-perf, ND-perf |
| U4-NFR3.3-L | u4:NR-perf, NR-scal |
| U4-NFR3.4 | u4:NR-perf, NR-obs, ND-perf, UTI |
| U4-NFR3.5 | u4:NR-perf; u8:NR-tech; mem-project |
| U4-NFR3.7 | u4:NR-perf, NR-sec, ND-sec |
| U4-NFR10.7 | u4:NR-rel, NR-sec, ND-sec |
| U4-NFR10.8 | u4:NR-rel, NR-obs, ND-obs |
| U4-NFR10.9 | u4:NR-rel, ND-rel |
| U4-NFR10.10 | u4:NR-rel, ND-rel, ND-perf |
| U4-NFR10.11 | u4:NR-rel, NR-tech, ND-rel |
| U4-NFR10.12 | u4:NR-rel |
| U4-NFR10.13 | u4:NR-rel, NR-sec, ND-rel |
| U4-NFR2.1 | u4:NR-scal, ND-scal |
| U4-NFR2.3 | u4:NR-scal, ND-scal |
| U5-NFR3.2-TFV | u5:NR-perf; mem-project |
| U5-NFR3.2-RT | u5:NR-perf; mem-project |
| U5-NFR3.2-WS | u5:NR-perf, ND-perf; mem-project |
| U5-NFR3.1 | u5:NR-perf |
| U5-NFR3.3 | u5:NR-perf, NR-tech |
| U5-NFR3.7 | u5:NR-perf |
| U5-NFR4.1-W1 | u5:NR-perf; u6:NR-perf; u7:NR-perf |
| U5-NFR4.1-W2 | u5:NR-perf; u7:NR-perf |
| U5-NFR4.1-W3 | u5:NR-perf; u7:NR-perf; mem-project |
| U5-NFR4.1-W4a | u5:NR-perf; u7:NR-perf |
| U5-NFR4.1-W4b | u5:NR-perf; u7:NR-perf |
| U5-NFR4.4 | u5:NR-perf, ND-sec; u6:NR-perf, NR-sec |
| U5-NFR6.1 | u5:NR-perf |
| U5-NFR6.2 | u5:NR-perf; u6:NR-perf |
| U5-NFR6.3 | u5:NR-perf |
| U5-NFR6.4 | u5:NR-perf; u6:NR-perf; u7:NR-perf |
| U5-NFR10.3 | u5:NR-sec; u6:NR-sec |
| U5-NFR10.7 | u5:NR-sec, ND-sec |
| U5-NFR10.6 | u5:NR-sec, ND-sec; u6:NR-sec; u7:NR-sec |
| U5-SC5 | u5:ND-sec (also ND-perf PD4a) |
| U5-X4 | u5:NR-perf, ND-sec; u1:UTI |
| U5-NFR8.3 | u5:NR-tech; u6:NR-tech; u7:NR-tech |
| U6-NFR3.1 | u6:NR-perf |
| U6-NFR3.2 | u6:NR-perf; mem-project |
| U6-NFR3.3 | u6:NR-perf; mem-project |
| U6-NFR3.3-PH | u6:NR-perf, ND-perf |
| U6-NFR3.4 | u6:NR-perf |
| U6-NFR4.1 | u6:NR-perf; mem-project |
| U6-NFR4.2 | u6:NR-perf; mem-project |
| U6-NFR4.4-INJ | u6:NR-perf, NR-sec, ND-perf |
| U6-NFR6.1 | u6:NR-perf, NR-sec |
| U6-NFR6.3 | u6:NR-perf |
| U6-NFR6.4 | u6:NR-perf |
| U6-NFR6.6 | u6:NR-perf |
| U6-NFR6.7 | u6:NR-perf, ND-perf |
| U6-NFR10.5 | u6:NR-sec, ND-perf |
| U7-NFR3.1 | u7:NR-perf, NR-sec, ND-perf |
| U7-NFR4.2 | u7:NR-perf, ND-perf |
| U7-NFR5.2 | u7:NR-perf, NR-tech |
| U7-NFR6.1 | u7:NR-perf |
| U7-NFR6.2 | u7:NR-perf, ND-perf |
| U7-NFR10.1 | u7:NR-sec, ND-sec |
| U7-NFR10.2 | u7:NR-sec |
| U7-NFR10.3 | u7:NR-sec |
| U7-NFR10.4 | u7:NR-sec, NR-tech |
| U7-NFR10.5 | u7:NR-sec |
| U7-NFR10.7 | u7:NR-sec |
| U7-NFR10.8 | u7:NR-sec, NR-tech |
| U7-NFR9.1 | u7:NR-sec, NR-tech |
| U7-NFR2.1 | u7:NR-tech |
| U7-NFR8.5 | u7:NR-tech, ND-perf |
| U8-NFR10.1 | u8:NR-sec, NR-tech |
| U8-NFR10.2 | u8:NR-sec, NR-tech |
| U8-NFR10.3 | u8:NR-sec |
| U8-NFR9.1 | u8:NR-sec |
| U8-NFR7.4 | u8:NR-tech |
| U8-DELIVERY | u8:TC, NR-tech; README |
| U8-FULLRUN | u8:UTI; mem-project |
| U8-GUARD | u8:NR-tech; README |
| U8-NFR8.1 | u8:NR-tech, UTI |
| U8-NFR6.1 | u8:NR-tech |
| UNV-SAFARI | u1:NR-perf, UTI; u5:NR-perf; u6:NR-perf; mem-project |
| UNV-FF-AX | u1:UTI; u2:NR-perf; mem-project |
| UNV-FF-WORKER | u5:NR-perf; u6:NR-perf; mem-project |
| UNV-SR | u5:NR-perf; u6:NR-perf; mem-project |
| UNV-WINDOW | u5:NR-perf; u6:NR-perf; mem-project |
| UNV-TRAP | u1:UTI; u5:NR-perf; mem-project |
| UNV-WALK | u6:NR-perf; u5:NR-tech; mem-project |
| UNV-PLATFORM | u1:NR-tech; u8:NR-tech; README |
