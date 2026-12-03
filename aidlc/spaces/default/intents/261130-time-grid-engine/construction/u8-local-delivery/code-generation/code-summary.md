# Code Summary — u8-local-delivery (Bolt 7)

What Code Generation built for U8, plan Steps 1 to 10. Branch `bolt-7-u8-local-delivery`, from `main` at `030b009`; the commits fold into one squash commit after the owner approves the Bolt checkpoint. The candidate commit is `3656117`. No Rust file, `scripts/check.sh`, `scripts/tool-versions.env`, `scripts/setup-tools.sh`, `Trunk.toml` or `measure/cdp.mjs` changed; the public contract stays `0.1`.

## Files created or modified

| Path | What changed |
|------|--------------|
| `scripts/verify-clean-checkout.sh` (new) | The delivery check: ten timed steps (environment, clone, README parity, setup, build, command line run, viewer build, serve, browser smoke, cleanup), exit codes 0, 1, 2, 3, the report under `target/verify-clean-checkout/`, hang guards, the "Full run" line |
| `scripts/test-verify-clean-checkout.sh` (new) | 28 cases against scratch repositories; run by hand and at the checkpoint, not in `check.sh` |
| `measure/delivery-smoke.mjs`, `measure/delivery-smoke.test.mjs` (new) | The browser smoke (Node 22 or later, reusing `cdp.mjs`) and 14 tests of its classification and outcome logic |
| `README.md` | Rewritten as the one delivery path with five marked command blocks; the old text kept as a Reference section |
| `docs/browser-support.md` (new), `docs/checkpoints/b7-u8-local-delivery.md` (new) | The browser record and the Bolt summary |
| `measure/frame-rate.mjs`, `measure/README.md` | Hang guards: 10 s per animation-frame wait, `--max-minutes` (default 20) for the run, exit 3 |

## Key implementation decisions

- README parity: an explicit command list in the script is checked as whole lines against the marked blocks of the README **in the commit being verified**; the README is never executed.
- Server: launched in its own process group; only that group is stopped; an occupied port fails before anything starts; the address and port come from the clone's `Trunk.toml`.
- Downloads allowed and downloads that occurred are recorded apart, per step. "Full run: yes" is printed only when no step was omitted and the script and smoke equal the clone's copies.
- Test seam `TT_VERIFY_TEST_COMMANDS_FILE`: refused unless `--repo` names another repository, and a run that used it can never print "Full run: yes".
- The smoke starts its own Chrome (`cdp.mjs` hardcodes the path and was not to change); a missing Chrome is "not run" (exit 3), never a pass.

## Test coverage summary

Script tests 28 of 28 (red first: 0 of 25 original cases against the stub; three added after review 1). Smoke tests 14 of 14. `cargo test --workspace --locked`: 906 passed, 11 ignored (unchanged). Chrome 96 of 96. Delivery check: Full run: yes on `e0e6ed4`, `18d6fec` and the candidate `3656117`. `check.sh` PASSED in 6 min 18 s. Engine coverage 97.69 %.

## Tests written but not executed in this stage

None.
