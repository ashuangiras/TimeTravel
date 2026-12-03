# Local Delivery Pipeline — u8-local-delivery

There is no hosted pipeline: delivery is local. This document says how the delivery check fits beside the pre-merge command, in what order U8 is built and verified, and what gates what. A hosted continuous-integration service stays optional and is not part of U8.

## Sources

- **NDS** `../nfr-design/security-design.md`; **NR** `../nfr-requirements/tech-stack-decisions.md` (NFR7.3, NFR7.4, NFR8.1, NFR8.2) and `security-requirements.md` (NFR10.2).
- **OWN** The owner's details: `check.sh` unchanged and its five-minute aim kept; the delivery check outside it; the candidate and merged `main` evidence from **full runs**; the delivery check run again on the merged `main` commit.
- **EX** `scripts/check.sh` and its recorded times, the Bolt rules of `bolt-plan.md` (one Bolt at a time, squash merge, `check.sh` on `main`).
- **FS** No `functional-spec` exists for this unit.

## The two commands

| Command | What it proves | When it runs | Time aim |
|---------|----------------|--------------|----------|
| `bash scripts/check.sh` | The pre-merge command: format, lint, build and marker checks, tests, the cross-surface matrix, engine coverage (80% floor) | Before each merge, and on `main` after each merge | About five minutes (currently missed: 6 to 7 minutes); step 4c 90 seconds or less. **U8 changes nothing in it.** |
| `scripts/verify-clean-checkout.sh [<commit>]` | AC6.1.5 and NFR7, NFR10: a fresh clone of the exact commit builds, runs the AC6.1.1 request, serves the viewer and opens it | At the B7 checkpoint (candidate commit) and after the merge (`main` commit); on demand | **Recorded, not gated** |

## Procedure for U8 (order matters)

1. Create the branch `bolt-7-u8-local-delivery` from `main` at `030b009` (the approved B6 record commit).
2. Write the script, the smoke file, the README path with its marked blocks and the browser record skeleton; tests first where a part is testable (README parity with a deliberately changed command; the omit and not-run results; the port-in-use failure; the clean-up).
3. Run `bash scripts/check.sh` (it must still pass and be unchanged in its steps); commit the code as the **candidate commit**.
4. Run `scripts/verify-clean-checkout.sh <candidate commit>` with no omit option, and record the report (**Full run: yes**).
   4a. Re-run `node measure/frame-rate.mjs` once on the candidate build (60 FPS, measured not gated; see "Details settled after the independent review", item 2).
5. Write the checkpoint evidence and `docs/browser-support.md` from the reports; commit them (documents only).
6. After the owner approves: squash-merge to `main`, run `bash scripts/check.sh` on the merged commit, run `scripts/verify-clean-checkout.sh` on the merged `main` commit with no omit option (**Full run: yes**), record both, delete the branch, and carry the learnings forward.

## Requirement notes (where each pipeline property is met)

| Requirement | How |
|-------------|-----|
| NFR7.2 | The check clones and prints the named commit; the two recorded runs name the candidate and the merged `main` commit. |
| NFR7.3 | One shell script and one Node file; no new dependency; `check.sh` and the tool versions unchanged. |
| NFR7.4 | Step 3 of the delivery check; a deliberate README change shows it failing. |
| NFR8.1 | Nothing in `check.sh` changes; its aims stand. |
| NFR8.2 | Step times are printed and reported; only hang guards stop a stuck step. |
| NFR10.2 | The summary wording and exit statuses 0, 1, 2 and 3; both recorded runs show Full run: yes. |

## Registering the command

`bash scripts/check.sh` stays the registered verification command. The delivery check is **not** registered as a second verification command of the unit checkpoint: it is run and recorded at the checkpoint as evidence, and the README names it as the delivery check.

## Rollback, deployment and secrets

- **Rollback.** Nothing is deployed. A bad change is reverted in git; the scratch clone and its report are deleted by hand from `target/`.
- **Deployment.** None: delivery is local only.
- **Secrets.** None are used; the check needs no credentials, tokens or accounts.

