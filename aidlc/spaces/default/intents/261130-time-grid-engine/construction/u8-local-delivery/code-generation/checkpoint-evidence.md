# Checkpoint evidence: u8-local-delivery (Bolt 7)

The full evidence for Bolt 7. The short summary kept in the squash commit is `docs/checkpoints/b7-u8-local-delivery.md`. Run on an Apple M1 Pro (10 logical processors), macOS 26.7.3, Rust 1.93.1, Node 26.3.0, Chrome 158.0.8127.108 **headless**, on 2026-12-03.

## Commits

| Commit | What |
|--------|------|
| `8cc10aa` | checkpoint 1: the delivery check's tests, written first (25 cases, all failing against a stub) |
| `e0e6ed4` | checkpoint 2: the README delivery path, the browser smoke and the delivery check |
| `a2dbf9a` | records only (the AI-DLC records of the U7 deferral and U8's design) |
| `18d6fec` | the frame-rate hang guards (see "A finding of this Bolt") |
| `344b2b4` | the browser record, the evidence and the unit records |
| `3656117` | review 1 fixes to the two scripts (see "Review 1") |
| (later) | documents only |

**The candidate commit is `3656117`**, the final code commit. Everything after it touches documents only (checked below).

## Review 1 (NOT-READY: 1 major, 7 minor), and what was done

- **Major: the "downloads allowed" record was wrong for viewer-build and serve.** Trunk's `--offline` stops only Trunk's own Cargo call; the `pre_build` hook in `Trunk.toml` (`scripts/build-bridge-module.sh`) runs `cargo build --locked` without `--offline`, so Cargo may download crates in both steps. The earlier reports (`e0e6ed4`, `18d6fec`) said "not allowed" for them; "occurred: none" was true. The script now reads the clone's `Trunk.toml` and reports "yes (--offline stops only Trunk's own Cargo call; the pre-build hook … runs cargo without --offline)"; a test with that shape was added. Those two earlier reports are superseded by the run on `3656117`.
- **Minor, fixed in the script:** `cargo run -q` prints no download lines, so the command line run's "occurred" now reads "not observable (cargo run -q prints no download lines)"; the removal advice is shell-quoted; the summary prints "Working tree before the run"; the "Full run: no" reasons are separate for the script and the smoke file; three new tests (a script or smoke checksum mismatch gives "Full run: no"; the test seam is refused for the script's own repository).
- **Minor, fixed in the documents:** the Firefox row's date and commit; the Chrome 96 row's build and the accessibility checks named; the frame-rate summary no longer states the cause of the stall as fact and says which guard was shown to fire.
- **Not changed:** the README still asks for a clean working tree and the script only prints the state (it does not refuse a dirty tree, because the hook-written audit file is always modified in this project); the recorded runs started with only that audit file modified. The five-case `/bin/bash` 3.2 subset stays a subset.
- **Known limit (review 2, minor):** the script finds a Trunk hook that runs Cargo by reading `Trunk.toml` line by line. It reads the real file correctly, but a hook written as a multi-line `command_arguments` array, or as `command = "cargo"`, would be missed and reported as "no (--offline)". Tests cover a found hook and no hook, not a hook that already passes `--offline`.

## The delivery check (AC6.1.5, NFR7.2, NFR10.1 to NFR10.3)

`scripts/verify-clean-checkout.sh <commit>`, from a fresh clone with an empty build folder, reusing the installed tools and Cargo's download cache. Three full runs, all **Full run: yes, Result: passed**; the last, on the candidate, is the evidence:

| Commit | Report | Total | Steps |
|--------|--------|-------|-------|
| `e0e6ed4247de` (downloads lines superseded: they say "not allowed" for viewer build and serve) | `target/verify-clean-checkout/e0e6ed4247de-20261203T122521Z.txt` | 3 min 58 s | environment 1 s, clone 4 s, parity 0 s, setup 4 s, build 50 s, command line run 9 s, viewer build 1 min 03 s, serve 55 s, smoke 4 s, cleanup 46 s |
| `18d6fec43034` (downloads lines superseded in the same way) | `target/verify-clean-checkout/18d6fec43034-20261203T151842Z.txt` | 4 min 05 s | environment 2 s, clone 4 s, parity 0 s, setup 3 s, build 1 min 00 s, command line run 9 s, viewer build 1 min 08 s, serve 1 min 00 s, smoke 4 s, cleanup 35 s |
| `3656117e27e9` (candidate) | `target/verify-clean-checkout/3656117e27e9-20261203T155403Z.txt` | 4 min 07 s | serve 58 s, smoke 5 s, cleanup 52 s (the others as above, within a few seconds) |

