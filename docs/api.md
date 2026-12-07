# TimeTravel integration guide

TimeTravel is an exact musical time-grid engine. Given a tempo, a meter, a sample rate and a range of bars, it answers which sample frames the bars, the beats and the subdivision ticks fall on, keeping every position as an exact fraction. Since contract version 0.2 it also answers two smaller questions about points you already have: where musical coordinates fall (`resolve`), and which frames the same instants are at other sample rates (`reexpress`). Since contract version 0.3 it answers two more: which musical coordinate a time is at, optionally with the nearest tick of some divisions and the exact distance to it (`locate`), and where a coordinate lands when moved by a signed duration (`offset`). You can use it three ways, and they give the same answer to the same request:

- as a **Rust library** (this guide starts there);
- as the **`timetravel` command line tool**: one JSON request on standard input, one JSON answer out;
- through the **WebAssembly bridge**, one JavaScript function, `handleRequest(text)`.

The messages themselves, contract versions 0.1, 0.2 and 0.3, are specified in the [wire reference](wire-reference.md), with the [JSON Schema files](schema/) beside it. Everything in this guide up to [Operations in contract 0.2](#operations-in-contract-02) is the grid, which is all that version 0.1 has and which has not changed.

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
- **Coordinate (from 0.2).** A musical address: a bar, a beat span within the bar and a fraction of that span, such as bar 1, span 1, 1/7. It is how a grid position is named, and `resolve` and `reexpress` take coordinates as input.
- **Resolve and re-express (from 0.2).** To resolve a coordinate is to find its exact time. To re-express a point is to give the same instant as a frame position at another sample rate: the instant is the same, and only the frame it is on changes with the rate.
- **Locate (from 0.3).** The inverse of resolve: to locate a time is to find its coordinate. A time exactly on a beat-span boundary belongs to the later span, with fraction 0.
- **Quantize and residual (from 0.3).** To quantize a time is to find the nearest tick of the divisions you name. A tie between two ticks goes to the later one. The residual is how far the time is from that tick, in frames: the time minus the tick, so positive when the time is late and negative when it is early.
- **Offset (from 0.3).** To move a coordinate by a signed duration in frames, seconds, whole notes, bars or beat spans, and read where it lands. A span is one unit whatever its length. A landing before the start of bar 1 is an error, never clamped to the start.

## The Rust API

The API is documented in rustdoc, with examples that are compiled and run as tests. In your project, `cargo doc --open` shows it with your dependencies.

### Which entry to use

All three entries are in `timetravel_engine::api`, and each returns `Result<GridResult, ContractError>`. They are the **grid** entries and are unchanged in contracts 0.2 and 0.3: they answer a grid request, and `answer_encoded` refuses an encoded request that names any other operation (`resolve`, `reexpress`, `locate` or `offset`) with `invalid-field`, rule `allowed-value`, on `operation`. For the other operations, and for a JSON request whose operation you do not know in advance, use the entries of [Operations in contract 0.2](#operations-in-contract-02) and [Operations in contract 0.3](#operations-in-contract-03). They share the semantic validation: the version, each field's value in the fixed order, the derived values and the result size, so the same request gets the same answer from each. The JSON path also runs the decoder's input checks, which a typed request cannot fail: size, an empty input, UTF-8, JSON syntax and nesting, repeated keys, the root object, unknown and missing fields, JSON types, and integer spelling.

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
| `version` | `String` | `"0.1"`, `"0.2"` or `"0.3"` (a 0.2 or 0.3 grid request is answered with the same `"version"`, otherwise the same) |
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

## Operations in contract 0.2

Contract 0.2 adds two operations beside the grid. The grid is untouched: a 0.1 request is a grid request and is answered as it always was, and a 0.2 request that leaves out `operation` (or names `"grid"`) is a grid request too.

- **`resolve`**: where do these musical coordinates (bar, beat span, fraction of the span) fall? The answer is, for each coordinate in the order you sent them, a grid position: the exact time, the exact elapsed seconds, the frames around it, and which of the divisions you named reach it.
- **`reexpress`**: given points (coordinates, or frame positions at the request's `sampleRate`), which frames are they at these other sample rates? The answer is, for each point, its exact elapsed seconds and its time at each target rate, in the order you gave the rates.

Both are all or nothing, exact (a result is never rounded to fit, only a reduced output beyond 2^127 − 1 is refused, and then with `field` naming the point), and limited to 10,000 points (and eight target rates). The rules, limits and every error are in the [wire reference](wire-reference.md#operations-from-02).

### The entries

All of them are in `timetravel_engine::api`. The types `Answer`, `ResolveResult`, `ReexpressResult`, `AnyRequest` and the decoded requests are in `timetravel_contract`.

| Entry | Takes | Returns | Use it when |
|-------|-------|---------|-------------|
| `answer_any_encoded(&[u8])` | The bytes of one JSON request of any operation, 0.1, 0.2 or 0.3 | `Result<Answer, ContractError>` | You hold JSON text. This is the entry the command line tool and the bridge call. |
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
| `points` (reexpress) | `Vec<TypedPoint>` | At most 10,000; `TypedPoint::Coordinate(TypedCoordinate)` or `TypedPoint::Frame { frame: u128, remainder: Option<TypedFraction> }`, a frame at `sample_rate` (`None` is `0/1`). No bar is named for a frame, so none is checked |
| `divisions` (resolve) | `Vec<u64>` | As for the grid; they decide each point's `divisions` and the `unavailable_spans` |
| `sample_rates` (reexpress) | `Vec<u64>` | 1 to 8 entries, each 1 to 1,000,000; the answer keeps their order and repeats |
| `frame_rounding` (both) | `FrameRounding` | `Off`, or `Nearest` to add the nearest whole frame |

`TypedCoordinate { bar: u64, span: u64, fraction: TypedFraction }` takes a `bar` of 1 to 1,010,000 and a `span` of 1 to the number of `beat_grouping` entries; `TypedFraction { numerator: u128, denominator: u128 }` is any fraction at least 0 and below 1, in any terms (`2/14` is read as `1/7`). The parts are `u128`, so a value above 2^127 − 1 can be written and is refused at its own field path (`points[0].fraction.denominator`), never wrapped.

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
| `times` (locate) | `Vec<TypedTime>` | At most 10,000, in the order wanted; empty is valid. `TypedTime::Frame { frame: u128, remainder: Option<TypedFraction> }` (`None` is `0/1`; the remainder must be below 1) or `TypedTime::Seconds(TypedFraction)` (any fraction of at least 0, in any terms). There is no signed time |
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

## Compatibility and toolchain

- **Contract.** The messages are contract versions 0.1, 0.2 and 0.3; how versions may change is in [Version negotiation](wire-reference.md#version-negotiation). A request names one exact version.
- **0.1 and 0.2 behaviour is unchanged for the frozen records and their replays,** with one documented exception. Every request in the 0.1 record `fixtures/compat/outcomes-0-1.tsv` (the 29 raw inputs, the grid and viewer fixtures, the 821 matrix requests and the oversized request) and in the 0.2 record `fixtures/compat/outcomes-0-2.tsv` (the 0.2 operation fixtures, the raw cases 0.2 added, the 20 inverse coordinates as `resolve` requests and about 400 generated `resolve` and `reexpress` requests, captured from the 0.2 build before any 0.3 source change) gets the recorded answer from the new dispatcher on all three interfaces (errors by exact text, results by byte length and SHA-256; the tests `compat_0_2.rs`, `compat_0_3.rs`, `matrix.rs` and the cross-surface `agreement.rs`). The specified replays rewrite the version to `"0.3"` and expect the recorded answer with only the `version` field changed: `"0.3"` where the request's version was identified, `"0.1"` for an error found before it was; the one request that names `locate` (`operation-not-in-0-2`) is excluded from the rewrite, because 0.3 recognizes that operation, and is verified unchanged under 0.2. This is evidence about those records and replays, not a proof for every possible request. The exception is the request with a well-formed but unsupported version (`"99.0"`): its error now lists the supported versions as `["0.1","0.2","0.3"]` and its message ends `Supported versions: 0.1, 0.2, 0.3.`, because 0.3 is now supported. `fixtures/raw/version-99-0.json` is the only existing fixture that changed. **Every well-formed unsupported version gets that list** (`"0.4"`, `"0.9"`, `"99.0"`), with the envelope version `"0.1"`. `"0.9"` stays unsupported when a later version ships, but its supported list and message will then change; a version 0.4 is planned and has no release date (TBD). A request that names version `"0.3"` is the other difference by definition: the 0.2 build refused it as an unsupported version, and this build answers it.
- **`locate` and `offset` belong to 0.3.** A 0.1 request that names any operation gets `unknown-field` on `operation`. A 0.2 request that names `locate` or `offset` (with or without that operation's fields) gets the exact 0.2 error: `allowed-value` on `operation` with "Operation must be one of grid, resolve or reexpress." A 0.3 request that names an operation outside the five (`phase`, for example) gets `allowed-value` with "Operation must be one of grid, resolve, reexpress, locate or offset." A 0.3 `grid`, `resolve` or `reexpress` request is the 0.2 request with the version `"0.3"` and gets the 0.2 answer with `"version":"0.3"`: the 16 grid and 2 viewer requests, the 821 matrix requests and the 0.2 operation requests were replayed that way. The one set left out of that replay is the requests that name `locate` or `offset`, which 0.3 recognizes and which must now pass their own field validation; they are checked unchanged under 0.2 instead.
- **`operation` belongs to 0.2 and later.** In a 0.1 request it is an unknown field (`invalid-field`, rule `unknown-field`), even as `"grid"`.
- **The grid entries are grid-only and unchanged.** `answer_encoded`, `answer_typed`, `answer` and `timetravel_contract::decode_request` still answer and decode the grid; they refuse an encoded request that names another operation with `allowed-value` on `operation`. `Outcome`, `encode_outcome` and `decode_outcome` still cover the grid result and the error only, so a program written against them compiles as before (the viewer is unchanged); use `Answer`, `encode_answer` and `decode_answer` for the other results. **`Answer` itself gained two variants in 0.3, which breaks an exhaustive `match` on it.**
- **The error version.** An error carries the request's version once it was identified, so an error of a 0.3 request says `"0.3"` (for the grid too), while an error found before the version is known (an empty or malformed document, a bad version, a command line argument) says `"0.1"`. `CURRENT_VERSION` is still `"0.1"` and `LATEST_VERSION` is now `"0.3"`. Code that matched on an error's `version` should match on its `code` and `rule` instead.
- **Not in 0.3, planned or a candidate.** The operations `phase`, `coincidence`, `window` and `count` are planned for a version 0.4 whose release date is TBD. MIDI ticks as an offset unit are a roadmap candidate with no release assigned (timing TBD), and so are a request-wide duration for `offset` and a quantize direction option.
- **The viewer is unchanged by 0.3.** It still sends 0.1 grid requests and reads grid results. The bridge module it loads changed, and its browser evidence is unverified for 0.3 (see the checkpoint summary). The viewer worker rejects an answer larger than 8,388,608 UTF-16 code units, which any future viewer use of these operations must respect (see the [sizes](wire-reference.md#result-sizes-of-locate-and-offset-contract-03)).
- **Rust API.** The crates are at version 0.1.0 and unpublished (`publish = false`). They make no stability promise for the Rust API: names, types and signatures may change from one commit to the next, so pin a commit.
- **Rust toolchain.** The crates declare Rust 1.93 as their minimum (`rust-version`, edition 2024). They are verified with Rust 1.93.1 only, the toolchain this repository pins in `rust-toolchain.toml`.
- **Platform.** Built and verified on Apple-silicon macOS only; other systems are unverified.
- **Dependencies you pull in.** `serde` and `serde_json` (the crates ask for version `1`, so Cargo may resolve a newer 1.x release than the ones verified; TimeTravel is tested with serde 1.0.229 and serde_json 1.0.154, the versions the quickstart's lockfile holds), and `num-bigint` pinned to exactly 0.5.1.

## What is internal

These items are public only so that TimeTravel's own crates, tests and tools can reach them. They are not part of the consumer API and may change without notice:

- in `timetravel-engine`: the modules `exact`, `input`, `operations` and `range`; everything in `timeline` and `generator` other than `CountedNote` and `FrameRounding`; `api::ValidatedRequest`, `api::answer_with` and `api::map_exact_error`; and the crate feature `force-wide`, a test and measurement switch;
- in `timetravel-contract`: the `fixtures` module and the recorded-response lookup (`RecordedSet`, `RecordedExample`, `RecordedSetError`, `RecordedSetErrorKind`); and the constructor functions of `ContractError`, such as `ContractError::version_format` and `ContractError::engine_failure`, with which TimeTravel builds its own errors (read an error through its fields instead);
- the `timetravel-cli` runner library (use the `timetravel` program), and the viewer and measurement crates.
