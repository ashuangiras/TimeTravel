//! Tests for the bar layout, the located position and the coprime helpers
//! (BR2.3, BR4.1, NFR1.1, NFR1.2, NFR1.5).
//!
//! `BarLayout` and `Location` live in `timetravel_engine::layout` and the coprime
//! helpers in `timetravel_engine::coprime`. These tests were written first, in
//! B5, and moved here from the exact-arithmetic tests with the same cases; the
//! arithmetic itself is tested in `crates/timetravel-exact/tests/`.

use num_rational::BigRational;
use timetravel_engine::coprime::{coprime_count, distinct_prime_factors};
use timetravel_engine::layout::{BarLayout, Location};
use timetravel_exact::{ExactError, ExactFraction, MAX_MAGNITUDE, Num};

fn frac(numerator: i128, denominator: i128) -> ExactFraction {
    ExactFraction::new(numerator, denominator).expect("a valid fraction")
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

    fn wide(&mut self) -> i128 {
        let raw = (u128::from(self.next()) << 64) | u128::from(self.next());
        let shift = 1 + self.next() % 126;
        let magnitude = i128::try_from(raw >> shift).expect("at most 127 bits");
        if self.next().is_multiple_of(2) {
            magnitude
        } else {
            -magnitude
        }
    }
}

fn num(numerator: i128, denominator: i128) -> Num {
    Num::from_fraction(frac(numerator, denominator))
}

fn int(value: i128) -> Num {
    Num::from_integer(value)
}

fn model_of(value: &Num) -> BigRational {
    value
        .to_string()
        .parse()
        .unwrap_or_else(|error| panic!("{value}: {error:?}"))
}

fn ok(result: Result<Num, ExactError>) -> Num {
    result.expect("an exact result")
}

// --- the coordinate of a time ---------------------------------------------------------

/// TA: 4/4 at 120 BPM and 48 kHz, four spans of 24,000 frames.
fn layout_ta() -> BarLayout {
    BarLayout::new(frac(96_000, 1), &[frac(24_000, 1); 4]).expect("a layout")
}

/// TE: 7/8 grouped 2+2+3 at 128 BPM and 44.1 kHz, a bar of 72,351.5625 frames.
fn layout_te() -> BarLayout {
    BarLayout::new(
        frac(1_157_625, 16),
        &[frac(165_375, 8), frac(165_375, 8), frac(496_125, 16)],
    )
    .expect("a layout")
}

/// TX: 0.000001 BPM at 1 MHz, four spans of 6 x 10^13 frames.
fn layout_tx() -> BarLayout {
    BarLayout::new(
        frac(240_000_000_000_000, 1),
        &[frac(60_000_000_000_000, 1); 4],
    )
    .expect("a layout")
}

#[test]
fn exact_layout_locate_returns_a_location() {
    let located: Location = layout_ta().locate(&int(0)).expect("located");
    assert_eq!((located.bar(), located.span()), (1, 0));
    assert_eq!(located.fraction(), &int(0));
}

#[test]
fn exact_layout_locates_the_inverse_of_resolve_on_a_whole_frame_timeline() {
    let layout = layout_ta();
    // Frame 48,000 is the start of span 3, which is also the end of span 2: the
    // later span, with fraction 0. The bar line belongs to the later bar.
    let at = |frame: i128| layout.locate(&int(frame)).expect("located");
    let located = at(48_000);
    assert_eq!((located.bar(), located.span()), (1, 2));
    assert_eq!(located.fraction(), &int(0));
    let located = at(96_000);
    assert_eq!((located.bar(), located.span()), (2, 0));
    assert_eq!(located.fraction(), &int(0));
    let located = at(95_999);
    assert_eq!((located.bar(), located.span()), (1, 3));
    assert_eq!(located.fraction(), &num(23_999, 24_000));
    // 1/7 of a beat: 24,000/7 frames.
    let located = layout.locate(&num(24_000, 7)).expect("located");
    assert_eq!((located.bar(), located.span()), (1, 0));
    assert_eq!(located.fraction(), &num(1, 7));
    // A time before the origin is in bar 0: 1/3 of a frame before bar 1 is the last
    // part of the last span of bar 0.
    let before = layout.locate(&num(-1, 3)).expect("located");
    assert_eq!((before.bar(), before.span()), (0, 3));
    assert_eq!(before.fraction(), &num(71_999, 72_000));
    // And the start of bar 0 is bar 0, span 0 (a time on a bar line is in the later bar).
    let line = layout.locate(&int(-96_000)).expect("located");
    assert_eq!((line.bar(), line.span()), (0, 0));
    assert_eq!(line.fraction(), &int(0));
}

