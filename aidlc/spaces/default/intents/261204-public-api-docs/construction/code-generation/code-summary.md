# Code Summary: public API and integration guide

Documentation-only work on the short-lived branch `docs-public-api`, made from `main` at `096d0f7`. It has six commits:

- `69cfde1`: "docs: public API and integration guide", the build of plan steps 1 to 11.
- `04d0308`: "docs: narrow four statements to match the code", accuracy fixes found by checking the first build against the code before the owner saw it.
- `719f77f`: "docs: quickstart wording, internal labels, X4 and two clarifications", plan steps 13 to 19, the changes the owner asked for on 2026-12-04 after the first build.
- `280dce3`: "docs: paste-ready TOML snippets, ErrorBody X4 wording, internal labels", plan steps 21 to 24, the changes the owner asked for after reviewing steps 13 to 20.
- `6412bf4`: "docs: Git snippet replaces the path lines", one phrase in the Git-dependency lead-in (deviation 9 below).
- `180bafa`: "docs: change into the new project after cargo new", step 1 of the quickstart now says `cd grid-demo` right after `cargo new grid-demo`, the change the owner asked for when approving on 2026-12-04 (deviation 11 below).

The branch is unmerged. No Git remote was added, and nothing was pushed, tagged or published.

## Files

25 files: 2,186 lines added and 50 removed (`git diff --stat main...docs-public-api`).

New:

- `docs/api.md`, the integration guide:
  - a Rust quickstart, identical to the example below, with its expected output;
  - the private repository and the pending Git dependency;
  - concepts in plain words and the Rust API;
  - the worked example across the library, the command line tool and the bridge;
  - compatibility and toolchain, and what is internal.
- `docs/wire-reference.md`: contract version 0.1 for the command line tool and the WebAssembly bridge:
  - encoding, request fields and check order, and version negotiation;
  - result fields and the error vocabulary, limits, and error examples;
  - the command line process and the bridge (build, start, failures, result sizes);
  - the schema files and the rules they cannot express;
  - the section "Where this build differs from the approved contract text" (X1 to X4).
- `docs/schema/grid-request-0.1.schema.json` and `docs/schema/outcome-0.1.schema.json`: JSON Schema draft-07, written from the approved YAML of contract version 0.1.
- `examples/rust-quickstart/Cargo.toml`, `Cargo.lock` and `src/main.rs`: a downstream project with its own `[workspace]` and path dependencies on `timetravel-engine` and `timetravel-contract`.

Changed, doc comments only (`//!` and `///`):

- `crates/timetravel-engine/src/lib.rs`, `api.rs`, `timeline.rs`, `generator.rs`, and the internal labels on `exact.rs`, `input.rs` and `range.rs`
- `crates/timetravel-contract/src/lib.rs`, `result.rs`, `error.rs`, `encode.rs`, `version.rs`, `limits.rs`, the internal label on the constructors in `messages.rs`, and the internal labels in `fixtures.rs` and `recorded.rs`
- `crates/timetravel-bridge/src/lib.rs`

Changed in `README.md`: one link line after the opening paragraph, a pointer in "4. Run the command line tool", and the Layout rows for `docs/` and `examples/rust-quickstart/`. No `delivery-step` block was touched.

## The documented public surface

**Consumer API:**

- **`timetravel_engine::api`:** `TypedGridRequest`, `TypedTempo`, `TypedMeter`, `answer_typed` (the main entry), `answer_encoded` and `answer`.
- **Engine enums:** `timetravel_engine::timeline::CountedNote` and `timetravel_engine::generator::FrameRounding`.
- **Result types (`timetravel_contract`):** `GridResult` and its parts.
- **Error types:** `ContractError` (with `ErrorBody`, `ErrorCode` and `Limit`).
- **Outcome documents:** `Outcome`, `encode_result`, `encode_error`, `encode_outcome`, `decode_outcome` and `OutcomeError`.
- **Request documents:** `decode_request`, `encode_request` and the decoded request types.
- **Versions:** `CURRENT_VERSION`, `SUPPORTED_VERSIONS`, `is_major_minor` and `ContractVersion`.
- **Limits:** the constants of `limits`.
- **Bridge:** `timetravel_bridge::handle_request` and `start_failure_document`, and the WebAssembly export `handleRequest`.

