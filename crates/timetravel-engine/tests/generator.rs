//! Tests for the grid generator (BR1.6, BR4.1 to BR4.12, BR2.4; scenarios S6 to
//! S13 and S19). The U1 tests at the top are kept; the U2 tests follow them.
//! Written before the behaviour.

use std::collections::BTreeSet;

use timetravel_contract::limits;
use timetravel_engine::exact::{ExactFraction, FramePosition};
use timetravel_engine::generator::{
    Division, FrameRounding, Grid, GridError, GridPosition, check_divisions, generate, plan,
};
use timetravel_engine::input::{Field, LimitName, Limits, Rejection, Rule, WholeInput};
use timetravel_engine::range::{BarRange, resolve};
use timetravel_engine::timeline::{CountedNote, Timeline};

/// The documented positions limit, as `EngineApi` supplies it.
const MAX_POSITIONS: u64 = 200_000;

fn frac(numerator: i128, denominator: i128) -> ExactFraction {
    ExactFraction::new(numerator, denominator).expect("a valid fraction")
}

/// The documented limits, as `EngineApi` supplies them to the engine's blocks.
fn documented() -> Limits {
    Limits {
        tempo_whole_digits: limits::TEMPO_WHOLE_DIGITS,
        tempo_decimal_digits: limits::TEMPO_DECIMAL_DIGITS,
        tempo_numerator_digits: limits::TEMPO_NUMERATOR_DIGITS,
        tempo_denominator_digits: limits::TEMPO_DENOMINATOR_DIGITS,
        sample_rate: limits::SAMPLE_RATE,
        start_bar: limits::START_BAR,
        bar_count: limits::BAR_COUNT,
        division: limits::DIVISION,
        divisions_per_request: limits::DIVISIONS_PER_REQUEST,
    }
}

fn quarter_timeline(tempo: i128, rate: u64) -> Timeline {
    Timeline::new(
        frac(tempo, 1),
        CountedNote::Quarter,
        false,
        4,
        4,
        &[1, 1, 1, 1],
        rate,
    )
    .unwrap()
}

fn divisions(numbers: &[u64]) -> Vec<Division> {
    numbers
        .iter()
        .map(|number| Division::new(*number).expect("a division of 1 or more"))
        .collect()
}

fn run(timeline: &Timeline, range: &BarRange, numbers: &[u64], rounding: FrameRounding) -> Grid {
    generate(
        timeline,
        range,
        &divisions(numbers),
        rounding,
        MAX_POSITIONS,
    )
    .unwrap()
}

fn reference(bars: u64, numbers: &[u64]) -> Grid {
    let timeline = quarter_timeline(120, 48_000);
    let range = resolve(&timeline, 1, bars).unwrap();
    run(&timeline, &range, numbers, FrameRounding::Off)
}

/// (frame, divisions) of every position in the first beat.
fn first_beat(grid: &Grid) -> Vec<(i128, Vec<u64>)> {
    grid.positions()
        .iter()
        .filter(|position| position.bar() == 1 && position.span() == 1)
        .map(|position| (position.time().frame(), position.divisions().to_vec()))
        .collect()
}

fn at_frame(grid: &Grid, frame: i128) -> &GridPosition {
    grid.positions()
        .iter()
        .find(|position| position.time().frame() == frame)
        .expect("a position at that frame")
}

#[test]
fn generator_divisions_5_and_6_give_the_first_beat_ticks() {
    let five = first_beat(&reference(1, &[5]));
    let frames: Vec<i128> = five.iter().map(|(frame, _)| *frame).collect();
    assert_eq!(frames, vec![0, 4_800, 9_600, 14_400, 19_200]);

    let six = first_beat(&reference(1, &[6]));
    let frames: Vec<i128> = six.iter().map(|(frame, _)| *frame).collect();
    assert_eq!(frames, vec![0, 4_000, 8_000, 12_000, 16_000, 20_000]);

    // Both together (the one-bar request): ten distinct positions in a beat.
    assert_eq!(
        first_beat(&reference(1, &[5, 6])),
        vec![
            (0, vec![5, 6]),
            (4_000, vec![6]),
            (4_800, vec![5]),
            (8_000, vec![6]),
            (9_600, vec![5]),
            (12_000, vec![6]),
            (14_400, vec![5]),
            (16_000, vec![6]),
            (19_200, vec![5]),
            (20_000, vec![6]),
        ]
    );
}

#[test]
fn generator_the_start_of_a_span_is_counted_and_its_end_is_not() {
    let grid = reference(1, &[5, 6]);
    // 10 positions in each of the 4 beats, and nothing at the end of the bar.
    assert_eq!(grid.positions().len(), 40);
    assert!(
        grid.positions()
            .iter()
            .all(|position| position.time().frame() < 96_000)
    );
    // The start of beat 2 belongs to span 2, once, and names both divisions.
    let beat_two: Vec<&GridPosition> = grid
        .positions()
        .iter()
        .filter(|position| position.time().frame() == 24_000)
        .collect();
    assert_eq!(beat_two.len(), 1);
    assert_eq!((beat_two[0].bar(), beat_two[0].span()), (1, 2));
    assert_eq!(beat_two[0].divisions(), &[5, 6]);
    assert_eq!(beat_two[0].fraction(), frac(0, 1));
}

#[test]
fn generator_shared_positions_list_every_reaching_division_ascending() {
    let grid = reference(2, &[2, 3, 4, 5, 6]);
    // Per beat: 0, 1/6, 1/5, 1/4, 1/3, 2/5, 1/2, 3/5, 2/3, 3/4, 4/5, 5/6.
    assert_eq!(grid.positions().len(), 8 * 12);

    assert_eq!(at_frame(&grid, 12_000).divisions(), &[2, 4, 6]);
    assert_eq!(at_frame(&grid, 8_000).divisions(), &[3, 6]);
    assert_eq!(at_frame(&grid, 16_000).divisions(), &[3, 6]);
    assert_eq!(at_frame(&grid, 6_000).divisions(), &[4]);
    assert_eq!(at_frame(&grid, 18_000).divisions(), &[4]);
    assert_eq!(at_frame(&grid, 4_800).divisions(), &[5]);
    // The start of every beat is reached by every requested division.
    for beat_start in (0..8).map(|beat| beat * 24_000) {
        assert_eq!(
            at_frame(&grid, beat_start).divisions(),
            &[2, 3, 4, 5, 6],
            "beat starting at {beat_start}"
        );
    }
    // The shared half-beat appears once, with its exact coordinate and time.
    let half = at_frame(&grid, 12_000);
    assert_eq!((half.bar(), half.span()), (1, 1));
    assert_eq!(half.fraction(), frac(1, 2));
    assert_eq!(half.elapsed_seconds(), frac(1, 4));
    assert_eq!(half.frames(), &[12_000]);
}

