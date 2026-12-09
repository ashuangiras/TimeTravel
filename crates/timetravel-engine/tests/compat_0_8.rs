//! The frozen 0.7 baseline for the exact-crate delivery (B5, commit 1).
//!
//! `fixtures/compat/outcomes-0-7.tsv` records what the **unchanged 0.7 build**
//! (source commit `1b32b28`) answered to:
//!
//! * (b) seeded requests that name `"0.7"`, 5 for each of the ten operations, with ratio
//!   and decimal tempos, in part positions before bar 1 and, in about half of them, a valid
//!   `changes` list of one to six entries with varying tempo, meter and beat grouping (their
//!   texts are in `fixtures/compat/generated-0-7.jsonl`);
//! * (c) 20 arithmetic corner cases, labelled `corner/<name>`, listed in the same jsonl after
//!   (b): requests that force the wide exact-arithmetic path and reduced results at the bound
//!   and one past it (the B4 one-decimal map, a map that alternates two tempos to bar 257,
//!   four coprime 12-digit tempos, the slowest tempo at the largest bar, wide intermediates in
//!   `coincidence`, `phase`, `unphase`, `reexpress`, `locate` and `offset`).
//!
//! The 108 fixtures of contract 0.7 and the 30 probes of the 0.6 record carry their own
//! committed expectations, so this record does not copy them.
//!
//! The record is immutable by construction, as the earlier records are: it is written once,
//! by [`capture_outcomes_0_7`], which calls only the 0.7 build's `answer_any_encoded` and
//! `encode_answer_outcome`; the capture refuses to run unless the four `src` folders are the
//! trees recorded below and refuses to overwrite a file; and the tests below check the header,
//! the labels and the SHA-256 of both files. There is no version bump in B5, so every line
//! must replay equal on the extracted build, with no exception.
//!
//! The file is tab-separated, one case per line, after the header lines that start with `#`:
//!
//! ```text
//! label <TAB> kind <TAB> byte length <TAB> SHA-256 <TAB> - [<TAB> the full text of an error]
//! ```
//!
//! Capture, once, on the unchanged tree (release mode, with a time limit):
//!
//! ```text
//! cargo test --release -p timetravel-engine --locked --test compat_0_8 -- --ignored --exact capture_outcomes_0_7
//! ```

#[allow(dead_code)]
#[path = "../../timetravel-measure/src/compat_sha256.rs"]
mod compat_sha256;

use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use timetravel_contract::encode_answer_outcome;
use timetravel_engine::api::answer_any_encoded;

use compat_sha256::sha256_hex;

// ---- what the baseline was captured from ------------------------------------------------

/// The commit of the unchanged source the baseline comes from.
const COMMIT: &str = "1b32b28da50bad72e1683e30ded895ce13db827f";

/// The git tree hash of each `src` folder the baseline comes from
/// (`git rev-parse HEAD:<folder>` at [`COMMIT`]).
const SOURCE_TREES: [(&str, &str); 4] = [
    (
        "crates/timetravel-contract/src",
        "8ab97838a4a879f10f207ffdcd33254f87f80954",
    ),
    (
        "crates/timetravel-engine/src",
        "11a3e86a008b78d2347e8353f5fbe33e8e9f6156",
    ),
    (
        "crates/timetravel-cli/src",
        "33d1142e28bcd6b1c01950855f7bcdc0bb6891d4",
    ),
    (
        "crates/timetravel-bridge/src",
        "0e5fe84828cdc83523c196588d8c28bfaf2a0352",
    ),
];

const BASELINE_PATH: &str = "fixtures/compat/outcomes-0-7.tsv";
const GENERATED_PATH: &str = "fixtures/compat/generated-0-7.jsonl";

/// The seed of the generated requests (SplitMix64).
const SEED: u64 = 0x0007_2026_1209_0002;

/// How many requests of each of the ten operations are generated (baseline S, reduced to 5
/// by the stop rule when the first capture of 10 measured over 100,000 bytes).
const GENERATED_PER_OPERATION: usize = 5;

/// The number of arithmetic corner cases.
const CORNER_COUNT: usize = 20;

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

/// The tempos a change may take (decimal and ratio) and the counted notes it may use.
const CHANGE_TEMPOS: [&str; 8] = [
    "120", "95.5", "133.25", "241/2", "1000/7", "97/4", "60", "200",
];
const CHANGE_NOTES: [&str; 3] = ["quarter", "eighth", "half"];

