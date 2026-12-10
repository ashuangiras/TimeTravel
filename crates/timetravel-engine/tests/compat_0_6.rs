//! The frozen 0.5 baseline for contract 0.6 (B3, commit 1).
//!
//! `fixtures/compat/outcomes-0-5.tsv` records what the **unchanged 0.5 build**
//! (source commit `a040fae`) answered to:
//!
//! * (a) the 93 fixtures of contract 0.5 (`fixtures/contract-0.5/`: 13 grid, 41
//!   operation examples, 39 raw cases), each line also carrying the SHA-256 of
//!   the request's bytes, so a later change of a live fixture file is detected
//!   and the original request can be replayed from a literal;
//! * (b) seeded requests that write a ratio tempo, 20 for each of the ten
//!   operations (their texts are in `fixtures/compat/generated-0-5.jsonl`);
//! * (c) probes that name `"0.5"` and a zero or negative `bar`, a signed `frame`
//!   or `seconds`, or a nonnegative input whose derived target lies before bar 1
//!   (an `offset` or `unphase`): the refusals the 0.6 gate must keep giving to a
//!   request that names 0.5 (their texts are in the same jsonl, after (b)).
//!
//! The record is immutable by construction, as the earlier records are: it is
//! written once, by [`capture_outcomes_0_5`], which calls only the 0.5 build's
//! `answer_any_encoded` and `encode_answer_outcome`; the capture refuses to run
//! unless the four `src` folders are the trees recorded below and refuses to
//! overwrite a file; and the tests below check the header, the labels and the
//! SHA-256 of both files.
//!
//! The file is tab-separated, one case per line, after the header lines that
//! start with `#`:
//!
//! ```text
//! label <TAB> kind <TAB> byte length <TAB> SHA-256 <TAB> request SHA-256 or - [<TAB> the full text of an error]
//! ```
//!
//! Capture, once, on the unchanged tree (release mode, with a time limit):
//!
//! ```text
//! cargo test --release -p timetravel-engine --locked --test compat_0_6 -- --ignored --exact capture_outcomes_0_5
//! ```

#[allow(dead_code)]
#[path = "../../timetravel-measure/src/compat_sha256.rs"]
mod compat_sha256;

use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use timetravel_contract::fixtures::{
    parse_grid_fixture, parse_operation_example, parse_raw_input_case,
};
use timetravel_contract::{Outcome, encode_answer_outcome};
use timetravel_engine::api::{answer_any_encoded, answer_encoded};

use compat_sha256::sha256_hex;

// ---- what the baseline was captured from ------------------------------------------------

/// The commit of the unchanged source the baseline comes from.
const COMMIT: &str = "a040fae7abfaba500bd3802218f559bb4f94ad30";

/// The git tree hash of each `src` folder the baseline comes from
/// (`git rev-parse HEAD:<folder>` at [`COMMIT`]).
const SOURCE_TREES: [(&str, &str); 4] = [
    (
        "crates/timetravel-contract/src",
        "266817839a773ce7b93f40bcccac597da67f6709",
    ),
    (
        "crates/timetravel-engine/src",
        "8e2032d3e3365e059e3af6aa5f835a4f5e776f0d",
    ),
    (
        "crates/timetravel-cli/src",
        "c2aea115e452532494ebae9a661520e04566ef24",
    ),
    (
        "crates/timetravel-bridge/src",
        "688b065a9cd364003f3900d1b5b81e990d1694c1",
    ),
];

const BASELINE_PATH: &str = "fixtures/compat/outcomes-0-5.tsv";
const GENERATED_PATH: &str = "fixtures/compat/generated-0-5.jsonl";

/// The seed of the generated requests (SplitMix64).
const SEED: u64 = 0x0006_2026_1208_0001;

/// How many requests of each of the ten operations are generated (baseline M).
const GENERATED_PER_OPERATION: usize = 20;

/// The ten operations, in file order.
const OPERATIONS: [&str; 10] = [
    "grid",
    "resolve",
    "reexpress",
    "locate",
    "offset",
    "window",
    "count",
    "phase",
    "unphase",
    "coincidence",
];

/// The fixture folders of contract 0.5 and the number of files each holds.
const FIXTURE_FOLDERS: [(&str, usize); 3] = [("grid", 13), ("ops", 41), ("raw", 39)];

/// The share of generated requests of each operation that must give a result.
const MINIMUM_RESULT_PERCENT: usize = 90;

// ---- the repository ----------------------------------------------------------------------

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_text(relative: &str) -> String {
    let path = workspace_root().join(relative);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// The files with the extension `json` in a folder, sorted by name: stem and text.
fn json_files(folder: &str) -> Vec<(String, String)> {
    let directory = workspace_root().join(folder);
    let mut files: Vec<(String, PathBuf)> = fs::read_dir(&directory)
        .unwrap_or_else(|error| panic!("{}: {error}", directory.display()))
        .map(|entry| entry.expect("a directory entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .map(|path| {
            let stem = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .expect("a UTF-8 file name")
                .to_owned();
            (stem, path)
        })
        .collect();
    files.sort();
    files
        .into_iter()
        .map(|(stem, path)| {
            let text = fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            (stem, text)
        })
        .collect()
}

// ---- the generated requests --------------------------------------------------------------

/// SplitMix64: a small, fixed generator, so the same seed always gives the same requests.
struct Generator(u64);

impl Generator {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut value = self.0;
        value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        value ^ (value >> 31)
    }

    /// A number in `0..bound`.
    fn below(&mut self, bound: u64) -> u64 {
        self.next() % bound
    }

    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[usize::try_from(self.below(items.len() as u64)).expect("a small index")]
    }
}

/// One timeline: its four fields as JSON text (a ratio tempo) and its spans per bar.
struct Timeline {
    fields: &'static str,
    spans: u64,
}

const TIMELINES: [Timeline; 6] = [
    Timeline {
        fields: r#""tempo":{"value":"400/3","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#,
        spans: 4,
    },
    Timeline {
        fields: r#""tempo":{"value":"800/6","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":44100"#,
        spans: 4,
    },
    Timeline {
        fields: r#""tempo":{"value":"7/2","note":"eighth","dotted":true},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3],"sampleRate":48000"#,
        spans: 3,
    },
    Timeline {
        fields: r#""tempo":{"value":"3/7","note":"quarter"},"meter":{"numerator":3,"denominator":4},"beatGrouping":[1,1,1],"sampleRate":48000"#,
        spans: 3,
    },
    Timeline {
        fields: r#""tempo":{"value":"1000003/1000","note":"quarter"},"meter":{"numerator":6,"denominator":8},"beatGrouping":[3,3],"sampleRate":96000"#,
        spans: 2,
    },
    Timeline {
        fields: r#""tempo":{"value":"120/1","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3],"sampleRate":44100"#,
        spans: 3,
    },
];

