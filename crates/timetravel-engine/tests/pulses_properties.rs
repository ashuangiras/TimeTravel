//! Contract 0.8, `pulses` and `pulse-count`: properties through the wire.
//!
//! * **PT-TILE.** 6,000 seeded window triples `a <= b <= c` over the timelines of
//!   PT1 to PT13 and one more (15 cases, 200 triples each, under each of the two
//!   assignment rules): the pulses of `[a, b)` followed by those of `[b, c)` are
//!   the pulses of `[a, c)`, in order, with no pulse twice or lost, and
//!   `pulse-count` equals the number of positions each time.
//! * **The clamp.** A pulse before the start of bar -999 or at or after the end of
//!   bar 1,010,000 never appears, under either rule, even where its nearest
//!   frame lies in the window.
//! * **The cycle-index corner.** The largest `cycle` any `pulses` answer can
//!   carry is far below 10^30.
//!
//! Written before the behaviour (commit C1): on the 0.7 build every request that
//! names `"0.8"` is refused as unsupported, so these fail at run time. Nothing is
//! computed with the code under test; the bounds are literals worked out from the
//! contract limits in the comments.

use timetravel_contract::{ContractError, encode_answer};
use timetravel_engine::api::answer_any_encoded;

// ---------------------------------------------------------------------------
// Timelines (the same as the acceptance cases of `pulses.rs`)
// ---------------------------------------------------------------------------

