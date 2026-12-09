//! The internal timeline map (contract 0.7, plan Steps 3 and 4): a list of
//! segments, each a `Timeline`, laid end to end from a start bar, with the
//! lookups the five readers need. Written before the behaviour (the red state):
//! `TimelineMap` does not exist yet, so this file does not compile on the 0.6
//! tree, and the compile error is the evidence.
//!
//! The API under test (in `timetravel_engine::timeline`; bars count from 1 and
//! spans from 0, as `BarLayout` does):
//!
//! ```text
//! TimelineMap::single(Timeline) -> TimelineMap
//! TimelineMap::with_changes(Timeline, Vec<(i64, Timeline)>) -> Result<TimelineMap, ExactError>
//!     // start bars strictly ascending and each at least 2, else an error
//! segment_count() -> usize
//! bar_start(i64) -> Result<Num, ExactError>
//! bar_length(i64) -> Result<Num, ExactError>
//! spans_in_bar(i64) -> usize
//! time_of(i64, usize, &Num) -> Result<Num, ExactError>
//! locate(&Num) -> Result<Location, ExactError>
//! measure(OffsetUnit, &Num) -> Result<Num, ExactError>
//! time_at(OffsetUnit, &Num) -> Result<Num, ExactError>
//! ```
//!
//! The expected values of the two- and three-segment maps are the proposal's
//! (section 2) and an independent exact model written in Python for this file.

use timetravel_engine::exact::{ExactError, ExactFraction, Num};
use timetravel_engine::timeline::{CountedNote, Timeline, TimelineMap};
use timetravel_engine::timing::OffsetUnit;

const UNITS: [OffsetUnit; 5] = [
    OffsetUnit::Frames,
    OffsetUnit::Seconds,
    OffsetUnit::WholeNotes,
    OffsetUnit::Bars,
    OffsetUnit::Spans,
];

fn num(numerator: i128, denominator: i128) -> Num {
    Num::from_fraction(ExactFraction::new(numerator, denominator).expect("a valid fraction"))
}

fn int(value: i128) -> Num {
    Num::from_integer(value)
}

fn frac(numerator: i128, denominator: i128) -> ExactFraction {
    ExactFraction::new(numerator, denominator).expect("a valid fraction")
}

/// 140 quarter-note BPM, 4/4 grouped 2+2, 48 kHz: a bar is 576,000/7 frames.
fn segment_1() -> Timeline {
    Timeline::new(
        frac(140, 1),
        CountedNote::Quarter,
        false,
        4,
        4,
        &[2, 2],
        48_000,
    )
    .unwrap()
}

/// 90 quarter-note BPM, 7/8 grouped 3+2+2, 48 kHz: a bar is 112,000 frames.
fn segment_2() -> Timeline {
    Timeline::new(
        frac(90, 1),
        CountedNote::Quarter,
        false,
        7,
        8,
        &[3, 2, 2],
        48_000,
    )
    .unwrap()
}

/// 120 quarter-note BPM, 4/4 as four beats, 48 kHz: a bar is 96,000 frames.
fn segment_3() -> Timeline {
    Timeline::new(
        frac(120, 1),
        CountedNote::Quarter,
        false,
        4,
        4,
        &[1, 1, 1, 1],
        48_000,
    )
    .unwrap()
}

fn two_segments() -> TimelineMap {
    TimelineMap::with_changes(segment_1(), vec![(3, segment_2())]).unwrap()
}

fn three_segments() -> TimelineMap {
    TimelineMap::with_changes(segment_1(), vec![(3, segment_2()), (6, segment_3())]).unwrap()
}

/// The join: the start of bar 3, 1,152,000/7 frames.
fn join() -> Num {
    num(1_152_000, 7)
}

struct SplitMix64(u64);

impl SplitMix64 {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, bound: u64) -> u64 {
        self.next() % bound
    }
}