**Labelled internal**, in plain text in rustdoc and listed in the guide's "What is internal":

- **Engine:** the modules `exact`, `input` and `range`, each labelled on its own page; everything in `timeline` and `generator` other than `CountedNote` and `FrameRounding`; `api::ValidatedRequest`, `api::answer_with` and `api::map_exact_error`; and the feature `force-wide`.
- **Contract:** the 31 public constructor functions of `ContractError` (`crates/timetravel-contract/src/messages.rs`, such as `version_format` and `engine_failure`), labelled on the `impl` block that holds them and in the `ContractError` doc; the `fixtures` module and the recorded-response lookup (`RecordedSet`, `RecordedExample`, `RecordedSetError`, `RecordedSetErrorKind`), labelled at the crate root and on each of their own pages.
- **Elsewhere:** the `timetravel-cli` runner library, and the viewer and measurement crates.

## Key decisions

- **The library is the main path.** The quickstart builds as a project of its own outside the workspace, so it proves a downstream crate can use the documented imports. Its `src/main.rs` is the quickstart block in `docs/api.md`, byte for byte.
- **The quickstart states its toolchain and is followed in a fresh project.**
  - It opens with Rust 1.93 or later (edition 2024, `rust-version = "1.93"`; verified with 1.93.1).
  - Step 1's TOML snippet has no `[dependencies]` line. Readers paste its lines under the heading their `Cargo.toml` already has, the one `cargo new` writes, because a second heading is a TOML error (shown in V8 below). Pasting the whole snippet works, and the V8 rerun shows it.
  - The pending Git-dependency snippet has no `[dependencies]` line either. Its lines take the place of the two path lines, so each crate is listed once.
  - Step 2 says to replace the contents of `src/main.rs`.
  - The bundled copy, `examples/rust-quickstart/`, is stated to be a manually run check: neither `scripts/check.sh` nor any CI job builds it, and the guide keeps its exact command.
  - The guide also says that its links, the program copy and the schemas' agreement with the fixtures were checked once, by a one-off check that is not kept.
- **X1 to X4 are documented as current behaviour.** These were the owner's decisions of 2026-12-04 (X1 to X3 with the plan, X4 after the first build). The wire reference records each difference against the approved contract text:
  - X1: the encoded-request limits also apply to the library's encoded path (`answer_encoded`, `decode_request`), never to a typed request.
  - X2: the host handles a WebAssembly start failure; `handleRequest` never returns `wasm-start-failure`.
  - X3: every error carries `version` `"0.1"`.
  - X4: `requestedVersion` is present only on the `version-format` and `unsupported-version` errors. That follows the contract's error table and the code; the YAML comment on the field reads wider. The Rust docs of `ErrorBody` (`version` and `requested_version`) say the same.

  Product behaviour and the approved contract are unchanged.
- **A sample frame is defined once, in the same words everywhere:** one time step of the audio across all its channels. This appears in the guide's Concepts, the wire reference's Encoding rules, the engine crate root and `FramePosition`.
- **Validation of the typed and JSON paths.** The guide, the wire reference's check order and the engine's crate and `api` module docs say the same thing:
  - Both paths share the semantic validation: the version, each field's value in the fixed order, the derived values and the result size.
  - The JSON path also runs the decoder's input checks, which a typed request cannot fail: size, empty input, UTF-8, JSON syntax and nesting, repeated keys, the root object, unknown and missing fields, JSON types and integer spelling.

  This replaces the engine crate root's earlier "the same checks in the same order".
- **The schemas are a faithful export.** `x-rule` and `x-limit` are kept as annotations, and the YAML comments are kept as `$comment`, with two exceptions:
  - the error's `version` states the X3 behaviour;
  - `requestedVersion` follows the contract's error table (present on `version-format` and `unsupported-version` only), which the code matches; X4 records it.

  The wire reference names the 17 rules and limits that a schema cannot express.
- **No promises that are not verified:**
  - The crates are 0.1.0 and `publish = false`, with no stability promise for the Rust API.
  - Rust 1.93 is the declared minimum, and only 1.93.1 is verified.
  - Only Apple-silicon macOS is verified.
  - The serde requirement is version `1`, verified only with the locked serde 1.0.229 and serde_json 1.0.154.
  - `num-bigint` is pinned to exactly 0.5.1.
