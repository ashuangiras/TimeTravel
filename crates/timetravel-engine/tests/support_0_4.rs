//! Shared helpers of the contract 0.4 engine tests (`window`, `count`, `cycle`,
//! `coincidence` and the fixture checks).
//!
//! Nothing here comes from the engine's `src/`: the timelines, the brute-force
//! window and count, the cycle formulas and the request builders are written
//! from the contract text with `BigRational`, so that a comparison with the
//! engine is a comparison with an independent calculation. The expected
//! documents of the fixtures are a third source: they were derived by the Python
//! model under `fixtures/derivation/`.
//!
//! The file is included by the test files that need it
//! (`#[path = "support_0_4.rs"] mod support;`). Cargo also builds it as a test
//! target of its own, which holds no test: the file tool cannot create a
//! `tests/support/` folder, so the helpers live in a flat file.

#![allow(dead_code)]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use num_rational::BigRational;
use timetravel_contract::fixtures::{OperationExample, parse_operation_example};
use timetravel_contract::{
    Answer, CoincidenceResult, ContractError, CountResult, OffsetResult, PhaseResult, Position,
    UnphaseResult, WindowResult,
};
use timetravel_engine::api::answer_any_encoded;

// ---------------------------------------------------------------------------
// Exact numbers
// ---------------------------------------------------------------------------

/// The last bar a coordinate can name, and so the bar whose end is `L`.
pub const LAST_BAR: i128 = 1_010_000;

pub fn rat(numerator: i128, denominator: i128) -> BigRational {
    BigRational::new(numerator.into(), denominator.into())
}

pub fn int(value: i128) -> BigRational {
    rat(value, 1)
}

/// The whole number at or below `value`, as an `i128` (every value here fits).
pub fn floor_of(value: &BigRational) -> i128 {
    value
        .floor()
        .to_integer()
        .to_string()
        .parse()
        .expect("a whole number that fits an i128")
}

/// The whole number at or above `value`.
pub fn ceil_of(value: &BigRational) -> i128 {
    value
        .ceil()
        .to_integer()
        .to_string()
        .parse()
        .expect("a whole number that fits an i128")
}

pub fn numer_text(value: &BigRational) -> String {
    value.numer().to_string()
}

pub fn denom_text(value: &BigRational) -> String {
    value.denom().to_string()
}

// ---------------------------------------------------------------------------
// The timelines of the contract (section 6)
// ---------------------------------------------------------------------------

/// A timeline written both ways: as the request fields and as exact numbers.
pub struct Tl {
    pub name: &'static str,
    /// The `tempo`, `meter`, `beatGrouping` and `sampleRate` members.
    pub json: &'static str,
    /// Quarter notes a minute.
    tempo: i128,
    meter: (i128, i128),
    grouping: &'static [i128],
    pub rate: i128,
}

/// 120 quarter-note BPM, 4/4 as 1+1+1+1, 48 kHz: B = 96,000, spans of 24,000.
pub const TA: Tl = Tl {
    name: "TA",
    json: r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#,
    tempo: 120,
    meter: (4, 4),
    grouping: &[1, 1, 1, 1],
    rate: 48_000,
};

/// 128 BPM, 4/4, 44.1 kHz: B = 82,687.5, spans of 20,671.875.
pub const TB: Tl = Tl {
    name: "TB",
    json: r#""tempo":{"value":"128","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":44100"#,
    tempo: 128,
    meter: (4, 4),
    grouping: &[1, 1, 1, 1],
    rate: 44_100,
};

/// 120 BPM, 7/8 as 2+2+3, 48 kHz: spans of 24,000, 24,000 and 36,000; B = 84,000.
pub const TC: Tl = Tl {
    name: "TC",
    json: r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3],"sampleRate":48000"#,
    tempo: 120,
    meter: (7, 8),
    grouping: &[2, 2, 3],
    rate: 48_000,
};

/// 128 BPM, 7/8 as 2+2+3, 44.1 kHz.
pub const TE: Tl = Tl {
    name: "TE",
    json: r#""tempo":{"value":"128","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3],"sampleRate":44100"#,
    tempo: 128,
    meter: (7, 8),
    grouping: &[2, 2, 3],
    rate: 44_100,
};

/// 130 BPM, 4/4, 48 kHz: B = 1,152,000/13, and `L` is not a whole number.
pub const TF: Tl = Tl {
    name: "TF",
    json: r#""tempo":{"value":"130","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#,
    tempo: 130,
    meter: (4, 4),
    grouping: &[1, 1, 1, 1],
    rate: 48_000,
};

