# TimeTravel integration guide

TimeTravel is an exact musical time-grid engine. Given a tempo, a meter, a sample rate and a range of bars, it answers which sample frames the bars, the beats and the subdivision ticks fall on, keeping every position as an exact fraction. You can use it three ways, and they give the same answer to the same request:

- as a **Rust library** (this guide starts there);
- as the **`timetravel` command line tool**: one JSON request on standard input, one JSON answer out;
- through the **WebAssembly bridge**, one JavaScript function, `handleRequest(text)`.

The messages themselves, contract version 0.1, are specified in the [wire reference](wire-reference.md), with the [JSON Schema files](schema/) beside it.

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

- **Origin.** Bar 1, beat 1: time 0, frame 0. Every position is measured from it.
- **Frame.** A sample frame: one time step of the audio across all its channels (one sample per channel at the same instant), so a sample rate of 48 kHz is 48,000 frames a second whatever the number of channels. Frames are numbered from the origin.
- **Beat span.** One part of a bar, as the meter's beat grouping divides it. 4/4 grouped 1+1+1+1 has four spans of one quarter note each; 6/8 grouped 3+3 has two spans of three eighth notes.
- **Division.** A whole number that splits every beat span into that many equal parts: division 5 gives fifths of each beat, division 6 sixths.
- **Tick (position).** A point where a division's part begins. A point that several divisions reach is one position that lists all of them: the start of each beat is reached by both 5 and 6.
- **Exact fraction.** A numerator and a denominator, written as decimal text and kept in lowest terms. TimeTravel never turns a time into a floating-point number: 1/12 of a second stays 1/12.
- **Remainder.** The part of a frame after a whole frame. A tick at frame 3,428 with remainder 4/7 lies four sevenths of the way from frame 3,428 to frame 3,429; it is reported with both frames, never rounded away.
- **Half-open range.** The frames of a range run from its first frame up to, but not including, its end frame. Two adjacent ranges therefore meet with no gap and no overlap, even when a bar line falls between two frames.
- **Nearest frame.** An optional extra (`frameRounding: "nearest"`): the whole frame closest to each position, an exact half going to the later frame. It never replaces the exact position.
- **Unavailable span.** A division too fine for a beat span, because its step would be shorter than one frame. It is reported, never dropped silently.

## The Rust API

The API is documented in rustdoc, with examples that are compiled and run as tests. In your project, `cargo doc --open` shows it with your dependencies.

### Which entry to use

All three entries are in `timetravel_engine::api`, and each returns `Result<GridResult, ContractError>`. They share the semantic validation: the version, each field's value in the fixed order, the derived values and the result size, so the same request gets the same answer from each. The JSON path also runs the decoder's input checks, which a typed request cannot fail: size, an empty input, UTF-8, JSON syntax and nesting, repeated keys, the root object, unknown and missing fields, JSON types, and integer spelling.

| Entry | Takes | Use it when |
|-------|-------|-------------|
| `answer_typed(&TypedGridRequest)` | A request built in Rust | You build requests in code. This is the main path. |
| `answer_encoded(&[u8])` | The bytes of one JSON request | You hold the JSON text, as the command line tool and the bridge do. |
| `answer(&GridRequest)` | A request read by `timetravel_contract::decode_request` | You decoded the JSON yourself, for example to look at it first. |

On the JSON path the encoded-request limits apply, as in the tool and the bridge: at most 1,048,576 bytes and 64 levels of nesting ([X1 in the wire reference](wire-reference.md#x1-the-encoded-request-limits-apply-to-the-librarys-encoded-path-too)). A typed request has no encoded form and is not subject to them.

### The typed request

`TypedGridRequest` has no `Default`: every field is given. Whole numbers are `u64`, and a value above a limit is refused with `limit-exceeded`, never wrapped.

| Field | Type | Allowed |
|-------|------|---------|
| `version` | `String` | `"0.1"` |
| `tempo.value` | `String` | Counted notes a minute as exact decimal text, such as `"120"` or `"133.3"`: at most 6 digits before and 6 after the point, not zero |
| `tempo.note` | `CountedNote` (`timetravel_engine::timeline`) | `Whole`, `Half`, `Quarter`, `Eighth`, `Sixteenth`, `ThirtySecond` |
| `tempo.dotted` | `bool` | Whether the counted note is dotted (on the wire, absent means `false`) |
| `meter.numerator` | `u64` | 1 to 32 |
| `meter.denominator` | `u64` | 1, 2, 4, 8, 16 or 32 |
| `beat_grouping` | `Vec<u64>` | The beat spans of a bar in notes of the denominator, each 1 or more, adding up to the numerator |
| `sample_rate` | `u64` | 1 to 1,000,000 frames a second |
| `start_bar` | `u64` | 1 to 1,000,000 |
| `bar_count` | `u64` | 1 to 10,000 |
| `divisions` | `Vec<u64>` | At most 64 entries, each 1 to 1,000,000; repeats are removed; empty is valid |
| `frame_rounding` | `FrameRounding` (`timetravel_engine::generator`) | `Off` (on the wire, the field left out) or `Nearest` |

The full rules, with every error each field can give, are in the [wire reference](wire-reference.md#the-request).

### Reading a result

A `GridResult` (`timetravel_contract`) holds `range`, `bars` (the ruler), `positions` (every tick, in ascending order) and `unavailable_spans`. Frame addresses and frame counts are `String`s in canonical decimal form, every fraction is a `Fraction` with string `numerator` and `denominator` in lowest terms, and bar, span and division numbers are `u64`. No value is above 2^127 − 1, so each string fits an `i128` or a `u128` (`str::parse::<u128>`) when you need arithmetic; keep the fraction, not a float, when you need exactness. The meaning of every field is in the [wire reference](wire-reference.md#the-result).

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

## Compatibility and toolchain

- **Contract.** The messages are contract version 0.1; how versions may change is in [Version negotiation](wire-reference.md#version-negotiation).
- **Rust API.** The crates are at version 0.1.0 and unpublished (`publish = false`). They make no stability promise for the Rust API: names, types and signatures may change from one commit to the next, so pin a commit.
- **Rust toolchain.** The crates declare Rust 1.93 as their minimum (`rust-version`, edition 2024). They are verified with Rust 1.93.1 only, the toolchain this repository pins in `rust-toolchain.toml`.
- **Platform.** Built and verified on Apple-silicon macOS only; other systems are unverified.
- **Dependencies you pull in.** `serde` and `serde_json` (the crates ask for version `1`, so Cargo may resolve a newer 1.x release than the ones verified; TimeTravel is tested with serde 1.0.229 and serde_json 1.0.154, the versions the quickstart's lockfile holds), and `num-bigint` pinned to exactly 0.5.1.

## What is internal

These items are public only so that TimeTravel's own crates, tests and tools can reach them. They are not part of the consumer API and may change without notice:

- in `timetravel-engine`: the modules `exact`, `input` and `range`; everything in `timeline` and `generator` other than `CountedNote` and `FrameRounding`; `api::ValidatedRequest`, `api::answer_with` and `api::map_exact_error`; and the crate feature `force-wide`, a test and measurement switch;
- in `timetravel-contract`: the `fixtures` module and the recorded-response lookup (`RecordedSet`, `RecordedExample`, `RecordedSetError`, `RecordedSetErrorKind`); and the constructor functions of `ContractError`, such as `ContractError::version_format` and `ContractError::engine_failure`, with which TimeTravel builds its own errors (read an error through its fields instead);
- the `timetravel-cli` runner library (use the `timetravel` program), and the viewer and measurement crates.