const UNITS: [&str; 5] = ["frames", "seconds", "whole-notes", "bars", "spans"];

fn fraction_text(numerator: u64, denominator: u64) -> String {
    format!(r#"{{"numerator":"{numerator}","denominator":"{denominator}"}}"#)
}

fn signed_fraction_text(numerator: i64, denominator: u64) -> String {
    format!(r#"{{"numerator":"{numerator}","denominator":"{denominator}"}}"#)
}

/// A coordinate in one of `bars` bars starting at `first_bar`.
fn coordinate_text(generator: &mut Generator, spans: u64, first_bar: u64, bars: u64) -> String {
    let denominator = 2 + generator.below(12);
    let numerator = generator.below(denominator);
    let span = 1 + generator.below(spans);
    let bar = first_bar + generator.below(bars);
    format!(
        r#"{{"bar":{bar},"span":{span},"fraction":{}}}"#,
        fraction_text(numerator, denominator)
    )
}

fn divisions_member(generator: &mut Generator, always: bool) -> String {
    let count = if always {
        1 + generator.below(3)
    } else {
        generator.below(3)
    };
    if count == 0 {
        return String::new();
    }
    let values: Vec<String> = (0..count)
        .map(|_| (1 + generator.below(11)).to_string())
        .collect();
    format!(r#","divisions":[{}]"#, values.join(","))
}

fn rounding_member(generator: &mut Generator) -> &'static str {
    if generator.below(3) == 0 {
        r#","frameRounding":"nearest""#
    } else {
        ""
    }
}

fn assign_text(generator: &mut Generator) -> &'static str {
    match generator.below(3) {
        0 => "",
        1 => r#","assign":"time""#,
        _ => r#","assign":"nearest-frame""#,
    }
}

fn generated_grid(generator: &mut Generator) -> String {
    let timeline = generator.pick(&TIMELINES);
    let operation = if generator.below(2) == 0 {
        r#""operation":"grid","#
    } else {
        ""
    };
    format!(
        r#"{{"version":"0.5",{operation}{},"startBar":{},"barCount":{}{}{}}}"#,
        timeline.fields,
        1 + generator.below(300),
        1 + generator.below(4),
        divisions_member(generator, true),
        rounding_member(generator),
    )
}

fn generated_resolve(generator: &mut Generator) -> String {
    let timeline = generator.pick(&TIMELINES);
    let points: Vec<String> = (0..1 + generator.below(4))
        .map(|_| coordinate_text(generator, timeline.spans, 1, 300))
        .collect();
    format!(
        r#"{{"version":"0.5","operation":"resolve",{},"points":[{}]{}{}}}"#,
        timeline.fields,
        points.join(","),
        divisions_member(generator, false),
        rounding_member(generator),
    )
}

fn generated_reexpress(generator: &mut Generator) -> String {
    let timeline = generator.pick(&TIMELINES);
    let points: Vec<String> = (0..1 + generator.below(4))
        .map(|_| {
            if generator.below(3) == 0 {
                let frame = generator.below(2_000_000);
                if generator.below(2) == 0 {
                    let denominator = 2 + generator.below(9);
                    format!(
                        r#"{{"frame":"{frame}","remainder":{}}}"#,
                        fraction_text(generator.below(denominator), denominator)
                    )
                } else {
                    format!(r#"{{"frame":"{frame}"}}"#)
                }
            } else {
                format!(
                    r#"{{"coordinate":{}}}"#,
                    coordinate_text(generator, timeline.spans, 1, 300)
                )
            }
        })
        .collect();
    let rates: Vec<String> = (0..1 + generator.below(3))
        .map(|_| {
            generator
                .pick(&[22050_u64, 44100, 48000, 96000])
                .to_string()
        })
        .collect();
    format!(
        r#"{{"version":"0.5","operation":"reexpress",{},"points":[{}],"sampleRates":[{}]{}}}"#,
        timeline.fields,
        points.join(","),
        rates.join(","),
        rounding_member(generator),
    )
}

fn generated_locate(generator: &mut Generator) -> String {
    let timeline = generator.pick(&TIMELINES);
    let times: Vec<String> = (0..1 + generator.below(4))
        .map(|_| match generator.below(3) {
            0 => {
                let denominator = 1 + generator.below(12);
                format!(
                    r#"{{"seconds":{}}}"#,
                    fraction_text(generator.below(denominator * 60), denominator)
                )
            }
            1 => {
                let denominator = 2 + generator.below(9);
                format!(
                    r#"{{"frame":"{}","remainder":{}}}"#,
                    generator.below(2_000_000),
                    fraction_text(generator.below(denominator), denominator)
                )
            }
            _ => format!(r#"{{"frame":"{}"}}"#, generator.below(2_000_000)),
        })
        .collect();
    format!(
        r#"{{"version":"0.5","operation":"locate",{},"times":[{}]{}{}}}"#,
        timeline.fields,
        times.join(","),
        divisions_member(generator, false),
        rounding_member(generator),
    )
}

fn generated_offset(generator: &mut Generator) -> String {
    let timeline = generator.pick(&TIMELINES);
    let items: Vec<String> = (0..1 + generator.below(3))
        .map(|_| {
            let from = coordinate_text(generator, timeline.spans, 50, 150);
            let unit = *generator.pick(&UNITS);
            let (magnitude, denominator) = match unit {
                "frames" => (1 + generator.below(50_000), 1),
                "seconds" => (1 + generator.below(3), 1 + generator.below(4)),
                _ => (1 + generator.below(3), 1 + generator.below(5)),
            };
            let numerator = i64::try_from(magnitude).expect("small");
            let numerator = if generator.below(3) == 0 {
                -numerator
            } else {
                numerator
            };
            format!(
                r#"{{"from":{from},"by":{{"amount":{},"unit":"{unit}"}}}}"#,
                signed_fraction_text(numerator, denominator)
            )
        })
        .collect();
    format!(
        r#"{{"version":"0.5","operation":"offset",{},"items":[{}]{}{}}}"#,
        timeline.fields,
        items.join(","),
        divisions_member(generator, false),
        rounding_member(generator),
    )
}

/// A `window` or a `count` request: a frame range and one to three divisions.
fn generated_window(generator: &mut Generator, operation: &str, longest: u64) -> String {
    let timeline = generator.pick(&TIMELINES);
    let first = generator.below(3_000_000);
    let end = first + 1 + generator.below(longest);
    let divisions: Vec<String> = (0..1 + generator.below(3))
        .map(|_| (1 + generator.below(11)).to_string())
        .collect();
    format!(
        r#"{{"version":"0.5","operation":"{operation}",{},"window":{{"firstFrame":"{first}","endFrameExclusive":"{end}"}},"divisions":[{}]{}}}"#,
        timeline.fields,
        divisions.join(","),
        assign_text(generator),
    )
}

/// One cycle length of a `phase` or `unphase` request, in a unit that keeps it
/// short enough to be placed in the timeline.
fn cycle_length_text(generator: &mut Generator) -> String {
    let unit = *generator.pick(&UNITS);
    let (numerator, denominator) = match unit {
        "frames" => (1 + generator.below(100_000), 1 + generator.below(3)),
        "spans" => {
            let denominator = 1 + generator.below(4);
            (1 + generator.below(8 * denominator), denominator)
        }
        _ => {
            let denominator = 1 + generator.below(8);
            (1 + generator.below(2 * denominator), denominator)
        }
    };
    format!(
        r#"{{"amount":{},"unit":"{unit}"}}"#,
        fraction_text(numerator, denominator)
    )
}

fn anchor_text(generator: &mut Generator, spans: u64, first_bar: u64, bars: u64) -> String {
    let coordinate = coordinate_text(generator, spans, first_bar, bars);
    format!(r#","anchor":{{"coordinate":{coordinate}}}"#)
}

fn generated_phase(generator: &mut Generator) -> String {
    let timeline = generator.pick(&TIMELINES);
    let points: Vec<String> = (0..1 + generator.below(5))
        .map(|_| {
            if generator.below(4) == 0 {
                let denominator = 1 + generator.below(12);
                let numerator = generator.below(denominator * 40);
                format!(r#"{{"seconds":{}}}"#, fraction_text(numerator, denominator))
            } else {
                format!(
                    r#"{{"coordinate":{}}}"#,
                    coordinate_text(generator, timeline.spans, 1, 300)
                )
            }
        })
        .collect();
    let anchor = if generator.below(2) == 0 {
        anchor_text(generator, timeline.spans, 1, 5)
    } else {
        String::new()
    };
    format!(
        r#"{{"version":"0.5","operation":"phase",{},"cycleLength":{},"points":[{}]{anchor}}}"#,
        timeline.fields,
        cycle_length_text(generator),
        points.join(","),
    )
}

fn generated_unphase(generator: &mut Generator) -> String {
    let timeline = generator.pick(&TIMELINES);
    let items: Vec<String> = (0..1 + generator.below(4))
        .map(|_| {
            let magnitude = generator.below(61);
            let cycle = if magnitude > 0 && generator.below(4) == 0 {
                format!("-{}", magnitude.min(20))
            } else {
                magnitude.to_string()
            };
            let denominator = 1 + generator.below(12);
            format!(
                r#"{{"cycle":"{cycle}","phase":{}}}"#,
                fraction_text(generator.below(denominator), denominator)
            )
        })
        .collect();
    // An anchor far enough into the timeline that a negative cycle stays inside it.
    let anchor = anchor_text(generator, timeline.spans, 50, 250);
    format!(
        r#"{{"version":"0.5","operation":"unphase",{},"cycleLength":{}{anchor},"items":[{}]}}"#,
        timeline.fields,
        cycle_length_text(generator),
        items.join(","),
    )
}

fn generated_coincidence(generator: &mut Generator) -> String {
    let timeline = generator.pick(&TIMELINES);
    let unit = *generator.pick(&UNITS);
    let lengths: Vec<String> = (0..1 + generator.below(3))
        .map(|_| {
            let (numerator, denominator) = match unit {
                "frames" => (100 * (1 + generator.below(120)), 1),
                "spans" => (1 + generator.below(6), 1 + generator.below(3)),
                "bars" => (1 + generator.below(8), 2 + generator.below(7)),
                _ => (1 + generator.below(4), 1 + generator.below(8)),
            };
            format!(
                r#"{{"amount":{},"unit":"{unit}"}}"#,
                fraction_text(numerator, denominator)
            )
        })
        .collect();
    let count = if generator.below(2) == 0 {
        format!(r#","count":{}"#, generator.below(7))
    } else {
        String::new()
    };
    let anchor = if generator.below(3) == 0 {
        anchor_text(generator, timeline.spans, 1, 20)
    } else {
        String::new()
    };
    format!(
        r#"{{"version":"0.5","operation":"coincidence",{},"cycleLengths":[{}]{count}{anchor}{}}}"#,
        timeline.fields,
        lengths.join(","),
        rounding_member(generator),
    )
}

/// The generated requests, in file order: all of one operation, then the next.
fn generated_requests() -> Vec<(String, String)> {
    let mut generator = Generator(SEED);
    let mut requests = Vec::new();
    for operation in OPERATIONS {
        for number in 1..=GENERATED_PER_OPERATION {
            let text = match operation {
                "grid" => generated_grid(&mut generator),
                "resolve" => generated_resolve(&mut generator),
                "reexpress" => generated_reexpress(&mut generator),
                "locate" => generated_locate(&mut generator),
                "offset" => generated_offset(&mut generator),
                "window" => generated_window(&mut generator, operation, 30_000),
                "count" => generated_window(&mut generator, operation, 400_000),
                "phase" => generated_phase(&mut generator),
                "unphase" => generated_unphase(&mut generator),
                _ => generated_coincidence(&mut generator),
            };
            requests.push((format!("gen/{operation}/{number}"), text));
        }
    }
    requests
}

// ---- the probes: what a request that names 0.5 must keep being refused ---------------------

/// The timeline of every probe: 400/3 quarter notes a minute, 4/4, 48 kHz.
const PROBE_TIMELINE: &str = r#""tempo":{"value":"400/3","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#;

const BAR_1: &str = r#"{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}}"#;

fn coordinate_at(bar: i64) -> String {
    format!(r#"{{"bar":{bar},"span":2,"fraction":{{"numerator":"1","denominator":"3"}}}}"#)
}

/// One probe: `operation` (omitted for the grid) and the members after the timeline.
fn probe(operation: &str, members: &str) -> String {
    let operation = if operation.is_empty() {
        String::new()
    } else {
        format!(r#""operation":"{operation}","#)
    };
    format!(r#"{{"version":"0.5",{operation}{PROBE_TIMELINE},{members}}}"#)
}

fn offset_from_bar_1(amount: &str, unit: &str) -> String {
    format!(r#""items":[{{"from":{BAR_1},"by":{{"amount":{amount},"unit":"{unit}"}}}}]"#)
}

fn unphase_item(cycle: &str, unit: &str, amount: &str) -> String {
    format!(
        r#""cycleLength":{{"amount":{amount},"unit":"{unit}"}},"items":[{{"cycle":"{cycle}","phase":{{"numerator":"1","denominator":"2"}}}}]"#
    )
}

/// The probes, in file order, with their labels.
fn probes() -> Vec<(String, String)> {
    let one = r#"{"numerator":"1","denominator":"1"}"#;
    let minus_one = r#"{"numerator":"-1","denominator":"1"}"#;
    let three = r#"{"numerator":"3","denominator":"1"}"#;
    let mut list: Vec<(&str, String)> = vec![
        // A zero or negative start bar of a grid.
        (
            "grid-start-bar-0",
            probe("", r#""startBar":0,"barCount":2,"divisions":[2]"#),
        ),
        (
            "grid-start-bar-minus-1",
            probe("", r#""startBar":-1,"barCount":2,"divisions":[2]"#),
        ),
        (
            "grid-start-bar-minus-999",
            probe("grid", r#""startBar":-999,"barCount":1,"divisions":[]"#),
        ),
        // A zero or negative bar of a coordinate.
        (
            "resolve-bar-0",
            probe("resolve", &format!(r#""points":[{}]"#, coordinate_at(0))),
        ),
        (
            "resolve-bar-minus-1",
            probe("resolve", &format!(r#""points":[{}]"#, coordinate_at(-1))),
        ),
        (
            "reexpress-coordinate-bar-0",
            probe(
                "reexpress",
                &format!(
                    r#""points":[{{"coordinate":{}}}],"sampleRates":[44100]"#,
                    coordinate_at(0)
                ),
            ),
        ),
        (
            "offset-from-bar-0",
            probe(
                "offset",
                &format!(
                    r#""items":[{{"from":{},"by":{{"amount":{one},"unit":"frames"}}}}]"#,
                    coordinate_at(0)
                ),
            ),
        ),
        (
            "phase-point-bar-0",
            probe(
                "phase",
                &format!(
                    r#""cycleLength":{{"amount":{one},"unit":"bars"}},"points":[{{"coordinate":{}}}]"#,
                    coordinate_at(0)
                ),
            ),
        ),
        (
            "phase-anchor-bar-0",
            probe(
                "phase",
                &format!(
                    r#""cycleLength":{{"amount":{one},"unit":"bars"}},"anchor":{{"coordinate":{}}},"points":[{{"coordinate":{BAR_1}}}]"#,
                    coordinate_at(0)
                ),
            ),
        ),
        (
            "unphase-anchor-bar-0",
            probe(
                "unphase",
                &format!(
                    r#""cycleLength":{{"amount":{one},"unit":"bars"}},"anchor":{{"coordinate":{}}},"items":[{{"cycle":"1","phase":{{"numerator":"0","denominator":"1"}}}}]"#,
                    coordinate_at(0)
                ),
            ),
        ),
        (
            "coincidence-anchor-bar-0",
            probe(
                "coincidence",
                &format!(
                    r#""cycleLengths":[{{"amount":{three},"unit":"bars"}}],"anchor":{{"coordinate":{}}}"#,
                    coordinate_at(0)
                ),
            ),
        ),
        // A signed frame or seconds text.
        (
            "reexpress-frame-minus-1",
            probe(
                "reexpress",
                r#""points":[{"frame":"-1"}],"sampleRates":[44100]"#,
            ),
        ),
        (
            "reexpress-frame-minus-24000-remainder",
            probe(
                "reexpress",
                r#""points":[{"frame":"-24000","remainder":{"numerator":"1","denominator":"2"}}],"sampleRates":[44100]"#,
            ),
        ),
        (
            "locate-frame-minus-1",
            probe("locate", r#""times":[{"frame":"-1"}]"#),
        ),
        (
            "locate-frame-minus-96000",
            probe("locate", r#""times":[{"frame":"-96000"}],"divisions":[2]"#),
        ),
        (
            "locate-seconds-minus-1",
            probe("locate", &format!(r#""times":[{{"seconds":{minus_one}}}]"#)),
        ),
        (
            "locate-seconds-minus-half",
            probe(
                "locate",
                r#""times":[{"seconds":{"numerator":"-1","denominator":"2"}}]"#,
            ),
        ),
        (
            "window-first-minus-1",
            probe(
                "window",
                r#""window":{"firstFrame":"-1","endFrameExclusive":"96000"},"divisions":[2]"#,
            ),
        ),
        (
            "window-first-minus-96000",
            probe(
                "window",
                r#""window":{"firstFrame":"-96000","endFrameExclusive":"0"}"#,
            ),
        ),
        (
            "window-end-minus-1",
            probe(
                "window",
                r#""window":{"firstFrame":"0","endFrameExclusive":"-1"}"#,
            ),
        ),
        (
            "count-first-minus-1",
            probe(
                "count",
                r#""window":{"firstFrame":"-1","endFrameExclusive":"96000"},"divisions":[2]"#,
            ),
        ),
        (
            "count-end-minus-1",
            probe(
                "count",
                r#""window":{"firstFrame":"0","endFrameExclusive":"-1"}"#,
            ),
        ),
        (
            "phase-point-frame-minus-1",
            probe(
                "phase",
                &format!(
                    r#""cycleLength":{{"amount":{one},"unit":"bars"}},"points":[{{"frame":"-1"}}]"#
                ),
            ),
        ),
        (
            "phase-point-seconds-minus-1",
            probe(
                "phase",
                &format!(
                    r#""cycleLength":{{"amount":{one},"unit":"bars"}},"points":[{{"seconds":{minus_one}}}]"#
                ),
            ),
        ),
        (
            "phase-anchor-frame-minus-1",
            probe(
                "phase",
                &format!(
                    r#""cycleLength":{{"amount":{one},"unit":"bars"}},"anchor":{{"frame":"-1"}},"points":[{{"coordinate":{BAR_1}}}]"#
                ),
            ),
        ),
        (
            "unphase-anchor-frame-minus-1",
            probe(
                "unphase",
                &format!(
                    r#""cycleLength":{{"amount":{one},"unit":"bars"}},"anchor":{{"frame":"-1"}},"items":[{{"cycle":"1","phase":{{"numerator":"0","denominator":"1"}}}}]"#
                ),
            ),
        ),
        (
            "coincidence-anchor-seconds-minus-1",
            probe(
                "coincidence",
                &format!(
                    r#""cycleLengths":[{{"amount":{three},"unit":"bars"}}],"anchor":{{"seconds":{minus_one}}}"#
                ),
            ),
        ),
        // Nonnegative inputs whose derived target lies before bar 1 (before-origin).
        (
            "offset-minus-1-frame-from-origin",
            probe("offset", &offset_from_bar_1(minus_one, "frames")),
        ),
        (
            "offset-minus-1-bar-from-bar-1",
            probe("offset", &offset_from_bar_1(minus_one, "bars")),
        ),
        (
            "offset-minus-1-whole-note-from-bar-1",
            probe("offset", &offset_from_bar_1(minus_one, "whole-notes")),
        ),
        (
            "offset-minus-1-span-from-bar-1",
            probe("offset", &offset_from_bar_1(minus_one, "spans")),
        ),
        (
            "offset-minus-1-second-from-bar-1",
            probe("offset", &offset_from_bar_1(minus_one, "seconds")),
        ),
        (
            "offset-minus-half-beat-from-a-quarter-in",
            probe(
                "offset",
                r#""items":[{"from":{"bar":1,"span":1,"fraction":{"numerator":"1","denominator":"4"}},"by":{"amount":{"numerator":"-1","denominator":"2"},"unit":"spans"}}]"#,
            ),
        ),
        (
            "unphase-cycle-minus-1-bars",
            probe("unphase", &unphase_item("-1", "bars", one)),
        ),
        (
            "unphase-cycle-minus-1-frames",
            probe(
                "unphase",
                &unphase_item("-1", "frames", r#"{"numerator":"1000","denominator":"1"}"#),
            ),
        ),
        (
            "unphase-cycle-minus-1-spans",
            probe("unphase", &unphase_item("-1", "spans", three)),
        ),
        (
            "unphase-cycle-minus-3-whole-notes",
            probe("unphase", &unphase_item("-3", "whole-notes", one)),
        ),
        (
            "unphase-cycle-minus-1-seconds",
            probe("unphase", &unphase_item("-1", "seconds", one)),
        ),
    ];
    // A refused value beside an accepted one in one request, so the first refusal is pinned.
    list.push((
        "resolve-bar-0-after-a-valid-point",
        probe(
            "resolve",
            &format!(r#""points":[{},{}]"#, coordinate_at(1), coordinate_at(0)),
        ),
    ));
    list.push((
        "window-first-minus-1-and-end-before-first",
        probe(
            "window",
            r#""window":{"firstFrame":"-5","endFrameExclusive":"-9"}"#,
        ),
    ));
    list.push((
        "locate-frame-plus-sign",
        probe("locate", r#""times":[{"frame":"+1"}]"#),
    ));
    list.push((
        "locate-frame-minus-zero",
        probe("locate", r#""times":[{"frame":"-0"}]"#),
    ));
    list.push((
        "grid-start-bar-minus-0",
        probe("", r#""startBar":-0,"barCount":1,"divisions":[]"#),
    ));
    list.push((
        "reexpress-remainder-minus-1",
        probe(
            "reexpress",
            r#""points":[{"frame":"5","remainder":{"numerator":"-1","denominator":"2"}}],"sampleRates":[44100]"#,
        ),
    ));
    list.push((
        "offset-from-bar-minus-5-by-frames",
        probe(
            "offset",
            &format!(
                r#""items":[{{"from":{},"by":{{"amount":{one},"unit":"frames"}}}}]"#,
                coordinate_at(-5)
            ),
        ),
    ));
    list.push((
        "phase-point-bar-minus-1000",
        probe(
            "phase",
            &format!(
                r#""cycleLength":{{"amount":{one},"unit":"bars"}},"points":[{{"coordinate":{}}}]"#,
                coordinate_at(-1000)
            ),
        ),
    ));
    list.into_iter()
        .map(|(name, text)| (format!("probe/{name}"), text))
        .collect()
}

/// The generated requests and the probes, in file order (the jsonl).
fn recorded_requests() -> Vec<(String, String)> {
    let mut requests = generated_requests();
    requests.extend(probes());
    requests
}

fn generated_file_text(requests: &[(String, String)]) -> String {
    let mut text = String::new();
    for (_, request) in requests {
        text.push_str(request);
        text.push('\n');
    }
    text
}

// ---- the cases ---------------------------------------------------------------------------

/// One request the baseline answers: its label, the bytes the surfaces receive and,
/// for a fixture, the SHA-256 of those bytes as they are now.
struct Case {
    label: String,
    input: Vec<u8>,
    from_a_fixture: bool,
}

/// The cases of (a): the 93 fixtures of contract 0.5, each folder sorted by name.
fn fixture_cases() -> Vec<Case> {
    let mut cases = Vec::new();
    for (folder, expected_count) in FIXTURE_FOLDERS {
        let files = json_files(&format!("fixtures/contract-0.5/{folder}"));
        assert_eq!(
            files.len(),
            expected_count,
            "the contract-0.5 {folder} fixtures"
        );
        for (name, text) in files {
            let input = match folder {
                "grid" => parse_grid_fixture(&text)
                    .unwrap_or_else(|error| panic!("{name}: {error:?}"))
                    .request
                    .into_bytes(),
                "ops" => parse_operation_example(&text)
                    .unwrap_or_else(|error| panic!("{name}: {error:?}"))
                    .request
                    .into_bytes(),
                _ => parse_raw_input_case(&text)
                    .unwrap_or_else(|error| panic!("{name}: {error:?}"))
                    .input
                    .to_bytes(),
            };
            cases.push(Case {
                label: format!("c05/{folder}/{name}"),
                input,
                from_a_fixture: true,
            });
        }
    }
    cases
}

fn recorded_cases() -> Vec<Case> {
    recorded_requests()
        .into_iter()
        .map(|(label, request)| Case {
            label,
            input: request.into_bytes(),
            from_a_fixture: false,
        })
        .collect()
}

/// Every case of the record, in file order.
fn all_cases() -> Vec<Case> {
    let mut cases = fixture_cases();
    cases.extend(recorded_cases());
    cases
}

/// The number of cases: 93 fixtures, the generated requests and the probes.
fn case_count() -> usize {
    93 + OPERATIONS.len() * GENERATED_PER_OPERATION + probes().len()
}

// ---- the header --------------------------------------------------------------------------

/// The header lines the file must start with, in order.
fn expected_header(generated_digest: &str) -> Vec<String> {
    let mut header = vec![
        "# The frozen 0.5 baseline (contract 0.6, B3 commit 1). Never rewritten.".to_owned(),
        format!("# commit: {COMMIT}"),
    ];
    for (folder, tree) in SOURCE_TREES {
        header.push(format!("# tree {folder}: {tree}"));
    }
    header.push(format!("# cases: {}", case_count()));
    header.push(format!(
        "# generated requests and probes: {GENERATED_PATH} (SplitMix64 seed {SEED:#x}, {GENERATED_PER_OPERATION} for each of the ten operations, then {} probes), SHA-256 {generated_digest}",
        probes().len()
    ));
    header.push(
        "# columns: label, kind (a result kind or error), byte length of the response text, SHA-256 of it, SHA-256 of the request bytes for a fixture of contract 0.5 or -, and for an error the full text"
            .to_owned(),
    );
    header
}

// ---- git, for the capture's guards -------------------------------------------------------

fn git(arguments: &[&str]) -> (bool, String) {
    let output = Command::new("git")
        .arg("-C")
        .arg(workspace_root())
        .args(arguments)
        .output()
        .unwrap_or_else(|error| panic!("git {arguments:?}: {error}"));
    (
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).trim().to_owned(),
    )
}

/// Refuses unless the sources are the unchanged ones the constants name.
fn require_unchanged_sources() {
    let (clean, _) = git(&["diff", "--quiet", "HEAD", "--", "crates"]);
    assert!(
        clean,
        "the capture runs only on the unchanged tree: `git diff --quiet HEAD -- crates` shows a change"
    );
    for (folder, tree) in SOURCE_TREES {
        let (ok, found) = git(&["rev-parse", &format!("HEAD:{folder}")]);
        assert!(ok, "git could not read the tree of {folder}");
        assert_eq!(
            found, tree,
            "the tree of {folder} is not the one the baseline records"
        );
        let (ok, status) = git(&[
            "status",
            "--porcelain",
            "--untracked-files=all",
            "--",
            folder,
        ]);
        assert!(ok && status.is_empty(), "{folder} has changes: {status}");
    }
}

// ---- the capture -------------------------------------------------------------------------

/// The kinds of result a line can hold.
const RESULT_KINDS: [&str; 10] = [
    "grid-result",
    "resolve-result",
    "reexpress-result",
    "locate-result",
    "offset-result",
    "window-result",
    "count-result",
    "phase-result",
    "unphase-result",
    "coincidence-result",
];

/// One line of the file for the answer to `case`. The answer is hashed here and
/// dropped, so no more than one answer is held at a time.
fn capture_line(case: &Case) -> String {
    let label = &case.label;
    let text = encode_answer_outcome(&answer_any_encoded(&case.input));
    assert!(
        !text.contains(['\t', '\n', '\r']),
        "{label}: the answer holds a raw tab or line break"
    );
    let digest = sha256_hex(text.as_bytes());
    let request = if case.from_a_fixture {
        sha256_hex(&case.input)
    } else {
        "-".to_owned()
    };
    for kind in RESULT_KINDS {
        if text.starts_with(&format!(r#"{{"kind":"{kind}""#)) {
            return format!("{label}\t{kind}\t{}\t{digest}\t{request}", text.len());
        }
    }
    assert!(
        text.starts_with(r#"{"kind":"error""#),
        "{label}: neither a result nor an error"
    );
    format!(
        "{label}\terror\t{}\t{digest}\t{request}\t{text}",
        text.len()
    )
}

/// Writes `fixtures/compat/outcomes-0-5.tsv` and `generated-0-5.jsonl` once, from
/// the unchanged 0.5 build.
#[test]
#[ignore = "writes fixtures/compat/outcomes-0-5.tsv and generated-0-5.jsonl once, on the unchanged tree; run with --ignored --exact capture_outcomes_0_5 (release mode)"]
fn capture_outcomes_0_5() {
    let baseline_path = workspace_root().join(BASELINE_PATH);
    let generated_path = workspace_root().join(GENERATED_PATH);
    for path in [&baseline_path, &generated_path] {
        assert!(
            !path.exists(),
            "{} exists: the baseline is never overwritten",
            path.display()
        );
    }
    require_unchanged_sources();

    let requests = recorded_requests();
    let generated_text = generated_file_text(&requests);
    let generated_digest = sha256_hex(generated_text.as_bytes());

    let cases = all_cases();
    assert_eq!(cases.len(), case_count(), "the number of cases");
    let labels: Vec<&str> = cases.iter().map(|case| case.label.as_str()).collect();
    let unique: BTreeSet<&str> = labels.iter().copied().collect();
    assert_eq!(unique.len(), labels.len(), "labels are unique");

    let mut content = expected_header(&generated_digest).join("\n");
    content.push('\n');
    for case in &cases {
        content.push_str(&capture_line(case));
        content.push('\n');
    }

    require_unchanged_sources();
    for (path, text) in [
        (&generated_path, &generated_text),
        (&baseline_path, &content),
    ] {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        file.write_all(text.as_bytes())
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    }
}

// ---- the check on the committed file -----------------------------------------------------

/// The data lines of the baseline, split into their columns.
struct BaselineLine {
    label: String,
    kind: String,
    length: usize,
    digest: String,
    request_digest: String,
    text: Option<String>,
}

fn parse_baseline(content: &str) -> (Vec<String>, Vec<BaselineLine>) {
    assert!(content.ends_with('\n'), "the baseline ends with a newline");
    let mut header = Vec::new();
    let mut lines = Vec::new();
    for line in content.lines() {
        if line.starts_with('#') {
            assert!(lines.is_empty(), "a header line after the data: {line}");
            header.push(line.to_owned());
            continue;
        }
        let columns: Vec<&str> = line.split('\t').collect();
        let label = columns.first().copied().unwrap_or_default().to_owned();
        let kind = columns.get(1).copied().unwrap_or_default();
        match (RESULT_KINDS.contains(&kind), kind, columns.len()) {
            (true, _, 5) | (_, "error", 6) => {}
            _ => panic!(
                "{label}: a line of kind {kind:?} with {} columns",
                columns.len()
            ),
        }
        lines.push(BaselineLine {
            label,
            kind: kind.to_owned(),
            length: columns[2]
                .parse()
                .unwrap_or_else(|_| panic!("{}: length {}", columns[0], columns[2])),
            digest: columns[3].to_owned(),
            request_digest: columns[4].to_owned(),
            text: columns.get(5).map(|text| (*text).to_owned()),
        });
    }
    (header, lines)
}

fn assert_digest_shape(line: &BaselineLine) {
    let digest = &line.digest;
    assert_eq!(
        digest.len(),
        64,
        "{}: a SHA-256 of the answer is 64 digits",
        line.label
    );
    assert!(
        digest
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)),
        "{}: lowercase hexadecimal digits",
        line.label
    );
    assert!(
        line.request_digest == "-" || line.request_digest.len() == 64,
        "{}: the request digest is - or a SHA-256",
        line.label
    );
    assert!(line.length > 0, "{}: an empty answer", line.label);
}

/// The text the dispatcher gives for a request: `answer_any_encoded` followed by
/// `encode_answer_outcome`, the entry the command line tool and the bridge call.
fn dispatcher_text(input: &[u8]) -> String {
    encode_answer_outcome(&answer_any_encoded(input))
}

/// Requires `text` to be the record's answer: the exact text for an error, the
/// byte length and the SHA-256 for a result. A mismatch names the label.
fn assert_is_baseline(line: &BaselineLine, text: &str) {
    if line.kind == "error" {
        let expected = line.text.as_deref().expect("an error line holds its text");
        assert_eq!(
            text, expected,
            "{}: the error text differs from the record",
            line.label
        );
    } else {
        assert_eq!(
            text.len(),
            line.length,
            "{}: the byte length of the result differs from the record",
            line.label
        );
        assert_eq!(
            sha256_hex(text.as_bytes()),
            line.digest,
            "{}: the SHA-256 of the result differs from the record",
            line.label
        );
    }
}

fn record() -> Vec<BaselineLine> {
    let (_, lines) = parse_baseline(&read_text(BASELINE_PATH));
    lines
}

#[test]
fn baseline_is_the_frozen_0_5_capture() {
    let generated_text = read_text(GENERATED_PATH);
    let generated_digest = sha256_hex(generated_text.as_bytes());
    let content = read_text(BASELINE_PATH);
    let (header, lines) = parse_baseline(&content);

    assert_eq!(
        header,
        expected_header(&generated_digest),
        "the header of {BASELINE_PATH} is not the one this test records"
    );
    assert_eq!(
        generated_text,
        generated_file_text(&recorded_requests()),
        "{GENERATED_PATH} is not what the seed generates"
    );

    assert_eq!(lines.len(), case_count(), "the number of data lines");
    let labels: Vec<&str> = lines.iter().map(|line| line.label.as_str()).collect();
    let unique: BTreeSet<&str> = labels.iter().copied().collect();
    assert_eq!(unique.len(), labels.len(), "labels are unique");
    let expected: Vec<String> = all_cases().into_iter().map(|case| case.label).collect();
    assert_eq!(labels, expected, "the labels, in order");
    for line in &lines {
        assert_digest_shape(line);
    }
}

#[test]
fn baseline_0_5_holds_the_result_kinds_and_the_five_version_answer() {
    let lines = record();
    for kind in RESULT_KINDS {
        assert!(
            lines.iter().any(|line| line.kind == kind),
            "the record has no {kind} line"
        );
    }
    let probe = lines
        .iter()
        .find(|line| line.label == "c05/raw/tempo-ratio-at-0-6")
        .expect("the record has the 0.6 probe of contract 0.5");
    let text = probe.text.as_deref().expect("an error holds its text");
    assert!(
        text.contains(r#""supportedVersions":["0.1","0.2","0.3","0.4","0.5"]"#),
        "the 0.6 probe is refused with the five supported versions: {text}"
    );
    assert!(
        lines
            .iter()
            .filter(|line| line.label.starts_with("probe/"))
            .all(|line| line.kind == "error"),
        "every probe is a refusal on the 0.5 build"
    );
}

/// The SHA-256 of `outcomes-0-5.tsv`, as captured.
const BASELINE_DIGEST: &str = "292ff1bfb15922adaa3d0cf9e619d32cda625b08b720e50368d1367935ee672b";

/// The SHA-256 of `generated-0-5.jsonl`, as captured.
const GENERATED_DIGEST: &str = "bd123ea370a70851b5f1372ab9120eaf8b930a998a390ec396365219c27a44ad";

#[test]
fn the_0_5_record_keeps_its_hashes() {
    assert_eq!(
        sha256_hex(read_text(BASELINE_PATH).as_bytes()),
        BASELINE_DIGEST,
        "{BASELINE_PATH} is a frozen record and has changed"
    );
    assert_eq!(
        sha256_hex(read_text(GENERATED_PATH).as_bytes()),
        GENERATED_DIGEST,
        "{GENERATED_PATH} is a frozen record and has changed"
    );
}

// ---- the replay and the coverage of the record ------------------------------------------

/// E2, the one request of the record that names 0.6 (the 0.5 build refused it as an
/// unsupported version; the 0.6 build supports 0.6, so it answers it): its label and its
/// original bytes, kept as a literal. The live fixture of contract 0.5 was retargeted to
/// 0.7 in contract 0.6, to 0.8 in contract 0.7 and to 0.9 in contract 0.8 so that it stays an
/// unsupported-version probe; the record holds the SHA-256 of the 0.6 bytes, so the
/// original request is replayed from here.
const E2_LABEL: &str = "c05/raw/tempo-ratio-at-0-6";
const E2_ORIGINAL: &str = r#"{"version":"0.6","tempo":{"value":"400/3","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":2,"divisions":[7]}"#;
/// The model's answer to those bytes at 0.6, a committed fixture of contract 0.6.
const E2_ANSWER_FIXTURE: &str = "fixtures/contract-0.6/grid/tempo-ratio-original-probe-at-0-6.json";
/// The label of the same probe in the frozen 0.6 baseline, where it names 0.7 (an
/// unsupported version of the 0.6 build and a supported one of the 0.7 build), and the
/// model's answer to those bytes at 0.7, a committed fixture of contract 0.7.
const E2_LABEL_IN_0_6_BASELINE: &str = "live/contract-0.5/raw/tempo-ratio-at-0-6";
const E2_ANSWER_FIXTURE_AT_0_7: &str =
    "fixtures/contract-0.7/grid/tempo-ratio-original-probe-at-0-7.json";

#[test]
fn the_0_6_build_answers_every_case_as_the_record_does_except_the_retargeted_probe() {
    // Every request is sent as written (naming 0.5 or, for the 93 fixtures, the
    // version each names) and must give the recorded answer: an error by exact
    // text, a result by byte length and SHA-256. A fixture's request must also be
    // the one the record holds the digest of. The one exception is E2 (below): its
    // live fixture was retargeted, and the original request has a different answer.
    let record = record();
    let cases = all_cases();
    assert_eq!(record.len(), cases.len());
    let mut changed_requests = Vec::new();
    for (line, case) in record.iter().zip(&cases) {
        assert_eq!(line.label, case.label);
        if case.from_a_fixture && sha256_hex(&case.input) != line.request_digest {
            changed_requests.push(line.label.as_str());
            continue;
        }
        assert_is_baseline(line, &dispatcher_text(&case.input));
    }
    assert_eq!(
        changed_requests,
        [E2_LABEL],
        "the only live fixture whose request is not the recorded one"
    );
}

#[test]
fn e2_the_retargeted_probe_keeps_its_original_bytes_and_the_0_6_build_answers_them() {
    let record = record();
    let line = record
        .iter()
        .find(|line| line.label == E2_LABEL)
        .expect("the record has the probe");
    // The literal is the request the record holds the digest of, and the 0.5 build refused it.
    assert_eq!(
        sha256_hex(E2_ORIGINAL.as_bytes()),
        line.request_digest,
        "the literal is the recorded request"
    );
    assert_eq!(line.kind, "error", "the 0.5 build refused it");
    // The live fixture is the same request with only the version changed, to 0.9.
    let live = fixture_cases()
        .into_iter()
        .find(|case| case.label == E2_LABEL)
        .expect("the live fixture");
    let live = String::from_utf8(live.input).expect("UTF-8");
    let at_0_7 = E2_ORIGINAL.replacen(r#""version":"0.6""#, r#""version":"0.7""#, 1);
    assert_eq!(
        live,
        E2_ORIGINAL.replacen(r#""version":"0.6""#, r#""version":"0.9""#, 1)
    );
    // The build refuses the live probe as the unsupported version it now is, listing eight versions...
    assert_eq!(
        dispatcher_text(live.as_bytes()),
        concat!(
            r#"{"kind":"error","version":"0.1","requestedVersion":"0.9","code":"unsupported-version","message":"#,
            r#""Contract version 0.9 is not supported. Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.","#,
            r#""supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]}"#
        )
    );
    // ...answers the original bytes (naming 0.6) with the grid the independent model derived...
    let fixture = parse_grid_fixture(&read_text(E2_ANSWER_FIXTURE)).expect("the answer fixture");
    assert_eq!(
        fixture.request, E2_ORIGINAL,
        "the fixture holds the original request"
    );
    let Outcome::GridResult(expected) = &fixture.expected else {
        panic!("the original request is answered with a grid result");
    };
    assert_eq!(
        answer_encoded(E2_ORIGINAL.as_bytes()).as_ref(),
        Ok(expected)
    );
    assert!(
        dispatcher_text(E2_ORIGINAL.as_bytes())
            .starts_with(r#"{"kind":"grid-result","version":"0.6""#)
    );
    // ...and, separately, answers the 0.6 baseline's form of the probe (the same request
    // naming 0.7, whose bytes the 0.6 baseline holds the SHA-256 of) with the committed 0.7 result.
    let baseline = read_text("fixtures/compat/outcomes-0-6.tsv");
    let columns: Vec<&str> = baseline
        .lines()
        .find(|row| row.starts_with(&format!("{E2_LABEL_IN_0_6_BASELINE}\t")))
        .expect("the 0.6 baseline has the probe")
        .split('\t')
        .collect();
    assert_eq!(columns[1], "error", "the 0.6 build refused it");
    assert_eq!(sha256_hex(at_0_7.as_bytes()), columns[4]);
    let fixture =
        parse_grid_fixture(&read_text(E2_ANSWER_FIXTURE_AT_0_7)).expect("the 0.7 answer fixture");
    assert_eq!(fixture.request, at_0_7, "the fixture holds the 0.7 bytes");
    let Outcome::GridResult(expected) = &fixture.expected else {
        panic!("the 0.7 form is answered with a grid result");
    };
    assert_eq!(answer_encoded(at_0_7.as_bytes()).as_ref(), Ok(expected));
    assert!(
        dispatcher_text(at_0_7.as_bytes()).starts_with(r#"{"kind":"grid-result","version":"0.7""#)
    );
}

#[test]
fn most_generated_requests_of_each_operation_give_a_result() {
    // Runs on the generator alone, so the record does not hide behind errors.
    for operation in OPERATIONS {
        let prefix = format!("gen/{operation}/");
        let requests: Vec<(String, String)> = generated_requests()
            .into_iter()
            .filter(|(label, _)| label.starts_with(&prefix))
            .collect();
        assert_eq!(requests.len(), GENERATED_PER_OPERATION);
        let results = requests
            .iter()
            .filter(|(_, request)| {
                let text = dispatcher_text(request.as_bytes());
                !text.starts_with(r#"{"kind":"error""#)
            })
            .count();
        assert!(
            results * 100 >= requests.len() * MINIMUM_RESULT_PERCENT,
            "{operation}: only {results} of {} generated requests give a result",
            requests.len()
        );
    }
}

#[test]
fn every_probe_that_names_0_5_is_still_refused_by_the_0_6_build() {
    for (label, request) in probes() {
        let text = dispatcher_text(request.as_bytes());
        assert!(
            text.starts_with(r#"{"kind":"error""#),
            "{label}: expected a refusal, got {}",
            &text[..text.len().min(120)]
        );
    }
}
