# Code Generation Plan Approval

AI-DLC writes this file when it asks you to approve the plan. To answer here
instead of in chat, write your answer after `[Answer]:` and tell me in chat when you are done.

## Plan Approval

Approve the code plan?

- Builds: contract `0.6` as specified in `contract-proposal.md` beside this plan (option B: signed time and bars −999 to 1,010,000, bar 1 at frame 0, `pre-roll-bars` = 1,000, the tie rule `floor(x + ...
- Touches (expected; the Step 2 inventory is the gate): contract `version.rs`, `limits.rs`, `messages.rs`, `request.rs`, `result.rs`, `decode.rs`, `encode.rs`; engine `exact.rs`, `exact_wide.rs`, `ti...
- Tests: red tests first (failing run recorded), then about 100 new Rust tests, about 120 new fixture files, new ignored matrix tests, and agreement on the library, the CLI and the compiled Wasm brid...
- Not built: a pickup or origin field, a first bar number other than 1, more than 1,000 pre-roll bars, tempo and meter maps, the public exact-arithmetic crate, viewer adoption, any change to the temp...

Full plan: aidlc/spaces/default/intents/261208-pre-roll-signed-0-6/construction/code-generation/code-generation-plan.md
Test instructions: aidlc/spaces/default/intents/261208-pre-roll-signed-0-6/construction/code-generation/unit-test-instructions.md

[Approval Fingerprint]: sha256:v3:e4e8f20ba24faeb3c1044658ccde95f76d0eb829795099ccbcf24591eab029e9
[Planned Source]: 2fa19099990d25d40a00e7e5099e16dc18473ef5d78a4dc39b575ddc30bbf35f

- A. Approve Plan
- B. Request Changes
- C. I'll edit the files

[Answer]: A. Approve Plan
