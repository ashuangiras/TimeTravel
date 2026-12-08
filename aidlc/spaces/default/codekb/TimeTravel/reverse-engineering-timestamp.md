# Reverse Engineering Timestamp

## Run Record

- Date: 2026-12-08
- Commit: 90030ec8aa1c6f6f6b8aa9334354d4a313bad62c

## What this run covered

- **Kind**: focused first scan, no earlier store (`kind: partial`). Depth: Standard. Collaborators off: the developer lead did both the scan and the synthesis.
- **Intent**: `tier2-time-structure`. Scan questions: exact arithmetic (and a possible standalone crate), the timeline model (tempo and meter maps, rational tempo, negative positions), compatibility (versions, frozen records, check scripts).
- **Commit distinction**: the shipped baseline is contract 0.4 at commit `448c679fcade267248aaba2f42d920321aed285f` (`main`). The snapshot `90030ec8aa1c6f6f6b8aa9334354d4a313bad62c` is a docs-only commit on top of it (it adds only `docs/proposals/substrate-review.md`). The four `src` trees that guard the frozen records (contract, engine, CLI, bridge) are identical at both commits.
- **No program ran**: no build, test, check script or measurement was run. Read-only `git`, `wc`, `ls`, `shasum`, `find` and the engine's `workspace` commands were the only commands.
- **Working-tree note**: `docs/time-travel-capabilities.md` is untracked (a report on contract 0.2); the fingerprint covers files on disk, committed or not, but `docs/` is not in `analyzed.paths`, so that file does not enter it.

## Analyzed deeply

- `crates/timetravel-engine/src/` (all 14 files; `api.rs` in the parts that dispatch, validate and map errors; `exact_wide.rs` lines 1 to 130 and every signature).
- In `crates/timetravel-contract/src/`: `version.rs`, `limits.rs`, `number.rs`, `decode.rs` (module docs, field tables, steps 3 to 5, entry points), `recorded.rs` (the lookup key and the set).
- In `crates/timetravel-viewer-core/src/`: `estimate.rs`, `ratio.rs`, `settings.rs`.
- The five in-scope crate manifests, `fixtures/compat/` (hashes, sizes, headers), `scripts/check.sh` (in full), `Cargo.toml`, `Cargo.lock` (targeted entries), `rust-toolchain.toml`.

## Skimmed only

- Contract: `request.rs`, `messages.rs`, `result.rs`, `error.rs`, `encode.rs`, `fixtures.rs`, `scan.rs`, `lib.rs`; its tests.
- Engine, CLI, bridge and viewer-core tests (module docs, constants, guards and test names; no test body in full).
- CLI and bridge `src`; viewer-core `planner.rs`, `tiles.rs`, `grid.rs`, `session.rs` and others (targeted ranges and greps).
- `scripts/check-recorded.sh`, `verify-clean-checkout.sh`, `check-shipped-markers.sh`, `measure-bridge-wide.sh`, `tool-versions.env`; `Trunk.toml`.
- `docs/` (the API guide, wire reference, schemas and the substrate review in the sections the questions name).
- The viewer app crate `crates/timetravel-viewer/` and `crates/timetravel-measure/` (manifest and a few greps; both are outside the snapshot paths).
- Fixture folders other than `fixtures/compat/` (names listed).

## Left out (not opened)

`target/`, `dist/`; the AI-DLC install and workspace (`.aidlc/`, `aidlc/`) except the three evidence files the brief allowed (`261130-time-grid-engine/inception/contract-design/contract-summary.md`, and the 0.3 and 0.4 Build and Test and Code Generation records); AI-DLC files under `.github/`; `measure/`; `examples/rust-quickstart/`; `fixtures/derivation/` contents.

## Rerun guidance

A rerun that covers the wider tree should extend `analyzed.paths` rather than rely on this block: the contract's request, result and message files, all tests, the viewer page and the other scripts are not verified here. A change to anything under `crates/timetravel-engine/src/` or the listed contract and viewer-core files invalidates the fingerprint below.

## Scope of Analysis

```yaml
scope_version: 1
kind: partial
intent: tier2-time-structure
fingerprint: a108591a381c38c81d3f5b2d29791d85c6379323
analyzed:
  paths:
    - crates/timetravel-engine/src/
    - crates/timetravel-contract/src/version.rs
    - crates/timetravel-contract/src/limits.rs
    - crates/timetravel-contract/src/number.rs
    - crates/timetravel-contract/src/decode.rs
    - crates/timetravel-contract/src/recorded.rs
    - crates/timetravel-viewer-core/src/estimate.rs
    - crates/timetravel-viewer-core/src/ratio.rs
    - crates/timetravel-viewer-core/src/settings.rs
    - crates/timetravel-engine/Cargo.toml
    - crates/timetravel-contract/Cargo.toml
    - crates/timetravel-cli/Cargo.toml
    - crates/timetravel-bridge/Cargo.toml
    - crates/timetravel-viewer-core/Cargo.toml
    - fixtures/compat/
    - scripts/check.sh
    - Cargo.toml
    - Cargo.lock
    - rust-toolchain.toml
  components:
    - ExactArithmetic
    - TimelineDefinition
    - RangeResolver
    - GridGenerator
    - PositionOperations
    - WindowAndCount
    - CycleOperations
    - EngineApi
    - ContractDecoder
    - RecordedLookup
    - ViewerEstimate
    - ViewerRatio
    - ViewerSettings
    - CheckScript
shallow:
  paths:
    - crates/timetravel-contract/src/request.rs
    - crates/timetravel-contract/src/messages.rs
    - crates/timetravel-contract/src/result.rs
    - crates/timetravel-contract/src/error.rs
    - crates/timetravel-contract/src/encode.rs
    - crates/timetravel-contract/src/fixtures.rs
    - crates/timetravel-contract/src/scan.rs
    - crates/timetravel-contract/src/lib.rs
    - crates/timetravel-contract/tests/
    - crates/timetravel-engine/tests/
    - crates/timetravel-cli/src/
    - crates/timetravel-cli/tests/
    - crates/timetravel-bridge/src/
    - crates/timetravel-viewer-core/src/planner.rs
    - crates/timetravel-viewer-core/src/tiles.rs
    - crates/timetravel-viewer-core/src/grid.rs
    - crates/timetravel-viewer-core/src/session.rs
    - crates/timetravel-viewer-core/tests/
    - crates/timetravel-viewer/
    - crates/timetravel-measure/
    - scripts/check-recorded.sh
    - scripts/verify-clean-checkout.sh
    - scripts/check-shipped-markers.sh
    - scripts/measure-bridge-wide.sh
    - scripts/tool-versions.env
    - Trunk.toml
    - docs/
    - fixtures/grid/
    - fixtures/raw/
    - fixtures/matrix/
    - fixtures/viewer/
    - fixtures/resolve/
    - fixtures/reexpress/
    - fixtures/locate/
    - fixtures/offset/
    - fixtures/window/
    - fixtures/count/
    - fixtures/phase/
    - fixtures/unphase/
    - fixtures/coincidence/
    - fixtures/inverse/
    - fixtures/envelope/
```
