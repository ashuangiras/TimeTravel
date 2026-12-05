//! Tests for the exact-arithmetic component (BR2.3, BR4.1, NFR1.1, NFR1.2, NFR1.5).
//!
//! Written before the behaviour. The `2^127 - 1` bound is tested here, at the
//! exact-value layer, because no legal wire request can reach it.

use std::cmp::Ordering;

use num_rational::BigRational;
use timetravel_engine::exact::{
    ExactError, ExactFraction, FramePosition, MAX_MAGNITUDE, SplitTime,
};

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

// ---------------------------------------------------------------------------
// U2 Step 4 (BR5.1 to BR5.4, NFR1.2 to NFR1.5): the exact-value entry condition
// before the supported range widens. Written before the wide path exists; the
// wide-intermediate cases failed against U1's arithmetic (see the unit record).
// ---------------------------------------------------------------------------

/// 2^62 and 3^39 are coprime and both about 2^62, so their product still fits
/// 128 bits while a numerator of about 2^122 times either one does not.
const P: i128 = 1 << 62;
const Q: i128 = 4_052_555_153_018_976_267;

/// `(2^60 x denominator + 1) / denominator`: a fraction a little above 2^60 whose
/// numerator is about 2^122 (inside the bound) and is in lowest terms.
fn just_above_two_to_the_60(denominator: i128) -> ExactFraction {
    frac((1_i128 << 60) * denominator + 1, denominator)
}

// (a) A wide intermediate that reduces to a valid result is kept.

#[test]
fn exact_a_sum_whose_cross_products_overflow_but_whose_result_fits_is_kept() {
    // Each cross product is about 2^184, far beyond 128 bits, yet the two
    // values nearly cancel: the exact difference is 1/P - 1/Q = (Q - P)/(P x Q).
    let x = just_above_two_to_the_60(P);
    let y = just_above_two_to_the_60(Q);
    let expected = frac(Q - P, P * Q);
    assert_eq!(x.checked_sub(y), Ok(expected));
    assert_eq!(y.checked_sub(x), Ok(frac(P - Q, P * Q)));
    // The same cancellation written as a sum with the sign on the other term.
    let negative_y = frac(-y.numerator(), y.denominator());
    assert_eq!(x.checked_add(negative_y), Ok(expected));
}

#[test]
fn exact_a_sum_that_overflows_before_it_is_reduced_is_kept() {
    // (2^126 + 1)/2 twice: the unreduced numerator 2^127 + 2 is one past 128
    // bits, the reduced result 2^126 + 1 is a whole number well inside the bound.
    let half_of_odd = frac((1_i128 << 126) + 1, 2);
    assert_eq!(
        half_of_odd.checked_add(half_of_odd),
        Ok(frac((1_i128 << 126) + 1, 1))
    );
    // A difference whose second operand makes the unreduced numerator too wide.
    let negative = frac(-((1_i128 << 126) + 1), 2);
    assert_eq!(
        half_of_odd.checked_sub(negative),
        Ok(frac((1_i128 << 126) + 1, 1))
    );
}

#[test]
fn exact_products_and_quotients_reduce_across_before_they_multiply() {
    // The raw product of the numerators (2^125 x 15) is beyond 128 bits; the
    // reduced result is 10.
    let left = frac(1_i128 << 125, 3);
    let right = frac(15, 1_i128 << 124);
    assert_eq!(left.checked_mul(right), Ok(frac(10, 1)));
    assert_eq!(right.checked_mul(left), Ok(frac(10, 1)));
    // Dividing by the reciprocal is the same product.
    assert_eq!(
        left.checked_div(frac(1_i128 << 124, 15)),
        Ok(frac(10, 1)),
        "division multiplies by the reciprocal the same way"
    );
}

