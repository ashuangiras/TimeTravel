//! The wide path of the exact-arithmetic module (BR5.2, NFR1.3).
//!
//! When a step of the checked 128-bit path overflows, `ExactFraction` repeats
//! the operation here on arbitrary-size integers, reduces the result to lowest
//! terms and converts it back. A reduced numerator or denominator beyond
//! `2^127 - 1` is [`ExactError::Overflow`]: a result whose reduced parts fit is
//! kept however large the intermediate was (BR5.3).
//!
//! This is the only file in the engine that names the big-integer crate. It is
//! a private child module of `exact` (declared there with a `path` attribute),
//! and nothing in it is public: no wide value appears in a public type. `Big`
//! is held privately by `exact::Num` (contract 0.3), which keeps a value in its
//! 128-bit form whenever it has one. Every
//! operation uses the crate's checked methods, so the lint
//! `arithmetic_side_effects` (which also flags `BigInt` operators) needs no
//! allow in this file, and the only division (`checked_div`) is by a greatest
//! common divisor or a denominator already known to be non-zero, and reports a
//! zero divisor instead of panicking.
//!
//! The split entries (`split_product`, `add_remainders`, `seconds`, `scaled`)
//! serve `SplitTime`: they keep the intermediate as an unreduced, unnarrowed
//! ratio, split it into a whole frame and a remainder, and apply the bound to
//! the reduced parts of the result only.

use std::cmp::Ordering;
use std::fmt;

use num_bigint::{BigInt, Sign};

use super::{ExactError, ExactFraction};

/// The marker the shipped-build checks search for. It is compiled in only under
/// the `force-wide` feature, so a shipped build that contains it is a defect
/// (NFR3.5, NFR10.9).
#[cfg(feature = "force-wide")]
const MARKER: &str = "TT_FORCE_WIDE_MARKER";

/// Whether the wide path is tried first. Always true under `force-wide`, and the
/// call keeps the marker string reachable so a control build can be searched.
#[cfg(feature = "force-wide")]
#[inline(never)]
pub(super) fn forced() -> bool {
    !std::hint::black_box(MARKER).is_empty()
}

/// Whether the wide path is tried first: never, in a build without `force-wide`.
#[cfg(not(feature = "force-wide"))]
pub(super) const fn forced() -> bool {
    false
}

/// A checked `BigInt` result. Only a division by zero produces `None`, so that
/// is what it reports.
fn present(value: Option<BigInt>) -> Result<BigInt, ExactError> {
    value.ok_or(ExactError::DivisionByZero)
}

fn big(value: i128) -> BigInt {
    BigInt::from(value)
}

fn is_zero(value: &BigInt) -> bool {
    value.sign() == Sign::NoSign
}

/// The greatest common divisor of two magnitudes, by Euclid's algorithm with
/// checked division. The divisor of every step is non-zero (the loop ends when
/// it reaches zero), so the division never fails.
fn gcd(left: &BigInt, right: &BigInt) -> Result<BigInt, ExactError> {
    let mut a = BigInt::from(left.magnitude().clone());
    let mut b = BigInt::from(right.magnitude().clone());
    while !is_zero(&b) {
        let quotient = present(a.checked_div(&b))?;
        let product = present(quotient.checked_mul(&b))?;
        let rest = present(a.checked_sub(&product))?;
        (a, b) = (b, rest);
    }
    Ok(a)
}

/// The least common multiple of two positive integers: the product divided by
/// the greatest common divisor (divided first, so the product is the lcm).
fn integer_lcm(left: &BigInt, right: &BigInt) -> Result<BigInt, ExactError> {
    let divisor = gcd(left, right)?;
    let quotient = present(left.checked_div(&divisor))?;
    present(quotient.checked_mul(right))
}

