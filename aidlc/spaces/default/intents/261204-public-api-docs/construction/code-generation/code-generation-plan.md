# Code Generation Plan: TimeTravel public API and integration guide (documentation only)

## Summary

- Builds: `docs/api.md` (Rust quickstart first), one versioned wire reference with two JSON Schema files, consumer rustdoc, and a downstream quickstart project
- Touches: `docs/` (new files), `examples/rust-quickstart/` (new, its own workspace), `README.md` (links only), doc comments in 17 source files of `timetravel-engine`, `timetravel-contract` and `timetravel-bridge`
- Tests: about 9 rustdoc examples (doctests), the downstream quickstart program, and one fresh Cargo project outside the checkout that follows the published quickstart; targeted commands only; no product test changes; the full suite is not re-run
- Steps 13 to 20 are the changes the owner asked for on 2026-12-04, after the first build: the Rust minimum and a fresh-project run of the quickstart, internal labels in rustdoc, a fourth contract difference (X4), the quickstart stated as a manually run check, a definition of a sample frame, and how the typed and JSON paths share validation
- Steps 21 to 25 are the changes the owner asked for after reviewing Steps 13 to 20: the two TOML snippets lose their `[dependencies]` line, which is checked by pasting the whole local-path snippet into a fresh project; the `ErrorBody` field docs match X4; and the contract's `fixtures` module and the four recorded-lookup types get internal labels

## Requirements (from the owner's brief; no requirements file exists for this plan)

