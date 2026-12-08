# External dependency map: Tier 2 first increment

Design-only. A **Bolt** is one build pass over a piece of the work that ends in something that runs and is verified; the plan has two (`bolt-plan.md`): **B1** freezes the shipped 0.4 baseline, **B2** adds exact rational tempo as contract 0.5.

The work is fully contained in this repository and on the owner's machine. No external API, data window, approval lead time or other team's hand-off gates either Bolt.

| Item | Needed by | Who owns it | Lead time and what to do if it slips |
|---|---|---|---|
| The Rust toolchain pinned in `rust-toolchain.toml`, `cargo-llvm-cov`, Trunk, `wasm-bindgen`, Node (installed by `scripts/setup-tools.sh`) | B1 and B2 | the owner's machine | already installed for Tier 1; if a tool is missing, `scripts/check.sh` reports it and the setup script is re-run |
| The pinned commit `448c679` and the local `main` (`90030ec`, docs only, not pushed) | B1 | the repository | present; a clean checkout of `448c679` is the fallback for the baseline capture |
| Network access | the clean-delivery check on the exact squash commit (Trunk's pre-build hook may download) | the machine | recorded as allowed and as occurred, apart; if offline, the check reports that and is not accepted as `Full run: yes` until run with downloads allowed |
| The Mac kept awake and plugged in for long runs | B1 capture, B2 check and measurements | the owner | `caffeinate -d -i -m -u` and a time limit on every long run; a slept run is repeated |
| Owner approvals | B1 checkpoint (record size and data fit), B2 Build and Test, each squash merge, each push | the owner | each is a separate stop; a waiting approval blocks only the next step |
| A Mac with Safari, Firefox and screen readers | none in this plan | the owner | browser and accessibility checks stay marked unverified; the viewer is unchanged |
| A hosted repository, registry or CI | none | n/a | out of scope; the local check is the only gate |

Internal ordering constraint, not an external dependency: B2 starts only after B1 is merged, because the baseline capture needs the four recorded `src` folders unchanged.
