# Stage 0a evidence: dependency, lockfile, trees, offline build

Branch `roadmap-0a-foundation`, worktree `target/wt-0a`, base `9162421` (shipped contract 0.8). Final commit of the code work: `3c69d4e` (see `test-results.md`; the lock and tree facts below were verified at `4c86633`, and `Cargo.toml` and `Cargo.lock` have not changed since).

## Lockfile (`Cargo.lock`), `9162421` against the branch

- Packages: 193 before, 233 after. Workspace members: 8 before, 9 after.
- **Added: 40** (name and version): ahash 0.8.17, allocator-api2 0.2.22, bit-set 0.8.0, bit-vec 0.8.0, bitflags 2.13.2, borrow-or-share 0.2.4, bytecount 0.6.9, data-encoding 2.11.1, email_address 0.2.10, fancy-regex 0.20.2, fluent-uri 0.4.1, foldhash 0.2.0, getrandom 0.3.4, heck 0.5.0, jsonschema 0.64.1, jsonschema-regex 0.64.1, jsonschema-value 0.64.1, lock_api 0.4.14, micromap 0.3.0, num-cmp 0.1.0, once_cell 1.21.4, outref 0.5.2, parking_lot 0.12.5, parking_lot_core 0.9.12, r-efi 5.3.0, redox_syscall 0.5.18, ref-cast 1.0.27, ref-cast-impl 1.0.27, referencing 0.64.1, scopeguard 1.2.0, strum 0.28.0, strum_macros 0.28.0, **timetravel-conformance 0.1.0**, unicode-general-category 1.1.0, uuid-simd 0.8.0, vsimd 0.8.0, wasip2 1.0.4+wasi-0.2.12, wit-bindgen 0.57.1, zerocopy 0.8.66, zerocopy-derive 0.8.66.
- **Removed: 0. Changed (version or checksum): 0.** This is exactly the list of the plan (the crate and 39 third-party packages); no difference to report.
- `git diff --stat`: 380 insertions, 3 deletions. The three deleted lines are dependency references inside existing entries that now carry a version because a second version of the name exists: `"r-efi"` became `"r-efi 6.0.0"` (inside `getrandom 0.4.3`) and `"getrandom"` became `"getrandom 0.4.3"` (inside `uuid` and one `leptos` crate). No package entry changed.

## Shipped trees (baseline on the unchanged tree, then on the branch)

| Query | Lines before | Lines after | `jsonschema` or `timetravel-conformance` |
|---|---|---|---|
| `cargo tree -p timetravel-cli -e normal,dev --locked` | 29 | 29 | none |
| `cargo tree -p timetravel-bridge --target wasm32-unknown-unknown -e normal --locked` | 38 | 38 | none |
| `cargo tree -p timetravel-viewer --target wasm32-unknown-unknown -e normal --locked` | 498 | 498 | none |

- `cargo tree -p timetravel-cli -e normal --locked`: 25 lines, none.
- The contract's direct dependencies (`cargo tree -p timetravel-contract -e normal --locked --prefix depth`): `serde 1.0.229` and `serde_json 1.0.154` only.
- The engine's inverted query for `num-bigint@0.4`: `num-bigint v0.4.8` reached only through `num-rational v0.4.2` (the engine's dev dependency).
- `cargo tree -p timetravel-engine`, `-cli`, `-contract` and `-exact` with `-e normal,dev`: 0 hits each for `jsonschema` or `timetravel-conformance`.
- The crate's own tree: dev-dependencies `jsonschema 0.64.1`, `serde_json`, `timetravel-contract`, `timetravel-engine`; no normal dependency.

## `scripts/check.sh` step 3b (read, not run; the script is unchanged)

The step does five things; each was replayed by hand with its own commands on the branch and holds:

1. Source search: `grep -rlE 'num_(bigint|integer|traits|rational)' --include='*.rs' crates/*/src` finds only `crates/timetravel-exact/src/wide.rs`. The new crate's `src/lib.rs` names none of them.
2. For the engine, the command line tool and the bridge (wasm32): `num-bigint v0.5.1` is in the normal tree, no `num-rational` or `num-bigint 0.4`, its only dependent is `timetravel-exact`, whose only dependent is `timetravel-engine`. Output identical for the three.
3. Inverted `num-bigint@0.4`: `num-rational` only.
4. The contract: `serde` and `serde_json` only, no `num-*` crate. (The validator pulls in a crate named `num-cmp`; it is in no tree that step reads.)
5. The step reads only packages other than the new crate, which nothing depends on, so it is unaffected.

Step 3c (test-data size): 2,990,126 bytes before and after (counted with the script's own `find`/`wc` pipeline); the new crate has only `.rs` files under `tests/`.

## Offline build

After one `cargo fetch --locked` (online): `cargo test -p timetravel-conformance --offline --locked` passed (20 tests in 4 files at `3c69d4e`; 16 in 3 files at `4c86633`) and `cargo build --workspace --offline --locked` finished at `4c86633`. The cold-cache instruction is in the crate documentation and in the decision record; `scripts/setup-tools.sh` and `scripts/check.sh` are not changed. (An empty cache was not tried: it would mean deleting the machine's cargo cache.)