/// A random valid timeline: tempo `n/d` for a small `d`, any counted note, dotted
/// or not, a meter of 1 to 32 notes of a power-of-two denominator grouped at random,
/// and a sample rate from a short list.
fn random_timeline(rng: &mut SplitMix64) -> Timeline {
    let notes = [
        CountedNote::Whole,
        CountedNote::Half,
        CountedNote::Quarter,
        CountedNote::Eighth,
        CountedNote::Sixteenth,
        CountedNote::ThirtySecond,
    ];
    let tempo_denominator = [1_i128, 3, 7][rng.below(3) as usize];
    let tempo = frac(1 + i128::from(rng.below(999)), tempo_denominator);
    let note = notes[rng.below(6) as usize];
    let dotted = rng.below(2) == 1;
    let meter_denominator = [1_u32, 2, 4, 8, 16, 32][rng.below(6) as usize];
    let numerator = 1 + rng.below(32) as u32;
    let mut grouping = Vec::new();
    let mut left = numerator;
    while left > 0 {
        let part = 1 + rng.below(u64::from(left)) as u32;
        grouping.push(part);
        left -= part;
    }
    let rate = [1_u64, 44_100, 48_000, 96_000, 1_000_000][rng.below(5) as usize];
    Timeline::new(
        tempo,
        note,
        dotted,
        numerator,
        meter_denominator,
        &grouping,
        rate,
    )
    .unwrap()
}

fn random_fraction(rng: &mut SplitMix64) -> Num {
    let denominator = 1 + rng.below(1_000) as i128;
    let numerator = rng.below(denominator as u64) as i128;
    num(numerator, denominator)
}

fn random_bar(rng: &mut SplitMix64) -> i64 {
    match rng.below(4) {
        0 => -999 + rng.below(1_000) as i64,
        1 => 1 + rng.below(20) as i64,
        2 => 1_000_000 + rng.below(10_001) as i64,
        _ => 1 + rng.below(1_010_000) as i64,
    }
}

// ---------------------------------------------------------------------------
// A one-segment map is today's timeline
// ---------------------------------------------------------------------------

#[test]
fn single_a_one_segment_map_answers_like_the_layout_of_its_timeline() {
    let mut rng = SplitMix64(0x7157_0707);
    for _ in 0..120 {
        let timeline = random_timeline(&mut rng);
        let layout = timeline.layout().unwrap();
        let map = TimelineMap::single(timeline.clone());
        assert_eq!(map.segment_count(), 1);
        let zero = int(0);
        for _ in 0..12 {
            let bar = random_bar(&mut rng);
            assert_eq!(
                map.bar_start(bar).unwrap(),
                layout.time_of(bar, 0, &zero).unwrap(),
                "bar_start({bar})"
            );
            assert_eq!(map.bar_length(bar).unwrap(), *layout.bar_length());
            assert_eq!(map.spans_in_bar(bar), layout.span_count());
            for span in 0..layout.span_count() {
                let fraction = random_fraction(&mut rng);
                let time = map.time_of(bar, span, &fraction).unwrap();
                assert_eq!(
                    time,
                    layout.time_of(bar, span, &fraction).unwrap(),
                    "time_of({bar}, {span})"
                );
                assert_eq!(
                    map.locate(&time).unwrap(),
                    layout.locate(&time).unwrap(),
                    "locate at ({bar}, {span})"
                );
            }
            let beyond = layout.span_count();
            assert_eq!(
                map.time_of(bar, beyond, &zero),
                Err(ExactError::DivisionByZero)
            );
        }
    }
}

