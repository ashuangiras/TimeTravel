//! Contract 0.8, pulse trains: the frozen records stay untouched and the existing operations answer at 0.8
//! as they do at 0.7.
//!
//! 1. [`frozen_records_are_untouched`] holds the SHA-256 of every frozen compatibility record and fixture
//!    set as literals taken at `a54f9f4`: the 0.1 to 0.7 outcome records, their generated requests,
//!    `groups.json`, `variants.json`, the manifest of the frozen fixtures, the 54 position-domain
//!    expectations of 0.6 and the 30 `changes` probes of 0.7. It passes today and must keep passing: 0.8
//!    never edits a frozen file.
//! 2. The **runtime differential** (no committed bytes): a seeded generator (SplitMix64, fixed seed) makes
//!    requests of each of the ten existing operations, with ratio and decimal tempos, bars before bar 1 and
//!    `changes` of one to six entries with varying tempo, meter and grouping, plus a share of requests that
//!    are mutated into refusals. Each request is sent naming `"0.7"` and naming `"0.8"`; the 0.8 answer with
//!    `"version":"0.8"` written back to 0.7 must equal the 0.7 answer (a refusal by its exact text, a result
//!    by its bytes). The mix (how many results, how many refusals) is asserted and printed (`--nocapture`).
//!    The 0.7 half passes today; the comparison fails today because the build does not support `"0.8"`.

#[allow(dead_code)]
#[path = "../../timetravel-measure/src/compat_sha256.rs"]
mod compat_sha256;

use std::fs;
use std::path::{Path, PathBuf};

use timetravel_contract::encode_answer_outcome;
use timetravel_engine::api::answer_any_encoded;

use compat_sha256::sha256_hex;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn answer(request: &str) -> String {
    encode_answer_outcome(&answer_any_encoded(request.as_bytes()))
}

// ---- the frozen records ---------------------------------------------------------------------------

/// The SHA-256 of each frozen file as committed at `a54f9f4`.
const FROZEN: [(&str, &str); 18] = [
    (
        "fixtures/compat/outcomes-0-1.tsv",
        "603067c635e1d3881d8d74e793528001cc1e20bf17d9ab67a0be7cd838231f7d",
    ),
    (
        "fixtures/compat/outcomes-0-2.tsv",
        "444803b0dfaee1eb824681fad642d96c08451869354e040fc0a954662d403236",
    ),
    (
        "fixtures/compat/generated-0-2.jsonl",
        "0dd68cc508b1e4351d7d65aad12b01165b3ff7d1f429dfeda9d31d2bc365da62",
    ),
    (
        "fixtures/compat/outcomes-0-3.tsv",
        "6bf6e12205f5ed855107dc11202f5e3acd24f21e8b08765333d46aab8193b9cf",
    ),
    (
        "fixtures/compat/generated-0-3.jsonl",
        "24e6577fa559f795e0958719354945a160916063be81c74aa217378446969488",
    ),
    (
        "fixtures/compat/outcomes-0-4.tsv",
        "84a88657740b73149ff06a6e5b3267d5b3c4f21cae26854caae5666cc1e31920",
    ),
    (
        "fixtures/compat/generated-0-4.jsonl",
        "c87ac01f4065283ae07852aad59fe68a49b5b0981661f56b43ac20b338ff5bfd",
    ),
    (
        "fixtures/compat/outcomes-0-5.tsv",
        "292ff1bfb15922adaa3d0cf9e619d32cda625b08b720e50368d1367935ee672b",
    ),
    (
        "fixtures/compat/generated-0-5.jsonl",
        "bd123ea370a70851b5f1372ab9120eaf8b930a998a390ec396365219c27a44ad",
    ),
    (
        "fixtures/compat/outcomes-0-6.tsv",
        "b926f9b47df4d035bac95560f64c888cd9eb8b05f260d681820155779629cc31",
    ),
    (
        "fixtures/compat/generated-0-6.jsonl",
        "82e8edb3909deb955009b5e076c9ca73ff1137b2375a68a85963e2d5e2e2a91d",
    ),
    (
        "fixtures/compat/outcomes-0-7.tsv",
        "ca1f71a1c4a0982df95cc30ccf810c0771cfab67471d53bd050ae81406e2d087",
    ),
    (
        "fixtures/compat/generated-0-7.jsonl",
        "9534450238a83b42a9b81ed80d137e1d3f77132c27893b8b8cc266f900a53285",
    ),
    (
        "fixtures/compat/groups.json",
        "326af0f9cea622e2902ee072a748c7755ea516615da3de0dd36fa2e9d51cfb73",
    ),
    (
        "fixtures/compat/variants.json",
        "7c851df21f6534ff6f7ae7195bb9f6524fff1982b18da4a6feb20126fe042e0f",
    ),
    (
        "fixtures/compat/frozen-fixtures.sha256",
        "06a0ba5f3b8f61938329cbd2cf53922dd63a340a0658f53b3a583b9a194e1c2f",
    ),
    (
        "fixtures/contract-0.6/e3-expected.tsv",
        "5b4e20c648452c4455c496bd1b4b1dfabcb733fc80aacbdee754a45c19b25f37",
    ),
    (
        "fixtures/contract-0.7/changes-probes-expected.tsv",
        "b6b40f5154923a9e6404cea773f5184d2ea637b1fb00032f84e8037e42ae5120",
    ),
];

#[test]
fn frozen_records_are_untouched() {
    let mut changed = Vec::new();
    for (relative, digest) in FROZEN {
        let path = root().join(relative);
        let bytes = fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        let found = sha256_hex(&bytes);
        if found != digest {
            changed.push(format!("{relative}: {found}, recorded {digest}"));
        }
    }
    assert!(
        changed.is_empty(),
        "a frozen record has changed:\n{}",
        changed.join("\n")
    );
}