- **The Git dependency stays pending.**
  - The private repository URL is verified, and the pinned `rev` example is marked PENDING until a commit is pushed and reachable.
  - Downstream Cargo users need GitHub read access; the guide points to the Cargo Book's Git authentication page.
  - The local path dependency is the example that works today.

## Verification run on this branch

Each check's latest run is shown:
- **Before `280dce3`:** V3 to V7 were rerun on the final rustdoc and docs.
- **After `6412bf4`:** V6 was run again; that commit changes one sentence in `docs/api.md`.
- **After `180bafa`:** nothing was rerun, at the owner's direction. That commit changes one sentence of step 1 in `docs/api.md`, and no link, code block or snippet. Both V8 runs already ran `cargo new grid-demo` in their scratch folder and then `cargo run` from inside `grid-demo` (`cd <scratch folder>/grid-demo && cargo run`), which is what step 1 now says.
- **V8** was first run on the docs of `719f77f`. It was rerun on those of `280dce3`, this time pasting the whole published snippet.
- **V1** was last run just before `719f77f`, and V2 on the first build. The program and the example project have not changed since; the V8 rerun builds and runs the same program against the same crates.

| Check | Command | Result |
|-------|---------|--------|
| V1 | `cargo run --manifest-path examples/rust-quickstart/Cargo.toml --locked --offline` | Exit 0, output below (last run just before `719f77f`) |
| V2 | `cargo fmt --manifest-path examples/rust-quickstart/Cargo.toml --check`; `cargo clippy --manifest-path examples/rust-quickstart/Cargo.toml --locked --offline -- -D warnings` | Pass (first build only; the example project is unchanged since) |
| V3 | `cargo test --doc --locked --offline -p timetravel-contract -p timetravel-engine -p timetravel-bridge` | 9 doctests pass: bridge 1, contract 4, engine 4 (rerun before `280dce3`) |
| V4 | `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked --offline -p timetravel-contract -p timetravel-engine -p timetravel-bridge` | Clean (rerun before `280dce3`) |
| V5 | `cargo fmt --all --check`; `cargo clippy --locked --offline -p timetravel-contract -p timetravel-engine -p timetravel-bridge --all-targets -- -D warnings` | Pass (rerun before `280dce3`) |
| V6 | `node target/aidlc-scratch/check-docs.mjs` | PASSED (rerun before `280dce3` and after `6412bf4`); details below |
| V7 | the comment-only and `delivery-step` checks of the plan; `git --no-pager diff --stat main` | No non-comment line changed under `crates/`; 0 `delivery-step` lines; only the 25 planned files, besides two record files that stay uncommitted (rerun before `280dce3`; `6412bf4` and `180bafa` touch only `docs/api.md`) |
| V8 | the published quickstart in a fresh Cargo project outside the checkout | Exit 0 with the documented five lines, in both runs; records below |

V6 details (the latest run):

- 70 relative links and anchors resolve, including the X4 anchor; the 4 external links are listed, not fetched.
- The quickstart block equals `src/main.rs`, and the documented output equals the real output.
- The JSON examples in both documents are valid: in `docs/api.md`, 1 outcome and 2 requests; in the wire reference, 8 outcomes and 1 request.
- Schema check:
  - All 16 grid fixtures, both viewer fixtures and the 29 raw expected errors validate.
  - Of the 29 raw inputs:
    - 10 are refused by the schema for the same reason as TimeTravel;
    - 2 are refused for another reason;
    - 13 are accepted by the schema but refused by TimeTravel;
    - 4 are not a JSON document.
  - The wire reference names all 17 rules and limits behind them.

V1 output:

```
range: frames 0 to 96000 (end exclusive), 96000 frames
first 1/6 tick: frame 4000 + 0/1, 1/12 s, divisions [6]
first 1/5 tick: frame 4800 + 0/1, 1/10 s, divisions [5]
tempo abc refused: invalid-field, field tempo.value, rule tempo-text
message: Tempo must be written as digits with an optional decimal point and digits, such as 120 or 133.3.
```

### V8: the published quickstart in a fresh project

First run on 2026-12-04, on the docs of `719f77f`. At that time step 1's snippet still began with its own `[dependencies]` line, and the step said to add the lines under the existing heading.

**Setup**

