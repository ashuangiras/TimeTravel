//! The stable tier of `timetravel-exact`: the items a downstream caller may use,
//! and what each one does (`MAX_MAGNITUDE`, `ExactError`, `ExactFraction`, `Num`).
//!
//! Written before the behaviour, in Step 2 of B5: the crate does not exist until
//! Step 4, so this file is not compiled by the workspace until then. Only the
//! stable tier is named here; the support tier (`FramePosition`, `SplitTime`,
//! `WIDE_FORCED` and the `Num` conversions the engine uses) has no promise and is
//! not tested at this surface.

use std::cmp::Ordering;
use std::collections::HashSet;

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

fn text(result: Result<Num, ExactError>) -> String {
    result.expect("an exact result").to_string()
}

#[test]
fn the_stable_names_are_importable_from_the_crate_root() {
    // The `use` at the top of the file is the check; these lines name each item.
    let bound: i128 = MAX_MAGNITUDE;
    let error: Option<ExactError> = None;
    let fraction: Option<ExactFraction> = None;
    let number: Option<Num> = None;
    assert!(bound > 0 && error.is_none() && fraction.is_none() && number.is_none());
}

#[test]
fn max_magnitude_is_two_to_the_127_minus_one() {
    assert_eq!(MAX_MAGNITUDE, i128::MAX);
    assert_eq!(MAX_MAGNITUDE, (1_i128 << 126) - 1 + (1_i128 << 126));
    assert_eq!(MAX_MAGNITUDE.checked_add(1), None);
    assert_eq!(
        MAX_MAGNITUDE.to_string(),
        "170141183460469231731687303715884105727"
    );
}

#[test]
fn exact_error_has_three_variants_and_is_debug_clone_copy_and_eq() {
    // An exhaustive match names every variant: a fourth would not compile.
    let name = |error: ExactError| match error {
        ExactError::Overflow => "overflow",
        ExactError::DivisionByZero => "division by zero",
        ExactError::Negative => "negative",
    };
    assert_eq!(name(ExactError::Overflow), "overflow");
    assert_eq!(name(ExactError::DivisionByZero), "division by zero");
    assert_eq!(name(ExactError::Negative), "negative");
    assert_eq!(format!("{:?}", ExactError::Overflow), "Overflow");
    assert_eq!(
        format!("{:?}", ExactError::DivisionByZero),
        "DivisionByZero"
    );
    assert_eq!(format!("{:?}", ExactError::Negative), "Negative");
    let error = ExactError::Overflow;
    let copied = error; // Copy: `error` is still usable
    #[allow(clippy::clone_on_copy)]
    let cloned = error.clone();
    assert_eq!(error, copied);
    assert_eq!(error, cloned);
    assert_ne!(ExactError::Overflow, ExactError::DivisionByZero);
    assert_ne!(ExactError::DivisionByZero, ExactError::Negative);
}

#[test]
fn fraction_new_is_in_lowest_terms_with_a_positive_denominator() {
    assert_eq!(parts(frac(2, -4)), (-1, 2));
    assert_eq!(parts(frac(6, 8)), (3, 4));
    assert_eq!(parts(frac(-3, -9)), (1, 3));
    assert_eq!(parts(frac(0, 5)), (0, 1));
    assert_eq!(parts(frac(0, -5)), (0, 1));
    assert_eq!(parts(frac(7, 1)), (7, 1));
    assert_eq!(frac(2, 4), frac(1, 2));
}

#[test]
fn fraction_from_integer_is_the_whole_number_over_one() {
    assert_eq!(parts(ExactFraction::from_integer(7).expect("fits")), (7, 1));
    assert_eq!(
        parts(ExactFraction::from_integer(-7).expect("fits")),
        (-7, 1)
    );
    assert_eq!(parts(ExactFraction::from_integer(0).expect("fits")), (0, 1));
    assert_eq!(
        parts(ExactFraction::from_integer(MAX_MAGNITUDE).expect("fits")),
        (MAX_MAGNITUDE, 1)
    );
    assert_eq!(
        parts(ExactFraction::from_integer(-MAX_MAGNITUDE).expect("fits")),
        (-MAX_MAGNITUDE, 1)
    );
}

#[test]
fn fraction_accessors_report_the_parts_and_the_kind() {
    let value = frac(-6, 4);
    assert_eq!(value.numerator(), -3);
    assert_eq!(value.denominator(), 2);
    assert!(!value.is_zero());
    assert!(!value.is_integer());
    assert!(frac(0, 7).is_zero());
    assert!(frac(0, 7).is_integer());
    assert!(!frac(1, 7).is_zero());
    assert!(frac(8, 4).is_integer());
    assert!(frac(-5, 1).is_integer());
}