#[test]
fn exact_sums_reduce_by_the_common_divisor_of_the_denominators_first() {
    // Same large denominator: no scaling, and the result reduces by it.
    let d = 3 * (1_i128 << 100);
    assert_eq!(
        frac(1, d).checked_add(frac(2, d)),
        Ok(frac(1, 1_i128 << 100))
    );
    assert_eq!(
        frac(5, d).checked_sub(frac(2, d)),
        Ok(frac(1, 1_i128 << 100))
    );
    // Equal and opposite values cancel to exactly zero, never to 0/d.
    let x = just_above_two_to_the_60(P);
    assert_eq!(x.checked_sub(x), Ok(frac(0, 1)));
    assert_eq!(
        x.checked_add(frac(-x.numerator(), x.denominator())),
        Ok(frac(0, 1))
    );
}

// (b) A reduced result beyond 2^127 - 1 is refused; (c) at the bound it is
// kept and one beyond it is refused, however the intermediate was computed.

#[test]
fn exact_b_a_reduced_numerator_beyond_the_bound_is_refused_after_the_wide_step() {
    // MAX/3 + MAX/3 = 2 MAX / 3, and MAX = 2^127 - 1 is prime, so nothing
    // cancels: the reduced numerator is 2^128 - 2, beyond the bound.
    let third = frac(MAX_MAGNITUDE, 3);
    assert_eq!(third.checked_add(third), Err(ExactError::Overflow));
    // The same through a product that cannot reduce.
    assert_eq!(
        frac(MAX_MAGNITUDE, 3).checked_mul(frac(MAX_MAGNITUDE, 5)),
        Err(ExactError::Overflow)
    );
    // A reduced denominator beyond the bound: the denominators 2^100 and
    // 2^100 + 1 are coprime, so the sum's denominator is their product, about 2^200.
    assert_eq!(
        frac(1, 1_i128 << 100).checked_add(frac(1, (1_i128 << 100) + 1)),
        Err(ExactError::Overflow)
    );
}

#[test]
fn exact_c_results_exactly_at_the_bound_are_kept_and_one_beyond_is_refused() {
    // Exactly 2^127 - 1, reached by a sum whose unreduced numerator is 2^128 - 2.
    let half_of_max = frac(MAX_MAGNITUDE, 2);
    assert_eq!(
        half_of_max.checked_add(half_of_max),
        Ok(frac(MAX_MAGNITUDE, 1)),
        "the bound applies to the reduced result"
    );
    assert_eq!(
        frac(-MAX_MAGNITUDE, 2).checked_add(frac(-MAX_MAGNITUDE, 2)),
        Ok(frac(-MAX_MAGNITUDE, 1))
    );
    // Exactly 2^127 is one beyond: refused, never wrapped or rounded.
    let two_to_the_126 = frac(1_i128 << 126, 1);
    assert_eq!(
        two_to_the_126.checked_add(two_to_the_126),
        Err(ExactError::Overflow)
    );
    assert_eq!(
        frac(-(1_i128 << 126), 1).checked_add(frac(-(1_i128 << 126), 1)),
        Err(ExactError::Overflow),
        "-2^127 has magnitude one beyond the bound"
    );
    // The same boundary for a denominator: 1/2^126 x 1/2 is 1/2^127.
    assert_eq!(
        frac(1, 1_i128 << 126).checked_mul(frac(1, 2)),
        Err(ExactError::Overflow)
    );
    assert_eq!(
        frac(1, 1_i128 << 63).checked_mul(frac(1, 1_i128 << 64)),
        Err(ExactError::Overflow)
    );
    assert_eq!(
        frac(1, 1_i128 << 63).checked_mul(frac(1, 1_i128 << 63)),
        Ok(frac(1, 1_i128 << 126))
    );
    // A denominator exactly at the bound is kept: 1 / (2^127 - 1).
    assert_eq!(
        frac(1, 1).checked_div(frac(MAX_MAGNITUDE, 1)),
        Ok(frac(1, MAX_MAGNITUDE))
    );
    assert_eq!(
        frac(MAX_MAGNITUDE, 1).checked_div(frac(1, 1)),
        Ok(frac(MAX_MAGNITUDE, 1))
    );
}

// (d) EngineApi maps a boundary error from the exact layer.