#[test]
fn generator_positions_are_unique_and_in_ascending_exact_order() {
    let grid = reference(2, &[6, 4, 2, 5, 3]);
    let keys: Vec<(i64, u32, ExactFraction)> = grid
        .positions()
        .iter()
        .map(|position| (position.bar(), position.span(), position.fraction()))
        .collect();
    for pair in keys.windows(2) {
        assert!(
            pair[0] < pair[1],
            "{:?} must come before {:?}",
            pair[0],
            pair[1]
        );
    }
    for pair in grid.positions().windows(2) {
        assert!(pair[0].time().frame() < pair[1].time().frame());
        assert!(pair[0].divisions().windows(2).all(|d| d[0] < d[1]));
    }
}

#[test]
fn generator_repeated_and_unordered_divisions_give_the_same_grid() {
    let plain = reference(1, &[5, 6]);
    assert_eq!(reference(1, &[5, 5, 6, 6]), plain);
    assert_eq!(reference(1, &[6, 5]), plain);
}

#[test]
fn generator_a_division_finer_than_one_frame_is_reported_not_dropped() {
    // Component-level (BR4.5): division 24,001 has a step of 24,000/24,001
    // frames in each one-beat group, which is under one frame.
    let timeline = quarter_timeline(120, 48_000);
    let range = resolve(&timeline, 1, 2).unwrap();
    let grid = run(&timeline, &range, &[24_001, 6], FrameRounding::Off);

    let unavailable: Vec<(u64, u32, ExactFraction)> = grid
        .unavailable_spans()
        .iter()
        .map(|entry| (entry.division(), entry.span(), entry.frames_per_step()))
        .collect();
    // One entry per beat group (four), applying to that group in every bar.
    assert_eq!(
        unavailable,
        (1..=4)
            .map(|span| (24_001, span, frac(24_000, 24_001)))
            .collect::<Vec<_>>()
    );
    // It contributes no positions; division 6 still does.
    assert_eq!(grid.positions().len(), 8 * 6);
    assert!(
        grid.positions()
            .iter()
            .all(|position| position.divisions() == [6])
    );

    // A step of exactly one frame is available: division 24,000.
    let one_bar = resolve(&timeline, 1, 1).unwrap();
    let dense = run(&timeline, &one_bar, &[24_000], FrameRounding::Off);
    assert!(dense.unavailable_spans().is_empty());
    assert_eq!(dense.positions().len(), 4 * 24_000);
    assert_eq!(dense.positions()[1].time().frame(), 1);
}

#[test]
fn generator_positions_between_two_frames_carry_both_frames_and_no_rounded_frame() {
    // One seventh of a beat at 120 BPM and 48 kHz is 24,000/7 frames.
    let timeline = quarter_timeline(120, 48_000);
    let range = resolve(&timeline, 1, 1).unwrap();
    let grid = run(&timeline, &range, &[7], FrameRounding::Nearest);
    let seventh = &grid.positions()[1];
    assert_eq!(seventh.fraction(), frac(1, 7));
    assert_eq!(seventh.time().frame(), 3_428);
    assert_eq!(seventh.time().remainder(), frac(4, 7));
    assert_eq!(seventh.frames(), &[3_428, 3_429]);
    assert_eq!(seventh.nearest_frame(), Some(3_429));
    assert_eq!(seventh.elapsed_seconds(), frac(1, 14));

    // 128 BPM at 44.1 kHz, division 5: the first tick is 4,134 3/8 frames.
    let timeline = quarter_timeline(128, 44_100);
    let range = resolve(&timeline, 1, 1).unwrap();
    let off = run(&timeline, &range, &[5], FrameRounding::Off);
    let tick = &off.positions()[1];
    assert_eq!(tick.time().frame(), 4_134);
    assert_eq!(tick.time().remainder(), frac(3, 8));
    assert_eq!(tick.frames(), &[4_134, 4_135]);
    assert_eq!(tick.elapsed_seconds(), frac(3, 32));
    assert_eq!(tick.nearest_frame(), None, "not requested, so absent");
    let nearest = run(&timeline, &range, &[5], FrameRounding::Nearest);
    assert_eq!(nearest.positions()[1].nearest_frame(), Some(4_134));
}

#[test]
fn generator_nearest_frame_is_added_only_when_requested() {
    let timeline = quarter_timeline(120, 48_000);
    let range = resolve(&timeline, 1, 1).unwrap();
    let off = run(&timeline, &range, &[5, 6], FrameRounding::Off);
    assert!(off.positions().iter().all(|p| p.nearest_frame().is_none()));

    let nearest = run(&timeline, &range, &[5, 6], FrameRounding::Nearest);
    for position in nearest.positions() {
        // Every U1 tick is on a frame, so the nearest frame is the frame itself.
        assert_eq!(position.nearest_frame(), Some(position.time().frame()));
    }
    // Everything else is unchanged.
    let strip = |grid: &Grid| -> Vec<(i128, Vec<u64>, ExactFraction)> {
        grid.positions()
            .iter()
            .map(|p| {
                (
                    p.time().frame(),
                    p.divisions().to_vec(),
                    p.elapsed_seconds(),
                )
            })
            .collect()
    };
    assert_eq!(strip(&off), strip(&nearest));
}

#[test]
fn generator_an_empty_division_list_gives_no_positions() {
    let grid = reference(2, &[]);
    assert!(grid.positions().is_empty());
    assert!(grid.unavailable_spans().is_empty());
}

#[test]
fn generator_time_and_elapsed_time_are_exact() {
    let grid = reference(1, &[5, 6]);
    let six = at_frame(&grid, 4_000);
    assert_eq!(six.elapsed_seconds(), frac(1, 12));
    assert_eq!(six.fraction(), frac(1, 6));
    let five = at_frame(&grid, 4_800);
    assert_eq!(five.elapsed_seconds(), frac(1, 10));
    assert_eq!(five.fraction(), frac(1, 5));
    assert_eq!(five.time().frame() - six.time().frame(), 800);
    assert_eq!(
        six.time(),
        FramePosition::from_fraction(frac(4_000, 1)).unwrap()
    );
    let zero = at_frame(&grid, 0);
    assert_eq!(zero.elapsed_seconds(), frac(0, 1));
}

