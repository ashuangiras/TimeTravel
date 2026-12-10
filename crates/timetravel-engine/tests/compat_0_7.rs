//! The frozen 0.6 baseline for contract 0.7 (B4, commit 1).
//!
//! `fixtures/compat/outcomes-0-6.tsv` records what the **unchanged 0.6 build**
//! (source commit `bc36cfe`) answered to:
//!
//! * (a) the 95 fixtures of contract 0.6 (`fixtures/contract-0.6/`: 7 grid, 56
//!   operation examples, 32 raw cases) and the live fixtures that name a version
//!   the 0.6 build does not support, each line also carrying the SHA-256 of the
//!   request's bytes, so a later change of a live fixture file is detected and the
//!   original request can be replayed from a literal;
//! * (b) seeded requests that name `"0.6"`, 20 for each of the ten operations, with
//!   ratio and decimal tempos and, in part, positions before bar 1 (their texts are
//!   in `fixtures/compat/generated-0-6.jsonl`);
//! * (c) 30 probes that name `"0.6"` and carry a `changes` member, an empty list, one
//!   valid entry and one malformed entry for each operation: the refusals (unknown
//!   field `changes`) the 0.7 gate must keep giving to a request that names 0.6 (their
//!   texts are in the same jsonl, after (b)).
//!
//! The record is immutable by construction, as the earlier records are: it is
//! written once, by [`capture_outcomes_0_6`], which calls only the 0.6 build's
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
//! cargo test --release -p timetravel-engine --locked --test compat_0_7 -- --ignored --exact capture_outcomes_0_6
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
const COMMIT: &str = "bc36cfe9b63b1d27b85151e3bec31d707ee851e7";

/// The git tree hash of each `src` folder the baseline comes from
/// (`git rev-parse HEAD:<folder>` at [`COMMIT`]).
const SOURCE_TREES: [(&str, &str); 4] = [
    (
        "crates/timetravel-contract/src",
        "1818d134d42bb7bed06e84965d786a6f42850976",
    ),
    (
        "crates/timetravel-engine/src",
        "bfe677c37e61951c3fcf6af9c9c3592f0f22e990",
    ),
    (
        "crates/timetravel-cli/src",
        "35c0ca3d65731ae967f7ccbf6016809df1a3e286",
    ),
    (
        "crates/timetravel-bridge/src",
        "92ce30d81ba885cf29e1d3c4dd5246c9e9b56e77",
    ),
];

const BASELINE_PATH: &str = "fixtures/compat/outcomes-0-6.tsv";
const GENERATED_PATH: &str = "fixtures/compat/generated-0-6.jsonl";

/// The seed of the generated requests (SplitMix64).
const SEED: u64 = 0x0007_2026_1209_0001;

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

/// The fixture folders of contract 0.6 and the number of files each holds.
const FIXTURE_FOLDERS: [(&str, usize); 3] = [("grid", 7), ("ops", 56), ("raw", 32)];

/// The live fixtures, outside `fixtures/contract-0.6/`, whose request names a version
/// the 0.6 build does not support (found by scanning every `raw/` folder under
/// `fixtures/`): their path under `fixtures/` without the extension. Each is a raw case.
const LIVE_FIXTURES: [&str; 4] = [
    "contract-0.5/raw/tempo-ratio-at-0-6",
    "raw/unsupported-version-0-9",
    "raw/version-99",
    "raw/version-99-0",
];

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

fn small(value: u64) -> i64 {
    i64::try_from(value).expect("a small number")
}

/// One timeline: its four fields as JSON text (a ratio or a decimal tempo) and its
/// spans per bar.
struct Timeline {
    fields: &'static str,
    spans: u64,
}

const TIMELINES: [Timeline; 9] = [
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
    Timeline {
        fields: r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#,
        spans: 4,
    },
    Timeline {
        fields: r#""tempo":{"value":"133.5","note":"quarter"},"meter":{"numerator":3,"denominator":4},"beatGrouping":[1,1,1],"sampleRate":44100"#,
        spans: 3,
    },
    Timeline {
        fields: r#""tempo":{"value":"90.25","note":"eighth"},"meter":{"numerator":6,"denominator":8},"beatGrouping":[3,3],"sampleRate":96000"#,
        spans: 2,
    },
];