## Stage to gate mapping

| Gate | Stage | What must hold |
|------|-------|----------------|
| Plan approval | Code Generation | The plan for U8 is approved before anything is built |
| Review | Code Generation | The independent reviewer returns READY on the finished unit |
| Pre-merge | Bolt checkpoint | `check.sh` passes; the delivery check on the candidate commit shows Full run: yes |
| Owner approval | Bolt checkpoint | The owner approves the evidence; nothing merges before it |
| Post-merge | After the merge | `check.sh` passes on the merged commit and the delivery check on the merged `main` commit shows Full run: yes |

## Details settled after the independent review

The review returned READY with six minor findings; they are settled here.

1. **Candidate commit, docs-only commit and the squash commit.** The candidate run verifies the **final code commit** on the Bolt branch, started from a **clean working tree** at that commit (the script's own copy and the smoke file must be identical to the clone's, NFR design). The evidence documents are committed afterwards in a **documents-only commit**; step 5 prints `git diff --name-only <candidate>..<docs commit>` and requires that it lists only `docs/browser-support.md`, `docs/checkpoints/b7-u8-local-delivery.md` and files under `aidlc/`. The squash commit on `main` is a different commit, so **the merged `main` run is the AC6.1.5 evidence of what ships**; the candidate run is the evidence offered for the owner's approval. **If the post-merge delivery run is not a full pass, `main` is not accepted**: the cause is fixed on a repair branch, merged, and both runs repeated before U7 is reopened.
2. **60 FPS measured once more.** The Bolt plan's B7 Definition of Done says the 60 FPS target is measured once more on the finished viewer. U8 changes no viewer code, so the step is **a single re-run of `node measure/frame-rate.mjs` on the candidate commit's build** at the checkpoint (a measured target, not a gate, labelled a headless-Chrome measurement the reviewer did not reproduce), reported beside the B6 figures. Procedure step 4a below. If the owner prefers to waive it, they say so at the checkpoint.
3. **The build command is decided.** `build` is `cargo build --workspace --locked` (the debug build of the whole workspace) and `viewer-build` is `trunk build --release --offline --locked`. `cli-run` runs the README's AC6.1.1 command (`cargo run -q -p timetravel-cli --bin timetravel`), which finds the workspace already built, so the reported cold-build time belongs to step 5 and step 6 only runs the tool. The report states each step's own time. The README gets these as marked blocks.
4. **Tests for the script.** The tests live in `scripts/test-verify-clean-checkout.sh`, **run by hand in Code Generation and at the checkpoint and not from `check.sh`**. The script takes `--repo <path>` (default: the repository it is in) so a test builds a tiny scratch git repository under `target/` with a README, a command list and a stub tool, and checks: a changed README command fails at step 3 naming it; a marked block not in the list fails; a block name used twice fails; `--skip-setup` and `--skip-browser` end with "passed with omitted step"; a missing Chrome (an environment variable pointing to nothing) is "not run" with exit 3; an occupied port 8080 fails before starting anything; the server group is gone after the run; the working tree is unchanged. The results are listed in the checkpoint evidence.
5. **Disk and system tools.** A fresh clone's build needs about **11 GB** free (the working tree's `target/` is 11 GB); the script prints the free space in step 1 and fails below a stated minimum (15 GB, overridable). Kept failed clones are listed by the script and removed **by hand** (`rm -r target/verify-clean-checkout/<name>`); nothing is deleted automatically except a successful run's own clone. The system tools the script uses (`git`, `lsof`, `curl`, `node`, `shasum`, `ps`, `df`) are listed in the README prerequisites and printed in step 1.
6. **Traceability.** NFR10.2 gets a row.

## Assumptions & Open Questions

- The B6 record commit `030b009` is the tip of `main` when the B7 branch is created (confirmed in Code Generation with `git log`). [assumption]
- The README's delivery path is also read by people, so its marked blocks use comments that do not show when the Markdown is rendered. [assumption]
