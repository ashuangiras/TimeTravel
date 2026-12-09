//! The failure conditions of `timetravel-exact`, one assertion or small test per
//! row of the two tables in the Code Generation plan (`Num` and `ExactFraction`).
//!
//! Two different things can make an operation return `Err`, and this file keeps
//! them apart:
//!
//! - an **operation fault**: a division by zero, or a negative operand where the
//!   operation needs a positive one. It does not depend on size;
//! - the **reduced-result size bound** (`MAX_MAGNITUDE`, `2^127 - 1`): applied only
//!   where a value becomes a bounded output, never to an intermediate. A wide
//!   intermediate alone never refuses.
//!
//! Written before the behaviour, in Step 2 of B5: the crate does not exist until
//! Step 4, so this file is not compiled by the workspace until then.

use timetravel_exact::{ExactError, ExactFraction, MAX_MAGNITUDE, Num};

fn frac(numerator: i128, denominator: i128) -> ExactFraction {
    ExactFraction::new(numerator, denominator).expect("a valid fraction")
}

fn parts(value: ExactFraction) -> (i128, i128) {
    (value.numerator(), value.denominator())
}

fn num(numerator: i128, denominator: i128) -> Num {
    Num::from_fraction(frac(numerator, denominator))
}

fn int(value: i128) -> Num {
    Num::from_integer(value)
}

fn ok(result: Result<Num, ExactError>) -> Num {
    result.expect("an exact result")
}

/// `2^129 - 4`: beyond the bound, as one whole number.
fn wide() -> Num {
    ok(int(i128::MAX).times(&int(4)))
}

/// `2^127`, one past the bound.
fn one_past() -> Num {
    ok(int(MAX_MAGNITUDE).plus(&int(1)))
}

/// Values at and beyond the edges: zero, small, at the bound, past it on either
/// side, a wide denominator.
fn corners() -> Vec<(&'static str, Num)> {
    vec![
        ("zero", int(0)),
        ("one", int(1)),
        ("minus one", int(-1)),
        ("a third", num(1, 3)),
        ("minus a third", num(-1, 3)),
        ("the bound", int(MAX_MAGNITUDE)),
        ("minus the bound", int(-MAX_MAGNITUDE)),
        ("i128::MIN", int(i128::MIN)),
        ("wide", wide()),
        ("minus wide", ok(wide().negated())),
        ("one over the bound", num(1, MAX_MAGNITUDE)),
        ("one over 2^127", ok(int(1).divided_by(&one_past()))),
    ]
}

// --- Num: infallible operations --------------------------------------------------------

#[test]
fn num_from_integer_from_fraction_compare_is_zero_and_is_negative_cannot_fail() {
    // `from_integer` takes the whole i128 range, including -2^127.
    assert!(int(i128::MIN).is_negative());
    assert!(!int(i128::MIN).is_zero());
    assert!(!int(i128::MAX).is_negative());
    assert!(!wide().is_zero());
    assert!(!wide().is_negative());
    assert!(ok(wide().negated()).is_negative());
    assert!(!num(MAX_MAGNITUDE, 1).is_zero());
    // `compare` is exact across the small and wide forms and never overflows.
    assert_eq!(wide().compare(&int(i128::MAX)), std::cmp::Ordering::Greater);
    assert_eq!(
        int(i128::MIN).compare(&int(-MAX_MAGNITUDE)),
        std::cmp::Ordering::Less
    );
    assert_eq!(wide().compare(&wide()), std::cmp::Ordering::Equal);
    assert_eq!(
        ok(wide().negated()).compare(&int(i128::MIN)),
        std::cmp::Ordering::Less
    );
    // The same value built two ways compares equal.
    assert_eq!(
        one_past().compare(&ok(int(1 << 126).times(&int(2)))),
        std::cmp::Ordering::Equal
    );
}

// --- Num: plus, minus, times, negated, floor, ceil: no input fails -------------------