/// A tiny deterministic generator, so the property test needs no extra crate.
struct Xorshift(u64);

impl Xorshift {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, limit: u64) -> u64 {
        self.next() % limit
    }
}

#[test]
fn generator_property_merging_names_every_reaching_division_once_in_order() {
    // Beyond U1's two cases (BR2.4): fractional beat lengths, other bar counts
    // and other divisions, checked against a brute-force reading of the rule.
    let mut rng = Xorshift(0xA076_1D64_78BD_642F);
    for _ in 0..150 {
        let tempo = frac(i128::from(400 + rng.below(2_600)), 10);
        let rate = [22_050, 44_100, 48_000, 96_000][rng.below(4) as usize];
        let timeline = Timeline::new(
            tempo,
            CountedNote::Quarter,
            false,
            4,
            4,
            &[1, 1, 1, 1],
            rate,
        )
        .unwrap();
        let bars = 1 + rng.below(3);
        let range = resolve(&timeline, i64::try_from(1 + rng.below(5)).unwrap(), bars).unwrap();

        let mut numbers: Vec<u64> = (0..1 + rng.below(6)).map(|_| 1 + rng.below(12)).collect();
        let grid = run(&timeline, &range, &numbers, FrameRounding::Off);
        numbers.sort_unstable();
        numbers.dedup();

        let mut seen = 0;
        for bar in range.bars() {
            for span in bar.beat_spans() {
                let in_span: Vec<&GridPosition> = grid
                    .positions()
                    .iter()
                    .filter(|p| p.bar() == bar.bar() && p.span() == span.span())
                    .collect();
                seen += in_span.len();
                // Each distinct position once, strictly ascending.
                for pair in in_span.windows(2) {
                    assert!(pair[0].fraction() < pair[1].fraction());
                }
                // Brute force: the distinct j/d, and which divisions reach each.
                let mut expected: Vec<ExactFraction> = Vec::new();
                for d in &numbers {
                    for j in 0..*d {
                        let f = frac(i128::from(j), i128::from(*d));
                        if !expected.contains(&f) {
                            expected.push(f);
                        }
                    }
                }
                expected.sort();
                assert_eq!(
                    in_span.iter().map(|p| p.fraction()).collect::<Vec<_>>(),
                    expected
                );
                for position in in_span {
                    let reaching: Vec<u64> = numbers
                        .iter()
                        .copied()
                        .filter(|d| {
                            position
                                .fraction()
                                .checked_mul(frac(i128::from(*d), 1))
                                .unwrap()
                                .is_integer()
                        })
                        .collect();
                    assert_eq!(position.divisions(), reaching.as_slice());
                    // time = span start + fraction x span length, exactly.
                    let expected_time = span
                        .start_exact()
                        .checked_add(
                            position
                                .fraction()
                                .checked_mul(span.length_frames())
                                .unwrap(),
                        )
                        .unwrap();
                    assert_eq!(position.time().to_fraction().unwrap(), expected_time);
                }
            }
        }
        assert_eq!(seen, grid.positions().len());
    }
}

// ---------------------------------------------------------------------------
// U2: the divisions check (BR1.6, BR4.5)
// ---------------------------------------------------------------------------

fn inputs(numbers: &[u64]) -> Vec<WholeInput> {
    numbers.iter().copied().map(WholeInput::from).collect()
}

fn numbers_of(checked: &[Division]) -> Vec<u64> {
    checked.iter().map(|division| division.get()).collect()
}

#[test]
fn divisions_check_accepts_64_entries_as_supplied_and_refuses_65() {
    let sixty_four: Vec<u64> = [5, 6].into_iter().cycle().take(64).collect();
    let checked = check_divisions(&inputs(&sixty_four), &documented()).unwrap();
    // Duplicates are not removed by the check: the generator alone does that.
    assert_eq!(numbers_of(&checked), sixty_four);

    let sixty_five: Vec<u64> = [5, 6].into_iter().cycle().take(65).collect();
    assert_eq!(
        check_divisions(&inputs(&sixty_five), &documented()),
        Err(Rejection::limit(
            Field::Divisions,
            LimitName::DivisionsPerRequest
        ))
    );
}

#[test]
fn divisions_check_counts_the_entries_before_it_looks_at_any_entry() {
    // 65 entries whose first one is also bad: the count limit comes first.
    let mut entries = inputs(&[0]);
    entries.extend(inputs(&[5; 64]));
    assert_eq!(entries.len(), 65);
    assert_eq!(
        check_divisions(&entries, &documented()),
        Err(Rejection::limit(
            Field::Divisions,
            LimitName::DivisionsPerRequest
        ))
    );
}

#[test]
fn divisions_check_each_entry_from_1_to_1_000_000_is_accepted() {
    for value in [1, 2, 6, 24_000, 999_999, 1_000_000] {
        let checked = check_divisions(&inputs(&[value]), &documented()).unwrap();
        assert_eq!(numbers_of(&checked), vec![value]);
    }
    // The first value beyond the limit is limit-exceeded at its own place.
    assert_eq!(
        check_divisions(&inputs(&[5, 1_000_001]), &documented()),
        Err(Rejection::limit(
            Field::DivisionsEntry(1),
            LimitName::Division
        ))
    );
}

#[test]
fn divisions_check_an_entry_below_1_or_beyond_any_native_integer() {
    assert_eq!(
        check_divisions(&inputs(&[5, 0]), &documented()),
        Err(Rejection::rule(
            Field::DivisionsEntry(1),
            Rule::PositiveWholeNumber
        ))
    );
    assert_eq!(
        check_divisions(&[WholeInput::Negative], &documented()),
        Err(Rejection::rule(
            Field::DivisionsEntry(0),
            Rule::PositiveWholeNumber
        ))
    );
    // A correctly spelled whole number above u64::MAX reaches the limit check.
    assert_eq!(
        check_divisions(&[WholeInput::Value(4), WholeInput::TooLarge], &documented()),
        Err(Rejection::limit(
            Field::DivisionsEntry(1),
            LimitName::Division
        ))
    );
    // The first bad entry wins, whichever way it is bad.
    assert_eq!(
        check_divisions(&inputs(&[1_000_001, 0]), &documented()),
        Err(Rejection::limit(
            Field::DivisionsEntry(0),
            LimitName::Division
        ))
    );
    assert_eq!(
        check_divisions(&inputs(&[0, 1_000_001]), &documented()),
        Err(Rejection::rule(
            Field::DivisionsEntry(0),
            Rule::PositiveWholeNumber
        ))
    );
}