/// Reduces `numerator / denominator` to lowest terms with a positive
/// denominator, at any size.
fn lowest_terms(numerator: BigInt, denominator: BigInt) -> Result<(BigInt, BigInt), ExactError> {
    let (numerator, denominator) = match denominator.sign() {
        Sign::NoSign => return Err(ExactError::DivisionByZero),
        Sign::Plus => (numerator, denominator),
        Sign::Minus => {
            let minus_one = big(-1);
            (
                present(numerator.checked_mul(&minus_one))?,
                present(denominator.checked_mul(&minus_one))?,
            )
        }
    };
    if is_zero(&numerator) {
        return Ok((numerator, big(1)));
    }
    let divisor = gcd(&numerator, &denominator)?;
    Ok((
        present(numerator.checked_div(&divisor))?,
        present(denominator.checked_div(&divisor))?,
    ))
}

/// Reduces `numerator / denominator` to lowest terms with a positive
/// denominator and converts it back to the 128-bit form, applying the bound to
/// the reduced parts.
fn reduce(numerator: BigInt, denominator: BigInt) -> Result<ExactFraction, ExactError> {
    let (numerator, denominator) = lowest_terms(numerator, denominator)?;
    ExactFraction::from_reduced(
        i128::try_from(&numerator).map_err(|_| ExactError::Overflow)?,
        i128::try_from(&denominator).map_err(|_| ExactError::Overflow)?,
    )
}

/// `left + right`, exactly: cross-multiply, then reduce.
pub(super) fn add(left: ExactFraction, right: ExactFraction) -> Result<ExactFraction, ExactError> {
    let a = present(big(left.numerator).checked_mul(&big(right.denominator)))?;
    let b = present(big(right.numerator).checked_mul(&big(left.denominator)))?;
    let denominator = present(big(left.denominator).checked_mul(&big(right.denominator)))?;
    reduce(present(a.checked_add(&b))?, denominator)
}

/// `left x right`, exactly: multiply the parts, then reduce.
pub(super) fn mul(left: ExactFraction, right: ExactFraction) -> Result<ExactFraction, ExactError> {
    let numerator = present(big(left.numerator).checked_mul(&big(right.numerator)))?;
    let denominator = present(big(left.denominator).checked_mul(&big(right.denominator)))?;
    reduce(numerator, denominator)
}

/// Splits `numerator / denominator` into its whole part (the floor, negative for a
/// value below zero) and its remainder in `[0, 1)`, for a positive denominator.
/// The remainder is reduced and both parts are judged against the bound; the
/// quotient itself is never narrowed to 128 bits before it is split.
fn split_ratio(
    numerator: BigInt,
    denominator: BigInt,
) -> Result<(i128, ExactFraction), ExactError> {
    let mut whole = present(numerator.checked_div(&denominator))?;
    let product = present(whole.checked_mul(&denominator))?;
    let mut rest = present(numerator.checked_sub(&product))?;
    // Division truncates toward zero: a negative value with a remainder needs
    // one more below, so the remainder stays in `[0, 1)`.
    if rest < big(0) {
        whole = present(whole.checked_sub(&big(1)))?;
        rest = present(rest.checked_add(&denominator))?;
    }
    Ok((
        i128::try_from(&whole).map_err(|_| ExactError::Overflow)?,
        reduce(rest, denominator)?,
    ))
}

/// A time of `whole` frames and a `remainder` in `[0, 1)` as one unreduced ratio
/// `(whole x d + n) / d`.
fn time_ratio(whole: i128, remainder: ExactFraction) -> Result<(BigInt, BigInt), ExactError> {
    let denominator = big(remainder.denominator);
    let scaled = present(big(whole).checked_mul(&denominator))?;
    let numerator = present(scaled.checked_add(&big(remainder.numerator)))?;
    Ok((numerator, denominator))
}

/// `left x right` split into a whole frame and a remainder, without forming the
/// reduced product (whose numerator may be beyond the bound while both parts
/// fit). Both inputs are non-negative.
pub(super) fn split_product(
    left: ExactFraction,
    right: ExactFraction,
) -> Result<(i128, ExactFraction), ExactError> {
    let numerator = present(big(left.numerator).checked_mul(&big(right.numerator)))?;
    let denominator = present(big(left.denominator).checked_mul(&big(right.denominator)))?;
    split_ratio(numerator, denominator)
}