#[test]
fn num_plus_minus_and_times_never_return_an_error_for_any_pair_of_corner_inputs() {
    for (left_name, left) in corners() {
        for (right_name, right) in corners() {
            assert!(left.plus(&right).is_ok(), "{left_name} + {right_name}");
            assert!(left.minus(&right).is_ok(), "{left_name} - {right_name}");
            assert!(left.times(&right).is_ok(), "{left_name} x {right_name}");
        }
    }
}

#[test]
fn num_a_wide_intermediate_is_kept_and_only_to_fraction_refuses_it() {
    let product = ok(int(i128::MAX).times(&int(4)));
    assert_eq!(
        product.to_string(),
        "680564733841876926926749214863536422908/1"
    );
    assert_eq!(product.to_fraction().err(), Some(ExactError::Overflow));
    // Addition, subtraction and multiplication all keep a value beyond the bound.
    assert_eq!(
        ok(int(i128::MAX).plus(&int(1))).to_string(),
        "170141183460469231731687303715884105728/1"
    );
    assert_eq!(
        ok(int(i128::MIN).plus(&int(i128::MIN))).to_string(),
        "-340282366920938463463374607431768211456/1"
    );
    assert_eq!(
        ok(int(-MAX_MAGNITUDE).minus(&int(2))).to_string(),
        "-170141183460469231731687303715884105729/1"
    );
    // Taking it back inside the bound makes it an output that fits again.
    let back = ok(product.minus(&int(i128::MAX)));
    assert_eq!(
        back.to_string(),
        "510423550381407695195061911147652317181/1"
    );
    assert_eq!(
        ok(back.divided_by(&int(3))).to_fraction().map(parts),
        Ok((MAX_MAGNITUDE, 1))
    );
}

#[test]
fn num_negated_floor_and_ceil_never_return_an_error_for_any_corner_input() {
    for (name, value) in corners() {
        assert!(value.negated().is_ok(), "negated {name}");
        assert!(value.floor().is_ok(), "floor {name}");
        assert!(value.ceil().is_ok(), "ceil {name}");
    }
    // The cases a 128-bit path could not finish are finished exactly.
    assert_eq!(
        ok(int(i128::MIN).negated()).to_string(),
        "170141183460469231731687303715884105728/1"
    );
    assert_eq!(
        ok(int(i128::MIN).floor()).to_string(),
        "-170141183460469231731687303715884105728/1"
    );
    assert_eq!(
        ok(int(i128::MIN).ceil()).to_string(),
        "-170141183460469231731687303715884105728/1"
    );
    let tiny = ok(int(1).divided_by(&one_past()));
    assert_eq!(ok(tiny.floor()).to_string(), "0/1");
    assert_eq!(ok(tiny.ceil()).to_string(), "1/1");
    let minus_tiny = ok(tiny.negated());
    assert_eq!(ok(minus_tiny.floor()).to_string(), "-1/1");
    assert_eq!(ok(minus_tiny.ceil()).to_string(), "0/1");
    assert_eq!(ok(wide().floor()).to_string(), wide().to_string());
}

// --- Num: divided_by ---------------------------------------------------------------

#[test]
fn num_divided_by_zero_is_division_by_zero_and_is_checked_before_anything_else() {
    let zero = int(0);
    let wide_zero = ok(wide().minus(&wide()));
    assert!(wide_zero.is_zero());
    for (name, dividend) in corners() {
        assert_eq!(
            dividend.divided_by(&zero).err(),
            Some(ExactError::DivisionByZero),
            "{name} / 0"
        );
        assert_eq!(
            dividend.divided_by(&wide_zero).err(),
            Some(ExactError::DivisionByZero),
            "{name} / a zero reached from a wide value"
        );
    }
    // Zero over zero is still the division fault, not a zero.
    assert_eq!(
        zero.divided_by(&zero).err(),
        Some(ExactError::DivisionByZero)
    );
}