const TL_PLAIN: &str = r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#;
const TL_TEMPO: &str = r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"changes":[{"at":{"bar":3},"tempo":{"value":"90","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3]}]"#;
const TL_METER: &str = r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"changes":[{"at":{"bar":3},"tempo":{"value":"120","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3]}]"#;
const TL_EDIT: &str = r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"changes":[{"at":{"bar":3},"tempo":{"value":"90","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3]},{"at":{"bar":4},"tempo":{"value":"60","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3]}]"#;
const TL_PREROLL_CHANGE: &str = r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"changes":[{"at":{"bar":2},"tempo":{"value":"90","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3]}]"#;
const TL_RATIO: &str = r#""tempo":{"value":"400/3","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"changes":[{"at":{"bar":3},"tempo":{"value":"267/2","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3]}]"#;
const TL_B: &str = r#""tempo":{"value":"140","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[2,2],"sampleRate":48000,"changes":[{"at":{"bar":3},"tempo":{"value":"90","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[3,2,2]}]"#;
const TL_B_PLAIN: &str = r#""tempo":{"value":"140","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[2,2],"sampleRate":48000"#;

const A_BAR1: &str =
    r#"{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}}}"#;
const A_BAR2: &str =
    r#"{"coordinate":{"bar":2,"span":1,"fraction":{"numerator":"0","denominator":"1"}}}"#;
const A_FRAME0: &str = r#"{"frame":"0"}"#;

/// A timeline and a train, with the range its windows are drawn from.
struct Train {
    id: &'static str,
    timeline: &'static str,
    unit: &'static str,
    amount: (&'static str, &'static str),
    anchor: &'static str,
    range: (i128, i128),
}

/// PT1 to PT13 and PX1 (15 cases with PT8b's timeline in place of the second
/// frame case, which has the same timeline as PX1). The ranges are the windows of
/// the acceptance cases, as in the independent model.
const TRAINS: [Train; 15] = [
    train(
        "PT1",
        TL_PLAIN,
        "whole-notes",
        ("3", "8"),
        A_BAR1,
        (0, 288_000),
    ),
    train(
        "PT2",
        TL_TEMPO,
        "whole-notes",
        ("3", "8"),
        A_BAR1,
        (0, 330_000),
    ),
    train("PT3", TL_TEMPO, "seconds", ("3", "4"), A_BAR1, (0, 330_000)),
    train(
        "PT4",
        TL_METER,
        "whole-notes",
        ("3", "8"),
        A_BAR1,
        (0, 300_000),
    ),
    train("PT5", TL_METER, "bars", ("1", "2"), A_BAR1, (0, 300_000)),
    train(
        "PT6",
        TL_PLAIN,
        "whole-notes",
        ("3", "8"),
        A_BAR1,
        (-96_000, 0),
    ),
    train(
        "PT7",
        TL_PLAIN,
        "whole-notes",
        ("3", "8"),
        A_BAR2,
        (-96_000, 100_000),
    ),
    train("PT8", TL_B, "whole-notes", ("3", "8"), A_BAR1, (0, 330_000)),
    train("PT9", TL_METER, "spans", ("3", "1"), A_BAR1, (0, 300_000)),
    train(
        "PT10",
        TL_EDIT,
        "whole-notes",
        ("3", "8"),
        A_BAR1,
        (0, 500_000),
    ),
    train("PT11", TL_METER, "spans", ("5", "2"), A_BAR1, (0, 330_000)),
    train(
        "PT12",
        TL_PREROLL_CHANGE,
        "whole-notes",
        ("3", "8"),
        A_BAR2,
        (-96_000, 200_000),
    ),
    train(
        "PT13",
        TL_RATIO,
        "whole-notes",
        ("3", "8"),
        A_BAR1,
        (-86_400, 260_000),
    ),
    train("PX1", TL_PLAIN, "frames", ("1", "2"), A_FRAME0, (0, 2)),
    train(
        "PT8b",
        TL_B_PLAIN,
        "whole-notes",
        ("3", "8"),
        A_FRAME0,
        (0, 200_000),
    ),
];

const fn train(
    id: &'static str,
    timeline: &'static str,
    unit: &'static str,
    amount: (&'static str, &'static str),
    anchor: &'static str,
    range: (i128, i128),
) -> Train {
    Train {
        id,
        timeline,
        unit,
        amount,
        anchor,
        range,
    }
}

fn request(operation: &str, train: &Train, first: i128, end: i128, assign: &str) -> String {
    let timeline = train.timeline;
    let unit = train.unit;
    let (numerator, denominator) = train.amount;
    let anchor = train.anchor;
    format!(
        r#"{{"version":"0.8","operation":"{operation}",{timeline},"cycleLength":{{"amount":{{"numerator":"{numerator}","denominator":"{denominator}"}},"unit":"{unit}"}},"anchor":{anchor},"window":{{"firstFrame":"{first}","endFrameExclusive":"{end}"}},"assign":"{assign}"}}"#
    )
}

// ---------------------------------------------------------------------------
// Asking and reading the answer text
// ---------------------------------------------------------------------------

fn ask(text: &str) -> Result<String, ContractError> {
    answer_any_encoded(text.as_bytes()).map(|answer| encode_answer(&answer))
}

fn answer(text: &str) -> String {
    match ask(text) {
        Ok(answer) => answer,
        Err(error) => panic!(
            "{text}\n-> an error: {} {}",
            error.code.as_str(),
            error.message
        ),
    }
}

/// The text of each position of a `pulses` answer, in order.
fn positions(text: &str) -> Vec<&str> {
    text.split(r#"{"coordinate":"#)
        .skip(1)
        .map(|chunk| chunk.trim_end_matches([',', ']', '}']))
        .collect()
}

/// The text of the member `key` that holds a string, in one position.
fn member<'a>(position: &'a str, key: &str) -> Option<&'a str> {
    let marker = format!("\"{key}\":\"");
    let start = position.find(&marker)? + marker.len();
    let length = position[start..].find('"')?;
    Some(&position[start..start + length])
}

fn number(position: &str, key: &str) -> i128 {
    member(position, key)
        .unwrap_or_else(|| panic!("no {key} in {position}"))
        .parse()
        .unwrap_or_else(|_| panic!("{key} is not a number in {position}"))
}

fn cycles(positions: &[&str]) -> Vec<i128> {
    positions
        .iter()
        .map(|position| number(position, "cycle"))
        .collect()
}

fn count_of(text: &str) -> usize {
    member(text, "count")
        .unwrap_or_else(|| panic!("no count in {text}"))
        .parse()
        .expect("the count is a number that fits")
}

/// A small fixed-seed generator (a 64-bit linear congruential generator, the
/// constants of Knuth's MMIX), so the triples are the same on every run.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 11
    }

    fn between(&mut self, low: i128, high: i128) -> i128 {
        let span = u64::try_from(high - low + 1).expect("a small range");
        low + i128::from(self.next() % span)
    }
}

// ---------------------------------------------------------------------------
// PT-TILE
// ---------------------------------------------------------------------------

const TRIPLES_PER_CASE: usize = 200;

/// The tiling checks of every case under one rule: 15 cases x 200 triples.
fn tile_under(assign: &str, seed: u64) {
    let mut rng = Lcg(seed);
    let mut checked = 0;
    for train in &TRAINS {
        for _ in 0..TRIPLES_PER_CASE {
            let mut edges = [
                rng.between(train.range.0, train.range.1),
                rng.between(train.range.0, train.range.1),
                rng.between(train.range.0, train.range.1),
            ];
            edges.sort_unstable();
            let [a, b, c] = edges;
            let label = format!("{} {assign} [{a}, {b}, {c})", train.id);

            let pulses = |first, end| answer(&request("pulses", train, first, end, assign));
            let count =
                |first, end| count_of(&answer(&request("pulse-count", train, first, end, assign)));
            let (left_text, right_text, whole_text) = (pulses(a, b), pulses(b, c), pulses(a, c));
            let (left, right, whole) = (
                positions(&left_text),
                positions(&right_text),
                positions(&whole_text),
            );

            // Left then right is the whole: the same positions, in the same order.
            let joined: Vec<&str> = left.iter().chain(&right).copied().collect();
            assert_eq!(joined, whole, "{label}");
            // No pulse twice or lost: the cycles ascend one after another.
            let ks = cycles(&whole);
            assert!(ks.windows(2).all(|pair| pair[1] == pair[0] + 1), "{label}");
            // A pulse is in the window by the rule's own frame: its floor frame
            // by time, its nearest frame by nearest-frame.
            let (key, rule_frame) = if assign == "time" {
                ("frame", "time")
            } else {
                ("nearestFrame", "nearest-frame")
            };
            for position in &whole {
                let frame = number(position, key);
                assert!((a..c).contains(&frame), "{label} {rule_frame}: {position}");
            }
            // The count of each window is the length of its positions, and the
            // counts add up.
            assert_eq!(count(a, b), left.len(), "{label}");
            assert_eq!(count(b, c), right.len(), "{label}");
            assert_eq!(count(a, c), whole.len(), "{label}");
            assert_eq!(count(a, b) + count(b, c), count(a, c), "{label}");
            checked += 1;
        }
    }
    assert_eq!(checked, TRAINS.len() * TRIPLES_PER_CASE);
}

#[test]
fn pt_tile_3000_seeded_triples_by_time_tile_exactly() {
    tile_under("time", 20_261_209);
}

#[test]
fn pt_tile_3000_seeded_triples_by_nearest_frame_tile_exactly() {
    tile_under("nearest-frame", 20_261_210);
}

// ---------------------------------------------------------------------------
// The clamp to the timeline [start of bar -999, end of bar 1,010,000)
// ---------------------------------------------------------------------------

/// The start of bar -999 on the reference timeline (120 BPM, 4/4, 48 kHz): a
/// bar is 96,000 frames, bar 1 starts at frame 0, so bar -999 starts 1,000 bars
/// before it.
const FLOOR: i128 = -96_000_000;
/// The end of bar 1,010,000: 1,010,000 bars after the start of bar 1.
const END: i128 = 96_960_000_000;

/// One train of the clamp sweep: the widths of window to try, and the lowest
/// and highest `cycle` whose pulse is on the timeline, worked out by hand.
///
/// * 1 bar from frame 0: pulse `k` is at `k` x 96,000, so the lowest is the
///   floor, k = -1,000, and the highest is the last bar start,
///   `END` - 96,000 = 96,959,904,000, k = 1,009,999.
/// * 1/2 frame: pulse `k` is at `k / 2`, so the lowest is -192,000,000 and the
///   highest is below `END`, 2 x `END` - 1 = 193,919,999,999.
/// * 1 frame: pulse `k` is at frame `k`, so the lowest is -96,000,000 and the
///   highest is `END` - 1 = 96,959,999,999.
struct Sweep {
    unit: &'static str,
    amount: (&'static str, &'static str),
    widths: [i128; 5],
    lowest: i128,
    highest: i128,
}

const SWEEPS: [Sweep; 3] = [
    Sweep {
        unit: "bars",
        amount: ("1", "1"),
        widths: [0, 1, 2, 96_000, 96_001],
        lowest: -1_000,
        highest: 1_009_999,
    },
    Sweep {
        unit: "frames",
        amount: ("1", "2"),
        widths: [0, 1, 2, 3, 4],
        lowest: -192_000_000,
        highest: 193_919_999_999,
    },
    Sweep {
        unit: "frames",
        amount: ("1", "1"),
        widths: [0, 1, 2, 3, 4],
        lowest: -96_000_000,
        highest: 96_959_999_999,
    },
];

fn sweep_train(sweep: &Sweep) -> Train {
    train(
        "clamp",
        TL_PLAIN,
        sweep.unit,
        sweep.amount,
        A_FRAME0,
        (0, 0),
    )
}

/// Every window of the sweep that touches an end of the timeline holds only
/// pulses that exist there, and its count is the number of its positions.
fn clamp_sweep(assign: &str, low_end: bool) {
    // The lowest first frame is the floor under both rules; the highest end is
    // `END` by time and `END + 1` by nearest frame.
    let highest_end = if assign == "time" { END } else { END + 1 };
    for sweep in &SWEEPS {
        let train = sweep_train(sweep);
        for width in sweep.widths {
            for slack in 0..3 {
                let (first, end) = if low_end {
                    (FLOOR + slack, FLOOR + slack + width)
                } else {
                    (highest_end - slack - width, highest_end - slack)
                };
                let label = format!(
                    "{} {:?} {assign} [{first}, {end})",
                    sweep.unit, sweep.amount
                );
                let text = answer(&request("pulses", &train, first, end, assign));
                let all = positions(&text);
                for position in &all {
                    let k = number(position, "cycle");
                    assert!(
                        (sweep.lowest..=sweep.highest).contains(&k),
                        "{label}: cycle {k} is off the timeline"
                    );
                    let frame = number(position, "frame");
                    assert!(
                        (FLOOR..END).contains(&frame),
                        "{label}: frame {frame} is off the timeline"
                    );
                    if assign == "nearest-frame" {
                        let nearest = number(position, "nearestFrame");
                        assert!((first..end).contains(&nearest), "{label}: {position}");
                    }
                }
                let counted = answer(&request("pulse-count", &train, first, end, assign));
                assert_eq!(count_of(&counted), all.len(), "{label}");
            }
        }
    }
}

#[test]
fn clamp_by_time_no_pulse_is_before_the_start_of_bar_minus_999() {
    clamp_sweep("time", true);
}

#[test]
fn clamp_by_nearest_frame_no_pulse_is_before_the_start_of_bar_minus_999() {
    clamp_sweep("nearest-frame", true);
}

#[test]
fn clamp_by_time_no_pulse_is_at_or_after_the_end_of_bar_1010000() {
    clamp_sweep("time", false);
}

#[test]
fn clamp_by_nearest_frame_no_pulse_is_at_or_after_the_end_of_bar_1010000() {
    clamp_sweep("nearest-frame", false);
}

#[test]
fn clamp_nearest_frame_at_both_ends_holds_exactly_the_pulses_that_exist() {
    // A half-frame train by nearest frame: the window of one frame at each end
    // holds one pulse. At the floor the pulse at -96,000,000 1/2 (cycle
    // -192,000,001) is off the timeline; at the end the pulse at `END` itself
    // (cycle 193,920,000,000) does not exist.
    let train = sweep_train(&SWEEPS[1]);
    let low = answer(&request(
        "pulses",
        &train,
        FLOOR,
        FLOOR + 1,
        "nearest-frame",
    ));
    assert_eq!(cycles(&positions(&low)), [-192_000_000]);
    let high = answer(&request("pulses", &train, END, END + 1, "nearest-frame"));
    assert_eq!(cycles(&positions(&high)), [193_919_999_999]);
}

// ---------------------------------------------------------------------------
// The cycle-index corner (rule 7.6)
// ---------------------------------------------------------------------------

/// The extreme valid request: the slowest tempo, the highest sample rate, the
/// longest whole note, the longest bar, a one-frame window at one end of the
/// timeline, the anchor at the other end, and the shortest cycle length that
/// keeps the count at 10,000.
///
/// Worked out from the limits in `limits.rs`, never from the engine:
///
/// * the slowest tempo is the ratio 1/9,999,999 counted notes a minute (a ratio
///   has at most 12 digits over at most 7), the sample rate is at most 1,000,000
///   and the longest note is the thirty-second, 32 to a whole note;
/// * one counted note lasts 60 / (1/9,999,999) = 599,999,940 seconds, so a
///   whole note is 32 x 599,999,940 x 1,000,000 = 19,199,998,080,000,000
///   frames (about 1.9 x 10^16);
/// * a meter of 32/1 is 32 whole notes a bar: 614,399,938,560,000,000 frames
///   (about 6.1 x 10^17);
/// * the timeline runs from the start of bar -999 to the end of bar 1,010,000,
///   1,011,000 bars: 1,010,000 bars after bar 1 plus 1,000 before it, that is
///   620,543,937,945,600,000,000,000 + 614,399,938,560,000,000,000 =
///   621,158,337,884,160,000,000,000 frames (about 6.2 x 10^23);
/// * one frame holds at most 10,000 pulses, so the shortest cycle length is
///   1/10,000 frame, and a pulse a whole timeline from the anchor has an index of
///   at most 10,000 x 6.2 x 10^23 = about 6.2 x 10^27.
///
/// A different map cannot reach more: in any unit the index is the distance
/// in that unit divided by a cycle length that keeps 10,000 pulses in one
/// frame, and the distance per frame of the unit is bounded by the same slowest
/// tempo, so the index stays below 10 x 10^4 x (the frames of the timeline).
/// The test asserts the exact index of the extreme request, which is below
/// 6.3 x 10^27 and so below 10^30 (it has 28 digits).
const EXTREME_TIMELINE: &str = r#""tempo":{"value":"1/9999999","note":"thirty-second"},"meter":{"numerator":32,"denominator":1},"beatGrouping":[8,8,8,8],"sampleRate":1000000"#;

fn extreme_request(anchor_bar: i64, first: &str, end: &str) -> String {
    format!(
        r#"{{"version":"0.8","operation":"pulses",{EXTREME_TIMELINE},"cycleLength":{{"amount":{{"numerator":"1","denominator":"10000"}},"unit":"frames"}},"anchor":{{"coordinate":{{"bar":{anchor_bar},"span":1,"fraction":{{"numerator":"0","denominator":"1"}}}}}},"window":{{"firstFrame":"{first}","endFrameExclusive":"{end}"}}}}"#
    )
}

#[test]
fn corner_the_largest_cycle_at_the_far_end_is_6211583378841599999999999999_below_1e30() {
    // The anchor is the start of bar -999 (frame -614,399,938,560,000,000,000);
    // the window is the last frame of the timeline, [L - 1, L) with L =
    // 620,543,937,945,600,000,000,000. The pulses are L - 1 + j / 10,000 and
    // their index is 10,000 x (L - 1 - F) + j for j = 0 to 9,999, so the largest
    // is 10,000 x (L - F) - 1, where L - F = 1,011,000 bars.
    let text = answer(&extreme_request(
        -999,
        "620543937945599999999999",
        "620543937945600000000000",
    ));
    let all = positions(&text);
    assert_eq!(all.len(), 10_000);
    let ks = cycles(&all);
    assert_eq!(ks[0], 6_211_583_378_841_599_999_999_990_000);
    assert_eq!(ks[9_999], 6_211_583_378_841_599_999_999_999_999);
    assert!(ks.windows(2).all(|pair| pair[1] == pair[0] + 1));
    for position in &all {
        let k = member(position, "cycle").expect("a cycle");
        assert!(k.len() <= 30, "{k} is not below 10^30");
    }
}

#[test]
fn corner_the_most_negative_cycle_at_the_near_end_is_minus_6211577234842214400000000000_above_minus_1e30()
 {
    // The anchor is the start of bar 1,010,000 (1,009,999 bars from bar 1, frame
    // 620,543,323,545,661,440,000,000); the window is the first frame of the
    // timeline, [F, F + 1) with F = -614,399,938,560,000,000,000. The index is
    // 10,000 x (F - A) + j with F - A = -1,010,999 bars, so the first is
    // -6,211,577,234,842,214,400,000,000,000, and the last, j = 9,999, adds 9,999.
    let text = answer(&extreme_request(
        1_010_000,
        "-614399938560000000000",
        "-614399938559999999999",
    ));
    let all = positions(&text);
    assert_eq!(all.len(), 10_000);
    let ks = cycles(&all);
    assert_eq!(ks[0], -6_211_577_234_842_214_400_000_000_000);
    assert_eq!(ks[9_999], -6_211_577_234_842_214_399_999_990_001);
    for position in &all {
        let k = member(position, "cycle").expect("a cycle");
        assert!(
            k.trim_start_matches('-').len() <= 30,
            "{k} is not above -10^30"
        );
    }
}