/// `left + right` for two remainders in `[0, 1)`: whether the sum reached 1, and
/// what is left after it. The reduced sum before the carry is never required to
/// fit: `(2^127 - 2)/(2^127 - 1)` twice has a reduced numerator of `2^128 - 4`,
/// yet the result is a carry and `(2^127 - 3)/(2^127 - 1)`.
pub(super) fn add_remainders(
    left: ExactFraction,
    right: ExactFraction,
) -> Result<(bool, ExactFraction), ExactError> {
    let a = present(big(left.numerator).checked_mul(&big(right.denominator)))?;
    let b = present(big(right.numerator).checked_mul(&big(left.denominator)))?;
    let denominator = present(big(left.denominator).checked_mul(&big(right.denominator)))?;
    let sum = present(a.checked_add(&b))?;
    if sum >= denominator {
        let rest = present(sum.checked_sub(&denominator))?;
        Ok((true, reduce(rest, denominator)?))
    } else {
        Ok((false, reduce(sum, denominator)?))
    }
}

/// `(whole + remainder) / divisor`, exactly, reduced: the bound is applied to
/// the reduced result only.
pub(super) fn seconds(
    whole: i128,
    remainder: ExactFraction,
    divisor: i128,
) -> Result<ExactFraction, ExactError> {
    let (numerator, denominator) = time_ratio(whole, remainder)?;
    reduce(numerator, present(denominator.checked_mul(&big(divisor)))?)
}

/// `(whole + remainder) x numerator / denominator`, split into a whole frame and
/// a remainder.
pub(super) fn scaled(
    whole: i128,
    remainder: ExactFraction,
    numerator: i128,
    denominator: i128,
) -> Result<(i128, ExactFraction), ExactError> {
    let (time_numerator, time_denominator) = time_ratio(whole, remainder)?;
    split_ratio(
        present(time_numerator.checked_mul(&big(numerator)))?,
        present(time_denominator.checked_mul(&big(denominator)))?,
    )
}

/// An exact rational of any size, in lowest terms with a positive denominator:
/// the unbounded intermediate of the 0.3 operations. `exact::Num` holds one only
/// when its value has no 128-bit form, so a `Big` is rare and short-lived; the
/// bound `2^127 - 1` is applied by whoever turns a `Big` into a required output
/// (`to_small`), never here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Big {
    numerator: BigInt,
    denominator: BigInt,
}

impl fmt::Display for Big {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}/{}", self.numerator, self.denominator)
    }
}

impl Big {
    pub(super) fn from_fraction(value: ExactFraction) -> Self {
        Self {
            numerator: big(value.numerator),
            denominator: big(value.denominator),
        }
    }

    pub(super) fn from_integer(value: i128) -> Self {
        Self {
            numerator: big(value),
            denominator: big(1),
        }
    }

    fn from_ratio(numerator: BigInt, denominator: BigInt) -> Result<Self, ExactError> {
        let (numerator, denominator) = lowest_terms(numerator, denominator)?;
        Ok(Self {
            numerator,
            denominator,
        })
    }

    /// `self + other`, exactly.
    pub(super) fn plus(&self, other: &Self) -> Result<Self, ExactError> {
        let left = present(self.numerator.checked_mul(&other.denominator))?;
        let right = present(other.numerator.checked_mul(&self.denominator))?;
        let denominator = present(self.denominator.checked_mul(&other.denominator))?;
        Self::from_ratio(present(left.checked_add(&right))?, denominator)
    }

    /// `self x other`, exactly.
    pub(super) fn times(&self, other: &Self) -> Result<Self, ExactError> {
        Self::from_ratio(
            present(self.numerator.checked_mul(&other.numerator))?,
            present(self.denominator.checked_mul(&other.denominator))?,
        )
    }

