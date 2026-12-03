# Security Design — u7-viewer-recorded-mode

How the recorded-response mode is kept safe with hostile or broken input, with its own failures and with its test hooks, and how it is proven to keep nothing, send nothing and stay out of the shipped viewer. TimeTravel has no accounts, no stored data and no network at run time, so authentication, authorization and compliance do not apply.

## Sources

- **NFR** `../nfr-requirements/security-requirements.md` (NFR7.1, NFR9.1, NFR10.1 to NFR10.8), `tech-stack-decisions.md` (NFR1.1, NFR2.1, NFR7.2, NFR7.3, NFR8.1 to NFR8.6, NFR9.2, NFR9.3) and `performance-requirements.md`.
- **FS** `../functional-design/functional-spec.md` (rules M, L, D, X, S, B, I, V, P) and `frontend-components.md`; **RUL**: U7 is a `ui` unit, so Functional Design wrote no `rules.md`.
- **NQ** `nfr-design-questions.md` (the settled items at its head, Q1 A, Q2 A and the confirmation notes of 2026-12-03: name validation and rendering are tested apart; a name with markup characters fails validation).
- **Code on `main`:** `crates/timetravel-viewer/index.html`, `bridge-loader.js`, `bridge-client-core.js`, `src/bridge.rs`, `src/scheduler.rs`; `crates/timetravel-contract/src/recorded.rs`, `fixtures.rs`; `scripts/check.sh` (step 3's marker check); `measure/delivery-smoke.mjs`, `measure/serve.mjs`.

## Threats and where each is handled

| Threat | Design decision |
|--------|-----------------|
| Fixture name or request text taken as markup | S1 (rendering boundary), S2 (name rule), kept as two separate things with separate tests |
| A bad fixture name reaching a build | S2 |
| A broken set falling back to the engine | S3 |
| Recorded code, texts or fixtures in the shipped viewer | S4 |
| A build-time test setting leaking | S5 |
| Engine started in recorded mode | S6 |
| Requests or storage beyond the viewer's own files | S7 |
| Non-deterministic or unbounded behaviour | S8 |
| A server reachable from other machines | S9 |
| A fixture made from a wrong or failed result | S10 |

## Design decisions

### S1. The rendering boundary is plain text (NFR10.1)

Every string built from a fixture name or a request text (the banner lines B1 to B3, the inspector's `Source:` line, the miss and start-up messages, the console line) is made by **one set of pure functions in `timetravel-viewer-core`** that take `&str` and return `String`, interpolating the text unchanged. The page shows those strings only as Leptos text children (text nodes); it never calls `inner_html`, `set_inner_html` or builds markup from them, and the console line is `console.info` with a plain string.

**Tests for rendering, separate from name validation:**
- **Native boundary tests.** Pass a markup-like string directly to each builder, for example `<b>x</b><img src=x onerror=1>` and `"&amp; <script>"`, as a name and as request text, and assert the returned string contains it **exactly as given** (nothing escaped, dropped or interpreted) and that each builder never inserts markup of its own.
- **A source guard.** A native test reads the page crate's source files for the banner, source line and messages and fails if any of them contains `inner_html` or `set_inner_html`.
- **A Chrome check.** For a normal fixture name the banner's and the source line's children are text nodes only (no element children) and their `textContent` equals the expected text.

These tests never use the name rule and do not depend on it: the rule (S2) would reject the very names the boundary tests use.

### S2. The fixture-name rule (NFR10.2)

- **One function, written once.** `check_name(name: &str) -> Result<(), NameError>` lives in one small standard-library-only file, `crates/timetravel-viewer/src/name_rule.rs`. `build.rs` includes it with `#[path = "src/name_rule.rs"] mod name_rule;` and the crate includes it **only under `#[cfg(test)]`**, so the function is used in both places and never reported unused by clippy under `-D warnings`. It accepts exactly 1 to 80 characters from `a` to `z`, `0` to `9` and `-` (a leading hyphen is allowed, as the owner chose). `NameError` is one of *empty*, *too long* (with the length) and *invalid character* (with the first offending character).
- **What `build.rs` checks.** With the feature on it walks `fixtures/grid/`, `fixtures/viewer/` and the extra directory (S5) and checks each `*.json` file's **stem** (it cannot read JSON). A failure stops the build with `recorded: fixture file <path>: name rejected: <reason>`, naming the file.
- **One shared list of cases.** The valid and rejected names are kept in one data file, `crates/timetravel-viewer/tests/name-cases.txt` (one case per line: `valid <name>` or `invalid <name>`), read by the Rust tests and by the Node tests of `measure/make-fixture.mjs` (a port of the rule), so the two implementations are held to the same cases.
- **What the tests check.** Name-validation tests (separate from the rendering tests of S1): the valid names (the 16 committed names, the two pin fixtures, `a`, a name of exactly 80 characters, a leading hyphen); the rejected names (empty, 81 characters, a capital, a space, a dot, an underscore, a slash, and **names containing markup characters such as `<`, `>`, `&`, `"` and `'`, which must fail validation**); every committed file's `name` field equals its stem and passes the rule (the tests read the files with the contract crate's `parse_grid_fixture`, since the viewer crates do not depend on `serde_json`); and a build of the recorded variant with a bad file name in a scratch extra directory fails with the file named (run by `check-recorded.sh`).

### S3. A set that cannot be built (NFR10.3)

`recorded.rs` builds the `RecordedSet` once at start-up with `RecordedSet::new` over the embedded texts of both directories (and the extra directory in a test build). On `Err` the page enters a **broken recorded** state: recorded mode stays on, the banner is B1, the alert of FS M5 is shown (`Recorded responses could not be loaded: {reason} ({names}). Recorded mode is still on; nothing was computed live.`, with the reason words of M5), one `console.error` line carries the same text, and **every request is answered as a miss** (the empty set), so every Update grid ends as the X1 miss. No path leads to the engine (S6). The state is tested natively with a set built from a bad text (each of the four failure kinds) and in Chrome on a test variant whose extra directory holds a duplicate of a committed fixture: the alert text, the banner B1, an Update that misses, and a request list free of `bridge/` and worker scripts.

### S4. Nothing of U7 reaches the shipped viewer (NFR10.4)

- **The feature.** Everything that carries recorded wording, fixtures or the start-up reading sits behind the Cargo feature `recorded` in both viewer crates; the shipped build never turns it on. The `build.rs` of the page crate always runs and does nothing unless `CARGO_FEATURE_RECORDED` is set. Plain data that must live in shared code (the optional `source` on a tile and on the selection) is ungated and always `None` in the shipped viewer.
- **The marker check is one script, `scripts/check-shipped-markers.sh <dir>`**, called by `check.sh` in its step-3 marker check on `dist/viewer` (one line after the existing measurement-name check, no other step changed) and by `check-recorded.sh` for the proof below. It searches every file under `<dir>` for (a) a short **fixed list**, matched **case-insensitively**: the banner, message and start-up texts (`RECORDED RESPONSE`, `No recorded response`, `Recorded responses could not be loaded`), the source-line, console-line and extra-line texts (`Source: recorded response`, `recorded mode: no recorded response matches`, `Also from:`), the activation name `timetravelRecorded` and the extra-directory variable name; and (b) **every fixture name**, read at check time from the stems of the files in `fixtures/grid/` and `fixtures/viewer/`. A hit fails the step and prints the string and the file. **It cannot pass by being empty:** the script fails if the fixed list is empty, if either fixture directory is unreadable, or if it finds fewer than 18 fixture names (the 16 of U4 and U7's two), so `check.sh` alone catches a broken list. The lists are the authority and are compared character for character; a fixture name that is also an ordinary word in the shipped files is handled by a named exemption with its reason, never by dropping the check.
- **Proof that it can fail.** `check-recorded.sh` copies `dist/viewer` into a scratch folder under `target/`, plants a file holding one fixed-list string and one fixture name, runs `check-shipped-markers.sh` on it and requires failure naming both; it also requires success on the unplanted `dist/viewer`. **`check.sh` is not claimed to cover U7's feature-gated tests:** its pass says nothing about them, and the checkpoint reports `check.sh` and `check-recorded.sh` separately (NFR8.4).

### S5. The extra-fixtures setting is build-time and cannot leak (NFR10.5)

`build.rs` always declares `rerun-if-env-changed=TT_RECORDED_EXTRA_DIR` and `rerun-if-changed` for both fixture directories and the extra directory, but **reads the variable only when the feature is on**; with the feature off it embeds nothing. The reading is one small function `extra_dir(feature_on, value)` tested natively (feature off with a value set: ignored; on and unset: none; on and set: that directory, which must exist). `check-recorded.sh` runs the plain recorded build under `env -u TT_RECORDED_EXTRA_DIR` and the test variant with `TT_RECORDED_EXTRA_DIR=<absolute directory under target/>`, into their own folders, and prints the variable's state for each build. No committed script or document sets it for a shipped build.

### S6. The engine is never started in recorded mode (NFR10.8)

The recorded page, `index-recorded.html`, begins with one inline **classic** script that reads `location.search` once, synchronously, sets `globalThis.timetravelRecorded` to true when a `recorded` parameter is present (any value) and false otherwise, and **only in the false case inserts the existing live loader** as a module script element for `./bridge-loader.js` (the page copies `bridge-loader.js` and the files it needs, exactly as the shipped page does). In recorded mode the loader, `bridge-client-core.js` and the worker are therefore never requested; no static import can fetch them, because nothing imports them. This refines the functional design's separate "recorded loader file": the existing loader is reused and no new loader file exists (the name `recorded-loader.js` stays in the absence list of the checks as a precaution).

```js
globalThis.timetravelRecorded = new URLSearchParams(location.search).has("recorded");
if (!globalThis.timetravelRecorded) {
  const loader = document.createElement("script");
  loader.type = "module";
  loader.src = "./bridge-loader.js";
  document.head.append(loader);
}
```

In live mode the loader runs a moment after the page's first scripts instead of in document order. **Decided by the owner (2026-12-03), carried into the code plan: on the recorded build's plain address the first live request waits for the bridge loader to be ready.** The inline script exports a promise that settles when the loader has created the bridge client (or at once in recorded mode, where no live request is made), and the live path awaits it before its first bridge call; a loader that fails to load takes the existing failed-start path (the engine latch and its message). The shipped build is unchanged: its static loader needs no promise. **Tests:** a Chrome check on the plain address of the recorded build **delays the loader deliberately** (the check's server holds the `bridge-loader.js` response for a fixed time) and presses Update grid immediately, and expects the grid to arrive with no failed-start message once the loader is ready. At `/?recorded` the loader, the worker, the engine module and `bridge-client-core.js` stay unloaded **on hits and on misses**. The recorded checks assert the request list holds no worker script (`bridge-worker*.js`, `bridge-loader*.js`, `bridge-client-core.js`, `recorded-loader.js`) and nothing under `bridge/`, on first load, after a hit, after a miss and in the broken state (S3).

### S7. Requests and storage are observed (NFR9.1)

`measure/recorded-checks.mjs` uses the request classification and the storage-surface inspection of `measure/delivery-smoke.mjs`. **Those helpers are private today, so a small refactor exports what is needed** (`launchChrome`, the storage readers and the console decision) with two options: `expectWorker` (the smoke's current behaviour, true by default) and `allowInfo` (the console decision then ignores the `TimeTravel recorded mode:` info lines and nothing else). The smoke's 14 Node tests keep passing and gain cases for the new options; the delivery check's behaviour is unchanged (it calls the same functions with the defaults). With `expectWorker` false, at `?recorded` and on the test variants it expects **zero workers and no request under `bridge/`**; at the plain address of the recorded build it expects what the unchanged smoke expects of the shipped viewer. The surfaces inspected are those of the pages that exist: **the page's seven, plus the worker's three in live mode**, so at `?recorded` seven are inspected and the report says so (the smoke's "10 of 10" holds only with a worker). In every case every request is a GET to `127.0.0.1` for a file of the viewer (the viewer's own WebAssembly included) and every inspected surface is empty. The report lists the requests and surfaces observed; "not observed" is "not run", never a pass.

### S8. Deterministic and bounded (NFR10.6, NFR10.7)

The lookup, the answer, `used`, the banner builder and the messages are pure functions of their inputs: no clock, no randomness; no hash-map iteration order reaches the page (`used` is a `Vec` in application order, and the set is only probed). `used` holds a name at most once, so it never exceeds the set's size; the banner shows at most three names after the initial one and "and {n} more"; the console line is written once per applied miss and in no loop. Native tests repeat sequences and compare, and exercise `used` and the banner with more fixtures than the cap.

### S9. Loopback servers only (NFR7.1)

`check-recorded.sh` serves each variant and the shipped build with `measure/serve.mjs` bound to `127.0.0.1` on a free port, records the address and the process it started, and stops only that process; if it cannot bind it fails. The README documents `node measure/serve.mjs --root dist/viewer-recorded --port 8081` (both URLs, `/` live and `/?recorded` recorded, from the same build), which is loopback only and never clashes with the delivery check's 8080.

### S10. A fixture is made only from a valid result (NFR2.1, NFR10.2)


`measure/make-fixture.mjs <name> <description> [--request-file <file>] [--out <dir>]` (the request text from the file or standard input):

1. checks the name with the rule of S2 (a port of the same rule, held to the same shared case list) and refuses a bad one before running anything;
2. runs the command line tool at `--cli <path>` (default `target/debug/timetravel`, the binary `cargo build --workspace --locked` builds), failing with a clear message if it is missing, and passes the **exact request text** to it on standard input (it never re-serializes or edits it); `check-recorded.sh` builds the tool as its own step first, so a stale binary is never used by the script;
3. accepts the answer only if the tool exits 0, writes nothing to standard error and prints one line that is a valid success result (`kind` `grid-result`); an error result, a nonzero exit or any other output writes **no file** and reports why;
4. writes the fixture file `<out>/<name>.json` in U4's format (`name`, `description`, the request exactly as given, and the expected outcome), refusing to overwrite an existing file unless asked.

The default output directory is `fixtures/viewer/`; the generated test fixtures of `check-recorded.sh` are written under `target/recorded-test/` and **never into a tracked directory**. The tool has its own Node tests (bad name, tool failure, error result, extra output, exact-request pass-through, no overwrite). The two committed pin fixtures are made with it, and a U7 native test compares each file of `fixtures/viewer/` with the engine library's answer (NFR2.1), since U4's agreement checks do not read that directory.

### S11. Tests first, in this order (NFR8.1, NFR9.2)

Native tests are written before the code they cover, under the `recorded` feature: the name rule and its shared cases (S2), the rendering boundary (S1), the miss answer and the four handlers, `used` and the banner builders (S8), the flag reader and `extra_dir` (S5), the encoded answers and the fixture comparisons (S10), the broken-set state (S3). Page behaviour is tested as it is built with the Chrome checks of S3, S6 and S7. `Cargo.lock` is committed with the Bolt: it gains only workspace path edges (the viewer's dependency on the contract crate, if any, and the engine as a development dependency of the core tests, if needed) and no external package; the builds keep `--locked`.