#[test]
fn divisions_check_an_empty_list_is_valid_and_the_limits_are_the_ones_supplied() {
    assert_eq!(check_divisions(&[], &documented()), Ok(Vec::new()));
    let narrow = Limits {
        division: 10,
        divisions_per_request: 2,
        ..documented()
    };
    assert!(check_divisions(&inputs(&[10, 1]), &narrow).is_ok());
    assert_eq!(
        check_divisions(&inputs(&[11]), &narrow),
        Err(Rejection::limit(
            Field::DivisionsEntry(0),
            LimitName::Division
        ))
    );
    assert_eq!(
        check_divisions(&inputs(&[1, 1, 1]), &narrow),
        Err(Rejection::limit(
            Field::Divisions,
            LimitName::DivisionsPerRequest
        ))
    );
}

// ---------------------------------------------------------------------------
// U2: timelines other than the reference one
// ---------------------------------------------------------------------------

fn timeline_of(
    tempo: ExactFraction,
    note: CountedNote,
    dotted: bool,
    meter: (u32, u32),
    grouping: &[u32],
    rate: u64,
) -> Timeline {
    Timeline::new(tempo, note, dotted, meter.0, meter.1, grouping, rate).unwrap()
}

/// 7/8 grouped 2+2+3, 120 quarter-note BPM, 48 kHz: spans of 24,000, 24,000
/// and 36,000 frames (S7).
fn seven_eight() -> Timeline {
    timeline_of(
        frac(120, 1),
        CountedNote::Quarter,
        false,
        (7, 8),
        &[2, 2, 3],
        48_000,
    )
}

fn pairs(grid: &Grid) -> Vec<(i64, u32, ExactFraction)> {
    grid.positions()
        .iter()
        .map(|p| (p.bar(), p.span(), p.fraction()))
        .collect()
}

#[test]
fn generator_s6_six_eight_grouped_3_3_with_a_dotted_quarter_tempo() {
    // 40 dotted-quarter BPM at 48 kHz: one eighth note is 24,000 frames.
    let timeline = timeline_of(
        frac(40, 1),
        CountedNote::Quarter,
        true,
        (6, 8),
        &[3, 3],
        48_000,
    );
    let range = resolve(&timeline, 1, 1).unwrap();
    assert_eq!(range.first_frame(), 0);
    assert_eq!(range.end_frame_exclusive(), 144_000);
    let grid = run(&timeline, &range, &[3], FrameRounding::Off);
    let frames: Vec<(u32, i128)> = grid
        .positions()
        .iter()
        .map(|p| (p.span(), p.time().frame()))
        .collect();
    assert_eq!(
        frames,
        vec![
            (1, 0),
            (1, 24_000),
            (1, 48_000),
            (2, 72_000),
            (2, 96_000),
            (2, 120_000)
        ]
    );
    for position in grid.positions() {
        assert_eq!(position.divisions(), &[3]);
    }
}

#[test]
fn generator_s7_seven_eight_grouped_2_2_3_availability_differs_by_span() {
    let timeline = seven_eight();
    let range = resolve(&timeline, 1, 1).unwrap();
    assert_eq!(range.end_frame_exclusive(), 84_000);
    let grid = run(&timeline, &range, &[30_000], FrameRounding::Off);

    // Unavailable in spans 1 and 2 (24,000 frames, 4/5 of a frame per step).
    let unavailable: Vec<(u64, u32, ExactFraction)> = grid
        .unavailable_spans()
        .iter()
        .map(|entry| (entry.division(), entry.span(), entry.frames_per_step()))
        .collect();
    assert_eq!(
        unavailable,
        vec![(30_000, 1, frac(4, 5)), (30_000, 2, frac(4, 5))]
    );
    // Available in span 3 (36,000 frames, 6/5 of a frame per step): all of the
    // positions are there, and the start of spans 1 and 2 are not positions.
    assert_eq!(grid.positions().len(), 30_000);
    assert!(grid.positions().iter().all(|p| p.span() == 3));
    assert_eq!(grid.positions()[0].time().frame(), 48_000);
    assert_eq!(grid.positions()[0].fraction(), frac(0, 1));
    let second = &grid.positions()[1];
    assert_eq!(second.time().frame(), 48_001);
    assert_eq!(second.time().remainder(), frac(1, 5));
    assert_eq!(second.frames(), &[48_001, 48_002]);
}

#[test]
fn generator_s8_a_step_of_exactly_one_frame_is_available_and_one_more_is_not() {
    let timeline = quarter_timeline(120, 48_000);
    let range = resolve(&timeline, 1, 1).unwrap();
    let plan = plan(
        &timeline,
        &range,
        &divisions(&[24_000, 24_001]),
        MAX_POSITIONS,
    )
    .unwrap();
    let unavailable: Vec<(u64, u32, ExactFraction)> = plan
        .unavailable_spans()
        .iter()
        .map(|entry| (entry.division(), entry.span(), entry.frames_per_step()))
        .collect();
    assert_eq!(
        unavailable,
        (1..=4)
            .map(|span| (24_001, span, frac(24_000, 24_001)))
            .collect::<Vec<_>>()
    );
    // 24,000 is available in every span: 24,000 distinct fractions in each.
    assert_eq!(plan.positions_per_bar(), 4 * 24_000);
}

#[test]
fn generator_the_start_of_a_span_is_a_position_only_when_a_division_is_available() {
    let timeline = seven_eight();
    let range = resolve(&timeline, 1, 1).unwrap();
    // Division 30,000 is available only in span 3: only that span start is there.
    let grid = run(&timeline, &range, &[30_000], FrameRounding::Off);
    assert!(
        pairs(&grid)
            .iter()
            .any(|(_, span, fraction)| *span == 3 && fraction.is_zero())
    );
    assert!(
        !pairs(&grid)
            .iter()
            .any(|(_, span, _)| *span == 1 || *span == 2)
    );
    // Adding division 1, available everywhere, brings back every span start.
    let with_one = run(&timeline, &range, &[1, 30_000], FrameRounding::Off);
    let starts: Vec<u32> = with_one
        .positions()
        .iter()
        .filter(|p| p.fraction().is_zero())
        .map(|p| p.span())
        .collect();
    assert_eq!(starts, vec![1, 2, 3]);
    // A span start reached by an available division names exactly those: span
    // 1 and 2 starts name only division 1, span 3 start names both.
    let names: Vec<Vec<u64>> = with_one
        .positions()
        .iter()
        .filter(|p| p.fraction().is_zero())
        .map(|p| p.divisions().to_vec())
        .collect();
    assert_eq!(names, vec![vec![1], vec![1], vec![1, 30_000]]);
}

