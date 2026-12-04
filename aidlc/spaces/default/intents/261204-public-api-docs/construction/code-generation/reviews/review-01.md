## Review

**Verdict:** READY
**Reviewer:** aidlc-architecture-reviewer-agent
**Date:** 2026-12-04T04:46:19Z
**Iteration:** 1
**Verdict Dictated:** no

### Findings

| ID | Severity | Location | Finding | Required action | Status |
|---|---|---|---|---|---|
| R-01 | Minor | docs/api.md > Quickstart (Rust), step 3 "Run it" | The guide says the quickstart program "doubles as a check", but after this branch nothing runs it. `examples/rust-quickstart` is outside the Cargo workspace (the root `Cargo.toml` lists only the seven crates), so `cargo test --workspace` in `scripts/check.sh` never builds it. The only new checks that run at merge are the 9 doctests. The one-off helper behind V6 (`target/aidlc-scratch/check-docs.mjs`) no longer exists, so the results in `code-summary.md` for the quickstart copy, the links and the schemas against the fixtures cannot be re-run. The local pipeline rules in `project.md` (check.sh, check-recorded.sh, the browser checks, verify-clean-checkout) do not include V1. The crates make no stability promise, so a later change to the engine, the contract or an error message can break the guide's main example while every check stays green. | Decide how the guide stays correct after the merge. For example, add V1 (`cargo run --manifest-path examples/rust-quickstart/Cargo.toml --locked --offline`) to the local pipeline rules for every merge that changes `crates/timetravel-engine` or `crates/timetravel-contract`, and keep the docs check (quickstart copy, links, schemas against the fixtures) somewhere it can be run again. Otherwise, say in `docs/api.md` that the program is checked only when someone runs it. | New |
| R-02 | Minor | crates/timetravel-contract/src/error.rs > `ContractError` doc comment | The consumer reference still shows internal items with no label. The rustdoc page of `ContractError` lists 31 public constructors, such as `engine_failure`, `wasm_start_failure`, `version_format`, `unsupported_version` and `whole_number`. They come from the undocumented `impl ContractError` block at line 88 of `crates/timetravel-contract/src/messages.rs`. They are described neither as consumer API nor as internal, and `code-summary.md` lists them as "Not classified". The engine's module pages for `exact`, `input` and `range` also have no internal note: only the crate root lists them (deviation 4). A developer or coding agent reading the reference can take these items as supported entry points. The brief asked for internals to stay out of the consumer reference. | Add one sentence to the `ContractError` doc comment in `error.rs`, a planned file, saying that its constructor functions are TimeTravel's own and may change without notice. If the owner accepts `messages.rs` into scope, a doc comment on its `impl ContractError` block works instead. Add a one-line plain-text internal note, with no intra-doc link, to the module docs of `exact`, `input` and `range`. | New |
| R-03 | Minor | docs/api.md > Quickstart (Rust), step 1 "Add the dependencies" | The quickstart tells a reader to create a project with `cargo new grid-demo` outside the checkout, point path dependencies at the checkout and run `cargo run`. That exact flow was never built. The only build is V1 (re-run for this review: exit 0, output identical to the documented block). It builds the copy inside the repository, with a lockfile seeded from the root `Cargo.lock`. Because V1 runs from the repository root, it also uses the Rust 1.93.1 pinned in `rust-toolchain.toml`. A project elsewhere resolves serde and serde_json afresh and uses the reader's default toolchain. The guide gives the need for Rust 1.93 or later only further down, under "Compatibility and toolchain". `code-summary.md` does not list this flow under "Not run". | Add "Rust 1.93 or later" to quickstart step 1. Then either run the guide's steps once in a scratch project outside the repository and record the result in `code-summary.md`, or state in the quickstart that only the copy in the repository (`examples/rust-quickstart/`) is verified. | New |
| R-04 | Minor | docs/wire-reference.md > Where this build differs from the approved contract text | One more wording choice against the approved contract is recorded only as a schema note. The contract's YAML says `requestedVersion` is "present when the requested version can be read as a string" (contract-summary.md, error schema). The code writes it only on `version-format` and `unsupported-version` errors (`messages.rs`), and the expected error of the tempo `abc` fixture has none. The new docs state the narrower behaviour as fact: the `requested_version` comment in `error.rs`, the error table of the wire reference and the outcome schema. They mention the choice only under "The schema files", not beside X1 to X3, which the owner reviewed under DOC-7. The contract's own error table supports the narrower reading, so this is a matter of wording, not behaviour. | Add it to "Where this build differs from the approved contract text" as X4, with the contract's wording, what this build does and what the reference states. Otherwise, have the owner confirm at the gate that the error table governs and the YAML comment is the looser wording. | New |