#[test]
fn exact_d_engine_api_maps_a_supplied_boundary_error_to_unrepresentable_value() {
    use timetravel_contract::{ContractError, ErrorCode, decode_request, limits};
    use timetravel_engine::api::{answer_with, map_exact_error};

    const REQUEST: &str = r#"{"version":"0.1","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":1,"divisions":[5,6]}"#;
    let request = decode_request(REQUEST.as_bytes()).expect("a valid request");

    // A genuine boundary error from the exact layer travels through EngineApi.
    let boundary = frac(MAX_MAGNITUDE, 1)
        .checked_add(frac(1, 1))
        .expect_err("one beyond the bound");
    assert_eq!(boundary, ExactError::Overflow);
    let error = answer_with(&request, |_| Err(boundary)).expect_err("an error, not a result");
    assert_eq!(error, ContractError::unrepresentable_value());
    assert_eq!(error.code, ErrorCode::UnrepresentableValue);
    assert_eq!(error.rule.as_deref(), Some("exact-value-bound"));
    let limit = error.limit.as_ref().expect("the limit is named");
    assert_eq!(limit.name, "exact-integer-magnitude");
    assert_eq!(limit.value, MAX_MAGNITUDE.to_string());
    assert_eq!(limit.value, limits::EXACT_INTEGER_MAGNITUDE);
    assert_eq!(map_exact_error(boundary), error);
}

// Nearest frame (BR5.4, NFR1.5): floor(x + 1/2), exact halves to the later frame.

#[test]
fn exact_nearest_frame_is_exact_at_the_largest_values() {
    // (2^127 - 1)/2 = 2^126 - 1/2: an exact half goes to the later whole number.
    assert_eq!(
        frac(MAX_MAGNITUDE, 2).nearest(),
        Ok(1_i128 << 126),
        "an exact half at the bound goes up"
    );
    assert_eq!(frac(MAX_MAGNITUDE, 1).nearest(), Ok(MAX_MAGNITUDE));
    // Just below and just above a half, at a huge denominator.
    let d = (1_i128 << 126) + 1; // odd, so a/d is never exactly a half
    assert_eq!(frac((d - 1) / 2, d).nearest(), Ok(0), "just under a half");
    assert_eq!(frac((d + 1) / 2, d).nearest(), Ok(1), "just over a half");
    // The nearest frame is not the range rule: ceil(82,687.5) and nearest agree
    // here only because the half goes up; 24,000/7 shows they differ.
    assert_eq!(frac(165_375, 2).ceil(), Ok(82_688));
    assert_eq!(frac(165_375, 2).nearest(), Ok(82_688));
    assert_eq!(frac(24_000, 7).ceil(), Ok(3_429));
    assert_eq!(frac(33_075, 8).ceil(), Ok(4_135));
    assert_eq!(frac(33_075, 8).nearest(), Ok(4_134));
}

#[test]
fn exact_the_wide_path_is_forced_only_by_the_harness_feature() {
    // Off in every shipped build; the whole suite also runs with it on and must
    // give the same results (NFR3.5).
    assert_eq!(
        timetravel_engine::exact::WIDE_FORCED,
        cfg!(feature = "force-wide")
    );
}

// The wide path never divides by zero (NFR1.3): zero operands in every position
// give a value or a named error, never a panic.

#[test]
fn exact_zero_operands_never_fault_in_any_operation() {
    let zero = frac(0, 1);
    let wide_values = [
        frac(MAX_MAGNITUDE, 1),
        frac(-MAX_MAGNITUDE, 1),
        frac(1, MAX_MAGNITUDE),
        frac(MAX_MAGNITUDE, 2),
        just_above_two_to_the_60(P),
        just_above_two_to_the_60(Q),
        zero,
    ];
    for value in wide_values {
        assert_eq!(value.checked_add(zero), Ok(value));
        assert_eq!(zero.checked_add(value), Ok(value));
        assert_eq!(value.checked_sub(zero), Ok(value));
        assert_eq!(value.checked_mul(zero), Ok(zero));
        assert_eq!(zero.checked_mul(value), Ok(zero));
        assert_eq!(value.checked_sub(value), Ok(zero));
        if value.is_zero() {
            assert_eq!(value.checked_div(value), Err(ExactError::DivisionByZero));
        } else {
            assert_eq!(zero.checked_div(value), Ok(zero));
            assert_eq!(value.checked_div(value), Ok(frac(1, 1)));
        }
        assert_eq!(value.checked_div(zero), Err(ExactError::DivisionByZero));
    }
}