#[test]
fn generator_when_nothing_is_available_there_are_no_positions_and_only_reports() {
    // Division 30,000 at 48 kHz is too fine for every one-beat group, however
    // many bars are asked for, and it uses none of the position budget.
    let timeline = quarter_timeline(120, 48_000);
    let range = resolve(&timeline, 1, 10_000).unwrap();
    let grid = run(&timeline, &range, &[30_000], FrameRounding::Off);
    assert!(grid.positions().is_empty());
    assert_eq!(
        grid.unavailable_spans().len(),
        4,
        "once per span, not per bar"
    );
    assert!(
        grid.unavailable_spans()
            .iter()
            .all(|entry| entry.frames_per_step() == frac(4, 5))
    );
}

#[test]
fn generator_unavailable_spans_are_ordered_by_division_then_span() {
    let timeline = seven_eight();
    let range = resolve(&timeline, 1, 3).unwrap();
    let divisions = divisions(&[36_001, 30_000, 7, 24_001, 30_000]);
    let planned = plan(&timeline, &range, &divisions, MAX_POSITIONS).unwrap();
    let listed: Vec<(u64, u32, ExactFraction)> = planned
        .unavailable_spans()
        .iter()
        .map(|entry| (entry.division(), entry.span(), entry.frames_per_step()))
        .collect();
    assert_eq!(
        listed,
        vec![
            (24_001, 1, frac(24_000, 24_001)),
            (24_001, 2, frac(24_000, 24_001)),
            (30_000, 1, frac(4, 5)),
            (30_000, 2, frac(4, 5)),
            (36_001, 1, frac(24_000, 36_001)),
            (36_001, 2, frac(24_000, 36_001)),
            (36_001, 3, frac(36_000, 36_001)),
        ]
    );
    // At most one entry per division and span, whatever the number of bars.
    let one_bar = resolve(&timeline, 1, 1).unwrap();
    let single = plan(&timeline, &one_bar, &divisions, MAX_POSITIONS).unwrap();
    assert_eq!(single.unavailable_spans(), planned.unavailable_spans());
}

// ---------------------------------------------------------------------------
// U2: patterns, shared positions, the order (BR4.2 to BR4.6)
// ---------------------------------------------------------------------------

#[test]
fn generator_s9_divisions_2_4_6_give_the_shared_pattern_of_a_beat() {
    let grid = reference(1, &[2, 4, 6]);
    let first_beat: Vec<(ExactFraction, Vec<u64>)> = grid
        .positions()
        .iter()
        .filter(|p| p.span() == 1)
        .map(|p| (p.fraction(), p.divisions().to_vec()))
        .collect();
    assert_eq!(
        first_beat,
        vec![
            (frac(0, 1), vec![2, 4, 6]),
            (frac(1, 6), vec![6]),
            (frac(1, 4), vec![4]),
            (frac(1, 3), vec![6]),
            (frac(1, 2), vec![2, 4, 6]),
            (frac(2, 3), vec![6]),
            (frac(3, 4), vec![4]),
            (frac(5, 6), vec![6]),
        ]
    );
    // The shared half-beat is one position, at frame 12,000.
    let at_12_000: Vec<&GridPosition> = grid
        .positions()
        .iter()
        .filter(|p| p.time().frame() == 12_000)
        .collect();
    assert_eq!(at_12_000.len(), 1);
    assert_eq!(at_12_000[0].divisions(), &[2, 4, 6]);
}

#[test]
fn generator_s10_repeated_and_unordered_divisions_are_one_set() {
    assert_eq!(reference(1, &[4, 2, 4]), reference(1, &[2, 4]));
    let mut numbers = vec![6, 5, 5, 6];
    numbers.extend([6; 60]);
    assert_eq!(numbers.len(), 64);
    assert_eq!(reference(1, &numbers), reference(1, &[5, 6]));
}

#[test]
fn generator_one_pattern_per_distinct_group_size() {
    let range_of = |timeline: &Timeline| resolve(timeline, 1, 1).unwrap();
    let divs = divisions(&[2, 3]);

    // 4/4 grouped 1+1+1+1: one size, one pattern: 4 distinct fractions x 4 spans.
    let reference = quarter_timeline(120, 48_000);
    let planned = plan(&reference, &range_of(&reference), &divs, MAX_POSITIONS).unwrap();
    assert_eq!(planned.pattern_count(), 1);
    assert_eq!(planned.positions_per_bar(), 16);
    assert_eq!(planned.total_positions(), 16);

    // 7/8 grouped 2+2+3: two sizes, two patterns, shared by span.
    let uneven = seven_eight();
    let planned = plan(&uneven, &range_of(&uneven), &divs, MAX_POSITIONS).unwrap();
    assert_eq!(planned.pattern_count(), 2);
    assert_eq!(planned.positions_per_bar(), 12);

    // 7/8 grouped 1+2+1+3: three sizes.
    let varied = timeline_of(
        frac(120, 1),
        CountedNote::Quarter,
        false,
        (7, 8),
        &[1, 2, 1, 3],
        48_000,
    );
    let planned = plan(&varied, &range_of(&varied), &divs, MAX_POSITIONS).unwrap();
    assert_eq!(planned.pattern_count(), 3);
    assert_eq!(planned.positions_per_bar(), 16);

    // A shared tick is counted once: divisions 2 and 4 give 4 fractions, not 6.
    let planned = plan(
        &reference,
        &range_of(&reference),
        &divisions(&[2, 4]),
        MAX_POSITIONS,
    )
    .unwrap();
    assert_eq!(planned.positions_per_bar(), 16);
    // No divisions: no patterns' worth of positions.
    let planned = plan(&reference, &range_of(&reference), &[], MAX_POSITIONS).unwrap();
    assert_eq!(planned.positions_per_bar(), 0);
}