#[test]
fn num_divided_by_a_nonzero_value_never_fails_whatever_the_size() {
    for (dividend_name, dividend) in corners() {
        for (divisor_name, divisor) in corners() {
            if divisor.is_zero() {
                continue;
            }
            assert!(
                dividend.divided_by(&divisor).is_ok(),
                "{dividend_name} / {divisor_name}"
            );
        }
    }
    // A wide divisor: 1 / (2^129 - 4) is exact, and its denominator is beyond the bound.
    let tiny = ok(int(1).divided_by(&wide()));
    assert_eq!(
        tiny.to_string(),
        "1/680564733841876926926749214863536422908"
    );
    assert_eq!(tiny.to_fraction().err(), Some(ExactError::Overflow));
}

// --- Num: gcd and lcm ----------------------------------------------------------------

#[test]
fn num_gcd_and_lcm_refuse_a_negative_operand_first_even_when_the_other_is_zero() {
    let negatives = [int(-1), num(-1, 2), int(i128::MIN), ok(wide().negated())];
    let others = [int(0), int(5), num(1, 3), wide()];
    for negative in &negatives {
        for other in &others {
            assert_eq!(
                negative.gcd(other).err(),
                Some(ExactError::Negative),
                "gcd({negative}, {other})"
            );
            assert_eq!(
                other.gcd(negative).err(),
                Some(ExactError::Negative),
                "gcd({other}, {negative})"
            );
            assert_eq!(
                negative.lcm(other).err(),
                Some(ExactError::Negative),
                "lcm({negative}, {other})"
            );
            assert_eq!(
                other.lcm(negative).err(),
                Some(ExactError::Negative),
                "lcm({other}, {negative})"
            );
        }
    }
    assert_eq!(int(-1).gcd(&int(-2)).err(), Some(ExactError::Negative));
}

#[test]
fn num_gcd_and_lcm_refuse_zero_with_division_by_zero() {
    let zero = int(0);
    let wide_zero = ok(wide().minus(&wide()));
    for value in [int(5), num(1, 3), wide()] {
        assert_eq!(zero.gcd(&value).err(), Some(ExactError::DivisionByZero));
        assert_eq!(value.gcd(&zero).err(), Some(ExactError::DivisionByZero));
        assert_eq!(zero.lcm(&value).err(), Some(ExactError::DivisionByZero));
        assert_eq!(value.lcm(&zero).err(), Some(ExactError::DivisionByZero));
        assert_eq!(
            wide_zero.gcd(&value).err(),
            Some(ExactError::DivisionByZero)
        );
        assert_eq!(
            value.lcm(&wide_zero).err(),
            Some(ExactError::DivisionByZero)
        );
    }
    assert_eq!(zero.gcd(&zero).err(), Some(ExactError::DivisionByZero));
    assert_eq!(zero.lcm(&zero).err(), Some(ExactError::DivisionByZero));
}

#[test]
fn num_gcd_and_lcm_are_never_refused_for_size() {
    // 2^129 - 4 = 4 x (2^127 - 1) and 2^130 - 8 = 8 x (2^127 - 1).
    let a = wide();
    let b = ok(int(i128::MAX).times(&int(8)));
    let gcd = ok(a.gcd(&b));
    let lcm = ok(a.lcm(&b));
    assert_eq!(gcd.to_string(), "680564733841876926926749214863536422908/1");
    assert_eq!(
        lcm.to_string(),
        "1361129467683753853853498429727072845816/1"
    );
    // Only an output judged by `to_fraction` is refused.
    assert_eq!(gcd.to_fraction().err(), Some(ExactError::Overflow));
    assert_eq!(lcm.to_fraction().err(), Some(ExactError::Overflow));
    // Two positive operands at the edges: no error of any kind.
    for left in [
        int(i128::MAX),
        wide(),
        num(1, MAX_MAGNITUDE),
        ok(int(1).divided_by(&one_past())),
    ] {
        for right in [int(1), int(i128::MAX), wide(), num(1, MAX_MAGNITUDE)] {
            assert!(left.gcd(&right).is_ok(), "gcd({left}, {right})");
            assert!(left.lcm(&right).is_ok(), "lcm({left}, {right})");
        }
    }
}

