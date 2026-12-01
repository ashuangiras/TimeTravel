//! Tests for the exact-arithmetic component (BR2.3, BR4.1, NFR1.1, NFR1.2, NFR1.5).
//!
//! Written before the behaviour. The `2^127 - 1` bound is tested here, at the
//! exact-value layer, because no legal wire request can reach it.

use std::cmp::Ordering;

use timetravel_engine::exact::{ExactError, ExactFraction, FramePosition, MAX_MAGNITUDE};

fn frac(numerator: i128, denominator: i128) -> ExactFraction {
    ExactFraction::new(numerator, denominator).expect("a valid fraction")
}

fn parts(value: ExactFraction) -> (i128, i128) {
    (value.numerator(), value.denominator())
}

#[test]
fn exact_new_reduces_to_lowest_terms_with_a_positive_denominator() {
    assert_eq!(parts(frac(6, 8)), (3, 4));
    assert_eq!(parts(frac(6, -8)), (-3, 4));
    assert_eq!(parts(frac(-6, -8)), (3, 4));
    assert_eq!(parts(frac(0, 5)), (0, 1));
    assert_eq!(parts(frac(24_000, 48_000)), (1, 2));
    assert_eq!(
        ExactFraction::new(1, 0),
        Err(ExactError::DivisionByZero),
        "a zero denominator is an error value"
    );
}

#[test]
fn exact_add_subtract_multiply_divide_are_exact() {
    assert_eq!(frac(1, 3).checked_add(frac(1, 6)), Ok(frac(1, 2)));
    assert_eq!(frac(1, 2).checked_sub(frac(3, 4)), Ok(frac(-1, 4)));
    assert_eq!(frac(2, 3).checked_mul(frac(3, 4)), Ok(frac(1, 2)));
    assert_eq!(frac(1, 2).checked_div(frac(1, 4)), Ok(frac(2, 1)));
    // 60 x 48000 / 120 is the 24,000 frames of a quarter note (BR2.2).
    let quarter = frac(60 * 48_000, 1).checked_div(frac(120, 1)).unwrap();
    assert_eq!(parts(quarter), (24_000, 1));
    assert_eq!(
        frac(1, 2).checked_div(frac(0, 1)),
        Err(ExactError::DivisionByZero)
    );
}

#[test]
fn exact_compare_is_exact_and_never_overflows() {
    assert_eq!(frac(1, 3).cmp(&frac(1, 2)), Ordering::Less);
    assert_eq!(frac(2, 4).cmp(&frac(1, 2)), Ordering::Equal);
    assert_eq!(frac(-1, 2).cmp(&frac(-1, 3)), Ordering::Less);
    // Cross-multiplying these would overflow 128 bits; the comparison must not.
    let big = MAX_MAGNITUDE;
    assert_eq!(
        frac(big, big - 1).cmp(&frac(big - 1, big - 2)),
        Ordering::Less
    );
    assert_eq!(
        frac(big - 1, big).cmp(&frac(big - 2, big - 1)),
        Ordering::Greater
    );
    assert_eq!(frac(big, 1).cmp(&frac(big - 1, 1)), Ordering::Greater);
}

#[test]
fn exact_floor_and_ceiling() {
    assert_eq!(frac(7, 2).floor(), 3);
    assert_eq!(frac(7, 2).ceil(), Ok(4));
    assert_eq!(frac(-1, 2).floor(), -1);
    assert_eq!(frac(-1, 2).ceil(), Ok(0));
    assert_eq!(frac(4, 1).floor(), 4);
    assert_eq!(frac(4, 1).ceil(), Ok(4));
    assert_eq!(frac(0, 1).ceil(), Ok(0));
    // The half-open range rule (BR3.1): ceil(82687.5) = 82688.
    assert_eq!(frac(165_375, 2).ceil(), Ok(82_688));
    assert_eq!(frac(165_375, 2).floor(), 82_687);
}

#[test]
fn exact_the_127_bit_bound_is_tested_directly() {
    assert_eq!(
        MAX_MAGNITUDE,
        170_141_183_460_469_231_731_687_303_715_884_105_727
    );

    // At the bound is accepted; one beyond is refused, never rounded or wrapped.
    assert_eq!(
        ExactFraction::from_integer(MAX_MAGNITUDE).map(parts),
        Ok((MAX_MAGNITUDE, 1))
    );
    assert_eq!(
        ExactFraction::from_integer(-MAX_MAGNITUDE).map(parts),
        Ok((-MAX_MAGNITUDE, 1))
    );
    // i128::MIN has magnitude 2^127, one beyond the bound.
    assert_eq!(
        ExactFraction::from_integer(i128::MIN),
        Err(ExactError::Overflow)
    );
    assert_eq!(ExactFraction::new(i128::MIN, 1), Err(ExactError::Overflow));
    assert_eq!(ExactFraction::new(1, i128::MIN), Err(ExactError::Overflow));

    let at_bound = frac(MAX_MAGNITUDE, 1);
    let one = frac(1, 1);
    assert_eq!(at_bound.checked_add(one), Err(ExactError::Overflow));
    assert_eq!(frac(MAX_MAGNITUDE - 1, 1).checked_add(one), Ok(at_bound));
    assert_eq!(at_bound.checked_mul(frac(2, 1)), Err(ExactError::Overflow));
    assert_eq!(
        frac(-MAX_MAGNITUDE, 1).checked_sub(one),
        Err(ExactError::Overflow)
    );
    // Exactly -2^127 is one beyond the bound in magnitude.
    assert_eq!(
        frac(-MAX_MAGNITUDE, 1).checked_add(frac(-1, 1)),
        Err(ExactError::Overflow)
    );
    // A denominator beyond the bound overflows too.
    assert_eq!(
        frac(1, MAX_MAGNITUDE).checked_mul(frac(1, 2)),
        Err(ExactError::Overflow)
    );
}

