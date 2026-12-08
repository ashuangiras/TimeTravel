//! An independent exact model of the five contract 0.4 operations (`window`,
//! `count`, `phase`, `unphase`, `coincidence`) for the seeded matrix and the
//! run-time window checks of `matrix.rs` (plan Step 10).
//!
//! It is written from the contract text (`docs/proposals/contract-0.4.md`,
//! sections 2.2 to 2.8) and shares no code with the engine or its tests: exact
//! fractions of `i128` (every quantity the matrix asks for is far below 2^127),
//! the window found by brute force over **every** tick of every overlapping bar
//! (no clipping, no counting formula), the cycle formulas written out. It writes
//! the expected response text of a request, in the contract's key order, so a
//! comparison with the library is a comparison of bytes.
//!
//! The command line crate has no exact-rational dependency (the engine's tests use
//! `num-rational`, a dev-dependency of that crate only), and none is added here:
//! the matrix stays within `i128`.
//!
//! Included with `#[path = "support/model_0_4.rs"] mod model_0_4;` by `matrix.rs`.

#![allow(dead_code)]

use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::ops::{Add, Div, Mul, Sub};

/// The last bar a coordinate can name; the timeline ends where it does.
pub const LAST_BAR: i128 = 1_010_000;

/// The most positions a window may hold.
pub const POSITIONS_LIMIT: usize = 200_000;

// ---- exact fractions ---------------------------------------------------------------------

pub fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// A fraction in lowest terms with a positive denominator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Q {
    pub n: i128,
    pub d: i128,
}

impl Q {
    pub fn new(n: i128, d: i128) -> Self {
        assert!(d != 0, "a zero denominator");
        let g = gcd(n, d).max(1);
        let sign = if d < 0 { -1 } else { 1 };
        Self {
            n: sign * n / g,
            d: sign * d / g,
        }
    }

    pub fn int(n: i128) -> Self {
        Self { n, d: 1 }
    }

    pub fn zero() -> Self {
        Self::int(0)
    }

    pub fn floor(self) -> i128 {
        self.n.div_euclid(self.d)
    }

    pub fn ceil(self) -> i128 {
        -((-self.n).div_euclid(self.d))
    }

    pub fn is_zero(self) -> bool {
        self.n == 0
    }

    /// The wire form: `{"numerator":"n","denominator":"d"}`.
    pub fn json(self) -> String {
        format!(r#"{{"numerator":"{}","denominator":"{}"}}"#, self.n, self.d)
    }
}

impl PartialOrd for Q {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Q {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.n * other.d).cmp(&(other.n * self.d))
    }
}

impl Add for Q {
    type Output = Q;
    fn add(self, other: Q) -> Q {
        Q::new(self.n * other.d + other.n * self.d, self.d * other.d)
    }
}

impl Sub for Q {
    type Output = Q;
    fn sub(self, other: Q) -> Q {
        Q::new(self.n * other.d - other.n * self.d, self.d * other.d)
    }
}

impl Mul for Q {
    type Output = Q;
    fn mul(self, other: Q) -> Q {
        Q::new(self.n * other.n, self.d * other.d)
    }
}

impl Div for Q {
    type Output = Q;
    fn div(self, other: Q) -> Q {
        Q::new(self.n * other.d, self.d * other.n)
    }
}

pub fn q(n: i128, d: i128) -> Q {
    Q::new(n, d)
}

pub fn qi(n: i128) -> Q {
    Q::int(n)
}

/// The least common multiple of two positive fractions: lcm(a/b, c/d) =
/// lcm(a, c) / gcd(b, d) for fractions in lowest terms.
pub fn lcm_of(left: Q, right: Q) -> Q {
    let numerators = left.n / gcd(left.n, right.n) * right.n;
    Q::new(numerators, gcd(left.d, right.d))
}

// ---- the timelines ----------------------------------------------------------------------

/// A timeline written both ways: as the request's fields and as exact numbers.
pub struct Tl {
    pub name: &'static str,
    /// The `tempo`, `meter`, `beatGrouping` and `sampleRate` members.
    pub json: &'static str,
    /// Quarter notes a minute: `tempo / tempo_den` (a whole number in the 0.4
    /// timelines, where `tempo_den` is 1; a ratio in the 0.5 ones).
    tempo: i128,
    tempo_den: i128,
    meter: (i128, i128),
    grouping: &'static [i128],
    pub rate: i128,
}

/// 120 quarter-note BPM, 4/4 as 1+1+1+1, 48 kHz: a bar is 96,000 frames.
pub const TA: Tl = Tl {
    name: "TA",
    json: r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#,
    tempo: 120,
    tempo_den: 1,
    meter: (4, 4),
    grouping: &[1, 1, 1, 1],
    rate: 48_000,
};

/// 128 BPM, 4/4, 44.1 kHz: a bar is 82,687.5 frames.
pub const TB: Tl = Tl {
    name: "TB",
    json: r#""tempo":{"value":"128","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":44100"#,
    tempo: 128,
    tempo_den: 1,
    meter: (4, 4),
    grouping: &[1, 1, 1, 1],
    rate: 44_100,
};

/// 120 BPM, 7/8 as 2+2+3, 48 kHz: spans of 24,000, 24,000 and 36,000 frames.
pub const TC: Tl = Tl {
    name: "TC",
    json: r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3],"sampleRate":48000"#,
    tempo: 120,
    tempo_den: 1,
    meter: (7, 8),
    grouping: &[2, 2, 3],
    rate: 48_000,
};

/// 128 BPM, 7/8 as 2+2+3, 44.1 kHz.
pub const TE: Tl = Tl {
    name: "TE",
    json: r#""tempo":{"value":"128","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3],"sampleRate":44100"#,
    tempo: 128,
    tempo_den: 1,
    meter: (7, 8),
    grouping: &[2, 2, 3],
    rate: 44_100,
};

/// 130 BPM, 4/4, 48 kHz: a bar is 1,152,000/13 frames, and the timeline's end
/// is not a whole number of frames.
pub const TF: Tl = Tl {
    name: "TF",
    json: r#""tempo":{"value":"130","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#,
    tempo: 130,
    tempo_den: 1,
    meter: (4, 4),
    grouping: &[1, 1, 1, 1],
    rate: 48_000,
};