#[test]
fn exact_layout_resolve_and_locate_are_inverse_where_the_bar_line_is_between_frames() {
    let layout = layout_te();
    // The bar line of bar 2 is at frame 72,351.5625 = 1,157,625/16.
    let located = layout.locate(&num(1_157_625, 16)).expect("located");
    assert_eq!((located.bar(), located.span()), (2, 0));
    assert_eq!(located.fraction(), &int(0));
    let before = ok(num(1_157_625, 16).minus(&num(1, 16)));
    let located = layout.locate(&before).expect("located");
    assert_eq!((located.bar(), located.span()), (1, 2));
    // Every coordinate round-trips through its time, in many bars.
    for bar in [1_i64, 2, 3, 1_000, 1_010_000] {
        for span in 0..3_usize {
            for fraction in [num(0, 1), num(1, 7), num(2, 3), num(496_124, 496_125)] {
                let time = layout.time_of(bar, span, &fraction).expect("a time");
                let located = layout.locate(&time).expect("located");
                assert_eq!(
                    (located.bar(), located.span(), located.fraction().clone()),
                    (bar, span, fraction.clone()),
                    "bar {bar} span {span} fraction {fraction}"
                );
            }
        }
    }
}

#[test]
fn exact_layout_the_bar_number_saturates_and_its_remainder_is_still_exact() {
    // One bar of 1/32 of a frame: 2^127 - 1 frames is 32 x (2^127 - 1) bars,
    // beyond 64 bits. The bar saturates; nothing wraps or panics.
    let layout = BarLayout::new(frac(1, 32), &[frac(1, 32)]).expect("a layout");
    let located = layout.locate(&int(MAX_MAGNITUDE)).expect("located");
    assert_eq!(located.bar(), i64::MAX);
    assert_eq!(located.span(), 0);
    assert_eq!(located.fraction(), &int(0));
    // The last bar an i64 can hold, and the first one beyond it.
    let at = |bars: u128| {
        let time = ok(num(1, 32).times(&int(i128::try_from(bars).expect("fits"))));
        layout.locate(&time).expect("located").bar()
    };
    assert_eq!(at(0), 1);
    assert_eq!(at(1_010_000), 1_010_001);
    assert_eq!(at(u128::from(i64::MAX.unsigned_abs()) - 1), i64::MAX);
    assert_eq!(at(u128::from(i64::MAX.unsigned_abs())), i64::MAX);
}

#[test]
fn exact_layout_a_wide_intermediate_is_located_and_only_the_output_is_judged() {
    let layout = layout_tx();
    // Bar 1,000,000 of TX starts at frame 239,999,760,000,000,000,000. A time
    // 6 x 10^13/(10^19 + 51) frames later is span 1, fraction 1/(10^19 + 51):
    // the time as one fraction has a 39-digit numerator, beyond 2^127 - 1.
    let q = 10_000_000_000_000_000_051_i128;
    let start = int(239_999_760_000_000_000_000);
    let time = ok(start.plus(&num(60_000_000_000_000, q)));
    assert_eq!(time.to_fraction(), Err(ExactError::Overflow));
    let located = layout.locate(&time).expect("located");
    assert_eq!((located.bar(), located.span()), (1_000_000, 0));
    assert_eq!(located.fraction().to_fraction(), Ok(frac(1, q)));
    // With 1/D of a frame instead, the fraction of the span is 1/(6 x 10^13 x D):
    // located exactly, a value, but not an output that fits.
    let time = ok(start.plus(&num(1, MAX_MAGNITUDE)));
    let located = layout.locate(&time).expect("located");
    assert_eq!((located.bar(), located.span()), (1_000_000, 0));
    assert_eq!(located.fraction().to_fraction(), Err(ExactError::Overflow));
    assert_eq!(
        ok(located.fraction().times(&int(60_000_000_000_000))).to_fraction(),
        Ok(frac(1, MAX_MAGNITUDE))
    );
    // time_of goes the other way with the same exactness.
    let back = layout
        .time_of(1_000_000, 0, located.fraction())
        .expect("a time");
    assert_eq!(back, time);
}