// Every operation agrees with an independent exact model: when the reduced
// result fits the bound the engine returns it, and when it does not the engine
// returns Overflow (never a wrong value, never a panic).

/// The reference value as engine parts, when it fits the bound.
fn fits(value: &BigRational) -> Option<(i128, i128)> {
    let numerator: i128 = value.numer().to_string().parse().ok()?;
    let denominator: i128 = value.denom().to_string().parse().ok()?;
    (numerator != i128::MIN && denominator != i128::MIN).then_some((numerator, denominator))
}

fn reference(value: ExactFraction) -> BigRational {
    BigRational::new(value.numerator().into(), value.denominator().into())
}

impl Xorshift {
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

    fn below_bits(&mut self, bits: u32) -> i128 {
        i128::from(self.next() >> (64 - bits)) | 1
    }
}

/// A pair of fractions chosen so that wide intermediates are common: some are
/// random wide values, some nearly cancel, and some share large factors.
fn wide_pair(rng: &mut Xorshift, style: u64) -> (ExactFraction, ExactFraction) {
    match style % 3 {
        0 => (
            frac(rng.wide(), rng.wide().abs().max(1)),
            frac(rng.wide(), rng.wide().abs().max(1)),
        ),
        1 => {
            let (p, q) = (rng.below_bits(62), rng.below_bits(62));
            let a = rng.below_bits(59);
            let (r, s) = (rng.below_bits(8), rng.below_bits(8));
            let sign = if rng.next().is_multiple_of(2) { 1 } else { -1 };
            (frac(a * p + r, p), frac(sign * (a * q + s), q))
        }
        _ => {
            let f: Vec<i128> = (0..5).map(|_| rng.below_bits(42)).collect();
            (frac(f[0] * f[1], f[2]), frac(f[2] * f[3], f[1] * f[4]))
        }
    }
}

#[test]
fn exact_property_wide_operations_match_an_independent_exact_model() {
    let mut rng = Xorshift(0x2545_F491_4F6C_DD1D);
    let (mut kept, mut refused) = (0_u32, 0_u32);
    for round in 0..6_000_u64 {
        let (a, b) = wide_pair(&mut rng, round);
        let (ra, rb) = (reference(a), reference(b));
        let mut cases = vec![
            ("add", a.checked_add(b), &ra + &rb),
            ("sub", a.checked_sub(b), &ra - &rb),
            ("mul", a.checked_mul(b), &ra * &rb),
        ];
        if !b.is_zero() {
            cases.push(("div", a.checked_div(b), &ra / &rb));
        }
        for (name, actual, expected) in cases {
            match fits(&expected) {
                Some((n, d)) => {
                    kept += 1;
                    assert_eq!(
                        actual.map(parts),
                        Ok((n, d)),
                        "{name}({a:?}, {b:?}) must keep a result that fits"
                    );
                }
                None => {
                    refused += 1;
                    assert_eq!(
                        actual,
                        Err(ExactError::Overflow),
                        "{name}({a:?}, {b:?}) must refuse a result beyond the bound"
                    );
                }
            }
        }
        // Order is exact on the same wide values.
        assert_eq!(a.cmp(&b), ra.cmp(&rb), "cmp({a:?}, {b:?})");
    }
    assert!(kept > 5_000, "the model keeps many results ({kept})");
    assert!(refused > 500, "the model refuses many results ({refused})");
}