// --- Num: to_fraction, the only size refusal --------------------------------------------

#[test]
fn num_to_fraction_is_overflow_when_a_reduced_part_exceeds_the_bound() {
    // The numerator.
    assert_eq!(one_past().to_fraction().err(), Some(ExactError::Overflow));
    assert_eq!(
        int(i128::MIN).to_fraction().err(),
        Some(ExactError::Overflow)
    );
    assert_eq!(wide().to_fraction().err(), Some(ExactError::Overflow));
    assert_eq!(
        ok(wide().negated()).to_fraction().err(),
        Some(ExactError::Overflow)
    );
    // The denominator.
    let tiny = ok(int(1).divided_by(&one_past()));
    assert_eq!(tiny.to_fraction().err(), Some(ExactError::Overflow));
    let third_of_a_bound_step = ok(num(1, MAX_MAGNITUDE).times(&num(1, 3)));
    assert_eq!(
        third_of_a_bound_step.to_fraction().err(),
        Some(ExactError::Overflow)
    );
}

#[test]
fn num_to_fraction_is_ok_at_the_bound_and_when_only_the_intermediate_was_wide() {
    assert_eq!(
        int(MAX_MAGNITUDE).to_fraction().map(parts),
        Ok((MAX_MAGNITUDE, 1))
    );
    assert_eq!(
        int(-MAX_MAGNITUDE).to_fraction().map(parts),
        Ok((-MAX_MAGNITUDE, 1))
    );
    assert_eq!(
        num(1, MAX_MAGNITUDE).to_fraction().map(parts),
        Ok((1, MAX_MAGNITUDE))
    );
    // (2^129 - 4) / 8 = (2^127 - 1) / 2: the intermediate was beyond the bound, the reduced result fits.
    let reduced = ok(wide().divided_by(&int(8)));
    assert_eq!(reduced.to_fraction().map(parts), Ok((MAX_MAGNITUDE, 2)));
    // 2^127 - 1 again, reached through 2^127.
    let back = ok(one_past().minus(&int(1)));
    assert_eq!(back.to_fraction().map(parts), Ok((MAX_MAGNITUDE, 1)));
    // A product and its quotient cancel exactly.
    let there = ok(int(MAX_MAGNITUDE).times(&int(MAX_MAGNITUDE)));
    assert_eq!(there.to_fraction().err(), Some(ExactError::Overflow));
    let and_back = ok(there.divided_by(&int(MAX_MAGNITUDE)));
    assert_eq!(and_back.to_fraction().map(parts), Ok((MAX_MAGNITUDE, 1)));
}

// --- ExactFraction: new and from_integer ------------------------------------------------

#[test]
fn fraction_new_is_division_by_zero_for_a_zero_denominator_and_checked_first() {
    assert_eq!(
        ExactFraction::new(1, 0).err(),
        Some(ExactError::DivisionByZero)
    );
    assert_eq!(
        ExactFraction::new(0, 0).err(),
        Some(ExactError::DivisionByZero)
    );
    assert_eq!(
        ExactFraction::new(-5, 0).err(),
        Some(ExactError::DivisionByZero)
    );
    // The zero denominator wins over a numerator of magnitude 2^127.
    assert_eq!(
        ExactFraction::new(i128::MIN, 0).err(),
        Some(ExactError::DivisionByZero)
    );
}