/// 120 BPM, 10/8 as 2+3+2+3, 48 kHz: spans of 24,000, 36,000, 24,000 and 36,000.
pub const TG: Tl = Tl {
    name: "TG",
    json: r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":10,"denominator":8},"beatGrouping":[2,3,2,3],"sampleRate":48000"#,
    tempo: 120,
    meter: (10, 8),
    grouping: &[2, 3, 2, 3],
    rate: 48_000,
};

/// 60 BPM, 4/4, 1,000,000 Hz: every span is 1,000,000 frames.
pub const TW: Tl = Tl {
    name: "TW",
    json: r#""tempo":{"value":"60","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":1000000"#,
    tempo: 60,
    meter: (4, 4),
    grouping: &[1, 1, 1, 1],
    rate: 1_000_000,
};

impl Tl {
    /// One whole note, in frames: four quarter notes of `60 x rate / tempo`.
    pub fn whole_note(&self) -> BigRational {
        rat(240 * self.rate, self.tempo)
    }

    /// One note of the meter's denominator, in frames.
    fn unit(&self) -> BigRational {
        self.whole_note() / int(self.meter.1)
    }

    /// The beat spans of a bar.
    pub fn spans(&self) -> usize {
        self.grouping.len()
    }

    /// One bar, in frames.
    pub fn bar(&self) -> BigRational {
        self.unit() * int(self.meter.0)
    }

    /// The length of span `index` (from 0), in frames.
    pub fn span_len(&self, index: usize) -> BigRational {
        self.unit() * int(self.grouping[index])
    }

    /// The start of span `index` (from 0) within a bar.
    pub fn span_start(&self, index: usize) -> BigRational {
        (0..index).fold(int(0), |sum, k| sum + self.span_len(k))
    }

    /// The exact end of the supported timeline, the end of bar 1,010,000.
    pub fn end(&self) -> BigRational {
        self.bar() * int(LAST_BAR)
    }

    /// The time of a coordinate: `bar` and `span` count from 1.
    pub fn time(&self, bar: i128, span: usize, fraction: &BigRational) -> BigRational {
        self.bar() * int(bar - 1)
            + self.span_start(span - 1)
            + self.span_len(span - 1) * fraction.clone()
    }

    /// The coordinate of a time at or after the origin.
    pub fn coordinate(&self, time: &BigRational) -> (i128, usize, BigRational) {
        let bar = floor_of(&(time / self.bar())) + 1;
        let rest = time - self.bar() * int(bar - 1);
        let span = (0..self.spans())
            .rev()
            .find(|k| self.span_start(*k) <= rest)
            .expect("a span");
        let fraction = (rest - self.span_start(span)) / self.span_len(span);
        (bar, span + 1, fraction)
    }

    /// The span count of a coordinate: `(bar - 1) x spans + (span - 1) + fraction`.
    pub fn span_count(&self, bar: i128, span: usize, fraction: &BigRational) -> BigRational {
        let spans = i128::try_from(self.spans()).expect("small");
        let before = i128::try_from(span - 1).expect("small");
        int((bar - 1) * spans + before) + fraction.clone()
    }

    /// The coordinate of a span count at or after zero.
    pub fn coordinate_of_count(&self, count: &BigRational) -> (i128, usize, BigRational) {
        let spans = i128::try_from(self.spans()).expect("small");
        let bar = floor_of(&(count / int(spans))) + 1;
        let rest = count - int((bar - 1) * spans);
        let whole = floor_of(&rest);
        (
            bar,
            usize::try_from(whole).expect("a span") + 1,
            rest - int(whole),
        )
    }

    /// Whether every beat span has the same length.
    pub fn equal_spans(&self) -> bool {
        self.grouping.iter().all(|entry| *entry == self.grouping[0])
    }