#[test]
fn single_the_measures_of_a_one_segment_map_are_the_unit_lengths_of_its_timeline() {
    let mut rng = SplitMix64(0x1EA5_0007);
    for _ in 0..80 {
        let timeline = random_timeline(&mut rng);
        let layout = timeline.layout().unwrap();
        let map = TimelineMap::single(timeline.clone());
        let rate = int(i128::from(timeline.sample_rate()));
        let whole = Num::from_fraction(timeline.whole_note_length_frames());
        let bar = layout.bar_length().clone();
        for _ in 0..8 {
            let time = map
                .time_of(random_bar(&mut rng), 0, &random_fraction(&mut rng))
                .unwrap();
            let location = layout.locate(&time).unwrap();
            let expected = |unit: OffsetUnit| -> Num {
                match unit {
                    OffsetUnit::Frames => time.clone(),
                    OffsetUnit::Seconds => time.divided_by(&rate).unwrap(),
                    OffsetUnit::WholeNotes => time.divided_by(&whole).unwrap(),
                    OffsetUnit::Bars => time.divided_by(&bar).unwrap(),
                    OffsetUnit::Spans => layout
                        .span_count_of(location.bar(), location.span(), location.fraction())
                        .unwrap(),
                }
            };
            for unit in UNITS {
                let measure = map.measure(unit, &time).unwrap();
                assert_eq!(measure, expected(unit), "measure {unit:?}");
                assert_eq!(
                    map.time_at(unit, &measure).unwrap(),
                    time,
                    "time_at {unit:?}"
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The proposal's two-segment map
// ---------------------------------------------------------------------------

#[test]
fn join_the_bar_starts_are_the_exact_sums_of_the_bars_before_them() {
    let map = two_segments();
    assert_eq!(map.segment_count(), 2);
    for (bar, expected) in [
        (-999, num(-1_000 * 576_000, 7)),
        (0, num(-576_000, 7)),
        (1, int(0)),
        (2, num(576_000, 7)),
        (3, num(1_152_000, 7)),
        (4, num(1_936_000, 7)),
        (5, num(2_720_000, 7)),
        (6, num(3_504_000, 7)),
        (100_000, num(78_398_800_000, 7)),
        (1_010_001, num(791_839_584_000, 7)),
    ] {
        assert_eq!(map.bar_start(bar).unwrap(), expected, "bar_start({bar})");
    }
}

#[test]
fn join_each_bar_takes_its_length_and_span_count_from_its_segment() {
    let map = two_segments();
    for bar in [-999, 0, 1, 2] {
        assert_eq!(map.bar_length(bar).unwrap(), num(576_000, 7), "bar {bar}");
        assert_eq!(map.spans_in_bar(bar), 2, "bar {bar}");
    }
    for bar in [3, 4, 5, 1_010_000] {
        assert_eq!(map.bar_length(bar).unwrap(), int(112_000), "bar {bar}");
        assert_eq!(map.spans_in_bar(bar), 3, "bar {bar}");
    }
}

#[test]
fn join_time_of_uses_the_spans_of_the_bars_segment() {
    let map = two_segments();
    // Bar 3, span 2 (index 1), half way: 1,152,000/7 + 48,000 + 16,000.
    assert_eq!(map.time_of(3, 1, &num(1, 2)).unwrap(), num(1_600_000, 7));
    // The end of bar 2 is the start of bar 3.
    assert_eq!(map.time_of(2, 1, &int(1)).unwrap(), join());
    assert_eq!(map.time_of(3, 2, &int(0)).unwrap(), num(1_712_000, 7));
    // Bar 2 has two spans, bar 3 three.
    assert_eq!(map.time_of(2, 2, &int(0)), Err(ExactError::DivisionByZero));
    assert_eq!(map.time_of(3, 3, &int(0)), Err(ExactError::DivisionByZero));
}

#[test]
fn join_locate_is_exact_on_both_sides_of_the_join() {
    let map = two_segments();
    // Frame 164,571 is 4/7 of a frame before the join: bar 2, span 2.
    let before = map.locate(&int(164_571)).unwrap();
    assert_eq!((before.bar(), before.span()), (2, 1));
    assert_eq!(*before.fraction(), num(95_999, 96_000));
    // Frame 164,572 is 4/7 of a frame after it: bar 3, span 1.
    let after = map.locate(&int(164_572)).unwrap();
    assert_eq!((after.bar(), after.span()), (3, 0));
    assert_eq!(*after.fraction(), num(1, 84_000));
    // The join itself belongs to the later bar.
    let at = map.locate(&join()).unwrap();
    assert_eq!((at.bar(), at.span()), (3, 0));
    assert_eq!(*at.fraction(), int(0));
    // One seventh of a frame before it is the last 1/288,000 of bar 2's last span.
    let just_before = map.locate(&num(1_151_999, 7)).unwrap();
    assert_eq!((just_before.bar(), just_before.span()), (2, 1));
    assert_eq!(*just_before.fraction(), num(287_999, 288_000));
}

#[test]
fn join_locate_finds_pre_roll_bars_and_later_bars_of_the_second_segment() {
    let map = two_segments();
    let bar_0 = map.locate(&num(-576_000, 7)).unwrap();
    assert_eq!((bar_0.bar(), bar_0.span()), (0, 0));
    assert_eq!(*bar_0.fraction(), int(0));
    let before_0 = map.locate(&num(-576_001, 7)).unwrap();
    assert_eq!((before_0.bar(), before_0.span()), (-1, 1));
    assert_eq!(*before_0.fraction(), num(287_999, 288_000));
    let bar_5 = map.locate(&num(2_720_000, 7)).unwrap();
    assert_eq!((bar_5.bar(), bar_5.span()), (5, 0));
    assert_eq!(*bar_5.fraction(), int(0));
    // 48,001 frames into bar 3: the second span (index 1), 1/32,000 of the way.
    let inside = map.locate(&join().plus(&int(48_001)).unwrap()).unwrap();
    assert_eq!((inside.bar(), inside.span()), (3, 1));
    assert_eq!(*inside.fraction(), num(1, 32_000));
}

#[test]
fn join_locate_and_time_of_are_inverse_over_the_map() {
    let map = two_segments();
    for bar in [-999_i64, -1, 0, 1, 2, 3, 4, 5, 77, 1_010_000] {
        for span in 0..map.spans_in_bar(bar) {
            for fraction in [int(0), num(1, 3), num(2, 5), num(99, 100)] {
                let time = map.time_of(bar, span, &fraction).unwrap();
                let back = map.locate(&time).unwrap();
                assert_eq!((back.bar(), back.span()), (bar, span), "({bar}, {span})");
                assert_eq!(*back.fraction(), fraction, "({bar}, {span})");
            }
        }
    }
}

#[test]
fn join_three_segments_add_their_bars_in_order() {
    let map = three_segments();
    assert_eq!(map.segment_count(), 3);
    for (bar, expected) in [
        (5, num(2_720_000, 7)),
        (6, num(3_504_000, 7)),
        (7, num(4_176_000, 7)),
        (8, num(4_848_000, 7)),
    ] {
        assert_eq!(map.bar_start(bar).unwrap(), expected, "bar_start({bar})");
    }
    assert_eq!(map.bar_length(6).unwrap(), int(96_000));
    assert_eq!(map.spans_in_bar(6), 4);
    assert_eq!(map.spans_in_bar(5), 3);
    let last = map.locate(&num(3_503_999, 7)).unwrap();
    assert_eq!((last.bar(), last.span()), (5, 2));
    assert_eq!(*last.fraction(), num(223_999, 224_000));
    let first = map.locate(&num(4_176_000, 7)).unwrap();
    assert_eq!((first.bar(), first.span()), (7, 0));
}

#[test]
fn join_changes_must_start_at_ascending_bars_of_at_least_2() {
    assert!(TimelineMap::with_changes(segment_1(), vec![(2, segment_2())]).is_ok());
    assert_eq!(
        TimelineMap::with_changes(segment_1(), vec![])
            .unwrap()
            .segment_count(),
        1
    );
    for starts in [
        vec![1],
        vec![0],
        vec![-3],
        vec![3, 3],
        vec![5, 3],
        vec![2, 9, 9],
    ] {
        let changes: Vec<(i64, Timeline)> = starts.iter().map(|bar| (*bar, segment_2())).collect();
        assert!(
            TimelineMap::with_changes(segment_1(), changes).is_err(),
            "{starts:?}"
        );
    }
}

// ---------------------------------------------------------------------------
// Measures (proposal 3.4)
// ---------------------------------------------------------------------------

#[test]
fn measure_of_the_join_in_every_unit() {
    let map = two_segments();
    for (unit, expected) in [
        (OffsetUnit::Frames, num(1_152_000, 7)),
        (OffsetUnit::Seconds, num(24, 7)),
        (OffsetUnit::WholeNotes, int(2)),
        (OffsetUnit::Bars, int(2)),
        (OffsetUnit::Spans, int(4)),
    ] {
        assert_eq!(map.measure(unit, &join()).unwrap(), expected, "{unit:?}");
    }
}

#[test]
fn measure_values_across_the_join_match_the_proposal() {
    let map = two_segments();
    // Bar 3, span 1, 7/12: a quarter of a bar into bar 3 (bar space 2 1/4).
    let quarter_bar = num(1_348_000, 7);
    assert_eq!(
        map.measure(OffsetUnit::Bars, &quarter_bar).unwrap(),
        num(9, 4)
    );
    assert_eq!(
        map.time_at(OffsetUnit::Bars, &num(9, 4)).unwrap(),
        quarter_bar
    );
    // Bar 3, span 2, 1/2: span count 5.5 (bar 3 starts at count 4, three spans a bar
    // before the next), from bar 2 span 2 half way at count 3.5.
    let in_bar_3 = num(1_600_000, 7);
    assert_eq!(
        map.measure(OffsetUnit::Spans, &in_bar_3).unwrap(),
        num(11, 2)
    );
    assert_eq!(
        map.measure(OffsetUnit::Spans, &int(144_000)).unwrap(),
        num(7, 2)
    );
    assert_eq!(
        map.time_at(OffsetUnit::Spans, &num(11, 2)).unwrap(),
        in_bar_3
    );
    // Whole notes: 7/4 at frame 144,000 (segment 1), and 1 more lands at 1,824,000/7.
    assert_eq!(
        map.measure(OffsetUnit::WholeNotes, &int(144_000)).unwrap(),
        num(7, 4)
    );
    assert_eq!(
        map.time_at(OffsetUnit::WholeNotes, &num(11, 4)).unwrap(),
        num(1_824_000, 7)
    );
    // Seconds are elapsed time.
    assert_eq!(
        map.time_at(OffsetUnit::Seconds, &int(1)).unwrap(),
        int(48_000)
    );
}

#[test]
fn measure_and_time_at_round_trip_exactly_across_the_join() {
    let map = two_segments();
    let times = [
        num(-1_152_000, 7),
        int(-1),
        int(0),
        num(1, 3),
        num(576_000, 7),
        int(100_000),
        num(1_151_999, 7),
        join(),
        num(1_152_001, 7),
        int(164_572),
        int(192_000),
        num(1_936_000, 7),
        int(5_000_000),
        map.bar_start(100_000).unwrap(),
    ];
    for unit in UNITS {
        for time in &times {
            let measure = map.measure(unit, time).unwrap();
            assert_eq!(
                &map.time_at(unit, &measure).unwrap(),
                time,
                "{unit:?} at {time}"
            );
        }
        let measures = [
            num(-5, 2),
            int(0),
            num(1, 3),
            num(3, 2),
            int(2),
            num(7, 3),
            int(4),
            num(9, 2),
            int(11),
            num(1_000_007, 10),
        ];
        for measure in &measures {
            let time = map.time_at(unit, measure).unwrap();
            assert_eq!(
                &map.measure(unit, &time).unwrap(),
                measure,
                "{unit:?} at {measure}"
            );
        }
    }
}

#[test]
fn measure_is_strictly_increasing_in_time() {
    let map = two_segments();
    let times = [
        num(-1_152_000, 7),
        int(-1),
        int(0),
        num(1, 3),
        num(576_000, 7),
        num(1_151_999, 7),
        join(),
        num(1_152_001, 7),
        int(192_000),
        num(1_936_000, 7),
        int(5_000_000),
    ];
    for unit in UNITS {
        let measures: Vec<Num> = times
            .iter()
            .map(|t| map.measure(unit, t).unwrap())
            .collect();
        for pair in measures.windows(2) {
            assert!(
                pair[0].compare(&pair[1]) == std::cmp::Ordering::Less,
                "{unit:?}: {} then {}",
                pair[0],
                pair[1]
            );
        }
    }
}

#[test]
fn measure_is_continuous_at_the_join_and_changes_slope_there() {
    // For a step of 1/1000 of a frame on each side, the measure rises by the step
    // divided by the unit's length on that side: no jump, no gap and no overlap.
    let map = two_segments();
    let step = num(1, 1_000);
    let left = join().minus(&step).unwrap();
    let right = join().plus(&step).unwrap();
    // The unit's length in frames just before and just after the join. A span is
    // 288,000/7 frames before it and 48,000 (the first span of bar 3) after it.
    let lengths = [
        (OffsetUnit::Frames, int(1), int(1)),
        (OffsetUnit::Seconds, int(48_000), int(48_000)),
        (OffsetUnit::WholeNotes, num(576_000, 7), int(128_000)),
        (OffsetUnit::Bars, num(576_000, 7), int(112_000)),
        (OffsetUnit::Spans, num(288_000, 7), int(48_000)),
    ];
    for (unit, before, after) in lengths {
        let at = map.measure(unit, &join()).unwrap();
        assert_eq!(
            at.minus(&map.measure(unit, &left).unwrap()).unwrap(),
            step.divided_by(&before).unwrap(),
            "{unit:?} before"
        );
        assert_eq!(
            map.measure(unit, &right).unwrap().minus(&at).unwrap(),
            step.divided_by(&after).unwrap(),
            "{unit:?} after"
        );
    }
}