- **Folder:** `~/.copilot/session-state/<session>/files/fresh-quickstart/`. It is outside the checkout and never committed. No `rust-toolchain.toml` applies there.
- **Toolchain:**
  - `rustup show active-toolchain`: `stable-aarch64-apple-darwin (default)`
  - `rustc -V`: `rustc 1.93.1 (01f6ddf75 2026-02-11)`
  - `cargo -V`: `cargo 1.93.1 (083ac5135 2025-12-15)`
- **Project:** `cargo new grid-demo` wrote a `Cargo.toml` ending in an empty `[dependencies]` heading and a hello-world `src/main.rs`.

**A second `[dependencies]` heading.** Pasting step 1's block below the heading `cargo new` wrote makes `cargo run` exit 101:

```
error: duplicate key
 --> Cargo.toml:7:2
  |
7 | [dependencies]
  |  ^^^^^^^^^^^^
```

**Steps 1 to 3 as published**

- **Step 1:** the two path dependencies go under the one heading. `/path/to/TimeTravel` is replaced by the checkout's path, and the PLACEHOLDER comment line is kept.
- **Step 2:** `src/main.rs` was replaced by the guide's block. `cmp` against `examples/rust-quickstart/src/main.rs`, which V6 shows equals the block, printed nothing and exited 0.
- **Step 3:** `cargo run` was run from inside `grid-demo`, online, with no `--locked` and no copied lockfile. It exited 0:

```
    Updating crates.io index
     Locking 17 packages to latest Rust 1.93.1 compatible versions
   Compiling proc-macro2 v1.0.107
   Compiling unicode-ident v1.0.27
   Compiling quote v1.0.47
   Compiling serde_core v1.0.229
   Compiling autocfg v1.5.1
   Compiling zmij v1.0.23
   Compiling serde v1.0.229
   Compiling serde_json v1.0.154
   Compiling memchr v2.8.3
   Compiling itoa v1.0.19
   Compiling num-traits v0.2.19
   Compiling num-integer v0.1.47
   Compiling num-bigint v0.5.1
   Compiling syn v3.0.10
   Compiling serde_derive v1.0.229
   Compiling timetravel-contract v0.1.0 (<checkout>/crates/timetravel-contract)
   Compiling timetravel-engine v0.1.0 (<checkout>/crates/timetravel-engine)
   Compiling grid-demo v0.1.0 (<scratch folder>/grid-demo)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.74s
     Running `target/debug/grid-demo`
range: frames 0 to 96000 (end exclusive), 96000 frames
first 1/6 tick: frame 4000 + 0/1, 1/12 s, divisions [6]
first 1/5 tick: frame 4800 + 0/1, 1/10 s, divisions [5]
tempo abc refused: invalid-field, field tempo.value, rule tempo-text
message: Tempo must be written as digits with an optional decimal point and digits, such as 120 or 133.3.
```

**Resolved dependencies.** The new `grid-demo/Cargo.lock` holds 18 packages:

- the project itself, `grid-demo` 0.1.0;
- the two path crates, `timetravel-contract` 0.1.0 and `timetravel-engine` 0.1.0;
- 15 packages from crates.io, the same versions as `examples/rust-quickstart/Cargo.lock`:
  - `autocfg` 1.5.1, `itoa` 1.0.19, `memchr` 2.8.3, `num-bigint` 0.5.1, `num-integer` 0.1.47, `num-traits` 0.2.19, `proc-macro2` 1.0.107, `quote` 1.0.47, `serde` 1.0.229;
  - `serde_core` 1.0.229, `serde_derive` 1.0.229, `serde_json` 1.0.154, `syn` 3.0.10, `unicode-ident` 1.0.27, `zmij` 1.0.23.

**Downloads.** Cargo updated the crates.io index but printed no `Downloading` lines, because this machine's Cargo cache already held those crate files. This run therefore does not show the first-build download that step 3 of the guide mentions.

### V8 rerun: pasting the whole snippet

Run on 2026-12-04 on the docs of `280dce3`, where step 1's snippet no longer has a `[dependencies]` line.

- **Folder:** a new one, `~/.copilot/session-state/<session>/files/fresh-quickstart-2/`. It is outside the checkout and never committed.
- **Toolchain:** the same as the first run (`stable-aarch64-apple-darwin (default)`, rustc 1.93.1, cargo 1.93.1).
- **Paste:** `cargo new grid-demo` wrote a `Cargo.toml` ending in its empty `[dependencies]` heading. All three lines of the published local-path snippet were pasted below it. `/path/to/TimeTravel` was then replaced with the checkout's path in the two `path =` values; the PLACEHOLDER comment was kept as published. The resulting `Cargo.toml`, with the checkout's path written as `<checkout>`:

