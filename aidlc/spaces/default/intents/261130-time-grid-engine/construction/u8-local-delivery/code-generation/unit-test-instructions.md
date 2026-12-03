# Unit Test Instructions — u8-local-delivery

The exact commands that verify U8, in the order they matter. All run from the repository root on the verified platform (Apple-silicon macOS, Rust 1.93.1, Node 22 or later for the smoke, current Chrome for the browser smoke only). U8 changes no product behaviour, so the engine, contract and viewer tests do not change; the new tests are the delivery script's own tests (written first, against a stub), the smoke's Node tests, the unchanged `check.sh` and the two full delivery runs.

## Commands

| Purpose | Command | Expect |
|---------|---------|--------|
| The unit-scoped test command (the script's own tests) | `bash scripts/test-verify-clean-checkout.sh` | Every case passes: a changed README command, a marked block not in the list, a repeated block name and a block with two commands each fail at step 3 naming the problem; `--skip-setup` and `--skip-browser` end with "passed with omitted step"; a missing Chrome is "not run" with exit 3; an occupied port 8080 fails before anything starts; the server's process group is gone after a run; the working tree is unchanged; an unknown option is exit 2; two runs write different report names. Runs from a scratch repository under `target/`; **not run by `check.sh`** |
| The smoke's pure logic | `node --test measure/delivery-smoke.test.mjs` | Request classification (viewer asset, non-local request, same-origin dev-server connection), storage "not observed", and the empty-state and default-grid decisions pass |
| Format and lint for the Rust code | `cargo fmt --all --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` | No change and no warnings (no Rust file changes in this unit) |
| Every native test | `cargo test --workspace --locked` | All pass (906 passed, 11 ignored on `main`); unchanged by this unit |
| **The one pre-merge command** | `bash scripts/check.sh` | `check: PASSED`; its steps and `scripts/tool-versions.env` unchanged (`git diff` shows no change); about five minutes aim, step 4c 90 seconds or less; times recorded |
| **The delivery check on the candidate commit** | `scripts/verify-clean-checkout.sh <candidate commit>` from a clean working tree at that commit, **no omit option** | Result "passed", **Full run: yes**; the report path recorded; exit 0 |
| **The delivery check on the merged `main` commit** (after the owner's approval) | `scripts/verify-clean-checkout.sh <main commit>`, **no omit option** | The same; if it is not a full pass, `main` is not accepted |
| Frame rate once more (measured, not a gate) | `node measure/frame-rate.mjs` | The B6 figures beside the new ones, labelled a headless-Chrome measurement the reviewer did not reproduce |
| The accessibility list for the browser record | `node measure/browser-checks.mjs` | Each check passed, failed or not run, tied to the commit and Chrome version |

## Expected tests (standard strategy)

A planning figure, not a gate: AC6.1.5, the NFR requirements and the two full delivery runs are the gates.

| Area | Where | Estimated | What it proves |
|------|-------|-----------|----------------|
| The delivery script's behaviour | `scripts/test-verify-clean-checkout.sh` | 12 | README parity in both directions, one command per block, unique names, the omit and not-run results and exit statuses, the port check, the process-group cleanup, no tracked file edited, distinct report names |
| The smoke's classification | `measure/delivery-smoke.test.mjs` | 6 | Requests and storage are classified honestly, including "not observed" |
| Native and Chrome checks of earlier Bolts | `cargo test`, `check.sh`, `measure/browser-checks.mjs` | unchanged | U8 changes no product behaviour |

## Test configuration

No new runner and no new dependency: the script's tests are a shell script, the smoke's tests use Node's built-in `node --test`. The script's `--repo <path>` option lets the tests build a scratch git repository under `target/` (a README with marked blocks, a command list, stub tools); it needs no network and no Chrome (a missing-Chrome case points an environment variable at nothing). The 80% line-coverage floor is scoped as the team said (the engine, `EngineApi`, the contract and the decoder) and is unchanged.

## Not run by the command

Safari, VoiceOver and every other screen reader, Firefox for the B5 and B6 features (and Firefox after the B1 rework for the accessibility items AX-15, AX-27/28 and AX-29), a real trap outside headless Chrome and Node, normal non-headless windows, the 164-frame manual walkthrough, and any system other than Apple-silicon macOS stay **unverified** until run.