#[test]
fn fraction_new_is_overflow_for_a_component_of_magnitude_two_to_the_127() {
    assert_eq!(
        ExactFraction::new(i128::MIN, 1).err(),
        Some(ExactError::Overflow)
    );
    assert_eq!(
        ExactFraction::new(1, i128::MIN).err(),
        Some(ExactError::Overflow)
    );
    assert_eq!(
        ExactFraction::new(i128::MIN, i128::MIN).err(),
        Some(ExactError::Overflow)
    );
    // The component itself is refused, even where it would reduce to something small.
    assert_eq!(
        ExactFraction::new(i128::MIN, 2).err(),
        Some(ExactError::Overflow)
    );
    // At the bound itself, in either sign and either place, it is accepted.
    assert_eq!(
        ExactFraction::new(MAX_MAGNITUDE, 1).map(parts),
        Ok((MAX_MAGNITUDE, 1))
    );
    assert_eq!(
        ExactFraction::new(-MAX_MAGNITUDE, 1).map(parts),
        Ok((-MAX_MAGNITUDE, 1))
    );
    assert_eq!(
        ExactFraction::new(1, MAX_MAGNITUDE).map(parts),
        Ok((1, MAX_MAGNITUDE))
    );
    assert_eq!(
        ExactFraction::new(1, -MAX_MAGNITUDE).map(parts),
        Ok((-1, MAX_MAGNITUDE))
    );
}

#[test]
fn fraction_from_integer_is_overflow_only_for_i128_min() {
    assert_eq!(
        ExactFraction::from_integer(i128::MIN).err(),
        Some(ExactError::Overflow)
    );
    assert_eq!(
        ExactFraction::from_integer(MAX_MAGNITUDE).map(parts),
        Ok((MAX_MAGNITUDE, 1))
    );
    assert_eq!(
        ExactFraction::from_integer(-MAX_MAGNITUDE).map(parts),
        Ok((-MAX_MAGNITUDE, 1))
    );
    assert_eq!(ExactFraction::from_integer(0).map(parts), Ok((0, 1)));
}

// --- ExactFraction: checked_add, checked_sub, checked_mul, checked_div ------------------

#[test]
fn fraction_checked_add_sub_and_mul_are_overflow_when_the_reduced_result_is_beyond_the_bound() {
    let max = frac(MAX_MAGNITUDE, 1);
    assert_eq!(
        max.checked_add(frac(1, 1)).err(),
        Some(ExactError::Overflow)
    );
    assert_eq!(max.checked_add(max).err(), Some(ExactError::Overflow));
    assert_eq!(
        frac(-MAX_MAGNITUDE, 1).checked_sub(frac(1, 1)).err(),
        Some(ExactError::Overflow)
    );
    assert_eq!(
        max.checked_sub(frac(-1, 1)).err(),
        Some(ExactError::Overflow)
    );
    assert_eq!(
        max.checked_mul(frac(2, 1)).err(),
        Some(ExactError::Overflow)
    );
    assert_eq!(
        frac(1, MAX_MAGNITUDE).checked_mul(frac(1, 2)).err(),
        Some(ExactError::Overflow)
    );
    // Where the sum's numerator is beyond the bound and does not reduce: 5 x MAX / 6.
    assert_eq!(
        frac(MAX_MAGNITUDE, 2)
            .checked_add(frac(MAX_MAGNITUDE, 3))
            .err(),
        Some(ExactError::Overflow)
    );
    // Where the denominator is beyond the bound and does not reduce: 1 / (2 x MAX).
    assert_eq!(
        frac(1, MAX_MAGNITUDE).checked_add(frac(1, 2)).err(),
        Some(ExactError::Overflow)
    );
}

#[test]
fn fraction_checked_add_and_sub_keep_a_result_that_fits_when_an_intermediate_was_wide() {
    // (2^126 + 1)/2 twice: the unreduced numerator is beyond 128 bits, the reduced result is 2^126 + 1.
    let half_of_odd = frac((1_i128 << 126) + 1, 2);
    assert_eq!(
        half_of_odd.checked_add(half_of_odd).map(parts),
        Ok(((1_i128 << 126) + 1, 1))
    );
    assert_eq!(
        half_of_odd
            .checked_sub(frac(-((1_i128 << 126) + 1), 2))
            .map(parts),
        Ok(((1_i128 << 126) + 1, 1))
    );
    // Two values just above 2^60 whose cross products are about 2^184 and nearly cancel.
    let p = 1_i128 << 62;
    let q = 4_052_555_153_018_976_267_i128;
    let x = frac((1_i128 << 60) * p + 1, p);
    let y = frac((1_i128 << 60) * q + 1, q);
    assert_eq!(x.checked_sub(y).map(parts), Ok((q - p, p * q)));
    assert_eq!(y.checked_sub(x).map(parts), Ok((p - q, p * q)));
    // MAX/2 - (MAX - 1)/2 = 1/2 although the two operands are at the bound.
    assert_eq!(
        frac(MAX_MAGNITUDE, 2)
            .checked_sub(frac(MAX_MAGNITUDE - 1, 2))
            .map(parts),
        Ok((1, 2))
    );
}