    /// The length of one unit of a cycle, in frames; `None` for `spans`.
    pub fn unit_frames(&self, unit: &str) -> Option<BigRational> {
        match unit {
            "frames" => Some(int(1)),
            "seconds" => Some(int(self.rate)),
            "whole-notes" => Some(self.whole_note()),
            "bars" => Some(self.bar()),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// The brute-force window and count
// ---------------------------------------------------------------------------

/// One tick: a bar, a span (from 1) and a reduced fraction of the span.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Tick {
    pub bar: i128,
    pub span: usize,
    pub fraction: BigRational,
}

/// Every tick of every bar that overlaps `[lo, hi)`, with its exact time in
/// `[lo, hi)` and below `L`, found by looking at **every** tick of every
/// overlapping bar (no clipping, no merge): the ticks `j/d` of each division
/// `d` that is available in the span (`d` at most the span's length).
pub fn brute_ticks(tl: &Tl, divisions: &[u64], lo: &BigRational, hi: &BigRational) -> Vec<Tick> {
    let lo = std::cmp::max(lo.clone(), int(0));
    let hi = std::cmp::min(hi.clone(), tl.end());
    if hi <= lo {
        return Vec::new();
    }
    let first_bar = floor_of(&(lo.clone() / tl.bar())) + 1;
    let last_bar = ceil_of(&(hi.clone() / tl.bar())) + 1;
    let mut found: BTreeSet<Tick> = BTreeSet::new();
    for bar in first_bar..=last_bar.min(LAST_BAR) {
        for span in 1..=tl.spans() {
            let length = tl.span_len(span - 1);
            for division in divisions {
                let d = i128::from(*division);
                if int(d) > length {
                    continue;
                }
                for j in 0..d {
                    let fraction = rat(j, d);
                    let time = tl.time(bar, span, &fraction);
                    if lo <= time && time < hi {
                        found.insert(Tick {
                            bar,
                            span,
                            fraction,
                        });
                    }
                }
            }
        }
    }
    found.into_iter().collect()
}

/// The exact-time interval of a window of whole frames under an assignment.
pub fn interval(first: i128, end: i128, nearest_frame: bool) -> (BigRational, BigRational) {
    if nearest_frame {
        (rat(2 * first - 1, 2), rat(2 * end - 1, 2))
    } else {
        (int(first), int(end))
    }
}

/// The brute-force ticks of the whole-frame window `[first, end)`.
pub fn brute_window(
    tl: &Tl,
    divisions: &[u64],
    first: i128,
    end: i128,
    nearest_frame: bool,
) -> Vec<Tick> {
    let (lo, hi) = interval(first, end, nearest_frame);
    brute_ticks(tl, divisions, &lo, &hi)
}

/// The largest legal exclusive endpoint: `ceil(L)` or `ceil(L + 1/2)`.
pub fn endpoint(tl: &Tl, nearest_frame: bool) -> i128 {
    if nearest_frame {
        ceil_of(&(tl.end() + rat(1, 2)))
    } else {
        ceil_of(&tl.end())
    }
}

/// Whether a position of a result is the brute-force tick: the coordinate and
/// the exact time.
pub fn same_tick(tl: &Tl, position: &Position, tick: &Tick) -> bool {
    let time = tl.time(tick.bar, tick.span, &tick.fraction);
    let frame = floor_of(&time);
    let remainder = time - int(frame);
    position.coordinate.bar == u64::try_from(tick.bar).expect("a bar")
        && position.coordinate.span == u64::try_from(tick.span).expect("a span")
        && position.coordinate.fraction.numerator == numer_text(&tick.fraction)
        && position.coordinate.fraction.denominator == denom_text(&tick.fraction)
        && position.time.frame == frame.to_string()
        && position.time.remainder.numerator == numer_text(&remainder)
        && position.time.remainder.denominator == denom_text(&remainder)
}

/// Asserts that the positions are exactly the brute-force ticks, in order.
pub fn assert_positions_are(tl: &Tl, positions: &[Position], ticks: &[Tick], label: &str) {
    assert_eq!(
        positions.len(),
        ticks.len(),
        "{label}: the number of positions"
    );
    for (index, (position, tick)) in positions.iter().zip(ticks).enumerate() {
        assert!(
            same_tick(tl, position, tick),
            "{label}: position {index} is {position:?}, the brute force has {tick:?}"
        );
    }
}

/// The exact time of a position: `frame + remainder`.
pub fn time_of(position: &Position) -> BigRational {
    let frame: i128 = position.time.frame.parse().expect("a frame");
    let numerator: i128 = position
        .time
        .remainder
        .numerator
        .parse()
        .expect("a numerator");
    let denominator: i128 = position
        .time
        .remainder
        .denominator
        .parse()
        .expect("a denominator");
    int(frame) + rat(numerator, denominator)
}

// ---------------------------------------------------------------------------
// A small deterministic generator
// ---------------------------------------------------------------------------

/// A linear congruential generator, so the seeded tests are reproducible.
pub struct Lcg(pub u64);

impl Lcg {
    /// A value from 0 up to, not including, `bound`.
    pub fn below(&mut self, bound: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % bound.max(1)
    }

    /// One of the items.
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        let index = usize::try_from(self.below(items.len() as u64)).expect("an index");
        &items[index]
    }
}

// ---------------------------------------------------------------------------
// Request builders (compact JSON, the contract's key order)
// ---------------------------------------------------------------------------

fn divisions_member(divisions: &[u64]) -> String {
    if divisions.is_empty() {
        return String::new();
    }
    let list: Vec<String> = divisions.iter().map(ToString::to_string).collect();
    format!(r#","divisions":[{}]"#, list.join(","))
}

/// A `window` or `count` request. `assign` is written only when given;
/// `frameRounding` only when `rounding` (and never for `count`).
pub fn window_request(
    tl: &Tl,
    operation: &str,
    first: &str,
    end: &str,
    divisions: &[u64],
    assign: Option<&str>,
    rounding: bool,
) -> String {
    let assign = assign.map_or_else(String::new, |word| format!(r#","assign":"{word}""#));
    let rounding = if rounding && operation == "window" {
        r#","frameRounding":"nearest""#
    } else {
        ""
    };
    format!(
        r#"{{"version":"0.4","operation":"{operation}",{json},"window":{{"firstFrame":"{first}","endFrameExclusive":"{end}"}}{divisions}{assign}{rounding}}}"#,
        json = tl.json,
        divisions = divisions_member(divisions),
    )
}

/// A `window` request over whole frames with an explicit assignment.
pub fn window_text(tl: &Tl, first: i128, end: i128, divisions: &[u64], assign: &str) -> String {
    window_request(
        tl,
        "window",
        &first.to_string(),
        &end.to_string(),
        divisions,
        Some(assign),
        false,
    )
}

/// A `count` request over whole frames with an explicit assignment.
pub fn count_text(tl: &Tl, first: i128, end: i128, divisions: &[u64], assign: &str) -> String {
    window_request(
        tl,
        "count",
        &first.to_string(),
        &end.to_string(),
        divisions,
        Some(assign),
        false,
    )
}

/// An exact fraction as the wire writes it.
pub fn frac(numerator: i128, denominator: i128) -> String {
    format!(r#"{{"numerator":"{numerator}","denominator":"{denominator}"}}"#)
}

/// An instant that is a coordinate.
pub fn coordinate_instant(bar: u64, span: u64, numerator: i128, denominator: i128) -> String {
    format!(
        r#"{{"coordinate":{{"bar":{bar},"span":{span},"fraction":{}}}}}"#,
        frac(numerator, denominator)
    )
}

/// An instant that is a whole frame.
pub fn frame_instant(frame: &str) -> String {
    format!(r#"{{"frame":"{frame}"}}"#)
}

/// An instant that is a frame and a remainder.
pub fn frame_remainder_instant(frame: &str, numerator: i128, denominator: i128) -> String {
    format!(
        r#"{{"frame":"{frame}","remainder":{}}}"#,
        frac(numerator, denominator)
    )
}

/// An instant that is an amount of seconds.
pub fn seconds_instant(numerator: i128, denominator: i128) -> String {
    format!(r#"{{"seconds":{}}}"#, frac(numerator, denominator))
}

/// A cycle length.
pub fn cycle_length(numerator: i128, denominator: i128, unit: &str) -> String {
    format!(
        r#"{{"amount":{},"unit":"{unit}"}}"#,
        frac(numerator, denominator)
    )
}

fn anchor_member(anchor: Option<&str>) -> String {
    anchor.map_or_else(String::new, |anchor| format!(r#","anchor":{anchor}"#))
}

/// A `phase` request.
pub fn phase_request(tl: &Tl, cycle: &str, anchor: Option<&str>, points: &[String]) -> String {
    format!(
        r#"{{"version":"0.4","operation":"phase",{json},"cycleLength":{cycle}{anchor},"points":[{points}]}}"#,
        json = tl.json,
        anchor = anchor_member(anchor),
        points = points.join(","),
    )
}

/// An `unphase` item: a signed cycle index and a phase.
pub fn unphase_item(cycle: i128, numerator: i128, denominator: i128) -> String {
    format!(
        r#"{{"cycle":"{cycle}","phase":{}}}"#,
        frac(numerator, denominator)
    )
}

/// An `unphase` request.
pub fn unphase_request(
    tl: &Tl,
    cycle: &str,
    anchor: Option<&str>,
    items: &[String],
    divisions: &[u64],
    rounding: bool,
) -> String {
    let rounding = if rounding {
        r#","frameRounding":"nearest""#
    } else {
        ""
    };
    format!(
        r#"{{"version":"0.4","operation":"unphase",{json},"cycleLength":{cycle}{anchor},"items":[{items}]{divisions}{rounding}}}"#,
        json = tl.json,
        anchor = anchor_member(anchor),
        items = items.join(","),
        divisions = divisions_member(divisions),
    )
}

/// A `coincidence` request; `count` is written only when given.
pub fn coincidence_request(
    tl: &Tl,
    cycles: &[String],
    anchor: Option<&str>,
    count: Option<i128>,
    divisions: &[u64],
) -> String {
    let count = count.map_or_else(String::new, |count| format!(r#","count":{count}"#));
    format!(
        r#"{{"version":"0.4","operation":"coincidence",{json},"cycleLengths":[{cycles}]{anchor}{count}{divisions}}}"#,
        json = tl.json,
        cycles = cycles.join(","),
        anchor = anchor_member(anchor),
        divisions = divisions_member(divisions),
    )
}

/// An `offset` request (0.4) with one item: from a coordinate, by a signed
/// amount in a unit.
pub fn offset_request(
    tl: &Tl,
    from: (u64, u64, i128, i128),
    amount: (i128, i128),
    unit: &str,
) -> String {
    format!(
        r#"{{"version":"0.4","operation":"offset",{json},"items":[{{"from":{{"bar":{bar},"span":{span},"fraction":{fraction}}},"by":{{"amount":{amount},"unit":"{unit}"}}}}]}}"#,
        json = tl.json,
        bar = from.0,
        span = from.1,
        fraction = frac(from.2, from.3),
        amount = frac(amount.0, amount.1),
    )
}

// ---------------------------------------------------------------------------
// Answers
// ---------------------------------------------------------------------------

/// The dispatcher: the entry the command line tool and the bridge call.
pub fn ask(text: &str) -> Result<Answer, ContractError> {
    answer_any_encoded(text.as_bytes())
}

pub fn window_of(text: &str) -> WindowResult {
    match ask(text) {
        Ok(Answer::Window(result)) => result,
        other => panic!("{text}\n-> {other:?}"),
    }
}

pub fn count_of(text: &str) -> CountResult {
    match ask(text) {
        Ok(Answer::Count(result)) => result,
        other => panic!("{text}\n-> {other:?}"),
    }
}

pub fn phase_of(text: &str) -> PhaseResult {
    match ask(text) {
        Ok(Answer::Phase(result)) => result,
        other => panic!("{text}\n-> {other:?}"),
    }
}

pub fn unphase_of(text: &str) -> UnphaseResult {
    match ask(text) {
        Ok(Answer::Unphase(result)) => result,
        other => panic!("{text}\n-> {other:?}"),
    }
}

pub fn coincidence_of(text: &str) -> CoincidenceResult {
    match ask(text) {
        Ok(Answer::Coincidence(result)) => result,
        other => panic!("{text}\n-> {other:?}"),
    }
}

pub fn offset_of(text: &str) -> OffsetResult {
    match ask(text) {
        Ok(Answer::Offset(result)) => result,
        other => panic!("{text}\n-> {other:?}"),
    }
}

/// The error a request gets; the request must be refused.
pub fn refused(text: &str) -> ContractError {
    match ask(text) {
        Err(error) => error,
        Ok(answer) => panic!("{text}\n-> an answer: {answer:?}"),
    }
}

/// An error in one line: the code, the field, the rule or the limit.
pub fn brief(error: &ContractError) -> String {
    format!(
        "{} {} {}",
        error.code.as_str(),
        error.field.as_deref().unwrap_or("-"),
        error
            .rule
            .clone()
            .or_else(|| error.limit.as_ref().map(|limit| limit.name.clone()))
            .unwrap_or_else(|| "-".to_owned())
    )
}

// ---------------------------------------------------------------------------
// Fixtures
// ---------------------------------------------------------------------------

pub fn fixture_folder(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures")
        .join(name)
}

/// The `.json` files of a fixture folder, in a fixed order.
pub fn fixture_files(name: &str) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = fs::read_dir(fixture_folder(name))
        .expect("the fixture folder exists")
        .map(|entry| entry.expect("a readable entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect();
    paths.sort();
    paths
}

/// The operation examples of a folder, by file name.
pub fn fixture_examples(folder: &str) -> Vec<(String, OperationExample)> {
    fixture_files(folder)
        .into_iter()
        .map(|path| {
            let text = fs::read_to_string(&path).expect("a readable fixture");
            let example = parse_operation_example(&text)
                .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()));
            let stem = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .expect("a file name")
                .to_owned();
            (stem, example)
        })
        .collect()
}
