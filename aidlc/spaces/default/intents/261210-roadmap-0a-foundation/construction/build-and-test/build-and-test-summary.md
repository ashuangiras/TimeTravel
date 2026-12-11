# Build and test summary: roadmap stage 0a (schema validation and conformance foundation)

Frozen SHA `3c69d4e0a6a7b90ffcafbf144347a6d61acbbc2d` on `roadmap-0a-foundation` (base `9162421`, nine commits). The full-check evidence is reused from Code Generation; this stage adds no new run of it.

## Verdict

Ready for your squash-merge decision. Nothing is merged and nothing is pushed.

## What was verified

- `bash scripts/check.sh` (unchanged) **PASSED** on `3c69d4e`, 21 min 30 s; the 80% coverage floor was met.
- 20 tests of `timetravel-conformance` pass; 16 in-memory weakenings of the schemas are caught by committed tests and the unweakened control passes.
- The real `Cargo.lock` diff is exactly 40 added entries, none removed; the validator is in no shipped dependency tree; the contract's direct dependencies are unchanged.
- `scripts/differential.py` against `a54f9f4`: 0 DIFFERENT on two seeds (20,000 requests each).
- No committed fixture bytes (2,990,126 of 3,000,000); `scripts/check.sh`, `scripts/setup-tools.sh`, `README.md` and every shipped crate are unchanged.

Detail: `test-results.md`, `build-instructions.md`, `integration-test-instructions.md`, `security-test-instructions.md`, and the Code Generation `verification-evidence.md`.

## What was not verified

- **Cold cache.** The offline locked tests and build ran with a populated cargo cache. A `cargo fetch --locked` rehearsal from an empty cache was not run.
- `check-recorded.sh` was not run (no viewer, bridge-source or lookup file changed).
- Dependency advisories were not scanned.

## Open items carried (separate decisions)

- **`unsupported-version` schema mismatch:** `outcome-0.4` to `outcome-0.7` refuse the supported-version list of a 0.8 build. Kept open as a separate compatibility decision; the schema files are unchanged.
- The approved roadmap text is not in the repository; the decision-record addendum says so and defers to the roadmap.
- `docs/wire-reference.md` had one stale sentence about the 0.6 to 0.8 schemas, updated in a single sentence; other "checked once" statements record how each file was first checked.
- The `check.sh` runtime (21 min 30 s) misses the five-minute aim; measured, not a gate.

## Next, each a separate approval

1. Squash merge of `roadmap-0a-foundation` into local `main` (the record files to include and exclude proposed with it).
2. After the merge: `check.sh` and `scripts/verify-clean-checkout.sh` on the exact squash SHA (`Full run: yes`).
3. Switching the GitHub account, then verifying the private repository and remote `main`, then a fast-forward push.
