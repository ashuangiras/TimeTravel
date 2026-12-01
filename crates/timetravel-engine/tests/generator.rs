//! Tests for the grid generator (BR4.1 to BR4.5, BR2.4). Written before the behaviour.

use timetravel_engine::exact::{ExactFraction, FramePosition};
use timetravel_engine::generator::{Division, FrameRounding, Grid, GridPosition, generate};
use timetravel_engine::range::{BarRange, resolve};
use timetravel_engine::timeline::{CountedNote, Timeline};

fn frac(numerator: i128, denominator: i128) -> ExactFraction {
    ExactFraction::new(numerator, denominator).expect("a valid fraction")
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
    generate(timeline, range, &divisions(numbers), rounding).unwrap()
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
    let keys: Vec<(u64, u32, ExactFraction)> = grid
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
        let range = resolve(&timeline, 1 + rng.below(5), bars).unwrap();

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
