# Feasibility Assessment — TimeTravel

Sources: the approved intent statement (`../intent-capture/intent-statement.md`, cited as **IS**) and this stage's answered questions (`feasibility-questions.md`, cited as **FQ1–FQ8**). Statements marked *hypothesis* are the architect's judgement and are verified by the feasibility checks listed at the end, not yet by evidence.

## Verdict

**Feasible for the MVP, with moderate risk concentrated in three places:** the browser's smoothness at deep zoom, passing exact numbers between the engine and the browser, and the not-yet-installed WebAssembly toolchain. Nothing found so far blocks the first version. [IS] [FQ1–FQ8]

## What was assessed

TimeTravel generates a complete, reusable event grid for a requested musical range, shared by a Rust library, a command-line tool and a WebAssembly interface, and explored in a Leptos and Canvas 2D browser viewer. [IS] The first version uses one tempo, one repeating meter and one sample rate per timeline, and leaves out sequencing, playback, phase alignment and editing or saving content. [IS]

## Technical viability

| Area | Assessment | Basis |
|------|------------|-------|
| Exact musical positions | Viable. Positions are fractions of a beat and a tempo is a ratio of whole numbers, so every position and its elapsed time can be held as an exact fraction. The worked example holds: at 120 quarter-note BPM and 48 kHz a beat is 24,000 frames, so one seventh of a beat is 24,000/7 frames and the 1/5 and 1/6 ticks fall at frames 4,800 and 4,000. *Hypothesis:* fractional BPM stays exact when it is accepted as a decimal and converted to a fraction. | [IS] [FQ6] |
| Complete frame range without listing every frame | Viable. The frames of a range are regularly spaced, so a first frame and a count describe them completely. | [IS] [FQ6] |
| Subdivisions generated on demand | Viable. A requested division is a regular series of positions inside the range, so its cost depends only on the division and range asked for, not on finer grids. | [IS] [FQ6] |
| Same answer through library, CLI and WebAssembly | Viable. One shared engine compiled for each surface gives one set of semantics. *Hypothesis:* exact integer arithmetic avoids differences between platforms that floating-point numbers could introduce. | [IS] |
| Passing large exact numbers to the browser | Moderate risk. Browser scripts hold whole numbers exactly only up to about 9 × 10^15. *Hypothesis:* frame counts and fraction parts in the test range stay below that, but the wire format (deferred to contract design) must say how larger values travel. | [IS] [FQ6] |
| Browser drawing at about 60 FPS | Moderate risk. A few thousand ticks per frame is ordinary for Canvas 2D. The overview-to-single-frame zoom covers roughly six orders of magnitude, so the viewer must draw only the ticks that are visible and must keep pixel positions precise at deep zoom. *Hypothesis:* achievable on the reference laptop with culling and relative coordinates. | [FQ7] |
| Support for Chrome, Firefox and Safari | Low to moderate risk. All three run WebAssembly and Canvas 2D. Which browsers are installed for testing on the reference machine has not been checked. | [FQ7] |
| Toolchain | Low risk, one open issue. Rust 1.93.1 and Cargo are installed. The WebAssembly build target, Trunk and `wasm-bindgen` are not, and their installation is authorized. | [FQ5] |
| Owner's experience with Rust, Leptos and WebAssembly | Unknown. Treated as a schedule risk, not a viability risk. A minimal Leptos and WebAssembly app proves the build path early. | [FQ5] |

## Constraints that shape feasibility

The register is in `constraint-register.md`; the main ones are one tempo, meter and sample rate per timeline, a single shared contract, the stated test range (44.1 to 192 kHz, 20 to 400 BPM including fractional, hundreds of bars), local delivery, and open-source tooling only. [IS] [FQ3] [FQ6] [FQ8]

## Open decisions that feasibility does not settle

The project owner decides all three, and none blocks feasibility: the bar-count limit N (browser design), the rule and rounding for converting a between-frame position to an integer frame address (contract design), and the exact wire format (contract design). [IS] [FQ4] [FQ6]

## Feasibility checks to run early (evidence for the hypotheses)

- Build a minimal Leptos and WebAssembly app, after installing the authorized tools. [FQ5]
- Reproduce the worked example and the Q9 acceptance case (frames 12,000; 24,000/7; 4,800 and 4,000; bars 5–8 as frames 384,000 to 767,999) through all three surfaces. [IS] [FQ7]
- Exercise every sample rate and the 20 to 400 BPM range, including fractional BPM, near the origin and hundreds of bars in, and check a bar gives identical positions alone and inside a larger range. [FQ6]
- Pan and zoom from bar overview to single frames on the reference laptop and in all three browsers, measuring frame rate. [FQ7]

## Conclusion

Proceed to Scope Definition. The risks above are manageable inside an MVP and are tracked in `raid-log.md`.