// ---------------------------------------------------------------------------
// The split time (contract 0.2, decision D4): a whole frame and a remainder in
// [0, 1) kept apart, so a time whose single fraction has a numerator beyond the
// bound is kept whenever its reduced parts fit. Tested at the bound, one beyond
// it, and against the independent model; the whole suite also runs with the
// wide path forced and must give the same results.
// ---------------------------------------------------------------------------

/// The model's split of a non-negative value: the floor and the remainder, when
/// both fit the bound (the whole frame in an `i128`, the remainder's parts too).
fn split_reference(value: &BigRational) -> Option<(i128, (i128, i128))> {
    let floor = value.floor();
    let remainder = value - &floor;
    let whole: i128 = floor.to_integer().to_string().parse().ok()?;
    (whole != i128::MIN).then_some(())?;
    Some((whole, fits(&remainder)?))
}

fn split_parts(time: SplitTime) -> (i128, (i128, i128)) {
    (time.whole(), parts(time.remainder()))
}

fn non_negative(value: ExactFraction) -> ExactFraction {
    frac(value.numerator().abs(), value.denominator())
}

#[test]
fn exact_split_time_keeps_whole_and_remainder_apart() {
    let time = SplitTime::from_fraction(frac(24_000, 7)).expect("a non-negative value");
    assert_eq!(split_parts(time), (3_428, (4, 7)));
    assert_eq!(time.frames(), Ok(vec![3_428, 3_429]));
    assert_eq!(time.nearest_frame(), Ok(3_429));
    // The same numbers as the frame position of the same value.
    let position = FramePosition::from_fraction(frac(24_000, 7)).expect("non-negative");
    assert_eq!(time.position(), position);
    // A value on a frame has remainder 0/1 and one frame.
    let on_frame = SplitTime::from_fraction(frac(48_000, 1)).expect("non-negative");
    assert_eq!(split_parts(on_frame), (48_000, (0, 1)));
    assert_eq!(on_frame.frames(), Ok(vec![48_000]));
    // The constructor carries a remainder of 1 or more into the whole frame.
    assert_eq!(
        SplitTime::new(10, frac(7, 2)).map(split_parts),
        Ok((13, (1, 2)))
    );
    // A time before the origin has no whole-frame address.
    assert_eq!(
        SplitTime::from_fraction(frac(-1, 2)),
        Err(ExactError::Negative)
    );
    assert_eq!(SplitTime::new(-1, frac(1, 2)), Err(ExactError::Negative));
    assert_eq!(SplitTime::new(1, frac(-1, 2)), Err(ExactError::Negative));
}

#[test]
fn exact_split_time_keeps_a_sum_whose_single_fraction_is_beyond_the_bound() {
    // Bar 1,000,000 at 0.000001 BPM and 1 MHz plus 1/(10^19 + 51) of a span: the
    // start is 239,999,760,000,000,000,000 frames, and as one fraction the sum
    // has a 40-digit numerator, beyond 2^127 - 1.
    let start = frac(239_999_760_000_000_000_000, 1);
    let step = frac(1, 10_000_000_000_000_000_051)
        .checked_mul(frac(60_000_000_000_000, 1))
        .expect("the step fits");
    assert_eq!(
        start.checked_add(step),
        Err(ExactError::Overflow),
        "as one fraction the sum is refused"
    );
    let time = SplitTime::from_fraction(start)
        .and_then(|whole| whole.plus(SplitTime::from_fraction(step)?))
        .expect("kept as whole and remainder");
    assert_eq!(
        split_parts(time),
        (
            239_999_760_000_000_000_000,
            (60_000_000_000_000, 10_000_000_000_000_000_051)
        )
    );
}