```toml
[package]
name = "grid-demo"
version = "0.1.0"
edition = "2024"

[dependencies]
# PLACEHOLDER: replace /path/to/TimeTravel with the folder of your TimeTravel checkout.
timetravel-engine = { path = "<checkout>/crates/timetravel-engine" }
timetravel-contract = { path = "<checkout>/crates/timetravel-contract" }
```

- **Program:** `src/main.rs` was replaced by step 2's block. `cmp` against `examples/rust-quickstart/src/main.rs` printed nothing and exited 0.
- **Run:** `cargo run` ran from inside `grid-demo`, online, with no `--offline`, no `--locked` and no lockfile before the run. It printed `Locking 17 packages to latest Rust 1.93.1 compatible versions`, compiled the same 17 crates as the first run, finished in 7.92 s, and printed the same five lines:

```
range: frames 0 to 96000 (end exclusive), 96000 frames
first 1/6 tick: frame 4000 + 0/1, 1/12 s, divisions [6]
first 1/5 tick: frame 4800 + 0/1, 1/10 s, divisions [5]
tempo abc refused: invalid-field, field tempo.value, rule tempo-text
message: Tempo must be written as digits with an optional decimal point and digits, such as 120 or 133.3.
```

- **Exit status:** 0.
- **Lockfile:** the new `grid-demo/Cargo.lock` holds the same 18 packages as the first run. A `diff` against `examples/rust-quickstart/Cargo.lock` shows only the root package's name and its place in the sorted list; every version and checksum is identical.
- **Downloads:** again none were shown.
- **Not affected by `6412bf4`:** that commit changes only the Git-dependency section's lead-in, not the local-path snippet this run pasted.

Also checked by reading the code:

- Every fixture path named in the new docs and rustdoc exists, and the doctests use those fixtures' requests.
- The cited serde, serde_json and `num-bigint` versions match `Cargo.lock`, `examples/rust-quickstart/Cargo.lock` and `crates/timetravel-engine/Cargo.toml`.
- The unpaired-surrogate rule (`"\ud800"` is `not-json`) is the scanner's (`crates/timetravel-contract/src/scan.rs`) and the contract's; the existing no-panic test covers only that the case returns one outcome.

## Not run in this work, and why

- **The full suite, benchmarks, recorded-mode, browser and delivery checks**, including `bash scripts/check.sh`, were not run, at the owner's direction for this documentation branch.
  - The accepted Build and Test evidence is reused: `scripts/check.sh` PASSED on `main` at `3ead3d0` in 7m45s, with 97.69% engine line coverage.
  - No product file differs between `3ead3d0` and `096d0f7`, and V7 shows this branch changes only comments under `crates/`.
  - **`bash scripts/check.sh` is still due at merge time.** It has not run on this branch. Under `team.md` it runs on the exact squash commit before the squash merge, and the merge waits for it to pass; its steps 4 and 4b will then also run the 9 new doctests. When approving on 2026-12-04, the owner kept this run pending under the existing merge policy.
- **The command line and JavaScript snippets** in `docs/wire-reference.md` and `docs/api.md` were not run: building and piping to `timetravel`, `scripts/build-bridge-module.sh`, `wasm-bindgen`, and the browser and Node loaders. They mirror the README's delivery step, `scripts/build-bridge-module.sh`, `crates/timetravel-viewer/bridge-worker.js` and `scripts/wasm-agreement.mjs`, which the accepted evidence covers. The bridge doctest runs `handle_request` as native Rust, not as WebAssembly.
- **The pinned Git dependency** cannot be tried: the private repository is empty.
- **External links** are not fetched by V6. The repository URL is the one `gh repo view` returned on 2026-12-04, and the Cargo Book page was opened that day.
- **The schema check** is a one-off validator for exactly the keywords the two files use. It is not a full JSON Schema implementation and is not part of `scripts/check.sh`.
- **The link, quickstart-copy and fixture/schema checks** were one-off verification by that same helper, `target/aidlc-scratch/check-docs.mjs`. It is git-ignored, it is removed at closeout, and nothing re-runs it. The guide says so. Neither `scripts/check.sh` nor CI builds `examples/rust-quickstart/`; the guide states it is a manually run check and keeps its command. CI and `scripts/check.sh` are unchanged.
- **V2** was not rerun after the first build: the example project did not change.
- **V1** was not rerun after `719f77f`: the program and the example project did not change, and the V8 rerun built and ran the same program against the same crates.
- **The Git-dependency snippet** cannot be pasted and built while the repository is empty. Its new lead-in (`6412bf4`) is an instruction only, and was not run.