/// 120 BPM, 10/8 as 2+3+2+3, 48 kHz.
pub const TG: Tl = Tl {
    name: "TG",
    json: r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":10,"denominator":8},"beatGrouping":[2,3,2,3],"sampleRate":48000"#,
    tempo: 120,
    tempo_den: 1,
    meter: (10, 8),
    grouping: &[2, 3, 2, 3],
    rate: 48_000,
};

/// Every timeline the seeded matrix draws from.
pub const TIMELINES: [&Tl; 6] = [&TA, &TB, &TC, &TE, &TF, &TG];

/// 400/3 quarter notes a minute, 4/4 as 1+1+1+1, 48 kHz: a bar is 86,400 frames.
pub const TR1: Tl = Tl {
    name: "TR1",
    json: r#""tempo":{"value":"400/3","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#,
    tempo: 400,
    tempo_den: 3,
    meter: (4, 4),
    grouping: &[1, 1, 1, 1],
    rate: 48_000,
};

/// 800/6 (the same tempo as TR1, written unreduced), 7/8 as 2+2+3, 44.1 kHz.
pub const TR2: Tl = Tl {
    name: "TR2",
    json: r#""tempo":{"value":"800/6","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3],"sampleRate":44100"#,
    tempo: 800,
    tempo_den: 6,
    meter: (7, 8),
    grouping: &[2, 2, 3],
    rate: 44_100,
};

/// 3/7 quarter notes a minute (a bar is longer than 26 million frames), 4/4, 48 kHz.
pub const TR3: Tl = Tl {
    name: "TR3",
    json: r#""tempo":{"value":"3/7","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#,
    tempo: 3,
    tempo_den: 7,
    meter: (4, 4),
    grouping: &[1, 1, 1, 1],
    rate: 48_000,
};

/// 1000003/1000 (a ratio no 6-digit decimal writes), 10/8 as 2+3+2+3, 48 kHz.
pub const TR4: Tl = Tl {
    name: "TR4",
    json: r#""tempo":{"value":"1000003/1000","note":"quarter"},"meter":{"numerator":10,"denominator":8},"beatGrouping":[2,3,2,3],"sampleRate":48000"#,
    tempo: 1_000_003,
    tempo_den: 1000,
    meter: (10, 8),
    grouping: &[2, 3, 2, 3],
    rate: 48_000,
};

/// The ratio timelines of the seeded 0.5 matrix.
pub const RATIO_TIMELINES: [&Tl; 4] = [&TR1, &TR2, &TR3, &TR4];

/// LD-3: 6199999999/1000000 dotted thirty-second notes a minute, 31/32 as one span of
/// 31, 1 MHz: a bar of about 200,000.00003 frames. The model counts quarter notes, so
/// the tempo is the same speed in quarter notes: 6199999999 * (3/64) / (1/4).
pub const TLD: Tl = Tl {
    name: "LD-3",
    json: r#""tempo":{"value":"6199999999/1000000","note":"thirty-second","dotted":true},"meter":{"numerator":31,"denominator":32},"beatGrouping":[31],"sampleRate":1000000"#,
    tempo: 18_599_999_997,
    tempo_den: 16_000_000,
    meter: (31, 32),
    grouping: &[31],
    rate: 1_000_000,
};

impl Tl {
    /// One whole note, in frames.
    pub fn whole_note(&self) -> Q {
        q(240 * self.rate * self.tempo_den, self.tempo)
    }

    fn unit(&self) -> Q {
        self.whole_note() / qi(self.meter.1)
    }

    /// The number of beat spans in a bar.
    pub fn spans(&self) -> usize {
        self.grouping.len()
    }

    pub fn bar(&self) -> Q {
        self.unit() * qi(self.meter.0)
    }

    /// The length of span `index` (from 0), in frames.
    pub fn span_len(&self, index: usize) -> Q {
        self.unit() * qi(self.grouping[index])
    }

    /// The start of span `index` (from 0) within a bar.
    pub fn span_start(&self, index: usize) -> Q {
        (0..index).fold(Q::zero(), |sum, k| sum + self.span_len(k))
    }

    /// The exact end of the supported timeline, the end of bar 1,010,000.
    pub fn end(&self) -> Q {
        self.bar() * qi(LAST_BAR)
    }

    pub fn equal_spans(&self) -> bool {
        self.grouping.iter().all(|entry| *entry == self.grouping[0])
    }

    /// The time of a coordinate; `bar` and `span` count from 1.
    pub fn time(&self, bar: i128, span: usize, fraction: Q) -> Q {
        self.bar() * qi(bar - 1) + self.span_start(span - 1) + self.span_len(span - 1) * fraction
    }

    /// The coordinate of a time at or after the origin.
    pub fn coordinate(&self, time: Q) -> (i128, usize, Q) {
        let bar = (time / self.bar()).floor() + 1;
        let rest = time - self.bar() * qi(bar - 1);
        let span = (0..self.spans())
            .rev()
            .find(|k| self.span_start(*k) <= rest)
            .expect("a span");
        let fraction = (rest - self.span_start(span)) / self.span_len(span);
        (bar, span + 1, fraction)
    }

    /// The span count of a time: `(bar - 1) x n + (span - 1) + fraction`.
    pub fn span_count(&self, time: Q) -> Q {
        let (bar, span, fraction) = self.coordinate(time);
        let spans = i128::try_from(self.spans()).expect("small");
        let before = i128::try_from(span - 1).expect("small");
        qi((bar - 1) * spans + before) + fraction
    }

    /// The time of a span count at or after zero.
    pub fn time_of_span_count(&self, count: Q) -> Q {
        let spans = i128::try_from(self.spans()).expect("small");
        let bar = (count / qi(spans)).floor() + 1;
        let rest = count - qi((bar - 1) * spans);
        let whole = rest.floor();
        let span = usize::try_from(whole).expect("a span") + 1;
        self.time(bar, span, rest - qi(whole))
    }

    /// The length of one unit of a cycle, in frames; `None` for `spans`.
    pub fn unit_frames(&self, unit: &str) -> Option<Q> {
        match unit {
            "frames" => Some(qi(1)),
            "seconds" => Some(qi(self.rate)),
            "whole-notes" => Some(self.whole_note()),
            "bars" => Some(self.bar()),
            _ => None,
        }
    }
}

// ---- the window -----------------------------------------------------------------------------

