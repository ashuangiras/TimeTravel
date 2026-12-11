# Verification evidence: roadmap stage 0a (schema validation and conformance foundation)

Frozen SHA: `3c69d4e0a6a7b90ffcafbf144347a6d61acbbc2d` on branch `roadmap-0a-foundation` (worktree `target/wt-0a`, base `9162421`, nine commits). The worktree was clean when the full check ran and after it.

| Check | Result |
|---|---|
| `bash scripts/check.sh` (unchanged) on `3c69d4e` | **PASSED**, 21 min 30 s (aim about 5 min, measured and not a gate); coverage floor 80% met (engine scope) |
| Step times | format 1 s; lint 1 m 12 s; lint force-wide 9 s; build and marker checks 2 m 01 s; dependency confinement 2 s; test-data size 8 s; downstream example 4 s; tests 6 m 34 s; tests force-wide 3 m 41 s; cross-surface matrix 3 m 17 s; coverage 4 m 19 s |
| New crate tests inside step 4 | `timetravel-conformance`: schemas_build, request_corpus, outcome_corpus and sensitivity all ran and passed (20 tests) |
| `Cargo.lock` against `9162421`, on this SHA | 40 `[[package]]` entries added (the crate and 39 third-party packages), 0 removed; 381 insertions and 3 deletions, the deletions being three dependency references that now name a version (`r-efi`, `getrandom` twice) because a second version of each exists |
| Shipped trees on this SHA | `cargo tree --locked` for `timetravel-cli -e normal,dev` (29 lines), `timetravel-bridge` for wasm32 (38) and `timetravel-viewer` for wasm32 (498): 0 lines naming `jsonschema` or `timetravel-conformance`, equal to the baseline counts; the contract's direct dependencies are `serde` and `serde_json` only |
| Offline locked tests after the documented `cargo fetch --locked` | `cargo test -p timetravel-conformance --offline --locked`: 20 passed (builder run at `3c69d4e`); `cargo build --workspace --offline --locked` passed at `4c86633`, and only tests, documents and `scripts/differential.py` changed after it (`Cargo.toml` and `Cargo.lock` did not) |
| `scripts/check.sh`, `scripts/setup-tools.sh`, `README.md`, every shipped crate | unchanged (empty diff against `9162421`) |
| `scripts/differential.py` | `--self-test` ok; `a54f9f4` against the branch release build, seed 20261211: 62 not compared, 1,486 renamed-version, 0 DIFFERENT; seed 7: 71, 1,461, 0 DIFFERENT |
| `check-recorded.sh` | not re-run: no viewer, bridge-source or lookup file changed |
| Fixture cap | no committed fixture bytes; test data stays at 2,990,126 of 3,000,000 bytes |
| Advisory review | iteration 1 NOT-READY (one Major, six Minor); all seven fixed in `8441080`, `4a7c4a4` and `3c69d4e`; the review is advisory with one pass, so no second pass |
| Not done | an empty-cache `cargo fetch` rehearsal |