#[test]
fn fraction_checked_mul_cross_reduces_so_a_wide_product_that_reduces_is_kept() {
    // (MAX/3) x (3/MAX) = 1 although MAX x 3 is beyond the bound.
    assert_eq!(
        frac(MAX_MAGNITUDE, 3)
            .checked_mul(frac(3, MAX_MAGNITUDE))
            .map(parts),
        Ok((1, 1))
    );
    assert_eq!(
        frac(MAX_MAGNITUDE, 1)
            .checked_mul(frac(1, MAX_MAGNITUDE))
            .map(parts),
        Ok((1, 1))
    );
    assert_eq!(
        frac(MAX_MAGNITUDE, 1).checked_mul(frac(-1, 1)).map(parts),
        Ok((-MAX_MAGNITUDE, 1))
    );
    assert_eq!(
        frac(MAX_MAGNITUDE, 1).checked_mul(frac(0, 1)).map(parts),
        Ok((0, 1))
    );
}

#[test]
fn fraction_checked_div_is_division_by_zero_for_a_zero_divisor_and_otherwise_as_above() {
    assert_eq!(
        frac(1, 2).checked_div(frac(0, 1)).err(),
        Some(ExactError::DivisionByZero)
    );
    assert_eq!(
        frac(0, 1).checked_div(frac(0, 1)).err(),
        Some(ExactError::DivisionByZero)
    );
    assert_eq!(
        frac(MAX_MAGNITUDE, 1).checked_div(frac(0, 1)).err(),
        Some(ExactError::DivisionByZero)
    );
    // Otherwise the reduced quotient is judged against the bound.
    assert_eq!(
        frac(MAX_MAGNITUDE, 1).checked_div(frac(1, 2)).err(),
        Some(ExactError::Overflow)
    );
    assert_eq!(
        frac(1, MAX_MAGNITUDE).checked_div(frac(2, 1)).err(),
        Some(ExactError::Overflow)
    );
    assert_eq!(
        frac(MAX_MAGNITUDE, 1).checked_div(frac(1, 1)).map(parts),
        Ok((MAX_MAGNITUDE, 1))
    );
    assert_eq!(
        frac(1, 1).checked_div(frac(1, MAX_MAGNITUDE)).map(parts),
        Ok((MAX_MAGNITUDE, 1))
    );
    assert_eq!(
        frac(MAX_MAGNITUDE, 1)
            .checked_div(frac(-MAX_MAGNITUDE, 1))
            .map(parts),
        Ok((-1, 1))
    );
}

// --- ExactFraction: ceil and nearest never fail inside the bound ------------------------------

#[test]
fn fraction_ceil_and_nearest_never_fail_for_a_value_inside_the_bound() {
    let two_to_the_126 = 1_i128 << 126;
    // (value, floor, ceil, nearest) at the largest values.
    let cases = [
        (
            frac(MAX_MAGNITUDE, 1),
            MAX_MAGNITUDE,
            MAX_MAGNITUDE,
            MAX_MAGNITUDE,
        ),
        (
            frac(-MAX_MAGNITUDE, 1),
            -MAX_MAGNITUDE,
            -MAX_MAGNITUDE,
            -MAX_MAGNITUDE,
        ),
        // 2^126 - 1/2: an exact half goes to the later value.
        (
            frac(MAX_MAGNITUDE, 2),
            two_to_the_126 - 1,
            two_to_the_126,
            two_to_the_126,
        ),
        (
            frac(-MAX_MAGNITUDE, 2),
            -two_to_the_126,
            -two_to_the_126 + 1,
            -two_to_the_126 + 1,
        ),
        (frac(1, MAX_MAGNITUDE), 0, 1, 0),
        (frac(MAX_MAGNITUDE - 1, MAX_MAGNITUDE), 0, 1, 1),
        (frac(-1, MAX_MAGNITUDE), -1, 0, 0),
        (frac(-(MAX_MAGNITUDE - 1), MAX_MAGNITUDE), -1, 0, -1),
    ];
    for (value, floor, ceil, nearest) in cases {
        let label = format!("{}/{}", value.numerator(), value.denominator());
        assert_eq!(value.floor(), floor, "floor {label}");
        assert_eq!(value.ceil(), Ok(ceil), "ceil {label}");
        assert_eq!(value.nearest(), Ok(nearest), "nearest {label}");
    }
}

