# Code Generation Plan Approval

AI-DLC writes this file when it asks you to approve the plan. To answer here
instead of in chat, write your answer after `[Answer]:` and tell me in chat when you are done.

## Plan Approval

Approve the code plan?

- Builds: contract `0.7` as specified in `contract-proposal.md` beside this plan (a `changes` list of complete definitions at bar lines, bar 1 and all pre-roll in segment 1, exact joins, one measure ...
- Touches (expected; the Step 2 inventory is the gate): contract `version.rs`, `limits.rs`, `messages.rs`, `request.rs`, `result.rs`, `decode.rs`, `encode.rs`, `recorded.rs`; engine `timeline.rs` (th...
- Tests: red tests first (failing run recorded), then about 120 new Rust tests, about 105 new fixture files, new ignored matrix tests, and agreement on the library, the CLI and the compiled Wasm brid...
- Adds: 3 elements no requirement asks for: the result members `periodBars` and `periodWholeNotes`, and the limit `unavailable-entries`; see Assumptions
- Not built: the public exact-arithmetic crate, tempo ramps, sample-rate changes, viewer migration (the viewer keeps sending 0.1), changes before bar 2, changes inside a bar, differently anchored cyc...

Full plan: aidlc/spaces/default/intents/261209-tempo-meter-maps/construction/code-generation/code-generation-plan.md
Test instructions: aidlc/spaces/default/intents/261209-tempo-meter-maps/construction/code-generation/unit-test-instructions.md

[Approval Fingerprint]: sha256:v3:3fd37379055da9631b7d10f3e4e3dd732506f8fd3c96fd6e6f1a87b091613d10
[Planned Source]: db78050b2310bee742ea3522ce891fcff29667c82479903c9f6b34c296a4d60b

- A. Approve Plan
- B. Request Changes
- C. I'll edit the files

[Answer]: A. Approve Plan