#[test]
fn generator_groups_of_different_sizes_place_the_same_fractions_at_their_own_lengths() {
    let timeline = seven_eight();
    let range = resolve(&timeline, 1, 1).unwrap();
    let grid = run(&timeline, &range, &[2, 3], FrameRounding::Off);
    let by_span = |span: u32| -> Vec<(ExactFraction, ExactFraction)> {
        grid.positions()
            .iter()
            .filter(|p| p.span() == span)
            .map(|p| (p.fraction(), p.time().to_fraction().unwrap()))
            .collect()
    };
    // Spans 1 and 2 are 24,000 frames, span 3 is 36,000; the fractions are alike.
    let fractions = [frac(0, 1), frac(1, 3), frac(1, 2), frac(2, 3)];
    for (span, start, length) in [(1, 0, 24_000), (2, 24_000, 24_000), (3, 48_000, 36_000)] {
        let expected: Vec<(ExactFraction, ExactFraction)> = fractions
            .iter()
            .map(|fraction| {
                let time = frac(start, 1)
                    .checked_add(fraction.checked_mul(frac(length, 1)).unwrap())
                    .unwrap();
                (*fraction, time)
            })
            .collect();
        assert_eq!(by_span(span), expected, "span {span}");
    }
}

#[test]
fn generator_division_1_is_the_beat_span_itself() {
    let grid = reference(2, &[1]);
    assert_eq!(grid.positions().len(), 8);
    let frames: Vec<i128> = grid.positions().iter().map(|p| p.time().frame()).collect();
    assert_eq!(
        frames,
        vec![0, 24_000, 48_000, 72_000, 96_000, 120_000, 144_000, 168_000]
    );
    assert!(grid.positions().iter().all(|p| p.divisions() == [1]));
}

#[test]
fn generator_an_empty_division_list_keeps_the_ruler_and_gives_nothing_else() {
    let timeline = quarter_timeline(120, 48_000);
    let range = resolve(&timeline, 1, 3).unwrap();
    let grid = run(&timeline, &range, &[], FrameRounding::Nearest);
    assert!(grid.positions().is_empty());
    assert!(grid.unavailable_spans().is_empty());
    assert_eq!(range.bars().len(), 3);
    assert_eq!(range.bars()[2].beat_spans().len(), 4);
}

// ---------------------------------------------------------------------------
// U2: expansion at each bar's offset and the fields of a position (BR4.10, 4.11)
// ---------------------------------------------------------------------------

#[test]
fn generator_each_bar_repeats_the_pattern_at_its_own_exact_offset() {
    // 128 BPM at 44.1 kHz: a bar is 82,687.5 frames, so offsets fall between frames.
    let timeline = quarter_timeline(128, 44_100);
    let range = resolve(&timeline, 1, 3).unwrap();
    let grid = run(&timeline, &range, &[3, 5], FrameRounding::Off);
    let bar = |number: i64| -> Vec<&GridPosition> {
        grid.positions()
            .iter()
            .filter(|p| p.bar() == number)
            .collect()
    };
    let (first, third) = (bar(1), bar(3));
    assert_eq!(first.len(), third.len());
    assert!(!first.is_empty());
    let two_bars = frac(165_375, 1);
    for (before, after) in first.iter().zip(&third) {
        assert_eq!(
            (before.span(), before.fraction(), before.divisions()),
            (after.span(), after.fraction(), after.divisions())
        );
        assert_eq!(
            after.time().to_fraction().unwrap(),
            before
                .time()
                .to_fraction()
                .unwrap()
                .checked_add(two_bars)
                .unwrap()
        );
    }
}

#[test]
fn generator_s3_bar_5_alone_equals_bar_5_inside_bars_5_to_8() {
    let timeline = quarter_timeline(120, 48_000);
    let alone = resolve(&timeline, 5, 1).unwrap();
    let longer = resolve(&timeline, 5, 4).unwrap();
    let alone = run(&timeline, &alone, &[2], FrameRounding::Nearest);
    let longer = run(&timeline, &longer, &[2], FrameRounding::Nearest);
    let in_bar_5: Vec<GridPosition> = longer
        .positions()
        .iter()
        .filter(|p| p.bar() == 5)
        .cloned()
        .collect();
    assert_eq!(in_bar_5.len(), 8);
    assert_eq!(alone.positions(), in_bar_5.as_slice());
    assert_eq!(longer.positions().len(), 32);
}

#[test]
fn generator_s12_a_position_on_an_exact_half_frame_has_two_frames_and_rounds_up() {
    // 128 BPM at 44.1 kHz: bar 2 starts at 82,687 and 1/2 (165,375 / 2).
    let timeline = quarter_timeline(128, 44_100);
    let range = resolve(&timeline, 2, 1).unwrap();
    let grid = run(&timeline, &range, &[1], FrameRounding::Nearest);
    let start = &grid.positions()[0];
    assert_eq!((start.bar(), start.span()), (2, 1));
    assert_eq!(start.fraction(), frac(0, 1));
    assert_eq!(start.time().frame(), 82_687);
    assert_eq!(start.time().remainder(), frac(1, 2));
    assert_eq!(start.frames(), &[82_687, 82_688]);
    assert_eq!(start.nearest_frame(), Some(82_688), "an exact half goes up");
    assert_eq!(start.elapsed_seconds(), frac(15, 8));
    assert_eq!(start.divisions(), &[1]);
    // The next span starts one beat later: 82,687.5 + 20,671.875 frames.
    let next = &grid.positions()[1];
    assert_eq!(next.span(), 2);
    assert_eq!(next.time().frame(), 103_359);
    assert_eq!(next.time().remainder(), frac(3, 8));
    assert_eq!(next.nearest_frame(), Some(103_359));
}

#[test]
fn generator_two_positions_that_share_a_frame_stay_two_positions() {
    // Division 24,000 on a one-frame step and one seventh of the beat are
    // different exact points; one seventh is 24,000/7 = 3,428 and 4/7 frames,
    // and with division 7 and division 24,000 both present frame 3,428 is
    // touched by the 7th and by the 3,428th step, which stay distinct.
    let timeline = quarter_timeline(120, 48_000);
    let range = resolve(&timeline, 1, 1).unwrap();
    let grid = run(&timeline, &range, &[7, 24_000], FrameRounding::Nearest);
    let seventh = grid
        .positions()
        .iter()
        .find(|p| p.span() == 1 && p.fraction() == frac(1, 7))
        .expect("one seventh");
    assert_eq!(seventh.divisions(), &[7]);
    assert_eq!(seventh.frames(), &[3_428, 3_429]);
    assert_eq!(seventh.nearest_frame(), Some(3_429));
    let frame_3_429 = grid
        .positions()
        .iter()
        .find(|p| p.span() == 1 && p.fraction() == frac(3_429, 24_000))
        .expect("the 3,429th step");
    assert_eq!(frame_3_429.frames(), &[3_429]);
    assert_eq!(frame_3_429.divisions(), &[24_000]);
}