#[test]
fn fraction_numerator_denominator_is_zero_is_integer_and_floor_cannot_fail() {
    let edge = frac(-MAX_MAGNITUDE, 1);
    assert_eq!((edge.numerator(), edge.denominator()), (-MAX_MAGNITUDE, 1));
    assert!(edge.is_integer());
    assert!(!edge.is_zero());
    assert_eq!(edge.floor(), -MAX_MAGNITUDE);
    assert_eq!(frac(-1, MAX_MAGNITUDE).floor(), -1);
    assert_eq!(frac(MAX_MAGNITUDE - 1, MAX_MAGNITUDE).floor(), 0);
}

// --- The sequence-dependent refusal, at the arithmetic level --------------------------------

/// The start of a bar after `lengths` bar lengths: with one bar per segment at
/// tempos 100.0, 100.1, ... (4/4 at 48 kHz) the length of bar `k` is
/// `115_200_000 / (1000 + k - 1)` frames. The sum is formed in `Num`, so no step is refused.
fn sum_of_bar_lengths(count: i128) -> Num {
    let mut total = int(0);
    for k in 1..=count {
        total = ok(total.plus(&num(115_200_000, 999 + k)));
    }
    total
}

#[test]
fn the_refusal_depends_on_the_sequence_summed_not_on_a_count_of_operations() {
    // The sums are exact at every step (no intermediate is refused), but as ONE
    // fraction a reduced part passes the bound after 15 lengths.
    for count in 1..=15 {
        assert!(
            sum_of_bar_lengths(count).to_fraction().is_ok(),
            "N = {count}"
        );
    }
    for count in 16..=21 {
        assert_eq!(
            sum_of_bar_lengths(count).to_fraction().err(),
            Some(ExactError::Overflow),
            "N = {count}"
        );
    }
}

#[test]
fn the_start_of_bar_18_answers_and_the_start_of_bar_19_refuses() {
    // The start of bar b sums b - 1 lengths. A resolved position is output as a whole frame, a
    // remainder in [0, 1) and the elapsed seconds, each a reduced fraction judged on its own:
    // the single fraction of the whole time is not what is judged.
    let components = |count: i128| {
        let time = sum_of_bar_lengths(count);
        let frame = ok(time.floor());
        let remainder = ok(time.minus(&frame));
        let seconds = ok(time.divided_by(&int(48_000)));
        (
            frame.to_fraction(),
            remainder.to_fraction(),
            seconds.to_fraction(),
        )
    };
    // Bar 18 starts after 17 lengths: every component fits.
    for count in 1..=17 {
        let (frame, remainder, seconds) = components(count);
        assert!(frame.is_ok(), "frame, N = {count}");
        assert!(remainder.is_ok(), "remainder, N = {count}");
        assert!(seconds.is_ok(), "seconds, N = {count}");
    }
    // Bar 19 starts after 18 lengths: the elapsed seconds (numerator about 10^39) are beyond the bound.
    let (frame, remainder, seconds) = components(18);
    assert_eq!(frame.map(parts), Ok((2_056_177, 1)));
    assert!(remainder.is_ok());
    assert_eq!(seconds.err(), Some(ExactError::Overflow));
}