#[test]
fn exact_split_time_product_is_kept_when_only_the_single_fraction_is_beyond_the_bound() {
    // (2^126 / (2^127 - 1)) x 2^60: the reduced product has a numerator of 2^186,
    // beyond the bound, yet its whole frame and remainder both fit.
    let left = frac(1_i128 << 126, MAX_MAGNITUDE);
    let right = frac(1_i128 << 60, 1);
    assert_eq!(left.checked_mul(right), Err(ExactError::Overflow));
    let model = reference(left) * reference(right);
    let expected = split_reference(&model).expect("the parts fit");
    assert_eq!(
        SplitTime::from_product(left, right).map(split_parts),
        Ok(expected)
    );
    assert_eq!(
        expected.1.1, MAX_MAGNITUDE,
        "the denominator is at the bound"
    );
}

#[test]
fn exact_split_time_sum_of_remainders_that_carries_past_the_bound() {
    // Two remainders of (2^127 - 2)/(2^127 - 1): their sum as one fraction has the
    // numerator 2^128 - 4, beyond the bound, yet it is 1 and (2^127 - 3)/(2^127 - 1).
    let almost_one = frac(MAX_MAGNITUDE - 1, MAX_MAGNITUDE);
    assert_eq!(
        almost_one.checked_add(almost_one),
        Err(ExactError::Overflow)
    );
    let one = SplitTime::new(0, almost_one).expect("a remainder");
    assert_eq!(
        one.plus(one).map(split_parts),
        Ok((1, (MAX_MAGNITUDE - 2, MAX_MAGNITUDE)))
    );
}

#[test]
fn exact_split_time_is_refused_only_when_a_reduced_part_is_beyond_the_bound() {
    // The whole frame at the bound is kept, one beyond is refused.
    let at_bound = SplitTime::new(MAX_MAGNITUDE, frac(0, 1)).expect("at the bound");
    assert_eq!(at_bound.frames(), Ok(vec![MAX_MAGNITUDE]));
    assert_eq!(
        at_bound.plus(SplitTime::new(1, frac(0, 1)).expect("one")),
        Err(ExactError::Overflow)
    );
    assert_eq!(
        SplitTime::from_product(frac(MAX_MAGNITUDE, 1), frac(2, 1)),
        Err(ExactError::Overflow)
    );
    // The later frame of a time between frames at the bound is beyond it.
    let between = SplitTime::new(MAX_MAGNITUDE, frac(1, 2)).expect("a time");
    assert_eq!(between.frames(), Err(ExactError::Overflow));
    assert_eq!(between.nearest_frame(), Err(ExactError::Overflow));
    // A remainder whose reduced denominator would be beyond the bound is refused:
    // 1/p + 1/q with p and q large and coprime.
    let p = (1_i128 << 100) + 7;
    let q = (1_i128 << 99) + 5;
    let (left, right) = (
        SplitTime::new(0, frac(1, p)).expect("a remainder"),
        SplitTime::new(0, frac(1, q)).expect("a remainder"),
    );
    assert_eq!(left.plus(right), Err(ExactError::Overflow));
    // The seconds of a time: the reduced result is judged, not the intermediate.
    let time = SplitTime::new(MAX_MAGNITUDE - 1, frac(1, 3)).expect("a time");
    assert_eq!(time.seconds(1).map(parts), Err(ExactError::Overflow));
    assert_eq!(
        SplitTime::new(MAX_MAGNITUDE, frac(0, 1))
            .expect("a time")
            .seconds(1)
            .map(parts),
        Ok((MAX_MAGNITUDE, 1))
    );
    assert_eq!(
        SplitTime::new(1_i128 << 126, frac(0, 1))
            .expect("a time")
            .seconds(1 << 40)
            .map(parts),
        Ok((1_i128 << 86, 1))
    );
    assert_eq!(
        SplitTime::new(5, frac(0, 1)).expect("a time").seconds(0),
        Err(ExactError::DivisionByZero)
    );
    assert_eq!(
        SplitTime::new(5, frac(0, 1)).expect("a time").scaled(1, 0),
        Err(ExactError::DivisionByZero)
    );
}

