# Security Design — u1-walking-skeleton

How U1 defends against hostile or broken input and keeps the local viewer private. There are no accounts, stored data, network calls or secrets, so authentication, authorization, encryption and compliance controls are not designed. The defence is strict, ordered input handling, memory-safe code, plain-text display and a local-only server.

## Sources

- **NR** `../nfr-requirements/security-requirements.md`, `tech-stack-decisions.md`, `reliability-requirements.md`.
- **NDQ** `nfr-design-questions.md` (Q1, Q2) and the NFR Requirements answers Q3 to Q5 in `../nfr-requirements/nfr-requirements-questions.md`.
- **CS** `../../../inception/contract-design/contract-summary.md`: the 1 MiB cap, the decoder order and the error codes.
- **ADR** `../../../inception/domain-design/decisions.md`: ADR-002 (the contract and the shared decoder) and ADR-003 (thin adapters).
- **FD** `../functional-design/rules.md`: BR1 (the decoder checks in a fixed order) and BR7 (viewer settings).

## Defence in depth for the encoded request

Each layer assumes the one before it may be wrong.

| Layer | Control | Satisfies |
|-------|---------|-----------|
| 1. Boundary byte cap | The command line tool reads standard input through a limited reader that stops after the cap plus one byte, so oversized input is detected without ever holding it all. The bridge measures the UTF-8 length of the text it receives before decoding. Both return `limit-exceeded` and never parse oversized input. | NFR10.7 |
| 2. Shared decoder | One decoder, used by both adapters and the typed path where applicable, checks in the contract's fixed order: size, UTF-8, JSON including repeated keys, version, unknown fields, field shape. Integer tokens are kept as text until the limit check, so a huge number is classified before it is narrowed. | NFR10.8, NFR10.16 |
| 3. `EngineApi` | Owns the narrow U1 limits (step 5b) and the support check on both the decoded and the typed paths, then does the exact arithmetic with checked operations that return an error and never wrap. | NFR10.8, NFR1.1 |
| 4. Output | Every outcome is one result or one structured error; nothing partial is written except the one I/O failure described in `reliability-design.md`. | NFR10.2 |

## Controls

| ID | Design | Source |
|----|--------|--------|
| NFR10.6 | The engine and contract crates carry a crate-level `forbid(unsafe_code)` setting, so any `unsafe` fails the build. The other crates avoid `unsafe`; the bridge and viewer rely on the generated glue of the chosen tools, and any hand-written `unsafe` there is recorded with its reason. | NR NFR10.6 |
| NFR10.7 | See layer 1. The oversized-input test generates its input in the test (never stored) and runs through the shared decoder, the command line runner (expecting exit 2) and the bridge. | NR NFR10.7 |
| NFR10.8 | The decoder and engine return errors instead of panicking: no indexing without a check, no unchecked arithmetic, no `unwrap` on input-derived values in the engine and contract crates (enforced by lint). Tests cover malformed, truncated, oversized and non-UTF-8 input at the decoder and the command line runner, and the text cases at the bridge, which takes text only in U1. | NR NFR10.8 |
| NFR10.9 | The viewer puts engine and error text into the page only as text content and into the canvas only as drawn text; it never builds markup from it (no raw-HTML insertion). A viewer test feeds a message containing markup characters and checks it is shown literally. | NR NFR10.9 |
| NFR7.2 | The viewer is served with the server address set explicitly to `127.0.0.1`, written in the one documented serve command, not left to the tool's default. The checkpoint records the address the server reports. | NR NFR7.2 |
| NFR9.3 | The engine, contract and decoder do no input or output. The command line runner reads only its supplied reader and writes only its supplied writers. The bridge and viewer make no network call at run time; the page loads only its own build files. | NR NFR9.3 |
| NFR9.4 | `Cargo.lock` is committed so builds use fixed versions. At the checkpoint the resolved list (direct and indirect) is read from the lock file and each licence is confirmed open source. No audit tool runs; the vulnerability risk is accepted as the owner chose. | NR NFR9.4 |

A short illustration of the byte-cap read, to show the shape and not the final code:

```text
read at most CAP + 1 bytes from the reader
if more than CAP bytes arrived  -> limit-exceeded (exit 2), stop
else decode the bytes (UTF-8, then JSON, ...) with the shared decoder
```

## Not designed (with the reason)

- Authentication, authorization, session handling, encryption at rest or in transit, security headers, secrets management, audit logging and compliance controls: there are no accounts, stored data, network traffic or secrets. [NR]
- Dependency vulnerability scanning in the pre-merge command: the owner chose to keep the check local (NFR Requirements Q4). [NR]

## Assumptions & Open Questions

- The viewer's build tool may inject its own small reload script into the development page; that does not change the plain-text rule for engine text. [assumption]
- Whether the bridge also accepts bytes (so invalid UTF-8 can reach it) is decided in U3; in U1 invalid UTF-8 is tested at the decoder and the command line runner. [NR] [FD]