/// One definition of a change (tempo, meter and beat grouping) with as many spans per bar as
/// the base timeline has, so every generated span number stays valid in every segment.
fn definition_text(generator: &mut Generator, spans: u64) -> String {
    let grouping: Vec<u64> = (0..spans).map(|_| 1 + generator.below(4)).collect();
    let numerator: u64 = grouping.iter().sum();
    let denominator = *generator.pick(&[4_u64, 8]);
    let dotted = if generator.below(3) == 0 {
        r#","dotted":true"#
    } else {
        ""
    };
    let grouping: Vec<String> = grouping.iter().map(ToString::to_string).collect();
    format!(
        r#""tempo":{{"value":"{}","note":"{}"{dotted}}},"meter":{{"numerator":{numerator},"denominator":{denominator}}},"beatGrouping":[{}]"#,
        generator.pick(&CHANGE_TEMPOS),
        generator.pick(&CHANGE_NOTES),
        grouping.join(","),
    )
}

/// In about half of the requests, a valid `changes` member of one to six entries at
/// increasing bars from 2.
fn changes_member(generator: &mut Generator, spans: u64) -> String {
    if generator.below(2) != 0 {
        return String::new();
    }
    let mut bar = 1_u64;
    let entries: Vec<String> = (0..1 + generator.below(6))
        .map(|_| {
            bar += 1 + generator.below(25);
            format!(
                r#"{{"at":{{"bar":{bar}}},{}}}"#,
                definition_text(generator, spans)
            )
        })
        .collect();
    format!(r#","changes":[{}]"#, entries.join(","))
}

/// The timeline members of a request, followed in part by a `changes` member.
fn timeline_members(generator: &mut Generator, timeline: &Timeline) -> String {
    format!(
        "{}{}",
        timeline.fields,
        changes_member(generator, timeline.spans)
    )
}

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
    let fields = timeline_members(generator, timeline);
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
        r#"{{"version":"0.7",{operation}{fields},"startBar":{start_bar},"barCount":{}{}{}}}"#,
        1 + generator.below(4),
        divisions_member(generator, true),
        rounding_member(generator),
    )
}

fn generated_resolve(generator: &mut Generator) -> String {
    let timeline = generator.pick(&TIMELINES);
    let fields = timeline_members(generator, timeline);
    let points: Vec<String> = (0..1 + generator.below(4))
        .map(|_| coordinate_text(generator, timeline.spans, 1, 300, true))
        .collect();
    format!(
        r#"{{"version":"0.7","operation":"resolve",{fields},"points":[{}]{}{}}}"#,
        points.join(","),
        divisions_member(generator, false),
        rounding_member(generator),
    )
}

fn generated_reexpress(generator: &mut Generator) -> String {
    let timeline = generator.pick(&TIMELINES);
    let fields = timeline_members(generator, timeline);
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
        r#"{{"version":"0.7","operation":"reexpress",{fields},"points":[{}],"sampleRates":[{}]{}}}"#,
        points.join(","),
        rates.join(","),
        rounding_member(generator),
    )
}

fn generated_locate(generator: &mut Generator) -> String {
    let timeline = generator.pick(&TIMELINES);
    let fields = timeline_members(generator, timeline);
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
        r#"{{"version":"0.7","operation":"locate",{fields},"times":[{}]{}{}}}"#,
        times.join(","),
        divisions_member(generator, false),
        rounding_member(generator),
    )
}

fn generated_offset(generator: &mut Generator) -> String {
    let timeline = generator.pick(&TIMELINES);
    let fields = timeline_members(generator, timeline);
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
        r#"{{"version":"0.7","operation":"offset",{fields},"items":[{}]{}{}}}"#,
        items.join(","),
        divisions_member(generator, false),
        rounding_member(generator),
    )
}

/// A `window` or a `count` request: a frame range, one time in five starting before
/// frame 0, and one to three divisions.
fn generated_window(generator: &mut Generator, operation: &str, longest: u64) -> String {
    let timeline = generator.pick(&TIMELINES);
    let fields = timeline_members(generator, timeline);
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
        r#"{{"version":"0.7","operation":"{operation}",{fields},"window":{{"firstFrame":"{first}","endFrameExclusive":"{end}"}},"divisions":[{}]{}}}"#,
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
    let fields = timeline_members(generator, timeline);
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
        r#"{{"version":"0.7","operation":"phase",{fields},"cycleLength":{},"points":[{}]{anchor}}}"#,
        cycle_length_text(generator),
        points.join(","),
    )
}

