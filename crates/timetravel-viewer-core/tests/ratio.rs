//! The viewer's small exact fraction (BR7.7): exact offsets from the viewport
//! origin, with a float only at the very last edge.

use std::cmp::Ordering;

use timetravel_viewer_core::Ratio;

fn ratio(numerator: i128, denominator: i128) -> Ratio {
    Ratio::new(numerator, denominator).expect("a valid fraction")
}

#[test]
fn ratio_is_kept_in_lowest_terms_with_a_positive_denominator() {
    let half = ratio(-4, -8);
    assert_eq!((half.numer(), half.denom()), (1, 2));
    let negative = ratio(6, -4);
    assert_eq!((negative.numer(), negative.denom()), (-3, 2));
    let zero = ratio(0, 17);
    assert_eq!((zero.numer(), zero.denom()), (0, 1));
    assert!(Ratio::new(1, 0).is_none(), "a zero denominator is refused");
}

#[test]
fn ratio_parses_decimal_text_components_and_refuses_anything_else() {
    let parsed = Ratio::parse("24000", "7").expect("decimal components");
    assert_eq!((parsed.numer(), parsed.denom()), (24_000, 7));
    assert!(Ratio::parse("12x", "1").is_none());
    assert!(Ratio::parse("1", "0").is_none());
    assert!(Ratio::parse("", "1").is_none());
    // Too large for 128 bits: refused, not wrapped.
    assert!(Ratio::parse("340282366920938463463374607431768211456", "1").is_none());
}

#[test]
fn ratio_adds_subtracts_and_multiplies_exactly() {
    let third = ratio(1, 3);
    let sixth = ratio(1, 6);
    assert_eq!(third.checked_add(&sixth), Some(ratio(1, 2)));
    assert_eq!(third.checked_sub(&sixth), Some(sixth.clone()));
    assert_eq!(third.checked_mul(&ratio(3, 2)), Some(ratio(1, 2)));
}

#[test]
fn ratio_arithmetic_that_overflows_is_none_never_a_wrap() {
    let big = Ratio::from_int(i128::MAX);
    assert!(big.checked_add(&Ratio::from_int(1)).is_none());
    assert!(big.checked_mul(&Ratio::from_int(2)).is_none());
}

#[test]
fn ratio_compares_without_overflow_even_for_huge_components() {
    let huge_a = ratio(i128::MAX, i128::MAX - 1);
    let huge_b = ratio(i128::MAX - 1, i128::MAX - 2);
    // m/(m-1) is less than (m-1)/(m-2): cross-multiplying would overflow.
    assert_eq!(huge_a.cmp(&huge_b), Ordering::Less);
    assert_eq!(huge_b.cmp(&huge_a), Ordering::Greater);
    assert_eq!(ratio(2, 4).cmp(&ratio(1, 2)), Ordering::Equal);
    assert_eq!(ratio(-1, 3).cmp(&ratio(0, 1)), Ordering::Less);
    assert_eq!(ratio(24_000, 7).cmp(&ratio(3_428, 1)), Ordering::Greater);
}

#[test]
fn ratio_halves_and_doubles_exactly() {
    let span = Ratio::from_int(192_000);
    let half = span.checked_mul(&ratio(1, 2)).expect("half");
    assert_eq!(half, Ratio::from_int(96_000));
    let odd = Ratio::from_int(82_687)
        .checked_mul(&ratio(1, 2))
        .expect("half");
    assert_eq!((odd.numer(), odd.denom()), (82_687, 2));
}

#[test]
fn ratio_converts_to_a_float_only_at_the_edge() {
    assert!((ratio(1, 4).to_f64() - 0.25).abs() < f64::EPSILON);
    assert!((ratio(-3, 2).to_f64() + 1.5).abs() < f64::EPSILON);
    // A 100-bit magnitude still converts to a finite float.
    let big = Ratio::parse("1267650600228229401496703205376", "1").expect("2^100");
    assert!(big.to_f64().is_finite());
}

#[test]
fn ratio_decimal_places_round_half_up_and_trim_zeros() {
    assert_eq!(ratio(1, 12).decimal(3, 1_000).as_deref(), Some("83.333"));
    assert_eq!(ratio(1, 10).decimal(3, 1_000).as_deref(), Some("100"));
    assert_eq!(ratio(1, 8).decimal(3, 1_000).as_deref(), Some("125"));
    assert_eq!(ratio(1, 16).decimal(3, 1_000).as_deref(), Some("62.5"));
    assert_eq!(ratio(1, 7).decimal(2, 1).as_deref(), Some("0.14"));
    assert_eq!(ratio(2, 3).decimal(0, 1).as_deref(), Some("1"));
}

#[test]
fn ratio_divides_exactly_and_refuses_a_zero_divisor() {
    assert_eq!(
        ratio(1, 2).checked_div(&ratio(1, 4)),
        Some(Ratio::from_int(2))
    );
    assert_eq!(ratio(4, 1).checked_div(&ratio(-8, 1)), Some(ratio(-1, 2)));
    assert!(ratio(1, 2).checked_div(&Ratio::from_int(0)).is_none());
}

#[test]
fn ratio_floor_rounds_toward_negative_infinity() {
    assert_eq!(ratio(7, 2).floor(), 3);
    assert_eq!(ratio(-7, 2).floor(), -4);
    assert_eq!(ratio(4, 1).floor(), 4);
}