/// One tick: a bar, a span (from 1) and a fraction of the span in lowest terms.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Tick {
    pub bar: i128,
    pub span: usize,
    pub fraction: Q,
}

/// The exact interval of a window of whole frames under an assignment.
pub fn interval(first: i128, end: i128, nearest_frame: bool) -> (Q, Q) {
    if nearest_frame {
        (q(2 * first - 1, 2), q(2 * end - 1, 2))
    } else {
        (qi(first), qi(end))
    }
}

/// The largest legal exclusive endpoint: `ceil(L)`, or `ceil(L + 1/2)` for
/// `nearest-frame`.
pub fn endpoint(tl: &Tl, nearest_frame: bool) -> i128 {
    if nearest_frame {
        (tl.end() + q(1, 2)).ceil()
    } else {
        tl.end().ceil()
    }
}

/// The requested divisions, ascending and without repeats (a position lists each
/// division once).
pub fn distinct(divisions: &[u64]) -> Vec<u64> {
    let mut sorted = divisions.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    sorted
}

/// The part of `[lo, hi)` below the end of the timeline and at or after the origin.
fn cut(tl: &Tl, lo: Q, hi: Q) -> (Q, Q) {
    (lo.max(Q::zero()), hi.min(tl.end()))
}

/// Every tick of every bar that overlaps `[lo, hi)`, with its exact time in
/// `[lo, hi)` and in `[0, L)`, found by looking at **every** tick of every
/// overlapping bar: for each requested division `d` available in a span (`d` at
/// most the span's length in frames), the fractions `j/d`, merged by exact value.
/// The comparison of each tick's time with the interval is done on integers (a
/// cross-multiplication), so a bar of a dense division is not slow to scan.
pub fn ticks_in(tl: &Tl, divisions: &[u64], lo: Q, hi: Q) -> Vec<Tick> {
    let (lo, hi) = cut(tl, lo, hi);
    if hi <= lo {
        return Vec::new();
    }
    let first_bar = (lo / tl.bar()).floor() + 1;
    let last_bar = ((hi / tl.bar()).ceil() + 1).min(LAST_BAR);
    let mut found: BTreeSet<Tick> = BTreeSet::new();
    for bar in first_bar..=last_bar {
        for span in 1..=tl.spans() {
            let length = tl.span_len(span - 1);
            let start = tl.time(bar, span, Q::zero());
            let (below, above) = (lo - start, hi - start);
            for division in distinct(divisions) {
                let d = i128::from(division);
                if qi(d) > length {
                    continue;
                }
                for j in 0..d {
                    // The tick is at `start + length * j / d`; it is in `[lo, hi)`
                    // when `length * j / d` is in `[below, above)`.
                    let offset_numerator = length.n * j;
                    let offset_denominator = length.d * d;
                    let at_or_after_lo = offset_numerator * below.d >= below.n * offset_denominator;
                    let before_hi = offset_numerator * above.d < above.n * offset_denominator;
                    if at_or_after_lo && before_hi {
                        found.insert(Tick {
                            bar,
                            span,
                            fraction: q(j, d),
                        });
                    }
                }
            }
        }
    }
    found.into_iter().collect()
}

/// The brute-force ticks of the whole-frame window `[first, end)`.
pub fn window_ticks(
    tl: &Tl,
    divisions: &[u64],
    first: i128,
    end: i128,
    nearest_frame: bool,
) -> Vec<Tick> {
    let (lo, hi) = interval(first, end, nearest_frame);
    ticks_in(tl, divisions, lo, hi)
}

/// The span numbers (from 1) the window touches: those the cut interval overlaps in
/// at least one bar.
fn touched_spans(tl: &Tl, first: i128, end: i128, nearest_frame: bool) -> BTreeSet<usize> {
    let (lo, hi) = interval(first, end, nearest_frame);
    let (lo, hi) = cut(tl, lo, hi);
    let mut touched = BTreeSet::new();
    if hi <= lo {
        return touched;
    }
    let first_bar = (lo / tl.bar()).floor() + 1;
    let last_bar = ((hi / tl.bar()).ceil() + 1).min(LAST_BAR);
    for bar in first_bar..=last_bar {
        for span in 1..=tl.spans() {
            let start = tl.time(bar, span, Q::zero());
            let finish = start + tl.span_len(span - 1);
            if start < hi && finish > lo {
                touched.insert(span);
            }
        }
    }
    touched
}

/// The `unavailableSpans` list: the requested divisions that are too fine in a
/// span of `spans` (every span when `None`), by division and then by span.
fn unavailable_json(tl: &Tl, divisions: &[u64], spans: Option<&BTreeSet<usize>>) -> String {
    let mut entries = Vec::new();
    for division in distinct(divisions) {
        for span in 1..=tl.spans() {
            if spans.is_some_and(|set| !set.contains(&span)) {
                continue;
            }
            let length = tl.span_len(span - 1);
            let d = i128::from(division);
            if qi(d) > length {
                entries.push(format!(
                    r#"{{"division":{division},"span":{span},"reason":"step-shorter-than-one-frame","framesPerStep":{}}}"#,
                    (length / qi(d)).json()
                ));
            }
        }
    }
    entries.join(",")
}

