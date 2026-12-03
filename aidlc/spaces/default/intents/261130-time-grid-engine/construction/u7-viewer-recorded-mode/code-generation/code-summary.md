# Code Summary — u7-viewer-recorded-mode (Bolt 8)

What Code Generation built for U7, plan Steps 1 to 20. Branch `bolt-8-u7-viewer-recorded-mode`, from `main` at `0602d2c`; the commits fold into one squash commit after the owner approves the Bolt checkpoint. The candidate commit is `c0aeeb2` (four code commits: `2eafc49` tests first, `7016bc5` recorded logic, `88f43d4` page, checks and scripts, and `c0aeeb2` the review-iteration-1 fixes). No engine, bridge, contract, worker or loader file, `fixtures/grid/`, `Trunk.toml`, `scripts/tool-versions.env`, `scripts/setup-tools.sh` or `scripts/verify-clean-checkout.sh` changed.

## Files created or modified

| Path | What changed |
|------|--------------|
| `crates/timetravel-viewer-core/src/{session,tiles,navigation,message,inspector,viewer,membership,lib}.rs` | `Tile.source`, `Selection.source` (outside its equality), the read-model accessor, `BridgeAnswer::NoRecording`, the four miss handlers, `used`, the recorded texts, the banner builder and the inspector source line; behind the `recorded` feature apart from the plain data |
| `crates/timetravel-viewer-core/tests/recorded_*.rs`, `tests/recorded_support/` (new) | Native tests: rendering boundary, miss handlers (pin miss and membership miss kept apart), selection source, `used`, texts, errors, fixtures against the engine |
| `crates/timetravel-viewer/{build.rs,src/name_rule.rs,src/build_inputs.rs,src/recorded.rs}` (new), `tests/name-cases.txt`, `tests/recorded_answers.rs`, `tests/recorded_broken_set.rs` | Name rule, fixture embedding, the recorded answer path and the broken-set state |
| `crates/timetravel-viewer/{index-recorded.html,style-recorded.css,src/app.rs,src/scheduler.rs,src/bridge.rs,src/measure.rs,src/lib.rs}` | The recorded page, the live-path wait for the loader, the banner and source line; the shipped page is unchanged |
| `fixtures/viewer/pin-bar-1-divisions-2-6.json`, `pin-bar-2-divisions-2-6.json` (new) | The two pin fixtures, made with `make-fixture.mjs` |
| `measure/make-fixture.mjs`, `recorded-checks.mjs`, `hang-guard.mjs`, `contrast.mjs` and their tests (new); `delivery-smoke.mjs`, `browser-checks.mjs` | Fixture tool, the 13 recorded Chrome checks, the time guard, the contrast helper moved out of `browser-checks.mjs` |
| `scripts/check-shipped-markers.sh`, `check-recorded.sh` and their tests (new); `scripts/check.sh` | The marker check (one call in `check.sh`'s step 3) and the recorded check script |
| `README.md`, `measure/README.md`, `docs/browser-support.md`, `docs/checkpoints/b8-u7-viewer-recorded-mode.md` | The recorded build and both URLs, the scripts and prerequisites, the browser record and the Bolt summary |

## Key implementation decisions

- The feature `recorded` is off by default, so `check.sh` does not compile it; `check-recorded.sh` and the `--features recorded` test runs cover it.
- The first live request on the recorded build's plain address waits for `timetravelBridgeReady`; at `?recorded` no loader is inserted at all.
- A pinned tile's source is never a label; the selection copies the source of the drawn tile when the tick is chosen.
- Banner and source line styles live in `style-recorded.css`, linked only from `index-recorded.html`, so the shipped stylesheet is unchanged.
- The recorded test variant is built with `recorded,measure`; a third variant (`dist/viewer-recorded-broken`) exists for the broken-set check.
- `hang-guard` is wired into `browser-checks.mjs`; `recorded-checks.mjs` has its own `--max-minutes`.

## Test coverage summary

Rust: 906 passed, 11 ignored with the feature off; with it on 1,012 across the workspace on `88f43d4` and 620 in the two viewer crates on `c0aeeb2` (four more tests than before the review fixes). Node 83 of 83. Shell 18 + 35 + 28. Red first: 95 of 107 new native tests, 64 of 83 Node, 26 of 26 shell failed on behaviour at `2eafc49`. Chrome: 96 of 96 on the shipped viewer, 13 of 13 on the recorded build. Eviction retention of a source label is covered natively only, not in Chrome.

## Tests written but not executed in this stage

None. (Recorded mode ran only in headless Chrome; every other browser is unverified.)
