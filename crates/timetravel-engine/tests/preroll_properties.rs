//! Seeded properties of contract 0.6 (pre-roll and signed positions), checked on the library with
//! quantities the engine and the checks share nothing with: the inverse of `resolve` and `locate` before
//! the origin, the translation property of the nearest frame, the additivity of `count` across
//! zero, the agreement of `window` with `count`, and the round trip of `offset`.
//!
//! The generator is SplitMix64 with a fixed seed, so every run sees the same requests.

use timetravel_contract::{Answer, ContractError};
use timetravel_engine::api::answer_any_encoded;

const SEED: u64 = 0x0006_2026_1208_0001;
const CASES: usize = 120;

/// A timeline: tempo text, note, meter numerator and denominator, grouping, rate.
type Shape = (&'static str, &'static str, u32, u32, &'static [u32], u32);

const TIMELINES: [Shape; 4] = [
    ("120", "quarter", 4, 4, &[1, 1, 1, 1], 48000),
    ("128", "quarter", 7, 8, &[2, 2, 3], 44100),
    ("400/3", "quarter", 4, 4, &[1, 1, 1, 1], 48000),
    ("40", "quarter", 4, 4, &[1, 1, 1, 1], 1000),
];

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A value in `low..=high`.
    fn between(&mut self, low: i64, high: i64) -> i64 {
        let span = u64::try_from(high - low + 1).expect("a range");
        low + i64::try_from(self.next() % span).expect("a small value")
    }
}

fn timeline(index: usize) -> String {
    let (tempo, note, numerator, denominator, grouping, rate) = TIMELINES[index];
    let grouping: Vec<String> = grouping.iter().map(ToString::to_string).collect();
    format!(
        r#""tempo":{{"value":"{tempo}","note":"{note}"}},"meter":{{"numerator":{numerator},"denominator":{denominator}}},"beatGrouping":[{}],"sampleRate":{rate}"#,
        grouping.join(",")
    )
}

fn spans_of(index: usize) -> i64 {
    i64::try_from(TIMELINES[index].4.len()).expect("a few spans")
}

fn run(operation: &str, index: usize, members: &str) -> Result<Answer, ContractError> {
    let request = format!(
        r#"{{"version":"0.6","operation":"{operation}",{},{members}}}"#,
        timeline(index)
    );
    answer_any_encoded(request.as_bytes())
}

fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a.abs()
}

/// A reduced fraction below 1: `numerator/denominator` with the numerator below the denominator.
fn fraction(rng: &mut Rng) -> (i64, i64) {
    let denominator = rng.between(1, 9);
    let numerator = rng.between(0, denominator - 1);
    let divisor = gcd(numerator, denominator);
    (numerator / divisor, denominator / divisor)
}

#[test]
fn property_locate_is_the_inverse_of_resolve_before_and_after_the_origin() {
    let mut rng = Rng(SEED);
    for case in 0..CASES {
        let index = usize::try_from(rng.between(0, 3)).expect("an index");
        let bar = rng.between(-999, 12);
        let span = rng.between(1, spans_of(index));
        let (numerator, denominator) = fraction(&mut rng);
        let resolved = run(
            "resolve",
            index,
            &format!(
                r#""points":[{{"bar":{bar},"span":{span},"fraction":{{"numerator":"{numerator}","denominator":"{denominator}"}}}}]"#
            ),
        );
        let Ok(Answer::Resolve(resolved)) = resolved else {
            panic!("case {case}: resolve refused for bar {bar}");
        };
        let time = &resolved.points[0].time;
        let located = run(
            "locate",
            index,
            &format!(
                r#""times":[{{"frame":"{}","remainder":{{"numerator":"{}","denominator":"{}"}}}}]"#,
                time.frame, time.remainder.numerator, time.remainder.denominator
            ),
        );
        let Ok(Answer::Locate(located)) = located else {
            panic!("case {case}: locate refused for bar {bar}");
        };
        let coordinate = &located.located[0].point.coordinate;
        assert_eq!(
            (
                coordinate.bar,
                i64::try_from(coordinate.span).expect("a span"),
                coordinate.fraction.numerator.as_str(),
                coordinate.fraction.denominator.as_str()
            ),
            (
                bar,
                span,
                numerator.to_string().as_str(),
                denominator.to_string().as_str()
            ),
            "case {case}: timeline {index}, bar {bar} span {span} {numerator}/{denominator}"
        );
    }
}

#[test]
fn property_the_nearest_frame_translates_by_whole_frames_on_both_sides_of_zero() {
    let mut rng = Rng(SEED ^ 1);
    let nearest = |frame: i64, remainder: (i64, i64)| -> i64 {
        let answered = run(
            "reexpress",
            0,
            &format!(
                r#""points":[{{"frame":"{frame}","remainder":{{"numerator":"{}","denominator":"{}"}}}}],"sampleRates":[48000],"frameRounding":"nearest""#,
                remainder.0, remainder.1
            ),
        );
        let Ok(Answer::Reexpress(answered)) = answered else {
            panic!("reexpress refused for frame {frame}");
        };
        answered.points[0].at_rates[0]
            .nearest_frame
            .as_ref()
            .expect("a nearest frame")
            .parse()
            .expect("a whole frame")
    };
    for case in 0..CASES {
        let frame = rng.between(-5000, 5000);
        let remainder = fraction(&mut rng);
        let shift = rng.between(-4000, 4000);
        let base = nearest(frame, remainder);
        // The rule: floor(t + 1/2), an exact half to the later frame.
        let expected = if remainder.0 * 2 >= remainder.1 {
            frame + 1
        } else {
            frame
        };
        assert_eq!(base, expected, "case {case}: {frame} + {remainder:?}");
        assert_eq!(
            nearest(frame + shift, remainder),
            base + shift,
            "case {case}: translation by {shift}"
        );
    }
}