// ---- the seeded requests ---------------------------------------------------------------------------

/// The seed of the differential (SplitMix64).
const SEED: u64 = 0x0008_2026_1210_0001;

/// Requests generated for each of the ten operations (16 times ten is 1,600, above the 1,500 required).
const PER_OPERATION: usize = 160;

/// Every `MUTATE_EVERY`th request of an operation is broken on purpose, so refusals are compared too.
const MUTATE_EVERY: usize = 8;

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

/// One timeline: its four fields as JSON text (a ratio or a decimal tempo) and its spans per bar.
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

/// One definition of a change (tempo, meter and beat grouping) with as many spans per bar as the base
/// timeline has, so every generated span number stays valid in every segment.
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

/// In about half of the requests, a valid `changes` member of one to six entries at increasing bars from 2.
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

/// A coordinate in one of `bars` bars starting at `first_bar`; when `signed`, one time in four it is in the
/// bars from -5 to 1 instead.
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

/// A `window` or a `count` request: a frame range, one time in five starting before frame 0, and one to
/// three divisions.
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

/// One cycle length of a `phase` or `unphase` request, in a unit that keeps it short enough to be placed in
/// the timeline.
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

/// Breaks a request on purpose, in one of four ways, so that the differential compares refusals: an unknown
/// member of the root, a `sampleRate` written as text, a tempo with a sign, a beat grouping with a zero.
fn mutate(request: &str, way: usize) -> String {
    match way % 4 {
        0 => request.replacen(r#""version":"0.7","#, r#""version":"0.7","zzz":1,"#, 1),
        1 => {
            let marker = r#""sampleRate":"#;
            let start = request.find(marker).expect("a sample rate") + marker.len();
            let digits = request[start..]
                .bytes()
                .take_while(u8::is_ascii_digit)
                .count();
            format!(
                "{}\"{}\"{}",
                &request[..start],
                &request[start..start + digits],
                &request[start + digits..]
            )
        }
        2 => request.replacen(r#""value":""#, r#""value":"-"#, 1),
        _ => request.replacen(r#""beatGrouping":["#, r#""beatGrouping":[0,"#, 1),
    }
}

/// The generated requests in order, each with its operation: all of one operation, then the next. Every
/// request names `"0.7"` exactly once.
fn generated_requests() -> Vec<(&'static str, String)> {
    let mut generator = Generator(SEED);
    let mut requests = Vec::new();
    for operation in OPERATIONS {
        for number in 0..PER_OPERATION {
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
            let text = if number % MUTATE_EVERY == MUTATE_EVERY - 1 {
                mutate(&text, number / MUTATE_EVERY)
            } else {
                text
            };
            requests.push((operation, text));
        }
    }
    requests
}

fn rewritten_to_0_8(request: &str) -> String {
    assert_eq!(
        request.matches(r#""version":"0.7""#).count(),
        1,
        "{request}"
    );
    request.replacen(r#""version":"0.7""#, r#""version":"0.8""#, 1)
}

fn written_back(answer: &str) -> String {
    answer.replace(r#""version":"0.8""#, r#""version":"0.7""#)
}

fn is_error(answer: &str) -> bool {
    answer.starts_with(r#"{"kind":"error""#)
}

/// How many of the 1,600 requests give a result and how many a refusal at 0.7, and the same for each
/// operation: `(results, errors)`. Calibrated on the shipped build and held as literals.
const RESULTS_AND_ERRORS: (usize, usize) = (1400, 200);

#[test]
fn the_seeded_requests_are_1600_and_both_results_and_refusals_are_well_represented_at_0_7() {
    let requests = generated_requests();
    assert_eq!(requests.len(), OPERATIONS.len() * PER_OPERATION);
    assert!(requests.len() >= 1_500);
    let (mut results, mut errors) = (0, 0);
    for operation in OPERATIONS {
        let (mut operation_results, mut operation_errors) = (0, 0);
        for (_, request) in requests.iter().filter(|(name, _)| *name == operation) {
            if is_error(&answer(request)) {
                operation_errors += 1;
            } else {
                operation_results += 1;
            }
        }
        println!(
            "differential, {operation}: {operation_results} results, {operation_errors} refusals at 0.7"
        );
        results += operation_results;
        errors += operation_errors;
    }
    println!("differential at 0.7: {results} results, {errors} refusals");
    assert_eq!((results, errors), RESULTS_AND_ERRORS);
}

#[test]
fn runtime_differential_every_existing_operation_answers_at_0_8_as_at_0_7_with_the_version_written_back()
 {
    let requests = generated_requests();
    let (mut results, mut errors) = (0, 0);
    let mut differing = Vec::new();
    for (operation, request) in &requests {
        let at_0_7 = answer(request);
        let at_0_8 = written_back(&answer(&rewritten_to_0_8(request)));
        if is_error(&at_0_7) {
            errors += 1;
        } else {
            results += 1;
        }
        if at_0_8 != at_0_7 {
            let shown: String = at_0_8.chars().take(240).collect();
            differing.push(format!("{operation}: {request}\n    got {shown}"));
        }
    }
    println!(
        "differential 0.8 against 0.7: {} requests, {results} results, {errors} refusals, {} differ",
        requests.len(),
        differing.len()
    );
    assert_eq!((results, errors), RESULTS_AND_ERRORS);
    assert!(
        differing.is_empty(),
        "{} of {} requests answer differently at 0.8; the first:\n{}",
        differing.len(),
        requests.len(),
        differing
            .iter()
            .take(3)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}