#[test]
fn exact_split_time_scaled_to_another_rate_is_exact() {
    // 24,000/7 frames at 48 kHz re-expressed at 44.1 kHz and back.
    let time = SplitTime::from_fraction(frac(24_000, 7)).expect("non-negative");
    let at_44_100 = time.scaled(44_100, 48_000).expect("fits");
    assert_eq!(split_parts(at_44_100), (3_150, (0, 1)));
    let back = at_44_100.scaled(48_000, 44_100).expect("fits");
    assert_eq!(back, time, "the round trip is exact");
    // At its own rate a time comes back exactly, even when whole x denominator
    // would not fit one 128-bit integer.
    let wide = SplitTime::new(
        239_999_760_000_000_000_000,
        frac(60_000_000_000_000, 10_000_000_000_000_000_051),
    )
    .expect("a time");
    assert_eq!(wide.scaled(1_000_000, 1_000_000), Ok(wide));
    // Seconds: (24,000/7)/48,000 = 1/14.
    assert_eq!(time.seconds(48_000).map(parts), Ok((1, 14)));
}

/// The model's `a x numerator / denominator`.
fn scaled_reference(value: &BigRational, numerator: u64, denominator: u64) -> BigRational {
    value * BigRational::new(numerator.into(), denominator.into())
}

/// Counts how many model results the engine kept and how many it refused.
#[derive(Default)]
struct Tally {
    kept: u32,
    refused: u32,
}

impl Tally {
    fn split(
        &mut self,
        name: &str,
        actual: Result<SplitTime, ExactError>,
        expected: Option<(i128, (i128, i128))>,
    ) {
        match expected {
            Some(expected) => {
                self.kept += 1;
                assert_eq!(actual.map(split_parts), Ok(expected), "{name}");
            }
            None => {
                self.refused += 1;
                assert_eq!(actual, Err(ExactError::Overflow), "{name}");
            }
        }
    }

    fn fraction(
        &mut self,
        name: &str,
        actual: Result<ExactFraction, ExactError>,
        expected: Option<(i128, i128)>,
    ) {
        match expected {
            Some(expected) => {
                self.kept += 1;
                assert_eq!(actual.map(parts), Ok(expected), "{name}");
            }
            None => {
                self.refused += 1;
                assert_eq!(actual, Err(ExactError::Overflow), "{name}");
            }
        }
    }
}

#[test]
fn exact_property_split_time_matches_an_independent_exact_model() {
    let mut rng = Xorshift(0x1B87_3593_CC9E_2D51);
    let mut tally = Tally::default();
    for round in 0..4_000_u64 {
        let (a, b) = wide_pair(&mut rng, round);
        let (a, b) = (non_negative(a), non_negative(b));
        let (ra, rb) = (reference(a), reference(b));
        let (ta, tb) = (SplitTime::from_fraction(a), SplitTime::from_fraction(b));
        let (ta, tb) = (ta.expect("non-negative"), tb.expect("non-negative"));

        tally.split(
            &format!("product({a:?}, {b:?})"),
            SplitTime::from_product(a, b),
            split_reference(&(&ra * &rb)),
        );
        tally.split(
            &format!("plus({a:?}, {b:?})"),
            ta.plus(tb),
            split_reference(&(&ra + &rb)),
        );
        let shift = |rng: &mut Xorshift, base: u64| (rng.next() >> (base + rng.next() % 30)).max(1);
        let (divisor, numerator, denominator) = (
            shift(&mut rng, 24),
            shift(&mut rng, 30),
            shift(&mut rng, 30),
        );
        tally.split(
            &format!("scaled({a:?}, {numerator}, {denominator})"),
            ta.scaled(numerator, denominator),
            split_reference(&scaled_reference(&ra, numerator, denominator)),
        );
        // Seconds are one reduced fraction: the model's value, or a refusal.
        tally.fraction(
            &format!("seconds({a:?}, {divisor})"),
            ta.seconds(divisor),
            fits(&scaled_reference(&ra, 1, divisor)),
        );
    }
    let (kept, refused) = (tally.kept, tally.refused);
    assert!(kept > 8_000, "the model keeps many results ({kept})");
    assert!(refused > 500, "the model refuses many results ({refused})");
}