    /// `-self`.
    pub(super) fn negated(&self) -> Result<Self, ExactError> {
        Ok(Self {
            numerator: present(self.numerator.checked_mul(&big(-1)))?,
            denominator: self.denominator.clone(),
        })
    }

    /// `1 / self`, or a division by zero.
    pub(super) fn reciprocal(&self) -> Result<Self, ExactError> {
        Self::from_ratio(self.denominator.clone(), self.numerator.clone())
    }

    pub(super) fn is_negative(&self) -> bool {
        self.numerator.sign() == Sign::Minus
    }

    /// The least common multiple of two positive values: `lcm(a, c) / gcd(b, d)`
    /// for `a/b` and `c/d` in lowest terms.
    pub(super) fn lcm(&self, other: &Self) -> Result<Self, ExactError> {
        Self::from_ratio(
            integer_lcm(&self.numerator, &other.numerator)?,
            gcd(&self.denominator, &other.denominator)?,
        )
    }

    /// The greatest common divisor of two positive values: `gcd(a, c) / lcm(b, d)`
    /// for `a/b` and `c/d` in lowest terms.
    pub(super) fn gcd(&self, other: &Self) -> Result<Self, ExactError> {
        Self::from_ratio(
            gcd(&self.numerator, &other.numerator)?,
            integer_lcm(&self.denominator, &other.denominator)?,
        )
    }

    /// Exact comparison by cross-multiplying. The products always exist (the
    /// checked multiplication of two `BigInt`s has no failing case), so the
    /// `Equal` fallback is unreachable.
    pub(super) fn compare(&self, other: &Self) -> Ordering {
        match (
            self.numerator.checked_mul(&other.denominator),
            other.numerator.checked_mul(&self.denominator),
        ) {
            (Some(left), Some(right)) => left.cmp(&right),
            _ => Ordering::Equal,
        }
    }

    /// The whole number not above the value, as a `Big`.
    pub(super) fn floor(&self) -> Result<Self, ExactError> {
        let quotient = present(self.numerator.checked_div(&self.denominator))?;
        let product = present(quotient.checked_mul(&self.denominator))?;
        let rest = present(self.numerator.checked_sub(&product))?;
        // Division truncates toward zero: a negative value with a remainder
        // needs one more below.
        let quotient = if self.is_negative() && !is_zero(&rest) {
            present(quotient.checked_sub(&big(1)))?
        } else {
            quotient
        };
        Ok(Self {
            numerator: quotient,
            denominator: big(1),
        })
    }

    /// The 128-bit form, when both reduced parts fit within the bound.
    pub(super) fn to_small(&self) -> Option<ExactFraction> {
        let numerator = i128::try_from(&self.numerator).ok()?;
        let denominator = i128::try_from(&self.denominator).ok()?;
        ExactFraction::from_reduced(numerator, denominator).ok()
    }

    /// The whole number of the value, as an `i64`, saturating at both ends.
    pub(super) fn floor_i64(&self) -> i64 {
        self.floor()
            .ok()
            .and_then(|whole| i64::try_from(&whole.numerator).ok())
            .unwrap_or(if self.is_negative() {
                i64::MIN
            } else {
                i64::MAX
            })
    }

    /// The whole number of the value, as a `u64`: 0 for a value below 0 and
    /// `u64::MAX` for one above it.
    pub(super) fn floor_u64(&self) -> u64 {
        if self.is_negative() {
            return 0;
        }
        self.floor()
            .ok()
            .and_then(|whole| u64::try_from(&whole.numerator).ok())
            .unwrap_or(u64::MAX)
    }

    /// The value of a time as a whole frame (negative before the origin) and a
    /// remainder in `[0, 1)`, each judged against the bound; the quotient is
    /// never narrowed first.
    pub(super) fn split_time(&self) -> Result<(i128, ExactFraction), ExactError> {
        split_ratio(self.numerator.clone(), self.denominator.clone())
    }
}