fn generated_unphase(generator: &mut Generator) -> String {
    let timeline = generator.pick(&TIMELINES);
    let fields = timeline_members(generator, timeline);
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
        r#"{{"version":"0.7","operation":"unphase",{fields},"cycleLength":{}{anchor},"items":[{}]}}"#,
        cycle_length_text(generator),
        items.join(","),
    )
}

fn generated_coincidence(generator: &mut Generator) -> String {
    let timeline = generator.pick(&TIMELINES);
    let fields = timeline_members(generator, timeline);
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
        r#"{{"version":"0.7","operation":"coincidence",{fields},"cycleLengths":[{}]{count}{anchor}{}}}"#,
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

// ---- the 20 arithmetic corner cases ------------------------------------------------------

/// The class a corner case must have, decided before the capture.
enum Expect {
    /// A result of this kind.
    Result(&'static str),
    /// The refusal `unrepresentable-value`, rule `exact-value-bound`, at this field.
    Beyond(&'static str),
}

struct Corner {
    name: &'static str,
    request: String,
    expect: Expect,
}

/// The timeline of most corner cases: quarter notes, 4/4 grouped [1,1,1,1], 48 kHz.
fn four_four(tempo: &str) -> String {
    format!(
        r#""tempo":{{"value":"{tempo}","note":"quarter"}},"meter":{{"numerator":4,"denominator":4}},"beatGrouping":[1,1,1,1],"sampleRate":48000"#
    )
}

/// The slowest legal tempo (1/9,999,999) counted in thirty-second notes, 32/1, 1 MHz: the
/// longest bars the contract allows.
const SLOWEST: &str = r#""tempo":{"value":"1/9999999","note":"thirty-second"},"meter":{"numerator":32,"denominator":1},"beatGrouping":[7,7,7,7,4],"sampleRate":1000000"#;

/// The first frame of bar 1,000,000 on the [`SLOWEST`] timeline: 999,999 bars of
/// 614,399,938,560,000,000 frames.
const SLOWEST_BAR_1000000: &str = "614399324160061440000000";

fn change_entry(bar: u64, tempo: &str) -> String {
    format!(
        r#"{{"at":{{"bar":{bar}}},"tempo":{{"value":"{tempo}","note":"quarter"}},"meter":{{"numerator":4,"denominator":4}},"beatGrouping":[1,1,1,1]}}"#
    )
}

fn bar_start(bar: u64) -> String {
    format!(r#"{{"bar":{bar},"span":1,"fraction":{{"numerator":"0","denominator":"1"}}}}"#)
}

fn wide_fraction(numerator: u128, denominator: u128) -> String {
    format!(r#"{{"numerator":"{numerator}","denominator":"{denominator}"}}"#)
}

/// A `resolve` request over a map of changes (`(bar, tempo)`, from bar 2) that asks for the
/// start of every bar in `points`.
fn resolve_map(first_tempo: &str, changes: &[(u64, String)], points: &[u64]) -> String {
    let changes: Vec<String> = changes
        .iter()
        .map(|(bar, tempo)| change_entry(*bar, tempo))
        .collect();
    let points: Vec<String> = points.iter().map(|bar| bar_start(*bar)).collect();
    format!(
        r#"{{"version":"0.7","operation":"resolve",{},"changes":[{}],"points":[{}]}}"#,
        four_four(first_tempo),
        changes.join(","),
        points.join(",")
    )
}

/// The B4 one-decimal map: bar `k` runs at `(1000 + k - 1) / 10` BPM, written with one
/// decimal ("100.0", "100.1", ...), and the start of every bar from 1 to `last` is asked for.
fn one_decimal_map(last: u64) -> String {
    let tempo = |bar: u64| format!("{}.{}", (999 + bar) / 10, (999 + bar) % 10);
    let changes: Vec<(u64, String)> = (2..=last).map(|bar| (bar, tempo(bar))).collect();
    let points: Vec<u64> = (1..=last).collect();
    resolve_map("100.0", &changes, &points)
}

/// The map of 256 changes (bars 2 to 257) that alternates "100.1" (even bars) and
/// "100.0" (odd bars), asking for the start of bar 257.
fn alternating_map() -> String {
    let changes: Vec<(u64, String)> = (2..=257)
        .map(|bar| {
            let tempo = if bar % 2 == 0 { "100.1" } else { "100.0" };
            (bar, tempo.to_owned())
        })
        .collect();
    resolve_map("100.0", &changes, &[257])
}

/// Four coprime 12-digit ratio tempos, one bar each (bars 1 to 4); the start of `bar`.
fn coprime_map(bar: u64) -> String {
    let changes = [
        (2, "999999999961/1".to_owned()),
        (3, "999999999959/1".to_owned()),
        (4, "999999999937/1".to_owned()),
    ];
    resolve_map("999999999989/1", &changes, &[bar])
}

const TEN20: u128 = 10_u128.pow(20);
const TEN27: u128 = 10_u128.pow(27);
const TEN30: u128 = 10_u128.pow(30);

/// The ten operations' corner cases, in file order. Each comment says why the class is the
/// one the label promises.
fn corners() -> Vec<Corner> {
    let bars_cycle = |amount: &str| format!(r#"{{"amount":{amount},"unit":"bars"}}"#);
    let plain = four_four("120");
    let shared = 10_u128.pow(22) + 3;
    let almost_one = wide_fraction(TEN30 + 7, TEN30 + 9);
    // Sequence-dependent examples: the bound is hit by what the starts of the earlier bars
    // add up to, not by any single value, so these are not a general limit.
    vec![
        // Bars 1 to 17: each reduced start still fits 2^127 - 1.
        Corner {
            name: "seq-onedecimal-bar-17",
            request: one_decimal_map(17),
            expect: Expect::Result("resolve-result"),
        },
        // Bars 1 to 18: the last start still fits.
        Corner {
            name: "seq-onedecimal-bar-18",
            request: one_decimal_map(18),
            expect: Expect::Result("resolve-result"),
        },
        // Bar 19: the sum of eighteen unrelated one-decimal bar lengths no longer reduces
        // below 2^127 - 1 (points[18] is bar 19).
        Corner {
            name: "seq-onedecimal-bar-19",
            request: one_decimal_map(19),
            expect: Expect::Beyond("points[18]"),
        },
        // Two tempos alternate over 256 bars: the sum stays small (frame 29,476,469,
        // remainder 131/1001), a sequence-dependent success.
        Corner {
            name: "seq-alternating-256-bar-257",
            request: alternating_map(),
            expect: Expect::Result("resolve-result"),
        },
        // Three coprime 12-digit bar lengths added: the start of bar 4 fits.
        Corner {
            name: "four-coprime-12-digit-bar-4",
            request: coprime_map(4),
            expect: Expect::Result("resolve-result"),
        },
        // Four coprime 12-digit bar lengths added: the denominator passes 2^127 - 1.
        Corner {
            name: "four-coprime-12-digit-bar-5",
            request: coprime_map(5),
            expect: Expect::Beyond("points[0]"),
        },
        // The longest bars at the largest start bar: the frame address is about 6.1e23, far
        // below the bound, and the response is one bar.
        Corner {
            name: "slowest-largest-bar-grid",
            request: format!(
                r#"{{"version":"0.7","operation":"grid",{SLOWEST},"startBar":1000000,"barCount":1,"divisions":[]}}"#
            ),
            expect: Expect::Result("grid-result"),
        },
        // A window of 1,000 frames at the start of bar 1,000,000 holds its first tick.
        Corner {
            name: "slowest-largest-bar-count",
            request: format!(
                r#"{{"version":"0.7","operation":"count",{SLOWEST},"window":{{"firstFrame":"{SLOWEST_BAR_1000000}","endFrameExclusive":"614399324160061440001000"}},"divisions":[2]}}"#
            ),
            expect: Expect::Result("count-result"),
        },
        Corner {
            name: "slowest-largest-bar-window",
            request: format!(
                r#"{{"version":"0.7","operation":"window",{SLOWEST},"window":{{"firstFrame":"{SLOWEST_BAR_1000000}","endFrameExclusive":"614399324160061440001000"}},"divisions":[2]}}"#
            ),
            expect: Expect::Result("window-result"),
        },
        // Two cycle lengths share the factor 10^22 + 3: the cross products (about 1e54) are
        // far beyond 2^127 - 1 but the reduced period (about 1.4e36 frames) fits.
        Corner {
            name: "coincidence-wide-intermediate-fits",
            request: format!(
                r#"{{"version":"0.7","operation":"coincidence",{plain},"cycleLengths":[{},{}]}}"#,
                bars_cycle(&wide_fraction(shared * 100_003, TEN27 + 1)),
                bars_cycle(&wide_fraction(shared * 100_019, TEN27 + 1)),
            ),
            expect: Expect::Result("coincidence-result"),
        },
        // A cycle length of almost one bar written with 31 digits: the products of the
        // phase arithmetic are about 1e60, the reduced outputs about 1e36.
        Corner {
            name: "phase-wide-intermediate-fits",
            request: format!(
                r#"{{"version":"0.7","operation":"phase",{plain},"cycleLength":{},"points":[{{"coordinate":{{"bar":1000,"span":3,"fraction":{{"numerator":"1","denominator":"7"}}}}}}]}}"#,
                bars_cycle(&almost_one),
            ),
            expect: Expect::Result("phase-result"),
        },
        Corner {
            name: "unphase-wide-intermediate-fits",
            request: format!(
                r#"{{"version":"0.7","operation":"unphase",{plain},"cycleLength":{},"anchor":{{"coordinate":{}}},"items":[{{"cycle":"123","phase":{{"numerator":"3","denominator":"7"}}}}]}}"#,
                bars_cycle(&almost_one),
                bar_start(50),
            ),
            expect: Expect::Result("unphase-result"),
        },
        // Two coprime cycle lengths of about 1e20 bars: their common period is about 1e40
        // bars, beyond 2^127 - 1 once reduced.
        Corner {
            name: "coincidence-period-beyond-bound",
            request: format!(
                r#"{{"version":"0.7","operation":"coincidence",{plain},"cycleLengths":[{},{}]}}"#,
                bars_cycle(&wide_fraction(TEN20 + 39, 1)),
                bars_cycle(&wide_fraction(TEN20 + 57, 1)),
            ),
            expect: Expect::Beyond("cycleLengths"),
        },
        // A cycle length of 1e-37 bars puts bar 1,000 at a cycle index of about 1e40.
        Corner {
            name: "phase-cycle-index-beyond-bound",
            request: format!(
                r#"{{"version":"0.7","operation":"phase",{plain},"cycleLength":{},"points":[{{"coordinate":{{"bar":1000,"span":3,"fraction":{{"numerator":"1","denominator":"7"}}}}}}]}}"#,
                bars_cycle(&wide_fraction(1, 10_u128.pow(37))),
            ),
            expect: Expect::Beyond("points[0]"),
        },
        // 1e35 frames at 48 kHz are 2e35 at 96 kHz and about 2.1e36 at 1 MHz: both fit.
        Corner {
            name: "reexpress-wide-frame-fits",
            request: format!(
                r#"{{"version":"0.7","operation":"reexpress",{plain},"points":[{{"frame":"100000000000000000000000000000000000"}}],"sampleRates":[96000,1000000]}}"#
            ),
            expect: Expect::Result("reexpress-result"),
        },
        // The largest written frame, 2^127 - 1, at 1 MHz is about 21 times larger.
        Corner {
            name: "reexpress-frame-beyond-bound",
            request: format!(
                r#"{{"version":"0.7","operation":"reexpress",{plain},"points":[{{"frame":"170141183460469231731687303715884105727"}}],"sampleRates":[1000000,22050]}}"#
            ),
            expect: Expect::Beyond("points[0]"),
        },
        // The first frame of bar 1,000,000 of the slowest timeline plus 2/3 of a frame:
        // the products are about 1e41, the coordinate's fraction reduces to 1/201,599,979,840,000,000.
        Corner {
            name: "locate-wide-time-fits",
            request: format!(
                r#"{{"version":"0.7","operation":"locate",{SLOWEST},"times":[{{"frame":"{SLOWEST_BAR_1000000}","remainder":{{"numerator":"2","denominator":"3"}}}}]}}"#
            ),
            expect: Expect::Result("locate-result"),
        },
        // The same frame with a remainder of 1/(10^30 + 1): the reduced coordinate fraction
        // has a denominator beyond 2^127 - 1.
        Corner {
            name: "locate-remainder-beyond-bound",
            request: format!(
                r#"{{"version":"0.7","operation":"locate",{SLOWEST},"times":[{{"frame":"{SLOWEST_BAR_1000000}","remainder":{{"numerator":"1","denominator":"1000000000000000000000000000001"}}}}]}}"#
            ),
            expect: Expect::Beyond("times[0]"),
        },
        // Just under one bar, as a ratio of two 31-digit integers, from a coordinate with a
        // small fraction: the target's denominators (about 5e30) fit.
        Corner {
            name: "offset-wide-amount-fits",
            request: format!(
                r#"{{"version":"0.7","operation":"offset",{plain},"items":[{{"from":{{"bar":5,"span":2,"fraction":{{"numerator":"1","denominator":"5"}}}},"by":{{"amount":{},"unit":"bars"}}}}]}}"#,
                wide_fraction(TEN30 + 7, TEN30 + 9),
            ),
            expect: Expect::Result("offset-result"),
        },
        // The same amount from a coordinate whose fraction has a 31-digit denominator: the
        // target's denominator (about 1e61) is beyond 2^127 - 1.
        Corner {
            name: "offset-wide-target-beyond-bound",
            request: format!(
                r#"{{"version":"0.7","operation":"offset",{plain},"items":[{{"from":{{"bar":5,"span":2,"fraction":{{"numerator":"1","denominator":"1000000000000000000000000000001"}}}},"by":{{"amount":{},"unit":"bars"}}}}]}}"#,
                wide_fraction(TEN30 + 7, TEN30 + 9),
            ),
            expect: Expect::Beyond("items[0]"),
        },
    ]
}

/// The generated requests and the corner cases, in file order (the jsonl).
fn recorded_requests() -> Vec<(String, String)> {
    let mut requests = generated_requests();
    requests.extend(
        corners()
            .into_iter()
            .map(|corner| (format!("corner/{}", corner.name), corner.request)),
    );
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

/// One request the baseline answers: its label and the bytes the surfaces receive.
struct Case {
    label: String,
    input: Vec<u8>,
}

/// Every case of the record, in file order.
fn all_cases() -> Vec<Case> {
    recorded_requests()
        .into_iter()
        .map(|(label, request)| Case {
            label,
            input: request.into_bytes(),
        })
        .collect()
}

/// The number of cases: the generated requests and the corner cases.
fn case_count() -> usize {
    OPERATIONS.len() * GENERATED_PER_OPERATION + CORNER_COUNT
}

// ---- the header --------------------------------------------------------------------------

/// The header lines the file must start with, in order.
fn expected_header(generated_digest: &str) -> Vec<String> {
    let mut header = vec![
        "# The frozen 0.7 baseline (contract 0.7, B5 commit 1). Never rewritten.".to_owned(),
        format!("# commit: {COMMIT}"),
    ];
    for (folder, tree) in SOURCE_TREES {
        header.push(format!("# tree {folder}: {tree}"));
    }
    header.push(format!("# cases: {}", case_count()));
    header.push(format!(
        "# generated requests and corner cases: {GENERATED_PATH} (SplitMix64 seed {SEED:#x}, {GENERATED_PER_OPERATION} for each of the ten operations, then {CORNER_COUNT} arithmetic corner cases), SHA-256 {generated_digest}"
    ));
    header.push(
        "# columns: label, kind (a result kind or error), byte length of the response text, SHA-256 of it, - (no fixture request), and for an error the full text"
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
    for kind in RESULT_KINDS {
        if text.starts_with(&format!(r#"{{"kind":"{kind}""#)) {
            return format!("{label}\t{kind}\t{}\t{digest}\t-", text.len());
        }
    }
    assert!(
        text.starts_with(r#"{"kind":"error""#),
        "{label}: neither a result nor an error"
    );
    format!("{label}\terror\t{}\t{digest}\t-\t{text}", text.len())
}

/// Writes `fixtures/compat/outcomes-0-7.tsv` and `generated-0-7.jsonl` once, from
/// the unchanged 0.7 build.
#[test]
#[ignore = "writes fixtures/compat/outcomes-0-7.tsv and generated-0-7.jsonl once, on the unchanged tree; run with --ignored --exact capture_outcomes_0_7 (release mode)"]
fn capture_outcomes_0_7() {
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
        assert_eq!(columns[4], "-", "{label}: the request column");
        lines.push(BaselineLine {
            label,
            kind: kind.to_owned(),
            length: columns[2]
                .parse()
                .unwrap_or_else(|_| panic!("{}: length {}", columns[0], columns[2])),
            digest: columns[3].to_owned(),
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
fn baseline_is_the_frozen_0_7_capture() {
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

/// The SHA-256 of `outcomes-0-7.tsv`, as captured.
const BASELINE_DIGEST: &str = "ca1f71a1c4a0982df95cc30ccf810c0771cfab67471d53bd050ae81406e2d087";

/// The SHA-256 of `generated-0-7.jsonl`, as captured.
const GENERATED_DIGEST: &str = "9534450238a83b42a9b81ed80d137e1d3f77132c27893b8b8cc266f900a53285";

#[test]
fn the_0_7_record_keeps_its_hashes() {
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

#[test]
fn the_build_answers_every_case_as_the_0_7_record_does() {
    // Every request is sent as written and must give the recorded answer: an error by exact
    // text, a result by byte length and SHA-256. There is no version bump in B5, so there is
    // no exception.
    let record = record();
    let cases = all_cases();
    assert_eq!(record.len(), cases.len());
    for (line, case) in record.iter().zip(&cases) {
        assert_eq!(line.label, case.label);
        assert_is_baseline(line, &dispatcher_text(&case.input));
    }
}

#[test]
fn the_record_holds_every_result_kind() {
    let lines = record();
    for kind in RESULT_KINDS {
        assert!(
            lines.iter().any(|line| line.kind == kind),
            "the record has no {kind} line"
        );
    }
}

#[test]
fn the_generated_requests_name_0_7_and_most_of_each_operation_give_a_result() {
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
                request.starts_with(r#"{"version":"0.7","#)
                    && request.matches(r#""version""#).count() == 1,
                "{label}: names 0.7 once"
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
fn about_half_of_the_generated_requests_carry_a_map_and_every_operation_has_one() {
    let requests = generated_requests();
    let with_changes = |request: &str| request.contains(r#""changes":["#);
    let total = requests
        .iter()
        .filter(|(_, request)| with_changes(request))
        .count();
    assert!(
        (15..=35).contains(&total),
        "{total} of {} generated requests carry changes",
        requests.len()
    );
    for operation in OPERATIONS {
        let prefix = format!("gen/{operation}/");
        let with = requests
            .iter()
            .filter(|(label, request)| label.starts_with(&prefix) && with_changes(request))
            .count();
        assert!(
            with > 0,
            "{operation}: no generated request carries changes"
        );
    }
}

/// Whether `text` is the refusal `unrepresentable-value`, rule `exact-value-bound`, at `field`.
fn is_beyond_the_bound_at(text: &str, field: &str) -> bool {
    text.starts_with(r#"{"kind":"error""#)
        && text.contains(r#""code":"unrepresentable-value""#)
        && text.contains(r#""rule":"exact-value-bound""#)
        && text.contains(&format!(r#""field":"{field}""#))
}

#[test]
fn the_corner_cases_are_twenty_and_each_has_the_class_its_label_promises() {
    let list = corners();
    assert_eq!(list.len(), CORNER_COUNT);
    let record = record();
    for corner in &list {
        let label = format!("corner/{}", corner.name);
        let live = dispatcher_text(corner.request.as_bytes());
        let line = record
            .iter()
            .find(|line| line.label == label)
            .unwrap_or_else(|| panic!("the record has {label}"));
        let recorded = line.text.clone().unwrap_or_default();
        match corner.expect {
            Expect::Result(kind) => {
                assert!(
                    live.starts_with(&format!(r#"{{"kind":"{kind}""#)),
                    "{label}: expected a {kind}, got {}",
                    &live[..live.len().min(200)]
                );
                assert_eq!(line.kind, kind, "{label}: the recorded kind");
            }
            Expect::Beyond(field) => {
                assert!(
                    is_beyond_the_bound_at(&live, field),
                    "{label}: expected exact-value-bound at {field}, got {}",
                    &live[..live.len().min(200)]
                );
                assert!(
                    is_beyond_the_bound_at(&recorded, field),
                    "{label}: the recorded answer is not exact-value-bound at {field}"
                );
            }
        }
    }
}

#[test]
fn the_alternating_map_puts_bar_257_at_the_known_frame() {
    // Checked against an independent computation: 256 bars alternating 100.1 and 100.0 BPM.
    let text = dispatcher_text(alternating_map().as_bytes());
    assert!(
        text.contains(
            r#""time":{"frame":"29476469","remainder":{"numerator":"131","denominator":"1001"}}"#
        ),
        "bar 257: {text}"
    );
}