#[test]
fn fraction_floor_ceil_and_nearest_round_in_their_own_direction() {
    // (value, floor, ceil, nearest); an exact half goes to the later (greater) value.
    let cases = [
        (frac(7, 2), 3, 4, 4),
        (frac(-7, 2), -4, -3, -3),
        (frac(1, 2), 0, 1, 1),
        (frac(-1, 2), -1, 0, 0),
        (frac(3, 2), 1, 2, 2),
        (frac(-3, 2), -2, -1, -1),
        (frac(1, 3), 0, 1, 0),
        (frac(2, 3), 0, 1, 1),
        (frac(-1, 3), -1, 0, 0),
        (frac(-2, 3), -1, 0, -1),
        (frac(5, 1), 5, 5, 5),
        (frac(-5, 1), -5, -5, -5),
        (frac(0, 1), 0, 0, 0),
    ];
    for (value, floor, ceil, nearest) in cases {
        let label = format!("{}/{}", value.numerator(), value.denominator());
        assert_eq!(value.floor(), floor, "floor {label}");
        assert_eq!(value.ceil(), Ok(ceil), "ceil {label}");
        assert_eq!(value.nearest(), Ok(nearest), "nearest {label}");
    }
}

#[test]
fn fraction_checked_arithmetic_is_exact_and_reduced() {
    let sum = |a: ExactFraction, b: ExactFraction| parts(a.checked_add(b).expect("a sum"));
    let difference =
        |a: ExactFraction, b: ExactFraction| parts(a.checked_sub(b).expect("a difference"));
    let product = |a: ExactFraction, b: ExactFraction| parts(a.checked_mul(b).expect("a product"));
    let quotient =
        |a: ExactFraction, b: ExactFraction| parts(a.checked_div(b).expect("a quotient"));
    assert_eq!(sum(frac(1, 2), frac(1, 3)), (5, 6));
    assert_eq!(sum(frac(1, 3), frac(1, 6)), (1, 2));
    assert_eq!(difference(frac(1, 2), frac(1, 3)), (1, 6));
    assert_eq!(difference(frac(1, 3), frac(1, 2)), (-1, 6));
    assert_eq!(difference(frac(1, 2), frac(1, 2)), (0, 1));
    assert_eq!(product(frac(2, 3), frac(3, 4)), (1, 2));
    assert_eq!(product(frac(-2, 3), frac(3, 4)), (-1, 2));
    assert_eq!(product(frac(0, 1), frac(5, 7)), (0, 1));
    assert_eq!(quotient(frac(1, 2), frac(1, 4)), (2, 1));
    // Dividing by a negative moves the sign to the numerator.
    assert_eq!(quotient(frac(1, 2), frac(-1, 4)), (-2, 1));
}

#[test]
fn fraction_is_ordered_exactly_hashed_and_copied() {
    assert!(frac(1, 3) < frac(1, 2));
    assert!(frac(-1, 2) < frac(1, 3));
    assert!(frac(-1, 2) < frac(-1, 3));
    assert_eq!(frac(2, 4).cmp(&frac(1, 2)), Ordering::Equal);
    assert_eq!(frac(3, 4).cmp(&frac(2, 3)), Ordering::Greater);
    // Comparing never overflows, even at the bound.
    assert!(frac(MAX_MAGNITUDE - 1, MAX_MAGNITUDE) < frac(MAX_MAGNITUDE, MAX_MAGNITUDE - 1));
    assert!(frac(-MAX_MAGNITUDE, 1) < frac(MAX_MAGNITUDE, 1));
    let mut values = vec![frac(1, 2), frac(-1, 3), frac(1, 3), frac(-1, 2), frac(0, 1)];
    values.sort();
    let sorted: Vec<(i128, i128)> = values.into_iter().map(parts).collect();
    assert_eq!(sorted, [(-1, 2), (-1, 3), (0, 1), (1, 3), (1, 2)]);
    // Equal values hash alike: 2/4 and 1/2 are one entry.
    let set: HashSet<ExactFraction> = [frac(2, 4), frac(1, 2), frac(1, 3)].into_iter().collect();
    assert_eq!(set.len(), 2);
    // Copy: the original is still usable after being passed by value.
    let value = frac(5, 6);
    let sum = value.checked_add(value).expect("a sum");
    assert_eq!(parts(value), (5, 6));
    assert_eq!(parts(sum), (5, 3));
}

#[test]
fn num_from_integer_and_from_fraction_print_numerator_over_denominator() {
    assert_eq!(Num::from_integer(5).to_string(), "5/1");
    assert_eq!(Num::from_integer(-7).to_string(), "-7/1");
    assert_eq!(Num::from_integer(0).to_string(), "0/1");
    assert_eq!(num(6, -8).to_string(), "-3/4");
    assert_eq!(num(0, 9).to_string(), "0/1");
    // `from_integer` takes any i128, including the one `ExactFraction` refuses.
    assert_eq!(
        Num::from_integer(i128::MIN).to_string(),
        "-170141183460469231731687303715884105728/1"
    );
}