#[cfg(test)]
mod tests {
    //! Direct tests of the wide path (NFR1.3): they need no feature, so they
    //! run in the default test run and count towards coverage. They compare the
    //! wide path with the checked path wherever the checked path can finish.

    use super::*;

    fn frac(numerator: i128, denominator: i128) -> ExactFraction {
        ExactFraction::new(numerator, denominator).unwrap_or(ExactFraction::zero())
    }

    #[test]
    fn wide_path_agrees_with_the_checked_path_where_both_finish() {
        let values = [
            frac(1, 3),
            frac(-7, 12),
            frac(24_000, 7),
            frac(165_375, 2),
            frac(0, 1),
            frac(1_000_000_007, 998_244_353),
            frac(-(1_i128 << 100), 3),
            frac(5, (1_i128 << 90) + 1),
        ];
        for left in values {
            for right in values {
                assert_eq!(
                    add(left, right),
                    left.add_checked(right),
                    "{left:?} + {right:?}"
                );
                assert_eq!(
                    mul(left, right),
                    left.mul_checked(right),
                    "{left:?} x {right:?}"
                );
            }
        }
    }

    #[test]
    fn wide_path_keeps_a_result_the_checked_path_cannot_finish() {
        let half_of_max = frac(i128::MAX, 2);
        assert_eq!(
            half_of_max.add_checked(half_of_max),
            Err(ExactError::Overflow)
        );
        assert_eq!(add(half_of_max, half_of_max), Ok(frac(i128::MAX, 1)));

        let left = frac(1_i128 << 125, 3);
        let right = frac(3, 1_i128 << 125);
        assert_eq!(mul(left, right), Ok(frac(1, 1)));
    }

    #[test]
    fn wide_path_refuses_a_reduced_result_beyond_the_bound() {
        let two_to_the_126 = frac(1_i128 << 126, 1);
        assert_eq!(
            add(two_to_the_126, two_to_the_126),
            Err(ExactError::Overflow)
        );
        assert_eq!(
            mul(frac(1, 1_i128 << 126), frac(1, 2)),
            Err(ExactError::Overflow)
        );
        assert_eq!(
            mul(frac(i128::MAX, 3), frac(i128::MAX, 5)),
            Err(ExactError::Overflow)
        );
    }

    #[test]
    fn wide_path_never_divides_by_zero() {
        // A zero denominator is reported, not divided by.
        assert_eq!(reduce(big(1), big(0)), Err(ExactError::DivisionByZero));
        assert_eq!(reduce(big(0), big(0)), Err(ExactError::DivisionByZero));
        // A zero numerator reduces to 0/1 without a gcd.
        assert_eq!(reduce(big(0), big(5)), Ok(frac(0, 1)));
        // The gcd of zero and a value is that value; of two zeros it is zero.
        assert_eq!(gcd(&big(0), &big(6)), Ok(big(6)));
        assert_eq!(gcd(&big(-6), &big(0)), Ok(big(6)));
        assert_eq!(gcd(&big(0), &big(0)), Ok(big(0)));
        // Zero operands of every operation.
        let value = frac(i128::MAX, 1);
        assert_eq!(add(value, frac(0, 1)), Ok(value));
        assert_eq!(mul(value, frac(0, 1)), Ok(frac(0, 1)));
        assert_eq!(add(value, frac(-i128::MAX, 1)), Ok(frac(0, 1)));
    }

    #[test]
    fn wide_path_reduces_signs_and_common_factors() {
        assert_eq!(reduce(big(6), big(-8)), Ok(frac(-3, 4)));
        assert_eq!(reduce(big(-6), big(-8)), Ok(frac(3, 4)));
        assert_eq!(gcd(&big(48), &big(18)), Ok(big(6)));
        // The numerator alone is one beyond the bound: refused, never rounded.
        assert_eq!(
            reduce(BigInt::from(i128::MAX) + 1, big(1)),
            Err(ExactError::Overflow)
        );
        assert_eq!(
            reduce(big(1), BigInt::from(i128::MAX) + 1),
            Err(ExactError::Overflow)
        );
    }
}
