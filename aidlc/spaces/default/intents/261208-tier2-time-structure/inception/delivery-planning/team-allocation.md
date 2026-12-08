# Team allocation: Tier 2 first increment

Design-only. A **Bolt** is one build pass over a piece of the work that ends in something that runs and is verified (see `bolt-plan.md`, which lists the two Bolts: B1 freezes the 0.4 baseline, B2 adds exact rational tempo as contract 0.5). A **mob** is the group that builds a Bolt.

The team-formation stage did not run in this plan (it is outside the six approved stages), so the default applies: the AI developer agent builds every Bolt, and the owner is the approver at every stop.

| Bolt | Mob | Owner's part |
|---|---|---|
| B1 (U0, freeze the 0.4 baseline) | `aidlc-developer-agent` (AI) | reviews the measured record size and the checkpoint summary; decides the data-fit option if the measurement requires it; approves squash merge and push separately |
| B2 (U1, contract 0.5) | `aidlc-developer-agent` (AI), with `aidlc-quality-agent` for the independent-model and fixture review and `aidlc-architecture-reviewer-agent` for the advisory review at the checkpoint | approves the Build and Test results, then squash merge, then push, each separately; covers any check that needs their MacBook if the agent cannot reach it |

There is one team, so no Program Board is needed. The Bolts are serial: B2 starts only after B1 is merged, because B2 is the first thing that changes the four recorded `src` folders that the baseline capture must find unchanged.

**Browser and accessibility checks.** Neither Bolt changes the viewer, so no new browser check is planned. The clean-delivery script's own browser smoke runs on the exact squash commit; full viewer suites and browser latency stay marked unverified, as the Tier 1 closeout records.

**Machine hazards the mob must respect** (from the project's accepted lessons): no heredoc or here-string of 512 bytes or more, every long run carries a time limit, long runs under `caffeinate` with the power plugged in, and each result is attributed to the commit it ran on.