#[test]
fn generator_is_deterministic() {
    let first = reference(2, &[6, 4, 2, 5, 3]);
    let second = reference(2, &[3, 5, 2, 4, 6]);
    assert_eq!(first, second);
    assert_eq!(first, reference(2, &[6, 4, 2, 5, 3]));
}

// ---------------------------------------------------------------------------
// U2: the 200,000 guard (BR4.9, S19)
// ---------------------------------------------------------------------------

/// A one-span timeline: 1/1, 20 quarter-note BPM, 1,000,000 Hz, so the single
/// beat span is 12,000,000 frames long and every division up to the limit is
/// available.
fn single_span() -> Timeline {
    timeline_of(
        frac(20, 1),
        CountedNote::Quarter,
        false,
        (1, 1),
        &[1],
        1_000_000,
    )
}

/// 4/4 grouped 1+1+1+1 at 120 BPM and 200 kHz: four equal spans of 100,000
/// frames, so divisions up to 100,000 are available in every span.
fn four_equal_spans() -> Timeline {
    quarter_timeline(120, 200_000)
}

#[test]
fn guard_single_span_accepts_200_000_and_refuses_the_next_total_of_200_001() {
    let timeline = single_span();
    let range = resolve(&timeline, 1, 1).unwrap();

    let accepted = plan(&timeline, &range, &divisions(&[200_000]), MAX_POSITIONS).unwrap();
    assert_eq!(accepted.total_positions(), 200_000);
    let grid = generate(
        &timeline,
        &range,
        &divisions(&[200_000]),
        FrameRounding::Off,
        MAX_POSITIONS,
    )
    .unwrap();
    assert_eq!(grid.positions().len(), 200_000);

    let refused = plan(&timeline, &range, &divisions(&[200_001]), MAX_POSITIONS);
    assert_eq!(
        refused.err(),
        Some(GridError::TooManyPositions {
            pattern_entries_built: 200_001
        })
    );
}

#[test]
fn guard_four_equal_spans_stop_on_the_weighted_total_the_first_refusal_is_200_004() {
    let timeline = four_equal_spans();
    let range = resolve(&timeline, 1, 1).unwrap();

    // 50,000 entries of the one pattern, four spans of one size: exactly 200,000.
    let accepted = plan(&timeline, &range, &divisions(&[50_000]), MAX_POSITIONS).unwrap();
    assert_eq!(accepted.pattern_count(), 1);
    assert_eq!(accepted.positions_per_bar(), 200_000);
    assert_eq!(accepted.total_positions(), 200_000);

    // The 50,001st entry makes the weighted total 200,004 (every total is a
    // multiple of 4, so 200,001 cannot occur) and the build stops there.
    let refused = plan(&timeline, &range, &divisions(&[50_001]), MAX_POSITIONS);
    assert_eq!(
        refused.err(),
        Some(GridError::TooManyPositions {
            pattern_entries_built: 50_001
        })
    );
}

#[test]
fn guard_a_refused_request_builds_only_as_many_entries_as_it_needs_to_refuse() {
    // S19: 96 kHz makes a beat 48,000 frames, so division 30,000 is available.
    let timeline = quarter_timeline(120, 96_000);

    // Two bars: 4 x 30,000 x 2 = 240,000. The weighted total passes 200,000
    // at the 25,001st entry (4 x 2 x 25,001 = 200,008).
    let two = resolve(&timeline, 1, 2).unwrap();
    assert_eq!(
        plan(&timeline, &two, &divisions(&[30_000]), MAX_POSITIONS).err(),
        Some(GridError::TooManyPositions {
            pattern_entries_built: 25_001
        })
    );

    // 300 bars: the stop comes as soon as 4 x 300 x entries passes 200,000,
    // at the 167th entry, not after building the 30,000-entry pattern.
    let many = resolve(&timeline, 1, 300).unwrap();
    assert_eq!(
        plan(&timeline, &many, &divisions(&[30_000]), MAX_POSITIONS).err(),
        Some(GridError::TooManyPositions {
            pattern_entries_built: 167
        })
    );

    // At 64 divisions the work is still bounded by the limit, not the request.
    let all: Vec<u64> = (1..=64).map(|n| n * 1_000).collect();
    match plan(&timeline, &many, &divisions(&all), MAX_POSITIONS) {
        Err(GridError::TooManyPositions {
            pattern_entries_built,
        }) => assert!(pattern_entries_built <= 200_001, "{pattern_entries_built}"),
        other => panic!("expected a refusal, got {other:?}"),
    }
}

#[test]
fn guard_a_refused_request_gives_an_error_and_no_grid() {
    let timeline = quarter_timeline(120, 96_000);
    let range = resolve(&timeline, 1, 2).unwrap();
    let outcome = generate(
        &timeline,
        &range,
        &divisions(&[30_000]),
        FrameRounding::Nearest,
        MAX_POSITIONS,
    );
    assert!(
        matches!(outcome, Err(GridError::TooManyPositions { .. })),
        "{outcome:?}"
    );
}

#[test]
fn guard_the_limit_is_the_one_supplied_and_counts_shared_positions_once() {
    // 4/4 division 5: 20 positions in one bar. A limit of 20 accepts, 19 refuses.
    let timeline = quarter_timeline(120, 48_000);
    let range = resolve(&timeline, 1, 1).unwrap();
    let five = divisions(&[5]);
    assert!(plan(&timeline, &range, &five, 20).is_ok());
    assert!(plan(&timeline, &range, &five, 19).is_err());
    // Divisions 2 and 4 share two of their ticks, counted once: 4 x 4 = 16.
    let shared = divisions(&[2, 4]);
    assert!(plan(&timeline, &range, &shared, 16).is_ok());
    assert!(plan(&timeline, &range, &shared, 15).is_err());
    // A limit of zero accepts only a request with no positions at all.
    assert!(plan(&timeline, &range, &[], 0).is_ok());
    assert!(plan(&timeline, &range, &divisions(&[24_001]), 0).is_ok());
    assert!(plan(&timeline, &range, &five, 0).is_err());
}