fn divisions_text(rng: &mut Rng) -> String {
    let mut divisions: Vec<i64> = Vec::new();
    for _ in 0..rng.between(1, 3) {
        divisions.push(rng.between(1, 7));
    }
    divisions.sort_unstable();
    divisions.dedup();
    format!(
        "[{}]",
        divisions
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(",")
    )
}

fn count_of(index: usize, first: i64, end: i64, divisions: &str, assign: &str) -> u128 {
    let answered = run(
        "count",
        index,
        &format!(
            r#""window":{{"firstFrame":"{first}","endFrameExclusive":"{end}"}},"divisions":{divisions},"assign":"{assign}""#
        ),
    );
    let Ok(Answer::Count(answered)) = answered else {
        panic!("count refused for [{first}, {end}) {divisions} {assign}");
    };
    answered.count.parse().expect("a count")
}

#[test]
fn property_count_is_additive_across_zero_and_window_lists_exactly_the_counted_ticks() {
    let mut rng = Rng(SEED ^ 2);
    for case in 0..CASES {
        let index = usize::try_from(rng.between(0, 3)).expect("an index");
        let divisions = divisions_text(&mut rng);
        let assign = if rng.between(0, 1) == 0 {
            "time"
        } else {
            "nearest-frame"
        };
        // Frames within a few thousand of the origin, on both sides, in order.
        let mut cuts = [
            rng.between(-6000, 6000),
            rng.between(-6000, 6000),
            rng.between(-6000, 6000),
        ];
        cuts.sort_unstable();
        let [first, middle, end] = cuts;
        let whole = count_of(index, first, end, &divisions, assign);
        let left = count_of(index, first, middle, &divisions, assign);
        let right = count_of(index, middle, end, &divisions, assign);
        assert_eq!(
            whole,
            left + right,
            "case {case}: [{first}, {middle}) + [{middle}, {end}) at {assign}, divisions {divisions}"
        );
        // `window` lists exactly the ticks `count` counts, in ascending time, each inside the window.
        let listed = run(
            "window",
            index,
            &format!(
                r#""window":{{"firstFrame":"{first}","endFrameExclusive":"{end}"}},"divisions":{divisions},"assign":"{assign}""#
            ),
        );
        let Ok(Answer::Window(listed)) = listed else {
            panic!("case {case}: window refused");
        };
        assert_eq!(
            u128::try_from(listed.positions.len()).expect("a length"),
            whole,
            "case {case}: the positions of the window are the ticks counted"
        );
        let mut previous: Option<(i64, i64)> = None;
        for position in &listed.positions {
            let frame: i64 = position.time.frame.parse().expect("a frame");
            let nearest: i64 = position
                .nearest_frame
                .as_ref()
                .map_or(frame, |value| value.parse().expect("a frame"));
            let inside = if assign == "time" { frame } else { nearest };
            assert!(
                (first..end).contains(&inside),
                "case {case}: the tick at {frame} ({nearest}) is outside [{first}, {end}) by {assign}"
            );
            let key = (position.coordinate.bar, frame);
            if let Some(before) = previous {
                assert!(before <= key, "case {case}: positions out of order");
            }
            previous = Some(key);
        }
    }
}

#[test]
fn property_offset_by_a_whole_number_of_bars_and_back_returns_to_the_start() {
    let mut rng = Rng(SEED ^ 3);
    for case in 0..CASES {
        let index = usize::try_from(rng.between(0, 3)).expect("an index");
        let bar = rng.between(-500, 500);
        let span = rng.between(1, spans_of(index));
        let (numerator, denominator) = fraction(&mut rng);
        let shift = rng.between(-400, 400);
        let from = format!(
            r#"{{"bar":{bar},"span":{span},"fraction":{{"numerator":"{numerator}","denominator":"{denominator}"}}}}"#
        );
        let moved = run(
            "offset",
            index,
            &format!(
                r#""items":[{{"from":{from},"by":{{"amount":{{"numerator":"{shift}","denominator":"1"}},"unit":"bars"}}}}]"#
            ),
        );
        let Ok(Answer::Offset(moved)) = moved else {
            panic!("case {case}: offset refused from bar {bar} by {shift}");
        };
        let target = &moved.points[0].coordinate;
        assert_eq!(
            target.bar,
            bar + shift,
            "case {case}: the bar moves by {shift}"
        );
        assert_eq!(
            (target.span, &target.fraction),
            (
                u64::try_from(span).expect("a span"),
                &timetravel_contract::Fraction {
                    numerator: numerator.to_string(),
                    denominator: denominator.to_string()
                }
            ),
            "case {case}: the place in the bar is kept"
        );
        let back = run(
            "offset",
            index,
            &format!(
                r#""items":[{{"from":{{"bar":{},"span":{span},"fraction":{{"numerator":"{numerator}","denominator":"{denominator}"}}}},"by":{{"amount":{{"numerator":"{}","denominator":"1"}},"unit":"bars"}}}}]"#,
                bar + shift,
                -shift
            ),
        );
        let Ok(Answer::Offset(back)) = back else {
            panic!("case {case}: the way back was refused");
        };
        assert_eq!(
            back.points[0].coordinate.bar, bar,
            "case {case}: back to the start"
        );
        let start = run("resolve", index, &format!(r#""points":[{from}]"#));
        let Ok(Answer::Resolve(start)) = start else {
            panic!("case {case}: resolve refused");
        };
        assert_eq!(
            back.points[0].time, start.points[0].time,
            "case {case}: the exact time is the start's"
        );
    }
}
