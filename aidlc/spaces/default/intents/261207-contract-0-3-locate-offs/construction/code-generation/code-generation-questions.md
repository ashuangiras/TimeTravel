# Code Generation Plan Approval

AI-DLC writes this file when it asks you to approve the plan. To answer here
instead of in chat, write your answer after `[Answer]:` and tell me in chat when you are done.

## Plan Approval

Approve the code plan?

- Builds: contract 0.3 (`locate` with optional quantization, `offset`, the version gate and the `before-origin` rule) with its 0.1 and 0.2 compatibility checks, three-surface agreement and API docs
- Touches: the contract, engine, CLI and bridge crates, `fixtures/` (41 new files, one changed), the contract summary, `docs/`, `scripts/check.sh` (two one-line edits), one measurement script; the vi...
- Tests: about 110 new Rust tests plus 41 new fixture files and a new frozen 0.2 record, run on the library, the CLI and the compiled Wasm bridge; every existing test stays green
- Not built: MIDI ticks, a request-wide `by`, `phase`, `coincidence`, `window`, `count`, the viewer, GitHub Actions

Full plan: aidlc/spaces/default/intents/261207-contract-0-3-locate-offs/construction/code-generation/code-generation-plan.md
Test instructions: aidlc/spaces/default/intents/261207-contract-0-3-locate-offs/construction/code-generation/unit-test-instructions.md

[Approval Fingerprint]: sha256:v3:d900e5bb3eab1ce7e4d97d52a17b4deaeb8a17e017ff634916e66e183f5b332a
[Planned Source]: aad5fdc2173571bffe2e79ab79b31712af35c85ab4e9b1428beed9f1a0b39938

- A. Approve Plan
- B. Request Changes
- C. I'll edit the files

[Answer]: A. Approve Plan