#[test]
fn num_arithmetic_is_exact() {
    assert_eq!(text(num(1, 2).plus(&num(1, 3))), "5/6");
    assert_eq!(text(num(1, 2).minus(&num(1, 3))), "1/6");
    assert_eq!(text(num(1, 3).minus(&num(1, 2))), "-1/6");
    assert_eq!(text(num(2, 3).times(&num(3, 4))), "1/2");
    assert_eq!(text(num(1, 2).divided_by(&num(1, 4))), "2/1");
    assert_eq!(text(num(1, 2).divided_by(&num(-1, 4))), "-2/1");
    assert_eq!(text(num(1, 2).negated()), "-1/2");
    assert_eq!(text(num(-1, 2).negated()), "1/2");
    assert_eq!(text(num(0, 1).negated()), "0/1");
    // The operands are borrowed, so they stay usable.
    let (a, b) = (num(1, 3), num(1, 6));
    assert_eq!(text(a.plus(&b)), "1/2");
    assert_eq!(text(a.plus(&b)), "1/2");
}

#[test]
fn num_floor_and_ceil_give_whole_numbers() {
    assert_eq!(text(num(7, 2).floor()), "3/1");
    assert_eq!(text(num(-7, 2).floor()), "-4/1");
    assert_eq!(text(num(7, 2).ceil()), "4/1");
    assert_eq!(text(num(-7, 2).ceil()), "-3/1");
    assert_eq!(text(num(-1, 2).ceil()), "0/1");
    assert_eq!(text(Num::from_integer(5).floor()), "5/1");
    assert_eq!(text(Num::from_integer(5).ceil()), "5/1");
}

#[test]
fn num_compare_and_the_sign_tests() {
    assert_eq!(num(1, 3).compare(&num(1, 2)), Ordering::Less);
    assert_eq!(num(1, 2).compare(&num(1, 3)), Ordering::Greater);
    assert_eq!(num(2, 4).compare(&num(1, 2)), Ordering::Equal);
    assert_eq!(num(-1, 2).compare(&num(-1, 3)), Ordering::Less);
    assert!(Num::from_integer(0).is_zero());
    assert!(!num(1, 2).is_zero());
    assert!(num(1, 2).minus(&num(1, 2)).expect("a difference").is_zero());
    assert!(num(-1, 2).is_negative());
    assert!(!num(1, 2).is_negative());
    assert!(!Num::from_integer(0).is_negative());
    // A value beyond the bound compares and has a sign like any other.
    let wide = Num::from_integer(i128::MAX)
        .times(&Num::from_integer(4))
        .expect("a product");
    assert_eq!(
        wide.compare(&Num::from_integer(i128::MAX)),
        Ordering::Greater
    );
    assert!(!wide.is_negative());
    assert!(!wide.is_zero());
    assert!(Num::from_integer(i128::MIN).is_negative());
}

#[test]
fn num_gcd_and_lcm_of_fractions() {
    // lcm(a/b, c/d) = lcm(a, c) / gcd(b, d); gcd(a/b, c/d) = gcd(a, c) / lcm(b, d).
    assert_eq!(text(num(1, 3).gcd(&num(1, 4))), "1/12");
    assert_eq!(text(num(1, 3).lcm(&num(1, 4))), "1/1");
    assert_eq!(text(num(2, 3).lcm(&num(3, 4))), "6/1");
    assert_eq!(text(num(8_000, 1).gcd(&num(12_000, 1))), "4000/1");
    assert_eq!(text(num(8_000, 1).lcm(&num(12_000, 1))), "24000/1");
    assert_eq!(text(num(5, 7).gcd(&num(5, 7))), "5/7");
    assert_eq!(text(num(5, 7).lcm(&num(5, 7))), "5/7");
    assert_eq!(text(num(1, 2).lcm(&Num::from_integer(3))), "3/1");
    assert_eq!(text(num(7, 6).lcm(&num(5, 4))), "35/2");
}

#[test]
fn num_to_fraction_returns_the_value_as_an_exact_fraction() {
    assert_eq!(parts(num(3, 4).to_fraction().expect("fits")), (3, 4));
    assert_eq!(parts(num(-6, 4).to_fraction().expect("fits")), (-3, 2));
    assert_eq!(
        parts(
            Num::from_integer(MAX_MAGNITUDE)
                .to_fraction()
                .expect("fits")
        ),
        (MAX_MAGNITUDE, 1)
    );
    assert_eq!(
        Num::from_integer(i128::MIN).to_fraction().err(),
        Some(ExactError::Overflow)
    );
}

#[test]
fn num_displays_in_lowest_terms_and_is_cloneable() {
    assert_eq!(format!("{}", num(10, 4)), "5/2");
    assert_eq!(format!("{}", Num::from_integer(-3)), "-3/1");
    let original = num(1, 3);
    let copy = original.clone();
    assert_eq!(copy.compare(&original), Ordering::Equal);
    assert_eq!(original.to_string(), copy.to_string());
    // A value beyond the bound prints its whole numerator and denominator.
    let wide = Num::from_integer(i128::MAX)
        .times(&Num::from_integer(4))
        .expect("a product");
    assert_eq!(
        wide.to_string(),
        "680564733841876926926749214863536422908/1"
    );
    assert_eq!(wide.clone().to_string(), wide.to_string());
}