### Validation Tool Results

The stage lists no validation tools. The brief allowed V1, V3 and V7; these are the checks run or read for this review.

| Tool | Result | Interpretation |
|---|---|---|
| V1: `cargo run --manifest-path examples/rust-quickstart/Cargo.toml --locked --offline` | PASS: exit 0; the five output lines equal the `quickstart-output` block in docs/api.md | The documented imports and path dependencies work from a separate workspace. The third finding covers what this run does not show. |
| V3: `cargo test --doc --locked --offline -p timetravel-contract -p timetravel-engine -p timetravel-bridge` | PASS: 9 passed (bridge 1, contract 4, engine 4) | Matches code-summary.md |
| V7 comment-only check: searched the whole `git diff main...docs-public-api -- crates/` for added or removed lines whose first non-blank character is not `/` | PASS: none found | Only `//!` and `///` lines changed under crates/. The doctests are the only new executable code. |
| V7 README, file list and remote | PASS: the README diff touches no `delivery-step` block; 19 files changed, all on the plan's file list; `git remote -v` is empty | DOC-6 holds |
| Pattern of check.sh step 3b (`num_(bigint\|integer\|traits\|rational)` in crates/*/src) | PASS: matches only crates/timetravel-engine/src/exact_wide.rs | The new doc comments will not trip the confinement step at merge |
| check.sh step 4c commands (read, not run) | Both use one test target (`--test matrix`, `--test reference_model`) | The new doctests do not change the counted single-target runs |
| V2, V4, V5, V6, scripts/check.sh | Not run | V2, V4 and V5 were not needed for these findings. The V6 helper no longer exists. The owner excluded check.sh for this branch. |

### Checked and found consistent

- **Public paths and signatures** compile as documented (V1, V3): `timetravel_engine::api` (`TypedGridRequest`, `TypedTempo`, `TypedMeter`, `answer_typed`, `answer_encoded`, `answer`), `timeline::CountedNote`, `generator::FrameRounding`, the contract types and functions the docs name, and `timetravel_bridge::handle_request` and `start_failure_document`.
- **Limits** in the docs, the rustdoc and the schemas equal `crates/timetravel-contract/src/limits.rs`.
- **Errors.** Codes, rules, field presence and every printed error document match `error.rs`, `messages.rs` and the fixtures `positions-over-limit`, `large-integer-sample-rate`, `version-99-0`, `repeated-key` and `nesting-depth-at-limit`.
- **Decoder check order** (size, UTF-8, JSON, depth, repeated key, root object) matches the module doc of `decode.rs` and step 2 of the contract.
- **Command line tool.** The table in the wire reference (arguments refused before input is read, the byte cap while reading, exit 0, 1 and 2, exit 1 when standard error fails, the partial-write exception) matches `crates/timetravel-cli/src/runner.rs` and its tests.
- **Bridge.** The JavaScript and build snippets mirror `bridge-worker.js`, `scripts/build-bridge-module.sh` and `scripts/wasm-agreement.mjs`; wasm-bindgen is pinned to 0.2.130 in both `Cargo.toml` and `tool-versions.env`.
- **Result sizes** equal `docs/checkpoints/b2-u2-engine-and-contract.md` and the README.
- **Dependency versions:** serde 1.0.229, serde_json 1.0.154 and num-bigint 0.5.1 in `examples/rust-quickstart/Cargo.lock`.
- **Schema check.** The raw-input table under "The schema files" adds up to the 29 files in `fixtures/raw/`.
- **X1 to X3** match the code.
- **Git dependency.** It is marked PENDING twice, names no tag or release, and states the need for private-repository access.
- **Worked examples.** The arithmetic checks out: 82,687.5 frames per bar at 128 BPM and 44.1 kHz; the 1/5 tick at 4,134 plus 3/8; the 1/7 tick at 3,428 plus 4/7, at 1/14 s.

### Summary

Wherever I checked, the documentation agrees with the code, the fixtures and the accepted evidence. The quickstart and the 9 doctests pass, only comments changed under crates/, and the Git dependency reads as pending. The four Minor findings concern:

- keeping the guide correct after the merge, since nothing re-runs the quickstart and the docs checker has been removed;
- internal items with no label in the consumer reference;
- the quickstart flow for a fresh project, which was never built;
- one contract wording choice that is left out of X1 to X3.
