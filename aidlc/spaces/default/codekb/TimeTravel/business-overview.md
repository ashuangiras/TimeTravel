# Business overview

## What TimeTravel is

TimeTravel is an exact musical time engine. A caller gives it a tempo, a meter (for example 4/4 or 7/8 grouped 2+2+3), a sample rate and a question. It answers where bars, beats and subdivisions fall on the sample timeline, with every position kept as an exact fraction. Nothing is rounded unless the caller asks for the nearest whole frame as a separate field. The standing project rule is: *ALWAYS preserve exact musical positions and elapsed times in the engine and across its public interfaces*.

It serves three kinds of caller with one answer: a Rust library, a command line program that reads one request and writes one line, and a WebAssembly module for the browser. A browser viewer (a grid inspector on Canvas 2D) is the first consumer.

## Who uses it and why

| Actor | Value |
|---|---|
| A developer of a music or audio tool (the brief names a Seed Designer and a Ratio Space) | gets frame-exact times for rhythms that do not land on whole samples (for example 1/7 of a beat at 120 BPM and 48 kHz is frame 3,428 plus 4/7) without writing time arithmetic |
| A person inspecting a grid in the viewer | sees ticks of several divisions (1/5, 1/6 and so on) and can confirm that two ticks fall on frames 4,800 and 4,000 |
| The project owner | a contract with versions and frozen records, so an older answer never changes silently |

## Capability by release (as shipped)

Shipped baseline: **contract 0.4 at commit `448c679fcade267248aaba2f42d920321aed285f`** (`main`). The scanned snapshot is `90030ec8aa1c6f6f6b8aa9334354d4a313bad62c`, a docs-only commit on top (it adds only `docs/proposals/substrate-review.md`).

| Version | What a caller can ask |
|---|---|
| 0.1 | `grid`: ticks for chosen divisions over a range of bars |
| 0.2 | `resolve` (musical coordinate to exact time), `reexpress` (the same instants at other sample rates) |
| 0.3 | `locate` (time to coordinate, optionally the nearest tick and the exact distance to it), `offset` (move a coordinate by a signed amount in frames, seconds, whole notes, bars or beat spans) |
| 0.4 | `window` and `count` (the ticks in a range of whole frames, or only how many), `phase` and `unphase` (position inside a repeating cycle), `coincidence` (where cycles that share a start meet, and their period) |

Tier 1 of the roadmap in `docs/proposals/substrate-review.md` is recorded there as complete with accepted limitations.

## The intent this knowledge base serves: Tier 2, "structure of time"

The active intent is `tier2-time-structure`: design the next tier of the roadmap. The scan was asked to answer three questions with facts, and the answers are in the artifacts named here:

1. Could the exact-arithmetic code stand alone as its own crate? See `dependencies.md` and `component-inventory.md` (the `ExactArithmetic` component and what depends on it).
2. What would a tempo and meter map, a rational tempo, or positions before frame 0 touch? See `architecture.md` ("Where the one-timeline assumption lives") and `code-quality-assessment.md`.
3. What protects older answers, and where would a new field or tempo spelling enter? See `api-documentation.md` ("Versioning and compatibility") and `architecture.md`.

What is **not** part of the shipped product and is deferred by explicit owner decision: tempo and meter maps, rational tempo, pre-roll and negative positions, the exact crate, MIDI ticks, approximate bounds, a caller-chosen minimum step, pulse trains, per-cycle anchors, the viewer's move to the new operations, audio playback.

## Constraints that shape any change

- Exactness is a mandated rule (project memory), not a preference.
- Every answer to a request that names an older version must stay byte for byte the same, checked against frozen records (`fixtures/compat/`).
- The product must build and verify with open-source, free tools (project rule). Hosting and registry publishing are later decisions; the crates are `publish = false`.
- A local command, `bash scripts/check.sh`, is the pre-merge gate; the 80% line-coverage floor on the engine, contract and decoder is never lowered.

## Evidence limits

Browser evidence exists only for headless Chrome on Apple-silicon macOS (the recorded-mode checks and the clean-delivery smoke). Safari, Firefox after Bolt 2, screen readers, normal windows and the 164-frame walkthrough are unverified (`docs/browser-support.md`). No audio playback evidence exists and none is claimed.