| ID | Requirement |
|----|-------------|
| DOC-1 | `docs/api.md`, linked prominently from the root `README.md`, opens with a copy-paste Rust quickstart: add the verified crate dependencies (a local path dependency that works today; a Git pin for the private repository `https://github.com/ashuangiras/TimeTravel` labelled **pending** until a commit is pushed and reachable there, with a note that downstream Cargo users need GitHub read access), build a typed request, call the public engine API, read the range and the subdivision positions, handle a structured error. |
| DOC-2 | Rustdoc on the intended public entry points and types: inputs, units, invariants, defaults, outputs, errors and compatibility, with examples that use the real public crate paths. Internals stay out of the consumer reference. |
| DOC-3 | One versioned wire reference shared by the command line tool and the WebAssembly bridge: request, success result and structured error in one place; required and optional fields, version negotiation, limits and validation, exact fractions and frame strings, half-open ranges, rounding, subdivision membership, unavailable spans; the tool's standard input, output, error and exit statuses; how to start and call the real WebAssembly export; JSON Schema files if they can be exported faithfully, plus the rules the schemas cannot express. |
| DOC-4 | One worked example across the three interfaces from the verified fixture (120 quarter-note BPM, 4/4, 48 kHz, one bar, divisions 5 and 6): the 96,000-frame range and the first nonzero ticks at frames 4,800 and 4,000; one fractional-frame example; one structured-error example; links to the fixtures. |
| DOC-5 | Verification: names and values checked against the checkout and fixtures; only the new Rust examples compiled; the affected rustdoc and the links checked; the accepted Build and Test evidence reused. No full suite, benchmarks, recorded-mode checks or delivery reruns. |
| DOC-6 | Unchanged: product behaviour, public API signatures, contract semantics, CI, `scripts/check.sh`. No local Git remote, push, tag or publish (the empty private GitHub repository was created separately, at the owner's request, on 2026-12-04). Work on a short-lived branch; merging is a separate decision. |
| DOC-7 | Any difference between the approved contract and the code is shown to the owner before it becomes a public guarantee. |

## What the checkout holds (inspected 2026-12-04)

- **main** is `096d0f7`, records only on top of `3ead3d0`, the tip that the accepted Build and Test ran on (code commit `e9f690c`). `git diff --stat 3ead3d0 HEAD` over `crates fixtures scripts measure Cargo.toml Cargo.lock rust-toolchain.toml Trunk.toml README.md docs` is empty, so the accepted evidence describes today's product code.
- **Workspace** (`Cargo.toml`): seven crates, all `version = "0.1.0"`, `edition = "2024"`, `rust-version = "1.93"`, `publish = false`. Toolchain pinned to Rust 1.93.1 (`rust-toolchain.toml`). Workspace lints: `unsafe_code = "deny"`, clippy `all = "deny"`.
- **Crates a Rust consumer needs:** `timetravel-engine` (depends on `timetravel-contract` by path and on `num-bigint = "=0.5.1"`) and `timetravel-contract` (depends on `serde` 1 and `serde_json` 1). Both are needed directly: the engine takes the request, the contract crate names the result and error types (`ErrorCode` in particular); the engine does not re-export them.
- **WebAssembly bridge:** `timetravel-bridge` (`crate-type = ["cdylib", "rlib"]`, `wasm-bindgen = "=0.2.130"` on `wasm32` only). One export, `handleRequest(text) -> text` (Rust `handle_request`). Built for browsers by `scripts/build-bridge-module.sh` (`wasm-bindgen --target web`, into `target/viewer-bridge/`), started in the viewer by `crates/timetravel-viewer/bridge-worker.js`, and run in Node by the agreement test (`wasm-bindgen --target nodejs`, `scripts/wasm-agreement.mjs`).
- **Command line tool:** program `timetravel` (crate `timetravel-cli`); no arguments; exit 0, 1 or 2 (`EXIT_OK`, `EXIT_INTERNAL_FAILURE`, `EXIT_REQUEST_FAILURE` in `crates/timetravel-cli/src/runner.rs`).
- **Approved contract:** `aidlc/spaces/default/intents/261130-time-grid-engine/inception/contract-design/contract-summary.md`, contract version `0.1` (C1 messages and YAML schema, C2 process, C3 bridge, limits, check order, vocabulary, versioning rules).
- **Facts that shape the docs:** no doctest exists today; `ContractError` implements neither `Display` nor `std::error::Error` (it is a value you match on); `TypedGridRequest` has no `Default`; the only supported version is `"0.1"` (`SUPPORTED_VERSIONS`).
- **Fixtures for the worked example:** `fixtures/grid/one-bar-divisions-5-6.json` (range `0` to `96000`, 40 positions, 1/6 tick at frame `4000`, 1/5 tick at frame `4800`), `fixtures/grid/one-seventh-of-a-beat-and-nearest.json` (1/7 tick at frame `3428` plus `4/7`, `frames` `["3428","3429"]`, `nearestFrame` `"3429"`), `fixtures/raw/invalid-tempo-text-abc.json` (tempo `abc`: `invalid-field`, field `tempo.value`, rule `tempo-text`).
- **Accepted evidence reused:** `aidlc/spaces/default/intents/261130-time-grid-engine/construction/build-and-test/build-and-test-summary.md` (`bash scripts/check.sh` PASSED in 7 min 45 s, line coverage 97.69 %, delivery check `Full run: yes`, which ran the one-bar request through the real program: frames 0 to 96,000, first nonzero ticks 4,800 and 4,000) and `verification/phase-check-construction.md` (PASS).
- **Publication:** at the owner's request the empty private repository was created on 2026-12-04 with the `ashuangiras` GitHub account (`gh repo create ashuangiras/TimeTravel --private`). `gh repo view ashuangiras/TimeTravel --json nameWithOwner,visibility,url` reports `ashuangiras/TimeTravel`, visibility `PRIVATE`, URL `https://github.com/ashuangiras/TimeTravel`; `--json isEmpty` reports `true` (no default branch). Nothing was pushed: no local Git remote is configured, and every branch, commit and tag stays local (no tag exists).

## The intended public Rust surface

Primary path, a typed request (crate `timetravel-engine`):

- `timetravel_engine::api::TypedGridRequest`, `TypedTempo`, `TypedMeter`: the request in Rust types (whole numbers as `u64`, tempo as exact decimal text).
- `timetravel_engine::timeline::CountedNote` and `timetravel_engine::generator::FrameRounding`: the two enumerations the typed request uses.
- `timetravel_engine::api::answer_typed(&TypedGridRequest) -> Result<GridResult, ContractError>`.

JSON path (the same semantic validation and the same answers, after the decoder's own input checks): `timetravel_engine::api::answer_encoded(&[u8])`, and `answer(&GridRequest)` for a request already decoded with `timetravel_contract::decode_request`.

Result, error and wire helpers (crate `timetravel-contract`):

- Result: `GridResult`, `Range`, `Bar`, `BeatSpan`, `BoundaryPoint`, `Position`, `MusicalCoordinate`, `FramePosition`, `Fraction`, `UnavailableSpan`.
- Error: `ContractError` (its fields are those of `ErrorBody`), `ErrorCode` (`as_str`), `Limit`.
- Text: `Outcome`, `encode_result`, `encode_error`, `encode_outcome`, `decode_outcome`, `OutcomeError`; decoded request `GridRequest`, `Tempo`, `Meter`, `WholeNumber`, `ContractVersion`, `decode_request`, `encode_request`.
- Versions and limits: `CURRENT_VERSION`, `SUPPORTED_VERSIONS`, `is_major_minor`, the constants of `timetravel_contract::limits`.

WebAssembly and JavaScript (crate `timetravel-bridge`): `timetravel_bridge::handle_request(&str) -> String` and `start_failure_document()`; JavaScript export `handleRequest(text)`.

Not part of the consumer surface (still `pub` for the workspace's own tests and tools; labelled internal in rustdoc, no attribute or signature change): the engine modules `exact`, `input`, `range`, the rest of `timeline` and `generator`, `api::answer_with`, `api::map_exact_error`, `api::ValidatedRequest`, the engine feature `force-wide` (test only); the 31 public constructor functions of `ContractError` (`crates/timetravel-contract/src/messages.rs`); the contract's `fixtures` module and recorded-response lookup (`RecordedSet` and its types); the `timetravel-cli` runner library; the viewer and measurement crates.

## Contract and code: differences for your decision (DOC-7)

None changes behaviour, and neither the code nor the approved contract file is edited. For each, the docs state what the code does today, explicitly, and do not repeat the contract's wording as a guarantee; the wire reference records each difference against the approved contract text in a section of its own.

| # | Approved contract says | The code does | Proposed public wording |
|---|------------------------|---------------|-------------------------|
| X1 | Limits table: `request-bytes` and `json-nesting-depth` apply to "command line and bridge only"; "The 1 MiB byte cap applies to encoded command line and WebAssembly requests only." | The shared decoder (`decode_request`, `crates/timetravel-contract/src/decode.rs`) enforces both on every encoded request, so the library's `answer_encoded` also refuses a request over 1,048,576 bytes or nested deeper than 64 levels. Typed requests are not subject to either, as the contract says. | Both limits apply to every encoded (JSON) request: the tool, the bridge and the library's `answer_encoded` / `decode_request`; never to a typed request. |
| X2 | C3: "If the WebAssembly module cannot load or start, the bridge reports `internal-failure` (rule `wasm-start-failure`) in the same error shape." | A module that did not start cannot answer: `handleRequest` never returns that document. TimeTravel's viewer builds it (the agreed text is `timetravel_bridge::start_failure_document()`). For your own host, starting the module rejects or throws. | Starting the module can fail; your host then has no outcome document unless it builds one. The reference prints the exact document the viewer shows, so a host can show the same. |
| X3 | Error `version`: "the requested version when it is supported; otherwise ... the highest supported version". | Every error carries `version: "0.1"` (`CURRENT_VERSION`, `crates/timetravel-contract/src/messages.rs`). With `0.1` the only supported version, both readings give `"0.1"`. | In contract version 0.1 builds an error's `version` is always `"0.1"`; the reference does not promise the general rule for later versions. |
| X4 | The YAML error schema's comment on `requestedVersion`: "present when the requested version can be read as a string", which read alone covers every error of a request whose version is a string. The contract's error table is narrower: `invalid-field` carries it "when the fault is in the version and it can be read as a string", and `unsupported-version` carries it. | `messages.rs` writes it only on the `version-format` (`invalid-field`) and `unsupported-version` errors; the expected error of `fixtures/raw/invalid-tempo-text-abc.json` (version `"0.1"`) has none. | `requestedVersion` is present on those two errors only. The owner decided on 2026-12-04, after the first build, to record this as X4 beside X1 to X3, with the approved contract and the runtime unchanged. |

## Files

New:

- `docs/api.md`: the integration guide (quickstart, concepts in plain words, Rust API, worked example, compatibility, what is internal, the private repository and the pending Git dependency).
- `docs/wire-reference.md`: contract version 0.1 for the tool and the bridge.
- `docs/schema/grid-request-0.1.schema.json` and `docs/schema/outcome-0.1.schema.json`: the approved YAML schema (contract-summary.md, "Specification") written as JSON, JSON Schema draft-07 (the YAML already uses `definitions`, `#/definitions/` references and `const`); `x-rule` and `x-limit` kept as annotations; YAML comments that state rules kept as `$comment`. The outcome file is `oneOf` result or error, told apart by `kind`, as C3 describes. Not checked by `scripts/check.sh`.
- `examples/rust-quickstart/Cargo.toml`, `src/main.rs` and `Cargo.lock`: a downstream project with its own `[workspace]` table and path dependencies on the two crates; its `src/main.rs` is the quickstart in `docs/api.md`, byte for byte; the lockfile is seeded from the root `Cargo.lock` so it uses the same dependency versions.

Changed, doc comments only (`//!` and `///` lines):

- `crates/timetravel-engine/src/lib.rs`, `api.rs`, `timeline.rs` (`CountedNote` and a module note), `generator.rs` (`FrameRounding` and a module note).
- `crates/timetravel-contract/src/lib.rs`, `result.rs`, `error.rs`, `encode.rs`, `version.rs`, `limits.rs` (where the limits apply, as X1).
- `crates/timetravel-bridge/src/lib.rs` (JavaScript use, start failure as X2, and the stale sentence "whether to add a bytes entry is decided in U3" replaced by what the bridge takes today: text only).
- Added by the owner's change request of 2026-12-04, also doc comments only: `crates/timetravel-contract/src/messages.rs` (one doc comment on the `impl ContractError` block that holds the constructors) and `crates/timetravel-engine/src/exact.rs`, `input.rs` and `range.rs` (a plain-text internal label at the top of each module page).
- Approved by the owner on 2026-12-04, after reviewing Steps 13 to 20, for doc-comment-only edits: `crates/timetravel-contract/src/fixtures.rs` (an internal label on the module page) and `recorded.rs` (an internal label on `RecordedSet`, `RecordedExample`, `RecordedSetError` and `RecordedSetErrorKind`).
- `README.md`: one prominent line after the opening paragraph linking `docs/api.md` and `docs/wire-reference.md`, one pointer in "4. Run the command line tool", and the Layout table rows for `docs/` and `examples/rust-quickstart/`. No `delivery-step` block is touched.

Unchanged: every function body, signature, type and attribute; `timetravel-cli`, the viewer and measurement crates; `fixtures/`; `scripts/` (including `scripts/check.sh`); the root `Cargo.toml` and `Cargo.lock`; CI.

Outside the repository and never committed: the fresh downstream projects of V8, in scratch folders of this session (`~/.copilot/session-state/<session>/files/fresh-quickstart/` and, for Step 24, `fresh-quickstart-2/`).

Constraints kept while writing: no doc comment under `crates/*/src` names the big-integer crates (`scripts/check.sh` step 3b fails on `num_bigint` and its siblings outside one file); no doctest uses an explicit `fn main` (clippy `needless_doctest_main`); rustdoc names repository files in code spans, not as links (rustdoc cannot resolve them).

Blast radius: low. The only executable additions are doctests, which `cargo test --workspace` (step 4 of `scripts/check.sh`) and the engine's `force-wide` run (step 4b) will also run at merge time; the coverage figure is unaffected because no source line changes.

## Plan steps

Ordering follows the team's Testing Contract (custom): for the engine and contract, the executable examples are written and run before the prose that relies on them.

- [x] Step 1: Create the short-lived branch from `main`: `git switch -c docs-public-api` (the uncommitted AI-DLC record files stay uncommitted). [DOC-6]
- [x] Step 2: Verify the runner on the unchanged tree and record the commands in `unit-test-instructions.md`: `cargo test --doc --locked --offline -p timetravel-contract -p timetravel-engine -p timetravel-bridge` runs (0 doctests today), and the product diff since the accepted evidence is still empty. [DOC-5]
- [x] Step 3: Write the downstream quickstart first (test configuration and the first executable check): `examples/rust-quickstart/Cargo.toml` (own `[workspace]`, path dependencies), `cp Cargo.lock examples/rust-quickstart/Cargo.lock` to seed it, then `src/main.rs`. It imports `timetravel_engine::api::{TypedGridRequest, TypedTempo, TypedMeter, answer_typed}`, `timetravel_engine::timeline::CountedNote`, `timetravel_engine::generator::FrameRounding` and `timetravel_contract::{ErrorCode, GridResult, Position}`, prints the range and the first 1/6 and 1/5 ticks, refuses tempo `abc` with a matched `ErrorCode::InvalidField`, and exits non-zero if any value differs. Run V1 and V2 against the unchanged engine. [DOC-1, DOC-4]
- [x] Step 4: Write the rustdoc examples (doctests) before their prose, with values taken from the fixtures: the engine crate root (typed one-bar request: `96000`, `4000`, `4800`), `answer_typed` (tempo `abc` error), `answer_encoded` (the fixture's JSON request), `FrameRounding` (1/7 tick: `3428` plus `4/7`, nearest `3429`), the contract crate root and `decode_outcome` (reading an outcome document), `ContractError` (`decode_request` of empty input: `malformed-request`, `empty-input`), `version` (supported versions), the bridge's `handle_request` (result and error documents). Run V3. [DOC-2, DOC-4]
- [x] Step 5: Write the rustdoc prose for the consumer items listed above: units, allowed values and limits per field, defaults (no `Default` impl; on the wire `dotted` defaults to `false` and `frameRounding` to off), invariants (lowest terms, positive denominators, floor frame and remainder in [0, 1), ascending order, one or two `frames`), errors (first problem only, fixed check order, codes and rules), compatibility (contract version rules; the crates are 0.1.0 and unpublished, with no stability promise for the Rust API); label the internal modules and items. Run V3, V4 and V5. [DOC-2, DOC-7]
- [x] Step 6: Write the two JSON Schema files from the approved YAML and run the scratch check V6 (every grid fixture's request and expected outcome, the viewer fixtures and every raw case's expected error validate; the raw inputs the schema should refuse are refused; the rest are listed as the rules the schema cannot express). [DOC-3]
- [x] Step 7: Write `docs/wire-reference.md`: encoding rules, request fields and check order, version negotiation (one exact version; `unsupported-version` lists `supportedVersions`), result fields (half-open range by `ceil`, floor frame plus remainder, `frames`, `nearestFrame` with an exact half to the later frame, `divisions` membership and shared ticks, span starts, unavailable spans), error fields with every code, rule, limit name and field path, the limits table, the command line process (input, output, error, exit 0/1/2, the partial-write exception, `unexpected-argument`), the bridge (build, start in a browser and in Node, the byte cap, a trap throws, start failure as X2, result sizes as measured baselines), the schema files and the rules they cannot express, and X1 to X3 as worded above (the encoded Rust path enforces the request limits; the host handles a WebAssembly start failure; errors currently carry version `0.1`), with a section that records where the current behaviour differs from the approved contract text. [DOC-3, DOC-4, DOC-7]
- [x] Step 8: Write `docs/api.md`: the quickstart (Cargo.toml path dependencies with a clearly marked placeholder path; `src/main.rs` identical to the example; the expected output), concepts in plain words (tick, division, beat span, origin, frame, remainder, exact fraction, half-open range), the Rust API, the worked example on the three interfaces with the fixture links, compatibility and toolchain (Rust 1.93 or later declared, 1.93.1 verified), and what is internal. The repository section is Step 9. [DOC-1, DOC-4]
- [x] Step 9: Write the repository and Git dependency section of `docs/api.md` (the owner's requested change of 2026-12-04): the verified private repository `https://github.com/ashuangiras/TimeTravel` (visibility `PRIVATE`, verified with `gh repo view` on 2026-12-04; empty, nothing pushed yet); the pinned Git dependency (`git = "https://github.com/ashuangiras/TimeTravel"`, `rev = "<full commit SHA>"`, both crates on the same revision) marked **PENDING: no commit has been pushed to the repository yet; replace the placeholder only with a revision that has been pushed and is reachable there; no tag or release exists**; and a note that downstream Cargo users need GitHub read access to the private repository, with a pointer to the Cargo Book's Git authentication page (`https://doc.rust-lang.org/cargo/appendix/git-authentication.html`, checked on 2026-12-04: HTTPS through a Git credential helper, SSH through `ssh-agent`, or `net.git-fetch-with-cli`). The local path dependency stays the example that works today. [DOC-1]
- [x] Step 10: Update `README.md` (links and Layout rows only). Run V6 and V7. [DOC-1, DOC-6]
- [x] Step 11: Commit the deliverables on `docs-public-api` (only the files listed under Files; one commit with the Copilot co-author trailer). No merge, push, tag or publish; no Git remote is added. [DOC-6]
- [x] Step 12: Documentation and traceability: `code-summary.md` and `traceability.json` in this record, with the verification results and what still depends on pushing to the repository. [DOC-5]

Steps 13 to 20 are the changes the owner asked for on 2026-12-04, after the first build. They change documentation and doc comments only; product behaviour, signatures, visibility, the approved contract, CI and `scripts/check.sh` stay as they are.

- [x] Step 13: Quickstart wording in `docs/api.md`. Open the quickstart with the toolchain requirement: Rust 1.93 or later (edition 2024, `rust-version = "1.93"`), verified with 1.93.1. In step 1, say to add the two crates under the `[dependencies]` heading that `cargo new` already wrote, because a second `[dependencies]` heading is a TOML error. In step 2, say to replace the contents of `src/main.rs`. The code block and the expected output stay as they are. [DOC-1]
- [x] Step 14: Label internal items in rustdoc, in plain text with no intra-doc links. [DOC-2]
  - `crates/timetravel-contract/src/messages.rs`: a doc comment on the `impl ContractError` block that holds the 31 public constructors. It says they are internal, that TimeTravel builds its own errors with them, and that they may change without notice.
  - `error.rs`: one sentence in the `ContractError` doc saying the same of the constructor functions listed on its page.
  - `crates/timetravel-engine/src/exact.rs`, `input.rs` and `range.rs`: at the top of each module page, "**Internal**: not part of the consumer API; it may change without notice."
  - The internal lists of the contract crate root and of `docs/api.md` gain the constructors.
  - No signature, visibility or attribute changes.
- [x] Step 15: Record X4 in `docs/wire-reference.md`, beside X1 to X3, as worded in the table above. [DOC-3, DOC-7]
  - It says that the YAML comment on `requestedVersion` is broader, while the contract's error table and the implementation give `requestedVersion` only to the `version-format` and `unsupported-version` errors. The approved contract and the runtime stay unchanged.
  - Also update: the opening of that section (four differences, reviewed by the owner on 2026-12-04), the count at the top of the reference, the `requestedVersion` row of the error-fields table, the schema-files note, and the `requestedVersion` `$comment` in `docs/schema/outcome-0.1.schema.json`, which names X4.
- [x] Step 16: In `docs/api.md` step 3, say that the bundled quickstart, `examples/rust-quickstart/`, is a manually run check: neither `scripts/check.sh` nor any CI job builds it. [DOC-5, DOC-6]
  - Keep its exact command, and say when to run it: after a change to the engine or the contract crates.
  - Add one sentence: the links, the quickstart copy and the schema files' agreement with the fixtures were checked once, by a one-off check that is not kept.
  - CI and `scripts/check.sh` stay unchanged.
- [x] Step 17: Two clarifications. [DOC-2, DOC-3]
  - **A sample frame** is one time step of the audio across all channels: at 48 kHz there are 48,000 frames a second, whatever the number of channels. Add this to `docs/api.md` (Concepts), `docs/wire-reference.md` (Encoding rules), and the rustdoc of the engine crate root and of `FramePosition`.
  - **The typed and JSON paths share the semantic validation:** the version, each field's value in the fixed order, the derived values and the result size. The JSON decoder performs additional input checks that a typed request cannot fail: size, UTF-8, JSON syntax and nesting, repeated keys, the root object, unknown and missing fields, JSON types, and integer spelling. Say so in:
    - `docs/api.md` ("Which entry to use");
    - the closing paragraph of "How a request is checked" in `docs/wire-reference.md`;
    - the rustdoc of the engine crate root, which today says the three entries run "the same checks in the same order", and of the `api` module.
- [x] Step 18: Follow the published quickstart, as Steps 13 to 17 leave it, in a fresh Cargo project outside the checkout (V8). [DOC-1, DOC-5]
  - **Setup:** use the scratch folder named under Files. No `rust-toolchain.toml` applies there, so Cargo uses the default toolchain (`stable`, rustc 1.93.1 on this machine). Run `cargo new grid-demo`.
  - **Dependency-heading evidence:** paste step 1's block below the heading `cargo new` wrote, as a second `[dependencies]` heading, and record the error `cargo run` gives. This shows why the step 1 wording changed.
  - **Follow steps 1 to 3 as published:**
    - put step 1's lines under the one `[dependencies]` heading, with `/path/to/TimeTravel` replaced by this checkout's path;
    - replace `src/main.rs` with step 2's block and compare it byte for byte with the block;
    - run `cargo run` online with no lockfile copied, so Cargo resolves the dependencies afresh.
  - **Record:** the toolchain, each command, the full output, the exit status, and the dependency versions Cargo chose.
  - **If blocked:** record the exact blocker, and that the verified example is `examples/rust-quickstart/` (V1).
- [x] Step 19: Rerun the affected checks: V1, V3, V4, V5, V6 and V7. V8 runs in Step 18, and V2 is not rerun because the example project does not change. Then commit the changed files on `docs-public-api` as one commit, with the Copilot co-author trailer. No merge, remote, push, tag or publish. [DOC-5, DOC-6]
- [x] Step 20: Update `code-summary.md` and `traceability.json` in this record with the results of Steps 13 to 19. [DOC-5]

Steps 21 to 25 are the changes the owner asked for after reviewing Steps 13 to 20. They also change documentation and doc comments only.

- [x] Step 21: TOML snippets in `docs/api.md`. [DOC-1]
  - Remove the `[dependencies]` line from both TOML blocks: the local-path block in quickstart step 1 and the pending Git-dependency block. Keep their comment lines and their two dependency lines.
  - Step 1 tells readers to paste the lines under the `[dependencies]` heading their `Cargo.toml` already has, the one `cargo new` writes. The Git-dependency section says the same for its lines.
  - The program, its expected output and `examples/rust-quickstart/` stay as they are.
- [x] Step 22: Align the `ErrorBody` rustdoc in `crates/timetravel-contract/src/error.rs` with X4. [DOC-2, DOC-7]
  - The docs of the `version` and `requested_version` fields say that `requested_version` appears only on the `version-format` and `unsupported-version` errors.
  - Doc comments only.
- [x] Step 23: Add internal labels, in plain text with no intra-doc links: "**Internal**: not part of the consumer API; it may change without notice." [DOC-2]
  - Put one at the top of the module docs of `crates/timetravel-contract/src/fixtures.rs`.
  - Put one at the top of the item docs of `RecordedSet`, `RecordedExample`, `RecordedSetError` and `RecordedSetErrorKind` in `recorded.rs`.
  - Change no signature, visibility or attribute.
- [x] Step 24: Fresh-quickstart check (V8), then the rustdoc and documentation checks and the commit. [DOC-1, DOC-2, DOC-5, DOC-6]
  - **Folder:** a new scratch folder, `~/.copilot/session-state/<session>/files/fresh-quickstart-2/`. It is outside the checkout, uses the default toolchain, and is never committed.
  - **Project:** `cargo new grid-demo`. Paste the entire local-path snippet from step 1 of `docs/api.md`, as published after Step 21, under the `[dependencies]` heading `cargo new` wrote. Replace the path placeholder `/path/to/TimeTravel` with this checkout's path.
  - **Program:** replace `src/main.rs` with step 2's block, compare it byte for byte with the block, and run `cargo run` online with no lockfile copied.
  - **Record:** the toolchain, the resulting `Cargo.toml`, each command, the full output and the exit status.
  - **Checks:** rerun V3, V4, V5, V6 and V7.
  - **Commit:** commit the changed files on `docs-public-api` as one commit, with the Copilot co-author trailer. No merge, remote, push, tag or publish.
- [x] Step 25: Update `code-summary.md` and `traceability.json` in this record with the results of Steps 21 to 24. [DOC-5]

## Verification commands (exact; run from the repository root)

- V1: `cargo run --manifest-path examples/rust-quickstart/Cargo.toml --locked --offline` prints the range `0` to `96000` (`96000` frames), the 1/6 tick at frame `4000`, the 1/5 tick at frame `4800`, and the `invalid-field` / `tempo.value` / `tempo-text` refusal; exit 0.
- V2: `cargo fmt --manifest-path examples/rust-quickstart/Cargo.toml --check` and `cargo clippy --manifest-path examples/rust-quickstart/Cargo.toml --locked --offline -- -D warnings`.
- V3: `cargo test --doc --locked --offline -p timetravel-contract -p timetravel-engine -p timetravel-bridge`.
- V4: `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked --offline -p timetravel-contract -p timetravel-engine -p timetravel-bridge`.
- V5: `cargo fmt --all --check` and `cargo clippy --locked --offline -p timetravel-contract -p timetravel-engine -p timetravel-bridge --all-targets -- -D warnings` (doc-comment lints; clippy warnings fail the team's pre-merge check).
- V6: `node target/aidlc-scratch/check-docs.mjs`, a one-off helper in a git-ignored folder, removed at closeout: every relative link and `#` anchor in `README.md`, `docs/api.md` and `docs/wire-reference.md` resolves; the quickstart block in `docs/api.md` equals `examples/rust-quickstart/src/main.rs`; the schema checks of Step 6 (a small validator for exactly the keywords the files use, not a full JSON Schema implementation). External links are not fetched: the repository URL is the one `gh repo view` returned on 2026-12-04 (it needs GitHub access to open), and the Cargo Book page was opened on 2026-12-04.
- V7: `git --no-pager diff --unified=0 main -- crates | grep -E '^[+-][^+-]' | grep -vE '^[+-][[:space:]]*//'` prints nothing (only comment lines change under `crates/`); `git --no-pager diff --unified=0 main -- README.md | grep -c delivery-step` prints `0`; `git --no-pager diff --stat main` lists only the planned files.
- V8 (Step 18; outside the checkout, online, default toolchain): these commands run from the scratch folder named under Files.
  - Toolchain: `rustup show active-toolchain`, `rustc -V` and `cargo -V`.
  - Project: `cargo new grid-demo`, then `grid-demo/Cargo.toml` and `grid-demo/src/main.rs` are edited as the published steps 1 and 2 say.
  - Build and run: `cargo run`, in `grid-demo`.
  - Expected: exit 0 and the five documented lines. The dependency versions Cargo chose are read from the new `grid-demo/Cargo.lock`, and no lockfile is copied.
- Reruns after the owner's change request of 2026-12-04: V1, V3, V4, V5, V6 and V7, plus the new V8. V2 is not rerun, because the example project does not change.
- Reruns after the owner's later change request (Steps 21 to 25): V8 runs again in `fresh-quickstart-2/`, where the entire local-path snippet, which no longer has a `[dependencies]` line, is pasted under the heading `cargo new` wrote and its placeholder replaced. V3, V4, V5, V6 and V7 are rerun too. V1 and V2 are not rerun: the example project and the program do not change, and V8 builds and runs the same program against the same crates.

Not run in this intent: `bash scripts/check.sh` and any other full-suite, benchmark, recorded-mode, browser or delivery check; the command line and JavaScript snippets (their commands and values come from the README's delivery step, `scripts/build-bridge-module.sh`, `bridge-worker.js`, `scripts/wasm-agreement.mjs` and the fixtures, all covered by the accepted evidence).

## Requirements that name a full suite, and how this plan meets them

- The Testing Contract's scope floor (bugfix base): "Keep the existing test suite green." and "Include a targeted regression for the bug or vulnerability." There is no bug; the executable doc examples (V1, V3) are the regression guard for the documentation. "Green" rests on the accepted evidence for unchanged product code plus V7's proof that only comments change.
- `.aidlc/knowledge/aidlc-shared/brownfield.md`, Test Baseline Protocol: "1. Run full test suite before ANY code changes" and "3. After code generation, re-run full test suite". Proposed: the baseline is the accepted Build and Test run on `3ead3d0`; the after-run is the merge-time `bash scripts/check.sh` that `team.md` requires before any squash merge, outside this intent.
- `team.md`: "We run the local checks before each squash merge, and a unit merges only after they pass." Applies at your separate merge decision.

## Publication dependencies (left open by design)

- The private repository exists and is verified (`https://github.com/ashuangiras/TimeTravel`, `PRIVATE`), but it is empty. The Git dependency example stays pending until a commit is pushed there and is reachable; pushing is outside this intent, and no tag or release is claimed.
- Downstream Cargo users need GitHub read access to the private repository, and their Git or Cargo setup must supply credentials; this intent verifies neither a Git fetch nor a downstream build against the repository.
- The crates stay unpublished (`publish = false`); no crates.io instructions are given.

## Testing Contract

```json
{
  "version": 1,
  "methodology": "custom",
  "source": "team",
  "ordering": "For the engine and the contract, exact-value, range-boundary and cross-surface tests are written before the corresponding behaviour, and for the browser viewer, tests and checks follow each interaction as it is built, including keyboard navigation and tick inspection.",
  "scope": "bugfix",
  "test_strategy": "minimal",
  "project_type": "brownfield",
  "applicable_notes": [
    {
      "layer": "org",
      "text": "We treat tests as a first-class deliverable in every Bolt. The specific\nmethodology (TDD, BDD, ATDD, or classic test-after) is affirmed at\npractices-discovery and recorded in `team.md` under this heading with explicit\n`Methodology` and `Ordering` fields; Code Generation resolves those fields\nindependently from coverage, tooling, and scope notes.\n\nWhen no posture has been affirmed, our default per scope is:\n- **Methodology**: test-after\n- **Ordering**: implement each applicable testable layer, then write and run\n  that layer's tests.\n- `mvp`, `enterprise`, `feature`, `infra` add an 80% line-coverage\n  floor and CI execution before merge.\n- `bugfix`, `security-patch` add a targeted regression for the specific\n  bug/vulnerability and require the existing suite to remain green.\n- `express` uses the Minimal strategy: requirement-driven unit tests (one per\n  requirement, with a happy-path floor per component); existing tests remain\n  green.\n- `poc`, `refactor`, `workshop`, `classic` add no extra new-test floor and require the\n  existing suite to remain green.\n\nThe active `Test Strategy` still applies in every scope and determines test\nvolume/types. Scope floors are additive; they never reduce or replace the\nselected strategy.\n\nBuild and Test verifies defined coverage floors and affirmed quality targets;\nthey may not be weakened to make a step pass.\n\nAffirm a stricter posture in `team.md` if the team commits to one."
    },
    {
      "layer": "team",
      "text": "- **Methodology**: custom\n- **Methodology evidence**: the interview answer mixes two cadences. The engine\n  and the contract are test-first, and the browser viewer is test-after, so the\n  answer fits none of tdd, bdd, atdd or test-after alone.\n- **Ordering**: For the engine and the contract, exact-value, range-boundary and cross-surface tests are written before the corresponding behaviour, and for the browser viewer, tests and checks follow each interaction as it is built, including keyboard navigation and tick inspection.\n- Coverage: an 80% line-coverage floor, scoped to the engine. Line coverage is the\n  share of source lines that tests execute.\n- One documented local command runs formatting, lint, build, tests and coverage.\n  We run it before each merge.\n- The approved acceptance checks are required independently of the coverage\n  percentage. Reaching 80% does not replace them.\n- Cross-surface contract checks (library, CLI and WebAssembly bridge) are\n  automated from the first slice.\n- Browser acceptance is a manual checklist run in current Chrome, Firefox and\n  Safari first. We record which browser versions were actually tested and mark\n  the rest as unverified. Browser automation is decided later."
    }
  ],
  "obligations": {
    "strategy": "minimal",
    "strategy_volume": [
      "One verifiable test per requirement at the narrowest effective level.",
      "At least one happy-path unit test per component.",
      "Unit tests are the default; a bugfix/security scope floor may require an integration or E2E regression when that is the narrowest level that reproduces the defect."
    ],
    "scope_floor": [
      "Include a targeted regression for the bug or vulnerability.",
      "Keep the existing test suite green."
    ],
    "combination_rule": "Apply every selected-strategy obligation and every scope-floor obligation; neither replaces the other, and a targeted scope regression may add the narrowest necessary test type beyond the strategy default."
  },
  "plan_profile": {
    "methodology": "custom",
    "runner_step": "Verify the existing test runner/configuration and record the exact unit-scoped command.",
    "runner_ready_before_first_test": true,
    "testable_layers": [
      "Data model / database behavior",
      "Repository / data access",
      "Business logic",
      "API / endpoint",
      "Frontend behavior"
    ],
    "steps": [
      "Project structure and production configuration skeleton.",
      "Verify the existing test runner/configuration and record the exact unit-scoped command.",
      "Custom ordering - For the engine and the contract, exact-value, range-boundary and cross-surface tests are written before the corresponding behaviour, and for the browser viewer, tests and checks follow each interaction as it is built, including keyboard navigation and tick inspection.",
      "Implementation and tests - preserve that exact ordering; do not convert it to layer-local TDD.",
      "Environment/build configuration.",
      "Documentation and traceability."
    ]
  },
  "input_sha256": "sha256:9f709a573d82d2917bc40b8709fde2c4c254a46aaacc0cf2893cd231d7b46def",
  "contract_sha256": "sha256:f919b068e92e2095ce8ec4f5818fc718b7b029f621bfa96c48cb19aef74a0aef"
}
```