const UNITS: [&str; 5] = ["frames", "seconds", "whole-notes", "bars", "spans"];

fn fraction_text(numerator: u64, denominator: u64) -> String {
    format!(r#"{{"numerator":"{numerator}","denominator":"{denominator}"}}"#)
}

fn signed_fraction_text(numerator: i64, denominator: u64) -> String {
    format!(r#"{{"numerator":"{numerator}","denominator":"{denominator}"}}"#)
}

/// A bar before bar 1 or bar 1 itself: -5 to 1.
fn low_bar(generator: &mut Generator) -> i64 {
    -5 + small(generator.below(7))
}

/// A coordinate in one of `bars` bars starting at `first_bar`; when `signed`, one time in
/// four it is in the bars from -5 to 1 instead.
fn coordinate_text(
    generator: &mut Generator,
    spans: u64,
    first_bar: i64,
    bars: u64,
    signed: bool,
) -> String {
    let denominator = 2 + generator.below(12);
    let numerator = generator.below(denominator);
    let span = 1 + generator.below(spans);
    let bar = if signed && generator.below(4) == 0 {
        low_bar(generator)
    } else {
        first_bar + small(generator.below(bars))
    };
    format!(
        r#"{{"bar":{bar},"span":{span},"fraction":{}}}"#,
        fraction_text(numerator, denominator)
    )
}

/// A frame text below `bound`; one time in five it is negative.
fn frame_text(generator: &mut Generator, bound: u64) -> String {
    if generator.below(5) == 0 {
        format!("-{}", 1 + generator.below(bound))
    } else {
        generator.below(bound).to_string()
    }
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
    let start_bar = if generator.below(4) == 0 {
        low_bar(generator)
    } else {
        1 + small(generator.below(300))
    };
    format!(
        r#"{{"version":"0.6",{operation}{},"startBar":{start_bar},"barCount":{}{}{}}}"#,
        timeline.fields,
        1 + generator.below(4),
        divisions_member(generator, true),
        rounding_member(generator),
    )
}

fn generated_resolve(generator: &mut Generator) -> String {
    let timeline = generator.pick(&TIMELINES);
    let points: Vec<String> = (0..1 + generator.below(4))
        .map(|_| coordinate_text(generator, timeline.spans, 1, 300, true))
        .collect();
    format!(
        r#"{{"version":"0.6","operation":"resolve",{},"points":[{}]{}{}}}"#,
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
                let frame = frame_text(generator, 2_000_000);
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
                    coordinate_text(generator, timeline.spans, 1, 300, true)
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
        r#"{{"version":"0.6","operation":"reexpress",{},"points":[{}],"sampleRates":[{}]{}}}"#,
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
                let numerator = small(generator.below(denominator * 60));
                let numerator = if generator.below(5) == 0 {
                    -numerator
                } else {
                    numerator
                };
                format!(
                    r#"{{"seconds":{}}}"#,
                    signed_fraction_text(numerator, denominator)
                )
            }
            1 => {
                let denominator = 2 + generator.below(9);
                format!(
                    r#"{{"frame":"{}","remainder":{}}}"#,
                    frame_text(generator, 2_000_000),
                    fraction_text(generator.below(denominator), denominator)
                )
            }
            _ => format!(r#"{{"frame":"{}"}}"#, frame_text(generator, 2_000_000)),
        })
        .collect();
    format!(
        r#"{{"version":"0.6","operation":"locate",{},"times":[{}]{}{}}}"#,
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
            let from = coordinate_text(generator, timeline.spans, 50, 150, true);
            let unit = *generator.pick(&UNITS);
            let (magnitude, denominator) = match unit {
                "frames" => (1 + generator.below(50_000), 1),
                "seconds" => (1 + generator.below(3), 1 + generator.below(4)),
                _ => (1 + generator.below(3), 1 + generator.below(5)),
            };
            let numerator = small(magnitude);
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
        r#"{{"version":"0.6","operation":"offset",{},"items":[{}]{}{}}}"#,
        timeline.fields,
        items.join(","),
        divisions_member(generator, false),
        rounding_member(generator),
    )
}

/// A `window` or a `count` request: a frame range, one time in five starting before
/// frame 0, and one to three divisions.
fn generated_window(generator: &mut Generator, operation: &str, longest: u64) -> String {
    let timeline = generator.pick(&TIMELINES);
    let first = if generator.below(5) == 0 {
        -small(1 + generator.below(200_000))
    } else {
        small(generator.below(3_000_000))
    };
    let end = first + 1 + small(generator.below(longest));
    let divisions: Vec<String> = (0..1 + generator.below(3))
        .map(|_| (1 + generator.below(11)).to_string())
        .collect();
    format!(
        r#"{{"version":"0.6","operation":"{operation}",{},"window":{{"firstFrame":"{first}","endFrameExclusive":"{end}"}},"divisions":[{}]{}}}"#,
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

fn anchor_text(
    generator: &mut Generator,
    spans: u64,
    first_bar: i64,
    bars: u64,
    signed: bool,
) -> String {
    let coordinate = coordinate_text(generator, spans, first_bar, bars, signed);
    format!(r#","anchor":{{"coordinate":{coordinate}}}"#)
}

fn generated_phase(generator: &mut Generator) -> String {
    let timeline = generator.pick(&TIMELINES);
    let points: Vec<String> = (0..1 + generator.below(5))
        .map(|_| {
            if generator.below(4) == 0 {
                let denominator = 1 + generator.below(12);
                let numerator = small(generator.below(denominator * 40));
                let numerator = if generator.below(5) == 0 {
                    -numerator
                } else {
                    numerator
                };
                format!(
                    r#"{{"seconds":{}}}"#,
                    signed_fraction_text(numerator, denominator)
                )
            } else {
                format!(
                    r#"{{"coordinate":{}}}"#,
                    coordinate_text(generator, timeline.spans, 1, 300, true)
                )
            }
        })
        .collect();
    let anchor = if generator.below(2) == 0 {
        anchor_text(generator, timeline.spans, 1, 5, true)
    } else {
        String::new()
    };
    format!(
        r#"{{"version":"0.6","operation":"phase",{},"cycleLength":{},"points":[{}]{anchor}}}"#,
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
    let anchor = anchor_text(generator, timeline.spans, 50, 250, false);
    format!(
        r#"{{"version":"0.6","operation":"unphase",{},"cycleLength":{}{anchor},"items":[{}]}}"#,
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
        anchor_text(generator, timeline.spans, 1, 20, true)
    } else {
        String::new()
    };
    format!(
        r#"{{"version":"0.6","operation":"coincidence",{},"cycleLengths":[{}]{count}{anchor}{}}}"#,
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

// ---- the probes: a request that names 0.6 and carries `changes` -----------------------------

/// The timeline of every probe: 400/3 quarter notes a minute, 4/4, 48 kHz.
const PROBE_TIMELINE: &str = r#""tempo":{"value":"400/3","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#;

const BAR_1: &str = r#"{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}}"#;

const ONE: &str = r#"{"numerator":"1","denominator":"1"}"#;
const THREE: &str = r#"{"numerator":"3","denominator":"1"}"#;

/// The three `changes` values of every operation's probes, by variant.
const CHANGES_VARIANTS: [(&str, &str); 3] = [
    ("empty", r#""changes":[]"#),
    (
        "valid",
        r#""changes":[{"at":{"bar":3},"tempo":{"value":"90","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[3,2,2]}]"#,
    ),
    ("malformed", r#""changes":[{"at":{"bar":1}}]"#),
];

/// The members, after the timeline, that make a complete valid 0.6 request of
/// `operation` (the grid is written with its explicit operation).
fn operation_members(operation: &str) -> String {
    match operation {
        "grid" => r#""startBar":1,"barCount":2,"divisions":[2]"#.to_owned(),
        "resolve" => {
            r#""points":[{"bar":2,"span":2,"fraction":{"numerator":"1","denominator":"3"}}]"#
                .to_owned()
        }
        "reexpress" => r#""points":[{"frame":"96000"}],"sampleRates":[44100]"#.to_owned(),
        "locate" => r#""times":[{"frame":"96000"}]"#.to_owned(),
        "offset" => {
            format!(r#""items":[{{"from":{BAR_1},"by":{{"amount":{ONE},"unit":"frames"}}}}]"#)
        }
        "window" | "count" => {
            r#""window":{"firstFrame":"0","endFrameExclusive":"96000"},"divisions":[2]"#.to_owned()
        }
        "phase" => format!(
            r#""cycleLength":{{"amount":{ONE},"unit":"bars"}},"points":[{{"coordinate":{BAR_1}}}]"#
        ),
        "unphase" => format!(
            r#""cycleLength":{{"amount":{ONE},"unit":"bars"}},"anchor":{{"coordinate":{BAR_1}}},"items":[{{"cycle":"1","phase":{{"numerator":"0","denominator":"1"}}}}]"#
        ),
        _ => format!(r#""cycleLengths":[{{"amount":{THREE},"unit":"bars"}}]"#),
    }
}

/// A request of `operation` that names 0.6, with `extra` (a `changes` member or nothing).
fn probe_request(operation: &str, extra: &str) -> String {
    let members = operation_members(operation);
    let tail = if extra.is_empty() {
        String::new()
    } else {
        format!(",{extra}")
    };
    format!(r#"{{"version":"0.6","operation":"{operation}",{PROBE_TIMELINE},{members}{tail}}}"#)
}

/// The 30 probes, in file order, with their labels.
fn probes() -> Vec<(String, String)> {
    let mut list = Vec::new();
    for operation in OPERATIONS {
        for (variant, changes) in CHANGES_VARIANTS {
            list.push((
                format!("c06/changes/{operation}-{variant}"),
                probe_request(operation, changes),
            ));
        }
    }
    list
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

/// The cases of (a): the 95 fixtures of contract 0.6, each folder sorted by name, then
/// the live fixtures that name a version the 0.6 build does not support.
fn fixture_cases() -> Vec<Case> {
    let mut cases = Vec::new();
    for (folder, expected_count) in FIXTURE_FOLDERS {
        let files = json_files(&format!("fixtures/contract-0.6/{folder}"));
        assert_eq!(
            files.len(),
            expected_count,
            "the contract-0.6 {folder} fixtures"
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
                label: format!("c06/{folder}/{name}"),
                input,
                from_a_fixture: true,
            });
        }
    }
    for path in LIVE_FIXTURES {
        let text = read_text(&format!("fixtures/{path}.json"));
        let input = parse_raw_input_case(&text)
            .unwrap_or_else(|error| panic!("{path}: {error:?}"))
            .input
            .to_bytes();
        cases.push(Case {
            label: format!("live/{path}"),
            input,
            from_a_fixture: true,
        });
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

/// The number of cases: 95 fixtures of contract 0.6, the live fixtures, the generated
/// requests and the probes.
fn case_count() -> usize {
    95 + LIVE_FIXTURES.len() + OPERATIONS.len() * GENERATED_PER_OPERATION + probes().len()
}

// ---- the header --------------------------------------------------------------------------

/// The header lines the file must start with, in order.
fn expected_header(generated_digest: &str) -> Vec<String> {
    let mut header = vec![
        "# The frozen 0.6 baseline (contract 0.7, B4 commit 1). Never rewritten.".to_owned(),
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
        "# columns: label, kind (a result kind or error), byte length of the response text, SHA-256 of it, SHA-256 of the request bytes for a fixture or - for a generated request or probe, and for an error the full text"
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

/// Writes `fixtures/compat/outcomes-0-6.tsv` and `generated-0-6.jsonl` once, from
/// the unchanged 0.6 build.
#[test]
#[ignore = "writes fixtures/compat/outcomes-0-6.tsv and generated-0-6.jsonl once, on the unchanged tree; run with --ignored --exact capture_outcomes_0_6 (release mode)"]
fn capture_outcomes_0_6() {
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
fn baseline_is_the_frozen_0_6_capture() {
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
fn baseline_0_6_holds_the_result_kinds_the_six_version_answers_and_the_changes_refusals() {
    let lines = record();
    for kind in RESULT_KINDS {
        assert!(
            lines.iter().any(|line| line.kind == kind),
            "the record has no {kind} line"
        );
    }
    for label in [
        "c06/raw/version-0-7-is-unsupported",
        "live/contract-0.5/raw/tempo-ratio-at-0-6",
        "live/raw/unsupported-version-0-9",
        "live/raw/version-99-0",
    ] {
        let line = lines
            .iter()
            .find(|line| line.label == label)
            .unwrap_or_else(|| panic!("the record has {label}"));
        let text = line.text.as_deref().expect("an error holds its text");
        assert!(
            text.contains(r#""code":"unsupported-version""#)
                && text.contains(r#""supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6"]"#),
            "{label}: refused with the six supported versions: {text}"
        );
    }
    let changes: Vec<&BaselineLine> = lines
        .iter()
        .filter(|line| line.label.starts_with("c06/changes/"))
        .collect();
    assert_eq!(changes.len(), 30, "the 30 probes that carry `changes`");
    for line in changes {
        let text = line.text.as_deref().expect("a probe is a refusal");
        assert!(
            line.kind == "error" && is_changes_refusal(text),
            "{}: expected the unknown-field refusal at changes, got {text}",
            line.label
        );
    }
}

/// Whether `text` is the 0.6 build's `unknown-field` refusal of the `changes` member.
fn is_changes_refusal(text: &str) -> bool {
    text.starts_with(r#"{"kind":"error""#)
        && text.contains(r#""code":"invalid-field""#)
        && text.contains(r#""rule":"unknown-field""#)
        && text.contains(r#""field":"changes""#)
}

/// The SHA-256 of `outcomes-0-6.tsv`, as captured.
const BASELINE_DIGEST: &str = "b926f9b47df4d035bac95560f64c888cd9eb8b05f260d681820155779629cc31";

/// The SHA-256 of `generated-0-6.jsonl`, as captured.
const GENERATED_DIGEST: &str = "82e8edb3909deb955009b5e076c9ca73ff1137b2375a68a85963e2d5e2e2a91d";

#[test]
fn the_0_6_record_keeps_its_hashes() {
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

/// The live fixtures of the record whose request names 0.7 (an unsupported version of the
/// 0.6 build, a supported one of the 0.7 build): class A, the version-activation probes.
/// A retarget to 0.9 (done in contract 0.8; it was 0.8 in contract 0.7) makes its live request differ from the recorded
/// one; the original request is kept below as a literal and the record holds its SHA-256.
const CLASS_A_LABELS: [&str; 2] = [
    "c06/raw/version-0-7-is-unsupported",
    "live/contract-0.5/raw/tempo-ratio-at-0-6",
];

/// The original request of each label in [`CLASS_A_LABELS`], in the same order.
const CLASS_A_ORIGINALS: [&str; 2] = [
    r#"{"version":"0.7","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":1,"divisions":[]}"#,
    r#"{"version":"0.7","tempo":{"value":"400/3","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":2,"divisions":[7]}"#,
];

/// The model's answer to each original request at 0.7, a committed fixture of contract 0.7
/// (derived by `fixtures/derivation/probe_results_0_7.py`, never by the engine), in the
/// same order as [`CLASS_A_LABELS`].
const CLASS_A_RESULT_FIXTURES: [&str; 2] = [
    "fixtures/contract-0.7/grid/version-0-7-original-probe-at-0-7.json",
    "fixtures/contract-0.7/grid/tempo-ratio-original-probe-at-0-7.json",
];

/// What the 0.8 build answers to a request that names 0.9, written out in full.
const UNSUPPORTED_0_9: &str = concat!(
    r#"{"kind":"error","version":"0.1","requestedVersion":"0.9","code":"unsupported-version","#,
    r#""message":"Contract version 0.9 is not supported. Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.","#,
    r#""supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]}"#
);

/// Class L, the supported-list changes: the recorded unsupported-version answers of
/// requests that name a still unsupported version. They list the six versions the 0.6
/// build supported; the 0.8 build lists eight. Each is compared exactly, as written only.
const CLASS_L_LABELS: [&str; 2] = ["live/raw/unsupported-version-0-9", "live/raw/version-99-0"];

/// What the 0.8 build answers to each request of [`CLASS_L_LABELS`], written out in full
/// (not built from the supported-version constant), in the same order.
const CLASS_L_NOW: [&str; 2] = [
    concat!(
        r#"{"kind":"error","version":"0.1","requestedVersion":"0.9","code":"unsupported-version","#,
        r#""message":"Contract version 0.9 is not supported. Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.","#,
        r#""supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]}"#
    ),
    concat!(
        r#"{"kind":"error","version":"0.1","requestedVersion":"99.0","code":"unsupported-version","#,
        r#""message":"Contract version 99.0 is not supported. Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.","#,
        r#""supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]}"#
    ),
];

#[test]
fn the_0_6_build_answers_every_case_as_the_record_does_except_a_retargeted_probe() {
    // Every request is sent as written (naming 0.6 or, for the fixtures, the version
    // each names) and must give the recorded answer: an error by exact text, a result
    // by byte length and SHA-256. A fixture's request must also be the one the record
    // holds the digest of. The exceptions are the class A probes, retargeted to 0.9
    // (their answers are checked apart, in the class A test below), and the class L
    // lines, whose answer is compared with its literal (derived from the record in the
    // class L test below).
    let record = record();
    let cases = all_cases();
    assert_eq!(record.len(), cases.len());
    let mut changed_requests = Vec::new();
    let mut list_changed = Vec::new();
    for (line, case) in record.iter().zip(&cases) {
        assert_eq!(line.label, case.label);
        if case.from_a_fixture && sha256_hex(&case.input) != line.request_digest {
            changed_requests.push(line.label.as_str());
            continue;
        }
        if let Some(index) = CLASS_L_LABELS.iter().position(|label| *label == line.label) {
            assert_eq!(
                dispatcher_text(&case.input),
                CLASS_L_NOW[index],
                "{}: the class L answer",
                line.label
            );
            list_changed.push(line.label.as_str());
            continue;
        }
        assert_is_baseline(line, &dispatcher_text(&case.input));
    }
    assert_eq!(
        changed_requests, CLASS_A_LABELS,
        "the only live fixtures whose request is not the recorded one are the class A probes"
    );
    assert_eq!(list_changed, CLASS_L_LABELS);
}

#[test]
fn class_l_the_recorded_lists_of_six_versions_become_the_eight_version_answers() {
    // The recorded lines that are an unsupported-version answer, apart from the class A
    // probes (whose requests name 0.7), are exactly the class L lines.
    let record = record();
    let found: Vec<&str> = record
        .iter()
        .filter(|line| {
            line.text
                .as_deref()
                .is_some_and(|text| text.contains(r#""code":"unsupported-version""#))
                && !CLASS_A_LABELS.contains(&line.label.as_str())
        })
        .map(|line| line.label.as_str())
        .collect();
    assert_eq!(found, CLASS_L_LABELS);
    let cases = fixture_cases();
    let (message_old, message_new) = (
        "Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6.",
        "Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.",
    );
    let (list_old, list_new) = (
        r#""supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6"]"#,
        r#""supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]"#,
    );
    for (label, now) in CLASS_L_LABELS.into_iter().zip(CLASS_L_NOW) {
        let line = record
            .iter()
            .find(|line| line.label == label)
            .unwrap_or_else(|| panic!("the record has {label}"));
        let old = line.text.clone().expect("an error line holds its text");
        assert_eq!(old.matches(message_old).count(), 1, "{label}");
        assert_eq!(old.matches(list_old).count(), 1, "{label}");
        let edited = old
            .replace(message_old, message_new)
            .replace(list_old, list_new);
        assert_ne!(edited, old, "{label}");
        assert_eq!(edited, now, "{label}: the record with only the two edits");
        let case = cases
            .iter()
            .find(|case| case.label == label)
            .unwrap_or_else(|| panic!("the live fixture {label}"));
        assert_eq!(
            sha256_hex(&case.input),
            line.request_digest,
            "{label}: the live request is the recorded one"
        );
        assert_eq!(
            dispatcher_text(&case.input),
            edited,
            "{label}: the live answer"
        );
    }
}

#[test]
fn the_class_a_originals_are_the_recorded_requests() {
    let record = record();
    let cases = fixture_cases();
    for ((label, original), result_fixture) in CLASS_A_LABELS
        .into_iter()
        .zip(CLASS_A_ORIGINALS)
        .zip(CLASS_A_RESULT_FIXTURES)
    {
        let line = record
            .iter()
            .find(|line| line.label == label)
            .unwrap_or_else(|| panic!("the record has {label}"));
        assert_eq!(
            sha256_hex(original.as_bytes()),
            line.request_digest,
            "{label}: the literal is the recorded request"
        );
        assert_eq!(line.kind, "error", "{label}: the 0.6 build refused it");

        // The live fixture is the original with only its version string changed, to 0.9,
        // and the 0.8 build refuses it as the unsupported version it now is.
        let live = cases
            .iter()
            .find(|case| case.label == label)
            .unwrap_or_else(|| panic!("the live fixture {label}"));
        let live = String::from_utf8(live.input.clone()).expect("UTF-8");
        let retargeted = original.replacen(r#""version":"0.7""#, r#""version":"0.9""#, 1);
        assert_ne!(retargeted, original, "{label}");
        assert_eq!(
            live, retargeted,
            "{label}: the live request is the 0.9 retarget"
        );
        assert_eq!(
            dispatcher_text(live.as_bytes()),
            UNSUPPORTED_0_9,
            "{label}: the retargeted probe"
        );

        // The original bytes are now a valid 0.7 request: the answer is the committed
        // result the independent model derived, compared exactly (a different expected
        // value from the retarget's error above).
        let fixture = parse_grid_fixture(&read_text(result_fixture))
            .unwrap_or_else(|error| panic!("{result_fixture}: {error:?}"));
        assert_eq!(
            fixture.request, original,
            "{label}: the fixture holds the original request"
        );
        let Outcome::GridResult(expected) = &fixture.expected else {
            panic!("{label}: the committed 0.7 answer is a grid result");
        };
        assert_eq!(
            answer_encoded(original.as_bytes()).as_ref(),
            Ok(expected),
            "{label}: the original request now gives the committed 0.7 result"
        );
        assert!(
            dispatcher_text(original.as_bytes())
                .starts_with(r#"{"kind":"grid-result","version":"0.7","#),
            "{label}"
        );
    }
}

#[test]
fn the_generated_requests_name_0_6_and_most_of_each_operation_give_a_result() {
    // Runs on the generator alone, so the record does not hide behind errors.
    for operation in OPERATIONS {
        let prefix = format!("gen/{operation}/");
        let requests: Vec<(String, String)> = generated_requests()
            .into_iter()
            .filter(|(label, _)| label.starts_with(&prefix))
            .collect();
        assert_eq!(requests.len(), GENERATED_PER_OPERATION);
        for (label, request) in &requests {
            assert!(
                request.starts_with(r#"{"version":"0.6","#)
                    && request.matches(r#""version""#).count() == 1,
                "{label}: names 0.6 once"
            );
        }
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
fn every_changes_probe_is_refused_only_for_changes_and_is_otherwise_a_valid_request() {
    let list = probes();
    assert_eq!(list.len(), 30);
    for (label, request) in &list {
        let text = dispatcher_text(request.as_bytes());
        assert!(
            is_changes_refusal(&text),
            "{label}: expected the unknown-field refusal at changes, got {}",
            &text[..text.len().min(160)]
        );
    }
    for operation in OPERATIONS {
        let request = probe_request(operation, "");
        let text = dispatcher_text(request.as_bytes());
        assert!(
            text.starts_with(&format!(r#"{{"kind":"{operation}-result""#)),
            "{operation}: the probe without changes is not a result: {}",
            &text[..text.len().min(160)]
        );
    }
}