/// The position of a time on the timeline, as the contract writes it (`coordinate`,
/// `time`, `elapsedSeconds`, `frames`, `nearestFrame` when asked, `divisions`).
pub fn position_json(tl: &Tl, time: Q, divisions: &[u64], with_nearest_frame: bool) -> String {
    let (bar, span, fraction) = tl.coordinate(time);
    let frame = time.floor();
    let remainder = time - qi(frame);
    let frames = if remainder.is_zero() {
        format!(r#""{frame}""#)
    } else {
        format!(r#""{frame}","{}""#, frame + 1)
    };
    let nearest = if with_nearest_frame {
        format!(r#""nearestFrame":"{}","#, (time + q(1, 2)).floor())
    } else {
        String::new()
    };
    let length = tl.span_len(span - 1);
    let reaching: Vec<String> = distinct(divisions)
        .into_iter()
        .filter(|d| qi(i128::from(*d)) <= length && i128::from(*d) % fraction.d == 0)
        .map(|d| d.to_string())
        .collect();
    format!(
        r#"{{"coordinate":{{"bar":{bar},"span":{span},"fraction":{}}},"time":{{"frame":"{frame}","remainder":{}}},"elapsedSeconds":{},"frames":[{frames}],{nearest}"divisions":[{}]}}"#,
        fraction.json(),
        remainder.json(),
        (time / qi(tl.rate)).json(),
        reaching.join(","),
    )
}

/// A `window` or `count` query as plain values.
#[derive(Clone, Debug)]
pub struct WindowQuery {
    pub first: i128,
    pub end: i128,
    pub divisions: Vec<u64>,
    /// `Some("time")`, `Some("nearest-frame")` or `None` (omitted, so `time`).
    pub assign: Option<&'static str>,
    /// `frameRounding: "nearest"` (a `window` only).
    pub frame_rounding: bool,
}

impl WindowQuery {
    fn nearest(&self) -> bool {
        self.assign == Some("nearest-frame")
    }
}

/// The error for a window past its endpoint.
pub const ERROR_BEYOND_THE_ENDPOINT: &str = r#"{"kind":"error","version":"0.4","code":"limit-exceeded","field":"window.endFrameExclusive","limit":{"name":"bar-number","value":"1010000"},"message":"Window end frame is past the end of bar 1010000."}"#;

/// The error for a window of more than 200,000 positions.
pub const ERROR_OVER_THE_POSITIONS_LIMIT: &str = r#"{"kind":"error","version":"0.4","code":"limit-exceeded","limit":{"name":"positions","value":"200000"},"message":"This window would produce more than 200000 positions.","suggestion":"Use a shorter window, fewer divisions or a coarser division, or ask for the count."}"#;

fn window_member(query: &WindowQuery) -> String {
    format!(
        r#"{{"firstFrame":"{}","endFrameExclusive":"{}","frameCount":"{}"}}"#,
        query.first,
        query.end,
        query.end - query.first
    )
}

/// The expected response text of a `window` request: the result, or the first
/// refusal (the end against the endpoint, then the size against the limit).
pub fn window_text(tl: &Tl, query: &WindowQuery) -> String {
    window_and_count_texts(tl, query).0
}

/// The expected response text of a `count` request.
pub fn count_text(tl: &Tl, query: &WindowQuery) -> String {
    window_and_count_texts(tl, query).1
}

/// The expected texts of the `window` and of the `count` request of one query, with
/// the ticks found once.
pub fn window_and_count_texts(tl: &Tl, query: &WindowQuery) -> (String, String) {
    let (window, count) = window_and_count_texts_capped(tl, query, usize::MAX);
    (window.expect("the window text was asked for"), count)
}

/// The same, with the `window` text built only when the query holds at most
/// `text_limit` ticks (or is refused): a window of tens of thousands of positions is
/// megabytes of text, and the caller may not want to hold it.
pub fn window_and_count_texts_capped(
    tl: &Tl,
    query: &WindowQuery,
    text_limit: usize,
) -> (Option<String>, String) {
    if query.end > endpoint(tl, query.nearest()) {
        return (
            Some(ERROR_BEYOND_THE_ENDPOINT.to_owned()),
            ERROR_BEYOND_THE_ENDPOINT.to_owned(),
        );
    }
    let ticks = window_ticks(
        tl,
        &query.divisions,
        query.first,
        query.end,
        query.nearest(),
    );
    let touched = touched_spans(tl, query.first, query.end, query.nearest());
    let unavailable = unavailable_json(tl, &query.divisions, Some(&touched));
    let count = format!(
        r#"{{"kind":"count-result","version":"0.4","window":{},"count":"{}","unavailableSpans":[{unavailable}]}}"#,
        window_member(query),
        ticks.len(),
    );
    if ticks.len() > POSITIONS_LIMIT {
        return (Some(ERROR_OVER_THE_POSITIONS_LIMIT.to_owned()), count);
    }
    if ticks.len() > text_limit {
        return (None, count);
    }
    let show_nearest = query.frame_rounding || query.nearest();
    let positions: Vec<String> = ticks
        .iter()
        .map(|tick| {
            position_json(
                tl,
                tl.time(tick.bar, tick.span, tick.fraction),
                &query.divisions,
                show_nearest,
            )
        })
        .collect();
    let window = format!(
        r#"{{"kind":"window-result","version":"0.4","window":{},"positions":[{}],"unavailableSpans":[{unavailable}]}}"#,
        window_member(query),
        positions.join(","),
    );
    (Some(window), count)
}

/// The number of ticks of a query, for a window large enough that the answer's
/// text is not wanted.
pub fn tick_count(tl: &Tl, query: &WindowQuery) -> usize {
    window_ticks(
        tl,
        &query.divisions,
        query.first,
        query.end,
        query.nearest(),
    )
    .len()
}

// ---- instants and cycles -------------------------------------------------------------------------

/// An instant of a request: a coordinate, a frame with a remainder, or seconds.
#[derive(Clone, Copy, Debug)]
pub enum Instant {
    Coordinate(i128, usize, Q),
    Frame(i128, Q),
    Seconds(Q),
}

impl Instant {
    pub fn json(&self) -> String {
        match self {
            Self::Coordinate(bar, span, fraction) => format!(
                r#"{{"coordinate":{{"bar":{bar},"span":{span},"fraction":{}}}}}"#,
                fraction.json()
            ),
            Self::Frame(frame, remainder) if remainder.is_zero() => {
                format!(r#"{{"frame":"{frame}"}}"#)
            }
            Self::Frame(frame, remainder) => {
                format!(r#"{{"frame":"{frame}","remainder":{}}}"#, remainder.json())
            }
            Self::Seconds(seconds) => format!(r#"{{"seconds":{}}}"#, seconds.json()),
        }
    }

    pub fn time(&self, tl: &Tl) -> Q {
        match self {
            Self::Coordinate(bar, span, fraction) => tl.time(*bar, *span, *fraction),
            Self::Frame(frame, remainder) => qi(*frame) + *remainder,
            Self::Seconds(seconds) => *seconds * qi(tl.rate),
        }
    }
}

/// A cycle length: an amount and a unit.
#[derive(Clone, Copy, Debug)]
pub struct Cycle {
    pub amount: Q,
    pub unit: &'static str,
}

impl Cycle {
    /// The wire form; `scale` writes the amount with its terms multiplied (the
    /// decoder takes any terms and reduces them).
    pub fn json(&self, scale: i128) -> String {
        format!(
            r#"{{"amount":{{"numerator":"{}","denominator":"{}"}},"unit":"{}"}}"#,
            self.amount.n * scale,
            self.amount.d * scale,
            self.unit
        )
    }

    fn is_spans(&self) -> bool {
        self.unit == "spans"
    }
}

/// The cycle length in frames, in the contract's supported cases only: the unit is
/// not `spans`; or it is `spans` and every beat span is equal; or it is `spans` and
/// the amount is a whole number of bars.
fn cycle_frames(tl: &Tl, cycle: &Cycle) -> Option<Q> {
    if let Some(unit) = tl.unit_frames(cycle.unit) {
        return Some(cycle.amount * unit);
    }
    if tl.equal_spans() {
        return Some(cycle.amount * tl.span_len(0));
    }
    let spans = i128::try_from(tl.spans()).expect("small");
    if cycle.amount.d == 1 && cycle.amount.n % spans == 0 {
        return Some(cycle.amount / qi(spans) * tl.bar());
    }
    None
}

/// `"cycleFrames":…,"loopCycles":"…","loopFrames":"…",` in a supported case, else
/// nothing.
fn summary_json(tl: &Tl, cycle: &Cycle) -> String {
    cycle_frames(tl, cycle).map_or_else(String::new, |frames| {
        format!(
            r#""cycleFrames":{},"loopCycles":"{}","loopFrames":"{}","#,
            frames.json(),
            frames.d,
            frames.n
        )
    })
}

/// The position of a time in cycle units, from the anchor.
fn cycles_from(tl: &Tl, cycle: &Cycle, anchor: Q, time: Q) -> Q {
    if cycle.is_spans() {
        (tl.span_count(time) - tl.span_count(anchor)) / cycle.amount
    } else {
        let unit = tl.unit_frames(cycle.unit).expect("a time unit");
        (time - anchor) / (cycle.amount * unit)
    }
}

/// The time at `x` cycles from the anchor.
fn time_at(tl: &Tl, cycle: &Cycle, anchor: Q, x: Q) -> Q {
    if cycle.is_spans() {
        tl.time_of_span_count(tl.span_count(anchor) + x * cycle.amount)
    } else {
        let unit = tl.unit_frames(cycle.unit).expect("a time unit");
        anchor + x * cycle.amount * unit
    }
}

/// Whether a time is on the timeline: at or after the origin and in a bar of
/// 1,010,000 or less.
fn on_timeline(tl: &Tl, time: Q) -> bool {
    time >= Q::zero() && time < tl.end()
}

// ---- phase, unphase, coincidence -------------------------------------------------------------------

/// The expected response text of a `phase` request whose points are all on the timeline.
pub fn phase_text(tl: &Tl, cycle: &Cycle, anchor: &Instant, points: &[Instant]) -> String {
    let anchor_time = anchor.time(tl);
    let entries: Vec<String> = points
        .iter()
        .map(|point| {
            let time = point.time(tl);
            assert!(on_timeline(tl, time), "a point beyond the timeline");
            let x = cycles_from(tl, cycle, anchor_time, time);
            let index = x.floor();
            let (bar, span, fraction) = tl.coordinate(time);
            format!(
                r#"{{"coordinate":{{"bar":{bar},"span":{span},"fraction":{}}},"cycle":"{index}","phase":{}}}"#,
                fraction.json(),
                (x - qi(index)).json()
            )
        })
        .collect();
    format!(
        r#"{{"kind":"phase-result","version":"0.4",{}"points":[{}]}}"#,
        summary_json(tl, cycle),
        entries.join(",")
    )
}

/// The expected response text of an `unphase` request, or `None` when an item falls
/// off the timeline (the generator never asks for one).
pub fn unphase_text(
    tl: &Tl,
    cycle: &Cycle,
    anchor: &Instant,
    items: &[(i128, Q)],
    divisions: &[u64],
    frame_rounding: bool,
) -> Option<String> {
    let anchor_time = anchor.time(tl);
    let mut points = Vec::new();
    for (index, phase) in items {
        let time = time_at(tl, cycle, anchor_time, qi(*index) + *phase);
        if !on_timeline(tl, time) {
            return None;
        }
        points.push(position_json(tl, time, divisions, frame_rounding));
    }
    Some(format!(
        r#"{{"kind":"unphase-result","version":"0.4",{}"points":[{}],"unavailableSpans":[{}]}}"#,
        summary_json(tl, cycle),
        points.join(","),
        unavailable_json(tl, divisions, None),
    ))
}

/// Whether a list of cycles may be combined: `spans` mixed with another unit needs
/// equal beat spans (the contract's `unit-mix` rule).
pub fn can_combine(tl: &Tl, cycles: &[Cycle]) -> bool {
    let spans = cycles.iter().filter(|cycle| cycle.is_spans()).count();
    spans == 0 || spans == cycles.len() || tl.equal_spans()
}

/// The expected response text of a `coincidence` request whose points are all on the
/// timeline, or `None` when one is not (the generator never asks for it).
pub fn coincidence_text(
    tl: &Tl,
    cycles: &[Cycle],
    anchor: &Instant,
    count: u64,
    divisions: &[u64],
    frame_rounding: bool,
) -> Option<String> {
    assert!(can_combine(tl, cycles), "a unit mix");
    let anchor_time = anchor.time(tl);
    let all_spans = cycles.iter().all(Cycle::is_spans);
    let any_spans = cycles.iter().any(Cycle::is_spans);
    let spans = i128::try_from(tl.spans()).expect("small");

    // The period in span counts, when every cycle is in spans.
    let period_spans = all_spans.then(|| {
        cycles
            .iter()
            .map(|cycle| cycle.amount)
            .reduce(lcm_of)
            .expect("a cycle")
    });
    // The period in frames: each cycle converted (a span is one length in an equal
    // grouping), or, for cycles in spans alone, whole bars.
    let converted = |cycle: &Cycle| -> Q {
        tl.unit_frames(cycle.unit).unwrap_or_else(|| tl.span_len(0)) * cycle.amount
    };
    let period_frames = if !any_spans || tl.equal_spans() {
        cycles.iter().map(converted).reduce(lcm_of)
    } else {
        period_spans
            .filter(|period| period.d == 1 && period.n % spans == 0)
            .map(|period| period / qi(spans) * tl.bar())
    };

    let mut fields = String::new();
    if let Some(frames) = period_frames {
        fields.push_str(&format!(
            r#""periodFrames":{},"periodSeconds":{},"#,
            frames.json(),
            (frames / qi(tl.rate)).json()
        ));
    }
    if let Some(period) = period_spans {
        fields.push_str(&format!(r#""periodSpans":{},"#, period.json()));
    }

    let mut points = Vec::new();
    for k in 0..i128::from(count) {
        let time = if let Some(period) = period_spans {
            tl.time_of_span_count(tl.span_count(anchor_time) + qi(k) * period)
        } else {
            anchor_time + qi(k) * period_frames.expect("a period in frames")
        };
        if !on_timeline(tl, time) {
            return None;
        }
        points.push(position_json(tl, time, divisions, frame_rounding));
    }
    Some(format!(
        r#"{{"kind":"coincidence-result","version":"0.4",{fields}"points":[{}],"unavailableSpans":[{}]}}"#,
        points.join(","),
        unavailable_json(tl, divisions, None),
    ))
}

// ---- request texts ------------------------------------------------------------------------------------

fn divisions_member(divisions: &[u64]) -> String {
    if divisions.is_empty() {
        return String::new();
    }
    let list: Vec<String> = divisions.iter().map(ToString::to_string).collect();
    format!(r#","divisions":[{}]"#, list.join(","))
}

fn assign_member(assign: Option<&str>) -> String {
    assign.map_or_else(String::new, |word| format!(r#","assign":"{word}""#))
}

/// The text of a `window` or `count` request.
pub fn window_request(tl: &Tl, operation: &str, query: &WindowQuery) -> String {
    let rounding = if query.frame_rounding && operation == "window" {
        r#","frameRounding":"nearest""#
    } else {
        ""
    };
    format!(
        r#"{{"version":"0.4","operation":"{operation}",{},"window":{{"firstFrame":"{}","endFrameExclusive":"{}"}}{}{}{rounding}}}"#,
        tl.json,
        query.first,
        query.end,
        divisions_member(&query.divisions),
        assign_member(query.assign),
    )
}

fn anchor_member(anchor: Option<&Instant>) -> String {
    anchor.map_or_else(String::new, |anchor| {
        format!(r#","anchor":{}"#, anchor.json())
    })
}

fn rounding_member(frame_rounding: bool) -> &'static str {
    if frame_rounding {
        r#","frameRounding":"nearest""#
    } else {
        ""
    }
}

/// The text of a `phase` request.
pub fn phase_request(
    tl: &Tl,
    cycle: &Cycle,
    scale: i128,
    anchor: Option<&Instant>,
    points: &[Instant],
) -> String {
    let points: Vec<String> = points.iter().map(Instant::json).collect();
    format!(
        r#"{{"version":"0.4","operation":"phase",{},"cycleLength":{}{},"points":[{}]}}"#,
        tl.json,
        cycle.json(scale),
        anchor_member(anchor),
        points.join(",")
    )
}

/// The text of an `unphase` request.
pub fn unphase_request(
    tl: &Tl,
    cycle: &Cycle,
    scale: i128,
    anchor: Option<&Instant>,
    items: &[(i128, Q)],
    divisions: &[u64],
    frame_rounding: bool,
) -> String {
    let items: Vec<String> = items
        .iter()
        .map(|(index, phase)| format!(r#"{{"cycle":"{index}","phase":{}}}"#, phase.json()))
        .collect();
    format!(
        r#"{{"version":"0.4","operation":"unphase",{},"cycleLength":{}{},"items":[{}]{}{}}}"#,
        tl.json,
        cycle.json(scale),
        anchor_member(anchor),
        items.join(","),
        divisions_member(divisions),
        rounding_member(frame_rounding),
    )
}

/// The text of a `coincidence` request; `count` is written only when given.
pub fn coincidence_request(
    tl: &Tl,
    cycles: &[Cycle],
    anchor: Option<&Instant>,
    count: Option<u64>,
    divisions: &[u64],
    frame_rounding: bool,
) -> String {
    let lengths: Vec<String> = cycles.iter().map(|cycle| cycle.json(1)).collect();
    let count = count.map_or_else(String::new, |count| format!(r#","count":{count}"#));
    format!(
        r#"{{"version":"0.4","operation":"coincidence",{},"cycleLengths":[{}]{}{count}{}{}}}"#,
        tl.json,
        lengths.join(","),
        anchor_member(anchor),
        divisions_member(divisions),
        rounding_member(frame_rounding),
    )
}

// ---- the seeded set -----------------------------------------------------------------------------------------

/// SplitMix64: a small, fixed generator, so the same seed always gives the same requests.
pub struct Generator(pub u64);

impl Generator {
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut value = self.0;
        value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        value ^ (value >> 31)
    }

    /// A number in `0..bound`.
    pub fn below(&mut self, bound: u64) -> u64 {
        self.next_u64() % bound
    }

    /// A number in `low..=high`.
    pub fn between(&mut self, low: i128, high: i128) -> i128 {
        low + i128::from(self.below(u64::try_from(high - low + 1).expect("a range")))
    }

    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[usize::try_from(self.below(items.len() as u64)).expect("a small index")]
    }

    pub fn chance(&mut self, one_in: u64) -> bool {
        self.below(one_in) == 0
    }
}

/// One seeded request: its label, its text and the response the model expects.
pub struct SeededCase {
    pub label: String,
    pub request: String,
    pub expected: String,
}

/// The divisions a seeded request may ask for: mostly small, now and then one so fine
/// that it is too short a step in some span (24,000 and 30,000 frames and more).
const SMALL_DIVISIONS: [u64; 12] = [1, 2, 3, 4, 5, 6, 7, 8, 12, 16, 24, 32];
const FINE_DIVISIONS: [u64; 4] = [24_000, 24_001, 30_000, 36_001];

fn seeded_divisions(generator: &mut Generator, allow_fine: bool) -> (Vec<u64>, bool) {
    let count = generator.below(4);
    let mut divisions: Vec<u64> = (0..count)
        .map(|_| *generator.pick(&SMALL_DIVISIONS))
        .collect();
    let fine = allow_fine && generator.chance(4);
    if fine {
        divisions.push(*generator.pick(&FINE_DIVISIONS));
    }
    (divisions, fine)
}

/// A window of whole frames: where it starts, how long, and its assignment.
fn seeded_window(generator: &mut Generator, tl: &Tl, fine: bool) -> WindowQuery {
    let bar = tl.bar();
    // Near the origin, near a bar line, or anywhere in the first 200 bars.
    let anchor_frame = match generator.below(4) {
        0 => 0,
        1 => (bar * qi(generator.between(1, 40))).floor(),
        2 => (bar * qi(generator.between(1, 40))).floor() - generator.between(0, 3000),
        _ => generator.between(0, (bar * qi(200)).floor()),
    };
    let first = anchor_frame.max(0);
    let length = if fine {
        // A dense division: keep the window to a few thousand frames.
        generator.between(0, 3000)
    } else {
        match generator.below(5) {
            0 => 0,
            1 => generator.between(1, 40),
            2 => generator.between(1, 20_000),
            3 => (bar * qi(generator.between(1, 3))).floor() + generator.between(0, 5),
            _ => generator.between(1, (bar * qi(4)).floor()),
        }
    };
    let assign = match generator.below(3) {
        0 => None,
        1 => Some("time"),
        _ => Some("nearest-frame"),
    };
    WindowQuery {
        first,
        end: first + length,
        divisions: Vec::new(),
        assign,
        frame_rounding: generator.chance(3),
    }
}

fn seeded_fraction(generator: &mut Generator) -> Q {
    let denominator = generator.between(1, 12);
    q(generator.between(0, denominator - 1), denominator)
}

fn seeded_coordinate(generator: &mut Generator, tl: &Tl, low_bar: i128, high_bar: i128) -> Instant {
    Instant::Coordinate(
        generator.between(low_bar, high_bar),
        usize::try_from(generator.between(1, i128::try_from(tl.spans()).expect("small")))
            .expect("a span"),
        seeded_fraction(generator),
    )
}

/// An instant in the first `bars` bars, in any of the three forms.
fn seeded_instant(generator: &mut Generator, tl: &Tl, bars: i128) -> Instant {
    match generator.below(3) {
        0 => seeded_coordinate(generator, tl, 1, bars),
        1 => {
            let frame = generator.between(0, (tl.bar() * qi(bars)).floor());
            let denominator = generator.between(1, 9);
            Instant::Frame(frame, q(generator.between(0, denominator - 1), denominator))
        }
        _ => {
            let denominator = generator.between(1, 9);
            let seconds = (tl.bar() * qi(bars) / qi(tl.rate)).floor() + 1;
            Instant::Seconds(q(
                generator.between(0, seconds * denominator - 1),
                denominator,
            ))
        }
    }
}

const UNITS: [&str; 5] = ["frames", "seconds", "whole-notes", "bars", "spans"];
const AMOUNTS: [(i128, i128); 10] = [
    (1, 1),
    (1, 2),
    (1, 3),
    (2, 3),
    (3, 4),
    (3, 1),
    (5, 2),
    (4, 1),
    (7, 1),
    (12, 1),
];

/// A cycle length: a small amount in a unit that makes the cycle neither tiny nor
/// huge against the timeline.
fn seeded_cycle(generator: &mut Generator, spans_allowed: bool) -> Cycle {
    let unit = loop {
        let unit = *generator.pick(&UNITS);
        if spans_allowed || unit != "spans" {
            break unit;
        }
    };
    let (n, d) = *generator.pick(&AMOUNTS);
    let amount = match unit {
        "frames" => q(n * generator.between(500, 40_000), d),
        _ => q(n, d),
    };
    Cycle { amount, unit }
}

/// The seeded 0.4 matrix: 60 `window` and 60 `count` requests (the same queries,
/// both assignments, empty windows, dense divisions and the terminal edge), 40
/// `phase`, 40 `unphase` and 30 `coincidence` requests, each with the response the
/// model expects. The same seed always gives the same set.
pub fn seeded_cases(seed: u64) -> Vec<SeededCase> {
    seeded_cases_over(seed, &TIMELINES, [&TA, &TB, &TF, &TC])
}

/// The seeded 0.5 matrix: the same generator over the four ratio timelines, each
/// request and response naming version 0.5 (the model writes `"version":"0.4"`;
/// that member is the only text that differs between the two contracts here).
pub fn seeded_ratio_cases(seed: u64) -> Vec<SeededCase> {
    let at_0_5 = |text: String| {
        assert!(text.contains(r#""version":"0.4""#));
        text.replace(r#""version":"0.4""#, r#""version":"0.5""#)
    };
    seeded_cases_over(seed, &RATIO_TIMELINES, [&TR1, &TR2, &TR3, &TR4])
        .into_iter()
        .map(|case| SeededCase {
            label: format!("ratio-{}", case.label),
            request: at_0_5(case.request),
            expected: at_0_5(case.expected),
        })
        .collect()
}

fn seeded_cases_over(seed: u64, timelines: &[&Tl], terminal: [&Tl; 4]) -> Vec<SeededCase> {
    let mut generator = Generator(seed);
    let mut cases = Vec::new();

    for number in 1..=60 {
        let tl = *generator.pick(timelines);
        let (divisions, fine) = seeded_divisions(&mut generator, true);
        let mut query = seeded_window(&mut generator, tl, fine);
        query.divisions = divisions;
        let (window, count) = window_and_count_texts(tl, &query);
        for (operation, expected) in [("window", window), ("count", count)] {
            cases.push(SeededCase {
                label: format!("seeded/{operation}/{number} ({})", tl.name),
                request: window_request(tl, operation, &query),
                expected,
            });
        }
    }

    // The terminal edge: the last windows of the timeline, valid up to the endpoint
    // and refused one frame beyond it, under both assignments, on a timeline whose
    // end is a whole number of frames and on ones whose end is not.
    for tl in terminal {
        for assign in ["time", "nearest-frame"] {
            let nearest = assign == "nearest-frame";
            let last = endpoint(tl, nearest);
            for (reach, back) in [(0, 3), (0, 1), (1, 3)] {
                let query = WindowQuery {
                    first: last - back,
                    end: last + reach,
                    divisions: vec![5, 6, 24_000],
                    assign: Some(assign),
                    frame_rounding: false,
                };
                let (window, count) = window_and_count_texts(tl, &query);
                for (operation, expected) in [("window", window), ("count", count)] {
                    cases.push(SeededCase {
                        label: format!(
                            "seeded/terminal/{operation}/{}/{assign}/{}..{}",
                            tl.name, -back, reach
                        ),
                        request: window_request(tl, operation, &query),
                        expected,
                    });
                }
            }
        }
    }

    // Long windows, far from the origin as well: hundreds to thousands of bars with a
    // few small divisions. `count` answers them all; the `window` of one that holds
    // more than 200,000 positions is the refusal for size, decided from the count.
    for number in 1..=12 {
        let tl = *generator.pick(timelines);
        let divisions: Vec<u64> = (0..generator.between(1, 3))
            .map(|_| *generator.pick(&SMALL_DIVISIONS))
            .collect();
        let start_bar = *generator.pick(&[0, 1, 777, 250_000, 900_000]);
        let first = (tl.bar() * qi(start_bar)).floor() + generator.between(0, 5000);
        let bars = generator.between(100, 3000);
        let end = (first + (tl.bar() * qi(bars)).floor() + generator.between(0, 9))
            .min(endpoint(tl, false));
        let query = WindowQuery {
            first,
            end,
            divisions,
            assign: *generator.pick(&[None, Some("time"), Some("nearest-frame")]),
            frame_rounding: false,
        };
        let (window, count) = window_and_count_texts_capped(tl, &query, 4_000);
        // A window of more than a few thousand positions is not held as text: its
        // `count` is asked, and the `window` only when it is small or refused.
        for (operation, expected) in [("window", window), ("count", Some(count))] {
            let Some(expected) = expected else { continue };
            cases.push(SeededCase {
                label: format!("seeded/long/{operation}/{number} ({})", tl.name),
                request: window_request(tl, operation, &query),
                expected,
            });
        }
    }

    for number in 1..=40 {
        let tl = *generator.pick(timelines);
        let cycle = seeded_cycle(&mut generator, true);
        let anchor = seeded_instant(&mut generator, tl, 6);
        let with_anchor = generator.chance(3);
        let count = generator.between(1, 6);
        let points: Vec<Instant> = (0..count)
            .map(|_| seeded_instant(&mut generator, tl, 40))
            .collect();
        let scale = generator.between(1, 3);
        let anchor_used = if with_anchor {
            anchor
        } else {
            Instant::Coordinate(1, 1, Q::zero())
        };
        cases.push(SeededCase {
            label: format!(
                "seeded/phase/{number} ({}, {} {})",
                tl.name, cycle.amount.n, cycle.unit
            ),
            request: phase_request(tl, &cycle, scale, with_anchor.then_some(&anchor), &points),
            expected: phase_text(tl, &cycle, &anchor_used, &points),
        });
    }

    for number in 1..=40 {
        let tl = *generator.pick(timelines);
        let cycle = seeded_cycle(&mut generator, true);
        // An anchor deep enough that a few cycles back stay on the timeline, and items
        // that do (a cycle that is a long stretch is kept to a few bars).
        let anchor = Instant::Coordinate(
            generator.between(30, 90),
            1 + usize::try_from(
                generator.between(0, i128::try_from(tl.spans() - 1).expect("small")),
            )
            .expect("a span"),
            seeded_fraction(&mut generator),
        );
        let (divisions, _) = seeded_divisions(&mut generator, true);
        let frame_rounding = generator.chance(3);
        let mut items = Vec::new();
        for _ in 0..generator.between(1, 5) {
            let index = generator.between(-3, 6);
            let denominator = generator.between(1, 11);
            let phase = q(generator.between(0, denominator - 1), denominator);
            let candidate = [(index, phase)];
            if unphase_text(tl, &cycle, &anchor, &candidate, &[], false).is_some() {
                items.push((index, phase));
            }
        }
        let scale = generator.between(1, 3);
        let expected = unphase_text(tl, &cycle, &anchor, &items, &divisions, frame_rounding)
            .expect("every item is on the timeline");
        cases.push(SeededCase {
            label: format!(
                "seeded/unphase/{number} ({}, {} {})",
                tl.name, cycle.amount.n, cycle.unit
            ),
            request: unphase_request(
                tl,
                &cycle,
                scale,
                Some(&anchor),
                &items,
                &divisions,
                frame_rounding,
            ),
            expected,
        });
    }

    for number in 1..=30 {
        let tl = *generator.pick(timelines);
        let lengths = generator.between(1, 4);
        let mut cycles: Vec<Cycle> = Vec::new();
        for _ in 0..lengths {
            cycles.push(seeded_cycle(&mut generator, true));
        }
        if !can_combine(tl, &cycles) {
            // Not an equal grouping: keep every cycle in one kind of unit.
            let all_spans = cycles[0].is_spans();
            for cycle in &mut cycles {
                if cycle.is_spans() != all_spans {
                    *cycle = if all_spans {
                        Cycle {
                            amount: qi(generator.between(1, 7)),
                            unit: "spans",
                        }
                    } else {
                        Cycle {
                            amount: cycle.amount,
                            unit: "bars",
                        }
                    };
                }
            }
        }
        assert!(can_combine(tl, &cycles));
        let anchor = seeded_coordinate(&mut generator, tl, 1, 8);
        let with_anchor = generator.chance(2);
        let count = match generator.below(4) {
            0 => Some(0),
            1 => None,
            _ => Some(u64::try_from(generator.between(1, 5)).expect("a count")),
        };
        let (divisions, _) = seeded_divisions(&mut generator, true);
        let frame_rounding = generator.chance(3);
        let anchor_used = if with_anchor {
            anchor
        } else {
            Instant::Coordinate(1, 1, Q::zero())
        };
        // A period beyond the timeline would be refused: such a request is not asked.
        let Some(expected) = coincidence_text(
            tl,
            &cycles,
            &anchor_used,
            count.unwrap_or(3),
            &divisions,
            frame_rounding,
        ) else {
            continue;
        };
        cases.push(SeededCase {
            label: format!(
                "seeded/coincidence/{number} ({}, {} cycles)",
                tl.name,
                cycles.len()
            ),
            request: coincidence_request(
                tl,
                &cycles,
                with_anchor.then_some(&anchor),
                count,
                &divisions,
                frame_rounding,
            ),
            expected,
        });
    }
    cases
}