## Deviations from the plan

1. **Lockfile seeding.** Copying the root `Cargo.lock` was not enough for a `--locked` build. The developer ran `cargo tree --manifest-path examples/rust-quickstart/Cargo.toml --offline` once to prune it. All 15 registry packages keep the root lock's versions and checksums.
2. **Directories.** `mkdir -p examples/rust-quickstart/src docs/schema` was run to create the new folders.
3. **Scratch checker.** It takes an extra `schemas` argument, used only for the Step 6 schema check.
4. **Internal labels of the first build.** The engine's internal modules `exact`, `input` and `range` were labelled only in the crate-root documentation, because labels with intra-doc links broke rustdoc. Plan step 14 then added a plain-text label, with no links, at the top of each module's own page.
5. **Accuracy fixes before the owner's first look** (`04d0308`, in the planned files), narrowing four statements to what the code does:
   - In the contract crate root and in `docs/api.md`: only frame addresses, frame counts and fraction components are decimal strings; bar, span and division numbers are `u64`.
   - In `docs/api.md`: the serde requirement is version `1`, verified only with the locked versions (it had said "any 1.x").
   - In the wire reference: the schema note names the `requestedVersion` comment as the second exception.

   Scope, files and verification commands are unchanged.
6. **Build output.** `examples/rust-quickstart/target/` now exists and is ignored by Git.
7. **Scratch folder for V8.** It was created with one `mkdir`, because the file tool cannot create an empty folder. The V8 project, with its own `.git`, `target/` and `Cargo.lock`, stays there, outside the repository.
8. **Wording beyond the plan in `719f77f`:**
   - The lists of input checks that only the decoder performs also name empty input, so the decoder's `empty-input` rule is covered. The wire reference adds the step numbers: 1, 2, 4 and 5, plus `required` and `wrong-type` for the version.
   - The guide's "What is internal" now opens with "TimeTravel's own crates, tests and tools", in place of "tests, tools and viewer". The engine, the command line runner, the bridge and the viewer core all call the constructors.
   - The constructors entry adds "(read an error through its fields instead)".
9. **One phrase beyond the plan in `6412bf4`.** While building plan step 21, the developer noted a gap: a reader who already has the quickstart's two path lines would add the Git lines beside them instead of replacing them. The Git-dependency lead-in in `docs/api.md` now ends: "They take the place of the two path lines: list each crate once, by path or by Git, not both." This is wording only, in a planned file. V6 was run again after it and passed.
10. **Second scratch folder.** `fresh-quickstart-2/` was created with one `mkdir`, for the same reason as the first. Its project, with its own `.git`, `target/` and `Cargo.lock`, stays there, outside the repository.
11. **The `cd grid-demo` step in `180bafa`, made at approval.** When approving on 2026-12-04, the owner asked for step 1 to say to change into the new project right after `cargo new grid-demo`. Step 1 now begins: "Create a project with `cargo new grid-demo` and change into its folder with `cd grid-demo`; steps 2 and 3 run there." This is wording only, in a planned file. Both V8 runs worked that way, so no check was rerun, at the owner's direction.

## Publication dependencies (open)

- **The repository is empty.** The private repository `https://github.com/ashuangiras/TimeTravel` exists (visibility `PRIVATE`, verified 2026-12-04) but holds no commits. The Git dependency example stays PENDING until a commit is pushed there and is reachable. No tag or release exists.
- **Read access is needed.** Downstream Cargo users need GitHub read access to the private repository, with credentials in their Git or Cargo setup.
- **Unpublished crates.** The crates stay unpublished (`publish = false`), so the guide gives no crates.io instructions.
- **Separate decisions:** the merge (a squash merge once `bash scripts/check.sh`, still due, passes on the squash commit, under `team.md`), adding a remote, and the first push.