#[test]
fn exact_layout_counts_spans_and_locates_a_span_count() {
    let layout = layout_te(); // three spans in a bar
    // (bar 3, span 2 of 0..3, fraction 1/2) is span count 2 x 3 + 1 + 1/2.
    let count = layout
        .span_count_of(3, 1, &num(1, 2))
        .expect("a span count");
    assert_eq!(count, num(15, 2));
    let located = layout.locate_span_count(&count).expect("located");
    assert_eq!((located.bar(), located.span()), (3, 1));
    assert_eq!(located.fraction(), &num(1, 2));
    // Exactly on a bar boundary: the later bar, span 0, fraction 0.
    let located = layout.locate_span_count(&int(9)).expect("located");
    assert_eq!((located.bar(), located.span()), (4, 0));
    assert_eq!(located.fraction(), &int(0));
    // Before the first span is bar 0: a count of -1/3 is two thirds of the last of its three spans.
    let before = layout.locate_span_count(&num(-1, 3)).expect("located");
    assert_eq!((before.bar(), before.span()), (0, 2));
    assert_eq!(before.fraction(), &num(2, 3));
    // A span count beyond any bar saturates the bar and keeps the rest exact.
    let huge = ok(int(MAX_MAGNITUDE).times(&int(MAX_MAGNITUDE)));
    let located = layout.locate_span_count(&huge).expect("located");
    assert_eq!(located.bar(), i64::MAX);
}

#[test]
fn exact_layout_an_empty_or_inconsistent_layout_is_an_error_value_not_a_panic() {
    assert!(BarLayout::new(frac(96_000, 1), &[]).is_err());
    assert!(BarLayout::new(frac(0, 1), &[frac(24_000, 1)]).is_err());
    // A coordinate that names no span is reported, never indexed.
    let layout = layout_ta();
    assert!(layout.time_of(1, 4, &int(0)).is_err());
    // Bar 0 is the bar before bar 1 (contract 0.6): it starts one bar before the origin.
    assert_eq!(layout.time_of(0, 0, &int(0)), Ok(int(-96_000)));
}

#[test]
fn exact_property_layout_locate_agrees_with_an_independent_model_on_wide_values() {
    let mut rng = Xorshift(0x0DDB_1A5E_5BAD_5EED);
    let layouts = [layout_ta(), layout_te(), layout_tx()];
    // The same timelines as plain rationals for the model.
    let bars = [
        BigRational::new(96_000.into(), 1.into()),
        BigRational::new(1_157_625.into(), 16.into()),
        BigRational::new(240_000_000_000_000_i128.into(), 1.into()),
    ];
    let lengths: [Vec<BigRational>; 3] = [
        vec![BigRational::new(24_000.into(), 1.into()); 4],
        vec![
            BigRational::new(165_375.into(), 8.into()),
            BigRational::new(165_375.into(), 8.into()),
            BigRational::new(496_125.into(), 16.into()),
        ],
        vec![BigRational::new(60_000_000_000_000_i128.into(), 1.into()); 4],
    ];
    for case in 0..3_000_u64 {
        let which = usize::try_from(case % 3).expect("small");
        let time = {
            // A non-negative value that is often wide: a whole part and a
            // remainder with a large denominator.
            let whole = i128::from(rng.next() >> 2);
            let denominator = (rng.wide().abs() | 1).max(2);
            let numerator = rng.wide().abs() % denominator;
            ok(int(whole).plus(&num(numerator, denominator)))
        };
        let located = layouts[which].locate(&time).expect("located");
        // The model: bar = floor(t / B) + 1; the offset; the span; the fraction.
        let t = model_of(&time);
        let bar_count = (&t / &bars[which]).floor();
        let offset = &t - &bar_count * &bars[which];
        let mut start = BigRational::new(0.into(), 1.into());
        let mut expected = None;
        for (index, length) in lengths[which].iter().enumerate() {
            if offset < &start + length {
                expected = Some((index, (&offset - &start) / length));
                break;
            }
            start += length;
        }
        let (index, fraction) = expected.expect("a span holds the offset");
        assert_eq!(located.span(), index, "case {case}");
        assert_eq!(model_of(located.fraction()), fraction, "case {case}");
        assert_eq!(
            bar_count.to_integer().to_string(),
            (u128::try_from(located.bar()).expect("a bar") - 1).to_string(),
            "case {case}"
        );
        // And the way back.
        let back = layouts[which]
            .time_of(located.bar(), located.span(), located.fraction())
            .expect("a time");
        assert_eq!(back, time, "case {case}");
    }
}

