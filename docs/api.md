# TimeTravel integration guide

TimeTravel is an exact musical time-grid engine. Given a tempo, a meter, a sample rate and a range of bars, it answers which sample frames the bars, the beats and the subdivision ticks fall on, keeping every position as an exact fraction. Since contract version 0.2 it also answers two smaller questions about points you already have: where musical coordinates fall (`resolve`), and which frames the same instants are at other sample rates (`reexpress`). Since contract version 0.3 it answers two more: which musical coordinate a time is at, optionally with the nearest tick of some divisions and the exact distance to it (`locate`), and where a coordinate lands when moved by a signed duration (`offset`). Since contract version 0.4 it answers five more: which ticks fall in a range of whole frames (`window`), how many ticks a range holds without building them (`count`), how far through a repeating cycle an instant is, as a cycle index and an exact phase (`phase`), the instant of a cycle index and a phase (`unphase`, the exact inverse), and where cycles that start together meet again (`coincidence`). Since contract version 0.5 a tempo may also be an exact ratio such as `400/3`, and since contract version 0.6 positions may lie before bar 1: bar 0 and below, down to bar −999, with negative frames and times. Since contract version 0.7 the tempo and the meter can change part-way through: every request may carry `changes`, a list of tempo, meter and beat-grouping definitions that each take effect at the start of a bar. Since contract version 0.8 it answers two more questions about a regular train of pulses: which pulses fall in a range of whole frames (`pulses`) and how many (`pulse-count`). You can use it three ways, and they give the same answer to the same request:

- as a **Rust library** (this guide starts there);
- as the **`timetravel` command line tool**: one JSON request on standard input, one JSON answer out;
- through the **WebAssembly bridge**, one JavaScript function, `handleRequest(text)`.