#[test]
fn exact_intermediates_are_reduced_before_they_overflow() {
    let big = MAX_MAGNITUDE;
    // The raw product of numerators would overflow, the reduced result is 1.
    assert_eq!(frac(big, 1).checked_mul(frac(1, big)), Ok(frac(1, 1)));
    assert_eq!(frac(big, 3).checked_mul(frac(3, big)), Ok(frac(1, 1)));
    // x / x is 1 for any x, including at the bound.
    assert_eq!(frac(big, 7).checked_div(frac(big, 7)), Ok(frac(1, 1)));
    // x - x is 0 at the bound.
    assert_eq!(frac(big, 1).checked_sub(frac(big, 1)), Ok(frac(0, 1)));
}

#[test]
fn exact_nearest_frame_sends_halves_to_the_later_frame() {
    // The contract examples: bar 2 begins at 82,687.5, which rounds to 82,688.
    assert_eq!(frac(165_375, 2).nearest(), Ok(82_688));
    // One seventh of a beat at 120 BPM and 48 kHz is 24,000/7 = 3,428 4/7.
    assert_eq!(frac(24_000, 7).nearest(), Ok(3_429));
    // 4,134 3/8 rounds down.
    assert_eq!(frac(33_075, 8).nearest(), Ok(4_134));
    // Exact halves go to the later frame.
    assert_eq!(frac(1, 2).nearest(), Ok(1));
    assert_eq!(frac(3, 2).nearest(), Ok(2));
    assert_eq!(frac(5, 2).nearest(), Ok(3));
    assert_eq!(frac(1, 3).nearest(), Ok(0));
    assert_eq!(frac(2, 3).nearest(), Ok(1));
    assert_eq!(frac(0, 1).nearest(), Ok(0));
    assert_eq!(frac(4_800, 1).nearest(), Ok(4_800));
}

#[test]
fn exact_frame_position_holds_a_whole_frame_and_a_remainder() {
    let position = FramePosition::from_fraction(frac(24_000, 7)).unwrap();
    assert_eq!(position.frame(), 3_428);
    assert_eq!(parts(position.remainder()), (4, 7));
    assert_eq!(position.frames(), Ok(vec![3_428, 3_429]));
    assert_eq!(position.nearest_frame(), Ok(3_429));
    assert_eq!(position.to_fraction(), Ok(frac(24_000, 7)));

    let half = FramePosition::from_fraction(frac(165_375, 2)).unwrap();
    assert_eq!(half.frame(), 82_687);
    assert_eq!(parts(half.remainder()), (1, 2));
    assert_eq!(half.nearest_frame(), Ok(82_688));

    let on_frame = FramePosition::from_fraction(frac(4_800, 1)).unwrap();
    assert_eq!(on_frame.frame(), 4_800);
    assert_eq!(parts(on_frame.remainder()), (0, 1));
    assert_eq!(on_frame.frames(), Ok(vec![4_800]));
    assert_eq!(on_frame.nearest_frame(), Ok(4_800));

    assert_eq!(
        FramePosition::from_fraction(frac(-1, 2)),
        Err(ExactError::Negative),
        "a position before the origin has no whole-frame address"
    );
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

    fn small(&mut self) -> i128 {
        i128::from(self.next() % 2_000_001) - 1_000_000
    }

    fn small_positive(&mut self) -> i128 {
        i128::from(self.next() % 1_000_000) + 1
    }
}

fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn assert_lowest_terms(value: ExactFraction) {
    assert!(
        value.denominator() > 0,
        "denominator must be positive: {value:?}"
    );
    assert_eq!(
        gcd(value.numerator(), value.denominator()),
        1,
        "not in lowest terms: {value:?}"
    );
}

#[test]
fn exact_property_results_are_always_in_lowest_terms_and_correct() {
    let mut rng = Xorshift(0x9E37_79B9_7F4A_7C15);
    for _ in 0..3_000 {
        let (an, ad) = (rng.small(), rng.small_positive());
        let (bn, bd) = (rng.small(), rng.small_positive());
        let (a, b) = (frac(an, ad), frac(bn, bd));
        assert_lowest_terms(a);
        assert_lowest_terms(b);

        let sum = a.checked_add(b).unwrap();
        let difference = a.checked_sub(b).unwrap();
        let product = a.checked_mul(b).unwrap();
        for result in [sum, difference, product] {
            assert_lowest_terms(result);
        }
        // Cross-check against the textbook formulas on small values.
        assert_eq!(
            sum.numerator() * ad * bd,
            (an * bd + bn * ad) * sum.denominator()
        );
        assert_eq!(
            difference.numerator() * ad * bd,
            (an * bd - bn * ad) * difference.denominator()
        );
        assert_eq!(
            product.numerator() * ad * bd,
            an * bn * product.denominator()
        );
        if bn != 0 {
            let quotient = a.checked_div(b).unwrap();
            assert_lowest_terms(quotient);
            assert_eq!(
                quotient.checked_mul(b),
                Ok(a),
                "(a / b) x b must give back a"
            );
        }
        // Order agrees with cross-multiplication on small values.
        assert_eq!(a.cmp(&b), (an * bd).cmp(&(bn * ad)));
        // floor <= value < floor + 1
        let floor = a.floor();
        assert!(frac(floor, 1) <= a && a < frac(floor + 1, 1));
    }
}