fn gcd_of(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd_of(b, a % b) }
}

#[test]
fn exact_coprime_count_agrees_with_a_direct_count_for_every_range_of_small_denominators() {
    for q in 1..=60_u64 {
        for lo in 0..=q {
            for hi in lo..=q {
                let direct = (lo..hi).filter(|p| gcd_of(*p, q) == 1).count();
                assert_eq!(
                    coprime_count(q, lo, hi),
                    Ok(u64::try_from(direct).expect("small")),
                    "q = {q}, [{lo}, {hi})"
                );
            }
        }
    }
}

#[test]
fn exact_coprime_count_known_values_edges_and_the_largest_denominators() {
    // The whole range [0, q) holds Euler's phi(q) numerators coprime to q.
    assert_eq!(coprime_count(12, 0, 12), Ok(4));
    assert_eq!(coprime_count(1, 0, 1), Ok(1), "the fraction 0/1");
    assert_eq!(coprime_count(1, 1, 1), Ok(0));
    assert_eq!(coprime_count(7, 1, 7), Ok(6));
    assert_eq!(coprime_count(720_720, 0, 720_720), Ok(138_240));
    assert_eq!(coprime_count(999_983, 0, 999_983), Ok(999_982), "a prime");
    assert_eq!(coprime_count(1_000_000, 0, 1_000_000), Ok(400_000));
    // An empty or reversed range holds none.
    assert_eq!(coprime_count(12, 5, 5), Ok(0));
    assert_eq!(coprime_count(12, 7, 3), Ok(0));
    // No denominator of zero.
    assert_eq!(coprime_count(0, 0, 1), Err(ExactError::DivisionByZero));
}

#[test]
fn exact_distinct_prime_factors_are_ascending_and_without_repeats() {
    assert_eq!(distinct_prime_factors(1), Vec::<u64>::new());
    assert_eq!(distinct_prime_factors(0), Vec::<u64>::new());
    assert_eq!(distinct_prime_factors(12), [2, 3]);
    assert_eq!(distinct_prime_factors(64), [2]);
    assert_eq!(distinct_prime_factors(720_720), [2, 3, 5, 7, 11, 13]);
    assert_eq!(distinct_prime_factors(999_983), [999_983]);
    assert_eq!(distinct_prime_factors(1_000_000), [2, 5]);
    assert_eq!(
        distinct_prime_factors(2 * 3 * 5 * 7 * 11 * 13 * 17),
        [2, 3, 5, 7, 11, 13, 17]
    );
}

#[test]
fn exact_layout_exposes_the_length_of_a_bar_and_the_start_and_length_of_each_span() {
    let layout = layout_te();
    assert_eq!(layout.bar_length(), &num(1_157_625, 16));
    assert_eq!(layout.span_start(0), Some(&int(0)));
    assert_eq!(layout.span_start(1), Some(&num(165_375, 8)));
    assert_eq!(layout.span_start(2), Some(&num(165_375, 4)));
    assert_eq!(layout.span_length(2), Some(&num(496_125, 16)));
    assert_eq!(layout.span_start(3), None);
    assert_eq!(layout.span_length(3), None);
    assert_eq!(layout_ta().span_count(), 4);
}