The messages themselves, contract versions 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7 and 0.8, are specified in the [wire reference](wire-reference.md), with the [JSON Schema files](schema/) beside it. Everything in this guide up to [Operations in contract 0.2](#operations-in-contract-02) is the grid, which is all that version 0.1 has and which has not changed. **Contract 0.6 changes the types of the typed Rust requests** (bars become `i64`, frames `i128`): see [Contract 0.6: positions before bar 1](#contract-06-positions-before-bar-1) for the migration. **Contract 0.7 adds a field to every typed and decoded request** (`changes`, which Rust code that builds a request by struct literal must name): see [Contract 0.7: tempo and meter maps](#contract-07-tempo-and-meter-maps) for the migration. **Contract 0.8 adds variants to three public enums** (`Operation`, `AnyRequest` and `Answer`, which breaks an exhaustive `match` on them) and makes `SUPPORTED_VERSIONS` an eight-element array: see [Contract 0.8: pulse trains](#contract-08-pulse-trains) for the migration.

## Quickstart (Rust)

**Toolchain.** You need Rust 1.93 or later: the crates use edition 2024 and declare `rust-version = "1.93"`. They are verified with Rust 1.93.1. `rustc -V` shows the version you have.

The library is two crates of this repository: `timetravel-engine` answers a request, and `timetravel-contract` names the result and the error types, which the engine does not re-export. You need both. Neither is published to crates.io.

**1. Add the dependencies.** Create a project with `cargo new grid-demo` and change into its folder with `cd grid-demo`; steps 2 and 3 run there. Paste the lines below under the `[dependencies]` heading your `Cargo.toml` already has, the one `cargo new` writes. They have no heading of their own, because a second `[dependencies]` heading is a TOML error and Cargo refuses to read the file. Today the crates come from a local checkout of TimeTravel, by path:

```toml
# PLACEHOLDER: replace /path/to/TimeTravel with the folder of your TimeTravel checkout.
timetravel-engine = { path = "/path/to/TimeTravel/crates/timetravel-engine" }
timetravel-contract = { path = "/path/to/TimeTravel/crates/timetravel-contract" }
```

Fetching the crates from the private GitHub repository instead is **pending**: see [Getting the crates from the private repository](#getting-the-crates-from-the-private-repository).

**2. Replace the contents of `src/main.rs`** (`cargo new` wrote a hello-world program there) with the program below. It builds a typed request, calls the engine, reads the range and the first 1/6 and 1/5 ticks, and handles a structured error:

<!-- quickstart-source: examples/rust-quickstart/src/main.rs -->
```rust
//! The TimeTravel quickstart: one typed request through the Rust library.
//!
//! It asks for one bar of 4/4 at 120 quarter-note BPM and 48 kHz with every
//! beat split into fifths and sixths, prints the frame range and the first 1/6
//! and 1/5 ticks, then sends the tempo `abc` and prints the structured error.
//! It exits with a failure status if a value differs from the documented one.

use std::process::ExitCode;

use timetravel_contract::{ErrorCode, GridResult, Position};
use timetravel_engine::api::{TypedGridRequest, TypedMeter, TypedTempo, answer_typed};
use timetravel_engine::generator::FrameRounding;
use timetravel_engine::timeline::CountedNote;

/// One bar of 4/4 (four one-beat groups) at `tempo` quarter-note BPM and
/// 48 kHz, from bar 1, with divisions 5 and 6. Every field must be given: the
/// request type has no default.
fn one_bar(tempo: &str) -> TypedGridRequest {
    TypedGridRequest {
        version: "0.1".to_owned(),
        tempo: TypedTempo {
            value: tempo.to_owned(),
            note: CountedNote::Quarter,
            dotted: false,
        },
        meter: TypedMeter {
            numerator: 4,
            denominator: 4,
        },
        beat_grouping: vec![1, 1, 1, 1],
        sample_rate: 48_000,
        changes: Vec::new(),
        start_bar: 1,
        bar_count: 1,
        divisions: vec![5, 6],
        frame_rounding: FrameRounding::Off,
    }
}

/// The first tick that `division` reaches after the start of a beat span.
/// Positions come in ascending order, and a span starts at the fraction 0/1.
fn first_tick(result: &GridResult, division: u64) -> Option<&Position> {
    result.positions.iter().find(|position| {
        position.divisions.contains(&division) && position.coordinate.fraction.numerator != "0"
    })
}

/// Reports a value that differs from the documented one on standard error.
fn check(what: &str, value: &str, documented: &str) -> bool {
    if value == documented {
        return true;
    }
    eprintln!("MISMATCH {what}: {value}, documented {documented}");
    false
}

fn main() -> ExitCode {
    let mut all_match = true;

    // A valid request: one result holding the range, the ruler and every tick.
    match answer_typed(&one_bar("120")) {
        Ok(result) => {
            let range = &result.range;
            println!(
                "range: frames {} to {} (end exclusive), {} frames",
                range.first_frame, range.end_frame_exclusive, range.frame_count
            );
            all_match &= check("first frame", &range.first_frame, "0");
            all_match &= check("end frame", &range.end_frame_exclusive, "96000");
            all_match &= check("frame count", &range.frame_count, "96000");
            for (division, documented_frame) in [(6, "4000"), (5, "4800")] {
                let Some(tick) = first_tick(&result, division) else {
                    eprintln!("MISMATCH: no tick of division {division}");
                    all_match = false;
                    continue;
                };
                let (time, seconds) = (&tick.time, &tick.elapsed_seconds);
                println!(
                    "first 1/{division} tick: frame {} + {}/{}, {}/{} s, divisions {:?}",
                    time.frame,
                    time.remainder.numerator,
                    time.remainder.denominator,
                    seconds.numerator,
                    seconds.denominator,
                    tick.divisions
                );
                all_match &= check("tick frame", &time.frame, documented_frame);
            }
        }
        Err(error) => {
            eprintln!("MISMATCH: refused with {}", error.code.as_str());
            all_match = false;
        }
    }

    // An invalid tempo: one structured error, a value to match on.
    match answer_typed(&one_bar("abc")) {
        Ok(_) => {
            eprintln!("MISMATCH: the tempo abc was accepted");
            all_match = false;
        }
        Err(error) => match error.code {
            ErrorCode::InvalidField => {
                let field = error.field.as_deref().unwrap_or("none");
                let rule = error.rule.as_deref().unwrap_or("none");
                println!(
                    "tempo abc refused: {}, field {field}, rule {rule}",
                    error.code.as_str()
                );
                println!("message: {}", error.message);
                all_match &= check("error field", field, "tempo.value");
                all_match &= check("error rule", rule, "tempo-text");
            }
            other => {
                eprintln!("MISMATCH: the tempo abc gave {}", other.as_str());
                all_match = false;
            }
        },
    }

    if all_match {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
```

**3. Run it** with `cargo run`. The first build downloads `serde`, `serde_json` and `num-bigint` from crates.io. It prints:

<!-- quickstart-output -->
```text
range: frames 0 to 96000 (end exclusive), 96000 frames
first 1/6 tick: frame 4000 + 0/1, 1/12 s, divisions [6]
first 1/5 tick: frame 4800 + 0/1, 1/10 s, divisions [5]
tempo abc refused: invalid-field, field tempo.value, rule tempo-text
message: Tempo must be written as digits with an optional decimal point and digits, such as 120 or 133.3.
```

and exits 0. If a value ever differs from the one documented here, it prints a `MISMATCH` line on standard error and exits with a failure status, so the program doubles as a check. It is kept in this repository as a project of its own, [`examples/rust-quickstart/`](../examples/rust-quickstart/), which builds offline from the repository root with the dependency versions TimeTravel is tested with. It is a manually run check: neither `scripts/check.sh` nor any CI job builds it. Run it after any change to the engine or the contract crates (`crates/timetravel-engine/`, `crates/timetravel-contract/`):

```bash
cargo run --manifest-path examples/rust-quickstart/Cargo.toml --locked --offline
```

The links in these guides, the copy of the program above and the schema files' agreement with the fixtures were checked once, when these guides were written, by a one-off check that is not kept.

What the output says: the bar covers frames 0 up to, not including, 96,000. The first tick of the 1/6 division after the downbeat is exactly on frame 4,000 (remainder 0/1), 1/12 of a second in; the first 1/5 tick is on frame 4,800, 1/10 of a second in. A tempo of `abc` is not a number, so the engine answers with one structured error instead of a result.

## Getting the crates from the private repository

TimeTravel has a private GitHub repository, <https://github.com/ashuangiras/TimeTravel> (visibility `PRIVATE`, verified with `gh repo view` on 2026-12-04). It is **empty**: nothing has been pushed to it yet, and no tag or release exists. Until a commit is there, the [path dependency of the quickstart](#quickstart-rust) is the way to use the crates; it works today.

Once a commit has been pushed, a project can pin both crates to it with a Git dependency. As in step 1 of the quickstart, paste the lines below under the `[dependencies]` heading your `Cargo.toml` already has, the one `cargo new` writes. They take the place of the two path lines: list each crate once, by path or by Git, not both.

```toml
# PENDING: no commit has been pushed to the repository yet. Replace the
# placeholder only with a full commit SHA that has been pushed and is
# reachable there; no tag or release exists. Both crates take the same rev.
timetravel-engine = { git = "https://github.com/ashuangiras/TimeTravel", rev = "<full commit SHA>" }
timetravel-contract = { git = "https://github.com/ashuangiras/TimeTravel", rev = "<full commit SHA>" }
```

**PENDING: no commit has been pushed to the repository yet; replace the placeholder only with a revision that has been pushed and is reachable there; no tag or release exists.** No build against the repository has been tried.

Pin both crates to the same revision: the engine returns the contract crate's types, and two revisions would give two copies of those types that do not fit together.

The repository is private, so everyone, and every machine, that builds a project with this dependency needs GitHub read access to it, and their Git or Cargo setup must supply the credentials: Cargo does not ask for a password. The Cargo Book's page on [Git authentication](https://doc.rust-lang.org/cargo/appendix/git-authentication.html) (checked on 2026-12-04) describes the ways to do that: HTTPS through a Git credential helper; SSH through `ssh-agent`, with the full URL form `ssh://git@github.com/ashuangiras/TimeTravel.git`, because Cargo does not accept the short `git@github.com:` form; or letting Cargo run the `git` program itself, with the `net.git-fetch-with-cli` setting (`CARGO_NET_GIT_FETCH_WITH_CLI=true`).

The crates are not on crates.io (`publish = false`).

## Concepts in plain words

- **Origin.** Bar 1, beat 1: time 0, frame 0. Every position is measured from it. From contract 0.6 a position may lie before it: bar 0 is the bar before bar 1, and a time before the origin has a negative frame.
- **Change and segment (from 0.7).** A change is a complete tempo, meter and beat-grouping definition that takes effect at the start of a bar of 2 or more (`changes` in a request, `TypedChange` in Rust). The request's own tempo, meter and beat grouping are the first **segment**; each change starts the next one. A bar, a note and a beat span are as long as the segment they fall in says, and the join between two segments is the exact start of a bar (it can fall between frames).
- **Frame.** A sample frame: one time step of the audio across all its channels (one sample per channel at the same instant), so a sample rate of 48 kHz is 48,000 frames a second whatever the number of channels. Frames are numbered from the origin (negative before it, from 0.6).
- **Beat span.** One part of a bar, as the meter's beat grouping divides it. 4/4 grouped 1+1+1+1 has four spans of one quarter note each; 6/8 grouped 3+3 has two spans of three eighth notes.
- **Division.** A whole number that splits every beat span into that many equal parts: division 5 gives fifths of each beat, division 6 sixths.
- **Tick (position).** A point where a division's part begins. A point that several divisions reach is one position that lists all of them: the start of each beat is reached by both 5 and 6.
- **Exact fraction.** A numerator and a denominator, written as decimal text and kept in lowest terms. TimeTravel never turns a time into a floating-point number: 1/12 of a second stays 1/12.
- **Remainder.** The part of a frame after a whole frame. A tick at frame 3,428 with remainder 4/7 lies four sevenths of the way from frame 3,428 to frame 3,429; it is reported with both frames, never rounded away.
- **Half-open range.** The frames of a range run from its first frame up to, but not including, its end frame. Two adjacent ranges therefore meet with no gap and no overlap, even when a bar line falls between two frames.
- **Nearest frame.** An optional extra (`frameRounding: "nearest"`): the whole frame closest to each position, an exact half going to the later frame. It never replaces the exact position.
- **Unavailable span.** A division too fine for a beat span, because its step would be shorter than one frame. It is reported, never dropped silently.
- **Coordinate (from 0.2).** A musical address: a bar, a beat span within the bar and a fraction of that span, such as bar 1, span 1, 1/7. It is how a grid position is named, and `resolve` and `reexpress` take coordinates as input.
- **Resolve and re-express (from 0.2).** To resolve a coordinate is to find its exact time. To re-express a point is to give the same instant as a frame position at another sample rate: the instant is the same, and only the frame it is on changes with the rate.
- **Locate (from 0.3).** The inverse of resolve: to locate a time is to find its coordinate. A time exactly on a beat-span boundary belongs to the later span, with fraction 0.
- **Quantize and residual (from 0.3).** To quantize a time is to find the nearest tick of the divisions you name. A tie between two ticks goes to the later one. The residual is how far the time is from that tick, in frames: the time minus the tick, so positive when the time is late and negative when it is early.
- **Offset (from 0.3).** To move a coordinate by a signed duration in frames, seconds, whole notes, bars or beat spans, and read where it lands. A span is one unit whatever its length. At 0.3 to 0.5 a landing before the start of bar 1 is an error, never clamped to the start; from 0.6 it is answered (bar 0 and below), and a landing more than 1,000 bars before bar 1 is the error.
- **Window (from 0.4).** The ticks inside a half-open range of whole frames, `[firstFrame, endFrameExclusive)`. A tick is in the window by its exact time, never by a rounded frame, so adjacent windows tile: every tick is in exactly one of them, even a tick that falls between two frames on the shared bound. The bounds are whole frames, so a window is a sample bin or a run of sample bins.
- **Assignment (from 0.4).** How a tick is put into a window: by its exact time (`time`, the default: the tick whose floor frame lies in the window) or by the frame it is nearest to (`nearest-frame`: the tick whose nearest frame lies in the window, that is, the bin of the sample it would be rendered on).
- **Count (from 0.4).** How many distinct ticks a window holds, computed without building them, so it answers for ranges too large to build.
- **Cycle, cycle index and phase (from 0.4).** A cycle is a repeating length (a bar, three beats, 60,000 frames) counted from an anchor. The cycle index says which repeat an instant is in (negative before the anchor) and the phase, an exact fraction from 0 up to but never 1, says how far through it the instant is. A boundary belongs to the later cycle, with phase 0.
- **Unphase (from 0.4).** The inverse of phase: from a cycle index and a phase to the exact instant.
- **Coincidence and period (from 0.4).** Cycles that start at the same anchor meet again at the anchor plus whole multiples of their period, the shortest length that is a whole number of every cycle.

## The Rust API

The API is documented in rustdoc, with examples that are compiled and run as tests. In your project, `cargo doc --open` shows it with your dependencies.

### Which entry to use

All three entries are in `timetravel_engine::api`, and each returns `Result<GridResult, ContractError>`. They are the **grid** entries and are unchanged in contracts 0.2, 0.3 and 0.4: they answer a grid request, and `answer_encoded` refuses an encoded request that names any other operation (`resolve`, `reexpress`, `locate`, `offset`, `window`, `count`, `phase`, `unphase`, `coincidence`, `pulses` or `pulse-count`) with `invalid-field`, rule `allowed-value`, on `operation`. For the other operations, and for a JSON request whose operation you do not know in advance, use the entries of [Operations in contract 0.2](#operations-in-contract-02), [Operations in contract 0.3](#operations-in-contract-03) and [Operations in contract 0.4](#operations-in-contract-04), and [Contract 0.8: pulse trains](#contract-08-pulse-trains) for `pulses` and `pulse-count`. They share the semantic validation: the version, each field's value in the fixed order, the derived values and the result size, so the same request gets the same answer from each. The JSON path also runs the decoder's input checks, which a typed request cannot fail: size, an empty input, UTF-8, JSON syntax and nesting, repeated keys, the root object, unknown and missing fields, JSON types, and integer spelling.

| Entry | Takes | Use it when |
|-------|-------|-------------|
| `answer_typed(&TypedGridRequest)` | A request built in Rust | You build requests in code. This is the main path. |
| `answer_encoded(&[u8])` | The bytes of one JSON request | You hold the JSON text, as the command line tool and the bridge do. |
| `answer(&GridRequest)` | A request read by `timetravel_contract::decode_request` | You decoded the JSON yourself, for example to look at it first. |

On the JSON path the encoded-request limits apply, as in the tool and the bridge: at most 1,048,576 bytes and 64 levels of nesting ([X1 in the wire reference](wire-reference.md#x1-the-encoded-request-limits-apply-to-the-librarys-encoded-path-too)). A typed request has no encoded form and is not subject to them.

### The typed request

`TypedGridRequest` has no `Default`: every field is given. Whole numbers are `u64` (the start bar, which can be negative from 0.6, is an `i64`), and a value above a limit is refused with `limit-exceeded`, never wrapped.

| Field | Type | Allowed |
|-------|------|---------|
| `version` | `String` | `"0.1"`, `"0.2"`, `"0.3"`, `"0.4"`, `"0.5"`, `"0.6"`, `"0.7"` or `"0.8"` (a 0.2 to 0.8 grid request is answered with the same `"version"`, otherwise the same) |
| `tempo.value` | `String` | Counted notes a minute as exact decimal text, such as `"120"` or `"133.3"`: at most 6 digits before and 6 after the point, not zero |
| `tempo.note` | `CountedNote` (`timetravel_engine::timeline`) | `Whole`, `Half`, `Quarter`, `Eighth`, `Sixteenth`, `ThirtySecond` |
| `tempo.dotted` | `bool` | Whether the counted note is dotted (on the wire, absent means `false`) |
| `meter.numerator` | `u64` | 1 to 32 |
| `meter.denominator` | `u64` | 1, 2, 4, 8, 16 or 32 |
| `beat_grouping` | `Vec<u64>` | The beat spans of a bar in notes of the denominator, each 1 or more, adding up to the numerator |
| `sample_rate` | `u64` | 1 to 1,000,000 frames a second |
| `changes` | `Vec<TypedChange>` | **From 0.7.** At most 256 changes in strictly ascending bars, each from bar 2; empty for no changes (the same request at every version). A non-empty list in a request that names 0.1 to 0.6 gets the decoder's `unknown-field` error at `changes`. See [Contract 0.7: tempo and meter maps](#contract-07-tempo-and-meter-maps) |
| `start_bar` | `i64` | 1 to 1,000,000; **from 0.6** −999 to 1,000,000 (0 and below are the bars before bar 1; below −999 is `pre-roll-bars`). A value of 0 or less in a request that names 0.1 to 0.5 gets `positive-whole-number`, as the JSON request does |
| `bar_count` | `u64` | 1 to 10,000 |
| `divisions` | `Vec<u64>` | At most 64 entries, each 1 to 1,000,000; repeats are removed; empty is valid |
| `frame_rounding` | `FrameRounding` (`timetravel_engine::generator`) | `Off` (on the wire, the field left out) or `Nearest` |

The full rules, with every error each field can give, are in the [wire reference](wire-reference.md#the-request).

### Reading a result

A `GridResult` (`timetravel_contract`) holds `range`, `bars` (the ruler), `positions` (every tick, in ascending order) and `unavailable_spans`. Frame addresses and frame counts are `String`s in canonical decimal form, every fraction is a `Fraction` with string `numerator` and `denominator` in lowest terms, and bar numbers are `i64` (from 0.6 a bar may be 0 or negative; the frame strings may start with `-`), while span and division numbers are `u64`. No value is above 2^127 − 1 in magnitude, so each string fits an `i128` (`str::parse::<i128>`; before 0.6, and for a frame count, also a `u128`) when you need arithmetic; keep the fraction, not a float, when you need exactness. The meaning of every field is in the [wire reference](wire-reference.md#the-result).

### Handling an error

The error is one `ContractError` (`timetravel_contract`): the first problem found, never a partial result. It is a plain value to match on. It implements neither `Display` nor `std::error::Error`, so map it into your own error type rather than using `?` into `Box<dyn Error>`. Its fields are read directly: `error.code` (an `ErrorCode`, with `as_str()` for the wire word), `error.field`, `error.rule`, `error.limit`, `error.message` (plain language, to show to a person) and, where present, `error.suggestion`. Match on the code and the rule, never on the message. `timetravel_contract::encode_error` writes it as the same JSON document the command line tool and the bridge produce.

## Worked example: one bar on three interfaces

The verified case: one bar of 4/4 grouped 1+1+1+1 at 120 quarter-note BPM and 48 kHz, from bar 1, with divisions 5 and 6. Its request and complete expected result are in [`fixtures/grid/one-bar-divisions-5-6.json`](../fixtures/grid/one-bar-divisions-5-6.json); the repository's tests run that file through all three interfaces and require identical documents. The request as JSON:

```json
{"version":"0.1","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":1,"divisions":[5,6]}
```

| Interface | How to ask | What comes back |
|-----------|------------|-----------------|
| Rust library | `answer_typed` with the quickstart's request, or `answer_encoded` with the JSON bytes | A `GridResult`: `range.first_frame` `"0"`, `range.end_frame_exclusive` `"96000"`, `range.frame_count` `"96000"`; 40 positions; `positions[1]` is the first 1/6 tick, frame `"4000"`, and `positions[2]` the first 1/5 tick, frame `"4800"` |
| Command line tool | The JSON on standard input: `timetravel < request.json` | One line on standard output, exit status 0, beginning `{"kind":"grid-result","version":"0.1","range":{"startBar":1,"barCount":1,"firstFrame":"0","endFrameExclusive":"96000","frameCount":"96000"}` |
| WebAssembly bridge | The JSON as a string: `handleRequest(text)` | The same document as the command line tool, without the newline |

The first three positions, as every interface writes them: the shared downbeat, then the first 1/6 tick and the first 1/5 tick, 800 frames apart:

```json
[
  {"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"0","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"0","denominator":"1"},"frames":["0"],"divisions":[5,6]},
  {"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"1","denominator":"6"}},"time":{"frame":"4000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"1","denominator":"12"},"frames":["4000"],"divisions":[6]},
  {"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"1","denominator":"5"}},"time":{"frame":"4800","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"1","denominator":"10"},"frames":["4800"],"divisions":[5]}
]
```

How to run it on each interface: the Rust program is the [quickstart](#quickstart-rust); the command line run is under [The command line tool](wire-reference.md#the-command-line-tool) and the browser and Node calls under [The WebAssembly bridge](wire-reference.md#the-webassembly-bridge) in the wire reference.

### A position between two frames

Division 7 with `frameRounding: "nearest"`, the same bar otherwise ([`fixtures/grid/one-seventh-of-a-beat-and-nearest.json`](../fixtures/grid/one-seventh-of-a-beat-and-nearest.json)):

```json
{"version":"0.1","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":1,"divisions":[7],"frameRounding":"nearest"}
```

One seventh of a beat is 24,000/7 frames: frame 3,428 plus 4/7 of a frame. The position lists both neighbouring frames, and the nearest one, 3,429:

```json
{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"1","denominator":"7"}},"time":{"frame":"3428","remainder":{"numerator":"4","denominator":"7"}},"elapsedSeconds":{"numerator":"1","denominator":"14"},"frames":["3428","3429"],"nearestFrame":"3429","divisions":[7]}
```

In Rust it is `positions[1]`, with `FrameRounding::Nearest`; the rustdoc of `FrameRounding` runs this example.

### A structured error

The same one-bar request with the tempo `abc` ([`fixtures/raw/invalid-tempo-text-abc.json`](../fixtures/raw/invalid-tempo-text-abc.json)) is refused the same way everywhere. In Rust it is a `ContractError` with the code `ErrorCode::InvalidField`, the field `tempo.value` and the rule `tempo-text`, as the quickstart prints. The command line tool writes this line on standard error and exits with status 2, and the bridge returns the same text:

```json
{"kind":"error","version":"0.1","code":"invalid-field","field":"tempo.value","rule":"tempo-text","message":"Tempo must be written as digits with an optional decimal point and digits, such as 120 or 133.3."}
```

## Operations in contract 0.2

Contract 0.2 adds two operations beside the grid. The grid is untouched: a 0.1 request is a grid request and is answered as it always was, and a 0.2 request that leaves out `operation` (or names `"grid"`) is a grid request too.

- **`resolve`**: where do these musical coordinates (bar, beat span, fraction of the span) fall? The answer is, for each coordinate in the order you sent them, a grid position: the exact time, the exact elapsed seconds, the frames around it, and which of the divisions you named reach it.
- **`reexpress`**: given points (coordinates, or frame positions at the request's `sampleRate`), which frames are they at these other sample rates? The answer is, for each point, its exact elapsed seconds and its time at each target rate, in the order you gave the rates.

Both are all or nothing, exact (a result is never rounded to fit, only a reduced output beyond 2^127 − 1 is refused, and then with `field` naming the point), and limited to 10,000 points (and eight target rates). The rules, limits and every error are in the [wire reference](wire-reference.md#operations-from-02).

### The entries

All of them are in `timetravel_engine::api`. The types `Answer`, `ResolveResult`, `ReexpressResult`, `AnyRequest` and the decoded requests are in `timetravel_contract`.

| Entry | Takes | Returns | Use it when |
|-------|-------|---------|-------------|
| `answer_any_encoded(&[u8])` | The bytes of one JSON request of any operation, 0.1, 0.2, 0.3 or 0.4 | `Result<Answer, ContractError>` | You hold JSON text. This is the entry the command line tool and the bridge call. |
| `answer_resolve_typed(&TypedResolveRequest)` | A `resolve` request built in Rust | `Result<ResolveResult, ContractError>` | You build `resolve` requests in code. |
| `answer_reexpress_typed(&TypedReexpressRequest)` | A `reexpress` request built in Rust | `Result<ReexpressResult, ContractError>` | You build `reexpress` requests in code. |
| `answer_any(&AnyRequest)` | A request read by `timetravel_contract::decode_any_request` | `Result<Answer, ContractError>` | You decoded the JSON yourself, for example to look at its operation first. |
| `answer_resolve(&ResolveRequest)`, `answer_reexpress(&ReexpressRequest)` | A decoded request of that operation | The matching result | You hold the decoded request of a known operation. |

`Answer` is the result of any operation, told apart as `kind` is on the wire. It is shown here as of 0.3; the two variants marked "from 0.3" do not exist in a 0.2 build, and **a `match` on `Answer` that names every variant stops compiling when they are added** (see [Operations in contract 0.3](#operations-in-contract-03)):

```rust
pub enum Answer {
    Grid(GridResult),          // "grid-result"
    Resolve(ResolveResult),    // "resolve-result"
    Reexpress(ReexpressResult),// "reexpress-result"
    Locate(LocateResult),      // "locate-result", from 0.3
    Offset(OffsetResult),      // "offset-result", from 0.3
}
```

`timetravel_contract::encode_answer(&Answer) -> String` writes the compact document the command line tool and the bridge produce (for `Answer::Grid` it is exactly what `encode_result` writes), `encode_answer_outcome(&Result<Answer, ContractError>)` writes the result or the error, and `decode_answer(&str)` reads either back. The validation is the same shared order as for the grid: the version, the timeline fields in their fixed order, then the operation's own fields, then the derived values. A request is judged by the decoder first on the JSON path (`decode_any_request`), exactly as the wire reference's [check order](wire-reference.md#how-a-request-is-checked) says.

### The typed requests

`TypedResolveRequest` and `TypedReexpressRequest` have no `Default`: every field is given. They carry the timeline fields of `TypedGridRequest` (`version`, `tempo`, `meter`, `beat_grouping`, `sample_rate`, with the same types and rules) and:

| Field | Type | Allowed |
|-------|------|---------|
| `version` (both) | `String` | `"0.2"` or `"0.3"`. The operations do not exist in 0.1: `"0.1"` is refused with `invalid-field`, rule `unknown-field`, on `operation`, the answer a 0.1 JSON request that names an operation gets. |
| `points` (resolve) | `Vec<TypedCoordinate>` | At most 10,000, in the order wanted; empty is valid |
| `points` (reexpress) | `Vec<TypedPoint>` | At most 10,000; `TypedPoint::Coordinate(TypedCoordinate)` or `TypedPoint::Frame { frame: i128, remainder: Option<TypedFraction> }`, a frame at `sample_rate` (`None` is `0/1`; the frame may be negative from 0.6 only). No bar is named for a frame, so none is checked |
| `divisions` (resolve) | `Vec<u64>` | As for the grid; they decide each point's `divisions` and the `unavailable_spans` |
| `sample_rates` (reexpress) | `Vec<u64>` | 1 to 8 entries, each 1 to 1,000,000; the answer keeps their order and repeats |
| `frame_rounding` (both) | `FrameRounding` | `Off`, or `Nearest` to add the nearest whole frame |

`TypedCoordinate { bar: i64, span: u64, fraction: TypedFraction }` takes a `bar` of 1 to 1,010,000 (from 0.6 −999 to 1,010,000: 0 and below are the bars before bar 1) and a `span` of 1 to the number of `beat_grouping` entries; `TypedFraction { numerator: u128, denominator: u128 }` is any fraction at least 0 and below 1, in any terms (`2/14` is read as `1/7`). The parts are `u128`, so a value above 2^127 − 1 can be written and is refused at its own field path (`points[0].fraction.denominator`), never wrapped.

### Reading the results

- `ResolveResult { version, points, unavailable_spans }`: `points[i]` is a grid `Position` (the same type as in a `GridResult`) answering your `points[i]`. Its `coordinate` is yours, reduced; `divisions` is always there, `[]` when you named none; `nearest_frame` is there only with `FrameRounding::Nearest`. `unavailable_spans` is what a grid request with the same timeline and divisions returns.
- `ReexpressResult { version, points }`: `points[i]` is a `ReexpressedPoint { elapsed_seconds: Fraction, at_rates: Vec<RateEntry> }`, and `at_rates[j]` is a `RateEntry { sample_rate: u64, time: FramePosition, frames: Vec<String>, nearest_frame: Option<String> }` answering your `sample_rates[j]`.

Frames and fraction parts are canonical decimal `String`s, as in the grid result.

### Worked example: `resolve` on three interfaces

One seventh of the first beat at 120 quarter-note BPM and 48 kHz, with division 7 and nearest rounding: the grid's own position, 24,000/7 frames in, which is frame 3,428 plus 4/7. The request and the complete expected result are in [`fixtures/resolve/resolve-one-seventh-matches-grid.json`](../fixtures/resolve/resolve-one-seventh-matches-grid.json); the repository's tests run that file through all three interfaces and require identical documents. The request as JSON:

```json
{"version":"0.2","operation":"resolve","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"points":[{"bar":1,"span":1,"fraction":{"numerator":"1","denominator":"7"}}],"divisions":[7],"frameRounding":"nearest"}
```

The result, as every interface writes it:

```json
{"kind":"resolve-result","version":"0.2","points":[{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"1","denominator":"7"}},"time":{"frame":"3428","remainder":{"numerator":"4","denominator":"7"}},"elapsedSeconds":{"numerator":"1","denominator":"14"},"frames":["3428","3429"],"nearestFrame":"3429","divisions":[7]}],"unavailableSpans":[]}
```

**Rust library**, typed and from JSON bytes (the typed form is the rustdoc example of `answer_resolve_typed`, which is compiled and run as a test):

```rust
use timetravel_contract::{Answer, encode_answer};
use timetravel_engine::api::{
    TypedCoordinate, TypedFraction, TypedMeter, TypedResolveRequest, TypedTempo,
    answer_any_encoded, answer_resolve_typed,
};
use timetravel_engine::generator::FrameRounding;
use timetravel_engine::timeline::CountedNote;

fn main() {
    let request = TypedResolveRequest {
        version: "0.2".to_owned(),
        tempo: TypedTempo {
            value: "120".to_owned(),
            note: CountedNote::Quarter,
            dotted: false,
        },
        meter: TypedMeter {
            numerator: 4,
            denominator: 4,
        },
        beat_grouping: vec![1, 1, 1, 1],
        sample_rate: 48_000,
        changes: Vec::new(),
        points: vec![TypedCoordinate {
            bar: 1,
            span: 1,
            fraction: TypedFraction {
                numerator: 1,
                denominator: 7,
            },
        }],
        divisions: vec![7],
        frame_rounding: FrameRounding::Nearest,
    };
    let result = answer_resolve_typed(&request).expect("the request is valid");
    let point = &result.points[0];
    assert_eq!(point.time.frame, "3428");
    assert_eq!(point.time.remainder.numerator, "4");
    assert_eq!(point.time.remainder.denominator, "7");
    assert_eq!(point.frames, ["3428", "3429"]);
    assert_eq!(point.nearest_frame.as_deref(), Some("3429"));
    assert_eq!(point.divisions, [7]);

    // The same request as JSON bytes goes through the dispatcher that the
    // command line tool and the bridge call, and gives the same result.
    let json = br#"{"version":"0.2","operation":"resolve","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"points":[{"bar":1,"span":1,"fraction":{"numerator":"1","denominator":"7"}}],"divisions":[7],"frameRounding":"nearest"}"#;
    let Ok(Answer::Resolve(from_json)) = answer_any_encoded(json) else {
        panic!("the request is valid");
    };
    assert_eq!(from_json, result);
    println!("{}", encode_answer(&Answer::Resolve(result)));
}
```

**Command line tool**: the JSON on standard input, one line on standard output, exit status 0:

```bash
printf '%s' '{"version":"0.2","operation":"resolve","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"points":[{"bar":1,"span":1,"fraction":{"numerator":"1","denominator":"7"}}],"divisions":[7],"frameRounding":"nearest"}' | target/release/timetravel
```

**WebAssembly bridge**: the JSON as a string; the document comes back without the newline (build and load the module as in [The WebAssembly bridge](wire-reference.md#the-webassembly-bridge)):

```js
const request = {
  version: "0.2", operation: "resolve",
  tempo: { value: "120", note: "quarter" }, meter: { numerator: 4, denominator: 4 },
  beatGrouping: [1, 1, 1, 1], sampleRate: 48000,
  points: [{ bar: 1, span: 1, fraction: { numerator: "1", denominator: "7" } }],
  divisions: [7], frameRounding: "nearest",
};
const outcome = JSON.parse(bridge.handleRequest(JSON.stringify(request)));
// outcome.kind === "resolve-result"; outcome.points[0].time.frame === "3428"
```

| Interface | What comes back |
|-----------|-----------------|
| Rust library | `Answer::Resolve`: `points[0].time.frame` `"3428"`, remainder `4/7`, `frames` `["3428", "3429"]`, `nearest_frame` `Some("3429")`, `divisions` `[7]` |
| Command line tool | The result line above, ended by a newline |
| WebAssembly bridge | The same text without the newline; `JSON.parse` reads it |

### Worked example: `reexpress` on three interfaces

The same instant (one seventh of the first beat) at 44.1, 48 and 96 kHz. At 48 kHz, the request's own rate, it comes back exactly as in the `resolve` example. The request and result are in [`fixtures/reexpress/reexpress-one-seventh-at-three-rates.json`](../fixtures/reexpress/reexpress-one-seventh-at-three-rates.json):

```json
{"version":"0.2","operation":"reexpress","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"points":[{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"1","denominator":"7"}}}],"sampleRates":[44100,48000,96000]}
```

```json
{"kind":"reexpress-result","version":"0.2","points":[{"elapsedSeconds":{"numerator":"1","denominator":"14"},"atRates":[{"sampleRate":44100,"time":{"frame":"3150","remainder":{"numerator":"0","denominator":"1"}},"frames":["3150"]},{"sampleRate":48000,"time":{"frame":"3428","remainder":{"numerator":"4","denominator":"7"}},"frames":["3428","3429"]},{"sampleRate":96000,"time":{"frame":"6857","remainder":{"numerator":"1","denominator":"7"}},"frames":["6857","6858"]}]}]}
```

At 44.1 kHz the instant is exactly on frame 3,150; at 96 kHz it is frame 6,857 plus 1/7, between frames 6,857 and 6,858.

**Rust library:**

```rust
use timetravel_engine::api::{
    TypedCoordinate, TypedFraction, TypedMeter, TypedPoint, TypedReexpressRequest, TypedTempo,
    answer_reexpress_typed,
};
use timetravel_engine::generator::FrameRounding;
use timetravel_engine::timeline::CountedNote;

fn main() {
    let request = TypedReexpressRequest {
        version: "0.2".to_owned(),
        tempo: TypedTempo {
            value: "120".to_owned(),
            note: CountedNote::Quarter,
            dotted: false,
        },
        meter: TypedMeter {
            numerator: 4,
            denominator: 4,
        },
        beat_grouping: vec![1, 1, 1, 1],
        sample_rate: 48_000,
        changes: Vec::new(),
        points: vec![TypedPoint::Coordinate(TypedCoordinate {
            bar: 1,
            span: 1,
            fraction: TypedFraction {
                numerator: 1,
                denominator: 7,
            },
        })],
        sample_rates: vec![44_100, 48_000, 96_000],
        frame_rounding: FrameRounding::Off,
    };
    let result = answer_reexpress_typed(&request).expect("the request is valid");
    let point = &result.points[0];
    assert_eq!(point.elapsed_seconds.numerator, "1");
    assert_eq!(point.elapsed_seconds.denominator, "14");
    for entry in &point.at_rates {
        println!(
            "{} Hz: frame {} + {}/{}, frames {:?}",
            entry.sample_rate,
            entry.time.frame,
            entry.time.remainder.numerator,
            entry.time.remainder.denominator,
            entry.frames
        );
    }
}
```

It prints:

```text
44100 Hz: frame 3150 + 0/1, frames ["3150"]
48000 Hz: frame 3428 + 4/7, frames ["3428", "3429"]
96000 Hz: frame 6857 + 1/7, frames ["6857", "6858"]
```

**Command line tool:**

```bash
printf '%s' '{"version":"0.2","operation":"reexpress","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"points":[{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"1","denominator":"7"}}}],"sampleRates":[44100,48000,96000]}' | target/release/timetravel
```

**WebAssembly bridge:**

```js
const request = {
  version: "0.2", operation: "reexpress",
  tempo: { value: "120", note: "quarter" }, meter: { numerator: 4, denominator: 4 },
  beatGrouping: [1, 1, 1, 1], sampleRate: 48000,
  points: [{ coordinate: { bar: 1, span: 1, fraction: { numerator: "1", denominator: "7" } } }],
  sampleRates: [44100, 48000, 96000],
};
const outcome = JSON.parse(bridge.handleRequest(JSON.stringify(request)));
// outcome.kind === "reexpress-result"; outcome.points[0].atRates.length === 3
```

How these were checked: the Rust programs above, built as a project of their own against the repository's two crates, and their output compared with the fixtures' recorded documents; the two requests sent as shown through the real command line program (debug build) and through the compiled WebAssembly bridge in Node, and each answer equal to the fixture's recorded result. The `printf` lines use `target/release/timetravel` as the wire reference does; the build checked was the debug one. The browser form of the bridge call is the one in the wire reference and was not run again.

### A structured error in 0.2

An error found after the version was identified carries that version. A request with `"operation":"locate"` ([`fixtures/raw/operation-not-in-0-2.json`](../fixtures/raw/operation-not-in-0-2.json)) gets, from every interface, an `invalid-field` error with the field `operation` and the rule `allowed-value` (command line exit status 2):

```json
{"kind":"error","version":"0.2","code":"invalid-field","field":"operation","rule":"allowed-value","message":"Operation must be one of grid, resolve or reexpress."}
```

## Operations in contract 0.3

Contract 0.3 adds two operations. The grid, `resolve` and `reexpress` are untouched: a 0.3 request that names one of them is the 0.2 request with the version `"0.3"`, and its answer is the 0.2 document with `"version":"0.3"`.

- **`locate`**: which musical coordinate is each of these times at? A time is a frame position (`frame` and an optional `remainder`) or an amount of `seconds`. The answer is, for each time in the order you sent them, a grid position (its coordinate, exact time, exact elapsed seconds, frames and divisions). When you also name `divisions`, each answer carries `nearestTick`, the nearest tick of those divisions, and `residual`, the time minus the tick's time in frames. A tie between two ticks goes to the later tick, so a tie's residual is negative.
- **`offset`**: where does each coordinate land when moved by a signed duration? Each item is a `from` coordinate and a `by` duration: a signed fraction and one of the units `frames`, `seconds`, `whole-notes`, `bars` or `spans`. The answer is, for each item in order, the target as a grid position. A target before the start of bar 1 is `before-origin`, never clamped.

Both are all or nothing and exact. Only a reduced output beyond 2^127 − 1 is refused (at the time or item, `times[i]` or `items[i]`); a wide intermediate never refuses, and an offset's `from` coordinate need not be one `resolve` could answer. Both are limited to 10,000 entries (`points-per-request`), but the encoded byte cap (1,048,576 bytes) binds first for `offset`: an encoded offset request cannot hold more than 7,435 items. The rules, limits and every error are in the [wire reference](wire-reference.md#operations-from-03).

### The entries

All of them are in `timetravel_engine::api`. `Answer`, `LocateResult`, `OffsetResult`, `LocatedTime`, `SignedFraction`, `DurationUnit` and the decoded requests `LocateRequest` and `OffsetRequest` are in `timetravel_contract`.

| Entry | Takes | Returns | Use it when |
|-------|-------|---------|-------------|
| `answer_any_encoded(&[u8])` | The bytes of one JSON request of any operation | `Result<Answer, ContractError>` | You hold JSON text. The command line tool and the bridge call it; it now also answers `locate` and `offset` for version 0.3 |
| `answer_locate_typed(&TypedLocateRequest)` | A `locate` request built in Rust | `Result<LocateResult, ContractError>` | You build `locate` requests in code |
| `answer_offset_typed(&TypedOffsetRequest)` | An `offset` request built in Rust | `Result<OffsetResult, ContractError>` | You build `offset` requests in code |
| `answer_any(&AnyRequest)` | A request read by `timetravel_contract::decode_any_request` | `Result<Answer, ContractError>` | You decoded the JSON yourself |
| `answer_locate(&LocateRequest)`, `answer_offset(&OffsetRequest)` | A decoded request of that operation | The matching result | You hold the decoded request of a known operation |

The grid entries (`answer_encoded`, `answer_typed`, `answer`, `decode_request`) are unchanged and answer the grid only; `answer_encoded` refuses an encoded `locate` or `offset` request with `invalid-field`, rule `allowed-value`, on `operation`. The validation is the same shared order as for the other operations: the version, the timeline fields in their fixed order, then the operation's own fields (`times` or `items`, then `divisions`, then `frameRounding`), then the derived values, item by item.

**Breaking change for a consumer that matches on `Answer` exhaustively.** `Answer` gains the variants `Locate(LocateResult)` and `Offset(OffsetResult)` (`kind` `"locate-result"` and `"offset-result"`). A `match` that names every variant of `Answer` and has no wildcard arm no longer compiles; add the two arms or a wildcard. The Rust API carries no stability promise (see [Compatibility and toolchain](#compatibility-and-toolchain)), and `Outcome`, `encode_outcome` and `decode_outcome` do not change, so the viewer compiles as before. `encode_answer`, `encode_answer_outcome` and `decode_answer` read and write the two new results.

### The typed requests

`TypedLocateRequest` and `TypedOffsetRequest` have no `Default`: every field is given. They carry the timeline fields of `TypedGridRequest` (`version`, `tempo`, `meter`, `beat_grouping`, `sample_rate`, with the same types and rules) and:

| Field | Type | Allowed |
|-------|------|---------|
| `version` (both) | `String` | `"0.3"`. The operations exist from 0.3 only: `"0.2"` is refused with the exact error a 0.2 JSON request that names the operation gets (`invalid-field`, `allowed-value`, on `operation`, "Operation must be one of grid, resolve or reexpress."), and `"0.1"` with `unknown-field` on `operation`. |
| `times` (locate) | `Vec<TypedTime>` | At most 10,000, in the order wanted; empty is valid. `TypedTime::Frame { frame: i128, remainder: Option<TypedFraction> }` (`None` is `0/1`; the remainder must be below 1) or `TypedTime::Seconds(TypedSignedFraction)` (any fraction, in any terms). A negative frame or a negative seconds numerator is valid only in a request that names 0.6; at 0.3 to 0.5 it gets the same `decimal-text` error as the JSON request |
| `items` (offset) | `Vec<TypedOffsetItem>` | At most 10,000; empty is valid. `TypedOffsetItem { from: TypedCoordinate, by: TypedDuration }` |
| `divisions` (both) | `Vec<u64>` | As for the grid. In `locate` a non-empty list also quantizes every time; in `offset` it decides each target's `divisions` and the `unavailable_spans` and adds no points |
| `frame_rounding` (both) | `FrameRounding` | `Off`, or `Nearest` to add the nearest whole frame to every position |

`TypedDuration { amount: TypedSignedFraction, unit: DurationUnit }` with `TypedSignedFraction { numerator: i128, denominator: u128 }` (any terms, a negative numerator moves back in time, a denominator of 1 or more) and `DurationUnit` (`timetravel_contract`), an enum of `Frames`, `Seconds`, `WholeNotes` (written `whole-notes` on the wire), `Bars` and `Spans`. `TypedCoordinate` and `TypedFraction` are the 0.2 types. The parts are wide integers, so a value above 2^127 − 1 in magnitude can be written and is refused at its own field path, never wrapped.

### Reading the results

- `LocateResult { version, located, unavailable_spans }`: `located[i]` is a `LocatedTime { point, nearest_tick, residual }` answering your `times[i]`. `point` is a grid `Position` (the same type as in a `GridResult`): `coordinate` (the coordinate of the time, reduced), `time`, `elapsed_seconds`, `frames`, `nearest_frame` (only with `FrameRounding::Nearest`) and `divisions` (always there, `[]` when you named none). `nearest_tick: Option<Position>` and `residual: Option<SignedFraction>` are both `Some` or both `None`: `Some` exactly when `divisions` was not empty and at least one of them is available in some span; `None` for every entry otherwise, and `unavailable_spans` then says why. `SignedFraction { numerator: String, denominator: String }` is reduced; its numerator may start with `-` and is never `-0`; the residual is in frames (divide by the sample rate for seconds).
- `OffsetResult { version, points, unavailable_spans }`: `points[i]` is the target of your `items[i]`, a grid `Position`.

Frames and fraction parts are canonical decimal `String`s, as everywhere.

### Worked example: `locate` with quantization on three interfaces

Frame 20,000 at 120 quarter-note BPM and 48 kHz, quantized to division 3. The ticks of division 3 are at frames 16,000 (2/3 of the first beat) and 24,000 (the start of beat 2), each 4,000 frames from the time: an exact tie, which goes to the later tick, so the residual is −4,000 frames. The request and the complete expected result are in [`fixtures/locate/quantize-tie-across-a-beat.json`](../fixtures/locate/quantize-tie-across-a-beat.json); the repository's tests run every `locate` and `offset` fixture through the library, the real command line program and the compiled bridge and require identical documents. The request as JSON:

```json
{"version":"0.3","operation":"locate","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"times":[{"frame":"20000"}],"divisions":[3]}
```

The result, as every interface writes it:

```json
{"kind":"locate-result","version":"0.3","located":[{"point":{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"5","denominator":"6"}},"time":{"frame":"20000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"5","denominator":"12"},"frames":["20000"],"divisions":[]},"nearestTick":{"coordinate":{"bar":1,"span":2,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"24000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"1","denominator":"2"},"frames":["24000"],"divisions":[3]},"residual":{"numerator":"-4000","denominator":"1"}}],"unavailableSpans":[]}
```

**Rust library**, typed and from JSON bytes (the typed form is also the rustdoc example of `answer_locate_typed`, which is compiled and run as a test, with a different time):

```rust
use timetravel_contract::{Answer, encode_answer};
use timetravel_engine::api::{
    TypedLocateRequest, TypedMeter, TypedTempo, TypedTime, answer_any_encoded, answer_locate_typed,
};
use timetravel_engine::generator::FrameRounding;
use timetravel_engine::timeline::CountedNote;

fn main() {
    let request = TypedLocateRequest {
        version: "0.3".to_owned(),
        tempo: TypedTempo {
            value: "120".to_owned(),
            note: CountedNote::Quarter,
            dotted: false,
        },
        meter: TypedMeter {
            numerator: 4,
            denominator: 4,
        },
        beat_grouping: vec![1, 1, 1, 1],
        sample_rate: 48_000,
        changes: Vec::new(),
        times: vec![TypedTime::Frame {
            frame: 20_000,
            remainder: None,
        }],
        divisions: vec![3],
        frame_rounding: FrameRounding::Off,
    };
    let result = answer_locate_typed(&request).expect("the request is valid");
    let entry = &result.located[0];
    // The time is bar 1, span 1, 5/6 of the way in.
    assert_eq!(entry.point.coordinate.span, 1);
    assert_eq!(entry.point.coordinate.fraction.numerator, "5");
    assert_eq!(entry.point.coordinate.fraction.denominator, "6");
    // A tie between the ticks at frames 16,000 and 24,000 goes to the later one.
    let tick = entry.nearest_tick.as_ref().expect("a nearest tick");
    assert_eq!(tick.time.frame, "24000");
    assert_eq!(tick.coordinate.span, 2);
    assert_eq!(tick.divisions, [3]);
    let residual = entry.residual.as_ref().expect("a residual");
    assert_eq!(residual.numerator, "-4000");
    assert_eq!(residual.denominator, "1");

    // The same request as JSON bytes goes through the dispatcher that the
    // command line tool and the bridge call, and gives the same result.
    let json = br#"{"version":"0.3","operation":"locate","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"times":[{"frame":"20000"}],"divisions":[3]}"#;
    let Ok(Answer::Locate(from_json)) = answer_any_encoded(json) else {
        panic!("the request is valid");
    };
    assert_eq!(from_json, result);
    println!("{}", encode_answer(&Answer::Locate(result)));
}
```

**Command line tool**: the JSON on standard input, one line on standard output, exit status 0:

```bash
printf '%s' '{"version":"0.3","operation":"locate","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"times":[{"frame":"20000"}],"divisions":[3]}' | target/release/timetravel
```

**WebAssembly bridge**: the JSON as a string; the document comes back without the newline (build and load the module as in [The WebAssembly bridge](wire-reference.md#the-webassembly-bridge)):

```js
const request = {
  version: "0.3", operation: "locate",
  tempo: { value: "120", note: "quarter" }, meter: { numerator: 4, denominator: 4 },
  beatGrouping: [1, 1, 1, 1], sampleRate: 48000,
  times: [{ frame: "20000" }], divisions: [3],
};
const outcome = JSON.parse(bridge.handleRequest(JSON.stringify(request)));
// outcome.kind === "locate-result"; outcome.located[0].nearestTick.time.frame === "24000"
// outcome.located[0].residual is { numerator: "-4000", denominator: "1" }
```

| Interface | What comes back |
|-----------|-----------------|
| Rust library | `Answer::Locate`: `located[0].point` is bar 1, span 1, 5/6; `nearest_tick` is bar 1, span 2, 0, at `time.frame` `"24000"` with `divisions` `[3]`; `residual` is `-4000/1` |
| Command line tool | The result line above, ended by a newline |
| WebAssembly bridge | The same text without the newline; `JSON.parse` reads it |

### Worked example: `offset` on three interfaces

A dotted eighth over a beat: three quarters of the way into the first beat (frame 18,000 at 120 quarter-note BPM and 48 kHz), moved by 3/16 of a whole note (a dotted eighth, 18,000 frames), lands halfway into the second beat span, at frame 36,000. The request and result are in [`fixtures/offset/offset-dotted-eighth-over-a-beat.json`](../fixtures/offset/offset-dotted-eighth-over-a-beat.json):

```json
{"version":"0.3","operation":"offset","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"items":[{"from":{"bar":1,"span":1,"fraction":{"numerator":"3","denominator":"4"}},"by":{"amount":{"numerator":"3","denominator":"16"},"unit":"whole-notes"}}]}
```

```json
{"kind":"offset-result","version":"0.3","points":[{"coordinate":{"bar":1,"span":2,"fraction":{"numerator":"1","denominator":"2"}},"time":{"frame":"36000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"3","denominator":"4"},"frames":["36000"],"divisions":[]}],"unavailableSpans":[]}
```

**Rust library** (the typed form is also the rustdoc example of `answer_offset_typed`):

```rust
use timetravel_contract::{Answer, DurationUnit, encode_answer};
use timetravel_engine::api::{
    TypedCoordinate, TypedDuration, TypedFraction, TypedMeter, TypedOffsetItem,
    TypedOffsetRequest, TypedSignedFraction, TypedTempo, answer_any_encoded, answer_offset_typed,
};
use timetravel_engine::generator::FrameRounding;
use timetravel_engine::timeline::CountedNote;

fn main() {
    let request = TypedOffsetRequest {
        version: "0.3".to_owned(),
        tempo: TypedTempo {
            value: "120".to_owned(),
            note: CountedNote::Quarter,
            dotted: false,
        },
        meter: TypedMeter {
            numerator: 4,
            denominator: 4,
        },
        beat_grouping: vec![1, 1, 1, 1],
        sample_rate: 48_000,
        changes: Vec::new(),
        items: vec![TypedOffsetItem {
            from: TypedCoordinate {
                bar: 1,
                span: 1,
                fraction: TypedFraction {
                    numerator: 3,
                    denominator: 4,
                },
            },
            by: TypedDuration {
                amount: TypedSignedFraction {
                    numerator: 3,
                    denominator: 16,
                },
                unit: DurationUnit::WholeNotes,
            },
        }],
        divisions: vec![],
        frame_rounding: FrameRounding::Off,
    };
    let result = answer_offset_typed(&request).expect("the request is valid");
    let target = &result.points[0];
    // 3/4 of a beat is frame 18,000; a dotted eighth is 18,000 frames more.
    assert_eq!(target.time.frame, "36000");
    assert_eq!(target.coordinate.bar, 1);
    assert_eq!(target.coordinate.span, 2);
    assert_eq!(target.coordinate.fraction.numerator, "1");
    assert_eq!(target.coordinate.fraction.denominator, "2");

    // The same request as JSON bytes, through the dispatcher.
    let json = br#"{"version":"0.3","operation":"offset","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"items":[{"from":{"bar":1,"span":1,"fraction":{"numerator":"3","denominator":"4"}},"by":{"amount":{"numerator":"3","denominator":"16"},"unit":"whole-notes"}}]}"#;
    let Ok(Answer::Offset(from_json)) = answer_any_encoded(json) else {
        panic!("the request is valid");
    };
    assert_eq!(from_json, result);
    println!("{}", encode_answer(&Answer::Offset(result)));
}
```

**Command line tool:**

```bash
printf '%s' '{"version":"0.3","operation":"offset","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"items":[{"from":{"bar":1,"span":1,"fraction":{"numerator":"3","denominator":"4"}},"by":{"amount":{"numerator":"3","denominator":"16"},"unit":"whole-notes"}}]}' | target/release/timetravel
```

**WebAssembly bridge:**

```js
const request = {
  version: "0.3", operation: "offset",
  tempo: { value: "120", note: "quarter" }, meter: { numerator: 4, denominator: 4 },
  beatGrouping: [1, 1, 1, 1], sampleRate: 48000,
  items: [{
    from: { bar: 1, span: 1, fraction: { numerator: "3", denominator: "4" } },
    by: { amount: { numerator: "3", denominator: "16" }, unit: "whole-notes" },
  }],
};
const outcome = JSON.parse(bridge.handleRequest(JSON.stringify(request)));
// outcome.kind === "offset-result"; outcome.points[0].time.frame === "36000"
```

| Interface | What comes back |
|-----------|-----------------|
| Rust library | `Answer::Offset`: `points[0]` is bar 1, span 2, 1/2, `time.frame` `"36000"` |
| Command line tool | The result line above, ended by a newline |
| WebAssembly bridge | The same text without the newline |

How these were checked: the two Rust programs above were compiled with `rustc` against the repository's `timetravel-engine` and `timetravel-contract` (commit 65ffa00, debug build) and run, their assertions held and the lines they print are the two result documents above; the same two requests were sent through the real command line program (debug build) and, as JavaScript objects stringified as above, through the compiled WebAssembly bridge in Node (`--target nodejs`, the package of the cross-surface agreement test), each answer equal to the fixture's recorded document; and `cargo test -p timetravel-cli --locked --test agreement` ran at that commit (36 passed), which runs every `locate` and `offset` fixture through the library, the real program and the compiled bridge. The `printf` lines use `target/release/timetravel` as the other examples do; the build checked was the debug one. The browser form of the bridge call is the one in the wire reference and was not run.

### A structured error in 0.3

An error found after the version was identified carries that version, so an error of a 0.3 request says `"0.3"`. An offset whose target lands before the start of bar 1 ([`fixtures/raw/offset-before-origin.json`](../fixtures/raw/offset-before-origin.json)) gets, from every interface, an `invalid-field` error with the rule `before-origin` on `items[0].by` (command line exit status 2). In Rust it is a `ContractError` with `ErrorCode::InvalidField`, `rule` `Some("before-origin")` and `field` `Some("items[0].by")`:

```json
{"kind":"error","version":"0.3","code":"invalid-field","field":"items[0].by","rule":"before-origin","message":"Items[0] offset lands before the start of bar 1."}
```

## Operations in contract 0.4

Contract 0.4 adds five operations. The grid, `resolve`, `reexpress`, `locate` and `offset` are untouched: a 0.4 request that names one of them is the 0.3 request with the version `"0.4"`, and its answer is the 0.3 document with `"version":"0.4"`.

- **`window`**: which ticks of these divisions fall in this range of whole frames? The answer is the grid's own positions (coordinate, exact time, exact elapsed seconds, frames, divisions) for exactly the ticks in `[firstFrame, endFrameExclusive)`, in the grid's order. `assign` chooses how a tick is put into the range: by its exact time (`"time"`, the default) or by its nearest frame (`"nearest-frame"`). At most 200,000 positions; only the touched unavailable spans are listed.
- **`count`**: how many ticks would that window hold? The same request as `window` without `frameRounding`, answered as one number without building any position, so it works above the 200,000-position cap.
- **`phase`**: for each instant (a coordinate, a frame or an amount of seconds), which cycle of a given length is it in, counted from an anchor, and how far through it, as an exact fraction? The answer is a cycle index (negative before the anchor) and a phase of at least 0 and below 1 for each instant, and in the supported cases the cycle's length in frames.
- **`unphase`**: the inverse. For each cycle index and phase, the exact instant, as a grid position.
- **`coincidence`**: where do cycles that all start at one anchor meet again? The answer is the period (the shortest length that is a whole number of every cycle) and the first `count` meeting points, from the anchor on.

All five are exact and all or nothing. The rules, limits and every error are in the [wire reference](wire-reference.md#operations-from-04).

### Sections, sizes and the execution model

**A window is an exact time range.** A caller who knows where a bar, a phrase or a section begins and ends in frames queries it by giving those two frames. The same request covers a sample-sized block, one bar, 8 bars or 32 bars; the contract has no notion of a "section", so the boundaries come from the caller (from `resolve` of a coordinate, or from its own timeline). Adjacent half-open windows tile, so a long section can be taken as consecutive windows with no event lost or repeated.

**What a window can hold depends on tick density and on the size of the output, not on the length of the range.** At 120 quarter-note BPM, 4/4 and 48 kHz with divisions 5 and 6, each span holds 5 + 6 − 1 = 10 distinct ticks (the span start is shared), so:

| Range | Frames | Distinct ticks (computed) | Materialized response (computed) |
|-------|--------|---------------------------|----------------------------------|
| 1 bar (2 s) | 96,000 | **40** | 9,988 bytes |
| 8 bars (16 s) | 768,000 | **320** | 78,660 bytes |
| 32 bars (64 s) | 3,072,000 | **1,280** | 317,893 bytes |
| the 200,000-position cap | 480,000,000 (5,000 bars, 2 h 47 min) | 200,000 (5,001 bars hold 200,040: refused as a window, answered by `count`) | about 51 MB |

The 1-bar figure is the window of [`window-one-bar-divisions-5-6`](../fixtures/window/window-one-bar-divisions-5-6.json) (40 positions), and the counts of 8 and 32 bars are the fixtures [`count-8-bars-divisions-5-6`](../fixtures/count/count-8-bars-divisions-5-6.json) (320) and [`count-32-bars-divisions-5-6`](../fixtures/count/count-32-bars-divisions-5-6.json) (1,280); the response sizes are computed by the proposal's independent model, not measured.

A denser division set changes the picture. Eight divisions (1,000, 1,500, 2,000, 2,400, 3,000, 4,000, 4,800, 6,000) give 44,800 ticks a bar, so 4 bars reach the cap and one bar is about 11.5 MB (inferred from about 257 bytes a position). Twelve divisions (5, 6, 7, 9, 10, 12, 16, 24, 32, 48, 60, 64) give 624 a bar, 4,992 in 8 bars and 19,968 in 32 bars (computed). The 200,000-position cap does not change. A caller therefore **sizes an unfamiliar range with `count`** (cheap, no positions built, available above the cap) and **tiles a dense section into adjacent half-open windows** whose counts are within the cap and within what it wants to materialize at once; the four 8-bar windows of the example above equal the 32-bar window position for position (checked in the proposal's model).

**The intended execution model.** The contract names no consumer, but it is designed for any program that prepares events ahead of playback:

1. A **scheduler prepares upcoming windows** ahead of a deadline with the native typed Rust API (`answer_window_typed`, `answer_count_typed`), which has no JSON, no byte cap and no encoded size. The encoded paths (the command line tool and the WebAssembly bridge) are for hosts that cannot call Rust.
2. After an edit that changes the timeline or the divisions, the scheduler **discards the affected future schedule and rebuilds it** from the new request. Windows are independent, so a rebuild touches only the windows from the edit onward.
3. The real-time audio callback **consumes prepared events** and does not call TimeTravel.
4. **Two quantities are separate:** the cost of a *section-wide* query (a bar, 8 or 32 bars, the whole piece, which may be done at leisure or by `count`), and the amount that must be *prepared before the next playback deadline* (a short lookahead window, which sets the budget). The contract bounds the work of each: the work of a window follows its own tick count and a count does not depend on the range. It does not decide the lookahead budget, which is the consumer's.

The measurements that turn this into evidence (preparation times and how often a stated budget is missed) are a separate native report and a separate Node/WebAssembly report; **they are not yet in this guide**, and this guide makes no real-time claim.

### Whole-frame windows and exact musical cuts

**Window bounds are whole frames; a musical cut can fall between frames.** The bounds of a window are two whole frame numbers, so a window is a **sample bin** or a run of sample bins. The start of bar 2 at 128 quarter-note BPM, 4/4 and 44.1 kHz is at **82,687.5 frames**, which no bound can name. The contract adds no field for fractional bounds. A caller has two ways to use whole-frame windows with such a cut, and both rest on rules already stated (half-open windows, the endpoints, tiling).

**1. Sample-bin scheduling, with `nearest-frame` assignment.** A caller that fills sample bins asks for each bin's events with `assign: "nearest-frame"`: every tick is in exactly one bin, the bin of the sample it is rendered on (`nearestFrame`, which the result carries). The bar-2 downbeat at 82,687 + 1/2 has nearest frame 82,688 (an exact half goes to the later frame), so it is in the bin that starts at 82,688 and not in the one before. With a dense division, divisions `[20000]` (a step of 1,323/1,280, about 1.0336 frames, so there are ticks within a frame of the bar line), four-frame bins around the bar line:

| Bin | Assignment | Ticks (exact time, nearest frame) |
|-----|------------|-----------------------------------|
| [82,684, 82,688) | `nearest-frame` | 82,684 + 511/1,280 (82,684); 82,685 + 277/640 (82,685); 82,686 + 597/1,280 (82,686): **3 ticks; the downbeat is not here** |
| [82,688, 82,692) | `nearest-frame` | **82,687 + 1/2, the bar-2 downbeat (82,688)**; 82,688 + 683/1,280 (82,689); 82,689 + 363/640 (82,690); 82,690 + 769/1,280 (82,691): 4 ticks |
| [82,684, 82,688) | `time` | the same three **and the downbeat** (its floor frame is 82,687): 4 ticks |
| [82,688, 82,692) | `time` | 82,688 + 683/1,280; 82,689 + 363/640; 82,690 + 769/1,280; 82,691 + 203/320: 4 ticks, **without the downbeat** |

Each tick is in one bin under either assignment; the two differ only for a tick whose time is between frames, as at the bar line. The four fixtures are [`window-bar-line-dense-bins-nearest-frame-first`](../fixtures/window/window-bar-line-dense-bins-nearest-frame-first.json), [`-nearest-frame-second`](../fixtures/window/window-bar-line-dense-bins-nearest-frame-second.json), [`-time-first`](../fixtures/window/window-bar-line-dense-bins-time-first.json) and [`-time-second`](../fixtures/window/window-bar-line-dense-bins-time-second.json); [`window-assign-by-nearest-frame-*`](../fixtures/window/) (four files) show the same choice for division 1.

**2. Exact section selection, by filtering a covering window.** A caller that wants exactly the ticks of an exact section [*a*, *b*) (a bar, a phrase, a section; *a* and *b* exact times, possibly fractional, for instance from `resolve` of a coordinate) queries the **covering window** [⌊*a*⌋, ⌈*b*⌉) with `assign: "time"` and **keeps the positions whose exact time, `time.frame` plus `time.remainder`, lies in [*a*, *b*)**. The covering window holds every tick of the section (a tick with *x* ≥ *a* has ⌊*x*⌋ ≥ ⌊*a*⌋, and one with *x* < *b* has ⌊*x*⌋ < ⌈*b*⌉) and, besides, only the ticks in [⌊*a*⌋, *a*) and [*b*, ⌈*b*⌉), each interval less than one frame wide, which the filter drops. The covering end ⌈*b*⌉ is at most ⌈*L*⌉ whenever *b* ≤ *L*, so the endpoint rule never refuses it. Example, at 128 quarter-note BPM, 4/4 and 44.1 kHz with divisions `[4]`, where a bar is 82,687.5 frames:

- **Bar 1 = [0, 82,687.5).** The covering window [0, 82,688) returns **17** positions: the 16 ticks of bar 1 and, last, the bar-2 downbeat (bar 2, span 1, 0) at 82,687 + 1/2, whose floor frame 82,687 is in the window ([`window-covering-bar-1-by-time`](../fixtures/window/window-covering-bar-1-by-time.json)). The filter *x* < 82,687.5 drops it: **16**, the ticks of bar 1.
- **Bar 2 = [82,687.5, 165,375).** The covering window [82,687, 165,375) returns **16** positions, the first being the downbeat at 82,687 + 1/2; the filter drops none, because there is no tick of bar 1 in [82,687, 82,687.5): a tick is always at least one frame before the next bar line ([`window-covering-bar-2-by-time`](../fixtures/window/window-covering-bar-2-by-time.json)).
- **A count of the section** is the count of the covering window minus the ticks in its slack: `count` of [0, 82,688) is 17 ([`count-covering-bar-1-by-time`](../fixtures/count/count-covering-bar-1-by-time.json)), and the slack tick is read from the one-frame window [82,687, 82,688), which holds the downbeat, so the exact count of bar 1 is 16. The slack windows are one frame wide, so they hold a handful of positions at most.

There is no new request field, and the endpoints and tiling are unchanged. What 0.4 does not offer is a window with fractional bounds: an exact selection is always this filter.

### The entries

All of them are in `timetravel_engine::api`. `Answer`, the five results (`WindowResult`, `CountResult`, `PhaseResult`, `UnphaseResult`, `CoincidenceResult`), their parts (`WindowBounds`, `PhasePoint`), the decoded requests (`WindowRequest`, `CountRequest`, `PhaseRequest`, `UnphaseRequest`, `CoincidenceRequest`) and `Assign` and `DurationUnit` are in `timetravel_contract`.

| Entry | Takes | Returns | Use it when |
|-------|-------|---------|-------------|
| `answer_any_encoded(&[u8])` | The bytes of one JSON request of any operation | `Result<Answer, ContractError>` | You hold JSON text. The command line tool and the bridge call it; it now also answers the five 0.4 operations for version 0.4 |
| `answer_window_typed(&TypedWindowRequest)` | A `window` request built in Rust | `Result<WindowResult, ContractError>` | You build `window` requests in code: the path a scheduler uses |
| `answer_count_typed(&TypedCountRequest)` | A `count` request built in Rust | `Result<CountResult, ContractError>` | You size a range before you materialize it |
| `answer_phase_typed(&TypedPhaseRequest)` | A `phase` request built in Rust | `Result<PhaseResult, ContractError>` | You build `phase` requests in code |
| `answer_unphase_typed(&TypedUnphaseRequest)` | An `unphase` request built in Rust | `Result<UnphaseResult, ContractError>` | You build `unphase` requests in code |
| `answer_coincidence_typed(&TypedCoincidenceRequest)` | A `coincidence` request built in Rust | `Result<CoincidenceResult, ContractError>` | You build `coincidence` requests in code |
| `answer_any(&AnyRequest)` | A request read by `timetravel_contract::decode_any_request` | `Result<Answer, ContractError>` | You decoded the JSON yourself |
| `answer_window(&WindowRequest)`, `answer_count(&CountRequest)`, `answer_phase(&PhaseRequest)`, `answer_unphase(&UnphaseRequest)`, `answer_coincidence(&CoincidenceRequest)` | A decoded request of that operation | The matching result | You hold the decoded request of a known operation |

The grid entries (`answer_encoded`, `answer_typed`, `answer`, `decode_request`) are unchanged and answer the grid only; `answer_encoded` refuses an encoded request of any other operation with `invalid-field`, rule `allowed-value`, on `operation`. The validation is the same shared order as for the other operations: the version, the timeline fields in their fixed order, then the operation's own fields, then the derived values, item by item ([How a request is checked](wire-reference.md#how-a-request-is-checked)).

**Breaking change for a consumer that matches on `Answer` exhaustively.** `Answer` gains the variants `Window(WindowResult)`, `Count(CountResult)`, `Phase(PhaseResult)`, `Unphase(UnphaseResult)` and `Coincidence(CoincidenceResult)` (`kind` `"window-result"`, `"count-result"`, `"phase-result"`, `"unphase-result"` and `"coincidence-result"`). A `match` that names every variant of `Answer` and has no wildcard arm no longer compiles; add the five arms or a wildcard. The Rust API carries no stability promise (see [Compatibility and toolchain](#compatibility-and-toolchain)), and `Outcome`, `encode_outcome` and `decode_outcome` do not change, so the viewer compiles as before. `encode_answer`, `encode_answer_outcome` and `decode_answer` read and write the new results.

### The typed requests

The five typed requests have no `Default`: every field is given. They carry the timeline fields of `TypedGridRequest` (`version`, `tempo`, `meter`, `beat_grouping`, `sample_rate`, with the same types and rules) and:

| Field | Type | Allowed |
|-------|------|---------|
| `version` (all five) | `String` | `"0.4"`. The operations exist from 0.4 only: an earlier version is refused with the exact error a JSON request of that version that names the operation gets (a 0.3 request: `invalid-field`, `allowed-value`, on `operation`, with the five-name message; 0.2 and 0.1 as in [Compatibility and toolchain](#compatibility-and-toolchain)) |
| `window` (window, count) | `TypedWindow` | `TypedWindow { first_frame: i128, end_frame_exclusive: i128 }`: the end at or after the first (`allowed-range` at `window.endFrameExclusive`) and at most the endpoint of the timeline for the assignment (`limit-exceeded`, `bar-number`); from 0.6 the first frame may be negative, down to the lowest start (`limit-exceeded`, `pre-roll-bars`, at `window.firstFrame`). A value above 2^127 − 1 in magnitude can be written and is refused at its own path |
| `divisions` (window, count, unphase, coincidence) | `Vec<u64>` | As for the grid. Empty is valid. In `window` and `count` they decide the positions; in `unphase` and `coincidence` they decide each point's `divisions` and the `unavailable_spans` and add no points |
| `assign` (window, count) | `Assign` (`timetravel_contract`) | `Assign::Time` (the wire default) or `Assign::NearestFrame` (which also puts `nearest_frame` on every position of a `window`) |
| `frame_rounding` (window, unphase, coincidence) | `FrameRounding` | `Off`, or `Nearest` to add the nearest whole frame to every position. `TypedCountRequest` has no such field |
| `cycle_length` (phase, unphase) | `TypedCycleLength` | `TypedCycleLength { amount: TypedFraction, unit: DurationUnit }`: the amount above zero (`greater-than-zero`), any terms; the unit is `Frames`, `Seconds`, `WholeNotes`, `Bars` or `Spans` |
| `cycle_lengths` (coincidence) | `Vec<TypedCycleLength>` | 1 to 16, all starting at the one anchor |
| `anchor` (phase, unphase, coincidence) | `TypedInstant` | Where cycle 0 starts. The typed request has no default, so write the origin (bar 1, span 1, fraction 0) when you mean it |
| `points` (phase) | `Vec<TypedInstant>` | At most 10,000, in the order wanted; empty is valid |
| `items` (unphase) | `Vec<TypedUnphaseItem>` | At most 10,000; empty is valid. `TypedUnphaseItem { cycle: i128, phase: TypedFraction }`: a negative `cycle` is allowed when the position is within the timeline; the phase is at least 0 and below 1 |
| `count` (coincidence) | `u64` | 0 to 1,000. 0 lists no point and returns the period alone. (On the wire an omitted `count` is 3; the typed request has no default) |

`TypedInstant` is an enum: `Coordinate(TypedCoordinate)`, `Frame { frame: i128, remainder: Option<TypedFraction> }` (`None` is `0/1`; the remainder must be below 1) or `Seconds(TypedSignedFraction)` (any fraction, in any terms). At 0.4 and 0.5 an instant is never negative (a negative value gets `decimal-text`, as on the wire); from 0.6 it may be. `TypedCoordinate` and `TypedFraction` are the 0.2 types, whose parts are wide integers, so a value above 2^127 − 1 can be written and is refused at its own field path, never wrapped.

### Reading the results

- `WindowResult { version, window, positions, unavailable_spans }`: `window` is a `WindowBounds { first_frame, end_frame_exclusive, frame_count }` of canonical decimal `String`s; `positions` are grid `Position`s (the same type as in a `GridResult`) in the grid's order, each with `nearest_frame` set when the request had `FrameRounding::Nearest` or `Assign::NearestFrame`; `unavailable_spans` lists only the touched spans. If it answers, `positions.len()` equals the `count` of the same request.
- `CountResult { version, window, count, unavailable_spans }`: `count` is a canonical decimal `String` (parse it as a `u128`; it is `"0"` when no tick is selected).
- `PhaseResult { version, cycle_frames, loop_cycles, loop_frames, points }`: `points[i]` is a `PhasePoint { coordinate, cycle, phase }` answering your `points[i]`: `coordinate` a `MusicalCoordinate` (reduced), `cycle` a canonical signed decimal `String`, `phase` a `Fraction` of at least 0 and below 1. `cycle_frames: Option<Fraction>`, `loop_cycles: Option<String>` and `loop_frames: Option<String>` are all `Some` or all `None`: `Some` only in the supported cases below.
- `UnphaseResult { version, cycle_frames, loop_cycles, loop_frames, points, unavailable_spans }`: `points[i]` is the grid `Position` of your `items[i]`; the cycle summary is as for `PhaseResult`.
- `CoincidenceResult { version, period_frames, period_seconds, period_spans, points, unavailable_spans }`: `period_frames` and `period_seconds` are `Some` together, in the supported cases; `period_spans` is `Some` when every cycle is in spans; `points` are grid `Position`s, the anchor first, empty when `count` is 0.

Frames and fraction parts are canonical decimal `String`s, as everywhere.

### The cycle summary and the period fields: the supported cases

`PhaseResult` and `UnphaseResult` carry the cycle's length in frames (`cycleFrames`, with `loopCycles` and `loopFrames`) **only in the supported cases**, and `CoincidenceResult` carries the period in frames (`periodFrames` and `periodSeconds`) only in the supported cases of its own. Otherwise the fields are absent.

For the cycle summary the supported cases are: (1) **the unit is not `spans`**; (2) the unit is `spans` and **all `beatGrouping` entries are equal**; (3) the unit is `spans` and **the amount is a whole multiple of the number of spans in a bar**. For the period they are: (1) every cycle is in a time unit; (2) the grouping has equal spans, so every cycle converts to frames; (3) every cycle is in `spans` and the period is a whole multiple of the number of spans in a bar. All-`spans` requests always report `periodSpans`.

**These are the supported cases for 0.4, not a statement about every constant cycle.** The absence of the summary does not mean the cycle is irregular, and the absence of the period does not mean the coincidences are irregular. The 2+3+2+3 grouping (10/8 at 120 quarter-note BPM and 48 kHz, spans of 24,000, 36,000, 24,000 and 36,000 frames) is the example: every cycle of two spans is exactly 60,000 frames from any anchor, because any two consecutive spans there add up to 60,000 frames, yet the grouping is unequal and two spans are less than a bar of four, so it is none of the three cases and `phase` reports no summary for it ([`phase-two-span-cycle-in-2-3-2-3`](../fixtures/phase/phase-two-span-cycle-in-2-3-2-3.json)). A caller who wants the length in frames asks for the same cycle in `frames` (60,000) and gets the summary ([`phase-two-span-cycle-in-2-3-2-3-as-frames`](../fixtures/phase/phase-two-span-cycle-in-2-3-2-3-as-frames.json)); the two give different phases at the same instants, because a `spans` cycle measures **span progress** and a `frames` cycle measures **elapsed time**. A later release may widen the supported cases without changing any answer that 0.4 gives.

**`loopFrames` is a sample-aligned timing length, nothing more.** After `loopCycles` cycles the exact cycle timing falls again on the sample grid, so the same pattern of sample positions repeats every `loopFrames` frames: a one-bar cycle at 128 quarter-note BPM, 4/4 and 44.1 kHz is 165,375/2 frames, so `loopCycles` is `"2"` and `loopFrames` is `"165375"`. That is a statement about where cycles start in samples. **It does not say that rendered audio loops without an audible seam**: that depends on the rendered signal (its content, phase, envelopes and filters), which TimeTravel does not see.

### Worked example: `window` on three interfaces

At 120 quarter-note BPM, 4/4 and 48 kHz with divisions 5 and 6, the frames [3,600, 6,000) hold the 1/6 tick at frame 4,000 and the 1/5 tick at frame 4,800, 800 frames apart. The request and the complete expected result are in [`fixtures/window/window-adjacent-blocks-tile-whole.json`](../fixtures/window/window-adjacent-blocks-tile-whole.json); the repository's tests run every `window`, `count`, `phase`, `unphase` and `coincidence` fixture through the library (decoded and typed), the real command line program and the compiled bridge and require identical documents. The request as JSON:

```json
{"version":"0.4","operation":"window","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"window":{"firstFrame":"3600","endFrameExclusive":"6000"},"divisions":[5,6]}
```

The result, as every interface writes it:

```json
{"kind":"window-result","version":"0.4","window":{"firstFrame":"3600","endFrameExclusive":"6000","frameCount":"2400"},"positions":[{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"1","denominator":"6"}},"time":{"frame":"4000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"1","denominator":"12"},"frames":["4000"],"divisions":[6]},{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"1","denominator":"5"}},"time":{"frame":"4800","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"1","denominator":"10"},"frames":["4800"],"divisions":[5]}],"unavailableSpans":[]}
```

**Rust library**, typed (this is the rustdoc example of `answer_window_typed`, which is compiled and run as a doctest) and from JSON bytes:

```rust
use timetravel_contract::{Answer, Assign, encode_answer};
use timetravel_engine::api::{
    TypedMeter, TypedTempo, TypedWindow, TypedWindowRequest, answer_any_encoded, answer_window_typed,
};
use timetravel_engine::generator::FrameRounding;
use timetravel_engine::timeline::CountedNote;

fn main() {
    let request = TypedWindowRequest {
        version: "0.4".to_owned(),
        tempo: TypedTempo {
            value: "120".to_owned(),
            note: CountedNote::Quarter,
            dotted: false,
        },
        meter: TypedMeter {
            numerator: 4,
            denominator: 4,
        },
        beat_grouping: vec![1, 1, 1, 1],
        sample_rate: 48_000,
        changes: Vec::new(),
        window: TypedWindow {
            first_frame: 3_600,
            end_frame_exclusive: 6_000,
        },
        divisions: vec![5, 6],
        assign: Assign::Time,
        frame_rounding: FrameRounding::Off,
    };
    let Ok(result) = answer_window_typed(&request) else {
        panic!("the request is valid");
    };
    assert_eq!(result.window.frame_count, "2400");
    assert_eq!(result.positions.len(), 2);
    assert_eq!(result.positions[0].time.frame, "4000");
    assert_eq!(result.positions[0].divisions, [6]);
    assert_eq!(result.positions[1].time.frame, "4800");
    assert_eq!(result.positions[1].divisions, [5]);

    // The same request as JSON bytes goes through the dispatcher that the
    // command line tool and the bridge call, and gives the same result.
    let json = br#"{"version":"0.4","operation":"window","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"window":{"firstFrame":"3600","endFrameExclusive":"6000"},"divisions":[5,6]}"#;
    let Ok(Answer::Window(from_json)) = answer_any_encoded(json) else {
        panic!("the request is valid");
    };
    assert_eq!(from_json, result);
    println!("{}", encode_answer(&Answer::Window(result)));
}
```

**Command line tool**: the JSON on standard input, one line on standard output, exit status 0:

```bash
printf '%s' '{"version":"0.4","operation":"window","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"window":{"firstFrame":"3600","endFrameExclusive":"6000"},"divisions":[5,6]}' | target/release/timetravel
```

**WebAssembly bridge**: the JSON as a string; the document comes back without the newline (build and load the module as in [The WebAssembly bridge](wire-reference.md#the-webassembly-bridge)):

```js
const request = {
  version: "0.4", operation: "window",
  tempo: { value: "120", note: "quarter" }, meter: { numerator: 4, denominator: 4 },
  beatGrouping: [1, 1, 1, 1], sampleRate: 48000,
  window: { firstFrame: "3600", endFrameExclusive: "6000" }, divisions: [5, 6],
};
const outcome = JSON.parse(bridge.handleRequest(JSON.stringify(request)));
// outcome.kind === "window-result"; outcome.positions.length === 2
// outcome.positions[0].time.frame === "4000"; outcome.positions[1].time.frame === "4800"
```

| Interface | What comes back |
|-----------|-----------------|
| Rust library | `Answer::Window`: `window.frame_count` `"2400"`; two positions, at `time.frame` `"4000"` (`divisions` `[6]`) and `"4800"` (`divisions` `[5]`) |
| Command line tool | The result line above, ended by a newline |
| WebAssembly bridge | The same text without the newline; `JSON.parse` reads it |

**To size a range first**, send the same request with `"operation":"count"`: the answer is `{"kind":"count-result","version":"0.4","window":{…},"count":"2","unavailableSpans":[]}` without any position built. In Rust that is `answer_count_typed(&TypedCountRequest { … })` (the rustdoc example counts 4,000,008,000,000 ticks over a million bars, which no window could materialize), and `count` has no `positions` limit.

How these were checked: the typed Rust program above is the rustdoc example of `answer_window_typed` (its body is the doctest's, with `main` and the printing added) and its JSON-bytes half follows the pattern of the 0.3 example; **the program as printed here was not compiled or run for this guide**, and neither were the `printf` and JavaScript forms. What was run at this writing is the command line tool (a debug build already in the checkout) on the `count` request of [`count-8-bars-divisions-5-6`](../fixtures/count/count-8-bars-divisions-5-6.json), which gave the fixture's document (see the [wire reference](wire-reference.md#the-command-line-tool)). The repository's cross-surface agreement test is the evidence that every fixture gets identical documents from the three interfaces; its result for this release is in the Build and Test record, and is pending.

### A structured error in 0.4

An error found after the version was identified carries that version, so an error of a 0.4 request says `"0.4"`. A window of 200,001 positions, one beyond the limit ([`fixtures/raw/window-one-beyond-the-positions-limit.json`](../fixtures/raw/window-one-beyond-the-positions-limit.json)), gets, from every interface, a `limit-exceeded` error with the limit `positions` and a suggestion that names the count (command line exit status 2). In Rust it is a `ContractError` with `ErrorCode::LimitExceeded`, `limit` naming `positions` with the value `"200000"` and `field` `None`:

```json
{"kind":"error","version":"0.4","code":"limit-exceeded","limit":{"name":"positions","value":"200000"},"message":"This window would produce more than 200000 positions.","suggestion":"Use a shorter window, fewer divisions or a coarser division, or ask for the count."}
```

## Contract 0.5: an exact rational tempo

Contract 0.5 changes one thing: `tempo.value` may be a ratio `p/q`, such as `"400/3"`, besides the decimal text of every earlier version. A tempo of 400/3 counted notes a minute (133.333… exactly) has no finite decimal spelling, so before 0.5 the nearest decimal, `133.333333`, gave a grid that was not the exact one. The request keeps its shape: `Tempo` and `TypedTempo` still have the fields `value`, `note` and `dotted`, and the ratio is only a different text in `value`. All ten operations read it.

```json
{"version":"0.5","tempo":{"value":"400/3","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":1,"divisions":[7]}
```

- **Grammar and limits.** Two non-empty strings of digits separated by one slash, with at most 12 digits before the slash and 7 after it, counted as written (so leading zeros count). The ratio need not be reduced: `800/6` and `0400/3` are `400/3`. The check order is the shape (`tempo-ratio-text`), the numerator digits (`tempo-numerator-digits`), the denominator digits (`tempo-denominator-digits`), a zero denominator (`tempo-ratio-denominator`), a zero numerator (`greater-than-zero`). Exact examples are in [`fixtures/contract-0.5/`](../fixtures/contract-0.5/); [`grid-400-3-one-bar-division-7`](../fixtures/contract-0.5/grid/grid-400-3-one-bar-division-7.json) puts the 1/7 tick of the first beat at frame 3,085 with remainder 5/7.
- **Version gate.** A text with a slash is a ratio only when the request names `"0.5"` or later (`"0.5"`, `"0.6"`, `"0.7"` or `"0.8"`). At 0.1 to 0.4 it is `invalid-field`, rule `tempo-text`, with that request's version, exactly as before. The typed Rust API reads the same gate from `TypedXxxRequest.version`: a typed request that carries `"0.5"` or later (`"0.5"`, `"0.6"`, `"0.7"` or `"0.8"`) may hold a ratio in `tempo.value`, and one that carries any other version gets the same error as the JSON request. `ContractVersion::tempo_forms()` is the one place the gate is decided.
- **Decimal tempos are unchanged.** Every decimal text keeps its grammar, limits and messages at every version, and the result of a decimal tempo at 0.5 is the 0.4 result with `"version":"0.5"`.
- **Recorded responses.** The recorded-response lookup keys on the tempo text as written, so `400/3`, `800/6`, `0400/3` and `133.333333` are four keys.
- **Bounds.** The digit limits bound the written text. Reduced exact outputs keep their rule (above 2^127 − 1 after reduction is `unrepresentable-value`); for a grid request the evidence is that no legal ratio reaches it, and the other nine operations can still return it for large enough components. See [Tempo text](wire-reference.md#tempo-text).
- **Not in 0.5.** Negative or pre-roll positions, tempo and meter maps, rounding of negative positions, extracting the exact-arithmetic crate and moving the viewer to a ratio tempo are not part of this release.

## Contract 0.6: positions before bar 1

Contract 0.6 lets a request name, and a result carry, positions before bar 1, beat 1. Bar 1 is still frame 0, so nothing at or after it changes; bar 0 is the bar before it, down to bar −999 (at most 1,000 bars before bar 1, the limit `pre-roll-bars`, `timetravel_contract::limits::PRE_ROLL_BARS`). A frame before the origin is negative: −3,428 4/7 frames is frame −3,429 with remainder 3/7. The tie rule is unchanged (the nearest frame is ⌊*x* + 1/2⌋: −1/2 is 0, −3/2 is −1), and a window across zero keeps the half-open rule, so [−96,000, 0) and [0, 96,000) tile. The model, every field that may now be negative, the floor and the errors are in [Positions before bar 1](wire-reference.md#positions-before-bar-1-from-06) of the wire reference.

### The version gate

`ContractVersion::position_domain()` returns `PositionDomain::NonNegative` for 0.1 to 0.5 and `PositionDomain::Signed` for 0.6, 0.7 and 0.8. It is the one place the gate is decided, and the typed and the JSON paths both read it. A typed request that names 0.1 to 0.5 and carries a negative bar, frame or seconds, or lands before bar 1, gets exactly the error the JSON request gets (`positive-whole-number`, `decimal-text`, `before-origin`), carrying that request's version. A ratio tempo stays valid at 0.6.

### Migrating Rust code: a source-breaking change

**This is a source-breaking change for Rust callers of the typed entries.** The crates are unpublished and make no stability promise, so pin a commit; code that builds typed requests or reads bars from results may stop compiling until its integer types are widened. Integer literals keep compiling (`bar: 1`, `frame: 20_000`); a variable of the old type does not.

| Type | Before 0.6 | From 0.6 |
|------|------------|----------|
| `TypedCoordinate.bar` | `u64` | `i64` |
| `TypedGridRequest.start_bar` | `u64` | `i64` |
| `TypedPoint::Frame.frame`, `TypedTime::Frame.frame`, `TypedInstant::Frame.frame` | `u128` | `i128` |
| `TypedWindow.first_frame`, `TypedWindow.end_frame_exclusive` | `u128` | `i128` |
| `TypedTime::Seconds`, `TypedInstant::Seconds` | `TypedFraction` | `TypedSignedFraction` |
| `wire::MusicalCoordinate.bar`, `wire::Bar.bar`, `wire::Range.start_bar` (results) | `u64` | `i64` |

The three edits most callers need:

1. **A bar or start bar held in a `u64`.** Change the variable's type, or convert once at the edge.

   ```rust
   // before
   let bar: u64 = 3;
   let point = TypedCoordinate { bar, span: 1, fraction };
   // after
   let bar: i64 = 3;
   let point = TypedCoordinate { bar, span: 1, fraction };
   // converting an existing u64 (None above i64::MAX, which no legal bar reaches)
   let bar = i64::try_from(bar_from_elsewhere).expect("a bar fits an i64");
   ```

   Code that reads `coordinate.bar` or `bar.bar` from a result and keeps it in a `u64` takes an `i64` the same way (it is negative or 0 only in a request that names 0.6 and asks about a position before bar 1).

2. **A frame or a window bound held in a `u128`.**

   ```rust
   // before
   let window = TypedWindow { first_frame: start_u128, end_frame_exclusive: end_u128 };
   let time = TypedTime::Frame { frame: frame_u128, remainder: None };
   // after
   let window = TypedWindow { first_frame: start_i128, end_frame_exclusive: end_i128 };
   let time = TypedTime::Frame { frame: frame_i128, remainder: None };
   // converting: i128::try_from(value_u128) is Err only above i128::MAX, and nothing above 2^127 - 1 is valid anyway
   ```

3. **Seconds in a time or an instant.** `Seconds` takes the signed fraction that `offset` amounts already use.

   ```rust
   // before
   TypedTime::Seconds(TypedFraction { numerator: 1, denominator: 2 })
   // after
   TypedTime::Seconds(TypedSignedFraction { numerator: 1, denominator: 2 })
   ```

   The numerator is an `i128` and the denominator a `u128`, as in a duration. Import `TypedSignedFraction` from `timetravel_engine::api`.

### Worked example: `resolve` at bar 0 and `locate` of a negative frame

A typed `resolve` of bar 0, span 4, fraction 0 at 120 quarter-note BPM, 4/4 and 48 kHz is one beat before bar 1: frame −24,000, −1/2 second. The same request naming `"0.5"` is refused with `positive-whole-number` at `points[0].bar` and carries `"0.5"`. A typed `locate` of frame −3,429 plus 3/7 is bar 0, span 4, fraction 6/7, and the JSON request gives the same answer.

```rust
use timetravel_contract::{Answer, encode_answer};
use timetravel_engine::api::{
    TypedCoordinate, TypedFraction, TypedLocateRequest, TypedMeter, TypedResolveRequest,
    TypedTempo, TypedTime, answer_any_encoded, answer_locate_typed, answer_resolve_typed,
};
use timetravel_engine::generator::FrameRounding;
use timetravel_engine::timeline::CountedNote;

fn timeline() -> (TypedTempo, TypedMeter) {
    (
        TypedTempo {
            value: "120".to_owned(),
            note: CountedNote::Quarter,
            dotted: false,
        },
        TypedMeter {
            numerator: 4,
            denominator: 4,
        },
    )
}

fn main() {
    // Bar 0, span 4, fraction 0: one beat before bar 1.
    let (tempo, meter) = timeline();
    let resolve = TypedResolveRequest {
        version: "0.6".to_owned(),
        tempo,
        meter,
        beat_grouping: vec![1, 1, 1, 1],
        sample_rate: 48_000,
        changes: Vec::new(),
        points: vec![TypedCoordinate {
            bar: 0,
            span: 4,
            fraction: TypedFraction {
                numerator: 0,
                denominator: 1,
            },
        }],
        divisions: vec![],
        frame_rounding: FrameRounding::Nearest,
    };
    let result = answer_resolve_typed(&resolve).expect("the request is valid");
    let point = &result.points[0];
    assert_eq!(point.time.frame, "-24000");
    assert_eq!(point.elapsed_seconds.numerator, "-1");
    assert_eq!(point.elapsed_seconds.denominator, "2");
    assert_eq!(point.nearest_frame.as_deref(), Some("-24000"));

    // The same request naming 0.5 gets the error the JSON request gets.
    let at_0_5 = TypedResolveRequest {
        version: "0.5".to_owned(),
        ..resolve.clone()
    };
    let error = answer_resolve_typed(&at_0_5).expect_err("bar 0 is not valid at 0.5");
    assert_eq!(error.version, "0.5");
    assert_eq!(error.field.as_deref(), Some("points[0].bar"));
    println!("{}", encode_answer(&Answer::Resolve(result)));

    // Frame -3,429 plus 3/7 is -3,428 4/7: bar 0, span 4, fraction 6/7.
    let (tempo, meter) = timeline();
    let locate = TypedLocateRequest {
        version: "0.6".to_owned(),
        tempo,
        meter,
        beat_grouping: vec![1, 1, 1, 1],
        sample_rate: 48_000,
        changes: Vec::new(),
        times: vec![TypedTime::Frame {
            frame: -3_429,
            remainder: Some(TypedFraction {
                numerator: 3,
                denominator: 7,
            }),
        }],
        divisions: vec![],
        frame_rounding: FrameRounding::Off,
    };
    let result = answer_locate_typed(&locate).expect("the request is valid");
    let point = &result.located[0].point;
    assert_eq!(point.coordinate.bar, 0);
    assert_eq!(point.coordinate.span, 4);
    assert_eq!(point.coordinate.fraction.numerator, "6");
    assert_eq!(point.coordinate.fraction.denominator, "7");
    assert_eq!(point.frames, ["-3429", "-3428"]);

    // The same request as JSON bytes gives the same result.
    let json = br#"{"version":"0.6","operation":"locate","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"times":[{"frame":"-3429","remainder":{"numerator":"3","denominator":"7"}}]}"#;
    let Ok(Answer::Locate(from_json)) = answer_any_encoded(json) else {
        panic!("the request is valid");
    };
    assert_eq!(from_json, result);
}
```

The resolve result printed by `main`: `{"kind":"resolve-result","version":"0.6","points":[{"coordinate":{"bar":0,"span":4,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"-24000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"-1","denominator":"2"},"frames":["-24000"],"nearestFrame":"-24000","divisions":[]}],"unavailableSpans":[]}`. This example was compiled and run against the library as it stands at this change; it is not a doc test (this file is not compiled by `cargo test`).

- **What the typed paths do not change.** `remainder`, `fraction` and the other unsigned values keep their types (`TypedFraction` is unsigned, so a negative remainder cannot be written). `TypedWindow`, `TypedCoordinate` and every other typed request are checked in the same order as before, and a value outside the position domain of the named version is refused exactly as the JSON request is.
- **Not in 0.6.** A pickup or origin field, a first bar number other than 1, more than 1,000 bars of pre-roll, tempo and meter maps (added by 0.7) and extracting the exact-arithmetic crate. The viewer is unchanged.

## Contract 0.7: tempo and meter maps

Contract 0.7 lets the tempo and the meter change part-way through the timeline. Every request of every operation may carry `changes`: at most 256 complete tempo, meter and beat-grouping definitions, each taking effect at the start of a bar of 2 or more and holding until the next one. The request's own tempo, meter and beat grouping hold from the start of time, through every bar before bar 1 and bar 1, up to the first change, so bar 1 is still frame 0 and nothing before bar 2 can change. A request without `changes`, or with an empty list, gets its 0.6 answer with the version changed. Time stays exact across a join: the start of a bar is the exact sum of the lengths before it, so it can fall between frames, and a duration in `bars`, `whole-notes` or `spans` is measured in its own unit through the map. The rules, the refusals and their order, the measures, the terminal window, the `unavailableSpans` runs and the `coincidence` classes are in [Tempo and meter maps](wire-reference.md#tempo-and-meter-maps-from-07) of the wire reference.

### The version gate

`ContractVersion::timeline_changes()` returns `true` for `0.7` and `0.8` and `false` for 0.1 to 0.6. It is the one place a version selects this behaviour: the decoder reads it, and so does the validation of every typed request, as the first value check. A typed request that names 0.1 to 0.6 with a non-empty `changes` gets exactly the error the JSON request gets (`invalid-field`, rule `unknown-field`, field `changes`), carrying that request's version. An empty `changes` is the same request at any version.

### Migrating Rust code: a source-breaking change

**This is a source-breaking change for Rust callers that build requests by struct literal.** The crates are unpublished and make no stability promise, so pin a commit. Code that builds a request adds one field; nothing else about an existing request changes.

| Type | Before 0.7 | From 0.7 |
|------|------------|----------|
| every typed request: `TypedGridRequest`, `TypedResolveRequest`, `TypedReexpressRequest`, `TypedLocateRequest`, `TypedOffsetRequest`, `TypedWindowRequest`, `TypedCountRequest`, `TypedPhaseRequest`, `TypedUnphaseRequest`, `TypedCoincidenceRequest` | no `changes` field | `changes: Vec<TypedChange>` (after `sample_rate`) |
| every decoded request (`timetravel_contract`: `GridRequest`, `ResolveRequest`, and the eight others) | no `changes` field | `changes: Vec<TimelineChange>` |
| `timetravel_contract::UnavailableSpan` (results) | `division`, `span`, `reason`, `frames_per_step` | also `first_bar: Option<i64>` and `last_bar: Option<i64>` (`None` unless the request has changes) |
| `timetravel_contract::CoincidenceResult` (results) | the period members up to `period_spans` | also `period_bars` and `period_whole_notes` (`Option<Fraction>`, `Some` only for a request with changes) |

`TypedChange` (in `timetravel_engine::api`) is `{ bar: i64, tempo: TypedTempo, meter: TypedMeter, beat_grouping: Vec<u64> }`: `bar` is the `at.bar` of the wire entry, and the other members are the typed tempo, meter and beat grouping you already use. The decoded form, `TimelineChange { bar: WholeNumber, tempo: Tempo, meter: Meter, beat_grouping: Vec<WholeNumber> }`, is what the decoder fills (and leaves empty below 0.7). The new limits are `timetravel_contract::limits::CHANGES_PER_REQUEST` (256) and `UNAVAILABLE_ENTRIES` (10,000).

The edits most callers need:

1. **A struct literal of a typed or decoded request.** Add the field; an empty vector is the request you had.

   ```rust
   // before
   let request = TypedGridRequest { version, tempo, meter, beat_grouping, sample_rate, start_bar, bar_count, divisions, frame_rounding };
   // after
   let request = TypedGridRequest { version, tempo, meter, beat_grouping, sample_rate, changes: Vec::new(), start_bar, bar_count, divisions, frame_rounding };
   ```

   Forty-eight struct literals in this workspace (counted as added `changes: Vec::new()` lines) changed the same way: the engine's examples, the contract's decoder and fixtures, the tests, the command line tool's support code, the viewer's settings and the measurement crate. The recorded-response lookup of the viewer keys on a request that names 0.1, which cannot carry `changes`, and ignores it.

2. **Using changes.** Name version `"0.7"` and give the changes in ascending bars from 2; each is complete (a tempo, a meter and a grouping that adds up to that meter's numerator).

   ```rust
   changes: vec![TypedChange {
       bar: 3,
       tempo: TypedTempo { value: "90".to_owned(), note: CountedNote::Quarter, dotted: false },
       meter: TypedMeter { numerator: 7, denominator: 8 },
       beat_grouping: vec![3, 2, 2],
   }],
   ```

3. **Code that reads a result.** An `unavailable_spans` entry of a request with changes is a run of bars (`first_bar` to `last_bar`, inclusive) and the list may hold up to 10,000 entries; without changes both members are `None` and the list is the one you had. A `CoincidenceResult` has `period_bars` or `period_whole_notes` when the cycles are all in `bars` or all in `whole-notes` and the request has changes. A `cycle_frames` (`phase`, `unphase`) is `None` over a map for a cycle that is not in `frames` or `seconds`.

**Where the map lives.** The map of segments (`TimelineMap`, in `timetravel_engine::timeline`) is **internal**, like `Timeline` and `BarLayout`: the consumer API has `changes` and nothing else of it, and it is not a stable type. A request builds the map from its own definition and its changes, so the answer to a request never depends on state outside it.

### Worked example: `resolve` across a join

140 quarter-note BPM in 4/4 grouped 2+2 for bars 1 and 2, then 90 quarter-note BPM in 7/8 grouped 3+2+2 from bar 3, at 48 kHz. Bar 3 starts at 1,152,000/7 = frame 164,571 with remainder 3/7, a remainder and not a rounded frame, and bar 0 is laid out with the first definition (frame −82,286 with remainder 2/7). A typed request that names 0.6 and carries the change gets the 0.6 error, and the JSON request gives the same result as the typed one.

```rust
use timetravel_contract::{Answer, encode_answer};
use timetravel_engine::api::{
    TypedChange, TypedCoordinate, TypedFraction, TypedMeter, TypedResolveRequest, TypedTempo,
    answer_any_encoded, answer_resolve_typed,
};
use timetravel_engine::generator::FrameRounding;
use timetravel_engine::timeline::CountedNote;

fn tempo(value: &str) -> TypedTempo {
    TypedTempo {
        value: value.to_owned(),
        note: CountedNote::Quarter,
        dotted: false,
    }
}

fn coordinate(bar: i64, span: u64) -> TypedCoordinate {
    TypedCoordinate {
        bar,
        span,
        fraction: TypedFraction {
            numerator: 0,
            denominator: 1,
        },
    }
}

fn main() {
    // 140 quarter-note BPM in 4/4 grouped 2+2 for bars 1 and 2, then 90 quarter-note BPM in 7/8
    // grouped 3+2+2 from bar 3.
    let request = TypedResolveRequest {
        version: "0.7".to_owned(),
        tempo: tempo("140"),
        meter: TypedMeter {
            numerator: 4,
            denominator: 4,
        },
        beat_grouping: vec![2, 2],
        sample_rate: 48_000,
        changes: vec![TypedChange {
            bar: 3,
            tempo: tempo("90"),
            meter: TypedMeter {
                numerator: 7,
                denominator: 8,
            },
            beat_grouping: vec![3, 2, 2],
        }],
        points: vec![coordinate(3, 1), coordinate(0, 1)],
        divisions: vec![],
        frame_rounding: FrameRounding::Off,
    };
    let result = answer_resolve_typed(&request).expect("the request is valid");

    // Bar 3 starts at 1,152,000/7 = frame 164,571 with remainder 3/7: a remainder, not a rounded frame.
    let join = &result.points[0].time;
    assert_eq!(join.frame, "164571");
    assert_eq!(join.remainder.numerator, "3");
    assert_eq!(join.remainder.denominator, "7");
    // Bar 0 is laid out with the request's own definition (the first segment).
    assert_eq!(result.points[1].time.frame, "-82286");

    // A request that names 0.6 and carries changes gets the error of the JSON request.
    let at_0_6 = TypedResolveRequest {
        version: "0.6".to_owned(),
        ..request.clone()
    };
    let error = answer_resolve_typed(&at_0_6).expect_err("changes is not defined at 0.6");
    assert_eq!(error.version, "0.6");
    assert_eq!(error.field.as_deref(), Some("changes"));
    assert_eq!(error.rule.as_deref(), Some("unknown-field"));

    // The same request as JSON bytes gives the same result.
    let json = br#"{"version":"0.7","operation":"resolve","tempo":{"value":"140","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[2,2],"sampleRate":48000,"changes":[{"at":{"bar":3},"tempo":{"value":"90","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[3,2,2]}],"points":[{"bar":3,"span":1,"fraction":{"numerator":"0","denominator":"1"}},{"bar":0,"span":1,"fraction":{"numerator":"0","denominator":"1"}}]}"#;
    let Ok(Answer::Resolve(from_json)) = answer_any_encoded(json) else {
        panic!("the request is valid");
    };
    assert_eq!(from_json, result);
    println!("{}", encode_answer(&Answer::Resolve(result)));
}
```

The result printed by `main`: `{"kind":"resolve-result","version":"0.7","points":[{"coordinate":{"bar":3,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"164571","remainder":{"numerator":"3","denominator":"7"}},"elapsedSeconds":{"numerator":"24","denominator":"7"},"frames":["164571","164572"],"divisions":[]},{"coordinate":{"bar":0,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"-82286","remainder":{"numerator":"2","denominator":"7"}},"elapsedSeconds":{"numerator":"-12","denominator":"7"},"frames":["-82286","-82285"],"divisions":[]}],"unavailableSpans":[]}`. This example was compiled and run against the library as it stands at this change (as a project outside the workspace); it is not a doc test (this file is not compiled by `cargo test`).

- **The limit to know about.** With several different rational tempos a bar start's remainder can pass 2^127 − 1; the output is then `unrepresentable-value` (never an approximation), as [An accumulated remainder can be unrepresentable](wire-reference.md#an-accumulated-remainder-can-be-unrepresentable) explains. Ordinary tempos (120, 133.5, 400/3) are nowhere near it.
- **Not in 0.7.** Tempo ramps, sample-rate changes, a change before bar 2 (a count-in at another tempo), a change inside a bar, differently anchored cycles in `coincidence`, and a viewer that sends `changes`. The viewer is unchanged and still sends 0.1 decimal requests. (The exact arithmetic was moved into its own crate, `timetravel-exact`, in the delivery after 0.7, with no change to any answer; see [The exact-arithmetic crate](#the-exact-arithmetic-crate).)

## Contract 0.8: pulse trains

Contract 0.8 adds two operations, `pulses` and `pulse-count`, for a regular train of pulses: pulse *k* is the instant one cycle length times *k* from an anchor, in the measure of the cycle length's unit (elapsed time, whole notes, bars or spans), with a negative cycle index before the anchor. `pulses` lists the pulses in a half-open range of whole frames (at most 10,000, ascending in exact time, each with its exact time, its coordinate and its `cycle`), and `pulse-count` says how many there are, without building them. The rules, the order of the checks and the limits are in the [wire reference](wire-reference.md#pulse-trains-from-08). Contract 0.8 changes no existing request, result, error or limit, and it adds no field to any existing struct: a request that names 0.1 to 0.7 keeps its answer, and a 0.8 request of any of the ten earlier operations is its 0.7 answer with the version `"0.8"`.

### The entries

All of them are in `timetravel_engine::api`; the decoded requests (`PulsesRequest`, `PulseCountRequest`), the results (`PulsesResult`, `PulseCountResult`) and the part `PulsePosition` are in `timetravel_contract`.

| Entry | Takes | Returns | Use it when |
|-------|-------|---------|-------------|
| `answer_pulses_typed(&TypedPulsesRequest)` | A `pulses` request built in Rust | `Result<PulsesResult, ContractError>` | You build `pulses` requests in code: the path a scheduler uses to lay out a click or a trigger train |
| `answer_pulse_count_typed(&TypedPulseCountRequest)` | A `pulse-count` request built in Rust | `Result<PulseCountResult, ContractError>` | You size a window before you ask for its pulses |
| `answer_pulses(&PulsesRequest)`, `answer_pulse_count(&PulseCountRequest)` | A request read by `timetravel_contract::decode_any_request` | The matching result | You hold the decoded request of a known operation |
| `answer_any_encoded(&[u8])`, `answer_any(&AnyRequest)` | JSON text, or a decoded request of any operation | `Result<Answer, ContractError>` | You hold JSON text, or do not know the operation in advance (`Answer::Pulses` and `Answer::PulseCount`) |

The typed requests follow `TypedPhaseRequest` and `TypedWindowRequest`. Every field is given, there is no `Default`, and they carry the timeline fields of `TypedGridRequest` (`version`, `tempo`, `meter`, `beat_grouping`, `sample_rate`, with the same types and rules) and `changes`:

| Field | Type | Allowed |
|-------|------|---------|
| `version` | `String` | `"0.8"`. An earlier version is refused with the exact error a JSON request of that version that names the operation gets (`unknown-field` at `operation` for 0.1, otherwise `allowed-value` at `operation`, with that version's own message, byte for byte the answer to any other unknown name) |
| `changes` | `Vec<TypedChange>` | As in every 0.7 request; empty for none |
| `cycle_length` | `TypedCycleLength` (the existing type, unchanged) | `{ amount: TypedFraction, unit: DurationUnit }`: an amount above zero in any terms and `Frames`, `Seconds`, `WholeNotes`, `Bars` or `Spans`. **This is the wire member `cycleLength`**, with the same errors at the same paths (`cycleLength.amount.numerator`, `cycleLength.unit`). The wire reference calls it the period; the "period" of `periodFrames` and its relatives in a `coincidence` result is another thing |
| `anchor` | `TypedInstant` | **Always given**: a typed request has no default. The wire default, bar 1, span 1, fraction 0 (frame 0), applies only to a JSON request that leaves `anchor` out. A coordinate, a frame with a remainder, or seconds, as in `TypedPhaseRequest` |
| `window` | `TypedWindow` | As for `window`: `{ first_frame: i128, end_frame_exclusive: i128 }` |
| `assign` | `Assign` | `Assign::Time` (the wire default) or `Assign::NearestFrame` (which also puts `nearest_frame` on every pulse) |
| `frame_rounding` (`TypedPulsesRequest` only) | `FrameRounding` | `Off` or `Nearest`. `pulse-count` has no such field, as its wire form has no `frameRounding` |

There is no `divisions` field: a pulse has no divisions. A `PulsePosition` is `{ coordinate, time, elapsed_seconds, frames, nearest_frame: Option<String>, cycle: String }`; `cycle` is the cycle index as canonical signed decimal text, and a `PulsesResult` is `{ version, window, positions: Vec<PulsePosition> }` (there is no `unavailable_spans`). A `PulseCountResult` is `{ version, window, count: String }`. The limit is `timetravel_contract::limits::PULSES` (10,000); a request over it is `limit-exceeded`, limit `pulses`, with no `field` and a suggestion that names the count (the engine's `LimitName` holds only the narrow input limits, and does not change).

### The version gate

`ContractVersion::operations()` returns the twelve names of `Operation::ALL_0_8` for `0.8` and, unchanged, the ten of `Operation::ALL` for 0.4 to 0.7 (and the three, five and one of 0.2, 0.3 and 0.1). The other three gates (`tempo_forms()`, `position_domain()` and `timeline_changes()`) give a 0.8 request what they give a 0.7 request: a ratio tempo, signed positions and `changes`. The decoder, the typed check and the message of an unknown operation all read `operations()`, so a request that names `pulses` at 0.2 to 0.7 gets that version's message, byte for byte the answer to any other unknown name.

### Migrating Rust code: a source-breaking change

**This is a source-breaking change for Rust callers that match on three public enums.** The crates are unpublished and make no stability promise, so pin a commit. Nothing about an existing request or result changes.

| Item | Before 0.8 | From 0.8 |
|------|------------|----------|
| `timetravel_contract::Operation` | ten variants | also `Pulses` and `PulseCount` (a `match` that names every variant needs two arms or a wildcard). `Operation::ALL` stays the ten names of 0.4 to 0.7 and the new `Operation::ALL_0_8` holds the twelve; `Operation::from_name` and `as_str` know all twelve |
| `timetravel_contract::AnyRequest` | ten variants | also `Pulses(PulsesRequest)` and `PulseCount(PulseCountRequest)` |
| `timetravel_contract::Answer` | ten variants | also `Pulses(PulsesResult)` and `PulseCount(PulseCountResult)` (`kind` `"pulses-result"` and `"pulse-count-result"`) |
| `SUPPORTED_VERSIONS` | `[&str; 7]` | `[&str; 8]`, ending `"0.8"`. A caller that writes the array type breaks; one that iterates it, or calls `.as_slice()`, does not |
| `LATEST_VERSION`, `ContractVersion::latest()` | `"0.7"` | `"0.8"` |
| `AnswerOutcome`, `Outcome`, `LimitName` | | **Unchanged.** `Outcome` is still the grid result or an error and never gains an operation variant, so the viewer compiles as before; the new answers travel as `Answer` |

**`Operation::ALL` is intentionally still the ten legacy operations** (the set of 0.4 to 0.7, in the order of the 0.4 to 0.7 `allowed-value` message). It is not "every operation of the latest version", and it stays ten so that existing callers, and the unknown-operation answers of 0.2 to 0.7 that list it, do not change. A caller that enumerates the operations a version defines should use the version-specific set: `ContractVersion::operations()` for any supported version, or `Operation::ALL_0_8` for the twelve of 0.8. A loop over `Operation::ALL` compiles unchanged and silently leaves out `pulses` and `pulse-count`.

No field is added to any existing request or result struct, so there is no struct-literal change like the one of 0.7. A message that was the answer to an unsupported version now lists eight versions: the `supportedVersions` of an `unsupported-version` error is `["0.1",…,"0.8"]` and its message ends "Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.", and a request that names `"0.8"` is answered; `"0.9"` is the example that stays unsupported.

The edits most callers need:

1. **A `match` on `Operation`, `AnyRequest` or `Answer`.** Add the two arms, or a wildcard.
2. **Code that writes `[&str; 7]` for the supported versions.** Use `SUPPORTED_VERSIONS.as_slice()`, or `&[&str; 8]`.
3. **Using the operations.** Name version `"0.8"`; the example below is the rustdoc example of `answer_pulses_typed`, which is compiled and run as a test.

### Worked example: a pulse every three eighth notes

A pulse every 3/8 of a whole note at 120 quarter-note BPM, 4/4 and 48 kHz, from bar 1: a whole note is 96,000 frames, so the pulses are 36,000 frames apart and the window [0, 144,000) holds four, at frames 0, 36,000, 72,000 and 108,000, cycles 0 to 3. The fourth is past the bar line: bar 2, span 1, half way through it.

```rust
use timetravel_contract::{Assign, DurationUnit};
use timetravel_engine::api::{
    TypedCoordinate, TypedCycleLength, TypedFraction, TypedInstant, TypedMeter,
    TypedPulsesRequest, TypedTempo, TypedWindow, answer_pulses_typed,
};
use timetravel_engine::generator::FrameRounding;
use timetravel_engine::timeline::CountedNote;

let request = TypedPulsesRequest {
    version: "0.8".to_owned(),
    changes: Vec::new(),
    tempo: TypedTempo { value: "120".to_owned(), note: CountedNote::Quarter, dotted: false },
    meter: TypedMeter { numerator: 4, denominator: 4 },
    beat_grouping: vec![1, 1, 1, 1],
    sample_rate: 48_000,
    cycle_length: TypedCycleLength {
        amount: TypedFraction { numerator: 3, denominator: 8 },
        unit: DurationUnit::WholeNotes,
    },
    anchor: TypedInstant::Coordinate(TypedCoordinate {
        bar: 1,
        span: 1,
        fraction: TypedFraction { numerator: 0, denominator: 1 },
    }),
    window: TypedWindow { first_frame: 0, end_frame_exclusive: 144_000 },
    assign: Assign::Time,
    frame_rounding: FrameRounding::Off,
};
let Ok(result) = answer_pulses_typed(&request) else {
    panic!("the request is valid");
};
let frames: Vec<&str> = result.positions.iter().map(|pulse| pulse.time.frame.as_str()).collect();
let cycles: Vec<&str> = result.positions.iter().map(|pulse| pulse.cycle.as_str()).collect();
assert_eq!(frames, ["0", "36000", "72000", "108000"]);
assert_eq!(cycles, ["0", "1", "2", "3"]);
assert_eq!(result.positions[3].coordinate.bar, 2);
```

The same request as JSON (`"operation":"pulses"` with `cycleLength` and `window` as in the [wire reference example](wire-reference.md#pulse-trains-from-08)) gives the same result through `answer_any_encoded`, the command line tool and the bridge.

- **Not in 0.8.** A train that changes its cycle length, several trains in one request, pulses beyond the ends of the timeline, and a viewer that sends `pulses` (the viewer is unchanged and still sends 0.1 decimal requests).

## The exact-arithmetic crate

Since delivery B5 the exact arithmetic that the engine uses lives in a crate of its own, `timetravel-exact` (`crates/timetravel-exact`, library name `timetravel_exact`). It adds, subtracts, multiplies and divides fractions **exactly**: no floating-point numbers, no silent rounding, no wrap-around, no panic. A fraction is always kept in lowest terms. It knows nothing about music: it has no tempo, meter or bar in it. The engine builds the timeline on top of it, and so can another Rust program that needs exact fractions. Moving it changed no answer: every recorded answer of contract 0.1 to 0.7 is unchanged.

There are two kinds of number:

- `ExactFraction`: a fraction of two checked 128-bit integers. Use it for a result you keep or hand on.
- `Num`: a fraction with no size limit, for the steps in between. It stays in the 128-bit form while that is enough and switches by itself to a wider form when a step needs it. You turn it back into an `ExactFraction` with `to_fraction` when you want the answer.

### The size bound, on results only

`MAX_MAGNITUDE` is `2^127 - 1`. It limits the numerator and the denominator of each **reduced output**, a value that leaves the crate as an `ExactFraction`. It is **never** applied to an intermediate: a wide intermediate alone never refuses. For example `(2^129 - 4) / 8` is answered, because its reduced result, `(2^127 - 1) / 2`, fits, even though the number before the division did not. In the engine this is the rule behind the error `unrepresentable-value`.

### Two tiers

**The stable tier** is what a caller should use. It is exactly:

| Item | What it offers |
|---|---|
| `MAX_MAGNITUDE: i128` | `2^127 - 1`, the bound on a reduced result |
| `ExactError` | `Overflow`, `DivisionByZero`, `Negative` (`Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`; not `#[non_exhaustive]`) |
| `ExactFraction` | `new`, `from_integer`, `numerator`, `denominator`, `is_zero`, `is_integer`, `floor`, `ceil`, `nearest`, `checked_add`, `checked_sub`, `checked_mul`, `checked_div`; `Ord`, `PartialOrd`, `Hash`, `Copy`, `Clone`, `Debug`, `PartialEq`, `Eq` |
| `Num` | `from_integer`, `from_fraction`, `plus`, `minus`, `times`, `divided_by`, `negated`, `floor`, `ceil`, `compare`, `is_zero`, `is_negative`, `gcd`, `lcm`, `to_fraction`; `Display`, `Clone` (and `Debug`, `PartialEq`, `Eq`). Never refused for size; only `to_fraction` judges the bound |

**The support tier** is public only because the engine, another crate, needs it. It is hidden from the crate's generated documentation, each item is marked "Support tier" in the source, and there is **no promise about it: it may change in any commit**. Do not use it. It is `FramePosition`, `SplitTime`, `WIDE_FORCED`, and the `Num` methods `from_split_time`, `to_split_time`, `floor_u64`, `floor_i64`, `ceil_u64`, `ceil_i64` and `distance`. (`SplitTime` and `FramePosition` travel with the crate because `Num` converts to and from `SplitTime`; the engine's own timeline items stayed in the engine.)

### Stability policy

1. The crate is **pre-1.0**. Use it by path or by git revision **inside this repository family only**. It is not published to any registry (`publish = false`), and there is **no semver promise** to third parties.
2. The stable tier changes only with an **owner-approved entry** in [Exact crate changes](#exact-crate-changes) below, together with a migration note. Its **behaviour** is frozen by the crate's tests and by the recorded 0.1 to 0.7 answers: exactness; the floor and nearest rules (an exact half goes to the later value); the `2^127 - 1` bound on reduced results only; and "a wide intermediate alone never refuses".
3. The support tier may change without notice. `ExactError` gains a variant only as a stable-tier change (it is not `#[non_exhaustive]`, so a new variant would break an exhaustive `match`).
4. The `force-wide` feature is a test and measurement switch, not part of the API. It makes every operation try the wide path first. A shipped build never enables it.
5. Rust 1.93 (`rust-version`), edition 2024, as the rest of the workspace.

### When an operation fails

Two different things can make an operation return `Err`, and they are kept apart here as in the crate's documentation and in its test `tests/failure_conditions.rs`: an **operation fault** (a division by zero, or a negative operand where a positive one is needed; it does not depend on size) and the **size bound** above (which applies only when a value becomes an output).

`Num`, read from the code:

| Operation | Returns | Can it fail before `to_fraction`? | Error and condition |
|---|---|---|---|
| `from_integer`, `from_fraction`, `compare`, `is_zero`, `is_negative` | a plain value | no | infallible |
| `plus`, `minus`, `times`, `negated`, `floor`, `ceil` | `Result` | **no input makes them fail in this version** | The `Result` is kept for the arithmetic's own checked steps. A 128-bit overflow is taken over by the wide form, so there is no size refusal here. Handle the `Result`; an `Ok` says nothing about the bound |
| `divided_by` | `Result` | **yes** | `DivisionByZero` when the divisor is zero (checked first) |
| `gcd`, `lcm` | `Result` | **yes** | `Negative` when either operand is negative (checked first); `DivisionByZero` when either is zero; never for size |
| `to_fraction` | `Result` | this is the size bound itself | `Overflow` when the reduced numerator or denominator exceeds `MAX_MAGNITUDE`. The only size refusal in `Num`'s stable API |

`ExactFraction`, the bounded type (its results are outputs, so the bound applies to them):

| Operation | Error and condition |
|---|---|
| `new` | `DivisionByZero` for a zero denominator; `Overflow` for a part of magnitude `2^127` (`i128::MIN`) |
| `from_integer` | `Overflow` for `i128::MIN` |
| `checked_add`, `checked_sub`, `checked_mul` | `Overflow` when the **reduced** result is beyond the bound (a wide intermediate alone is not refused) |
| `checked_div` | `DivisionByZero` for a zero divisor; otherwise as above |
| `ceil`, `nearest` | `Overflow` only if the result would leave the `i128` range, which cannot happen for a value inside the bound |
| `numerator`, `denominator`, `is_zero`, `is_integer`, `floor` | infallible |

**A refusal can depend on the sequence of numbers.** Whether a result is refused depends on the numbers combined and on which components are asked for. Example from the engine's tempo maps: with one 4/4 bar per segment at 48,000 Hz and one-decimal tempos 100.0, 100.1, ... the start of bar 18 is answered exactly and the start of bar 19 is refused (its elapsed seconds need a numerator above 2^127 - 1), while a map of 256 changes that alternates 100.0 and 100.1 answers bar 257. 256 changes is an input limit; where the refusal begins depends on the tempo sequence, not on the number of changes. Which component is asked for matters too: the sum of those bar lengths taken as one reduced fraction is already refused after 16 terms, earlier than the position, which is answered as a whole frame, a remainder and elapsed seconds, each judged on its own (the crate's `tests/failure_conditions.rs` pins both).

### Using the exact crate from another Rust program

Add the crate by path (replace `/path/to/TimeTravel` with the folder of your checkout), or by git revision once a commit has been pushed (see [Getting the crates from the private repository](#getting-the-crates-from-the-private-repository); the revision is still a placeholder there):

```toml
[dependencies]
timetravel-exact = { path = "/path/to/TimeTravel/crates/timetravel-exact" }
```

It brings one dependency of its own, `num-bigint`, pinned to exactly 0.5.1. The program below uses the stable tier only, checks its own results and prints three lines. It is the file `crates/timetravel-exact/examples/downstream.rs`: run it with `cargo run -p timetravel-exact --example downstream`. The same file is the crate's documentation test, and `scripts/verify-exact-example.sh` (step 3d of `scripts/check.sh`) builds it offline as a standalone package whose only dependency is `timetravel-exact`.

```rust
use timetravel_exact::{ExactError, ExactFraction, Num};

fn main() -> Result<(), ExactError> {
    // 400/3 quarter notes a minute at 48 kHz: frames per quarter = 60 * 48000 / (400/3).
    let tempo = ExactFraction::new(400, 3)?;
    let frames_per_minute = ExactFraction::from_integer(60 * 48_000)?;
    let per_quarter = frames_per_minute.checked_div(tempo)?;
    assert_eq!(
        (per_quarter.numerator(), per_quarter.denominator()),
        (21_600, 1)
    );
    println!("frames per quarter: {}", per_quarter.floor());
    // Exact, never float: 1/3 + 1/6 = 1/2.
    let half = ExactFraction::new(1, 3)?.checked_add(ExactFraction::new(1, 6)?)?;
    assert_eq!((half.numerator(), half.denominator()), (1, 2));
    println!("1/3 + 1/6 = {}/{}", half.numerator(), half.denominator());
    // A wide intermediate is fine; only a reduced result beyond 2^127 - 1 is refused.
    let wide = Num::from_integer(i128::MAX).times(&Num::from_integer(4))?;
    assert!(wide.to_fraction().is_err()); // 2^129 - 4: beyond the bound as an output
    let back = wide.divided_by(&Num::from_integer(8))?; // i128::MAX / 2: fits
    assert!(back.to_fraction().is_ok());
    println!("wide intermediate refused as an output, reduced result kept: true");
    Ok(())
}
```

Output:

```text
frames per quarter: 21600
1/3 + 1/6 = 1/2
wide intermediate refused as an output, reduced result kept: true
```

### Exact crate changes

The log of changes to the stable tier of `timetravel-exact`. An entry needs the owner's approval and carries a migration note. The support tier is not logged.

| Delivery | Change | Migration |
|---|---|---|
| B5 | The crate is introduced. Its stable tier is the one listed above, and it is documented here and in the crate. No answer of any contract version changed. | See the next note. |

**Migration note: `timetravel_engine::exact` no longer exists.** That module was documented as internal (see [What is internal](#what-is-internal)), so this is not a break of the consumer API, but a program that reached into it must change. Use `timetravel_exact` instead, and add it to your `Cargo.toml` as shown above. The names that moved to it are `ExactFraction`, `FramePosition`, `SplitTime`, `Num`, `ExactError`, `MAX_MAGNITUDE` and `WIDE_FORCED`; of these only `ExactFraction`, `Num`, `ExactError` and `MAX_MAGNITUDE` are the stable tier, the rest are the support tier. `BarLayout`, `Location`, `coprime_count`, `coprime_count_by_primes` and `distinct_prime_factors`, which used to sit in the same module, are now `timetravel_engine::layout` and `timetravel_engine::coprime`; they are still internal. `timetravel-engine` has no re-export of the new crate. The engine's `force-wide` feature still exists and forwards to the crate's.

## Compatibility and toolchain

- **Contract.** The messages are contract versions 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7 and 0.8; how versions may change is in [Version negotiation](wire-reference.md#version-negotiation). A request names one exact version. Contract 0.5 changes only the tempo spelling (see [Contract 0.5: an exact rational tempo](#contract-05-an-exact-rational-tempo)), contract 0.6 only the positions a request may name and a result may carry (see [Contract 0.6: positions before bar 1](#contract-06-positions-before-bar-1)), contract 0.7 only the optional `changes` member and what it implies (see [Contract 0.7: tempo and meter maps](#contract-07-tempo-and-meter-maps)) and contract 0.8 only the two operations `pulses` and `pulse-count` (see [Contract 0.8: pulse trains](#contract-08-pulse-trains)); every 0.1 to 0.7 request keeps its answer, including every refusal of a zero or negative bar, a signed frame and a time before bar 1 at 0.1 to 0.5, `changes` at 0.1 to 0.6 being an unknown field, and `pulses` or `pulse-count` at 0.1 to 0.7 being refused as an unknown field (0.1) or an operation outside that version's set (0.2 to 0.7, byte for byte the answer to any other unknown name). The one change to an existing answer is the list of supported versions in an `unsupported-version` error, which gains `0.8`; a request that names `"0.8"` is now answered, and `"0.9"` is the example of an unsupported version.
- **0.1, 0.2 and 0.3 behaviour is unchanged for the frozen records and their replays,** with one documented exception. The frozen records are `fixtures/compat/outcomes-0-1.tsv` (the 29 raw inputs, the grid and viewer fixtures, the 821 matrix requests and the oversized request), `fixtures/compat/outcomes-0-2.tsv` with `generated-0-2.jsonl` (the 0.2 operation fixtures, the raw cases 0.2 added, the 20 inverse coordinates as `resolve` requests and about 400 generated `resolve` and `reexpress` requests) and `fixtures/compat/outcomes-0-3.tsv` with `generated-0-3.jsonl` (the 0.3 fixtures, the 20 inverse pairs as `locate` requests and a seeded `locate` and `offset` set), each captured from the unchanged build of the release before, before any source change of the next. The design is that every request in them gets the recorded answer from the new dispatcher on all three interfaces (errors by exact text, results by byte length and SHA-256), and that the specified replays, which rewrite the version to `"0.4"`, give the recorded answer with only the `version` field changed: `"0.4"` where the request's version was identified, `"0.1"` for an error found before it was. The requests that name an operation 0.4 newly recognizes (the 0.3 request that names `phase`, and the ones that name `locate` or `offset`) are excluded from the rewrite and verified unchanged under their own version. This is evidence about those records and replays, not a proof for every possible request, and **the result of the compatibility tests for this release is in the Build and Test record, not in this guide** (pending). The exception is a request with a well-formed but unsupported version (`"99.0"`, `"0.8"`, `"0.9"`): its error lists the supported versions, now `["0.1","0.2","0.3","0.4","0.5","0.6","0.7"]`, and its message ends `Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7.`, because 0.7 is now supported (the list ended at 0.6 in contract 0.6, at 0.5 in contract 0.5 and at 0.4 before). `fixtures/raw/version-99-0.json` and `fixtures/raw/unsupported-version-0-9.json` are the only live fixtures whose answer is a list change, and at 0.6 one more live fixture, `fixtures/contract-0.5/raw/tempo-ratio-at-0-6.json`, was retargeted from `"0.6"` to `"0.7"` (its original request, which a 0.6 build now answers, is kept in `fixtures/contract-0.6/grid/`), and at 0.7 that fixture and `fixtures/contract-0.6/raw/version-0-7-is-unsupported.json` were retargeted from `"0.7"` to `"0.8"` (the original requests, which a 0.7 build now answers with the 0.6 answer and the version `0.7`, are kept in `fixtures/contract-0.7/grid/`); the recorded lines of the frozen records that hold that answer are compared exactly with the expected updated text, never rewritten. **Every well-formed unsupported version gets that list**, with the envelope version `"0.1"`. `"0.9"` stays unsupported when a later version ships, but its supported list and message will then change. A request that names version `"0.5"`, `"0.6"` or `"0.7"` is the other difference by definition: the build before refused it as an unsupported version, and this build answers it. The frozen 0.4 record (`fixtures/compat/outcomes-0-4.tsv` with `generated-0-4.jsonl`, captured from the unchanged 0.4 code before any 0.5 edit) is replayed with the version rewritten to `"0.5"` and gives the recorded answer with only the version changed, for every request except the four it lists as not replayed. **The compatibility replay of 0.7 is two checks, never one.** Every recorded request of the five frozen records and of the frozen 0.6 baseline (`fixtures/compat/outcomes-0-6.tsv` with `generated-0-6.jsonl`, captured from the unchanged 0.6 build before any 0.7 edit) is sent as written and must give the recorded answer; and each request that names its own version once is sent again naming `"0.7"` and must give the recorded answer with only the version written back. The lines that cannot equal their record are in five classes, each counted apart with an explicit expected response: **L** (the supported-version lists), **A** (the probes that named 0.7), **G** (the lines that name an operation or field their own version did not know), **P** (the 54 position-domain refusals of 0.6, compared with their 0.6 expected outcomes) and **C** (the 30 probes that carry `changes`: the exact 0.6 `unknown-field` as written, and an explicit 0.7 response each). They are described in `fixtures/compat/README.md`.
- **`window`, `count`, `phase`, `unphase` and `coincidence` belong to 0.4.** A 0.1 request that names any operation gets `unknown-field` on `operation`. A 0.2 request that names one of them (with or without that operation's fields) gets the exact 0.2 error: `allowed-value` on `operation` with "Operation must be one of grid, resolve or reexpress." A 0.3 request that names one gets `allowed-value` with "Operation must be one of grid, resolve, reexpress, locate or offset." A 0.4 request that names an operation outside the ten gets `allowed-value` with the ten-name message of [Which version defines which operation](wire-reference.md#which-version-defines-which-operation). A 0.4 `grid`, `resolve`, `reexpress`, `locate` or `offset` request is the 0.3 request with the version `"0.4"` and gets the 0.3 answer with `"version":"0.4"`.
- **`locate` and `offset` belong to 0.3, and `operation` to 0.2.** A 0.2 request that names `locate` or `offset` gets the exact 0.2 error above; in a 0.1 request `operation` is an unknown field (`invalid-field`, rule `unknown-field`), even as `"grid"`.
- **The grid entries are grid-only and unchanged.** `answer_encoded`, `answer_typed`, `answer` and `timetravel_contract::decode_request` still answer and decode the grid; they refuse an encoded request that names another operation with `allowed-value` on `operation`. `Outcome`, `encode_outcome` and `decode_outcome` still cover the grid result and the error only, so a program written against them compiles as before (the viewer is unchanged); use `Answer`, `encode_answer` and `decode_answer` for the other results. **`Answer` itself gained two variants in 0.3 and five in 0.4, which breaks an exhaustive `match` on it.**
- **The error version.** An error carries the request's version once it was identified, so an error of a 0.4 request says `"0.4"` (for the grid too), while an error found before the version is known (an empty or malformed document, a bad version, a command line argument) says `"0.1"`. `CURRENT_VERSION` is still `"0.1"` and `LATEST_VERSION` is now `"0.8"`. Code that matched on an error's `version` should match on its `code` and `rule` instead.
- **Not in 0.4, kept for later decisions (no release dates).** MIDI ticks as an offset unit, a caller-chosen minimum step, pulse trains (added by 0.8), per-cycle anchors (so `coincidence` covers only cycles that share one anchor), window paging by a cursor, `count` per division, mixing `spans` with time cycles in an unequal grouping (`unit-mix`, lifted later without changing any 0.4 answer), elapsed-time phase beside span phase for a `spans` cycle, tempo and meter maps, a request-wide duration for `offset`, a quantize direction option, and audio playback and GPU work are outside 0.4.
- **The viewer is unchanged by 0.4.** It still sends 0.1 grid requests and reads grid results. The bridge module it loads changed again, and its browser evidence is unverified for 0.4 (see the checkpoint summary). The viewer worker rejects an answer larger than 8,388,608 UTF-16 code units, which any future viewer use of these operations must respect: a `window` of more than about 29,000 to 32,600 positions does not fit it (computed; see the [sizes](wire-reference.md#result-sizes-of-the-04-operations)).
- **Rust API.** The crates are at version 0.1.0 and unpublished (`publish = false`). They make no stability promise for the Rust API: names, types and signatures may change from one commit to the next, so pin a commit. This includes the entry points of contract 0.8 (`answer_pulses`, `answer_pulse_count` and their typed forms, `TypedPulsesRequest` and `TypedPulseCountRequest`): none is promised stable, and the three enums that gained variants in 0.8 are not `#[non_exhaustive]`, so a new variant breaks an exhaustive `match` (see [Contract 0.8: pulse trains](#contract-08-pulse-trains)). The one exception is the stable tier of `timetravel-exact`, which changes only by an owner-approved entry in [Exact crate changes](#exact-crate-changes) (inside this repository family, still with no promise to third parties).
- **The viewer is unchanged by 0.5.** It still sends 0.1 grid requests and writes decimal tempos, which keep every rule. Its recorded mode keys on the tempo text as written, so a ratio spelling is a different key from its decimal spelling. It is unchanged by 0.6 too: it still sends 0.1 decimal requests, and by 0.7 and 0.8 as well: it sends no `changes` and no `pulses`.
- **Rust toolchain.** The crates declare Rust 1.93 as their minimum (`rust-version`, edition 2024). They are verified with Rust 1.93.1 only, the toolchain this repository pins in `rust-toolchain.toml`.
- **Platform.** Built and verified on Apple-silicon macOS only; other systems are unverified.
- **Dependencies you pull in.** `serde` and `serde_json` (the crates ask for version `1`, so Cargo may resolve a newer 1.x release than the ones verified; TimeTravel is tested with serde 1.0.229 and serde_json 1.0.154, the versions the quickstart's lockfile holds), and `num-bigint` pinned to exactly 0.5.1.

## What is internal

These items are public only so that TimeTravel's own crates, tests and tools can reach them. They are not part of the consumer API and may change without notice:

- in `timetravel-engine`: the modules `input`, `operations`, `range`, `layout` and `coprime`; everything in `timeline` (`TimelineMap` included) and `generator` other than `CountedNote` and `FrameRounding`; `api::ValidatedRequest`, `api::answer_with` and `api::map_exact_error`; and the crate feature `force-wide`, a test and measurement switch (it forwards to the same feature of `timetravel-exact`). The module `exact` no longer exists: the exact arithmetic is the separate crate `timetravel-exact`, whose stable tier is documented in [The exact-arithmetic crate](#the-exact-arithmetic-crate) and whose support tier (`FramePosition`, `SplitTime`, `WIDE_FORCED` and a few `Num` methods) is internal in the same sense as this list;
- in `timetravel-contract`: the `fixtures` module and the recorded-response lookup (`RecordedSet`, `RecordedExample`, `RecordedSetError`, `RecordedSetErrorKind`); and the constructor functions of `ContractError`, such as `ContractError::version_format` and `ContractError::engine_failure`, with which TimeTravel builds its own errors (read an error through its fields instead);
- the `timetravel-cli` runner library (use the `timetravel` program), and the viewer and measurement crates.