#[test]
fn guard_division_1_across_10_000_bars_is_accepted_with_40_000_positions() {
    let timeline = quarter_timeline(120, 48_000);
    let range = resolve(&timeline, 1, 10_000).unwrap();
    let grid = run(&timeline, &range, &[1], FrameRounding::Off);
    assert_eq!(grid.positions().len(), 40_000);
    assert_eq!(grid.positions()[39_999].bar(), 10_000);
}

#[test]
fn guard_10_000_bars_of_4_4_division_5_is_exactly_200_000_and_division_6_is_refused() {
    let timeline = quarter_timeline(120, 48_000);
    let range = resolve(&timeline, 1, 10_000).unwrap();

    let grid = run(&timeline, &range, &[5], FrameRounding::Off);
    assert_eq!(grid.positions().len(), 200_000);
    let last = grid.positions().last().unwrap();
    assert_eq!((last.bar(), last.span()), (10_000, 4));

    // 4 x 6 x 10,000 = 240,000: the weighted total passes at the 6th entry.
    let refused = plan(&timeline, &range, &divisions(&[6]), MAX_POSITIONS);
    assert_eq!(
        refused.err(),
        Some(GridError::TooManyPositions {
            pattern_entries_built: 6
        })
    );
}

#[test]
fn guard_weights_every_pattern_by_the_spans_of_its_size() {
    // 7/8 grouped 2+2+3: sizes 2 (twice) and 3 (once). Division 6 has 6
    // entries in each pattern: 2 x 6 + 6 = 18 per bar, so 10,000 bars make
    // 180,000 positions. The limit supplied decides, so 180,000 accepts and
    // 179,999 refuses.
    let timeline = seven_eight();
    let range = resolve(&timeline, 1, 10_000).unwrap();
    let six = divisions(&[6]);
    assert_eq!(
        plan(&timeline, &range, &six, MAX_POSITIONS)
            .unwrap()
            .positions_per_bar(),
        18
    );
    assert!(plan(&timeline, &range, &six, 180_000).is_ok());
    assert!(plan(&timeline, &range, &six, 179_999).is_err());
}

// ---------------------------------------------------------------------------
// U2: the merge against a brute-force reading, with several group sizes
// ---------------------------------------------------------------------------

#[test]
fn generator_property_any_meter_and_grouping_matches_the_brute_force_reading() {
    let mut rng = Xorshift(0x9E37_79B9_7F4A_7C15);
    let denominators = [1_u32, 2, 4, 8, 16, 32];
    for case in 0..120 {
        let numerator = 1 + u32::try_from(rng.below(12)).unwrap();
        let mut grouping = Vec::new();
        let mut left = numerator;
        while left > 0 {
            let part = 1 + u32::try_from(rng.below(u64::from(left))).unwrap();
            grouping.push(part);
            left -= part;
        }
        let denominator = denominators[rng.below(6) as usize];
        let rate = [8_000, 22_050, 44_100, 48_000][rng.below(4) as usize];
        let timeline = Timeline::new(
            frac(i128::from(400 + rng.below(2_600)), 10),
            CountedNote::Quarter,
            rng.below(2) == 1,
            numerator,
            denominator,
            &grouping,
            rate,
        )
        .unwrap();
        let range = resolve(
            &timeline,
            i64::try_from(1 + rng.below(4)).unwrap(),
            1 + rng.below(2),
        )
        .unwrap();
        let mut numbers: Vec<u64> = (0..1 + rng.below(5))
            .map(|_| 1 + rng.below(if case % 3 == 0 { 3_000 } else { 14 }))
            .collect();
        let planned = plan(&timeline, &range, &divisions(&numbers), MAX_POSITIONS);
        let Ok(planned) = planned else {
            continue; // a refusal is covered by the guard tests
        };
        let grid = generate(
            &timeline,
            &range,
            &divisions(&numbers),
            FrameRounding::Off,
            MAX_POSITIONS,
        )
        .unwrap();
        numbers.sort_unstable();
        numbers.dedup();

        // Brute force per beat group: availability, fractions, reaching divisions.
        let mut expected_unavailable = Vec::new();
        let mut expected_count = 0_usize;
        for group in timeline.beat_groups() {
            let length = group.length_frames();
            let mut available = Vec::new();
            for d in &numbers {
                if length >= frac(i128::from(*d), 1) {
                    available.push(*d);
                } else {
                    expected_unavailable.push((
                        *d,
                        group.span(),
                        length.checked_div(frac(i128::from(*d), 1)).unwrap(),
                    ));
                }
            }
            let mut fractions: BTreeSet<ExactFraction> = BTreeSet::new();
            for d in &available {
                for j in 0..*d {
                    fractions.insert(frac(i128::from(j), i128::from(*d)));
                }
            }
            let fractions: Vec<ExactFraction> = fractions.into_iter().collect();
            expected_count += fractions.len();
            for bar in range.bars() {
                let in_span: Vec<&GridPosition> = grid
                    .positions()
                    .iter()
                    .filter(|p| p.bar() == bar.bar() && p.span() == group.span())
                    .collect();
                assert_eq!(
                    in_span.iter().map(|p| p.fraction()).collect::<Vec<_>>(),
                    fractions,
                    "case {case}, bar {}, span {}",
                    bar.bar(),
                    group.span()
                );
                for position in in_span {
                    let reaching: Vec<u64> = available
                        .iter()
                        .copied()
                        .filter(|d| {
                            position
                                .fraction()
                                .checked_mul(frac(i128::from(*d), 1))
                                .unwrap()
                                .is_integer()
                        })
                        .collect();
                    assert_eq!(position.divisions(), reaching.as_slice(), "case {case}");
                }
            }
        }
        expected_unavailable.sort_by_key(|(d, span, _)| (*d, *span));
        let listed: Vec<(u64, u32, ExactFraction)> = grid
            .unavailable_spans()
            .iter()
            .map(|e| (e.division(), e.span(), e.frames_per_step()))
            .collect();
        assert_eq!(listed, expected_unavailable, "case {case}");
        let bars = usize::try_from(range.bar_count()).unwrap();
        assert_eq!(grid.positions().len(), expected_count * bars, "case {case}");
        assert_eq!(
            planned.total_positions(),
            u64::try_from(grid.positions().len()).unwrap()
        );
    }
}