What the candidate run recorded:

- **Exact commit and tools:** commit `3656117e27e9…`; rustc and cargo 1.93.1, rustup 1.29.3, cargo-llvm-cov 0.9.2, wasm-bindgen 0.2.130, Trunk 0.21.14, Node v26.3.0, before and after setup. Setup ran and changed nothing. No Cargo configuration applied.
- **Reused from the machine:** the installed tools and Cargo's download cache; the clone's build folder started empty.
- **README parity:** the five commands (`setup`, `build`, `cli-run`, `viewer-build`, `serve`) found word for word in the README of the commit being verified.
- **AC6.1.1:** exit status 0, standard error empty, exactly one result line; `firstFrame` 0, `endFrameExclusive` 96000, `frameCount` 96000; first nonzero ticks 1/5 beat at frame 4800 and 1/6 beat at frame 4000.
- **Serve:** `trunk serve --offline` on `127.0.0.1:8080`, port free beforehand, answered after about a minute, the listener belonged to the server's own process group, and nothing of it was left running afterwards; port 8080 free.
- **Browser smoke** (against Trunk's debug build, not the release build of the viewer-build step): empty state passed; Update grid showed the default grid (rows 1/2 to 1/6 beat, 2 bars); console empty on the page and the worker; 11 requests (7 page, 4 worker), all GET for the viewer's own files, no dev-server connection seen; 10 of 10 storage surfaces inspected, none used. WebSocket connections are observed for the page only (0 seen).
- **Downloads, recorded apart (allowed versus occurred):** setup: allowed, none occurred; build: allowed, none occurred; command line run: allowed, **not observable** (`cargo run -q` prints no download lines); viewer build and serve: **allowed** (`--offline` stops only Trunk's own Cargo call; the pre-build hook `scripts/build-bridge-module.sh` runs cargo without `--offline`), none occurred.
- **The working tree** was unchanged by the run; the script edits no tracked file. It had uncommitted changes before the run (the hook-written audit file, listed in step 1), which are not part of what is verified.
- Script and smoke file identical to the clone's copies.

## Checks on the branch

| Check | Result |
|-------|--------|
| `bash scripts/test-verify-clean-checkout.sh` | 28 of 28 passed (5 min 39 s by the agent; passed again in my run). Includes: occupied port, interrupt stops the server, parity judged on the commit, downloads allowed versus occurred (with a Trunk pre-build hook), script or smoke checksum mismatch gives "Full run: no", the test seam refused, a failed step keeps the clone (path with a space), hang guard, disk minimum |
| `node --test measure/delivery-smoke.test.mjs` | 14 of 14 passed |
| `bash scripts/check.sh` (on `e0e6ed4`, steps unchanged) | **PASSED in 6 min 18 s** (aim about five minutes: missed again). Tests 1 min 59 s, force-wide tests 52 s, cross-surface matrix 56 s, coverage 2 min 04 s |
| `cargo test --workspace --locked` | 906 passed, 0 failed, 11 ignored (unchanged from B6: no Rust file changed) |
| Engine line coverage | 97.69 % (floor 80 %) |
| `git diff main..HEAD` on `scripts/check.sh`, `scripts/tool-versions.env`, `scripts/setup-tools.sh`, `Trunk.toml`, `measure/cdp.mjs` | empty |
| Shell lint | `shellcheck` clean at warning level (agent's run); a five-case subset also passes under macOS `/bin/bash` 3.2 |

`check.sh` was not re-run after `e0e6ed4`: the later code commits change only `measure/frame-rate.mjs`, `measure/README.md` and the two delivery scripts, none of which `check.sh` runs (it mentions the measure README in a comment only).

## Measured (headless Chrome 158.0.8127.108; a measurement, not a gate; not reproduced by the reviewer)

- **60 FPS re-run** (`node measure/frame-rate.mjs`, five workloads, three runs each, from `e0e6ed4`'s build): **60.0 FPS met on every workload**, p50 16.7 ms and p95 16.7 to 16.8 ms, **0 frames over 20 ms in any run**; `__ttInject.count()` read 0 at the start and end. Pooled frames: workload 1 3,256; 2 2,450; 3 2,707; 4a 2,862; 4b 4,219. The whole run took about five minutes.
- **Browser checks** (`node measure/browser-checks.mjs`, run on the working tree whose viewer was built by `bash scripts/check.sh` from `e0e6ed4`; the viewer code is the same in every later Bolt 7 commit): **96 of 96 passed**, 0 failed, about nine minutes.

## A finding of this Bolt: the frame-rate script could wait forever

The first attempt at the 60 FPS re-run was cancelled by the owner after more than three hours. The same command later finished in about five minutes, so the viewer is not slow; the script had no limit. Every wait for the next animation frame had no timeout, and a page that stops drawing (a sleeping display, a locked screen, a hidden window) never answers. The cause of that one stall is not proven; the missing guard is. Fixed in `18d6fec`:

- each wait for the next animation frame (`Input.nextFrame`, used by every workload) now fails after **10 s** with a message naming the likely cause (not shown to fire);
- the whole run stops after **`--max-minutes` (default 20)**, stops Chrome and exits **3**, never a pass.

Verified: `--max-minutes 0.05` printed the message, exited 3 and left no Chrome behind; a short normal run still passed. The other measure scripts have not been given the same guard (see open items).

## Process notes

- The developer agent's build took about 64 minutes, about 20 of them lost to Homebrew bash 5.2.37 hanging on here-documents of 512 bytes or more; both scripts now avoid large here-documents and their headers say so.
- Slips by the agent: it redirected output into three scratch files under `target/` (deleted at once) and made a throwaway symlink (removed).
- One of my own commands was refused because it had a leading `cd` joined to an engine command; rerun alone.

## Files changed since `main` (outside `aidlc/`)

`README.md` (rewritten as the delivery path, old text kept as a Reference section), `docs/browser-support.md` (new), `docs/checkpoints/b7-u8-local-delivery.md` (new), `measure/README.md`, `measure/delivery-smoke.mjs` (new), `measure/delivery-smoke.test.mjs` (new), `measure/frame-rate.mjs`, `scripts/verify-clean-checkout.sh` (new), `scripts/test-verify-clean-checkout.sh` (new).

## Unverified

Safari (any mode); Firefox for everything after B2 and its three outstanding checks (AX-15, AX-27/28, AX-29); screen readers and VoiceOver; Chrome and Firefox in normal windows; a real WebAssembly trap outside headless Chrome and Node; the manual 164-frame walkthrough; any platform other than Apple-silicon macOS. See `docs/browser-support.md`.

## Verified on merged `main` (after approval)

The owner approved B7 on 2026-12-03; it was squash-merged as **`bc3b4a8`**. Both runs below are on that commit, run to completion with no step omitted.

| Check | Result |
|-------|--------|
| `bash scripts/check.sh` | **PASSED in 7 min 16 s** (aim about five minutes: missed; kept). Tests 2 min 16 s, force-wide tests 1 min 01 s, matrix 1 min 12 s, coverage 2 min 19 s; engine coverage 97.69 % |
| `scripts/verify-clean-checkout.sh bc3b4a8` | **Full run: yes, Result: passed, 4 min 28 s.** Report `target/verify-clean-checkout/bc3b4a819e19-20261203T174435Z.txt`. Command line result as before (0, 96,000, 96,000; 4,800 and 4,000); smoke passed (11 requests, all the viewer's own files; storage none; console empty); downloads allowed versus occurred as for `3656117` (viewer build and serve allowed through Trunk's pre-build hook, none occurred; the command line run not observable) |

The checkpoint's own run of `check.sh` on the branch tip, before approval, passed in **6 min 34 s** (tests 1 min 36 s, force-wide 1 min 04 s, matrix 1 min 03 s, coverage 2 min 17 s). Times vary between runs; the aim is kept and missed.

## Two conditions, kept apart

- **What was verified:** a fresh clone of the exact commit with an empty build folder (the tools and Cargo's download cache reused). Every delivery run above, including the one on merged `main`, was of this kind. The clone had no uncommitted changes by construction.
- **The source checkout the script was started from:** it had one uncommitted change in every run, the audit file the hooks write (`aidlc/.../audit/…`), listed in step 1 of each report. It is not part of what is verified, and the script's "Working tree before the run" line says so. The README's "clean working tree" wording describes the clone, not this checkout.

## Accepted by the owner at approval

Trunk hook detection read the real `Trunk.toml` correctly and is a line-based reading (a differently written hook would be missed); the `/bin/bash` 3.2 coverage is a five-case subset; the 10 s frame timeout in `frame-rate.mjs` was not shown to fire (the 20-minute limit was); the five-minute `check.sh` aim is kept.

## After approval

Done: approval recorded, squash-merged, `check.sh` and the full delivery check on `main` passed. Remaining: delete the branch, carry the B7 notes into `project.md`, reopen U7 (B8).
